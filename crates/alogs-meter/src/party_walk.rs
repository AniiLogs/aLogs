//! The walk through a player's Battle Parties on the game's Aniimo page (party_tour.rs): each party is opened once, and each
//! Aniimo in them is clicked once on the panel's first and second tab, for the page's readers. Here is only what to click next,
//! told by what a picture of the game shows: nothing in here touches the game. It goes by what it sees and not by what it did.
//!
//! The list is gone through from its top down, and each party is opened as soon as it comes into sight: opened again, the list
//! stands where it was. In the game a click on a party puts it in use at once, so the one that was in use before is chosen
//! again at the end. Never clicked are an empty party (but for that), the list's last card (it sells another party), a card's
//! pencil, and the sign that takes an Aniimo out of its party.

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

/// A card of the list, below its portraits and far from its pencil; still on it when the list glides on a little.
pub fn card(top: f64) -> Spot {
    Spot(Hang::Left, 300.0, top + 284.0)
}

/// So long after a click was made, or the wheel turned, nothing that is seen counts, and what is seen then counts once it stood
/// so long.
const AFTER_S: f64 = 0.03;
const WHEEL_S: f64 = 0.12;
/// Turned past an end, the list goes back: where it turns it stands still for a moment too, but not for so long more.
const TURNS_S: f64 = 0.055;
/// Pulled past its top, nothing in it is clicked for so long; staying there longer, that is where it stands.
const PAST_S: f64 = 1.5;
const BACK_S: f64 = 1.0;
const STILL_S: f64 = 0.04;
/// What the panel says of the Aniimo clicked last is waited for so long where something in it isn't clear, and so long where it
/// says nothing of this one at all: then it is clicked again, so often at most.
const UNCLEAR_S: f64 = 0.8;
const NOTHING_S: f64 = 1.0;
const CLICKS: usize = 4;
/// A place whose Aniimo isn't clear and a party that shows none are let go of after so long, and what a card says is waited
/// for this long.
const EMPTY_S: f64 = 0.6;
const UNSURE_S: f64 = 1.5;
/// The list goes away over the party that was chosen in it, and that one comes up: it isn't empty before this.
const BARE_S: f64 = 1.5;
/// Nothing was done for so long because the open party never looked the same twice: then it is taken as it is.
const RESTLESS_S: f64 = 3.0;
/// A click that changed nothing is made again after so long, and so often at most.
const AGAIN_S: f64 = 1.2;
const PAGE_AGAIN_S: f64 = 3.5;
const TRIES: usize = 5;
/// Something that isn't known, the world or another page: the page's own key, and where that does nothing, Esc, which closes what
/// is open or brings up the game's menu. So often at most; then it stops and says so.
const LOST_MAX: usize = 3;
/// How long each of them is waited for: at the beginning, after Esc, after the key, and after a click on one of the pages.
const START_S: f64 = 0.4;
const LOST_S: f64 = 2.0;
const KEY_S: f64 = 3.5;
const OPENING_S: f64 = 6.0;
/// One notch of the wheel moves the list by so much (px of a 4K screen), less than it takes to skip a card; each further one
/// that comes at once after it only adds a little, as the list glides. And so many at once move it to its top from anywhere.
pub const NOTCH: f64 = 862.0;
const MORE: f64 = 130.0;
const TO_TOP: i32 = 36;
/// Where the first card stands when the list is at its top.
const TOP: (f64, f64) = (430.0, 470.0);
/// How many turns of the wheel for one card are enough.
const SEEKS: usize = 10;
/// How long all of it may take.
const LIMIT_S: f64 = 600.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// A party with at least one Aniimo: which one, as long as the walk lasts.
    Party(usize),
    Empty,
}

/// A card of the open list.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Card {
    pub kind: Kind,
    /// Its upper edge (px of a 4K screen).
    pub top: f64,
    /// It is open on the page; and it is the one in use. Mostly one party is both.
    pub open: bool,
    pub in_use: bool,
    /// Only a part of it is in sight, and all that is known is that it is the one that is open. (All others are whole.)
    pub cut: bool,
}

/// One of the open party's four places.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Row {
    /// An Aniimo stands there, and which one it is, where that is clear.
    pub there: bool,
    pub who: Option<usize>,
    pub chosen: bool,
}

/// How much the panel's open tab said for certain of the Aniimo it is waited for (`Walk::on`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
pub enum Read {
    /// Nothing, or it still shows another one.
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
    /// The list of parties is open, with these cards in sight (none while it moves); `end`: no other one comes after them; `past`:
    /// it is pulled down past its top, and goes back by itself.
    List { cards: Vec<Card>, end: bool, past: bool },
    /// The open party, and which of the panel's tabs is open.
    Party { rows: [Row; SLOTS], tab: Option<usize> },
}

/// What a picture of the game shows.
#[derive(Debug, Clone, Default)]
pub struct View {
    pub up: Up,
    pub read: Read,
    /// The parties all of whose Aniimo were read already: they needn't be opened. And those whose cards weren't looked at yet.
    pub known: BTreeSet<usize>,
    pub unsure: BTreeSet<usize>,
}

/// The list's cards stand still when two pictures so far apart have them at the same place, but for so much (px of a 4K screen).
/// It glides on for a while after a turn of the wheel, and between two pictures right after each other that is hardly seen.
const STANDS_S: f64 = 0.045;
const STANDS_PX: f64 = 4.0;

#[derive(Debug, Clone, Default)]
pub struct Stand {
    tops: Vec<f64>,
    since: f64,
}

impl Stand {
    /// The cards' upper edges in a picture that the game showed at this time.
    pub fn still(&mut self, tops: &[f64], at: f64) -> bool {
        if self.tops.len() != tops.len() || self.tops.iter().zip(tops).any(|(a, b)| (a - b).abs() > STANDS_PX) {
            (self.tops, self.since) = (tops.to_vec(), at);
        }
        !tops.is_empty() && at - self.since >= STANDS_S
    }
}

fn alike(a: &[Card], b: &[Card]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(a, b)| (a.kind, a.open, a.in_use, a.cut) == (b.kind, b.open, b.in_use, b.cut) && (a.top - b.top).abs() <= 3.0)
}

fn same(a: &Up, b: &Up) -> bool {
    match (a, b) {
        (Up::List { cards: a, end: x, past: p }, Up::List { cards: b, end: y, past: q }) => (x, p) == (y, q) && alike(a, b),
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

/// How far the list was gone through: to its top (after so many turns of the wheel), down from there, or all of it.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Way {
    Top(usize),
    Down,
    Done,
}

/// The party that was in use at the beginning. An empty one, or one of which only a part was in sight, is told by the party before
/// it and how many cards it is after that.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Home {
    Party(usize),
    After(Option<usize>, usize),
}

#[derive(Debug, Clone)]
pub struct Walk {
    started: f64,
    /// The parties in the list's order.
    order: Vec<usize>,
    way: Way,
    /// What the list showed before the last turn of the wheel, and how often nothing came of it.
    was: Option<Vec<Card>>,
    flat: usize,
    seeks: usize,
    /// How often the party that was open at the beginning was looked for in the list.
    looked: usize,
    by_way: bool,
    /// Which way it is looked for among empty ones, and how often in a row the wheel did nothing for that.
    down: bool,
    dull: usize,
    /// How often it was looked for by several notches at once.
    far: i32,
    by: i32,
    home: Option<Home>,
    /// It was seen to be in use; or the whole list shows no party that is, so the empty one that is open is.
    sure: bool,
    /// The list is looked through for the one in use, and nothing is opened yet.
    through: bool,
    /// Who stood in the open party at the beginning, if that was the one in use, and how often the one at the end was another.
    first: Option<[Option<usize>; SLOTS]>,
    astray: usize,
    moved: bool,
    /// The party that is open, as far as is known, and whether all of it was gone through.
    open: Option<usize>,
    gone: bool,
    done: BTreeSet<usize>,
    given_up: BTreeSet<usize>,
    /// What was read of each Aniimo on the two tabs (`None`: not looked at yet), and the ones known from before.
    got: BTreeMap<usize, [Option<Read>; 2]>,
    kept: BTreeSet<usize>,
    /// The place of the Aniimo that was clicked last, whose panel is waited for, and since when.
    on: Option<usize>,
    on_since: f64,
    opened_at: f64,
    /// How often each was clicked on a tab; and how often in a row the open party showed nobody.
    clicks: BTreeMap<(usize, usize), usize>,
    blank: usize,
    /// Places whose Aniimo wasn't clear.
    pub unclear: usize,
    /// How often a party was opened, and the wheel turned.
    pub openings: usize,
    pub turns: usize,
    seen: Option<(Up, f64)>,
    did: Option<(For, f64, usize)>,
    acted: f64,
    lost: usize,
    /// What was pressed last, on something that isn't known.
    pressed: Option<Act>,
}

impl Walk {
    pub fn new(now: f64) -> Walk {
        Walk { started: now, order: vec![], way: Way::Top(0), was: None, flat: 0, seeks: 0, looked: 0, by_way: false, down: false, dull: 0, far: 0, by: 0, home: None, sure: false, through: false, first: None, astray: 0, moved: false, open: None, gone: false,
            done: BTreeSet::new(), given_up: BTreeSet::new(), got: BTreeMap::new(), kept: BTreeSet::new(), on: None, on_since: now, opened_at: f64::MIN, clicks: BTreeMap::new(), blank: 0, unclear: 0, openings: 0,
            turns: 0, seen: None, did: None, acted: now, lost: 0, pressed: None }
    }

    /// This Aniimo needn't be looked at: it was read before, and nothing says that it changed.
    pub fn has(&mut self, who: usize) {
        if self.got.insert(who, [Some(Read::All); 2]).is_none() {
            self.kept.insert(who);
        }
    }

    /// The Aniimo looked at on both tabs now.
    pub fn aniimo(&self) -> impl Iterator<Item = usize> {
        self.got.iter().filter(|g| g.1.iter().all(Option::is_some) && !self.kept.contains(g.0)).map(|g| *g.0)
    }

    /// How many of them have something the panel didn't say for certain.
    pub fn partly(&self) -> usize {
        self.got.values().filter(|g| g.iter().any(|r| r.is_some_and(|r| r != Read::All))).count()
    }

    /// The place of the Aniimo whose panel is waited for, and since when.
    pub fn on(&self) -> Option<(usize, f64)> {
        self.on.map(|i| (i, self.on_since))
    }

    /// The party that is open, where it was clicked in the list or is the one that is open there.
    pub fn open(&self) -> Option<usize> {
        match self.did {
            Some((For::Card(Kind::Party(id)), ..)) => Some(id),
            _ => self.open,
        }
    }

    pub fn parties(&self) -> usize {
        self.order.len()
    }

    #[cfg(test)]
    pub fn pretend(&mut self, place: usize, since: f64) {
        (self.on, self.on_since) = (Some(place), since);
    }

    /// The list of parties is open, as far as was seen last.
    pub fn list_open(&self) -> bool {
        matches!(self.seen, Some((Up::List { .. }, _)))
    }

    /// Is the party from the beginning in use, as far as is known?
    pub fn at_home(&self) -> bool {
        // (a card that was clicked just now counts)
        let (moved, open) = match self.did {
            Some((For::Card(Kind::Party(id)), ..)) => (true, Some(id)),
            Some((For::Card(Kind::Empty), ..)) => (true, None),
            _ => (self.moved, self.open),
        };
        !moved || match self.home {
            Some(Home::Party(h)) => open == Some(h),
            Some(Home::After(..)) => open.is_none(),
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

    /// The last click was one more for the same thing.
    pub fn again(&self) -> bool {
        self.did.is_some_and(|d| d.2 > 1)
    }

    /// The step was made only now: a click takes a moment itself, and the wheel longer.
    pub fn made(&mut self, now: f64) {
        self.acted = now;
        if let Some(d) = &mut self.did {
            d.1 = now;
            if matches!(d.0, For::Row(..) | For::Tab(_)) {
                self.on_since = now;
            } else if matches!(d.0, For::Card(_)) {
                self.opened_at = now;
            }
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
        (self.did, self.acted, self.was) = (Some((what, now, n)), now, None);
        Act::Click(spot)
    }

    fn turn(&mut self, by: i32, cards: &[Card], now: f64) -> Act {
        (self.was, self.acted, self.did, self.by) = (Some(cards.to_vec()), now, None, by);
        self.turns += 1;
        Act::Wheel(by)
    }

    /// The next step by this picture, which the game showed at this time: one from before the last click says nothing of what came of
    /// it, and a picture is seen only a moment after the game showed it.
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
        match &v.up {
            Up::Nothing => Act::Wait,
            Up::Menu | Up::Elsewhere if still < 2.0 * STILL_S => Act::Wait,
            Up::Menu => self.click(For::Menu, MENU_ANIIMO, now),
            Up::Elsewhere => self.click(For::Combat, COMBAT, now),
            // (moving still; or it isn't as it's known here)
            Up::List { cards, .. } if cards.iter().all(|c| c.cut) => if still < 2.0 * UNSURE_S { Act::Wait } else { Act::End(End::Stuck) },
            // (turned all the way up and just below its top: on its way back there)
            Up::List { cards, past: false, .. } if still < BACK_S && matches!(self.way, Way::Top(n) if n > 0) && self.by == TO_TOP
                && cards.first().is_some_and(|c| !c.cut && (TOP.1..TOP.1 + 110.0).contains(&c.top)) => Act::Wait,
            Up::List { cards, end, past } => {
                let before = past.then(|| self.clone());
                let act = self.list(cards, *end, *past, v, still, now);
                // (it goes back to its top by itself: what is clicked now would be another card by then)
                match before.filter(|_| still < PAST_S && matches!(act, Act::Click(_))) {
                    Some(before) => {
                        *self = before;
                        Act::Wait
                    }
                    None => act,
                }
            }
            Up::Party { .. } if still < STILL_S => Act::Wait,
            Up::Party { rows, tab } => self.party(rows, *tab, v, still, now),
        }
    }

    fn lacks(&self, who: usize, tab: usize) -> bool {
        self.got.get(&who).is_none_or(|g| g[tab].is_none())
    }

    /// The open party: its Aniimo one after the other on the tab that is open, then on the other one.
    fn party(&mut self, rows: &[Row; SLOTS], tab: Option<usize>, v: &View, still: f64, now: f64) -> Act {
        if let Some((For::Card(kind), ..)) = self.did {
            // (the list closed after the click on that card)
            self.open = match kind {
                Kind::Party(id) => Some(id),
                Kind::Empty => None,
            };
            (self.gone, self.did, self.moved, self.on) = (false, None, true, None);
            self.openings += 1;
        }
        if !rows.iter().any(|r| r.there) {
            if still < EMPTY_S || now - self.opened_at < BARE_S {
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
        if !self.gone && !self.moved && self.first.is_none() && unclear == 0 {
            self.first = Some(rows.map(|r| r.who));
        }
        // the one clicked last, or the one that was marked when the party was opened
        if self.on.is_none()
            && let Some(i) = rows.iter().position(|r| r.chosen)
        {
            (self.on, self.on_since) = (Some(i), now);
        }
        if let (Some(t), Some(i)) = (tab, self.on) && let Some(who) = rows[i].who && self.lacks(who, t) {
            let waited = now - self.on_since;
            match v.read {
                Read::All => {}
                Read::Some if waited >= UNCLEAR_S => {}
                // (the click got lost; or nothing of it can be read)
                Read::Nothing if waited >= NOTHING_S && self.clicks.get(&(who, t)).is_some_and(|n| *n >= CLICKS) => {}
                Read::Nothing if waited >= NOTHING_S => return self.press(who, t, i, now),
                _ => return Act::Wait,
            }
            self.got.entry(who).or_default()[t] = Some(v.read);
        }
        // (one that is called something else once it is chosen would be clicked for ever)
        for (who, t) in self.clicks.iter().filter(|c| *c.1 >= CLICKS && c.0.1 < 2).map(|c| *c.0) {
            self.got.entry(who).or_default()[t].get_or_insert(Read::Nothing);
        }
        let needs = |t: usize| rows.iter().position(|r| r.who.is_some_and(|w| self.lacks(w, t)));
        if let Some(t) = tab {
            if let Some(i) = needs(t) {
                return self.press(rows[i].who.unwrap_or(0), t, i, now);
            }
            if needs(1 - t).is_some() {
                return self.click(For::Tab(1 - t), TABS[1 - t], now);
            }
        } else if let Some(i) = needs(0).or_else(|| needs(1)) {
            // (no panel: nobody is chosen, or its third tab is open)
            let who = rows[i].who.unwrap_or(0);
            if self.on == Some(i) && now - self.on_since < NOTHING_S {
                return Act::Wait;
            }
            if rows[i].chosen || self.clicks.get(&(who, 2)).is_some_and(|n| *n >= 2) {
                return self.click(For::Tab(0), TABS[0], now);
            }
            return self.press(who, 2, i, now);
        }
        if unclear > 0 && still < EMPTY_S {
            return Act::Wait;
        }
        if !std::mem::replace(&mut self.gone, true) {
            self.unclear += unclear;
        }
        self.blank = 0;
        self.onward(rows, &v.known, now)
    }

    /// The click on the Aniimo at this place, for what the panel's open tab says of it.
    fn press(&mut self, who: usize, tab: usize, i: usize, now: f64) -> Act {
        let again = matches!(self.did, Some((For::Row(w, t), ..)) if (w, t) == (who, tab));
        let n = if again { self.did.map_or(1, |d| d.2 + 1) } else { 1 };
        *self.clicks.entry((who, tab)).or_default() += 1;
        (self.did, self.acted, self.was) = (Some((For::Row(who, tab), now, n)), now, None);
        (self.on, self.on_since) = (Some(i), now);
        Act::Click(row(i))
    }

    /// From a party that is done with: to the list, or that was all.
    fn onward(&mut self, rows: &[Row; SLOTS], known: &BTreeSet<usize>, now: f64) -> Act {
        let home = match self.home {
            Some(Home::Party(h)) => self.open == Some(h),
            Some(Home::After(..)) => self.open.is_none(),
            None => true,
        };
        if self.way == Way::Done && home && self.target(known).is_none() {
            let other = |a: Option<usize>, b: Option<usize>| a.zip(b).is_some_and(|(a, b)| a != b);
            if self.moved && self.astray < 2 && self.first.is_some_and(|f| f.iter().zip(rows).any(|(f, r)| other(*f, r.who))) {
                // (another party than at the beginning: the list says which one it is)
                self.astray += 1;
                self.open = None;
            } else {
                return Act::End(End::Done);
            }
        }
        self.click(For::List, PARTIES, now)
    }

    fn waits(&self, id: usize, known: &BTreeSet<usize>) -> bool {
        !self.done.contains(&id) && !known.contains(&id) && !self.given_up.contains(&id)
    }

    /// The next party to open.
    fn target(&self, known: &BTreeSet<usize>) -> Option<usize> {
        self.order.iter().copied().find(|p| self.waits(*p, known))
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
            self.order.insert(at.unwrap_or(self.order.len()), *id);
        }
    }

    fn list(&mut self, cards: &[Card], end: bool, past: bool, v: &View, still: f64, now: f64) -> Act {
        if self.was.is_some() && (now - self.acted < WHEEL_S || still < TURNS_S) {
            return Act::Wait;
        }
        let which = |i: usize| match cards[i].kind {
            Kind::Party(id) => Home::Party(id),
            Kind::Empty => {
                let before = cards[..i].iter().enumerate().rev().find_map(|(j, c)| if let Kind::Party(id) = c.kind { Some((id, i - j)) } else { None });
                Home::After(before.map(|b| b.0), before.map_or(0, |b| b.1))
            }
        };
        let open = cards.iter().position(|c| c.open);
        if !self.moved {
            if let Some(i) = cards.iter().position(|c| c.in_use) {
                if self.home.is_some_and(|h| h != which(i)) {
                    self.first = None;
                }
                (self.home, self.sure) = (Some(which(i)), true);
            } else if let Some(i) = open.filter(|_| matches!(self.home, None | Some(Home::After(None, _)))) {
                self.home = Some(which(i));
            }
        }
        if let Some(i) = open.filter(|i| !cards[*i].cut) {
            self.open = if let Home::Party(id) = which(i) { Some(id) } else { None };
            if !self.moved && self.home != Some(which(i)) {
                self.first = None; // (the one that was open isn't the one in use)
            }
        }
        // (of the open one a part is enough: it is known which one was opened)
        let place = |id: usize, now: Option<usize>| cards.iter().position(|c| c.kind == Kind::Party(id) || c.cut && c.open && now == Some(id));
        // (only a part of it was in sight: now it is seen which one it is)
        if let Some(Home::After(Some(id), n)) = self.home
            && let Some(i) = place(id, self.open)
            && let Some(Card { kind: Kind::Party(one), cut: false, .. }) = cards.get(i + n)
        {
            self.home = Some(Home::Party(*one));
        }
        if let Some(o) = self.open.filter(|_| self.gone) {
            self.done.insert(o);
        }
        let was = self.was.take();
        self.flat = if was.as_ref().is_some_and(|w| alike(w, cards)) { self.flat + 1 } else { 0 };
        // (the list opens with the card before the open one in sight, and the open one can be just below)
        if !self.moved && self.home.is_none() && self.looked < 3 {
            // (a turn of the wheel that did nothing is made once more)
            if self.flat != 1 || self.looked == 0 {
                self.looked += 1;
            }
            return self.turn(if self.looked == 1 { -1 } else { 1 }, cards, now);
        }
        if let Way::Top(n) = self.way {
            // the game opens the list so that the one before the open party is in sight: where that isn't there, it is the first
            let first = cards.first().is_some_and(|c| !c.cut && c.open && n == 0);
            let top = cards.first().is_some_and(|c| !c.cut && (TOP.0..=TOP.1).contains(&c.top));
            // (lined up like that it can stand anywhere: it counts where the wheel moved it all the way. Where the wheel did nothing
            // twice, or pulled it past its top, it is there wherever it stands)
            if !(past || self.flat > 1 || top && (first || n > 0 && self.flat == 0 && self.by == TO_TOP)) && n < 4 {
                self.way = Way::Top(n + 1);
                return self.turn(if self.flat == 1 { 4 } else { TO_TOP }, cards, now);
            }
            (self.way, self.flat) = (Way::Down, 0);
        }
        self.order(cards);
        // (an empty party is open: another one can be in use all the same, and only the whole list says so. Then from its top again)
        if self.way == Way::Down && !self.moved && !self.sure && !matches!(self.home, Some(Home::Party(_))) {
            if !end && self.flat < 2 && self.order.len() < PARTIES_MAX {
                self.through = true;
                return self.turn(-1, cards, now);
            }
            self.sure = true;
        }
        if std::mem::take(&mut self.through) {
            self.way = Way::Top(1);
            return self.turn(TO_TOP, cards, now);
        }
        if self.way == Way::Down {
            if let Some(c) = cards.iter().find(|c| matches!(c.kind, Kind::Party(id) if self.waits(id, &v.known))).copied() {
                // (what it says may make opening it needless)
                if matches!(c.kind, Kind::Party(id) if v.unsure.contains(&id)) && still < UNSURE_S {
                    self.was = was;
                    return Act::Wait;
                }
                return self.click(For::Card(c.kind), card(c.top), now);
            }
            if !end && self.flat < 2 && self.order.len() < PARTIES_MAX {
                return self.turn(-1, cards, now);
            }
            (self.way, self.seeks) = (Way::Done, 0);
        }
        if let Some(id) = self.target(&v.known) {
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
        // all is read, and none had to be opened: the one in use still is, and the page shows what it showed
        if !self.moved {
            return Act::End(End::Done);
        }
        // the party from the beginning again
        match self.home {
            Some(Home::Party(id)) => match cards.iter().find(|c| c.kind == Kind::Party(id)) {
                Some(c) => self.click(For::Card(c.kind), card(c.top), now),
                None if self.seeks < SEEKS => self.seek(id, cards, now),
                None => Act::End(End::Done),
            },
            Some(Home::After(Some(id), n)) => {
                let before = place(id, self.open);
                match before.map(|i| (i, cards.get(i + n).filter(|c| !c.cut))) {
                    Some((_, Some(c))) if c.kind == Kind::Empty => self.click(For::Card(c.kind), card(c.top), now),
                    // (the game opens the list with the open party and the one after it in sight: so by way of the one before)
                    Some((i, None)) if !cards[i].cut && !std::mem::replace(&mut self.by_way, true) => self.click(For::Card(cards[i].kind), card(cards[i].top), now),
                    Some((_, None)) if self.seeks < SEEKS => {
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

    /// The wheel towards a party that isn't in sight, all the way at once.
    fn seek(&mut self, id: usize, cards: &[Card], now: f64) -> Act {
        self.seeks += 1;
        let place = |id: usize| self.order.iter().position(|o| *o == id);
        // (of the open one a part is enough: it is known which one was opened)
        let first = cards.iter().find_map(|c| match c.kind {
            Kind::Party(c) => place(c),
            Kind::Empty if c.cut && c.open => self.open.and_then(place),
            Kind::Empty => None,
        });
        let turns = |cards: usize| 1 + ((cards as f64 * CARD_PITCH - NOTCH).max(0.0) / MORE).round() as i32;
        let by = match (first, place(id)) {
            // (it is the one that is half in sight)
            (Some(f), Some(want)) if want == f => if cards[0].cut { 1 } else { -1 },
            // (near the top: to the top, where it is in sight)
            (Some(f), Some(want)) if want < f && want < 3 => turns(f + 3).min(TO_TOP),
            // (where that went past it before, not so far)
            (Some(f), Some(want)) => {
                let by = if want < f { turns(f - want) } else { turns(want - f - 1) }.min(TO_TOP);
                self.far = if self.seeks == 1 { 1 } else { self.far + 1 };
                (1 + (by - 1) / self.far) * if want < f { 1 } else { -1 }
            }
            // (only empty ones in sight: they mostly come last; where the wheel does nothing any more, twice, the other way)
            _ => {
                if self.seeks == 1 {
                    (self.down, self.dull) = (false, 0);
                } else if self.flat == 0 {
                    self.dull = 0;
                } else {
                    self.dull += 1;
                    self.down ^= self.dull % 2 == 0;
                }
                if self.down { -1 } else if self.seeks < 4 { 1 } else { TO_TOP }
            }
        };
        self.turn(by, cards, now)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::battle_parties::CARD_H;

    /// Where the list's first card stands when it is at its top, its visible part, and how much lower the cards after the one in
    /// use are.
    const FIRST: f64 = 445.0;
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
    #[derive(Clone)]
    struct Game {
        /// Each party's Aniimo; fewer than 16 of them: a card that sells another one comes after them.
        parties: Vec<Vec<usize>>,
        /// The party open on the page, the one in use, and how long the game takes to put a chosen one in use.
        open: usize,
        in_use: usize,
        slow: f64,
        in_use_from: (usize, f64),
        takes_empty: bool,
        aligned: bool,
        at: At,
        chosen: Option<usize>,
        tab: usize,
        /// What the panel shows.
        shown: Option<usize>,
        /// How far the list is scrolled, where it glides to and by when it is there, by how much a notch of the wheel moves it and
        /// how much a further one adds.
        scroll: f64,
        glides: (f64, f64, f64),
        notch: f64,
        more: f64,
        /// The game takes the wheel so much later; it shows a picture every so many seconds, which is seen so much later; and how
        /// long one look takes.
        lag: f64,
        /// So far the list can be pulled past its ends; it stays there so long, and goes back so fast.
        pull: f64,
        holds: f64,
        back: f64,
        frame: f64,
        late: f64,
        look: f64,
        /// Nothing is known of a page while it comes up until then; the panel's pictures are there only after so long.
        until: f64,
        comes: f64,
        loads: f64,
        panel_at: f64,
        /// How long the list takes to come up and to go away.
        pops: f64,
        pops_at: f64,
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
        told: std::cell::RefCell<BTreeMap<usize, f64>>,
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
            // (the page opens with the one in use. Another one is open only where an empty one was clicked and the game left the one
            // before in use)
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
            let mut g = Game { takes_empty, aligned: dice(5) != 0, chosen: (!parties[open].is_empty()).then_some(0), shown: parties[open].first().copied(), parties, open, in_use, slow: dice(5) as f64 / 10.0, in_use_from: (in_use, 0.0), at,
                tab: dice(3) as usize, scroll: 0.0, glides: (0.0, 0.0, 0.0), notch: [862.0, 862.0, 790.0, 930.0, 600.0][dice(5) as usize], more: [130.0, 130.0, 90.0, 220.0][dice(4) as usize],
                pull: [0.0, 60.0, 150.0, 220.0][dice(4) as usize], holds: dice(50) as f64 / 100.0, back: 0.1 + dice(20) as f64 / 100.0,
                lag: dice(90) as f64 / 1000.0, frame: [0.016, 0.025, 0.033, 0.05][dice(4) as usize], late: 0.01 + dice(50) as f64 / 1000.0, look: 0.012 + dice(40) as f64 / 1000.0,
                until: 0.0, comes: dice(200) as f64 / 100.0, loads: 0.02 + dice(40) as f64 / 100.0, panel_at: 0.0, pops: dice(70) as f64 / 100.0, pops_at: 0.0,
                drops: [0, 0, 0, 5, 7, 11][dice(6) as usize], clicks: 0, wheel: true, usual_key: dice(5) != 0, nobody, partly, bare: if dice(3) == 0 { dice(250) as f64 / 100.0 } else { 0.0 }, bare_until: 0.0,
                flickers: (dice(12) == 0).then(|| dice(kinds) as usize), two_names: (dice(12) == 0).then(|| dice(kinds) as usize), read: BTreeSet::new(), told: Default::default(), escapes: 0, shortcuts: 0,
                chosen_parties: 0 };
            // (it was opened by the player, or looked through since)
            g.to_the_open_one();
            if dice(3) == 0 && !matches!(g.at, At::Page { list: true }) {
                g.scroll = (dice(3000) as f64).min(g.end());
            }
            g.glides = (g.scroll, g.scroll, 0.0);
            g
        }

        /// Each card's upper edge, the list scrolled or not, and the one that sells another party.
        fn tops(&self) -> Vec<f64> {
            (0..=self.parties.len()).map(|i| FIRST + i as f64 * CARD_PITCH + if i > self.in_use && !self.parties[self.in_use].is_empty() { FOOT } else { 0.0 } - self.scroll).collect()
        }

        fn end(&self) -> f64 {
            let cards = self.parties.len() + usize::from(self.parties.len() < PARTIES_MAX);
            (cards as f64 * CARD_PITCH + FOOT - (SIGHT.1 - FIRST)).max(0.0)
        }

        /// The list opens with the card before the open one at its top. (Or where it stood, moved just so far that this card is in
        /// sight: it isn't the same in every list of the game.)
        fn to_the_open_one(&mut self) {
            if self.aligned {
                self.scroll = f64::MAX;
            }
            let top = FIRST + self.open.saturating_sub(1) as f64 * CARD_PITCH - self.scroll.min(1e6);
            self.scroll = self.scroll.min(1e6);
            if top < FIRST {
                self.scroll += top - FIRST;
            } else if top + CARD_H > SIGHT.1 {
                self.scroll += top + CARD_H - SIGHT.1;
            }
            self.scroll = self.scroll.clamp(0.0, self.end());
            self.glides = (self.scroll, self.scroll, 0.0);
        }

        /// The list glides on: fast at first, and slower and slower.
        fn goes_on(&mut self, now: f64) {
            let (from, to, since) = self.glides;
            let (t, rest) = ((now - since).max(0.0), to.clamp(0.0, self.end()));
            self.scroll = to + (from - to) * (-t / 0.1).exp();
            // (pulled past an end, it stays there for a moment and goes back)
            let back = t - 0.5 - self.holds;
            if to != rest && back > 0.0 {
                let w = 2.0 * back / self.back;
                self.scroll = rest + (to - rest) * (1.0 + w) * (-w).exp();
            }
            if (self.scroll - rest).abs() < 1.0 && (to == rest || back > 0.0) {
                self.scroll = rest;
            }
        }

        fn view(&self, walk: &Walk, stand: &mut Stand, now: f64) -> View {
            let read: BTreeSet<usize> = walk.aniimo().collect();
            let known = (0..self.parties.len()).filter(|&p| !self.parties[p].is_empty() && self.parties[p].iter().all(|a| read.contains(a))).collect();
            let view = |up: Up, read: Read| View { up, read, known, unsure: BTreeSet::new() };
            let mut told = self.told.borrow_mut();
            if now < self.until {
                return view(Up::Nothing, Read::Nothing);
            }
            match self.at {
                At::World | At::Covered(_) => view(Up::Nothing, Read::Nothing),
                At::Menu => view(Up::Menu, Read::Nothing),
                At::Elsewhere => view(Up::Elsewhere, Read::Nothing),
                At::Page { .. } if now < self.pops_at => view(Up::Party { rows: Default::default(), tab: None }, Read::Nothing),
                At::Page { list: true } => {
                    let tops = self.tops();
                    if !stand.still(&tops, now) {
                        return view(Up::List { cards: vec![], end: false, past: false }, Read::Nothing);
                    }
                    let kind = |i: usize| if self.parties[i].is_empty() { Kind::Empty } else { Kind::Party(i) };
                    let whole = |i: usize| tops[i] >= SIGHT.0 && tops[i] + CARD_H <= SIGHT.1;
                    let shows = |i: usize| tops[i] + CARD_H > SIGHT.0 + 40.0 && tops[i] < SIGHT.1 - 40.0;
                    let cards: Vec<Card> = (0..self.parties.len()).filter(|&i| whole(i) || i == self.open && shows(i)).map(|i| Card {
                        kind: if whole(i) { kind(i) } else { Kind::Empty }, top: tops[i].round(), open: i == self.open, in_use: whole(i) && i == self.in_use && !self.parties[i].is_empty(), cut: !whole(i) }).collect();
                    let last = (0..self.parties.len()).rfind(|&i| whole(i));
                    let end = last == Some(self.parties.len() - 1) && tops[self.parties.len()] < SIGHT.1 - 60.0;
                    // (what a card says is known a moment after it came into sight)
                    let seen = cards.iter().filter(|c| !c.open).filter_map(|c| if let Kind::Party(id) = c.kind { Some(id) } else { None });
                    let unsure = seen.filter(|id| now - *told.entry(*id).or_insert(now) < 0.15).collect();
                    View { unsure, ..view(Up::List { cards, end, past: tops[0] >= 541.0 }, Read::Nothing) }
                }
                At::Page { .. } => {
                    let four = &self.parties[self.open];
                    if now < self.bare_until {
                        return view(Up::Party { rows: Default::default(), tab: None }, Read::Nothing);
                    }
                    let gone = |a: usize| self.nobody.contains(&a) || self.flickers == Some(a) && (now / 0.09) as i64 % 2 == 0;
                    let called = |i: usize, a: usize| if self.two_names == Some(a) && self.chosen == Some(i) { OTHER } else { a };
                    let rows: [Row; SLOTS] = std::array::from_fn(|i| Row { there: i < four.len(), who: four.get(i).copied().filter(|a| !gone(*a)).map(|a| called(i, a)), chosen: self.chosen == Some(i) });
                    // (whom the panel shows is told by what it says, not by who is marked)
                    let right = walk.on().is_some_and(|(i, _)| four.get(i).copied() == self.shown) && now >= self.panel_at && self.tab < 2;
                    let read = match self.shown {
                        Some(a) if right && !self.partly.contains(&a) => Read::All,
                        Some(_) if right => Read::Some,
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
            self.goes_on(now);
            let near = |o: Spot| o == s;
            match self.at {
                At::World | At::Covered(_) => panic!("a click into the game's world: {s:?}"),
                At::Menu if near(MENU_ANIIMO) => self.page(At::Elsewhere, now),
                At::Elsewhere if near(COMBAT) => self.page(At::Page { list: false }, now),
                At::Page { list: false } if near(PARTIES) => {
                    self.to_the_open_one();
                    (self.at, self.pops_at) = (At::Page { list: true }, now + self.pops);
                }
                At::Page { list: true } => {
                    assert_eq!((s.0, s.1), (Hang::Left, 300.0), "a click beside the cards: {s:?}");
                    // (where the list still glides, it is a little further by now)
                    let i = self.tops().iter().position(|t| (20.0..CARD_H - 10.0).contains(&(s.2 - t))).unwrap_or_else(|| panic!("a click between the cards: {s:?} {:?}", self.tops()));
                    assert!(i < self.parties.len(), "another party was nearly bought");
                    self.open = i;
                    // (an empty one is put in use only where one was at the beginning)
                    if !self.parties[i].is_empty() || self.takes_empty {
                        self.in_use_from = (i, now + self.slow);
                    }
                    self.chosen_parties += 1;
                    (self.at, self.pops_at) = (At::Page { list: false }, now + self.pops);
                    // (who was chosen stays chosen where the new party has it too)
                    self.chosen = self.shown.and_then(|a| self.parties[i].iter().position(|b| *b == a));
                }
                At::Page { .. } => {
                    let four = self.parties[self.open].clone();
                    if let Some(t) = TABS.iter().position(|t| near(*t)) {
                        // (nothing is there without a panel)
                        if self.shown.is_some() {
                            self.tab = t;
                        }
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
            self.goes_on(now);
            if !self.lost() && self.wheel {
                let far = (self.notch + self.more * f64::from(by.abs() - 1)) * f64::from(-by.signum());
                self.glides = (self.scroll, (self.scroll + far).clamp(-self.pull, self.end() + self.pull), now + self.lag);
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
        let (mut w, mut now, mut stand) = (Walk::new(0.0), 0.0, Stand::default());
        // (its pictures, each with its time; the newest one that can be seen by now is looked at, and no one twice)
        let mut pictures: Vec<(f64, Game)> = vec![];
        let mut looked = f64::MIN;
        loop {
            g.goes_on(now);
            if now >= g.in_use_from.1 {
                g.in_use = g.in_use_from.0;
            }
            if pictures.last().is_none_or(|p| now - p.0 >= g.frame) {
                pictures.push((now, g.clone()));
            }
            let newest = pictures.iter().rposition(|p| p.0 <= now - g.late);
            pictures.drain(..newest.unwrap_or(0));
            let Some((at, shows)) = pictures.first().filter(|p| newest.is_some() && p.0 > looked) else {
                now += g.look;
                continue;
            };
            looked = *at;
            let v = shows.view(&w, &mut stand, *at);
            if let (Up::Party { tab: Some(t), .. }, Some(a), true) = (&v.up, shows.shown, v.read > Read::Nothing) {
                g.read.insert((a, *t));
            }
            g.told = shows.told.clone();
            let step = w.step(&v, *at);
            match step {
                Act::Wait => {}
                Act::Click(s) => {
                    let slow = w.again();
                    now += if slow { 0.12 } else { 0.03 };
                    g.click(s, now);
                    now += if slow { 0.08 } else { 0.03 };
                    w.made(now);
                }
                Act::Wheel(by) => {
                    now += 0.17 + 0.03 * f64::from(by.abs());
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
            now += g.look;
        }
    }

    #[test]
    fn every_aniimo_is_read_on_both_tabs_and_the_party_from_the_beginning_is_in_use_again() {
        let (mut empty, mut empty_again, mut astray) = (0, 0, 0);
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
            // (an empty one among others can't always be told from them, nor one that never was whole in sight together with the one
            // before it: then it says that another one is in use)
            assert!(g.in_use == home || (g.parties[home].is_empty() || !g.aligned) && !w.at_home(), "game {seed}: {} in use, not {home} of {:?}", g.in_use, g.parties);
            astray += usize::from(g.in_use != home && !g.parties[home].is_empty());
            empty_again += usize::from(g.parties[home].is_empty() && g.in_use == home);
            empty += usize::from(g.parties[home].is_empty());
            if g.flickers.is_none() && g.two_names.is_none() {
                assert_eq!(w.partly(), all.intersection(&g.partly).count(), "game {seed}");
            }
            assert!(took < 45.0 + 5.0 * all.len() as f64 + 4.0 * g.parties.len() as f64, "game {seed}: {took} s for {} Aniimo in {} parties", all.len(), g.parties.len());
        }
        println!("{empty_again} of {empty} empty parties were found again, and all but {astray} of the others");
        assert_eq!(astray, 0);
    }

    /// A usual list: eleven parties, and many Aniimo in several of them.
    fn eleven(in_use: usize) -> Game {
        let mut g = Game::new(1);
        g.parties = vec![vec![0, 1, 2, 3], vec![1, 4, 5, 6], vec![7, 8, 9, 4], vec![10, 11, 4, 12], vec![3, 4, 13, 14], vec![0, 4, 15, 16], vec![17, 4, 18, 8], vec![2, 11, 4, 19],
            vec![20, 21, 22, 23], vec![0, 4, 15, 16], vec![3, 9, 4, 1], vec![], vec![], vec![], vec![]];
        (g.open, g.in_use, g.in_use_from, g.slow, g.takes_empty, g.aligned) = (in_use, in_use, (in_use, 0.0), 0.1, g.parties[in_use].is_empty(), true);
        (g.at, g.tab, g.drops, g.notch, g.more, g.loads, g.pops, g.scroll) = (At::Page { list: false }, 0, 0, 862.0, 130.0, 0.05, 0.35, 0.0);
        g.to_the_open_one();
        (g.chosen, g.shown) = (g.parties[in_use].first().map(|_| 0), g.parties[in_use].first().copied());
        (g.nobody, g.partly, g.bare, g.flickers, g.two_names) = (BTreeSet::new(), BTreeSet::new(), 0.0, None, None);
        (g.lag, g.frame, g.late, g.look) = (0.03, 0.025, 0.03, 0.035);
        (g.pull, g.holds, g.back) = (200.0, 0.3, 0.3);
        g
    }

    #[test]
    fn eleven_parties_take_half_a_minute() {
        for in_use in [0, 6, 10, 11] {
            let mut g = eleven(in_use);
            let (end, took, w) = walk(&mut g);
            println!("24 Aniimo in 11 parties, number {} in use: {took:.0} s, {} clicks, {} parties opened, {} turns of the wheel", in_use + 1, g.clicks, w.openings, w.turns);
            assert_eq!((end, w.aniimo().count(), g.in_use), (End::Done, 24, in_use));
            // (number 12 is an empty one: the whole list is looked through first)
            assert!(took < if in_use == 11 { 38.0 } else { 30.0 }, "{took} s");
        }
    }

    #[test]
    fn with_everything_known_it_only_looks_through_the_list() {
        let mut g = eleven(0);
        let (mut w, mut now, mut stand) = (Walk::new(0.0), 0.0, Stand::default());
        (0..24).for_each(|a| w.has(a));
        let end = loop {
            g.goes_on(now);
            let mut v = g.view(&w, &mut stand, now);
            v.known = (0..11).collect();
            match w.step(&v, now) {
                Act::Wait => {}
                Act::Click(s) => {
                    g.click(s, now);
                    now += 0.06;
                    w.made(now);
                }
                Act::Wheel(by) => {
                    now += 0.17 + 0.03 * f64::from(by.abs());
                    g.wheel(by, now);
                    w.made(now);
                }
                Act::End(e) => break e,
                a => panic!("{a:?}"),
            }
            now += 0.05;
        };
        println!("nothing new: {now:.0} s, {} turns of the wheel", w.turns);
        assert_eq!((end, w.aniimo().count(), g.in_use, w.parties()), (End::Done, 0, 0, 11));
        assert!(now < 12.0, "{now} s");
    }

    #[test]
    fn a_wheel_that_does_nothing_still_gets_through_the_list() {
        // (opened again, the list stands at the open party: the next ones come into sight)
        let mut g = eleven(0);
        g.wheel = false;
        let (end, took, w) = walk(&mut g);
        assert_eq!(end, End::Done, "{took}");
        assert!(w.aniimo().count() >= 10, "{}", w.aniimo().count());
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
        let mut g = eleven(0);
        g.parties = vec![vec![]; 8];
        (g.takes_empty, g.chosen, g.shown, g.scroll) = (true, None, None, 0.0);
        let (end, took, w) = walk(&mut g);
        assert_eq!((end, w.aniimo().count(), g.in_use), (End::Done, 0, 0));
        assert!(took < 25.0, "{took}");
    }
}
