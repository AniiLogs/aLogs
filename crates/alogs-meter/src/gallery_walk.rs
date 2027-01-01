//! The walk through lists that stand on several pages of one screen: the profile's avatars, frames, titles and cards, the treasures of
//! Operation: Egg Heist, the clothes. Here is only what to do next, told by what a picture of the game shows: nothing in here
//! touches the game. In each list what the player has stands first: it is read from its top down to its first lock.

use alogs_reader::gallery::{Cell, What};
use std::collections::BTreeSet;

/// What is seen counts once it stood so long, and in so many pictures.
const STOOD_S: f64 = 0.06;
const STOOD: usize = 3;
/// The same thing is done again after so long without an answer, and so often at most.
const AGAIN_S: f64 = 1.5;
const TRIES: usize = 6;
/// Nothing of it is in sight: so long it may be on its way; and so long Esc may take, which closes what is open or brings up the
/// game's menu. So often at most.
const START_S: f64 = 0.3;
const ESCAPE_S: f64 = 1.5;
const ESCAPES: usize = 9;
/// What isn't clear in a list that stands still gets so long, and one without anything in it has to stand so long.
const UNCLEAR_S: f64 = 1.2;
const BEHIND_S: f64 = 0.3;
const NONE_S: f64 = 1.5;
/// A list that isn't moved by so many turns of the wheel has ended; each gets so long.
const STUCK: usize = 2;
const TURN_S: f64 = 0.55;
/// While it glides, one row can look like the next one: so long nothing is said about it.
const GLIDES_S: f64 = 0.3;
/// Nobody's lists take so long.
const LIMIT_S: f64 = 420.0;

/// What a picture shows.
#[derive(Clone, Debug, PartialEq)]
pub enum Up {
    /// The world, a page that isn't one of these, or one that is just coming.
    Nothing,
    /// The game's menu (Esc).
    Menu,
    /// The screen is open, but not the list that is wanted.
    Elsewhere,
    /// The wanted list. (None: nothing in it is told.)
    Shelf(Option<Vec<Cell>>),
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
    /// The next click toward the wanted list.
    Toward,
    /// Over the list, in notches: below 0 is down.
    Wheel(i32),
    Escape,
    End(Stop),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum For {
    Menu,
    /// So many clicks toward this list.
    Shelf(usize),
}

/// What was read of one list.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Read {
    pub has: BTreeSet<usize>,
    /// So many in it couldn't be told.
    pub unsure: usize,
}

pub struct Walk {
    began: f64,
    /// For each list how many of its places are empty although they belong to it: "None", and what has no picture.
    blanks: Vec<usize>,
    /// The list that is being read.
    pub shelf: usize,
    pub read: Vec<Read>,
    /// At the list's upper end, and from there on down.
    top: bool,
    before: Option<Vec<Cell>>,
    stuck: usize,
    turned: f64,
    /// Since when what is in sight now is being read.
    reading: Option<f64>,
    last: Option<(Up, f64, usize)>,
    doing: Option<(For, f64, usize)>,
    nothing: Option<(f64, usize)>,
    escapes: usize,
    /// For the log.
    pub repeated: usize,
}

impl Walk {
    pub fn new(blanks: Vec<usize>, now: f64) -> Walk {
        Walk {
            began: now,
            shelf: 0,
            read: vec![Read::default(); blanks.len()],
            blanks,
            top: false,
            before: None,
            stuck: 0,
            turned: now,
            reading: None,
            last: None,
            doing: None,
            nothing: None,
            escapes: 0,
            repeated: 0,
        }
    }

    pub fn past(&self) -> usize {
        self.read.iter().map(|r| r.has.len()).sum()
    }

    fn stands(&mut self, up: &Up, now: f64) -> f64 {
        match &mut self.last {
            Some((was, since, looks)) if same(was, up) => {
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
    }

    /// The last click was made before, and nothing came of it.
    pub fn repeats(&self) -> bool {
        self.doing.is_some_and(|d| d.2 > 1)
    }

    /// `steps`: a click toward the list brought up another page that still isn't the one: the next click is a new one.
    pub fn step(&mut self, up: &Up, new_page: bool, now: f64) -> Act {
        if now - self.began > LIMIT_S {
            return Act::End(Stop::TimeUp);
        }
        let stood = self.stands(up, now);
        if *up != Up::Nothing {
            (self.nothing, self.escapes) = (None, if matches!(up, Up::Menu) { self.escapes } else { 0 });
        }
        if new_page {
            self.doing = None;
        }
        match up {
            Up::Nothing => self.call(now),
            Up::Menu if stood >= STOOD_S => self.act(For::Menu, Act::Menu, now),
            Up::Elsewhere if stood >= STOOD_S => self.act(For::Shelf(self.shelf), Act::Toward, now),
            Up::Shelf(cells) if stood >= STOOD_S => self.list(cells.as_deref().unwrap_or_default(), stood, now),
            _ => Act::Wait,
        }
    }

    /// Nothing of it is up, nor the menu: Esc closes what is open, or brings the menu.
    fn call(&mut self, now: f64) -> Act {
        let (since, looks) = self.nothing.unwrap_or((now, 0));
        self.nothing = Some((since, looks + 1));
        let wait = if self.escapes == 0 && self.doing.is_none() { START_S } else { ESCAPE_S };
        if looks + 1 < STOOD || now - since < wait {
            return Act::Wait;
        }
        if self.escapes >= ESCAPES {
            return Act::End(Stop::Lost);
        }
        (self.nothing, self.doing, self.escapes) = (Some((now, 0)), None, self.escapes + 1);
        Act::Escape
    }

    fn list(&mut self, cells: &[Cell], stood: f64, now: f64) -> Act {
        self.doing = None;
        if cells.is_empty() && stood < NONE_S {
            return Act::Wait;
        }
        // the wheel was turned: did the list move?
        if let Some(before) = &self.before {
            let stands = still(before, cells);
            if now - self.turned < if stands { TURN_S } else { GLIDES_S } {
                return Act::Wait;
            }
            self.stuck = if stands { self.stuck + 1 } else { 0 };
            self.before = None;
        }
        // (it opens where the chosen one is)
        // (locks alone look the same a few rows further up too: then the wheel is turned once more, by another length)
        if !self.top {
            let theirs = cells.first().is_some_and(|c| matches!(c.what, What::Have(_)));
            if self.stuck == 0 || self.stuck == 1 && !theirs {
                return self.turn(cells, if self.stuck == 0 { 3 } else { 2 }, now);
            }
            (self.top, self.stuck) = (true, 0);
        }
        // (it may have stood there before already, while the list was brought to its top)
        let stood = stood.min(now - *self.reading.get_or_insert(now));
        // what the player has stands before the first lock. Of the rest nothing is told: some lists show that in full colour too
        let end = cells.iter().position(|c| c.what == What::Locked);
        let theirs = &cells[..end.unwrap_or(cells.len())];
        let last = theirs.iter().rposition(|c| matches!(c.what, What::Have(_))).map_or(0, |i| i + 1);
        let unclear = theirs[..if end.is_some() { theirs.len() } else { last }].iter().filter(|c| c.what == What::Unknown).count().saturating_sub(self.blanks[self.shelf]);
        let r = &mut self.read[self.shelf];
        r.has.extend(theirs.iter().filter_map(|c| if let What::Have(i) = c.what { Some(i) } else { None }));
        // (behind the last clear one there may be nothing, or one that isn't clear for a moment)
        let behind = end.is_none() && last < theirs.len();
        if unclear > 0 && stood < UNCLEAR_S || behind && stood < BEHIND_S {
            return Act::Wait;
        }
        // (the same unclear one is in sight again and again: the most there were at once)
        r.unsure = r.unsure.max(unclear);
        if end.is_some() || self.stuck >= STUCK || cells.is_empty() {
            return self.next(now);
        }
        self.turn(cells, -1, now)
    }

    fn turn(&mut self, cells: &[Cell], by: i32, now: f64) -> Act {
        (self.before, self.turned, self.reading) = (Some(cells.to_vec()), now, None);
        Act::Wheel(by)
    }

    fn next(&mut self, now: f64) -> Act {
        (self.shelf, self.top, self.stuck, self.before, self.last, self.reading) = (self.shelf + 1, false, 0, None, None, None);
        if self.shelf < self.blanks.len() {
            return self.act(For::Shelf(self.shelf), Act::Toward, now);
        }
        Act::End(Stop::Done)
    }
}

/// The same pictures at the same places. What isn't clear says nothing.
fn still(a: &[Cell], b: &[Cell]) -> bool {
    let other = |c: &Cell, d: &Cell| matches!((c.what, d.what), (What::Have(i), What::Have(j)) if i != j);
    a.len() == b.len() && a.iter().zip(b).all(|(c, d)| c.column == d.column && (c.y - d.y).abs() < 7.0 && !other(c, d) && (c.what == What::Locked) == (d.what == What::Locked))
}

fn same(a: &Up, b: &Up) -> bool {
    match (a, b) {
        (Up::Shelf(Some(a)), Up::Shelf(Some(b))) => still(a, b),
        _ => a == b,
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
        /// Which list is open.
        Shelf(usize),
    }

    /// A list as the game has it: so many columns, its rows so far apart, and what stands in it in which order: what the player
    /// has first.
    struct List {
        columns: usize,
        pitch: f64,
        high: f64,
        has: Vec<usize>,
        locked: usize,
        y: f64,
        goal: f64,
    }

    impl List {
        fn end(&self) -> f64 {
            ((self.has.len() + self.locked).div_ceil(self.columns) as f64 * self.pitch - self.high).max(0.0)
        }
    }

    struct Game {
        lists: Vec<List>,
        at: At,
        to: Option<(At, f64)>,
        slow: f64,
        notch: f64,
        blind: u64,
        wanted: usize,
        dice: Dice,
    }

    impl Game {
        fn new(seed: u64) -> Game {
            let mut dice = Dice(seed * 7919 + 13);
            let share = [0, 5, 40, 90, 100][dice.below(5) as usize];
            let kinds = [(4, 230.0, 1098.0, 51), (4, 230.0, 1098.0, 41), (1, 408.0, 1553.0, 35), (1, 165.0, 1275.0, 20), (1, 165.0, 1416.0, 7), (1, 141.0, 1275.0, 31), (1, 141.0, 1275.0, 68)];
            let lists = kinds.iter().map(|(columns, pitch, high, n)| {
                let mut all: Vec<usize> = (0..*n).collect();
                // (the game puts them in no order)
                for i in 0..all.len() {
                    let j = dice.below(all.len() as u64) as usize;
                    all.swap(i, j);
                }
                let has: Vec<usize> = all.into_iter().filter(|_| dice.below(100) < share).collect();
                List { columns: *columns, pitch: *pitch, high: *high, locked: n - has.len(), has, y: 0.0, goal: 0.0 }
            }).collect();
            let at = [At::World, At::World, At::OtherPage, At::Menu, At::Shelf(dice.below(7) as usize)][dice.below(5) as usize];
            let (slow, notch) = (0.05 + dice.below(60) as f64 / 100.0, [862.0, 512.0, 300.0, 700.0][dice.below(4) as usize]);
            Game { lists, at, to: None, slow, notch, blind: [0, 60, 20][dice.below(3) as usize], wanted: 0, dice }
        }

        fn tick(&mut self, now: f64, dt: f64) {
            if let Some((to, when)) = self.to && now >= when {
                (self.at, self.to) = (to, None);
                if let At::Shelf(i) = to {
                    // (it opens where the chosen one is)
                    let y = self.dice.below(1000) as f64 / 1000.0 * self.lists[i].end();
                    (self.lists[i].y, self.lists[i].goal) = (y, y);
                }
            }
            for l in &mut self.lists {
                l.y += (l.goal - l.y) * (dt * 9.0).min(1.0);
                if (l.goal - l.y).abs() < 2.0 {
                    l.y = l.goal;
                }
            }
        }

        fn look(&mut self) -> Up {
            if self.to.is_some() || self.dice.one_in(self.blind * 3) {
                return Up::Nothing;
            }
            match self.at {
                At::World | At::OtherPage => Up::Nothing,
                At::Menu => Up::Menu,
                At::Shelf(i) if i != self.wanted => Up::Elsewhere,
                At::Shelf(i) => {
                    let l = &self.lists[i];
                    let mut cells = vec![];
                    for n in 0..l.has.len() + l.locked {
                        let y = l.pitch * ((n / l.columns) as f64 + 0.5) - l.y;
                        if y < l.pitch * 0.4 || y > l.high - l.pitch * 0.4 {
                            continue;
                        }
                        let what = if n >= l.has.len() { What::Locked } else if self.dice.one_in(self.blind) { What::Unknown } else { What::Have(l.has[n]) };
                        cells.push(Cell { row: 0, column: n % l.columns, y, what });
                    }
                    Up::Shelf((!cells.is_empty()).then_some(cells))
                }
            }
        }

        fn act(&mut self, act: Act, now: f64) {
            if self.to.is_some() {
                return;
            }
            match (act, self.at) {
                (Act::Escape, At::World) => self.to = Some((At::Menu, now + self.slow)),
                (Act::Escape, _) => self.to = Some((At::World, now + self.slow)),
                (Act::Menu, At::Menu) => self.to = Some((At::Shelf(self.dice.below(7) as usize), now + self.slow)),
                (Act::Toward, At::Shelf(_)) => self.to = Some((At::Shelf(self.wanted), now + self.slow / 2.0)),
                (Act::Wheel(n), At::Shelf(i)) => {
                    let l = &mut self.lists[i];
                    l.goal = (l.goal - f64::from(n) * self.notch).clamp(0.0, l.end());
                }
                _ => {}
            }
        }
    }

    fn walk(g: &mut Game) -> (Walk, Stop, f64) {
        let mut w = Walk::new(vec![0; g.lists.len()], 0.0);
        let mut now = 0.0;
        loop {
            let wait = if g.dice.one_in(40) { 80 + g.dice.below(300) } else { 30 + g.dice.below(40) };
            for _ in 0..wait.div_ceil(5) {
                now += 0.005;
                g.tick(now, 0.005);
            }
            g.wanted = w.shelf;
            let up = g.look();
            let act = w.step(&up, false, now);
            g.wanted = w.shelf;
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
    fn every_players_lists_are_read_whole() {
        let (mut slowest, mut all) = (0.0f64, 0.0);
        let games = if cfg!(debug_assertions) { 60 } else { 400 };
        for seed in 0..games {
            let mut g = Game::new(seed);
            let about = format!("game {seed}: at {:?}, {:.2} s a page, {} px a notch, blind {}", g.at, g.slow, g.notch, g.blind);
            let (w, end, took) = walk(&mut g);
            assert_eq!(end, Stop::Done, "{about} after {took:.0} s");
            for (i, (r, l)) in w.read.iter().zip(&g.lists).enumerate() {
                assert_eq!(r.has, l.has.iter().copied().collect(), "{about}, list {i}, {} unsure", r.unsure);
            }
            slowest = slowest.max(took);
            all += took;
        }
        println!("the slowest took {slowest:.0} s, in the middle {:.0} s", all / games as f64);
        assert!(slowest < 200.0, "{slowest:.0} s");
    }
}
