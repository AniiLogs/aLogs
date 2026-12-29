//! The Run History page (docs/run-history.md): the player's own local record of attempts and clears, which the meter
//! writes and this page shows, deletes from, moves and exports. All of it stays on this PC: nothing here goes anywhere,
//! and no other part of the app reads the record (alogs-meter's tests/history_apart.rs holds that). One thing comes
//! from outside it: the list of runs the site has, so that a run can be opened there.

use alogs_history::place::{self, within, Place};
use alogs_history::stats::{self, Filter};
use alogs_history::store::{Loaded, Page, Store};
use alogs_history::{Choice, Outcome, State, KINDS, PARTS, SIM};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant};
use tauri::{AppHandle, Manager};

/// A folder that doesn't answer in this time is taken for gone.
const ANSWERS: Duration = Duration::from_millis(2500);
/// The website. Its pages open in the player's browser, never in here.
const SITE: &str = "https://aniilogs.app/"; // (the only address the record knows)
const OWN_RUNS: &str = "?view=profile&history=1";
/// The meter looks at the settings once a second: after this it writes to the new folder.
const METER_HEARS: Duration = Duration::from_secs(4);

/// One change of the settings at a time (two switches one after the other share a list; a move changes them too).
static ONE: Mutex<()> = Mutex::new(());

fn folder(settings: &Value) -> Option<PathBuf> {
    settings["history"]["dir"].as_str().filter(|d| !d.is_empty()).map(PathBuf::from)
}

fn place_of(settings: &Value) -> Place {
    Place::new(&crate::data_dir(), folder(settings).as_deref())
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

fn show_earlier(settings: &Value) -> bool {
    settings["history"]["show_earlier"].as_bool().unwrap_or(true)
}

/// Changes whenever a character's file does, or its pictures (a run's comes a moment after its line), or the folder
/// goes away or comes back.
fn stamp(place: &Place, there: bool, uid: &str) -> String {
    let look = |p: Option<PathBuf>| {
        let meta = p.and_then(|p| std::fs::metadata(p).ok());
        let changed = meta.as_ref().and_then(|m| m.modified().ok()).and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok());
        format!("{} {}", meta.map_or(0, |m| m.len()), changed.map_or(0, |d| d.as_nanos()))
    };
    let of = |s: &Store| format!("{} {}", look(s.path(uid)), look(s.pictures_dir(uid)));
    let main = if there { of(place.main()) } else { "away".into() };
    format!("{uid} {} {main} {}", place.main().dir().display(), of(place.waiting()))
}

/// The characters with a record and the one being played, and the one to show: the one asked for, else the one being
/// played, else the one recorded last.
fn whose(place: &Place, there: bool, asked: Option<&str>, playing: Option<String>) -> (Vec<String>, Option<String>) {
    let mut uids = place.characters(there);
    if let Some(p) = playing.clone().filter(|p| place.main().path(p).is_some() && !uids.contains(p)) {
        uids.push(p);
    }
    let changed = |s: &Store, u: &str| s.path(u).and_then(|p| std::fs::metadata(p).ok()?.modified().ok());
    let last = |u: &&String| changed(place.waiting(), u).max(if there { changed(place.main(), u) } else { None });
    let uid = asked.filter(|a| uids.iter().any(|u| u == a)).map(str::to_string).or(playing.filter(|p| uids.contains(p))).or_else(|| uids.iter().max_by_key(last).cloned());
    (uids, uid)
}

/// The runs the site has taken, by the run's id here, each with its page there. What sends writes that list
/// (`logs/sent_runs.json`); nothing of the record is ever told the other way.
fn on_the_site(data: &Path, uid: &str, runs: &[alogs_history::Run]) -> HashMap<String, Option<String>> {
    let list: Value = std::fs::read(data.join("logs").join("sent_runs.json")).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
    let mut out = HashMap::new();
    for s in list["runs"].as_array().into_iter().flatten() {
        let theirs = s["gameUid"].as_str().map(str::to_string).or_else(|| s["gameUid"].as_i64().map(|n| n.to_string()));
        if theirs.as_deref() != Some(uid) {
            continue;
        }
        let run = match s["kind"].as_str() {
            Some("interlink_run") => s["clientRunId"].as_str().map(alogs_history::import::fight_id),
            // a Holo Battle Sim win has no id of its own before it is sent: it goes by its time, soon after the end
            Some("sim_run") => s["at"].as_f64().and_then(|at| {
                let after = |r: &&alogs_history::Run| at - r.ended.unwrap_or(f64::MIN);
                runs.iter().filter(|r| r.kind == SIM && r.result == Some(Outcome::Cleared) && (-5.0..600.0).contains(&after(r))).min_by(|a, b| after(a).total_cmp(&after(b))).map(|r| r.id.clone())
            }),
            _ => None,
        };
        if let Some(id) = run {
            out.insert(id, s["link"].as_str().filter(|l| fine(l)).map(str::to_string));
        }
    }
    out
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
    let stamp = uid.as_deref().map_or(String::new(), |u| stamp(place, there, u));
    let (loaded, there) = uid.as_deref().map(|u| read(place, there, u)).transpose()?.unwrap_or((Loaded::default(), there));
    let of_kind = |id: &str| loaded.runs.iter().filter(|r| r.kind == id).count();
    let kinds: Vec<Value> = KINDS
        .iter()
        .filter(|k| k.state != State::Hidden)
        .map(|k| json!({ "id": k.id, "name": k.name, "read": k.state == State::Recorded, "on": choice.shows(k.id), "runs": of_kind(k.id) }))
        .collect();
    let (runs, earlier) = (loaded.runs.len(), loaded.runs.iter().filter(|r| r.earlier).count());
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
            v
        })
        .collect();
    let page = json!({ "totals": list.totals, "earlier": list.earlier, "bosses": list.bosses, "rows": rows });
    let parts: Vec<Value> = PARTS.iter().map(|p| json!({ "id": p, "on": choice.keeps(p) })).collect();
    Ok(json!({
        "on": choice.on, "show_earlier": show_earlier(settings), "kinds": kinds, "parts": parts, "uid": uid, "stamp": stamp,
        "characters": uids, "runs": runs, "shown": shown, "earlier_runs": earlier, "newer": loaded.newer,
        "folder": place.main().dir(), "chosen": place.is_chosen(), "there": there, "page": page,
    }))
}

/// What waits for a folder that is there goes to it now, once at a time (the meter does it too, while it writes).
fn carry(place: &Place) {
    static BUSY: AtomicBool = AtomicBool::new(false);
    if place.waits() && !BUSY.swap(true, Ordering::SeqCst) {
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
    let settings = crate::read_settings();
    let place = place_of(&settings);
    let there = reach(&place);
    if there {
        carry(&place);
    }
    for store in [Some(place.waiting()), there.then_some(place.main())].into_iter().flatten() {
        let pictures = store.dir().join("pictures");
        if pictures.is_dir() {
            let _ = app.asset_protocol_scope().allow_directory(&pictures, true); // the page may show the small pictures
        }
    }
    let mut v = page_of(&crate::data_dir(), &place, there, &settings, uid.as_deref(), crate::accounts::playing(), &filter, limit)?;
    let named: Vec<Value> = v["characters"].as_array().into_iter().flatten().filter_map(Value::as_str).map(|u| json!({ "uid": u, "name": crate::accounts::name_of(u) })).collect();
    v["characters"] = json!(named);
    Ok(v)
}

/// A cheap look at whether the open page is still right: the character it would show, and its file.
#[tauri::command(async)]
pub fn history_stamp(uid: Option<String>) -> String {
    let place = place_of(&crate::read_settings());
    let there = reach(&place);
    whose(&place, there, uid.as_deref(), crate::accounts::playing()).1.map_or(String::new(), |u| stamp(&place, there, &u))
}

/// How much room it all takes and what of, for the options: every character's.
#[tauri::command(async)]
pub fn history_space() -> Result<Value, String> {
    let place = place_of(&crate::read_settings());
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
    crate::write_setting(at, want.clone());
    if crate::read_settings().pointer(at) == Some(&want) { Ok(()) } else { Err(alogs_i18n::t("history.not_saved")) }
}

/// The page's switches: a kind's, a part's, `earlier` for the earlier runs, or all of it without a name.
#[tauri::command(async)]
pub fn history_switch(what: Option<String>, on: bool) -> Result<(), String> {
    let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
    let choice = choice(&crate::read_settings());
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

/// Deletes one run and its pictures, for good.
#[tauri::command(async)]
pub fn history_delete(uid: String, id: String) -> Result<(), String> {
    let place = place_of(&crate::read_settings());
    let there = reach(&place);
    place.delete(&uid, &[id], there).map_err(|e| e.to_string())
}

fn delete_all(place: &Place, uid: Option<&str>, now: f64) -> std::io::Result<()> {
    let uids = uid.map_or_else(|| place.characters(true), |u| vec![u.to_string()]);
    uids.iter().try_for_each(|u| place.delete_all(u, now))
}

/// Deletes every run of a character, or with none given of all of them, for good.
#[tauri::command(async)]
pub fn history_delete_all(uid: Option<String>) -> Result<(), String> {
    delete_all(&usable(&crate::read_settings())?, uid.as_deref(), now()).map_err(|e| e.to_string())
}

/// Takes a part (a picture, the team mates) out of every run that has it, for good.
#[tauri::command(async)]
pub fn history_delete_part(part: String) -> Result<(), String> {
    usable(&crate::read_settings())?.drop_part(&part).map_err(|e| e.to_string())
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
    let settings = crate::read_settings();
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
    open(usable(&crate::read_settings())?.main().dir()).map_err(|e| e.to_string())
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
        let place = place_of(&crate::read_settings());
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

/// Lets the player pick a folder and says what using it would mean. Nothing changes yet.
#[tauri::command(async)]
pub fn history_pick_folder() -> Result<Option<Value>, String> {
    let Some(picked) = ask_folder(&alogs_i18n::t("history.folder.pick"))? else { return Ok(None) };
    let old = place_of(&crate::read_settings());
    what_of(&old, reach(&old), &picked, &crate::data_dir()).map(Some).map_err(failed)
}

fn failed(e: std::io::Error) -> String {
    alogs_i18n::tf("history.move.failed", &[("error", &e)])
}

fn what_of(old: &Place, there: bool, picked: &Path, data: &Path) -> std::io::Result<Value> {
    // picked again itself, or the folder it is in: nothing to change
    let (dir, now) = (place::folder_for(picked)?, old.main().dir());
    let same = |a: &Path, b: &Path| place::overlap(a, b) && a.components().count() == b.components().count();
    let home = Store::new(data);
    if same(&dir, now) || same(picked, now) {
        return Ok(json!({ "dir": now, "same": true }));
    }
    // aLogs' own folder is always a choice, also from inside; any other one mustn't lie in the record's or around it
    let dir = if same(picked, home.dir()) { home.dir().to_path_buf() } else { dir };
    let inside = place::overlap(&dir, now) || (dir != home.dir() && place::overlap(&dir, data));
    let runs = |s: &Store| s.characters().iter().filter_map(|u| s.load(u).ok()).map(|l| l.runs.len()).sum::<usize>();
    Ok(json!({ "dir": dir, "from": now, "same": false, "inside": inside, "there": there, "holds": runs(&Store::at(dir.clone())), "has": place::holds_records(&dir)?, "runs": if there { runs(old.main()) } else { 0 } }))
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
/// taken away from the old one. The answer is `moved`, `stopped` (everything is as it was), or `left` (the new folder
/// has it all, but the old copy couldn't be taken away; that is tried again at the next start).
#[tauri::command(async)]
pub fn history_move(dir: PathBuf, take: bool) -> Result<&'static str, String> {
    let busy = moving(|m| m.is_some() || { *m = Some(Moving { step: "copy", ..Moving::default() }); false });
    if busy {
        return Err(alogs_i18n::t("history.move.busy"));
    }
    let done = change_folder(&crate::data_dir(), &dir, take, &crate::read_settings, &|own| save("/history", own), METER_HEARS);
    moving(|m| *m = None);
    done
}

/// (`settings` and `save`, of the `history` part: the settings file, or a test's)
fn change_folder(data: &Path, dir: &Path, take: bool, settings: &dyn Fn() -> Value, save: &dyn Fn(Value) -> Result<(), String>, hears: Duration) -> Result<&'static str, String> {
    let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
    let old = Place::new(data, folder(&settings()).as_deref());
    let to = Store::at(dir.to_path_buf());
    let home = dir == Store::new(data).dir();
    if place::overlap(old.main().dir(), dir) {
        return Err(alogs_i18n::t("history.move.inside"));
    }
    // (an earlier move's old copy that couldn't be taken away: once more, before it is forgotten)
    if let Some(from) = settings()["history"]["moved_from"].as_str().map(PathBuf::from).filter(|f| !place::overlap(f, old.main().dir())) {
        if old.there() {
            let _ = place::remove_moved(&Store::at(from), old.main(), moved_at(&settings()));
        }
    }
    let new = !place::holds_records(dir).map_err(failed)?;
    let began = now();
    if !home {
        place::prepare(dir).map_err(failed)?;
    }
    let put = |own: &mut dyn FnMut(&mut serde_json::Map<String, Value>)| {
        let mut h = settings()["history"].as_object().cloned().unwrap_or_default();
        own(&mut h);
        save(Value::Object(h))
    };
    let change = |from: Value| {
        put(&mut |h| {
            h.insert("dir".into(), if home { json!("") } else { json!(dir) });
            h.insert("moved_from".into(), from.clone());
            h.insert("moved_at".into(), json!(began));
        })
    };
    if !take {
        return change(Value::Null).map(|()| "moved").inspect_err(|_| if new { place::undo_copy(&to) });
    }
    if !old.there() {
        return Err(away(&old));
    }
    let copied = old.carry().and_then(|()| {
        place::copy(old.main(), &to, |done, of| {
            moving(|m| m.as_mut().is_none_or(|m| {
                (m.done, m.of) = (done, of);
                !m.stop
            }))
        })
    });
    if let Err(e) = copied {
        if new {
            place::undo_copy(&to);
        }
        return if e.kind() == std::io::ErrorKind::Interrupted { Ok("stopped") } else { Err(failed(e)) };
    }
    moving(|m| if let Some(m) = m { m.step = "remove" });
    change(json!(old.main().dir())).inspect_err(|_| if new { place::undo_copy(&to) })?;
    std::thread::sleep(hears);
    // (`moved_from` stays until the next start, which looks once more: a line on its way to the old folder comes along)
    Ok(if place::remove_moved(old.main(), &to, began).is_ok() { "moved" } else { "left" })
}

/// When the copy of the last move began (unix s).
fn moved_at(settings: &Value) -> f64 {
    settings["history"]["moved_at"].as_f64().unwrap_or(0.0)
}

/// At the app's start: ends a move that was broken off after everything was copied, and joins what waited.
pub fn start() {
    std::thread::spawn(|| {
        let place = place_of(&crate::read_settings());
        if !reach(&place) {
            return;
        }
        let _ = place.carry();
        // (a move the player begins meanwhile waits, or was first: then its folders count)
        let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
        let settings = crate::read_settings();
        let place = place_of(&settings);
        if !reach(&place) {
            return;
        }
        if let Some(from) = settings["history"]["moved_from"].as_str().map(PathBuf::from) {
            let old = Store::at(from);
            let elsewhere = !place::overlap(old.dir(), place.main().dir());
            if !elsewhere || place::remove_moved(&old, place.main(), moved_at(&settings)).is_ok() {
                let _ = save("/history/moved_from", Value::Null);
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use alogs_history::{Run, INTERLINK};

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

    fn filled(name: &str) -> (PathBuf, Place) {
        let d = dir(name);
        let p = Place::new(&d, None);
        p.main().put_all("100", &[run("i1", INTERLINK, 100.0, true), run("i2", INTERLINK, 90.0, false), run("s3", SIM, 300.0, true)]).unwrap();
        p.main().put_all("200", &[run("i9", INTERLINK, 900.0, true)]).unwrap();
        (d, p)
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
        delete_all(&p, Some("100"), 1000.0).unwrap();
        assert_eq!((left("100"), left("200")), (0, 1));
        delete_all(&p, None, 1000.0).unwrap();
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

    /// The settings as a file that can refuse.
    fn told(settings: &Mutex<Value>) -> impl Fn(Value) -> Result<(), String> + '_ {
        move |own| { settings.lock().unwrap()["history"] = own; Ok(()) }
    }

    #[test]
    fn a_folder_is_changed_with_and_without_its_runs() {
        let (d, p) = filled("move");
        p.main().put_picture("100", "s3", Page::Result, b"jpeg").unwrap();
        let settings = Mutex::new(json!({ "history": { "off": [SIM] }, "other": 1 }));
        let now = || settings.lock().unwrap().clone();
        let (a, b) = (d.join("elsewhere").join("a"), d.join("elsewhere").join("b"));
        let go = |dir: &Path, take: bool| change_folder(&d, dir, take, &now, &told(&settings), Duration::ZERO);
        // refused by the settings: nothing moved, and the copy is gone again
        assert!(change_folder(&d, &a, true, &now, &|_| Err("full".into()), Duration::ZERO).is_err());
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
        place::prepare(p.main().dir()).unwrap();
        let ours = what_of(&own, true, &d.join("history"), &data).unwrap();
        assert_eq!((ours["holds"].as_u64(), ours["runs"].as_u64(), ours["inside"].as_bool(), ours["same"].as_bool()), (Some(4), Some(1), Some(false), Some(false)));
        assert_eq!(what_of(&own, true, own.main().dir(), &data).unwrap()["same"], true);
        assert_eq!(what_of(&own, true, &data.join("logs"), &data).unwrap()["inside"], true, "never in aLogs' other files");
        let chosen = Place::new(&data, Some(p.main().dir()));
        assert_eq!(what_of(&chosen, true, own.main().dir(), &data).unwrap()["inside"], false, "back to aLogs' own is fine");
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
}
