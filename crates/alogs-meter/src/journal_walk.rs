//! The walk through the game's Journey Journal (journal.rs). Here is only what to do next, told by what a picture of the game
//! shows: nothing in here touches the game. It goes by what it sees and not by what it did.
//!
//! The first page says how many pages of each part the player has. Of a part with none, or with all, nothing needs to be opened.
//! In a part's list every entry the player has a page of is a row, so one with a single page is read by its name alone. One with
//! several is clicked, and each of the pages the player has of it is turned to: a number below them only counts what is there, so
//! which page it is, is told by its title and text. At the end a part's pages are counted: only when there are as many as the
//! game says is the part read for certain.
//!
//! A notch of the wheel moves the list for most of a second, and it is read on its way. A turn while it still goes adds nothing to
//! the one before: the list goes on for one turn from where it is then. So it is turned again and again while it goes, and no turn
//! takes the lowest row that was read out of sight: nothing goes by unseen, however late the next picture comes. In a part where
//! no entry has to be opened it goes as fast as it can, and only has to show some of the same rows from one look to the next.
//! Where it doesn't, rows may have gone by: then the list is gone through more slowly, and again when the numbers don't agree.

use crate::home_walk::LONGER;
use alogs_reader::journal::{Covers, Journal, List, PARTS, PITCH, Pages, Row};
use std::collections::{BTreeMap, BTreeSet};

/// What is seen counts once it stood so long, and in so many pictures. (The game fills a page in one go, but marks which one is open
/// a picture later.)
const STOOD_S: f64 = 0.05;
const STOOD: usize = 3;
/// The same thing is done again after so long without an answer, and so often at most.
const AGAIN_S: f64 = 1.6;
const TRIES: usize = 5;
/// Nothing of the Journal is in sight: so long it may be on its way.
const START_S: f64 = 0.3;
const LOST_S: f64 = 2.0;
/// The Log's key is pressed so often, with Esc in between. Its answer may take so long: the first time not as long (the Log comes
/// within a second, and over another open page the key does nothing), then longer, for a PC that is slow.
const CALLS: usize = 3;
const KEY_S: [f64; CALLS] = [2.0, 3.5, 5.0];
const ESCAPE_S: f64 = 1.3;
/// What isn't clear on a page that stands still gets so long, and the rows of a page that opens.
const UNCLEAR_S: f64 = 1.2;
const COMES_S: f64 = 0.5;
/// A name counts once it was read in so many pictures.
const SEEN: usize = 2;
/// So far a notch moves the list, in px of a 4K screen, until it is seen to be another way.
const NOTCH: f64 = 862.0;
const NOTCHES_MAX: i32 = 6;
/// Where nothing has to be opened the wheel is turned by so many notches at once.
const FREE: i32 = 3;
/// It is turned again once the list went so much of the way the last turn takes it, or goes for so long: before it gets slower.
const ON_ITS_WAY: f64 = 0.3;
const ON_ITS_WAY_S: f64 = 0.25;
/// A picture may be so old when what is done for it arrives in the game.
const LATE_S: f64 = 0.15;
/// A row with its middle above this is about to leave at the list's upper end.
const HIGH: f64 = 370.0;
/// Less than this is no move; and slower than this (in a second), with no more than this to come, a row can be clicked.
const STILL_PX: f64 = 2.5;
const CALM_PX_S: f64 = 350.0;
const TO_COME_PX: f64 = 60.0;
/// When nothing moved for so long, nothing of the wheel's turns comes any more.
const MOVES_S: f64 = 0.45;
/// A list that isn't moved by so many turns has ended.
const STUCK: usize = 2;
/// A part that doesn't add up is gone through again, until it was gone through a step at a time; so often at most.
const ROUNDS_MAX: usize = 4;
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
    /// The page of one part, read as the part the walk opened last. While an entry is opened, with the open page's signs, and
    /// which page of that entry it is.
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

/// How a list is gone through.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Pace {
    /// As fast as it goes, as long as one look and the next show some of the same rows.
    Free,
    /// What was read and what is still to be read stays in sight.
    Close,
    /// A step at a time, from a list that stands.
    Steps,
}

/// A part's list on the way through it.
#[derive(Debug)]
struct Way {
    ids: BTreeSet<i64>,
    /// In how many pictures each entry's name was read.
    seen: BTreeMap<usize, usize>,
    /// Entries with several pages that were read, and those that stayed unclear on this way.
    read: BTreeSet<usize>,
    unclear: BTreeSet<usize>,
    /// Down first, then up.
    round: usize,
    /// The page's rows have all come.
    open: bool,
    /// The list as it was seen last, and when; how fast it went from there; and when it moved or was turned last.
    before: Option<(Vec<Row>, f64)>,
    speed: f64,
    last: f64,
    notch: f64,
    /// So far it may still go by itself, at most; how far it went since the last turn; and how far that one takes it, and when it was.
    owed: f64,
    since: f64,
    turned: (f64, f64),
    /// A turn adds to the one before after all.
    adds: bool,
    /// Since it stood: how far it went, and after how many notches. And how far the last one alone moved it.
    gone: f64,
    sent: i32,
    less: Option<f64>,
    stuck: usize,
    /// Rows may have gone by unseen.
    jumped: bool,
    pace: Pace,
    /// This time it goes a step at a time from the start.
    careful: bool,
}

impl Way {
    fn new(now: f64, pace: Pace) -> Way {
        Way {
            ids: BTreeSet::new(),
            seen: BTreeMap::new(),
            read: BTreeSet::new(),
            unclear: BTreeSet::new(),
            round: 0,
            open: false,
            before: None,
            speed: 0.0,
            last: now,
            notch: NOTCH,
            owed: 0.0,
            since: 0.0,
            turned: (0.0, now),
            adds: false,
            gone: 0.0,
            sent: 0,
            less: None,
            stuck: 0,
            jumped: false,
            pace,
            careful: false,
        }
    }

    fn down(&self) -> bool {
        self.round % 2 == 0
    }

    /// The list as it is now.
    fn goes(&mut self, rows: &[Row], now: f64) {
        let named = |rows: &[Row]| rows.iter().any(|r| r.entry.is_some());
        let Some((before, when)) = self.before.as_ref().filter(|b| named(&b.0)) else {
            self.before = Some((rows.to_vec(), now));
            return;
        };
        let Some(by) = moved(before, rows).map(|by| if self.down() { by } else { -by }) else {
            if named(rows) {
                (self.jumped, self.before, self.speed, self.last) = (true, Some((rows.to_vec(), now)), f64::MAX, now);
                self.pace = if self.pace == Pace::Free { Pace::Close } else { Pace::Steps };
            }
            return;
        };
        self.speed = by.abs() / (now - when).max(0.001);
        if by.abs() < STILL_PX {
            return;
        }
        (self.before, self.last, self.stuck) = (Some((rows.to_vec(), now)), now, 0);
        self.gone += by;
        self.since += by;
        self.adds |= self.sent > 1 && self.since > 1.5 * self.turned.0;
        self.owed = (self.owed - by.max(0.0)).max(0.0);
        if self.sent > 0 && self.gone > self.notch * f64::from(self.sent) + STILL_PX {
            self.notch = self.gone / f64::from(self.sent);
        }
    }

    /// A row is clicked. The game fills the list anew for that, and an entry with nothing new in it any more goes down to its place.
    fn clicked(&mut self) {
        (self.before, self.speed, self.owed, self.gone, self.sent, self.less) = (None, 0.0, TO_COME_PX, 0.0, 0, None);
    }

    /// The wheel is turned now.
    fn turn(&mut self, notches: i32, now: f64) {
        self.turned = (f64::from(notches) * self.notch, now);
        self.owed = self.turned.0 + if self.adds { self.owed } else { 0.0 };
        (self.since, self.last) = (0.0, now);
        self.sent += notches;
    }

    /// Can a row be clicked where it is?
    fn calm(&self, now: f64) -> bool {
        self.speed < CALM_PX_S && self.owed <= TO_COME_PX || now - self.last >= MOVES_S
    }

    /// Nothing moved for long enough: what the turns before did is all they do.
    fn rests(&mut self, now: f64) {
        if self.sent == 0 || now - self.last < MOVES_S {
            return;
        }
        if self.gone < STILL_PX {
            (self.stuck, self.less) = (self.stuck + 1, None);
        } else if self.sent == 1 {
            // (the list's end cuts one short: two have to agree)
            if self.less.is_some_and(|l| (l - self.gone).abs() < 2.0 * STILL_PX) {
                self.notch = self.gone;
            }
            self.less = Some(self.gone);
        }
        (self.owed, self.gone, self.sent) = (0.0, 0.0, 0);
    }
}

/// An entry with several pages that is open: which of them were read.
#[derive(Debug)]
struct Opened {
    entry: usize,
    got: BTreeMap<usize, i64>,
}

pub struct Walk {
    began: f64,
    /// For a test: every part is opened, also one the player has all of, and every page is turned to.
    every: bool,
    /// The part whose list is open, as far as the walk knows.
    pub part: Option<usize>,
    counts: [Option<usize>; PARTS],
    counted: bool,
    pub found: [Option<Found>; PARTS],
    way: Way,
    opened: Option<Opened>,
    /// What is up, since when, and in how many pictures.
    last: Option<(Up, f64, usize)>,
    /// What was done last, when, and how often.
    doing: Option<(For, f64, usize)>,
    /// Since when nothing of the Journal is up, and in how many pictures.
    nothing: Option<(f64, usize)>,
    calls: usize,
    escaped: bool,
    /// For the log: how often a part was gone through again, how many clicks were made again, and how the lists moved (when, px).
    pub again: usize,
    pub repeated: usize,
    pub went: Vec<(f64, f64)>,
}

const WENT_MAX: usize = 300;

impl Walk {
    pub fn new(now: f64, every: bool) -> Walk {
        Walk {
            began: now,
            every,
            part: None,
            counts: [None; PARTS],
            counted: false,
            found: Default::default(),
            way: Way::new(now, Pace::Close),
            opened: None,
            last: None,
            doing: None,
            nothing: None,
            calls: 0,
            escaped: false,
            again: 0,
            repeated: 0,
            went: vec![],
        }
    }

    /// How many pages are found so far.
    pub fn past(&self) -> usize {
        self.found.iter().flatten().map(|f| f.ids.len()).sum::<usize>() + self.way.ids.len()
    }

    /// For how long the same is up; 0: not in enough pictures yet.
    fn stands(&mut self, up: &Up, now: f64) -> f64 {
        match &mut self.last {
            Some((was, since, looks)) if same(was, up, self.opened.is_some()) => {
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
            Some((w, at, n)) if w == what && now - at < AGAIN_S * n.min(LONGER) as f64 => return Act::Wait,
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
        self.way.last = now;
        if let Some(d) = &mut self.doing {
            d.1 = now;
        }
    }

    /// The last click was made before, and nothing came of it.
    pub fn repeats(&self) -> bool {
        self.doing.is_some_and(|d| d.2 > 1)
    }

    /// A turn of the wheel didn't move the list: the next one has to be made so that the game can't miss it.
    pub fn slips(&self) -> bool {
        self.way.stuck > 0
    }

    /// The entry that is being opened: the signs and the title of the open page matter now.
    pub fn opening(&self) -> Option<usize> {
        self.opened.as_ref().map(|o| o.entry)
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
        let stood = self.stands(up, now);
        if *up != Up::Nothing {
            (self.nothing, self.calls, self.escaped) = (None, 0, false);
        }
        match up {
            Up::Nothing => self.call(now),
            Up::Log(at) if stood >= STOOD_S => self.act(For::Journal, Act::Click(*at), now),
            Up::Covers(c) if stood >= STOOD_S => self.covers(c, j, stood, now),
            Up::Part { list, pages, open } => self.list(list, pages.as_ref(), *open, j, stood, now),
            _ => Act::Wait,
        }
    }

    /// Nothing of the Journal is up: the Log's key, and where that does nothing, Esc first.
    fn call(&mut self, now: f64) -> Act {
        let (since, looks) = self.nothing.unwrap_or((now, 0));
        self.nothing = Some((since, looks + 1));
        let wait = match (self.calls, self.escaped) {
            (0, _) if self.doing.is_none() && !self.counted => START_S,
            (0, _) => LOST_S,
            (n, false) => KEY_S[n.min(CALLS) - 1],
            // (the key does nothing while what Esc closes or opens is still on its way: on a slow PC that takes longer)
            (n, true) => ESCAPE_S * n as f64,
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
                Some(n) if n == j.of(part) && !self.every => {
                    let ids = j.parts[part].iter().flat_map(|e| &e.pages).map(|p| p.id).collect();
                    self.found[part] = Some(Found { have: n, ids, unsure: 0 });
                }
                _ => {
                    let act = self.act(For::Part(part), Act::Click(c.cards[part]), now);
                    if matches!(act, Act::Click(_)) {
                        let pace = if j.parts[part].iter().all(|e| e.pages.len() == 1) { Pace::Free } else { Pace::Close };
                        (self.part, self.way, self.opened) = (Some(part), Way::new(now, pace), None);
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
            return if stood >= STOOD_S { self.act(For::Back, Act::Escape, now) } else { Act::Wait };
        };
        // the same number in both places, or none
        let have = match (self.counts[part], list.count) {
            (Some(a), Some(b)) if a != b => None,
            (a, b) => a.or(b),
        };
        let entries = &j.parts[part];
        if !self.way.open {
            // (the rows of a page that opens may come one after the other)
            let clear = list.rows.iter().all(|r| !r.whole || r.entry.is_some());
            let full = list.rows.last().is_some_and(|r| r.middle > list.low - 1.6 * PITCH) || have.is_some_and(|n| list.rows.len() >= n);
            if stood < STOOD_S || !full && stood < COMES_S || !clear && stood < UNCLEAR_S {
                return Act::Wait;
            }
            self.way.open = true;
        }
        if self.opened.is_none() {
            let gone = self.way.gone;
            self.way.goes(&list.rows, now);
            if self.way.gone != gone && self.went.len() < WENT_MAX {
                self.went.push((now, self.way.gone - gone));
            }
        }
        for e in list.rows.iter().filter_map(|r| r.entry) {
            let seen = self.way.seen.entry(e).or_default();
            *seen += 1;
            if let (SEEN.., [one]) = (*seen, &entries[e].pages[..]) {
                self.way.ids.insert(one.id);
            }
        }
        if let Some(o) = self.opened.take()
            && let Some(act) = self.turn(o, list, pages, open, j, part, stood, now)
        {
            return act;
        }
        if have == Some(self.way.ids.len()) {
            return self.close(part, have, now);
        }
        let w = &self.way;
        let unread = |e: usize| entries[e].pages.len() > 1 && !w.read.contains(&e) && !w.unclear.contains(&e);
        if let Some((entry, row)) = list.rows.iter().filter(|r| r.whole).find_map(|r| r.entry.filter(|e| unread(*e)).map(|e| (e, r))) {
            if !w.calm(now) {
                return Act::Wait;
            }
            (self.opened, self.doing, self.last) = (Some(Opened { entry, got: BTreeMap::new() }), None, None);
            self.way.clicked();
            return if row.chosen { Act::Wait } else { self.act(For::Row(entry), Act::Row(row.middle), now) };
        }
        self.on(part, list, have, now)
    }

    /// An entry with several pages is open, or on its way: read the open page, and turn to the next that wasn't read. None: it is
    /// read, or stays unclear.
    #[allow(clippy::too_many_arguments)]
    fn turn(&mut self, mut o: Opened, list: &List, pages: Option<&Pages>, open: Option<i64>, j: &Journal, part: usize, stood: f64, now: f64) -> Option<Act> {
        let all = &j.parts[part][o.entry].pages;
        let entry = o.entry;
        let keep = |w: &mut Walk, o: Opened| {
            if stood < UNCLEAR_S {
                w.opened = Some(o);
                return Some(Act::Wait);
            }
            w.way.unclear.insert(entry);
            w.doing = None;
            None
        };
        // (the open entry's row may have gone down the list, out of sight or nearly; and its name isn't clear at once. The open
        // page tells as well that it is this entry's)
        let chosen = list.rows.iter().find(|r| r.chosen && r.whole).map(|r| r.entry);
        if chosen != Some(Some(entry)) && !(chosen.flatten().is_none() && open.is_some()) {
            return match list.rows.iter().find(|r| r.entry == Some(entry)) {
                Some(r) if chosen != Some(None) => {
                    self.opened = Some(o);
                    Some(self.act(For::Row(entry), Act::Row(r.middle), now))
                }
                _ => keep(self, o),
            };
        }
        if stood < STOOD_S {
            self.opened = Some(o);
            return Some(Act::Wait);
        }
        let (Some(p), Some(id)) = (pages, open) else { return keep(self, o) };
        // (the same page at two places: the first time the marks were those of the entry before)
        o.got.retain(|n, i| *n == p.nth || *i != id);
        o.got.entry(p.nth).or_insert(id);
        // as many as there are: all of them, without turning to each
        let whole = p.of == all.len() && !self.every;
        let ids: BTreeSet<i64> = if whole { all.iter().map(|p| p.id).collect() } else { o.got.values().copied().collect() };
        // in a book only the next page can be turned to
        let next = if p.book { Some(p.nth + 1).filter(|n| *n < p.of) } else { (0..p.of).find(|n| !o.got.contains_key(n)) };
        match next.filter(|_| !whole && o.got.len() < p.of) {
            Some(next) => {
                let at = p.to[if p.book { p.nth } else { next }];
                self.opened = Some(o);
                Some(self.act(For::Page(entry, next), Act::Click(at), now))
            }
            None => {
                if ids.len() == p.of {
                    self.way.ids.extend(ids);
                    self.way.read.insert(entry);
                } else {
                    self.way.unclear.insert(entry);
                }
                self.doing = None;
                None
            }
        }
    }

    /// Everything in sight is read: on along the list; at its end, back again when the numbers don't agree.
    fn on(&mut self, part: usize, list: &List, have: Option<usize>, now: f64) -> Act {
        let w = &mut self.way;
        w.rests(now);
        if w.stuck >= STUCK {
            let agrees = have.map_or(!w.jumped, |n| w.ids.len() == n);
            if agrees || w.careful && !w.jumped || w.round + 1 >= ROUNDS_MAX {
                return self.close(part, have, now);
            }
            self.again += 1;
            // (more than there are: one of them is wrong)
            if have.is_some_and(|n| w.ids.len() > n) {
                (w.ids, w.seen, w.read) = Default::default();
            }
            // (nothing went by and it still doesn't add up: a name wasn't clear, which wants a list that stands)
            w.pace = if w.jumped { w.pace } else { Pace::Steps };
            w.careful = w.pace == Pace::Steps;
            (w.round, w.stuck, w.unclear, w.jumped) = (w.round + 1, 0, BTreeSet::new(), false);
            return Act::Wait;
        }
        // as far as a row that was read stays in sight, and every one that is still to be read
        let middles = |read: bool| list.rows.iter().filter(move |r| r.whole && r.entry.is_some() == read).map(|r| r.middle);
        let room = if w.down() {
            middles(true).next_back().map(|m| middles(false).fold(m, f64::min) - HIGH)
        } else {
            middles(true).next().map(|m| list.low - middles(false).fold(m, f64::max))
        };
        let steps = w.pace == Pace::Steps;
        let on_its_way = w.since >= ON_ITS_WAY * w.turned.0 || w.since > STILL_PX && now - w.turned.1 >= ON_ITS_WAY_S;
        if steps && !w.calm(now) || w.sent > 0 && !on_its_way {
            return Act::Wait;
        }
        // (it may have gone on since the picture)
        let on = if w.adds { w.owed } else { w.owed.min(w.speed * LATE_S) };
        let far = room.map_or(0.0, |r| if steps { r * 0.6 } else { r - on });
        // (a name that stays unclear on a list that stands doesn't get clearer)
        let least = i32::from(steps || w.sent == 0) * i32::from(middles(false).next().is_none() || now - w.last >= MOVES_S);
        let turns = if w.pace == Pace::Free { FREE } else { ((far / w.notch) as i32).clamp(least, NOTCHES_MAX) };
        if turns < 1 {
            return Act::Wait;
        }
        w.turn(turns, now);
        Act::Wheel(if w.down() { -turns } else { turns })
    }

    /// The part is gone through.
    fn close(&mut self, part: usize, have: Option<usize>, now: f64) -> Act {
        let ids = std::mem::take(&mut self.way.ids);
        let have = have.unwrap_or(ids.len());
        // (more than the game says: one of them is wrong, and nobody can say which)
        let ids = if ids.len() > have { BTreeSet::new() } else { ids };
        self.found[part] = Some(Found { have, unsure: have - ids.len(), ids });
        (self.way, self.opened, self.doing) = (Way::new(now, Pace::Close), None, None);
        self.act(For::Back, Act::Escape, now)
    }
}

/// How far the rows went up between two looks at the list. None: nobody of the first is in the second.
fn moved(a: &[Row], b: &[Row]) -> Option<f64> {
    let both = |r: &Row| b.iter().find(|o| o.entry == r.entry).map(|o| r.middle - o.middle);
    let mut by: Vec<f64> = a.iter().filter(|r| r.entry.is_some()).filter_map(both).collect();
    by.sort_by(f64::total_cmp);
    by.get(by.len() / 2).copied()
}

/// Is the same up? While an entry is opened only what it shows counts, not where the list is.
fn same(a: &Up, b: &Up, opening: bool) -> bool {
    match (a, b) {
        (Up::Part { list: a, pages: p, open: o }, Up::Part { list: b, pages: q, open: u }) => {
            let near = |r: &Row, s: &Row| (r.middle - s.middle).abs() < STILL_PX && (r.whole, r.chosen, r.entry) == (s.whole, s.chosen, s.entry);
            let signs = |p: &Option<Pages>| p.as_ref().map(|p| (p.of, p.nth, p.book));
            let chosen = |l: &List| l.rows.iter().find(|r| r.chosen).and_then(|r| r.entry);
            if opening { chosen(a) == chosen(b) && signs(p) == signs(q) && o == u } else { a.rows.len() == b.rows.len() && a.rows.iter().zip(&b.rows).all(|(r, s)| near(r, s)) }
        }
        (Up::Covers(a), Up::Covers(b)) => a.counts == b.counts,
        (Up::Log(_), Up::Log(_)) => true,
        _ => a == b,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::home_walk::SLOW_PC;
    use alogs_reader::journal::{Entry, Page};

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

    /// How the wheel moves a list: each turn adds to where it goes, slower and slower; or it goes on from where it is; or each turn
    /// is a push, and it rolls out. Or as it was measured in the game: on from where it is, at one speed for most of the way.
    #[derive(Clone, Copy, Debug, PartialEq)]
    enum Glide {
        Adds,
        Anew,
        Rolls,
        Even,
    }

    /// The game's Journal as it behaves: pages take their time to come, lists glide, a click on a page that is still coming does
    /// nothing, and now and then a picture isn't clear.
    struct Game {
        j: Journal,
        has: BTreeSet<i64>,
        at: At,
        to: Option<(At, f64)>,
        slow: f64,
        /// How many px a notch moves the list, how, when it begins to, and how long it glides.
        notch: f64,
        glide: Glide,
        takes: f64,
        lag: f64,
        /// Several notches in one turn take it no further than one.
        flat: bool,
        later: Vec<(f64, f64)>,
        y: f64,
        from: (f64, f64),
        goal: f64,
        speed: f64,
        /// Pages nobody has looked at yet, and the open part's entries, in the order of its list.
        new: BTreeSet<i64>,
        order: Vec<usize>,
        /// A click on a row ends the list's glide.
        stops: bool,
        entry: usize,
        nth: usize,
        /// The entry and page the right half still shows, until then.
        old: Option<(usize, usize, f64)>,
        /// The page that is marked as the open one still, until then.
        marked: Option<(usize, f64)>,
        /// Until then the chosen row's name isn't clear.
        comes: Option<f64>,
        blind: u64,
        key: bool,
        dice: Dice,
        clicks: usize,
    }

    const VIEW: f64 = 1760.0;
    /// So many entries share a title in the list.
    const GROUP: usize = 12;

    fn has_new(has: &BTreeSet<i64>, mut new: impl FnMut(i64) -> bool) -> BTreeSet<i64> {
        has.iter().copied().filter(|i| new(*i)).collect()
    }

    impl Game {
        fn new(seed: u64, j: Journal) -> Game {
            let mut dice = Dice(seed * 7919 + 13);
            let share = [0, 3, 40, 70, 95, 100][dice.below(6) as usize];
            let all: Vec<i64> = j.parts.iter().flatten().flat_map(|e| &e.pages).map(|p| p.id).collect();
            let has = all.into_iter().filter(|_| dice.below(100) < share).collect();
            let slow = (0.05 + dice.below(90) as f64 / 100.0) * if dice.one_in(8) { SLOW_PC } else { 1.0 };
            let notch = [90.0, 179.25, 300.0, 538.0, 862.0, 862.0, 1050.0, 1400.0][dice.below(8) as usize];
            let at = [At::World, At::World, At::Menu, At::Log, At::Covers, At::Part(dice.below(3) as usize)][dice.below(6) as usize];
            let glide = [Glide::Adds, Glide::Anew, Glide::Rolls, Glide::Even, Glide::Even][dice.below(5) as usize];
            let (fresh, stops) = ([0, 0, 15, 100][dice.below(4) as usize], dice.one_in(2));
            let new = has_new(&has, |_| dice.below(100) < fresh);
            let (takes, lag) = (0.1 + dice.below(80) as f64 / 100.0, dice.below(30) as f64 / 100.0);
            let flat = dice.one_in(2);
            Game { j, has, at, to: None, slow, notch, glide, takes, lag, flat, later: vec![], y: 0.0, from: (0.0, 0.0), goal: 0.0, speed: 0.0, new, order: vec![], stops, entry: 0, nth: 0, old: None, marked: None, comes: None, blind: [0, 40, 12][dice.below(3) as usize], key: true, dice, clicks: 0 }
        }

        fn shown(&self, part: usize) -> Vec<usize> {
            self.j.parts[part].iter().enumerate().filter(|(_, e)| e.pages.iter().any(|p| self.has.contains(&p.id))).map(|(i, _)| i).collect()
        }

        /// How many pages of an entry nobody has looked at.
        fn news(&self, part: usize, entry: usize) -> usize {
            self.own(part, entry).iter().filter(|i| self.new.contains(i)).count()
        }

        /// Groups with something new first, and in each of them the entries with something new.
        fn sort(&mut self, part: usize, only: Option<usize>) {
            if only.is_none() {
                self.order = self.shown(part);
                let news: BTreeSet<usize> = self.order.iter().filter(|e| self.news(part, **e) > 0).map(|e| e / GROUP).collect();
                self.order.sort_by_key(|e| (!news.contains(&(e / GROUP)), *e));
            }
            let mut order = std::mem::take(&mut self.order);
            for group in order.chunk_by_mut(|a, b| a / GROUP == b / GROUP).filter(|g| only.is_none_or(|e| e / GROUP == g[0] / GROUP)) {
                group.sort_by_key(|e| (self.news(part, *e) == 0, *e));
            }
            self.order = order;
        }

        /// Where the rows' middles are in the whole list: a group begins with its title.
        fn places(&self) -> Vec<(usize, f64)> {
            let (mut at, mut last) = (430.0 - PITCH, None);
            self.order.iter().map(|e| {
                at += PITCH + if last.is_some_and(|l| l != e / GROUP) { 102.0 } else { 0.0 };
                last = Some(e / GROUP);
                (*e, at)
            }).collect()
        }

        fn own(&self, part: usize, entry: usize) -> Vec<i64> {
            self.j.parts[part][entry].pages.iter().map(|p| p.id).filter(|i| self.has.contains(i)).collect()
        }

        fn count(&self, part: usize) -> usize {
            self.j.parts[part].iter().flat_map(|e| &e.pages).filter(|p| self.has.contains(&p.id)).count()
        }

        /// At its end the last row stands whole above the list's lower end.
        fn end(&self, part: usize) -> f64 {
            debug_assert!(part < PARTS);
            self.places().last().map_or(0.0, |l| (l.1 - 1872.0).max(0.0))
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
                    (self.y, self.goal, self.speed, self.nth, self.old) = (0.0, 0.0, 0.0, 0, None);
                    self.from = (0.0, now);
                    self.sort(p, None);
                    (self.entry, self.comes) = (self.order.first().copied().unwrap_or(0), Some(now + 0.3));
                }
            }
            while let Some((_, by)) = self.later.first().copied().filter(|l| now >= l.0) {
                self.later.remove(0);
                match self.glide {
                    Glide::Adds => self.goal += by,
                    Glide::Anew | Glide::Even => self.goal = self.y + by,
                    Glide::Rolls => (self.y, self.speed) = (self.y + by / 6.0, self.speed + by * 5.0 / 3.0),
                }
                // (in the game it goes on as fast until it is at its end)
                if let (At::Part(p), true) = (self.at, self.glide != Glide::Even) {
                    self.goal = self.goal.clamp(0.0, self.end(p));
                }
                self.from = (self.y, now);
            }
            if self.glide == Glide::Rolls {
                self.y += self.speed * (1.0 - (-2.0 * dt).exp()) / 2.0;
                self.speed = if self.speed.abs() < 2.0 { 0.0 } else { self.speed * (-2.0 * dt).exp() };
            } else {
                let past = ((now - self.from.1) / self.takes).clamp(0.0, 1.0);
                let share = if self.glide == Glide::Even { (past - past.powi(7) / 7.0) * 7.0 / 6.0 } else { 1.0 - (1.0 - past).powi(3) };
                self.y = self.from.0 + (self.goal - self.from.0) * share;
            }
            if let At::Part(p) = self.at {
                let y = self.y.clamp(0.0, self.end(p));
                if y != self.y {
                    (self.y, self.speed) = (y, 0.0);
                }
            }
            if self.old.is_some_and(|o| now >= o.2) {
                self.old = None;
            }
            if self.marked.is_some_and(|m| now >= m.1) {
                self.marked = None;
            }
            if self.comes.is_some_and(|c| now >= c) {
                self.comes = None;
            }
        }

        /// What is up, as the meter reads it while the walk opens this entry.
        fn look(&mut self, opening: Option<usize>) -> Up {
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
                    for (e, at) in self.places() {
                        let middle = at - self.y;
                        if middle > 190.0 && middle < 240.0 + VIEW {
                            let whole = middle > 285.0 && middle < 145.0 + VIEW;
                            let comes = e == self.entry && self.comes.is_some();
                            let entry = (whole && !comes && !unclear(&mut self.dice, self.blind * 4)).then_some(e);
                            rows.push(Row { middle, whole, chosen: e == self.entry, entry });
                        }
                    }
                    let (entry, nth) = self.old.map_or((self.entry, self.nth), |o| (o.0, o.1));
                    let own = self.own(p, entry);
                    let book = p == 0;
                    let marked = self.marked.map_or(nth, |m| m.0).min(own.len().saturating_sub(1));
                    let pages = Pages { of: own.len(), nth: marked, book, to: if book { vec![(2667.0, 1980.0); own.len()] } else { (0..own.len()).map(|i| (1000.0 + i as f64, 1980.0)).collect() } };
                    // (another entry's page is none of this one's)
                    let open = opening.filter(|c| *c == entry && !unclear(&mut self.dice, self.blind)).and_then(|_| own.get(nth).copied());
                    let count = (!unclear(&mut self.dice, self.blind)).then(|| self.count(p));
                    Up::Part { list: List { rows, count, low: 1910.0 }, pages: Some(pages), open }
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
                    let hit = self.places().into_iter().min_by(|a, b| (a.1 - self.y - middle).abs().total_cmp(&(b.1 - self.y - middle).abs()));
                    let (entry, at) = hit.expect("a row");
                    assert!((at - self.y - middle).abs() < 70.0, "a click between two rows");
                    if entry != self.entry {
                        self.comes = Some(now + 0.3);
                        self.old = Some((self.entry, self.nth, now + self.slow / 3.0));
                        (self.entry, self.nth, self.marked) = (entry, 0, Some((self.nth, now + self.slow / 3.0 + 0.017)));
                    }
                    // the first page is looked at, and the row's group is filled anew
                    let first = self.own(p, entry)[0];
                    self.new.remove(&first);
                    self.sort(p, Some(entry));
                    if self.stops {
                        (self.goal, self.speed, self.from) = (self.y, 0.0, (self.y, now));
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
                    (self.nth, self.marked) = (to, Some((self.nth, now + self.slow / 6.0 + 0.017)));
                    let page = self.own(p, self.entry)[to];
                    self.new.remove(&page);
                }
                (Act::Wheel(n), At::Part(_)) => self.later.push((now + self.lag, -f64::from(if self.flat { n.signum() } else { n }) * self.notch)),
                // (over an open page the key does nothing: on a slow PC it can come up just then)
                (Act::Wait | Act::Shortcut, _) => {}
                (a, at) => panic!("{a:?} on {at:?}"),
            }
        }
    }

    fn walk(g: &mut Game) -> (Walk, Stop, f64) {
        through(g, false)
    }

    fn through(g: &mut Game, every: bool) -> (Walk, Stop, f64) {
        let mut w = Walk::new(0.0, every);
        let mut now = 0.0;
        loop {
            // (now and then the next picture is long in coming)
            let wait = if g.dice.one_in(40) { 100 + g.dice.below(500) } else { 12 + g.dice.below(30) };
            for _ in 0..wait.div_ceil(5) {
                now += 0.005;
                g.tick(now, 0.005);
            }
            let up = g.look(w.opening());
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
        let (mut slowest, mut missed) = (0.0f64, 0);
        for seed in 0..1500 {
            let mut g = Game::new(seed, journal());
            let (w, end, took) = walk(&mut g);
            let about = format!("game {seed}: {} pages, {} px a notch, {:?} in {:.2} s after {:.2}, {:.2} s a page, blind {}", g.has.len(), g.notch, g.glide, g.takes, g.lag, g.slow, g.blind);
            assert_eq!(end, Stop::Done, "{about}");
            for (p, f) in w.found.iter().enumerate() {
                let f = f.as_ref().unwrap_or_else(|| panic!("{about}, part {p} wasn't read"));
                assert!(f.ids.is_subset(&g.has), "{about}, part {p}: a page the player hasn't got");
                assert_eq!((f.have, f.ids.len() + f.unsure), (g.count(p), f.have), "{about}, part {p}");
                // (where a notch takes nearly all rows out of sight some may go by: that is said, and nothing guessed)
                assert!(f.unsure == 0 || g.notch > 1300.0, "{about}, part {p}: {} of {} found", f.ids.len(), f.have);
                missed += f.unsure;
            }
            slowest = slowest.max(took);
        }
        assert!(slowest < 240.0 && missed < 20, "the slowest took {slowest:.0} s, {missed} pages weren't told");
    }

    /// As the game does it: a page comes in half a second, a notch moves the list nearly five rows in 0.7 s.
    fn usual(seed: u64, flat: bool) -> Game {
        let mut g = Game::new(seed, journal());
        (g.slow, g.blind, g.at, g.new) = (0.5, 0, At::World, BTreeSet::new());
        (g.notch, g.glide, g.takes, g.lag, g.flat) = (862.4, Glide::Even, 0.7, 0.03, flat);
        // less than half of the writings, every landscape, most of the curios
        let some = |(part, entries): (usize, &Vec<Entry>)| -> Vec<i64> { entries.iter().flat_map(|e| &e.pages).map(|p| p.id).filter(|i| [i % 9 < 4, true, i % 6 != 0][part]).collect() };
        g.has = g.j.parts.iter().enumerate().flat_map(some).collect();
        g
    }

    #[test]
    fn the_whole_journal_in_the_usual_time() {
        for (flat, most) in [(true, 21.0), (false, 16.0)] {
            let mut g = usual(3, flat);
            let (w, end, took) = walk(&mut g);
            assert_eq!(end, Stop::Done);
            assert!(w.again == 0 && w.repeated == 0, "{} {}", w.again, w.repeated);
            println!("{took:.1} s, lists on their way {:?}", w.went.len());
            assert!(took < most, "{took:.1} s");
        }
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

    /// The test a player with everything can make: read page by page, it has to come out as the game counts it.
    #[test]
    fn every_page_by_itself_of_a_whole_journal() {
        for seed in 0..60 {
            let mut g = Game::new(seed, journal());
            g.has = g.j.parts.iter().flatten().flat_map(|e| &e.pages).map(|p| p.id).collect();
            g.notch = g.notch.min(1050.0);
            let (w, end, _) = through(&mut g, true);
            assert_eq!(end, Stop::Done, "game {seed}");
            let found: BTreeSet<i64> = w.found.iter().flatten().flat_map(|f| f.ids.iter().copied()).collect();
            assert!(found == g.has && w.found.iter().flatten().all(|f| f.unsure == 0), "game {seed}");
            assert!(g.clicks > 3 + 20 + 58, "game {seed}: {} clicks, not every page was turned to", g.clicks);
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
        let mut w = Walk::new(0.0, false);
        let mut now = 0.0;
        let end = loop {
            now += 0.02;
            g.tick(now, 0.02);
            let mut up = g.look(w.opening());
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
        let mut w = Walk::new(0.0, false);
        (w.part, w.counted, w.counts) = (Some(2), true, [Some(1), Some(1), Some(1)]);
        w.way.ids = [j.parts[2][0].pages[0].id, j.parts[2][1].pages[0].id].into();
        w.close(2, Some(1), 1.0);
        assert_eq!(w.found[2], Some(Found { have: 1, ids: BTreeSet::new(), unsure: 1 }));
    }
}
