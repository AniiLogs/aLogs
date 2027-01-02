//! Which Sparkling types a character has of each form, for its checklist: read from the Aniilog's own list of an Aniimo's looks
//! ("Switch Form" on its Field Notes) while it is open in Form Mode. What that list says goes into the same file and the same
//! way to the site as the Aniilog's share pictures (aniilog_export.rs), which can't tell the types apart.
//!
//! Who the list is about is told by the marked portrait at the top of the window (its name could be read, but only the
//! portrait tells the form in every language), which list it can be by the game's own table of each form's looks.

use crate::aniilog_export::{ART, Aniilogs, Checklist, Face, aniilogs, face, fit};
use crate::aniilog_walk::{Act, End, View, Walk};
use crate::aniimo_page::page_of;
use crate::meter::{Frames, Meter, Out};
use crate::party_tour::{Hand, Stands};
use crate::submit::Submitter;
use crate::way_in::{self, Do, To, Veil, WayIn};
use alogs_capture::win;
use alogs_gamedata::pmdata::PmData;
use alogs_pil::Image;
use alogs_pyval::Value;
use alogs_reader::aniilog_pages::{self as pages, Kind, Spot};
use alogs_reader::aniimo_page::Page;
use alogs_reader::{bundles, sparkling_list as list};
use serde_json::{Value as J, json};
use std::collections::{BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, TryRecvError};
use std::sync::{Arc, Mutex};
use std::time::SystemTime;

/// A portrait is a form's when it fits this well, and this much better than any other form's. (On 4K pictures of the game the
/// right one fits 0.97 and more, the next best 0.70 at most.)
const FITS: f32 = 0.85;
const AHEAD: f32 = 0.1;
const COLOURS: std::ops::Range<f32> = 0.75..1.3;

/// One form of the Aniilog.
pub struct Row {
    pub id: i64,
    /// Which Aniilog it is in, as an index of `Aniilogs::forms`.
    pub area: usize,
    /// Its Sparkling looks in the list's order (the game's numbers: 1 to 10 are Type I to X, 11 Dazzling, 12 Shadow).
    pub looks: Vec<i64>,
    face: Face,
}

/// What the list is compared with.
pub struct Table {
    pub rows: Vec<Row>,
    /// How many forms each Aniilog has, and the game's number of it.
    pub areas: Vec<usize>,
    pub names: Vec<String>,
}

/// Each form's Sparkling looks, smallest number first, as the list sorts them.
pub fn looks_of(pm: &mut PmData) -> Result<HashMap<i64, Vec<i64>>, String> {
    let t = pm.table("pet_avatar_data").map_err(|e| e.to_string())?;
    let mut out = HashMap::new();
    for (form, labels) in t.as_dict().ok_or("no looks")?.iter() {
        let Ok(id) = form.py_str().parse::<i64>() else { continue };
        let mut all = vec![];
        for (label, info) in labels.as_dict().into_iter().flat_map(|d| d.iter()) {
            if label.py_str() == "1" {
                all.extend(info.as_dict().into_iter().flat_map(|d| d.iter()).filter(|(k, _)| k.py_str().starts_with("shinyStyle")).filter_map(|(_, v)| v.as_i64()));
            } else if label.py_str() != "0" {
                // (a look of another kind stands between the usual one and these: not known how the list shows it)
                all.push(0);
            }
        }
        all.sort_unstable();
        out.insert(id, all);
    }
    Ok(out)
}

impl Table {
    pub fn load(pm: &Path, heads: &Path) -> Result<Table, String> {
        let mut pm = PmData::open(pm).map_err(|e| e.to_string())?;
        let looks = looks_of(&mut pm)?;
        Ok(Table::of(&aniilogs(&mut pm)?, &looks, &|icon| Image::open_png(&heads.join(format!("{icon}.png")))))
    }

    pub fn of(all: &Aniilogs, looks: &HashMap<i64, Vec<i64>>, art: &dyn Fn(&str) -> Option<Image>) -> Table {
        let mut rows = vec![];
        for (area, (_, forms)) in all.forms.iter().enumerate() {
            for f in forms {
                if let Some(a) = art(&f.icon) {
                    rows.push(Row { id: f.id, area, looks: looks.get(&f.id).cloned().unwrap_or_default(), face: face(&a) });
                }
            }
        }
        Table { rows, areas: all.forms.iter().map(|a| a.1.len()).collect(), names: all.forms.iter().map(|a| a.0.clone()).collect() }
    }

    /// Whose portrait this is. None: not clearly anybody's.
    pub fn who(&self, portrait: &Image) -> Option<&Row> {
        let at = (ART as i32 / 2, ART as i32 / 2);
        let (mut best, mut next): (Option<(f32, f32, &Row)>, f32) = (None, -1.0);
        for r in &self.rows {
            let (s, c) = fit(portrait, at, &r.face);
            if best.as_ref().is_none_or(|b| s > b.0) {
                next = best.as_ref().map_or(-1.0, |b| b.0);
                best = Some((s, c, r));
            } else if s > next {
                next = s;
            }
        }
        best.filter(|(s, c, _)| *s >= FITS && *s - next >= AHEAD && COLOURS.contains(c)).map(|b| b.2)
    }
}

/// What one look at the open list says for certain.
#[derive(Debug, Clone, PartialEq)]
pub struct Seen {
    pub form: i64,
    pub area: usize,
    /// The numbers of the owned looks.
    pub owned: Vec<i64>,
    /// Where the marked portrait is (px of a 4K screen).
    pub middle: f64,
}

/// The open list's owner and looks. None: not all of it is certain, or the list isn't as long as this form's is.
pub fn see(im: &Image, p: &Page, t: &Table) -> Option<Seen> {
    let looks = list::looks(im, p)?;
    let middle = list::marked(im, p)?;
    let row = t.who(&list::portrait(im, p, middle, list::PORTRAIT_SIDE, ART))?;
    Some(Seen { form: row.id, area: row.area, owned: owned(row, &looks)?, middle })
}

/// What the list says a character has of a form, by the game's own numbers of its looks.
fn owned(row: &Row, looks: &[bool]) -> Option<Vec<i64>> {
    // (Irisalis and Tempestra: a look of their own that the list doesn't show, only the usual one)
    if looks.is_empty() && row.looks.iter().all(|l| *l == 0) {
        return Some(vec![]);
    }
    (row.looks.len() == looks.len() && !row.looks.contains(&0)).then(|| row.looks.iter().zip(looks).filter(|(_, own)| **own).map(|(l, _)| *l).collect())
}

/// Everything the walk (aniilog_walk.rs) goes by, out of one picture of the game.
pub fn view(im: &Image, p: &Page, t: &Table) -> View {
    let mut v = View { kind: pages::kind(im, p), ..View::default() };
    match v.kind {
        Some(Kind::Cards { family: false, .. }) => v.overview = pages::overview_button(im, p),
        Some(Kind::Overview { family: false }) => v.caught = pages::caught_circles(im, p),
        Some(Kind::Looks | Kind::Notes) => {
            v.marked = list::marked(im, p);
            let Some(m) = v.marked else { return v };
            let there = |k: i32| Some(m + f64::from(k) * list::PORTRAIT_STEP).filter(|&x| list::portrait_there(im, p, x));
            (v.next, v.first) = (there(1), (1..=6).rev().find_map(|k| there(-k)));
            v.ahead = v.next.and_then(|x| t.who(&list::portrait(im, p, x, list::OTHER_SIDE, ART))).map(|r| r.id);
            let row = t.who(&list::portrait(im, p, m, list::PORTRAIT_SIDE, ART));
            v.who = row.map(|r| (r.id, r.area));
            if v.kind == Some(Kind::Looks) {
                v.family_list = list::up_in_family_mode(im, p);
                v.owned = row.filter(|_| !v.family_list).and_then(|r| owned(r, &list::looks(im, p)?));
            }
        }
        _ => {}
    }
    v
}

// ---- what is known of a character

pub fn types_path(data: &Path, uid: &str) -> PathBuf {
    data.join("sparkling-types").join(format!("{uid}.json"))
}

/// `<data>\sparkling-types\<uid>.json`: `forms`, each read form's owned looks; `waiting`, the ticks that aren't at the site
/// yet; `given`, those it ever got from here or was seen to have (never sent again: what the player unticks there stays
/// so); `walk`, how the last walk through the Aniilogs went.
#[derive(Debug, Clone, Default)]
pub struct Types {
    uid: String,
    v: J,
    /// When the file was written, as far as this knows: the app's "Clear this page" writes it too.
    stamp: Option<SystemTime>,
}

fn stamp(path: &Path) -> Option<SystemTime> {
    std::fs::metadata(path).and_then(|m| m.modified()).ok()
}

/// The checklist's ids for a form's owned looks. (Any of them is the form's Sparkling, as the game counts it.)
fn ids(form: i64, owned: &[i64]) -> impl Iterator<Item = String> {
    let state = |l: &i64| match l {
        1..=10 => Some(format!("type{l}")),
        11 => Some("dazzling".into()),
        12 => Some("shadow".into()),
        _ => None,
    };
    let mut all: Vec<String> = owned.iter().filter_map(state).collect();
    if !all.is_empty() {
        all.push("sparkling".into());
    }
    all.into_iter().map(move |s| format!("aniimo:{form}:{s}"))
}

fn set(v: &J) -> BTreeSet<String> {
    v.as_array().into_iter().flatten().filter_map(J::as_str).map(String::from).collect()
}

impl Types {
    pub fn load(data: &Path, uid: &str) -> Types {
        let path = types_path(data, uid);
        let stamp = stamp(&path);
        let v = std::fs::read_to_string(path).ok().and_then(|t| serde_json::from_str::<J>(&t).ok()).filter(|v| v["v"] == 1 && v["forms"].is_object());
        Types { uid: uid.into(), v: v.unwrap_or_else(|| json!({ "v": 1, "forms": {}, "waiting": [], "given": [] })), stamp }
    }

    fn save(&mut self, data: &Path) {
        let path = types_path(data, &self.uid);
        let _ = path.parent().map(std::fs::create_dir_all);
        if let Err(e) = alogs_protocol::settings::write_whole(&path, &self.v.to_string()) {
            log::info!(target: "meter", "Sparkling types: not saved ({e})");
        }
        self.stamp = stamp(&path);
    }

    /// A form's list was read. True: it says something new.
    pub fn take(&mut self, form: i64, owned: &[i64], now: i64) -> bool {
        let given = set(&self.v["given"]);
        let mut waiting = set(&self.v["waiting"]);
        // (what was read of it before and isn't sent yet gives way)
        let own = format!("aniimo:{form}:");
        waiting.retain(|i| !i.starts_with(&own));
        waiting.extend(ids(form, owned).filter(|i| !given.contains(i)));
        let key = form.to_string();
        let new = self.v["forms"][&key] != json!(owned);
        self.v["forms"][&key] = json!(owned);
        (self.v["waiting"], self.v["at"]) = (json!(waiting), json!(now));
        new
    }

    /// Which forms of each Aniilog have a Sparkling look, a Dazzling and a Shadow one, for the app's page: an Aniilog's picture shows
    /// only the look that is picked.
    pub fn sort_in(&mut self, table: &Table) {
        let mut areas: serde_json::Map<String, J> = table.names.iter().map(|n| (n.clone(), json!({ "sparkling": [], "dazzling": [], "shadow": [] }))).collect();
        for r in &table.rows {
            let owned: BTreeSet<String> = ids(r.id, &self.owned(r.id)).filter_map(|i| i.rsplit(':').next().map(String::from)).collect();
            for (look, forms) in areas[&table.names[r.area]].as_object_mut().into_iter().flatten() {
                if owned.contains(look) && let Some(forms) = forms.as_array_mut() {
                    forms.push(json!(r.id));
                }
            }
        }
        self.v["areas"] = J::Object(areas);
    }

    fn owned(&self, form: i64) -> Vec<i64> {
        self.v["forms"][form.to_string()].as_array().into_iter().flatten().filter_map(J::as_i64).collect()
    }

    /// Forms were read before it was kept which Aniilog they are in.
    fn unsorted(&self) -> bool {
        self.v["areas"].is_null() && self.v["forms"].as_object().is_some_and(|f| !f.is_empty())
    }

    pub fn waiting(&self) -> BTreeSet<String> {
        set(&self.v["waiting"])
    }

    /// The site has these now; `new` of them it didn't have before.
    fn went(&mut self, sent: &BTreeSet<String>, new: usize, now: i64) {
        let mut given = set(&self.v["given"]);
        given.extend(sent.iter().cloned());
        let waiting: Vec<String> = self.waiting().into_iter().filter(|i| !sent.contains(i)).collect();
        (self.v["given"], self.v["waiting"], self.v["sent"], self.v["ticks"]) = (json!(given), json!(waiting), json!(now), json!(new));
    }

    /// How many forms were read, and how many Sparkling looks they have.
    pub fn counts(&self) -> (usize, usize) {
        let forms = self.v["forms"].as_object();
        (forms.map_or(0, |f| f.len()), forms.into_iter().flatten().filter_map(|f| f.1.as_array()).map(Vec::len).sum())
    }
}

fn lock(t: &Mutex<Types>) -> std::sync::MutexGuard<'_, Types> {
    t.lock().unwrap_or_else(|e| e.into_inner())
}

/// Sends what waits, only what the checklist hasn't: the number of new ticks, None when nothing waited. (Never held while the site is asked: the
/// meter reads on.)
pub fn send(types: &Mutex<Types>, data: &Path, uid: &str, site: &dyn Checklist, now: i64) -> Result<Option<usize>, u16> {
    let waiting = { Some(lock(types)).filter(|t| t.uid == uid).map(|t| t.waiting()).unwrap_or_default() };
    if waiting.is_empty() {
        return Ok(None);
    }
    let has: BTreeSet<String> = site.completed(uid)?.into_iter().collect();
    let new: Vec<&String> = waiting.difference(&has).collect();
    if !new.is_empty() {
        site.add(uid, &new)?;
    }
    let mut t = lock(types);
    if t.uid == uid {
        t.went(&waiting, new.len(), now);
        t.save(data);
    }
    Ok(Some(new.len()))
}

// ---- the meter's side

/// The app's button: `{ "request": <when it was pressed>, "uid": … }`; the file taken away again is "Cancel".
const REQUEST_FILE: &str = "aniilog_walk.json";
/// The game's key for the Aniilog, unless the player changed it: K.
const ANIILOG_KEY: u16 = 0x4B;
/// So long the player has to go to the game after pressing the app's button.
const COME_S: f64 = 180.0;
/// The pointer has to rest this long before aLogs takes it, and counts as moved by the player this far (px) from where aLogs
/// left it.
const REST_S: f64 = 0.8;
/// How often the walk looks.
pub const EVERY_S: f64 = 0.01;
/// The arrow key is held this long at least.
const HELD_S: f64 = 0.02;
/// A list counts once it stood so long unchanged; one that says the same as the form's before, longer.
const STOOD_S: f64 = 0.25;
const SAME_S: f64 = 0.6;
/// What the lists are compared with is let go of so long after the last one.
const KEPT_S: f64 = 60.0;
/// Taken before it is needed (once a second), it stays so long more: until the walk that needs it is on.
const AHEAD_S: f64 = 6.0;

#[derive(Default)]
pub struct State {
    table: Option<Table>,
    job: Option<Receiver<Result<Table, String>>>,
    /// The game's data couldn't be read: not again before then.
    after: f64,
    /// The list is open, as far as known, and what the last look at it said, since when; and the last form's list.
    up_until: f64,
    seen: Option<(Seen, f64)>,
    last: Option<(i64, Vec<i64>)>,
    pub types: Arc<Mutex<Types>>,
    /// The last request dealt with, and the walk that is on.
    asked: f64,
    walk: Option<Running>,
    /// Whose forms are known to be sorted by Aniilog (`Types::sort_in`).
    sorted: Option<String>,
}

struct Running {
    since: f64,
    walk: Option<Walk>,
    hand: Hand,
    /// Where the player's pointer was, and since when it stands there.
    pointer: ((i32, i32), f64),
    next: f64,
    told: usize,
    /// The arrow key is down since then.
    down: Option<f64>,
    /// When the game showed the picture looked at last.
    shown: Option<f64>,
    /// On the way from one Aniimo to the next: only the row and the list are looked at.
    streak: bool,
    /// The game takes the mouse (it was moved for that once).
    mouse: bool,
    /// On its way to its first page; then the black that page comes out of lies over it still.
    way_in: Option<WayIn>,
    veil: Veil,
    /// Its steps with their times, for the log: the many from one Aniimo to the next only as their number.
    steps: String,
    onward: usize,
    /// For the log: how many pictures were looked at on the way from one Aniimo to the next, and how long the game took from the arrow
    /// key to the next one (when it was pressed, who was marked then, how often, and the sum).
    looks: usize,
    pressed: Option<(f64, Option<i64>)>,
    answers: (usize, f64),
}

/// So long the looks from one Aniimo to the next follow each other before the rest of the meter gets its turn.
const GO_ON_S: f64 = 2.0;

/// So long is the log's line of them at most.
const STEPS_MAX: usize = 4000;

impl State {
    /// A walk is asked for, or on.
    pub fn asked(&self) -> bool {
        self.walk.is_some()
    }

    pub fn walking(&self) -> bool {
        self.walk.as_ref().is_some_and(|r| r.walk.is_some())
    }

    /// What the walk needs of the game's picture on its way from one Aniimo to the next (shares of the window): the row at the
    /// top, and the list.
    pub fn parts(&self, (w, h): (usize, usize)) -> Option<Vec<(f64, f64, f64, f64)>> {
        self.walk.as_ref().filter(|r| r.streak && r.walk.is_some() && w > 0 && h > 0)?;
        let (w, h) = (w as f64, h as f64);
        let u = w.min(h * 16.0 / 9.0);
        let (k, right) = (u / 3840.0, w - u);
        let part = |x0: f64, y0: f64, x1: f64, y1: f64| ((right + x0 * k) / w, y0 * k / h, (right + x1 * k) / w, y1 * k / h);
        Some(vec![part(2360.0, 0.0, 3680.0, 236.0), part(2770.0, 280.0, 3790.0, 1730.0)])
    }

    /// The list is open, or a walk is on: whole pictures on every look.
    pub fn up(&self, now: f64) -> bool {
        now < self.up_until || self.walking()
    }

    /// Nothing is being read: what waits can go to the site.
    pub fn quiet(&self, now: f64) -> bool {
        !self.up(now) && self.walk.is_none()
    }
}

impl Meter {
    /// Are the lists read for this character: the switch of the Aniilog's ticks, and somewhere to send them.
    fn reads_types(&self) -> bool {
        let to = |s: &Arc<Submitter>| !s.dev_plugins && !s.silent() && s.account_of(self.uid.as_deref().unwrap_or("")).is_some_and(|a| a.submit && a.link_character);
        !matches!(self.args.cfg.get("aniilog_ticks"), Value::Bool(false)) && self.submitter.as_ref().is_some_and(to)
    }

    /// They come next: what the walk needs is read already, and kept.
    pub fn types_ahead(&mut self, now: f64) {
        if self.reads_types() {
            self.types_table(now);
            self.types.up_until = self.types.up_until.max(now - KEPT_S + AHEAD_S);
        }
    }

    /// The forms' portraits and looks, taken from the game's files on a thread of its own.
    fn types_table(&mut self, now: f64) -> bool {
        if self.types.table.is_some() {
            return true;
        }
        if let Some(job) = &self.types.job {
            match job.try_recv() {
                Ok(Ok(t)) => {
                    log::info!(target: "meter", "Sparkling types: {} forms known", t.rows.len());
                    (self.types.table, self.types.job) = (Some(t), None);
                    return true;
                }
                Ok(Err(e)) => {
                    log::info!(target: "meter", "Sparkling types: the game's data can't be read ({e})");
                    (self.types.job, self.types.after) = (None, now + 600.0);
                }
                Err(TryRecvError::Empty) => {}
                Err(TryRecvError::Disconnected) => (self.types.job, self.types.after) = (None, now + 600.0),
            }
            return false;
        }
        if now < self.types.after {
            return false;
        }
        self.load_icons();
        self.poll_icons();
        if self.icons_state.as_deref() != Some("ready") {
            return false;
        }
        let (log, heads) = (self.args.player_log.clone(), self.env.data.join("icons").join("heads"));
        let (tx, rx) = std::sync::mpsc::channel();
        let run = move || {
            alogs_capture::input::background_thread();
            let _ = tx.send(bundles::game(Some(&log)).ok_or_else(|| "not found".to_string()).and_then(|(pm, _)| Table::load(&pm, &heads)));
        };
        if std::thread::Builder::new().name("types".into()).spawn(run).is_ok() {
            self.types.job = Some(rx);
        }
        false
    }

    /// This character's file is the one in `types`.
    fn types_mine(&mut self) -> bool {
        let Some(uid) = &self.uid else { return false };
        let mut t = lock(&self.types.types);
        if t.uid != *uid || t.stamp != stamp(&types_path(&self.env.data, uid)) {
            *t = Types::load(&self.env.data, uid);
            drop(t);
            (self.types.seen, self.types.last) = (None, None);
        }
        true
    }

    /// Is the list of looks open, and to be read? A few points of the picture.
    pub fn types_page_up(&mut self, im: &Image) -> bool {
        self.fight.is_none() && self.uid.is_some() && !self.auto_active() && page_of(im).is_some_and(|p| pages::kind(im, &p) == Some(Kind::Looks))
            && self.reads_types()
    }

    pub fn types_seen(&mut self, now: f64) {
        self.types.up_until = self.types.up_until.max(now + crate::screens::FULL_HOLD_S);
    }

    /// On every look between fights while the list is open: what it says counts once it stood still.
    pub fn types_watch(&mut self, frames: &mut dyn Frames, im: &Image, now: f64) {
        if self.types.walk.is_some() || now >= self.types.up_until || !self.frame_full || self.parts_frame {
            return;
        }
        if !page_of(im).is_some_and(|p| pages::kind(im, &p) == Some(Kind::Looks)) {
            (self.types.up_until, self.types.seen) = (0.0, None);
            return;
        }
        self.types_seen(now);
        if !self.game_only(frames, "Aniilog", now) {
            self.types_look(im, now);
        }
    }

    pub fn types_look(&mut self, im: &Image, now: f64) {
        if !self.types_table(now) || !self.types_mine() {
            return;
        }
        let seen = page_of(im).and_then(|p| see(im, &p, self.types.table.as_ref()?));
        let Some(seen) = seen else {
            self.types.seen = None;
            return;
        };
        let since = match &self.types.seen {
            Some((was, since)) if (was.form, &was.owned) == (seen.form, &seen.owned) && (was.middle - seen.middle).abs() < 4.0 => *since,
            _ => now,
        };
        let same = self.types.last.as_ref().is_some_and(|(f, o)| *f != seen.form && *o == seen.owned);
        if now - since >= if same { SAME_S } else { STOOD_S } && self.types.last.as_ref().is_none_or(|(f, o)| (*f, o) != (seen.form, &seen.owned)) {
            self.types_take(seen.form, &seen.owned, now);
            self.types.last = Some((seen.form, seen.owned.clone()));
        }
        self.types.seen = Some((seen, since));
    }

    fn types_take(&mut self, form: i64, owned: &[i64], now: f64) {
        let mut t = lock(&self.types.types);
        let new = t.take(form, owned, now as i64);
        if let Some(table) = self.types.table.as_ref().filter(|_| new) {
            t.sort_in(table);
        }
        if new && self.types.walk.is_none() {
            t.save(&self.env.data);
            log::info!(target: "meter", "Sparkling types: one form's list read, {} of its looks caught", owned.len());
        }
    }

    // ---- the walk

    /// Once a second: the app's button, and what isn't needed any more.
    pub fn types_tick(&mut self, out: &mut dyn Out, now: f64) {
        if self.args.replay {
            return;
        }
        if self.types.table.is_some() && now > self.types.up_until + KEPT_S && self.types.walk.is_none() {
            (self.types.table, self.types.last) = (None, None);
        }
        self.types_sort(now);
        let path = self.env.data.join(REQUEST_FILE);
        let asked = std::fs::read_to_string(&path).ok().and_then(|t| serde_json::from_str::<J>(&t).ok());
        let Some((request, uid)) = asked.as_ref().and_then(|a| Some((a["request"].as_f64()?, a["uid"].as_str()?))) else {
            if self.types.walk.is_some() {
                self.types_end(out, "cancelled", now);
            }
            return;
        };
        if request == self.types.asked {
            // (without the game's window, or a picture of it, no look is taken that could end it)
            let front = self.hwnd.is_some_and(win::is_foreground);
            let why = match &self.types.walk {
                None => None,
                Some(_) if self.hwnd.is_none() => Some("no_game"),
                Some(_) if !self.reads_types() => Some("off"),
                Some(r) if r.walk.is_some() => (!front).then_some("away"),
                Some(r) => (now - r.since > COME_S).then_some("not_there"),
            };
            if let Some(why) = why {
                self.types_end(out, why, now);
            }
            return;
        }
        self.types.asked = request;
        if !self.types_mine() || self.uid.as_deref() != Some(uid) || !self.reads_types() {
            self.types_end(out, "off", now);
        } else if !(-5.0..COME_S).contains(&(now - request)) {
            let _ = std::fs::remove_file(&path); // (from before the meter started)
        } else if self.hwnd.is_none() {
            self.types_end(out, "no_game", now);
        } else {
            log::info!(target: "meter", "Aniilog walk: asked for, waiting for the game");
            self.types.walk = Some(Running { since: now, walk: None, hand: Hand::default(), pointer: (win::pointer(), now), next: 0.0, told: 0, down: None,
                shown: None, streak: false, mouse: false, way_in: None, veil: Veil::default(), steps: String::new(), onward: 0, looks: 0, pressed: None, answers: (0, 0.0) });
            self.types_say("waiting", None, now);
        }
    }

    /// Forms that an older aLogs read are sorted by Aniilog, once.
    fn types_sort(&mut self, now: f64) {
        if self.uid.is_none() || self.types.sorted == self.uid || self.fight.is_some() || self.types.walk.is_some() || !self.types_mine() {
            return;
        }
        if lock(&self.types.types).unsorted() {
            if !self.types_table(now) {
                return;
            }
            let mut t = lock(&self.types.types);
            if let Some(table) = &self.types.table {
                t.sort_in(table);
                t.save(&self.env.data);
            }
        }
        self.types.sorted = self.uid.clone();
    }

    /// How the walk stands, for the app's page.
    fn types_say(&mut self, state: &str, why: Option<&str>, now: f64) {
        let past = self.types.walk.as_ref().and_then(|r| r.walk.as_ref()).map_or(0, Walk::past);
        let of = self.types.table.as_ref().map_or(0, |t| t.rows.len());
        let mut t = lock(&self.types.types);
        t.v["walk"] = json!({ "state": state, "why": why, "past": past, "of": of, "at": now as i64 });
        t.save(&self.env.data);
    }

    pub fn types_end(&mut self, out: &mut dyn Out, why: &'static str, now: f64) {
        self.one_ended(why, 2);
        let done = why == "done";
        let run = self.types.walk.as_ref().and_then(|r| r.walk.as_ref());
        let (past, unread, again) = run.map_or((0, 0, 0), |w| (w.past(), w.unread.len(), w.again));
        let (late, changed, once, openings) = run.map_or((0, 0, 0, 0), |w| (w.late, w.changed, w.once, w.openings));
        let (pairs, skipped) = run.map_or((0, 0), |w| (w.pairs, w.skipped));
        let took = self.types.walk.as_ref().map_or(0.0, |r| now - r.since);
        self.types_say(if done { "done" } else { "stopped" }, (!done).then_some(why), now);
        let run = self.types.walk.take();
        if run.as_ref().is_some_and(|r| r.down.is_some()) {
            win::key_up(win::VK_RIGHT);
        }
        let (steps, looks, (n, answers)) = run.as_ref().map(|r| (r.steps.clone(), r.looks, r.answers)).unwrap_or_default();
        let began = run.is_some_and(|r| r.walk.is_some());
        let _ = std::fs::remove_file(self.env.data.join(REQUEST_FILE));
        self.aniilog.soon(); // (what was read goes to the site now)
        if began {
            log::info!(target: "meter", "Aniilog walk: {why}, {past} forms gone through in {took:.0} s, {unread} not read, {late} lists changed before and {changed} after they were read, {once} seen only once, \
                {again} gone back for, an Aniimo's page opened {openings} times");
            log::info!(target: "meter", "Aniilog walk, its steps (s):{steps}");
            log::info!(target: "meter", "Aniilog walk: {looks} pictures looked at between two Aniimo, {:.0} ms from the arrow key to the next one; {pairs} steps with two presses under way, {skipped} forms skipped by that", 1000.0 * answers / n.max(1) as f64);
            let t = alogs_i18n::t;
            let n = past.to_string();
            let (head, detail) = match why {
                "done" => (t("overlay.walk.done.head"), alogs_i18n::tf("overlay.walk.done.detail", &[("n", &n)])),
                "lost" => (t("overlay.walk.lost.head"), t("overlay.walk.lost.detail")),
                "moved" => (t("overlay.walk.stopped.head"), t("overlay.walk.stopped.moved")),
                _ => (t("overlay.walk.stopped.head"), t("overlay.walk.stopped.detail")),
            };
            out.out("toast", Value::List(vec![Value::Str(head), Value::Str(detail), Value::Str(if done { "#9be27a" } else { "#f0c674" }.into())]));
        }
    }

    /// On the way from one Aniimo to the next the looks follow each other at once, each only of what the walk needs; the rest of the
    /// meter gets its turn every so often.
    pub fn types_go_on(&mut self, frames: &mut dyn Frames, out: &mut dyn Out) {
        let until = self.env.now() + GO_ON_S;
        frames.set_quick(true);
        while self.env.now() < until {
            let (Some(parts), Some(hwnd)) = (self.types.parts(self.frame_size), self.hwnd) else { break };
            frames.wait_for_new();
            let now = self.env.now();
            let grabbed = frames.grab_parts(hwnd, &parts);
            self.game_only_keep(frames, now);
            let Some(im) = grabbed else {
                std::thread::sleep(std::time::Duration::from_millis(2));
                continue; // (not there yet)
            };
            // (our own overlays in a copy of the screen, or another size: the meter's own look takes care of those)
            if im.size() != self.frame_size || frames.screen_copy() {
                break;
            }
            self.parts_frame = true;
            self.types_walk(frames, out, &im, now);
        }
        frames.set_quick(false);
    }

    /// On every look while the walk is on. True: the look was its own.
    pub fn types_walk(&mut self, frames: &mut dyn Frames, out: &mut dyn Out, im: &Image, now: f64) -> bool {
        let Some(run) = &mut self.types.walk else { return false };
        let front = self.hwnd.is_some_and(win::is_foreground);
        if run.walk.is_none() {
            if now - run.since > COME_S {
                self.types_end(out, "not_there", now);
                return false;
            }
            let at = win::pointer();
            if !front || at != run.pointer.0 {
                run.pointer = (at, now);
            }
            // (right after another one the mouse is still aLogs')
            let follows = self.all.follows(now);
            let rested = follows.is_some() || now - run.pointer.1 >= REST_S;
            // never in the middle of a run
            let run_on = self.tour.walking() || self.journal.walking() || self.lists.walking() || self.place(now).is_some_and(|p| p != "world") || self.auto_active() || self.sim.tour.is_some() || self.sim.ctl.is_some();
            if !self.types_table(now) || !rested || run_on || self.fight.is_some() || self.egg.hold.is_some() {
                return false;
            }
            if page_of(im).is_none() {
                self.types_end(out, "window", now); // (higher than 16:9: its places aren't known)
                return false;
            }
            log::info!(target: "meter", "Aniilog walk: begins");
            let t = alogs_i18n::t;
            out.out("toast", Value::List(vec![Value::Str(self.one_of(t("overlay.walk.head"))), Value::Str(t("overlay.walk.detail")), Value::Str("#9be27a".into())]));
            if let Some(r) = &mut self.types.walk {
                (r.walk, r.way_in) = (Some(Walk::new(now)), Some(WayIn::new(To::Key(ANIILOG_KEY, true), follows, now)));
            }
            self.types_say("running", None, now);
            return true;
        }
        if run.down.is_some_and(|t| now - t >= HELD_S) {
            win::key_up(win::VK_RIGHT);
            run.down = None;
        }
        let waits = now < run.next;
        if !front {
            self.types_end(out, "away", now);
            return false;
        }
        if self.fight.is_some() {
            self.types_end(out, "fight", now);
            return false;
        }
        if waits || self.game_only(frames, "Aniilog", now) {
            return true;
        }
        let Some(p) = page_of(im) else { return true };
        let (shown, parts) = (frames.frame_time(), self.parts_frame);
        if let Some(run) = &mut self.types.walk {
            // (on the way from one to the next, the same picture again says nothing new; on a page where nothing moves there may
            // be no other)
            if run.streak && shown.is_some() && shown == run.shown {
                return true;
            }
            run.shown = shown;
        }
        if let Some(run) = &mut self.types.walk {
            if let Some(way_in) = &mut run.way_in {
                let act = way_in.look(way_in::sight(im, pages::kind(im, &p).is_some_and(|k| k != Kind::Menu)), now);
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
            if !parts && run.veil.lies(way_in::light(im), now) {
                return true;
            }
        }
        let middle = self.middle();
        let Some(table) = &self.types.table else { return true };
        let v = view(im, &p, table);
        if parts && v.kind != Some(Kind::Looks) {
            // (something else is up now: the whole picture says what)
            if let Some(run) = &mut self.types.walk {
                run.streak = false;
            }
            return true;
        }
        let (origin, edge) = (self.origin, |s: Spot| (s.x(&p), s.y(&p)));
        let screen = |s: Spot| {
            let (x, y) = edge(s);
            (origin.0 + x.round() as i32, origin.1 + y.round() as i32)
        };
        let Some(run) = &mut self.types.walk else { return false };
        run.next = now;
        run.streak = v.kind == Some(Kind::Looks) && !v.family_list && v.marked.is_some();
        // the pointer rests where nothing is under it; in the world the game moves it, so it counts only on the pages
        let rest = screen(pages::REST);
        if v.kind.is_none() {
            run.hand.at = None;
        } else {
            match run.hand.stands(false, middle, now) {
                Stands::There => {}
                Stands::Unsure => return true,
                Stands::Moved => {
                    self.types_end(out, "moved", now);
                    return false;
                }
                Stands::Place => {
                    if !std::mem::replace(&mut run.mouse, true) {
                        win::wiggle_at(rest.0, rest.1);
                        run.next = now + 0.3;
                    }
                    run.hand.at = None;
                    run.hand.to(rest);
                    return true;
                }
            }
        }
        let Some(walk) = &mut run.walk else { return false };
        let step = walk.step(&v, now);
        let (past, slow) = (walk.past(), walk.repeats());
        run.looks += usize::from(run.streak);
        let who = v.who.map(|w| w.0);
        if let Some((at, _)) = run.pressed.filter(|p| who.is_some() && who != p.1) {
            (run.pressed, run.answers) = (None, (run.answers.0 + 1, run.answers.1 + now - at));
        }
        if step.act == Act::Right {
            run.pressed = Some((now, who));
        }
        match step.act {
            Act::Wait => {}
            Act::Right => run.onward += 1,
            act if run.steps.len() < STEPS_MAX => {
                if run.onward > 0 {
                    run.steps += &format!(" {} onward,", std::mem::take(&mut run.onward));
                }
                run.steps += &format!(" {:.1} {act:.0?} on {:?},", now - run.since, v.kind);
            }
            _ => {}
        }
        if let Some((form, owned)) = step.read {
            self.types_take(form, &owned, now);
        }
        match step.act {
            Act::Wait => {}
            Act::Click(s) => {
                let game = self.hwnd.unwrap_or(0);
                let Some(run) = &mut self.types.walk else { return false };
                if !run.hand.click(screen(s), slow, game) {
                    self.types_end(out, if win::is_foreground(game) { "moved" } else { "away" }, now);
                    return false;
                }
                run.hand.to(rest);
            }
            Act::Right => {
                if let Some(run) = &mut self.types.walk {
                    if run.down.is_some() {
                        win::key_up(win::VK_RIGHT); // (never two presses in one)
                        std::thread::sleep(std::time::Duration::from_secs_f64(HELD_S));
                    }
                    win::key_down(win::VK_RIGHT);
                    run.down = Some(now);
                }
            }
            Act::Left => win::press_key(win::VK_LEFT),
            Act::Shortcut => win::press_key(ANIILOG_KEY),
            Act::Escape => win::press_key(win::VK_ESCAPE),
            Act::End(e) => {
                self.types_end(out, match e {
                    End::Done => "done",
                    End::Lost => "lost",
                    End::Stuck => "stuck",
                    End::TimeUp => "time",
                }, now);
                return true;
            }
        }
        if let Some(r) = &mut self.types.walk
            && past >= r.told + 10
        {
            r.told = past;
            self.types_say("running", None, now);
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
        let dir = std::env::temp_dir().join(format!("alogs-types-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// The player's checklist on the site.
    #[derive(Default)]
    struct List {
        has: RefCell<BTreeSet<String>>,
        asked: RefCell<Vec<usize>>,
        down: RefCell<Option<u16>>,
    }

    impl Checklist for List {
        fn completed(&self, _: &str) -> Result<Vec<String>, u16> {
            self.down.borrow().map_or_else(|| Ok(self.has.borrow().iter().cloned().collect()), Err)
        }
        fn add(&self, _: &str, set: &[&String]) -> Result<(), u16> {
            self.asked.borrow_mut().push(set.len());
            self.has.borrow_mut().extend(set.iter().map(|s| s.to_string()));
            Ok(())
        }
    }

    fn has(l: &List, id: &str) -> bool {
        l.has.borrow().contains(id)
    }

    #[test]
    fn each_type_has_its_tick_and_any_of_them_is_sparkling() {
        let all: Vec<String> = ids(1005100, &[1, 10, 11, 12]).collect();
        assert_eq!(all, ["aniimo:1005100:type1", "aniimo:1005100:type10", "aniimo:1005100:dazzling", "aniimo:1005100:shadow", "aniimo:1005100:sparkling"]);
        assert_eq!(ids(1005100, &[]).count(), 0);
        // (a look this doesn't know is no tick)
        assert_eq!(ids(1005100, &[13]).count(), 0);
    }

    /// The app's rows count by Aniilog: what any type says of a form, once.
    #[test]
    fn the_forms_are_sorted_by_their_aniilog() {
        let all = crate::aniilog_export::Aniilogs {
            forms: vec![("300001".into(), [1, 2, 3].map(|id| crate::aniilog_export::Form { id, icon: id.to_string() }).to_vec()),
                        ("1000".into(), [4, 5].map(|id| crate::aniilog_export::Form { id, icon: id.to_string() }).to_vec())],
            species: vec![],
            typed: BTreeSet::new(),
        };
        let table = Table::of(&all, &HashMap::new(), &|_| Some(Image::new(alogs_pil::Mode::Rgba, 64, 64, &[90, 60, 30, 255])));
        assert_eq!((table.rows.len(), &table.names[..]), (5, &["300001".to_string(), "1000".to_string()][..]));
        let mut t = Types { uid: "1".into(), v: json!({ "v": 1, "forms": { "1": [1, 10], "2": [], "4": [12], "5": [11, 3], "77": [1] }, "waiting": [], "given": [] }), stamp: None };
        assert!(t.unsorted());
        t.sort_in(&table);
        assert_eq!(t.v["areas"], json!({ "300001": { "sparkling": [1], "dazzling": [], "shadow": [] }, "1000": { "sparkling": [4, 5], "dazzling": [5], "shadow": [4] } }));
        assert!(!t.unsorted());
        t.v = json!({ "v": 1, "forms": {} });
        assert!(!t.unsorted(), "nothing was read yet");
    }

    #[test]
    fn only_what_the_checklist_lacks_goes_and_what_is_taken_away_there_stays_away() {
        let dir = folder("ticks");
        let site = List::default();
        site.has.borrow_mut().insert("aniimo:7:sparkling".into());
        let types = Mutex::new(Types::load(&dir, UID));
        assert_eq!(send(&types, &dir, UID, &site, 1), Ok(None), "nothing waits: the site isn't asked");
        assert!(lock(&types).take(7, &[6, 10], 10) && !lock(&types).take(7, &[6, 10], 11));
        lock(&types).take(8, &[], 12);
        assert_eq!(lock(&types).counts(), (2, 2));
        // not reached: it waits
        *site.down.borrow_mut() = Some(0);
        assert_eq!(send(&types, &dir, UID, &site, 13), Err(0));
        *site.down.borrow_mut() = None;
        assert_eq!(lock(&types).waiting().len(), 3);
        assert_eq!(send(&types, &dir, UID, &site, 14), Ok(Some(2)));
        assert!(has(&site, "aniimo:7:type6") && has(&site, "aniimo:7:type10"));
        // the player takes one away on the site, and the list is read again
        site.has.borrow_mut().remove("aniimo:7:type6");
        lock(&types).take(7, &[6, 10], 20);
        assert_eq!(send(&types, &dir, UID, &site, 21), Ok(None));
        assert!(!has(&site, "aniimo:7:type6"));
        // a new one is caught
        lock(&types).take(7, &[2, 6, 10], 30);
        assert_eq!(send(&types, &dir, UID, &site, 31), Ok(Some(1)));
        assert_eq!(*site.asked.borrow(), [2, 1]);
        // all of it is in the file
        let again = Types::load(&dir, UID);
        assert!(again.waiting().is_empty() && again.v["given"].as_array().unwrap().len() == 4 && again.counts() == (2, 3));
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn another_characters_types_are_not_sent_for_this_one() {
        let dir = folder("other");
        let types = Mutex::new(Types::load(&dir, "900"));
        lock(&types).take(7, &[1], 1);
        assert_eq!(send(&types, &dir, UID, &List::default(), 2), Ok(None));
        assert_eq!(lock(&types).waiting().len(), 2);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_half_written_file_is_an_empty_one() {
        let dir = folder("broken");
        let path = types_path(&dir, UID);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        for text in ["", "{", "[]", r#"{"v":2,"forms":{}}"#, r#"{"v":1}"#] {
            std::fs::write(&path, text).unwrap();
            assert_eq!(Types::load(&dir, UID).counts(), (0, 0), "{text}");
        }
        std::fs::remove_dir_all(dir).unwrap();
    }
}
