//! Run History's side in the meter (docs/run-history.md): what the meter sees anyway is told to `alogs_history`, which
//! decides what it means and keeps it in files of its own. Nothing is looked at for it, nothing that sends knows of
//! it, and nothing it holds goes into the meter's log. It works without a sign-in and with submissions off.

use crate::fights::Fight;
use crate::meter::Meter;
use crate::payloads::{cards_of, lineup_names}; // (which card is whose: only that)
use crate::results::local;
use crate::team::Teammates;
use alogs_history::from_site::{filled, the_win};
use alogs_history::import::{self, fight_id};
use alogs_history::place::within;
use alogs_history::run::{Boss, Level};
use alogs_history::track::{FightEnd, FightStart, Tracker};
use alogs_history::store::{Loaded, Page};
use alogs_history::{BATTLE_PICTURE, Choice, INTERLINK, KINDS, MATES, Place, RESULT_PICTURE, Run, SIM};
use alogs_pil::resample::Filter;
use alogs_pil::{Image, Mode};
use alogs_pyval::{Dict, Value};
use std::collections::{HashSet, VecDeque};
use std::io;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, TryRecvError, channel};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

/// The Training Details screen is the last one before a run: a read older than this isn't this run's.
const DETAILS_S: f64 = 600.0;
/// A run's small picture: this wide, and how strongly packed.
const PICTURE_WIDTH: usize = 960;
const PICTURE_QUALITY: u8 = 70;

/// How long a boss may take where nothing else says it (the meter's `--duration`).
pub const DURATION_S: f64 = 180.0;
/// A share of the boss's health: less than this off a full bar is the reading's own play, not a hit.
const A_HIT: f64 = 0.0012;
/// The meter closing waits this long for the last lines.
const CLOSING: Duration = Duration::from_secs(3);
/// A folder the player chose that doesn't answer in this time is taken for gone.
const FOLDER_ANSWERS: Duration = Duration::from_secs(5);
/// What waits for a folder that is gone is tried again this often.
const CARRY_AGAIN: Duration = Duration::from_secs(20);
/// And so often such a folder is asked for the run that was left open.
const ASK_AGAIN: Duration = Duration::from_secs(5);
/// A look at a screen is dropped when its summary didn't come in this time (at 4K it is some 30 MB).
const LOOK_S: f64 = 20.0;

enum Job {
    /// Settles what an earlier meter left open and gives back the Holo Battle Sim run that may go on.
    Open(String, Sender<Option<Run>>),
    Put(String, Vec<Run>),
    Delete(String, String),
    /// A look at one of a run's result pages, for its small picture.
    Picture(String, String, Page, Image),
    /// The player chose another folder.
    Place(Place),
    /// Runs of older files, once a character: only the kinds the player wants.
    TakeOver(String, f64, Choice),
    Tidy(String),
    /// Says when it is reached.
    Said(Sender<()>),
}

#[derive(Default)]
pub struct History {
    choice: Option<Choice>,
    checked: f64,
    /// Whose runs these are. None: nobody's yet, or nothing is recorded.
    uid: Option<String>,
    runs: Tracker,
    /// The folder the player chose and its id, as the settings have them.
    folder: Option<(PathBuf, String)>,
    /// The looks a fight's two result pages were read from, and when, until its summary names the run.
    look: Option<(Image, f64)>,
    battle_look: Option<(Image, f64)>,
    /// When the level counter last showed another level.
    sim_level_at: f64,
    /// The run left open in the file, on its way from the writer.
    opening: Option<Receiver<Option<Run>>>,
    /// Reads and writes off the meter's loop, in the order they were asked for: a look never waits for the disk.
    writer: Option<(Sender<Job>, JoinHandle<()>)>,
}

/// `history` in settings.json.
pub fn choice(cfg: &Value) -> Choice {
    let h = cfg.get("history");
    let list = |k: &str| h.get(k).as_list().into_iter().flatten().filter_map(|v| v.as_str().map(str::to_string)).collect();
    Choice {
        // (`paused`: the button over the game has aLogs off)
        on: !matches!(h.get("enabled"), Value::Bool(false)) && !matches!(h.get("paused"), Value::Bool(true)),
        off: list("off"),
        without: list("without"),
    }
}

/// The folder the player chose for the record, and the id its mark has to have. None: aLogs' own.
pub fn folder(cfg: &Value) -> Option<(PathBuf, String)> {
    let h = cfg.get("history");
    let dir = h.get("dir").as_str().filter(|d| !d.is_empty())?;
    Some((dir.into(), h.get("dir_id").as_str().unwrap_or("").to_string()))
}

fn place(data: &Path, folder: &Option<(PathBuf, String)>) -> Place {
    match folder {
        Some((dir, id)) => Place::new(data, Some(dir)).marked(Some(id)),
        None => Place::new(data, None),
    }
}

/// A local time as the meter writes it ("2026-10-27 18:53:20"), as unix seconds.
fn unix(text: &str) -> Option<f64> {
    use chrono::TimeZone;
    let t = chrono::NaiveDateTime::parse_from_str(text, "%Y-%m-%d %H:%M:%S").ok()?;
    chrono::Local.from_local_datetime(&t).earliest().map(|t| t.timestamp() as f64)
}

/// Settles whose each Battle Data card and Party card is, as the leaderboards do: a card gets its player's place in the
/// result (`player`), a Party card the name the result screen has for it. With a card missing (somebody had left) its
/// place says nothing, so only the same name counts here: a card that has nobody's is kept beside the party.
fn whose_cards(s: &mut serde_json::Value) {
    let value = |v: &serde_json::Value| Value::json_loads(&v.to_string()).and_then(|v| v.as_list().cloned()).unwrap_or_default();
    let players = value(&s["result"]["players"]);
    if players.is_empty() {
        return;
    }
    let cards = value(&s["battle_data"]["players"]);
    let owners = cards_of(&cards, &players);
    let name = |v: &Value| Teammates::fold(v.get("name").as_str().unwrap_or(""));
    for (n, card) in cards.iter().enumerate() {
        let owner = owners.iter().position(|o| o.py_eq(card));
        if let Some(i) = owner.filter(|&i| cards.len() >= players.len() || name(card) == name(&players[i])) {
            s["battle_data"]["players"][n]["player"] = i.into();
        }
    }
    let run = format!("{} {} {}", s["puppetId"].as_str().unwrap_or(""), s["level"], s["started"].as_str().unwrap_or(""));
    for (n, name) in lineup_names(&value(&s["party"]), &players, &run) {
        s["party"][n]["name"] = name.into();
    }
}

/// The small copy kept with a run: the original in `logs/` is only there when pictures are kept, and not for long.
fn small(look: &Image) -> Option<Vec<u8>> {
    let h = (look.height as f64 * PICTURE_WIDTH as f64 / look.width as f64).round() as usize;
    let rgb = if look.width > PICTURE_WIDTH { look.convert(Mode::Rgb).resize(PICTURE_WIDTH, h, Some(Filter::Lanczos)) } else { look.convert(Mode::Rgb) };
    let mut out = Vec::new();
    jpeg_encoder::Encoder::new(&mut out, PICTURE_QUALITY).encode(&rgb.data, rgb.width as u16, rgb.height as u16, jpeg_encoder::ColorType::Rgb).ok()?;
    Some(out)
}

/// Carries what was written to the folder the player chose, on a thread of its own: a drive that is slow or gone holds
/// up neither the meter nor the writing. It ends with its sender.
fn carrier(place: Place) -> Sender<()> {
    let (tx, rx) = channel::<()>();
    std::thread::spawn(move || {
        let (mut left, mut tidied) = (true, false);
        loop {
            if left {
                let done = place.carry();
                if let Err(e) = &done {
                    log::debug!(target: "meter", "{}: the chosen folder can't be used now ({:?}), its runs wait on this PC", alogs_history::NAME, e.kind());
                }
                left = done.is_err();
                if !left && !tidied && place.is_chosen() && place.there() {
                    tidied = true;
                    for uid in place.main().characters() {
                        let _ = place.main().tidy(&uid);
                    }
                }
            }
            match rx.recv_timeout(CARRY_AGAIN) {
                Ok(()) => {
                    while rx.try_recv().is_ok() {}
                    left = true;
                }
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => return,
            }
        }
    });
    tx
}

struct Worker {
    place: Place,
    data: PathBuf,
    limit_s: f64,
    carry: Sender<()>,
    /// An `Open` that a folder that is gone (or asleep) left without its answer.
    unanswered: Option<Unanswered>,
}

struct Unanswered {
    uid: String,
    tx: Sender<Option<Run>>,
    /// The runs written since: they are this meter's own, not left open by another.
    own: HashSet<String>,
    /// The folder is being asked, on a thread of its own, or when it is asked again.
    asked: Option<Receiver<Option<Loaded>>>,
    again: Instant,
}

impl Worker {
    fn work(mut self, jobs: Receiver<Job>) {
        let mut queue: VecDeque<Job> = VecDeque::new();
        let (mut open, mut failed, mut last_tries) = (true, false, 5);
        loop {
            loop {
                match jobs.try_recv() {
                    Ok(j) => queue.push_back(j),
                    Err(TryRecvError::Empty) => break,
                    Err(TryRecvError::Disconnected) => {
                        open = false;
                        break;
                    }
                }
            }
            if let Some(Job::Place(_)) = queue.front() {
                let Some(Job::Place(p)) = queue.pop_front() else { unreachable!() };
                if p != self.place {
                    self.carry = carrier(p.clone());
                    self.place = p;
                    if let Some(u) = &mut self.unanswered {
                        (u.asked, u.again) = (None, Instant::now());
                    }
                }
                continue;
            }
            let Some(job) = queue.front() else {
                if self.unanswered.is_some() && open {
                    self.ask_again();
                    match jobs.recv_timeout(Duration::from_millis(500)) {
                        Ok(j) => queue.push_back(j),
                        Err(RecvTimeoutError::Timeout) => {}
                        Err(RecvTimeoutError::Disconnected) => return,
                    }
                    continue;
                }
                match jobs.recv() {
                    Ok(j) => queue.push_back(j),
                    Err(_) => return,
                }
                continue;
            };
            let done = self.one(job);
            if let (Ok(()), Job::Put(uid, runs), Some(u)) = (&done, job, &mut self.unanswered)
                && *uid == u.uid
            {
                u.own.extend(runs.iter().map(|r| r.id.clone()));
            }
            match done {
                // (what can never work isn't tried again)
                Err(e) if e.kind() != io::ErrorKind::InvalidInput => {
                    if !failed {
                        log::warn!(target: "meter", "{}: the disk refused ({:?}), trying again", alogs_history::NAME, e.kind());
                    }
                    failed = true;
                    // the lines wait their turn; pictures are too big to pile up
                    queue.retain(|j| !matches!(j, Job::Picture(..)));
                    if open {
                        match jobs.recv_timeout(Duration::from_secs(2)) {
                            Ok(j) => queue.push_back(j),
                            Err(RecvTimeoutError::Timeout) => {}
                            Err(RecvTimeoutError::Disconnected) => open = false,
                        }
                    } else {
                        last_tries -= 1;
                        if last_tries == 0 {
                            return;
                        }
                        std::thread::sleep(Duration::from_millis(200));
                    }
                }
                _ => {
                    failed = false;
                    queue.pop_front();
                }
            }
        }
    }

    /// Asks for the run left open once more when it is time, with nothing waiting for it, and passes it on.
    fn ask_again(&mut self) {
        let Some(u) = &mut self.unanswered else { return };
        match u.asked.as_ref().map(Receiver::try_recv) {
            Some(Ok(Some(mut l))) => {
                l.runs.retain(|r| !u.own.contains(&r.id));
                let (sim, settled) = Tracker::left_open(&l.runs);
                if self.place.first().put_all(&u.uid, &settled).is_ok() {
                    let _ = u.tx.send(sim);
                    self.unanswered = None;
                    let _ = self.carry.send(());
                } else {
                    (u.asked, u.again) = (None, Instant::now() + ASK_AGAIN);
                }
            }
            Some(Ok(None) | Err(TryRecvError::Disconnected)) => (u.asked, u.again) = (None, Instant::now() + ASK_AGAIN),
            Some(Err(TryRecvError::Empty)) => {}
            None if Instant::now() >= u.again => {
                let (tx, rx) = channel();
                let (place, uid) = (self.place.clone(), u.uid.clone());
                std::thread::spawn(move || {
                    let _ = tx.send(if place.there() { place.load(&uid, true).ok() } else { None });
                });
                u.asked = Some(rx);
            }
            None => {}
        }
    }

    /// What is known of a character, and whether the folder answered.
    fn load(&self, uid: &str) -> io::Result<(Loaded, bool)> {
        if !self.place.is_chosen() {
            return Ok((self.place.load(uid, true)?, true));
        }
        let (place, who) = (self.place.clone(), uid.to_string());
        let all = within(FOLDER_ANSWERS, move || if place.there() { place.load(&who, true).ok() } else { None }).flatten();
        Ok(match all {
            Some(l) => (l, true),
            None => (self.place.load(uid, false)?, false),
        })
    }

    fn one(&mut self, job: &Job) -> io::Result<()> {
        self.write(job)?;
        let _ = self.carry.send(());
        Ok(())
    }

    /// Always on this PC first (`Place::first`): the player's own folder gets it from the carrier.
    fn write(&mut self, job: &Job) -> io::Result<()> {
        if let Job::Open(uid, tx) = job {
            self.unanswered = None;
            let (known, all) = self.load(uid)?;
            if !all {
                // (which run is open isn't known, and the next lines don't wait for that)
                self.unanswered = Some(Unanswered { uid: uid.clone(), tx: tx.clone(), own: HashSet::new(), asked: None, again: Instant::now() + ASK_AGAIN });
                return Ok(());
            }
            let (sim, settled) = Tracker::left_open(&known.runs);
            self.place.first().put_all(uid, &settled)?;
            let _ = tx.send(sim);
            return Ok(());
        }
        let (place, store) = (&self.place, self.place.first());
        match job {
            Job::Open(..) => Ok(()),
            Job::Put(uid, runs) => store.put_all(uid, runs),
            Job::Delete(uid, id) => place.delete(uid, std::slice::from_ref(id), !place.is_chosen()),
            Job::Picture(uid, id, page, look) => match small(look) {
                // (its run can have gone ahead)
                Some(jpeg) if store == place.waiting() => store.write_picture(uid, id, *page, &jpeg),
                Some(jpeg) => store.put_picture(uid, id, *page, &jpeg).map(drop),
                None => Ok(()),
            },
            Job::Place(_) => Ok(()),
            Job::TakeOver(uid, now, choice) => self.take_over(uid, *now, choice),
            Job::Tidy(uid) => if place.is_chosen() { Ok(()) } else { place.main().tidy(uid) }, // (else the carrier's)
            Job::Said(tx) => {
                let _ = tx.send(());
                Ok(())
            }
        }
    }

    /// Runs of older files, once a character, whatever folder is in use: in another one they would be doubled, and
    /// deleted ones back.
    fn take_over(&self, uid: &str, now: f64, choice: &Choice) -> io::Result<()> {
        let place = &self.place;
        if place.taken_over(uid) {
            return Ok(());
        }
        let (kept, all) = self.load(uid)?;
        if kept.taken_over {
            return place.note_taken_over(uid);
        }
        if !all {
            return Ok(()); // (with the folder gone nobody knows whether it was done: the next start asks again)
        }
        // from before the record began only: a run it saw itself isn't taken from the older files as well
        let first = kept.runs.iter().filter(|r| !r.earlier).map(|r| r.at).fold(now, f64::min);
        let mut runs = import::earlier_runs(&self.data, uid, self.limit_s, unix, whose_cards);
        runs.retain(|r| r.at < first && choice.records(&r.kind));
        // (one that came from the site before: this PC's own file says more of it. It takes that one's place)
        for r in &mut runs {
            if let Some(k) = kept.runs.iter().find(|k| k.from_site && (k.id == r.id || the_win(r, k))) {
                (r.id, r.at, r.left_out) = (k.id.clone(), k.at, k.left_out.clone());
                if r.kind == SIM {
                    r.ended = k.ended;
                }
                *r = filled(r, k, choice.keeps(MATES)).unwrap_or_else(|| r.clone());
                if k.mates_left_out {
                    *r = r.clone().without_mates();
                }
            }
        }
        if !choice.keeps(MATES) {
            runs = runs.into_iter().map(Run::without_mates).collect();
        }
        place.first().take_over(uid, &runs, now)?;
        place.note_taken_over(uid)
    }
}

/// `alogs-meter --earlier-runs`: aLogs has this done as it starts, so that the runs of older files are there before the
/// game is. The same takeover as the meter's own, for every character that has such files, and nothing else: no window,
/// no capture, no log, nothing sent. Both at once is fine: a run has the same id either way. Its exit code: 0 when
/// nothing is left to do, 1 when something is (a folder that is away), 2 when the settings can't be read.
pub fn earlier_runs(data: &Path) -> i32 {
    let (since, Some(cfg)) = (std::time::SystemTime::now(), alogs_protocol::settings::load_whole(data)) else { return 2 };
    let choice = choice(&cfg);
    if !choice.records_any() {
        return 1;
    }
    let place = place(data, &folder(&cfg));
    let who = import::still_to_take_over(data, &place);
    // (what is written here waits for the player's own folder, as always: the app carries it)
    let w = Worker { carry: channel().0, unanswered: None, place, data: data.to_path_buf(), limit_s: DURATION_S };
    let now = since.duration_since(std::time::UNIX_EPOCH).map_or(0.0, |d| d.as_secs_f64());
    for uid in &who {
        if w.take_over(uid, now, &choice).is_err() || !w.place.taken_over(uid) {
            return 1;
        }
    }
    i32::from(import::note_all_taken_over(data, since).is_err())
}

impl History {
    fn send(&mut self, job: Job) {
        if let Some((tx, _)) = &self.writer {
            let _ = tx.send(job);
        }
    }

    fn put(&mut self, runs: Vec<Run>) {
        if let Some(uid) = self.uid.clone().filter(|_| !runs.is_empty()) {
            let alone = self.choice.as_ref().is_some_and(|c| !c.keeps(MATES));
            self.send(Job::Put(uid, if alone { runs.into_iter().map(Run::without_mates).collect() } else { runs }));
        }
    }

    fn keeps(&self, part: &str) -> bool {
        self.choice.as_ref().is_some_and(|c| c.keeps(part))
    }

    /// Is there a writer? (tests)
    pub fn writes(&self) -> bool {
        self.writer.is_some()
    }

    /// Waits until everything told so far is on the disk (tests).
    pub fn wait_for_the_disk(&mut self) {
        let (tx, rx) = channel();
        self.send(Job::Said(tx));
        let _ = rx.recv();
    }

    /// Everything told so far is on the disk, unless that takes longer than the meter can wait as it closes.
    fn flush(&mut self) {
        if let Some((tx, thread)) = self.writer.take() {
            drop(tx);
            let t0 = Instant::now();
            while !thread.is_finished() && t0.elapsed() < CLOSING {
                std::thread::sleep(Duration::from_millis(5));
            }
        }
    }

    /// Takes the run the file was left open with, once the writer has it. Nobody waits for it: a run begun before it
    /// came is told apart then (`Tracker::resume_sim`).
    fn opened(&mut self, now: f64) {
        let Some(rx) = &self.opening else { return };
        match rx.try_recv() {
            Ok(sim) => {
                self.opening = None;
                let (runs, none) = sim.map(|r| self.runs.resume_sim(r)).unwrap_or_default();
                self.put(runs);
                if let (Some(id), Some(uid)) = (none, self.uid.clone()) {
                    self.send(Job::Delete(uid, id));
                }
                if self.choice.as_ref().is_some_and(|c| !c.records(SIM)) {
                    // (its kind was switched off while no meter ran)
                    let ended = self.runs.switched_off(SIM, now);
                    self.put(ended);
                }
            }
            Err(TryRecvError::Empty) => {}
            Err(TryRecvError::Disconnected) => self.opening = None,
        }
    }
}

impl Meter {
    /// Is any kind of run recorded? Then the game is read even with the DPS meter and the leaderboards off.
    pub fn history_on(&self) -> bool {
        self.args.cfg.get("history").as_dict().is_some() && choice(&self.args.cfg).records_any()
    }

    /// Every look (almost always two comparisons): the settings once a second, whose runs these are, and an attempt
    /// whose result screen never came.
    pub fn history_tick(&mut self) {
        if self.settings_unread() {
            return; // (which folder, and what of it, isn't known)
        }
        let now = self.env.now();
        if self.history.choice.is_none() || (now - self.history.checked).abs() >= 1.0 {
            self.history.checked = now;
            let on = self.history_on() && !self.args.replay && self.env.write_files;
            let c = if on { choice(&self.args.cfg) } else { Choice { on: false, ..Choice::default() } };
            let dir = folder(&self.args.cfg);
            if self.history.folder != dir {
                self.history.folder = dir;
                let place = place(&self.env.data, &self.history.folder);
                self.history.send(Job::Place(place));
            }
            for look in [&mut self.history.look, &mut self.history.battle_look] {
                look.take_if(|(_, at)| (now - *at).abs() > LOOK_S);
            }
            if self.history.choice.as_ref() != Some(&c) {
                // what is going on now of a kind switched off isn't watched any more; the others go on
                for k in KINDS.iter().filter(|k| !c.records(k.id)) {
                    let ended = self.history.runs.switched_off(k.id, now);
                    self.history.put(ended);
                }
                if !c.records_any() {
                    self.history_stop();
                }
                self.history.choice = Some(c);
            }
            let late = self.history.runs.tick(now);
            self.history.put(late);
            self.history.opened(now);
        }
        if self.history.uid != self.uid && self.history.choice.as_ref().is_some_and(Choice::records_any) {
            self.history_stop();
            self.history_begin(now);
        }
    }

    fn history_begin(&mut self, now: f64) {
        let (Some(uid), Some(choice)) = (self.uid.clone(), self.history.choice.clone()) else { return };
        self.history.uid = Some(uid.clone());
        if self.history.writer.is_none() {
            let (tx, rx) = channel();
            let place = place(&self.env.data, &self.history.folder);
            let w = Worker { carry: carrier(place.clone()), unanswered: None, place, data: self.env.data.clone(), limit_s: self.args.duration };
            self.history.writer = Some((tx, std::thread::spawn(move || w.work(rx))));
        }
        let (tx, rx) = channel();
        self.history.opening = Some(rx);
        self.history.send(Job::Open(uid.clone(), tx));
        self.history.send(Job::TakeOver(uid.clone(), now, choice));
        self.history.send(Job::Tidy(uid));
    }

    /// Nothing is watched from now on: the account left, the switch turned off, the meter closing.
    pub fn history_stop(&mut self) {
        let ended = self.history.runs.stop_watching(self.env.now());
        self.history.put(ended);
        self.history.runs = Tracker::default();
        self.history.uid = None;
        (self.history.look, self.history.battle_look) = (None, None);
        self.history.opening = None;
    }

    pub fn history_close(&mut self) {
        self.history_stop();
        self.history.flush();
    }

    /// The character is known and this kind is recorded.
    fn history_records(&mut self, kind: &str) -> bool {
        self.history_tick();
        let now = self.env.now();
        self.history.opened(now);
        self.history.uid.is_some() && self.history.choice.as_ref().is_some_and(|c| c.records(kind))
    }

    pub fn history_fight_started(&mut self) {
        if !self.fight.as_ref().is_some_and(|f| f.bossrush) || !self.history_records(INTERLINK) {
            return;
        }
        (self.history.look, self.history.battle_look) = (None, None); // (an earlier fight's)
        let now = self.env.now();
        let limit = self.overtime_limit(now).map_or(self.args.duration, |l| l as f64);
        let week = self.env.schedule.active_cycle_id(now);
        let f = self.fight.as_ref().expect("a fight");
        let boss = |r: &alogs_reader::boss::Row| Boss { id: r.get("puppetId").cloned(), name: r.get("bossTitle_en").filter(|t| !t.is_empty()).cloned() };
        let start = FightStart {
            id: fight_id(&f.csv_name),
            at: f.created,
            boss: Boss { name: Some(f.title.clone()), ..boss(&f.row) },
            partner: f.partner.as_ref().map(boss),
            boss_level: f.level,
            week,
            second: f.order == Some(2),
            limit_s: limit,
        };
        let runs = self.history.runs.fight_started(start);
        self.history.put(runs);
    }

    /// `ending`: it was about to end when its bar was last seen.
    pub fn history_fight_ended(&mut self, f: &Fight, ending: bool) {
        if !f.bossrush || !self.history_records(INTERLINK) {
            return;
        }
        let now = self.env.now();
        let max = f.team_max();
        // (an Interlink fight's own `hit` is always true: its clock runs without one)
        let hit = f.team_damage() as f64 > max as f64 * A_HIT;
        let end = FightEnd {
            at: now,
            bar_seen: if self.bar_seen > 0.0 { self.bar_seen.min(now) } else { now },
            hit,
            from_top: f.started_at_top,
            ending,
            time_s: f.elapsed,
            damage: f.team_damage(),
            left: if max > 0 { (max - f.team_damage()) as f64 / max as f64 } else { 1.0 },
        };
        let (runs, none) = self.history.runs.fight_ended(end);
        self.history.put(runs);
        if let (Some(id), Some(uid)) = (none, self.history.uid.clone()) {
            self.history.send(Job::Delete(uid, id));
        }
    }

    /// The game went to another area, with no fight followed any more.
    pub fn history_area(&mut self) {
        if self.fight.is_none() && self.history_records(INTERLINK) {
            let by_leader = self.last_fight.as_ref().is_some_and(|(f, _)| self.rs.leader_ended.as_ref() == Some(&f.csv_name));
            let runs = self.history.runs.area_left(self.env.now(), by_leader);
            self.history.put(runs);
        }
    }

    /// The fight's screens were read (again): its summary, as the meter keeps it.
    pub fn history_summary(&mut self, f: &Fight, summary: &Dict) {
        if !f.bossrush || !self.history_records(INTERLINK) {
            return;
        }
        let Ok(mut s) = serde_json::from_str::<serde_json::Value>(&Value::Dict(summary.clone()).json_dumps()) else { return };
        whose_cards(&mut s);
        let screen = import::screen_of(&s, self.args.duration);
        let runs = self.history.runs.screens_read(&fight_id(&f.csv_name), self.env.now(), screen.as_ref(), |run| import::facts(&s, run));
        self.history.put(runs);
        let run = self.history.runs.run_of_fight(&fight_id(&f.csv_name)).map(|r| r.id.clone());
        let (Some(id), Some(uid)) = (run, self.history.uid.clone()) else { return };
        if screen.is_some() && let Some((look, _)) = self.history.look.take() {
            self.history.send(Job::Picture(uid.clone(), id.clone(), Page::Result, look));
        }
        if s["battle_data"].is_object() && let Some((look, _)) = self.history.battle_look.take() {
            self.history.send(Job::Picture(uid, id, Page::Battle, look));
        }
    }

    /// Is a picture the meter is about to take one of a run's result pages, and are those kept?
    pub fn history_wants(&mut self, folder: &str, name: &str) -> bool {
        let Some((kind, page)) = result_look(folder, name) else { return false };
        let part = if page == Page::Battle { BATTLE_PICTURE } else { RESULT_PICTURE };
        if (kind == SIM && self.sim.test) || !self.history_records(kind) || !self.history.keeps(part) {
            return false;
        }
        page != Page::Battle || self.last_fight.as_ref().is_some_and(|(f, at)| f.bossrush && self.env.now() - at < 180.0)
    }

    /// That picture: the one that is sent or kept in logs/, once it is the game's alone (settled, nothing over it), so
    /// nothing is captured a second time. When neither is wanted, the look the result was read from.
    pub fn history_look(&mut self, im: &Image, folder: &str, name: &str) {
        let Some((kind, page)) = result_look(folder, name) else { return };
        let now = self.env.now();
        // (Interlink: the summary comes next and names the run)
        if page == Page::Battle {
            self.history.battle_look = Some((im.clone(), now));
        } else if kind == INTERLINK {
            self.history.look = Some((im.clone(), now));
        } else if let (Some(id), Some(uid)) = (self.history.runs.last_sim().map(|r| r.id.clone()), self.history.uid.clone()) {
            self.history.send(Job::Picture(uid, id, page, im.clone()));
        }
    }

    /// Holo Battle Sim's level counter shows another level (or the run is seen again).
    pub fn history_sim_level(&mut self) {
        let Some((n, of, t)) = self.stages.rec.as_ref().and_then(|r| r.last_level()).map(|l| (l.n, l.of, l.t)) else { return };
        let last = std::mem::replace(&mut self.history.sim_level_at, t);
        if !self.history_records(SIM) {
            return;
        }
        // (read before the last level it is that run's, which tells nothing of a new one)
        let details = self.sim.details.as_ref().filter(|d| {
            let seen = d.at("seen").as_f64().unwrap_or(0.0);
            n == 1 && t - seen <= DETAILS_S && seen > last
        });
        let text = |k: &str| details.and_then(|d| d.at(k).as_str()).map(str::to_string);
        let (trial, difficulty) = (text("trial"), text("difficulty"));
        let runs = self.history.runs.sim_level(&sim_id(t), t, Level { n, of }, |run| {
            if trial.is_some() {
                run.boss.name = trial;
                run.difficulty = difficulty;
            }
        });
        self.history.put(runs);
    }

    /// Its closing screen was read: `sim` is the training, its difficulty and the battle time.
    pub fn history_sim_over(&mut self, sim: &Value, won: bool) {
        if self.sim.test || !self.history_records(SIM) {
            return;
        }
        let Some(time_s) = sim.get("time_s").as_f64() else { return };
        let now = self.env.now();
        let runs = self.history.runs.sim_over(&sim_id(now), now, won, time_s, |run| {
            run.boss.name = sim.get("trial").as_str().map(str::to_string).or(run.boss.name.take());
            run.difficulty = sim.get("difficulty").as_str().map(str::to_string).or(run.difficulty.take());
        });
        self.history.put(runs);
    }

    /// The win's team, named after the screen, and its picture.
    pub fn history_sim_more(&mut self, sim: &Dict, picture: Option<&str>) {
        if !self.history_records(SIM) {
            return;
        }
        let team: Vec<String> = sim.at("setup").get("team").as_list().into_iter().flatten().filter_map(|a| a.get("name").as_str().map(str::to_string)).collect();
        let runs = self.history.runs.sim_more(|run| {
            if !team.is_empty() {
                run.team = team;
            }
            if let Some(p) = picture {
                run.picture = Some(p.to_string());
            }
        });
        self.history.put(runs);
    }
}

/// What a picture shows by its folder and name: `result_<time>` and `sim_<time>` are the two kinds' results, and
/// `battle_data/<time>` is Interlink's second page.
fn result_look(folder: &str, name: &str) -> Option<(&'static str, Page)> {
    let is = |p: &str| name.strip_prefix(p).is_some_and(|r| r.starts_with(|c: char| c.is_ascii_digit()));
    match folder {
        "battle_data" if is("") => Some((INTERLINK, Page::Battle)),
        "battle_data" => None,
        _ if is("result_") => Some((INTERLINK, Page::Result)),
        _ if is("sim_") => Some((SIM, Page::Result)),
        _ => None,
    }
}

fn sim_id(t: f64) -> String {
    format!("s{}", local(t, "%Y%m%d%H%M%S"))
}
