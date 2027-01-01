//! The Run History page (docs/run-history.md): the player's own local record of attempts and clears, which the meter
//! writes and this page shows, deletes from, moves and exports. All of it stays on this PC: nothing here goes anywhere,
//! and no other part of the app reads the record (alogs-meter's tests/history_apart.rs holds that). One thing comes
//! from outside it: the list of runs the site has, so that a run can be opened there.

use crate::boss_pictures;
// (std's, but a test can break off each call)
#[cfg(test)]
use alogs_history::disk as fs;
use alogs_history::place::{self, within, Place};
use alogs_history::stats::{self, Filter};
use alogs_history::store::{Loaded, Page, Store};
use alogs_history::{Choice, Outcome, Run, State, INTERLINK, KINDS, PARTS, SIM};
use serde_json::{json, Value};
use std::collections::HashMap;
#[cfg(not(test))]
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{LazyLock, Mutex};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Manager};

/// The runs the player's account on the site has.
#[path = "history_site.rs"]
pub mod site;

/// A folder that doesn't answer in this time is taken for gone.
const ANSWERS: Duration = Duration::from_millis(2500);
/// The website. Its pages open in the player's browser, never in here.
const SITE: &str = "https://aniilogs.app/"; // (the only address the record knows)
const OWN_RUNS: &str = "?view=profile&history=1";
/// A Holo Battle Sim win is sent at the latest this long after its screen (the look at its gizmos comes first).
const SENT_WITHIN_S: f64 = 180.0;
/// The meter looks at the settings once a second: after this it writes to the new folder.
const METER_HEARS: Duration = Duration::from_secs(4);

/// One change of the settings at a time (two switches one after the other share a list; a move changes them too).
static ONE: Mutex<()> = Mutex::new(());

fn folder(settings: &Value) -> Option<PathBuf> {
    settings["history"]["dir"].as_str().filter(|d| !d.is_empty()).map(PathBuf::from)
}

fn place_in(data: &Path, settings: &Value) -> Place {
    Place::new(data, folder(settings).as_deref()).marked(settings["history"]["dir_id"].as_str())
}

/// The settings, or an error when they can't be read now: that never means "no folder was chosen".
fn settings_now() -> Result<Value, String> {
    let settings = crate::read_settings();
    if settings.as_object().is_some_and(|s| !s.is_empty()) { Ok(settings) } else { read_now(&crate::settings_path()) }
}

/// The settings in this very file. One that isn't there says nothing, as before the first start.
fn read_now(path: &Path) -> Result<Value, String> {
    match std::fs::read(path) {
        Ok(text) => serde_json::from_slice::<Value>(text.strip_prefix(b"\xef\xbb\xbf").unwrap_or(&text)).ok().filter(Value::is_object).ok_or_else(|| "settings.json can't be read".into()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(json!({})),
        Err(e) => Err(format!("settings.json: {e}")),
    }
}

fn place_of(settings: &Value) -> Place {
    place_in(&crate::data_dir(), settings)
}

/// This aLogs' own id in the mark of a folder it uses. Empty: it never chose one.
fn here(settings: &Value) -> &str {
    settings["history"]["here"].as_str().unwrap_or("")
}

/// Can the folder be used now? A drive that is gone may take long to say so, so it is asked on a thread of its own, and
/// nobody asks a second time while that goes on: who comes then waits for the same answer.
fn reach(place: &Place) -> bool {
    static LAST: Mutex<Option<(PathBuf, bool, Option<Instant>)>> = Mutex::new(None); // (folder, there, asked at)
    if !place.is_chosen() {
        return true;
    }
    let dir = place.main().dir().to_path_buf();
    let mut waited = false;
    loop {
        let mut last = LAST.lock().unwrap_or_else(|e| e.into_inner());
        match last.as_ref() {
            Some((d, _, Some(asked))) if *d == dir => {
                if asked.elapsed() > ANSWERS {
                    return false;
                }
            }
            Some((d, there, None)) if waited && *d == dir => return *there,
            _ => {
                *last = Some((dir.clone(), false, Some(Instant::now())));
                break;
            }
        }
        drop(last);
        waited = true;
        std::thread::sleep(Duration::from_millis(20));
    }
    let place = place.clone();
    within(ANSWERS, move || {
        let there = place.there();
        *LAST.lock().unwrap_or_else(|e| e.into_inner()) = Some((dir, there, None));
        there
    })
    .unwrap_or(false)
}

/// The folder as it can be used now, or the sentence that says it can't be.
fn usable(settings: &Value) -> Result<Place, String> {
    let place = place_of(settings);
    if reach(&place) { Ok(place) } else { Err(away(&place)) }
}

fn away(place: &Place) -> String {
    alogs_i18n::tf("history.folder.away", &[("folder", &place.main().dir().display())])
}

fn now() -> f64 {
    crate::plugin_host::now_ms() as f64 / 1000.0
}

/// `history` in settings.json, as the meter reads it.
fn choice(settings: &Value) -> Choice {
    let h = &settings["history"];
    let list = |k: &str| h[k].as_array().into_iter().flatten().filter_map(|k| k.as_str().map(str::to_string)).collect();
    Choice { on: h["enabled"].as_bool().unwrap_or(true), off: list("off"), without: list("without") }
}

/// The button over the game has aLogs off: nothing is recorded until it is on again, whatever the switches here say.
/// Kept apart from them, so that all of it comes back as it was.
fn paused(settings: &Value) -> bool {
    settings["history"]["paused"].as_bool().unwrap_or(false)
}

/// "Off" by the button over the game couldn't be saved: the next look at the button writes it.
static OFF_OWED: AtomicBool = AtomicBool::new(false);

/// The button over the game turned aLogs off or on.
pub fn alogs_off(off: bool) {
    let failed = paused(&crate::read_settings()) != off && crate::write_setting("/history/paused", json!(off)).is_err();   // (app.log says so)
    OFF_OWED.store(off && failed, Ordering::SeqCst);   // ("on" is put right by the next look anyway)
}

/// What the button shows was looked at anew. aLogs may be on again another way (a plug-in turned on by hand), or have
/// been off since before there was a record (`by_button`: the button remembers what it turned off). `any_on` was found
/// after `settings` were read: a press writes `paused` last, so with it there, the rest is what that press left.
pub fn button_looked(settings: &Value, any_on: bool, by_button: bool) {
    let owed = OFF_OWED.swap(false, Ordering::SeqCst) && !any_on;
    if let Some(off) = paused_now(settings, any_on, by_button).or(owed.then_some(true)) {
        let failed = crate::write_setting("/history/paused", json!(off)).is_err();   // (app.log says so)
        OFF_OWED.store(owed && failed, Ordering::SeqCst);
    }
}

/// What `paused` has to become, if anything. Missing, it is settled by the first look that can tell: later a plug-in
/// turned off by its own switch would look the same.
fn paused_now(settings: &Value, any_on: bool, by_button: bool) -> Option<bool> {
    match settings["history"]["paused"].as_bool() {
        Some(true) if any_on => Some(false),
        None if settings.as_object().is_some_and(|s| !s.is_empty()) && (any_on || by_button) => Some(!any_on),
        _ => None,
    }
}

fn show_earlier(settings: &Value) -> bool {
    settings["history"]["show_earlier"].as_bool().unwrap_or(true)
}

/// Changes whenever a character's file does, or its pictures (a run's comes a moment after its line), or the folder
/// goes away or comes back.
fn stamp(place: &Place, there: bool, uid: &str) -> String {
    let of = |s: &Store| format!("{} {}", changed(s.path(uid)), changed(s.pictures_dir(uid)));
    let main = if there { of(place.main()) } else { "away".into() };
    format!("{uid} {} {main} {}", place.main().dir().display(), of(place.waiting()))
}

/// A file's length and when it was last written.
fn changed(p: Option<PathBuf>) -> String {
    let meta = p.and_then(|p| std::fs::metadata(p).ok());
    let at = meta.as_ref().and_then(|m| m.modified().ok()).and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok());
    format!("{} {}", meta.map_or(0, |m| m.len()), at.map_or(0, |d| d.as_nanos()))
}

/// The list of runs the site has taken.
fn sent_runs(data: &Path) -> PathBuf {
    data.join("logs").join("sent_runs.json")
}

/// The same for the whole page: whose record it shows, which runs the site has, whether aLogs is off, and how long runs are
/// kept (which can go back to always by itself).
fn looks(data: &Path, settings: &Value, place: &Place, there: bool, uid: Option<&str>) -> String {
    let copy = settings["history"]["old"].as_array().map_or(String::new(), |l| json!(l).to_string());
    let days = keep_days(settings).unwrap_or(0.0);
    format!("{}{days} {copy}{}", if paused(settings) { "off " } else { "" }, uid.map_or(String::new(), |u| format!("{} {}", stamp(place, there, u), changed(Some(sent_runs(data)))))) + &site::sign_ins(data)
}

/// When this character's newest run began. The time of its file says nothing about that: the runs of older files and those
/// from the site are written to it too. It is read again only when it has changed, because the page asks every two seconds.
fn last_run(store: &Store, uid: &str) -> Option<f64> {
    static SEEN: LazyLock<Mutex<HashMap<PathBuf, (String, Option<f64>)>>> = LazyLock::new(Default::default);
    let path = store.path(uid)?;
    let is = changed(Some(path.clone()));
    let seen = SEEN.lock().unwrap_or_else(|e| e.into_inner()).get(&path).filter(|(was, _)| *was == is).map(|(_, at)| *at);
    if let Some(at) = seen {
        return at;
    }
    let at = store.load(uid).ok()?.runs.iter().map(|r| r.at).max_by(f64::total_cmp);
    SEEN.lock().unwrap_or_else(|e| e.into_inner()).insert(path, (is, at));
    at
}

/// The characters with a record and the one being played, and the one to show: the one asked for, else the one being
/// played, else the one that played last.
fn whose(place: &Place, there: bool, asked: Option<&str>, playing: Option<String>) -> (Vec<String>, Option<String>) {
    let mut uids = place.characters(there);
    if let Some(p) = playing.clone().filter(|p| place.main().path(p).is_some() && !uids.contains(p)) {
        uids.push(p);
    }
    let last = |u: &str| [Some(place.waiting()), there.then_some(place.main())].into_iter().flatten().filter_map(|s| last_run(s, u)).fold(f64::MIN, f64::max);
    let uid = asked.filter(|a| uids.iter().any(|u| u == a)).map(str::to_string).or(playing.filter(|p| uids.contains(p))).or_else(|| uids.iter().max_by(|a, b| last(a).total_cmp(&last(b))).cloned());
    (uids, uid)
}

/// The runs the site has taken, by the run's id here, each with its page there. What sends writes that list
/// (`logs/sent_runs.json`); nothing of the record is ever told the other way.
fn on_the_site(data: &Path, uid: &str, runs: &[alogs_history::Run]) -> HashMap<String, Option<String>> {
    let list: Value = std::fs::read(sent_runs(data)).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
    // (by how far apart the two times are: of two sent runs only the nearer one can be this run)
    let mut out: HashMap<String, (f64, Option<String>)> = HashMap::new();
    for s in list["runs"].as_array().into_iter().flatten() {
        let theirs = s["gameUid"].as_str().map(str::to_string).or_else(|| s["gameUid"].as_i64().map(|n| n.to_string()));
        if theirs.as_deref() != Some(uid) {
            continue;
        }
        let at = s["at"].as_f64();
        let run = match s["kind"].as_str() {
            Some("interlink_run") => {
                let id = s["clientRunId"].as_str().map(alogs_history::import::fight_id);
                // (its bar was lost and found: what was sent has the id of the attempt's last fight, begun in the middle)
                let within = |r: &&Run| r.kind == INTERLINK && at.is_some_and(|at| r.at <= at && r.ended.is_some_and(|e| at <= e));
                runs.iter().find(|r| id.as_ref() == Some(&r.id)).map(|r| (r, 0.0)).or_else(|| runs.iter().find(within).map(|r| (r, 1.0)))
            }
            // a Holo Battle Sim win has no id of its own before it is sent: it goes by its time, soon after the end
            Some("sim_run") => at.and_then(|at| {
                let after = |r: &Run| at - r.ended.unwrap_or(f64::MIN);
                let same_time = |r: &&Run| s["timeS"].as_f64().zip(r.time_s).is_none_or(|(a, b)| (a - b).abs() < 0.021);
                runs.iter().filter(|r| r.kind == SIM && r.result == Some(Outcome::Cleared)).filter(same_time).map(|r| (r, after(r))).filter(|(_, a)| (-5.0..SENT_WITHIN_S).contains(a)).min_by(|a, b| a.1.abs().total_cmp(&b.1.abs()))
            }),
            _ => None,
        };
        if let Some((run, apart)) = run.filter(|(r, apart)| out.get(&r.id).is_none_or(|(known, _)| apart.abs() <= *known)) {
            out.insert(run.id.clone(), (apart.abs(), s["link"].as_str().filter(|l| fine(l)).map(str::to_string)));
        }
    }
    out.into_iter().map(|(id, (_, link))| (id, link)).collect()
}

/// A page of the site and nothing else.
fn fine(link: &str) -> bool {
    link.starts_with(SITE) && link.len() <= 300 && link.chars().all(|c| c.is_ascii_alphanumeric() || "/:.?&=_-".contains(c))
}

/// Everything known of a character. A folder that stops answering in the middle counts as gone.
fn read(place: &Place, there: bool, uid: &str) -> Result<(Loaded, bool), String> {
    if place.is_chosen() && there {
        let (p, u) = (place.clone(), uid.to_string());
        if let Some(l) = within(ANSWERS * 4, move || p.load(&u, true)) {
            return l.map(|l| (l, true)).map_err(|e| e.to_string());
        }
    }
    let there = there && !place.is_chosen();
    place.load(uid, there).map(|l| (l, there)).map_err(|e| e.to_string())
}

/// `limit`: how many rows the page draws. The ones after them come with what the days' counts need only.
fn page_of(data: &Path, place: &Place, there: bool, settings: &Value, asked: Option<&str>, playing: Option<String>, filter: &Filter, limit: usize) -> Result<Value, String> {
    let choice = choice(settings);
    let (uids, uid) = whose(place, there, asked, playing);
    // the stamp from before the read: a line written meanwhile shows with the next look
    let stamp = looks(data, settings, place, there, uid.as_deref());
    // (a file that can't be read: the page says so, with its options and the other characters still there)
    let (loaded, still, error) = match uid.as_deref().map(|u| read(place, there, u)) {
        Some(Ok((l, there))) => (l, there, None),
        Some(Err(e)) => (Loaded::default(), there, Some(e)),
        None => (Loaded::default(), there, None),
    };
    // (it stopped answering, or can't be read: the next look asks again)
    let stamp = if error.is_some() || there != still { String::new() } else { stamp };
    let there = still;
    let of_kind = |id: &str| loaded.runs.iter().filter(|r| r.kind == id).count();
    let kinds: Vec<Value> = KINDS
        .iter()
        .filter(|k| k.state != State::Hidden)
        .map(|k| json!({ "id": k.id, "name": k.name, "read": k.state == State::Recorded, "on": choice.shows(k.id), "runs": of_kind(k.id) }))
        .collect();
    let (runs, earlier) = (loaded.runs.len(), loaded.runs.iter().filter(|r| r.earlier).count());
    let from_site = loaded.runs.iter().filter(|r| r.from_site).count();
    let sent = uid.as_deref().map(|u| on_the_site(data, u, &loaded.runs)).unwrap_or_default();
    let list = stats::shown(loaded.runs, &choice, show_earlier(settings));
    let shown = list.len();
    let list = stats::page(list, filter);
    // the small copies kept with the runs; the pictures in logs/ come and go
    let mut pictures: HashMap<String, PathBuf> = HashMap::new();
    for store in [Some(place.waiting()), there.then_some(place.main())].into_iter().flatten() {
        if let Some((names, dir)) = uid.as_deref().and_then(|u| Some((store.pictures(u), store.pictures_dir(u)?))) {
            pictures.extend(names.into_keys().map(|n| (n.clone(), dir.join(format!("{n}.jpg")))));
        }
    }
    let mut faces: HashMap<&str, Option<PathBuf>> = HashMap::new();
    let rows: Vec<Value> = list
        .rows
        .iter()
        .enumerate()
        .map(|(n, row)| {
            if n >= limit {
                return json!({ "id": row.run.id, "at": row.run.at, "result": row.run.result });
            }
            let mut v = json!(row);
            v["picture"] = json!(pictures.get(&Page::Result.stem(&row.run.id)));
            v["battle_picture"] = json!(pictures.get(&Page::Battle.stem(&row.run.id)));
            v["sent"] = json!(sent.contains_key(&row.run.id));
            if let Some(face) = face(&row.run) {
                faces.entry(face).or_insert_with(|| boss_pictures::kept(data, face));
                v["face"] = json!(face);
            }
            v
        })
        .collect();
    let page = json!({ "totals": list.totals, "earlier": list.earlier, "bosses": list.bosses, "rows": rows });
    let parts: Vec<Value> = PARTS.iter().map(|p| json!({ "id": p, "on": choice.keeps(p) })).collect();
    Ok(json!({
        "on": choice.on, "paused": paused(settings), "show_earlier": show_earlier(settings), "keep_days": keep_days(settings).unwrap_or(0.0), "shared": there && others(place, settings), "kinds": kinds, "parts": parts, "uid": uid, "stamp": stamp,
        "characters": uids, "runs": runs, "shown": shown, "earlier_runs": earlier, "from_site": from_site, "newer": loaded.newer,
        "error": error, "folder": place.main().dir(), "chosen": place.is_chosen(), "there": there, "copies": copies(settings, place.main().dir()), "faces": faces, "page": page,
    }))
}

/// The picture that stands for a run: its boss, or the one its training ends with. A challenger has none.
fn face(run: &Run) -> Option<&'static str> {
    match run.kind.as_str() {
        INTERLINK => boss_pictures::of_boss(run.boss.id.as_deref()?),
        SIM => boss_pictures::of_training(run.boss.name.as_deref()?, run.difficulty.as_deref()?, run.at),
        _ => None,
    }
}

/// One such picture the list has a letter for, by its name. The page asks for each only while it is open, one after
/// the other, and stops at an error (no internet) for a while.
#[tauri::command(async)]
pub fn history_boss_picture(name: String) -> Result<Option<PathBuf>, String> {
    boss_pictures::get(&crate::data_dir(), &name)
}

/// What waits for a folder that is there goes to it now, once at a time (the meter does it too, while it writes).
fn carry(place: &Place) {
    static BUSY: AtomicBool = AtomicBool::new(false);
    // (a picture can wait on its own, its run gone ahead)
    let pictures = std::fs::read_dir(place.waiting().dir().join("pictures")).is_ok_and(|mut d| d.next().is_some());
    if (place.waits() || pictures) && !BUSY.swap(true, Ordering::SeqCst) {
        let place = place.clone();
        std::thread::spawn(move || {
            let _ = place.carry();
            BUSY.store(false, Ordering::SeqCst);
        });
    }
}

/// Everything the page shows. Read fresh each time: the file is the meter's.
#[tauri::command(async)]
pub fn history_view(app: AppHandle, uid: Option<String>, filter: Filter, limit: usize) -> Result<Value, String> {
    // (never "nothing yet" while the runs of older files are on their way)
    earlier_runs(&app, false);
    earlier_runs_wait(EARLIER_WAIT);
    let settings = settings_now()?;
    let place = place_of(&settings);
    let there = reach(&place);
    if there {
        carry(&place);
    }
    look_at_copies();
    for store in [Some(place.waiting()), there.then_some(place.main())].into_iter().flatten() {
        let pictures = store.dir().join("pictures");
        if pictures.is_dir() {
            let _ = app.asset_protocol_scope().allow_directory(&pictures, true); // the page may show the small pictures
        }
    }
    let _ = app.asset_protocol_scope().allow_directory(boss_pictures::folder(&crate::data_dir()), false);
    let mut v = page_of(&crate::data_dir(), &place, there, &settings, uid.as_deref(), crate::accounts::playing(), &filter, limit)?;
    let named: Vec<Value> = v["characters"].as_array().into_iter().flatten().filter_map(Value::as_str).map(|u| json!({ "uid": u, "name": crate::accounts::name_of(u) })).collect();
    v["characters"] = json!(named);
    v["site"] = site::state(&crate::data_dir(), &settings);
    Ok(v)
}

/// A cheap look at whether the open page is still right: the character it would show, and its file.
#[tauri::command(async)]
pub fn history_stamp(uid: Option<String>) -> Result<String, String> {
    let settings = settings_now()?;
    let place = place_of(&settings);
    let there = reach(&place);
    Ok(looks(&crate::data_dir(), &settings, &place, there, whose(&place, there, uid.as_deref(), crate::accounts::playing()).1.as_deref()))
}

/// How much room it all takes and what of, for the options: every character's.
#[tauri::command(async)]
pub fn history_space() -> Result<Value, String> {
    let place = place_of(&settings_now()?);
    let there = reach(&place);
    let used = move || {
        let mut u = if there { place.main().usage() } else { Default::default() };
        let late = place.waiting().usage();
        (u.runs, u.all) = (u.runs + late.runs, u.all + late.all);
        (u.result_pictures, u.battle_pictures, u.mates) = (u.result_pictures + late.result_pictures, u.battle_pictures + late.battle_pictures, u.mates + late.mates);
        for (kind, n) in late.kinds {
            *u.kinds.entry(kind).or_default() += n;
        }
        u
    };
    let u = within(Duration::from_secs(30), used).ok_or("the folder doesn't answer")?;
    let own = u.all.saturating_sub(u.result_pictures + u.battle_pictures + u.mates);
    Ok(json!({ "runs": u.runs, "all": u.all, "kinds": u.kinds, "own": own, "parts": { "result_picture": u.result_pictures, "battle_picture": u.battle_pictures, "mates": u.mates } }))
}

/// Writes one setting and looks whether it is there. An error when it couldn't be saved: a player who turned the record
/// off must not believe it when it still goes on.
fn save(at: &str, want: Value) -> Result<(), String> {
    settings_now()?; // (what can't be read mustn't be written anew)
    let written = crate::write_setting(at, want.clone()).is_ok();
    if written && crate::read_settings().pointer(at) == Some(&want) { Ok(()) } else { Err(alogs_i18n::t("history.not_saved")) }
}

/// Several of the record's own settings in one write; the others stay as they are.
fn save_own(own: Value) -> Result<(), String> {
    settings_now()?;
    let own = own.as_object().cloned().unwrap_or_default();
    let written = crate::write_settings_at("/history", own.clone().into_iter().collect()).is_ok();
    let now = crate::read_settings();
    if written && own.iter().all(|(k, v)| now["history"].get(k) == Some(v)) { Ok(()) } else { Err(alogs_i18n::t("history.not_saved")) }
}

/// The page's switches: a kind's, a part's, `earlier` for the earlier runs, or all of it without a name.
#[tauri::command(async)]
pub fn history_switch(app: AppHandle, what: Option<String>, on: bool) -> Result<(), String> {
    switch(what.clone(), on)?;
    if what.is_none() && on {
        earlier_runs(&app, true); // (off, nothing was taken over)
    }
    Ok(())
}

fn switch(what: Option<String>, on: bool) -> Result<(), String> {
    let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
    let choice = choice(&settings_now()?);
    let with = |mut list: Vec<String>, id: &str| {
        list.retain(|k| k != id);
        if !on {
            list.push(id.to_string());
        }
        json!(list)
    };
    match what.as_deref() {
        None => save("/history/enabled", json!(on)),
        Some("earlier") => save("/history/show_earlier", json!(on)),
        Some(id) if alogs_history::kind(id).is_some() => save("/history/off", with(choice.off, id)),
        Some(id) if PARTS.contains(&id) => save("/history/without", with(choice.without, id)),
        Some(_) => Ok(()),
    }
}

/// The page saves all settings at once from its own copy: the record's are only changed in here, so they stay as the
/// file has them (a folder that was just chosen must never be undone by a page that hadn't heard of it).
pub fn keep_own(settings: &mut Value, file: &Value) {
    if let (Some(s), Some(own)) = (settings.as_object_mut(), file.get("history")) {
        s.insert("history".into(), own.clone());
    }
}

/// One at a time: taking something out of the record, and putting back whole runs that were read a moment before.
static EDITS: Mutex<()> = Mutex::new(());

/// Deletes one run and its pictures, for good.
#[tauri::command(async)]
pub fn history_delete(uid: String, id: String) -> Result<(), String> {
    let _one = EDITS.lock().unwrap_or_else(|e| e.into_inner());
    let place = place_of(&settings_now()?);
    let there = reach(&place);
    place.delete(&uid, &[id], there).map_err(|e| e.to_string())
}

fn delete_all(place: &Place, uid: Option<&str>) -> std::io::Result<()> {
    let uids = uid.map_or_else(|| place.characters(true), |u| vec![u.to_string()]);
    uids.iter().try_for_each(|u| place.delete_all(u))
}

/// Deletes every run of a character, or with none given of all of them, for good.
#[tauri::command(async)]
pub fn history_delete_all(uid: Option<String>) -> Result<(), String> {
    let _one = EDITS.lock().unwrap_or_else(|e| e.into_inner());
    delete_all(&usable(&settings_now()?)?, uid.as_deref()).map_err(|e| e.to_string())
}

/// How many days runs are kept (`history.keep_days`), None: always.
fn keep_days(settings: &Value) -> Option<f64> {
    settings["history"]["keep_days"].as_f64().filter(|d| *d >= 1.0)
}

/// Runs from before this time aren't kept.
fn kept_since(settings: &Value) -> Option<f64> {
    keep_days(settings).map(|d| now() - d * DAY_S)
}
const DAY_S: f64 = 86400.0;

/// How many runs would go now if they were kept for this many days.
#[tauri::command(async)]
pub fn history_older(days: f64) -> Result<usize, String> {
    let settings = settings_now()?;
    older(&usable(&settings)?, &settings, days)
}

fn older(place: &Place, settings: &Value, days: f64) -> Result<usize, String> {
    if others(place, settings) {
        return Err(alogs_i18n::t("history.set.old.shared"));
    }
    place.older(now() - days.max(1.0) * DAY_S).map_err(|e| e.to_string())
}

/// The player chose how long runs are kept (0: always), and what is older goes at once: `told` runs, as the question said.
/// When it is more by now, nothing is done, and the answer is their number.
#[tauri::command(async)]
pub fn history_keep_days(days: f64, told: usize) -> Result<usize, String> {
    let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
    if days >= 1.0 {
        let settings = settings_now()?;
        let more = older(&usable(&settings)?, &settings, days)?;
        if more > told {
            return Ok(more);
        }
    }
    let at = now(); // (the player has seen what goes by this clock)
    save_own(json!({ "keep_days": days, "keep_looked": at, "keep_wait": 0, "keep_sure": at }))?;
    drop_older(&crate::data_dir(), &settings_now()?, at).map(|()| 0)
}

/// Does another aLogs keep its runs in the folder too, or could it? Nothing is deleted there by itself: its player was never
/// asked.
/// (aLogs' own folder has a mark only when another one has chosen it.)
fn others(place: &Place, settings: &Value) -> bool {
    place::shared(place.main().dir(), here(settings)).unwrap_or(place.is_chosen())
}

/// `at`: the time their age counts from.
fn drop_older(data: &Path, settings: &Value, at: f64) -> Result<(), String> {
    let Some(days) = keep_days(settings) else { return Ok(()) };
    let place = place_in(data, settings);
    if !reach(&place) {
        return Err(away(&place));
    }
    if others(&place, settings) {
        return Err(alogs_i18n::t("history.set.old.shared"));
    }
    let _edits = EDITS.lock().unwrap_or_else(|e| e.into_inner());
    place.drop_older(at - days * DAY_S).map(drop).map_err(|e| e.to_string())
}

/// How often it is looked for runs that have become too old, and how long after aLogs' start for the first time: a clock that
/// doesn't run while the PC is off has been set right by then.
const OLDER_EVERY: Duration = Duration::from_secs(3600);
const OLDER_FIRST: Duration = Duration::from_secs(300);
/// A clock that is off by less isn't wrong enough to matter, like one with the time of another time zone.
const OFF_S: f64 = DAY_S;
/// One that has gone back since the last look, or further ahead than this, may be wrong. (Or the PC was off for a while.)
const JUMP_S: f64 = 3.0 * DAY_S;
/// For so long it isn't believed then: time to set it right, which counts as a jump too.
const WAIT_S: f64 = 2.0 * DAY_S;

/// The time that it is for sure, for what is deleted by its age, and what is to be noted about the clock. After a jump ahead
/// that is the time of the last look: it is over, however long the PC was off. `ran`: how long the PC has been running since
/// that look, if this aLogs made it itself. What the clock went ahead beyond that, it was set: a last look that was in doubt
/// says nothing then, and the time of waiting isn't shortened by it.
fn sure_time(history: &Value, now: f64, ran: Option<f64>) -> (f64, Value) {
    let of = |key: &str| history[key].as_f64().unwrap_or(0.0);
    let (last, mut wait, mut sure) = (of("keep_looked"), of("keep_wait"), of("keep_sure"));
    let (set, doubted) = (ran.map_or(0.0, |r| now - last - r), last < wait);
    if set > OFF_S || !(-OFF_S..JUMP_S).contains(&(now - last)) {
        if now > last && !(doubted && set > OFF_S) {
            sure = last;
        }
        wait = now + WAIT_S;
    } else if doubted {
        wait += set.max(0.0);
    }
    let sure = if now >= wait { now } else { sure.min(now) };
    (sure, json!({ "keep_looked": now, "keep_wait": wait, "keep_sure": sure }))
}

/// How long the PC has been running, sleep and hibernation included. Nobody can set that.
fn running() -> f64 {
    unsafe { windows_sys::Win32::System::SystemInformation::GetTickCount64() as f64 / 1000.0 }
}

/// Takes out what has become too old. False: this look isn't noted.
fn look_for_older(data: &Path, settings: &Value, now: f64, ran: Option<f64>, save: &dyn Fn(Value) -> Result<(), String>) -> bool {
    if keep_days(settings).is_none() {
        return false;
    }
    let place = place_in(data, settings);
    // (another aLogs has come into the folder since the days were chosen: the page says "Always" again then)
    if reach(&place) && place::shared(place.main().dir(), here(settings)).is_ok_and(|s| s) {
        let _ = save(json!({ "keep_days": 0 }));
        return false;
    }
    let (sure, noted) = sure_time(&settings["history"], now, ran);
    if save(noted).is_err() {
        return false;
    }
    let _ = drop_older(data, settings, sure);
    true
}

/// While aLogs runs.
fn drop_older_now_and_then() -> ! {
    // (its own last look: the clock's time, and how long the PC had been running)
    let mut own: Option<(f64, f64)> = None;
    std::thread::sleep(OLDER_FIRST);
    loop {
        {
            let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
            if let Ok(settings) = settings_now() {
                let (at, up) = (now(), running());
                let last = settings["history"]["keep_looked"].as_f64().unwrap_or(0.0);
                let ran = own.filter(|o| (o.0 - last).abs() < 1.0).map(|o| up - o.1);
                if look_for_older(&crate::data_dir(), &settings, at, ran, &save_own) {
                    own = Some((at, up));
                }
            }
        }
        std::thread::sleep(OLDER_EVERY);
    }
}

/// Takes a part (a picture, the team mates) out of every run that has it, for good.
#[tauri::command(async)]
pub fn history_delete_part(part: String) -> Result<(), String> {
    let _one = EDITS.lock().unwrap_or_else(|e| e.into_inner());
    usable(&settings_now()?)?.drop_part(&part).map_err(|e| e.to_string())
}

fn local(at: f64) -> String {
    chrono::DateTime::from_timestamp(at as i64, 0).map_or(String::new(), |t| t.with_timezone(&chrono::Local).format("%Y-%m-%d %H:%M:%S").to_string())
}

/// The runs the page has (whatever its filters) as a table, with the mark that tells Excel the text is UTF-8.
fn table(place: &Place, there: bool, settings: &Value, uid: &str) -> Result<(usize, String), String> {
    let runs = stats::shown(read(place, there, uid)?.0.runs, &choice(settings), show_earlier(settings));
    Ok((runs.len(), format!("\u{feff}{}", stats::csv(&runs, local))))
}

/// Asks where to, then writes the table there. None: the player closed the question.
#[tauri::command(async)]
pub fn history_export(uid: String) -> Result<Option<Value>, String> {
    let settings = settings_now()?;
    let place = place_of(&settings);
    let (runs, text) = table(&place, reach(&place), &settings, &uid)?;
    let name = format!("{} {}.csv", alogs_i18n::t("history.export.file"), &local(now())[..10]);
    let Some(path) = ask_where(&name) else { return Ok(None) };
    std::fs::write(&path, text).map_err(|e| e.to_string())?;
    Ok(Some(json!({ "runs": runs, "file": path.file_name().map(|n| n.to_string_lossy().into_owned()) })))
}

fn ask_where(name: &str) -> Option<PathBuf> {
    use windows::core::{PCWSTR, PWSTR};
    use windows::Win32::UI::Controls::Dialogs::{GetSaveFileNameW, OFN_HIDEREADONLY, OFN_NOCHANGEDIR, OFN_OVERWRITEPROMPT, OFN_PATHMUSTEXIST, OPENFILENAMEW};
    let wide = |t: &str| t.encode_utf16().chain([0]).collect::<Vec<u16>>();
    let (filter, title, ext) = (wide("CSV\0*.csv\0"), wide(&alogs_i18n::t("history.export")), wide("csv"));
    let mut file = wide(&name.replace(|c: char| "<>:\"/\\|?*".contains(c), "-"));
    file.resize(1024, 0);
    let mut ofn = OPENFILENAMEW {
        lStructSize: std::mem::size_of::<OPENFILENAMEW>() as u32,
        lpstrFilter: PCWSTR(filter.as_ptr()),
        lpstrFile: PWSTR(file.as_mut_ptr()),
        nMaxFile: file.len() as u32,
        lpstrTitle: PCWSTR(title.as_ptr()),
        lpstrDefExt: PCWSTR(ext.as_ptr()),
        Flags: OFN_OVERWRITEPROMPT | OFN_PATHMUSTEXIST | OFN_HIDEREADONLY | OFN_NOCHANGEDIR,
        ..Default::default()
    };
    if !unsafe { GetSaveFileNameW(&mut ofn) }.as_bool() {
        return None;
    }
    let len = file.iter().position(|&c| c == 0).unwrap_or(file.len());
    Some(PathBuf::from(String::from_utf16_lossy(&file[..len])))
}

#[tauri::command(async)]
pub fn history_open_folder() -> Result<(), String> {
    open(usable(&settings_now()?)?.main().dir()).map_err(|e| e.to_string())
}

fn open(dir: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(dir)?; // empty until the first run: open it anyway
    std::process::Command::new("explorer").arg(dir).spawn().map(|_| ())
}

/// Opens a run's page on the site in the browser, or without a run (or a link to it) the player's own runs there.
#[tauri::command(async)]
pub fn history_open_site(uid: Option<String>, id: Option<String>) -> Result<(), String> {
    use std::os::windows::process::CommandExt;
    let link = uid.zip(id).and_then(|(uid, id)| {
        let place = place_of(&settings_now().ok()?);
        let runs = read(&place, reach(&place), &uid).ok()?.0.runs;
        on_the_site(&crate::data_dir(), &uid, &runs).remove(&id)?
    });
    let page = link.unwrap_or_else(|| format!("{SITE}{OWN_RUNS}"));
    std::process::Command::new("rundll32").args(["url.dll,FileProtocolHandler", &page]).creation_flags(crate::NO_WINDOW).spawn().map(|_| ()).map_err(|e| e.to_string())
}

// ---------------------------------------------------------------- another folder

/// Windows' own window for picking a folder. None: closed without one.
fn ask_folder(title: &str) -> Result<Option<PathBuf>, String> {
    use windows::core::HSTRING;
    use windows::Win32::System::Com::{CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize, CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED};
    use windows::Win32::UI::Shell::{FileOpenDialog, IFileOpenDialog, FOS_FORCEFILESYSTEM, FOS_PICKFOLDERS, SIGDN_FILESYSPATH};
    use windows::Win32::UI::WindowsAndMessaging::GetForegroundWindow;
    let title = HSTRING::from(title);
    let pick = move || -> windows::core::Result<Option<PathBuf>> {
        unsafe {
            CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()?;
            let picked = (|| {
                let ask: IFileOpenDialog = CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER)?;
                ask.SetOptions(ask.GetOptions()? | FOS_PICKFOLDERS | FOS_FORCEFILESYSTEM)?;
                ask.SetTitle(&title)?;
                if ask.Show(Some(GetForegroundWindow())).is_err() {
                    return Ok(None); // (closed)
                }
                let name = ask.GetResult()?.GetDisplayName(SIGDN_FILESYSPATH)?;
                let path = PathBuf::from(String::from_utf16_lossy(name.as_wide()));
                CoTaskMemFree(Some(name.0 as *const _));
                Ok(Some(path))
            })();
            CoUninitialize();
            picked
        }
    };
    // (a thread of its own: the window needs COM set up its way)
    std::thread::spawn(pick).join().map_err(|_| "the window broke off".to_string())?.map_err(|e| e.message())
}

/// Lets the player pick a folder (`own`: it is aLogs' own) and says what using it would mean. Nothing changes yet.
#[tauri::command(async)]
pub fn history_pick_folder(own: bool) -> Result<Option<Value>, String> {
    let picked = if own { Some(Store::new(&crate::data_dir()).dir().to_path_buf()) } else { ask_folder(&alogs_i18n::t("history.folder.pick"))? };
    let Some(picked) = picked else { return Ok(None) };
    let settings = settings_now()?;
    let old = place_of(&settings);
    what_of(&old, reach(&old), &picked, &crate::data_dir(), here(&settings)).map(Some).map_err(failed)
}

fn is_dir(p: &Path) -> bool {
    fs::metadata(p).is_ok_and(|m| m.is_dir())
}

fn failed(e: std::io::Error) -> String {
    alogs_i18n::tf("history.move.failed", &[("error", &e)])
}

/// `place::overlap`, for as long as the folder in use answers. One on a network drive that hangs is asked once, and then
/// compared by its name: nothing is taken out of it then.
fn overlaps(there: bool) -> impl Fn(&Path, &Path) -> bool {
    let hangs = std::cell::Cell::new(false);
    move |a, b| {
        if there {
            return place::overlap(a, b);
        }
        let (x, y) = (a.to_path_buf(), b.to_path_buf());
        let answer = if hangs.get() { None } else { within(ANSWERS, move || place::overlap(&x, &y)) };
        hangs.set(answer.is_none());
        answer.unwrap_or_else(|| place::overlap_by_name(a, b))
    }
}

fn what_of(old: &Place, there: bool, picked: &Path, data: &Path, who: &str) -> std::io::Result<Value> {
    let overlap = overlaps(there);
    let same = |a: &Path, b: &Path| overlap(a, b) && a.components().count() == b.components().count();
    let home = Store::new(data);
    // (the folder of aLogs' own files stands for the one in it, which is gone once all of it was moved away)
    let picked = if same(picked, data) { home.dir() } else { picked };
    let (dir, now) = (place::folder_for(picked)?, old.main().dir());
    // picked again itself (also by another name), or the folder it is in: nothing to change. Unless something else is
    // there now, which can be used from now on.
    let again = same(&dir, now) || same(picked, now);
    if there && (again || is_dir(&dir) && place::another(&dir, now).is_err_and(|e| place::is_same(&e))) {
        return Ok(json!({ "dir": now, "same": true }));
    }
    // aLogs' own folder is always a choice, also from inside; any other one mustn't lie in the record's or around it.
    // (picked again where only its mark is gone: itself, by the name it has, whatever else is in it)
    let dir = if same(picked, home.dir()) { home.dir().to_path_buf() } else if again { now.to_path_buf() } else { dir };
    let inside = (overlap(&dir, now) && !again) || (dir != home.dir() && overlap(&dir, data));
    let runs = |s: &Store| s.characters().iter().filter_map(|u| s.load(u).ok()).map(|l| l.runs.len()).sum::<usize>();
    Ok(json!({ "dir": dir, "from": now, "same": false, "inside": inside, "there": there, "holds": runs(&Store::at(dir.clone())), "has": place::holds_records(&dir)?, "runs": if there { runs(old.main()) } else { 0 },
        "shared": there && old.is_chosen() && place::shared(now, who)? }))
}

#[derive(Default)]
struct Moving {
    done: usize,
    of: usize,
    step: &'static str,
    stop: bool,
}
static MOVING: Mutex<Option<Moving>> = Mutex::new(None);

fn moving<T>(with: impl FnOnce(&mut Option<Moving>) -> T) -> T {
    with(&mut MOVING.lock().unwrap_or_else(|e| e.into_inner()))
}

/// How far a move is: `copy` (it can be stopped) or `remove`. None: none is going on.
#[tauri::command]
pub fn history_moving() -> Option<Value> {
    moving(|m| m.as_ref().map(|m| json!({ "done": m.done, "of": m.of, "step": m.step })))
}

#[tauri::command]
pub fn history_move_stop() {
    moving(|m| if let Some(m) = m { m.stop = true });
}

/// Uses another folder from now on. With `take` what is in the old one goes there: copied, compared, and only then
/// taken away from the old one. The answer is `moved`, `stopped` (everything is as it was), `left` (the new folder is in
/// use, and something stays in the old one because it couldn't be proven or taken away: the tab says so, and the player
/// decides), or `shared` (another aLogs uses the old folder too: this one has a copy now, and there everything stays).
/// Nothing is ever taken away later than in here.
#[tauri::command(async)]
pub fn history_move(dir: PathBuf, take: bool) -> Result<&'static str, String> {
    let busy = moving(|m| m.is_some() || { *m = Some(Moving { step: "copy", ..Moving::default() }); false });
    if busy {
        return Err(alogs_i18n::t("history.move.busy"));
    }
    let done = change_folder(&crate::data_dir(), &dir, take, &settings_now, &save_own, METER_HEARS);
    moving(|m| *m = None);
    done
}

/// (`settings`, and `save` for some of the `history` part: the settings file, or a test's)
fn change_folder(data: &Path, dir: &Path, take: bool, settings: &dyn Fn() -> Result<Value, String>, save: &dyn Fn(Value) -> Result<(), String>, hears: Duration) -> Result<&'static str, String> {
    let go = |done, of| {
        moving(|m| m.as_mut().is_none_or(|m| {
            (m.done, m.of) = (done, of);
            !m.stop
        }))
    };
    move_while(data, dir, take, settings, save, hears, &go)
}

/// (`go` hears how far the copy is, and says whether to go on)
fn move_while(data: &Path, dir: &Path, take: bool, settings: &dyn Fn() -> Result<Value, String>, save: &dyn Fn(Value) -> Result<(), String>, hears: Duration, go: &dyn Fn(usize, usize) -> bool) -> Result<&'static str, String> {
    let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
    let before = settings()?;
    let old = place_in(data, &before);
    let (to, own) = (Store::at(dir.to_path_buf()), Store::new(data));
    let home = dir == own.dir();
    let there = reach(&old);
    // (the same path, where something else is now: that is used from now on)
    let again = !there && dir == old.main().dir();
    if overlaps(there)(old.main().dir(), dir) && !again {
        return Err(alogs_i18n::t("history.move.inside"));
    }
    if take && !there {
        return Err(away(&old));
    }
    // (what came late to an earlier folder, as at a start)
    let earlier = if there { joined(&before, &old) } else { lefts(&before) };
    let made = fs::metadata(dir).is_err();
    fs::create_dir_all(dir).map_err(failed)?;
    // it must be another place than those in use: names can't say that, so it is tried out before anything is written
    // (with a file in the new one: the old one may be full or write-protected, which is why it is moved out of)
    for (other, needed) in [(old.main(), take), (old.waiting(), false), (&own, false)] {
        if other.dir() == dir || (other == old.main() && !there) || !is_dir(other.dir()) {
            continue;
        }
        if let Some(e) = place::another(dir, other.dir()).err().filter(|e| needed || place::is_same(e)) {
            if made {
                let _ = fs::remove_dir(dir);
            }
            return Err(if place::is_same(&e) { alogs_i18n::t("history.move.inside") } else { failed(e) });
        }
    }
    // (asked only now: it has just answered, and one that doesn't looks like an empty one)
    let new = !place::holds_records_now(dir).map_err(failed)?;
    let who = Some(here(&before)).filter(|h| !h.is_empty()).map_or_else(place::new_id, str::to_string);
    let shared = take && old.is_chosen() && place::shared(old.main().dir(), &who).map_err(failed)?;
    let uses = if take && old.is_chosen() { place::uses(old.main().dir()).map_err(failed)? } else { 0 };
    if !home && here(&before).is_empty() {
        // (known before it is in the folder's mark: broken off in between, it would look like another aLogs' there)
        save(json!({ "here": who })).inspect_err(|_| if made { let _ = fs::remove_dir(dir); })?;
    }
    let id = if home { String::new() } else { place::prepare(dir, &who).map_err(failed)? };
    // (what another aLogs wrote into it meanwhile is not ours to take away)
    let undo = || if new && !place::shared(dir, &who).unwrap_or(true) { place::undo_copy(&to) } else if !home { let _ = place::leave(dir, &who); };
    // (the earlier folders are kept in mind, unless they are in use again)
    let was = before["history"]["dir_id"].as_str().unwrap_or("").to_string();
    let used = |l: &Left| (l.dir == *dir && l.id == id) || (l.dir == *old.main().dir() && l.id == was);
    // (a copy the new folder lies in, or the other way round, is never told of again: who deletes it would take the runs
    // along. Settled here, where the new one has just answered; one that doesn't answer counts as such)
    let around = |l: &Left| {
        let (a, b) = (l.dir.clone(), dir.to_path_buf());
        within(ANSWERS, move || place::overlap(&a, &b)) != Some(false)
    };
    let quiet = |l: Left| if l.copy == Copy::Whole && around(&l) { Left { copy: Copy::None, ..l } } else { l };
    let earlier: Vec<Left> = earlier.into_iter().filter(|l| !used(l)).map(quiet).filter(Left::open).collect();
    let with = |l: Option<Left>| json!(earlier.iter().cloned().chain(l).collect::<Vec<_>>());
    // (the number of days was chosen, and asked about, for the folder of before: what this one held already doesn't go for it)
    let ask_again = !new && keep_days(&before).is_some();
    let change = |old: Value| {
        let dir = if home { json!("") } else { json!(dir) };
        let mut own = json!({ "dir": dir, "dir_id": id, "here": who, "old": old });
        if ask_again {
            own["keep_days"] = json!(0);
        }
        save(own)
    };
    // the folder that isn't used any more, and stays
    let leave = || if old.is_chosen() && there { let _ = place::leave(old.main().dir(), &who); };
    if !take {
        // (the runs of before are left behind: so are those that hadn't come over from the folders before that)
        let behind: Vec<Left> = earlier.iter().filter(|l| l.copy != Copy::None).map(|l| Left { late: false, ..l.clone() }).collect();
        change(json!(behind)).inspect_err(|_| undo())?;
        if there {
            let _ = place::bring_deleted(old.main(), &to); // (what was deleted stays so, also when the runs are got anew)
        }
        leave();
        return Ok("moved");
    }
    // (a full folder refuses what waits on this PC: that goes to the new one then)
    let _ = old.carry();
    let from = old.main();
    let mut before = place::Copied::new();
    let copied = place::copy(from, &to, go);
    let gone = || std::io::Error::new(std::io::ErrorKind::NotFound, "the old folder doesn't answer any more");
    if let Err(e) = copied.and_then(|c| { before = c; if old.there() { Ok(()) } else { Err(gone()) } }) {
        undo();
        return if e.kind() == std::io::ErrorKind::Interrupted { Ok("stopped") } else { Err(failed(e)) };
    }
    moving(|m| if let Some(m) = m { m.step = "remove" });
    // (the copy counts as left until it is gone, and as wanted until all came over: aLogs can be closed at any moment)
    let none = !old.is_chosen() && fs::metadata(from.dir()).is_err(); // (nothing was ever kept there)
    let left = |late: bool, copy: Copy| Left { dir: from.dir().to_path_buf(), id: was.clone(), late, copy, until: None, uses, left: Some(now() + hears.as_secs_f64()) };
    // (what the other aLogs records there from now on is its own)
    let until = Some(now() + hears.as_secs_f64());
    let left_to_others = || Left { until, ..left(true, Copy::None) };
    change(with(Some(if shared { left_to_others() } else { left(true, if none { Copy::None } else { Copy::Missing }) }))).inspect_err(|_| undo())?;
    std::thread::sleep(hears);
    // what was on its way there meanwhile; and another aLogs can have begun to use it
    let late = place::bring_late(from, &to, Some(&before));
    if let Ok(now) = settings() {
        let _ = place_in(data, &now).carry();
    }
    let others = if old.is_chosen() { place::shared(from.dir(), &who) } else { Ok(false) };
    if shared || matches!(others, Ok(true)) {
        // (a meter that heard of it late can still write a line there: the next start looks once)
        let _ = save(json!({ "old": with(Some(left_to_others())) }));
        leave();
        return Ok("shared");
    }
    let mut safe = late.is_ok() && others.is_ok() && old.there();
    if !none && !(safe && place::remove_copied(from, &to, &mut before).unwrap_or(false)) {
        // (what kept it from being emptied can be a run that came at the last moment: a copy has nothing that is only there)
        safe = safe && place::bring_late(from, &to, Some(&before)).is_ok() && old.there();
        let _ = save(json!({ "old": with(Some(left(true, if !safe { Copy::Missing } else if place::holds_another(from.dir()) { Copy::None } else { Copy::Whole }))) }));
        leave();
        return Ok("left");
    }
    // (into aLogs' own folder a line can still come, which the next start looks for: into another one only with its mark)
    let _ = save(json!({ "old": with((!old.is_chosen()).then(|| left(true, Copy::None))) }));
    Ok("moved")
}

/// What is in an old folder still, as far as the player should know.
#[derive(Clone, Copy, PartialEq, Debug, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
enum Copy {
    /// Nothing, or it is another aLogs' too.
    None,
    /// A copy of runs that are all in the new one.
    Whole,
    /// Runs that may be nowhere else.
    Missing,
}

/// A folder that was moved out of (`history.old`), until nothing about it is open any more.
#[derive(Clone, PartialEq, Debug, serde::Serialize, serde::Deserialize)]
struct Left {
    dir: PathBuf,
    /// Its own, in its mark. aLogs' own folder has none.
    id: String,
    /// What came late is still to be copied, once.
    late: bool,
    copy: Copy,
    /// Another aLogs goes on using it: only runs from before this time (s) are this one's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    until: Option<f64>,
    /// How often an aLogs had begun to use it when this one moved out, and when that was (s).
    #[serde(default)]
    uses: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    left: Option<f64>,
}

impl Left {
    /// Has another aLogs used it since, or may it have? What is there now needn't be this one's then, nor what was deleted.
    fn others_since(&self, who: &str) -> bool {
        self.until.is_some() || !place::uses(&self.dir).is_ok_and(|n| n == self.uses) || place::shared(&self.dir, who).unwrap_or(true)
    }

    /// Is there still a copy, and nothing but that? Not once it is gone, another aLogs keeps its runs there, or a folder in it
    /// has some too. A folder that doesn't answer is what it was; one that answers but whose inside takes too long isn't.
    fn only_a_copy(&self, who: &str) -> bool {
        let (left, who) = (self.clone(), who.to_string());
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let _ = tx.send(copy_is_gone(&left.dir) || (is_dir(&left.dir) && left.others_since(&who)));
            let _ = tx.send(is_dir(&left.dir) && place::holds_another(&left.dir));
        });
        match rx.recv_timeout(ANSWERS) {
            Ok(false) => !rx.recv_timeout(ANSWERS).unwrap_or(true),
            Ok(true) => false,
            Err(_) => true,
        }
    }

    /// Is there still something to do or to say about it?
    fn open(&self) -> bool {
        self.late || self.copy != Copy::None
    }
}

fn lefts(settings: &Value) -> Vec<Left> {
    settings["history"]["old"].as_array().into_iter().flatten().filter_map(|l| serde_json::from_value(l.clone()).ok()).collect()
}

/// The copies the page tells of. Never one the folder in use lies in, or the other way round: who deletes it would take
/// the runs along. By the names alone: the disk isn't asked for a drawing (`change_folder` did, which knows other names).
fn copies(settings: &Value, now: &Path) -> Value {
    lefts(settings).iter().filter(|l| l.copy != Copy::None && !place::overlap_by_name(&l.dir, now)).map(|l| json!({ "folder": l.dir, "missing": l.copy == Copy::Missing })).collect()
}

/// Copies what came late to the folders moved out of, and says what is left of them. It takes nothing away: whatever is
/// there now is the player's.
fn joined(settings: &Value, now: &Place) -> Vec<Left> {
    let mut all = lefts(settings);
    for l in all.iter_mut().filter(|l| l.late) {
        // (None: it can't be reached, so later)
        if let Some(came) = late_runs(l, now, here(settings)) {
            let who = here(settings).to_string();
            let left = l.clone();
            let others = within(ANSWERS, move || left.others_since(&who)) != Some(false);
            l.late = false;
            // (it was empty, and now something is there again: the player hears of it. Never of one that had another aLogs'
            // runs: only some were looked at, and the rest is nowhere else)
            l.copy = if others { Copy::None } else if came > 0 || l.copy == Copy::Missing { Copy::Whole } else { l.copy };
        }
    }
    // (of runs that may be nowhere else only the player can say so: another stick can have the letter by now)
    for l in all.iter_mut().filter(|l| l.copy == Copy::Whole) {
        if !l.only_a_copy(here(settings)) {
            l.copy = Copy::None;
        }
    }
    all.retain(Left::open);
    all
}

fn late_runs(l: &Left, now: &Place, who: &str) -> Option<usize> {
    // (something else can be under that path by now, another stick for one: only the folder that was moved counts)
    let is = |dir: &Path| { let dir = dir.to_path_buf(); within(ANSWERS, move || place::id_of(&dir).ok().map(Option::unwrap_or_default))? };
    let id = is(&l.dir)?;
    if id != l.id {
        return if l.id.is_empty() { Some(0) } else { None };
    }
    if place::overlap(&l.dir, now.main().dir()) {
        return (l.copy != Copy::Missing).then_some(0); // (then nothing says that all of it is here)
    }
    let old = Store::at(l.dir.clone());
    let came = match l.until.or_else(|| l.others_since(who).then(|| l.left.unwrap_or_else(self::now))) {
        Some(t) => place::bring_late_until(&old, now.main(), t),
        // (the move broke off before its end: what was deleted meanwhile is deleted)
        None if l.copy == Copy::Missing => place::bring_late_and_deleted(&old, now.main()),
        None => place::bring_late(&old, now.main(), None),
    };
    let came = came.ok()?;
    (is(&l.dir)? == id).then_some(came) // (one that went away reads as an empty one)
}

/// Is the copy an earlier move left gone? Only a folder that answers, or whose place does, can say so.
fn copy_is_gone(dir: &Path) -> bool {
    (is_dir(dir) || dir.parent().is_some_and(is_dir)) && matches!(place::holds_records(dir), Ok(false))
}

/// Looks again whether what the page calls a copy is still nothing else, once a minute while it is open: another aLogs can
/// begin to use such a folder at any time, and the player may delete it.
fn look_at_copies() {
    static LAST: Mutex<Option<Instant>> = Mutex::new(None);
    let mut last = LAST.lock().unwrap_or_else(|e| e.into_inner());
    if last.is_some_and(|t| t.elapsed() < Duration::from_secs(60)) {
        return;
    }
    *last = Some(Instant::now());
    std::thread::spawn(|| {
        // (a move, or a switch, goes first)
        let (Ok(_one), Ok(settings)) = (ONE.try_lock(), settings_now()) else { return };
        let _ = still_copies(&settings, &save_own);
    });
}

fn still_copies(settings: &Value, save: &dyn Fn(Value) -> Result<(), String>) -> Result<(), String> {
    let mut all = lefts(settings);
    all.iter_mut().filter(|l| l.copy == Copy::Whole && !l.only_a_copy(here(settings))).for_each(|l| l.copy = Copy::None);
    all.retain(Left::open);
    if all == lefts(settings) { Ok(()) } else { save(json!({ "old": all })) }
}

/// The line about a copy that is still in an old folder: opens that folder, or puts the line away (also when it is no
/// copy any more).
#[tauri::command(async)]
pub fn history_copy(folder: PathBuf, open: bool) -> Result<(), String> {
    let settings = settings_now()?;
    let stays = |l: &Left| l.dir == folder && (l.copy == Copy::Missing || (l.copy == Copy::Whole && l.only_a_copy(here(&settings))));
    if open && lefts(&settings).iter().any(stays) {
        std::fs::read_dir(&folder).map_err(|e| e.to_string())?;
        return self::open(&folder).map_err(|e| e.to_string());
    }
    let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
    let mut all = lefts(&settings_now()?);
    all.iter_mut().filter(|l| l.dir == folder).for_each(|l| l.copy = Copy::None);
    all.retain(Left::open);
    save_own(json!({ "old": all }))
}

/// The runs aLogs has older files of are taken over by the meter's program in a way of its own (`--earlier-runs`:
/// alogs-meter's history.rs), so that they are there without the game. How it stands: is one at work, and when the last
/// one began.
static EARLIER: Mutex<(bool, Option<Instant>)> = Mutex::new((false, None));
/// The page waits this long for it (500 runs take under a second).
const EARLIER_WAIT: Duration = Duration::from_secs(4);
/// What couldn't be done (a folder that is away) is tried again this often while the page is looked at.
const EARLIER_AGAIN: Duration = Duration::from_secs(60);
/// No look takes this long: then something is wrong with it.
const EARLIER_MOST: Duration = Duration::from_secs(120);

fn earlier() -> std::sync::MutexGuard<'static, (bool, Option<Instant>)> {
    EARLIER.lock().unwrap_or_else(|e| e.into_inner())
}

/// Has them taken over when there is something to do, on a thread of its own. `now`: also right after the last try.
fn earlier_runs(app: &AppHandle, now: bool) {
    {
        let mut at = earlier();
        if at.0 || (!now && at.1.is_some_and(|t| t.elapsed() < EARLIER_AGAIN)) {
            return;
        }
        *at = (true, Some(Instant::now()));
    }
    let app = app.clone();
    std::thread::spawn(move || {
        if let Some(cmd) = to_do(&crate::data_dir()).then(|| crate::meter_command(&app)).flatten() {
            let _one = ONE.lock().unwrap_or_else(|e| e.into_inner()); // (no folder is changed meanwhile)
            take_over(cmd, &crate::data_dir());
        }
        earlier().0 = false;
    });
}

fn earlier_runs_wait(most: Duration) {
    let t0 = Instant::now();
    while earlier().0 && t0.elapsed() < most {
        std::thread::sleep(Duration::from_millis(20));
    }
}

fn to_do(data: &Path) -> bool {
    settings_now().is_ok_and(|s| choice(&s).records_any() && !paused(&s) && !alogs_history::import::still_to_take_over(data, &place_in(data, &s)).is_empty())
}

/// Runs the meter's program for it and waits for its end.
fn take_over(mut cmd: std::process::Command, data: &Path) {
    use std::os::windows::process::CommandExt;
    use windows_sys::Win32::System::Threading::BELOW_NORMAL_PRIORITY_CLASS;
    cmd.arg("--earlier-runs").env("ALOGS_DATA", data).creation_flags(crate::NO_WINDOW | BELOW_NORMAL_PRIORITY_CLASS);
    let Ok(mut child) = cmd.spawn() else { return };
    let t0 = Instant::now();
    while matches!(child.try_wait(), Ok(None)) {
        if t0.elapsed() > EARLIER_MOST {
            let _ = child.kill();
            let _ = child.wait();
            return;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// At the app's start: the runs of older files are taken over, what waited joins the rest, and so does what came to the
/// old folder after a move.
pub fn start(app: AppHandle) {
    earlier_runs(&app, true);
    std::thread::spawn(|| {
        at_the_start();
        drop_older_now_and_then();
    });
}

fn at_the_start() {
    earlier_runs_wait(EARLIER_MOST);
    // (settings that can't be read say nothing of the folder: nothing is carried then)
    let Ok(settings) = settings_now() else { return };
    let place = place_of(&settings);
    if !reach(&place) {
        return;
    }
    let _ = place.carry();
    // (a move the player begins meanwhile waits, or was first: then its folders count)
    let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
    let Ok(settings) = settings_now() else { return };
    let place = place_of(&settings);
    if !reach(&place) {
        return;
    }
    after_a_move(&settings, &place, &save_own);
}

fn after_a_move(settings: &Value, now: &Place, save: &dyn Fn(Value) -> Result<(), String>) {
    let (before, left) = (lefts(settings), joined(settings, now));
    if left != before {
        let _ = save(json!({ "old": left }));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dir(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("alogs-history-page-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    fn run(id: &str, kind: &str, at: f64, won: bool) -> Run {
        let mut r = Run::new(id.into(), kind, at);
        r.boss.name = Some(if kind == SIM { "A Training" } else { "A Boss" }.into());
        r.time_s = Some(at);
        r.end(at + 100.0, if won { Outcome::Cleared } else { Outcome::NotCleared }, None);
        r
    }

    #[test]
    fn runs_older_than_the_player_wants_go_and_only_those() {
        let (d, p) = filled("keep-days");
        let day = |n: f64| now() - n * DAY_S;
        p.main().put_all("100", &[run("i5", INTERLINK, day(31.0), true), run("i6", INTERLINK, day(29.0), true)]).unwrap();
        p.waiting().put("200", &run("i8", INTERLINK, day(40.0), true)).unwrap();
        let settings = |days: Value| json!({ "history": { "keep_days": days } });
        for always in [json!(null), json!(0), json!(-3), json!("30"), json!(0.5)] {
            drop_older(&d, &settings(always), now()).unwrap();
        }
        assert_eq!((p.load("100", true).unwrap().runs.len(), p.load("200", true).unwrap().runs.len()), (5, 2), "nothing goes unless it is asked for");
        drop_older(&d, &settings(json!(30)), now()).unwrap();
        assert_eq!(p.load("100", true).unwrap().runs.iter().map(|r| r.id.as_str()).collect::<Vec<_>>(), ["i6"]);
        assert!(p.load("200", true).unwrap().runs.is_empty());
        // a folder that is away: nothing happens, and it is said
        let away = json!({ "history": { "keep_days": 30, "dir": d.join("gone"), "dir_id": "x" } });
        assert!(drop_older(&d, &away, now()).is_err());
        let _ = std::fs::remove_dir_all(d);
    }

    /// Looks at these times, one after another (in days): the time that is sure each time. aLogs is started anew for each.
    fn sure_after(looks: &[f64]) -> Vec<f64> {
        sure_while(&looks.iter().map(|&at| (at, at, true)).collect::<Vec<_>>())
    }

    /// The same with what the clock says, the day it really is, and whether aLogs was started anew since the look before.
    fn sure_while(looks: &[(f64, f64, bool)]) -> Vec<f64> {
        let mut history = json!({ "keep_days": 30, "keep_looked": 1000.0 * DAY_S, "keep_wait": 0, "keep_sure": 1000.0 * DAY_S });
        let mut before = 0.0;
        looks.iter().map(|&(clock, day, anew)| {
            let (sure, noted) = sure_time(&history, clock * DAY_S, (!anew).then_some((day - before) * DAY_S));
            before = day;
            history.as_object_mut().unwrap().extend(noted.as_object().unwrap().clone());
            (sure / DAY_S * 100.0).round() / 100.0
        }).collect()
    }

    #[test]
    fn a_clock_that_jumped_isnt_believed_at_once() {
        assert_eq!(sure_after(&[1000.04, 1000.08, 1000.5, 1003.0, 1004.0]), [1000.04, 1000.08, 1000.5, 1003.0, 1004.0], "every day");
        // ten days ahead for an evening, a year ahead for a day and a half, or back
        assert_eq!(sure_after(&[1010.0, 1010.2, 1000.3, 1000.4, 1002.31]), [1000.0, 1000.0, 1000.0, 1000.0, 1002.31]);
        assert_eq!(sure_after(&[1365.0, 1366.5, 1001.6, 1003.5, 1003.7]), [1000.0, 1000.0, 1000.0, 1000.0, 1003.7]);
        assert_eq!(sure_after(&[10.0, 1000.1, 1000.2, 1002.2]), [10.0, 10.0, 10.0, 1002.2]);
        // away for three weeks; only here at weekends: a little later, but not never
        assert_eq!(sure_after(&[1021.0, 1022.0, 1023.0]), [1000.0, 1000.0, 1023.0]);
        assert_eq!(sure_after(&[1006.0, 1007.0, 1013.0, 1014.0, 1020.0]), [1000.0, 1000.0, 1007.0, 1007.0, 1014.0]);
        // never looked before
        assert_eq!(sure_time(&json!({}), 1e9, None).0, 0.0);
        // set ahead again and again while aLogs runs, by weeks, by two days or by less than one; then right again
        let runs = |list: &[(f64, f64)]| sure_while(&list.iter().enumerate().map(|(i, &(clock, day))| (clock, day, i == 0)).collect::<Vec<_>>());
        assert_eq!(runs(&[(1000.1, 1000.1), (1010.2, 1000.2), (1030.3, 1000.3), (1060.4, 1000.4), (1000.5, 1000.5), (1002.6, 1002.6)]), [1000.1, 1000.1, 1000.1, 1000.1, 1000.1, 1002.6]);
        assert_eq!(runs(&[(1000.1, 1000.1), (1002.0, 1000.2), (1004.5, 1000.3), (1007.0, 1000.4), (1000.5, 1000.5)]), [1000.1; 5]);
        assert_eq!(runs(&[(1000.1, 1000.1), (1010.2, 1000.2), (1011.1, 1000.3), (1012.0, 1000.4), (1012.9, 1000.5)]), [1000.1; 5]);
        // asleep from one weekend to the next with aLogs open: the clock wasn't set
        assert_eq!(runs(&[(1000.1, 1000.1), (1007.0, 1007.0), (1008.0, 1008.0), (1014.0, 1014.0)]), [1000.1, 1000.1, 1000.1, 1008.0]);
    }

    /// A PC with a second system on it: its clock is nine hours behind at every start, until the network sets it right.
    #[test]
    fn a_clock_that_is_set_right_at_every_start_is_the_right_one() {
        let days = |from: f64| (0..30).flat_map(|n| { let day = from + f64::from(n); [(day - 0.375, day, true), (day + 0.04, day + 0.04, false)] }).collect::<Vec<_>>();
        assert!(sure_while(&days(1000.5)).iter().zip(days(1000.5)).all(|(sure, (clock, ..))| (sure - clock).abs() < 0.01));
        // also when it begins in doubt, after three weeks away
        let late = sure_while(&days(1021.0));
        assert!(late[0] == 1000.0 && late.iter().zip(days(1021.0)).skip(8).all(|(sure, (clock, ..))| (sure - clock).abs() < 0.01), "{late:?}");
    }

    /// Whatever the clock does for less than two days while aLogs runs, no run goes that isn't too old by the right one, but
    /// for the three days.
    #[test]
    fn a_clock_set_wrong_again_and_again_costs_no_run() {
        let mut seed = 20261231u64;
        let mut random = |n: u64| { seed ^= seed << 13; seed ^= seed >> 7; seed ^= seed << 17; seed % n };
        for _ in 0..600 {
            let (mut looks, mut day) = (vec![], 1000.0);
            for _ in 0..12 {
                for _ in 0..=random(60) {
                    day += (1 + random(3)) as f64 / 24.0;
                    looks.push((day, day, false));
                }
                for _ in 0..random(20) {
                    day += (1 + random(2)) as f64 / 24.0;
                    let off = match random(3) { 0 => random(80) as f64 / 24.0, 1 => 10.0 + random(900) as f64, _ => -(random(300) as f64) };
                    looks.push((day + off, day, false));
                }
            }
            looks[0].2 = true;
            for (sure, (_, day, _)) in sure_while(&looks).into_iter().zip(&looks) {
                assert!(sure <= day + 3.4, "{sure} for sure on {day}: {looks:?}");
            }
        }
    }

    /// Whatever the clock does for less than two days, no run goes that isn't too old by the right one, but for the three days
    /// a jump may have.
    #[test]
    fn a_wrong_clock_costs_no_run() {
        let mut seed = 20261230u64;
        let mut random = |n: u64| { seed ^= seed << 13; seed ^= seed >> 7; seed ^= seed << 17; seed % n };
        for _ in 0..3000 {
            let (mut looks, mut right) = (vec![], vec![]);
            let mut day = 1000.0;
            for _ in 0..12 {
                // a while with the right clock, with pauses of up to a month, then up to 47 hours with a wrong one
                for _ in 0..=random(6) {
                    day += if random(4) == 0 { random(30) as f64 } else { random(30) as f64 / 24.0 };
                    looks.push(day);
                    right.push(day);
                }
                let (off, hours) = (random(900) as f64 - 300.0, random(48));
                for _ in 0..random(4) {
                    let at = day + random(hours + 1) as f64 / 24.0;
                    if at + off > 0.0 && at >= *right.last().unwrap() {
                        looks.push(at + off);
                        right.push(at);
                    }
                }
                day += hours as f64 / 24.0;
            }
            for (i, sure) in sure_after(&looks).into_iter().enumerate() {
                assert!(sure <= right[i] + 3.0, "{sure} for sure at {}: {looks:?}", right[i]);
            }
        }
    }

    /// The days were chosen for the folder of before, with the number of the runs in it.
    #[test]
    fn a_folder_that_held_runs_loses_none_for_days_chosen_before() {
        let (d, _) = filled("days-joined");
        let settings = Mutex::new(json!({ "history": { "keep_days": 30, "keep_looked": now() } }));
        let known = || settings.lock().unwrap().clone();
        let go = |dir: &Path, take: bool| change_folder(&d, dir, take, &|| Ok(known()), &told(&settings), Duration::ZERO);
        assert_eq!(go(&d.join("empty"), true), Ok("moved"));
        assert_eq!(known()["history"]["keep_days"], 30, "the same runs: nothing changes");
        for (name, take) in [("left", false), ("joined", true)] {
            settings.lock().unwrap()["history"]["keep_days"] = json!(30);
            let archive = d.join(name);
            Store::at(archive.clone()).put("300", &run("i9", INTERLINK, now() - 40.0 * DAY_S, true)).unwrap();
            assert_eq!(go(&archive, take), Ok("moved"));
            assert_eq!(known()["history"]["keep_days"], 0, "{name}");
            assert!(!look_for_older(&d, &known(), now() + 3600.0, None, &told(&settings)));
            assert_eq!(Store::at(archive).load("300").unwrap().runs.len(), 1, "{name}");
        }
        let _ = std::fs::remove_dir_all(d);
    }

    #[test]
    fn in_a_folder_with_another_alogs_nothing_goes_by_its_age() {
        let d = dir("days-shared");
        let stick = d.join("stick");
        let id = place::prepare(&stick, "one").unwrap();
        Store::at(stick.clone()).put("100", &run("i1", INTERLINK, now() - 40.0 * DAY_S, true)).unwrap();
        let settings = Mutex::new(json!({ "history": { "dir": stick, "dir_id": id, "here": "one", "keep_days": 30, "keep_looked": now() } }));
        let known = || settings.lock().unwrap().clone();
        let there = || Store::at(stick.clone()).load("100").unwrap().runs.len();
        assert_eq!(older(&place_in(&d, &known()), &known(), 30.0), Ok(1));
        place::prepare(&stick, "two").unwrap();
        assert!(older(&place_in(&d, &known()), &known(), 30.0).is_err() && drop_older(&d, &known(), now()).is_err());
        look_for_older(&d, &known(), now() + 60.0, None, &told(&settings));
        assert_eq!((there(), &known()["history"]["keep_days"]), (1, &json!(0)), "and the page says so");
        // aLogs' own folder, chosen by another one
        let own = Store::new(&d);
        own.put("100", &run("i2", INTERLINK, now() - 40.0 * DAY_S, true)).unwrap();
        let here = json!({ "history": { "keep_days": 30, "keep_looked": now() } });
        assert_eq!(older(&place_in(&d, &here), &here, 30.0), Ok(1));
        place::prepare(own.dir(), "two").unwrap();
        assert!(older(&place_in(&d, &here), &here, 30.0).is_err() && drop_older(&d, &here, now()).is_err());
        // alone again, and chosen anew
        place::leave(&stick, "two").unwrap();
        settings.lock().unwrap()["history"]["keep_days"] = json!(50);
        for (days, left) in [(0.1, 1), (20.0, 1), (21.0, 1), (22.1, 0)] {
            look_for_older(&d, &known(), now() + days * DAY_S, None, &told(&settings));
            assert_eq!(there(), left, "{days} days on (after three weeks away it takes two more)");
        }
        let _ = std::fs::remove_dir_all(d);
    }

    fn filled(name: &str) -> (PathBuf, Place) {
        let d = dir(name);
        let p = Place::new(&d, None);
        p.main().put_all("100", &[run("i1", INTERLINK, 100.0, true), run("i2", INTERLINK, 90.0, false), run("s3", SIM, 300.0, true)]).unwrap();
        p.main().put_all("200", &[run("i9", INTERLINK, 900.0, true)]).unwrap();
        (d, p)
    }

    /// The owner's own PC, 30 Dec: the runs of older files had just been taken over, and the page opened on a character with
    /// four old runs, because its file was written last.
    #[test]
    fn without_a_game_the_page_shows_who_played_last_not_whose_file_was_written_last() {
        let d = dir("played-last");
        let p = place_in(&d, &json!({}));
        let shown = |p: &Place, there: bool| whose(p, there, None, None).1;
        assert_eq!(shown(&p, true), None);
        p.main().put_all("100", &[run("i1", INTERLINK, 5000.0, true), run("i2", INTERLINK, 9000.0, true)]).unwrap();
        for (i, uid) in ["200", "300"].into_iter().enumerate() {
            std::thread::sleep(Duration::from_millis(20));
            p.main().put_all(uid, &[run("i1", INTERLINK, 7000.0 + i as f64, true)]).unwrap();
        }
        assert_eq!(shown(&p, true).as_deref(), Some("100"));
        // a new run, first in the folder, then waiting while it is away
        p.main().put("300", &run("i9", INTERLINK, 9500.0, true)).unwrap();
        assert_eq!(shown(&p, true).as_deref(), Some("300"));
        p.waiting().put("200", &run("i9", INTERLINK, 9900.0, true)).unwrap();
        assert_eq!((shown(&p, true).as_deref(), shown(&p, false).as_deref()), (Some("200"), Some("200")));
        // a character whose runs were all deleted comes after every other
        p.waiting().delete_all("200").unwrap();
        p.main().delete_all("200").unwrap();
        assert_eq!(shown(&p, true).as_deref(), Some("300"));
        let _ = std::fs::remove_dir_all(d);
    }

    #[test]
    fn the_page_shows_the_character_asked_for_or_the_one_playing() {
        let (d, p) = filled("whose");
        let page = |asked: Option<&str>, playing: Option<&str>| page_of(&d, &p, true, &json!({}), asked, playing.map(str::to_string), &Filter::default(), 40).unwrap();
        assert_eq!(page(Some("200"), Some("100"))["uid"], "200");
        assert_eq!(page(None, Some("100"))["uid"], "100");
        assert_eq!(page(Some("999"), Some("100"))["uid"], "100", "one without a record is never shown");
        // playing for the first time: an empty page of its own, not somebody else's runs
        let first = page(None, Some("300"));
        assert_eq!((first["uid"].as_str(), first["runs"].as_u64()), (Some("300"), Some(0)));
        assert_eq!(page_of(&d, &Place::new(&d.join("none"), None), true, &json!({}), None, None, &Filter::default(), 40).unwrap()["uid"], Value::Null);
        let _ = std::fs::remove_dir_all(d);
    }

    #[test]
    fn each_run_says_which_picture_stands_for_it() {
        let d = dir("faces");
        let p = Place::new(&d, None);
        let boss = |id: &str, at: f64, puppet: &str| Run { boss: alogs_history::run::Boss { id: Some(puppet.into()), name: None }, ..run(id, INTERLINK, at, true) };
        let sim = Run { boss: alogs_history::run::Boss { id: None, name: Some("Fire Training".into()) }, difficulty: Some("Hard".into()), ..run("s", SIM, 50.0, true) };
        p.main().put_all("100", &[boss("a", 300.0, "80000095"), boss("b", 200.0, "80000095"), boss("c", 100.0, "1"), sim]).unwrap();
        std::fs::create_dir_all(boss_pictures::folder(&d)).unwrap();
        std::fs::write(boss_pictures::folder(&d).join("boss-2.webp"), b"\x89PNG\r\n\x1a\n").unwrap();
        let v = page_of(&d, &p, true, &json!({}), Some("100"), None, &Filter::default(), 40).unwrap();
        let rows = v["page"]["rows"].as_array().unwrap();
        let geoclaw = boss_pictures::of_boss("80000095").unwrap();
        assert_eq!(rows.iter().map(|r| r["face"].as_str()).collect::<Vec<_>>(), [Some(geoclaw), Some(geoclaw), None, Some("boss-2")]);
        assert_eq!(v["faces"][geoclaw], Value::Null, "still to be fetched");
        assert!(v["faces"]["boss-2"].as_str().unwrap().ends_with("boss-2.webp"));
        assert_eq!(page_of(&d, &p, true, &json!({}), Some("100"), None, &Filter::default(), 1).unwrap()["faces"].as_object().unwrap().len(), 1, "only for the rows drawn");
        let _ = std::fs::remove_dir_all(d);
    }

    #[test]
    fn the_page_hears_of_alogs_going_off() {
        let (d, p) = filled("paused");
        let look = |s: Value| (page_of(&d, &p, true, &s, Some("100"), None, &Filter::default(), 40).unwrap(), looks(&d, &s, &p, true, Some("100")));
        let (on, seen) = look(json!({ "history": { "enabled": true } }));
        let (off, seen_off) = look(json!({ "history": { "enabled": true, "paused": true } }));
        assert_eq!((&on["paused"], &off["paused"], &off["on"]), (&json!(false), &json!(true), &json!(true)), "its own switch stays as it is");
        assert_eq!((on["stamp"].as_str(), off["stamp"].as_str()), (Some(&*seen), Some(&*seen_off)));
        assert_ne!(seen, seen_off, "an open page draws itself anew");
        let _ = std::fs::remove_dir_all(d);
    }

    #[test]
    fn a_kind_switched_off_leaves_the_page_and_the_table_but_not_the_file() {
        let (d, p) = filled("off");
        let off = json!({ "history": { "enabled": true, "off": [SIM] } });
        let v = page_of(&d, &p, true, &off, Some("100"), None, &Filter::default(), 40).unwrap();
        assert_eq!(v["page"]["rows"].as_array().unwrap().len(), 2);
        assert_eq!((v["runs"].as_u64(), v["shown"].as_u64()), (Some(3), Some(2)));
        let sim = v["kinds"].as_array().unwrap().iter().find(|k| k["id"] == SIM).unwrap();
        assert_eq!((sim["on"].as_bool(), sim["runs"].as_u64()), (Some(false), Some(1)));
        assert_eq!(table(&p, true, &off, "100").unwrap().0, 2);
        let (n, text) = table(&p, true, &json!({}), "100").unwrap();
        assert_eq!((n, text.lines().count()), (3, 4));
        assert!(text.starts_with('\u{feff}'));
        let _ = std::fs::remove_dir_all(d);
    }

    /// Nothing new is kept, but what was kept before stays on the page.
    #[test]
    fn turned_off_the_page_still_has_its_runs() {
        let (d, p) = filled("still");
        let v = page_of(&d, &p, true, &json!({ "history": { "enabled": false } }), Some("100"), None, &Filter::default(), 40).unwrap();
        assert_eq!((v["on"].as_bool(), v["page"]["rows"].as_array().unwrap().len()), (Some(false), 3));
        let _ = std::fs::remove_dir_all(d);
    }

    #[test]
    fn deleting_one_character_leaves_the_other() {
        let (d, p) = filled("wipe");
        let left = |u: &str| p.main().load(u).unwrap().runs.len();
        delete_all(&p, Some("100")).unwrap();
        assert_eq!((left("100"), left("200")), (0, 1));
        delete_all(&p, None).unwrap();
        assert_eq!(left("200"), 0);
        let _ = std::fs::remove_dir_all(d);
    }

    #[test]
    fn the_stamp_changes_with_the_file_and_the_folder() {
        let (d, p) = filled("stamp");
        let s = p.main();
        let before = stamp(&p, true, "100");
        assert_eq!(before, stamp(&p, true, "100"));
        assert_ne!(before, stamp(&p, false, "100"));
        s.put("100", &run("i4", INTERLINK, 400.0, true)).unwrap();
        let line = stamp(&p, true, "100");
        assert_ne!(before, line);
        s.put_picture("100", "i4", Page::Result, b"jpeg").unwrap();
        assert_ne!(line, stamp(&p, true, "100"), "its picture comes a moment later");
        let _ = std::fs::remove_dir_all(d);
    }

    #[test]
    fn rows_past_the_ones_drawn_come_without_their_details() {
        let (d, p) = filled("limit");
        p.main().put_picture("100", "s3", Page::Result, b"jpeg").unwrap();
        let v = page_of(&d, &p, true, &json!({}), Some("100"), None, &Filter::default(), 1).unwrap();
        let rows = v["page"]["rows"].as_array().unwrap();
        assert_eq!(rows.iter().map(|r| r["id"].as_str().unwrap()).collect::<Vec<_>>(), ["s3", "i1", "i2"]);
        assert!(rows[0]["name"].is_string() && Path::new(rows[0]["picture"].as_str().unwrap()).is_file() && rows[0]["battle_picture"].is_null());
        assert_eq!(rows[2], json!({ "id": "i2", "at": 90.0, "result": "not_cleared" }));
        assert_eq!(v["page"]["totals"]["attempts"], 3);
        let _ = std::fs::remove_dir_all(d);
    }

    #[test]
    fn runs_the_site_has_are_marked_and_only_its_pages_open() {
        let (d, p) = filled("sent");
        let mut fight = run("i20260101_200000", INTERLINK, 500.0, true);
        fight.ended = Some(600.0);
        p.main().put("100", &fight).unwrap();
        std::fs::create_dir_all(d.join("logs")).unwrap();
        let one = |kind: &str, id: &str, uid: &str, at: f64, link: &str| json!({ "kind": kind, "clientRunId": id, "gameUid": uid, "at": at, "link": link });
        let page = format!("{SITE}leaderboard/?mode=sim&run=ab-1");
        std::fs::write(d.join("logs/sent_runs.json"), json!({ "v": 1, "runs": [
            one("interlink_run", "20260101_200000_A_Boss", "100", 500.0, "https://elsewhere.example/x"),
            one("sim_run", "sim-100-401", "100", 401.0, &page), one("sim_run", "sim-200-401", "200", 401.0, &page), one("sim_run", "x", "100", 9000.0, &page),
        ] }).to_string()).unwrap();
        let sent = on_the_site(&d, "100", &p.main().load("100").unwrap().runs);
        assert_eq!(sent, HashMap::from([("i20260101_200000".into(), None), ("s3".into(), Some(page))]));
        let v = page_of(&d, &p, true, &json!({}), Some("100"), None, &Filter::default(), 40).unwrap();
        let marked: Vec<_> = v["page"]["rows"].as_array().unwrap().iter().filter(|r| r["sent"] == true).map(|r| r["id"].as_str().unwrap().to_string()).collect();
        assert_eq!(marked, ["i20260101_200000", "s3"]);
        for bad in ["https://aniilogs.app.evil.example/", "https://aniilogs.app/ x", "file:///c:/x", "https://aniilogs.app/\"&calc"] {
            assert!(!fine(bad), "{bad}");
        }
        let _ = std::fs::remove_dir_all(d);
    }

    /// The old folders, without the numbers a test can't know.
    fn plain(settings: &Value) -> Vec<Left> {
        lefts(settings).into_iter().map(|l| Left { uses: 0, left: None, ..l }).collect()
    }

    /// The settings as a file that can refuse.
    fn told(settings: &Mutex<Value>) -> impl Fn(Value) -> Result<(), String> + '_ {
        move |own| {
            for (k, v) in own.as_object().unwrap() {
                settings.lock().unwrap()["history"][k] = v.clone();
            }
            Ok(())
        }
    }

    #[test]
    fn a_folder_is_changed_with_and_without_its_runs() {
        let (d, p) = filled("move");
        p.main().put_picture("100", "s3", Page::Result, b"jpeg").unwrap();
        let settings = Mutex::new(json!({ "history": { "off": [SIM] }, "other": 1 }));
        let now = || settings.lock().unwrap().clone();
        let (a, b) = (d.join("elsewhere").join("a"), d.join("elsewhere").join("b"));
        let go = |dir: &Path, take: bool| change_folder(&d, dir, take, &|| Ok(now()), &told(&settings), Duration::ZERO);
        // refused by the settings: nothing moved, and the copy is gone again
        assert!(change_folder(&d, &a, true, &|| Ok(now()), &|_| Err("full".into()), Duration::ZERO).is_err());
        assert!(!a.exists() && p.main().load("100").unwrap().runs.len() == 3);
        assert_eq!(go(&a, true), Ok("moved"));
        assert_eq!((now()["history"]["dir"].clone(), now()["history"]["off"].clone(), now()["other"].clone()), (json!(a), json!([SIM]), json!(1)));
        let at = |dir: &Path| Store::at(dir.to_path_buf()).load("100").unwrap().runs.len();
        assert_eq!((at(&a), Store::at(a.clone()).pictures("100").len()), (3, 1));
        assert!(!d.join("history").exists());
        // the runs stay behind, whole
        assert_eq!(go(&b, false), Ok("moved"));
        assert_eq!((at(&a), at(&b)), (3, 0));
        // back to the one that holds them, and from there to aLogs' own
        assert_eq!(go(&a, true), Ok("moved"));
        assert_eq!(go(&d.join("history"), true), Ok("moved"));
        assert_eq!((now()["history"]["dir"].clone(), at(&d.join("history"))), (json!(""), 3));
        assert!(go(&d.join("history").join("inside"), true).is_err());
        let _ = std::fs::remove_dir_all(d);
    }

    #[test]
    fn what_a_picked_folder_means() {
        let (d, p) = filled("picked");
        let data = d.join("data");
        let own = Place::new(&data, None);
        own.main().put("100", &run("i1", INTERLINK, 100.0, true)).unwrap();
        let what_of = |old: &Place, there: bool, picked: &Path, data: &Path| what_of(old, there, picked, data, "here");
        place::prepare(p.main().dir(), "here").unwrap();
        let ours = what_of(&own, true, &d.join("history"), &data).unwrap();
        assert_eq!((ours["holds"].as_u64(), ours["runs"].as_u64(), ours["inside"].as_bool(), ours["same"].as_bool()), (Some(4), Some(1), Some(false), Some(false)));
        assert_eq!(what_of(&own, true, own.main().dir(), &data).unwrap()["same"], true);
        assert_eq!(what_of(&own, true, &data.join("logs"), &data).unwrap()["inside"], true, "never in aLogs' other files");
        let chosen = Place::new(&data, Some(p.main().dir()));
        assert_eq!(what_of(&chosen, true, own.main().dir(), &data).unwrap()["inside"], false, "back to aLogs' own is fine");
        // also once it is gone, and by the folder of aLogs' files, which is all a player finds there
        for gone in [false, true] {
            if gone {
                std::fs::remove_dir_all(own.main().dir()).unwrap();
            }
            std::fs::write(data.join("settings.json"), "{}").unwrap();
            for picked in [own.main().dir(), data.as_path()] {
                let back = what_of(&chosen, true, picked, &data).unwrap();
                assert_eq!((&back["dir"], &back["inside"], &back["same"]), (&json!(own.main().dir()), &json!(false), &json!(false)), "{picked:?} {gone}");
            }
        }
        assert_eq!(what_of(&own, true, &data, &data).unwrap()["same"], true);
        let _ = std::fs::remove_dir_all(d);
    }

    #[test]
    fn a_page_that_saves_everything_keeps_the_records_settings() {
        let mut page = json!({ "app": { "x": 2 }, "history": { "enabled": true } });
        keep_own(&mut page, &json!({ "app": { "x": 1 }, "history": { "dir": "D:\\x", "enabled": false } }));
        assert_eq!(page, json!({ "app": { "x": 2 }, "history": { "dir": "D:\\x", "enabled": false } }));
        keep_own(&mut page, &json!({}));
        assert_eq!(page["history"]["dir"], "D:\\x");
    }

    /// A folder of this PC by its address in the network: no name tells that it is the same. None: not to be had here.
    fn by_network(dir: &Path) -> Option<PathBuf> {
        let name = PathBuf::from(format!(r"\\localhost\{}", dir.to_str()?.replacen(':', "$", 1)));
        name.is_dir().then_some(name)
    }

    #[test]
    fn the_same_folder_by_its_network_address_is_no_other_folder() {
        let (d, _) = filled("same-share");
        let settings = Mutex::new(json!({}));
        let now = || settings.lock().unwrap().clone();
        let go = |dir: &Path, take: bool| change_folder(&d, dir, take, &|| Ok(now()), &told(&settings), Duration::ZERO);
        let a = d.join("a");
        assert_eq!(go(&a, true), Ok("moved"));
        let Some(other) = by_network(&a) else { return println!("no network name for this folder here: not tried") };
        let before = now();
        assert!(!place::overlap(&a, &other), "names don't tell");
        for take in [true, false] {
            assert_eq!(go(&other, take), Err(alogs_i18n::t("history.move.inside")));
        }
        assert_eq!((now(), Store::at(a).load("100").unwrap().runs.len()), (before, 3));
        let _ = std::fs::remove_dir_all(d);
    }

    /// A second name for a folder, as a network drive's letter and its server's name are.
    fn also(name: &Path, dir: &Path) {
        let slashes = |p: &Path| p.to_string_lossy().replace('/', "\\"); // (else mklink takes them for switches)
        let made = std::process::Command::new("cmd").args(["/c", "mklink", "/J"]).arg(slashes(name)).arg(slashes(dir)).output().unwrap();
        assert!(made.status.success(), "{made:?}");
    }

    #[test]
    fn the_same_folder_under_another_name_is_no_other_folder() {
        let (d, p) = filled("same-place");
        p.main().put_picture("100", "s3", Page::Result, b"jpeg").unwrap();
        let settings = Mutex::new(json!({}));
        let now = || settings.lock().unwrap().clone();
        let go = |dir: &Path, take: bool| change_folder(&d, dir, take, &|| Ok(now()), &told(&settings), Duration::ZERO);
        let whole = |dir: &Path| { let s = Store::at(dir.to_path_buf()); (s.load("100").unwrap().runs.len(), s.pictures("100").len()) == (3, 1) };
        // aLogs' own folder, then a chosen one
        let (own, a) = (d.join("history"), d.join("a"));
        also(&d.join("own too"), &own);
        assert!(go(&d.join("own too"), true).is_err() && go(&d.join("own too"), false).is_err() && whole(&own));
        assert_eq!(go(&a, true), Ok("moved"));
        also(&d.join("a too"), &a);
        let before = now();
        assert!(go(&d.join("a too"), true).is_err() && go(&d.join("a too"), false).is_err());
        assert!(now() == before && whole(&a));
        let old = place_in(&d, &before);
        let picked = what_of(&old, true, &d.join("a too"), &d, here(&before)).unwrap();
        assert_eq!((&picked["same"], &picked["dir"]), (&json!(true), &json!(a)));
        // a folder the player had made stays, whatever the answer
        for link in ["own too", "a too"] {
            std::fs::remove_dir(d.join(link)).unwrap();
        }
        let _ = std::fs::remove_dir_all(d);
    }

    #[test]
    fn settings_that_cant_be_read_are_not_no_folder() {
        let (d, _) = filled("unread");
        let file = d.join("settings.json");
        // (saved by hand in an editor that puts a mark at the start)
        std::fs::write(&file, "\u{feff}{\"history\": {\"dir\": \"D:\"}}").unwrap();
        assert_eq!((read_now(&file), crate::read_json(&file)), (Ok(json!({ "history": { "dir": "D:" } })), json!({ "history": { "dir": "D:" } })));
        std::fs::remove_file(&file).unwrap();
        assert_eq!(read_now(&file), Ok(json!({})), "a new install");
        for (text, says) in [("{}", Some(json!({}))), ("{\"history\": {\"dir\": \"D:", None), ("", None), ("{\"history\": {\"dir\": \"D:\"}}", Some(json!({ "history": { "dir": "D:" } })))] {
            std::fs::write(&file, text).unwrap();
            assert_eq!(read_now(&file).ok(), says, "{text}");
        }
        let left = d.join("nothing made");
        assert!(change_folder(&d, &left, true, &|| Err("can't be read".into()), &|_| Ok(()), Duration::ZERO).is_err() && !left.exists());
        // what waits isn't carried to aLogs' own folder when they can't be read in the middle of a move
        let (settings, asked) = (Mutex::new(json!({})), std::cell::Cell::new(0));
        let now = || { asked.set(asked.get() + 1); if asked.get() == 1 { Ok(settings.lock().unwrap().clone()) } else { Err("locked".to_string()) } };
        let (write, a) = (told(&settings), d.join("a"));
        let late = |own: Value| {
            if own["dir"].is_string() {
                Place::new(&d, Some(&a)).waiting().put("100", &run("i9", INTERLINK, 900.0, true)).unwrap();
            }
            write(own)
        };
        assert_eq!(change_folder(&d, &a, true, &now, &late, Duration::ZERO), Ok("moved"));
        assert_eq!(Place::new(&d, Some(&a)).waiting().load("100").unwrap().runs.len(), 1);
        assert!(Store::new(&d).load("100").unwrap().runs.is_empty());
        let _ = std::fs::remove_dir_all(d);
    }

    /// Whoever deletes such a "copy" takes the runs of today along.
    #[test]
    fn an_old_folder_around_the_one_in_use_is_never_offered() {
        let (outer, now) = (PathBuf::from(r"C:\made up"), PathBuf::from(r"C:\made up\inside"));
        let of = |dir: &Path| json!({ "history": { "old": [Left { dir: dir.to_path_buf(), id: "x".into(), late: false, copy: Copy::Whole, until: None, uses: 0, left: None }] } });
        assert_eq!((copies(&of(&outer), &now), copies(&of(&now), &outer), copies(&of(&now), &now)), (json!([]), json!([]), json!([])));
        assert_eq!(copies(&of(&now), Path::new(r"C:\made up\beside")).as_array().unwrap().len(), 1);
    }

    /// Nor later, when the runs in it are in use no more: a move into it settles that, by whatever name it goes.
    #[test]
    fn an_old_folder_that_got_runs_inside_is_never_offered_again() {
        for take in [true, false] {
            let (d, _) = filled(&format!("inside-{take}"));
            let (outer, link, beside) = (d.join("outer"), d.join("outer too"), d.join("beside"));
            std::fs::create_dir_all(&outer).unwrap();
            std::fs::create_dir_all(&beside).unwrap();
            also(&link, &outer);
            place::prepare(&outer, "x").and_then(|_| place::leave(&outer, "x")).unwrap();
            Store::at(outer.clone()).put("100", &run("i7", INTERLINK, 700.0, true)).unwrap();
            Store::at(beside.clone()).put("100", &run("i8", INTERLINK, 800.0, true)).unwrap();
            let id = place::id_of(&outer).unwrap().unwrap();
            let entry = |dir: &Path, late: bool, copy: Copy| Left { dir: dir.to_path_buf(), id: id.clone(), late, copy, until: None, uses: 0, left: None };
            let settings = Mutex::new(json!({ "history": { "old": [entry(&outer, false, Copy::Whole), entry(&link, false, Copy::Whole), entry(&beside, false, Copy::Whole)] } }));
            let now = || settings.lock().unwrap().clone();
            let go = |dir: &Path| change_folder(&d, dir, take, &|| Ok(now()), &told(&settings), Duration::ZERO);
            let of = |v: Value| v.as_array().unwrap().iter().map(|c| c["folder"].as_str().unwrap().to_string()).collect::<Vec<_>>();
            assert_eq!(go(&outer.join("new")), Ok("moved"));
            assert_eq!(of(copies(&now(), &outer.join("new"))), [beside.to_string_lossy()]);
            assert_eq!(go(&d.join("other")), Ok("moved"));
            assert_eq!(of(copies(&now(), &d.join("other"))), [beside.to_string_lossy()], "it has the runs of a while in it");
            // what may be missing stays missing while it can't be looked at
            let inner = place_in(&d, &json!({ "history": { "dir": outer.join("new") } }));
            let missing = json!({ "history": { "old": [entry(&link, true, Copy::Missing)] } });
            assert_eq!(joined(&missing, &inner), [entry(&link, true, Copy::Missing)]);
            std::fs::remove_dir(&link).unwrap();
            let _ = std::fs::remove_dir_all(d);
        }
    }

    #[test]
    fn this_alogs_knows_its_own_name_before_a_folder_does() {
        let (d, _) = filled("name-first");
        let settings = Mutex::new(json!({}));
        let (now, write, a) = (|| Ok(settings.lock().unwrap().clone()), told(&settings), d.join("a"));
        // closed right after the mark was written: the next move there is still this aLogs' own
        let first = |own: Value| {
            if own.get("dir").is_some() {
                return Err("closed".to_string());
            }
            assert!(!a.join("alogs-run-history.json").exists());
            write(own)
        };
        assert!(change_folder(&d, &a, false, &now, &first, Duration::ZERO).is_err());
        let me = here(&settings.lock().unwrap()).to_string();
        assert!(!me.is_empty());
        assert_eq!(change_folder(&d, &a, true, &now, &told(&settings), Duration::ZERO), Ok("moved"));
        assert!(!place::shared(&a, &me).unwrap());
        let _ = std::fs::remove_dir_all(d);
    }

    #[test]
    fn a_folder_another_alogs_uses_is_copied_and_left_alone() {
        let (d, _) = filled("two-pcs");
        let settings = Mutex::new(json!({}));
        let now = || settings.lock().unwrap().clone();
        let go = |dir: &Path, take: bool| change_folder(&d, dir, take, &|| Ok(now()), &told(&settings), Duration::ZERO);
        let at = |dir: &Path| Store::at(dir.to_path_buf()).load("100").unwrap().runs.len();
        let (both, new) = (d.join("both"), d.join("new"));
        assert_eq!(go(&both, true), Ok("moved"));
        let me = now()["history"]["here"].as_str().unwrap().to_string();
        place::prepare(&both, "another").unwrap();
        assert_eq!(what_of(&place_in(&d, &now()), true, &new, &d, &me).unwrap()["shared"], true);
        assert_eq!(go(&new, true), Ok("shared"));
        assert_eq!((at(&both), at(&new)), (3, 3));
        assert!(!place::shared(&both, "another").unwrap(), "this one doesn't use it any more");
        assert_eq!(copies(&now(), &new), json!([]), "the answer has said that everything stays there");
        assert_eq!(lefts(&now()).iter().map(|l| (l.late, l.copy)).collect::<Vec<_>>(), [(true, Copy::None)], "the next start looks once more");
        // (for what this one still wrote there, not for what the other one plays from now on)
        let (then, them) = (super::now(), Store::at(both.clone()));
        them.put_all("100", &[run("i4", INTERLINK, then - 60.0, true), run("i5", INTERLINK, then + 60.0, true), Run::new("i6".into(), INTERLINK, then - 30.0)]).unwrap();
        them.take_over("300", &[run("i5", INTERLINK, then + 60.0, true)], then).unwrap();
        them.put_picture("100", "i4", Page::Result, b"jpeg").unwrap();
        them.put_picture("100", "i5", Page::Result, b"jpeg").unwrap();
        after_a_move(&now(), &place_in(&d, &now()), &told(&settings));
        let came = Store::at(new.clone());
        assert_eq!(came.load("100").unwrap().runs.iter().map(|r| r.id.as_str()).collect::<Vec<_>>(), ["i2", "i1", "s3", "i4"]);
        assert_eq!((came.pictures("100").into_keys().collect::<Vec<_>>(), came.characters(), lefts(&now())), (vec!["i4".to_string()], vec!["100".to_string(), "200".into()], vec![]));
        // the other one left it too, with its later runs in it: that is no copy to be deleted
        place::leave(&both, "another").unwrap();
        them.put("100", &run("i3", INTERLINK, then - 90.0, true)).unwrap();
        let id = place::id_of(&both).unwrap().unwrap();
        settings.lock().unwrap()["history"]["old"] = json!([Left { dir: both.clone(), id, late: true, copy: Copy::None, until: Some(then), uses: 0, left: None }]);
        after_a_move(&now(), &place_in(&d, &now()), &told(&settings));
        assert_eq!((came.load("100").unwrap().runs.len(), lefts(&now())), (5, vec![]));
        place::prepare(&both, "another").unwrap();
        came.delete("100", &["i3".into(), "i4".into()]).unwrap();
        them.delete("100", &["i3".into(), "i4".into(), "i5".into(), "i6".into()]).unwrap();
        // (that is asked for again when it couldn't be had at once)
        assert_eq!(go(&d.join("history"), true), Ok("moved"));
        let shared = d.join("shared");
        assert_eq!(go(&shared, true), Ok("moved"));
        place::prepare(&shared, "another").unwrap();
        let (write, away) = (told(&settings), d.join("shared-away"));
        let pull = |own: Value| { let _ = std::fs::rename(&shared, &away); write(own) };
        assert_eq!(change_folder(&d, &new, true, &|| Ok(now()), &pull, Duration::ZERO), Ok("shared"));
        assert_eq!(lefts(&now()).iter().filter(|l| l.dir == shared).map(|l| (l.late, l.copy)).collect::<Vec<_>>(), [(true, Copy::None)]);
        // what was on its way there couldn't be had then: it is copied at the next start, and nothing is said to be in the way
        let id = place::id_of(&both).unwrap().unwrap();
        settings.lock().unwrap()["history"]["old"] = json!([Left { dir: both.clone(), id, late: true, copy: Copy::None, until: None, uses: 0, left: None }]);
        Store::at(both.clone()).put("100", &run("i7", INTERLINK, 700.0, true)).unwrap();
        after_a_move(&now(), &place_in(&d, &now()), &told(&settings));
        assert_eq!((at(&both), at(&new), lefts(&now())), (4, 4, vec![]));
        let _ = std::fs::remove_dir_all(d);
    }

    /// Another stick has the letter of the chosen one: its records stay apart until the player says so.
    #[test]
    fn something_else_under_the_same_path_is_used_when_the_player_picks_it() {
        let (d, _) = filled("same-letter");
        let settings = Mutex::new(json!({}));
        let now = || settings.lock().unwrap().clone();
        let go = |dir: &Path, take: bool| change_folder(&d, dir, take, &|| Ok(now()), &told(&settings), Duration::ZERO);
        let (stick, away) = (dir("stick"), dir("stick-away"));
        std::fs::remove_dir(&away).unwrap();
        assert_eq!(go(&stick, true), Ok("moved"));
        std::fs::rename(&stick, &away).unwrap();
        place::prepare(&stick, "somebody").unwrap();
        let p = place_in(&d, &now());
        assert!(!p.there());
        let picked = what_of(&p, false, &stick, &d, "x").unwrap();
        assert_eq!((&picked["same"], &picked["inside"], &picked["there"]), (&json!(false), &json!(false), &json!(false)));
        assert!(go(&stick, true).is_err(), "its runs aren't here to be moved");
        assert_eq!(go(&stick, false), Ok("moved"));
        assert!(place_in(&d, &now()).there());
        // the mark was deleted, and something else is in the folder: it is used again all the same
        std::fs::remove_dir_all(&stick).unwrap();
        std::fs::create_dir_all(stick.join("pictures")).unwrap();
        std::fs::write(stick.join("notes.txt"), "x").unwrap();
        let picked = what_of(&place_in(&d, &now()), false, &stick, &d, "x").unwrap();
        assert_eq!((&picked["dir"], &picked["from"], &picked["inside"]), (&json!(stick), &json!(stick), &json!(false)));
        assert_eq!(go(&stick, false), Ok("moved"));
        assert!(place_in(&d, &now()).there() && stick.join("notes.txt").exists());
        for x in [d, stick, away] {
            let _ = std::fs::remove_dir_all(x);
        }
    }

    #[test]
    fn a_file_that_cant_be_read_leaves_the_rest_of_the_page() {
        let (d, p) = filled("unreadable");
        let file = p.main().path("100").unwrap();
        std::fs::remove_file(&file).unwrap();
        std::fs::create_dir(&file).unwrap();
        let v = page_of(&d, &p, true, &json!({}), Some("100"), Some("100".into()), &Filter::default(), 40).unwrap();
        assert!(v["error"].is_string() && v["characters"].as_array().unwrap().contains(&json!("200")), "{v}");
        assert_eq!(v["stamp"], "", "looked at again by itself");
        let v = page_of(&d, &p, true, &json!({}), Some("200"), None, &Filter::default(), 40).unwrap();
        assert!(v["error"].is_null() && v["stamp"] != "");
        let _ = std::fs::remove_dir_all(d);
    }

    #[test]
    fn an_open_page_hears_that_the_site_took_a_run() {
        let (d, p) = filled("taken");
        let look = || looks(&d, &json!({}), &p, true, Some("100"));
        let before = look();
        std::fs::create_dir_all(d.join("logs")).unwrap();
        std::fs::write(d.join("logs/sent_runs.json"), "{}").unwrap();
        assert_ne!(look(), before);
        let _ = std::fs::remove_dir_all(d);
    }

    #[test]
    fn the_sent_mark_is_on_the_run_that_was_sent() {
        let d = dir("sent-which");
        std::fs::create_dir_all(d.join("logs")).unwrap();
        let sent = |list: Value| std::fs::write(d.join("logs/sent_runs.json"), json!({ "v": 1, "runs": list }).to_string()).unwrap();
        let one = |kind: &str, id: &str, at: f64, link: &str| json!({ "kind": kind, "clientRunId": id, "gameUid": "100", "at": at, "link": format!("{SITE}{link}") });
        // the bar was lost and found: the fight that was sent began in the middle of the attempt (100 to 200)
        let fights = [run("i20260101_200000", INTERLINK, 100.0, true), run("i20260101_210000", INTERLINK, 3700.0, true)];
        sent(json!([one("interlink_run", "20260101_200040_A_Boss", 140.0, "a")]));
        assert_eq!(on_the_site(&d, "100", &fights), HashMap::from([("i20260101_200000".into(), Some(format!("{SITE}a")))]));
        // a win that wasn't sent, five minutes before one that was: only the second has the mark, and its own link
        let wins = [run("s1", SIM, 1000.0, true), run("s2", SIM, 1300.0, true)];
        sent(json!([one("sim_run", "x", 1401.0, "x")]));
        assert_eq!(on_the_site(&d, "100", &wins), HashMap::from([("s2".into(), Some(format!("{SITE}x")))]));
        // (it isn't in the record at all: nor is it the one five minutes earlier)
        assert!(on_the_site(&d, "100", &wins[..1]).is_empty());
        sent(json!([one("sim_run", "x", 1101.0, "x"), one("sim_run", "y", 1250.0, "y")]));
        assert_eq!(on_the_site(&d, "100", &wins), HashMap::from([("s1".into(), Some(format!("{SITE}x")))]), "the nearer of two");
        let _ = std::fs::remove_dir_all(d);
    }

    /// The meter was turned off by hand and aLogs with it by the button, or only the meter by its own switch.
    #[test]
    fn whether_alogs_is_off_is_settled_by_the_first_look() {
        let s = |own: Value| json!({ "history": own });
        assert_eq!(paused_now(&s(json!({})), true, false), Some(false), "on: from now on only the button can turn it off");
        assert_eq!(paused_now(&s(json!({})), false, true), Some(true));
        assert_eq!(paused_now(&s(json!({})), false, false), None, "nobody knows who turned them off");
        assert_eq!(paused_now(&s(json!({ "paused": false })), false, true), None);
        assert_eq!(paused_now(&s(json!({ "paused": true })), false, true), None);
        assert_eq!(paused_now(&s(json!({ "paused": true })), true, false), Some(false));
        assert_eq!(paused_now(&json!({}), true, false), None, "the file couldn't be read");
    }

    #[test]
    fn no_folder_of_the_player_goes_into_a_report() {
        let own = json!({ "enabled": true, "off": ["sim"], "dir": "D:\\Jane Doe\\runs", "old": [{ "dir": "E:\\Jane Doe" }], "moved_from": "E:\\Jane Doe", "copy_left": "E:\\Jane Doe", "paused": false });
        let sent = crate::settings_for_report(json!({ "history": own, "leaderboard": { "submit": true, "token": "t" }, "game": { "player_log": "C:\\Users\\Jane" } }));
        assert_eq!(sent, json!({ "history": { "enabled": true, "off": ["sim"], "paused": false }, "leaderboard": { "submit": true }, "game": {} }));
    }

    /// The player makes a backup where the old folder was, or another stick has its letter: a later start only reads.
    #[test]
    fn a_later_start_takes_nothing_away() {
        let (d, p) = filled("backup");
        p.main().put_picture("100", "s3", Page::Result, b"jpeg").unwrap();
        let settings = Mutex::new(json!({}));
        let now = || settings.lock().unwrap().clone();
        let go = |dir: &Path| change_folder(&d, dir, true, &|| Ok(now()), &told(&settings), Duration::ZERO);
        let start = || after_a_move(&now(), &place_in(&d, &now()), &told(&settings));
        let (own, stick, new) = (d.join("history"), d.join("stick"), d.join("new"));
        assert_eq!(go(&stick), Ok("moved"));
        let kept = |dir: &Path, id: &str, late: bool, copy: Copy| vec![Left { dir: dir.to_path_buf(), id: id.into(), late, copy, until: None, uses: 0, left: None }];
        assert_eq!(plain(&now()), kept(&own, "", true, Copy::None));
        // a copy of everything at the old path, with one run that is only there; and one deleted in the new folder since
        let backup = Store::at(own.clone());
        place::copy(&Store::at(stick.clone()), &backup, |_, _| true).unwrap();
        backup.put("100", &run("i7", INTERLINK, 700.0, true)).unwrap();
        Store::at(stick.clone()).delete("100", &["i1".into()]).unwrap();
        let of = |s: &Store| (s.load("100").unwrap().runs.len(), s.pictures("100").len(), s.characters().len());
        for _ in 0..2 {
            start();
            assert_eq!((of(&backup), of(&Store::at(stick.clone()))), ((4, 1, 2), (3, 1, 2)));
            assert_eq!(plain(&now()), kept(&own, "", false, Copy::Whole));
            assert_eq!(copies(&now(), &stick), json!([{ "folder": own, "missing": false }]), "and the tab says so");
        }
        // the player deletes it: the line goes too
        std::fs::remove_dir_all(&own).unwrap();
        start();
        assert_eq!(lefts(&now()), []);
        // moved out of the stick; then another one with a record of its own is under its letter
        let id = now()["history"]["dir_id"].as_str().unwrap().to_string();
        assert_eq!(go(&new), Ok("moved"));
        assert_eq!((lefts(&now()), stick.exists()), (vec![], false));
        settings.lock().unwrap()["history"]["old"] = json!(kept(&stick, &id, true, Copy::Missing));
        place::prepare(&stick, "nobody else").unwrap();
        place::leave(&stick, "nobody else").unwrap();
        Store::at(stick.clone()).put("100", &run("i8", INTERLINK, 800.0, true)).unwrap();
        start();
        assert_eq!((of(&Store::at(stick.clone())).0, of(&Store::at(new.clone())).0), (1, 3), "not joined");
        assert_eq!(plain(&now()), kept(&stick, &id, true, Copy::Missing), "the first one can come back");
        let _ = std::fs::remove_dir_all(d);
    }

    /// Everything is over there and the settings are switched, then the old folder drops out.
    #[test]
    fn an_old_folder_that_goes_away_at_the_end_keeps_its_copy() {
        let (d, _) = filled("goes-away");
        let settings = Mutex::new(json!({}));
        let now = || settings.lock().unwrap().clone();
        let (stick, away, new) = (d.join("stick").join("runs"), d.join("away"), d.join("new"));
        assert_eq!(change_folder(&d, &stick, true, &|| Ok(now()), &told(&settings), Duration::ZERO), Ok("moved"));
        let write = told(&settings);
        let pull = |own: Value| {
            let _ = std::fs::rename(&stick, &away);
            write(own)
        };
        assert_eq!(change_folder(&d, &new, true, &|| Ok(now()), &pull, Duration::ZERO), Ok("left"));
        let at = |dir: &Path| Store::at(dir.to_path_buf()).load("100").unwrap().runs.len();
        let told_of = |missing: bool| json!([{ "folder": stick, "missing": missing }]);
        assert_eq!((at(&new), at(&away), copies(&now(), &new)), (3, 3, told_of(true)));
        // (gone with its drive isn't deleted: the line stays)
        std::fs::remove_dir(d.join("stick")).unwrap();
        after_a_move(&now(), &place_in(&d, &now()), &told(&settings));
        assert_eq!(copies(&now(), &new), told_of(true));
        // moved on without it: its runs aren't forgotten
        let third = d.join("third");
        assert_eq!(change_folder(&d, &third, true, &|| Ok(now()), &told(&settings), Duration::ZERO), Ok("moved"));
        assert_eq!((copies(&now(), &third), at(&third)), (told_of(true), 3));
        let settings_then = now();
        // (something else is under that path for a while)
        std::fs::create_dir(d.join("stick")).unwrap();
        after_a_move(&now(), &place_in(&d, &now()), &told(&settings));
        assert_eq!(copies(&now(), &third), told_of(true));
        std::fs::remove_dir(d.join("stick")).unwrap();
        // back, with a run that had come late
        std::fs::create_dir(d.join("stick")).unwrap();
        std::fs::rename(&away, &stick).unwrap();
        Store::at(stick.clone()).put("100", &run("i7", INTERLINK, 700.0, true)).unwrap();
        after_a_move(&now(), &place_in(&d, &now()), &told(&settings));
        assert_eq!((at(&third), at(&stick), copies(&now(), &third)), (4, 4, told_of(false)));
        // had the player left all runs behind while it was away, none of them would follow
        let empty = d.join("empty");
        let other = Mutex::new(settings_then);
        let now2 = || other.lock().unwrap().clone();
        std::fs::rename(&stick, &away).unwrap();
        assert_eq!(change_folder(&d, &empty, false, &|| Ok(now2()), &told(&other), Duration::ZERO), Ok("moved"));
        std::fs::rename(&away, &stick).unwrap();
        after_a_move(&now2(), &place_in(&d, &now2()), &told(&other));
        assert_eq!((at(&empty), copies(&now2(), &empty)), (0, told_of(true)));
        // and still told of, until that folder is used again
        assert_eq!(change_folder(&d, &d.join("fourth"), true, &|| Ok(now()), &told(&settings), Duration::ZERO), Ok("moved"));
        assert_eq!(copies(&now(), &third), told_of(false));
        assert_eq!(change_folder(&d, &stick, true, &|| Ok(now()), &told(&settings), Duration::ZERO), Ok("moved"));
        assert_eq!((lefts(&now()), at(&stick)), (vec![], 4));
        let _ = std::fs::remove_dir_all(d);
    }

    /// As the settings are switched, another stick comes under the old one's letter. It has the same files, but isn't it.
    #[test]
    fn only_the_folder_that_was_moved_is_emptied() {
        let (d, _) = filled("swapped");
        let settings = Mutex::new(json!({}));
        let now = || settings.lock().unwrap().clone();
        let (stick, away, new) = (d.join("stick"), d.join("away"), d.join("new"));
        assert_eq!(change_folder(&d, &stick, true, &|| Ok(now()), &told(&settings), Duration::ZERO), Ok("moved"));
        let write = told(&settings);
        let swap = |own: Value| {
            if !away.exists() {
                std::fs::rename(&stick, &away).unwrap();
                place::copy(&Store::at(away.clone()), &Store::at(stick.clone()), |_, _| true).unwrap();
                place::prepare(&stick, "x").and_then(|_| place::leave(&stick, "x")).unwrap();
            }
            write(own)
        };
        assert_eq!(change_folder(&d, &new, true, &|| Ok(now()), &swap, Duration::ZERO), Ok("left"));
        assert_eq!(Store::at(stick.clone()).load("100").unwrap().runs.len(), 3);
        assert_eq!(copies(&now(), &new), json!([{ "folder": stick, "missing": true }]));
        let _ = std::fs::remove_dir_all(d);
    }

    /// A run that is deleted by the meter during a move (a fight that never began), and one that came at its very end.
    #[test]
    fn what_happens_during_a_move_happens_in_the_new_folder_too() {
        let (d, p) = filled("meanwhile");
        let settings = Mutex::new(json!({}));
        let now = || settings.lock().unwrap().clone();
        let write = told(&settings);
        let once = std::cell::Cell::new(true);
        let meanwhile = |own: Value| {
            if once.replace(false) {
                p.main().delete("100", &["i2".into()]).unwrap();
                p.main().put("100", &run("i7", INTERLINK, 700.0, true)).unwrap();
            }
            write(own)
        };
        let new = d.join("new");
        assert_eq!(change_folder(&d, &new, true, &|| Ok(now()), &meanwhile, Duration::ZERO), Ok("moved"));
        let l = Store::at(new).load("100").unwrap();
        assert_eq!(l.runs.iter().map(|r| r.id.as_str()).collect::<Vec<_>>(), ["i1", "s3", "i7"]);
        assert!(!d.join("history").exists());
        let _ = std::fs::remove_dir_all(d);
    }

    /// A full or write-protected folder is the best reason to leave it: reading it is enough.
    #[test]
    fn a_folder_that_takes_nothing_can_be_moved_out_of() {
        let (d, _) = filled("write-protected");
        let settings = Mutex::new(json!({}));
        let now = || settings.lock().unwrap().clone();
        let go = |dir: &Path| change_folder(&d, dir, true, &|| Ok(now()), &told(&settings), Duration::ZERO);
        let (full, new) = (d.join("full"), d.join("new"));
        assert_eq!(go(&full), Ok("moved"));
        let old = place_in(&d, &now());
        old.first().put("100", &run("i7", INTERLINK, 700.0, true)).unwrap();
        let may = |how: &[&str]| {
            let made = std::process::Command::new("icacls").arg(&full).args(how).output().unwrap();
            assert!(made.status.success(), "{made:?}");
        };
        may(&["/deny", "*S-1-1-0:(OI)(CI)(WD,AD,DE,DC)"]);
        let refuses = old.carry().is_err();
        let how = go(&new);
        let whole = Store::at(full.clone()).load("100").unwrap().runs.len();
        may(&["/remove:d", "*S-1-1-0"]);
        assert!(refuses);
        assert_eq!((how, whole, copies(&now(), &new)), (Ok("left"), 3, json!([{ "folder": full, "missing": false }])));
        let place = place_in(&d, &now());
        assert_eq!((place.main().load("100").unwrap().runs.len(), place.waits()), (4, false), "what waited is there too");
        let _ = std::fs::remove_dir_all(d);
    }

    /// The button over the game writes its own setting at any time.
    #[test]
    fn a_move_writes_only_its_own_settings() {
        let (d, _) = filled("beside");
        let settings = Mutex::new(json!({ "history": { "paused": false } }));
        let now = || settings.lock().unwrap().clone();
        let write = told(&settings);
        let first = std::cell::Cell::new(true);
        let pressed = |own: Value| {
            if first.replace(false) {
                settings.lock().unwrap()["history"]["paused"] = json!(true);
            }
            write(own)
        };
        assert_eq!(change_folder(&d, &d.join("a"), true, &|| Ok(now()), &pressed, Duration::ZERO), Ok("moved"));
        assert_eq!(now()["history"]["paused"], true);
        let _ = std::fs::remove_dir_all(d);
    }

    /// A move that broke off before its end, and before the next start another aLogs used the old folder. What it did there
    /// is its own, also when it has left again.
    #[test]
    fn what_another_alogs_did_in_an_old_folder_stays_there() {
        for (n, left_again) in [false, true].into_iter().enumerate() {
            for deletes in [false, true] {
                let (d, p) = filled(&format!("guest-{n}{deletes}"));
                let (old, new) = (d.join("old"), d.join("new"));
                let id = place::prepare(&old, "me").unwrap();
                let (from, to) = (Store::at(old.clone()), Store::at(new.clone()));
                place::copy(p.main(), &from, |_, _| true).unwrap();
                let new_id = place::prepare(&new, "me").unwrap();
                place::copy(&from, &to, |_, _| true).unwrap();
                let left = Left { dir: old.clone(), id, late: true, copy: Copy::Missing, until: None, uses: place::uses(&old).unwrap(), left: Some(900.0) };
                let settings = Mutex::new(json!({ "history": { "here": "me", "dir": new, "dir_id": new_id, "old": [left] } }));
                let before: Vec<_> = to.characters().iter().map(|u| to.load(u).unwrap().runs).collect();
                place::leave(&old, "me").unwrap();
                place::prepare(&old, "another").unwrap();
                if deletes {
                    from.characters().iter().for_each(|u| from.delete_all(u).unwrap());
                } else {
                    let mut open = run("n2", INTERLINK, 850.0, true);
                    open.ended = None;
                    from.put_all("100", &[run("n1", INTERLINK, 950.0, true), open]).unwrap();
                    from.put("300", &run("n3", INTERLINK, 950.0, true)).unwrap();
                }
                if left_again {
                    place::leave(&old, "another").unwrap();
                }
                let now = || settings.lock().unwrap().clone();
                after_a_move(&now(), &place_in(&d, &now()), &told(&settings));
                assert_eq!(to.characters().iter().map(|u| to.load(u).unwrap().runs).collect::<Vec<_>>(), before, "left {left_again}, deletes {deletes}");
                assert_eq!(lefts(&now()), [], "and it is no copy to delete");
                let _ = std::fs::remove_dir_all(d);
            }
        }
    }

    /// Two characters, one of whom can't be proven whole in the new folder (it knows more of a run there): the other one's
    /// files are gone by then, and that is no folder that went away.
    #[test]
    fn a_folder_with_two_characters_that_stays_is_a_copy_and_not_missing() {
        let (d, p) = filled("two-stay");
        let new = d.join("new");
        let of = p.main().characters();
        assert_eq!(of.len(), 2);
        let mut more = p.main().load(&of[1]).unwrap().runs[0].clone();
        more.team_dps = Some(77);
        (more.damage, more.stars) = (Some(7), Some(9));
        Store::at(new.clone()).put(&of[1], &more).unwrap();
        let settings = Mutex::new(json!({}));
        let now = || settings.lock().unwrap().clone();
        // (what a meter writes at the last moment comes along without another start)
        let write = told(&settings);
        let late = |own: Value| {
            if own.get("dir").is_some() {
                p.main().put(&of[1], &run("late", INTERLINK, 990.0, true)).unwrap();
            }
            write(own)
        };
        assert_eq!(change_folder(&d, &new, true, &|| Ok(now()), &late, Duration::ZERO), Ok("left"));
        assert_eq!(copies(&now(), &new), json!([{ "folder": d.join("history"), "missing": false }]));
        assert!(Store::at(new).load(&of[1]).unwrap().runs.iter().any(|r| r.id == "late"));
        let _ = std::fs::remove_dir_all(d);
    }

    /// Another aLogs begins to use what the tab calls a copy: the page's next look takes the line away, without a start.
    #[test]
    fn a_copy_somebody_begins_to_use_is_none_any_more() {
        let (d, p) = filled("used-again");
        let old = d.join("old");
        let id = place::prepare(&old, "me").unwrap();
        place::copy(p.main(), &Store::at(old.clone()), |_, _| true).unwrap();
        let left = Left { dir: old.clone(), id, late: true, copy: Copy::Whole, until: None, uses: place::uses(&old).unwrap(), left: None };
        place::leave(&old, "me").unwrap();
        let settings = Mutex::new(json!({ "history": { "here": "me", "old": [left] } }));
        let now = || settings.lock().unwrap().clone();
        still_copies(&now(), &|_| panic!("nothing to save")).unwrap();
        assert_eq!(copies(&now(), &d.join("x")).as_array().unwrap().len(), 1);
        place::prepare(&old, "another").unwrap();
        still_copies(&now(), &told(&settings)).unwrap();
        assert_eq!(copies(&now(), &d.join("x")), json!([]));
        assert!(lefts(&now())[0].late, "but what came late is still fetched");
        let _ = std::fs::remove_dir_all(d);
    }

    /// The folder is on a network drive that hangs: one wait for it, and what was said of it stays.
    #[test]
    fn a_copy_that_doesnt_answer_costs_one_wait() {
        let d = dir("hangs");
        let l = Left { dir: d.clone(), id: "x".into(), late: false, copy: Copy::Whole, until: None, uses: 0, left: None };
        fs::watch(&d, std::sync::Arc::new(|_, _| { std::thread::sleep(ANSWERS * 4); Ok(()) }));
        let t0 = Instant::now();
        assert!(l.only_a_copy("me"));
        assert!(t0.elapsed() < ANSWERS * 2);
        fs::unwatch(&d);
        let _ = std::fs::remove_dir_all(d);
    }

    /// A carrier that hung on a slow drive brings its run to the old folder while that is being emptied: before its mark
    /// goes, or after the last look at it. The run never stays where nobody looks.
    #[test]
    fn a_run_brought_to_a_folder_being_emptied_isnt_left_there() {
        use std::sync::{Arc, Condvar};
        for before_the_mark in [true, false] {
            let (d, p) = filled(&format!("emptied-{before_the_mark}"));
            let (old, new) = (Store::at(d.join("old")), Store::at(d.join("new")));
            let id = place::prepare(old.dir(), "me").unwrap();
            place::copy(p.main(), &old, |_, _| true).unwrap();
            let mut copied = place::copy(&old, &new, |_, _| true).unwrap();
            let p = Place::new(&d.join("data"), Some(old.dir())).marked(Some(&id));
            p.first().put("100", &run("late", INTERLINK, 990.0, true)).unwrap();
            // 1: the carrier has found the folder and is about to write; 2: it may; 3: it is done
            let turn = Arc::new((Mutex::new(0), Condvar::new()));
            let set = |t: &(Mutex<i32>, Condvar), n| { *t.0.lock().unwrap() = n; t.1.notify_all(); };
            let wait = |t: &(Mutex<i32>, Condvar), n| drop(t.1.wait_timeout_while(t.0.lock().unwrap(), Duration::from_secs(20), |x| *x < n).unwrap());
            let (hears, at) = (turn.clone(), if before_the_mark { place::MARK } else { ".lock" });
            fs::watch(old.dir(), Arc::new(move |what, path| {
                let now = *hears.0.lock().unwrap();
                if std::thread::current().name() == Some("carrier") {
                    if what == "lock" && now == 0 {
                        set(&hears, 1);
                        wait(&hears, 2);
                    }
                } else if what == "remove" && now == 1 && path.ends_with(at) {
                    set(&hears, 2);
                    wait(&hears, 3);
                }
                Ok(())
            }));
            let (q, done) = (p.clone(), turn.clone());
            let carrier = std::thread::Builder::new().name("carrier".into()).spawn(move || { let _ = q.carry(); set(&done, 3); }).unwrap();
            wait(&turn, 1);
            let emptied = place::remove_copied(&old, &new, &mut copied).unwrap();
            carrier.join().unwrap();
            fs::unwatch(old.dir());
            assert_eq!(emptied, !before_the_mark);
            if !emptied {
                assert!(p.there(), "it is a folder in use again");
                place::bring_late(&old, &new, Some(&copied)).unwrap();
            }
            let has = |s: &Store| s.load("100").unwrap().runs.iter().any(|r| r.id == "late");
            assert!(has(&new) || has(p.waiting()), "before the mark: {before_the_mark}");
            let _ = std::fs::remove_dir_all(d);
        }
    }

    /// The chosen folder is on a network drive that hangs. Another one can be picked all the same, soon.
    #[test]
    fn leaving_a_folder_that_hangs_doesnt_wait_for_it() {
        let (d, p) = filled("leave-hanging");
        let (old, new) = (dir("hanging"), dir("instead"));
        let id = place::prepare(&old, "me").unwrap();
        place::copy(p.main(), &Store::at(old.clone()), |_, _| true).unwrap();
        let settings = Mutex::new(json!({ "history": { "here": "me", "dir": old, "dir_id": id } }));
        let now = || settings.lock().unwrap().clone();
        fs::watch(&old, std::sync::Arc::new(|_, _| { std::thread::sleep(Duration::from_secs(60)); Ok(()) }));
        let t0 = Instant::now();
        let picked = what_of(&place_in(&d, &now()), false, &new, &d, "me").unwrap();
        assert_eq!((&picked["inside"], &picked["dir"]), (&json!(false), &json!(new)));
        assert_eq!(change_folder(&d, &new, false, &|| Ok(now()), &told(&settings), Duration::ZERO), Ok("moved"));
        assert!(t0.elapsed() < Duration::from_secs(20), "{:?}", t0.elapsed());
        assert_eq!(place_in(&d, &now()).main().dir(), new);
        fs::unwatch(&old);
        for x in [d, old, new] {
            let _ = std::fs::remove_dir_all(x);
        }
    }
}

#[cfg(test)]
#[path = "history_model.rs"]
mod model;
