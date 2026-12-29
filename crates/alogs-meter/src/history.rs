//! Run History's side in the meter (docs/run-history.md): what the meter sees anyway is told to `alogs_history`, which
//! decides what it means and keeps it in files of its own. Nothing is looked at for it, nothing that sends knows of
//! it, and nothing it holds goes into the meter's log. It works without a sign-in and with submissions off.

use crate::fights::Fight;
use crate::meter::Meter;
use crate::results::local;
use alogs_history::import::{self, fight_id};
use alogs_history::run::{Boss, Level};
use alogs_history::track::{FightEnd, FightStart, Tracker};
use alogs_history::{Choice, INTERLINK, Run, SIM, Store};
use alogs_pyval::{Dict, Value};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread::JoinHandle;

/// The Training Details screen is the last one before a run: a read older than this isn't this run's.
const DETAILS_S: f64 = 600.0;

enum Job {
    Put(String, Vec<Run>),
    Delete(String, String),
    /// Runs of older files, once a character.
    TakeOver(String, f64),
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
    /// Writes off the meter's loop: a look never waits for the disk.
    writer: Option<(Sender<Job>, JoinHandle<()>)>,
}

/// `history` in settings.json.
pub fn choice(cfg: &Value) -> Choice {
    let h = cfg.get("history");
    Choice {
        on: !matches!(h.get("enabled"), Value::Bool(false)),
        off: h.get("off").as_list().into_iter().flatten().filter_map(|v| v.as_str().map(str::to_string)).collect(),
    }
}

/// A local time as the meter writes it ("2026-10-27 18:53:20"), as unix seconds.
fn unix(text: &str) -> Option<f64> {
    use chrono::TimeZone;
    let t = chrono::NaiveDateTime::parse_from_str(text, "%Y-%m-%d %H:%M:%S").ok()?;
    chrono::Local.from_local_datetime(&t).earliest().map(|t| t.timestamp() as f64)
}

fn work(store: Store, data: std::path::PathBuf, limit_s: f64, jobs: Receiver<Job>) {
    let mut failed = false;
    for job in jobs {
        let done = match job {
            Job::Put(uid, runs) => store.put_all(&uid, &runs),
            Job::Delete(uid, id) => store.delete(&uid, &[id]),
            Job::TakeOver(uid, now) => store.take_over(&uid, &import::earlier_runs(&data, &uid, limit_s, unix), now),
            Job::Tidy(uid) => store.tidy(&uid),
            Job::Said(tx) => {
                let _ = tx.send(());
                continue;
            }
        };
        if let Err(e) = &done
            && !failed
        {
            log::warn!(target: "meter", "{}: not written ({:?})", alogs_history::NAME, e.kind());
        }
        failed = done.is_err();
    }
}

impl History {
    fn send(&mut self, job: Job) {
        if let Some((tx, _)) = &self.writer {
            let _ = tx.send(job);
        }
    }

    fn put(&mut self, runs: Vec<Run>) {
        if let Some(uid) = self.uid.clone().filter(|_| !runs.is_empty()) {
            self.send(Job::Put(uid, runs));
        }
    }

    /// Waits until everything told so far is on the disk (tests).
    pub fn wait_for_the_disk(&mut self) {
        let (tx, rx) = channel();
        self.send(Job::Said(tx));
        let _ = rx.recv();
    }

    /// Everything told so far is on the disk (the meter closing).
    fn flush(&mut self) {
        if let Some((tx, thread)) = self.writer.take() {
            drop(tx);
            let _ = thread.join();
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
        let now = self.env.now();
        if self.history.choice.is_none() || (now - self.history.checked).abs() >= 1.0 {
            self.history.checked = now;
            let on = self.history_on() && !self.args.replay && self.env.write_files;
            let c = if on { choice(&self.args.cfg) } else { Choice { on: false, off: vec![] } };
            if self.history.choice.as_ref() != Some(&c) {
                // what is going on now of a kind switched off (or on) isn't seen whole
                self.history_stop();
                self.history.choice = Some(c);
            }
            let late = self.history.runs.tick(now);
            self.history.put(late);
        }
        if self.history.uid != self.uid && self.history.choice.as_ref().is_some_and(Choice::records_any) {
            self.history_stop();
            self.history_begin(now);
        }
    }

    fn history_begin(&mut self, now: f64) {
        let Some(uid) = self.uid.clone() else { return };
        let store = Store::new(&self.env.data);
        self.history.uid = Some(uid.clone());
        let kept = match store.load(&uid) {
            Ok(k) => k,
            Err(e) => {
                // new runs are still added to the file; what was open in it stays open until the next start
                log::warn!(target: "meter", "{}: not read ({:?})", alogs_history::NAME, e.kind());
                let mut none = alogs_history::store::Loaded::default();
                none.taken_over = true;
                none
            }
        };
        if self.history.writer.is_none() {
            let (tx, rx) = channel();
            let (data, limit) = (self.env.data.clone(), self.args.duration);
            self.history.writer = Some((tx, std::thread::spawn(move || work(store, data, limit, rx))));
        }
        let (runs, ended) = Tracker::resume(&kept.runs, now);
        self.history.runs = runs;
        self.history.put(ended);
        if !kept.taken_over {
            self.history.send(Job::TakeOver(uid.clone(), now));
        }
        self.history.send(Job::Tidy(uid));
    }

    /// Nothing is watched from now on: the account left, the switch turned off, the meter closing.
    pub fn history_stop(&mut self) {
        let ended = self.history.runs.stop_watching(self.env.now());
        self.history.put(ended);
        self.history.runs = Tracker::default();
        self.history.uid = None;
    }

    pub fn history_close(&mut self) {
        self.history_stop();
        self.history.flush();
    }

    /// The character is known and this kind is recorded.
    fn history_records(&mut self, kind: &str) -> bool {
        self.history_tick();
        self.history.uid.is_some() && self.history.choice.as_ref().is_some_and(|c| c.records(kind))
    }

    pub fn history_fight_started(&mut self) {
        if !self.fight.as_ref().is_some_and(|f| f.bossrush) || !self.history_records(INTERLINK) {
            return;
        }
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
        let end = FightEnd {
            at: now,
            bar_seen: if self.bar_seen > 0.0 { self.bar_seen.min(now) } else { now },
            hit: f.hit,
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
            let runs = self.history.runs.area_left(self.env.now());
            self.history.put(runs);
        }
    }

    /// The fight's screens were read (again): its summary, as the meter keeps it.
    pub fn history_summary(&mut self, f: &Fight, summary: &Dict) {
        if !f.bossrush || !self.history_records(INTERLINK) {
            return;
        }
        let Ok(s) = serde_json::from_str::<serde_json::Value>(&Value::Dict(summary.clone()).json_dumps()) else { return };
        let screen = import::screen_of(&s, self.args.duration);
        let runs = self.history.runs.screens_read(&fight_id(&f.csv_name), self.env.now(), screen.as_ref(), |run| import::facts(&s, run));
        self.history.put(runs);
    }

    /// Holo Battle Sim's level counter shows another level (or the run is seen again).
    pub fn history_sim_level(&mut self) {
        let Some((n, of, t)) = self.stages.rec.as_ref().and_then(|r| r.last_level()).map(|l| (l.n, l.of, l.t)) else { return };
        if !self.history_records(SIM) {
            return;
        }
        let details = self.sim.details.as_ref().filter(|d| n == 1 && t - d.at("seen").as_f64().unwrap_or(0.0) <= DETAILS_S);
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

fn sim_id(t: f64) -> String {
    format!("s{}", local(t, "%Y%m%d%H%M%S"))
}
