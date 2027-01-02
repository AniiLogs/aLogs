//! The Journey Journal, for the player's checklist: which pages of Writings, Landscapes and Curio a character has found.

use crate::aniilog_export::{Checklist, Site};
use crate::journal_walk::{Act, Found, Stop, Up, Walk};
use crate::meter::{Frames, Meter, Out};
use crate::lists::GO_ON_S;
use crate::party_tour::{Hand, Stands, time};
use crate::submit::Submitter;
use crate::way_in::{self, Do, To, Veil, WayIn};
use alogs_capture::win;
use alogs_gamedata::gamewords::{GameText, xdf_of};
use alogs_gamedata::whole::Whole;
use alogs_pil::Image;
use alogs_pyval::Value;
use alogs_reader::bundles;
use alogs_reader::gamefont::{ASIAN_FONTS, FONT_NAME, GameFont};
use alogs_reader::journal::{self as pages, Drawn, Entry, Journal, PARTS, Page, Sheet};
use alogs_reader::names::NameReader;
use serde_json::{Value as J, json};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, TryRecvError};
use std::sync::{Arc, Mutex};
use std::time::SystemTime;

/// The Journal as the game's own files have it, in the game's language (its code there, "en", "ja_JP").
pub fn words(pm: &Path, lang: &str) -> Result<Journal, String> {
    let data = Whole::open(pm).map_err(|e| e.to_string())?;
    let text = GameText::from_xdf(&xdf_of(pm).ok_or("the game's words aren't there")?, lang)?;
    journal_of(&|name| data.table(name), &|id| text.get(id).map(str::to_string))
}

/// Its tables: part > group > entry > page, each page an item, something to read, or a picture.
fn journal_of(table: &dyn Fn(&str) -> Option<Value>, word: &dyn Fn(u32) -> Option<String>) -> Result<Journal, String> {
    let get = |name: &str| table(name).ok_or_else(|| format!("{name} can't be read"));
    let (all, index) = (get("knowledge_total_data")?, get("knowledge_index_data")?);
    let (items, readings, pictures) = (get("item_data")?, get("item_viewer_data")?, get("knowledge_assets_data")?);
    let said = |id: &Value| id.as_i64().and_then(|id| word((id & 0xffff_ffff) as u32)).map(|t| pages::plain(&t)).unwrap_or_default();
    let row = |t: &Value, id: i64| t.as_dict().and_then(|d| d.get(&Value::Int(id)).cloned()).unwrap_or(Value::None);
    let numbered = |v: &Value| -> Vec<(i64, Value)> { v.as_dict().into_iter().flat_map(|d| d.iter()).filter_map(|(k, v)| Some((k.as_i64()?, v.clone()))).collect() };
    let mut out = Journal::default();
    for (part, groups) in numbered(&all) {
        let Some(part) = usize::try_from(part - 1).ok().filter(|p| *p < PARTS) else { continue };
        for (_, entries) in numbered(&groups) {
            for (_, entry) in numbered(&entries) {
                let mut found: Vec<(i64, Page)> = vec![];
                for (id, page) in numbered(&entry) {
                    let of = row(&index, id);
                    let source = of.get("id").as_i64().unwrap_or(id);
                    let (title, text) = match of.get("type").as_i64() {
                        Some(1) => (row(&items, source).get("itemName").clone(), row(&items, source).get("itemDes").clone()),
                        Some(2) => {
                            let r = row(&readings, source);
                            (r.get("title").clone(), if r.get("text").is_none() { r.get("desc").clone() } else { r.get("text").clone() })
                        }
                        _ => (row(&pictures, id).get("title").clone(), row(&pictures, id).get("desc").clone()),
                    };
                    found.push((page.get("pageId").as_i64().unwrap_or(0), Page { id, title: said(&title), text: said(&text) }));
                }
                found.sort_by_key(|p| (p.0, p.1.id));
                let name = said(entry.get("name"));
                if found.is_empty() || name.is_empty() {
                    return Err("an entry has no name or no page".into());
                }
                out.parts[part].push(Entry { name, pages: found.into_iter().map(|p| p.1).collect() });
            }
        }
    }
    if out.parts.iter().any(Vec::is_empty) { Err("a part has no entry".into()) } else { Ok(out) }
}

// ---- what is known of a character

/// The parts' names in the file, as the app's page has them.
const NAMES: [&str; PARTS] = ["writings", "landscapes", "curio"];

pub fn store_path(data: &Path, uid: &str) -> PathBuf {
    data.join("journal").join(format!("{uid}.json"))
}

/// `<data>\journal\<uid>.json`: `parts`, each with how many pages the player has and which; `waiting`, the pages that weren't
/// told to the checklist yet, and `told`, those that were; `given`, the ticks it ever got from here or was seen to have (never sent
/// again: what the player unticks there stays so); `walk`, how the last walk through the Journal went.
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

fn set<T: Ord>(v: &J, one: impl Fn(&J) -> Option<T>) -> BTreeSet<T> {
    v.as_array().into_iter().flatten().filter_map(one).collect()
}

fn page_id(v: &J) -> Option<i64> {
    v.as_str()?.strip_prefix("page:")?.parse().ok()
}

fn text(v: &J) -> Option<String> {
    v.as_str().map(String::from)
}

impl Store {
    pub fn load(data: &Path, uid: &str) -> Store {
        let path = store_path(data, uid);
        let stamp = stamp(&path);
        let v = std::fs::read_to_string(path).ok().and_then(|t| serde_json::from_str::<J>(&t).ok()).filter(|v| v["v"] == 1 && v["parts"].is_object());
        Store { uid: uid.into(), v: v.unwrap_or_else(|| json!({ "v": 1, "parts": {}, "waiting": [], "told": [], "given": [] })), stamp }
    }

    fn save(&mut self, data: &Path) {
        if self.uid.is_empty() {
            return; // (nobody's yet)
        }
        let path = store_path(data, &self.uid);
        let _ = path.parent().map(std::fs::create_dir_all);
        if let Err(e) = alogs_protocol::settings::write_whole(&path, &self.v.to_string()) {
            log::info!(target: "meter", "Journal: not saved ({e})");
        }
        self.stamp = stamp(&path);
    }

    /// A part was read. A page once found stays found.
    pub fn take(&mut self, part: usize, of: usize, found: &Found, now: i64) {
        let mut ids: BTreeSet<i64> = set(&self.v["parts"][NAMES[part]]["ids"], J::as_i64);
        ids.extend(&found.ids);
        let told = set(&self.v["told"], page_id);
        let mut waiting = set(&self.v["waiting"], page_id);
        waiting.extend(ids.difference(&told));
        self.v["parts"][NAMES[part]] = json!({ "have": found.have.max(ids.len()), "of": of, "ids": ids, "unsure": found.unsure.min(found.have.saturating_sub(ids.len())) });
        self.v["waiting"] = json!(waiting.iter().map(|i| format!("page:{i}")).collect::<Vec<_>>());
        self.v["at"] = json!(now);
    }

    fn found(&self) -> BTreeSet<i64> {
        NAMES.iter().flat_map(|n| set(&self.v["parts"][n]["ids"], J::as_i64)).collect()
    }

    pub fn waits(&self) -> bool {
        self.v["waiting"].as_array().is_some_and(|w| !w.is_empty())
    }
}

fn lock(s: &Mutex<Store>) -> std::sync::MutexGuard<'_, Store> {
    s.lock().unwrap_or_else(|e| e.into_inner())
}

/// One tick of the checklist, and the Journal's pages it stands for: a find on the map can hold several, and some pages have no
/// place there.
#[derive(Debug, Clone, PartialEq)]
pub struct Tick {
    pub id: String,
    pub pages: BTreeSet<i64>,
}

/// The checklist on the site; the tests' stands in for it.
pub trait Book: Checklist {
    /// All of its ticks for the Journal.
    fn journal(&self, uid: &str) -> Result<Vec<Tick>, u16>;
}

impl Book for Site<'_> {
    fn journal(&self, uid: &str) -> Result<Vec<Tick>, u16> {
        let v = self.get("progress/journal", uid)?;
        let tick = |t: &J| Some(Tick { id: t["id"].as_str()?.into(), pages: set(&t["pages"], J::as_i64) }).filter(|t| !t.pages.is_empty());
        v["ticks"].as_array().map(|all| all.iter().filter_map(tick).collect()).ok_or(0)
    }
}

/// Which ticks these pages are: a find once all its pages are found. Where the same page lies in several places one tick is
/// enough, and none when one of them is there already.
fn ticks(all: &[Tick], found: &BTreeSet<i64>, has: &dyn Fn(&str) -> bool) -> (BTreeSet<String>, BTreeSet<String>) {
    let mut places: BTreeMap<&BTreeSet<i64>, Vec<&str>> = BTreeMap::new();
    for t in all.iter().filter(|t| t.pages.is_subset(found)) {
        places.entry(&t.pages).or_default().push(&t.id);
    }
    let (mut new, mut there) = (BTreeSet::new(), BTreeSet::new());
    for ids in places.values() {
        match ids.iter().find(|id| has(id)) {
            Some(id) => there.insert(id.to_string()),
            None => new.insert(ids[0].to_string()),
        };
    }
    (new, there)
}

/// Sends what the checklist hasn't: the number of new ticks, None when nothing waited. (Never held while the site is asked: the
/// meter reads on.)
pub fn send(store: &Mutex<Store>, data: &Path, uid: &str, site: &dyn Book, now: i64) -> Result<Option<usize>, u16> {
    let Some((waiting, found, given)) = Some(lock(store)).filter(|s| s.uid == uid && s.waits()).map(|s| (set(&s.v["waiting"], page_id), s.found(), set(&s.v["given"], text))) else {
        return Ok(None);
    };
    let all = site.journal(uid)?;
    let has: BTreeSet<String> = site.completed(uid)?.into_iter().collect();
    let (new, there) = ticks(&all, &found, &|id| has.contains(id) || given.contains(id));
    if !new.is_empty() {
        site.add(uid, &new.iter().collect::<Vec<_>>())?;
    }
    let mut s = lock(store);
    if s.uid == uid {
        let mut given: BTreeSet<String> = set(&s.v["given"], text);
        given.extend(new.iter().cloned().chain(there));
        let mut told = set(&s.v["told"], page_id);
        told.extend(&waiting);
        let left: Vec<String> = set(&s.v["waiting"], page_id).difference(&waiting).map(|i| format!("page:{i}")).collect();
        (s.v["given"], s.v["waiting"], s.v["sent"], s.v["ticks"]) = (json!(given), json!(left), json!(now), json!(new.len()));
        s.v["told"] = json!(told.iter().map(|i| format!("page:{i}")).collect::<Vec<_>>());
        s.save(data);
    }
    Ok(Some(new.len()))
}

// ---- the meter's side

/// The app's button: `{ "request": <when it was pressed>, "uid": … }`; the file taken away again is "Cancel".
const REQUEST_FILE: &str = "journal_walk.json";
/// The game's key for the Log, unless the player changed it: L.
const LOG_KEY: u16 = 0x4C;
/// So long the player has to go to the game after pressing the app's button.
const COME_S: f64 = 180.0;
/// The pointer has to rest this long before aLogs takes it.
const REST_S: f64 = 0.8;
/// The words and letters are let go of so long after the last walk.
const KEPT_S: f64 = 60.0;
const RETRY_S: f64 = 60.0;
const REFUSED_S: f64 = 600.0;
const STEPS_MAX: usize = 3000;
/// So long the game's picture may be the same one.
const SAME_S: f64 = 0.25;
/// How many pages are found is said so often.
const SAY_S: f64 = 0.4;
/// The game turns what its pointer is over, once that has been there for so long.
const ON_LIST_S: f64 = 0.15;

/// The Journal's words in one language, drawn, and the letters to compare them with.
pub struct Tools {
    lang: String,
    pub words: Drawn,
    pub letters: NameReader,
}

/// The game's letters, as these words need them.
pub(crate) fn letters<'a>(fonts: &Path, player_log: &Path, words: impl Iterator<Item = &'a str>) -> Result<NameReader, String> {
    let load = |name: &str| GameFont::load(fonts, Some(player_log), name);
    let mut font = load(FONT_NAME)?;
    // (Chinese, Japanese and Korean stand in two other files of the game)
    let (lacks, all) = words.fold((0, 0), |(l, a), w| (l + usize::from(!font.covers(w)), a + 1));
    if lacks * 4 > all {
        font.others = ASIAN_FONTS.iter().map(|f| load(f)).collect::<Result<_, _>>()?;
    }
    Ok(NameReader::new(font))
}

impl Tools {
    pub fn load(pm: &Path, lang: &str, fonts: &Path, player_log: &Path) -> Result<Tools, String> {
        let journal = words(pm, lang)?;
        let letters = letters(fonts, player_log, journal.parts.iter().flatten().map(|e| e.name.as_str()))?;
        Ok(Tools { lang: lang.into(), words: Drawn::new(journal, &letters), letters })
    }
}

#[derive(Default)]
pub struct State {
    tools: Option<Tools>,
    job: Option<Receiver<Result<Tools, String>>>,
    /// The game's data couldn't be read: not again before then.
    after: f64,
    used: f64,
    store: Arc<Mutex<Store>>,
    /// The last request dealt with, and the walk that is on.
    asked: f64,
    run: Option<Running>,
    sending: Option<Receiver<Result<Option<usize>, u16>>>,
    send_after: f64,
    refused: Option<u16>,
}

struct Running {
    since: f64,
    walk: Option<Walk>,
    hand: Hand,
    /// The game takes the mouse (it was moved for that once).
    mouse: bool,
    pointer: ((i32, i32), f64),
    next: f64,
    /// How many pages were said to be found, and when.
    told: (usize, f64),
    /// When the game showed the picture looked at last, and when that was.
    shown: Option<f64>,
    looked: f64,
    /// None of its pages was up in the last picture.
    between: bool,
    /// On its way to its first page; then the black that page comes out of lies over it still.
    way_in: Option<WayIn>,
    veil: Veil,
    steps: String,
    /// How many pictures were read, and how long that took.
    read: (usize, f64),
}

impl State {
    /// A walk is asked for, or on.
    pub fn asked(&self) -> bool {
        self.run.is_some()
    }

    pub fn walking(&self) -> bool {
        self.run.as_ref().is_some_and(|r| r.walk.is_some())
    }
}

/// What the picture shows, and how the page lies in the window. `opening`: an entry was clicked, and the open page is looked at as
/// one of its pages.
fn see(im: &Image, t: &Tools, part: Option<usize>, opening: Option<usize>) -> Option<(Up, Sheet)> {
    let sheets = Sheet::of((im.width, im.height));
    for s in &sheets {
        if let Some(at) = pages::log_button(im, s) {
            return Some((Up::Log(at), *s));
        }
        if let Some(c) = pages::covers(im, s, &t.words, &t.letters) {
            return Some((Up::Covers(c), *s));
        }
        let rows = pages::rows(im, s);
        if rows.is_empty() {
            continue;
        }
        // (begun on a part's page nobody knows which: the walk goes back to the page before it)
        let part = part.unwrap_or(0);
        let list = pages::named(im, s, rows, part, &t.words, &t.letters);
        // (something in the world that only looks like a row has neither a name nor a counter)
        if list.count.is_none() && list.rows.iter().filter(|r| r.entry.is_some()).count() < 2 {
            continue;
        }
        let signs = opening.and_then(|_| pages::pages(im, s));
        let open = signs.as_ref().zip(opening).and_then(|(p, e)| pages::open_page(im, s, p.book, &t.words.journal.parts[part][e].pages, &t.letters));
        return Some((Up::Part { list, pages: signs, open }, *s));
    }
    Some((Up::Nothing, *sheets.first()?))
}

impl Meter {
    /// Is the Journal read for this character: its switch, and somewhere to send the ticks.
    fn reads_journal(&self) -> bool {
        let to = |s: &Arc<Submitter>| !s.dev_plugins && !s.silent() && s.account_of(self.uid.as_deref().unwrap_or("")).is_some_and(|a| a.submit && a.link_character);
        !matches!(self.args.cfg.get("journal_ticks"), Value::Bool(false)) && self.submitter.as_ref().is_some_and(to)
    }

    /// The Journal's words in the game's language and its letters, taken from the game's files on a thread of its own.
    fn journal_tools(&mut self, now: f64) -> bool {
        let lang = self.game_lang.code_or_english().to_string();
        if let Some(job) = &self.journal.job {
            match job.try_recv() {
                Ok(Ok(t)) => {
                    log::info!(target: "meter", "Journal: {} entries in {}", t.words.journal.parts.iter().map(Vec::len).sum::<usize>(), t.lang);
                    (self.journal.tools, self.journal.job, self.journal.used) = (Some(t), None, now);
                }
                Ok(Err(e)) => {
                    log::info!(target: "meter", "Journal: the game's data can't be read ({e})");
                    (self.journal.job, self.journal.after) = (None, now + 600.0);
                }
                Err(TryRecvError::Empty) => {}
                Err(TryRecvError::Disconnected) => (self.journal.job, self.journal.after) = (None, now + 600.0),
            }
        }
        if self.journal.tools.as_ref().is_some_and(|t| t.lang == lang) {
            return true;
        }
        if self.journal.job.is_some() || now < self.journal.after {
            return false;
        }
        let (log, fonts) = (self.args.player_log.clone(), self.env.data.join("gamefont"));
        let (tx, rx) = std::sync::mpsc::channel();
        let run = move || {
            alogs_capture::input::background_thread();
            let _ = tx.send(bundles::game(Some(&log)).ok_or_else(|| "not found".to_string()).and_then(|(pm, _)| Tools::load(&pm, &lang, &fonts, &log)));
        };
        if std::thread::Builder::new().name("journal".into()).spawn(run).is_ok() {
            self.journal.job = Some(rx);
        }
        false
    }

    /// It comes next: what it needs is read already, and kept.
    pub fn journal_ahead(&mut self, now: f64) {
        self.journal_tools(now);
        self.journal.used = now;
    }

    /// This character's file is the one in `store`.
    fn journal_mine(&mut self) -> bool {
        let Some(uid) = &self.uid else { return false };
        let mut s = lock(&self.journal.store);
        if s.uid != *uid || s.stamp != stamp(&store_path(&self.env.data, uid)) {
            *s = Store::load(&self.env.data, uid);
        }
        true
    }

    /// Once a second: the app's button, what waits for the checklist, and what isn't needed any more.
    pub fn journal_tick(&mut self, out: &mut dyn Out, now: f64) {
        if self.args.replay {
            return;
        }
        if self.journal.tools.is_some() && self.journal.run.is_none() && now > self.journal.used + KEPT_S {
            self.journal.tools = None;
        }
        self.journal_send(now);
        let path = self.env.data.join(REQUEST_FILE);
        let asked = std::fs::read_to_string(&path).ok().and_then(|t| serde_json::from_str::<J>(&t).ok());
        let Some((request, uid)) = asked.as_ref().and_then(|a| Some((a["request"].as_f64()?, a["uid"].as_str()?))) else {
            if self.journal.run.is_some() {
                self.journal_end(out, "cancelled", now);
            }
            return;
        };
        if request == self.journal.asked {
            // (without the game's window, or a picture of it, no look is taken that could end it)
            let front = self.hwnd.is_some_and(win::is_foreground);
            let why = match &self.journal.run {
                None => None,
                Some(_) if self.hwnd.is_none() => Some("no_game"),
                Some(_) if !self.reads_journal() => Some("off"),
                Some(r) if r.walk.is_some() => (!front).then_some("away"),
                Some(r) => (now - r.since > COME_S).then_some("not_there"),
            };
            if let Some(why) = why {
                self.journal_end(out, why, now);
            }
            return;
        }
        self.journal.asked = request;
        if !self.journal_mine() || self.uid.as_deref() != Some(uid) || !self.reads_journal() {
            self.journal_end(out, "off", now);
        } else if !(-5.0..COME_S).contains(&(now - request)) {
            let _ = std::fs::remove_file(&path); // (from before the meter started)
        } else if self.hwnd.is_none() {
            self.journal_end(out, "no_game", now);
        } else {
            log::info!(target: "meter", "Journal walk: asked for, waiting for the game");
            self.journal.run = Some(Running {
                since: now,
                walk: None,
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
                steps: String::new(),
                read: (0, 0.0),
            });
            self.journal_say("waiting", None, now);
        }
    }

    /// What waits goes to the checklist, on a thread of its own.
    fn journal_send(&mut self, now: f64) {
        if let Some(rx) = &self.journal.sending {
            let said = match rx.try_recv() {
                Ok(said) => said,
                Err(TryRecvError::Empty) => return,
                Err(TryRecvError::Disconnected) => Err(0),
            };
            self.journal.sending = None;
            match said {
                Ok(n) => {
                    self.journal.refused = None;
                    if let Some(n) = n {
                        log::info!(target: "meter", "Journal: {n} new ticks on the checklist");
                    }
                }
                Err(code) => {
                    self.journal.send_after = now + if code == 0 || code >= 500 { RETRY_S } else { REFUSED_S };
                    if self.journal.refused.replace(code) != Some(code) {
                        log::info!(target: "meter", "Journal: the checklist wasn't reached ({code}), tried again later");
                    }
                }
            }
        }
        if now < self.journal.send_after || self.journal.run.is_some() || self.fight.is_some() || !self.reads_journal() || !self.journal_mine() || !lock(&self.journal.store).waits() {
            return;
        }
        let (Some(uid), Some(submitter)) = (self.uid.clone(), self.submitter.clone()) else { return };
        let (store, data) = (self.journal.store.clone(), self.env.data.clone());
        let (tx, rx) = std::sync::mpsc::channel();
        let run = move || {
            alogs_capture::input::background_thread();
            let _ = tx.send(send(&store, &data, &uid, &Site(&submitter), now as i64));
        };
        if std::thread::Builder::new().name("journal-send".into()).spawn(run).is_ok() {
            self.journal.sending = Some(rx);
        }
    }

    /// How the walk stands, for the app's page.
    fn journal_say(&mut self, state: &str, why: Option<&str>, now: f64) {
        let n = self.journal.run.as_ref().and_then(|r| r.walk.as_ref()).map_or(0, Walk::past);
        let mut s = lock(&self.journal.store);
        s.v["walk"] = json!({ "state": state, "why": why, "n": n, "at": now as i64 });
        s.save(&self.env.data);
    }

    pub fn journal_end(&mut self, out: &mut dyn Out, why: &'static str, now: f64) {
        self.one_ended(why, 2);
        let done = why == "done";
        let run = self.journal.run.take();
        let walk = run.as_ref().and_then(|r| r.walk.as_ref());
        let n = walk.map_or(0, Walk::past);
        {
            let mut s = lock(&self.journal.store);
            if let (Some(w), Some(t)) = (walk, &self.journal.tools) {
                let whole = w.found.iter().enumerate().filter_map(|(part, f)| Some((part, f.clone()?)));
                for (part, f) in whole.chain(w.partly()) {
                    s.take(part, t.words.journal.of(part), &f, now as i64);
                }
            }
            s.v["walk"] = json!({ "state": if done { "done" } else { "stopped" }, "why": (!done).then_some(why), "n": n, "at": now as i64 });
            s.save(&self.env.data);
        }
        self.journal.used = now;
        let _ = std::fs::remove_file(self.env.data.join(REQUEST_FILE));
        let Some((run, walk)) = run.as_ref().and_then(|r| Some((r, r.walk.as_ref()?))) else { return };
        let parts: Vec<String> = walk.found.iter().map(|f| f.as_ref().map_or("-".into(), |f| format!("{}/{}", f.ids.len(), f.have))).collect();
        log::info!(target: "meter", "Journal walk: {why}, pages found of those the game counts: {} in {:.0} s, {} parts gone through again, {} clicks made again", parts.join(", "),
            now - run.since, walk.again, walk.repeated);
        log::info!(target: "meter", "Journal walk, its steps (s):{}", run.steps);
        let went: String = walk.went.iter().map(|(at, by)| format!(" {:.2} {by:.0},", at - run.since)).collect();
        log::info!(target: "meter", "Journal walk: {} pictures read in {:.0} ms each; its lists went (s, px):{went}", run.read.0, 1000.0 * run.read.1 / run.read.0.max(1) as f64);
        let t = alogs_i18n::t;
        let (head, detail) = match why {
            "done" => (t("overlay.journal.done.head"), alogs_i18n::tf("overlay.journal.done.detail", &[("n", &n.to_string())])),
            "lost" => (t("overlay.journal.lost.head"), t("overlay.journal.lost.detail")),
            "moved" => (t("overlay.journal.stopped.head"), t("overlay.walk.stopped.moved")),
            _ => (t("overlay.journal.stopped.head"), t("overlay.walk.stopped.detail")),
        };
        out.out("toast", Value::List(vec![Value::Str(head), Value::Str(detail), Value::Str(if done { "#9be27a" } else { "#f0c674" }.into())]));
    }

    /// Asked for, and not begun yet: it begins once the game is in front, the mouse rests and nothing else is going on.
    fn journal_start(&mut self, out: &mut dyn Out, im: &Image, front: bool, now: f64) -> bool {
        let Some(run) = &mut self.journal.run else { return false };
        if now - run.since > COME_S {
            self.journal_end(out, "not_there", now);
            return false;
        }
        let at = win::pointer();
        if !front || at != run.pointer.0 {
            run.pointer = (at, now);
        }
        // (right after another one the mouse is still aLogs')
        let follows = self.all.follows(now);
        let rested = follows.is_some() || now - run.pointer.1 >= REST_S;
        // never in the middle of a run, nor while something else is gone through
        let run_on = self.types.walking() || self.tour.walking() || self.lists.walking() || self.place(now).is_some_and(|p| p != "world") || self.auto_active() || self.sim.tour.is_some() || self.sim.ctl.is_some();
        if !self.journal_tools(now) || !rested || run_on || self.fight.is_some() || self.egg.hold.is_some() {
            return false;
        }
        if Sheet::of((im.width, im.height)).is_empty() {
            self.journal_end(out, "window", now);
            return false;
        }
        let every = self.dev.on("journal-every-page");
        log::info!(target: "meter", "Journal walk: begins{}", if every { " (every page is turned to)" } else { "" });
        let t = alogs_i18n::t;
        out.out("toast", Value::List(vec![Value::Str(self.one_of(t("overlay.journal.head"))), Value::Str(t("overlay.walk.detail")), Value::Str("#9be27a".into())]));
        if let Some(r) = &mut self.journal.run {
            (r.walk, r.way_in) = (Some(Walk::new(now, every)), Some(WayIn::new(To::Key(LOG_KEY, false), follows, now)));
        }
        self.journal_say("running", None, now);
        true
    }

    /// While the Journal is gone through its looks follow at once; the rest of the meter gets its turn every so often.
    pub fn journal_go_on(&mut self, frames: &mut dyn Frames, out: &mut dyn Out) {
        let until = self.env.now() + GO_ON_S;
        frames.set_quick(true);
        while self.journal.walking() && self.env.now() < until && self.walk_look(frames, out, Meter::journal_walk) {}
        frames.set_quick(false);
    }

    /// On every look while the walk is on. True: the look was its own.
    pub fn journal_walk(&mut self, frames: &mut dyn Frames, out: &mut dyn Out, im: &Image, now: f64) -> bool {
        let Some(run) = &mut self.journal.run else { return false };
        let front = self.hwnd.is_some_and(win::is_foreground);
        if run.walk.is_none() {
            return self.journal_start(out, im, front, now);
        }
        let waits = now < run.next;
        if !front {
            self.journal_end(out, "away", now);
            return false;
        }
        if self.fight.is_some() {
            self.journal_end(out, "fight", now);
            return false;
        }
        if waits || self.game_only(frames, "Journey Journal", now) {
            return true;
        }
        let middle = self.middle();
        let (Some(run), Some(tools)) = (&mut self.journal.run, &self.journal.tools) else { return false };
        let Some(walk) = &mut run.walk else { return false };
        // (the same picture again says nothing new; where nothing moves no other one comes for a while)
        let shown = frames.frame_time();
        if shown.is_some() && shown == run.shown && now - run.looked < SAME_S {
            return true;
        }
        (run.shown, run.looked) = (shown, now);
        let began = std::time::Instant::now();
        let Some((up, sheet)) = see(im, tools, walk.part, walk.opening()) else { return true };
        run.read = (run.read.0 + 1, run.read.1 + began.elapsed().as_secs_f64());
        let screen = |(x, y): (f64, f64)| (self.origin.0 + x.round() as i32, self.origin.1 + y.round() as i32);
        // the pointer waits beside everything, and over a part's list for the wheel: a row looks the same with the pointer on it
        let (rest, over) = (screen(pages::rest_at(&sheet)), screen(pages::list_at(&sheet)));
        if let Some(way_in) = &mut run.way_in {
            let act = way_in.look(way_in::sight(im, up != Up::Nothing), now);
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
        if run.veil.lies(way_in::light(im), now) {
            return true;
        }
        // it stays where aLogs left it. In the world the game moves it, so that counts only from one of the pages to the next
        let between = std::mem::replace(&mut run.between, up == Up::Nothing);
        if up != Up::Nothing {
            match run.hand.stands(between, middle, now) {
                Stands::There => {}
                Stands::Unsure => return true,
                Stands::Moved => {
                    self.journal_end(out, "moved", now);
                    return false;
                }
                Stands::Place => {
                    if !std::mem::replace(&mut run.mouse, true) {
                        win::wiggle_at(rest.0, rest.1);
                        run.next = now + 0.15;
                    }
                    run.hand.at = None;
                    run.hand.to(if walk.part.is_some() { over } else { rest });
                    return true;
                }
            }
        }
        let act = walk.step(&up, &tools.words.journal, now);
        let past = walk.past();
        if act != Act::Wait && run.steps.len() < STEPS_MAX {
            run.steps += &format!(" {:.1} {act:.0?},", now - run.since);
        }
        let game = self.hwnd.unwrap_or(0);
        let slow = walk.repeats();
        let after = if walk.part.is_some() { over } else { rest };
        let mut click = |at: (f64, f64)| {
            let made = run.hand.click(screen(at), slow, game);
            if made {
                run.hand.to(after);
            }
            made
        };
        let made = match act {
            Act::Wait => true,
            Act::Click(at) => click(at),
            Act::Row(middle) => click(pages::row_at(&sheet, middle)),
            Act::Wheel(by) => {
                if run.hand.at == Some(over) && time() - run.hand.since >= ON_LIST_S && !walk.slips() {
                    win::wheel(by);
                } else {
                    win::scroll_at(over.0, over.1, by, true);
                    run.hand.at = Some(over);
                }
                true
            }
            Act::Shortcut => {
                win::press_key(LOG_KEY);
                true
            }
            Act::Escape => {
                win::press_key(win::VK_ESCAPE);
                if run.hand.at.is_some() {
                    run.hand.to(rest);
                }
                true
            }
            Act::End(e) => {
                self.journal_end(out, match e {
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
            self.journal_end(out, if away { "away" } else { "moved" }, now);
            return false;
        }
        if act != Act::Wait
            && let Some(walk) = self.journal.run.as_mut().and_then(|r| r.walk.as_mut())
        {
            walk.made(time());
        }
        if let Some(r) = &mut self.journal.run
            && past > r.told.0
            && now - r.told.1 >= SAY_S
        {
            r.told = (past, now);
            self.journal_say("running", None, now);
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
        let dir = std::env::temp_dir().join(format!("alogs-journal-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn tick(id: &str, pages: &[i64]) -> Tick {
        Tick { id: id.into(), pages: pages.iter().copied().collect() }
    }

    fn found(have: usize, ids: &[i64], unsure: usize) -> Found {
        Found { have, ids: ids.iter().copied().collect(), unsure }
    }

    #[derive(Default)]
    struct Shelf {
        all: Vec<Tick>,
        has: RefCell<BTreeSet<String>>,
        down: RefCell<Option<u16>>,
    }
    impl Checklist for Shelf {
        fn completed(&self, _: &str) -> Result<Vec<String>, u16> {
            self.down.borrow().map_or(Ok(self.has.borrow().iter().cloned().collect()), Err)
        }
        fn add(&self, _: &str, set: &[&String]) -> Result<(), u16> {
            self.has.borrow_mut().extend(set.iter().map(|s| s.to_string()));
            Ok(())
        }
    }
    impl Book for Shelf {
        fn journal(&self, _: &str) -> Result<Vec<Tick>, u16> {
            Ok(self.all.clone())
        }
    }

    fn shelf() -> Shelf {
        // a find with two pages, one that lies in three places, and a page without a place
        Shelf { all: vec![tick("pin:a", &[1]), tick("pin:b", &[2, 3]), tick("pin:c1", &[4]), tick("pin:c2", &[4]), tick("pin:c3", &[4]), tick("page:5", &[5])], ..Shelf::default() }
    }

    #[test]
    fn a_find_is_ticked_once_all_its_pages_are_found_and_one_place_is_enough() {
        let (dir, site) = (folder("ticks"), shelf());
        let store = Mutex::new(Store::load(&dir, UID));
        lock(&store).take(0, 9, &found(3, &[1, 2, 4], 0), 10);
        assert!(lock(&store).waits());
        assert_eq!(send(&store, &dir, UID, &site, 11), Ok(Some(2)));
        assert_eq!(*site.has.borrow(), ["pin:a".to_string(), "pin:c1".into()].into());
        assert_eq!(send(&store, &dir, UID, &site, 12), Ok(None), "nothing waits");
        // the second page of the find comes with a later walk, in another part too
        let mut s = Store::load(&dir, UID);
        s.take(0, 9, &found(4, &[1, 2, 3, 4], 0), 13);
        s.take(2, 68, &found(1, &[5], 0), 13);
        let store = Mutex::new(s);
        assert_eq!(send(&store, &dir, UID, &site, 14), Ok(Some(2)));
        assert!(site.has.borrow().contains("pin:b") && site.has.borrow().contains("page:5"));
    }

    #[test]
    fn what_the_player_unticks_stays_so() {
        let (dir, site) = (folder("untick"), shelf());
        site.has.borrow_mut().insert("pin:c3".into());
        let store = Mutex::new(Store::load(&dir, UID));
        lock(&store).take(0, 9, &found(2, &[1, 4], 0), 10);
        assert_eq!(send(&store, &dir, UID, &site, 11), Ok(Some(1)), "the page in three places is ticked already, in the third");
        site.has.borrow_mut().clear();
        // read again, also after "Clear this page", which keeps what was given
        let given = lock(&store).v["given"].clone();
        std::fs::write(store_path(&dir, UID), json!({ "v": 1, "parts": {}, "waiting": [], "given": given }).to_string()).unwrap();
        let store = Mutex::new(Store::load(&dir, UID));
        lock(&store).take(0, 9, &found(2, &[1, 4], 0), 20);
        assert_eq!(send(&store, &dir, UID, &site, 21), Ok(Some(0)));
        assert!(site.has.borrow().is_empty());
    }

    #[test]
    fn what_cant_be_sent_waits() {
        let (dir, site) = (folder("waits"), shelf());
        *site.down.borrow_mut() = Some(503);
        let store = Mutex::new(Store::load(&dir, UID));
        lock(&store).take(0, 9, &found(1, &[1], 0), 10);
        assert_eq!(send(&store, &dir, UID, &site, 11), Err(503));
        assert!(lock(&store).waits() && site.has.borrow().is_empty());
        assert_eq!(send(&store, &dir, "another", &site, 11), Ok(None), "another character's is never sent for this one");
        *site.down.borrow_mut() = None;
        assert_eq!(send(&store, &dir, UID, &site, 12), Ok(Some(1)));
        assert!(!lock(&store).waits());
    }

    #[test]
    fn a_page_once_found_stays_found() {
        let dir = folder("stays");
        let mut s = Store::load(&dir, UID);
        s.take(0, 85, &found(3, &[1, 2, 3], 0), 10);
        s.take(0, 85, &found(4, &[1, 9], 2), 20);
        s.save(&dir);
        let s = Store::load(&dir, UID);
        assert_eq!(s.v["parts"]["writings"], json!({ "have": 4, "of": 85, "ids": [1, 2, 3, 9], "unsure": 0 }));
        assert_eq!(s.found(), [1, 2, 3, 9].into());
    }

    #[test]
    fn the_journal_as_the_games_files_have_it() {
        let v = |j: J| -> Value { value(&j) };
        let table = |name: &str| {
            Some(v(match name {
                "knowledge_total_data" => json!({
                    "1": { "maxNum": 2, "5002": { "1011": { "name": 7, "#101102": { "pageId": 2 }, "#101101": { "pageId": 1 } } } },
                    "2": { "5003": { "1012": { "name": 8, "#101201": { "pageId": 1 } } } },
                    "3": { "5005": { "1030": { "name": 9, "#103002": { "pageId": 1 } } } },
                }),
                "knowledge_index_data" => json!({ "101101": { "type": 2, "id": 14 }, "101102": { "type": 2, "id": 15 }, "101201": { "type": 4 }, "103002": { "type": 1, "id": 700 } }),
                "item_data" => json!({ "700": { "itemName": 3, "itemDes": 4 } }),
                "item_viewer_data" => json!({ "14": { "title": 1, "text": 2 }, "15": { "title": 1, "desc": 4 } }),
                "knowledge_assets_data" => json!({ "101201": { "title": 5 } }),
                _ => return None,
            }))
        };
        let word = |id: u32| ["", "Notes", "<style=X>Page</style> 1", "Aimo Core", "A core", "A Mural", "", "Old Notes", "Mural", "Core"].get(id as usize).map(|w| w.to_string());
        let j = journal_of(&table, &word).unwrap();
        let page = |id, title: &str, text: &str| Page { id, title: title.into(), text: text.into() };
        assert_eq!(j.parts[0], [Entry { name: "Old Notes".into(), pages: vec![page(101101, "Notes", "Page 1"), page(101102, "Notes", "A core")] }]);
        assert_eq!(j.parts[1], [Entry { name: "Mural".into(), pages: vec![page(101201, "A Mural", "")] }]);
        assert_eq!(j.parts[2], [Entry { name: "Core".into(), pages: vec![page(103002, "Aimo Core", "A core")] }]);
        assert!(journal_of(&|n| table(n).filter(|_| n != "item_data"), &word).is_err(), "a table that can't be read is no empty Journal");
    }

    /// As the game's file has it: keys that are numbers are numbers ("#": only to have two kinds in one row here).
    fn value(j: &J) -> Value {
        match j {
            J::Object(o) => {
                let mut d = alogs_pyval::Dict::new();
                for (k, v) in o {
                    d.insert(k.trim_start_matches('#').parse::<i64>().map_or_else(|_| Value::Str(k.clone()), Value::Int), value(v));
                }
                Value::Dict(d)
            }
            J::Number(n) => Value::Int(n.as_i64().unwrap()),
            J::String(s) => Value::Str(s.clone()),
            _ => Value::None,
        }
    }
}
