//! The game's own lists of what a player has collected, for the checklist: aLogs goes through the one the app asked for. How a
//! list's pages are read and gone through is that list's own matter (`Way`). What all of them share is here: the request, the mouse
//! and the keys, what is known of a character, and how that gets onto the checklist.

use crate::aniilog_export::{Checklist, Site};
use crate::badges::BadgeWay;
use crate::case_proof::{Kept, Told};
use crate::display_case::CaseWay;
use crate::home_index::HomeWay;
use crate::profile_lists::ProfileWay;
use crate::meter::{Frames, HOMELAND_SCENE, Meter, Out};
use crate::party_tour::{Hand, Stands, time};
use crate::submit::Submitter;
use crate::wardrobe::WardrobeWay;
use crate::way_in::{self, Do, To, Veil, WayIn};
use alogs_capture::win;
use alogs_gamelog::scene_of;
use alogs_pil::Image;
use alogs_pyval::Value;
use alogs_reader::bundles;
use alogs_reader::journal::Sheet;
use serde_json::{Value as J, json};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, TryRecvError};
use std::sync::{Arc, Mutex};
use std::time::SystemTime;

/// One of the lists.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum List {
    /// What was ever in the player's Homeland.
    Home,
    Badges,
    /// What they can put on their profile.
    Profile,
    /// The treasures they have put into Operation: Egg Heist's Display Case.
    Case,
    /// Their clothes, accessories and hairstyles.
    Wardrobe,
}

impl List {
    const ALL: [List; 5] = [List::Home, List::Badges, List::Profile, List::Case, List::Wardrobe];

    /// As the request and the file call it.
    pub fn name(self) -> &'static str {
        match self {
            List::Home => "home",
            List::Badges => "badges",
            List::Profile => "profile",
            List::Case => "case",
            List::Wardrobe => "wardrobe",
        }
    }

    /// Where it begins: two have a key of their own, the others are reached by way of the game's menu.
    fn begins(self) -> To {
        match self {
            List::Home => To::Key(crate::home_index::KEY, false),
            List::Badges => To::Key(crate::badges::KEY, false),
            List::Profile | List::Case | List::Wardrobe => To::Menu,
        }
    }

    /// So many pages are open when it is done.
    fn pages(self) -> usize {
        match self {
            List::Home | List::Badges | List::Wardrobe => 1,
            List::Profile => 2,
            List::Case => 3,
        }
    }

    /// As the log and the capture call it.
    pub fn screen(self) -> &'static str {
        match self {
            List::Home => "Home Index",
            List::Badges => "Badges",
            List::Profile => "Profile lists",
            List::Case => "Display Case",
            List::Wardrobe => "Wardrobe",
        }
    }

    fn of(name: &str) -> Option<List> {
        List::ALL.into_iter().find(|l| l.name() == name)
    }

    /// Its way through the game's pages, from the game's own files. (Takes half a second: on a thread of its own.)
    fn way(self, pm: &Path, lang: &str, fonts: &Path, player_log: &Path) -> Result<Box<dyn Way>, String> {
        match self {
            List::Home => HomeWay::load(pm, lang, fonts, player_log).map(|w| Box::new(w) as Box<dyn Way>),
            List::Badges => BadgeWay::load(pm, lang, fonts, player_log).map(|w| Box::new(w) as Box<dyn Way>),
            List::Profile => ProfileWay::load(pm, lang, fonts, player_log).map(|w| Box::new(w) as Box<dyn Way>),
            List::Case => CaseWay::load(pm, lang, fonts, player_log).map(|w| Box::new(w) as Box<dyn Way>),
            List::Wardrobe => WardrobeWay::load(pm, player_log).map(|w| Box::new(w) as Box<dyn Way>),
        }
    }
}

/// What was read of one part of a list.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Found {
    /// How many of its pieces the player has, as the game says, and of how many (0: the game doesn't say).
    pub have: usize,
    pub of: usize,
    /// The ticks they are on the checklist.
    pub ids: BTreeSet<String>,
    /// How many of them couldn't be told.
    pub unsure: usize,
}

/// What a picture of the game says to the one who holds the mouse.
#[derive(Clone, Copy, Debug)]
pub struct Seen {
    /// One of the list's pages is up.
    pub up: bool,
    /// Where the pointer waits, in the window: where it is in nothing's way, or where the wheel is needed next.
    pub rest: (f64, f64),
}

/// How a walk ends by itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stop {
    Done,
    /// The list's page didn't come.
    Lost,
    Stuck,
    TimeUp,
}

/// What a list's way wants done next. Places are in the window.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Act {
    Wait,
    Click((f64, f64)),
    /// With the pointer there, so many notches: below 0 is down.
    Wheel((f64, f64), i32),
    Key(u16),
    End(Stop),
}

/// How one list is read and gone through. Nothing in it touches the game.
pub trait Way: Send {
    /// What was read of its parts before: what hasn't changed since needn't be gone through again.
    fn knows(&mut self, _parts: &BTreeMap<String, Found>) {}
    fn begin(&mut self, now: f64);
    /// None: it can't be read in a window of this shape.
    fn see(&mut self, im: &Image) -> Option<Seen>;
    /// What to do about what was seen last.
    fn step(&mut self, now: f64) -> Act;
    /// That was done only now: clicks and the wheel take their time.
    fn made(&mut self, now: f64);
    /// Which parts of the window the next look needs, in px of it (left, upper, right, lower edge). None: all of it.
    fn needs(&self) -> Option<Vec<(f64, f64, f64, f64)>> {
        None
    }
    /// After a click: where the next one is likely to be, so that the pointer can wait there. None: where the last look said.
    fn rest(&self) -> Option<(f64, f64)> {
        None
    }
    /// The last click was made before, and nothing came of it.
    fn repeats(&self) -> bool;
    /// How many pieces are found so far.
    fn past(&self) -> usize;
    /// What was read of its parts, by their names.
    fn parts(&self) -> Vec<(&'static str, Found)>;
    /// For the log.
    fn says(&self) -> String;
    /// What the last look told, for a report (case_proof.rs).
    fn told(&self) -> Option<Told> {
        None
    }
}

// ---- what is known of a character

pub fn store_path(data: &Path, uid: &str) -> PathBuf {
    data.join("lists").join(format!("{uid}.json"))
}

/// `<data>\lists\<uid>.json`: `lists`, each with its `parts` (how many pieces the player has of each, of how many, and which),
/// when it was read (`at`), how many new `ticks` came of it and how the last `walk` went; and `given`, the ticks the checklist ever
/// got from here or was seen to have. Those are never sent again: what the player unticks there stays so.
#[derive(Debug, Clone, Default)]
pub struct Store {
    uid: String,
    v: J,
    /// When the file was written, as far as this knows: the app's "Clear this page" writes it too.
    stamp: Option<SystemTime>,
}

fn stamp(path: &Path) -> Option<SystemTime> {
    std::fs::metadata(path).and_then(|m| m.modified()).ok()
}

fn set(v: &J) -> BTreeSet<String> {
    v.as_array().into_iter().flatten().filter_map(|t| t.as_str().map(String::from)).collect()
}

impl Store {
    pub fn load(data: &Path, uid: &str) -> Store {
        let path = store_path(data, uid);
        let stamp = stamp(&path);
        let v = std::fs::read_to_string(path).ok().and_then(|t| serde_json::from_str::<J>(&t).ok()).filter(|v| v["v"] == 1 && v["lists"].is_object());
        Store { uid: uid.into(), v: v.unwrap_or_else(|| json!({ "v": 1, "lists": {}, "given": [] })), stamp }
    }

    fn save(&mut self, data: &Path) {
        if self.uid.is_empty() {
            return; // (nobody's yet)
        }
        let path = store_path(data, &self.uid);
        let _ = path.parent().map(std::fs::create_dir_all);
        if let Err(e) = alogs_protocol::settings::write_whole(&path, &self.v.to_string()) {
            log::info!(target: "meter", "Lists: not saved ({e})");
        }
        self.stamp = stamp(&path);
    }

    /// A part was read. What was once found stays found.
    pub fn take(&mut self, list: List, part: &str, found: &Found, now: i64) {
        let of = &mut self.v["lists"][list.name()];
        let mut ids = set(&of["parts"][part]["ids"]);
        ids.extend(found.ids.iter().cloned());
        let have = found.have.max(ids.len());
        of["parts"][part] = json!({ "have": have, "of": (found.of > 0).then_some(found.of.max(have)), "unsure": found.unsure.min(have - ids.len()), "ids": ids });
        of["at"] = json!(now);
    }

    /// One thing more, as a notice of the game said: it counts in its part where that was read before. False: it was known.
    pub fn add(&mut self, list: List, part: &str, id: &str) -> bool {
        if self.ids(list).contains(id) || set(&self.v["notices"]).contains(id) {
            return false;
        }
        if self.v["lists"][list.name()]["parts"][part].is_object() {
            let p = &mut self.v["lists"][list.name()]["parts"][part];
            let mut ids = set(&p["ids"]);
            ids.insert(id.into());
            let have = (p["have"].as_u64().unwrap_or(0) as usize + 1).max(ids.len());
            (p["have"], p["ids"]) = (json!(have), json!(ids));
            if p["of"].as_u64().is_some_and(|of| (of as usize) < have) {
                p["of"] = json!(have);
            }
        } else {
            let mut notices = set(&self.v["notices"]);
            notices.insert(id.into());
            self.v["notices"] = json!(notices);
        }
        true
    }

    fn ids(&self, list: List) -> BTreeSet<String> {
        self.v["lists"][list.name()]["parts"].as_object().into_iter().flatten().flat_map(|(_, p)| set(&p["ids"])).collect()
    }

    /// What the checklist wasn't told yet.
    fn waiting(&self) -> BTreeSet<String> {
        let given = set(&self.v["given"]);
        List::ALL.into_iter().flat_map(|l| self.ids(l)).chain(set(&self.v["notices"])).filter(|id| !given.contains(id)).collect()
    }
}

fn lock(s: &Mutex<Store>) -> std::sync::MutexGuard<'_, Store> {
    s.lock().unwrap_or_else(|e| e.into_inner())
}

/// The site takes so many ticks at once (5,000 at most).
const AT_ONCE: usize = 2000;

/// Sends what the checklist hasn't: the number of new ticks, None when nothing waited. (Never held while the site is asked: the
/// meter reads on.)
pub fn send(store: &Mutex<Store>, data: &Path, uid: &str, site: &dyn Checklist, now: i64) -> Result<Option<usize>, u16> {
    let Some(waiting) = Some(lock(store)).filter(|s| s.uid == uid).map(|s| s.waiting()).filter(|w| !w.is_empty()) else { return Ok(None) };
    let has: BTreeSet<String> = site.completed(uid)?.into_iter().collect();
    let new: Vec<&String> = waiting.difference(&has).collect();
    for some in new.chunks(AT_ONCE) {
        site.add(uid, some)?;
    }
    let mut s = lock(store);
    if s.uid == uid {
        for list in List::ALL {
            let ids = s.ids(list);
            if ids.iter().any(|id| waiting.contains(id)) {
                s.v["lists"][list.name()]["ticks"] = json!(new.iter().filter(|id| ids.contains(**id)).count());
            }
        }
        let mut given = set(&s.v["given"]);
        given.extend(waiting.iter().cloned());
        (s.v["given"], s.v["sent"]) = (json!(given), json!(now));
        s.save(data);
    }
    Ok(Some(new.len()))
}

// ---- the meter's side

/// The app's button: `{ "request": <when it was pressed>, "uid": …, "list": … }`; the file taken away again is "Cancel".
const REQUEST_FILE: &str = "list_walk.json";
/// So long the player has to go to the game after pressing the app's button.
const COME_S: f64 = 180.0;
/// After the game named another place, its loading screen is up for about so long.
const ARRIVED_S: f64 = 8.0;
/// The pointer has to rest this long before aLogs takes it.
const REST_S: f64 = 0.8;
const RETRY_S: f64 = 60.0;
const REFUSED_S: f64 = 600.0;
const STEPS_MAX: usize = 9000;
/// So long the game's picture may be the same one.
const SAME_S: f64 = 0.25;
/// So long a walk's looks follow each other before the rest of the meter gets its turn. (That one looks at the whole window, and the app
/// needs a moment to change what it copies.)
pub const GO_ON_S: f64 = 2.0;
/// How many pieces are found is said so often.
const SAY_S: f64 = 0.4;
/// The game turns what its pointer is over, once that has been there for so long.
const ON_LIST_S: f64 = 0.15;

#[derive(Default)]
pub struct State {
    store: Arc<Mutex<Store>>,
    /// The last request dealt with, and the walk that is on.
    asked: f64,
    run: Option<Running>,
    /// The next list's data, read while another one is still gone through.
    ahead: Option<(List, Receiver<Result<Box<dyn Way>, String>>)>,
    sending: Option<Receiver<Result<Option<usize>, u16>>>,
    send_after: f64,
    refused: Option<u16>,
}

struct Running {
    list: List,
    since: f64,
    /// The game's own files are being read for it, on a thread of their own.
    job: Option<Receiver<Result<Box<dyn Way>, String>>>,
    way: Option<Box<dyn Way>>,
    /// It was begun: the mouse is aLogs'.
    on: bool,
    /// The player was told where this list can be opened.
    where_to: bool,
    hand: Hand,
    /// The game takes the mouse (it was moved for that once).
    mouse: bool,
    pointer: ((i32, i32), f64),
    next: f64,
    /// How many pieces were said to be found, and when.
    told: (usize, f64),
    /// When the game showed the picture looked at last, and when that was.
    shown: Option<f64>,
    looked: f64,
    /// None of its pages was up in the last picture.
    between: bool,
    /// On its way to where it begins. Then: the black a page comes out of lies over it still; and only parts of the picture were taken.
    way_in: Option<WayIn>,
    veil: Veil,
    part: bool,
    steps: String,
    /// How many pictures were read, and how long that took.
    read: (usize, f64),
    /// What is kept for a report.
    kept: Option<Kept>,
}

impl State {
    /// A walk is asked for, or on.
    pub fn asked(&self) -> bool {
        self.run.is_some()
    }

    pub fn walking(&self) -> bool {
        self.run.as_ref().is_some_and(|r| r.on)
    }
}

impl Meter {
    /// A notice of the game said that this one is the player's now. False: that was known.
    pub fn lists_add(&mut self, list: List, part: &str, id: &str, _now: f64) -> bool {
        if !self.lists_mine() {
            return false;
        }
        let mut s = lock(&self.lists.store);
        let new = s.add(list, part, id);
        if new {
            s.save(&self.env.data);
        }
        new
    }

    /// Are the lists read for this character: their switch, and somewhere to send the ticks.
    pub fn reads_lists(&self) -> bool {
        let to = |s: &Arc<Submitter>| !s.dev_plugins && !s.silent() && s.account_of(self.uid.as_deref().unwrap_or("")).is_some_and(|a| a.submit && a.link_character);
        !matches!(self.args.cfg.get("list_ticks"), Value::Bool(false)) && self.submitter.as_ref().is_some_and(to)
    }

    /// This character's file is the one in `store`.
    fn lists_mine(&mut self) -> bool {
        let Some(uid) = &self.uid else { return false };
        let mut s = lock(&self.lists.store);
        if s.uid != *uid || s.stamp != stamp(&store_path(&self.env.data, uid)) {
            *s = Store::load(&self.env.data, uid);
        }
        true
    }

    /// Once a second: the app's button, and what waits for the checklist.
    pub fn lists_tick(&mut self, out: &mut dyn Out, now: f64) {
        if self.args.replay {
            return;
        }
        self.lists_send(now);
        let path = self.env.data.join(REQUEST_FILE);
        let asked = std::fs::read_to_string(&path).ok().and_then(|t| serde_json::from_str::<J>(&t).ok());
        let Some((request, uid, list)) = asked.as_ref().and_then(|a| Some((a["request"].as_f64()?, a["uid"].as_str()?, List::of(a["list"].as_str()?)?))) else {
            if self.lists.run.is_some() {
                self.lists_end(out, "cancelled", now);
            }
            return;
        };
        if request == self.lists.asked {
            // (without the game's window, or a picture of it, no look is taken that could end it)
            let front = self.hwnd.is_some_and(win::is_foreground);
            let why = match &self.lists.run {
                None => None,
                Some(_) if self.hwnd.is_none() => Some("no_game"),
                Some(_) if !self.reads_lists() => Some("off"),
                Some(r) if r.on => (!front).then_some("away"),
                Some(r) => (now - r.since > COME_S).then_some("not_there"),
            };
            if let Some(why) = why {
                self.lists_end(out, why, now);
            }
            return;
        }
        self.lists.asked = request;
        let mine = self.lists_mine() && self.uid.as_deref() == Some(uid) && self.reads_lists();
        if !(-5.0..COME_S).contains(&(now - request)) {
            let _ = std::fs::remove_file(&path); // (from before the meter started)
            return;
        }
        let why = if !mine { Some("off") } else { self.hwnd.is_none().then_some("no_game") };
        if why.is_none() {
            log::info!(target: "meter", "{}: asked for, waiting for the game", list.screen());
        }
        let ahead = self.lists.ahead.take().filter(|a| a.0 == list).map(|a| a.1);
        self.lists.run = Some(Running {
            list,
            since: now,
            job: why.is_none().then(|| ahead.or_else(|| self.list_way(list))).flatten(),
            way: None,
            on: false,
            where_to: false,
            hand: Hand::default(),
            mouse: false,
            pointer: (win::pointer(), now),
            next: 0.0,
            told: (0, 0.0),
            shown: None,
            looked: 0.0,
            between: true,
            way_in: None,
            veil: Veil::default(),
            part: false,
            steps: String::new(),
            read: (0, 0.0),
            kept: None,
        });
        match why {
            Some(why) => self.lists_end(out, why, now),
            None => self.lists_say("waiting", None, now),
        }
    }

    /// This list comes next: what it needs is read already.
    pub fn lists_ahead(&mut self, list: List) {
        if self.lists.ahead.as_ref().is_none_or(|a| a.0 != list) {
            self.lists.ahead = self.list_way(list).map(|rx| (list, rx));
        }
    }

    /// The list's words in the game's language and its letters, taken from the game's files.
    fn list_way(&self, list: List) -> Option<Receiver<Result<Box<dyn Way>, String>>> {
        let (lang, log, fonts) = (self.game_lang.code_or_english().to_string(), self.args.player_log.clone(), self.env.data.join("gamefont"));
        let (tx, rx) = std::sync::mpsc::channel();
        let run = move || {
            alogs_capture::input::background_thread();
            let _ = tx.send(bundles::game(Some(&log)).ok_or_else(|| "not found".to_string()).and_then(|(pm, _)| list.way(&pm, &lang, &fonts, &log)));
        };
        std::thread::Builder::new().name("list".into()).spawn(run).is_ok().then_some(rx)
    }

    /// What waits goes to the checklist, on a thread of its own.
    fn lists_send(&mut self, now: f64) {
        if let Some(rx) = &self.lists.sending {
            let said = match rx.try_recv() {
                Ok(said) => said,
                Err(TryRecvError::Empty) => return,
                Err(TryRecvError::Disconnected) => Err(0),
            };
            self.lists.sending = None;
            match said {
                Ok(n) => {
                    self.lists.refused = None;
                    if let Some(n) = n {
                        log::info!(target: "meter", "Lists: {n} new ticks on the checklist");
                    }
                }
                Err(code) => {
                    self.lists.send_after = now + if code == 0 || code >= 500 { RETRY_S } else { REFUSED_S };
                    if self.lists.refused.replace(code) != Some(code) {
                        log::info!(target: "meter", "Lists: the checklist wasn't reached ({code}), tried again later");
                    }
                }
            }
        }
        if now < self.lists.send_after || self.lists.run.is_some() || self.fight.is_some() || !self.reads_lists() || !self.lists_mine() || lock(&self.lists.store).waiting().is_empty() {
            return;
        }
        let (Some(uid), Some(submitter)) = (self.uid.clone(), self.submitter.clone()) else { return };
        let (store, data) = (self.lists.store.clone(), self.env.data.clone());
        let (tx, rx) = std::sync::mpsc::channel();
        let run = move || {
            alogs_capture::input::background_thread();
            let _ = tx.send(send(&store, &data, &uid, &Site(&submitter), now as i64));
        };
        if std::thread::Builder::new().name("list-send".into()).spawn(run).is_ok() {
            self.lists.sending = Some(rx);
        }
    }

    /// How the walk stands, for the app's page.
    fn lists_say(&mut self, state: &str, why: Option<&str>, now: f64) {
        let Some(r) = &self.lists.run else { return };
        let (list, n) = (r.list, r.way.as_ref().map_or(0, |w| w.past()));
        let mut s = lock(&self.lists.store);
        s.v["lists"][list.name()]["walk"] = json!({ "state": state, "why": why, "n": n, "at": now as i64 });
        s.save(&self.env.data);
    }

    pub fn lists_end(&mut self, out: &mut dyn Out, why: &'static str, now: f64) {
        let Some(run) = self.lists.run.take() else { return };
        self.one_ended(why, run.list.pages());
        let (done, list) = (why == "done", run.list);
        let way = run.way.as_ref().filter(|_| run.on);
        let n = way.map_or(0, |w| w.past());
        {
            let mut s = lock(&self.lists.store);
            for (part, found) in way.iter().flat_map(|w| w.parts()) {
                s.take(list, part, &found, now as i64);
            }
            s.v["lists"][list.name()]["walk"] = json!({ "state": if done { "done" } else { "stopped" }, "why": (!done).then_some(why), "n": n, "at": now as i64 });
            s.save(&self.env.data);
        }
        let _ = std::fs::remove_file(self.env.data.join(REQUEST_FILE));
        let Some(way) = way else { return };
        let parts: Vec<String> = way.parts().iter().map(|(name, f)| format!("{name} {}/{}", f.ids.len(), f.have)).collect();
        log::info!(target: "meter", "{}: {why} in {:.0} s, found of what the game counts: {}; {}", list.screen(), now - run.since, parts.join(", "), way.says());
        log::info!(target: "meter", "{}, its steps (s):{}", list.screen(), run.steps);
        log::info!(target: "meter", "{}: {} pictures read in {:.0} ms each", list.screen(), run.read.0, 1000.0 * run.read.1 / run.read.0.max(1) as f64);
        let t = alogs_i18n::t;
        let name = t(&format!("mine.list.{}", list.name()));
        let said = |what: &str| alogs_i18n::tf(&format!("overlay.list.{what}.head"), &[("name", &name)]);
        let (head, detail) = match why {
            "done" => (said("done"), alogs_i18n::tf("overlay.list.done.detail", &[("n", &n.to_string())])),
            "lost" => (said("lost"), t("overlay.list.lost.detail")),
            "moved" => (said("stopped"), t("overlay.walk.stopped.moved")),
            _ => (said("stopped"), t("overlay.walk.stopped.detail")),
        };
        out.out("toast", Value::List(vec![Value::Str(head), Value::Str(detail), Value::Str(if done { "#9be27a" } else { "#f0c674" }.into())]));
    }

    /// Asked for, and not begun yet: it begins once the game is in front, the mouse rests and nothing else is going on.
    fn lists_start(&mut self, out: &mut dyn Out, im: &Image, front: bool, now: f64) -> bool {
        let Some(run) = &mut self.lists.run else { return false };
        if now - run.since > COME_S {
            self.lists_end(out, "not_there", now);
            return false;
        }
        if let Some(job) = &run.job {
            match job.try_recv() {
                Ok(Ok(way)) => (run.way, run.job) = (Some(way), None),
                Err(TryRecvError::Empty) => {}
                e => {
                    let said = if let Ok(Err(e)) = e { e } else { "its thread ended".into() };
                    log::info!(target: "meter", "{}: the game's data can't be read ({said})", run.list.screen());
                    self.lists_end(out, "data", now);
                    return false;
                }
            }
        }
        let at = win::pointer();
        if !front || at != run.pointer.0 {
            run.pointer = (at, now);
        }
        // (right after another one the mouse is still aLogs')
        let follows = self.all.follows(now).filter(|_| !run.where_to);
        let (rested, list, ready) = (follows.is_some() || now - run.pointer.1 >= REST_S, run.list, run.way.is_some());
        let t = alogs_i18n::t;
        // never in the middle of a run, nor while something else is gone through
        let run_on = self.types.walking() || self.tour.walking() || self.journal.walking() || self.place(now).is_some_and(|p| p != "world") || self.auto_active() || self.sim.tour.is_some() || self.sim.ctl.is_some();
        if !rested || run_on || self.fight.is_some() || self.egg.hold.is_some() {
            return false;
        }
        // (the game opens its Home Index only there)
        if list == List::Home && scene_of(self.space.as_deref()) != Some(HOMELAND_SCENE) {
            if let Some(r) = &mut self.lists.run
                && !std::mem::replace(&mut r.where_to, true)
            {
                out.out("toast", Value::List(vec![Value::Str(t("mine.list.home")), Value::Str(t("overlay.list.home.where")), Value::Str("#f0c674".into())]));
            }
            return false;
        }
        // (just arrived somewhere: the loading screen is still up, and the game hears no key)
        if !ready || now - self.space_at < ARRIVED_S {
            return false;
        }
        if Sheet::of((im.width, im.height)).is_empty() {
            self.lists_end(out, "window", now);
            return false;
        }
        log::info!(target: "meter", "{}: begins", list.screen());
        out.out("toast", Value::List(vec![Value::Str(self.one_of(t(&format!("mine.list.{}", list.name())))), Value::Str(t("overlay.walk.detail")), Value::Str("#9be27a".into())]));
        let diagnostic = matches!(self.args.cfg.get("app").get("diagnostic_mode"), Value::Bool(true));
        if let Some(r) = &mut self.lists.run {
            (r.on, r.way_in) = (true, Some(WayIn::new(list.begins(), follows, now)));
            if list == List::Case {
                r.kept = Kept::of(&self.env.data.join("logs"), diagnostic, im.size(), now);
            }
            if let Some(w) = &mut r.way {
                w.begin(now);
            }
        }
        self.lists_say("running", None, now);
        true
    }

    /// While a list is gone through its looks follow at once, each only of what the walk needs; the rest of the meter gets its turn
    /// every so often.
    pub fn lists_go_on(&mut self, frames: &mut dyn Frames, out: &mut dyn Out) {
        let until = self.env.now() + GO_ON_S;
        frames.set_quick(true);
        while self.lists.walking() && self.env.now() < until {
            frames.wait_for_new();
            let Some(hwnd) = self.hwnd else { break };
            let (w, h) = (self.frame_size.0.max(1) as f64, self.frame_size.1.max(1) as f64);
            let needs = self.lists.run.as_ref().and_then(|r| r.way.as_ref()).and_then(|w| w.needs());
            if let Some(r) = &mut self.lists.run {
                r.part = needs.is_some();
            }
            let now = self.env.now();
            let grabbed = match needs {
                Some(parts) => frames.grab_parts(hwnd, &parts.iter().map(|p| (p.0 / w, p.1 / h, p.2 / w, p.3 / h)).collect::<Vec<_>>()),
                None => frames.grab(hwnd, None),
            };
            self.game_only_keep(frames, now);
            let Some(im) = grabbed else {
                std::thread::sleep(std::time::Duration::from_millis(2));
                continue; // (not there yet)
            };
            // (a copy of the screen can have our own overlays in it, which only the meter's own look covers; and another size is its
            // matter too)
            if im.size() != self.frame_size || frames.screen_copy() {
                break;
            }
            self.lists_walk(frames, out, &im, now);
        }
        if let Some(r) = &mut self.lists.run {
            r.part = false;
        }
        frames.set_quick(false);
    }

    /// One more look for a walk that has the screen, at once after the one before. False: now it's the turn of the meter's own.
    pub fn walk_look(&mut self, frames: &mut dyn Frames, out: &mut dyn Out, walk: fn(&mut Meter, &mut dyn Frames, &mut dyn Out, &Image, f64) -> bool) -> bool {
        frames.wait_for_new();
        let (Some(hwnd), now) = (self.hwnd, self.env.now()) else { return false };
        let grabbed = frames.grab(hwnd, None);
        self.game_only_keep(frames, now);
        let Some(im) = grabbed else {
            std::thread::sleep(std::time::Duration::from_millis(2));
            return true; // (not there yet)
        };
        // (a copy of the screen can have our own overlays in it, which only the meter's own look covers; and another size is its
        // matter too)
        if im.size() != self.frame_size || frames.screen_copy() {
            return false;
        }
        walk(self, frames, out, &im, now);
        true
    }

    /// On every look while the walk is on. True: the look was its own.
    pub fn lists_walk(&mut self, frames: &mut dyn Frames, out: &mut dyn Out, im: &Image, now: f64) -> bool {
        let Some(run) = &mut self.lists.run else { return false };
        let front = self.hwnd.is_some_and(win::is_foreground);
        if !run.on {
            return self.lists_start(out, im, front, now);
        }
        let (waits, screen) = (now < run.next, run.list.screen());
        if !front {
            self.lists_end(out, "away", now);
            return false;
        }
        if self.fight.is_some() {
            self.lists_end(out, "fight", now);
            return false;
        }
        if waits || self.game_only(frames, screen, now) {
            return true;
        }
        let middle = self.middle();
        let Some(run) = &mut self.lists.run else { return false };
        let Some(way) = &mut run.way else { return false };
        // (the same picture again says nothing new; where nothing moves no other one comes for a while)
        let shown = frames.frame_time();
        if shown.is_some() && shown == run.shown && now - run.looked < SAME_S {
            return true;
        }
        (run.shown, run.looked) = (shown, now);
        let began = std::time::Instant::now();
        let Some(seen) = way.see(im) else { return true };
        run.read = (run.read.0 + 1, run.read.1 + began.elapsed().as_secs_f64());
        let screen = |(x, y): (f64, f64)| (self.origin.0 + x.round() as i32, self.origin.1 + y.round() as i32);
        let rest = screen(seen.rest);
        if let Some(way_in) = &mut run.way_in {
            let act = way_in.look(way_in::sight(im, seen.up), now);
            if act != Do::Begin {
                if let Some(key) = act.key() {
                    win::press_key(key);
                    run.steps += &format!(" {:.1} to it: Key({key}),", now - run.since);
                }
                return true;
            }
            run.steps += &format!(" (on the way:{})", way_in.told);
            run.way_in = None;
        }
        // (it is seen already, but hears no click yet)
        if !run.part && run.veil.lies(way_in::light(im), now) {
            return true;
        }
        // it stays where aLogs left it. In the world the game moves it, so that counts only from one of the pages to the next
        let between = std::mem::replace(&mut run.between, !seen.up);
        if seen.up {
            match run.hand.stands(between, middle, now) {
                Stands::There => {}
                Stands::Unsure => return true,
                Stands::Moved => {
                    self.lists_end(out, "moved", now);
                    return false;
                }
                Stands::Place => {
                    if !std::mem::replace(&mut run.mouse, true) {
                        win::wiggle_at(rest.0, rest.1);
                        run.next = now + 0.15;
                    }
                    run.hand.at = None;
                    run.hand.to(rest);
                    return true;
                }
            }
        }
        let act = way.step(now);
        if let (Some(kept), Some(told)) = (&mut run.kept, way.told()) {
            kept.look(im, told, &act, now);
        }
        if act != Act::Wait && run.steps.len() < STEPS_MAX {
            run.steps += &format!(" {:.1} {act:.0?},", now - run.since);
        }
        let made = match act {
            Act::Wait => true,
            Act::Click(at) => {
                let made = run.hand.click(screen(at), way.repeats(), self.hwnd.unwrap_or(0));
                if made {
                    run.hand.to(way.rest().map_or(rest, screen));
                }
                made
            }
            Act::Wheel(at, by) => {
                let over = screen(at);
                if run.hand.at == Some(over) && time() - run.hand.since >= ON_LIST_S && !way.repeats() {
                    win::wheel(by);
                } else {
                    win::scroll_at(over.0, over.1, by, true);
                    run.hand.at = Some(over);
                }
                true
            }
            Act::Key(key) => {
                win::press_key(key);
                true
            }
            Act::End(e) => {
                self.lists_end(out, match e {
                    Stop::Done => "done",
                    Stop::Lost => "lost",
                    Stop::Stuck => "stuck",
                    Stop::TimeUp => "time",
                }, now);
                return true;
            }
        };
        if !made {
            let away = !self.hwnd.is_some_and(win::is_foreground);
            self.lists_end(out, if away { "away" } else { "moved" }, now);
            return false;
        }
        if act != Act::Wait {
            way.made(time());
        }
        let past = way.past();
        if past > run.told.0 && now - run.told.1 >= SAY_S {
            run.told = (past, now);
            self.lists_say("running", None, now);
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    const UID: &str = "100200300";

    fn folder(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("alogs-lists-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn found(have: usize, of: usize, ids: &[i64]) -> Found {
        Found { have, of, ids: ids.iter().map(|i| format!("home:{i}")).collect(), unsure: have - ids.len() }
    }

    #[derive(Default)]
    struct Shelf {
        has: RefCell<BTreeSet<String>>,
        down: RefCell<Option<u16>>,
        asked: RefCell<Vec<usize>>,
    }
    impl Checklist for Shelf {
        fn completed(&self, _: &str) -> Result<Vec<String>, u16> {
            self.down.borrow().map_or(Ok(self.has.borrow().iter().cloned().collect()), Err)
        }
        fn add(&self, _: &str, set: &[&String]) -> Result<(), u16> {
            self.asked.borrow_mut().push(set.len());
            self.has.borrow_mut().extend(set.iter().map(|s| s.to_string()));
            Ok(())
        }
    }

    #[test]
    fn what_was_read_goes_onto_the_checklist_once() {
        let (dir, site) = (folder("once"), Shelf::default());
        site.has.borrow_mut().insert("home:2".into());
        let store = Mutex::new(Store::load(&dir, UID));
        lock(&store).take(List::Home, "furniture", &found(4, 9, &[1, 2, 3]), 10);
        assert_eq!(send(&store, &dir, UID, &site, 11), Ok(Some(2)), "one of them is there already");
        assert_eq!(send(&store, &dir, UID, &site, 12), Ok(None), "nothing waits");
        // read again, with one more; what the player unticked meanwhile stays so
        site.has.borrow_mut().remove("home:1");
        let store = Mutex::new(Store::load(&dir, UID));
        lock(&store).take(List::Home, "furniture", &found(4, 9, &[1, 3, 4]), 20);
        assert_eq!(send(&store, &dir, UID, &site, 21), Ok(Some(1)));
        assert_eq!(*site.has.borrow(), ["home:2", "home:3", "home:4"].map(String::from).into());
        let v = Store::load(&dir, UID).v;
        assert_eq!((&v["lists"]["home"]["parts"]["furniture"]["have"], &v["lists"]["home"]["parts"]["furniture"]["unsure"], &v["lists"]["home"]["ticks"]), (&json!(4), &json!(0), &json!(1)));
    }

    /// What a notice of the game says is new: a tick, and one more in its part where that was read before.
    #[test]
    fn a_new_thing_goes_onto_the_checklist_by_itself() {
        let (dir, site) = (folder("new"), Shelf::default());
        let store = Mutex::new(Store::load(&dir, UID));
        // (nothing of that list was read yet: only the tick)
        assert!(lock(&store).add(List::Home, "furniture", "home:7") && !lock(&store).add(List::Home, "furniture", "home:7"));
        assert!(lock(&store).v["lists"]["home"]["parts"]["furniture"].is_null());
        assert_eq!(send(&store, &dir, UID, &site, 11), Ok(Some(1)));
        lock(&store).take(List::Home, "furniture", &found(3, 9, &[1, 2, 7]), 20);
        assert!(!lock(&store).add(List::Home, "furniture", "home:2"), "known already");
        assert!(lock(&store).add(List::Home, "furniture", "home:4"));
        let part = lock(&store).v["lists"]["home"]["parts"]["furniture"].clone();
        assert_eq!((&part["have"], &part["of"], &part["unsure"]), (&json!(4), &json!(9), &json!(0)));
        assert_eq!(send(&store, &dir, UID, &site, 21), Ok(Some(3)));
        // what the player unticks stays so, also when the notice is seen again
        site.has.borrow_mut().remove("home:4");
        assert!(!lock(&store).add(List::Home, "furniture", "home:4"));
        assert_eq!((send(&store, &dir, UID, &site, 31), site.has.borrow().contains("home:4")), (Ok(None), false));
    }

    #[test]
    fn what_was_given_stays_given_after_clear_this_page() {
        let (dir, site) = (folder("clear"), Shelf::default());
        let store = Mutex::new(Store::load(&dir, UID));
        lock(&store).take(List::Home, "building", &found(2, 9, &[1, 2]), 10);
        assert_eq!(send(&store, &dir, UID, &site, 11), Ok(Some(2)));
        let given = lock(&store).v["given"].clone();
        std::fs::write(store_path(&dir, UID), json!({ "v": 1, "lists": {}, "given": given }).to_string()).unwrap();
        site.has.borrow_mut().clear();
        let store = Mutex::new(Store::load(&dir, UID));
        lock(&store).take(List::Home, "building", &found(2, 9, &[1, 2]), 20);
        assert_eq!(send(&store, &dir, UID, &site, 21), Ok(None));
        assert!(site.has.borrow().is_empty());
    }

    #[test]
    fn nothing_is_lost_while_the_site_is_away_and_much_goes_in_parts() {
        let (dir, site) = (folder("away"), Shelf { down: RefCell::new(Some(503)), ..Shelf::default() });
        let store = Mutex::new(Store::load(&dir, UID));
        let all: Vec<i64> = (0..4500).collect();
        lock(&store).take(List::Home, "furniture", &found(4500, 4500, &all), 10);
        assert_eq!(send(&store, &dir, UID, &site, 11), Err(503));
        assert_eq!(send(&store, &dir, "9", &site, 11), Ok(None), "somebody else plays now");
        *site.down.borrow_mut() = None;
        assert_eq!(send(&store, &dir, UID, &site, 12), Ok(Some(4500)));
        assert_eq!((*site.asked.borrow()).clone(), [2000, 2000, 500]);
    }

    #[test]
    fn nobody_has_more_than_there_is_and_what_was_found_stays() {
        let mut s = Store::default();
        s.take(List::Home, "mutants", &found(5, 8, &[1, 2, 3, 4, 5]), 1);
        // a later walk that was stopped in the middle
        s.take(List::Home, "mutants", &found(6, 8, &[1, 6]), 2);
        let p = &s.v["lists"]["home"]["parts"]["mutants"];
        assert_eq!((&p["have"], &p["of"], &p["unsure"], p["ids"].as_array().unwrap().len()), (&json!(6), &json!(8), &json!(0), 6));
    }
}
