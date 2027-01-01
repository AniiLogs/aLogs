//! Bringing the runs of the player's own AniiLogs account into the record (docs/run-history.md, "From AniiLogs").
//! `site_runs.rs` asks the site and hands over what it answers; what that means, and what is missing here, is
//! `alogs_history::from_site`'s; this puts it into the record. One way only: nothing of the record goes there, not even
//! how many runs it has.

use super::*;
use crate::site_runs::{self, Fault, Site};
use alogs_history::from_site::{self, Clock, Here, Missing, Picture, Theirs};
use alogs_history::range::{self, Range};
use std::collections::BTreeSet;
use std::sync::Arc;
use std::sync::atomic::AtomicUsize;

/// What was asked is good for this long.
const FRESH: Duration = Duration::from_secs(600);
/// Pictures at a time.
const AT_ONCE: usize = 4;
/// The meter's small pictures: the same size and quality.
const WIDTH: u32 = 960;
const QUALITY: u8 = 70;
/// The waits before a request is tried again.
const AGAIN: [Duration; 3] = [Duration::from_secs(1), Duration::from_secs(4), Duration::from_secs(15)];
/// After so many that the site is too busy for, one after another, it is enough for now.
const TOO_BUSY: usize = 8;
/// What waits for the player's own folder goes there this often meanwhile.
const CARRY_EVERY: Duration = Duration::from_secs(5);

/// How it stands, for the page.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize)]
pub struct Progress {
    pub busy: bool,
    /// Pictures: how many are through, of how many.
    pub done: usize,
    pub of: usize,
    /// Added so far.
    pub runs: usize,
    pub pictures: usize,
    /// How the last one ended: "done", "stopped", "away", "refused", "folder", "failed".
    pub how: &'static str,
}

static NOW: Mutex<Option<Progress>> = Mutex::new(None);
static STOP: AtomicBool = AtomicBool::new(false);
/// What the site said, when, by which sign-ins (`sign_ins`), and what kept it from saying so of everybody.
static SAID: Mutex<Option<(Instant, String, Said, Option<&'static str>)>> = Mutex::new(None);
/// Pictures the site doesn't have after all, or that aren't any: not counted as missing until aLogs starts again.
static NOT_TO_BE_HAD: Mutex<BTreeSet<String>> = Mutex::new(BTreeSet::new());

fn hold<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// The site's answer for one of the player's characters.
type Said = Vec<(String, Vec<Value>)>;

/// Where it happens; the tests have one of their own.
struct World<'a> {
    data: &'a Path,
    settings: &'a (dyn Fn() -> Result<Value, String> + Sync),
    site: &'a (dyn Fn(&str) -> Option<Box<dyn Site>> + Sync),
    /// The characters with a sign-in of their own, and as of when that is.
    who: Vec<String>,
    as_of: String,
    go: &'a (dyn Fn() -> bool + Sync),
    waits: &'a [Duration],
    not_to_be_had: &'a Mutex<BTreeSet<String>>,
}

fn digits(at: f64) -> String {
    local(at).chars().filter(char::is_ascii_digit).collect()
}

fn unix(digits: &str) -> Option<f64> {
    use chrono::TimeZone;
    let t = chrono::NaiveDateTime::parse_from_str(digits, "%Y%m%d%H%M%S").ok()?;
    chrono::Local.from_local_datetime(&t).earliest().map(|t| t.timestamp() as f64)
}

const CLOCK: Clock = Clock { digits: &digits, unix: &unix };

fn word(f: Fault) -> &'static str {
    if f == Fault::SignIn { "refused" } else { "away" }
}

/// The time the player chose, as the page has it: `all`, `season`, `days` (`n` of them) or `dates` (one may be empty).
#[derive(serde::Deserialize)]
pub struct Chosen {
    kind: String,
    #[serde(default)]
    n: u32,
    #[serde(default)]
    from: String,
    #[serde(default)]
    to: String,
}

impl Chosen {
    /// None: it is no time at all, and nothing is wanted.
    fn range(&self, now: f64) -> Option<Range> {
        match self.kind.as_str() {
            "all" => Some(Range::ALL),
            "season" => Some(Range { from: range::season(now).since, ..Range::ALL }),
            "days" if self.n > 0 => Some(Range::days(self.n, now)),
            "dates" => Range::dates(&self.from, &self.to, &CLOCK),
            _ => None,
        }
    }
}

/// What is missing here of the time that was chosen, how many runs the site has of it, and how many of those are older than
/// runs are kept (they aren't got).
struct Lacks {
    missing: Missing,
    there: usize,
    old: usize,
}

impl World<'_> {
    /// Asks again when the site is busy or gone for a moment.
    fn asked<T>(&self, ask: impl Fn() -> Result<T, Fault>) -> Result<T, Fault> {
        for wait in self.waits {
            let fault = match ask() {
                Err(f @ (Fault::Busy | Fault::Away)) if (self.go)() => f,
                answer => return answer,
            };
            let t0 = Instant::now();
            while t0.elapsed() < *wait && (self.go)() {
                std::thread::sleep(Duration::from_millis(50).min(*wait));
            }
            if !(self.go)() {
                return Err(fault);
            }
        }
        ask()
    }

    /// Every run the site has of these characters, and what kept it from saying so of the others. An error only when it
    /// says nothing of any of them.
    fn said(&self) -> Result<(Said, Option<&'static str>), &'static str> {
        let (mut out, mut fault) = (vec![], None);
        for uid in &self.who {
            let Some(site) = (self.site)(uid) else { continue };
            match self.asked(|| site_runs::all(&*site, uid, self.go)) {
                Ok(runs) => out.push((uid.clone(), runs)),
                Err(Fault::NotItsOwn) => {}
                Err(f) => fault = fault.or(Some(word(f))),
            }
        }
        match fault {
            Some(f) if out.is_empty() => Err(f),
            _ => Ok((out, fault)),
        }
    }

    /// The record's folder as it is now. None: it is away, or the settings can't be read.
    fn place(&self) -> Option<(Place, Choice)> {
        let settings = (self.settings)().ok()?;
        let place = place_in(self.data, &settings);
        reach(&place).then(|| (place, choice(&settings)))
    }

    fn missing(&self, uid: &str, said: &[Value], range: Range) -> Option<Lacks> {
        let (place, choice) = self.place()?;
        let kept_since = kept_since(&(self.settings)().ok()?).unwrap_or(f64::NEG_INFINITY);
        // (noted when the older files were taken over: from then on the record saw runs itself)
        let noted = std::fs::metadata(self.data.join("history-taken-over").join(uid)).and_then(|m| m.modified()).ok();
        let since = noted.and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map_or(f64::INFINITY, |d| d.as_secs_f64());
        let who = uid.to_string();
        let here = within(ANSWERS * 4, move || Here::read(&place, &who, since).ok())??;
        let theirs: Vec<Theirs> = said.iter().filter_map(|v| from_site::read(v, &CLOCK)).collect();
        let old = |r: &Run| r.older_than(kept_since);
        let of_it = || theirs.iter().map(|t| &t.run).filter(|r| choice.records(&r.kind) && range.has(r.at));
        let (there, too_old) = (of_it().count(), of_it().filter(|r| old(r)).count());
        let mut m = from_site::missing_of(&theirs, &here, &choice, &CLOCK, &|r| range.has(r.at) && !old(r));
        let not = hold(self.not_to_be_had);
        m.pictures.retain(|p| !not.contains(&name(uid, p)));
        Some(Lacks { missing: m, there, old: too_old })
    }

    /// Runs first, all at once, then their pictures, the newest first. `tell` hears how far it is.
    fn bring(&self, said: &Said, range: Range, tell: &(dyn Fn(&dyn Fn(&mut Progress)) + Sync)) -> &'static str {
        let mut pictures: Vec<(&str, Picture)> = vec![];
        let Some(folder) = self.place().map(|(p, _)| p.main().dir().to_path_buf()) else { return "folder" };
        // (signed out or switched off since the site was asked: nothing of it is written)
        let its_own = |uid: &str| (self.site)(uid).is_some();
        for (uid, runs) in said.iter().filter(|(u, _)| its_own(u)) {
            if !(self.go)() {
                return "stopped";
            }
            let (_one, _edits) = (hold(&ONE), hold(&EDITS)); // (no folder is changed and nothing deleted meanwhile)
            let Some(Lacks { missing, .. }) = self.missing(uid, runs, range) else { return "folder" };
            let Some((place, _)) = self.place() else { return "folder" };
            let write: Vec<Run> = missing.runs.iter().chain(&missing.filled).cloned().collect();
            if !write.is_empty() && place.first().put_all(uid, &write).is_err() {
                return "failed";
            }
            tell(&|p| p.runs += missing.runs.len());
            pictures.extend(missing.pictures.into_iter().map(|p| (uid.as_str(), p)));
        }
        for (uid, runs) in said.iter().filter(|(u, _)| its_own(u)) {
            // (so that the earlier ones open on the site too; the meter may have the list at this moment)
            for _ in 0..15 {
                if site_runs::note(self.data, uid, runs).is_ok() || !(self.go)() {
                    break;
                }
                std::thread::sleep(Duration::from_millis(100));
            }
        }
        tell(&|p| p.of = pictures.len());
        let (next, busy, ended) = (AtomicUsize::new(0), AtomicUsize::new(0), Mutex::new(None::<&'static str>));
        let sites: HashMap<&str, Box<dyn Site>> = said.iter().filter_map(|(u, _)| Some((u.as_str(), (self.site)(u)?))).collect();
        let on = || (self.go)() && hold(&ended).is_none();
        let carrying = Arc::new(AtomicBool::new(false));
        std::thread::scope(|s| {
            let workers: Vec<_> = (0..AT_ONCE.min(pictures.len()))
                .map(|_| {
                    s.spawn(|| {
                        quietly();
                        while on() {
                            let Some((uid, p)) = pictures.get(next.fetch_add(1, Ordering::SeqCst)) else { return };
                            let Some(site) = sites.get(uid) else { continue };
                            match self.one(&**site, uid, p, &folder) {
                                Ok(kept) => {
                                    busy.store(0, Ordering::SeqCst);
                                    tell(&|t| (t.done, t.pictures) = (t.done + 1, t.pictures + usize::from(kept)));
                                }
                                // (one the site can't give now doesn't keep the older ones away)
                                Err("busy") if busy.fetch_add(1, Ordering::SeqCst) < TOO_BUSY => tell(&|t| t.done += 1),
                                Err("busy") => {
                                    hold(&ended).get_or_insert("away");
                                }
                                Err(why) => {
                                    hold(&ended).get_or_insert(why);
                                }
                            }
                        }
                    })
                })
                .collect();
            let mut carried = Instant::now();
            let _ = self.carry(&carrying);
            while workers.iter().any(|w| !w.is_finished()) {
                std::thread::sleep(Duration::from_millis(20));
                if carried.elapsed() > CARRY_EVERY {
                    let _ = self.carry(&carrying);
                    carried = Instant::now();
                }
            }
        });
        // (a folder that doesn't answer holds nothing up: what waits goes there later, as always)
        let until = Instant::now() + ANSWERS * 4;
        let mut last = false;
        while (self.go)() && Instant::now() < until && (carrying.load(Ordering::SeqCst) || !last) {
            last |= self.carry(&carrying);
            std::thread::sleep(Duration::from_millis(20));
        }
        let ended = *hold(&ended);
        ended.unwrap_or(if (self.go)() { "done" } else { "stopped" })
    }

    /// Written on this PC first, as every write: the player's own folder gets it from there, on a thread of its own, once
    /// at a time. False: the last time still goes on.
    fn carry(&self, going: &Arc<AtomicBool>) -> bool {
        if going.load(Ordering::SeqCst) {
            return false;
        }
        if let Some((place, _)) = self.place().filter(|(p, _)| p.is_chosen()) {
            going.store(true, Ordering::SeqCst);
            let going = going.clone();
            std::thread::spawn(move || {
                let _ = place.carry();
                going.store(false, Ordering::SeqCst);
            });
        }
        true
    }

    /// One picture: asked for, made small, kept in the `folder` its run is in. Ok(false): there is none, or it isn't wanted
    /// any more.
    fn one(&self, site: &dyn Site, uid: &str, p: &Picture, folder: &Path) -> Result<bool, &'static str> {
        let wanted = |c: &Choice| c.records_any() && c.keeps(if p.page == Page::Battle { alogs_history::BATTLE_PICTURE } else { alogs_history::RESULT_PICTURE });
        if !(self.settings)().is_ok_and(|s| wanted(&choice(&s))) {
            return Ok(false);
        }
        let small = match self.asked(|| site_runs::picture(site, &p.site_id, p.page == Page::Battle, self.go)) {
            Ok(bytes) => crate::small_picture::small(&bytes, WIDTH, QUALITY),
            Err(Fault::None) => None,
            Err(Fault::NotItsOwn) => return Ok(false),
            Err(Fault::Busy) => return Err("busy"),
            Err(f) => return Err(word(f)),
        };
        let Some(jpeg) = small else {
            hold(self.not_to_be_had).insert(name(uid, p));
            return Ok(false);
        };
        let _one = hold(&ONE);
        let settings = (self.settings)().map_err(|_| "failed")?;
        if !wanted(&choice(&settings)) {
            return Ok(false);
        }
        let place = place_in(self.data, &settings);
        // (the record is in another folder now, or what was too old has gone meanwhile: only with its run)
        let moved = place.main().dir() != folder;
        if moved || keep_days(&settings).is_some() {
            let (there, who, id) = (place.clone(), uid.to_string(), p.id.clone());
            if within(ANSWERS, move || there.load(&who, true).is_ok_and(|l| l.runs.iter().any(|r| r.id == id))) != Some(true) {
                return if moved { Err("stopped") } else { Ok(false) };
            }
        }
        // (the meter's own has come meanwhile: that one stays)
        let (there, who, id, page) = (place.clone(), uid.to_string(), p.id.clone(), p.page);
        if within(ANSWERS, move || [there.main(), there.waiting()].iter().any(|s| s.picture(&who, &id, page).is_some())) == Some(true) {
            return Ok(false);
        }
        let store = place.first();
        // (its run can have gone ahead to the player's folder)
        let kept = if store == place.waiting() { store.write_picture(uid, &p.id, p.page, &jpeg).map(|()| true) } else { store.put_picture(uid, &p.id, p.page, &jpeg) };
        kept.map_err(|_| "failed")
    }
}

fn name(uid: &str, p: &Picture) -> String {
    format!("{uid} {} {}", p.site_id, p.page.stem(""))
}

/// This thread gives way to everything else on the PC.
fn quietly() {
    use windows_sys::Win32::System::Threading::{GetCurrentThread, SetThreadPriority, THREAD_PRIORITY_BELOW_NORMAL};
    unsafe {
        SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_BELOW_NORMAL);
    }
}

/// Changes with every sign-in, sign-out and choice of one.
pub(super) fn sign_ins(data: &Path) -> String {
    changed(Some(alogs_protocol::accounts::file(data)))
}

/// What the page needs to know of it with each look: was the player asked, whose sign-in there is, and how it stands.
pub(super) fn state(data: &Path, settings: &Value) -> Value {
    let accounts = alogs_protocol::accounts::Accounts::load(data);
    let who = if !site_runs::signed_in(data).is_empty() { "ok" } else if accounts.sign_ins.is_empty() { "signed_out" } else if accounts.characters.is_empty() { "no_character" } else { "not_chosen" };
    json!({ "asked": settings["history"]["site_asked"].as_bool().unwrap_or(false), "who": who, "sign_ins": sign_ins(data), "season": range::season(now()).n, "now": hold(&NOW).clone().unwrap_or_default() })
}

/// With the real site, folder and settings.
fn with_world<T>(go: &(dyn Fn() -> bool + Sync), waits: &[Duration], act: impl FnOnce(&World) -> T) -> T {
    let data = crate::data_dir();
    let site = |uid: &str| settings_now().ok().and_then(|s| site_runs::of(uid, &crate::data_dir(), &s)).map(|a| Box::new(a) as Box<dyn Site>);
    let as_of = sign_ins(&data);
    act(&World { data: &data, settings: &settings_now, site: &site, who: site_runs::signed_in(&data), as_of, go, waits, not_to_be_had: &NOT_TO_BE_HAD })
}

/// The site's answer, asked now unless it was a moment ago with the same sign-ins and said something of everybody. `kept`:
/// the one there is will do (another time was chosen, and nobody asks the site for that).
fn said(w: &World, kept: bool) -> Result<(Said, Option<&'static str>), &'static str> {
    // (nobody asks a second time meanwhile, and who waits for the answer can still be stopped)
    let mut last = loop {
        match SAID.try_lock() {
            Ok(last) => break last,
            Err(std::sync::TryLockError::Poisoned(e)) => break e.into_inner(),
            Err(_) if (w.go)() => std::thread::sleep(Duration::from_millis(50)),
            Err(_) => return Err("stopped"),
        }
    };
    if let Some((_, _, said, fault)) = last.as_ref().filter(|(at, as_of, _, fault)| *as_of == w.as_of && (kept || (fault.is_none() && at.elapsed() < FRESH))) {
        return Ok((said.clone(), *fault));
    }
    let (said, fault) = w.said()?;
    *last = Some((Instant::now(), w.as_of.clone(), said.clone(), fault));
    Ok((said, fault))
}

/// What the site has and this PC lacks: `state` "ok" with the numbers, or why it can't be said. `all` is everything the site
/// has, the others are of the chosen time. `also`: why it can't be said of one of the other characters.
#[tauri::command(async)]
pub fn history_site_look(range: Chosen, kept: bool) -> Result<Value, String> {
    earlier_runs_wait(EARLIER_MOST); // (what this PC has files of isn't missing)
    if !choice(&settings_now()?).records_any() {
        return Ok(json!({ "state": "off" }));
    }
    let Some(range) = range.range(now()) else { return Ok(json!({ "state": "ok", "all": 0, "there": 0, "old": 0, "runs": 0, "pictures": 0 })) };
    Ok(with_world(&|| true, &[], |w| {
        if w.place().is_none() {
            return json!({ "state": "folder" });
        }
        let (said, also) = match said(w, kept) {
            Ok(said) => said,
            Err(why) => return json!({ "state": why }),
        };
        let (mut all, mut there, mut old, mut runs, mut pictures) = (0, 0, 0, 0, 0);
        for (uid, list) in &said {
            let Some(l) = w.missing(uid, list, range) else { return json!({ "state": "folder" }) };
            (all, there, old) = (all + l.missing.all, there + l.there, old + l.old);
            (runs, pictures) = (runs + l.missing.runs.len(), pictures + l.missing.pictures.len());
        }
        json!({ "state": "ok", "all": all, "there": there, "old": old, "runs": runs, "pictures": pictures, "also": also })
    }))
}

/// Begins to get what is missing of the chosen time, on a thread of its own; how far it is says `history_site_at`.
#[tauri::command(async)]
pub fn history_site_get(range: Chosen) -> Result<(), String> {
    if !choice(&settings_now()?).records_any() {
        return Ok(());
    }
    let Some(range) = range.range(now()) else { return Ok(()) };
    {
        let mut now = hold(&NOW);
        if now.as_ref().is_some_and(|n| n.busy) {
            return Ok(());
        }
        STOP.store(false, Ordering::SeqCst);
        *now = Some(Progress { busy: true, ..Progress::default() });
    }
    std::thread::spawn(move || {
        quietly();
        let tell = |change: &dyn Fn(&mut Progress)| change(hold(&NOW).get_or_insert_with(Progress::default));
        // (whatever goes wrong in there, the page isn't left waiting)
        let how = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            earlier_runs_wait(EARLIER_MOST);
            with_world(&|| !STOP.load(Ordering::SeqCst), &AGAIN, |w| match said(w, false) {
                Ok((said, also)) => match w.bring(&said, range, &tell) {
                    "done" => also.unwrap_or("done"),
                    how => how,
                },
                Err(why) => why,
            })
        }));
        // (a request that Stop broke off isn't a site that is away)
        let how = how.map(|how| if how == "away" && STOP.load(Ordering::SeqCst) { "stopped" } else { how });
        tell(&|p| (p.busy, p.how) = (false, *how.as_ref().unwrap_or(&"failed")));
    });
    Ok(())
}

#[tauri::command]
pub fn history_site_at() -> Progress {
    hold(&NOW).clone().unwrap_or_default()
}

/// What has arrived stays.
#[tauri::command]
pub fn history_site_stop() {
    STOP.store(true, Ordering::SeqCst);
}

/// The player answered the question: it never comes by itself again.
#[tauri::command(async)]
pub fn history_site_asked() -> Result<(), String> {
    let _one = hold(&ONE);
    save("/history/site_asked", json!(true))
}

#[cfg(test)]
mod tests {
    use super::*;
    use alogs_history::from_site::same_sim;
    use std::collections::BTreeMap;

    const ANN: &str = "100000001";
    const BEN: &str = "100000002";
    /// 27 December 2026, on any PC's clock.
    const AT: f64 = 1_798_370_000.0;

    fn jpeg() -> Vec<u8> {
        let mut out = vec![];
        jpeg_encoder::Encoder::new(&mut out, 80).encode(&vec![90u8; 1600 * 900 * 3], 1600, 900, jpeg_encoder::ColorType::Rgb).unwrap();
        out
    }

    /// Made-up accounts on an imitated site: each sign-in sees its own character only.
    #[derive(Default)]
    struct Imitated {
        runs: BTreeMap<String, Vec<Value>>,
        fault: Mutex<Option<Fault>>,
        /// Pictures answered so, by the run's id there; the others are fine.
        odd: BTreeMap<String, Result<Vec<u8>, Fault>>,
        asked: Mutex<Vec<String>>,
        /// It goes away after this many pictures.
        lasts: Mutex<Option<usize>>,
        /// Characters whose sign-in the site doesn't take, and ones that have another since.
        refused: Mutex<Option<String>>,
        changed: Mutex<Option<String>>,
    }

    struct Theirs(std::sync::Arc<Imitated>, String);

    impl Site for Theirs {
        fn ask_site(&self, path: &str, query: &[(&str, &str)], _: &dyn Fn() -> bool) -> Result<Vec<u8>, Fault> {
            self.0.asked.lock().unwrap().push(format!("{} {path} {query:?}", self.1));
            if self.0.changed.lock().unwrap().as_ref() == Some(&self.1) {
                return Err(Fault::NotItsOwn);
            }
            if self.0.refused.lock().unwrap().as_ref() == Some(&self.1) {
                return Err(Fault::SignIn);
            }
            if let Some(f) = *self.0.fault.lock().unwrap() {
                return Err(f);
            }
            let runs = &self.0.runs[&self.1];
            if path == "characters/runs" {
                assert_eq!(query[0], ("uid", self.1.as_str()), "never another's sign-in");
                let from = query.get(1).map_or(0, |(k, v)| { assert_eq!(*k, "before"); v.parse::<usize>().unwrap() });
                let page: Vec<&Value> = runs.iter().skip(from).take(3).collect();
                let next = (from + 3 < runs.len()).then(|| (from + 3).to_string());
                return Ok(json!({ "runs": page, "next": next }).to_string().into_bytes());
            }
            let id = path.strip_prefix("submissions/").and_then(|p| p.strip_suffix("/evidence")).unwrap();
            assert!(runs.iter().any(|r| r["id"] == id), "{id} is {}'s", self.1);
            if let Some(left) = self.0.lasts.lock().unwrap().as_mut() {
                if *left == 0 {
                    return Err(Fault::Away);
                }
                *left -= 1;
            }
            self.0.odd.get(id).cloned().unwrap_or_else(|| Ok(jpeg()))
        }
    }

    struct Pc {
        data: PathBuf,
        settings: Mutex<Value>,
        site: std::sync::Arc<Imitated>,
        who: Vec<String>,
        not: Mutex<BTreeSet<String>>,
    }

    impl Pc {
        fn new(name: &str, site: Imitated) -> Pc {
            let data = std::env::temp_dir().join(format!("alogs-from-site-{name}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&data);
            std::fs::create_dir_all(&data).unwrap();
            Pc { data, settings: Mutex::new(json!({ "history": {} })), who: site.runs.keys().cloned().collect(), site: site.into(), not: Mutex::default() }
        }

        fn world<T>(&self, go: &(dyn Fn() -> bool + Sync), act: impl FnOnce(&World) -> T) -> T {
            let site = |uid: &str| self.who.iter().any(|w| w == uid).then(|| Box::new(Theirs(self.site.clone(), uid.into())) as Box<dyn Site>);
            act(&World { data: &self.data, settings: &|| Ok(self.settings.lock().unwrap().clone()), site: &site, who: self.who.clone(), as_of: String::new(), go, waits: &[Duration::ZERO], not_to_be_had: &self.not })
        }

        fn numbers(&self) -> Result<(usize, usize, usize), &'static str> {
            self.numbers_of(Range::ALL).map(|n| (n[0], n[1], n[2]))
        }

        /// All there are, runs and pictures that are missing, how many there are in that time, and how many too old.
        fn numbers_of(&self, range: Range) -> Result<[usize; 5], &'static str> {
            self.world(&|| true, |w| {
                let mut n = [0; 5];
                for (uid, list) in w.said()?.0 {
                    let l = w.missing(&uid, &list, range).ok_or("folder")?;
                    for (sum, m) in n.iter_mut().zip([l.missing.all, l.missing.runs.len(), l.missing.pictures.len(), l.there, l.old]) {
                        *sum += m;
                    }
                }
                Ok(n)
            })
        }

        fn bring(&self, go: &(dyn Fn(&Progress) -> bool + Sync)) -> (&'static str, Progress) {
            self.bring_of(Range::ALL, go)
        }

        fn bring_of(&self, range: Range, go: &(dyn Fn(&Progress) -> bool + Sync)) -> (&'static str, Progress) {
            let p = Mutex::new(Progress::default());
            let how = self.world(&|| go(&p.lock().unwrap()), |w| match w.said() {
                Ok((said, _)) => w.bring(&said, range, &|change| change(&mut p.lock().unwrap())),
                Err(why) => why,
            });
            (how, p.into_inner().unwrap())
        }

        fn place(&self) -> Place {
            place_in(&self.data, &self.settings.lock().unwrap())
        }

        fn runs(&self, uid: &str) -> Vec<Run> {
            self.place().load(uid, true).unwrap().runs
        }

        fn line(&self, uid: &str, id: &str) -> String {
            let text = std::fs::read_to_string(self.place().main().path(uid).unwrap()).unwrap();
            text.lines().filter(|l| l.contains(&format!("\"id\":\"{id}\""))).collect::<Vec<_>>().join("\n")
        }
    }

    impl Drop for Pc {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.data);
        }
    }

    fn fight(n: u32) -> Value {
        let at = AT - f64::from(n) * 600.0;
        let d = digits(at);
        json!({ "id": format!("f{n}"), "clientRunId": format!("{}_{}_Made_Up", &d[..8], &d[8..]), "kind": "interlink_run", "at": at, "week": "9001", "boss": { "id": "1", "name": "Made-up Boss", "level": 75 },
            "timeS": 100.0, "timeLimitS": 180, "cleared": true, "score": 27500, "stars": 20, "starCap": 20, "pictures": ["result", "battle"], "link": format!("https://aniilogs.app/leaderboard/?mode=interlink&run=f{n}"),
            "players": [{ "name": "Ann", "self": true, "value": 5 }, { "name": "Cleo", "self": false, "value": 4 }] })
    }

    fn sim(id: &str, at: f64, time: f64) -> Value {
        json!({ "id": id, "clientRunId": format!("sim-{ANN}-{at}"), "kind": "sim_run", "at": at, "trial": "Made-up Training", "difficulty": "Hard", "timeS": time, "cleared": true, "team": ["Rookey"], "pictures": ["result"], "link": format!("https://aniilogs.app/leaderboard/?mode=sim&run={id}") })
    }

    fn id_of(v: &Value) -> String {
        from_site::read(v, &CLOCK).unwrap().run.id
    }

    fn one_player(runs: Vec<Value>) -> Imitated {
        Imitated { runs: BTreeMap::from([(ANN.into(), runs)]), ..Imitated::default() }
    }

    #[test]
    fn what_is_missing_comes_and_nothing_else_changes() {
        let list = vec![fight(0), sim("s1", AT - 50.0, 300.0), fight(1), fight(2), sim("s2", AT - 4000.0, 200.5), sim("s3", AT - 4000.0, 210.0), sim("s0", AT - 9000.0, 150.0)];
        let pc = Pc::new("comes", one_player(list.clone()));
        // one is here, seen by the record itself; one was deleted
        let mut here = Run::new(id_of(&list[0]), INTERLINK, AT);
        here.end(AT + 90.0, Outcome::NotCleared, None);
        let store = Store::new(&pc.data);
        store.put_all(ANN, &[here.clone(), Run::new(id_of(&list[2]), INTERLINK, AT - 600.0)]).unwrap();
        store.delete(ANN, &[id_of(&list[2])]).unwrap();
        store.put_picture(ANN, &here.id, Page::Battle, b"its own").unwrap();
        // an older file's Sim win, which never said the team
        let mut old = Run::new(id_of(&sim("s0", AT - 9000.0, 150.0)), SIM, AT - 9000.0);
        (old.earlier, old.time_s) = (true, Some(150.0));
        old.end(AT - 9000.0, Outcome::Cleared, None);
        store.put(ANN, &old).unwrap();
        let before = pc.line(ANN, &here.id);
        assert_eq!(pc.numbers(), Ok((7, 4, 7)));
        let (how, p) = pc.bring(&|_| true);
        assert_eq!((how, p.runs, p.pictures, p.done, p.of), ("done", 4, 7, 7, 7));
        let mut runs = pc.runs(ANN);
        let filled = runs.remove(runs.iter().position(|r| r.id == old.id).unwrap());
        assert_eq!(filled, Run { team: vec!["Rookey".into()], ..old }, "only what was empty");
        assert_eq!((runs.len(), runs.iter().filter(|r| r.from_site && r.earlier).count()), (5, 4));
        assert_eq!(runs.iter().filter(|r| r.kind == SIM).map(|r| r.time_s.unwrap()).collect::<Vec<_>>(), [200.5, 210.0, 300.0], "two of one second stay two");
        assert_eq!(pc.line(ANN, &here.id), before, "byte for byte");
        assert_eq!(std::fs::read(store.picture(ANN, &here.id, Page::Battle).unwrap()).unwrap(), b"its own");
        let small = std::fs::read(store.picture(ANN, &here.id, Page::Result).unwrap()).unwrap();
        assert!(small.starts_with(b"\xff\xd8\xff") && small.len() < jpeg().len());
        assert!(!runs.iter().any(|r| r.id == id_of(&list[2])), "deleted is deleted");
        // they all open on the site now
        let sent = on_the_site(&pc.data, ANN, &runs);
        assert_eq!(sent.values().filter(|l| l.is_some()).count(), 4, "{sent:?}"); // (the two of one second are one there)
        // again: nothing to do, and nothing done
        let file = std::fs::read(store.path(ANN).unwrap()).unwrap();
        assert_eq!((pc.numbers(), pc.bring(&|_| true)), (Ok((7, 0, 0)), ("done", Progress::default())));
        assert_eq!(std::fs::read(store.path(ANN).unwrap()).unwrap(), file);
        assert!(pc.site.asked.lock().unwrap().iter().any(|a| a.contains("before")), "both pages");
        // the older files' takeover finds the site's Sim win again
        let mut own = Run::new(id_of(&list[1]), SIM, AT - 50.0);
        own.time_s = Some(300.0);
        assert!(runs.iter().any(|r| same_sim(r, &own)));
    }

    #[test]
    fn stopped_or_cut_off_it_goes_on_later() {
        let pc = Pc::new("stopped", one_player((0..12).map(fight).collect()));
        let (how, p) = pc.bring(&|p| p.pictures < 5);
        assert!(how == "stopped" && p.runs == 12 && (5..9).contains(&p.pictures), "{how} {p:?}");
        assert_eq!(pc.numbers(), Ok((12, 0, 24 - p.pictures)));
        *pc.site.lasts.lock().unwrap() = Some(6);
        let (how, q) = pc.bring(&|_| true);
        assert_eq!((how, q.runs, q.pictures), ("away", 0, 6));
        *pc.site.lasts.lock().unwrap() = None;
        let (how, r) = pc.bring(&|_| true);
        assert_eq!((how, r.pictures, pc.numbers()), ("done", 24 - p.pictures - 6, Ok((12, 0, 0))));
        assert_eq!(Store::new(&pc.data).pictures(ANN).len(), 24);
    }

    #[test]
    fn a_picture_the_site_cant_give_now_doesnt_keep_the_others_away() {
        let mut site = one_player((0..6).map(fight).collect());
        site.odd = BTreeMap::from([("f1".into(), Err(Fault::Busy))]);
        let pc = Pc::new("busy", site);
        let (how, p) = pc.bring(&|_| true);
        assert_eq!((how, p.done, p.pictures, pc.numbers()), ("done", 12, 10, Ok((6, 0, 2))), "and it is asked for again the next time");
        let mut site = one_player((0..20).map(fight).collect());
        site.odd = (0..20).map(|n| (format!("f{n}"), Err(Fault::Busy))).collect();
        let pc = Pc::new("all-busy", site);
        let (how, p) = pc.bring(&|_| true);
        assert!(how == "away" && p.pictures == 0 && p.done < 20, "{how} {p:?}");
    }

    #[test]
    fn a_sign_in_that_changes_meanwhile_isnt_used_again() {
        let mut site = one_player((0..8).map(fight).collect());
        site.runs.insert(BEN.into(), vec![fight(20)]);
        let pc = Pc::new("changed-sign-in", site);
        let (how, p) = pc.bring(&|p| {
            if p.pictures == 3 {
                *pc.site.changed.lock().unwrap() = Some(ANN.into());
            }
            true
        });
        // (the others of these four may be on their way at that moment)
        assert!(how == "done" && (5..=8).contains(&p.pictures), "{how} {p:?}");
        assert!(pc.not.lock().unwrap().is_empty(), "they are asked for again with the right one");
        assert_eq!(pc.place().main().pictures(BEN).len(), 2, "the other character goes on");
    }

    #[test]
    fn one_that_cant_be_asked_for_is_told_beside_the_others() {
        let mut site = one_player(vec![fight(0)]);
        site.runs.insert(BEN.into(), vec![fight(20)]);
        let pc = Pc::new("one-refused", site);
        *pc.site.refused.lock().unwrap() = Some(BEN.into());
        let (said, also) = pc.world(&|| true, |w| w.said()).unwrap();
        assert_eq!((said.len(), said[0].0.as_str(), also), (1, ANN, Some("refused")));
    }

    #[test]
    fn a_picture_the_meter_has_kept_meanwhile_stays() {
        let pc = Pc::new("own-picture", one_player(vec![fight(0)]));
        let id = id_of(&fight(0));
        pc.place().first().put(ANN, &Run::new(id.clone(), INTERLINK, AT)).unwrap();
        let p = Picture { site_id: "f0".into(), id: id.clone(), page: Page::Result };
        pc.place().first().put_picture(ANN, &id, Page::Result, b"own").unwrap();
        let theirs = Theirs(pc.site.clone(), ANN.into());
        assert_eq!(pc.world(&|| true, |w| w.one(&theirs, ANN, &p, pc.place().main().dir())), Ok(false));
        assert_eq!(std::fs::read(pc.place().main().picture(ANN, &id, Page::Result).unwrap()).unwrap(), b"own");
    }

    #[test]
    fn only_the_chosen_time_is_got_and_the_rest_later() {
        let pc = Pc::new("range", one_player((0..8).map(fight).collect()));
        let at = |n: f64| AT - n * 600.0;
        let some = Range { from: at(4.0), to: at(1.0) }; // (the first one is in it, the last isn't)
        assert_eq!(pc.numbers_of(some), Ok([8, 3, 6, 3, 0]));
        // stopped in it, and gone on with
        let (how, p) = pc.bring_of(some, &|p| p.pictures < 1);
        assert!(how == "stopped" && p.runs == 3 && p.of == 6, "{how} {p:?}");
        assert_eq!(pc.numbers_of(some).unwrap()[..2], [8, 0]);
        assert_eq!(pc.bring_of(some, &|_| true).0, "done");
        assert_eq!((pc.numbers_of(some), pc.runs(ANN).len()), (Ok([8, 0, 0, 3, 0]), 3));
        // a time with nothing in it; then the rest
        assert_eq!((pc.numbers_of(Range { from: AT + 1.0, ..Range::ALL }), pc.bring_of(Range { from: AT + 1.0, ..Range::ALL }, &|_| true).1), (Ok([8, 0, 0, 0, 0]), Progress::default()));
        assert_eq!((pc.numbers(), pc.bring(&|_| true).1.runs, pc.numbers()), (Ok((8, 5, 10)), 5, Ok((8, 0, 0))));
    }

    #[test]
    fn what_an_earlier_run_lacks_comes_with_its_own_time_only() {
        let pc = Pc::new("range-filled", one_player(vec![sim("s0", AT, 300.0), sim("s1", AT - 9000.0, 200.0)]));
        let mut here: Vec<Run> = [(AT, 300.0), (AT - 9000.0, 200.0)].map(|(at, time)| { let mut r = Run::new(format!("s{}", digits(at)), SIM, at); (r.earlier, r.time_s) = (true, Some(time)); r.end(at, Outcome::Cleared, None); r }).into();
        here.reverse();
        pc.place().first().put_all(ANN, &here).unwrap();
        assert_eq!(pc.bring_of(Range { from: AT - 60.0, ..Range::ALL }, &|_| true).1, Progress { done: 1, of: 1, pictures: 1, ..Progress::default() });
        assert_eq!(pc.runs(ANN).iter().filter(|r| !r.team.is_empty()).count(), 1);
    }

    #[test]
    fn the_time_the_page_sends() {
        let of = |v: Value| serde_json::from_value::<Chosen>(v).unwrap().range(AT);
        assert_eq!(of(json!({ "kind": "all" })), Some(Range::ALL));
        assert_eq!(of(json!({ "kind": "season" })).unwrap().from, 1_796_868_000.0);
        assert_eq!(of(json!({ "kind": "days", "n": 7 })), Some(Range { from: AT - 604_800.0, to: f64::INFINITY }));
        for nothing in [json!({ "kind": "days" }), json!({ "kind": "" }), json!({ "kind": "dates" }), json!({ "kind": "dates", "from": "2026-12-20", "to": "2026-12-19" }), json!({ "kind": "dates", "from": "yesterday" })] {
            assert_eq!(of(nothing), None);
        }
        let day = of(json!({ "kind": "dates", "from": "2026-12-20", "to": "2026-12-20" })).unwrap();
        assert_eq!((digits(day.from), digits(day.to)), ("20261220000000".into(), "20261221000000".into()));
    }

    /// Another time chosen is worked out from the answer there is, however old, also when one character was refused.
    #[test]
    fn choosing_another_time_never_asks_the_site() {
        let mut site = one_player(vec![fight(0)]);
        site.runs.insert(BEN.into(), vec![fight(20)]);
        let pc = Pc::new("range-asks", site);
        *pc.site.refused.lock().unwrap() = Some(BEN.into());
        let ask = |kept: bool| pc.world(&|| true, |w| said(w, kept).map(|(s, also)| (s.len(), also)));
        let asked = || pc.site.asked.lock().unwrap().len();
        *hold(&SAID) = None;
        assert_eq!((ask(true), ask(true), ask(true), asked()), (Ok((1, Some("refused"))), Ok((1, Some("refused"))), Ok((1, Some("refused"))), 2));
        assert_eq!((ask(false).is_ok(), asked()), (true, 4), "but the site is asked again of the one it refused");
        *hold(&SAID) = None;
    }

    #[test]
    fn runs_older_than_they_are_kept_arent_got() {
        let pc = Pc::new("too-old", one_player(vec![fight(0), fight(1)]));
        assert_eq!(pc.numbers().unwrap().1, 2);
        *pc.settings.lock().unwrap() = json!({ "history": { "keep_days": 1 } });
        assert_eq!(pc.numbers_of(Range::ALL).unwrap(), [2, 0, 0, 2, 2]);
        assert_eq!(pc.numbers_of(Range { from: AT - 60.0, ..Range::ALL }).unwrap(), [2, 0, 0, 1, 1]);
        assert_eq!(pc.bring(&|_| true).1, Progress::default());
    }

    #[test]
    fn pictures_of_runs_that_were_too_old_meanwhile_stay_away() {
        let pc = Pc::new("too-old-pictures", one_player((0..6).map(fight).collect()));
        let dir = pc.data.join("another");
        let id = place::prepare(&dir, "here").unwrap();
        *pc.settings.lock().unwrap() = json!({ "history": { "dir": dir, "dir_id": id, "here": "here" } });
        let (how, p) = pc.bring(&|p| {
            let _one = hold(&ONE); // (as when the player chooses the days: no picture is being kept at that moment)
            if p.pictures == 3 && keep_days(&pc.settings.lock().unwrap()).is_none() {
                pc.settings.lock().unwrap()["history"]["keep_days"] = json!(1);
                pc.place().drop_older(f64::INFINITY).unwrap();
            }
            true
        });
        assert!(how == "done" && (3..7).contains(&p.pictures), "{how} {p:?}");
        assert!(pc.place().waiting().pictures(ANN).is_empty() && pc.place().main().pictures(ANN).is_empty());
    }

    #[test]
    fn a_folder_changed_meanwhile_gets_no_pictures_of_runs_it_doesnt_have() {
        let pc = Pc::new("changed", one_player((0..6).map(fight).collect()));
        let dir = pc.data.join("another");
        let id = place::prepare(&dir, "here").unwrap();
        let (how, p) = pc.bring(&|p| {
            if p.pictures == 3 {
                *pc.settings.lock().unwrap() = json!({ "history": { "dir": dir, "dir_id": id, "here": "here" } });
            }
            true
        });
        assert!(how == "stopped" && (3..7).contains(&p.pictures), "{how} {p:?}");
        assert!(Store::at(dir).pictures(ANN).is_empty() && pc.place().waiting().pictures(ANN).is_empty());
    }

    #[test]
    fn a_site_that_says_no_changes_nothing() {
        let pc = Pc::new("no", one_player(vec![fight(0)]));
        for (fault, why) in [(Fault::Away, "away"), (Fault::Busy, "away"), (Fault::None, "away"), (Fault::SignIn, "refused")] {
            *pc.site.fault.lock().unwrap() = Some(fault);
            assert_eq!((pc.numbers(), pc.bring(&|_| true).0), (Err(why), why));
        }
        assert!(!pc.data.join("history").exists() && !pc.data.join("logs").exists());
        *pc.site.fault.lock().unwrap() = None;
        assert_eq!(pc.numbers(), Ok((1, 1, 2)));
    }

    #[test]
    fn a_picture_that_isnt_one_is_left_out() {
        let mut site = one_player((0..4).map(fight).collect());
        site.odd = BTreeMap::from([("f0".into(), Ok(b"<html>sign in</html>".to_vec())), ("f1".into(), Err(Fault::None)), ("f2".into(), Ok(vec![]))]);
        let pc = Pc::new("odd", site);
        let (how, p) = pc.bring(&|_| true);
        assert_eq!((how, p.done, p.pictures), ("done", 8, 2));
        assert_eq!((Store::new(&pc.data).pictures(ANN).len(), pc.numbers()), (2, Ok((4, 0, 0))), "nor is it offered again and again");
    }

    #[test]
    fn what_the_player_switched_off_isnt_asked_for() {
        let pc = Pc::new("switched", one_player(vec![fight(0), sim("s1", AT - 50.0, 300.0)]));
        *pc.settings.lock().unwrap() = json!({ "history": { "off": [SIM], "without": ["battle_picture", "mates"] } });
        assert_eq!(pc.bring(&|_| true).0, "done");
        let runs = pc.runs(ANN);
        assert_eq!((runs.len(), runs[0].party.len(), runs[0].mates_left_out), (1, 1, true));
        let asked = pc.site.asked.lock().unwrap().iter().filter(|a| a.contains("evidence")).cloned().collect::<Vec<_>>();
        assert_eq!(asked, [format!("{ANN} submissions/f0/evidence []")]);
        // switched off in the middle of it
        *pc.settings.lock().unwrap() = json!({ "history": {} });
        let theirs = Theirs(pc.site.clone(), ANN.into());
        let p = Picture { site_id: "f0".into(), id: runs[0].id.clone(), page: Page::Battle };
        *pc.settings.lock().unwrap() = json!({ "history": { "without": ["battle_picture"] } });
        assert_eq!(pc.world(&|| true, |w| w.one(&theirs, ANN, &p, pc.place().main().dir())), Ok(false));
        assert_eq!(Store::new(&pc.data).pictures(ANN).len(), 1);
    }

    #[test]
    fn each_character_with_its_own_sign_in() {
        let mut pc = Pc::new("two", Imitated { runs: BTreeMap::from([(ANN.into(), vec![fight(0)]), (BEN.into(), vec![fight(0), fight(1)]), ("100000003".into(), vec![fight(5)])]), ..Imitated::default() });
        pc.who.pop(); // (the third one has none, or nothing is to be sent for it)
        assert_eq!(pc.numbers(), Ok((3, 3, 6)));
        assert_eq!(pc.bring(&|_| true).1.runs, 3);
        assert_eq!((pc.runs(ANN).len(), pc.runs(BEN).len(), pc.runs("100000003").len()), (1, 2, 0));
        assert!(!pc.site.asked.lock().unwrap().iter().any(|a| a.contains("100000003")));
    }

    #[test]
    fn a_folder_of_the_players_gets_them_too() {
        let pc = Pc::new("folder", one_player((0..6).map(fight).collect()));
        let (dir, away) = (pc.data.join("chosen"), pc.data.join("gone"));
        let id = place::prepare(&dir, "here").unwrap();
        *pc.settings.lock().unwrap() = json!({ "history": { "dir": dir, "dir_id": id, "here": "here" } });
        let put = |from: &Path, to: &Path| (0..50).any(|_| std::fs::rename(from, to).is_ok() || { std::thread::sleep(Duration::from_millis(100)); false });
        assert!(put(&dir, &away));
        assert_eq!((pc.numbers(), pc.bring(&|_| true).0), (Err("folder"), "folder"), "nobody knows what is missing");
        assert!(!pc.data.join("history-waiting").exists() && !pc.data.join("history").exists());
        assert!(put(&away, &dir));
        let there = Store::at(dir.clone());
        let mut old = from_site::read(&fight(3), &CLOCK).unwrap().run;
        (old.from_site, old.star_cap) = (false, None);
        there.put(ANN, &old).unwrap();
        assert_eq!(pc.bring(&|_| true).0, "done");
        assert_eq!((there.load(ANN).unwrap().runs.len(), there.pictures(ANN).len(), pc.place().waits()), (6, 12, false));
        assert_eq!(there.load(ANN).unwrap().runs.iter().filter(|r| r.star_cap == Some(20)).count(), 6);
        // it goes away in the middle: what comes waits on this PC
        there.delete_all(ANN).unwrap();
        std::fs::remove_file(there.path(ANN).unwrap()).unwrap();
        let gone = AtomicBool::new(false);
        let (how, p) = pc.bring(&|p| {
            if p.pictures >= 3 && !gone.swap(true, Ordering::SeqCst) {
                assert!(put(&dir, &away));
            }
            true
        });
        assert_eq!((how, p.pictures), ("done", 12));
        assert!(put(&away, &dir));
        pc.place().carry().unwrap();
        assert_eq!((there.load(ANN).unwrap().runs.len(), there.pictures(ANN).len(), pc.numbers()), (6, 12, Ok((6, 0, 0))));
    }
}
