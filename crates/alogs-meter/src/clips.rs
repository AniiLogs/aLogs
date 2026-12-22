//! Every run sends short clips of its fight (clip.rs records them): 10 s each, started at a random moment of each
//! minute, so nobody knows when. There is no switch: they are recorded whenever runs are sent, and go whether or not the
//! screenshots do. An Interlink fight has one a minute, a Holo-Battle Sim boss fight one, and an Egg Heist match (an
//! instance on a dungeon server that is neither of the two; never the open world) one a minute too (the owner, 5 Dec: the Matches ladder; its other ladders have
//! their screenshots).
//!
//! A clip's file says what it is of, so a restart changes nothing: `clip_<what>_<when it started>_<seconds in>.mp4`, what
//! being the fight's own name (the Interlink run's id), `sim` or `egg`. They are queued right after the run's first copy,
//! one request a clip, and their files go once sent.

use crate::meter::Meter;
use alogs_capture::clip::Recording;
use alogs_pyval::Value;
use std::path::Path;

/// A clip's length.
pub const CLIP_S: f64 = 10.0;
/// The most clips a run sends (an Interlink fight, a Sim run of many fights).
pub const MAX_CLIPS: usize = 6;
/// The most an Egg Heist match sends: one a minute for 20 minutes (a match ran 10:53 on 5 Dec).
pub const EGG_MAX_CLIPS: usize = 20;
/// How long after the Egg Heist Party screen was last seen an area can still be the match it queued for. A player's
/// matches on 10-11 Dec 2026 began 4-67 s after it; the next area after a look at it with no match was an hour later.
pub const EGG_QUEUE_S: f64 = 300.0;

/// The most clips of `of` a run records and sends.
pub fn max_clips(of: Of) -> usize {
    if of == Of::Egg { EGG_MAX_CLIPS } else { MAX_CLIPS }
}
const DIR: &str = "logs/screens";

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Of {
    Interlink,
    Sim,
    Egg,
}

/// When clip `k` (0-based) starts, seconds into the fight or match, from a random share `r` (0-1) of its window.
pub fn start_of(of: Of, k: usize, r: f64) -> Option<f64> {
    let k_f = k as f64;
    match of {
        // once a minute, done before the next minute's (the first one early: a fight can be over in a minute)
        Of::Interlink => (k < MAX_CLIPS).then(|| if k == 0 { 5.0 + 25.0 * r } else { 60.0 * k_f + 5.0 + 40.0 * r }),
        // a Sim boss can be down in 6 s
        Of::Sim => (k == 0).then(|| 1.0 + 2.0 * r),
        Of::Egg => (k < EGG_MAX_CLIPS).then(|| 60.0 * k_f + 5.0 + 40.0 * r),
    }
}

fn random() -> f64 {
    uuid::Uuid::new_v4().as_u128() as u32 as f64 / f64::from(u32::MAX)
}

/// What is being recorded in: a fight, or an Egg Heist instance.
struct Session {
    of: Of,
    /// The name its files carry.
    what: String,
    /// When it started (unix seconds).
    began: f64,
    next: Option<f64>,
    count: usize,
}

#[derive(Default)]
pub struct Clips {
    session: Option<Session>,
    recording: Option<Recording>,
    /// When that recording was started (unix seconds).
    began: f64,
    /// The Egg Heist match played last: the area it began in and when that was entered (kept after it's left: a match
    /// can be sent then).
    egg_since: Option<(String, f64)>,
    /// That match's areas so far: its island and its Sanctum.
    egg_areas: Vec<String>,
    /// The last look was in an Egg Heist match's area.
    egg_in: bool,
    /// That match's clips went with it: the next area that isn't one of its two is another match.
    egg_sent: bool,
    /// The runs whose clips were queued.
    queued: Vec<String>,
    /// Runs queued while their last clip was still being written: their clips are queued by the look that finds it
    /// written (clips_send never waits).
    waiting: Vec<Value>,
}

/// A clip on disk: (when it started, seconds into the fight, file relative to the data folder), from its name.
fn parse(name: &str, what: &str) -> Option<(f64, f64)> {
    let rest = name.strip_prefix("clip_")?.strip_prefix(what)?.strip_prefix('_')?.strip_suffix(".mp4")?;
    let (at, t) = rest.split_once('_')?;
    Some((at.parse().ok()?, t.parse().ok()?))
}

/// The clips of `what` on disk started at `since` or later, in their order.
pub fn on_disk(data: &Path, what: &str, since: f64) -> Vec<(f64, f64, String)> {
    let mut out: Vec<(f64, f64, String)> = std::fs::read_dir(data.join(DIR))
        .map(|rd| {
            rd.flatten()
                .filter_map(|e| {
                    let name = e.file_name().to_string_lossy().into_owned();
                    let (at, t) = parse(&name, what)?;
                    (at >= since).then(|| (at, t, format!("{DIR}/{name}")))
                })
                .collect()
        })
        .unwrap_or_default();
    out.sort_by(|a, b| a.0.total_cmp(&b.0));
    out
}

impl Clips {
    /// Is an Egg Heist match being recorded?
    pub fn egg_match(&self) -> bool {
        self.session.as_ref().is_some_and(|s| s.of == Of::Egg)
    }

    /// The last Egg Heist match entered, and when.
    pub fn egg_since(&self) -> Option<&(String, f64)> {
        self.egg_since.as_ref()
    }

    fn begin(&mut self, of: Of, what: &str, began: f64) {
        self.session = Some(Session { of, what: what.into(), began, next: start_of(of, 0, random()), count: 0 });
    }

    /// Nothing more is recorded; the clip going on ends here and is kept.
    fn end(&mut self) {
        self.session = None;
        if let Some(r) = &self.recording {
            r.stop();
        }
    }

    /// Is a clip still being recorded or written?
    fn writing(&self) -> bool {
        self.recording.as_ref().is_some_and(|r| !r.finished())
    }

    /// The clip that has ended is taken in, with its line in the log. Never while one is still being written: taking
    /// that one waits for it, and that wait held the whole meter (and at a result screen the player's inputs with it)
    /// for the rest of the clip, up to 10 s.
    fn settle(&mut self) {
        if self.writing() {
            return;
        }
        if let Some(mut r) = self.recording.take() {
            match r.take() {
                // (when it began, to the second: what the game did meanwhile can be set beside it)
                Ok(c) => log::info!(target: "meter", "clip: {} pictures over {:.1} s from {}, {:.1} MB", c.frames, c.seconds, crate::results::local(self.began, "%H:%M:%S"), c.bytes as f64 / 1e6),
                Err(e) => log::warn!(target: "meter", "clip: not recorded: {e}"),
            }
        }
    }

    /// The clip to start now: its file.
    fn due(&mut self, now: f64) -> Option<String> {
        if self.writing() {
            return None;
        }
        let s = self.session.as_mut()?;
        let into = now - s.began;
        if s.next.is_none_or(|n| into < n) {
            return None;
        }
        s.count += 1;
        s.next = start_of(s.of, s.count, random());
        Some(format!("{DIR}/clip_{}_{}_{}.mp4", s.what, now as i64, into as i64))
    }
}

impl Meter {
    /// The Egg Heist Party screen is up: the next area can be the match it queues for.
    pub fn egg_party_seen(&mut self, now: f64) {
        self.egg_party_at = now;
    }

    /// The match's result was read: no area after it is part of it.
    pub fn egg_match_over(&mut self) {
        self.egg_party_at = 0.0;
        self.egg_screen_areas = 0;
    }

    /// An area entered, while the game's log names no dungeon server (since build 4157649): the first area after the
    /// Egg Heist Party screen is the match's island and the next its Sanctum. A homeland, or the match's result, ends it.
    /// Coming back to the island is already known.
    pub fn egg_area_from_screen(&mut self, space: &str) {
        if self.log_names_dungeons || self.dungeon_spaces.contains(space) {
            return;
        }
        if alogs_gamelog::scene_of(Some(space)).is_some() {
            self.egg_match_over();
            return;
        }
        let now = self.env.now();
        if self.egg_party_at > 0.0 && now - self.egg_party_at < EGG_QUEUE_S {
            self.egg_party_at = 0.0;
            self.egg_screen_areas = 1;
        } else if self.egg_screen_areas > 0 {
            self.egg_screen_areas -= 1;
        } else {
            return;
        }
        log::info!(target: "meter", "game log names no dungeon server: area {space} counted as an Egg Heist match (Party screen)");
        if self.dungeon_spaces.len() > 500 {
            self.dungeon_spaces.clear();
        }
        self.dungeon_spaces.insert(space.to_string());
    }

    /// Are runs sent? (Submissions on; a replay records nothing.)
    fn clips_on(&self) -> bool {
        !self.args.replay && self.submitter.as_ref().is_some_and(|s| s.config.lock().unwrap().is_some())
    }

    /// A fight starts: an Interlink one, or a boss in the Holo-Battle Sim.
    pub fn clips_fight(&mut self, csv_name: &str, bossrush: bool, now: f64) {
        if !self.clips_on() || !(bossrush || self.holosim_space) {
            return;
        }
        // (the clip of the fight before, if one is still on, ends here and is written beside this fight)
        self.clips.end();
        if bossrush {
            self.clips.begin(Of::Interlink, csv_name, now);
        } else {
            self.clips.begin(Of::Sim, "sim", now);
        }
    }

    pub fn clips_fight_over(&mut self) {
        if self.clips.session.as_ref().is_some_and(|s| s.of != Of::Egg) {
            self.clips.end();
        }
    }

    /// Every look: an Egg Heist match is an instance on a dungeon server that is neither an Interlink fight nor the Sim;
    /// a clip that is due is started. The open world is never recorded: its areas have random ids like a match's, and
    /// taken for one (until 7 Dec) it recorded a 1080p clip every minute for as long as anyone played.
    pub fn clips_tick(&mut self, now: f64) {
        let instance = self
            .space
            .clone()
            .filter(|s| alogs_gamelog::scene_of(Some(s)).is_none() && self.dungeon_space && !self.bossrush_space && !self.holosim_space);
        // a clip that has ended is taken in, and the runs that waited for it get their clips
        self.clips.settle();
        if !self.clips.writing() {
            for p in std::mem::take(&mut self.clips.waiting) {
                self.clips_queue(&p);
            }
        }
        // One match from its first area on: the island and the Sanctum are two areas of the same match, with ids of
        // their own (the result screen can come back on the island), and the clips recorded in both go with it. A third
        // area, or any other once the match's clips have gone, is the next match.
        let egg_on = self.clips.session.as_ref().is_some_and(|s| s.of == Of::Egg);
        let in_match = instance.is_some();
        match instance {
            None => {
                if egg_on {
                    self.clips.end();
                }
            }
            Some(space) => {
                let c = &mut self.clips;
                if c.egg_in && (c.egg_areas.contains(&space) || (c.egg_areas.len() < 2 && !c.egg_sent)) {
                    if !c.egg_areas.contains(&space) {
                        c.egg_areas.push(space);
                    }
                } else {
                    if egg_on {
                        c.end();
                    }
                    c.egg_since = Some((space.clone(), now));
                    c.egg_areas = vec![space];
                    c.egg_sent = false;
                    if self.clips_on() && self.clips.session.is_none() {
                        self.clips.begin(Of::Egg, "egg", now);
                    }
                }
            }
        }
        self.clips.egg_in = in_match;
        let Some(hwnd) = self.hwnd else { return };
        if let Some(file) = self.clips.due(now) {
            self.clips.settle();
            self.clips.began = now;
            self.clips.recording = Some(Recording::start(hwnd, self.env.data.join(file), CLIP_S));
        }
    }

    /// A run was queued (`p`): its clips follow it, each in a request of its own, once. The run is over, so the clip
    /// being recorded ends here (what there is of it is kept) and nothing more is recorded for it. This never waits:
    /// while that last clip is still being written, the run's clips are queued by the look that finds it written.
    pub fn clips_send(&mut self, p: &Value) {
        let (kind, id) = (p.get("kind").py_str(), p.get("clientRunId").py_str());
        if !["interlink_run", "sim_run", "eggheist_match"].contains(&kind.as_str()) {
            return;
        }
        if self.clips.queued.contains(&id) || self.clips.waiting.iter().any(|w| w.get("clientRunId").py_str() == id) {
            return;
        }
        if self.submitter.is_none() {
            return;
        }
        self.clips.end();
        if kind == "eggheist_match" {
            self.clips.egg_sent = true;
        }
        if self.clips.writing() {
            self.clips.waiting.push(p.clone());
            return;
        }
        self.clips.settle();
        self.clips_queue(p);
    }

    /// The clips of the run `p` on disk, queued after it.
    fn clips_queue(&mut self, p: &Value) {
        let (kind, id) = (p.get("kind").py_str(), p.get("clientRunId").py_str());
        let (what, since) = match kind.as_str() {
            "interlink_run" => (id.clone(), 0.0),
            // the run's own clips: recorded since its first visit (an earlier, given up run's aren't)
            "sim_run" => ("sim".to_string(), p.get("extra").get("stages").get("visits").as_list().and_then(|v| v.first()).and_then(|v| v.get("enteredAt").as_f64()).unwrap_or(0.0)),
            "eggheist_match" => ("egg".to_string(), self.clips.egg_since.as_ref().map_or(self.env.now() - 3600.0, |e| e.1)),
            _ => return,
        };
        if self.clips.queued.contains(&id) {
            return;
        }
        let Some(sub) = self.submitter.clone() else { return };
        // the newest ones when there are more (a Sim run of many fights)
        let mut clips = on_disk(&self.env.data, &what, since);
        let over = clips.len().saturating_sub(if kind == "eggheist_match" { EGG_MAX_CLIPS } else { MAX_CLIPS });
        clips.drain(..over);
        if clips.is_empty() {
            log::warn!(target: "meter", "clip: none to send with {kind} {id}");
            return;
        }
        log::info!(target: "meter", "clip: {} queued after {kind} {id}", clips.len());
        let uid = crate::submit::item_uid(&alogs_pyval::dict([("payload", p.clone())]));
        for (i, (at, t, file)) in clips.iter().enumerate() {
            sub.enqueue_clip(uid.as_deref(), &kind, &id, i as i64 + 1, clips.len() as i64, *at, *t, file);
        }
        self.clips.queued.push(id);
        if self.clips.queued.len() > 50 {
            self.clips.queued.remove(0);
        }
    }
}
