//! What counts as an attempt and how it ended (docs/run-history.md has the rules in words). The meter says what it
//! saw; this decides, and never guesses: what wasn't seen is `Unknown`. It holds no file: every call returns the runs
//! that changed, to be written down.

use crate::run::{Boss, Level, Outcome, Run, Why};
use crate::{INTERLINK, PATHFINDER, SIM};
use std::mem::replace;

/// A boss bar lost and found again within this many seconds is the same attempt's.
pub const SAME_ATTEMPT_S: f64 = 80.0;
/// An Interlink attempt can't last longer than its clock and this.
pub const SPARE_S: f64 = 30.0;
/// No result screen this long after the fight: none is coming.
pub const RESULT_WAIT_S: f64 = 180.0;
/// The bar was last seen longer ago than this when the area was left: how the fight ended isn't known.
pub const UNSEEN_S: f64 = 15.0;
/// The boss had less of its health than this when last seen: it may have gone down unseen.
pub const NEARLY_DOWN: f64 = 0.10;
/// ... or less than this many times what the party took off it, at its average pace, in the time it wasn't seen.
const PACE: f64 = 3.0;
/// The looks at a result screen correct each other for this long. After that it is read from nothing again.
pub const READ_ANEW_S: f64 = 30.0;
/// From this level on a counter that shows a lower one can be a misread: its first digit was dropped (11/16 as 1/16).
const TWO_DIGITS: i64 = 10;
/// The meter took no look for this long (the PC slept, the meter was resting): what went on isn't known.
pub const GAP_S: f64 = 30.0;

/// An Interlink fight the meter began to follow.
#[derive(Clone, Debug, Default)]
pub struct FightStart {
    /// Its id in the record; the same for the same fight always.
    pub id: String,
    pub at: f64,
    pub boss: Boss,
    pub partner: Option<Boss>,
    pub boss_level: i64,
    pub week: Option<String>,
    /// It is the stage's second boss.
    pub second: bool,
    /// Its clock, seconds.
    pub limit_s: f64,
}

/// The fight as it was when the meter stopped following it.
#[derive(Clone, Debug, Default)]
pub struct FightEnd {
    pub at: f64,
    /// When its bar was last seen.
    pub bar_seen: f64,
    /// Somebody hit the boss.
    pub hit: bool,
    /// It began with a full bar.
    pub from_top: bool,
    /// Its last seconds, or the boss on its last bar and nearly empty.
    pub ending: bool,
    pub time_s: f64,
    pub damage: i64,
    /// The share of the health left, 0 to 1.
    pub left: f64,
}

/// What a result screen says about the end.
#[derive(Clone, Debug, Default)]
pub struct Screen {
    /// aLogs' own rule for a clear (the one its other numbers use).
    pub cleared: bool,
    pub time_s: Option<f64>,
    pub limit_s: f64,
    pub stars: Option<i64>,
    pub star_cap: Option<i64>,
    pub ended_by_leader: bool,
    pub score: Option<i64>,
    /// The Interlink week's number (4000 is season 4's first).
    pub week: Option<i64>,
    /// The meter noted a second boss in the fight.
    pub two_bosses: bool,
}

/// The first week with today's points.
const POINTS_FROM: i64 = 4000;

/// Is it known that the middle fight of this week has one boss? (With two the points work differently.) A new season
/// goes in here once its weeks are known; alogs-meter's tests compare it with the weeks that are shipped.
pub fn one_boss_in_the_middle(week: i64) -> bool {
    matches!(week, 4000..=4002 | 5000..=5002)
}

/// The boss in the middle, of the weeks whose runs can lack the number of stars there were: aLogs writes it down since the
/// end of week 4000. Later weeks needn't go in here.
const MIDDLE: &[(i64, &str)] = &[
    (3000, "80000097"), (3001, "80000096"), (3002, "80000105"), (3003, "80000102"), (3005, "80000107"),
    (4000, "80000112"), (4001, "80000114"), (4002, "80000111"), (4003, "80000120"), (4004, "80000122"), (4005, "80000124"),
];

/// How many stars the fight had, where that wasn't written down: 15/30/15 (left/middle/right) before week 4000 and 20/40/20
/// since. In a week that isn't in the list only more stars than a side has can tell.
pub fn stars_there_were(week: Option<i64>, boss: Option<&str>, stars: Option<i64>) -> Option<i64> {
    let (week, stars) = (week?, stars?);
    let side = if week < POINTS_FROM { 15 } else { 20 };
    if stars > side {
        return Some(side * 2);
    }
    let middle = *MIDDLE.iter().find(|(w, _)| *w == week)?.1 == *boss?;
    Some(if middle { side * 2 } else { side })
}

impl Screen {
    /// One boss, in a week with today's points: only there it is known how points and stars go together.
    fn one_boss(&self) -> bool {
        let middle = |cap: i64, week: i64| cap == 40 && one_boss_in_the_middle(week);
        !self.two_bosses && self.star_cap.zip(self.week).is_some_and(|(cap, week)| week >= POINTS_FROM && (cap == 20 || middle(cap, week)))
    }

    /// The points, unless they can't be right: up to the last star each star is a thousand, so with stars missing the
    /// thousands are the stars. (A 1 read as a 7: 74,399 with 14 stars.)
    pub fn points(&self) -> Option<i64> {
        let short = self.stars.zip(self.star_cap).filter(|(stars, cap)| stars < cap && self.one_boss());
        self.score.filter(|p| short.is_none_or(|(stars, _)| p / 1000 == stars))
    }
}

/// Did the boss go down, by the game's own points? After the last star they rise with the health the boss still has, by
/// 125 a star at most, and only its end gives another 125 a star (bossrush_grade_data). None: they can't say.
pub fn down_by_points(s: &Screen) -> Option<bool> {
    let (stars, cap, score) = (s.stars?, s.star_cap?, s.score?);
    if stars != cap || !s.one_boss() {
        return None;
    }
    let over = score - cap * 1000;
    if over >= cap * 250 {
        Some(true)
    } else {
        (0..=cap * 125).contains(&over).then_some(false) // (nothing lies between: misread)
    }
}

/// A run as today's rules see it, whichever aLogs wrote it down: the stars there were, points that can't be right, and
/// whether an earlier run was a clear. The rest stays as it was written, and the file too.
pub fn by_todays_rules(mut run: Run) -> Run {
    if run.kind != crate::INTERLINK || run.from_site {
        return run;
    }
    let week = run.week.as_deref().and_then(|w| w.parse().ok());
    let cap = run.star_cap.or_else(|| stars_there_were(week, run.boss.id.as_deref(), run.stars).filter(|_| run.earlier));
    let s = Screen {
        cleared: run.result == Some(Outcome::Cleared),
        time_s: run.time_s,
        limit_s: run.time_s.filter(|t| run.why == Some(Why::Time) && *t > 0.0).unwrap_or(LIMIT_S).min(LIMIT_S),
        stars: run.stars,
        star_cap: cap,
        ended_by_leader: run.why == Some(Why::Leader),
        score: run.score,
        week,
        two_bosses: run.partner.is_some(),
    };
    let points = s.points();
    let false_clear = s.cleared && week.is_some_and(|w| w >= POINTS_FROM) && s.stars.zip(cap).is_some_and(|(stars, cap)| stars < cap);
    if run.earlier && run.why != Some(Why::NoResult) && (cap != run.star_cap || points != run.score || false_clear) {
        // (a clear was written down with nothing left of the boss: how much there was isn't known then)
        let left = run.left.filter(|_| !s.cleared);
        let (result, why) = by_screen(&s, left);
        run.left = if (result, why) == (Outcome::Cleared, None) { Some(0.0) } else { left };
        (run.result, run.why) = (Some(result), why);
    }
    (run.star_cap, run.score) = (cap, points);
    run
}
/// An Interlink fight's time.
const LIMIT_S: f64 = 180.0;

/// With this much of the boss's health left and no time on the clock, it didn't go down in the last second.
const SURELY_LEFT: f64 = 0.1;

/// How an Interlink run ended, by its result screen and the health left when the bar was last seen (None: not known).
/// A clear with a reason is one the leader ended: the stars are full from half the boss's health on, so it needn't
/// have gone down. Where the points say whether it did, they decide.
pub fn by_screen(s: &Screen, left: Option<f64>) -> (Outcome, Option<Why>) {
    match (down_by_points(s), s.time_s.filter(|t| *t > 0.0)) {
        (Some(true), _) => return (Outcome::Cleared, None),
        (Some(false), Some(time)) if time >= s.limit_s => return (Outcome::NotCleared, Some(Why::Time)),
        // (without a time it's open why it ended, and it's no clear either)
        (Some(false), time) if !s.ended_by_leader => {
            return if time.is_some() { (Outcome::NotCleared, Some(Why::Early)) } else { (Outcome::Unknown, Some(Why::Unclear)) };
        }
        _ => {}
    }
    // (since week 4000 only all of the stars are a clear, whatever an older aLogs wrote down)
    let short = s.week.is_some_and(|w| w >= POINTS_FROM) && s.stars.zip(s.star_cap).is_some_and(|(stars, cap)| stars < cap);
    if s.cleared && !short {
        return (Outcome::Cleared, s.ended_by_leader.then_some(Why::Leader));
    }
    let (Some(time), Some(stars), Some(cap)) = (s.time_s, s.stars, s.star_cap) else {
        return (Outcome::Unknown, Some(Why::Unclear));
    };
    if stars >= cap {
        // full stars and no time left on the clock (or a time that makes no sense): the boss may have gone down in the
        // last second, unless too much of it was left
        let time_out = time >= s.limit_s && left.is_some_and(|l| l >= SURELY_LEFT);
        return if time_out { (Outcome::NotCleared, Some(Why::Time)) } else { (Outcome::Unknown, Some(Why::Unclear)) };
    }
    let why = if time >= s.limit_s {
        Why::Time
    } else if s.ended_by_leader {
        Why::Leader
    } else {
        Why::Early
    };
    (Outcome::NotCleared, Some(why))
}

/// A Pathfinder Challenge (a duel with an NPC) as far as it is known: at its start, and again at its end.
#[derive(Clone, Debug, Default)]
pub struct Duel {
    /// Its id in the record: another for every fight, a Retry's too.
    pub id: String,
    pub at: f64,
    /// The game's number of the challenge and the challenger's name.
    pub npc: Boss,
    pub version: Option<i64>,
    /// The challenger's level as shown.
    pub level: Option<i64>,
    /// The player's own Aniimo, in order.
    pub team: Vec<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DuelResult {
    Won,
    Lost,
    TimedOut,
    Left,
    Unknown,
}

#[derive(Clone, Debug)]
pub struct DuelEnd {
    pub at: f64,
    pub result: DuelResult,
    /// The game's own whole seconds. A won fight only.
    pub time_s: Option<f64>,
    pub own_time_s: Option<f64>,
    pub paused_s: Option<f64>,
    /// aLogs saw all of it.
    pub watched: bool,
    pub picture: Option<String>,
}

#[derive(Debug)]
struct Attempt {
    run: Run,
    limit_s: f64,
    /// The fight the meter follows, or followed last: an attempt can be made of several (a bar lost and found again).
    fight: String,
    fight_at: f64,
    /// That fight's own boss: a title read anew can say another than the attempt began with.
    boss: Boss,
    partner: Option<Boss>,
    boss_level: i64,
    following: bool,
    second: bool,
    /// How that fight ended.
    end: Option<FightEnd>,
    /// The boss was hit in one of its fights before this one.
    hit_before: bool,
}

#[derive(Debug)]
struct SimRun {
    run: Run,
    /// The counter showed a lower level that can be this run's own, misread. The run that began then, if it wasn't: the
    /// next level tells.
    doubt: Option<Run>,
    /// aLogs has watched the game since the last level it saw.
    watched: bool,
}

#[derive(Debug)]
struct Decided {
    run: Run,
    fight: String,
    /// The boss's health as its bar was last seen, whatever the result says of it.
    bar: Option<f64>,
}

/// The runs going on now, of one character.
#[derive(Debug, Default)]
pub struct Tracker {
    interlink: Option<Attempt>,
    /// The attempt that ended last and its last fight: later looks at its screens can still add to it or correct it.
    decided: Option<Decided>,
    sim: Option<SimRun>,
    /// The Holo Battle Sim run that ended last.
    sim_done: Option<Run>,
    /// The Pathfinder Challenge going on, or ended last: a later look can still correct it.
    duel: Option<Run>,
    /// The last `tick`.
    ticked: Option<f64>,
}

impl Tracker {
    /// What the record holds unfinished as aLogs begins to watch: the Holo Battle Sim run that may go on, and the runs
    /// now settled, since aLogs was closed or crashed in them. (When they ended isn't known, so it isn't said.)
    pub fn left_open(runs: &[Run]) -> (Option<Run>, Vec<Run>) {
        let mut sim: Option<Run> = None;
        let mut out = vec![];
        for r in runs.iter().filter(|r| r.result.is_none()) {
            // only one Holo Battle Sim run exists in the game: an older one still open was replaced unseen
            let cut_off = if r.kind == SIM { sim.replace(r.clone()) } else { Some(r.clone()) };
            out.extend(cut_off.map(unseen));
        }
        (sim, out)
    }

    /// Goes on with the Holo Battle Sim run `left_open` gave. The file can come later than the first level: a run begun
    /// here meanwhile that can only be that one becomes one with it, and the id that is left over comes back, to be taken
    /// out of the record.
    pub fn resume_sim(&mut self, mut run: Run) -> (Vec<Run>, Option<String>) {
        if let Some(s) = self.sim.as_mut() {
            let (kept, level) = (run.level.unwrap_or_default(), s.run.level.unwrap_or_default());
            // (left on its first level it is taken for the same, as in `sim_level`)
            if (s.run.start_not_seen || kept.n == 1) && follows(kept, level) && same_training(&run, &s.run) {
                run.level = Some(level);
                let begun = replace(&mut s.run, run);
                let id = begun.id.clone();
                name_training(&mut s.run, begun);
                return (vec![s.run.clone()], Some(id));
            }
        }
        // it ended meanwhile, or only its closing screen was seen (its pictures go by that one's id)
        let went_on = |l| follows(run.level.unwrap_or_default(), l);
        let same_run = |d: &&mut Run| d.start_not_seen && d.level.is_none_or(went_on) && same_training(&run, d);
        if let Some(d) = self.sim_done.as_mut().filter(|_| self.sim.is_none()).filter(same_run) {
            let cleared = d.result == Some(Outcome::Cleared);
            (d.at, d.start_not_seen) = (run.at, run.start_not_seen);
            d.level = d.level.or(run.level.map(|l| if cleared { Level { n: l.of, ..l } } else { l }));
            let (id, screen) = (run.id.clone(), d.clone());
            name_training(d, run);
            name_training(d, screen); // (what the screen said counts)
            return (vec![d.clone()], Some(id));
        }
        if self.sim.is_some() || self.sim_done.is_some() {
            return (vec![unseen(run)], None); // (another was seen before the file was read)
        }
        self.sim = Some(SimRun { run, doubt: None, watched: false });
        (vec![], None)
    }

    // ---- Interlink ----

    pub fn fight_started(&mut self, f: FightStart) -> Vec<Run> {
        let mut out = vec![];
        if let Some(a) = self.interlink.as_mut() {
            let end = a.end.as_ref().map_or(f.at, |e| e.at);
            if f.at - end <= SAME_ATTEMPT_S && f.at - a.run.at <= a.limit_s + SPARE_S {
                a.hit_before |= a.end.take().is_some_and(|e| e.hit);
                a.following = true;
                a.fight = f.id;
                a.fight_at = f.at;
                a.second = f.second;
                if !f.second {
                    (a.boss, a.partner, a.boss_level) = (f.boss, f.partner, f.boss_level);
                }
                return out;
            }
            out.extend(self.give_up_waiting(f.at));
        }
        let mut run = Run::new(f.id.clone(), INTERLINK, f.at);
        run.boss = f.boss.clone();
        run.partner = f.partner.clone();
        run.boss_level = Some(f.boss_level);
        run.week = f.week;
        out.push(run.clone());
        self.interlink = Some(Attempt {
            run,
            limit_s: f.limit_s,
            fight: f.id,
            fight_at: f.at,
            boss: f.boss,
            partner: f.partner,
            boss_level: f.boss_level,
            following: true,
            second: f.second,
            end: None,
            hit_before: false,
        });
        out
    }

    /// The meter stopped following the fight; whether the run is over isn't known yet. When the bar had come back full
    /// after the boss had been hit, this was a new attempt and the earlier one ended unseen. An attempt in which
    /// nobody hit the boss isn't one: its id comes back, to be taken out of the record.
    pub fn fight_ended(&mut self, e: FightEnd) -> (Vec<Run>, Option<String>) {
        let Some(a) = self.interlink.as_mut().filter(|a| a.following) else { return (vec![], None) };
        a.following = false;
        let mut out = vec![];
        if e.hit && e.from_top && !a.second && a.hit_before {
            let mut run = Run::new(a.fight.clone(), INTERLINK, a.fight_at);
            run.week = a.run.week.clone();
            let mut old = replace(&mut a.run, run);
            old.end(a.fight_at, Outcome::Unknown, Some(Why::NoResult));
            out.push(old);
            a.hit_before = false;
        }
        if !e.hit && !a.hit_before {
            let id = a.run.id.clone();
            self.interlink = None;
            return (out, Some(id));
        }
        (a.run.boss, a.run.partner, a.run.boss_level) = (a.boss.clone(), a.partner.clone(), Some(a.boss_level));
        if e.hit {
            let run = &mut a.run;
            // (from the attempt's own start: the fight can be its second half)
            let time = if a.hit_before { e.time_s + (a.fight_at - run.at) } else { e.time_s };
            run.time_s = Some(time.round());
            run.damage = Some(e.damage);
            run.team_dps = (time > 1.0).then(|| (e.damage as f64 / time).round() as i64);
            run.left = Some(e.left.clamp(0.0, 1.0));
            run.start_not_seen = !e.from_top && !a.hit_before && !a.second;
        }
        a.end = Some(e);
        out.push(a.run.clone());
        (out, None)
    }

    /// The screens after the fight, on each read of them: the result screen (`screen`), and what else they and the
    /// meter say (`facts`). `fight` is the fight they belong to.
    pub fn screens_read(&mut self, fight: &str, at: f64, screen: Option<&Screen>, facts: impl FnOnce(&mut Run)) -> Vec<Run> {
        if let Some(a) = self.interlink.take_if(|a| !a.following && a.fight == fight) {
            self.decided = Some(Decided { bar: a.run.left, run: a.run, fight: a.fight });
        }
        let Some(Decided { run, bar, .. }) = self.decided.as_mut().filter(|d| d.fight == fight) else { return vec![] };
        let before = run.clone();
        run.left = *bar;
        facts(run);
        *bar = run.left;
        match screen {
            Some(s) => {
                // a look caught in the screen's fade says less than the ones before it, and of a screen that came back
                // later the first look stands alone: a clear read before stays one
                let anew = before.ended.is_some_and(|e| at - e >= READ_ANEW_S);
                let known = matches!(before.result, Some(Outcome::Cleared | Outcome::NotCleared)) && !matches!(before.why, Some(Why::Left));
                // (points this look didn't read: those of the look before)
                let (mut result, mut why) = by_screen(&Screen { score: s.score.or(run.score), ..s.clone() }, run.left);
                // (a look that read all of it, right after the first one, corrects it also to "unknown")
                let less = anew || s.time_s.is_none() || s.stars.is_none() || s.star_cap.is_none();
                if known && (result == Outcome::Unknown && less || anew && result == Outcome::NotCleared && before.result == Some(Outcome::Cleared)) {
                    (result, why) = (before.result.expect("known"), before.why);
                    (run.time_s, run.stars, run.star_cap, run.score) = (before.time_s, before.stars, before.star_cap, before.score);
                }
                run.end(before.ended.unwrap_or(at), result, why);
            }
            // its Battle Data without a result screen
            None if run.result.is_none() => run.end(at, Outcome::Unknown, Some(Why::NoResult)),
            None => {}
        }
        if (run.result, run.why) == (Some(Outcome::Cleared), None) {
            run.left = Some(0.0);
        }
        if *run == before { vec![] } else { vec![run.clone()] }
    }

    /// The game went to another area. `by_leader`: the game said that the leader had ended the fight. How many stars it
    /// had by then wasn't seen, so it isn't known whether that was a clear.
    pub fn area_left(&mut self, now: f64, by_leader: bool) -> Vec<Run> {
        let Some(a) = self.interlink.take_if(|a| !a.following) else { return vec![] };
        let mut run = a.run;
        let open = a.end.as_ref().is_some_and(|e| {
            let gone = now - e.bar_seen;
            let pace = (1.0 - e.left) / e.time_s.max(1.0);
            !by_leader && !e.ending && gone <= UNSEEN_S && e.left >= NEARLY_DOWN.max(PACE * pace * gone)
        });
        if open {
            run.end(now, Outcome::NotCleared, Some(Why::Left));
        } else {
            run.end(now, Outcome::Unknown, Some(Why::NoResult));
        }
        // (its result screen, read in the background, can still come a moment later)
        self.decided = Some(Decided { bar: run.left, run: run.clone(), fight: a.fight });
        vec![run]
    }

    /// Once a second: an attempt whose result screen never came, and whether aLogs was there all the time.
    pub fn tick(&mut self, now: f64) -> Vec<Run> {
        if self.ticked.replace(now).is_some_and(|t| now - t > GAP_S) {
            self.sim_unseen();
        }
        let late = self.interlink.as_ref().is_some_and(|a| !a.following && a.end.as_ref().is_some_and(|e| now - e.at > RESULT_WAIT_S));
        if late { self.give_up_waiting(now) } else { vec![] }
    }

    fn give_up_waiting(&mut self, now: f64) -> Vec<Run> {
        let Some(a) = self.interlink.take() else { return vec![] };
        let mut run = a.run;
        run.end(a.end.map_or(now, |e| e.at), Outcome::Unknown, Some(Why::NoResult));
        vec![run]
    }

    /// aLogs stops watching: it or the meter is closed or switched off, or another character signed in.
    pub fn stop_watching(&mut self, now: f64) -> Vec<Run> {
        [INTERLINK, PATHFINDER, SIM].iter().flat_map(|k| self.stop_kind(k, now)).collect()
    }

    /// The player switched a kind off: also a Holo Battle Sim run that could go on ends for the record.
    pub fn switched_off(&mut self, kind: &str, now: f64) -> Vec<Run> {
        let sim = if kind == SIM { self.sim.take().map(|s| s.run) } else { None };
        let ended = sim.map(|mut run| {
            run.end(now, Outcome::Unknown, Some(Why::NotWatching));
            run
        });
        ended.into_iter().chain(self.stop_kind(kind, now)).collect()
    }

    /// The same for one kind.
    pub fn stop_kind(&mut self, kind: &str, now: f64) -> Vec<Run> {
        let cut_off = match kind {
            INTERLINK => {
                self.decided = None;
                self.interlink.take().map(|a| a.run)
            }
            PATHFINDER => self.duel.take().filter(|r| r.result.is_none()),
            SIM => {
                self.sim_done = None;
                self.sim_unseen();
                None
            }
            _ => None,
        };
        cut_off
            .map(|mut run| {
                run.end(now, Outcome::Unknown, Some(Why::NotWatching));
                run
            })
            .into_iter()
            .collect()
    }

    /// The Holo Battle Sim run may go on later, or be replaced, with nobody watching.
    fn sim_unseen(&mut self) {
        if let Some(s) = self.sim.as_mut() {
            s.watched = false;
        }
    }

    // ---- Holo Battle Sim ----

    /// The level counter shows a level it didn't show before (or shows it again after the run was left for a while).
    pub fn sim_level(&mut self, id: &str, at: f64, level: Level, facts: impl FnOnce(&mut Run)) -> Vec<Run> {
        let mut out = vec![];
        let mut run = Run::new(id.to_string(), SIM, at);
        run.level = Some(level);
        run.start_not_seen = level.n != 1;
        facts(&mut run);
        if let Some(s) = self.sim.as_mut() {
            let kept = s.run.level.unwrap_or_default();
            // Going on, unless the counter started over or can't follow the last level, or it is another training. A
            // run left on its first level and the same training begun anew look alike: they are taken for one.
            if follows(kept, level) && same_training(&s.run, &run) {
                s.watched = true;
                s.doubt = None;
                let before = s.run.clone();
                s.run.level = Some(level);
                name_training(&mut s.run, run);
                if s.run != before {
                    out.push(s.run.clone());
                }
                return out;
            }
            // still lower, and further on than the last time: another run began when the counter first went back
            if let Some(mut begun) = s.doubt.take_if(|d| d.level.is_some_and(|l| l.of == level.of && l.n < level.n) && same_training(d, &run)) {
                begun.level = Some(level);
                return self.begin_sim(begun);
            }
            // (Training Details read just before the first level: that is a new run and no misread)
            let misread = kept.of == level.of && kept.n >= TWO_DIGITS && level.n < kept.n && (kept.n - TWO_DIGITS..=kept.of - TWO_DIGITS).contains(&level.n);
            if misread && run.boss.name.is_none() {
                if s.doubt.as_ref().is_none_or(|d| d.level != Some(level)) {
                    s.doubt = Some(run);
                }
                return out;
            }
        }
        self.begin_sim(run)
    }

    /// Another run begins; the one before it is over.
    fn begin_sim(&mut self, run: Run) -> Vec<Run> {
        let mut out = vec![];
        if let Some(old) = self.sim.take() {
            let mut gone = old.run;
            let last = gone.level.unwrap_or_default();
            // (on its last level but one, that level's counter and the Victory could both have been missed)
            if !run.start_not_seen && old.watched && last.n + 1 < last.of {
                gone.end(run.at, Outcome::NotCleared, Some(Why::GivenUp));
            } else {
                gone.end(run.at, Outcome::Unknown, Some(if old.watched { Why::NoResult } else { Why::NotWatching }));
            }
            out.push(gone);
        }
        out.push(run.clone());
        self.sim = Some(SimRun { run, doubt: None, watched: true });
        self.sim_done = None;
        out
    }

    /// The run's closing screen: its Victory, or the one without. The same screen looked at again is the same run, and
    /// a run whose levels weren't seen is one all the same.
    pub fn sim_over(&mut self, id: &str, at: f64, won: bool, time_s: f64, facts: impl FnOnce(&mut Run)) -> Vec<Run> {
        let mut screen = Run { start_not_seen: true, ..Run::new(id.to_string(), SIM, at) };
        facts(&mut screen);
        // (a misread level is read again right within a second or two: still there at a closing screen without a Victory,
        // it was the first level of another run)
        let begun = self.sim.as_mut().filter(|_| !won).and_then(|s| s.doubt.take());
        let mut out = begun.map(|run| self.begin_sim(run)).unwrap_or_default();
        let again = self.sim.is_none() && self.sim_done.as_ref().is_some_and(|r| r.time_s == Some(time_s) && same_training(r, &screen));
        let mut run = if again {
            self.sim_done.take().expect("a run")
        } else {
            match self.sim.take() {
                Some(s) if s.watched || same_training(&s.run, &screen) => s.run,
                other => {
                    // the run left open was another training's: replaced unseen
                    out.extend(other.map(|s| unseen(s.run)));
                    screen.clone()
                }
            }
        };
        let before = run.clone();
        name_training(&mut run, screen);
        run.time_s = Some(time_s);
        let ended = before.ended.unwrap_or(at);
        if won {
            if let Some(l) = run.level.as_mut() {
                l.n = l.of;
            }
            run.end(ended, Outcome::Cleared, None);
        } else if before.result != Some(Outcome::Cleared) {
            run.end(ended, Outcome::NotCleared, Some(Why::Settled));
        }
        self.sim_done = Some(run.clone());
        if run != before {
            out.push(run);
        }
        out
    }

    /// More about the Holo Battle Sim run that ended last (its team is named after the screen).
    pub fn sim_more(&mut self, facts: impl FnOnce(&mut Run)) -> Vec<Run> {
        let Some(run) = self.sim_done.as_mut() else { return vec![] };
        let before = run.clone();
        facts(run);
        if *run == before { vec![] } else { vec![run.clone()] }
    }

    /// The run a fight's screens belong to, once that fight is over.
    pub fn run_of_fight(&self, fight: &str) -> Option<&Run> {
        self.decided.as_ref().filter(|d| d.fight == fight).map(|d| &d.run)
    }

    /// The Holo Battle Sim run that ended last.
    pub fn last_sim(&self) -> Option<&Run> {
        self.sim_done.as_ref()
    }

    // ---- Pathfinder Challenges ----

    /// A duel began. Each is an attempt of its own, a Retry too.
    pub fn duel_started(&mut self, d: Duel) -> Vec<Run> {
        if self.duel.as_ref().is_some_and(|r| r.id == d.id) {
            return vec![];
        }
        let mut out = vec![];
        if let Some(mut old) = self.duel.take().filter(|r| r.result.is_none()) {
            old.end(d.at, Outcome::Unknown, Some(Why::NoResult));
            out.push(old);
        }
        let mut run = Run::new(d.id.clone(), PATHFINDER, d.at);
        duel_facts(&mut run, d);
        out.push(run.clone());
        self.duel = Some(run);
        out
    }

    /// How it ended, or more about that than before. One whose start this record wasn't told of isn't taken: it may
    /// have been another character's.
    pub fn duel_over(&mut self, d: Duel, e: DuelEnd) -> Vec<Run> {
        let Some(run) = self.duel.as_mut().filter(|r| r.id == d.id) else { return vec![] };
        let before = run.clone();
        duel_facts(run, d);
        run.start_not_seen |= !e.watched;
        run.time_s = e.time_s.filter(|_| e.result == DuelResult::Won);
        run.own_time_s = e.own_time_s;
        run.paused_s = e.paused_s;
        run.picture = e.picture.or(run.picture.take());
        let (result, why) = match e.result {
            DuelResult::Won => (Outcome::Cleared, None),
            DuelResult::Lost => (Outcome::NotCleared, Some(Why::Lost)),
            DuelResult::TimedOut => (Outcome::NotCleared, Some(Why::Time)),
            DuelResult::Left => (Outcome::NotCleared, Some(Why::Left)),
            DuelResult::Unknown => (Outcome::Unknown, Some(Why::NoResult)),
        };
        run.end(e.at, result, why);
        if *run == before { vec![] } else { vec![run.clone()] }
    }
}

/// A run that was cut off, or replaced, while aLogs wasn't watching.
fn unseen(mut run: Run) -> Run {
    run.result = Some(Outcome::Unknown);
    run.why = Some(Why::NotWatching);
    run
}

/// Can a run that was on level `kept` be the one whose counter shows `level`?
fn follows(kept: Level, level: Level) -> bool {
    kept.of == level.of && level.n >= kept.n
}

/// Nothing says that these are two trainings.
fn same_training(a: &Run, b: &Run) -> bool {
    fn differ(a: &Option<String>, b: &Option<String>) -> bool {
        a.is_some() && b.is_some() && a != b
    }
    !differ(&a.boss.name, &b.boss.name) && !differ(&a.difficulty, &b.difficulty)
}

fn name_training(run: &mut Run, from: Run) {
    run.boss.name = from.boss.name.or(run.boss.name.take());
    run.difficulty = from.difficulty.or(run.difficulty.take());
}

/// What isn't known (yet) leaves what is.
fn duel_facts(run: &mut Run, d: Duel) {
    run.boss.id = d.npc.id.or(run.boss.id.take());
    run.boss.name = d.npc.name.or(run.boss.name.take());
    run.version = d.version.or(run.version);
    run.boss_level = d.level.or(run.boss_level);
    if !d.team.is_empty() {
        run.team = d.team;
    }
}
