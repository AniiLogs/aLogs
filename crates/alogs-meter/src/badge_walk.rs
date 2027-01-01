//! The walk through the game's Badges (badges.rs). Here is only what to do next, told by what a picture of the game shows: nothing in
//! here touches the game. Each of the five paths is opened, and each of its boxes is turned to, from the first to the last one.

use alogs_reader::badges::{PATHS, Page, Seen};
use std::collections::BTreeMap;

/// What is seen counts once it stood so long, and in so many pictures.
const STOOD_S: f64 = 0.06;
const STOOD: usize = 3;
/// The same thing is done again after so long without an answer, and so often at most.
const AGAIN_S: f64 = 1.5;
const TRIES: usize = 5;
/// Nothing of it is in sight: so long it may be on its way, and so long the key's answer may take.
const START_S: f64 = 0.3;
/// The key is pressed so often, with Esc in between. (It does nothing over another open page.)
const CALLS: usize = 3;
const KEY_S: [f64; CALLS] = [2.0, 3.5, 5.0];
/// Esc closes what lies over the page: a badge that is new since the player's last visit is shown by itself first, one after the
/// other. So many in a row at most; in the world it brings up the game's menu, which says that nothing was open.
const SHOW_S: f64 = 1.4;
const SHOWS: usize = 10;
/// What isn't clear in a box that stands still gets so long, and a box without a badge has to stand so long.
const UNCLEAR_S: f64 = 1.5;
const NONE_S: f64 = 0.7;
/// Nobody's badges take so long.
const LIMIT_S: f64 = 150.0;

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
    /// Of each path the boxes with a badge in them, and what stands in their places.
    pub read: [BTreeMap<usize, Vec<Seen>>; PATHS],
    pub done: [bool; PATHS],
    /// At the path's first box, and from there on to the last one.
    first: bool,
    /// The box the last turn went away from.
    left: Option<Page>,
    turns: usize,
    last: Option<(Up, f64, usize)>,
    doing: Option<(For, f64, usize)>,
    nothing: Option<(f64, usize)>,
    /// How often the key was pressed since something of it was up, and how often Esc since then.
    calls: usize,
    escapes: usize,
    /// For the log.
    pub shows: usize,
    pub repeated: usize,
}

impl Walk {
    pub fn new(now: f64) -> Walk {
        Walk {
            began: now,
            read: Default::default(),
            done: [false; PATHS],
            first: false,
            left: None,
            turns: 0,
            last: None,
            doing: None,
            nothing: None,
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

    /// What was asked for last is done only now: clicks take their time.
    pub fn made(&mut self, now: f64) {
        if let Some(d) = &mut self.doing {
            d.1 = now;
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
        if matches!(up, Up::OtherTab | Up::Page(_)) {
            // (from here on it was open: what comes over it is closed)
            (self.nothing, self.calls, self.escapes) = (None, 1, 0);
        }
        match up {
            Up::Nothing => self.call(now),
            Up::Menu if stood >= STOOD_S => {
                self.escapes = SHOWS;
                self.nothing = None;
                self.act(For::Close, Act::Escape, now)
            }
            Up::OtherTab if stood >= STOOD_S => self.act(For::Tab, Act::Tab, now),
            Up::Page(p) if stood >= STOOD_S => self.page(p, stood, now),
            _ => Act::Wait,
        }
    }

    /// Nothing of it is up: the key, and where that does nothing, Esc first.
    fn call(&mut self, now: f64) -> Act {
        let (since, looks) = self.nothing.unwrap_or((now, 0));
        self.nothing = Some((since, looks + 1));
        let wait = match (self.calls, self.escapes) {
            (0, _) => START_S,
            (n, 0) => KEY_S[n.min(CALLS) - 1],
            _ => SHOW_S,
        };
        if looks + 1 < STOOD || now - since < wait {
            return Act::Wait;
        }
        (self.nothing, self.doing) = (Some((now, 0)), None);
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
        let Some(path) = (0..PATHS).find(|p| !self.done[*p]) else { return Act::End(Stop::Done) };
        if p.path != path {
            (self.first, self.left) = (false, None);
            return self.act(For::Path(path), Act::Path(path), now);
        }
        if self.left.as_ref().is_some_and(|l| l != p) {
            (self.left, self.turns) = (None, self.turns + 1);
        }
        // from the first box on
        if !self.first && p.before {
            return self.turn(p, false, now);
        }
        if !self.first {
            self.first = true;
            self.turns += 1;
            self.left = None;
        }
        if self.left.is_some() {
            return self.turn(p, true, now); // (it was read already, and didn't go away yet)
        }
        let unclear = p.case.as_ref().is_none_or(|(_, v)| v.contains(&Seen::Unclear));
        let wait = if p.case.is_none() { NONE_S } else { UNCLEAR_S };
        if unclear && stood < wait {
            return Act::Wait;
        }
        if let Some((i, v)) = &p.case {
            let was = self.read[path].entry(*i).or_insert_with(|| v.clone());
            for (a, b) in was.iter_mut().zip(v) {
                if *a == Seen::Unclear {
                    *a = *b;
                }
            }
        }
        if p.behind {
            return self.turn(p, true, now);
        }
        self.done[path] = true;
        (self.first, self.left) = (false, None);
        match (0..PATHS).find(|p| !self.done[*p]) {
            Some(next) => self.act(For::Path(next), Act::Path(next), now),
            None => Act::End(Stop::Done),
        }
    }

    fn turn(&mut self, from: &Page, behind: bool, now: f64) -> Act {
        self.left = Some(from.clone());
        self.act(For::Turn(self.turns), Act::Arrow(behind), now)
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
        Menu,
        Tab,
        Badges,
    }

    /// The game's Badges as they behave: the boxes slide past each other, each path remembers the box that was looked at last, and
    /// badges that are new are shown by themselves first.
    struct Game {
        has: [Vec<Vec<Seen>>; PATHS],
        at: At,
        to: Option<(At, f64)>,
        path: usize,
        index: [usize; PATHS],
        sliding: f64,
        slow: f64,
        shows: usize,
        blind: u64,
        key: bool,
        dice: Dice,
    }

    impl Game {
        fn new(seed: u64) -> Game {
            let mut dice = Dice(seed * 7919 + 13);
            let share = [0, 5, 40, 90, 100][dice.below(5) as usize];
            let boxes: [&[usize]; PATHS] = [&[15, 9], &[9, 4], &[4, 4], &[1], &[1, 1, 1, 1]];
            let has = boxes.map(|b| b.iter().map(|n| (0..*n).map(|_| if dice.below(100) < share { Seen::Level(dice.below(4) as usize) } else { Seen::Hole }).collect()).collect::<Vec<Vec<Seen>>>());
            let index = std::array::from_fn(|p| dice.below(has[p].len() as u64) as usize);
            let at = [At::World, At::World, At::Menu, At::Tab, At::Badges][dice.below(5) as usize];
            let (path, slow, blind) = (dice.below(5) as usize, 0.05 + dice.below(60) as f64 / 100.0, [0, 40, 12][dice.below(3) as usize]);
            let shows = if dice.one_in(3) { dice.below(12) as usize } else { 0 };
            Game { has, at, to: None, path, index, sliding: 0.0, slow, shows, blind, key: true, dice }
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
                At::Badges if self.shows > 0 => Up::Nothing,
                At::Badges => {
                    let (boxes, i) = (&self.has[self.path], self.index[self.path]);
                    let there = boxes[i].iter().any(|s| *s != Seen::Hole);
                    let mut case = (there && now >= self.sliding).then(|| (i, boxes[i].clone()));
                    if let Some((_, v)) = &mut case && self.dice.one_in(self.blind) {
                        let n = self.dice.below(v.len() as u64) as usize;
                        v[n] = Seen::Unclear;
                    }
                    Up::Page(Page { path: self.path, before: i > 0, behind: i + 1 < boxes.len(), case })
                }
            }
        }

        fn act(&mut self, act: Act, now: f64) {
            if self.to.is_some() {
                return;
            }
            let shown = self.at == At::Badges && self.shows > 0;
            match (act, self.at) {
                (Act::Escape, _) if shown => self.shows -= 1,
                (_, _) if shown => {}
                (Act::Shortcut, At::World) if self.key => self.to = Some(([At::Tab, At::Badges][self.dice.below(2) as usize], now + self.slow)),
                (Act::Escape, At::World) => self.to = Some((At::Menu, now + self.slow)),
                (Act::Escape, _) => self.to = Some((At::World, now + self.slow)),
                (Act::Tab, At::Tab) => self.to = Some((At::Badges, now + self.slow / 2.0)),
                (Act::Path(p), At::Badges) => (self.path, self.sliding) = (p, now + self.slow / 2.0),
                (Act::Arrow(behind), At::Badges) => {
                    let i = &mut self.index[self.path];
                    *i = if behind { (*i + 1).min(self.has[self.path].len() - 1) } else { i.saturating_sub(1) };
                    self.sliding = now + self.slow / 2.0;
                }
                _ => {}
            }
        }
    }

    fn walk(g: &mut Game) -> (Walk, Stop, f64) {
        let mut w = Walk::new(0.0);
        let mut now = 0.0;
        loop {
            now += if g.dice.one_in(40) { 0.1 + g.dice.below(300) as f64 / 1000.0 } else { 0.05 + g.dice.below(100) as f64 / 1000.0 };
            let up = g.look(now);
            match w.step(&up, now) {
                Act::End(e) => return (w, e, now),
                a => {
                    g.act(a, now);
                    if a != Act::Wait {
                        w.made(now);
                    }
                }
            }
        }
    }

    #[test]
    fn every_players_badges_are_read_whole() {
        let mut slowest = 0.0f64;
        for seed in 0..600 {
            let mut g = Game::new(seed);
            let about = format!("game {seed}: at {:?}, {:.2} s a page, blind {}, {} new", g.at, g.slow, g.blind, g.shows);
            let (w, end, took) = walk(&mut g);
            assert_eq!(end, Stop::Done, "{about} after {took:.0} s");
            for (path, boxes) in g.has.iter().enumerate() {
                for (i, b) in boxes.iter().enumerate() {
                    let empty = b.iter().all(|s| *s == Seen::Hole);
                    assert_eq!(w.read[path].get(&i), (!empty).then_some(b), "{about}, path {path}, box {i}");
                }
            }
            slowest = slowest.max(took);
        }
        println!("the slowest took {slowest:.0} s");
        assert!(slowest < 75.0, "{slowest:.0} s");
    }

    #[test]
    fn another_key_ends_it_soon_and_says_so() {
        let mut g = Game::new(8);
        (g.at, g.key, g.shows) = (At::World, false, 0);
        let (_, end, took) = walk(&mut g);
        assert!(end == Stop::Lost && took < 25.0, "{end:?} {took}");
    }
}
