//! The walk through lists that stand on several pages of one screen: the profile's avatars, frames, titles and cards, the treasures of
//! Operation: Egg Heist, the clothes. Here is only what to do next, told by what a picture of the game shows: nothing in here
//! touches the game. In each list what the player has stands first: it is read from its top down to its first lock.
//! Where the game puts a list's things in an order of its own, that order is the proof: what stands against it isn't counted, and
//! what the pictures alone leave open is told when only one thing can stand there.

use alogs_reader::gallery::{Cell, What};
use std::collections::{BTreeMap, BTreeSet};

/// What is seen counts once it stood so long, and in so many pictures.
const STOOD_S: f64 = 0.06;
const STOOD: usize = 3;
/// The same thing is done again after so long without an answer, and so often at most.
const AGAIN_S: f64 = 1.5;
const TRIES: usize = 6;
/// Nothing of it is in sight: so long it may be on its way; so long a screen takes at most to come up after a click; and so long Esc
/// may take, which closes what is open or brings up the game's menu. So often at most.
const START_S: f64 = 0.3;
/// Once one of its pages was there, what can't be told for a moment is mostly still one of them.
const AWAY_S: f64 = 2.0;
const COME_S: f64 = 7.0;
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

/// A list whose things stand in the order of their numbers here: first those that are worn (so many at most), then the others the
/// player has.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Order {
    pub worn: usize,
    pub all: usize,
}

/// What was seen in one place of such a list: what was read there, and what came nearest where nothing was.
#[derive(Clone, Debug, Default)]
struct Slot {
    read: BTreeSet<usize>,
    near: BTreeMap<usize, f64>,
}

pub struct Walk {
    began: f64,
    /// For each list how many of its places are empty although they belong to it: "None", and what has no picture.
    blanks: Vec<usize>,
    /// The order of its things, where the game has one. Mixed: in the other lists locked ones can stand before what the player has.
    orders: Vec<Option<Order>>,
    mixed: bool,
    /// Its places, counted from its upper end, as far as they were seen; and whether some can't be counted.
    slots: BTreeMap<usize, Slot>,
    adrift: bool,
    /// A click toward a list is made again after so long without an answer.
    again: f64,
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
    escaped: bool,
    /// One of its pages was there.
    was_up: bool,
    /// For the log.
    pub repeated: usize,
}

impl Walk {
    pub fn new(blanks: Vec<usize>, now: f64) -> Walk {
        Walk {
            began: now,
            shelf: 0,
            orders: vec![None; blanks.len()],
            mixed: false,
            slots: BTreeMap::new(),
            adrift: false,
            again: AGAIN_S,
            escaped: false,
            was_up: false,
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

    /// The game has an order for these lists (None: one in which locked ones stand between the others), and a click toward one is
    /// made again only after so long.
    pub fn in_order(mut self, orders: Vec<Option<Order>>, again: f64) -> Walk {
        (self.orders, self.mixed, self.again) = (orders, true, again);
        self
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
            Some((w, at, _)) if w == what && now - at < if what == For::Menu { AGAIN_S } else { self.again } => return Act::Wait,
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
            (self.nothing, self.escaped, self.escapes) = (None, false, if matches!(up, Up::Menu) { self.escapes } else { 0 });
            self.was_up = *up != Up::Menu;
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
        let wait = if self.escaped { ESCAPE_S } else if self.doing.is_some() { COME_S } else if self.was_up { AWAY_S } else { START_S };
        if looks + 1 < STOOD || now - since < wait {
            return Act::Wait;
        }
        if self.escapes >= ESCAPES {
            return Act::End(Stop::Lost);
        }
        (self.nothing, self.doing, self.escaped, self.was_up, self.escapes) = (Some((now, 0)), None, true, false, self.escapes + 1);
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
        let order = self.orders.get(self.shelf).copied().flatten();
        let mixed = self.mixed && order.is_none();
        let end = cells.iter().position(|c| c.what == What::Locked && !mixed).or_else(|| ends(cells).filter(|_| self.mixed && stood >= BEHIND_S));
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
        if order.is_some() && !self.place(&cells[..end.unwrap_or(cells.len())], cells.iter().map(|c| c.column).max().unwrap_or(0) + 1) {
            // (nothing in sight is known from before: another picture may say more)
            if stood < UNCLEAR_S {
                return Act::Wait;
            }
            self.adrift = true;
        }
        if end.is_some() || self.stuck >= STUCK || cells.is_empty() {
            return self.next(now);
        }
        self.turn(cells, -1, now)
    }

    fn turn(&mut self, cells: &[Cell], by: i32, now: f64) -> Act {
        (self.before, self.turned, self.reading) = (Some(cells.to_vec()), now, None);
        Act::Wheel(by)
    }

    /// Puts what is in sight into the list's places: where it stands is known by what was seen before. False: nothing was.
    fn place(&mut self, cells: &[Cell], columns: usize) -> bool {
        let at = |c: &Cell| c.row * columns + c.column;
        let first = if self.slots.is_empty() { Some(0) } else {
            let mut votes: BTreeMap<usize, usize> = BTreeMap::new();
            for c in cells {
                let like = match c.what { What::Have(i) => vec![i], _ => alike(c.near.iter().flatten().copied()) };
                for (p, s) in self.slots.iter().filter(|(p, _)| **p >= at(c) && (**p - at(c)) % columns == 0) {
                    let theirs = if s.read.is_empty() { alike(s.near.iter().map(|(i, d)| (*i, *d))) } else { s.read.iter().copied().collect() };
                    if like.iter().any(|i| theirs.contains(i)) {
                        // (what is read for certain says more than what only looks alike)
                        *votes.entry(p - at(c)).or_default() += if matches!(c.what, What::Have(_)) && !s.read.is_empty() { 3 } else { 1 };
                    }
                }
            }
            votes.into_iter().max_by_key(|v| v.1).map(|v| v.0)
        };
        let Some(first) = first else { return cells.is_empty() };
        for c in cells {
            let slot = self.slots.entry(first + at(c)).or_default();
            match c.what {
                What::Have(i) => { slot.read.insert(i); }
                _ => c.near.iter().flatten().for_each(|(i, d)| { let v = slot.near.entry(*i).or_insert(*d); *v = v.min(*d); }),
            }
        }
        true
    }

    fn next(&mut self, now: f64) -> Act {
        if let Some(order) = self.orders.get(self.shelf).copied().flatten() {
            let slots = std::mem::take(&mut self.slots);
            let places: Vec<Slot> = (0..slots.keys().next_back().map_or(0, |l| l + 1)).map(|i| slots.get(&i).cloned().unwrap_or_default()).collect();
            let told = settled(&places, order);
            let blank = self.blanks[self.shelf];
            let r = &mut self.read[self.shelf];
            let adrift = std::mem::take(&mut self.adrift);
            if !adrift {
                r.has = told.iter().flatten().copied().collect();
                r.unsure = told.iter().filter(|t| t.is_none()).count().saturating_sub(blank);
            }
        }
        (self.shelf, self.top, self.stuck, self.before, self.last, self.reading) = (self.shelf + 1, false, 0, None, None, None);
        if self.shelf < self.blanks.len() {
            return self.act(For::Shelf(self.shelf), Act::Toward, now);
        }
        Act::End(Stop::Done)
    }
}

/// The pictures that come about as near as the nearest one.
fn alike(near: impl Iterator<Item = (usize, f64)> + Clone) -> Vec<usize> {
    let best = near.clone().map(|n| n.1).fold(f64::MAX, f64::min);
    near.filter(|n| n.1 <= best + 1.0 && n.1 <= OPEN).map(|n| n.0).collect()
}

/// Where a list ends without a lock: nothing but empty places follow.
fn ends(cells: &[Cell]) -> Option<usize> {
    let last = cells.iter().rposition(|c| c.what != What::Empty)?;
    (last + 1 < cells.len() && cells.iter().any(|c| matches!(c.what, What::Have(_)))).then_some(last + 1)
}

/// Between its neighbours in the order a thing may fit a little less well, and has to fit by so much better than another one could.
const FITS: f64 = 32.0;
const RATHER: f64 = 3.0;
/// What is left open costs so much.
const OPEN: f64 = 33.0;
/// The same among those that are worn, where the order says nothing.
const WORN_FITS: f64 = 24.0;
const WORN_RATHER: f64 = 6.0;
/// So many ways at most are looked through.
const WAYS: usize = 4000;

/// Some places side by side in a list that has an order, and each thing once: what is read in each, and what came nearest where
/// nothing was. What stands in each of them.
pub fn in_order(places: &[(Option<usize>, Vec<(usize, f64)>)], all: usize) -> Vec<Option<usize>> {
    let slots: Vec<Slot> = places.iter().map(|(read, near)| Slot { read: read.iter().copied().collect(), near: near.iter().copied().collect() }).collect();
    settled(&slots, Order { worn: 0, all })
}

/// What stands in each place of a list that has an order.
fn settled(slots: &[Slot], order: Order) -> Vec<Option<usize>> {
    let mut places: BTreeMap<usize, usize> = BTreeMap::new();
    slots.iter().flat_map(|s| &s.read).for_each(|i| *places.entry(*i).or_default() += 1);
    // (each thing stands in one place only, and in each place one thing)
    let mut told: Vec<Option<usize>> = slots.iter().map(|s| match s.read.len() { 1 => s.read.first().copied().filter(|i| places[i] == 1), _ => None }).collect();
    // where the worn ones end: the numbers begin anew there. Without that it is known only how many there can be
    let known: Vec<(usize, usize)> = told.iter().enumerate().filter_map(|(p, t)| Some((p, (*t)?))).collect();
    let turn = known.windows(2).find(|w| w[0].0 < order.worn && w[1].1 < w[0].1).map(|w| (w[0].0, w[1].0));
    let (worn, rest) = turn.unwrap_or((0, order.worn));
    // what stands against the order isn't counted: as few as can be
    for part in [0..if turn.is_some() { worn + 1 } else { 0 }, rest..told.len()] {
        let there: Vec<(usize, usize)> = part.filter_map(|p| Some((p, (*told.get(p)?)?))).collect();
        let keeps = rising(&there.iter().map(|t| t.1).collect::<Vec<_>>());
        there.iter().zip(keeps).filter(|k| !k.1).for_each(|((p, _), _)| told[*p] = None);
    }
    loop {
        let before = told.clone();
        let mut p = 0;
        while p < told.len() {
            let end = (p..told.len()).find(|q| told[*q].is_some()).unwrap_or(told.len());
            if p == end {
                p += 1;
                continue;
            }
            let taken: BTreeSet<usize> = told.iter().flatten().copied().collect();
            // on both sides of it the order holds: among the worn ones, or among the others
            let among = order.worn == 0 || p > 0 && (turn.is_some() && end <= worn || p > rest && (turn.is_some() || p > order.worn));
            if among {
                let low = p.checked_sub(1).and_then(|q| told[q]).map_or(0, |l| l + 1);
                let high = told.get(end).copied().flatten().unwrap_or(order.all);
                let free: Vec<usize> = (low..high).filter(|i| !taken.contains(i)).collect();
                if free.len() == end - p && end < told.len() {
                    (p..end).zip(free).for_each(|(q, i)| told[q] = Some(i));
                } else {
                    between(&slots[p..end], &free).into_iter().enumerate().for_each(|(k, t)| told[p + k] = t);
                }
            } else {
                for q in p..end.min(order.worn + 1) {
                    let mut near: Vec<(f64, usize)> = slots[q].near.iter().filter(|(i, _)| !told.contains(&Some(**i))).map(|(i, d)| (*d, *i)).collect();
                    near.sort_by(|a, b| a.0.total_cmp(&b.0));
                    told[q] = near.first().filter(|n| n.0 <= WORN_FITS && near.get(1).is_none_or(|m| m.0 - n.0 >= WORN_RATHER)).map(|n| n.1);
                }
            }
            p = end;
        }
        if told == before {
            return told;
        }
    }
}

/// Some places side by side, and what can stand in them, in this order: what all the ways agree on that fit about as well as the
/// best one.
fn between(slots: &[Slot], free: &[usize]) -> Vec<Option<usize>> {
    let mut ways: Vec<(f64, Vec<Option<usize>>)> = vec![(0.0, vec![])];
    for slot in slots {
        let mut next = vec![];
        for (cost, way) in &ways {
            let low = way.iter().flatten().last().copied();
            next.push((cost + OPEN, way.iter().copied().chain([None]).collect::<Vec<_>>()));
            for (i, d) in slot.near.iter().filter(|(i, d)| **d <= FITS && free.contains(i) && low.is_none_or(|l| **i > l)) {
                next.push((cost + d, way.iter().copied().chain([Some(*i)]).collect()));
            }
        }
        let best = next.iter().map(|w| w.0).fold(f64::MAX, f64::min);
        next.retain(|w| w.0 <= best + OPEN + RATHER);
        if next.len() > WAYS {
            return vec![None; slots.len()];
        }
        ways = next;
    }
    let best = ways.iter().map(|w| w.0).fold(f64::MAX, f64::min);
    let good: Vec<&Vec<Option<usize>>> = ways.iter().filter(|w| w.0 < best + RATHER).map(|w| &w.1).collect();
    (0..slots.len()).map(|k| good[0][k].filter(|i| good.iter().all(|w| w[k] == Some(*i)))).collect()
}

/// Which of some numbers belong to the longest row of rising ones.
fn rising(all: &[usize]) -> Vec<bool> {
    let mut best: Vec<(usize, Option<usize>)> = vec![];
    for (i, n) in all.iter().enumerate() {
        let before = (0..i).filter(|j| all[*j] < *n).max_by_key(|j| best[*j].0);
        best.push((before.map_or(1, |j| best[j].0 + 1), before));
    }
    let mut keeps = vec![false; all.len()];
    let mut at = (0..all.len()).max_by_key(|i| best[*i].0);
    while let Some(i) = at {
        keeps[i] = true;
        at = best[i].1;
    }
    keeps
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
        /// It has an order; and its first place is for none.
        ordered: bool,
        none: usize,
    }

    impl List {
        fn end(&self) -> f64 {
            ((self.none + self.has.len() + self.locked).div_ceil(self.columns) as f64 * self.pitch - self.high).max(0.0)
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
                List { columns: *columns, pitch: *pitch, high: *high, locked: n - has.len(), has, y: 0.0, goal: 0.0, ordered: false, none: 0 }
            }).collect();
            let at = [At::World, At::World, At::OtherPage, At::Menu, At::Shelf(dice.below(7) as usize)][dice.below(5) as usize];
            let (slow, notch) = (0.05 + dice.below(60) as f64 / 100.0, [862.0, 512.0, 300.0, 700.0][dice.below(4) as usize]);
            Game { lists, at, to: None, slow, notch, blind: [0, 60, 20][dice.below(3) as usize], wanted: 0, dice }
        }

        /// The wardrobe: lists with an order, in which what is worn stands first.
        fn wardrobe(seed: u64) -> Game {
            let mut g = Game::new(seed);
            let share = [3, 30, 70, 95, 100][g.dice.below(5) as usize];
            g.lists = [(34, 1, 0), (13, 1, 0), (24, 1, 0), (13, 1, 0), (34, 1, 0), (207, 10, 0), (35, 1, 1)].iter().map(|(n, worn, none)| {
                let has: Vec<usize> = (0..*n).filter(|_| g.dice.below(100) < share).collect();
                let mut first: BTreeSet<usize> = BTreeSet::new();
                for _ in 0..g.dice.below(worn + 1) {
                    first.extend(has.get(g.dice.below(has.len() as u64) as usize));
                }
                let has: Vec<usize> = first.iter().copied().chain(has.iter().copied().filter(|i| !first.contains(i))).collect();
                List { columns: 3, pitch: 326.3, high: 1406.0, locked: n - has.len(), has, y: 0.0, goal: 0.0, ordered: true, none: *none }
            }).collect();
            g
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
                    if l.ordered {
                        let all = l.has.len() + l.locked;
                        let rows = (0usize..).map(|r| (r, l.pitch * (r as f64 + 0.5) - l.y)).skip_while(|r| r.1 < 108.0).take_while(|r| r.1 < l.high - 82.0);
                        for (row, (r, y)) in rows.enumerate() {
                            for column in 0..3 {
                                let (what, near) = match (r * 3 + column).checked_sub(l.none) {
                                    None => (What::Unknown, [None; 4]),
                                    Some(n) if n < l.has.len() && self.dice.one_in(self.blind) => (What::Unknown, [None; 4]),
                                    Some(n) if n < l.has.len() => super::tests::told(l.has[n], all, &mut self.dice),
                                    Some(n) if n < all => (What::Locked, [None; 4]),
                                    _ => (What::Empty, [None; 4]),
                                };
                                cells.push(Cell { row, column, y, what, near });
                            }
                        }
                        return Up::Shelf((!cells.is_empty()).then_some(cells));
                    }
                    for n in 0..l.has.len() + l.locked {
                        let y = l.pitch * ((n / l.columns) as f64 + 0.5) - l.y;
                        if y < l.pitch * 0.4 || y > l.high - l.pitch * 0.4 {
                            continue;
                        }
                        let what = if n >= l.has.len() { What::Locked } else if self.dice.one_in(self.blind) { What::Unknown } else { What::Have(l.has[n]) };
                        cells.push(Cell { row: 0, column: n % l.columns, y, what, near: [None; 4] });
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
        let mut w = Walk::new(g.lists.iter().map(|l| l.none).collect(), 0.0);
        if g.lists[0].ordered {
            w = w.in_order(g.lists.iter().map(|l| Some(Order { worn: l.none + if l.has.len() + l.locked > 100 { 10 } else { 1 }, all: l.has.len() + l.locked })).collect(), 6.0);
        }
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
    fn every_players_wardrobe_is_read_and_what_isnt_sure_is_said() {
        let (mut slowest, mut all, mut things, mut open) = (0.0f64, 0.0, 0, 0);
        let games = if cfg!(debug_assertions) { 40 } else { 300 };
        for seed in 0..games {
            let mut g = Game::wardrobe(seed);
            let about = format!("game {seed}: at {:?}, {:.2} s a page, {} px a notch, blind {}", g.at, g.slow, g.notch, g.blind);
            let (w, end, took) = walk(&mut g);
            assert_eq!(end, Stop::Done, "{about} after {took:.0} s");
            for (i, (r, l)) in w.read.iter().zip(&g.lists).enumerate() {
                let has: BTreeSet<usize> = l.has.iter().copied().collect();
                assert!(r.has.is_subset(&has), "{about}, list {i}: {:?} aren't there", r.has.difference(&has).collect::<Vec<_>>());
                assert_eq!(r.has.len() + r.unsure, has.len(), "{about}, list {i}: {} of {}", r.has.len(), has.len());
                things += has.len();
                open += r.unsure;
            }
            slowest = slowest.max(took);
            all += took;
        }
        println!("the slowest wardrobe took {slowest:.0} s, in the middle {:.0} s; {open} of {things} stay open", all / games as f64);
        assert!(slowest < 300.0 && open * 50 < things);
    }

    /// How much the picture of one thing of a list differs from another one's: some are the same, some nearly.
    fn differs(a: usize, b: usize) -> f64 {
        let (a, b) = (a.min(b), a.max(b));
        match (a, b) {
            _ if a == b => 0.0,
            (37, 38) | (55, 56) | (106, 107) => 0.0,
            (4, 5) | (7, 9) | (60, 61) => 4.5,
            _ => 30.0 + ((a * 31 + b * 17) % 23) as f64,
        }
    }

    /// What the reader says of a place where this stands.
    fn told(has: usize, all: usize, dice: &mut Dice) -> (What, [Option<(usize, f64)>; 4]) {
        // (one that the pointer was on, or that is see-through, fits less well)
        let own = if dice.one_in(25) { 24.5 + dice.below(60) as f64 / 10.0 } else { 5.0 + dice.below(150) as f64 / 10.0 };
        let mut near: Vec<(f64, usize)> = (0..all).map(|i| (own + differs(has, i), i)).collect();
        near.sort_by(|a, b| a.0.total_cmp(&b.0));
        let what = if near[0].0 <= 24.0 && near[1].0 - near[0].0 >= 8.0 { What::Have(near[0].1) } else { What::Unknown };
        let mut best = [None; 4];
        best.iter_mut().zip(&near).for_each(|(b, (d, i))| *b = Some((*i, *d)));
        (what, if what == What::Unknown { best } else { [None; 4] })
    }

    #[test]
    fn the_order_tells_what_the_pictures_leave_open_and_nothing_wrong() {
        let (mut all_there, mut open, mut single) = (0, 0, 0);
        for seed in 0..if cfg!(debug_assertions) { 300 } else { 4000 } {
            let mut dice = Dice(seed * 104_729 + 7);
            let (all, share) = (207, [5, 40, 80, 97][dice.below(4) as usize]);
            let has: Vec<usize> = (0..all).filter(|_| dice.below(100) < share).collect();
            let mut worn: BTreeSet<usize> = BTreeSet::new();
            for _ in 0..dice.below(11) {
                worn.extend(has.get(dice.below(has.len() as u64) as usize));
            }
            let list: Vec<usize> = worn.iter().copied().chain(has.iter().copied().filter(|i| !worn.contains(i))).collect();
            let slots: Vec<Slot> = list.iter().map(|i| {
                let mut s = Slot::default();
                if !dice.one_in(400) {
                    let (what, near) = told(*i, all, &mut dice);
                    if let What::Have(i) = what { s.read.insert(i); }
                    s.near = near.into_iter().flatten().collect();
                }
                s
            }).collect();
            let said = settled(&slots, Order { worn: 10, all });
            for (p, (t, i)) in said.iter().zip(&list).enumerate() {
                assert!(t.is_none_or(|t| t == *i), "game {seed}, place {p}: {i} was read as {t:?}; worn {worn:?}");
                all_there += 1;
                let twin = [(37, 38), (55, 56), (106, 107)].iter().any(|(a, b)| (i == a || i == b) && has.contains(a) != has.contains(b));
                if t.is_none() { if twin { single += 1; } else { open += 1; } }
            }
        }
        println!("of {all_there} things {open} stay open, and {single} that have a twin the player doesn't have");
        assert!(open * 100 < all_there, "{open} of {all_there}");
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
