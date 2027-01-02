//! The walk through Operation: Egg Heist's Display Case: the game's menu > the screen's first page > the case, season by season.
//! The case says how many points its treasures make: 0, and nothing is there. Otherwise one of them is opened, and in the list
//! beside its details every one that is there is chosen once, for its name. The season is whole when they make these points.
//! Here is only what to do next, told by what a picture of the game shows: nothing in here touches the game.
//!
//! The details say by their name whose they are, whatever was clicked: one look is enough there. And the list is turned only where
//! what is in sight doesn't make the points.

use crate::home_walk::LONGER;
use std::collections::{BTreeMap, BTreeSet};

/// Another page counts once so many pictures in a row show the same of it.
const STOOD: usize = 2;
/// The same thing is done again after so long without an answer, and so often at most. (A season's sign and a treasure in the list
/// answer at once, and a second click on them does nothing.)
const AGAIN_S: f64 = 0.8;
const SOON_AGAIN_S: f64 = 0.5;
const TRIES: usize = 10;
/// Nothing of it is in sight: so long it may be on its way; so long the case takes at most to be built; and so long Esc may take,
/// which closes what is open or brings up the game's menu. So often at most.
const START_S: f64 = 0.3;
/// Once one of its pages was there, what can't be told for a moment is mostly still one of them.
const AWAY_S: f64 = 2.0;
const COME_S: f64 = 7.0;
const ESCAPE_S: f64 = 1.3;
const ESCAPES: usize = 9;
/// The case hears a click on a treasure only so long after it is there, or after a click aside.
const HEARS_S: f64 = 0.1;
/// Such a click brings up the details by then, or nothing was there.
const OPENS_S: f64 = 0.7;
/// All the places are tried so often, and the list is gone through so often.
const ROUNDS: usize = 2;
/// Points that can't be read get so long.
const UNREAD_S: f64 = 1.0;
/// The details fade in for so long at most; the list is there a moment before the name.
const FADES_S: f64 = 0.3;
const NAME_S: f64 = 0.06;
/// A name that can't be told: so often it is chosen, and more often while another one's stays there.
const NAMES: usize = 4;
const UNMOVED: usize = 8;
/// After a turn of the wheel the list stands again by then. Before that it has to be seen that it moved (by so many px of a 4K
/// screen), and that it stands.
const TURN_S: f64 = 0.6;
const MOVED: f64 = 30.0;
const STANDS: f64 = 4.0;
/// Nobody's case takes so long.
const LIMIT_S: f64 = 240.0;

/// The list, in px of a 4K screen: the middle of its first treasure while it stands at its upper end, how far apart they are, and
/// between where one of them can be told.
const FIRST: f64 = 377.0;
const PITCH: f64 = 298.0;
const SIGHT: (f64, f64) = (331.0, 1944.0);
/// With so many at most, each of them is in sight at one end of the list or the other: the wheel goes all the way at once.
const TWO_ENDS: usize = 12;
const ALL_THE_WAY: i32 = 6;
/// One notch of the wheel moves the list by this at least.
const NOTCH: f64 = 512.0;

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
    Turn,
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

/// The list beside the details, since it is open.
#[derive(Clone, Debug)]
struct List {
    /// Since when it is there, or when the wheel was last turned over it.
    since: f64,
    /// How far it is moved up: as it was seen last, or as it should stand after a turn of the wheel.
    off: f64,
    /// Where it stood before the wheel was turned, and where the look before saw it.
    from: Option<f64>,
    before: Option<f64>,
    /// The wheel was turned; and it still moves too fast for a click.
    turning: bool,
    moves: bool,
    /// The places in sight that are taken, and all that were in sight.
    there: BTreeSet<usize>,
    seen: BTreeSet<usize>,
    /// What the look before said is chosen.
    chosen: Option<(usize, usize, usize)>,
}

impl List {
    fn new(now: f64) -> List {
        List { since: now, off: 0.0, from: None, before: None, turning: false, moves: false, there: BTreeSet::new(), seen: BTreeSet::new(), chosen: None }
    }

    /// How far down a place stands.
    fn y(&self, place: usize) -> f64 {
        FIRST + PITCH * place as f64 - self.off
    }
}

pub struct Walk {
    began: f64,
    /// What each place of each season counts.
    worth: Vec<Vec<i64>>,
    pub read: Vec<Read>,
    /// The season whose case is open.
    season: Option<usize>,
    /// So many treasures of it were clicked without an answer, and since when the last one is waited for.
    opened: usize,
    opening: Option<f64>,
    list: Option<List>,
    /// How often this season's list was turned, and gone through.
    turns: usize,
    rounds: usize,
    /// When the last thing was done.
    made: f64,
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
        Walk { began: now, read: vec![Read::default(); worth.len()], worth, season: None, opened: 0, opening: None, list: None, turns: 0, rounds: 0, made: now, last: None, doing: None, nothing: None, escapes: 0, escaped: false, was_up: false, repeated: 0 }
    }

    pub fn past(&self) -> usize {
        self.read.iter().map(|r| r.has.len()).sum()
    }

    /// The season whose list in the details has to be read. None: nothing more has to be known of it now.
    pub fn season(&self) -> Option<usize> {
        self.season.filter(|s| self.repeats() || self.list.as_ref().is_some_and(|l| l.moves) || self.next(*s).is_none())
    }

    /// The next treasure in the list whose name isn't known.
    fn next(&self, season: usize) -> Option<usize> {
        let r = &self.read[season];
        self.list.as_ref()?.there.iter().copied().find(|p| !r.has.contains_key(p) && !r.unsure.contains(p))
    }

    /// What is likely to be clicked after the click that was just made.
    pub fn ahead(&self) -> Option<Act> {
        let other = |open: usize| self.read.iter().enumerate().position(|(i, r)| !r.done && i != open).map(Act::Season);
        match self.doing?.0 {
            For::Menu => Some(Act::Case),
            // (the newest one's case is what opens)
            For::Case => other(self.read.len() - 1),
            For::Entry(place) => {
                let (season, list) = (self.season?, self.list.as_ref()?);
                let r = &self.read[season];
                let next = list.there.iter().find(|p| **p != place && !r.has.contains_key(p) && !r.unsure.contains(p));
                next.map(|p| Act::Entry(list.y(*p) as i64)).or_else(|| other(season))
            }
            _ => None,
        }
    }

    /// Since when it is the same, and in how many looks.
    fn stands(&mut self, up: &Up, now: f64) -> (f64, usize) {
        match &mut self.last {
            Some((was, since, looks)) if was == up => {
                *looks += 1;
                (now - *since, *looks)
            }
            _ => {
                self.last = Some((up.clone(), now, 1));
                (0.0, 1)
            }
        }
    }

    /// Done once, and again only when nothing comes of it.
    fn act(&mut self, what: For, act: Act, now: f64) -> Act {
        let again = if matches!(what, For::Season(_) | For::Entry(_)) { SOON_AGAIN_S } else { AGAIN_S };
        // (a page that has to be built can take longer on a slow PC; a name that isn't read stays so)
        let longer = |n: usize| if matches!(what, For::Entry(_)) { 1 } else { n.min(LONGER) } as f64;
        let tries = match self.doing {
            Some((w, at, n)) if w == what && now - at < again * longer(n) => return Act::Wait,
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
        self.made = now;
        if let Some(d) = &mut self.doing {
            d.1 = now;
            if let (For::Turn, Some(l)) = (d.0, &mut self.list) {
                l.since = now;
            }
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
        let (stood, looks) = self.stands(up, now);
        if *up != Up::Nothing {
            (self.nothing, self.escaped, self.was_up) = (None, false, *up != Up::Menu);
            if *up != Up::Menu {
                self.escapes = 0;
            }
        }
        match up {
            Up::Nothing => self.call(now),
            Up::Details { here, chosen } => self.details(here, *chosen, now),
            // (this season is read: its sign is all that has to be seen)
            Up::Case { season, .. } if self.read[*season].done => self.case(*season, None, stood, now),
            _ if looks < STOOD => Act::Wait,
            Up::Menu => self.act(For::Menu, Act::Menu, now),
            Up::Heist => self.act(For::Case, Act::Case, now),
            Up::Case { season, points } => self.case(*season, *points, stood, now),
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
        self.list = None;
        if self.season != Some(season) {
            (self.season, self.opened, self.opening, self.turns, self.rounds) = (Some(season), 0, None, 0, 0);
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
        // a click in the list hit what isn't there: the game asks what to put there
        if matches!(self.doing.take(), Some((For::Entry(_), ..))) {
            return Act::Aside;
        }
        if stood < if points.is_some() { HEARS_S } else { UNREAD_S } || now - self.made < HEARS_S {
            return Act::Wait;
        }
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
            None => {
                self.opening = Some(now);
                Act::Open(self.opened)
            }
        }
    }

    /// Is a season whole by its points?
    fn settle(&mut self, season: usize) {
        let r = &mut self.read[season];
        let worth: i64 = r.has.keys().chain(&r.unsure).filter_map(|p| self.worth[season].get(*p)).sum();
        r.done |= r.points == Some(worth);
    }

    fn details(&mut self, here: &[(usize, i64)], chosen: Option<(usize, usize, usize)>, now: f64) -> Act {
        self.opening = None;
        let list = self.list.get_or_insert_with(|| List::new(now));
        // (while it fades in, a name has to be told twice)
        let sure = now - list.since >= FADES_S || list.turning || list.chosen == chosen;
        list.chosen = chosen;
        if let Some((s, place, which)) = chosen
            && self.season.is_none_or(|open| open == s)
            && let Some(r) = self.read.get_mut(s)
        {
            if !sure {
                return Act::Wait;
            }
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
        let stands = self.list(here);
        if let Some(place) = self.next(season) {
            let Some(list) = &self.list else { return Act::Wait };
            if list.moves || chosen.is_none() && !list.turning && now - list.since < NAME_S {
                return Act::Wait;
            }
            if matches!(self.doing, Some((For::Entry(p), at, n)) if p == place && n >= if chosen.is_none() { NAMES } else { UNMOVED } && now - at >= SOON_AGAIN_S) {
                self.read[season].unsure.insert(place);
                self.settle(season);
                return Act::Wait;
            }
            return self.act(For::Entry(place), Act::Entry(list.y(place) as i64), now);
        }
        self.turn(season, stands, now)
    }

    /// Where the list stands, and what of it is there. Was it seen to have moved, and to stand again?
    fn list(&mut self, here: &[(usize, i64)]) -> bool {
        let (Some(list), Some((place, y))) = (&mut self.list, here.first()) else { return false };
        list.off = FIRST + PITCH * *place as f64 - *y as f64;
        let by = list.before.replace(list.off).map(|b| (list.off - b).abs());
        list.moves = list.turning && by.is_none_or(|by| by >= 2.0 * STANDS);
        list.there.extend(here.iter().map(|h| h.0));
        by.is_some_and(|by| by < STANDS) && list.from.is_some_and(|f| (list.off - f).abs() >= MOVED)
    }

    /// Nothing new is in sight, and the points say there is more: to where the list wasn't seen yet.
    fn turn(&mut self, season: usize, stands: bool, now: f64) -> Act {
        let rows = self.worth[season].len();
        let Some(list) = &mut self.list else { return Act::Wait };
        if !(stands || now - list.since >= if list.turning { TURN_S } else { FADES_S }) {
            return Act::Wait;
        }
        let sight: Vec<usize> = (0..rows).filter(|p| (SIGHT.0..=SIGHT.1).contains(&list.y(*p))).collect();
        list.seen.extend(sight);
        if list.seen.len() == rows {
            (self.rounds, list.seen) = (self.rounds + 1, BTreeSet::new());
        }
        let r = &mut self.read[season];
        if self.rounds >= if r.points.is_some() { ROUNDS } else { 1 } || self.turns >= ROUNDS * rows.div_ceil(2) {
            (r.done, r.more) = (true, r.points.is_some() && r.unsure.is_empty());
            return Act::Wait;
        }
        let end = (PITCH * rows as f64 - 1789.0).max(0.0);
        let unseen = (0..rows).find(|p| !list.seen.contains(p)).unwrap_or(0);
        let (by, off) = if list.y(unseen) < SIGHT.0 { (ALL_THE_WAY, 0.0) } else if rows <= TWO_ENDS { (-ALL_THE_WAY, end) } else { (-1, (list.off + NOTCH).min(end)) };
        (list.from, list.off, list.before, list.turning, list.since) = (list.before, off, None, true, now);
        list.there.clear();
        (self.turns, self.doing) = (self.turns + 1, Some((For::Turn, now, 1)));
        Act::Wheel(by)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::home_walk::SLOW_PC;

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
        /// With how many notches the list was turned last.
        fast: f64,
        blind: u64,
        /// So long the details fade in, and since when what is open is there.
        each: f64,
        since: f64,
        /// The place the pointer was sent to after the last click.
        waits: Option<Act>,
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
            let (slow, notch) = ((0.05 + dice.below(60) as f64 / 100.0) * if dice.one_in(8) { SLOW_PC } else { 1.0 }, [862.0, 512.0, 640.0][dice.below(3) as usize]);
            let each = [0.0, 0.15, 0.25][dice.below(3) as usize];
            Game { has, holds, blurred, at, to: None, y: 0.0, goal: 0.0, slow, notch, fast: 1.0, each, since: 0.0, waits: None, blind: [0, 60, 20][dice.below(3) as usize], order: vec![], touched: false, dice }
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
                (self.at, self.to, self.since) = (to, None, now);
                if let At::Case(s, _) = to {
                    self.stand(s);
                }
            }
            // (at one speed for each notch, and slower at the end)
            let fast = self.fast * self.notch * 1.7 * dt;
            self.y += ((self.goal - self.y) * (dt * 14.0).min(1.0)).clamp(-fast, fast);
        }

        fn look(&mut self, list: bool, now: f64) -> Up {
            if self.to.is_some() || self.dice.one_in(self.blind * 3) {
                return Up::Nothing;
            }
            match self.at {
                At::World | At::OtherPage => Up::Nothing,
                At::Menu => Up::Menu,
                At::Heist => Up::Heist,
                At::Case(s, _) => Up::Case { season: s, points: if self.dice.one_in(self.blind) { None } else { Some(self.has[s].keys().map(|p| WORTH[s][*p]).sum()) } },
                At::Details(s, p) => {
                    // (the list is told a moment before the name)
                    let there = if self.each == 0.0 { 1.0 } else { (now - self.since) / self.each };
                    if there < 0.6 {
                        return Up::Nothing;
                    }
                    let here = self.has[s].keys().map(|p| (*p, (377.0 + 298.0 * *p as f64 - self.y) as i64)).filter(|(_, y)| list && (331..1944).contains(y)).collect();
                    let chosen = self.has[s].get(&p).filter(|_| there >= 0.8 && !self.blurred.contains(&(s, p))).map(|w| (s, p, *w));
                    Up::Details { here, chosen: if self.dice.one_in(self.blind) { None } else { chosen } }
                }
            }
        }

        fn goes(&mut self, now: &mut f64, ms: u64) {
            for _ in 0..ms.div_ceil(5) {
                *now += 0.005;
                self.tick(*now, 0.005);
            }
        }

        fn act(&mut self, act: Act, now: f64) {
            if self.to.is_some() {
                return;
            }
            // (another season's case stays covered for a second at least; the details are only another view of the case)
            let (soon, view, build) = (now + self.slow, now + 0.03 + self.slow / 4.0, now + 1.3 + 2.0 * self.slow);
            match (act, self.at) {
                // (the game asks what to put there: nothing else may be clicked than where nothing is)
                (Act::Open(_) | Act::Season(_), At::Case(_, true)) => self.touched = true,
                (Act::Escape, At::World) => self.to = Some((At::Menu, soon)),
                (Act::Escape, At::Details(s, _)) => self.to = Some((At::Case(s, false), view)),
                (Act::Escape | Act::Aside, At::Case(s, true)) => self.at = At::Case(s, false),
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
                    if self.dice.one_in(5) || now - self.since < 0.06 {
                        // (the click went beside it, or the case didn't hear it yet)
                    } else if self.holds[s].contains(&p) {
                        self.at = At::Case(s, true);
                    } else {
                        let y = (298.0 * p as f64 - 700.0).clamp(0.0, self.end(s));
                        (self.y, self.goal) = (y, y);
                        self.to = Some((At::Details(s, p), view));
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
                (Act::Wheel(n), At::Details(s, _)) => (self.goal, self.fast) = ((self.y - f64::from(n) * self.notch).clamp(0.0, self.end(s)), f64::from(n.abs())),
                _ => {}
            }
        }
    }

    fn walk(g: &mut Game) -> (Walk, Stop, f64) {
        let mut w = Walk::new(WORTH.iter().map(|s| s.to_vec()).collect(), 0.0);
        let mut now = 0.0;
        loop {
            let wait = if g.dice.one_in(60) { 80 + g.dice.below(300) } else { 25 + g.dice.below(20) };
            g.goes(&mut now, wait);
            let up = g.look(w.season().is_some(), now);
            let act = w.step(&up, now);
            if std::env::var("TRACE").is_ok() && act != Act::Wait {
                println!("{now:.2} {up:?} -> {act:?}");
            }
            match act {
                Act::End(e) => return (w, e, now),
                Act::Wait => {}
                a => {
                    // (the pointer has to be there for a moment, and the button down)
                    let click = !matches!(a, Act::Escape | Act::Wheel(_));
                    let there = std::mem::take(&mut g.waits) == Some(a) && !w.repeats();
                    g.goes(&mut now, if !click { 5 } else if there { 25 } else { 65 });
                    g.act(a, now);
                    w.made(now);
                    g.waits = w.ahead();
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
        let middle = all / games as f64;
        println!("the slowest took {slowest:.1} s, on average {middle:.1} s");
        assert!(only.is_some() || slowest < 60.0 && middle < 9.5, "{slowest:.1} s, {middle:.1} s on average");
    }
}
