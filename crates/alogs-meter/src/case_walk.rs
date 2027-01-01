//! The walk through Operation: Egg Heist's Display Case: the game's menu > the screen's first page > the case, season by season.
//! The case says how many points its treasures make: 0, and nothing is there. Otherwise one of them is opened, and in the list
//! beside its details every one that is there is chosen once, for its name. The season is whole when they make these points.
//! Here is only what to do next, told by what a picture of the game shows: nothing in here touches the game.

use std::collections::{BTreeMap, BTreeSet};

/// What is seen counts once it stood so long, and in so many pictures.
const STOOD_S: f64 = 0.06;
const STOOD: usize = 3;
/// The points are counted up when the case opens.
const POINTS_S: f64 = 0.35;
/// The same thing is done again after so long without an answer, and so often at most.
const AGAIN_S: f64 = 1.5;
const TRIES: usize = 6;
/// Nothing of it is in sight: so long it may be on its way; so long the case takes at most to be built; and so long Esc may take,
/// which closes what is open or brings up the game's menu. So often at most.
const START_S: f64 = 0.3;
/// Once one of its pages was there, what can't be told for a moment is mostly still one of them.
const AWAY_S: f64 = 2.0;
const COME_S: f64 = 7.0;
const ESCAPE_S: f64 = 1.5;
const ESCAPES: usize = 9;
/// A click on a treasure brings up its details by then, or nothing was there.
const OPENS_S: f64 = 1.3;
/// All the places are tried so often.
const ROUNDS: usize = 2;
/// Points that can't be read get so long.
const UNREAD_S: f64 = 3.0;
/// A name that can't be told: so often it is chosen.
const NAMES: usize = 5;
/// A turn of the wheel takes so long; and the list is brought to its upper end by so many of them.
const TURN_S: f64 = 0.9;
const UP: usize = 2;
/// With each turn down at least so many of the list's treasures go by.
const PASSED: usize = 2;
/// Nobody's case takes so long.
const LIMIT_S: f64 = 240.0;

/// What a picture shows.
#[derive(Clone, Debug, PartialEq)]
pub enum Up {
    /// The world, a page that isn't one of these, or one that is just coming.
    Nothing,
    /// The game's menu (Esc).
    Menu,
    /// The screen's first page.
    Heist,
    Case { season: usize, points: Option<i64> },
    /// The treasures in the list that are there, and how far down; and the chosen one, if it is there: season, place, which of
    /// its names.
    Details { here: Vec<(usize, i64)>, chosen: Option<(usize, usize, usize)> },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stop {
    Done,
    /// The screen didn't come.
    Lost,
    Stuck,
    TimeUp,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Act {
    Wait,
    /// What in the game's menu leads there.
    Menu,
    /// What on the first page leads to the case.
    Case,
    /// The sign of a season.
    Season(usize),
    /// A treasure in the case: the one that is most likely there, the next one, ...
    Open(usize),
    /// Where nothing is: it closes what a click may have brought up over the case.
    Aside,
    /// A treasure in the list, so far down.
    Entry(i64),
    /// Over the list, in notches: below 0 is down.
    Wheel(i32),
    Escape,
    End(Stop),
}

/// What an act is for: the same one is made again only after a while, and not for ever.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum For {
    Menu,
    Case,
    Season(usize),
    Entry(usize),
    Back,
}

/// What was read of a season.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Read {
    pub points: Option<i64>,
    /// The places that are taken, and by which of their treasures.
    pub has: BTreeMap<usize, usize>,
    /// Taken, but the name couldn't be told.
    pub unsure: BTreeSet<usize>,
    /// Something more is there by the points.
    pub more: bool,
    done: bool,
}

pub struct Walk {
    began: f64,
    /// What each place of each season counts.
    worth: Vec<Vec<i64>>,
    pub read: Vec<Read>,
    /// The season whose case is open.
    season: Option<usize>,
    /// So many treasures of it were clicked without an answer; since when the last one is waited for; and one was just clicked aside.
    opened: usize,
    opening: Option<f64>,
    /// So many turns of the wheel were made in the list, and when the last one.
    turns: usize,
    turned: f64,
    last: Option<(Up, f64, usize)>,
    doing: Option<(For, f64, usize)>,
    nothing: Option<(f64, usize)>,
    escapes: usize,
    escaped: bool,
    /// One of its pages was there.
    was_up: bool,
    /// For the log.
    pub repeated: usize,
}

impl Walk {
    pub fn new(worth: Vec<Vec<i64>>, now: f64) -> Walk {
        Walk { began: now, read: vec![Read::default(); worth.len()], worth, season: None, opened: 0, opening: None, turns: 0, turned: now, last: None, doing: None, nothing: None, escapes: 0, escaped: false, was_up: false, repeated: 0 }
    }

    pub fn past(&self) -> usize {
        self.read.iter().map(|r| r.has.len()).sum()
    }

    /// The season whose list is in the details.
    pub fn season(&self) -> Option<usize> {
        self.season
    }

    fn stands(&mut self, up: &Up, now: f64) -> f64 {
        match &mut self.last {
            Some((was, since, looks)) if was == up => {
                *looks += 1;
                if *looks >= STOOD { now - *since } else { 0.0 }
            }
            _ => {
                self.last = Some((up.clone(), now, 1));
                0.0
            }
        }
    }

    /// Done once, and again only when nothing comes of it.
    fn act(&mut self, what: For, act: Act, now: f64) -> Act {
        let tries = match self.doing {
            Some((w, at, _)) if w == what && now - at < AGAIN_S => return Act::Wait,
            Some((w, _, n)) if w == what => n + 1,
            _ => 1,
        };
        if tries > TRIES {
            return Act::End(Stop::Stuck);
        }
        self.repeated += usize::from(tries > 1);
        self.doing = Some((what, now, tries));
        act
    }

    /// What was asked for last is done only now: clicks and the wheel take their time.
    pub fn made(&mut self, now: f64) {
        self.turned = now;
        if let Some(d) = &mut self.doing {
            d.1 = now;
        }
        if let Some(o) = &mut self.opening {
            *o = now;
        }
    }

    /// The last click was made before, and nothing came of it.
    pub fn repeats(&self) -> bool {
        self.doing.is_some_and(|d| d.2 > 1)
    }

    pub fn step(&mut self, up: &Up, now: f64) -> Act {
        if now - self.began > LIMIT_S {
            return Act::End(Stop::TimeUp);
        }
        let stood = self.stands(up, now);
        if *up != Up::Nothing {
            (self.nothing, self.escaped, self.was_up) = (None, false, *up != Up::Menu);
            if *up != Up::Menu {
                self.escapes = 0;
            }
        }
        match up {
            Up::Nothing => self.call(now),
            _ if stood < STOOD_S => Act::Wait,
            Up::Menu => self.act(For::Menu, Act::Menu, now),
            Up::Heist => self.act(For::Case, Act::Case, now),
            Up::Case { season, points } => self.case(*season, *points, stood, now),
            Up::Details { here, chosen } => self.details(here, *chosen, now),
        }
    }

    /// Nothing of it is up, nor the menu: Esc closes what is open, or brings the menu.
    fn call(&mut self, now: f64) -> Act {
        let (since, looks) = self.nothing.unwrap_or((now, 0));
        self.nothing = Some((since, looks + 1));
        let wait = if self.escaped { ESCAPE_S } else if self.doing.is_some() { COME_S } else if self.was_up { AWAY_S } else { START_S };
        if looks + 1 < STOOD || now - since < wait {
            return Act::Wait;
        }
        if self.escapes >= ESCAPES {
            return Act::End(Stop::Lost);
        }
        (self.nothing, self.doing, self.opening, self.escaped, self.was_up, self.escapes) = (Some((now, 0)), None, None, true, false, self.escapes + 1);
        Act::Escape
    }

    fn case(&mut self, season: usize, points: Option<i64>, stood: f64, now: f64) -> Act {
        if self.season != Some(season) {
            (self.season, self.opened, self.opening, self.turns) = (Some(season), 0, None, 0);
        }
        if stood < if points.is_some() { POINTS_S } else { UNREAD_S } {
            return Act::Wait;
        }
        let r = &mut self.read[season];
        r.points = points.or(r.points);
        self.settle(season);
        if self.read[season].done {
            return match self.read.iter().position(|r| !r.done) {
                Some(next) => self.act(For::Season(next), Act::Season(next), now),
                None => Act::End(Stop::Done),
            };
        }
        self.doing = None;
        match self.opening {
            Some(since) if now - since < OPENS_S => Act::Wait,
            // nothing was there, or the game asks what to put there: aside, and the next one
            Some(_) => {
                (self.opening, self.opened) = (None, self.opened + 1);
                if self.opened >= ROUNDS * self.worth[season].len() {
                    let r = &mut self.read[season];
                    (r.more, r.done) = (true, true);
                }
                Act::Aside
            }
            None if now - self.turned < 0.4 => Act::Wait,
            None => {
                self.opening = Some(now);
                Act::Open(self.opened)
            }
        }
    }

    /// Is a season whole by its points?
    fn settle(&mut self, season: usize) {
        let worth: i64 = self.read[season].has.keys().filter_map(|p| self.worth[season].get(*p)).sum();
        let r = &mut self.read[season];
        r.done |= r.points == Some(worth);
    }

    fn details(&mut self, here: &[(usize, i64)], chosen: Option<(usize, usize, usize)>, now: f64) -> Act {
        self.opening = None;
        if let Some((s, place, which)) = chosen
            && self.season.is_none_or(|open| open == s)
            && let Some(r) = self.read.get_mut(s)
        {
            self.season = Some(s);
            r.has.insert(place, which);
            r.unsure.remove(&place);
            self.settle(s);
        }
        let Some(season) = self.season else { return self.act(For::Back, Act::Escape, now) };
        if self.read[season].done {
            // (the page with the other season is behind this one)
            return if self.read.iter().all(|r| r.done) { Act::End(Stop::Done) } else { self.act(For::Back, Act::Escape, now) };
        }
        let r = &mut self.read[season];
        if let Some((place, y)) = here.iter().find(|(p, _)| !r.has.contains_key(p) && !r.unsure.contains(p)) {
            if matches!(self.doing, Some((For::Entry(p), at, n)) if p == *place && n >= NAMES && now - at >= AGAIN_S) {
                r.unsure.insert(*place);
                return Act::Wait;
            }
            return self.act(For::Entry(*place), Act::Entry(*y), now);
        }
        // nothing new in sight: to the list's upper end, and down from there
        if now - self.turned < TURN_S {
            return Act::Wait;
        }
        if self.turns >= UP + self.worth[season].len().div_ceil(PASSED) {
            (r.done, r.more) = (true, r.points.is_some() && r.unsure.is_empty());
            return Act::Wait;
        }
        (self.turns, self.turned, self.doing) = (self.turns + 1, now, None);
        Act::Wheel(if self.turns <= UP { 6 } else { -1 })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Numbers that look random and are the same in every run.
    struct Dice(u64);
    impl Dice {
        fn below(&mut self, n: u64) -> u64 {
            self.0 = self.0.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
            (self.0 >> 33) % n.max(1)
        }
        fn one_in(&mut self, n: u64) -> bool {
            n > 0 && self.below(n) == 0
        }
    }

    #[derive(Clone, Copy, Debug, PartialEq)]
    enum At {
        World,
        OtherPage,
        Menu,
        Heist,
        /// The case of a season. True: the game asks what to put into an empty place.
        Case(usize, bool),
        Details(usize, usize),
    }

    const WORTH: [&[i64]; 2] = [&[30, 20, 20, 20, 10, 10, 10, 30, 20, 20, 10], &[30, 10, 20, 20, 10, 10, 10]];

    struct Game {
        has: [BTreeMap<usize, usize>; 2],
        /// Empty places for which the player holds a treasure: a click on one brings up the question.
        holds: [BTreeSet<usize>; 2],
        /// Names that can't be read.
        blurred: BTreeSet<(usize, usize)>,
        at: At,
        to: Option<(At, f64)>,
        y: f64,
        goal: f64,
        slow: f64,
        notch: f64,
        blind: u64,
        /// The places as they seem to be taken, in this order.
        order: Vec<usize>,
        /// Something was put into the case, or taken out of it.
        touched: bool,
        dice: Dice,
    }

    impl Game {
        fn new(seed: u64) -> Game {
            let mut dice = Dice(seed * 7919 + 13);
            let share = [0, 10, 40, 80, 100][dice.below(5) as usize];
            let mut has: [BTreeMap<usize, usize>; 2] = Default::default();
            let mut holds: [BTreeSet<usize>; 2] = Default::default();
            for s in 0..2 {
                for p in 0..WORTH[s].len() {
                    if dice.below(100) < share {
                        has[s].insert(p, dice.below(3) as usize);
                    } else if dice.one_in(4) {
                        holds[s].insert(p);
                    }
                }
            }
            let blurred = if seed % 5 == 4 { has.iter().enumerate().flat_map(|(s, h)| h.keys().map(move |p| (s, *p))).filter(|_| dice.one_in(4)).collect() } else { BTreeSet::new() };
            let at = [At::World, At::World, At::OtherPage, At::Menu, At::Heist, At::Case(dice.below(2) as usize, false)][dice.below(6) as usize];
            let (slow, notch) = (0.05 + dice.below(60) as f64 / 100.0, [862.0, 512.0, 640.0][dice.below(3) as usize]);
            Game { has, holds, blurred, at, to: None, y: 0.0, goal: 0.0, slow, notch, blind: [0, 60, 20][dice.below(3) as usize], order: vec![], touched: false, dice }
        }

        /// The ones in full colour first, but for a blue one now and then.
        fn stand(&mut self, s: usize) {
            let n = WORTH[s].len();
            let mut all: Vec<(u64, usize)> = (0..n).map(|p| (if self.has[s].contains_key(&p) && !self.dice.one_in(6) { 0 } else { 1 + self.dice.below(50) }, p)).collect();
            all.sort_unstable();
            self.order = all.into_iter().map(|a| a.1).collect();
        }

        fn end(&self, s: usize) -> f64 {
            (WORTH[s].len() as f64 * 298.0 - 1789.0).max(0.0)
        }

        fn tick(&mut self, now: f64, dt: f64) {
            if let Some((to, when)) = self.to && now >= when {
                (self.at, self.to) = (to, None);
                if let At::Case(s, _) = to {
                    self.stand(s);
                }
            }
            self.y += (self.goal - self.y) * (dt * 9.0).min(1.0);
        }

        fn look(&mut self) -> Up {
            if self.to.is_some() || self.dice.one_in(self.blind * 3) {
                return Up::Nothing;
            }
            match self.at {
                At::World | At::OtherPage => Up::Nothing,
                At::Menu => Up::Menu,
                At::Heist => Up::Heist,
                At::Case(s, _) => Up::Case { season: s, points: if self.dice.one_in(self.blind) { None } else { Some(self.has[s].keys().map(|p| WORTH[s][*p]).sum()) } },
                At::Details(s, p) => {
                    let here = self.has[s].keys().map(|p| (*p, (377.0 + 298.0 * *p as f64 - self.y) as i64)).filter(|(_, y)| (330..1940).contains(y)).collect();
                    let chosen = self.has[s].get(&p).filter(|_| !self.blurred.contains(&(s, p))).map(|w| (s, p, *w));
                    Up::Details { here, chosen: if self.dice.one_in(self.blind) { None } else { chosen } }
                }
            }
        }

        fn act(&mut self, act: Act, now: f64) {
            if self.to.is_some() {
                return;
            }
            let (soon, build) = (now + self.slow, now + 1.0 + 5.0 * self.slow);
            match (act, self.at) {
                (Act::Escape, At::World) => self.to = Some((At::Menu, soon)),
                (Act::Escape, At::Details(s, _)) => self.to = Some((At::Case(s, false), soon)),
                (Act::Escape, At::Case(s, true)) | (Act::Aside | Act::Open(_) | Act::Season(_), At::Case(s, true)) => self.to = Some((At::Case(s, false), soon)),
                (Act::Escape, At::Case(..)) => self.to = Some((At::Heist, soon)),
                (Act::Escape, _) => self.to = Some((At::World, soon)),
                (Act::Menu, At::Menu) => self.to = Some((At::Heist, soon)),
                (Act::Case, At::Heist) => self.to = Some((At::Case(1, false), build)),
                (Act::Season(s), At::Case(open, false)) if s != open => self.to = Some((At::Case(s, false), build)),
                (Act::Open(n), At::Case(s, false)) => {
                    if self.order.is_empty() {
                        self.stand(s);
                    }
                    let p = self.order[n % self.order.len()];
                    if self.dice.one_in(5) {
                        // (the click went beside it)
                    } else if self.holds[s].contains(&p) {
                        self.at = At::Case(s, true);
                    } else {
                        let y = (298.0 * p as f64 - 700.0).clamp(0.0, self.end(s));
                        (self.y, self.goal) = (y, y);
                        self.to = Some((At::Details(s, p), soon));
                    }
                }
                (Act::Entry(y), At::Details(s, _)) => {
                    let p = ((y as f64 - 377.0 + self.y) / 298.0).round() as usize;
                    // (so shortly after another one it isn't taken)
                    if p < WORTH[s].len() && !self.dice.one_in(12) {
                        if !self.has[s].contains_key(&p) && self.holds[s].contains(&p) {
                            self.at = At::Case(s, true);
                        } else {
                            self.at = At::Details(s, p);
                        }
                    }
                }
                (Act::Wheel(n), At::Details(s, _)) => self.goal = (self.goal - f64::from(n) * self.notch).clamp(0.0, self.end(s)),
                _ => {}
            }
        }
    }

    fn walk(g: &mut Game) -> (Walk, Stop, f64) {
        let mut w = Walk::new(WORTH.iter().map(|s| s.to_vec()).collect(), 0.0);
        let mut now = 0.0;
        loop {
            let wait = if g.dice.one_in(40) { 80 + g.dice.below(300) } else { 30 + g.dice.below(40) };
            for _ in 0..wait.div_ceil(5) {
                now += 0.005;
                g.tick(now, 0.005);
            }
            let up = g.look();
            let act = w.step(&up, now);
            if std::env::var("TRACE").is_ok() && act != Act::Wait {
                println!("{now:.2} {up:?} -> {act:?}");
            }
            match act {
                Act::End(e) => return (w, e, now),
                Act::Wait => {}
                a => {
                    g.act(a, now);
                    w.made(now);
                }
            }
        }
    }

    #[test]
    fn every_players_case_is_read_and_nothing_in_it_is_touched() {
        let (mut slowest, mut all) = (0.0f64, 0.0);
        let games = if cfg!(debug_assertions) { 150 } else { 1500 };
        let only = std::env::var("TRACE").ok().and_then(|t| t.parse().ok());
        for seed in (0..games).filter(|s| only.is_none_or(|o: u64| o == *s)) {
            let mut g = Game::new(seed);
            let about = format!("game {seed}: at {:?}, {:.2} s a page, {} px a notch, blind {}, {} blurred", g.at, g.slow, g.notch, g.blind, g.blurred.len());
            let (w, end, took) = walk(&mut g);
            assert_eq!(end, Stop::Done, "{about} after {took:.0} s");
            for (s, r) in w.read.iter().enumerate() {
                let clear: BTreeMap<usize, usize> = g.has[s].iter().filter(|(p, _)| !g.blurred.contains(&(s, **p))).map(|(p, w)| (*p, *w)).collect();
                assert_eq!(r.has, clear, "{about}, season {}", s + 1);
                // (what can't be told is said so)
                assert_eq!(clear.len() < g.has[s].len(), !r.unsure.is_empty() || r.more, "{about}, season {}", s + 1);
            }
            assert!(!g.touched);
            slowest = slowest.max(took);
            all += took;
        }
        println!("the slowest took {slowest:.0} s, in the middle {:.0} s", all / games as f64);
        assert!(slowest < 120.0, "{slowest:.0} s");
    }
}
