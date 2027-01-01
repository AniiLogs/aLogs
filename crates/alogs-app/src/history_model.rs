//! Random orders of events against a plain list of runs: whatever happens around the folder, no run is ever lost
//! (docs/run-history.md, "A folder of the player's choice", which also says what is not in here). The code under test is
//! the real one: `change_folder`, what a later start copies, and the crate's files. In those two, each file operation of the
//! thread at work can be the one where a drive goes away, is full, or aLogs is closed (`alogs_history::disk`).
//!
//! The normal run tries `ORDERS` fixed ones. A longer search, a failing one, or the same one again:
//!   ALOGS_HISTORY_ORDERS=100000 ALOGS_HISTORY_SEED=1 cargo test -p alogs-app history::model -- --nocapture
//! A failure prints its seed and the shortest order found that still fails.

use super::*;
use alogs_history::disk;
use std::collections::{BTreeMap, BTreeSet};
use std::io;
use std::panic::{catch_unwind, resume_unwind, AssertUnwindSafe};
use std::sync::{Arc, MutexGuard, OnceLock};

/// How many orders the normal test run tries, and how many events each has.
const ORDERS: u64 = 24;
const EVENTS: u64 = 14;
const UIDS: [&str; 2] = ["100000001", "100000002"];
/// The drives: two empty ones, an older record of the same characters, somebody else's files, and one that another
/// aLogs uses.
const STICKS: usize = 5;
const OLDER: usize = 2;
const FOREIGN: usize = 3;
const OTHERS: usize = 4;
/// Nearly every move has fewer file operations than this; a fault comes at one of them.
const TICKS: u64 = 420;
/// The model's clock: long before now, so that `until` (the real one) is after all of it.
const T0: f64 = 1_700_000_000.0;

struct Rng(u64);

impl Rng {
    fn new(seed: u64) -> Rng {
        Rng(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1)
    }
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545_f491_4f6c_dd1d) >> 16
    }
    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
    fn one_in(&mut self, n: u64) -> bool {
        self.below(n) == 0
    }
}

/// What the meter or somebody else does in between.
#[derive(Clone, Debug, PartialEq)]
enum Do {
    /// A run is written down, with these pictures (bit 1: result, bit 2: Battle Data), over or still going on.
    Record { uid: usize, pictures: u64, open: bool },
    /// The last run again: `more` is known of it, or it says something else, or less.
    Correct { how: u64, pictures: u64 },
    /// The meter's carrier has its turn.
    Carry,
    /// The run counted from the last one is deleted.
    Delete(usize),
    /// Another aLogs begins to use this drive's folder, with a run of its own.
    Another(usize),
}

#[derive(Clone, Debug, PartialEq)]
enum What {
    /// aLogs is closed right here: a power cut, or the player.
    Closed,
    Full(Option<usize>),
    /// Nothing can be written or removed.
    Locked(usize),
    Gone(usize),
    Back(usize),
    /// The drive asked next refuses so many operations in a row, then all is well: it isn't there for a moment, or can't
    /// be read.
    Blink { gone: bool, calls: u64 },
    /// The player presses "Stop".
    Stop,
    /// The settings can't be read (or saved) from here on.
    NoSettings,
    Meanwhile(Do),
}

/// `what` happens before this file operation, counted from the event's start.
#[derive(Clone, Debug, PartialEq)]
struct Fault {
    at: u64,
    what: What,
}

/// How the picked folder is written.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Name {
    Plain,
    Upper,
    Dots,
    /// Through a junction.
    Link,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Pick {
    /// "aLogs' own folder".
    Own,
    /// aLogs' data folder, picked by hand.
    Data,
    Stick(usize),
    /// A new folder in the one of this drive.
    Inside(usize),
    /// The drive itself.
    Around(usize),
}

#[derive(Clone, Debug, PartialEq)]
enum Event {
    Now(Do),
    Move { to: Pick, name: Name, take: bool, late: bool, first: Option<Do>, faults: Vec<Fault> },
    /// The settings can't be read as the player picks another folder, or as aLogs starts.
    Unread(Pick),
    Gone(usize),
    /// Another drive comes under the letter of the one in use.
    Swapped,
    Back(usize),
    /// aLogs is closed and started again.
    Start(Vec<Fault>),
    Switch(bool),
    /// So many outdated lines that the file is written anew.
    Tidy,
    /// The player deletes a copy that the tab says can be deleted.
    DropCopy,
    /// Everything is back and aLogs starts again: now all of it has to be in the folder in use.
    Quiet,
}

fn a_do(r: &mut Rng) -> Do {
    match r.below(12) {
        0..=4 => Do::Record { uid: usize::from(r.one_in(4)), pictures: r.below(4), open: r.one_in(5) },
        5..=7 => Do::Correct { how: r.below(6), pictures: r.below(4) },
        8 | 9 => Do::Carry,
        10 => Do::Delete(r.below(6) as usize),
        _ => Do::Another(r.below(STICKS as u64) as usize),
    }
}

fn faults(r: &mut Rng) -> Vec<Fault> {
    let n = [0, 1, 1, 1, 2, 2, 3][r.below(7) as usize];
    let mut all: Vec<Fault> = (0..n)
        .map(|_| {
            // (as likely among the first few as among all)
            let most = [12, 50, 120, TICKS][r.below(4) as usize];
            let stick = r.below(STICKS as u64) as usize;
            let what = match r.below(19) {
                14..=16 => What::Blink { gone: !r.one_in(3), calls: 1 + r.below(8) },
                17 | 18 => What::Stop,
                0..=2 => What::Closed,
                3 | 4 => What::Full(if r.one_in(3) { None } else { Some(stick) }),
                5 => What::Locked(stick),
                6 | 7 => What::Gone(stick),
                8 => What::Back(stick),
                9 => What::NoSettings,
                _ => What::Meanwhile(a_do(r)),
            };
            Fault { at: 1 + r.below(most), what }
        })
        .collect();
    all.sort_by_key(|f| f.at);
    all
}

fn a_pick(r: &mut Rng) -> Pick {
    let stick = r.below(STICKS as u64) as usize;
    match r.below(12) {
        0 | 1 => Pick::Own,
        2 => Pick::Data,
        3 => Pick::Inside(stick),
        4 => Pick::Around(stick),
        _ => Pick::Stick(stick),
    }
}

fn an_event(r: &mut Rng) -> Event {
    let stick = r.below(STICKS as u64) as usize;
    match r.below(40) {
        0..=12 => Event::Now(a_do(r)),
        13..=23 => Event::Move {
            to: a_pick(r),
            name: [Name::Plain, Name::Plain, Name::Upper, Name::Dots, Name::Link][r.below(5) as usize],
            take: !r.one_in(5),
            late: r.one_in(4),
            first: if r.one_in(3) { Some(a_do(r)) } else { None },
            faults: faults(r),
        },
        24 => Event::Unread(a_pick(r)),
        25..=27 => Event::Gone(stick),
        28 => Event::Swapped,
        29..=31 => Event::Back(stick),
        32 | 33 => Event::Start(faults(r)),
        34 => Event::Switch(false),
        35 => Event::Switch(true),
        36 => Event::Tidy,
        37 => Event::DropCopy,
        _ => Event::Quiet,
    }
}

fn an_order(seed: u64) -> Vec<Event> {
    let mut r = Rng::new(seed);
    (0..EVENTS).map(|_| an_event(&mut r)).collect()
}

/// One run as the model has it.
#[derive(Clone, Debug)]
struct Known {
    uid: usize,
    /// Every state it was given; the last one counts.
    states: Vec<Run>,
    /// The last state has to win. Not when an older one that says as much is in another folder too: nobody can tell the order
    /// of those two, and any may be the one that is kept.
    grows: bool,
    /// What was kept of its two pictures.
    pictures: [Vec<Vec<u8>>; 2],
    /// The last one has to win: no other folder had an older one when it was written.
    sure: [bool; 2],
    /// They stayed behind in a folder that was left without its runs.
    behind: [bool; 2],
    /// The folder chosen without the runs has an older one.
    old_look: [bool; 2],
    /// So did its last state: an older copy of the run was in the folder that was chosen without them.
    older: bool,
    deleted: bool,
    /// Deleted in the folder in use: it mustn't come back there.
    stays_deleted: bool,
    /// The folder in use has it, or gets it once everything answers.
    expected: bool,
    /// Another aLogs' own, which has to stay in that drive's folder.
    theirs: Option<usize>,
    /// It came to a folder that aLogs has left: the next start looks there, and only then is the tab right about it.
    unseen: bool,
}

struct State {
    settings: Value,
    /// The folder the meter writes to: it hears of a change a moment later.
    meter: Place,
    meter_on: bool,
    runs: BTreeMap<String, Known>,
    last: Option<String>,
    count: u64,
    /// Which drive is under each letter: the first one, or the other that came in its place.
    other: [bool; STICKS],
    /// The player picked that other one: it is the one in use from then on.
    taken: [bool; STICKS],
    gone: [bool; STICKS],
    /// It is really away on the disk too (a folder with an open file can't be moved at once).
    away: [bool; STICKS],
    full: [bool; STICKS],
    locked: [bool; STICKS],
    home_full: bool,
    unread: bool,
    /// aLogs' own folder was left, and whether its runs went along.
    home_followed: bool,
    during: Option<bool>,
    stop: bool,
    /// The drive that refuses right now, how, and how often still.
    blink: Option<(Option<usize>, io::ErrorKind, u64)>,
    // the hook's
    armed: bool,
    tick: u64,
    faults: Vec<Fault>,
    held: usize,
    inside: bool,
    /// The folder a move takes the runs to, and which it had already.
    target: Option<(String, BTreeSet<String>)>,
    /// Written while a move was at it: whether the last one won is only certain once it ended well. The page, or the run itself.
    risky: Vec<(String, Option<usize>)>,
    seen: Seen,
}

impl State {
    fn saw(&mut self, what: &str) {
        *self.seen.entry(what.into()).or_default() += 1;
    }
}

/// How often what happened. A test that never gets far shows there.
type Seen = BTreeMap<String, u64>;

/// aLogs is closed: nothing after this happens.
struct Closed;

struct World {
    d: PathBuf,
    link: PathBuf,
    thread: std::thread::ThreadId,
    s: Mutex<State>,
}

type Found = Result<(), String>;

macro_rules! must {
    ($ok:expr, $($why:tt)+) => { if !$ok { return Err(format!($($why)+)); } };
}

/// A folder's files as they are, without the ones that are only for a moment.
type Files = BTreeMap<String, Vec<u8>>;

fn files(dir: &Path, name: &str, out: &mut Files) {
    for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let n = format!("{name}/{}", e.file_name().to_string_lossy());
        if e.path().is_dir() {
            files(&e.path(), &n, out);
        } else if !n.ends_with(".tmp") && !n.ends_with(".lock") {
            out.insert(n, std::fs::read(e.path()).unwrap_or_default());
        }
    }
}

/// The folders of a record in here, as `Files` names them.
fn records(all: &Files) -> BTreeSet<String> {
    let of = |n: &str| UIDS.iter().find_map(|u| n.strip_suffix(&format!("/{u}.jsonl")).or_else(|| n.split_once(&format!("/pictures/{u}/")).map(|x| x.0)).map(str::to_string));
    all.keys().filter_map(|n| of(n)).collect()
}

fn picture_name(uid: usize, id: &str, page: usize) -> String {
    format!("pictures/{}/{id}{}.jpg", UIDS[uid], ["", ".battle"][page])
}

const PAGES: [Page; 2] = [Page::Result, Page::Battle];

/// A folder of this test process and a second name for it, a junction, made once.
fn base() -> &'static (PathBuf, PathBuf) {
    static BASE: OnceLock<(PathBuf, PathBuf)> = OnceLock::new();
    BASE.get_or_init(|| {
        let d = std::env::temp_dir().join(format!("alogs-history-model-{}", std::process::id()));
        let link = d.with_extension("link");
        let _ = std::fs::remove_dir(&link);
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let slashes = |p: &Path| p.to_string_lossy().replace('/', "\\");
        let made = std::process::Command::new("cmd").args(["/c", "mklink", "/J"]).arg(slashes(&link)).arg(slashes(&d)).output().unwrap();
        assert!(made.status.success(), "{made:?}");
        (d, link)
    })
}

/// Like `std::fs::rename`. Something else on the PC (a virus scanner) can have a file open in there for a moment.
fn rename(from: PathBuf, to: PathBuf) -> io::Result<()> {
    let t0 = Instant::now();
    loop {
        match std::fs::rename(&from, &to) {
            Err(e) if e.kind() == io::ErrorKind::PermissionDenied && t0.elapsed() < Duration::from_secs(5) => std::thread::sleep(Duration::from_millis(20)),
            done => return done,
        }
    }
}

impl World {
    fn new(seed: u64) -> Arc<World> {
        static N: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let (real, link) = base();
        let name = format!("w{}", N.fetch_add(1, Ordering::Relaxed));
        let (d, link) = (real.join(&name), link.join(&name));
        std::fs::create_dir_all(d.join("data")).unwrap();
        std::fs::create_dir_all(d.join("away")).unwrap();
        let state = State {
            settings: json!({ "history": { "enabled": true } }),
            meter: Place::new(&d.join("data"), None),
            meter_on: true,
            runs: BTreeMap::new(),
            last: None,
            count: 0,
            other: [false; STICKS],
            taken: [false; STICKS],
            gone: [false; STICKS],
            away: [false; STICKS],
            full: [false; STICKS],
            locked: [false; STICKS],
            home_full: false,
            unread: false,
            home_followed: true,
            during: None,
            stop: false,
            blink: None,
            armed: false,
            tick: 0,
            faults: vec![],
            held: 0,
            inside: false,
            target: None,
            risky: vec![],
            seen: Seen::new(),
        };
        let w = Arc::new(World { d, link, thread: std::thread::current().id(), s: Mutex::new(state) });
        w.fill(&mut Rng::new(seed ^ 0xf111));
        let hook: disk::Hook = {
            let w = Arc::downgrade(&w);
            Arc::new(move |what, path| w.upgrade().map_or(Ok(()), |w| w.asked(what, path)))
        };
        disk::watch(&w.d, hook.clone());
        disk::watch(&w.link, hook);
        w
    }

    /// What is on the drives before anything happens.
    fn fill(&self, r: &mut Rng) {
        for i in 0..STICKS {
            std::fs::create_dir_all(self.stick(i)).unwrap();
        }
        let older = Store::at(self.stick(OLDER));
        for n in 0..3 {
            let uid = usize::from(n == 2);
            let (id, run) = self.new_run("o", false);
            older.put(UIDS[uid], &run).unwrap();
            let mut pictures = [vec![], vec![]];
            for (p, page) in PAGES.into_iter().enumerate().filter(|(p, _)| *p == 0 || n == 0) {
                let jpeg = format!("{id}|{p}|0").into_bytes();
                older.write_picture(UIDS[uid], &id, page, &jpeg).unwrap();
                pictures[p].push(jpeg);
            }
            self.s().runs.insert(id, Known { uid, states: vec![run], grows: true, pictures, sure: [true; 2], behind: [false; 2], old_look: [false; 2], older: false, deleted: false, stays_deleted: false, expected: false, theirs: None, unseen: false });
        }
        if r.one_in(2) {
            // (used by this aLogs before, or copied from a PC of before)
            place::prepare(older.dir(), "x").and_then(|_| place::leave(older.dir(), "x")).unwrap();
        }
        let f = self.stick(FOREIGN);
        std::fs::create_dir_all(f.join("pictures").join(UIDS[0])).unwrap();
        std::fs::write(f.join("20261229.jsonl"), "an event\n".repeat(20)).unwrap();
        std::fs::write(f.join("events.jsonl"), "{\"v\": 2, \"kind\": \"x\"}\n").unwrap();
        std::fs::write(f.join("pictures").join(UIDS[0]).join("my photo.jpg"), "a holiday").unwrap();
        self.another(OTHERS);
    }

    fn s(&self) -> MutexGuard<'_, State> {
        self.s.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn data(&self) -> PathBuf {
        self.d.join("data")
    }

    /// The records' folder on this drive.
    fn stick(&self, i: usize) -> PathBuf {
        self.d.join(format!("stick{i}")).join("runs")
    }

    /// The drive a path is on. None: aLogs' own disk.
    fn drive(&self, path: &Path) -> Option<usize> {
        let l = path.to_string_lossy().to_lowercase().replace('/', "\\");
        l.split('\\').find_map(|c| c.strip_prefix("stick").and_then(|n| n.parse().ok()))
    }

    /// The name `all_files` has for a folder: by the drive that is under the letter now, however the path is written.
    fn key(&self, dir: &Path) -> String {
        let parts: Vec<String> = dir.components().map(|c| c.as_os_str().to_string_lossy().to_lowercase()).collect();
        let from = parts.iter().position(|p| p == "data" || p.strip_prefix("stick").is_some_and(|n| n.len() == 1)).expect("one of the test's folders");
        let first = self.drive(dir).map_or("data".to_string(), |i| self.named(i));
        std::iter::once(first.as_str()).chain(parts[from + 1..].iter().map(String::as_str)).collect::<Vec<_>>().join("/")
    }

    fn named(&self, i: usize) -> String {
        format!("{}{i}", if self.s().other[i] { "other" } else { "stick" })
    }

    /// Everything there is, also on drives that are away. In small letters, as Windows sees them.
    fn all_files(&self) -> Files {
        let mut out = Files::new();
        files(&self.data(), "data", &mut out);
        for i in 0..STICKS {
            files(&self.d.join(format!("stick{i}")), &self.named(i), &mut out);
        }
        for e in std::fs::read_dir(self.d.join("away")).into_iter().flatten().flatten() {
            files(&e.path(), &e.file_name().to_string_lossy(), &mut out);
        }
        out.into_iter().map(|(k, v)| (k.to_lowercase(), v)).collect()
    }

    /// Each file operation of the code under test, before it happens.
    fn asked(&self, what: &'static str, path: &Path) -> io::Result<()> {
        let mut s = self.s();
        if !s.armed {
            return Ok(());
        }
        match what {
            "locked" => s.held += 1,
            "unlock" => s.held -= 1,
            _ => {}
        }
        if what == "locked" || what == "unlock" {
            return Ok(());
        }
        // (only the move itself is counted: other threads just ask whether a folder answers)
        if std::thread::current().id() == self.thread && !s.inside {
            s.tick += 1;
            loop {
                let (tick, free) = (s.tick, s.held == 0);
                // (what others do needs the lock the move may hold: they come after it, as in life)
                let Some(n) = s.faults.iter().position(|f| f.at <= tick && (free || !matches!(f.what, What::Meanwhile(_)))) else { break };
                let what = s.faults.remove(n).what;
                s.saw(&format!("fault {}", format!("{what:?}").split(['(', ' ']).next().unwrap()));
                match what {
                    What::Closed => {
                        if !s.faults.is_empty() {
                            s.saw("a fault that came too late");
                        }
                        s.faults.clear();
                        drop(s);
                        resume_unwind(Box::new(Closed));
                    }
                    What::Full(Some(i)) => s.full[i] = true,
                    What::Full(None) => s.home_full = true,
                    What::Locked(i) => s.locked[i] = true,
                    What::NoSettings => s.unread = true,
                    What::Blink { gone, calls } => s.blink = Some((None, if gone { io::ErrorKind::NotFound } else { io::ErrorKind::PermissionDenied }, calls)),
                    What::Stop => s.stop = true,
                    What::Gone(i) => s.gone[i] = true,
                    What::Back(i) => {
                        drop(s);
                        self.back(i);
                        s = self.s();
                    }
                    What::Meanwhile(d) => {
                        s.inside = true;
                        drop(s);
                        self.act(&d);
                        s = self.s();
                        s.inside = false;
                    }
                }
            }
            drop(s);
            self.take_away();
            s = self.s();
        }
        // (also for the threads that only ask whether a folder answers: the move waits for them)
        if let Some((drive, kind, calls)) = s.blink.filter(|b| !s.inside && self.drive(path).is_some_and(|i| b.0.is_none_or(|d| d == i))) {
            s.blink = (calls > 1).then_some((drive.or(self.drive(path)), kind, calls - 1));
            return Err(io::Error::new(kind, "the test's drive blinks"));
        }
        let changes = !matches!(what, "read" | "look" | "list");
        let grows = matches!(what, "create" | "write" | "make folder");
        let refuse = |kind: io::ErrorKind| Err(io::Error::new(kind, "the test's drive says no"));
        match self.drive(path) {
            Some(i) if s.gone[i] => refuse(io::ErrorKind::NotFound),
            Some(i) if s.locked[i] && changes => refuse(io::ErrorKind::PermissionDenied),
            Some(i) if s.full[i] && grows => refuse(io::ErrorKind::StorageFull),
            None if s.home_full && grows => refuse(io::ErrorKind::StorageFull),
            _ => Ok(()),
        }
    }

    /// Drives that are gone leave the disk, once no file of theirs is open.
    fn take_away(&self) {
        for i in 0..STICKS {
            let s = self.s();
            if !s.gone[i] || s.away[i] {
                continue;
            }
            drop(s);
            let to = self.d.join("away").join(self.named(i));
            if std::fs::rename(self.d.join(format!("stick{i}")), to).is_ok() {
                self.s().away[i] = true;
            }
        }
    }

    fn back(&self, i: usize) {
        let away = self.s().away[i];
        if away {
            // (`change_folder` makes the folder that was picked: under a letter that is gone it couldn't)
            let at = self.d.join(format!("stick{i}"));
            let mut made = Files::new();
            files(&at, "", &mut made);
            assert!(made.is_empty(), "something was written to a drive that is gone: {:?}", made.keys());
            let _ = std::fs::remove_dir_all(at);
            rename(self.d.join("away").join(self.named(i)), self.d.join(format!("stick{i}"))).expect("the drive comes back");
        }
        let mut s = self.s();
        (s.gone[i], s.away[i]) = (false, false);
    }

    /// The first drive is under its letter again.
    fn first_back(&self, i: usize) {
        let (other, taken) = { let s = self.s(); (s.other[i], s.taken[i]) };
        self.back(i);
        if other && !taken {
            let at = self.d.join(format!("stick{i}"));
            rename(at.clone(), self.d.join("away").join(self.named(i))).unwrap();
            self.s().other[i] = false;
            rename(self.d.join("away").join(self.named(i)), at).unwrap();
        }
    }

    /// An id and a first state.
    fn new_run(&self, letter: &str, open: bool) -> (String, Run) {
        let mut s = self.s();
        s.count += 1;
        let (id, at) = (format!("{letter}{}", s.count), T0 + s.count as f64 * 1000.0);
        let mut r = Run::new(id.clone(), INTERLINK, at);
        r.score = Some(s.count as i64);
        r.boss.name = Some("A Boss".into());
        if !open {
            r.end(at + 60.0, Outcome::Cleared, None);
        }
        (id, r)
    }

    fn act(&self, what: &Do) {
        match what {
            Do::Record { uid, pictures, open } => {
                let (place, on) = { let s = self.s(); (s.meter.clone(), s.meter_on) };
                if !on {
                    return;
                }
                let (id, run) = self.new_run("i", *open);
                if place.first().put(UIDS[*uid], &run).is_err() {
                    return; // (the meter tries again later; here it is as if it hadn't happened)
                }
                {
                    let mut s = self.s();
                    let home = s.settings["history"]["dir"].as_str().unwrap_or("").is_empty();
                    let expected = place.is_chosen() || home || s.home_followed;
                    let late = place != place_in(&self.data(), &s.settings);
                    s.runs.insert(id.clone(), Known { uid: *uid, states: vec![run], grows: true, pictures: [vec![], vec![]], sure: [true; 2], behind: [false; 2], old_look: [false; 2], older: false, deleted: false, stays_deleted: false, expected, theirs: None, unseen: late });
                    s.last = Some(id.clone());
                }
                self.picture(&place, *uid, &id, *pictures);
            }
            Do::Correct { how, pictures } => {
                let (place, last) = { let s = self.s(); (s.meter.clone(), s.last.clone().filter(|_| s.meter_on)) };
                let Some(id) = last else { return };
                let (uid, mut run) = {
                    let mut s = self.s();
                    s.count += 1;
                    let n = s.count as i64;
                    let k = s.runs.get(&id).unwrap();
                    let mut run = k.states.last().unwrap().clone();
                    run.score = Some(n);
                    if run.ended.is_none() {
                        run.end(run.at + 60.0, Outcome::Cleared, None);
                    }
                    (k.uid, run)
                };
                let grows = match how {
                    4 => false,
                    5 => {
                        (run.stars, run.time_s, run.damage) = (None, None, None);
                        false
                    }
                    _ => {
                        let next = [run.stars.is_none(), run.time_s.is_none(), run.damage.is_none(), run.team_dps.is_none()].iter().position(|n| *n);
                        match next {
                            Some(0) => run.stars = Some(20),
                            Some(1) => run.time_s = Some(59.0),
                            Some(2) => run.damage = Some(5),
                            Some(_) => run.team_dps = Some(6),
                            None => {}
                        }
                        next.is_some()
                    }
                };
                let done = place.first().put(UIDS[uid], &run).is_ok();
                let sure = self.only_here(&place, &id, uid, None);
                {
                    let mut s = self.s();
                    let late = place != place_in(&self.data(), &s.settings);
                    let k = s.runs.get_mut(&id).unwrap();
                    k.unseen |= late;
                    k.states.push(run);
                    k.older = false;
                    // (a failed write tells nothing of what is in the file)
                    k.grows = done && k.grows && (grows || sure);
                }
                self.picture(&place, uid, &id, *pictures);
            }
            Do::Carry => {
                let place = self.s().meter.clone();
                let _ = place.carry();
            }
            Do::Delete(back) => {
                let place = self.s().meter.clone();
                let (id, uid) = {
                    let s = self.s();
                    let all: Vec<&String> = s.runs.iter().filter(|(_, k)| k.expected && !k.deleted && k.theirs.is_none()).map(|(id, _)| id).collect();
                    let Some(id) = all.iter().rev().nth(*back) else { return };
                    (id.to_string(), s.runs[*id].uid)
                };
                // (as the page does it with the folder there or away, and the meter with a fight that never began)
                let done = place.delete(UIDS[uid], &[id.clone()], place.there());
                let mut s = self.s();
                let here = place.main().dir() == place_in(&self.data(), &s.settings).main().dir();
                let k = s.runs.get_mut(&id).unwrap();
                (k.deleted, k.expected, k.stays_deleted) = (true, false, here && done.is_ok());
            }
            Do::Another(i) => {
                let there = { let s = self.s(); !s.gone[*i] && !s.other[*i] };
                if there {
                    self.another(*i);
                }
            }
        }
    }

    /// Is this run, or one of its pictures, in no other folder than the meter's? During a move it may be in the new one too,
    /// if it came there with this move: then the move's end decides.
    fn only_here(&self, place: &Place, id: &str, uid: usize, page: Option<usize>) -> bool {
        let here = [self.key(place.main().dir()), "data/history-waiting".to_string()];
        let name = page.map_or_else(|| format!("{}.jsonl", UIDS[uid]), |p| picture_name(uid, id, p));
        let all = self.all_files();
        let there: Vec<&str> = all.iter().filter_map(|(n, b)| n.strip_suffix(&name).map(|n| (n.trim_end_matches('/'), b))).filter(|(n, b)| !here.iter().any(|h| h == n) && (page.is_some() || has_run(b, id))).map(|x| x.0).collect();
        let mut s = self.s();
        let moves = s.target.as_ref().is_some_and(|(key, had)| !had.contains(id) && there.iter().all(|n| n == key));
        if moves {
            s.risky.push((id.to_string(), page));
            drop(s);
            // (the disk's clock is coarse, and nobody reads a page twice in one moment)
            std::thread::sleep(Duration::from_millis(20));
        }
        moves || there.is_empty()
    }

    /// A run's pictures come a moment after it.
    fn picture(&self, place: &Place, uid: usize, id: &str, which: u64) {
        for (p, page) in PAGES.into_iter().enumerate().filter(|(p, _)| which >> p & 1 == 1) {
            let n = { let mut s = self.s(); s.count += 1; s.count };
            let jpeg = format!("{id}|{p}|{n}").into_bytes();
            let store = place.first();
            let sure = self.only_here(place, id, uid, Some(p));
            let done = if store == place.waiting() { store.write_picture(UIDS[uid], id, page, &jpeg) } else { store.put_picture(UIDS[uid], id, page, &jpeg).map(drop) };
            // (aLogs' own folder may have been moved away under a meter that hasn't heard of it: no picture is kept then)
            let kept = store.picture(UIDS[uid], id, page).is_some_and(|f| std::fs::read(f).is_ok_and(|b| b == jpeg));
            if done.is_ok() && kept {
                let mut s = self.s();
                let k = s.runs.get_mut(id).unwrap();
                k.pictures[p].push(jpeg);
                k.behind[p] = false;
                (k.sure[p], k.old_look[p]) = (sure, false);
            }
        }
    }

    /// Another aLogs uses the folder on this drive, and has a run of its own there.
    fn another(&self, i: usize) {
        let dir = self.stick(i);
        if i == FOREIGN || !dir.is_dir() {
            return;
        }
        let (id, run) = self.new_run("x", false);
        if place::prepare(&dir, "another").is_err() || Store::at(dir).put(UIDS[0], &run).is_err() {
            return;
        }
        let mut s = self.s();
        // (beginning in the middle of a move is a race that nobody can win: then it only has to be somewhere)
        let theirs = if s.during.is_none() { Some(i) } else { None };
        s.runs.insert(id, Known { uid: 0, states: vec![run], grows: true, pictures: [vec![], vec![]], sure: [true; 2], behind: [false; 2], old_look: [false; 2], older: false, deleted: false, stays_deleted: false, expected: false, theirs, unseen: true });
    }

    fn settings(&self) -> Result<Value, String> {
        let s = self.s();
        if s.unread {
            let file = self.d.join("settings.json");
            std::fs::write(&file, ["", "{\"history\": {\"di", "\0\0\0\0", "[]"][s.count as usize % 4]).unwrap();
            return read_now(&file);
        }
        Ok(s.settings.clone())
    }

    /// `late`: the meter hears of another folder only after the move; else at once, after what it does `first`.
    fn save(&self, own: Value, late: bool, first: &Option<Do>) -> Result<(), String> {
        self.settings()?;
        let (before, after) = {
            let mut s = self.s();
            let before = s.settings["history"]["dir"].clone();
            for (k, v) in own.as_object().unwrap() {
                s.settings["history"][k] = v.clone();
            }
            (before, s.settings["history"]["dir"].clone())
        };
        if own.get("dir").is_some() && before != after {
            let mut s = self.s();
            if before.as_str().unwrap_or("").is_empty() {
                s.home_followed = s.during == Some(true);
            }
            drop(s);
            if let Some(d) = first {
                let was = std::mem::replace(&mut self.s().inside, true); // (one meter does one thing at a time)
                self.act(d);
                self.s().inside = was;
            }
            if !late {
                self.hears();
            }
        }
        Ok(())
    }

    /// The meter looks at the settings.
    fn hears(&self) {
        let new = place_in(&self.data(), &self.s().settings);
        self.s().meter = new;
    }

    /// `history::start`.
    fn start(&self) {
        let Ok(settings) = self.settings() else { return };
        let place = place_in(&self.data(), &settings);
        if !reach(&place) {
            return;
        }
        let _ = place.carry();
        let Ok(settings) = self.settings() else { return };
        let place = place_in(&self.data(), &settings);
        if reach(&place) {
            after_a_move(&settings, &place, &|own| self.save(own, false, &None));
        }
    }

    /// Runs `what` with these faults. None: aLogs was closed in the middle of it.
    fn with<T>(&self, faults: &[Fault], what: impl FnOnce() -> T) -> Option<T> {
        {
            let mut s = self.s();
            (s.armed, s.tick, s.held, s.inside) = (true, 0, 0, false);
            s.faults = faults.to_vec();
            (s.stop, s.blink) = (false, None);
        }
        let done = catch_unwind(AssertUnwindSafe(what));
        {
            let mut s = self.s();
            if !s.faults.is_empty() {
                s.saw("a fault that came too late");
            }
            if s.tick > TICKS {
                s.saw("more file operations than a fault comes at");
            }
            s.faults.clear();
            s.blink = None;
            (s.armed, s.inside, s.unread, s.home_full) = (false, false, false, false);
            (s.full, s.locked) = ([false; STICKS], [false; STICKS]);
        }
        self.take_away();
        match done {
            Ok(t) => Some(t),
            Err(e) if e.is::<Closed>() => None,
            Err(e) => resume_unwind(e),
        }
    }

    fn event(&self, e: &Event) -> Found {
        match e {
            Event::Now(d) => {
                self.with(&[], || self.act(d));
            }
            Event::Move { to, name, take, late, first, faults } => return self.moved(*to, *name, *take, *late, first, faults),
            Event::Unread(to) => {
                let before = (self.all_files(), self.s().settings.clone());
                self.s().unread = true;
                let dir = self.picked(*to, Name::Plain);
                for take in [true, false] {
                    let how = change_folder(&self.data(), &dir, take, &|| self.settings(), &|own| self.save(own, false, &None), Duration::ZERO);
                    must!(how.is_err(), "settings that can't be read let a move begin: {how:?}");
                }
                self.start();
                self.s().unread = false;
                must!(before == (self.all_files(), self.s().settings.clone()), "settings that can't be read changed something");
            }
            Event::Gone(i) => {
                self.s().gone[*i] = true;
                self.take_away();
            }
            Event::Swapped => {
                let dir = place_in(&self.data(), &self.s().settings).main().dir().to_path_buf();
                let Some(i) = self.drive(&dir) else { return Ok(()) };
                if self.s().other[i] {
                    return Ok(());
                }
                self.s().gone[i] = true;
                (0..250).for_each(|_| if !self.s().away[i] {
                    self.take_away();
                    std::thread::sleep(Duration::from_millis(if self.s().away[i] { 0 } else { 20 }));
                });
                must!(self.s().away[i], "the test's drive didn't go");
                let mut s = self.s();
                (s.gone[i], s.away[i], s.other[i]) = (false, false, true);
                drop(s);
                if self.d.join("away").join(self.named(i)).exists() {
                    rename(self.d.join("away").join(self.named(i)), self.d.join(format!("stick{i}"))).unwrap(); // (the same one again)
                    return Ok(());
                }
                // (it has a record too, and a mark of its own)
                let (id, run) = self.new_run("z", false);
                std::fs::create_dir_all(&dir).unwrap();
                place::prepare(&dir, "x").and_then(|_| place::leave(&dir, "x")).unwrap();
                Store::at(dir).put(UIDS[0], &run).unwrap();
                self.s().runs.insert(id, Known { uid: 0, states: vec![run], grows: true, pictures: [vec![], vec![]], sure: [true; 2], behind: [false; 2], old_look: [false; 2], older: false, deleted: false, stays_deleted: false, expected: false, theirs: None, unseen: false });
            }
            Event::Back(i) => self.first_back(*i),
            Event::Start(faults) => {
                self.hears();
                self.with(faults, || self.start());
                self.hears();
            }
            Event::Switch(on) => {
                if !on {
                    // (what goes on is written down as over)
                    let open = { let s = self.s(); s.last.as_ref().is_some_and(|l| s.runs[l].states.last().unwrap().ended.is_none()) };
                    if open {
                        self.act(&Do::Correct { how: 0, pictures: 0 });
                    }
                }
                let mut s = self.s();
                s.meter_on = *on;
                s.settings["history"]["enabled"] = json!(on);
                s.last = None;
            }
            Event::Tidy => {
                let place = self.s().meter.clone();
                if place.there() {
                    let store = place.main();
                    for uid in UIDS {
                        if let Some(r) = store.load(uid).unwrap().runs.last() {
                            store.put_all(uid, &vec![r.clone(); 301]).unwrap();
                            store.tidy(uid).unwrap();
                        }
                    }
                }
            }
            Event::DropCopy => {
                // (the page looks again while it is open, and before it opens the folder)
                let settings = self.s().settings.clone();
                let _ = still_copies(&settings, &|own| self.save(own, false, &None));
                let settings = self.s().settings.clone();
                let now = place_in(&self.data(), &settings);
                for c in copies(&settings, now.main().dir()).as_array().unwrap().iter().filter(|c| c["missing"] == false) {
                    let dir = PathBuf::from(c["folder"].as_str().unwrap());
                    let there = self.drive(&dir).is_none_or(|i| { let s = self.s(); !s.gone[i] && !s.other[i] });
                    if there {
                        let _ = std::fs::remove_dir_all(dir);
                    }
                }
            }
            Event::Quiet => return self.quiet(),
        }
        Ok(())
    }

    fn picked(&self, to: Pick, name: Name) -> PathBuf {
        let dir = match to {
            Pick::Own => return Store::new(&self.data()).dir().to_path_buf(),
            Pick::Data => self.data(),
            Pick::Stick(i) => self.stick(i),
            Pick::Inside(i) => self.stick(i).join("inside"),
            Pick::Around(i) => self.d.join(format!("stick{i}")),
        };
        let rest = dir.strip_prefix(&self.d).unwrap().to_path_buf();
        match name {
            Name::Plain => dir,
            Name::Upper => PathBuf::from(dir.to_string_lossy().to_uppercase()),
            Name::Dots => self.d.join(".").join(rest),
            Name::Link => self.link.join(rest),
        }
    }

    fn moved(&self, to: Pick, name: Name, take: bool, late: bool, first: &Option<Do>, faults: &[Fault]) -> Found {
        let picked = self.picked(to, name);
        let drive = self.drive(&picked);
        if drive.is_some_and(|i| self.s().gone[i]) {
            return Ok(()); // (Windows' window doesn't show it)
        }
        let before = self.s().settings.clone();
        let old = place_in(&self.data(), &before);
        if drive.is_some_and(|i| self.s().other[i]) && picked != old.main().dir() {
            return Ok(()); // (another drive under a letter: only as the one in use)
        }
        if matches!(to, Pick::Inside(_)) {
            std::fs::create_dir_all(&picked).unwrap(); // (made in that window)
        }
        // as the page does it: what the folder would mean, then the question
        let there = reach(&old);
        let Ok(means) = what_of(&old, there, &picked, &self.data(), here(&before)) else { return Ok(()) };
        if means["same"] == true || means["inside"] == true {
            return Ok(());
        }
        let dir = PathBuf::from(means["dir"].as_str().unwrap());
        let take = there && (take || means["runs"] == 0);
        let key = self.key(&dir);
        let runs_in = |key: &str| -> BTreeSet<String> {
            let all = self.all_files();
            self.s().runs.keys().filter(|id| UIDS.iter().any(|u| all.get(&format!("{key}/{u}.jsonl")).is_some_and(|b| has_run(b, id)))).cloned().collect()
        };
        let there_before = runs_in(&key);
        {
            let mut s = self.s();
            s.during = Some(take);
            s.target = take.then(|| (key.clone(), there_before.clone()));
        }
        let how = self.with(faults, || move_while(&self.data(), &dir, take, &|| self.settings(), &|own| self.save(own, late, first), Duration::ZERO, &|_, _| !self.s().stop));
        {
            let mut s = self.s();
            (s.during, s.target) = (None, None);
            let well = matches!(how, Some(Ok("moved" | "left" | "shared"))) && !late && faults.iter().all(|f| matches!(f.what, What::Meanwhile(_)));
            for (id, page) in std::mem::take(&mut s.risky).into_iter().filter(|_| !well) {
                let k = s.runs.get_mut(&id).unwrap();
                match page {
                    Some(p) => k.sure[p] = false,
                    None => k.grows = false,
                }
            }
        }
        let after = self.s().settings.clone();
        let at = |v: &Value| (v["history"]["dir"].as_str().unwrap_or("").to_string(), v["history"]["dir_id"].as_str().unwrap_or("").to_string());
        let changed = at(&before) != at(&after);
        self.s().saw(&match &how {
            None => format!("move closed, {}", if changed { "after the switch" } else { "before it" }),
            Some(Err(_)) => "move refused".into(),
            Some(Ok(o)) => format!("move {o}{}", if take { "" } else { " without the runs" }),
        });
        if let Some(how) = &how {
            must!(changed == matches!(how, Ok("moved" | "left" | "shared")), "the answer {how:?} doesn't fit the folder in use");
        }
        if changed {
            if let Some(i) = drive {
                let mut s = self.s();
                s.taken[i] = s.other[i];
            }
            if take {
                for id in &there_before {
                    let mut s = self.s();
                    let k = s.runs.get_mut(id).unwrap();
                    k.expected |= !k.deleted;
                }
            } else {
                // the runs of before are left behind: only what is in the new one counts from now on, and what waits
                let mut now = runs_in(&key);
                now.extend(runs_in("data/history-waiting"));
                must!(now.is_superset(&there_before), "a folder lost runs as it was chosen");
                let all = self.all_files();
                let mut s = self.s();
                for (id, k) in s.runs.iter_mut() {
                    k.expected = now.contains(id) && !k.deleted;
                    k.stays_deleted = false;
                    let has_last = |n: &str| all.get(&format!("{n}/{}.jsonl", UIDS[k.uid])).is_some_and(|b| runs_of(b).contains(k.states.last().unwrap()));
                    k.older = !has_last(&key) && !has_last("data/history-waiting");
                    for p in 0..2 {
                        let name = picture_name(k.uid, id, p);
                        let here: Vec<&Vec<u8>> = [format!("{key}/{name}"), format!("data/history-waiting/{name}")].iter().filter_map(|n| all.get(n)).collect();
                        k.behind[p] = here.is_empty();
                        // (it has an older look at that page: that one counts from now on, as with `older`)
                        k.old_look[p] = !here.iter().any(|b| Some(*b) == k.pictures[p].last());
                    }
                }
            }
        }
        if how.is_none() {
            // it was closed: the next start
            self.hears();
            self.with(&[], || self.start());
        }
        self.hears();
        Ok(())
    }

    /// Everything answers, aLogs starts: the folder in use has every run that belongs to it, with its pictures.
    fn quiet(&self) -> Found {
        for i in 0..STICKS {
            self.first_back(i);
        }
        self.hears();
        self.start();
        let place = self.s().meter.clone();
        let _ = place.carry();
        self.start();
        self.s().runs.values_mut().for_each(|k| k.unseen = false);
        must!(place.there(), "every drive is back, and the folder in use isn't found");
        let runs = self.s().runs.clone();
        let loaded: Vec<Loaded> = UIDS.iter().map(|u| place.load(u, true).unwrap()).collect();
        for (id, k) in &runs {
            let got = loaded[k.uid].runs.iter().find(|r| r.id == *id);
            if k.deleted {
                must!(!k.stays_deleted || got.is_none(), "{id} was deleted and is back");
                continue;
            }
            if !k.expected {
                continue;
            }
            let Some(got) = got else { return Err(format!("{id} isn't in the folder in use, though everything answers")) };
            must!(if k.grows && !k.older { got == k.states.last().unwrap() } else { k.states.contains(got) }, "{id} has an outdated state in the folder in use: score {:?}, not {:?}", got.score, k.states.last().unwrap().score);
            for (p, page) in PAGES.into_iter().enumerate().filter(|(p, _)| !k.pictures[*p].is_empty() && !k.behind[*p]) {
                let got = [place.waiting(), place.main()].iter().find_map(|s| s.picture(UIDS[k.uid], id, page)).and_then(|f| std::fs::read(f).ok());
                must!(got.is_some(), "the picture {p} of {id} isn't in the folder in use, though everything answers");
                must!(!k.sure[p] || k.old_look[p] || got.as_ref() == k.pictures[p].last(), "the picture {p} of {id} in the folder in use is an older one");
            }
        }
        must!(!place.waits(), "runs still wait, though everything answers");
        Ok(())
    }

    /// What holds after every step, wherever everything is.
    fn check(&self, before: &Files, after: &Files, touched: &BTreeSet<String>, strict: bool) -> Found {
        // (the settings' own paths, under the drive that is there now)
        let settings = self.s().settings.clone();
        let place = place_in(&self.data(), &settings);
        let there = place.there();
        for uid in UIDS {
            let l = place.load(uid, there).map_err(|e| format!("the page can't be read: {e}"))?;
            let ids: BTreeSet<&String> = l.runs.iter().map(|r| &r.id).collect();
            must!(ids.len() == l.runs.len(), "a run is there twice");
        }
        // what each folder has
        let folders: Vec<(String, [Vec<Run>; 2])> = records(after)
            .into_iter()
            .map(|n| {
                let of = |u: &str| after.get(&format!("{n}/{u}.jsonl")).map(|b| runs_of(b)).unwrap_or_default();
                (n.clone(), UIDS.map(of))
            })
            .collect();
        // (the copies the tab says can be deleted, with everything in them)
        let offered: Vec<String> = copies(&settings, place.main().dir())
            .as_array()
            .unwrap()
            .iter()
            .filter(|c| c["missing"] == false)
            .map(|c| PathBuf::from(c["folder"].as_str().unwrap()))
            .filter(|c| self.drive(c).is_none_or(|i| !self.s().other[i]))
            .map(|c| self.key(&c) + "/")
            .collect();
        let s = self.s();
        for (id, k) in s.runs.iter().filter(|(_, k)| !k.deleted) {
            let last = k.states.last().unwrap();
            let right = |r: &Run| r.id == *id && if k.grows { r == last } else { k.states.contains(r) };
            let has = |without: &[String]| folders.iter().any(|(n, f)| !without.iter().any(|w| format!("{n}/").starts_with(w)) && f[k.uid].iter().any(right));
            must!(has(&[]), "{id} is lost: its last state is in no folder at all");
            must!((k.unseen && !strict) || has(&offered), "{id} is only in a folder that the tab calls a copy: {offered:?}");
            if let Some(i) = k.theirs {
                must!(folders.iter().any(|(n, f)| n.starts_with(&format!("stick{i}/")) && f[k.uid].iter().any(right)), "{id} of another aLogs was taken out of its folder");
            }
            for p in (0..2).filter(|p| !k.pictures[*p].is_empty()) {
                let name = format!("/{}", picture_name(k.uid, id, p));
                let kept = |without: &[String]| after.iter().any(|(n, b)| n.ends_with(&name) && !without.iter().any(|w| n.starts_with(w)) && if k.sure[p] { k.pictures[p].last() == Some(b) } else { k.pictures[p].contains(b) });
                must!(kept(&[]), "the picture {p} of {id} is lost");
                must!((k.unseen && !strict) || kept(&offered), "the picture {p} of {id} is only in a folder that the tab calls a copy: {offered:?}");
            }
        }
        // a picture is its own run's
        for (n, b) in after.iter().filter(|(n, _)| n.contains("/pictures/") && n.ends_with(".jpg") && !n.ends_with("my photo.jpg")) {
            let b = String::from_utf8_lossy(b);
            let of = b.split_once('|').map(|(id, rest)| format!("/{id}{}.jpg", if rest.starts_with('1') { ".battle" } else { "" })).unwrap_or_default();
            must!(!of.is_empty() && n.ends_with(&of), "{n} holds {b:?}");
        }
        for (n, b) in before.iter().filter(|(n, _)| !n.starts_with("data/")) {
            // somebody else's files, always; and every folder that this step had nothing to do with
            let foreign = n.ends_with("my photo.jpg") || n.ends_with("events.jsonl") || n.ends_with("20261229.jsonl");
            let free = touched.iter().any(|t| n.rsplit_once('/').is_some_and(|(dir, _)| dir == t || dir.starts_with(&format!("{t}/pictures"))));
            must!((free && !foreign) || after.get(n) == Some(b), "{n} was changed, though it was none of this step's business");
        }
        Ok(())
    }

    /// The folders a step may write to: the one in use, and the one it goes to.
    fn touched(&self, e: &Event) -> BTreeSet<String> {
        let mut out = BTreeSet::new();
        let dir = place_in(&self.data(), &self.s().settings).main().dir().to_path_buf();
        let meter = self.s().meter.main().dir().to_path_buf();
        for d in [dir, meter] {
            let fine = self.drive(&d).is_none_or(|i| { let s = self.s(); !s.other[i] || s.taken[i] });
            if !fine && *e == Event::Quiet {
                let first = self.key(&d).replacen("other", "stick", 1); // (that one is back then)
                out.insert(first);
            }
            if fine {
                out.insert(self.key(&d));
            }
        }
        if let Event::Move { to: Pick::Stick(i) | Pick::Inside(i) | Pick::Around(i), .. } = e {
            for sub in ["runs", "runs/inside", "runs/alogs run history", "alogs run history", "runs/inside/alogs run history"] {
                out.insert(format!("{}/{sub}", self.named(*i)));
            }
        }
        if let Event::Move { to: Pick::Around(i), .. } = e {
            if *i != 3 || self.s().other[*i] {
                out.insert(self.named(*i)); // (itself, when nothing else is in it)
            }
        }
        let mut another = |d: &Do| if let Do::Another(i) = d { out.insert(format!("stick{i}/runs")); };
        match e {
            Event::Now(d) => another(d),
            Event::Move { faults, first, .. } => {
                first.iter().for_each(&mut another);
                faults.iter().for_each(|f| if let What::Meanwhile(d) = &f.what { another(d) });
            }
            Event::Start(faults) => faults.iter().for_each(|f| if let What::Meanwhile(d) = &f.what { another(d) }),
            _ => {}
        }
        out
    }
}

impl Drop for World {
    fn drop(&mut self) {
        disk::unwatch(&self.d);
        disk::unwatch(&self.link);
        let _ = std::fs::remove_dir_all(&self.d);
    }
}

/// The runs a file has, read without the code under test: the last line of a run counts, unless it was deleted.
fn runs_of(bytes: &[u8]) -> Vec<Run> {
    let mut runs: BTreeMap<String, Run> = BTreeMap::new();
    let mut gone: BTreeSet<String> = BTreeSet::new();
    for l in bytes.split(|b| *b == b'\n') {
        let Ok(v) = serde_json::from_slice::<Value>(l) else { continue };
        if v["op"] == "gone" {
            gone.insert(v["id"].as_str().unwrap_or("").into());
        } else if let Ok(r) = serde_json::from_value::<Run>(v["run"].clone()) {
            runs.insert(r.id.clone(), r);
        }
    }
    runs.into_values().filter(|r| !gone.contains(&r.id)).collect()
}

fn has_run(bytes: &[u8], id: &str) -> bool {
    runs_of(bytes).iter().any(|r| r.id == id)
}

/// Plays one order. What broke, and after which event.
/// `strict`: also a run that came to the old folder during a move may not be only in what the tab calls a copy. (Not asked
/// of random orders: the very last moment can only be settled by the next start.)
fn play(seed: u64, order: &[Event], strict: bool) -> Result<Seen, (usize, String)> {
    let w = World::new(seed);
    let mut before = w.all_files();
    for (n, e) in order.iter().chain([&Event::Quiet]).enumerate() {
        let touched = w.touched(e);
        let dropped = *e == Event::DropCopy;
        let step = || -> Result<Files, String> {
            w.event(e)?;
            let after = w.all_files();
            // (what the player deleted is the player's doing)
            w.check(if dropped { &after } else { &before }, &after, &touched, strict)?;
            Ok(after)
        };
        // (a panic of the code under test is a finding too)
        match catch_unwind(AssertUnwindSafe(step)) {
            Ok(done) => before = done.map_err(|why| (n, why))?,
            Err(e) => {
                let why = e.downcast_ref::<String>().cloned().or(e.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_default();
                return Err((n, format!("panicked: {why}")));
            }
        }
    }
    let seen = std::mem::take(&mut w.s().seen);
    Ok(seen)
}

/// The shortest order that still fails: without events, then without faults, then with plainer events.
fn shorten(seed: u64, mut order: Vec<Event>) -> (Vec<Event>, String) {
    // (what breaks off a move meets the same file every time, but folders' ids are new ones: so it is asked twice)
    let fails = |o: &[Event]| (0..2).find_map(|_| play(seed, o, false).err());
    let mut why = String::from("not again: it hangs on something the seed doesn't decide");
    if let Some((n, w)) = fails(&order) {
        order.truncate(n + 1);
        why = w;
    }
    loop {
        let mut tries: Vec<Vec<Event>> = vec![];
        for n in 0..order.len() {
            let mut o = order.clone();
            o.remove(n);
            tries.push(o);
        }
        for (n, e) in order.iter().enumerate() {
            let mut with = |e: Event| {
                let mut o = order.clone();
                o[n] = e;
                tries.push(o);
            };
            if let Event::Move { to, name, take, late, first, faults } = e {
                let of = |name: Name, take: bool, late: bool, first: &Option<Do>, faults: &[Fault]| Event::Move { to: *to, name, take, late, first: first.clone(), faults: faults.to_vec() };
                for i in 0..faults.len() {
                    let mut f = faults.clone();
                    f.remove(i);
                    with(of(*name, *take, *late, first, &f));
                }
                if *name != Name::Plain {
                    with(of(Name::Plain, *take, *late, first, faults));
                }
                if *late {
                    with(of(*name, *take, false, first, faults));
                }
                if first.is_some() {
                    with(of(*name, *take, *late, &None, faults));
                }
                if !take {
                    with(of(*name, true, *late, first, faults));
                }
            }
            if let Event::Start(faults) = e {
                for i in 0..faults.len() {
                    let mut f = faults.clone();
                    f.remove(i);
                    with(Event::Start(f));
                }
            }
        }
        let Some((o, w)) = tries.into_iter().find_map(|o| fails(&o).map(|(_, w)| (o, w))) else { return (order, why) };
        (order, why) = (o, w);
    }
}

#[test]
fn random_orders_of_events_never_lose_a_run() {
    let number = |name: &str| std::env::var(name).ok().and_then(|v| v.parse::<u64>().ok());
    let (first, orders) = (number("ALOGS_HISTORY_SEED").unwrap_or(1), number("ALOGS_HISTORY_ORDERS").unwrap_or(ORDERS));
    let most = number("ALOGS_HISTORY_FAILURES").unwrap_or(1);
    let t0 = Instant::now();
    let next = std::sync::atomic::AtomicU64::new(first);
    let found: Mutex<Vec<String>> = Mutex::new(vec![]);
    let seen: Mutex<Seen> = Mutex::default();
    let look = || loop {
        let seed = next.fetch_add(1, Ordering::Relaxed);
        if seed >= first + orders || found.lock().unwrap().len() as u64 >= most {
            return;
        }
        let order = an_order(seed);
        let played = play(seed, &order, false);
        if let Ok(s) = &played {
            let mut all = seen.lock().unwrap();
            s.iter().for_each(|(k, n)| *all.entry(k.clone()).or_default() += n);
        }
        if let Err((n, why)) = played {
            let (short, last) = shorten(seed, order[..=n.min(order.len() - 1)].to_vec());
            let events: Vec<String> = short.iter().map(|e| format!("    {e:?},")).collect();
            let told = format!("seed {seed}: {why}\n  the shortest order that fails ({last}):\n{}", events.join("\n"));
            println!("{told}");
            found.lock().unwrap().push(told);
        }
    };
    std::thread::scope(|s| (0..4).for_each(|_| { s.spawn(look); }));
    let found = found.into_inner().unwrap();
    println!("{orders} orders from seed {first}: {} failed, {:.1} s", found.len(), t0.elapsed().as_secs_f64());
    let seen = seen.into_inner().unwrap();
    println!("{seen:?}");
    assert!(found.is_empty(), "{}", found.join("\n\n"));
    if orders >= ORDERS {
        // (did it get anywhere?)
        for what in ["move moved", "move left", "move shared", "move stopped", "move refused", "move moved without the runs", "move closed, before it",
            "fault Closed", "fault Full", "fault Locked", "fault Gone", "fault Back", "fault Blink", "fault Stop", "fault NoSettings", "fault Meanwhile"] {
            assert!(seen.contains_key(what), "no order had: {what}");
        }
    }
}

/// Orders the search found, each the shortest one: what was wrong is said with it. Which file operation did harm shifts with
/// the code, so the fault is tried at some around it (`at`), and at every one in a longer search (`ALOGS_HISTORY_ORDERS`).
#[test]
fn orders_that_once_failed() {
    use Event::{Move, Now, Quiet};
    type At = fn(u64) -> Vec<Event>;
    fn to(to: Pick, take: bool, first: Option<Do>, faults: &[(u64, What)]) -> Event {
        Move { to, name: Name::Plain, take, late: false, first, faults: faults.iter().map(|(at, what)| Fault { at: *at, what: what.clone() }).collect() }
    }
    fn run(pictures: u64) -> Do {
        Do::Record { uid: 0, pictures, open: false }
    }
    // (with what has to happen at one of the places at least; `true`: strict)
    let all: Vec<(&str, &[u64], bool, &str, At)> = vec![
        ("back in aLogs' own folder an older state that still waited came after a later one, and won", &[27, 34, 42], false, "fault Full", |at| {
            vec![to(Pick::Stick(0), true, None, &[]), to(Pick::Own, true, Some(run(3)), &[(at, What::Full(None))]), Now(Do::Correct { how: 1, pictures: 1 })]
        }),
        ("a picture that came at the end of a move into a full folder, which had the run already, was never fetched", &[26, 34, 43], false, "fault Full", |at| {
            vec![to(Pick::Stick(0), true, None, &[]), Now(run(0)), Quiet, to(Pick::Own, false, None, &[]), to(Pick::Stick(0), true, Some(Do::Correct { how: 4, pictures: 3 }), &[(at, What::Full(Some(0)))])]
        }),
        ("a copy that another aLogs has begun to use was still called one that can be deleted", &[28, 34, 41], false, "move closed, after the switch", |at| {
            vec![to(Pick::Stick(1), true, None, &[]), to(Pick::Data, true, None, &[(at, What::Closed)]), to(Pick::Inside(0), true, Some(Do::Another(1)), &[])]
        }),
        ("what a meter wrote at the last moment kept the old folder from being emptied, which was then called a copy", &[84, 95, 106], true, "move left", |at| {
            let last = Do::Record { uid: 1, pictures: 3, open: false };
            vec![Now(Do::Record { uid: 1, pictures: 1, open: false }), Move { to: Pick::Around(3), name: Name::Plain, take: true, late: true, first: None, faults: vec![Fault { at, what: What::Meanwhile(last) }] }]
        }),
        ("a run deleted while a move copied it was back after aLogs was closed before the move's end", &[144, 146, 149], false, "move closed, after the switch", |at| {
            vec![to(Pick::Stick(2), true, None, &[]), to(Pick::Inside(1), true, None, &[(at.max(10) - 9, What::Meanwhile(Do::Delete(1))), (at, What::Closed)])]
        }),
        ("an old folder with another one in it, whose runs were left there, was called a copy that can be deleted", &[3, 12], false, "fault Full", |at| {
            vec![to(Pick::Stick(1), true, None, &[]), to(Pick::Inside(2), true, Some(run(1)), &[]), to(Pick::Stick(4), false, None, &[]), to(Pick::Stick(2), true, None, &[]), to(Pick::Own, true, None, &[(at, What::Full(Some(2)))])]
        }),
        ("a folder whose mark couldn't be found for a moment got a new one, and the runs of another aLogs there were taken out", &[9, 10, 11, 12, 13], false, "fault Blink", |at| {
            vec![to(Pick::Stick(OTHERS), false, None, &[(at, What::Blink { gone: true, calls: 1 })]), to(Pick::Stick(1), true, None, &[])]
        }),
        ("the same with its mark and the listing", &[9, 10, 11, 12, 13], false, "fault Blink", |at| {
            vec![to(Pick::Stick(OTHERS), false, None, &[(at, What::Blink { gone: true, calls: 2 })]), to(Pick::Stick(1), true, None, &[])]
        }),
        ("a folder with an older record didn't answer for a moment, was taken for an empty one, and Stop emptied it", &[15, 16, 17, 18, 19], false, "move stopped", |at| {
            vec![Now(run(3)), to(Pick::Stick(OLDER), true, None, &[(1, What::Stop), (at, What::Blink { gone: true, calls: 1 })])]
        }),
        // (found by reading)
        ("a page read again at the end of a move stayed behind, and the older look at it was kept", &[1], false, "move moved", |_| {
            vec![Now(run(1)), to(Pick::Stick(0), true, Some(Do::Correct { how: 1, pictures: 1 }), &[])]
        }),
        ("the last state of a run counts at a move's end, also when it says less", &[1], false, "move moved", |_| {
            vec![Now(run(0)), Now(Do::Correct { how: 1, pictures: 0 }), to(Pick::Stick(0), true, Some(Do::Correct { how: 5, pictures: 0 }), &[])]
        }),
    ];
    let every = std::env::var("ALOGS_HISTORY_ORDERS").is_ok();
    let jobs: Vec<(usize, u64)> = all.iter().enumerate().flat_map(|(n, x)| if every { (1..200).collect() } else { x.1.to_vec() }.into_iter().map(move |at| (n, at))).collect();
    let next = std::sync::atomic::AtomicUsize::new(0);
    let failed: Mutex<Vec<String>> = Mutex::new(vec![]);
    let reached: Mutex<BTreeSet<usize>> = Mutex::default();
    let look = || {
        while let Some((n, at)) = jobs.get(next.fetch_add(1, Ordering::Relaxed)) {
            let (what, _, strict, needs, order) = &all[*n];
            // (seed 1: the older record has no mark)
            match play(1, &order(*at), *strict) {
                Ok(seen) if seen.contains_key(*needs) => { reached.lock().unwrap().insert(*n); }
                Ok(_) => {}
                Err((event, why)) => failed.lock().unwrap().push(format!("{what} (at {at}): {why} (event {event})")),
            }
        }
    };
    std::thread::scope(|s| (0..4).for_each(|_| { s.spawn(look); }));
    let (failed, reached) = (failed.into_inner().unwrap(), reached.into_inner().unwrap());
    assert!(failed.is_empty(), "{}", failed.join("\n"));
    for (n, x) in all.iter().enumerate() {
        assert!(reached.contains(&n), "{}: \"{}\" never happened", x.0, x.3);
    }
}
