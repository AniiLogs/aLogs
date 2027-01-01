//! The walk through the game's Journey Journal (journal.rs). Here is only what to do next, told by what a picture of the game
//! shows: nothing in here touches the game. It goes by what it sees and not by what it did.
//!
//! The first page says how many pages of each part the player has. Of a part with none, or with all, nothing needs to be opened.
//! In a part's list every entry the player has a page of is a row, so one with a single page is read by its name alone. One with
//! several is clicked, and each of the pages the player has of it is turned to: a number below them only counts what is there, so
//! which page it is, is told by its title and text. At the end a part's pages are counted: only when there are as many as the
//! game says is the part read for certain.

use alogs_reader::journal::{Covers, Journal, List, PARTS, Pages, Row};
use std::collections::{BTreeMap, BTreeSet};

/// So long after a click or a key nothing that is seen counts, and what is seen then counts once it stood so long.
const AFTER_S: f64 = 0.06;
const WHEEL_S: f64 = 0.14;
const STOOD_S: f64 = 0.09;
const STILL_PX: f64 = 3.0;
/// The same thing is done again after so long without an answer, and so often at most.
const AGAIN_S: f64 = 1.6;
const TRIES: usize = 5;
/// Nothing of the Journal is in sight: so long it may be on its way, and so long a key's answer may take.
const START_S: f64 = 0.4;
const LOST_S: f64 = 2.0;
const KEY_S: f64 = 3.5;
const ESCAPE_S: f64 = 1.3;
/// The Log's key is pressed so often, with Esc in between.
const CALLS: usize = 3;
/// What isn't clear on a page that stands still gets so long.
const UNCLEAR_S: f64 = 1.2;
/// A list that isn't moved by so many turns of the wheel has ended.
const STUCK: usize = 2;
/// A part that doesn't add up is gone through so often.
const ROUNDS: usize = 2;
const TO_TOP: i32 = 60;
/// Of a list's rows so many stay in sight when it is moved on.
const KEEP: f64 = 2.0;
const NOTCHES_MAX: i32 = 6;
/// Nobody's Journal takes so long.
const LIMIT_S: f64 = 300.0;

/// What a picture shows.
#[derive(Clone, Debug, PartialEq)]
pub enum Up {
    /// The world, a page that isn't one of these, or one that is just coming.
    Nothing,
    /// The Log, and its button to the Journal.
    Log((f64, f64)),
    Covers(Covers),
    /// The page of one part, read as the part the walk opened last; with the open entry's signs, and which of its pages is open.
    Part { list: List, pages: Option<Pages>, open: Option<i64> },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stop {
    Done,
    /// The Log didn't come.
    Lost,
    Stuck,
    TimeUp,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Act {
    Wait,
    /// A place in the window.
    Click((f64, f64)),
    /// A row of the list, by its middle.
    Row(f64),
    /// The wheel over the list, in notches: below 0 is down.
    Wheel(i32),
    /// The Log's key.
    Shortcut,
    Escape,
    End(Stop),
}

/// What a click or a key is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum For {
    Journal,
    Back,
    Part(usize),
    Row(usize),
    Page(usize, usize),
}

/// How a part was read.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Found {
    /// How many pages of it the player has, as the game says; without that, as they were found.
    pub have: usize,
    pub ids: BTreeSet<i64>,
    /// How many of them couldn't be told.
    pub unsure: usize,
}

/// A part's list on the way through it.
#[derive(Debug, Default)]
struct Way {
    ids: BTreeSet<i64>,
    /// Entries with several pages that were opened, or that stayed unclear.
    read: BTreeSet<usize>,
    round: usize,
    /// The list as it stood before the wheel was turned, how often it didn't move, and how far a notch moves it.
    before: Option<Vec<Row>>,
    stuck: usize,
    notch: Option<f64>,
    turned: i32,
}

/// An entry with several pages that is open: which of them were read.
#[derive(Debug)]
struct Opened {
    entry: usize,
    got: BTreeMap<usize, i64>,
}

pub struct Walk {
    began: f64,
    /// The part whose list is open, as far as the walk knows.
    pub part: Option<usize>,
    counts: [Option<usize>; PARTS],
    counted: bool,
    pub found: [Option<Found>; PARTS],
    way: Way,
    opened: Option<Opened>,
    last: Option<(Up, f64)>,
    /// What was done last, when, how often, and until when nothing counts.
    doing: Option<(For, f64, usize)>,
    quiet: f64,
    pause: f64,
    nothing: Option<f64>,
    calls: usize,
    escaped: bool,
    /// For the log: how often a part was gone through again, and how many clicks were made again.
    pub again: usize,
    pub repeated: usize,
}

impl Walk {
    pub fn new(now: f64) -> Walk {
        Walk {
            began: now,
            part: None,
            counts: [None; PARTS],
            counted: false,
            found: Default::default(),
            way: Way::default(),
            opened: None,
            last: None,
            doing: None,
            quiet: now,
            pause: 0.0,
            nothing: None,
            calls: 0,
            escaped: false,
            again: 0,
            repeated: 0,
        }
    }

    /// How many pages are found so far.
    pub fn past(&self) -> usize {
        self.found.iter().flatten().map(|f| f.ids.len()).sum::<usize>() + self.way.ids.len()
    }

    /// Since when the same is up; None: not yet.
    fn stands(&mut self, up: &Up, now: f64) -> f64 {
        match &self.last {
            Some((was, since)) if same(was, up) => now - since,
            _ => {
                self.last = Some((up.clone(), now));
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
        self.waits(AFTER_S, now);
        act
    }

    fn waits(&mut self, pause: f64, now: f64) {
        (self.pause, self.quiet) = (pause, now + pause);
    }

    /// What was asked for last is done only now: clicks and the wheel take their time.
    pub fn made(&mut self, now: f64) {
        self.quiet = now + self.pause;
        if let Some(d) = &mut self.doing {
            d.1 = now;
        }
    }

    /// The last click was made before, and nothing came of it.
    pub fn repeats(&self) -> bool {
        self.doing.is_some_and(|d| d.2 > 1)
    }

    /// What was read of the part that is open now, when the walk ends in the middle of it.
    pub fn partly(&self) -> Option<(usize, Found)> {
        let part = self.part.filter(|p| self.found[*p].is_none())?;
        let have = self.counts[part].filter(|n| (1..=*n).contains(&self.way.ids.len()))?;
        Some((part, Found { have, ids: self.way.ids.clone(), unsure: 0 }))
    }

    pub fn step(&mut self, up: &Up, j: &Journal, now: f64) -> Act {
        if now - self.began > LIMIT_S {
            return Act::End(Stop::TimeUp);
        }
        if now < self.quiet {
            return Act::Wait;
        }
        let stood = self.stands(up, now);
        if *up != Up::Nothing {
            (self.nothing, self.calls, self.escaped) = (None, 0, false);
        }
        match up {
            Up::Nothing => self.call(now),
            Up::Log(at) if stood >= STOOD_S => self.act(For::Journal, Act::Click(*at), now),
            Up::Covers(c) if stood >= STOOD_S => self.covers(c, j, stood, now),
            Up::Part { list, pages, open } if stood >= STOOD_S => self.list(list, pages.as_ref(), *open, j, stood, now),
            _ => Act::Wait,
        }
    }

    /// Nothing of the Journal is up: the Log's key, and where that does nothing, Esc first.
    fn call(&mut self, now: f64) -> Act {
        let first = self.nothing.is_none();
        let since = *self.nothing.get_or_insert(now);
        let wait = match (self.calls, self.escaped) {
            (0, _) if self.doing.is_none() => START_S,
            (0, _) => LOST_S,
            (_, false) => KEY_S,
            _ => ESCAPE_S,
        };
        if first || now - since < wait {
            return Act::Wait;
        }
        self.nothing = Some(now);
        if self.calls > 0 && !self.escaped {
            if self.calls >= CALLS {
                return Act::End(Stop::Lost);
            }
            self.escaped = true;
            return Act::Escape;
        }
        (self.calls, self.escaped) = (self.calls + 1, false);
        self.doing = None;
        Act::Shortcut
    }

    fn covers(&mut self, c: &Covers, j: &Journal, stood: f64, now: f64) -> Act {
        if c.counts.iter().any(Option::is_none) && stood < UNCLEAR_S {
            return Act::Wait;
        }
        (self.counts, self.counted, self.part) = (c.counts, true, None);
        for part in 0..PARTS {
            if self.found[part].is_some() {
                continue;
            }
            match c.counts[part] {
                Some(0) => self.found[part] = Some(Found::default()),
                Some(n) if n == j.of(part) => {
                    let ids = j.parts[part].iter().flat_map(|e| &e.pages).map(|p| p.id).collect();
                    self.found[part] = Some(Found { have: n, ids, unsure: 0 });
                }
                _ => {
                    let act = self.act(For::Part(part), Act::Click(c.cards[part]), now);
                    if matches!(act, Act::Click(_)) {
                        (self.part, self.way, self.opened) = (Some(part), Way::default(), None);
                    } else {
                        self.part = Some(part);
                    }
                    return act;
                }
            }
        }
        Act::End(Stop::Done)
    }

    fn list(&mut self, list: &List, pages: Option<&Pages>, open: Option<i64>, j: &Journal, stood: f64, now: f64) -> Act {
        // (begun on a part's page: how many there are stands on the page before it)
        let Some(part) = self.part.filter(|p| self.counted && self.found[*p].is_none()) else {
            return self.act(For::Back, Act::Escape, now);
        };
        // the same number in both places, or none
        let have = match (self.counts[part], list.count) {
            (Some(a), Some(b)) if a != b => None,
            (a, b) => a.or(b),
        };
        let entries = &j.parts[part];
        if let Some(o) = self.opened.take() {
            return self.turn(o, list, pages, open, j, part, stood, now);
        }
        for e in list.rows.iter().filter_map(|r| r.entry) {
            if let [one] = &entries[e].pages[..] {
                self.way.ids.insert(one.id);
            }
        }
        if let Some(row) = list.rows.iter().find(|r| r.whole && r.entry.is_some_and(|e| entries[e].pages.len() > 1 && !self.way.read.contains(&e))) {
            let entry = row.entry.unwrap_or_default();
            self.opened = Some(Opened { entry, got: BTreeMap::new() });
            self.doing = None;
            return if row.chosen { Act::Wait } else { self.act(For::Row(entry), Act::Row(row.middle), now) };
        }
        if have == Some(self.way.ids.len()) {
            return self.close(part, have, now);
        }
        // (a name that isn't clear yet may be in a moment)
        if list.rows.iter().any(|r| r.whole && r.entry.is_none()) && stood < UNCLEAR_S {
            return Act::Wait;
        }
        self.on(part, list, have, now)
    }

    /// An entry with several pages is open, or on its way: read the open page, and turn to the next that wasn't read.
    #[allow(clippy::too_many_arguments)]
    fn turn(&mut self, mut o: Opened, list: &List, pages: Option<&Pages>, open: Option<i64>, j: &Journal, part: usize, stood: f64, now: f64) -> Act {
        let all = &j.parts[part][o.entry].pages;
        let row = list.rows.iter().find(|r| r.entry == Some(o.entry));
        let give_up = |w: &mut Walk| {
            w.way.read.insert(o.entry);
            (w.opened, w.doing) = (None, None);
            Act::Wait
        };
        match row {
            Some(r) if r.chosen => {}
            // (out of sight, or its name isn't clear any more)
            None => return if stood < UNCLEAR_S { self.keep(o) } else { give_up(self) },
            Some(r) => {
                let (entry, at) = (o.entry, r.middle);
                self.opened = Some(o);
                return self.act(For::Row(entry), Act::Row(at), now);
            }
        }
        let (Some(p), Some(id)) = (pages, open) else { return if stood < UNCLEAR_S { self.keep(o) } else { give_up(self) } };
        o.got.insert(p.nth, id);
        // as many as there are: all of them, without turning to each
        let ids: BTreeSet<i64> = if p.of == all.len() { all.iter().map(|p| p.id).collect() } else { o.got.values().copied().collect() };
        if p.of == all.len() || o.got.len() == p.of {
            if ids.len() == p.of {
                self.way.ids.extend(ids);
            }
            return give_up(self);
        }
        // in a book only the next page can be turned to
        let next = if p.book { Some(p.nth + 1).filter(|n| *n < p.of) } else { (0..p.of).find(|n| !o.got.contains_key(n)) };
        let Some(next) = next else { return give_up(self) };
        let (entry, at) = (o.entry, p.to[if p.book { p.nth } else { next }]);
        self.opened = Some(o);
        self.act(For::Page(entry, next), Act::Click(at), now)
    }

    fn keep(&mut self, o: Opened) -> Act {
        self.opened = Some(o);
        Act::Wait
    }

    /// Everything in sight is read: further down the list; at its end, once more from its top when the numbers don't agree.
    fn on(&mut self, part: usize, list: &List, have: Option<usize>, now: f64) -> Act {
        let w = &mut self.way;
        let mut back = None;
        if let Some(before) = w.before.take() {
            match moved(&before, &list.rows) {
                Some(by) if by.abs() < STILL_PX => w.stuck += 1,
                Some(by) => {
                    w.stuck = 0;
                    if w.turned > 0 && by > 0.0 {
                        w.notch = Some(w.notch.map_or(by / f64::from(w.turned), |n| n.max(by / f64::from(w.turned))));
                    }
                }
                // moved so far that nothing of what was in sight still is: back by half
                None if w.turned > 1 => {
                    back = Some(w.turned / 2);
                    (w.turned, w.stuck) = (0, 0);
                }
                None => w.stuck = 0,
            }
        }
        if let Some(back) = back {
            self.waits(WHEEL_S, now);
            return Act::Wheel(back);
        }
        if w.stuck >= STUCK {
            if have.is_some_and(|n| w.ids.len() != n) && w.round + 1 < ROUNDS {
                self.again += 1;
                self.way = Way { round: w.round + 1, ..Way::default() };
                self.waits(3.0 * WHEEL_S, now);
                return Act::Wheel(TO_TOP);
            }
            return self.close(part, have, now);
        }
        // as far as it goes with some of the rows still in sight
        let long = list.rows.last().zip(list.rows.first()).map_or(0.0, |(a, b)| a.middle - b.middle);
        let turns = w.notch.map_or(1, |n| (((long - KEEP * alogs_reader::journal::PITCH) / n) as i32).clamp(1, NOTCHES_MAX));
        (w.before, w.turned) = (Some(list.rows.clone()), turns);
        self.waits(WHEEL_S, now);
        Act::Wheel(-turns)
    }

    /// The part is gone through.
    fn close(&mut self, part: usize, have: Option<usize>, now: f64) -> Act {
        let ids = std::mem::take(&mut self.way.ids);
        let have = have.unwrap_or(ids.len());
        // (more than the game says: one of them is wrong, and nobody can say which)
        let ids = if ids.len() > have { BTreeSet::new() } else { ids };
        self.found[part] = Some(Found { have, unsure: have - ids.len(), ids });
        (self.way, self.opened, self.doing) = (Way::default(), None, None);
        self.act(For::Back, Act::Escape, now)
    }
}

/// How far the rows went up between two looks at the list. None: nobody of the first is in the second.
fn moved(a: &[Row], b: &[Row]) -> Option<f64> {
    a.iter().filter(|r| r.entry.is_some()).find_map(|r| b.iter().find(|o| o.entry == r.entry).map(|o| r.middle - o.middle))
}

fn same(a: &Up, b: &Up) -> bool {
    match (a, b) {
        (Up::Part { list: a, pages: p, open: o }, Up::Part { list: b, pages: q, open: u }) => {
            let near = |r: &Row, s: &Row| (r.middle - s.middle).abs() <= STILL_PX && (r.whole, r.chosen, r.entry) == (s.whole, s.chosen, s.entry);
            let signs = |p: &Option<Pages>| p.as_ref().map(|p| (p.of, p.nth, p.book));
            a.rows.len() == b.rows.len() && a.rows.iter().zip(&b.rows).all(|(r, s)| near(r, s)) && a.count == b.count && signs(p) == signs(q) && o == u
        }
        (Up::Covers(a), Up::Covers(b)) => a.counts == b.counts,
        (Up::Log(_), Up::Log(_)) => true,
        _ => a == b,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alogs_reader::journal::{Entry, PITCH, Page};

    /// Numbers that look random and are the same in every run.
    struct Dice(u64);
    impl Dice {
        fn next(&mut self) -> u64 {
            self.0 = self.0.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
            self.0 >> 33
        }
        fn below(&mut self, n: u64) -> u64 {
            self.next() % n
        }
        fn one_in(&mut self, n: u64) -> bool {
            self.below(n) == 0
        }
    }

    fn journal() -> Journal {
        let mut id = 100;
        let mut part = |sizes: &[usize]| -> Vec<Entry> {
            let mut entry = |n: usize| {
                let pages = (0..n).map(|_| { id += 1; Page { id, ..Page::default() } }).collect();
                Entry { name: format!("entry {id}"), pages }
            };
            sizes.iter().map(|n| entry(*n)).collect()
        };
        let many = |n: usize, big: &[(usize, usize)]| -> Vec<usize> { (0..n).map(|i| big.iter().find(|b| b.0 == i).map_or(1, |b| b.1)).collect() };
        Journal {
            parts: [part(&many(51, &[(0, 5), (17, 4), (18, 3), (21, 3), (25, 9), (26, 7), (27, 6), (28, 5)])), part(&many(42, &[(12, 4), (13, 6), (14, 5), (15, 2), (30, 3), (31, 4)])), part(&many(68, &[]))],
        }
    }

    #[derive(Clone, Copy, Debug, PartialEq)]
    enum At {
        World,
        Menu,
        Log,
        Covers,
        Part(usize),
    }

    /// The game's Journal as it behaves: pages take their time to come, lists glide, a click on a page that is still coming does
    /// nothing, and now and then a picture isn't clear.
    struct Game {
        j: Journal,
        has: BTreeSet<i64>,
        at: At,
        to: Option<(At, f64)>,
        slow: f64,
        /// How many px a notch moves the list, and how long it glides.
        notch: f64,
        y: f64,
        goal: f64,
        entry: usize,
        nth: usize,
        /// The entry and page the right half still shows, until then.
        old: Option<(usize, usize, f64)>,
        blind: u64,
        key: bool,
        dice: Dice,
        clicks: usize,
    }

    const VIEW: f64 = 1760.0;

    impl Game {
        fn new(seed: u64, j: Journal) -> Game {
            let mut dice = Dice(seed * 7919 + 13);
            let share = [0, 3, 40, 70, 95, 100][dice.below(6) as usize];
            let all: Vec<i64> = j.parts.iter().flatten().flat_map(|e| &e.pages).map(|p| p.id).collect();
            let has = all.into_iter().filter(|_| dice.below(100) < share).collect();
            let slow = 0.05 + dice.below(90) as f64 / 100.0;
            let notch = [90.0, 179.25, 300.0, 538.0, 862.0, 1400.0][dice.below(6) as usize];
            let at = [At::World, At::World, At::Menu, At::Log, At::Covers, At::Part(dice.below(3) as usize)][dice.below(6) as usize];
            Game { j, has, at, to: None, slow, notch, y: 0.0, goal: 0.0, entry: 0, nth: 0, old: None, blind: [0, 40, 12][dice.below(3) as usize], key: true, dice, clicks: 0 }
        }

        fn shown(&self, part: usize) -> Vec<usize> {
            self.j.parts[part].iter().enumerate().filter(|(_, e)| e.pages.iter().any(|p| self.has.contains(&p.id))).map(|(i, _)| i).collect()
        }

        fn own(&self, part: usize, entry: usize) -> Vec<i64> {
            self.j.parts[part][entry].pages.iter().map(|p| p.id).filter(|i| self.has.contains(i)).collect()
        }

        fn count(&self, part: usize) -> usize {
            self.j.parts[part].iter().flat_map(|e| &e.pages).filter(|p| self.has.contains(&p.id)).count()
        }

        fn go(&mut self, to: At, now: f64) {
            self.to = Some((to, now + self.slow));
        }

        fn tick(&mut self, now: f64, dt: f64) {
            if let Some((to, when)) = self.to
                && now >= when
            {
                (self.at, self.to) = (to, None);
                if let At::Part(p) = to {
                    (self.y, self.goal, self.nth, self.old) = (0.0, 0.0, 0, None);
                    self.entry = self.shown(p).first().copied().unwrap_or(0);
                }
            }
            self.y += (self.goal - self.y) * (1.0 - (-dt * 22.0).exp());
            if (self.goal - self.y).abs() < 0.5 {
                self.y = self.goal;
            }
            if self.old.is_some_and(|o| now >= o.2) {
                self.old = None;
            }
        }

        fn look(&mut self) -> Up {
            if self.to.is_some() || (self.blind > 0 && self.dice.one_in(self.blind * 3)) {
                return Up::Nothing;
            }
            let unclear = |d: &mut Dice, blind: u64| blind > 0 && d.one_in(blind);
            match self.at {
                At::World | At::Menu => Up::Nothing,
                At::Log => Up::Log((3651.0, 121.0)),
                At::Covers => {
                    let counts = std::array::from_fn(|p| (!unclear(&mut self.dice, self.blind)).then(|| self.count(p)));
                    Up::Covers(Covers { cards: [(789.0, 1098.0), (1855.0, 1098.0), (2906.0, 1098.0)], counts })
                }
                At::Part(p) => {
                    let mut rows = vec![];
                    for (i, e) in self.shown(p).into_iter().enumerate() {
                        let middle = 430.0 + i as f64 * PITCH - self.y;
                        if middle > 190.0 && middle < 240.0 + VIEW {
                            let whole = middle > 285.0 && middle < 145.0 + VIEW;
                            let entry = (whole && !unclear(&mut self.dice, self.blind * 4)).then_some(e);
                            rows.push(Row { middle, whole, chosen: e == self.entry, entry });
                        }
                    }
                    let (entry, nth) = self.old.map_or((self.entry, self.nth), |o| (o.0, o.1));
                    let own = self.own(p, entry);
                    let (book, chosen) = (p == 0, rows.iter().find(|r| r.chosen).and_then(|r| r.entry));
                    let pages = Pages { of: own.len(), nth, book, to: if book { vec![(2667.0, 1980.0); own.len()] } else { (0..own.len()).map(|i| (1000.0 + i as f64, 1980.0)).collect() } };
                    // (the reader looks for the chosen row's pages only: another entry's page is none of them)
                    let open = chosen.filter(|c| *c == entry && !unclear(&mut self.dice, self.blind)).and_then(|_| own.get(nth).copied());
                    let count = (!unclear(&mut self.dice, self.blind)).then(|| self.count(p));
                    Up::Part { list: List { rows, count }, pages: Some(pages), open }
                }
            }
        }

        fn act(&mut self, act: Act, now: f64) {
            if self.to.is_some() {
                return;
            }
            self.clicks += usize::from(act != Act::Wait);
            match (act, self.at) {
                (Act::Shortcut, At::World | At::Menu) if self.key => self.go(At::Log, now),
                (Act::Escape, At::World) => self.go(At::Menu, now),
                (Act::Escape, At::Menu | At::Log) => self.go(At::World, now),
                (Act::Escape, At::Covers) => self.go(At::Log, now),
                (Act::Escape, At::Part(_)) => self.go(At::Covers, now),
                (Act::Click((3651.0, _)), At::Log) => self.go(At::Covers, now),
                (Act::Click((x, _)), At::Covers) => {
                    let part = [789.0, 1855.0, 2906.0].iter().position(|c| *c == x).expect("a card");
                    assert!(self.count(part) > 0, "an empty part opened");
                    self.go(At::Part(part), now);
                }
                (Act::Row(middle), At::Part(p)) => {
                    let shown = self.shown(p);
                    let i = ((middle - 430.0 + self.y) / PITCH).round();
                    assert!((430.0 + i * PITCH - self.y - middle).abs() < 70.0, "a click between two rows");
                    let entry = shown[i as usize];
                    if entry != self.entry {
                        self.old = Some((self.entry, self.nth, now + self.slow / 3.0));
                        (self.entry, self.nth) = (entry, 0);
                    }
                }
                (Act::Click((x, _)), At::Part(p)) => {
                    let of = self.own(p, self.entry).len();
                    if self.old.is_some() {
                        return;
                    }
                    let to = if p == 0 { (self.nth + 1).min(of - 1) } else { (x - 1000.0) as usize };
                    assert!(to < of, "a page that isn't there");
                    self.old = Some((self.entry, self.nth, now + self.slow / 6.0));
                    self.nth = to;
                }
                (Act::Wheel(n), At::Part(p)) => {
                    // (at its end the last row stands whole above the list's lower end)
                    let end = (430.0 + (self.shown(p).len() as f64 - 1.0) * PITCH - 1872.0).max(0.0);
                    self.goal = (self.goal - f64::from(n) * self.notch).clamp(0.0, end);
                }
                (Act::Wait, _) | (Act::Shortcut, At::World | At::Menu) => {}
                (a, at) => panic!("{a:?} on {at:?}"),
            }
        }
    }

    fn walk(g: &mut Game) -> (Walk, Stop, f64) {
        let mut w = Walk::new(0.0);
        let mut now = 0.0;
        loop {
            let dt = 0.012 + g.dice.below(30) as f64 / 1000.0;
            now += dt;
            g.tick(now, dt);
            let up = g.look();
            match w.step(&up, &g.j, now) {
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
    fn every_players_journal_is_read_whole() {
        let mut slowest = 0.0f64;
        for seed in 0..1500 {
            let mut g = Game::new(seed, journal());
            let (w, end, took) = walk(&mut g);
            let about = format!("game {seed}: {} pages, {} px a notch, {:.2} s a page, blind {}", g.has.len(), g.notch, g.slow, g.blind);
            assert_eq!(end, Stop::Done, "{about}");
            let mut all = BTreeSet::new();
            for (p, f) in w.found.iter().enumerate() {
                let f = f.as_ref().expect("read");
                assert_eq!((f.have, f.unsure), (g.count(p), 0), "{about}, part {p}: {} of {} found", f.ids.len(), f.have);
                all.extend(f.ids.iter().copied());
            }
            assert_eq!(all, g.has, "{about}");
            slowest = slowest.max(took);
        }
        assert!(slowest < 200.0, "the slowest took {slowest:.0} s");
    }

    #[test]
    fn the_whole_journal_in_the_usual_time() {
        // as the owner's: some of each, pages come in a third of a second
        let mut g = Game::new(5, journal());
        (g.slow, g.notch, g.blind, g.at) = (0.35, 538.0, 0, At::World);
        g.has = g.j.parts.iter().flatten().flat_map(|e| &e.pages).map(|p| p.id).filter(|i| i % 5 != 0).collect();
        let (w, end, took) = walk(&mut g);
        assert_eq!(end, Stop::Done);
        assert!(w.again == 0 && w.repeated == 0, "{} {}", w.again, w.repeated);
        assert!(took < 45.0, "{took:.0} s");
    }

    #[test]
    fn nothing_to_open_is_not_opened() {
        for share in [false, true] {
            let mut g = Game::new(8, journal());
            (g.at, g.blind) = (At::World, 0);
            g.has = if share { g.j.parts.iter().flatten().flat_map(|e| &e.pages).map(|p| p.id).collect() } else { BTreeSet::new() };
            let (w, end, _) = walk(&mut g);
            assert_eq!(end, Stop::Done);
            assert_eq!(g.clicks, 2, "the key and the Journal's button");
            assert_eq!(w.past(), g.has.len());
        }
    }

    #[test]
    fn another_key_for_the_log_ends_it_soon_and_says_so() {
        let mut g = Game::new(8, journal());
        (g.at, g.key) = (At::World, false);
        let (_, end, took) = walk(&mut g);
        assert_eq!(end, Stop::Lost);
        assert!(took < 20.0, "{took}");
    }

    #[test]
    fn what_doesnt_add_up_is_said_and_never_guessed() {
        // one name is never clear
        let mut g = Game::new(21, journal());
        (g.at, g.blind, g.slow, g.notch) = (At::World, 0, 0.2, 538.0);
        g.has = g.j.parts.iter().flatten().flat_map(|e| &e.pages).map(|p| p.id).filter(|i| i % 3 != 0).collect();
        let hidden = g.shown(2)[20];
        let mut w = Walk::new(0.0);
        let mut now = 0.0;
        let end = loop {
            now += 0.02;
            g.tick(now, 0.02);
            let mut up = g.look();
            if let (At::Part(2), Up::Part { list, .. }) = (g.at, &mut up) {
                list.rows.iter_mut().filter(|r| r.entry == Some(hidden)).for_each(|r| r.entry = None);
            }
            match w.step(&up, &g.j, now) {
                Act::End(e) => break e,
                a => g.act(a, now),
            }
        };
        assert_eq!(end, Stop::Done);
        let f = w.found[2].clone().unwrap();
        assert_eq!((f.unsure, f.ids.len() + 1, w.again), (1, f.have, 1));
        assert!(w.found[0].as_ref().unwrap().unsure == 0 && w.found[1].as_ref().unwrap().unsure == 0);
    }

    #[test]
    fn a_page_too_many_takes_nothing_of_the_part() {
        let j = journal();
        let mut w = Walk::new(0.0);
        (w.part, w.counted, w.counts) = (Some(2), true, [Some(1), Some(1), Some(1)]);
        w.way.ids = [j.parts[2][0].pages[0].id, j.parts[2][1].pages[0].id].into();
        w.close(2, Some(1), 1.0);
        assert_eq!(w.found[2], Some(Found { have: 1, ids: BTreeSet::new(), unsure: 1 }));
    }
}
