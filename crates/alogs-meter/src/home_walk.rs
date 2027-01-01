//! The walk through the game's Home Index (home_index.rs). Here is only what to do next, told by what a picture of the game shows:
//! nothing in here touches the game. It goes by what it sees and not by what it did.
//!
//! The first page says how many pieces of each category the player has. In a category each group of each tab is opened; what the
//! player has stands first in it, so a group is read down to its first grey card. A category is done once as many pieces are
//! found as the game counts; only then it is read for certain.

use alogs_reader::home_index::{Card, Covers, Index, PARTS, Page, sign_at};
use std::collections::{BTreeMap, BTreeSet};

/// What is seen counts once it stood so long, and in so many pictures.
const STOOD_S: f64 = 0.06;
const STOOD: usize = 3;
/// The same thing is done again after so long without an answer, and so often at most.
const AGAIN_S: f64 = 1.6;
const TRIES: usize = 5;
/// Nothing of the Home Index is in sight: so long it may be on its way, and so long the key's answer may take.
const START_S: f64 = 0.3;
const LOST_S: f64 = 2.5;
/// The key is pressed so often, with Esc in between. (It does nothing over another open page.)
const CALLS: usize = 3;
const KEY_S: [f64; CALLS] = [2.0, 3.5, 5.0];
const ESCAPE_S: f64 = 1.3;
/// What isn't clear on a page that stands still gets so long.
const UNCLEAR_S: f64 = 1.0;
/// A group without a collected piece looks like the next one: it has to stand longer.
const NONE_S: f64 = 0.45;
/// A list that isn't moved by so many turns of the wheel has ended; each gets so long.
const STUCK: usize = 2;
const TURN_S: f64 = 0.7;
/// A category that doesn't add up is gone through so often.
const ROUNDS: usize = 2;
/// The longest groups' list needs fewer turns.
const LISTS_MAX: usize = 12;
/// Nobody's Home Index takes so long.
const LIMIT_S: f64 = 600.0;
/// A group's sign stands within so many px of its place.
const NEAR: f64 = 30.0;

/// What a picture shows.
#[derive(Clone, Debug, PartialEq)]
pub enum Up {
    /// The Homeland, a page that isn't one of these, or one that is just coming.
    Nothing,
    Covers(Covers),
    Page(View),
}

/// A category's page, as far as the walk wants it read.
#[derive(Clone, Debug, PartialEq)]
pub struct View {
    pub page: Page,
    pub tab: Option<usize>,
    /// How far the groups' list is moved up.
    pub up: Option<f64>,
    /// The cards' names were looked at, as those of the group the walk has open.
    pub named: bool,
    /// As far down as a group can be clicked.
    pub end: f64,
}

/// What of a category's page has to be read: as the category `part`, its cards as those of this tab's group, and whether the
/// groups' names say how far their list is moved.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Want {
    pub part: Option<usize>,
    pub names: Option<(usize, usize)>,
    pub up: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stop {
    Done,
    /// The Home Index didn't come.
    Lost,
    Stuck,
    TimeUp,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Act {
    Wait,
    /// A place in the window.
    Click((f64, f64)),
    Tab(usize),
    /// A group, by its sign's middle.
    Group(f64),
    /// The wheel, in notches, below 0 is down: over the groups' list, or over the cards.
    Groups(i32),
    Cards(i32),
    /// The Home Index's key.
    Shortcut,
    Escape,
    End(Stop),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum For {
    Back,
    Part(usize),
    Tab(usize),
    Group(usize, usize),
}

/// How a category was read.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Found {
    /// How many of its pieces the player has, as the game says, and of how many.
    pub have: usize,
    pub of: usize,
    pub ids: BTreeSet<i64>,
    /// How many of them couldn't be told.
    pub unsure: usize,
}

/// What was read of one group.
#[derive(Clone, Debug, Default)]
struct Read {
    pieces: BTreeSet<usize>,
    /// White cards whose name stayed unclear, or rows that may have gone by.
    unclear: usize,
}

pub struct Walk {
    began: f64,
    pub part: Option<usize>,
    counts: [Option<(usize, usize)>; PARTS],
    counted: bool,
    pub found: [Option<Found>; PARTS],
    tab: usize,
    group: usize,
    read: BTreeMap<(usize, usize), Read>,
    round: usize,
    /// How far the groups' list is moved up; None: it was moved, and its names have to say.
    up: Option<f64>,
    /// In the open group: what was there before the last turn of the wheel, how often the wheel did nothing, and when it was turned.
    before: Option<Vec<Card>>,
    stuck: usize,
    turned: f64,
    /// How often the groups' list was turned for the group that comes next.
    lists: usize,
    last: Option<(Up, f64, usize)>,
    doing: Option<(For, f64, usize)>,
    nothing: Option<(f64, usize)>,
    calls: usize,
    escaped: bool,
    want: Want,
    /// For the log.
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
            tab: 0,
            group: 0,
            read: BTreeMap::new(),
            round: 0,
            up: Some(0.0),
            before: None,
            stuck: 0,
            turned: now,
            lists: 0,
            last: None,
            doing: None,
            nothing: None,
            calls: 0,
            escaped: false,
            want: Want::default(),
            again: 0,
            repeated: 0,
        }
    }

    /// What the next picture is to be read for.
    pub fn want(&self) -> Want {
        self.want
    }

    /// How many pieces are found so far.
    pub fn past(&self) -> usize {
        self.found.iter().flatten().map(|f| f.ids.len()).sum::<usize>() + self.pieces()
    }

    fn pieces(&self) -> usize {
        self.read.values().map(|r| r.pieces.len()).sum()
    }

    fn stands(&mut self, up: &Up, now: f64) -> f64 {
        match &mut self.last {
            Some((was, since, looks)) if same(was, up) => {
                *looks += 1;
                // (names come with a later look than the page they stand on)
                *was = up.clone();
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

    /// What was read of the category that is open now, when the walk ends in the middle of it.
    pub fn partly(&self, ix: &Index) -> Option<(usize, Found)> {
        let part = self.part.filter(|p| self.found[*p].is_none())?;
        let (have, of) = self.counts[part]?;
        let ids = self.ids(part, ix);
        (!ids.is_empty() && ids.len() <= have).then_some((part, Found { have, of, ids, unsure: 0 }))
    }

    fn ids(&self, part: usize, ix: &Index) -> BTreeSet<i64> {
        self.read.iter().flat_map(|((t, g), r)| r.pieces.iter().map(move |p| ix.parts[part][*t].groups[*g].pieces[*p].id)).collect()
    }

    pub fn step(&mut self, up: &Up, ix: &Index, now: f64) -> Act {
        if now - self.began > LIMIT_S {
            return Act::End(Stop::TimeUp);
        }
        let stood = self.stands(up, now);
        if *up != Up::Nothing {
            (self.nothing, self.calls, self.escaped) = (None, 0, false);
        }
        match up {
            Up::Nothing => self.call(now),
            Up::Covers(c) if stood >= STOOD_S => self.covers(c, stood, now),
            Up::Page(v) if stood >= STOOD_S => self.page(v, ix, stood, now),
            _ => Act::Wait,
        }
    }

    /// Nothing of it is up: the key, and where that does nothing, Esc first.
    fn call(&mut self, now: f64) -> Act {
        let (since, looks) = self.nothing.unwrap_or((now, 0));
        self.nothing = Some((since, looks + 1));
        let wait = match (self.calls, self.escaped) {
            (0, _) if self.doing.is_none() && !self.counted => START_S,
            (0, _) => LOST_S,
            (n, false) => KEY_S[n.min(CALLS) - 1],
            _ => ESCAPE_S,
        };
        if looks + 1 < STOOD || now - since < wait {
            return Act::Wait;
        }
        self.nothing = Some((now, 0));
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

    fn covers(&mut self, c: &Covers, stood: f64, now: f64) -> Act {
        if c.counts.iter().any(Option::is_none) && stood < UNCLEAR_S {
            return Act::Wait;
        }
        (self.counts, self.counted, self.part, self.want) = (c.counts, true, None, Want::default());
        for part in 0..PARTS {
            if self.found[part].is_some() {
                continue;
            }
            if let Some((0, of)) = c.counts[part] {
                self.found[part] = Some(Found { of, ..Found::default() });
                continue;
            }
            (self.tab, self.group, self.round, self.read) = (0, 0, 0, BTreeMap::new());
            self.opens(Some(0.0));
            (self.part, self.want) = (Some(part), Want { part: Some(part), ..Want::default() });
            return self.act(For::Part(part), Act::Click(c.cards[part]), now);
        }
        Act::End(Stop::Done)
    }

    /// Another group is to be opened now. `up`: what is known of how the groups' list stands.
    fn opens(&mut self, up: Option<f64>) {
        (self.up, self.before, self.stuck) = (up, None, 0);
        self.want = Want { part: self.part, ..Want::default() };
    }

    fn page(&mut self, v: &View, ix: &Index, stood: f64, now: f64) -> Act {
        // (begun on a category's page: how many there are stands on the page before it)
        let Some(part) = self.part.filter(|p| self.counted && self.found[*p].is_none()) else {
            return self.act(For::Back, Act::Escape, now);
        };
        let plates = ix.parts[part].len() > 1 && part == PLATES;
        let (tab, group) = (self.tab, self.group);
        let g = &ix.parts[part][tab].groups[group];
        if v.tab != Some(tab) {
            (self.want.names, self.up) = (None, Some(0.0));
            return self.act(For::Tab(tab), Act::Tab(tab), now);
        }
        // the groups' list, when it was moved: how far, its names say
        let Some(up) = self.up else {
            self.want = Want { part: Some(part), names: None, up: true };
            if v.up.is_some() && now - self.turned >= TURN_S {
                (self.up, self.want.up) = (v.up, false);
            } else if now - self.turned >= 3.0 * TURN_S + UNCLEAR_S {
                return Act::End(Stop::Stuck);
            }
            return Act::Wait;
        };
        let y = sign_at(group, plates) - up;
        if y > v.end || y < sign_at(0, plates) - NEAR {
            self.lists += 1;
            if self.lists > LISTS_MAX {
                return Act::End(Stop::Stuck);
            }
            (self.up, self.turned) = (None, now);
            return Act::Groups(if y > v.end { -1 } else { 1 });
        }
        self.lists = 0;
        if !v.page.sign.is_some_and(|s| (s - y).abs() < NEAR) {
            self.want.names = None;
            return self.act(For::Group(tab, group), Act::Group(y), now);
        }
        // its cards
        if v.page.cards.is_empty() || v.page.sets != g.sets {
            // (they come one after the other; a group of which nothing is out yet stays empty)
            return if stood < 2.0 * UNCLEAR_S { Act::Wait } else { self.next(part, ix, now) };
        }
        if !v.named || self.want.names != Some((tab, group)) {
            self.want.names = Some((tab, group));
            return Act::Wait;
        }
        let white: Vec<&Card> = v.page.cards.iter().filter(|c| c.has).collect();
        let grey = white.len() < v.page.cards.len();
        let unclear = white.iter().filter(|c| c.whole && c.piece.is_none()).count();
        if unclear > 0 && stood < UNCLEAR_S || white.is_empty() && stood < NONE_S {
            return Act::Wait;
        }
        if let Some(before) = &self.before {
            if still(before, &v.page.cards) {
                if now - self.turned < TURN_S {
                    return Act::Wait;
                }
                self.stuck += 1;
            } else {
                self.stuck = 0;
                // (a piece that was there before has to be there still: else some may have gone by)
                let was = self.read.get(&(tab, group)).map(|r| r.pieces.clone()).unwrap_or_default();
                if !white.iter().filter_map(|c| c.piece).any(|p| was.contains(&p)) {
                    self.read.entry((tab, group)).or_default().unclear += 1;
                }
            }
        }
        let r = self.read.entry((tab, group)).or_default();
        r.pieces.extend(white.iter().filter_map(|c| c.piece));
        if self.stuck == 0 {
            r.unclear += unclear;
        }
        let all = r.pieces.len() >= g.pieces.len();
        let have = self.counts[part].or(v.page.count).map(|c| c.0);
        if have == Some(self.pieces()) {
            return self.close(part, ix, now);
        }
        // what the player has stands first: the first grey card ends it, once the white ones before it were whole
        let below = white.iter().any(|c| !c.whole && c.row > 0);
        if grey && !below || all || self.stuck >= STUCK {
            return self.next(part, ix, now);
        }
        self.before = Some(v.page.cards.clone());
        self.turned = now;
        Act::Cards(-1)
    }

    /// The group is read: on to the next one, or back to the page before.
    fn next(&mut self, part: usize, ix: &Index, now: f64) -> Act {
        let tabs = &ix.parts[part];
        loop {
            if self.group + 1 < tabs[self.tab].groups.len() {
                self.group += 1;
            } else if self.tab + 1 < tabs.len() {
                (self.tab, self.group, self.up) = (self.tab + 1, 0, Some(0.0));
            } else {
                // it doesn't add up: once more, what wasn't clear, or, where all was, everything
                if self.round + 1 >= ROUNDS {
                    return self.close(part, ix, now);
                }
                (self.round, self.again) = (self.round + 1, self.again + 1);
                let found = self.pieces();
                let more = self.counts[part].is_some_and(|c| found > c.0);
                if more || self.read.values().all(|r| r.unclear == 0) {
                    self.read.clear();
                }
                (self.tab, self.group) = (0, 0);
                if self.clear(0, 0) {
                    continue;
                }
                self.opens(None);
                return Act::Wait;
            }
            if self.round > 0 && self.clear(self.tab, self.group) {
                continue;
            }
            let r = self.read.entry((self.tab, self.group)).or_default();
            r.unclear = 0;
            let up = self.up;
            self.opens(up);
            return Act::Wait;
        }
    }

    /// The group was read before, and all of it was clear.
    fn clear(&self, tab: usize, group: usize) -> bool {
        self.read.get(&(tab, group)).is_some_and(|r| r.unclear == 0)
    }

    /// The category is gone through.
    fn close(&mut self, part: usize, ix: &Index, now: f64) -> Act {
        let ids = self.ids(part, ix);
        let (have, of) = self.counts[part].unwrap_or((ids.len(), ix.of(part)));
        // (more than the game says: one of them is wrong, and nobody can say which)
        let ids = if ids.len() > have { BTreeSet::new() } else { ids };
        self.found[part] = Some(Found { have, of, unsure: have - ids.len(), ids });
        self.read.clear();
        self.want = Want::default();
        self.doing = None;
        self.act(For::Back, Act::Escape, now)
    }
}

/// The category whose groups have no round signs: Mutant Plant.
pub const PLATES: usize = 2;

/// The same cards at the same places. (A list moved by a whole row looks the same but for its names.)
fn still(a: &[Card], b: &[Card]) -> bool {
    let other = |c: &Card, d: &Card| c.piece.zip(d.piece).is_some_and(|(p, q)| p != q);
    a.len() == b.len() && a.iter().zip(b).all(|(c, d)| (c.column, c.has, c.whole) == (d.column, d.has, d.whole) && (c.top - d.top).abs() < 4.0 && !other(c, d))
}

/// Is the same up? Names don't count: they are looked at later than the rest.
fn same(a: &Up, b: &Up) -> bool {
    match (a, b) {
        (Up::Covers(a), Up::Covers(b)) => a.counts == b.counts,
        (Up::Page(a), Up::Page(b)) => {
            let near = |a: Option<f64>, b: Option<f64>| a.zip(b).map_or(a.is_none() && b.is_none(), |(a, b)| (a - b).abs() < 4.0);
            a.tab == b.tab && near(a.page.sign, b.page.sign) && a.page.sets == b.page.sets && still(&a.page.cards, &b.page.cards)
        }
        _ => a == b,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alogs_reader::home_index::{Group, Piece, Tab};

    /// Numbers that look random and are the same in every run.
    struct Dice(u64);
    impl Dice {
        fn next(&mut self) -> u64 {
            self.0 = self.0.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
            self.0 >> 33
        }
        fn below(&mut self, n: u64) -> u64 {
            self.next() % n.max(1)
        }
        fn one_in(&mut self, n: u64) -> bool {
            n > 0 && self.below(n) == 0
        }
    }

    /// As many tabs, groups and pieces as the game has.
    fn index() -> Index {
        let mut id = 1000;
        let mut tab = |sizes: &[usize], sets: bool| Tab {
            name: "tab".into(),
            groups: sizes.iter().enumerate().map(|(g, n)| Group {
                name: format!("group {g}"),
                pieces: (0..*n).map(|_| { id += 1; Piece { id, name: format!("piece {id}") } }).collect(),
                sets: sets && g == 0,
            }).collect(),
        };
        Index {
            parts: [
                vec![tab(&[6, 11, 5, 7, 6], false), tab(&[21, 17, 8, 5, 11], false), tab(&[18, 28, 12, 16, 36, 24, 19, 21, 21, 15], false), tab(&[5, 5], false)],
                vec![tab(&[40, 191, 26, 9, 9], false), tab(&[8, 18, 5, 10], false)],
                vec![tab(&[8; 6], false), tab(&[8; 5], false), tab(&[8; 3], false), tab(&[8; 6], false)],
                vec![tab(&[8, 31, 49, 11, 21, 10, 30, 7, 19, 21, 31, 51, 25, 35, 3], true), tab(&[4, 75, 25, 29, 36, 38, 114, 35, 74, 26, 15, 19], true), tab(&[46, 87, 6, 11, 1, 4], false)],
            ],
        }
    }

    #[derive(Clone, Copy, Debug, PartialEq)]
    enum At {
        Home,
        Menu,
        Covers,
        Part(usize),
    }

    /// The game's Home Index as it behaves: pages take their time, after a click the group's sign is there at once, its cards
    /// come later, and the old ones may stay a moment; now and then a picture isn't clear.
    struct Game {
        ix: Index,
        has: BTreeSet<i64>,
        /// Not out yet: never shown, and not counted.
        later: BTreeSet<i64>,
        at: At,
        to: Option<(At, f64)>,
        slow: f64,
        tab: usize,
        group: usize,
        /// The cards still show this group until then, and nothing until then.
        old: Option<((usize, usize), f64, f64)>,
        y: f64,
        goal: f64,
        list: f64,
        notch: f64,
        blind: u64,
        key: bool,
        dice: Dice,
        clicks: usize,
    }

    const LOW: f64 = 1846.0;
    const TOP: f64 = 303.0;

    impl Game {
        fn new(seed: u64) -> Game {
            let mut dice = Dice(seed * 7919 + 13);
            let ix = index();
            let all: Vec<i64> = ix.parts.iter().flatten().flat_map(|t| &t.groups).flat_map(|g| &g.pieces).map(|p| p.id).collect();
            let later: BTreeSet<i64> = all.iter().copied().filter(|_| dice.one_in(90)).collect();
            let share = [0, 2, 20, 45, 80, 100][dice.below(6) as usize];
            let has = all.iter().copied().filter(|i| !later.contains(i) && dice.below(100) < share).collect();
            let (slow, notch) = (0.05 + dice.below(60) as f64 / 100.0, [512.0, 700.0, 862.0, 300.0][dice.below(4) as usize]);
            let at = [At::Home, At::Home, At::Menu, At::Covers, At::Part(dice.below(4) as usize)][dice.below(5) as usize];
            Game { ix, has, later, at, to: None, slow, tab: 0, group: 0, old: None, y: 0.0, goal: 0.0, list: 0.0, notch, blind: [0, 60, 15][dice.below(3) as usize], key: true, dice, clicks: 0 }
        }

        fn shown(&self, p: usize, (t, g): (usize, usize)) -> Vec<(usize, bool)> {
            let of = &self.ix.parts[p][t].groups[g].pieces;
            let mut all: Vec<(usize, bool)> = of.iter().enumerate().filter(|(_, x)| !self.later.contains(&x.id)).map(|(i, x)| (i, self.has.contains(&x.id))).collect();
            all.sort_by_key(|(i, has)| (!has, *i));
            all
        }

        fn count(&self, p: usize) -> (usize, usize) {
            let all: Vec<i64> = self.ix.parts[p].iter().flat_map(|t| &t.groups).flat_map(|g| &g.pieces).map(|x| x.id).filter(|i| !self.later.contains(i)).collect();
            (all.iter().filter(|i| self.has.contains(i)).count(), all.len())
        }

        fn tick(&mut self, now: f64, dt: f64) {
            if let Some((to, when)) = self.to && now >= when {
                (self.at, self.to, self.tab, self.group, self.y, self.goal, self.list, self.old) = (to, None, 0, 0, 0.0, 0.0, 0.0, None);
            }
            self.y += (self.goal - self.y) * (dt * 9.0).min(1.0);
            if (self.goal - self.y).abs() < 2.0 {
                self.y = self.goal;
            }
            if self.old.is_some_and(|o| now >= o.2) {
                self.old = None;
            }
        }

        fn look(&mut self, want: Want, now: f64) -> Up {
            if self.to.is_some() || self.dice.one_in(self.blind * 3) {
                return Up::Nothing;
            }
            match self.at {
                At::Home | At::Menu => Up::Nothing,
                At::Covers => Up::Covers(Covers { cards: [(1.0, 1.0), (2.0, 1.0), (3.0, 1.0), (4.0, 1.0)], counts: std::array::from_fn(|p| (!self.dice.one_in(self.blind)).then(|| self.count(p))) }),
                At::Part(p) => {
                    let open = (self.tab, self.group);
                    let (of, empty) = self.old.map_or((open, false), |(o, until, _)| (o, now >= until));
                    let sets = self.ix.parts[p][of.0].groups[of.1].sets;
                    let (columns, down, high) = if sets { (3, 539.0, 485.0) } else { (7, 512.0, 458.0) };
                    let mut cards = vec![];
                    for (n, (piece, has)) in self.shown(p, of).into_iter().enumerate().filter(|_| !empty) {
                        let top = TOP + down * (n / columns) as f64 - self.y;
                        if top + high < 254.0 || top > LOW - 24.0 {
                            continue;
                        }
                        let whole = top >= 226.0 && top + high <= LOW + 4.0;
                        let named = want.names.is_some() && whole && has && !self.dice.one_in(self.blind * 4);
                        // (the names of another group aren't any of this one's)
                        cards.push(Card { row: 0, column: n % columns, top, whole, has, piece: (named && want.names == Some(of)).then_some(piece) });
                    }
                    let mut last = f64::MIN;
                    let mut row = 0;
                    for c in &mut cards {
                        if last > f64::MIN && c.top > last + 10.0 {
                            row += 1;
                        }
                        (last, c.row) = (c.top, row);
                    }
                    let sign = sign_at(open.1, p == PLATES) - self.list;
                    let page = Page { count: Some(self.count(p)), counter: 1944.0, sign: (220.0..1900.0).contains(&sign).then_some(sign), cards, sets };
                    Up::Page(View { page, tab: Some(self.tab), up: want.up.then_some(self.list), named: want.names.is_some(), end: 1817.0 })
                }
            }
        }

        fn open(&mut self, tab: usize, group: usize, now: f64) {
            let was = (self.tab, self.group);
            if was != (tab, group) {
                let stays = now + self.dice.below(15) as f64 / 100.0;
                self.old = Some((was, stays, stays + self.slow / 2.0));
                (self.tab, self.group, self.y, self.goal) = (tab, group, 0.0, 0.0);
            }
        }

        fn act(&mut self, act: Act, now: f64) {
            self.clicks += usize::from(act != Act::Wait);
            if self.to.is_some() {
                return;
            }
            match (act, self.at) {
                (Act::Shortcut, At::Home) if self.key => self.to = Some((At::Covers, now + self.slow)),
                (Act::Escape, At::Home) => self.to = Some((At::Menu, now + self.slow)),
                (Act::Escape, At::Menu | At::Covers) => self.to = Some((At::Home, now + self.slow)),
                (Act::Escape, At::Part(_)) => self.to = Some((At::Covers, now + self.slow)),
                (Act::Click((x, _)), At::Covers) => self.to = Some((At::Part(x as usize - 1), now + self.slow)),
                (Act::Tab(t), At::Part(_)) => {
                    if t != self.tab {
                        self.list = 0.0;
                    }
                    self.open(t, 0, now);
                }
                (Act::Group(y), At::Part(p)) => {
                    let n = self.ix.parts[p][self.tab].groups.len();
                    let hit = (0..n).find(|g| (sign_at(*g, p == PLATES) - self.list - y).abs() < 60.0).expect("a click beside every group");
                    self.open(self.tab, hit, now);
                }
                (Act::Groups(n), At::Part(p)) => {
                    let end = (sign_at(self.ix.parts[p][self.tab].groups.len() - 1, false) - 1780.0).max(0.0);
                    self.list = (self.list - f64::from(n) * self.notch).clamp(0.0, end);
                }
                (Act::Cards(n), At::Part(p)) => {
                    let (columns, down) = if self.ix.parts[p][self.tab].groups[self.group].sets { (3, 539.0) } else { (7, 512.0) };
                    let rows = self.shown(p, (self.tab, self.group)).len().div_ceil(columns);
                    self.goal = (self.goal - f64::from(n) * self.notch).clamp(0.0, (TOP + down * rows as f64 - 1800.0).max(0.0));
                }
                (Act::Wait, _) | (Act::Shortcut, _) => {}
                (a, at) => panic!("{a:?} on {at:?}"),
            }
        }
    }

    fn walk(g: &mut Game) -> (Walk, Stop, f64) {
        let mut w = Walk::new(0.0);
        let mut now = 0.0;
        loop {
            let wait = if g.dice.one_in(40) { 80 + g.dice.below(300) } else { 25 + g.dice.below(20) };
            for _ in 0..wait.div_ceil(5) {
                now += 0.005;
                g.tick(now, 0.005);
            }
            let up = g.look(w.want(), now);
            match w.step(&up, &g.ix, now) {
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
    fn every_players_home_index_is_read_whole() {
        let (mut slowest, mut missed) = (0.0f64, 0);
        for seed in 0..300 {
            let mut g = Game::new(seed);
            let (w, end, took) = walk(&mut g);
            let about = format!("game {seed}: {} pieces, {:.2} s a page, {} px a notch, blind {}", g.has.len(), g.slow, g.notch, g.blind);
            assert_eq!(end, Stop::Done, "{about} after {took:.0} s");
            for (p, f) in w.found.iter().enumerate() {
                let f = f.as_ref().expect("read");
                assert!(f.ids.is_subset(&g.has), "{about}, part {p}: a piece the player hasn't got");
                assert_eq!((f.have, f.of), g.count(p), "{about}, part {p}");
                assert_eq!(f.ids.len() + f.unsure, f.have, "{about}, part {p}");
                missed += f.unsure;
                if f.unsure > 0 { println!("{about}, part {p}: {} of {} missed, {} rounds, {took:.0} s", f.unsure, f.have, w.again); }
            }
            slowest = slowest.max(took);
        }
        println!("the slowest took {slowest:.0} s, {missed} pieces weren't told");
        assert!(slowest < 500.0 && missed < 20, "the slowest took {slowest:.0} s, {missed} pieces weren't told");
    }

    #[test]
    fn another_key_ends_it_soon_and_says_so() {
        let mut g = Game::new(8);
        (g.at, g.key) = (At::Home, false);
        let (_, end, took) = walk(&mut g);
        assert!(end == Stop::Lost && took < 20.0, "{end:?} {took}");
    }
}
