//! The walk through the game's Badges (badges.rs). Here is only what to do next, told by what a picture of the game shows: nothing in
//! here touches the game. Each of the five paths is opened, and its boxes are turned to, from the one that is open to the one end and
//! from there to the other. Which box lies there its own badges say, and so one look is enough where each of its places has one.

use crate::home_walk::LONGER;
use alogs_reader::badges::{Light, PATHS, Page, Seen};
use std::collections::{BTreeMap, BTreeSet};

/// What doesn't prove itself counts once it stood so long, and in so many pictures.
const STOOD_S: f64 = 0.06;
const STOOD: usize = 3;
/// The same thing is done again after so long without an answer, and so often at most. (A second Esc would open the menu again.)
const AGAIN_S: f64 = 0.5;
const CLOSE_S: f64 = 1.5;
const TRIES: usize = 8;
/// Nothing of it is in sight: so long it may be on its way, and so long the key's answer may take.
const START_S: f64 = 0.3;
/// The key is pressed so often, with Esc in between. (It does nothing over another open page.)
const CALLS: usize = 3;
const KEY_S: [f64; CALLS] = [2.0, 3.5, 5.0];
/// Esc closes what lies over the page: a badge that is new since the player's last visit is shown by itself first, one after the
/// other, and the page comes up for a moment in between. So long nothing is told of the page then, and so long Esc may take. So many
/// in a row at most; in the world it brings up the game's menu, which says that nothing was open.
const COVERED_S: f64 = 0.5;
const SHOW_S: f64 = 1.4;
const SHOWS: usize = 10;
/// What isn't clear in a box that stands still gets so long. A hole has to stay one for so long, and so has a box without any badge:
/// they may only come in yet. And so long where the path's last box may still lie there, because that had no badge either, or where
/// the arrows say something else than the game's files.
const UNCLEAR_S: f64 = 1.5;
const HOLES_S: f64 = 0.3;
const NONE_S: f64 = 0.7;
/// Nobody's badges take so long.
const LIMIT_S: f64 = 150.0;

/// A badge glows as it comes in, and can look like a higher one of its levels then: it counts once it is as light as in the look before.
/// One that shimmers by itself counts after so long, and sooner if it changes by no more than so much.
const STILL: f64 = 1.0;
const SHIMMERS: [(f64, f64); 2] = [(4.0, 0.1), (f64::INFINITY, 0.25)];

/// The box that lies there, as far as it was read.
#[derive(Clone, Debug)]
struct Here {
    which: usize,
    since: f64,
    looks: usize,
    places: Vec<Seen>,
    stays: Vec<Option<Stays>>,
}

/// What looks the same in one place, look after look: since when, how light it was in the last look, and between what.
#[derive(Clone, Copy, Debug)]
struct Stays {
    seen: Seen,
    since: f64,
    light: f64,
    from: f64,
    to: f64,
}

/// What a picture shows.
#[derive(Clone, Debug, PartialEq)]
pub enum Up {
    /// The world, a page that isn't one of these, or one that is just coming.
    Nothing,
    /// The game's menu (Esc).
    Menu,
    /// The Character screen with another tab open.
    OtherTab,
    Page(Page),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stop {
    Done,
    /// The Character screen didn't come.
    Lost,
    Stuck,
    TimeUp,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Act {
    Wait,
    /// The Character screen's tab for the Badges.
    Tab,
    Path(usize),
    /// To the box behind this one, or the one before.
    Arrow(bool),
    /// The Character screen's key.
    Shortcut,
    Escape,
    End(Stop),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum For {
    Tab,
    Path(usize),
    /// So many times the boxes were turned.
    Turn(usize),
    Close,
}

pub struct Walk {
    began: f64,
    /// How many boxes each path has in the game's files. (Some can be hidden from a player.)
    boxes: [usize; PATHS],
    /// Of each path the boxes with a badge in them, and what stands in their places.
    pub read: [BTreeMap<usize, Vec<Seen>>; PATHS],
    pub done: [bool; PATHS],
    /// The path that is open, whether its first and its last box were read, and which boxes had no badge, by their arrows.
    path: Option<usize>,
    ends: [bool; 2],
    empty: BTreeSet<(bool, bool)>,
    /// It was gone through a second time, because a box was missing.
    again: bool,
    here: Option<Here>,
    /// Nothing says yet that the box that was read last isn't the one that lies there: it had no badge.
    bare: bool,
    /// The box the last turn goes away from, and whether that is to the one behind.
    left: Option<(Page, bool)>,
    turns: usize,
    /// The arrow that is likely to be needed next.
    next: Option<bool>,
    last: Option<(Up, f64, usize)>,
    doing: Option<(For, f64, usize)>,
    nothing: Option<(f64, usize)>,
    /// Their page was up since the last key.
    was_up: bool,
    /// How often the key was pressed since something of it was up, and how often Esc since then.
    calls: usize,
    escapes: usize,
    /// For the log.
    pub shows: usize,
    pub repeated: usize,
}

impl Walk {
    pub fn new(now: f64, boxes: [usize; PATHS]) -> Walk {
        Walk {
            began: now,
            boxes,
            read: Default::default(),
            done: [false; PATHS],
            path: None,
            ends: [false; 2],
            empty: BTreeSet::new(),
            again: false,
            here: None,
            bare: true,
            left: None,
            turns: 0,
            next: None,
            last: None,
            doing: None,
            nothing: None,
            was_up: false,
            calls: 0,
            escapes: 0,
            shows: 0,
            repeated: 0,
        }
    }

    /// How many badges are found so far, each level as one.
    pub fn past(&self) -> usize {
        self.read.iter().flat_map(|p| p.values()).flatten().map(|s| if let Seen::Level(l) = s { l + 1 } else { 0 }).sum()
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
        let again = if what == For::Close { CLOSE_S } else { AGAIN_S };
        let tries = match self.doing {
            Some((w, at, n)) if w == what && now - at < again * n.min(LONGER) as f64 => return Act::Wait,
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

    /// What was asked for last is done only now: clicks take their time.
    pub fn made(&mut self, now: f64) {
        if let Some(d) = &mut self.doing {
            d.1 = now;
        }
    }

    /// After a click: the arrow the pointer can wait over. (It glows then, and is read all the same.)
    pub fn rest(&self) -> Option<bool> {
        self.next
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
        if matches!(up, Up::OtherTab | Up::Page(_)) {
            // (from here on it was open: what comes over it is closed)
            (self.nothing, self.calls, self.escapes) = (None, 1, 0);
            self.was_up = matches!(up, Up::Page(_));
        }
        match up {
            Up::Nothing => self.call(now),
            Up::Menu if stood >= STOOD_S => {
                self.escapes = SHOWS;
                self.nothing = None;
                self.act(For::Close, Act::Escape, now)
            }
            Up::OtherTab if stood >= STOOD_S => self.act(For::Tab, Act::Tab, now),
            Up::Page(p) => self.page(p, stood, now),
            _ => Act::Wait,
        }
    }

    /// Nothing of it is up: the key, and where that does nothing, Esc first.
    fn call(&mut self, now: f64) -> Act {
        let (since, looks) = self.nothing.unwrap_or((now, 0));
        self.nothing = Some((since, looks + 1));
        let wait = match (self.calls, self.escapes) {
            (0, _) => START_S,
            (_, 0) if self.was_up => COVERED_S,
            (n, 0) => KEY_S[n.min(CALLS) - 1],
            // (the key does nothing while the game's menu is still closing: on a slow PC that takes longer)
            (n, _) => SHOW_S * n as f64,
        };
        if looks + 1 < STOOD || now - since < wait {
            return Act::Wait;
        }
        (self.nothing, self.doing) = (Some((now, 0)), None);
        if std::mem::take(&mut self.was_up) {
            // (as long as a new badge wasn't shown, its place is a hole)
            (self.read, self.done, self.path) = (Default::default(), [false; PATHS], None);
        }
        if self.calls > 0 && self.escapes < SHOWS {
            (self.escapes, self.shows) = (self.escapes + 1, self.shows + 1);
            return Act::Escape;
        }
        if self.calls >= CALLS {
            return Act::End(Stop::Lost);
        }
        (self.calls, self.escapes) = (self.calls + 1, 0);
        Act::Shortcut
    }

    fn page(&mut self, p: &Page, stood: f64, now: f64) -> Act {
        let path = p.path;
        if self.done[path] {
            return self.onward(now);
        }
        if self.path != Some(path) {
            (self.path, self.ends, self.again, self.here, self.left) = (Some(path), [false; 2], false, None, None);
            self.empty.clear();
        }
        let which = p.case.as_ref().map(|c| c.0);
        if which.is_none() {
            self.here = None;
            self.bare &= p.bare;
            let wait = match (p.bare, self.bare) {
                (false, _) => UNCLEAR_S,
                (true, true) => NONE_S,
                (true, false) => HOLES_S,
            };
            if stood < wait {
                return Act::Wait;
            }
        }
        if let Some((l, behind)) = &self.left {
            if l.case.as_ref().map(|c| c.0) == which && (which.is_some() || (l.before, l.behind) == (p.before, p.behind)) {
                let behind = *behind;
                return self.act(For::Turn(self.turns), Act::Arrow(behind), now); // (it didn't go away yet)
            }
            (self.left, self.here, self.turns) = (None, None, self.turns + 1);
        }
        self.bare = which.is_none();
        match &p.case {
            Some((i, places)) => {
                if !self.reads(path, *i, (places, &p.light), (p.before, p.behind), now) {
                    return Act::Wait;
                }
            }
            None if p.bare => _ = self.empty.insert((p.before, p.behind)),
            None => {} // (something lies there that can't be told: the path is gone through again)
        }
        self.ends = [self.ends[0] || !p.before, self.ends[1] || !p.behind];
        if self.ends == [true; 2] {
            let whole = self.read[path].len() + self.empty.len() >= self.boxes[path];
            if whole || self.again || !(p.before || p.behind) {
                self.done[path] = true;
                return self.onward(now);
            }
            // (a click that was answered late may have gone past a box)
            (self.again, self.ends) = (true, [!p.before, !p.behind]);
        }
        let behind = self.ends[0];
        self.next = which.and_then(|i| match behind {
            true => (i + 2 < self.boxes[path]).then_some(true),
            false if i > 1 => Some(false),
            false => (!self.ends[1]).then_some(true),
        });
        self.left = Some((p.clone(), behind));
        self.act(For::Turn(self.turns), Act::Arrow(behind), now)
    }

    /// One more look at a box that lies in its place: is it read?
    fn reads(&mut self, path: usize, i: usize, (places, light): (&[Seen], &[Light]), arrows: (bool, bool), now: f64) -> bool {
        // (a badge where there was a hole before came late)
        let late = |v: &[Seen]| v.iter().zip(places).any(|(was, is)| *was == Seen::Hole && matches!(is, Seen::Level(_)));
        if self.read[path].get(&i).is_some_and(|v| !v.contains(&Seen::Unclear) && !late(v)) {
            return true;
        }
        if self.here.as_ref().is_none_or(|h| h.which != i) {
            self.here = Some(Here { which: i, since: now, looks: 0, places: vec![Seen::Unclear; places.len()], stays: vec![None; places.len()] });
        }
        let Some(here) = &mut self.here else { return false };
        here.looks += 1;
        let now_there: Vec<Seen> = here.stays.iter_mut().zip(places.iter().zip(light)).map(|(was, (is, light))| counts(was, *is, *light, now)).collect();
        join(&mut here.places, &now_there);
        let agrees = arrows == (i > 0, i + 1 < self.boxes[path]);
        let wait = match &here.places {
            v if v.contains(&Seen::Unclear) => UNCLEAR_S,
            v if v.contains(&Seen::Hole) => HOLES_S,
            _ => 0.0,
        };
        let wait = if agrees { wait } else { wait.max(NONE_S) };
        if wait > 0.0 && (here.looks < STOOD || now - here.since < wait) {
            return false;
        }
        join(self.read[path].entry(i).or_insert_with(|| here.places.clone()), &here.places);
        true
    }

    /// To the next path that isn't read.
    fn onward(&mut self, now: f64) -> Act {
        let Some(next) = (0..PATHS).find(|p| !self.done[*p]) else { return Act::End(Stop::Done) };
        self.next = (self.boxes[next] > 1).then_some(true);
        self.act(For::Path(next), Act::Path(next), now)
    }
}

/// What one more look at a place says: a badge only once it doesn't change any more.
fn counts(was: &mut Option<Stays>, is: Seen, (light, shimmers): Light, now: f64) -> Seen {
    if !matches!(is, Seen::Level(_)) {
        *was = None;
        return is;
    }
    let Some(w) = was.as_mut().filter(|w| w.seen == is) else {
        *was = Some(Stays { seen: is, since: now, light, from: light, to: light });
        return Seen::Unclear;
    };
    let still = (light - w.light).abs() <= STILL;
    (w.light, w.from, w.to) = (light, w.from.min(light), w.to.max(light));
    let counts = if shimmers { SHIMMERS.iter().any(|(by, long)| w.to - w.from <= *by && now - w.since >= *long) } else { still };
    if counts { is } else { Seen::Unclear }
}

/// A badge that was told once stays; of anything else what was seen last counts.
fn join(was: &mut [Seen], now: &[Seen]) {
    for (a, b) in was.iter_mut().zip(now) {
        if !matches!(a, Seen::Level(_)) || matches!(b, Seen::Level(_)) {
            *a = *b;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::home_walk::SLOW_PC;
    use std::collections::HashMap;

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
        Menu,
        Tab,
        Badges,
    }

    /// The game's Badges as they behave. A path's sign is chosen at once, but the last path's box lies there a while longer. The arrows
    /// change at once too, then the boxes slide past each other, and until half of the way the arrows are the old ones again. Badges
    /// flash as they come in, and some of them come late: until then there is a hole. Each path remembers the box that was looked at
    /// last, some boxes are hidden from some players, and badges that are new are shown by themselves first.
    struct Game {
        /// By the game's files, and which of them this player sees.
        has: [Vec<Vec<Seen>>; PATHS],
        sees: [Vec<usize>; PATHS],
        /// When each badge is there, once its box was on the page.
        comes: HashMap<(usize, usize), Vec<(f64, f64)>>,
        at: At,
        to: Option<(At, f64)>,
        path: usize,
        index: [usize; PATHS],
        /// The box that lies there until then; and from where the boxes slide, from when to when.
        stale: Option<((usize, usize), f64)>,
        slide: Option<(usize, f64, f64)>,
        slow: f64,
        /// Badges that are new, and until when the page is up before the next one is shown.
        shows: usize,
        between: f64,
        blind: u64,
        key: bool,
        dice: Dice,
    }

    const BOXES: [&[usize]; PATHS] = [&[15, 9], &[9, 4], &[4, 4], &[1], &[1, 1, 1]];

    impl Game {
        fn new(seed: u64) -> Game {
            let mut dice = Dice(seed * 7919 + 13);
            let share = [0, 5, 40, 90, 100][dice.below(5) as usize];
            let has = BOXES.map(|b| b.iter().map(|n| (0..*n).map(|_| if dice.below(100) < share { Seen::Level(dice.below(4) as usize) } else { Seen::Hole }).collect()).collect::<Vec<Vec<Seen>>>());
            let sees = BOXES.map(|b| if b.len() > 1 && dice.one_in(12) { (1..b.len()).collect() } else { (0..b.len()).collect::<Vec<usize>>() });
            let index = std::array::from_fn(|p| dice.below(sees[p].len() as u64) as usize);
            let at = [At::World, At::World, At::Menu, At::Tab, At::Badges][dice.below(5) as usize];
            let (path, slow, blind) = (dice.below(5) as usize, (0.05 + dice.below(60) as f64 / 100.0) * if dice.one_in(8) { SLOW_PC } else { 1.0 }, [0, 40, 12][dice.below(3) as usize]);
            let shows = if dice.one_in(3) { dice.below(12) as usize } else { 0 };
            Game { has, sees, comes: HashMap::new(), at, to: None, path, index, stale: None, slide: None, slow, shows, between: 0.0, blind, key: true, dice }
        }

        /// What stands in a box's places now, and how light it is. The highest level shimmers.
        fn places(&mut self, path: usize, which: usize, now: f64) -> (Vec<Seen>, Vec<Light>) {
            let has = &self.has[path][which];
            let dice = &mut self.dice;
            let comes = self.comes.entry((path, which)).or_insert_with(|| has.iter().map(|_| {
                let late = if dice.one_in(6) { dice.below(150) as f64 / 1000.0 } else { 0.0 };
                (now + late, now + late + 0.1 + dice.below(100) as f64 / 1000.0)
            }).collect());
            let news = self.shows;
            has.iter().zip(comes).enumerate().map(|(i, (s, (from, whole)))| match s {
                Seen::Level(_) if i < news || now < *from => (Seen::Hole, (0.0, false)),
                Seen::Level(l) => {
                    let glows = ((*whole - now) / (*whole - *from)).max(0.0);
                    // (while it glows it looks like the highest one for a while, or like none)
                    let looks = if glows == 0.0 { *l } else if dice.one_in(2) { 3 } else { return (Seen::Unclear, (0.0, false)) };
                    let shimmers = if looks == 3 { dice.below(8) as f64 } else { 0.0 };
                    (Seen::Level(looks), (100.0 + 10.0 * *l as f64 + 80.0 * glows + shimmers, looks == 3))
                }
                s => (*s, (0.0, false)),
            }).unzip()
        }

        fn look(&mut self, now: f64) -> Up {
            if let Some((to, when)) = self.to && now >= when {
                (self.at, self.to) = (to, None);
            }
            if self.to.is_some() || self.dice.one_in(self.blind * 3) {
                return Up::Nothing;
            }
            match self.at {
                At::World => Up::Nothing,
                At::Menu => Up::Menu,
                At::Tab => Up::OtherTab,
                At::Badges if self.shows > 0 && now >= self.between => Up::Nothing,
                At::Badges => {
                    let path = self.path;
                    let arrows = |g: &Game, i: usize| (i > 0, i + 1 < g.sees[path].len());
                    self.stale = self.stale.filter(|s| now < s.1);
                    self.slide = self.slide.filter(|s| now < s.2);
                    let (mut i, mut lies) = (self.index[path], true);
                    if let Some(((p, w), _)) = self.stale {
                        let bare = self.has[p][w].iter().all(|s| *s == Seen::Hole);
                        let (before, behind) = (self.dice.one_in(2), self.dice.one_in(2));
                        return Up::Page(Page { path, before, behind, case: None, light: vec![], bare });
                    }
                    let mut shown = arrows(self, i);
                    if let Some((from, since, until)) = self.slide {
                        if now < (since + until) / 2.0 && now > since + 0.008 {
                            shown = arrows(self, from);
                        }
                        (i, lies) = (from, now < since + 0.016);
                    }
                    let which = self.sees[path][i];
                    let (mut places, light) = self.places(path, which, now);
                    if self.dice.one_in(self.blind) {
                        let n = self.dice.below(places.len() as u64) as usize;
                        places[n] = Seen::Unclear;
                    }
                    let told = lies && places.iter().any(|s| matches!(s, Seen::Level(_)));
                    let holes = |w: usize| self.has[path][w].iter().all(|s| *s == Seen::Hole);
                    let bare = if lies { places.iter().all(|s| *s == Seen::Hole) } else { holes(which) && holes(self.sees[path][self.index[path]]) };
                    Up::Page(Page { path, before: shown.0, behind: shown.1, case: told.then_some((which, places)), light, bare })
                }
            }
        }

        fn act(&mut self, act: Act, now: f64) {
            if self.to.is_some() {
                return;
            }
            let new = self.at == At::Badges && self.shows > 0;
            match (act, self.at) {
                (Act::Escape, _) if new && now >= self.between => (self.shows, self.between) = (self.shows - 1, now + 0.3 + self.slow / 2.0),
                (a, _) if new && a != Act::Escape => {}
                (Act::Shortcut, At::World) if self.key => self.to = Some(([At::Tab, At::Badges][self.dice.below(2) as usize], now + self.slow)),
                (Act::Escape, At::World) => self.to = Some((At::Menu, now + self.slow)),
                (Act::Escape, _) => self.to = Some((At::World, now + self.slow)),
                (Act::Tab, At::Tab) => self.to = Some((At::Badges, now + self.slow / 2.0)),
                (Act::Path(p), At::Badges) if p != self.path && !self.dice.one_in(30) => {
                    self.stale = Some(((self.path, self.sees[self.path][self.index[self.path]]), now + 0.1 + self.slow / 4.0));
                    self.path = p;
                    let opens = now + 0.1 + self.slow / 4.0;
                    self.slide = (self.index[p] > 0 && self.dice.one_in(2)).then_some((0, opens, opens + 0.3));
                }
                (Act::Arrow(behind), At::Badges) if self.stale.is_none() && !self.dice.one_in(30) => {
                    let (p, from) = (self.path, self.index[self.path]);
                    let to = if behind { (from + 1).min(self.sees[p].len() - 1) } else { from.saturating_sub(1) };
                    self.index[p] = to;
                    self.slide = (to != from).then_some((from, now, now + 0.2 + self.slow / 4.0));
                }
                _ => {}
            }
        }
    }

    /// A look comes every 25 to 45 ms, and now and then one takes long. A click takes 65 ms, 40 of them hovering, unless the pointer
    /// waited there already.
    fn walk(g: &mut Game) -> (Walk, Stop, f64) {
        let mut w = Walk::new(0.0, BOXES.map(|b| b.len()));
        let (mut now, mut waits) = (0.0, None);
        loop {
            now += if g.dice.one_in(40) { 0.1 + g.dice.below(300) as f64 / 1000.0 } else { 0.025 + g.dice.below(20) as f64 / 1000.0 };
            let up = g.look(now);
            match w.step(&up, now) {
                Act::End(e) => return (w, e, now),
                Act::Wait => {}
                a => {
                    let click = matches!(a, Act::Tab | Act::Path(_) | Act::Arrow(_));
                    now += if !click { 0.0 } else if waits.is_some_and(|b| a == Act::Arrow(b)) && !w.repeats() { 0.025 } else { 0.065 };
                    if click {
                        waits = w.rest();
                    }
                    g.act(a, now);
                    w.made(now);
                }
            }
        }
    }

    #[test]
    fn every_players_badges_are_read_whole() {
        let (mut slowest, mut all) = (0.0f64, 0.0);
        const GAMES: u64 = 3000;
        for seed in 0..GAMES {
            let mut g = Game::new(seed);
            let about = format!("game {seed}: at {:?}, {:.2} s a page, blind {}, {} new, sees {:?}", g.at, g.slow, g.blind, g.shows, g.sees);
            let (w, end, took) = walk(&mut g);
            assert_eq!(end, Stop::Done, "{about} after {took:.0} s");
            for (path, boxes) in g.has.iter().enumerate() {
                for (i, b) in boxes.iter().enumerate() {
                    let nothing = !g.sees[path].contains(&i) || b.iter().all(|s| *s == Seen::Hole);
                    assert_eq!(w.read[path].get(&i), (!nothing).then_some(b), "{about}, path {path}, box {i}");
                }
            }
            (slowest, all) = (slowest.max(took), all + took);
        }
        let usual = all / GAMES as f64;
        println!("{usual:.1} s on average, the slowest took {slowest:.0} s");
        assert!(usual < 13.0 && slowest < 70.0, "{usual:.1} s, {slowest:.0} s");
    }

    #[test]
    fn another_key_ends_it_soon_and_says_so() {
        let mut g = Game::new(8);
        (g.at, g.key, g.shows) = (At::World, false, 0);
        let (_, end, took) = walk(&mut g);
        assert!(end == Stop::Lost && took < 25.0, "{end:?} {took}");
    }
}
