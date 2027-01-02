//! The walk through the game's Home Index (home_index.rs). Here is only what to do next, told by what a picture of the game shows:
//! nothing in here touches the game. It goes by what it sees and not by what it did.
//!
//! The first page says how many pieces of each category the player has. In a category each group of each tab is opened; what the
//! player has stands first in it, so a group is read down to its first grey card. Whose page is open and which piece each card is
//! the cards themselves say: none is ever opened. So one look at a group is enough where it proves itself, and a long group is read
//! while its list is moving. Where something stays open, the walk waits for it, and comes back to it later. A category is done once as
//! many pieces are found as the game counts; only then it is read for certain.

use crate::gallery_walk::in_order;
use alogs_reader::home_index::{Card, Covers, FIRST, Index, PARTS, Page, row_step, sign_at};
use std::collections::{BTreeMap, BTreeSet};

/// What is seen counts once it stood so long, and in so many pictures.
const STOOD_S: f64 = 0.06;
const STOOD: usize = 3;
/// The same thing is done again after so long without an answer, and so often at most. (A group's sign answers at once, and a second
/// click on it does nothing.)
const AGAIN_S: f64 = 1.6;
const GROUP_AGAIN_S: f64 = 0.5;
const TRIES: usize = 5;
pub const LONGER: usize = 4;
/// For the tests: so many times as long a page can take on a slow PC.
#[cfg(test)]
pub const SLOW_PC: f64 = 4.0;
/// Nothing of the Home Index is in sight: so long it may be on its way, and so long the key's answer may take.
const START_S: f64 = 0.3;
const LOST_S: f64 = 2.5;
/// The key is pressed so often, with Esc in between. (It does nothing over another open page.)
const CALLS: usize = 3;
const KEY_S: [f64; CALLS] = [2.0, 3.5, 5.0];
const ESCAPE_S: f64 = 1.3;
/// What isn't clear on a page that stands still gets so long.
const UNCLEAR_S: f64 = 1.0;
/// Grey cards that don't say whose they are can still be those of the group before; and where a list seems to end, more may be on
/// its way: so long it has to stand.
const NONE_S: f64 = 0.45;
/// After a turn of the wheel a list stands still again after so long. One that doesn't move for so long then has ended.
const TURN_S: f64 = 0.7;
const ENDED_S: f64 = 0.4;
/// And one that was moved and doesn't move any more for so long is where the wheel took it.
const STOPPED_S: f64 = 0.12;
/// So far one notch of the wheel moves a list, in px of a 4K screen. Several at once take it as many times as far, and as many times as
/// fast: each row is still there in many looks. A turn begins anew from where the list is, so the next one is made with such a share of the
/// last one left to go. Where a look came too late, the list is turned back, so often.
const NOTCH: f64 = 862.0;
const AT_ONCE: f64 = 4.0;
const TO_GO: f64 = 0.4;
const BACK: usize = 5;
/// A category that doesn't add up is gone through so often.
const ROUNDS: usize = 2;
/// The longest groups' list needs fewer turns.
const LISTS_MAX: usize = 12;
/// Nobody's Home Index takes so long.
const LIMIT_S: f64 = 800.0;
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
    /// The tab and the group its cards belong to, whatever was clicked.
    pub group: Option<(usize, usize)>,
    /// What this look alone proves.
    pub proof: Proof,
    /// As far down as a group can be clicked.
    pub end: f64,
}

/// What one look at a group's cards proves.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Proof {
    #[default]
    None,
    /// All the player has of the group is told.
    All,
    /// All that is in sight is told, and it goes on below.
    More,
}

/// What of a category's page has to be read: as the category `part`, whether the groups' names say how far their list is moved, and,
/// where a group was just opened, which place of which tab.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Want {
    pub part: Option<usize>,
    pub up: bool,
    pub fresh: Option<(usize, usize)>,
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
    /// Whole sets. (The game's number may count them or not: its files don't say.)
    pub sets: BTreeSet<i64>,
    /// How many of them couldn't be told.
    pub unsure: usize,
}

/// What was read of one group.
#[derive(Clone, Debug, Default)]
struct Read {
    pieces: BTreeSet<usize>,
    /// So often something went by, or wasn't there to be read.
    unclear: usize,
    /// Cards that stood there and can't be told: names that are cut off where they begin to differ, over the same picture. Looking once
    /// more says nothing more.
    never: usize,
}

/// What a place was told as in more than half of the looks that told it. None: that isn't clear.
fn most(votes: &BTreeMap<usize, usize>) -> Option<usize> {
    votes.iter().max_by_key(|v| v.1).filter(|v| v.1 * 2 > votes.values().sum::<usize>()).map(|v| *v.0)
}

/// The group whose cards are looked at.
#[derive(Clone, Debug, Default)]
struct Open {
    /// Its place in the list of groups, and which one it is, once its cards said so.
    at: usize,
    group: Option<usize>,
    /// What stands in its places, counted from its first card, as far as they were seen: the piece, where that was told.
    slots: BTreeMap<usize, Option<usize>>,
    /// In how many looks each place was told as which piece: while the list moves one look can be wrong.
    votes: BTreeMap<usize, BTreeMap<usize, usize>>,
    /// What was read of the group in the round before.
    before: Option<BTreeSet<usize>>,
    /// So many pieces of it the player has: the first place of something else, or behind the last card.
    end: Option<usize>,
    /// How far its list is to be moved up by the wheel, how far it was seen moved, before the last turn of the wheel too, and when it
    /// was last seen to move.
    goal: f64,
    turn: f64,
    off: f64,
    from: f64,
    moved: f64,
    /// How often the wheel was turned over it, and how often of them back.
    turns: usize,
    back: usize,
}

pub struct Walk {
    began: f64,
    pub part: Option<usize>,
    counts: [Option<(usize, usize)>; PARTS],
    counted: bool,
    pub found: [Option<Found>; PARTS],
    /// What was read before, as far as it was all told: a category that still has as many pieces is left out.
    pub known: [Option<Found>; PARTS],
    tab: usize,
    /// The places in this tab's list of groups that are done in this round, and the one whose cards are looked at.
    done: BTreeSet<usize>,
    open: Option<Open>,
    /// The place that was clicked last, and the one whose cards the wheel moved, as long as no other one was open since: a click on it
    /// doesn't put them back.
    clicked: usize,
    wheeled: Option<(usize, usize)>,
    /// Which group stands in which place: of some the game's files don't say the order.
    shown: BTreeMap<(usize, usize), usize>,
    read: BTreeMap<(usize, usize), Read>,
    round: usize,
    /// How far the groups' list is moved up. None: its names have to say. And where it stood before the wheel was turned over it, and
    /// should stand now.
    up: Option<f64>,
    from: Option<(f64, f64)>,
    /// Where the look before saw it.
    seen: Option<f64>,
    /// When the last click or the last turn of the wheel was made.
    turned: f64,
    /// How often the groups' list was turned for the group that comes next.
    lists: usize,
    last: Option<(Up, f64, usize)>,
    doing: Option<(For, f64, usize)>,
    nothing: Option<(f64, usize)>,
    calls: usize,
    escaped: bool,
    /// For the log. And how long each group took from its click on: category, tab, group.
    pub took: Vec<(f64, (usize, usize, usize))>,
    pub again: usize,
    pub repeated: usize,
    /// Where something stayed open: category, tab, group, and how many.
    pub left: Vec<(usize, usize, usize, usize)>,
}

impl Walk {
    pub fn new(now: f64) -> Walk {
        Walk {
            began: now,
            part: None,
            counts: [None; PARTS],
            counted: false,
            found: Default::default(),
            known: Default::default(),
            tab: 0,
            done: BTreeSet::new(),
            open: None,
            clicked: 0,
            wheeled: None,
            shown: BTreeMap::new(),
            read: BTreeMap::new(),
            round: 0,
            up: None,
            from: None,
            seen: None,
            turned: now,
            lists: 0,
            last: None,
            doing: None,
            nothing: None,
            calls: 0,
            escaped: false,
            took: vec![],
            again: 0,
            repeated: 0,
            left: vec![],
        }
    }

    /// What the next picture is to be read for.
    pub fn want(&self) -> Want {
        let fresh = self.part.is_some() && self.open.as_ref().is_none_or(|o| o.turns == 0);
        Want { part: self.part, up: self.up.is_none(), fresh: fresh.then_some((self.tab, self.open.as_ref().map_or(self.clicked, |o| o.at))) }
    }

    /// How many pieces are found so far.
    pub fn past(&self) -> usize {
        self.found.iter().flatten().map(|f| f.ids.len() + f.sets.len()).sum::<usize>() + self.read.values().map(|r| r.pieces.len()).sum::<usize>()
    }

    /// The pieces, or the whole sets, that were found in this category.
    fn ids(&self, part: usize, ix: &Index, sets: bool) -> BTreeSet<i64> {
        let of = |t: usize, g: usize| &ix.parts[part][t].groups[g];
        self.read.iter().filter(|((t, g), _)| of(*t, *g).sets == sets).flat_map(|((t, g), r)| r.pieces.iter().map(move |p| of(*t, *g).pieces[*p].id)).collect()
    }

    /// How many of them are missing, with so many known to the game: None, more were found than there can be.
    fn missing(&self, part: usize, ix: &Index, have: usize) -> Option<usize> {
        let (pieces, sets) = (self.ids(part, ix, false).len(), self.ids(part, ix, true).len());
        // (a card that couldn't be told is missing, also where the whole sets make up for it by chance)
        let blank: usize = self.read.values().map(|r| r.unclear + r.never).sum();
        have.checked_sub(pieces).map(|n| if n >= sets { (n - sets).max(blank.min(n)) } else { n })
    }

    fn stands(&mut self, up: &Up, now: f64) -> f64 {
        match &mut self.last {
            Some((was, since, looks)) if same(was, up) => {
                *looks += 1;
                *was = with(was, up);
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
        let again = if matches!(what, For::Group(..)) { GROUP_AGAIN_S } else { AGAIN_S };
        let tries = match self.doing {
            // (each time longer: on a slow PC the page may be on its way, and another click can begin it anew)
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
        let (ids, sets) = (self.ids(part, ix, false), self.ids(part, ix, true));
        (!(ids.is_empty() && sets.is_empty()) && ids.len() <= have).then_some((part, Found { have, of, ids, sets, unsure: 0 }))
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
            // (how many there are of each was read before)
            Up::Covers(c) if self.counted => self.covers(c, stood, now),
            // (a page that proves itself is read at once, and so is a list that is moving)
            Up::Page(v) if v.proof != Proof::None || self.open.as_ref().is_some_and(|o| o.turns > 0) => self.page(v, ix, stood, now),
            _ if stood < STOOD_S => Act::Wait,
            Up::Covers(c) => self.covers(c, stood, now),
            // (with what the looks before said of the same page)
            Up::Page(_) => match self.last.as_ref().map(|l| l.0.clone()) {
                Some(Up::Page(v)) => self.page(&v, ix, stood, now),
                _ => Act::Wait,
            },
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
        if !self.counted {
            if c.counts.iter().any(Option::is_none) && stood < UNCLEAR_S {
                return Act::Wait;
            }
            (self.counts, self.counted) = (c.counts, true);
        }
        self.part = None;
        for part in 0..PARTS {
            if self.found[part].is_some() {
                continue;
            }
            if let Some((0, of)) = self.counts[part] {
                self.found[part] = Some(Found { of, ..Found::default() });
                continue;
            }
            if let Some(known) = self.known[part].take_if(|k| self.counts[part] == Some((k.have, k.of))) {
                self.found[part] = Some(known);
                continue;
            }
            (self.tab, self.round, self.part) = (0, 0, Some(part));
            (self.read, self.shown) = (BTreeMap::new(), BTreeMap::new());
            self.opens(BTreeSet::new());
            return self.act(For::Part(part), Act::Click(c.cards[part]), now);
        }
        Act::End(Stop::Done)
    }

    /// A tab is opened, and these places of its list don't need another look.
    fn opens(&mut self, done: BTreeSet<usize>) {
        (self.done, self.open, self.clicked) = (done, None, 0);
        // (the list keeps standing where it stood on the tab before)
        (self.up, self.from, self.lists) = (None, None, 0);
    }

    fn page(&mut self, v: &View, ix: &Index, stood: f64, now: f64) -> Act {
        // (begun on a category's page: how many there are stands on the page before it)
        let Some(part) = self.part.filter(|p| self.counted && self.found[*p].is_none()) else {
            return self.act(For::Back, Act::Escape, now);
        };
        if v.tab != Some(self.tab) {
            (self.up, self.from) = (None, None);
            return self.act(For::Tab(self.tab), Act::Tab(self.tab), now);
        }
        let (tab, plates) = (self.tab, part == PLATES);
        let groups = &ix.parts[part][tab].groups;
        if self.up.is_none() {
            // (the open group's sign and its cards say it too, as soon as these are the new ones)
            let alone = |g: usize| groups.iter().filter(|o| o.rank == groups[g].rank).count() == 1;
            let sure = |g: &(usize, usize)| g.0 == tab && (v.proof != Proof::None || stood >= NONE_S) && alone(g.1);
            let by_cards = v.page.sign.zip(v.group.filter(sure)).map(|(y, (_, g))| sign_at(g, plates) - y);
            let up = by_cards.or(v.up);
            // (the wheel was turned: it takes a moment until the list moves, and until it stands again)
            let before = std::mem::replace(&mut self.seen, up);
            let stands = up.zip(before).is_some_and(|(a, b)| (a - b).abs() < 4.0);
            let moved = self.from.is_none_or(|f| stands && (up.is_some_and(|u| (u - f.0).abs() > NEAR) || now - self.turned >= TURN_S));
            self.up = up.filter(|_| moved);
            if self.up.is_none() && now - self.turned >= 2.0 * TURN_S {
                // (nothing says it: where it should stand. Should it not, the cards of what is clicked say so)
                self.up = Some(self.from.map_or(0.0, |f| f.1));
            }
        }
        let Some(up) = self.up else { return Act::Wait };
        // which place is open. (Its sign can be out of sight: then its cards say so)
        let at = match v.page.sign {
            Some(y) => {
                let mut at = (0..groups.len()).find(|g| (sign_at(*g, plates) - up - y).abs() < NEAR);
                // its cards are another group's, and stay so: then the list stands elsewhere than was thought
                if let Some((_, g)) = v.group.filter(|g| g.0 == tab && at.is_none_or(|a| groups[a].rank != groups[g.1].rank))
                    && stood >= UNCLEAR_S
                {
                    (self.up, at) = (Some(sign_at(g, plates) - y), Some(g));
                }
                if at.is_none() {
                    // (it stands beside every place: the list isn't where it was thought to be)
                    if stood < NONE_S {
                        return Act::Wait;
                    }
                    self.lists += 1;
                    (self.up, self.from, self.turned) = (None, None, now);
                    return if self.lists > LISTS_MAX { Act::End(Stop::Stuck) } else { Act::Wait };
                }
                at
            }
            None => v.group.filter(|g| g.0 == tab).map(|g| g.1),
        };
        if at.is_some_and(|at| self.wheeled != Some((tab, at))) {
            self.wheeled = None;
        }
        match at.filter(|g| !self.done.contains(g)) {
            Some(at) if self.open.is_none() && self.wheeled.is_some() && groups.len() > 1 => {
                let other = if at > 0 { at - 1 } else { 1 };
                self.clicked = other;
                self.act(For::Group(tab, other), Act::Group(sign_at(other, plates) - up), now)
            }
            Some(at) => self.cards(v, ix, (part, at), stood, now),
            None => self.onward(v, ix, part, now),
        }
    }

    /// The cards of the open group.
    fn cards(&mut self, v: &View, ix: &Index, (part, at): (usize, usize), stood: f64, now: f64) -> Act {
        let tab = self.tab;
        if self.open.as_ref().is_none_or(|o| o.at != at) {
            self.open = Some(Open { at, moved: now, ..Open::default() });
        }
        let Some(mut open) = self.open.take() else { return Act::Wait };
        let act = self.read_on(&mut open, v, ix, part, stood, now);
        if matches!(act, Some(Act::Cards(_))) {
            self.wheeled = Some((tab, at));
        }
        // (None: this group is done)
        self.open = Some(open);
        match act {
            Some(act) => act,
            None => {
                self.took.extend(self.doing.filter(|d| d.0 == For::Group(tab, at)).map(|d| (now - d.1, (part, tab, at))));
                self.done.insert(at);
                self.open = None;
                let have = self.counts[part].or(v.page.count).map(|c| c.0);
                // (as many without its whole sets: then there is nothing more in it)
                if have == Some(self.ids(part, ix, false).len()) {
                    return self.close(part, ix, now);
                }
                debug_assert!(tab == self.tab);
                self.onward(v, ix, part, now)
            }
        }
    }

    /// Takes in what this look says of the open group. None: it is done.
    fn read_on(&mut self, open: &mut Open, v: &View, ix: &Index, part: usize, stood: f64, now: f64) -> Option<Act> {
        let (tab, at, moving) = (self.tab, open.at, open.turns > 0);
        // whose cards these are: for a moment they can still be those of the group before. Where the files leave it open which group
        // stands where, it is one that wasn't seen in another place
        let rank = |g: usize| ix.parts[part][tab].groups[g].rank;
        let known = |g: usize| rank(g) == rank(at) && self.shown.get(&(tab, at)).map_or_else(|| !self.shown.iter().any(|(p, s)| p.0 == tab && *s == g), |s| *s == g);
        match v.group {
            Some((t, g)) if t == tab && (known(g) || stood >= UNCLEAR_S) => {}
            Some(_) if stood < 2.0 * UNCLEAR_S && !moving => return Some(Act::Wait),
            // (they come one after the other; a group of which nothing is out yet stays empty)
            None if v.page.cards.is_empty() && stood < 2.0 * UNCLEAR_S => return Some(Act::Wait),
            None if moving && now - self.turned < TURN_S => return Some(Act::Wait),
            _ => {}
        }
        // (what was seen of another one in this place doesn't count)
        let said = v.group.filter(|g| g.0 == tab).map(|g| g.1);
        if said.is_some() && open.group != said {
            *open = Open { at, group: said, before: open.before.take().filter(|_| open.group.is_none() && said == Some(at)), moved: now, goal: open.goal, turn: open.turn, off: open.off, from: open.from, turns: open.turns, back: open.back, ..Open::default() };
        }
        let group = open.group.unwrap_or(at);
        let all = ix.parts[part][tab].groups[group].pieces.len();
        // (unless its cards say it, nobody knows which one of several it is)
        if open.group.is_some() || ix.parts[part][tab].groups.iter().filter(|g| g.rank == rank(at)).count() == 1 {
            self.shown.insert((tab, at), group);
        }
        let (columns, step) = (v.page.columns.max(1), row_step(v.page.sets));
        // where the first card in sight stands in the whole list: its neighbours that are known say so
        let place = |c: &Card| c.row * columns + c.column;
        let base = if moving {
            let whose = |p: usize| open.slots.iter().find(|s| *s.1 == Some(p)).map(|s| *s.0);
            let mut said: BTreeMap<usize, usize> = BTreeMap::new();
            for c in v.page.cards.iter().filter(|c| c.whole) {
                if let Some(b) = c.piece.and_then(whose).and_then(|n| n.checked_sub(place(c))).filter(|b| b % columns == 0) {
                    *said.entry(b).or_default() += 1;
                }
            }
            said.into_iter().max_by_key(|b| b.1).map(|b| b.0)
        } else {
            Some(0)
        };
        let Some(base) = base else {
            // (none of them was there before: some have gone by, and are turned back to)
            let other = v.page.cards.iter().filter(|c| c.piece.is_some() || c.whole && !c.has).count();
            if other >= columns && open.back < BACK && now - self.turned >= STOPPED_S {
                (open.back, open.goal, open.from, self.turned) = (open.back + 1, f64::NEG_INFINITY, f64::NEG_INFINITY, now);
                return Some(Act::Cards(1));
            }
            if now - self.turned < TURN_S + UNCLEAR_S {
                return Some(Act::Wait);
            }
            self.read.entry((tab, group)).or_default().unclear += 1;
            return None;
        };
        for c in &v.page.cards {
            let n = base + place(c);
            if !c.has {
                open.end = Some(open.end.map_or(n, |e| e.min(n)));
            } else if c.whole {
                let slot = open.slots.entry(n).or_default();
                if let Some(p) = c.piece.filter(|_| said.is_some()) {
                    let votes = open.votes.entry(n).or_default();
                    *votes.entry(p).or_default() += 1;
                    *slot = most(votes);
                }
            }
        }
        if let Some(c) = v.page.cards.first() {
            let off = FIRST + step * (base / columns + c.row) as f64 - c.top;
            if (off - open.off).abs() > 4.0 {
                (open.off, open.moved) = (off, now);
            }
        }
        // nothing comes after the last piece there can be, nor in a list that ends in sight, or that the wheel doesn't move any more
        let last = open.slots.keys().next_back().map_or(0, |n| n + 1);
        let still = now - open.moved.max(self.turned);
        let stuck = moving && still >= ENDED_S && open.off - open.from < NEAR;
        if open.end.is_none() && (v.proof == Proof::All || last >= all || v.page.ends && stood >= NONE_S || stuck) {
            open.end = Some(last);
        }
        let unseen = (0..open.end.unwrap_or(0)).any(|n| !open.slots.contains_key(&n));
        // (the order of the pieces fills in what only one of them can be, and nothing that stands against it counts)
        let places: Vec<(Option<usize>, Vec<(usize, f64)>)> = (0..open.end.unwrap_or(last)).map(|n| (open.slots.get(&n).copied().flatten(), vec![])).collect();
        let told = in_order(&places, all);
        let blank = told.iter().filter(|t| t.is_none()).count();
        let r = self.read.entry((tab, group)).or_default();
        // (what a look makes of it while there is more to see is only for now)
        let before = open.before.get_or_insert_with(|| r.pieces.clone());
        r.pieces = before.iter().copied().chain(told.iter().flatten().copied()).collect();
        let careful = self.round > 0 || v.proof != Proof::More && !moving;
        match open.end.filter(|_| !unseen || stuck) {
            Some(_) if blank == 0 && (v.proof != Proof::None || moving || last > 0 || v.group.is_some() || stood >= NONE_S) => {
                r.pieces = told.into_iter().flatten().collect();
                return None;
            }
            // what isn't clear may be so a moment later
            Some(_) if (if moving { still } else { stood }) < UNCLEAR_S => return Some(Act::Wait),
            Some(_) => {
                if unseen || blank == 0 { r.unclear += blank.max(1) } else { r.never += blank }
                return None;
            }
            None => {}
        }
        // it goes on below. (Where no row would have room under the last one, more cards are only on their way)
        let whole = v.page.cards.iter().any(|c| c.whole);
        let ready = if careful { if blank > 0 || !whole { UNCLEAR_S } else { STOOD_S } } else { 0.0 };
        let stands = still >= STOPPED_S && open.off - open.from >= NEAR;
        if v.page.ends && !moving || (if moving { still } else { stood }) < ready || moving && open.goal - open.off > TO_GO * open.turn && !stands {
            return Some(Act::Wait);
        }
        // as far as more of its pieces can stand
        let rows = all.saturating_sub(last).div_ceil(columns) as f64;
        // (the first time the cards are only just coming in, and can be counted again once they are all there)
        let most = if careful { 1.0 } else if open.turns == 0 || open.back > 0 { 2.0 } else { AT_ONCE };
        let notches = (rows * step / NOTCH).ceil().clamp(1.0, most);
        (open.turns, open.turn, open.goal, open.from) = (open.turns + 1, notches * NOTCH, open.off + notches * NOTCH, open.off);
        self.turned = now;
        Some(Act::Cards(-notches as i32))
    }

    /// On to a group that isn't done yet: one in sight first. Without one, to the next tab.
    fn onward(&mut self, v: &View, ix: &Index, part: usize, now: f64) -> Act {
        let (tab, plates) = (self.tab, part == PLATES);
        let Some(up) = self.up else { return Act::Wait };
        let y = |g: usize| sign_at(g, plates) - up;
        let open: Vec<usize> = (0..ix.parts[part][tab].groups.len()).filter(|g| !self.done.contains(g)).collect();
        let Some(first) = open.first().copied() else { return self.next_tab(part, ix, now) };
        let Some(next) = open.into_iter().find(|g| (sign_at(0, plates) - NEAR..=v.end).contains(&y(*g))) else {
            self.lists += 1;
            if self.lists > LISTS_MAX {
                return Act::End(Stop::Stuck);
            }
            // as far as that one stays in sight. (At its end the last group stands as low as one can be clicked)
            let low = (sign_at(ix.parts[part][tab].groups.len() - 1, plates) - v.end).max(0.0);
            let to = if y(first) > v.end { (sign_at(first, plates) - sign_at(0, plates)).min(low) } else { 0.0 };
            let by = ((up - to) / NOTCH).abs().ceil().clamp(1.0, AT_ONCE) * (up - to).signum();
            (self.up, self.from, self.turned) = (None, Some((up, (up - by * NOTCH).clamp(0.0, low))), now);
            let by = by as i32;
            return Act::Groups(by);
        };
        (self.lists, self.clicked) = (0, next);
        self.act(For::Group(tab, next), Act::Group(y(next)), now)
    }

    /// Which groups can stand in a place of a tab's list: where the files leave it open, none that was seen in another place.
    pub fn can_be(&self, tabs: &[alogs_reader::home_index::Tab], (tab, at): (usize, usize)) -> Vec<usize> {
        let groups = &tabs[tab].groups;
        if let Some(g) = self.shown.get(&(tab, at)) {
            return vec![*g];
        }
        (0..groups.len()).filter(|g| groups[*g].rank == groups[at].rank && !self.shown.iter().any(|(p, s)| p.0 == tab && s == g)).collect()
    }

    /// Where the group stands that comes after the one that was clicked last: there the pointer can wait.
    pub fn ahead(&self, ix: &Index, end: f64) -> Option<f64> {
        let (part, up) = (self.part?, self.up?);
        let plates = part == PLATES;
        let y = |g: usize| sign_at(g, plates) - up;
        (0..ix.parts[part][self.tab].groups.len()).filter(|g| !self.done.contains(g) && *g != self.clicked).map(y).find(|y| (sign_at(0, plates) - NEAR..=end).contains(y))
    }

    fn next_tab(&mut self, part: usize, ix: &Index, now: f64) -> Act {
        let tabs = &ix.parts[part];
        let was = self.tab;
        loop {
            if self.tab + 1 < tabs.len() {
                self.tab += 1;
            } else {
                let missing = self.counts[part].map(|c| self.missing(part, ix, c.0));
                let clear = self.read.values().all(|r| r.unclear == 0);
                let never: usize = self.read.values().map(|r| r.never).sum();
                if missing == Some(Some(0)) || missing.is_none() && clear || clear && missing.flatten().is_some_and(|n| n <= never) || self.round + 1 >= ROUNDS {
                    return self.close(part, ix, now);
                }
                // it doesn't add up: once more, what wasn't clear, or, where all was, everything
                (self.round, self.again, self.tab) = (self.round + 1, self.again + 1, 0);
                if missing == Some(None) || clear {
                    (self.read, self.shown) = (BTreeMap::new(), BTreeMap::new());
                }
            }
            let tab = self.tab;
            let clear = |at: &usize| self.shown.get(&(tab, *at)).and_then(|g| self.read.get(&(tab, *g))).is_some_and(|r| r.unclear == 0);
            let done: BTreeSet<usize> = (0..tabs[tab].groups.len()).filter(|at| self.round > 0 && clear(at)).collect();
            if done.len() < tabs[tab].groups.len() {
                self.read.iter_mut().filter(|(k, r)| k.0 == tab && r.unclear > 0).for_each(|(_, r)| (r.unclear, r.never) = (0, 0));
                self.opens(done);
                return if tab == was { Act::Wait } else { self.act(For::Tab(tab), Act::Tab(tab), now) };
            }
        }
    }

    /// The category is gone through.
    fn close(&mut self, part: usize, ix: &Index, now: f64) -> Act {
        let (ids, sets) = (self.ids(part, ix, false), self.ids(part, ix, true));
        let (have, of) = self.counts[part].unwrap_or((ids.len(), ix.of(part)));
        self.found[part] = Some(match self.missing(part, ix, have) {
            Some(unsure) => Found { have, of, ids, sets, unsure },
            // (more than the game says: one of them is wrong, and nobody can say which)
            None => Found { have, of, unsure: have, ..Found::default() },
        });
        self.left.extend(self.read.iter().filter(|(_, r)| r.unclear + r.never > 0).map(|((tab, group), r)| (part, *tab, *group, r.unclear + r.never)));
        self.read.clear();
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

/// The newer look, and what only the older one could tell of the same cards.
fn with(old: &Up, new: &Up) -> Up {
    let mut all = new.clone();
    if let (Up::Page(a), Up::Page(b)) = (old, &mut all)
        && a.group.is_some()
        && a.group == b.group
    {
        b.page.cards.iter_mut().zip(&a.page.cards).filter(|(c, _)| c.piece.is_none()).for_each(|(c, o)| c.piece = o.piece);
    }
    all
}

/// Is the same up? What isn't clear in one of two looks says nothing.
fn same(a: &Up, b: &Up) -> bool {
    match (a, b) {
        (Up::Covers(a), Up::Covers(b)) => a.counts == b.counts,
        (Up::Page(a), Up::Page(b)) => {
            let near = |a: Option<f64>, b: Option<f64>| a.zip(b).map_or(a.is_none() && b.is_none(), |(a, b)| (a - b).abs() < 4.0);
            let moves = a.up.zip(b.up).is_some_and(|(a, b)| (a - b).abs() >= 4.0) || a.group.zip(b.group).is_some_and(|(a, b)| a != b);
            a.tab == b.tab && near(a.page.sign, b.page.sign) && !moves && a.page.sets == b.page.sets && still(&a.page.cards, &b.page.cards)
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
                pieces: (0..*n).map(|_| { id += 1; Piece { id, name: format!("piece {id}"), picture: format!("picture {id}") } }).collect(),
                sets: sets && g == 0,
                rank: g as i64,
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
        /// Nothing but the order can tell them from another one.
        twins: BTreeSet<i64>,
        /// Which group stands in each place of a tab's list, where that isn't as the files have it.
        order: BTreeMap<(usize, usize, usize), usize>,
        /// The groups' list keeps standing where it stood on the tab before; and its names can't be read.
        keeps: bool,
        mute: bool,
        /// Its numbers count the whole sets too.
        with_sets: bool,
        at: At,
        to: Option<(At, f64)>,
        slow: f64,
        tab: usize,
        group: usize,
        /// The cards still show this group until then, and nothing until then; then the new ones fade in, for so long (`each`).
        old: Option<((usize, usize), f64, f64)>,
        since: f64,
        each: f64,
        /// So long the old cards stay after a click, and so long there is nothing then (None: some time, as slow as its pages are).
        answers: Option<(f64, f64)>,
        y: f64,
        goal: f64,
        list: f64,
        list_to: f64,
        /// With how many notches both lists were turned last.
        by: f64,
        list_by: f64,
        notch: f64,
        blind: u64,
        key: bool,
        dice: Dice,
        clicks: usize,
    }

    /// So far a list goes in this time, with so much left.
    fn glide(left: f64, notches: f64, notch: f64, dt: f64) -> f64 {
        let fast = notches * notch * 1.7 * dt;
        (left * (dt * 14.0).min(1.0)).clamp(-fast, fast)
    }

    const LOW: f64 = 1846.0;
    const TOP: f64 = 303.0;

    impl Game {
        fn new(seed: u64) -> Game {
            let mut dice = Dice(seed * 7919 + 13);
            let mut ix = index();
            let all: Vec<i64> = ix.parts.iter().flatten().flat_map(|t| &t.groups).flat_map(|g| &g.pieces).map(|p| p.id).collect();
            let later: BTreeSet<i64> = all.iter().copied().filter(|_| dice.one_in(90)).collect();
            let share = [0, 2, 20, 45, 80, 100][dice.below(6) as usize];
            let has = all.iter().copied().filter(|i| !later.contains(i) && dice.below(100) < share).collect();
            let twins = { let n = [0, 60, 200][dice.below(3) as usize]; all.iter().copied().filter(|_| dice.one_in(n)).collect() };
            let mut order = BTreeMap::new();
            for (tab, from, to) in [(0, 4, 6), (3, 2, 6)] {
                ix.parts[2][tab].groups[from..to].iter_mut().for_each(|g| g.rank = from as i64);
                let mut left: Vec<usize> = (from..to).collect();
                (from..to).for_each(|place| { order.insert((2, tab, place), left.remove(dice.below(left.len() as u64) as usize)); });
            }
            let (keeps, each) = (dice.one_in(2), [0.0, 0.15, 0.25][dice.below(3) as usize]);
            let (slow, notch) = (0.05 + dice.below(60) as f64 / 100.0, [512.0, 700.0, 862.0, 300.0][dice.below(4) as usize]);
            // (without the names a turn of the wheel has to go as far as it does in the game)
            let mute = notch == NOTCH && dice.one_in(2);
            let at = [At::Home, At::Home, At::Menu, At::Covers, At::Part(dice.below(4) as usize)][dice.below(5) as usize];
            Game { ix, has, later, twins, order, keeps, mute, with_sets: dice.one_in(2), at, to: None, slow, tab: 0, group: 0, old: None, since: 0.0, each, answers: None, y: 0.0, goal: 0.0, list: 0.0, list_to: 0.0, by: 1.0, list_by: 1.0, notch, blind: [0, 60, 15][dice.below(3) as usize], key: true, dice, clicks: 0 }
        }

        fn shown(&self, p: usize, (t, g): (usize, usize)) -> Vec<(usize, bool)> {
            let of = &self.ix.parts[p][t].groups[g].pieces;
            let mut all: Vec<(usize, bool)> = of.iter().enumerate().filter(|(_, x)| !self.later.contains(&x.id)).map(|(i, x)| (i, self.has.contains(&x.id))).collect();
            all.sort_by_key(|(i, has)| (!has, *i));
            all
        }

        fn count(&self, p: usize) -> (usize, usize) {
            let all: Vec<i64> = self.ix.parts[p].iter().flat_map(|t| &t.groups).flat_map(|g| &g.pieces).map(|x| x.id).filter(|i| !self.later.contains(i)).collect();
            let set = |i: &i64| self.ix.parts[p].iter().flat_map(|t| &t.groups).any(|g| g.sets && g.pieces.iter().any(|x| x.id == *i));
            (all.iter().filter(|i| self.has.contains(i) && (self.with_sets || !set(i))).count(), all.len())
        }

        fn tick(&mut self, now: f64, dt: f64) {
            if let Some((to, when)) = self.to && now >= when {
                (self.tab, self.group, self.y, self.goal, self.old, self.since) = (0, 0, 0.0, 0.0, None, now);
                if !self.keeps {
                    (self.list, self.list_to) = (0.0, 0.0);
                }
                (self.at, self.to) = (to, None);
                self.fits();
            }
            self.list += glide(self.list_to - self.list, self.list_by, self.notch, dt);
            if (self.list_to - self.list).abs() < 2.0 {
                self.list = self.list_to;
            }
            self.y += glide(self.goal - self.y, self.by, self.notch, dt);
            if (self.goal - self.y).abs() < 2.0 {
                self.y = self.goal;
            }
            if self.old.is_some_and(|o| now >= o.2) {
                (self.old, self.since) = (None, now);
            }
        }

        /// The groups' list can't stand further down than it is long.
        fn fits(&mut self) {
            if let At::Part(p) = self.at {
                let end = if p == PLATES { 0.0 } else { (sign_at(self.ix.parts[p][self.tab].groups.len() - 1, false) - 1809.0).max(0.0) };
                (self.list, self.list_to) = (self.list.min(end), self.list_to.clamp(0.0, end));
            }
        }

        /// The group in this place of the open tab's list.
        fn in_place(&self, p: usize, (tab, place): (usize, usize)) -> (usize, usize) {
            (tab, self.order.get(&(p, tab, place)).copied().unwrap_or(place))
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
                    let of = self.in_place(p, of);
                    // (how much of a card is there: they fade in, the lower rows a little later)
                    let (each, since, old) = (self.each, self.since, self.old.is_some());
                    let there = |n: usize| if old || each == 0.0 { 1.0 } else { ((now - since) / each - (n / 7) as f64 * 0.1).clamp(0.0, 1.0) };
                    let sets = self.ix.parts[p][of.0].groups[of.1].sets;
                    let (columns, down, high) = if sets { (3, 539.0, 485.0) } else { (7, 512.0, 458.0) };
                    let shown = if empty { vec![] } else { self.shown(p, of) };
                    let pieces = &self.ix.parts[p][of.0].groups[of.1].pieces;
                    let twin = |piece: usize| self.twins.contains(&pieces[piece].id);
                    let sign = sign_at(open.1, p == PLATES) - self.list;
                    let sign = (220.0..1900.0).contains(&sign).then_some(sign);
                    let view = |cards: Vec<Card>, ends, group, proof, game: &Game| {
                        let page = Page { count: Some(game.count(p)), counter: 1944.0, sign, cards, sets, ends, columns };
                        Up::Page(View { page, tab: Some(open.0), up: (want.up && !game.mute).then_some(game.list), group, proof, end: 1817.0 })
                    };
                    // what one look proves of a group that was just opened
                    let asked = want.fresh.filter(|f| want.part == Some(p) && f.0 == of.0 && self.ix.parts[p][f.0].groups[f.1].rank == self.ix.parts[p][of.0].groups[of.1].rank);
                    if asked.is_some() && !sets && self.y == 0.0 && !shown.is_empty() {
                        let seen: Vec<(usize, (usize, bool))> = shown.iter().copied().enumerate().take(3 * columns).collect();
                        let white = seen.iter().take_while(|s| s.1.1).count();
                        let clear = seen[..white].iter().all(|(n, (piece, _))| there(*n) >= 0.25 && !twin(*piece)) && !(0..white).any(|_| self.dice.one_in(self.blind * 4));
                        let proof = if white < seen.len() && there(white) >= 0.25 || white == pieces.len() { Proof::All } else if white == 3 * columns { Proof::More } else { Proof::None };
                        if clear && proof != Proof::None {
                            let card = |(n, (piece, has)): &(usize, (usize, bool))| Card { row: n / columns, column: n % columns, top: TOP + down * (n / columns) as f64, whole: true, has: *has, piece: has.then_some(*piece) };
                            let cards = seen[..(white + 1).min(seen.len())].iter().map(card).collect();
                            return view(cards, false, Some(of), proof, self);
                        }
                    }
                    // (whose cards they are isn't always clear, least of all where none is collected)
                    let whose = want.part == Some(p) && shown.first().is_some_and(|c| there(0) >= 1.0 && !self.dice.one_in(if c.1 { self.blind * 4 } else { self.blind / 5 }));
                    let mut cards = vec![];
                    for (n, (piece, has)) in shown.into_iter().enumerate().filter(|(n, _)| there(*n) >= 1.0) {
                        let top = TOP + down * (n / columns) as f64 - self.y;
                        if top + high < 254.0 || top > LOW - 24.0 {
                            continue;
                        }
                        let whole = top >= 226.0 && top + high <= LOW + 4.0;
                        let told = whose && whole && has && !self.twins.contains(&self.ix.parts[p][of.0].groups[of.1].pieces[piece].id) && !self.dice.one_in(self.blind * 4);
                        cards.push(Card { row: 0, column: n % columns, top, whole, has, piece: told.then_some(piece) });
                    }
                    let mut last = f64::MIN;
                    let mut row = 0;
                    for c in &mut cards {
                        if last > f64::MIN && c.top > last + 10.0 {
                            row += 1;
                        }
                        (last, c.row) = (c.top, row);
                    }
                    let ends = cards.last().is_some_and(|c| c.whole && c.top + down + 30.0 < LOW);
                    view(cards, ends, whose.then_some(of), Proof::None, self)
                }
            }
        }

        fn open(&mut self, tab: usize, group: usize, now: f64) {
            let was = (self.tab, self.group);
            if was != (tab, group) {
                let stays = now + self.answers.map_or_else(|| self.dice.below(15) as f64 / 100.0, |a| a.0);
                self.old = Some((was, stays, stays + self.answers.map_or(self.slow / 2.0, |a| a.1)));
                (self.tab, self.group, self.y, self.goal) = (tab, group, 0.0, 0.0);
                if was.0 != tab && !self.keeps {
                    (self.list, self.list_to) = (0.0, 0.0);
                }
                self.fits();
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
                (Act::Tab(t), At::Part(_)) => self.open(t, 0, now),
                (Act::Group(y), At::Part(p)) => {
                    let n = self.ix.parts[p][self.tab].groups.len();
                    let hit = (0..n).find(|g| (sign_at(*g, p == PLATES) - self.list - y).abs() < 60.0);
                    assert!(hit.is_some() || self.mute, "a click beside every group");
                    self.open(self.tab, hit.unwrap_or(self.group), now);
                }
                (Act::Groups(n), At::Part(p)) => {
                    assert!(p != PLATES, "{n} turns over a list that is never moved");
                    (self.list_to, self.list_by) = (self.list - f64::from(n) * self.notch, f64::from(n.abs()));
                    self.fits();
                }
                (Act::Cards(n), At::Part(p)) => {
                    let (columns, down) = if self.ix.parts[p][self.tab].groups[self.group].sets { (3, 539.0) } else { (7, 512.0) };
                    let rows = self.shown(p, self.in_place(p, (self.tab, self.group))).len().div_ceil(columns);
                    self.by = f64::from(n.abs());
                    self.goal = (self.y - f64::from(n) * self.notch).clamp(0.0, (TOP + down * rows as f64 - 1800.0).max(0.0));
                }
                (Act::Wait, _) | (Act::Shortcut, _) => {}
                (a, at) => panic!("{a:?} on {at:?}"),
            }
        }
    }

    fn walk(g: &mut Game) -> (Walk, Stop, f64) {
        walk_from(g, Default::default())
    }

    fn walk_from(g: &mut Game, known: [Option<Found>; PARTS]) -> (Walk, Stop, f64) {
        let mut w = Walk::new(0.0);
        w.known = known;
        let mut now = 0.0;
        loop {
            let wait = if g.dice.one_in(60) { 80 + g.dice.below(300) } else { 18 + g.dice.below(16) };
            for _ in 0..wait.div_ceil(5) {
                now += 0.005;
                g.tick(now, 0.005);
            }
            let up = g.look(w.want(), now);
            match w.step(&up, &g.ix, now) {
                Act::End(e) => return (w, e, now),
                Act::Wait => {}
                a => {
                    // (the pointer has to be there, and the button down for a moment)
                    for _ in 0..if matches!(a, Act::Groups(_) | Act::Cards(_)) { 1 } else if matches!(a, Act::Group(_)) { 5 } else { 13 } {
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
    fn every_players_home_index_is_read_whole() {
        let (mut slowest, mut all, mut missed, mut twins) = (0.0f64, 0.0, 0, 0);
        // (without optimizing it takes ten times as long)
        let games = if cfg!(debug_assertions) { 40 } else { 300 };
        for seed in 0..games {
            let mut g = Game::new(seed);
            let (w, end, took) = walk(&mut g);
            let about = format!("game {seed}: {} pieces, {:.2} s a page, {} px a notch, blind {}, keeps {}, mute {}", g.has.len(), g.slow, g.notch, g.blind, g.keeps, g.mute);
            assert_eq!(end, Stop::Done, "{about} after {took:.0} s");
            for (p, f) in w.found.iter().enumerate() {
                let f = f.as_ref().expect("read");
                assert!(f.ids.is_subset(&g.has) && f.sets.is_subset(&g.has), "{about}, part {p}: a piece the player hasn't got");
                assert_eq!((f.have, f.of), g.count(p), "{about}, part {p}");
                let theirs = g.ix.parts[p].iter().flat_map(|t| &t.groups).flat_map(|x| &x.pieces).filter(|x| g.has.contains(&x.id)).count();
                assert!(f.unsure > 0 || f.ids.len() + f.sets.len() == theirs, "{about}, part {p}: {} and {} of {theirs}", f.ids.len(), f.sets.len());
                missed += theirs - f.ids.len() - f.sets.len();
                twins += g.ix.parts[p].iter().flat_map(|t| &t.groups).flat_map(|x| &x.pieces).filter(|x| g.has.contains(&x.id) && g.twins.contains(&x.id)).count();
            }
            slowest = slowest.max(took);
            all += took;
        }
        println!("the slowest took {slowest:.0} s, on average {:.0} s; {missed} pieces weren't told, {twins} of them can't be", all / games as f64);
        assert!(slowest < 400.0 && missed < twins + 20, "the slowest took {slowest:.0} s, {missed} pieces weren't told, {twins} of them can't be");
    }

    /// Somebody who has a third of everything, with the pages as slow as they were measured in the game.
    #[test]
    fn it_takes_well_under_a_minute() {
        let (mut all, games) = (0.0, 12);
        for seed in 0..games {
            let mut g = Game::new(seed);
            let mut dice = Dice(seed + 99);
            g.has = g.ix.parts.iter().flatten().flat_map(|t| &t.groups).flat_map(|x| { let share = [0, 10, 25, 50, 100][dice.below(5) as usize]; x.pieces.iter().filter(|_| dice.below(100) < share).map(|p| p.id).collect::<Vec<_>>() }).filter(|i| !g.later.contains(i)).collect();
            (g.at, g.slow, g.each, g.notch, g.blind, g.mute, g.keeps) = (At::Home, 0.4, 0.25, NOTCH, 0, false, true);
            g.answers = Some((0.03, 0.02));
            g.twins.clear();
            let (w, end, took) = walk(&mut g);
            if w.again > 0 { println!("again in game {seed}: {:?}", w.left); }
            assert!(end == Stop::Done && w.again == 0 && w.found.iter().flatten().all(|f| f.unsure == 0), "{end:?}, {} again", w.again);
            println!("{} pieces in {took:.1} s with {} clicks and turns", g.has.len(), g.clicks);
            all += took;
        }
        assert!(all / (games as f64) < 45.0, "{:.0} s on average", all / games as f64);
    }

    #[test]
    fn what_has_not_changed_is_left_out() {
        let mut g = Game::new(5);
        g.twins.clear();
        (g.at, g.blind, g.has) = (At::Home, 0, g.ix.parts.iter().flatten().flat_map(|t| &t.groups).flat_map(|x| &x.pieces).map(|p| p.id).filter(|i| i % 3 == 0 && !g.later.contains(i)).collect());
        let (first, end, _) = walk(&mut g);
        assert!(end == Stop::Done && first.found.iter().flatten().all(|f| f.unsure == 0));
        // one more in the last category: only that one is gone through
        let new = g.ix.parts[3][2].groups[5].pieces.iter().map(|p| p.id).find(|i| !g.has.contains(i) && !g.later.contains(i));
        g.has.extend(new);
        (g.at, g.clicks) = (At::Home, 0);
        let (second, end, took) = walk_from(&mut g, first.found.clone());
        assert!(end == Stop::Done && (0..3).all(|p| second.found[p] == first.found[p]), "{end:?}");
        assert!(second.found[3].as_ref().is_some_and(|f| f.unsure == 0 && f.ids.contains(&new.expect("a new piece"))));
        g.at = At::Home;
        let (_, end, none) = walk_from(&mut g, second.found.clone());
        assert!(end == Stop::Done && none < 4.0 && took > 2.0 * none, "{took:.1} s and {none:.1} s");
    }

    #[test]
    fn another_key_ends_it_soon_and_says_so() {
        let mut g = Game::new(8);
        (g.at, g.key) = (At::Home, false);
        let (_, end, took) = walk(&mut g);
        assert!(end == Stop::Lost && took < 20.0, "{end:?} {took}");
    }
}
