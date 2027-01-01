//! The walk through a player's Battle Parties on the game's Aniimo page (party_tour.rs): each party is opened once, and each
//! Aniimo in them is clicked once on the panel's first and second tab, for the page's readers. Here is only what to click next,
//! told by what a picture of the game shows: nothing in here touches the game. It goes by what it sees and not by what it did.
//!
//! In the game a click on a party puts it in use at once, so the one that was in use before is chosen again at the end. Never
//! clicked are an empty party, the list's last card (it sells another party), a card's pencil, and the sign that takes an
//! Aniimo out of its party.

use crate::battle_parties::{CARD_PITCH, PARTIES_MAX, SLOTS};
use alogs_reader::aniilog_pages::{Hang, Spot};
use std::collections::{BTreeMap, BTreeSet};

/// The open party's name above its four: opens the list of parties.
pub const PARTIES: Spot = Spot(Hang::Left, 470.0, 334.0);
/// "Combat", the first of the page's three parts.
pub const COMBAT: Spot = Spot(Hang::Right, 2525.0, 120.0);
/// "Aniimo Management" in the game's menu (Esc).
pub const MENU_ANIIMO: Spot = Spot(Hang::Right, 2886.0, 475.0);
/// The panel's first two tabs.
pub const TABS: [Spot; 2] = [Spot(Hang::Right, 2954.0, 320.0), Spot(Hang::Right, 3199.0, 320.0)];
/// In the middle of the open list, for the wheel.
pub const LIST: Spot = Spot(Hang::Left, 526.0, 1100.0);

/// One of the open party's four, below its CP: far from the sign that takes it out (at its upper left) and from the mark
/// at its upper right.
pub fn row(i: usize) -> Spot {
    Spot(Hang::Left, 700.0, 622.0 + 311.6 * i as f64)
}

/// A card of the list, beside its CP: far from its pencil.
pub fn card(top: f64) -> Spot {
    Spot(Hang::Left, 300.0, top + 290.0)
}

/// So long after a click was made, or the wheel turned, nothing that is seen counts, and what is seen then counts once it stood
/// so long.
const AFTER_S: f64 = 0.05;
const WHEEL_S: f64 = 0.15;
const STILL_S: f64 = 0.1;
/// An Aniimo whose panel can't be read whole is let go of after so long, and so are a place whose Aniimo isn't clear and a
/// party that shows none.
const UNREAD_S: f64 = 1.5;
const EMPTY_S: f64 = 0.6;
/// A click that changed nothing is made again after so long, and so often at most.
const AGAIN_S: f64 = 1.5;
const PAGE_AGAIN_S: f64 = 3.5;
const TRIES: usize = 5;
const CLICKS: usize = 4;
/// Nothing was done for so long because the open party never looked the same twice: then it is taken as it is.
const RESTLESS_S: f64 = 3.0;
/// Something that isn't known, the world or another page: the page's own key, and where that does nothing, Esc, which closes what
/// is open or brings up the game's menu. So often at most; then it stops and says so.
const LOST_MAX: usize = 3;
/// How long each of them is waited for: at the beginning, after Esc, after the key, and after a click on one of the pages.
const START_S: f64 = 1.0;
const LOST_S: f64 = 2.0;
const KEY_S: f64 = 3.5;
const OPENING_S: f64 = 6.0;
/// The first turn of the wheel, up, in notches: a whole list, as the game moves it; and how many looks for one card are enough.
const ALL: i32 = PARTIES_MAX as i32 + 2;
const SEEKS: usize = 16;
/// Less than this (px of a 4K screen) is no movement of the list.
const UNKNOWN: f64 = 10.0;
/// How long all of it may take.
const LIMIT_S: f64 = 600.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// A party with at least one Aniimo: which one, as long as the walk lasts.
    Party(usize),
    Empty,
}

/// A whole card of the open list.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Card {
    pub kind: Kind,
    /// Its upper edge (px of a 4K screen).
    pub top: f64,
    /// It is open on the page; and it is the one in use. Mostly one party is both.
    pub open: bool,
    pub in_use: bool,
}

/// One of the open party's four places.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Row {
    /// An Aniimo stands there, and which one it is, where that is clear.
    pub there: bool,
    pub who: Option<usize>,
    pub chosen: bool,
}

/// How much the panel's open tab said of the chosen Aniimo for certain.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
pub enum Read {
    #[default]
    Nothing,
    Some,
    All,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub enum Up {
    /// The world, or a page that isn't known.
    #[default]
    Nothing,
    /// The game's menu.
    Menu,
    /// The Aniimo page, but not its part with the parties.
    Elsewhere,
    /// The list of parties is open, with these whole cards in sight (none while it moves).
    List(Vec<Card>),
    /// The open party, and which of the panel's tabs is open.
    Party { rows: [Row; SLOTS], tab: Option<usize> },
}

/// What a picture of the game shows.
#[derive(Debug, Clone, Default)]
pub struct View {
    pub up: Up,
    pub read: Read,
    /// The parties all of whose Aniimo were read already: they needn't be opened.
    pub known: BTreeSet<usize>,
}

fn alike(a: &[Card], b: &[Card]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(a, b)| (a.kind, a.open, a.in_use) == (b.kind, b.open, b.in_use) && (a.top - b.top).abs() <= 1.5)
}

fn same(a: &Up, b: &Up) -> bool {
    match (a, b) {
        (Up::List(a), Up::List(b)) => alike(a, b),
        (a, b) => a == b,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum End {
    /// Every party was gone through, and the one from the beginning is in use again.
    Done,
    /// Not to the Aniimo page, or not back to it.
    Lost,
    /// A click did nothing, again and again.
    Stuck,
    TimeUp,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Act {
    Wait,
    Click(Spot),
    /// The wheel over the open list, by so many notches (more than 0: up).
    Wheel(i32),
    /// The game's own key for the page.
    Shortcut,
    Escape,
    End(End),
}

/// What a click is for: the same again means that it did nothing.
#[derive(Debug, Clone, Copy, PartialEq)]
enum For {
    Menu,
    Combat,
    List,
    Card(Kind),
    Row(usize, usize),
    Tab(usize),
}

impl For {
    fn again_s(self) -> f64 {
        if matches!(self, For::Menu | For::Combat) { PAGE_AGAIN_S } else { AGAIN_S }
    }
}

/// How far the list was looked through: to its top, down to where the empty ones begin, and from its end back up to there.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Scan {
    Up,
    Down,
    Back(usize),
    Done,
}

/// The party that was in use at the beginning. An empty one is told by the party before it and how many cards it is after that.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Home {
    Party(usize),
    Empty(Option<usize>, usize),
}

#[derive(Debug)]
pub struct Walk {
    started: f64,
    /// The parties in the list's order, and the ones known when its end was looked at.
    order: Vec<usize>,
    before: BTreeSet<usize>,
    scan: Scan,
    /// What the list showed before the last turn of the wheel and by how many notches that was; how often nothing came of it;
    /// how far one notch moves it; and how many move it by two cards.
    wheel: Option<(Vec<Card>, i32)>,
    flat: usize,
    notch: f64,
    step: i32,
    seeks: usize,
    /// Which way the list is moved for a party that isn't in sight.
    down: Option<bool>,
    home: Option<Home>,
    /// The party that was open at the beginning, as the list says it, who stood in it, and how often the one at the end was another.
    begun: Option<Home>,
    first: Option<[Option<usize>; SLOTS]>,
    astray: usize,
    moved: bool,
    /// The party that is open, as far as is known, and whether all of it was gone through.
    open: Option<usize>,
    gone: bool,
    done: BTreeSet<usize>,
    given_up: BTreeSet<usize>,
    /// What was read of each Aniimo on the two tabs. (`None`: not looked at yet.)
    got: BTreeMap<usize, [Option<Read>; 2]>,
    /// How often each was clicked on a tab; and how often in a row the open party showed nobody.
    clicks: BTreeMap<(usize, usize), usize>,
    blank: usize,
    /// Places whose Aniimo wasn't clear.
    pub unclear: usize,
    /// How often a party was opened.
    pub openings: usize,
    seen: Option<(Up, f64)>,
    did: Option<(For, f64, usize)>,
    acted: f64,
    lost: usize,
    /// What was pressed last, on something that isn't known.
    pressed: Option<Act>,
}

impl Walk {
    pub fn new(now: f64) -> Walk {
        Walk { started: now, order: vec![], before: BTreeSet::new(), scan: Scan::Up, wheel: None, flat: 0, notch: 0.0, step: 1, seeks: 0, down: None, home: None, begun: None, first: None, astray: 0, moved: false,
            open: None, gone: false, done: BTreeSet::new(), given_up: BTreeSet::new(), got: BTreeMap::new(), clicks: BTreeMap::new(), blank: 0, unclear: 0, openings: 0, seen: None, did: None, acted: now, lost: 0, pressed: None }
    }

    /// The Aniimo looked at on both tabs.
    pub fn aniimo(&self) -> impl Iterator<Item = usize> {
        self.got.iter().filter(|g| g.1.iter().all(Option::is_some)).map(|g| *g.0)
    }

    /// How many of them have something the panel didn't say for certain.
    pub fn partly(&self) -> usize {
        self.got.values().filter(|g| g.iter().any(|r| r.is_some_and(|r| r != Read::All))).count()
    }

    /// The party that is open, where it was clicked in the list or is the one in use there.
    pub fn open(&self) -> Option<usize> {
        self.open
    }

    pub fn parties(&self) -> usize {
        self.order.len()
    }

    /// Is the party from the beginning in use, as far as is known?
    pub fn at_home(&self) -> bool {
        // (a card that was clicked just now counts)
        let (moved, open) = match self.did {
            Some((For::Card(Kind::Party(id)), ..)) => (true, Some(id)),
            _ => (self.moved, self.open),
        };
        !moved || match self.home {
            Some(Home::Party(h)) => open == Some(h),
            Some(Home::Empty(..)) => open.is_none(),
            None => false,
        }
    }

    /// The last step in short, in numbers alone, for the log.
    pub fn did(&self) -> String {
        match (&self.did, self.pressed) {
            (_, Some(a)) => format!("{a:?}"),
            (Some((what, _, n)), _) => format!("{what:?}{}", if *n > 1 { " again" } else { "" }),
            _ => String::new(),
        }
    }

    /// The step was made only now: a click takes a moment itself, and the wheel longer.
    pub fn made(&mut self, now: f64) {
        self.acted = now;
        if let Some(d) = &mut self.did {
            d.1 = now;
        }
    }

    /// A click for this; the walk ends where it was made often enough and nothing came of it.
    fn click(&mut self, what: For, spot: Spot, now: f64) -> Act {
        let n = match self.did {
            Some((w, at, n)) if w == what => {
                if now - at < what.again_s() {
                    return Act::Wait;
                }
                if n >= TRIES {
                    return Act::End(End::Stuck);
                }
                n + 1
            }
            _ => 1,
        };
        (self.did, self.acted, self.wheel, self.down) = (Some((what, now, n)), now, None, None);
        Act::Click(spot)
    }

    fn turn(&mut self, by: i32, cards: &[Card], now: f64) -> Act {
        (self.wheel, self.acted, self.did) = (Some((cards.to_vec(), by)), now, None);
        Act::Wheel(by)
    }

    pub fn step(&mut self, v: &View, now: f64) -> Act {
        if now - self.started > LIMIT_S {
            return Act::End(End::TimeUp);
        }
        let since = match &self.seen {
            Some((was, since)) if same(was, &v.up) => *since,
            _ => {
                self.seen = Some((v.up.clone(), now));
                now
            }
        };
        let (mut still, after) = (now - since, now - self.acted);
        if after > RESTLESS_S && matches!(v.up, Up::Party { .. }) {
            still = after;
        }
        if after < AFTER_S {
            return Act::Wait;
        }
        if v.up == Up::Nothing {
            let wait = match self.pressed {
                Some(Act::Shortcut) => KEY_S,
                Some(_) => LOST_S,
                None if self.did.is_some() => OPENING_S,
                None => START_S,
            };
            if still < wait.min(LOST_S) || after < wait {
                return Act::Wait;
            }
            let key = self.pressed != Some(Act::Shortcut);
            if !key {
                self.lost += 1;
            }
            let press = if key { Act::Shortcut } else { Act::Escape };
            (self.acted, self.pressed, self.seen) = (now, Some(press), None);
            // (after the last Esc the key once more: it may have closed the last page over the world)
            return if self.lost > LOST_MAX { Act::End(End::Lost) } else { press };
        }
        self.pressed = None;
        if v.up != Up::Menu {
            self.lost = 0;
        }
        if still < STILL_S {
            return Act::Wait;
        }
        match &v.up {
            Up::Nothing => Act::Wait,
            Up::Menu => self.click(For::Menu, MENU_ANIIMO, now),
            Up::Elsewhere => self.click(For::Combat, COMBAT, now),
            // (moving still; or it isn't as it's known here)
            Up::List(cards) if cards.is_empty() => if still < UNREAD_S { Act::Wait } else { Act::End(End::Stuck) },
            Up::List(cards) => self.list(cards, &v.known, now),
            Up::Party { rows, tab } => self.party(rows, *tab, v, still, now),
        }
    }

    /// The open party: its Aniimo one after the other on the tab that is open, then on the other one.
    fn party(&mut self, rows: &[Row; SLOTS], tab: Option<usize>, v: &View, still: f64, now: f64) -> Act {
        if let Some((For::Card(kind), ..)) = self.did {
            // (the list closed after the click on that card)
            self.open = match kind {
                Kind::Party(id) => Some(id),
                Kind::Empty => None,
            };
            (self.gone, self.did, self.moved) = (false, None, true);
            self.openings += 1;
        }
        if !rows.iter().any(|r| r.there) {
            if still < EMPTY_S {
                return Act::Wait;
            }
            // (an empty one; or its Aniimo aren't there yet: then the list says that it has some, and it is opened again)
            if let Some(id) = self.open.filter(|_| !matches!(self.did, Some((For::List, ..)))) {
                self.blank += 1;
                if self.blank >= 3 {
                    (self.blank, _) = (0, self.given_up.insert(id));
                }
            }
            return self.onward(rows, &v.known, now);
        }
        let unclear = rows.iter().filter(|r| r.there && r.who.is_none()).count();
        if unclear > 0 && still < EMPTY_S {
            return Act::Wait;
        }
        if !self.gone && !self.moved && self.first.is_none() {
            self.first = Some(rows.map(|r| r.who));
        }
        if let (Some(t), Some(who)) = (tab, rows.iter().find(|r| r.chosen).and_then(|r| r.who))
            && self.got.entry(who).or_default()[t].is_none()
        {
            if v.read != Read::All && still < UNREAD_S {
                return Act::Wait;
            }
            self.got.entry(who).or_default()[t] = Some(v.read);
        }
        // (one that is called something else once it is chosen would be clicked for ever)
        for (who, t) in self.clicks.iter().filter(|c| *c.1 >= CLICKS).map(|c| *c.0) {
            self.got.entry(who).or_default()[t].get_or_insert(Read::Nothing);
        }
        let needs = |t: usize| rows.iter().position(|r| r.who.is_some_and(|w| self.got.get(&w).is_none_or(|g| g[t].is_none())));
        if let Some(t) = tab {
            if let Some(i) = needs(t) {
                let who = rows[i].who.unwrap_or(0);
                let act = self.click(For::Row(who, t), row(i), now);
                *self.clicks.entry((who, t)).or_default() += usize::from(matches!(act, Act::Click(_)));
                return act;
            }
            if needs(1 - t).is_some() {
                return self.click(For::Tab(1 - t), TABS[1 - t], now);
            }
        } else if let Some(i) = needs(0).or_else(|| needs(1)) {
            // (no panel: nobody is chosen, or its third tab is open)
            if rows[i].chosen {
                return self.click(For::Tab(0), TABS[0], now);
            }
            return self.click(For::Row(rows[i].who.unwrap_or(0), 2), row(i), now);
        }
        if !std::mem::replace(&mut self.gone, true) {
            self.unclear += unclear;
        }
        self.blank = 0;
        self.onward(rows, &v.known, now)
    }

    /// From a party that is done with: to the list, or that was all.
    fn onward(&mut self, rows: &[Row; SLOTS], known: &BTreeSet<usize>, now: f64) -> Act {
        let home = match self.home {
            Some(Home::Party(h)) => self.open == Some(h),
            Some(Home::Empty(..)) => self.open.is_none(),
            None => true,
        };
        if self.scan == Scan::Done && home && self.target(known).is_none() {
            let other = |a: Option<usize>, b: Option<usize>| a.zip(b).is_some_and(|(a, b)| a != b);
            if self.moved && self.astray < 2 && self.begun == self.home && self.first.is_some_and(|f| f.iter().zip(rows).any(|(f, r)| other(*f, r.who))) {
                // (another party than at the beginning: the list says which one it is)
                self.astray += 1;
                self.open = None;
            } else {
                return Act::End(End::Done);
            }
        }
        self.click(For::List, PARTIES, now)
    }

    /// The next party to open.
    fn target(&self, known: &BTreeSet<usize>) -> Option<usize> {
        self.order.iter().copied().find(|p| !self.done.contains(p) && !known.contains(p) && !self.given_up.contains(p))
    }

    /// The cards in sight put into the list's order as known.
    fn order(&mut self, cards: &[Card]) {
        let seen: Vec<usize> = cards.iter().filter_map(|c| if let Kind::Party(id) = c.kind { Some(id) } else { None }).collect();
        for (i, id) in seen.iter().enumerate() {
            if self.order.contains(id) {
                continue;
            }
            let place = |id: &usize| self.order.iter().position(|o| o == id);
            let at = seen[..i].iter().rev().find_map(place).map(|p| p + 1).or_else(|| seen[i + 1..].iter().find_map(place));
            // (on the way back up from the list's end: above the ones seen there)
            let else_at = if matches!(self.scan, Scan::Back(n) if n > 0) { self.before.len() } else { self.order.len() };
            self.order.insert(at.unwrap_or(else_at), *id);
        }
    }

    fn list(&mut self, cards: &[Card], known: &BTreeSet<usize>, now: f64) -> Act {
        if self.wheel.is_some() && now - self.acted < WHEEL_S {
            return Act::Wait;
        }
        let which = |i: usize| match cards[i].kind {
            Kind::Party(id) => Home::Party(id),
            Kind::Empty => {
                let before = cards[..i].iter().enumerate().rev().find_map(|(j, c)| if let Kind::Party(id) = c.kind { Some((id, i - j)) } else { None });
                Home::Empty(before.map(|b| b.0), before.map_or(0, |b| b.1))
            }
        };
        // (until a party is chosen: the one in use, wherever in the list it comes into sight)
        let better = |old: Option<Home>| matches!(old, None | Some(Home::Empty(None, _)));
        if let Some(i) = cards.iter().position(|c| c.in_use).filter(|_| !self.moved && better(self.home)) {
            self.home = Some(which(i));
        }
        if let Some(i) = cards.iter().position(|c| c.open) {
            let open = which(i);
            if !self.moved && better(self.begun) {
                self.begun = Some(open);
            }
            self.open = if let Home::Party(id) = open { Some(id) } else { None };
        }
        if let Some(o) = self.open.filter(|_| self.gone) {
            self.done.insert(o);
        }
        // by how much a notch of the wheel moves the list
        let was = self.wheel.take();
        let flat = was.as_ref().is_some_and(|w| alike(&w.0, cards));
        // (nothing came of it: once more, a turn of the wheel can get lost)
        self.flat = if flat { self.flat + 1 } else { 0 };
        if self.scan != Scan::Up || self.flat >= 2 {
            self.order(cards); // (from its top on: opened, it stands at the party in use)
        }
        if let Some((old, by)) = &was {
            let moved = old.iter().find_map(|o| cards.iter().find(|c| c.kind == o.kind && c.kind != Kind::Empty).map(|c| (c.top - o.top).abs()));
            // (at the list's ends it moves less, so the most counts, and a turn over the whole list doesn't)
            if let Some(px) = moved.filter(|px| *px > self.notch.max(UNKNOWN) * f64::from(by.abs()) && by.abs() <= self.step) {
                self.notch = px / f64::from(by.abs());
                self.step = ((2.05 * CARD_PITCH / self.notch).floor() as i32).clamp(1, 20);
            }
        }
        match self.scan {
            Scan::Up if self.flat < 2 => return self.turn(if was.is_none() { ALL } else if flat { 3 } else { ALL / 2 }, cards, now),
            Scan::Up => (self.scan, self.flat) = (Scan::Down, 0),
            Scan::Down => {}
            Scan::Back(0) if self.flat == 1 => return self.turn(-self.to_the_end(), cards, now),
            Scan::Back(n) => {
                if n >= SEEKS || cards.iter().any(|c| matches!(c.kind, Kind::Party(id) if self.before.contains(&id))) {
                    self.scan = Scan::Done;
                } else {
                    self.scan = Scan::Back(n + 1);
                    return self.turn(self.step, cards, now);
                }
            }
            Scan::Done => {}
        }
        if self.scan == Scan::Down {
            if self.flat >= 2 || self.order.len() >= PARTIES_MAX {
                self.scan = Scan::Done; // (its end: the wheel moves nothing any more)
            } else if self.notch > 0.0 && cards.iter().any(|c| c.kind == Kind::Empty) {
                // there can be parties after the empty ones
                self.before = self.order.iter().copied().collect();
                (self.scan, self.flat) = (Scan::Back(0), 0);
                return self.turn(-self.to_the_end(), cards, now);
            } else {
                return self.turn(-self.step, cards, now);
            }
        }
        if self.home.is_none() {
            self.home = self.begun; // (none of them says that it is in use)
        }
        if let Some(id) = self.target(known) {
            if let Some(c) = cards.iter().find(|c| c.kind == Kind::Party(id)) {
                self.seeks = 0;
                return self.click(For::Card(c.kind), card(c.top), now);
            }
            if self.seeks >= SEEKS {
                (self.seeks, _) = (0, self.given_up.insert(id));
                return Act::Wait;
            }
            return self.seek(id, cards, now);
        }
        // all is read: the party from the beginning again
        match self.home {
            Some(Home::Party(id)) => match cards.iter().find(|c| c.kind == Kind::Party(id)) {
                Some(c) => self.click(For::Card(c.kind), card(c.top), now),
                None if self.seeks < SEEKS => self.seek(id, cards, now),
                None => Act::End(End::Done),
            },
            Some(Home::Empty(Some(id), n)) => {
                let before = cards.iter().position(|c| c.kind == Kind::Party(id));
                match before.map(|i| cards.get(i + n)) {
                    Some(Some(c)) if c.kind == Kind::Empty => self.click(For::Card(c.kind), card(c.top), now),
                    Some(None) if self.seeks < SEEKS => {
                        self.seeks += 1;
                        self.turn(-1, cards, now)
                    }
                    None if self.seeks < SEEKS => self.seek(id, cards, now),
                    _ => Act::End(End::Done),
                }
            }
            _ => Act::End(End::Done),
        }
    }

    /// So many notches move the list from its top to its end, however long it is.
    fn to_the_end(&self) -> i32 {
        (PARTIES_MAX as f64 * CARD_PITCH / self.notch.max(UNKNOWN)).ceil().clamp(1.0, 60.0) as i32
    }

    /// The wheel towards a party that isn't in sight.
    fn seek(&mut self, id: usize, cards: &[Card], now: f64) -> Act {
        self.seeks += 1;
        let place = |id: usize| self.order.iter().position(|o| *o == id);
        let first = cards.iter().find_map(|c| if let Kind::Party(c) = c.kind { place(c) } else { None });
        // (only empty ones in sight: on the way it was going, or up, for they mostly come last)
        let way = first.map(|f| place(id).is_some_and(|want| f < want)).or(self.down);
        self.down = way;
        self.turn(match way {
            Some(true) => -self.step,
            Some(false) => self.step,
            None => ALL / 2,
        }, cards, now)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::battle_parties::CARD_H;

    /// Where the list's first card stands when it is at its top, its visible part, and how much higher the card in use is.
    const TOP: f64 = 441.0;
    const SIGHT: (f64, f64) = (438.0, 1747.0);
    const FOOT: f64 = 52.5;
    const OTHER: usize = 999;

    #[derive(Debug, Clone, Copy, PartialEq)]
    enum At {
        World,
        Menu,
        /// So many pages of something else, one over the other.
        Covered(usize),
        Elsewhere,
        Page { list: bool },
    }

    /// The game's Aniimo page, as far as the walk has to do with it.
    struct Game {
        /// Each party's Aniimo; fewer than 16 of them: a card that sells another one comes after them.
        parties: Vec<Vec<usize>>,
        /// The party open on the page, the one in use, and how long the game takes to put a chosen one in use.
        open: usize,
        in_use: usize,
        slow: f64,
        in_use_from: (usize, f64),
        takes_empty: bool,
        at: At,
        chosen: Option<usize>,
        tab: usize,
        /// What the panel shows, and since when.
        shown: Option<usize>,
        /// How far the list is scrolled, and by how much a notch of the wheel moves it.
        scroll: f64,
        scroll_to: (f64, f64),
        lags: f64,
        notch: f64,
        /// Nothing is known of a page while it comes up until then; the panel's pictures are there only after so long.
        until: f64,
        comes: f64,
        loads: f64,
        panel_at: f64,
        /// Every so many clicks one does nothing; the same for the wheel.
        drops: usize,
        clicks: usize,
        wheel: bool,
        usual_key: bool,
        /// Aniimo that nobody can tell, and ones whose panel never says everything.
        nobody: BTreeSet<usize>,
        partly: BTreeSet<usize>,
        /// How long the open party's places are bare after the page came up, one whose portrait is told only now and then, and one
        /// that is taken for another while it is chosen.
        bare: f64,
        bare_until: f64,
        flickers: Option<usize>,
        two_names: Option<usize>,
        read: BTreeSet<(usize, usize)>,
        escapes: usize,
        shortcuts: usize,
        chosen_parties: usize,
    }

    impl Game {
        fn new(seed: u64) -> Game {
            let mut n = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1;
            let mut dice = |max: u64| {
                n ^= n << 13;
                n ^= n >> 7;
                n ^= n << 17;
                (n >> 11) % max
            };
            let (cards, filled, kinds) = (8 + dice(9) as usize, 1 + dice(16) as usize, 4 + dice(60));
            let mut parties: Vec<Vec<usize>> = (0..cards).map(|i| {
                // (most players have them one after the other, some left gaps)
                if i >= filled || i > 0 && dice(9) == 0 {
                    return vec![];
                }
                let size = if dice(4) == 0 { 1 + dice(4) } else { 4 };
                let mut four: Vec<usize> = vec![];
                while four.len() < size as usize {
                    let a = dice(kinds) as usize;
                    if !four.contains(&a) {
                        four.push(a);
                    }
                }
                four
            }).collect();
            if dice(6) == 0 {
                parties[0].clear();
            }
            let in_use = dice(cards as u64) as usize;
            // (an empty one can be open while another one stays in use)
            let empty: Vec<usize> = (0..cards).filter(|&i| parties[i].is_empty()).collect();
            let open = if dice(8) == 0 && !empty.is_empty() && !parties[in_use].is_empty() { empty[dice(empty.len() as u64) as usize] } else { in_use };
            let at = match dice(9) {
                0 => At::World,
                1 => At::Menu,
                2 => At::Covered(1 + dice(2) as usize),
                3 => At::Elsewhere,
                4 => At::Page { list: true },
                _ => At::Page { list: false },
            };
            let some = |dice: &mut dyn FnMut(u64) -> u64, of: u64| (0..kinds as usize).filter(|_| dice(of) == 0).collect::<BTreeSet<usize>>();
            let (nobody, partly) = (some(&mut dice, 25), some(&mut dice, 8));
            let takes_empty = parties[in_use].is_empty();
            let mut g = Game { takes_empty, chosen: (!parties[open].is_empty()).then_some(0), shown: parties[open].first().copied(), parties, open, in_use, slow: dice(5) as f64 / 10.0, in_use_from: (in_use, 0.0), at, tab: dice(3) as usize, scroll: 0.0, scroll_to: (0.0, 0.0), lags: dice(14) as f64 / 100.0,
                notch: [348.5, 174.0, 120.0, 90.0, 350.0, 233.0][dice(6) as usize], until: 0.0, comes: dice(200) as f64 / 100.0, loads: 0.05 + dice(60) as f64 / 100.0, panel_at: 0.0,
                drops: [0, 0, 0, 5, 7, 11][dice(6) as usize], clicks: 0, wheel: true, usual_key: dice(5) != 0, nobody, partly, bare: if dice(3) == 0 { dice(250) as f64 / 100.0 } else { 0.0 }, bare_until: 0.0,
                flickers: (dice(12) == 0).then(|| dice(kinds) as usize), two_names: (dice(12) == 0).then(|| dice(kinds) as usize), read: BTreeSet::new(), escapes: 0, shortcuts: 0, chosen_parties: 0 };
            g.to_the_one_in_use();
            if dice(3) == 0 {
                g.scroll = (dice(3000) as f64).min(g.end());
                g.scroll_to.0 = g.scroll;
            }
            g
        }

        /// Each card's upper edge, the list scrolled or not, and the one that sells another party.
        fn tops(&self) -> Vec<f64> {
            (0..=self.parties.len()).map(|i| TOP + i as f64 * CARD_PITCH + if i > self.in_use { FOOT } else { 0.0 } - self.scroll).collect()
        }

        fn end(&self) -> f64 {
            let cards = self.parties.len() + usize::from(self.parties.len() < PARTIES_MAX);
            (cards as f64 * CARD_PITCH + FOOT - (SIGHT.1 - TOP)).max(0.0)
        }

        /// The open list stands so that two cards before the one in use can be seen.
        fn to_the_one_in_use(&mut self) {
            self.scroll = (self.open.saturating_sub(1) as f64 * CARD_PITCH).min(self.end());
            self.scroll_to = (self.scroll, 0.0);
        }

        fn view(&self, walk: &Walk, now: f64) -> View {
            let read: BTreeSet<usize> = walk.aniimo().collect();
            let known = (0..self.parties.len()).filter(|&p| !self.parties[p].is_empty() && self.parties[p].iter().all(|a| read.contains(a))).collect();
            let view = |up: Up, read: Read| View { up, read, known };
            if now < self.until {
                return view(Up::Nothing, Read::Nothing);
            }
            match self.at {
                At::World | At::Covered(_) => view(Up::Nothing, Read::Nothing),
                At::Menu => view(Up::Menu, Read::Nothing),
                At::Elsewhere => view(Up::Elsewhere, Read::Nothing),
                At::Page { list: true } => {
                    let tops = self.tops();
                    let cards = self.parties.iter().enumerate().map(|(i, p)| Card { kind: if p.is_empty() { Kind::Empty } else { Kind::Party(i) }, top: tops[i].round(), open: i == self.open, in_use: i == self.in_use });
                    view(Up::List(cards.filter(|c| c.top >= SIGHT.0 && c.top + CARD_H <= SIGHT.1).collect()), Read::Nothing)
                }
                At::Page { .. } => {
                    let four = &self.parties[self.open];
                    if now < self.bare_until {
                        return view(Up::Party { rows: Default::default(), tab: None }, Read::Nothing);
                    }
                    let gone = |a: usize| self.nobody.contains(&a) || self.flickers == Some(a) && (now / 0.09) as i64 % 2 == 0;
                    let called = |i: usize, a: usize| if self.two_names == Some(a) && self.chosen == Some(i) { OTHER } else { a };
                    let rows = std::array::from_fn(|i| Row { there: i < four.len(), who: four.get(i).copied().filter(|a| !gone(*a)).map(|a| called(i, a)), chosen: self.chosen == Some(i) });
                    let there = now >= self.panel_at;
                    let read = match self.shown {
                        Some(a) if there && self.tab < 2 && !self.partly.contains(&a) => Read::All,
                        Some(_) if there && self.tab < 2 => Read::Some,
                        _ => Read::Nothing,
                    };
                    view(Up::Party { rows, tab: Some(self.tab).filter(|t| *t < 2 && self.shown.is_some()) }, read)
                }
            }
        }

        fn lost(&mut self) -> bool {
            self.clicks += 1;
            self.drops > 0 && self.clicks % self.drops == 0
        }

        fn click(&mut self, s: Spot, now: f64) {
            if self.lost() {
                return;
            }
            let near = |o: Spot| o == s;
            match self.at {
                At::World | At::Covered(_) => panic!("a click into the game's world: {s:?}"),
                At::Menu if near(MENU_ANIIMO) => self.page(At::Elsewhere, now),
                At::Elsewhere if near(COMBAT) => self.page(At::Page { list: false }, now),
                At::Page { list: false } if near(PARTIES) => {
                    self.to_the_one_in_use();
                    self.at = At::Page { list: true };
                }
                At::Page { list: true } => {
                    assert_eq!((s.0, s.1), (Hang::Left, 300.0), "a click beside the cards: {s:?}");
                    let i = self.tops().iter().position(|t| (s.2 - t - 290.0).abs() < 5.0).unwrap_or_else(|| panic!("a click between the cards: {s:?}"));
                    assert!(i < self.parties.len(), "another party was nearly bought");
                    self.open = i;
                    // (an empty one is put in use only where one was at the beginning)
                    if !self.parties[i].is_empty() || self.takes_empty {
                        self.in_use_from = (i, now + self.slow);
                    }
                    self.chosen_parties += 1;
                    self.at = At::Page { list: false };
                    // (who was chosen stays chosen where the new party has it too)
                    self.chosen = self.shown.and_then(|a| self.parties[i].iter().position(|b| *b == a));
                }
                At::Page { .. } => {
                    let four = self.parties[self.open].clone();
                    if let Some(t) = TABS.iter().position(|t| near(*t)) {
                        assert!(self.shown.is_some(), "a tab of a panel that isn't there");
                        self.tab = t;
                    } else {
                        let i = (0..SLOTS).find(|&i| near(row(i))).unwrap_or_else(|| panic!("a click beside everything: {s:?}"));
                        assert!(i < four.len(), "a click on an empty place");
                        (self.chosen, self.shown) = (Some(i), Some(four[i]));
                    }
                    self.panel_at = now + self.loads;
                }
                at => panic!("a click beside everything on {at:?}: {s:?}"),
            }
        }

        fn page(&mut self, at: At, now: f64) {
            (self.at, self.until) = (at, now + self.comes);
            self.bare_until = self.until + self.bare;
        }

        fn wheel(&mut self, by: i32, now: f64) {
            assert_eq!(self.at, At::Page { list: true }, "the wheel beside the list");
            if !self.lost() && self.wheel {
                self.scroll_to = ((self.scroll_to.0 - f64::from(by) * self.notch).clamp(0.0, self.end()), now + self.lags);
            }
        }

        fn shortcut(&mut self, now: f64) {
            self.shortcuts += 1;
            match self.at {
                At::World | At::Menu if self.usual_key => self.page(At::Page { list: false }, now),
                At::World | At::Menu | At::Covered(_) => {}
                at => panic!("the key on {at:?}"),
            }
        }

        fn escape(&mut self, now: f64) {
            self.escapes += 1;
            let to = match self.at {
                At::Covered(1) | At::Menu | At::Elsewhere | At::Page { .. } => At::World,
                At::Covered(n) => At::Covered(n - 1),
                At::World => At::Menu,
            };
            self.page(to, now);
        }
    }

    /// Walks through a whole made-up game: how it ended and when.
    fn walk(g: &mut Game) -> (End, f64, Walk) {
        let (mut w, mut now) = (Walk::new(0.0), 0.0);
        loop {
            if now >= g.scroll_to.1 {
                g.scroll = g.scroll_to.0;
            }
            if now >= g.in_use_from.1 {
                g.in_use = g.in_use_from.0;
            }
            let v = g.view(&w, now);
            if let (Up::Party { tab: Some(t), .. }, Some(a), true) = (&v.up, g.shown, v.read > Read::Nothing && g.chosen.is_some()) {
                g.read.insert((a, *t));
            }
            let step = w.step(&v, now);
            match step {
                Act::Wait => {}
                Act::Click(s) => {
                    g.click(s, now);
                    now += 0.2;
                    w.made(now);
                }
                Act::Wheel(by) => {
                    now += 0.1 + 0.03 * f64::from(by.abs());
                    g.wheel(by, now);
                    w.made(now);
                }
                Act::Shortcut => g.shortcut(now),
                Act::Escape => g.escape(now),
                Act::End(e) => {
                    g.in_use = g.in_use_from.0;
                    return (e, now, w);
                }
            }
            now += 0.08;
        }
    }

    #[test]
    fn every_aniimo_is_read_on_both_tabs_and_the_party_from_the_beginning_is_in_use_again() {
        let (mut empty, mut empty_again) = (0, 0);
        for seed in 1..=3000 {
            let mut g = Game::new(seed);
            let home = g.in_use;
            let (end, took, w) = walk(&mut g);
            assert_eq!(end, End::Done, "game {seed}");
            let sure = |a: &usize| !g.nobody.contains(a) && g.flickers != Some(*a) && g.two_names != Some(*a);
            let all: BTreeSet<usize> = g.parties.iter().flatten().copied().filter(sure).collect();
            let want: BTreeSet<(usize, usize)> = all.iter().flat_map(|a| [(*a, 0), (*a, 1)]).collect();
            assert_eq!(want.difference(&g.read).count(), 0, "game {seed}: {:?} of {:?}", want.difference(&g.read).collect::<Vec<_>>(), g.parties);
            assert_eq!(w.aniimo().filter(|a| *a != OTHER && sure(a)).collect::<BTreeSet<_>>(), all, "game {seed}");
            // (an empty one among others can't always be told from them: then it says that another one is in use)
            assert!(g.in_use == home || g.parties[home].is_empty() && !w.at_home(), "game {seed}: {} in use, not {home} of {:?}", g.in_use, g.parties);
            empty_again += usize::from(g.parties[home].is_empty() && g.in_use == home);
            empty += usize::from(g.parties[home].is_empty());
            if g.flickers.is_none() && g.two_names.is_none() {
                assert_eq!(w.partly(), all.intersection(&g.partly).count(), "game {seed}");
            }
            assert!(took < 40.0 + 5.0 * all.len() as f64 + 4.0 * g.parties.len() as f64, "game {seed}: {took} s for {} Aniimo in {} parties", all.len(), g.parties.len());
        }
        println!("{empty_again} of {empty} empty parties were found again");
    }

    /// A usual list: eleven parties, and many Aniimo in several of them.
    fn eleven() -> Game {
        let mut g = Game::new(1);
        g.parties = vec![vec![0, 1, 2, 3], vec![1, 4, 5, 6], vec![7, 8, 9, 4], vec![10, 11, 4, 12], vec![3, 4, 13, 14], vec![0, 4, 15, 16], vec![17, 4, 18, 8], vec![2, 11, 4, 19],
            vec![20, 21, 22, 23], vec![0, 4, 15, 16], vec![3, 9, 4, 1], vec![], vec![], vec![], vec![]];
        (g.open, g.in_use_from, g.slow, g.scroll_to, g.lags) = (0, (0, 0.0), 0.1, (0.0, 0.0), 0.05);
        (g.in_use, g.at, g.tab, g.drops, g.notch, g.loads, g.scroll) = (0, At::Page { list: false }, 0, 0, 348.5, 0.12, 0.0);
        (g.chosen, g.shown) = (Some(0), Some(0));
        (g.nobody, g.partly, g.bare, g.flickers, g.two_names) = (BTreeSet::new(), BTreeSet::new(), 0.0, None, None);
        g
    }

    #[test]
    fn eleven_parties_take_about_half_a_minute() {
        let mut g = eleven();
        let (end, took, w) = walk(&mut g);
        println!("24 Aniimo in 11 parties: {took:.0} s, {} clicks, {} parties chosen", g.clicks, g.chosen_parties);
        assert_eq!((end, w.aniimo().count(), g.in_use, w.openings), (End::Done, 24, 0, 9));
        assert!(took < 60.0, "{took} s");
    }

    #[test]
    fn a_wheel_that_does_nothing_still_gets_through_the_list() {
        // (opened again, the list stands at the party in use: the next ones come into sight)
        let mut g = eleven();
        g.wheel = false;
        let (end, took, w) = walk(&mut g);
        assert_eq!((end, w.aniimo().count()), (End::Done, 24), "{took}");
        // (back up it can't get then, and says so)
        assert!(g.in_use != 0 && !w.at_home());
    }

    #[test]
    fn it_gives_up_when_the_page_never_comes() {
        let mut g = Game::new(5);
        (g.at, g.until) = (At::Covered(99), 1e9);
        let (end, took, _) = walk(&mut g);
        assert_eq!((end, g.clicks, g.escapes, g.shortcuts), (End::Lost, 0, 3, 4));
        assert!((17.0..24.0).contains(&took), "{took}");
    }

    #[test]
    fn a_player_without_any_party_is_done_at_once() {
        let mut g = Game::new(7);
        g.parties = vec![vec![]; 8];
        (g.open, g.in_use_from, g.scroll_to) = (0, (0, 0.0), (0.0, 0.0));
        (g.in_use, g.chosen, g.shown, g.at, g.drops, g.scroll) = (0, None, None, At::Page { list: false }, 0, 0.0);
        let (end, took, w) = walk(&mut g);
        assert_eq!((end, w.aniimo().count(), g.in_use), (End::Done, 0, 0));
        assert!(took < 25.0, "{took}");
    }
}
