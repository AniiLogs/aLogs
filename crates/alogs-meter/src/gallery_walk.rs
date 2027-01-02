//! The walk through lists that stand on several pages of one screen: the profile's avatars, frames, titles and cards, the treasures of
//! Operation: Egg Heist, the clothes. Here is only what to do next, told by what a picture of the game shows: nothing in here
//! touches the game. In each list what the player has stands first: it is read from its top down to its first lock, while it is still
//! moving too: each row is counted from the first one, and where that stands is told by things that were in sight before.
//! Where the game puts a list's things in an order of its own, that order is the proof: what stands against it isn't counted, and
//! what the pictures alone leave open is told when only one thing can stand there.

use alogs_reader::gallery::{Cell, What};
use std::collections::{BTreeMap, BTreeSet};

/// A page that isn't the wanted one counts once it stood so long, and in so many pictures.
const STOOD_S: f64 = 0.06;
const STOOD: usize = 3;
/// The same thing is done again after so long without an answer, and so often at most.
pub const AGAIN_S: f64 = 1.5;
const TRIES: usize = 6;
/// One that does harm where the game did hear it is made again after so many times the longest answer so far, and so many pictures.
const ANSWERS: f64 = 6.0;
const PICTURES: usize = 30;
/// Nothing of it is in sight: so long it may be on its way; so long a screen takes at most to come up after a click; and so long Esc
/// may take, which closes what is open or brings up the game's menu. So often at most.
const START_S: f64 = 0.3;
/// Once one of its pages was there, what can't be told for a moment is mostly still one of them.
const AWAY_S: f64 = 2.0;
const COME_S: f64 = 7.0;
const ESCAPE_S: f64 = 1.5;
const ESCAPES: usize = 9;
/// What isn't clear in a list that stands still gets so long; where nothing seems to follow, more may be on its way for so long; and
/// so long a list has to stand that has nothing in it.
const UNCLEAR_S: f64 = 1.0;
const BEHIND_S: f64 = 0.3;
const NONE_S: f64 = 1.5;
/// After a click the things of the list before can stay in sight for a moment. Where none of the player's is in sight that says it's
/// this list, it takes longer.
const FRESH_S: f64 = 0.1;
const LOCKS_S: f64 = 0.45;
/// A list that a turn of the wheel doesn't move has ended: that is seen after so long in so many pictures, or after so long in fewer
/// (the game may stand still for a moment). One that moves less than so many px of a 4K screen was at its end already.
const ENDED_S: f64 = 0.2;
const ENDED: usize = 5;
const ENDED_LATE_S: f64 = 0.6;
/// The first turn in a list that was just opened is answered late: once its things have faded in.
const FIRST_S: f64 = 0.7;
const ENDS: f64 = 60.0;
/// A list that goes back again by so much in two looks, against the way it was turned, has come to its end: no other one does.
const GIVES: f64 = 5.0;
/// While it springs back the game hears no wheel: it is turned again once it stood still for so long, and in any case after so long.
const RESTS_S: f64 = 0.15;
const RESTS_LATE_S: f64 = 1.0;
/// So a turn that moved nothing says little: a list whose end gave no sign has ended after so many more of them.
const SILENT: usize = 2;
/// And whatever a list does, after so many turns the same way that brought nothing else into sight it has ended.
const IDLE: usize = 2;
const IDLE_LOCKS: usize = 20;
/// One that was moved and doesn't move any more for so long is where the wheel took it.
const STOPPED_S: f64 = 0.12;
/// On the way up the wheel is turned on after so long. Until its upper end is known, a list's rows are counted from this one.
const UP_S: f64 = 0.2;
const GOES: f64 = 300.0;
/// So far at most a list that gives a little goes from one look to the next.
const FEW: f64 = 60.0;
const FAR: usize = 1000;
/// So far one notch of the wheel moves a list, in px of a 4K screen. Several at once take it as many times as far, and as many times as
/// fast: each row is still there in several looks. A turn begins anew from where the list is, so the next one is made with such a share of
/// the last one left to go.
const NOTCH: f64 = 862.0;
const AT_ONCE: i32 = 4;
/// On the way down it begins with so many: the game may bring its pictures late. One more each time all that went by was read, one less
/// each time something wasn't.
const GENTLY: i32 = 2;
const TO_GO: f64 = 0.35;
/// After the first one, which is slow, the next one follows as soon as the list goes.
const FIRST_GO: f64 = 0.85;
/// Something went by too fast: the list is turned back so often. And so often a turn may move nothing where more should follow.
const BACK: usize = 10;
const STUCK: usize = 3;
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

/// What was seen in one place of a list: what was read there, and what came nearest where nothing was.
#[derive(Clone, Debug, Default)]
struct Slot {
    read: BTreeSet<usize>,
    near: BTreeMap<usize, f64>,
    /// In so many looks it was locked.
    locked: usize,
    /// What was told of it last, and in how many looks one after the other. And how many looks there were.
    last: Option<What>,
    times: usize,
    seen: usize,
    /// Something of the player's was seen there, also where that wasn't sure.
    some: bool,
}

/// A place that doesn't get clear in so many looks is one of those that can't.
const LOOKS: usize = 4;

/// A look says something of a place only where the picture fits as well as in the look before, give or take so much: while it fades in it
/// fits better each time, or looks like another one, or is there before its lock is. (On pages that stood at another height each time
/// three of four fitted as well, by 2.4 at most.)
const STEADY: f64 = 2.0;
/// So many such looks in a row have to say the same as long as a list may still fade in. Later one is enough; the last one counts.
const FADES_S: f64 = 0.45;
const AGREE: usize = 2;

impl Slot {
    /// Looking longer says nothing more. (Two pictures can be alike: where the list has an order, that tells them apart.)
    fn clear(&self, ordered: bool) -> bool {
        !self.read.is_empty() || self.locked > 0 || ordered && self.near.values().any(|d| *d <= WORN_FITS)
    }

    fn says(&mut self, what: What, agree: usize) {
        (self.last, self.times) = (Some(what), if self.last == Some(what) { self.times + 1 } else { 1 });
        match what {
            What::Have(i) if self.times >= agree => (self.read, self.locked) = (BTreeSet::from([i]), 0),
            What::Have(_) => {}
            _ => self.locked += 1,
        }
        if what == What::Locked && self.times >= agree {
            self.read.clear();
        }
    }
}

/// The list that is being read.
#[derive(Clone, Debug, Default)]
struct Open {
    /// Since when it is in sight.
    since: f64,
    /// Its places, counted from its upper end, as far as they were seen.
    slots: BTreeMap<usize, Slot>,
    top: bool,
    /// What the look before showed, and which place its first row begins with, where that is known.
    before: Vec<Cell>,
    base: Option<usize>,
    /// When it was last seen to move; and when the wheel was turned, which way, how far it has moved since, in how many looks.
    moved: f64,
    turned: f64,
    way: i32,
    by: f64,
    looks: usize,
    /// So far it has gone the way it was turned, and so far back again since.
    went: f64,
    back_again: f64,
    /// How often it was turned.
    turns: usize,
    /// What was in sight at the last turn, and how often the same was there at one after the other.
    turned_at: Vec<What>,
    idle: usize,
    up_last: bool,
    /// It was seen to be at its upper end, and wasn't turned since: whatever it gives, its first row is the first one in sight.
    first_row: bool,
    /// So far the last turn takes it, and so far it still has to go down.
    turn: f64,
    to_go: f64,
    /// So many turns didn't move it, and so often it was turned back; for which place, where that is known.
    stuck: usize,
    back: usize,
    again: Option<usize>,
    /// Where it ends, once its end was seen.
    end: Option<usize>,
}

impl Open {
    /// What a look says of its places, where it is `sure`.
    fn take(&mut self, cells: &[Cell], sure: &[bool], columns: usize, base: usize, now: f64) {
        self.base = Some(base);
        let agree = if now - self.since < FADES_S { AGREE } else { 1 };
        for (c, sure) in cells.iter().zip(sure) {
            let slot = self.slots.entry(base + c.row * columns + c.column).or_default();
            slot.seen += 1;
            slot.some |= matches!(c.what, What::Have(_));
            if !sure {
                continue;
            }
            match c.what {
                What::Have(_) | What::Locked => slot.says(c.what, agree),
                _ => c.near.iter().flatten().for_each(|(i, d)| { let v = slot.near.entry(*i).or_insert(*d); *v = v.min(*d); }),
            }
        }
    }

    /// Which place a look begins with: what was seen before says so. None: nothing of it was.
    fn first(&self, cells: &[Cell], columns: usize) -> Option<usize> {
        let at = |c: &Cell| c.row * columns + c.column;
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
        let best = votes.iter().max_by_key(|v| v.1).map(|(p, n)| (*p, *n)).filter(|b| b.1 >= 2)?;
        votes.iter().all(|(p, n)| *p == best.0 || *n < best.1).then_some(best.0)
    }

    /// Where what the player has ends: the first lock. (A thing of theirs further down says that it was none; one look can be wrong.)
    fn lock(&self) -> Option<usize> {
        let last = self.slots.iter().filter(|s| !s.1.read.is_empty()).map(|s| *s.0).next_back();
        self.slots.iter().find(|(p, s)| s.locked > 0 && s.read.is_empty() && last.is_none_or(|l| **p > l)).filter(|s| s.1.locked >= 2).map(|s| *s.0)
    }
}

pub struct Walk {
    began: f64,
    /// For each list how many of its places are empty although they belong to it: "None", and what has no picture.
    blanks: Vec<usize>,
    /// The order of its things, where the game has one. Mixed: in the other lists locked ones can stand before what the player has.
    orders: Vec<Option<Order>>,
    mixed: bool,
    /// A click toward a list is made again after so long without an answer. `harms`: on a list that is open already it would do harm, so
    /// it has to be certain that the game didn't hear it.
    pub again: f64,
    harms: bool,
    /// How long the game has taken at most to answer a click; what was up when the last one was made, and how many pictures there were since.
    answer: Option<f64>,
    asked: Option<(Up, usize)>,
    /// The page says by itself that the open list is at its upper end: then it needn't be turned up first.
    pub at_top: bool,
    /// Some of the open list went by unseen.
    adrift: bool,
    /// So many notches at once the next turn down has.
    strong: i32,
    /// The list that is being read.
    pub shelf: usize,
    pub read: Vec<Read>,
    open: Option<Open>,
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
            at_top: false, adrift: false, strong: GENTLY,
            mixed: false,
            again: AGAIN_S,
            harms: false,
            answer: None,
            asked: None,
            escaped: false,
            was_up: false,
            read: vec![Read::default(); blanks.len()],
            blanks,
            open: None,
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
        (self.orders, self.mixed, self.again, self.harms) = (orders, true, again, true);
        self
    }

    /// So long a click toward a list stays without an answer before it is made once more.
    fn patience(&self) -> f64 {
        match self.answer.filter(|_| self.harms) {
            Some(answer) => (ANSWERS * answer).clamp(AGAIN_S, self.again),
            None => self.again,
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
        // (the later it gets, the longer it may take)
        let patience = self.patience();
        let again = |n: usize| if what == For::Menu { AGAIN_S } else { patience.max((patience * n as f64).min(AGAIN_S)) };
        // (a game that stands still hasn't heard it yet: it shows no new pictures)
        let few = self.harms && what != For::Menu && self.asked.as_ref().is_some_and(|a| a.1 < PICTURES);
        let tries = match self.doing {
            Some((w, at, n)) if w == what && (now - at < again(n) || few && now - at < self.again) => return Act::Wait,
            Some((w, _, n)) if w == what => n + 1,
            _ => 1,
        };
        if tries > TRIES {
            return Act::End(Stop::Stuck);
        }
        self.repeated += usize::from(tries > 1);
        self.open = None;
        self.doing = Some((what, now, tries));
        self.asked = self.last.as_ref().map(|l| (l.0.clone(), 0));
        act
    }

    /// What was asked for last is done only now: clicks and the wheel take their time.
    pub fn made(&mut self, now: f64) {
        if let Some(o) = &mut self.open {
            o.turned = now;
        }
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
        if let Some((was, pictures)) = &mut self.asked {
            *pictures += 1;
            if !same(was, up) || new_page {
                if let Some((_, at, 1)) = self.doing {
                    self.answer = Some(self.answer.unwrap_or(0.0).max(now - at));
                }
                self.asked = None;
            }
        }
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
            Up::Shelf(cells) => self.list(cells.as_deref().unwrap_or_default(), now),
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

    fn list(&mut self, cells: &[Cell], now: f64) -> Act {
        let mut open = self.open.take().unwrap_or_else(|| Open { since: now, moved: now, ..Open::default() });
        let act = self.read_on(&mut open, cells, now);
        if let Some(Act::Wheel(by)) = act {
            (open.turned, open.way, open.by, open.looks) = (now, by, 0.0, 0);
            (open.went, open.back_again, open.first_row, open.turns) = (0.0, 0.0, false, open.turns + 1);
            let sight: Vec<What> = cells.iter().map(|c| c.what).collect();
            let same = open.turned_at.len() == sight.len() && open.turned_at.iter().zip(&sight).all(|(a, b)| a == b || *a == What::Unknown || *b == What::Unknown);
            // (locks all look the same: of a long row of them it takes many turns to be sure)
            let worth = if sight.iter().any(|w| matches!(w, What::Have(_))) { IDLE_LOCKS } else { IDLE };
            open.idle = if same && (by > 0) == open.up_last { open.idle + worth } else { 0 };
            (open.turned_at, open.up_last) = (sight, by > 0);
            // (the first turn in a list that was just opened counts as one notch, whatever it was)
            open.turn = f64::from(if open.turns == 1 { 1 } else { by.abs() }) * NOTCH;
            open.to_go = open.turn;
        }
        self.open = Some(open);
        // (None: this list is done)
        act.unwrap_or_else(|| self.next(now))
    }

    /// Takes in what this look says of the open list. None: it is done.
    fn read_on(&mut self, open: &mut Open, cells: &[Cell], now: f64) -> Option<Act> {
        if now - open.since < FRESH_S {
            return Some(Act::Wait);
        }
        let told = cells.iter().any(|c| matches!(c.what, What::Have(_) | What::Locked));
        // how far it has moved since the look before
        let by = shift(&open.before, cells);
        // (where nothing was clear in one of the two looks, the first lock in the same place says that no row has gone by)
        let has = |cells: &[Cell]| cells.iter().any(|c| matches!(c.what, What::Have(_)));
        let locks = cells.iter().position(|c| c.what == What::Locked).is_some_and(|i| i > 0);
        // (and while more of it gets clear the rows stand where they stood, as long as one thing does)
        let rows = open.before.len() == cells.len() && open.before.iter().zip(cells).all(|(c, d)| (c.y - d.y).abs() < 7.0);
        let one = rows && by.is_some() && open.before.iter().zip(cells).any(|(c, d)| matches!(c.what, What::Have(_)) && c.what == d.what);
        // (only what is known for sure by its picture says which way the list goes: locks all look the same, and what fades in can look
        // like another one)
        let fades = now - open.since < FADES_S;
        let sure = steady(&open.before, cells, fades);
        let goes = moved(&open.before, cells, &sure, if fades { AGREE } else { 1 });
        let (theirs, stays) = (has(cells), one && by.is_some_and(|b| b.abs() < 4.0) || still(&open.before, cells) && (locks || has(cells) == has(&open.before)));
        // (the rows that have gone by since the look before, where something is known in both)
        let pitch = [cells, &open.before[..]].iter().find_map(|c| Some(c.iter().find(|d| d.row == 1)?.y - c.first()?.y));
        let rows_by = goes.zip(pitch).zip(open.before.first().zip(cells.first())).map(|((by, pitch), (c, d))| ((d.y - (c.y - by)) / pitch).round() as i64);
        open.before = cells.to_vec();
        open.looks += 1;
        open.by += by.map_or(f64::INFINITY, f64::abs);
        open.to_go = by.map_or(f64::INFINITY, |b| open.to_go - b);
        if let Some(b) = goes.map(|b| if open.way > 0 { -b } else { b }).filter(|b| b.abs() >= GIVES) {
            if b > 0.0 { open.went += b } else if open.went > 0.0 { open.back_again -= b }
        }
        if by.is_none_or(|b| b.abs() >= 4.0) {
            open.moved = now;
        }
        if !told {
            // (pictures that are still coming, or a list with nothing in it)
            if now - open.moved < NONE_S {
                return Some(Act::Wait);
            }
            self.adrift = !cells.is_empty();
            return None;
        }
        let (still, turned) = (now - open.moved.max(open.turned), now - open.turned);
        // (at its end a list gives a little, and springs back)
        let springs = open.back_again >= 2.0 * GIVES;
        // (or it is back where it was before anybody saw it)
        let same = open.by.is_finite() && (open.went - open.back_again).abs() < ENDS;
        let proved = springs || open.idle >= IDLE * IDLE_LOCKS && turned >= UP_S;
        let ended = proved || (open.by < ENDS || same) && still.min(now - open.moved) >= STOPPED_S && (turned >= if open.turns > 1 { ENDED_S } else { FIRST_S } && open.looks >= ENDED || turned >= ENDED_LATE_S.max(if open.turns > 1 { 0.0 } else { FIRST_S }));
        let stands = open.by >= ENDS && now - open.moved >= STOPPED_S;
        if stands {
            open.to_go = 0.0;
        }
        let columns = cells.iter().map(|c| c.column).max().unwrap_or(0) + 1;
        // (the click was answered. Before that the page can look so for a moment, with the pointer on the sign that is clicked)
        if theirs || now - open.since >= LOCKS_S {
            self.doing = None;
        }
        // it opens where the chosen one is: up first, where the page doesn't say that it is there
        if !open.top && open.turns == 0 && self.at_top && sure.first() == Some(&true) {
            (open.top, open.base, open.first_row) = (true, Some(0), true);
            open.slots.clear();
        }
        if !open.top {
            let base = open.base.filter(|_| stays).or_else(|| open.first(cells, columns)).unwrap_or_else(|| {
                open.slots.clear();
                FAR * columns
            });
            open.take(cells, &sure, columns, base, now);
            let up = open.way > 0;
            // (locks alone look the same a few rows further up too: then the wheel is turned once more, by another length)
            if up && ended && (theirs || open.stuck > 0) {
                (open.top, open.to_go, open.base, open.first_row) = (true, 0.0, Some(0), true);
                open.slots = open.slots.split_off(&base).into_iter().map(|(p, s)| (p - base, s)).collect();
            } else if up && ended {
                open.stuck += 1;
                return Some(Act::Wheel(2));
            } else if !up || open.went >= GOES && turned >= UP_S || stands {
                open.stuck = 0;
                return Some(Act::Wheel(AT_ONCE));
            } else {
                return Some(Act::Wait);
            }
        } else {
            // (what stands as in the look before begins with the same place)
            let by_rows = open.base.zip(rows_by).and_then(|(b, rows)| usize::try_from(b as i64 + rows * columns as i64).ok());
            open.base = open.base.filter(|_| stays || open.first_row).or_else(|| open.first(cells, columns)).or(by_rows);
            let Some(base) = open.base else {
                // nothing in sight is known from before: some went by. Back at once, as fast as it went, until something known is in sight
                if open.way > 0 && now - open.moved < STOPPED_S {
                    return Some(Act::Wait);
                }
                open.back += 1;
                self.strong = (self.strong - 1).max(1);
                self.adrift = open.back > BACK;
                return (!self.adrift).then_some(Act::Wheel(open.way.abs().max(1)));
            };
            open.take(cells, &sure, columns, base, now);
        }
        let base = open.base.unwrap_or(0);
        let springing = (springs || open.first_row && open.turns > 0) && now - open.moved < RESTS_S && turned < RESTS_LATE_S;

        // what the player has stands before the first lock. Of the rest nothing is told: some lists show that in full colour too
        let mixed = self.mixed && self.orders[self.shelf].is_none();
        let lock = open.lock().filter(|_| !mixed);
        if lock == Some(0) && now - open.since < LOCKS_S {
            return Some(Act::Wait);
        }
        let behind = ends(cells).filter(|_| self.mixed).map(|n| base + n);
        // (also one that was only just seen)
        let last = open.slots.iter().filter(|s| !s.1.read.is_empty() || s.1.some && s.1.locked == 0).map(|s| s.0 + 1).next_back().unwrap_or(0);
        let low = open.way < 0 && ended && (proved && open.back == 0 || open.stuck >= SILENT);
        // (who has everything there is needs no end)
        let whole = self.orders[self.shelf].is_some_and(|o| last >= o.all + self.blanks[self.shelf]);
        let end = lock.or(behind.filter(|_| still >= BEHIND_S)).or((low || whole).then_some(last)).or(open.end);
        open.end = end;
        self.read[self.shelf].has.extend(open.slots.range(..end.unwrap_or(last)).flat_map(|s| &s.1.read));
        // what isn't clear may be so a moment later
        let to = end.unwrap_or(last);
        let here = base..base + cells.len();
        let ordered = self.orders[self.shelf].is_some();
        let unclear: Vec<usize> = (0..to.min(here.end)).filter(|p| !open.slots.get(p).is_some_and(|s| s.clear(ordered))).collect();
        let many = unclear.len() > self.blanks[self.shelf] || unclear.iter().any(|p| open.slots.get(p).is_none_or(|s| s.seen < LOOKS));
        if many && unclear.iter().any(|p| here.contains(p)) && now - open.moved < UNCLEAR_S {
            return Some(Act::Wait);
        }
        // (below this there can still be something that wasn't in sight yet, when the end was seen on the way up)
        let more = (here.end..to).any(|p| !open.slots.get(&p).is_some_and(|s| s.clear(ordered)));
        let pitch = cells.iter().find(|c| c.row == 1).map_or(NOTCH, |c| c.y - cells[0].y);
        let up_to = |p: usize| Act::Wheel((((base - p).div_ceil(columns) as f64 * pitch / NOTCH).ceil() as i32).clamp(1, AT_ONCE));
        if let Some(p) = open.again.filter(|p| *p < base && open.back < BACK) {
            // (on the way back to it)
            if !stands && !ended || springing {
                return Some(Act::Wait);
            }
            open.back += 1;
            return Some(up_to(p));
        }
        open.again = None;
        if end.is_some() && !more {
            // (and what went by before it was clear is looked at again, unless the list's order has told it meanwhile)
            let told = self.orders[self.shelf].filter(|_| many).map(|order| settled(&places(&open.slots, to), order));
            let missed = unclear.iter().copied().find(|p| told.as_ref().is_none_or(|t| t.get(*p).is_none_or(Option::is_none)));
            if let Some(p) = missed.filter(|p| many && *p < base && open.back < BACK) {
                if springing {
                    return Some(Act::Wait);
                }
                (open.back, open.again) = (open.back + 1, Some(p));
                self.strong = (self.strong - 1).max(1);
                return Some(up_to(p));
            }
            // (what was read while its pictures faded in has to be seen again)
            if now - open.since < FADES_S + FRESH_S {
                return Some(Act::Wait);
            }
            open.slots.split_off(&to);
            return None;
        }
        // (a lock that was seen once, or nothing behind the last one)
        let waits = behind.is_some() || !mixed && cells.iter().any(|c| c.what == What::Locked);
        if end.is_none() && waits && now - open.moved < UNCLEAR_S {
            return Some(Act::Wait);
        }
        if springing {
            return Some(Act::Wait);
        }
        if open.way < 0 && ended {
            // (the wheel moved nothing, and there is more: once more, then that was all)
            open.stuck += 1;
            if open.stuck > STUCK {
                self.adrift = true;
                return None;
            }
        } else if open.way < 0 && (open.to_go > if open.turns == 1 { FIRST_GO } else { TO_GO } * open.turn || open.by < ENDS) {
            return Some(Act::Wait);
        } else {
            open.stuck = 0;
            if open.way < 0 && !many {
                self.strong = (self.strong + 1).min(AT_ONCE);
            }
        }
        Some(Act::Wheel(-self.strong))
    }

    fn next(&mut self, now: f64) -> Act {
        let slots = self.open.take().unwrap_or_default().slots;
        let places = places(&slots, slots.keys().next_back().map_or(0, |l| l + 1));
        let order = self.orders[self.shelf];
        let told = order.map_or_else(|| single(&places), |order| settled(&places, order));
        // (where locked ones stand between the others, those are nobody's)
        let mixed = self.mixed && order.is_none();
        let open = told.iter().zip(&places).filter(|(t, s)| t.is_none() && !(mixed && s.locked > 0)).count().saturating_sub(self.blanks[self.shelf]);
        self.read[self.shelf] = Read { has: told.into_iter().flatten().collect(), unsure: open + usize::from(std::mem::take(&mut self.adrift)) };
        (self.shelf, self.last) = (self.shelf + 1, None);
        if self.shelf < self.blanks.len() {
            return self.act(For::Shelf(self.shelf), Act::Toward, now);
        }
        Act::End(Stop::Done)
    }
}

/// The first places of a list, whether anything was seen there or not.
fn places(slots: &BTreeMap<usize, Slot>, to: usize) -> Vec<Slot> {
    (0..to).map(|i| slots.get(&i).cloned().unwrap_or_default()).collect()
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
    let slots: Vec<Slot> = places.iter().map(|(read, near)| Slot { read: read.iter().copied().collect(), near: near.iter().copied().collect(), ..Slot::default() }).collect();
    settled(&slots, Order { worn: 0, all })
}

/// What was read in each place: each thing stands in one place only, and in each place one thing.
fn single(slots: &[Slot]) -> Vec<Option<usize>> {
    let mut places: BTreeMap<usize, usize> = BTreeMap::new();
    slots.iter().flat_map(|s| &s.read).for_each(|i| *places.entry(*i).or_default() += 1);
    slots.iter().map(|s| match s.read.len() { 1 => s.read.first().copied().filter(|i| places[i] == 1), _ => None }).collect()
}

/// What stands in each place of a list that has an order.
fn settled(slots: &[Slot], order: Order) -> Vec<Option<usize>> {
    let mut told = single(slots);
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

/// Which places of a look say something for certain: those whose picture fits as well as in the look before, and locks. Once nothing fades
/// in any more it is enough that it was read as the same thing in the look before: while a list moves it fits a little better or worse.
/// (A thing stays in its column. Two that look alike stand side by side, and each fits its picture a little better or worse: one says
/// nothing of the other.)
fn steady(before: &[Cell], now: &[Cell], fades: bool) -> Vec<bool> {
    let fits = |c: &Cell, i: usize| if c.what == What::Have(i) { Some(c.by) } else { c.near.iter().flatten().find(|n| n.0 == i).map(|n| n.1) };
    let as_before = |c: &Cell, i: usize, by: f64| before.iter().filter(|b| b.column == c.column).filter_map(|b| fits(b, i)).any(|was| (was - by).abs() <= STEADY);
    now.iter().map(|c| match (c.what, c.near[0]) {
        (What::Have(i), _) => as_before(c, i, c.by) || !fades && before.iter().any(|b| b.what == c.what),
        (What::Unknown, Some((i, by))) => as_before(c, i, by),
        _ => true,
    }).collect()
}

/// The same by what is there for sure only, where so many things agree.
fn moved(a: &[Cell], b: &[Cell], sure: &[bool], agree: usize) -> Option<f64> {
    let mut by: Vec<f64> = b.iter().zip(sure).filter(|(d, sure)| **sure && matches!(d.what, What::Have(_))).filter_map(|(d, _)| Some(a.iter().find(|c| c.what == d.what)?.y - d.y)).collect();
    by.sort_by(f64::total_cmp);
    let most = by.get(by.len() / 2).copied()?;
    (by.iter().filter(|b| (**b - most).abs() < 7.0).count() >= agree).then_some(most)
}

/// How far a list moved up from one look to the next, in px of a 4K screen: by what was in sight both times. None: that says nothing.
fn shift(a: &[Cell], b: &[Cell]) -> Option<f64> {
    if still(a, b) {
        return Some(a.iter().zip(b).map(|(c, d)| c.y - d.y).next().unwrap_or(0.0));
    }
    let mut by: Vec<f64> = a.iter().filter(|c| matches!(c.what, What::Have(_))).filter_map(|c| Some(c.y - b.iter().find(|d| d.what == c.what)?.y)).collect();
    by.sort_by(f64::total_cmp);
    by.get(by.len() / 2).copied().or_else(|| {
        // (nothing but locks: their rows say it, as long as it isn't more than a few px)
        let locks = |cells: &[Cell]| cells.iter().any(|c| c.what == What::Locked) && !cells.iter().any(|c| matches!(c.what, What::Have(_)));
        let (c, d) = (a.first()?, b.first()?);
        Some(c.y - d.y).filter(|by| locks(a) && locks(b) && by.abs() < FEW)
    })
}

/// The same pictures at the same places. What isn't clear says nothing, as long as something else does.
fn still(a: &[Cell], b: &[Cell]) -> bool {
    let has = |c: &Cell| matches!(c.what, What::Have(_));
    let other = |c: &Cell, d: &Cell| has(c) && has(d) && c.what != d.what;
    let known = a.iter().zip(b).any(|(c, d)| has(c) && c.what == d.what) || !a.iter().any(has) || !b.iter().any(has);
    known && a.len() == b.len() && a.iter().zip(b).all(|(c, d)| c.column == d.column && (c.y - d.y).abs() < 7.0 && !other(c, d) && (c.what == What::Locked) == (d.what == What::Locked))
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
        /// Which list is open.
        Shelf(usize),
    }

    /// A list as the game has it: so many columns, its rows so far apart, where the middle of its first and last row in sight can be,
    /// and what stands in it in which order: what the player has first.
    struct List {
        columns: usize,
        pitch: f64,
        high: f64,
        seen: (f64, f64),
        has: Vec<usize>,
        locked: usize,
        y: f64,
        goal: f64,
        /// With how many notches it was turned last.
        fast: f64,
        /// It was turned beyond its end: since when it gives, and which way and how far.
        gives: Option<(f64, f64)>,
        /// It doesn't move before.
        waits: f64,
        /// It has an order; and its first place is for none.
        ordered: bool,
        none: usize,
        /// The page shows when it is at its upper end.
        says: bool,
    }

    impl List {
        /// Where it is seen to stand: at its end it gives a little, and springs back.
        fn shown(&self, now: f64) -> f64 {
            self.y + self.gives.map_or(0.0, |(since, by)| by * ((now - since) / 0.35 * std::f64::consts::PI).clamp(0.0, std::f64::consts::PI).sin())
        }

        fn end(&self) -> f64 {
            ((self.none + self.has.len() + self.locked).div_ceil(self.columns) as f64 * self.pitch - self.high).max(0.0)
        }
    }

    /// The game's pages as they behave: each takes its time to come. After a click the page says at once which list it is, but the old
    /// one's things may stay a moment, and the new ones fade in; the wheel makes a list glide; now and then a picture isn't clear.
    struct Game {
        lists: Vec<List>,
        at: At,
        to: Option<(At, f64)>,
        slow: f64,
        /// The list that is still in sight, until then; and since when the new one fades in, and for how long.
        old: Option<(usize, f64)>,
        since: f64,
        each: f64,
        /// So long the old one stays and nothing is there. None: some time.
        answers: Option<f64>,
        /// The lists open where the game opens them: avatars and frames where the chosen one stands, the others at their upper end.
        /// Else anywhere.
        opens: bool,
        /// A turn of the wheel begins from where the list is. Else it adds to what the last one left.
        anew: bool,
        springs: bool,
        notch: f64,
        blind: u64,
        wanted: usize,
        dice: Dice,
        clicks: usize,
    }

    /// What one of the seven lists of the profile looks like: its columns, how far apart its rows are, how high it is, how far from
    /// its ends a row has to be to be seen whole, and how much it can hold.
    const PROFILE: [(usize, f64, f64, f64, usize); 7] = [(4, 230.4, 1098.0, 88.0, 51), (4, 230.4, 1098.0, 72.0, 42), (1, 141.0, 1275.0, 20.0, 32), (1, 141.0, 1275.0, 20.0, 69), (1, 165.3, 1275.0, 64.0, 20), (1, 165.3, 1416.0, 64.0, 7), (1, 408.6, 1553.0, 178.0, 35)];
    /// How much the wardrobe's lists can hold, how much of it can be worn, and whether the first place is for none.
    const WARDROBE: [(usize, u64, usize); 7] = [(34, 1, 0), (13, 1, 0), (24, 1, 0), (13, 1, 0), (34, 1, 0), (207, 10, 0), (35, 1, 1)];

    impl Game {
        fn new(seed: u64, shares: &[u64]) -> Game {
            let mut dice = Dice(seed * 7919 + 13);
            let lists = PROFILE.iter().map(|(columns, pitch, high, edge, n)| {
                let share = shares[dice.below(shares.len() as u64) as usize];
                let mut all: Vec<usize> = (0..*n).collect();
                // (the game puts them in no order)
                for i in 0..all.len() {
                    let j = dice.below(all.len() as u64) as usize;
                    all.swap(i, j);
                }
                let has: Vec<usize> = all.into_iter().filter(|_| dice.below(100) < share).collect();
                List { columns: *columns, pitch: *pitch, high: *high, seen: (*edge, high - edge), locked: n - has.len(), has, y: 0.0, goal: 0.0, fast: 1.0, gives: None, waits: 0.0, ordered: false, none: 0, says: dice.one_in(2) }
            }).collect();
            let at = [At::World, At::World, At::OtherPage, At::Menu, At::Shelf(dice.below(7) as usize)][dice.below(5) as usize];
            let (slow, notch) = ((0.05 + dice.below(60) as f64 / 100.0) * if dice.one_in(8) { SLOW_PC } else { 1.0 }, [862.0, 512.0, 300.0, 700.0][dice.below(4) as usize]);
            let each = [0.0, 0.15, 0.25][dice.below(3) as usize];
            Game { lists, at, to: None, slow, old: None, since: 0.0, each, answers: None, opens: false, anew: dice.one_in(2), springs: dice.one_in(2), notch, blind: [0, 60, 20][dice.below(3) as usize], wanted: 0, dice, clicks: 0 }
        }

        /// The wardrobe: lists with an order, in which what is worn stands first.
        fn wardrobe(seed: u64, shares: &[u64]) -> Game {
            let mut g = Game::new(seed, shares);
            g.lists = WARDROBE.iter().map(|(n, worn, none)| {
                let share = shares[g.dice.below(shares.len() as u64) as usize];
                let has: Vec<usize> = (0..*n).filter(|_| g.dice.below(100) < share).collect();
                let mut first: BTreeSet<usize> = BTreeSet::new();
                for _ in 0..g.dice.below(worn + 1) {
                    first.extend(has.get(g.dice.below(has.len() as u64) as usize));
                }
                let has: Vec<usize> = first.iter().copied().chain(has.iter().copied().filter(|i| !first.contains(i))).collect();
                List { columns: 3, pitch: 326.3, high: 1406.0, seen: (90.0, 1324.0), locked: n - has.len(), has, y: 0.0, goal: 0.0, fast: 1.0, gives: None, waits: 0.0, ordered: true, none: *none, says: g.dice.one_in(2) }
            }).collect();
            g
        }

        /// The pages as slow as they were measured in the game.
        fn measured(mut self) -> Game {
            (self.at, self.slow, self.each, self.answers, self.opens, self.anew, self.springs, self.notch, self.blind) = (At::World, 0.4, 0.25, Some(0.05), true, true, true, 862.0, 0);
            self
        }

        fn tick(&mut self, now: f64, dt: f64) {
            if let Some((to, when)) = self.to && now >= when {
                let was = self.at;
                (self.at, self.to, self.old, self.since) = (to, None, None, now);
                if let At::Shelf(i) = to {
                    let stays = self.answers.unwrap_or_else(|| self.dice.below(8) as f64 / 100.0);
                    if let At::Shelf(w) = was {
                        (self.old, self.since) = (Some((w, now + stays)), now + 2.0 * stays);
                    }
                    let l = &mut self.lists[i];
                    let y = match (self.opens, l.columns) {
                        (false, _) => self.dice.below(1000) as f64 / 1000.0 * l.end(),
                        (true, 4) => (self.dice.below(l.has.len() as u64) as usize / 4) as f64 * l.pitch,
                        _ => 0.0,
                    };
                    (l.y, l.goal) = (y.min(l.end()), y.min(l.end()));
                }
            }
            let notch = self.notch;
            for l in self.lists.iter_mut().filter(|l| now >= l.waits) {
                let fast = l.fast * notch * 1.7 * dt;
                l.y += ((l.goal - l.y) * (dt * 14.0).min(1.0)).clamp(-fast, fast);
                if (l.goal - l.y).abs() < 2.0 {
                    l.y = l.goal;
                }
            }
        }

        fn look(&mut self, now: f64) -> Up {
            if self.to.is_some_and(|t| !matches!((self.at, t.0), (At::Shelf(_), At::Shelf(_)))) || self.dice.one_in(self.blind * 3) {
                return Up::Nothing;
            }
            let i = match self.at {
                At::World | At::OtherPage => return Up::Nothing,
                At::Menu => return Up::Menu,
                At::Shelf(i) if i != self.wanted => return Up::Elsewhere,
                At::Shelf(i) => i,
            };
            // (what is still there of the list before is none of this one's pictures)
            let old = self.old.filter(|o| now < o.1).map(|o| o.0);
            let l = &self.lists[old.unwrap_or(i)];
            let all = l.has.len() + l.locked;
            let nothing = if l.ordered { What::Empty } else { What::Unknown };
            let mut cells = vec![];
            let stands = l.shown(now);
            let rows = (0usize..).map(|r| (r, l.pitch * (r as f64 + 0.5) - stands)).skip_while(|r| r.1 < l.seen.0).take_while(|r| r.1 <= l.seen.1);
            for (row, (r, y)) in rows.filter(|r| l.columns > 1 || r.0 < all + l.none).enumerate() {
                // (they fade in, the lower rows a little later)
                let there = if old.is_some() || self.each == 0.0 { 1.0 } else { ((now - self.since) / self.each - row as f64 * 0.1).min(1.0) };
                let glides = (l.goal - l.y).abs() >= 2.0;
                for column in 0..l.columns {
                    let off = (1.0 - there) * 60.0 + if glides { self.dice.below(40) as f64 / 10.0 } else { 0.0 };
                    let fits = |n: usize| 5.0 + ((n * 37 + 11) % 150) as f64 / 10.0 + off;
                    let (what, by, near) = match (r * l.columns + column).checked_sub(l.none) {
                        _ if there < 0.3 => (nothing, 0.0, [None; 4]),
                        // (one the player hasn't got shows before its lock, or looks like another one)
                        Some(n) if (l.has.len()..all).contains(&n) && n % 3 == 0 && (0.4..0.63).contains(&there) => (What::Have((0..all).filter(|i| !l.has.contains(i)).nth(n - l.has.len()).unwrap_or(0)), fits(n), [None; 4]),
                        Some(n) if n < l.has.len() && n % 7 == 0 && (0.5..0.8).contains(&there) => (What::Have((l.has[n] + 1) % all), 8.0 + (there - 0.65f64).abs() * 60.0, [None; 4]),
                        Some(n) if (l.has.len()..all).contains(&n) && there >= 0.7 => (What::Locked, 0.0, [None; 4]),
                        Some(n) if n >= all => (nothing, 0.0, [None; 4]),
                        Some(n) if there >= 0.85 && old.is_none() && !self.dice.one_in(self.blind) => { let own = fits(l.has[n]); if l.ordered { told(l.has[n], all, own, &mut self.dice) } else { (What::Have(l.has[n]), own, [None; 4]) } }
                        Some(n) if n < l.has.len() && !l.ordered && old.is_none() => (What::Unknown, 0.0, [Some((l.has[n], 12.0 + self.dice.below(80) as f64 / 10.0)), None, None, None]),
                        _ => (What::Unknown, 0.0, [None; 4]),
                    };
                    cells.push(Cell { row, column, y, what, by, near });
                }
            }
            Up::Shelf(cells.iter().any(|c| c.what != nothing).then_some(cells))
        }

        /// Does the page show that the wanted list is at its upper end?
        fn at_top(&self, now: f64) -> bool {
            let l = &self.lists[self.wanted.min(self.lists.len() - 1)];
            self.at == At::Shelf(self.wanted) && self.old.is_none_or(|o| now >= o.1) && l.says && l.shown(now).abs() < 6.0
        }

        fn act(&mut self, act: Act, now: f64) {
            self.clicks += usize::from(act != Act::Wait);
            let there = self.to.map_or(self.at, |t| t.0) == At::Shelf(self.wanted);
            assert!(act != Act::Toward || !there || !self.lists[0].ordered, "a second click takes off what is worn");
            if self.to.is_some() {
                return;
            }
            match (act, self.at) {
                (Act::Escape, At::World) => self.to = Some((At::Menu, now + self.slow)),
                (Act::Escape, _) => self.to = Some((At::World, now + self.slow)),
                (Act::Menu, At::Menu) => self.to = Some((At::Shelf(if self.opens { 1 } else { self.dice.below(7) as usize }), now + self.slow)),
                (Act::Toward, At::Shelf(_)) => self.to = Some((At::Shelf(self.wanted), now + 0.01)),
                (Act::Wheel(n), At::Shelf(i)) => {
                    let l = &mut self.lists[i];
                    // (while it springs back it hears no wheel)
                    if l.gives.is_some_and(|g| (g.0..g.0 + 0.35).contains(&now)) {
                        return;
                    }
                    let late = (self.since + self.each + 0.1 - now).max(0.0);
                    let n = if late > 0.0 { n.signum() } else { n };
                    let to = if self.anew { l.y } else { l.goal } - f64::from(n) * self.notch;
                    (l.goal, l.fast, l.waits) = (to.clamp(0.0, l.end()), f64::from(n.abs()), now + late);
                    // (it gives when it arrives there)
                    let way = (l.goal - l.y).abs() / (l.fast * self.notch * 1.7);
                    l.gives = (self.springs && to != l.goal).then_some((now + late + way, (to - l.goal).signum() * 35.0 * l.fast));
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
            let wait = if g.dice.one_in(60) { 80 + g.dice.below(300) } else { 25 + g.dice.below(20) };
            for _ in 0..wait.div_ceil(5) {
                now += 0.005;
                g.tick(now, 0.005);
            }
            g.wanted = w.shelf;
            let up = g.look(now);
            w.at_top = g.at_top(now);
            let act = w.step(&up, false, now);
            g.wanted = w.shelf;
            match act {
                Act::End(e) => return (w, e, now),
                Act::Wait => {}
                a => {
                    // (the pointer has to be there, and the button down for a moment)
                    for _ in 0..if matches!(a, Act::Toward | Act::Menu) { 13 } else { 1 } {
                        now += 0.005;
                        g.tick(now, 0.005);
                    }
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
            let mut g = Game::wardrobe(seed, &[3, 30, 70, 95, 100]);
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
    fn told(has: usize, all: usize, own: f64, dice: &mut Dice) -> (What, f64, [Option<(usize, f64)>; 4]) {
        // (one that the pointer was on, or that is see-through, fits less well)
        let own = if dice.one_in(25) { 24.5 + dice.below(60) as f64 / 10.0 } else { own };
        let mut near: Vec<(f64, usize)> = (0..all).map(|i| (own + differs(has, i), i)).collect();
        near.sort_by(|a, b| a.0.total_cmp(&b.0));
        let what = if near[0].0 <= 24.0 && near[1].0 - near[0].0 >= 8.0 { What::Have(near[0].1) } else { What::Unknown };
        let mut best = [None; 4];
        best.iter_mut().zip(&near).for_each(|(b, (d, i))| *b = Some((*i, *d)));
        (what, if what == What::Unknown { 0.0 } else { own }, if what == What::Unknown { best } else { [None; 4] })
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
                    let own = 5.0 + dice.below(150) as f64 / 10.0;
                    let (what, _, near) = told(*i, all, own, &mut dice);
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

    /// Two that look alike side by side (37 and 38), as they stood in a real list: each fits its picture as in the look before, the second
    /// one less well than the first. Both of them count.
    #[test]
    fn one_of_two_alike_says_nothing_of_the_other() {
        let cell = |column: usize, by: f64| Cell { row: 0, column, y: 500.0, what: What::Unknown, by, near: [Some((37, by)), Some((38, by)), Some((46, 32.0)), None] };
        let look = [cell(1, 20.9), cell(2, 25.6)];
        assert_eq!(steady(&look, &look, true), [true, true]);
        // (still fading in: the second one fits better than it did, and just as well as the first one before)
        assert_eq!(steady(&[cell(1, 20.9), cell(2, 31.0)], &[cell(1, 20.9), cell(2, 21.5)], true), [true, false]);
    }

    #[test]
    fn every_players_lists_are_read_whole() {
        let (mut slowest, mut all) = (0.0f64, 0.0);
        let games = if cfg!(debug_assertions) { 60 } else { 400 };
        for seed in 0..games {
            let mut g = Game::new(seed, &[0, 5, 40, 90, 100]);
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

    /// Somebody who has some of everything, with the pages as slow as they were measured in the game.
    #[test]
    fn it_takes_as_long_as_it_must() {
        for (name, most, game) in [("profile", 15.0, Game::new as fn(u64, &[u64]) -> Game), ("wardrobe", 17.0, Game::wardrobe)] {
            let (mut all, mut clicks, games) = (0.0, 0, 40);
            for seed in 0..games {
                let mut g = game(seed, &[2, 10, 25, 50, 100]).measured();
                let (w, end, took) = walk(&mut g);
                assert_eq!(end, Stop::Done, "{name} {seed}");
                for (i, (r, l)) in w.read.iter().zip(&g.lists).enumerate() {
                    assert!(r.has.len() + r.unsure == l.has.len() && r.has.iter().all(|h| l.has.contains(h)), "{name} {seed}, list {i}: {} and {} unsure of {}", r.has.len(), r.unsure, l.has.len());
                }
                (all, clicks) = (all + took, clicks + g.clicks);
            }
            let (all, clicks) = (all / games as f64, clicks / games as usize);
            println!("the {name} takes {all:.1} s on average, with {clicks} clicks and turns");
            assert!(all < most, "{name}: {all:.1} s");
        }
    }
}
