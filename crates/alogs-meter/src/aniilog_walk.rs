//! The walk through the game's four Aniilogs that reads which looks the player has of every form (sparkling_types.rs). Here is
//! only what to click next, told by what a picture of the game shows: nothing in here touches the game. It goes by what it
//! sees and not by what it did, so it finds its way from any page of the Aniilog, and from another page back to it.

use alogs_reader::aniilog_pages::{self as pages, Hang, Kind, Spot};
use alogs_reader::sparkling_list::PORTRAIT_Y;
use std::collections::BTreeSet;

/// The game's four Aniilogs, as "Select Aniilog" shows them.
pub const LOGS: usize = 4;
/// So long after a click nothing that is seen counts: the page is still changing. (After the arrow key nothing changes but
/// the row and the list, in one step: the game marks the next Aniimo and fills the list, and only their pictures come later.
/// So a list counts as soon as all of it is clear. In 475 of them, none said something else afterwards; one that did would
/// count again.)
const AFTER_S: f64 = 0.25;
/// Who comes next is waited for this long: that is how a skipped one is noticed.
const AHEAD_S: f64 = 0.2;
/// A list, or a portrait, that can't be read is let go of after so long.
const UNREAD_S: f64 = 1.5;
/// The last portrait of the row: nothing comes after it for so long.
const LAST_S: f64 = 0.3;
/// A step that changed nothing is made again after so long, and so often at most: from one Aniimo to the next, and to another
/// page, which a slow PC takes a while to show (a second click would hit what is under it then).
const AGAIN_S: f64 = 1.5;
const PAGE_AGAIN_S: f64 = 3.5;
const TRIES: usize = 5;
/// The game stands still while it loads an Aniimo, and a press of the arrow key that comes meanwhile is taken right after it. So two
/// presses are under way at a time: the second one this much of a whole step after the first, when that one is taken surely (two that
/// are taken together skip an Aniimo, and it is gone back for), and never closer together than so many pictures, so that each Aniimo is
/// seen. How long a step takes is measured on so many; after so many skipped ones it goes one by one.
const SECOND: f64 = 0.5;
const PICTURES: f64 = 2.2;
const CLOSEST_S: f64 = 0.04;
const PACES: usize = 3;
const SKIPPED: usize = 3;
/// What is under way has come after so many steps.
const SETTLES: f64 = 3.0;
/// Something that isn't known, the world or another page: the Aniilog's own key, and where that does nothing, Esc, which
/// closes what is open or brings up the game's menu. So often at most; then it stops and says so.
const LOST_MAX: usize = 3;
/// How long each of them is waited for: at the beginning, after Esc, after the key, and after a click on one of the pages.
const START_S: f64 = 1.0;
const LOST_S: f64 = 2.0;
const KEY_S: f64 = 3.5;
const OPENING_S: f64 = 6.0;
/// How long all of it may take.
const LIMIT_S: f64 = 900.0;

/// What a picture of the game shows.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct View {
    pub kind: Option<Kind>,
    /// The list of looks is open, but in Family Mode.
    pub family_list: bool,
    /// The marked portrait's place in the row at the top, the form it is and which of the four Aniilogs that belongs to.
    pub marked: Option<f64>,
    pub who: Option<(i64, usize)>,
    /// The looks the open list says the player has.
    pub owned: Option<Vec<i64>>,
    /// The portrait that comes after the marked one, whose it is, and the first whole one before it.
    pub next: Option<f64>,
    pub ahead: Option<i64>,
    pub first: Option<f64>,
    /// The Aniilog's button "Overview", and there the forms of the first rows that are caught.
    pub overview: Option<Spot>,
    pub caught: Vec<Spot>,
}

impl View {
    fn same(&self, o: &View) -> bool {
        let near = |a: Option<f64>, b: Option<f64>| match (a, b) {
            (Some(a), Some(b)) => (a - b).abs() < 4.0,
            (None, None) => true,
            _ => false,
        };
        (self.kind, self.family_list, self.who) == (o.kind, o.family_list, o.who) && self.owned == o.owned
            && near(self.marked, o.marked) && near(self.next, o.next) && near(self.first, o.first)
            && self.overview.is_some() == o.overview.is_some() && self.caught.len() == o.caught.len()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum End {
    /// Every Aniilog was gone through.
    Done,
    /// Not to the Aniilog, or not back to it.
    Lost,
    /// A click did nothing, again and again.
    Stuck,
    TimeUp,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Act {
    Wait,
    Click(Spot),
    /// The right arrow key: to the next Aniimo of the row; the left one: back to the one before.
    Right,
    Left,
    /// The game's own key for the Aniilog.
    Shortcut,
    Escape,
    End(End),
}

/// What was read, if anything, and what to do now.
#[derive(Debug, Clone, PartialEq)]
pub struct Step {
    pub read: Option<(i64, Vec<i64>)>,
    pub act: Act,
}

/// What a click is for: the same again means that it did nothing.
#[derive(Debug, Clone, Copy, PartialEq)]
enum For {
    Next(i64),
    /// Back to the first one, from the second one.
    Before(i64, i64),
    First(i64),
    List(i64),
    Menu,
    Notes,
    Back(Kind),
    FormMode,
    Choose,
    Aniilog(usize),
    Overview,
    Circle(usize),
    Card(usize),
}

impl For {
    fn again_s(self) -> f64 {
        if matches!(self, For::Next(_) | For::Before(..) | For::First(_)) { AGAIN_S } else { PAGE_AGAIN_S }
    }
    /// (an Aniilog that isn't open for this player yet only says so)
    fn tries(self) -> usize {
        if matches!(self, For::Aniilog(_)) { 2 } else { TRIES }
    }
}

#[derive(Debug, Clone, Copy, Default)]
struct Log {
    /// Its first Aniimo was reached.
    begun: bool,
    done: bool,
    chosen: usize,
    /// How often it was gone through again for forms that were missed.
    rounds: usize,
}

#[derive(Debug)]
pub struct Walk {
    started: f64,
    logs: [Log; LOGS],
    /// The Aniilog that is open, as far as is known.
    here: Option<usize>,
    /// The forms gone past, the last one's list, and the forms whose list couldn't be read.
    past: BTreeSet<i64>,
    last: Option<(i64, Vec<i64>)>,
    pub unread: BTreeSet<i64>,
    given_up: BTreeSet<i64>,
    /// The form that is marked, since when, and how often a list said something else after it was read.
    on: Option<(i64, f64)>,
    pub changed: usize,
    /// What the list of the marked form says, in how many pictures, and what the one of the form before said. (Each is seen
    /// again while the game loads the next one; how often it wasn't, and could have been the one before's.)
    list: Option<Vec<i64>>,
    pictures: usize,
    before: Option<Vec<i64>>,
    pub once: usize,
    /// Who should come after the form the arrow key was pressed on, the forms that didn't, and how many were gone back for.
    ahead: Option<(i64, i64)>,
    behind: Option<i64>,
    missed: BTreeSet<i64>,
    pub again: usize,
    /// On the way out of an Aniilog to go through it once more.
    here_again: bool,
    on_page: bool,
    /// The Aniimo's page that is up was opened by the walk itself, from the Aniilog. (One that was there already may stand
    /// anywhere in the row with nothing before it in sight: after an arrow key the marked one is at the row's left end.)
    opened: bool,
    /// How often a list said something else before it was read, though its Aniimo was marked already.
    pub late: usize,
    /// How often an Aniimo's page was opened: once for each Aniilog, if all goes well.
    pub openings: usize,
    seen: Option<(View, f64)>,
    did: Option<(For, f64, usize)>,
    acted: f64,
    lost: usize,
    /// What was pressed last, on something that isn't known.
    pressed: Option<Act>,
    /// How often the right arrow key did nothing where a click on the next portrait then did.
    deaf: usize,
    /// So many presses of it are under way, when the last one was made, how long a step took with one alone, and how many forms were
    /// skipped with two. Nothing is pressed before what is under way has come.
    flying: usize,
    flew: f64,
    paces: Vec<f64>,
    pub skipped: usize,
    settles: f64,
    went_by: Option<i64>,
    /// When the last picture was looked at, and how far apart they are.
    looked: Option<f64>,
    every: f64,
    /// So many steps were made with two under way.
    pub pairs: usize,
    /// How many of the Overview's circles, and of the places for a card, were tried on this Aniilog.
    circles: usize,
    cards: usize,
}

fn portrait(x: f64) -> Spot {
    Spot(Hang::Right, x, PORTRAIT_Y)
}

impl Walk {
    pub fn new(now: f64) -> Walk {
        Walk { started: now, logs: [Log::default(); LOGS], here: None, past: BTreeSet::new(), last: None, unread: BTreeSet::new(), given_up: BTreeSet::new(), on: None, changed: 0, list: None, pictures: 0, before: None, once: 0, ahead: None, behind: None, missed: BTreeSet::new(), again: 0, here_again: false, on_page: false, opened: false, late: 0, openings: 0, seen: None, did: None,
            acted: now, lost: 0, pressed: None, deaf: 0, flying: 0, flew: f64::MIN, paces: vec![], skipped: 0, settles: f64::MIN, went_by: None, looked: None, every: 0.0, pairs: 0, circles: 0, cards: 0 }
    }

    /// How many forms it has gone past, read or not.
    pub fn past(&self) -> usize {
        self.past.len()
    }

    /// The last click was made before, and nothing came of it.
    pub fn repeats(&self) -> bool {
        self.did.is_some_and(|d| d.2 > 1)
    }

    /// Back: the Esc key, or the sign beside the title where the key did nothing.
    fn back(&mut self, kind: Kind, now: f64) -> Act {
        let a = self.click(For::Back(kind), pages::BACK, now);
        match a {
            Some(Act::Click(_)) if self.did.is_some_and(|d| d.2 % 2 == 1) => Act::Escape,
            a => a.unwrap_or(Act::End(End::Stuck)),
        }
    }

    /// A click for this; None: it was made often enough and nothing came of it.
    fn click(&mut self, what: For, spot: Spot, now: f64) -> Option<Act> {
        let n = match self.did {
            Some((w, at, n)) if w == what => {
                if now - at < what.again_s() {
                    return Some(Act::Wait);
                }
                if n >= what.tries() {
                    return None;
                }
                n + 1
            }
            _ => 1,
        };
        self.did = Some((what, now, n));
        self.acted = now;
        Some(Act::Click(spot))
    }

    pub fn step(&mut self, v: &View, now: f64) -> Step {
        let act = |act: Act| Step { read: None, act };
        if now - self.started > LIMIT_S {
            return act(Act::End(End::TimeUp));
        }
        // (a picture that took long says nothing of how far apart they are)
        if let Some(by) = self.looked.replace(now).map(|l| now - l).filter(|by| *by < 0.5) {
            self.every = if self.every == 0.0 { by } else { self.every + 0.1 * (by - self.every) };
        }
        if let Some((f, _)) = v.who
            && self.on.is_none_or(|o| o.0 != f)
        {
            if self.flying == 1 && self.paces.len() < PACES && matches!(self.did, Some((For::Next(from), _, 1)) if self.on.is_some_and(|o| o.0 == from)) {
                self.paces.push(now - self.flew);
            }
            // (with two presses under way the next one comes by itself, also where this one's list wasn't clear yet)
            self.went_by = self.on.map(|o| o.0).filter(|o| self.flying > 0 && self.on_page && self.opened && !self.past.contains(o));
            self.flying = self.flying.saturating_sub(1);
            self.on = Some((f, now));
            self.once += usize::from(self.pictures == 1 && self.list.is_some() && self.list == self.before);
            (self.before, self.pictures) = (self.list.take(), 0);
        }
        if v.owned.is_some() {
            let marked = v.who.map(|w| w.0);
            self.late += usize::from(self.list.is_some() && self.list != v.owned && marked.is_some_and(|f| !self.past.contains(&f)));
            self.list = v.owned.clone();
            self.pictures += 1;
        }
        let since = match &self.seen {
            Some((was, since)) if was.same(v) => *since,
            _ => {
                self.seen = Some((v.clone(), now));
                if !self.clear_at_once(v) {
                    return act(Act::Wait);
                }
                now
            }
        };
        let (still, after) = (now - since, now - self.acted);
        let arrow = matches!(self.did, Some((For::Next(_), _, n)) if n % 3 == 1) && self.deaf < 3 || matches!(self.did, Some((For::Before(..), _, 1)));
        if after < AFTER_S && !arrow {
            return act(Act::Wait);
        }
        let Some(kind) = v.kind else {
            let wait = match self.pressed {
                Some(Act::Shortcut) => KEY_S,
                Some(_) => LOST_S,
                None if self.did.is_some() => OPENING_S,
                None => START_S,
            };
            if still < wait.min(LOST_S) || after < wait {
                return act(Act::Wait);
            }
            let key = self.pressed != Some(Act::Shortcut);
            if !key {
                self.lost += 1;
            }
            let press = if key { Act::Shortcut } else { Act::Escape };
            (self.acted, self.pressed, self.seen) = (now, Some(press), None);
            // (after the last Esc the key once more: it may have closed the last page over the world)
            return act(if self.lost > LOST_MAX { Act::End(End::Lost) } else { press });
        };
        self.pressed = None;
        if kind != Kind::Menu {
            self.lost = 0;
        }
        if let Some((_, log)) = v.who {
            (self.here, self.circles, self.cards) = (Some(log), 0, 0);
        }
        if matches!(kind, Kind::Cards { .. } | Kind::Choose { .. } | Kind::Overview { .. }) {
            // (from here an Aniilog is opened anywhere in it: to its first one again)
            self.logs.iter_mut().for_each(|l| l.begun = false);
            (self.here_again, self.ahead) = (false, None);
            (self.on_page, self.flying) = (false, 0);
            self.missed.extend(self.behind.take());
        }
        let stuck = Act::End(End::Stuck);
        match kind {
            Kind::Looks | Kind::Notes => self.aniimo(kind, v, still, now),
            Kind::Menu => act(self.click(For::Menu, pages::MENU_ANIILOG, now).unwrap_or(stuck)),
            // (the list on its way up covers the form's name before its own sign is there)
            Kind::Other if still < 0.6 => act(Act::Wait),
            Kind::Other => {
                let a = self.click(For::Notes, pages::FIELD_NOTES, now);
                act(a.unwrap_or_else(|| self.back(kind, now)))
            }
            Kind::Cards { family: true, .. } | Kind::Choose { family: true, .. } | Kind::Overview { family: true } => act(self.click(For::FormMode, pages::MODE, now).unwrap_or(stuck)),
            _ if self.logs.iter().all(|l| l.done) => act(Act::End(End::Done)),
            Kind::Cards { season, .. } => {
                if self.here.is_none_or(|l| !self.logs[l].done) {
                    if let Some((For::Card(_), at, _)) = self.did
                        && now - at < PAGE_AGAIN_S
                    {
                        return act(Act::Wait);
                    }
                    // the "Overview" has the first Aniimo at its top left (its button may still be on its way)
                    if self.cards == 0 && v.overview.is_none() && still < 1.0 {
                        return act(Act::Wait);
                    }
                    if self.cards == 0
                        && let Some(a) = v.overview.and_then(|o| self.click(For::Overview, o, now))
                    {
                        return act(a);
                    }
                    // (without it: any card)
                    if self.cards < pages::CARD_TRIES {
                        let i = self.cards;
                        self.cards += 1;
                        self.opened = true;
                        return act(self.click(For::Card(i), pages::card(i), now).unwrap_or(stuck));
                    }
                    // none of those in sight is caught
                    if let Some(l) = self.here {
                        self.logs[l].done = true;
                        return act(Act::Wait);
                    }
                }
                act(self.click(For::Choose, pages::other_aniilog(season), now).unwrap_or(stuck))
            }
            Kind::Overview { .. } => {
                let Some(l) = self.here.filter(|&l| self.logs[l].done) else {
                    if let Some((For::Circle(_), at, _)) = self.did
                        && now - at < PAGE_AGAIN_S
                    {
                        return act(Act::Wait);
                    }
                    // (each once, and once again: a click can get lost)
                    if self.circles < 2 * v.caught.len() {
                        let spot = v.caught[self.circles % v.caught.len()];
                        self.circles += 1;
                        self.opened = true;
                        return act(self.click(For::Circle(self.circles), spot, now).unwrap_or(stuck));
                    }
                    if still < 1.0 {
                        return act(Act::Wait);
                    }
                    // none of its first rows is caught: an Aniilog hardly begun
                    if let Some(l) = self.here {
                        self.logs[l].done = true;
                    }
                    self.cards = pages::CARD_TRIES;
                    return act(self.back(kind, now));
                };
                debug_assert!(self.logs[l].done);
                act(self.back(kind, now))
            }
            Kind::Choose { scrolled, .. } => {
                let Some(l) = self.logs.iter().position(|l| !l.done) else { return act(Act::Wait) };
                let Some(scrolled) = scrolled else {
                    // still sliding, or the Aniilog's "Overview"
                    return act(if still < LOST_S { Act::Wait } else { self.back(kind, now) });
                };
                let first = !matches!(self.did, Some((For::Aniilog(d), ..)) if d == l);
                if first && self.logs[l].chosen >= TRIES {
                    self.logs[l].done = true;
                    return act(Act::Wait);
                }
                match self.click(For::Aniilog(l), pages::aniilog_card(l, scrolled), now) {
                    Some(a) => {
                        self.logs[l].chosen += usize::from(first);
                        (self.here, self.circles, self.cards) = (Some(l), 0, 0);
                        act(a)
                    }
                    // not open for this player yet
                    None => {
                        self.logs[l].done = true;
                        act(Act::Wait)
                    }
                }
            }
        }
    }

    /// On the way from one Aniimo to the next: its list is clear, or it was gone past already. Or the list just read says
    /// something else now.
    fn clear_at_once(&self, v: &View) -> bool {
        let (Some(Kind::Looks), Some((form, log)), false) = (v.kind, v.who, v.family_list) else { return false };
        if self.last.as_ref().is_some_and(|l| l.0 == form && v.owned.as_ref().is_some_and(|o| *o != l.1)) {
            return self.opened && !self.here_again;
        }
        (matches!(self.did, Some((For::Next(f), ..)) if f != form) || matches!(self.did, Some((For::Before(..), ..))))
            && self.logs[log].begun && !self.logs[log].done && (self.past.contains(&form) || v.owned.is_some())
    }

    /// An Aniimo's page, with the list of its looks open or not.
    fn aniimo(&mut self, kind: Kind, v: &View, still: f64, now: f64) -> Step {
        let act = |act: Act| Step { read: None, act };
        let stuck = Act::End(End::Stuck);
        self.openings += usize::from(!std::mem::replace(&mut self.on_page, true));
        // the row at the top isn't there (yet)
        let Some(marked) = v.marked else {
            return act(if still < UNREAD_S { Act::Wait } else { self.back(kind, now) });
        };
        if v.family_list || !self.opened || self.here_again {
            return act(self.back(kind, now));
        }
        // who it is stays unknown only for a portrait that can't be told: gone past, by its place
        let (form, log) = match v.who {
            Some((f, l)) => (f, Some(l)),
            None if still < UNREAD_S => return act(Act::Wait),
            None => (-(marked as i64), self.here),
        };
        let Some(log) = log else {
            return act(self.onward(form, v, None, still, now));
        };
        if self.logs[log].done {
            return act(self.back(kind, now));
        }
        if !self.logs[log].begun {
            if let Some(x) = v.first {
                return act(self.click(For::First(form), portrait(x), now).unwrap_or(stuck));
            }
            if still < 0.1 {
                return act(Act::Wait);
            }
            self.logs[log].begun = true;
        }
        // somebody else than the one that stood there: the game took two steps in one. Or the one before went by unread. (Back to the
        // first of them; the others come again on the way from there)
        let skipped = self.ahead.filter(|a| form >= 0 && a.0 != form).map(|(from, to)| {
            self.ahead = None;
            Some(to).filter(|to| from != *to)
        });
        let unread = [skipped.flatten(), self.went_by.take()].into_iter().flatten().find(|f| *f != form && !self.past.contains(f));
        if let Some(to) = unread.filter(|_| self.behind.is_none()) {
            self.behind = Some(to);
            self.again += 1;
            if self.flying > 0 {
                (self.skipped, self.settles) = (self.skipped + 1, now + SETTLES * self.pace().unwrap_or(0.1));
                self.paces.clear();
            }
        }
        match self.behind {
            Some(b) if b == form => self.behind = None,
            // (one before it: the way there is the usual one)
            Some(_) if now < self.settles => return act(Act::Wait),
            Some(b) if v.ahead == Some(b) && self.past.contains(&form) => {}
            Some(b) => {
                self.flying = 0;
                match self.click(For::Before(b, form), pages::REST, now) {
                    Some(Act::Click(_)) => return act(Act::Left),
                    Some(a) => return act(a),
                    None => {
                        self.behind = None;
                        self.missed.insert(b);
                    }
                }
            }
            None => {}
        }
        let mut read = None;
        if form >= 0 && !self.past.contains(&form) {
            if kind == Kind::Notes {
                if let Some(a) = self.click(For::List(form), pages::FORM_NAME, now) {
                    return act(a);
                }
                self.unread.insert(form); // (its list doesn't open)
            } else {
                match &v.owned {
                    Some(o) => {
                        self.last = Some((form, o.clone()));
                        read = Some((form, o.clone()));
                    }
                    None if still < UNREAD_S => return act(Act::Wait),
                    None => {
                        self.unread.insert(form);
                    }
                }
            }
            self.past.insert(form);
        } else if let Some(o) = v.owned.as_ref().filter(|o| self.last.as_ref().is_some_and(|l| l.0 == form && l.1 != **o)) {
            // (it is still there and says something else now: that counts)
            self.changed += 1;
            self.last = Some((form, o.clone()));
            read = Some((form, o.clone()));
        }
        Step { read, act: self.onward(form, v, Some(log), still, now) }
    }

    /// How long a step takes with one press alone, once that was measured: the one in the middle.
    fn pace(&self) -> Option<f64> {
        let mut p = self.paces.clone();
        p.sort_by(f64::total_cmp);
        (p.len() >= PACES).then(|| p[p.len() / 2])
    }

    /// To the next Aniimo of the row; after the last one this Aniilog is done.
    fn onward(&mut self, form: i64, v: &View, log: Option<usize>, still: f64, now: f64) -> Act {
        if let Some(x) = v.next {
            if form >= 0 && self.ahead.is_none_or(|a| a.0 != form) {
                if v.ahead.is_none() && self.on.is_some_and(|(f, t)| f == form && now - t < AHEAD_S) {
                    return Act::Wait;
                }
                self.ahead = v.ahead.map(|a| (form, a));
            }
            // the right arrow key; where it does nothing, a click on the next portrait
            let key = self.deaf < 3;
            let fresh = !matches!(self.did, Some((For::Next(f), ..)) if f == form);
            if fresh && self.flying > 0 && now - self.flew < (PICTURES * self.every).max(CLOSEST_S) {
                return Act::Wait;
            }
            let a = self.click(For::Next(form), portrait(x), now);
            let (pressed, tries) = self.did.map_or((now, 1), |d| (d.1, d.2));
            return match a {
                Some(Act::Click(_)) if key && tries % 3 == 1 => {
                    self.pairs += usize::from(self.flying == 1 && tries == 1);
                    (self.flying, self.flew) = (if tries == 1 { self.flying + 1 } else { 1 }, now);
                    Act::Right
                }
                // (one more while the game is at this one. Not where it goes past known ones to one that was missed: of two that are gone
                // by between two pictures only the first is known)
                Some(Act::Wait) if log.is_some_and(|l| self.logs[l].rounds == 0) && key && tries == 1 && self.flying == 1 && self.skipped < SKIPPED && v.ahead.is_some()
                    && self.pace().is_some_and(|p| now - pressed >= SECOND * p && now - pressed < p) => {
                    (self.flying, self.flew) = (2, now);
                    Act::Right
                }
                Some(Act::Click(s)) => {
                    self.deaf += usize::from(key && tries == 2);
                    Act::Click(s)
                }
                a => a.unwrap_or(Act::End(End::Stuck)),
            };
        }
        match log {
            _ if still < LAST_S => Act::Wait,
            Some(l) => {
                // what was missed or couldn't be read is gone back for: through it once more, from its first one
                let left: Vec<i64> = self.missed.iter().chain(self.unread.difference(&self.given_up)).copied().collect();
                if !left.is_empty() && self.logs[l].rounds < 2 {
                    self.logs[l].rounds += 1;
                    self.again += left.len();
                    self.missed.clear();
                    for f in &left {
                        self.past.remove(f);
                        self.unread.remove(f);
                    }
                    self.here_again = true;
                }
                if self.here_again {
                    return self.back(Kind::Looks, now);
                }
                self.given_up.extend(self.unread.iter().copied());
                self.logs[l].done = true;
                Act::Wait
            }
            None => self.back(Kind::Notes, now),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alogs_reader::sparkling_list::PORTRAIT_STEP;
    use std::collections::BTreeMap;

    const FIRST_X: f64 = 2535.5;
    const OVERVIEW: Spot = Spot(Hang::Left, 660.0, 120.0);

    #[derive(Debug, Clone, Copy, PartialEq)]
    enum At {
        World,
        Menu,
        /// So many pages of something else, one over the other.
        Covered(usize),
        Cards(usize),
        Choose { scrolled: bool },
        Overview(usize),
        /// Whose page, the first portrait of the row, the page's sign in the column, and whether the list is open.
        Aniimo { log: usize, i: usize, top: usize, tab: usize, list: bool },
    }

    /// The game's pages, as far as the walk has to do with them.
    struct Game {
        caught: [Vec<i64>; LOGS],
        open: [bool; LOGS],
        looks: BTreeMap<i64, Vec<i64>>,
        /// Which of the eight places tried on a card page has a card of a caught form.
        cards: [bool; pages::CARD_TRIES],
        /// Is there a button "Overview", how many forms before the first caught one, and was an Aniimo opened from there?
        button: bool,
        /// The right arrow key does something here.
        arrow: bool,
        gap: usize,
        from_overview: bool,
        escapes: usize,
        /// The Aniilog's key is the usual one, and how often it was pressed.
        usual_key: bool,
        shortcuts: usize,
        family: bool,
        at: At,
        /// What was there before the last click, shown until then; a new page is nothing known until the second.
        old: (At, bool, f64, f64),
        /// How long the game takes to leave a page and to show the next one, and how often an Aniimo's page was opened.
        leaves: f64,
        comes: f64,
        opens: usize,
        /// How long after an Aniimo is marked its portrait and its list's signs aren't there yet, and the list is the old one's.
        blank: f64,
        stale: f64,
        /// A form whose list can't be read while it is marked for the first time, and how often it was marked.
        shy: Option<i64>,
        shy_seen: usize,
        /// Every so many presses of the arrow key it takes two steps.
        jumps: usize,
        presses: usize,
        closes: bool,
        drops: usize,
        clicks: usize,
        unknown: Option<i64>,
        unreadable: Option<i64>,
        opens_at: f64,
        /// So long the game stands still while it loads an Aniimo (0: it isn't played that closely). Presses that come meanwhile are
        /// taken right after that, all at once, or, where it is `dull`, not at all.
        stall: f64,
        dull: bool,
        queue: Vec<f64>,
        busy: f64,
    }

    /// The game looks for presses in every one of its pictures, and its picture is seen so long after it was made.
    const FRAME: f64 = 1.0 / 60.0;
    const LATE: f64 = 0.025;

    impl Game {
        /// The presses whose Aniimo are in sight by now.
        fn catch_up(&mut self, now: f64) {
            while let Some(&first) = self.queue.first() {
                let start = ((first / FRAME).ceil() * FRAME).max(self.busy);
                let there = start + self.stall + LATE;
                if there > now {
                    break;
                }
                let n = self.queue.iter().take_while(|p| **p <= start).count();
                self.queue.drain(..n);
                self.busy = start + self.stall;
                for _ in 0..n {
                    self.one_on(there);
                }
            }
        }

        fn one_on(&mut self, now: f64) {
            let At::Aniimo { log, i, tab, list, .. } = self.at else { return };
            if i + 1 < self.caught[log].len() {
                self.on(At::Aniimo { log, i: i + 1, top: self.top(log, i + 1), tab, list }, now - 0.03);
            }
        }

        fn new(seed: u64) -> Game {
            let mut n = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1;
            let mut dice = |max: u64| {
                n ^= n << 13;
                n ^= n >> 7;
                n ^= n << 17;
                (n >> 11) % max
            };
            let sizes = [dice(60) + 1, dice(30), dice(12), dice(9)];
            let mut looks = BTreeMap::new();
            let caught = std::array::from_fn(|a| {
                (0..sizes[a]).map(|i| {
                    let form = 1000 * (a as i64 + 1) + i as i64;
                    looks.insert(form, if dice(3) == 0 { (1..=12).filter(|_| dice(5) == 0).collect() } else { vec![] });
                    form
                }).collect()
            });
            let mut g = Game { caught, open: [true, true, dice(4) != 0, dice(3) != 0], looks, cards: std::array::from_fn(|_| dice(3) == 0), family: dice(2) == 0,
                button: dice(4) != 0, arrow: dice(3) != 0, gap: dice(12) as usize, from_overview: false, leaves: 0.05 + dice(80) as f64 / 100.0, comes: dice(230) as f64 / 100.0, opens: 0, blank: dice(30) as f64 / 100.0, stale: dice(3) as f64 / 100.0, jumps: if dice(3) == 0 { 7 + dice(30) as usize } else { 0 }, presses: 0, shy: None, shy_seen: 0, escapes: 0, usual_key: dice(4) != 0, shortcuts: 0, at: At::World, old: (At::World, false, 0.0, 0.0), closes: dice(3) == 0, drops: if dice(2) == 0 { 0 } else { 5 + dice(9) as usize }, clicks: 0,
                unknown: None, unreadable: None, opens_at: 0.0, stall: 0.0, dull: false, queue: vec![], busy: 0.0 };
            for _ in 0..3 {
                g.cards[dice(pages::CARD_TRIES as u64) as usize] = true;
            }
            if !g.button {
                g.drops = 0; // (a card is only tried once)
            }
            let i = dice(sizes[0]) as usize;
            // (left there by a click, or by the keys)
            let row = if dice(2) == 0 { i.saturating_sub(4) } else { i };
            g.at = match dice(9) {
                6 => At::World,
                7 => At::Menu,
                8 => At::Covered(dice(2) as usize + 1),
                5 => At::Overview(0),
                0 => At::Cards(0),
                1 => At::Choose { scrolled: dice(2) == 0 },
                2 => At::Aniimo { log: 0, i, top: g.top(0, row), tab: 3, list: false },
                3 => At::Aniimo { log: 0, i, top: g.top(0, row), tab: 0, list: false },
                _ => At::Aniimo { log: 0, i, top: g.top(0, row), tab: 0, list: true },
            };
            g.old.0 = g.at;
            g.old.1 = g.family;
            if dice(3) == 0 {
                g.shy = Some(1000 + dice(sizes[0]) as i64);
                g.shy_seen = usize::from(matches!(g.at, At::Aniimo { log: 0, i, .. } if g.shy == Some(g.caught[0][i])));
            }
            g
        }

        fn top(&self, log: usize, want: usize) -> usize {
            want.min(self.caught[log].len().saturating_sub(7))
        }

        fn view(&self, now: f64) -> View {
            if now < self.opens_at {
                return View::default();
            }
            let (at, family) = if now < self.old.2 { (self.old.0, self.old.1) } else { (self.at, self.family) };
            // (a page that comes up is nothing known for a moment)
            if now >= self.old.2 && now < self.old.3 && std::mem::discriminant(&self.old.0) != std::mem::discriminant(&self.at) {
                return View::default();
            }
            let kind = match at {
                At::World | At::Covered(_) => return View::default(),
                At::Menu => return View { kind: Some(Kind::Menu), ..View::default() },
                At::Cards(log) => {
                    let overview = Some(OVERVIEW).filter(|_| self.button);
                    return View { kind: Some(Kind::Cards { family, season: log > 1 }), overview, ..View::default() };
                }
                At::Overview(log) => return View { kind: Some(Kind::Overview { family }), caught: self.circles(log), ..View::default() },
                At::Choose { scrolled } => return View { kind: Some(Kind::Choose { family, scrolled: Some(scrolled) }), ..View::default() },
                At::Aniimo { tab: 0, list: true, .. } => Kind::Looks,
                At::Aniimo { tab: 0, .. } => Kind::Notes,
                At::Aniimo { .. } => Kind::Other,
            };
            let At::Aniimo { log, i, top, list, .. } = at else { unreachable!() };
            let form = self.caught[log][i];
            let same_page = matches!(self.old.0, At::Aniimo { list: true, .. }) && now >= self.old.2;
            let shown = match self.old.0 {
                At::Aniimo { log, i, .. } if same_page && now < self.old.2 + self.stale => self.caught[log][i],
                _ => form,
            };
            let blank = same_page && self.stale == 0.0 && now < self.old.2 + self.blank;
            let x = |i: usize| FIRST_X + PORTRAIT_STEP * (i - top) as f64;
            View { kind: Some(kind), family_list: list && family, marked: Some(x(i)), who: Some((form, log)).filter(|_| self.unknown != Some(form) && !blank),
                owned: Some(self.looks[&shown].clone()).filter(|_| list && !family && !blank && self.unreadable != Some(form) && (self.shy != Some(form) || self.shy_seen > 1)),
                next: Some(x(i + 1)).filter(|_| i + 1 < self.caught[log].len() && i + 1 - top < 7),
                ahead: self.caught[log].get(i + 1).copied().filter(|f| self.unknown != Some(*f) && !blank), first: Some(FIRST_X).filter(|_| i > top), ..View::default() }
        }

        fn circles(&self, log: usize) -> Vec<Spot> {
            let n = self.caught[log].len().min(26usize.saturating_sub(self.gap));
            (self.gap..self.gap + n).map(|i| Spot(Hang::Middle, 714.0 + 301.2 * (i % 9) as f64, 402.0 + 274.0 * (i / 9) as f64)).collect()
        }

        /// Another Aniimo is marked.
        fn mark(&mut self, at: At) {
            let of = |a: At| match a {
                At::Aniimo { log, i, .. } => Some(self.caught[log][i]),
                _ => None,
            };
            let to = of(at);
            self.shy_seen += usize::from(to.is_some() && to == self.shy && of(self.at) != to);
        }

        fn go(&mut self, at: At, family: bool, now: f64) {
            self.mark(at);
            self.opens += usize::from(matches!(at, At::Aniimo { .. }) && !matches!(self.at, At::Aniimo { .. }));
            let page = std::mem::discriminant(&at) != std::mem::discriminant(&self.at) || matches!((at, self.at), (At::Cards(a), At::Cards(b)) if a != b);
            let (leaves, comes) = if page { (self.leaves, self.comes) } else { (0.12, 0.0) };
            self.old = (self.at, self.family, now + leaves, now + leaves + comes);
            (self.at, self.family) = (at, family);
        }

        /// From one Aniimo to the next: there in two or three pictures.
        fn on(&mut self, at: At, now: f64) {
            self.mark(at);
            self.old = (self.at, self.family, now + 0.03, now + 0.03);
            self.at = at;
        }

        fn click(&mut self, s: Spot, now: f64) {
            self.clicks += 1;
            if self.drops > 0 && self.clicks % self.drops == 0 {
                return;
            }
            let near = |o: Spot| o.0 == s.0 && (o.1 - s.1).abs() < 40.0 && (o.2 - s.2).abs() < 30.0;
            let (at, family) = (self.at, self.family);
            match at {
                At::World | At::Covered(_) => panic!("a click into the game's world: {s:?}"),
                At::Menu if near(pages::MENU_ANIILOG) => self.go(At::Cards(0), family, now),
                At::Menu => panic!("a click on something else of the menu: {s:?}"),
                At::Aniimo { log, .. } if near(pages::BACK) => self.go(if self.from_overview { At::Overview(log) } else { At::Cards(log) }, family, now),
                At::Overview(log) if near(pages::BACK) => self.go(At::Cards(log), family, now),
                At::Overview(_) if near(pages::MODE) => self.go(at, !family, now),
                At::Overview(log) => {
                    let i = self.circles(log).iter().position(|&c| near(c)).unwrap_or_else(|| panic!("a click beside everything: {s:?}"));
                    self.from_overview = true;
                    self.go(At::Aniimo { log, i, top: self.top(log, i.saturating_sub(4)), tab: 0, list: false }, family, now);
                }
                At::Cards(log) if self.button && near(OVERVIEW) => self.go(At::Overview(log), family, now),
                At::Aniimo { log, i, top, .. } if near(pages::FIELD_NOTES) => self.go(At::Aniimo { log, i, top, tab: 0, list: false }, family, now),
                At::Aniimo { log, i, top, tab: 0, list } if near(pages::FORM_NAME) => {
                    assert!(!list, "the list's own button was pressed");
                    self.go(At::Aniimo { log, i, top, tab: 0, list: true }, family, now);
                }
                At::Aniimo { log, top, tab, list, .. } if s.2 == PORTRAIT_Y => {
                    let i = top + ((s.1 - FIRST_X) / PORTRAIT_STEP).round() as usize;
                    assert!(i < self.caught[log].len(), "a click where no portrait is");
                    // the game's own rule for how the row moves along
                    let top = if i < top + 2 || top + 6 < i + 2 { self.top(log, i.saturating_sub(3)) } else { top };
                    self.go(At::Aniimo { log, i, top, tab, list: list && !self.closes }, family, now);
                }
                At::Aniimo { .. } => panic!("a click beside everything: {s:?}"),
                At::Cards(_) | At::Choose { .. } if near(pages::MODE) => self.go(at, !family, now),
                At::Cards(log) if near(pages::other_aniilog(log > 1)) => self.go(At::Choose { scrolled: log == 3 }, family, now),
                At::Cards(log) => {
                    let place = (0..pages::CARD_TRIES).find(|&i| near(pages::card(i))).unwrap_or_else(|| panic!("a click beside everything: {s:?}"));
                    if self.cards[place] && !self.caught[log].is_empty() {
                        let i = (place * 7) % self.caught[log].len();
                        self.from_overview = false;
                        self.go(At::Aniimo { log, i, top: self.top(log, i.saturating_sub(4)), tab: 0, list: false }, family, now);
                    }
                }
                At::Choose { scrolled } => {
                    let log = (0..LOGS).find(|&i| near(pages::aniilog_card(i, scrolled))).unwrap_or_else(|| panic!("a click beside everything: {s:?}"));
                    if self.open[log] {
                        self.go(At::Cards(log), family, now);
                    }
                }
            }
        }

        fn right(&mut self, now: f64) {
            self.clicks += 1;
            self.presses += 1;
            let At::Aniimo { log, i, tab, list, .. } = self.at else { panic!("the arrow key on {:?}", self.at) };
            if self.stall > 0.0 {
                let busy = self.queue.iter().any(|p| *p < now) || now < self.busy;
                if !(self.dull && busy) {
                    self.queue.push(now);
                }
                return;
            }
            if self.arrow && i + 1 < self.caught[log].len() && (self.drops == 0 || self.clicks % self.drops != 0) {
                let two = self.jumps > 0 && self.presses % self.jumps == 0 && i + 2 < self.caught[log].len();
                let i = i + 1 + usize::from(two);
                let top = self.top(log, i); // (the keys bring the marked one to the row's left end)
                self.on(At::Aniimo { log, i, top, tab, list }, now);
            }
        }

        fn left(&mut self, now: f64) {
            self.clicks += 1;
            self.land(now);
            let At::Aniimo { log, i, tab, list, .. } = self.at else { panic!("the arrow key on {:?}", self.at) };
            if self.arrow && i > 0 && (self.drops == 0 || self.clicks % self.drops != 0) {
                self.on(At::Aniimo { log, i: i - 1, top: self.top(log, i - 1), tab, list }, now);
            }
        }

        fn shortcut(&mut self, now: f64) {
            self.shortcuts += 1;
            match self.at {
                // (the menu shows the key on its tile; it can be on its way up still)
                At::World | At::Menu if self.usual_key => self.go(At::Cards(0), self.family, now),
                At::World | At::Menu | At::Covered(_) => {}
                at => panic!("the key on {at:?}"),
            }
        }

        /// What was pressed before comes first.
        fn land(&mut self, now: f64) {
            for _ in 0..std::mem::take(&mut self.queue).len() {
                self.one_on(now);
            }
        }

        fn escape(&mut self, now: f64) {
            self.escapes += 1;
            self.land(now);
            let to = match self.at {
                At::Aniimo { log, .. } if self.from_overview => At::Overview(log),
                At::Aniimo { log, .. } => At::Cards(log),
                At::Choose { .. } => At::Cards(0),
                At::Overview(log) => At::Cards(log),
                At::Covered(1) | At::Menu => At::World,
                At::Covered(n) => At::Covered(n - 1),
                At::World => At::Menu,
                At::Cards(_) => At::World,
            };
            self.go(to, self.family, now);
        }
    }

    /// Walks through a whole made-up game: what was read, how it ended and when.
    fn walk(g: &mut Game) -> (BTreeMap<i64, Vec<i64>>, End, f64, Walk) {
        let (mut w, mut read, mut now) = (Walk::new(0.0), BTreeMap::new(), 0.0);
        loop {
            g.catch_up(now);
            let step = w.step(&g.view(now), now);
            if let Some((form, looks)) = step.read {
                assert_ne!(read.insert(form, looks.clone()), Some(looks), "{form} was read twice");
            }
            match step.act {
                Act::Wait => {}
                Act::Click(s) => {
                    g.click(s, now);
                    now += 0.2;
                }
                Act::Right => g.right(now),
                Act::Left => g.left(now),
                Act::Shortcut => g.shortcut(now),
                Act::Escape => g.escape(now),
                Act::End(e) => return (read, e, now, w),
            }
            now += if g.stall > 0.0 { 0.012 + 0.011 * ((now * 7919.0) % 2.0) } else { 0.025 };
        }
    }

    /// A game that stands still while it loads: quicker with two presses under way, and every list is read all the same.
    #[test]
    fn two_presses_under_way_lose_nothing() {
        let played = |seed: u64, stall: f64, dull: bool, two: bool| {
            let mut g = Game::new(seed);
            (g.open, g.drops, g.closes, g.family, g.arrow) = ([true; LOGS], 0, false, false, true);
            (g.blank, g.stale, g.jumps, g.shy, g.leaves, g.comes, g.button, g.gap) = (0.0, 0.0, 0, None, 0.3, 0.6, true, 0);
            (g.stall, g.dull) = (stall, dull);
            for (l, n) in [195i64, 102, 20, 9].into_iter().enumerate() {
                g.caught[l] = (0..n).map(|i| 1000 * (l as i64 + 1) + i).collect();
            }
            g.looks = g.caught.iter().flatten().map(|f| (*f, if (f * seed as i64) % 3 == 0 { vec![f % 12 + 1] } else { vec![] })).collect();
            g.at = At::Cards(0);
            g.old = (g.at, false, 0.0, 0.0);
            let all = g.looks.clone();
            let (mut w, mut read, mut now) = (Walk::new(0.0), BTreeMap::new(), 0.0);
            if !two {
                w.skipped = SKIPPED;
            }
            loop {
                g.catch_up(now);
                let step = w.step(&g.view(now), now);
                if let Some((form, looks)) = step.read {
                    read.insert(form, looks);
                }
                match step.act {
                    Act::Wait => {}
                    Act::Click(s) => {
                        g.click(s, now);
                        now += 0.1;
                    }
                    Act::Right => g.right(now),
                    Act::Left => g.left(now),
                    Act::Shortcut => g.shortcut(now),
                    Act::Escape => g.escape(now),
                    Act::End(e) => {
                        assert_eq!(e, End::Done, "{seed}");
                        break;
                    }
                }
                now += 0.014 + 0.016 * ((now * 7919.0 + seed as f64 * 0.37) % 1.0);
            }
            assert!(read == all && w.unread.is_empty(), "{seed}, {stall}, {dull}: {} of {} read", read.iter().filter(|r| all.get(r.0) == Some(r.1)).count(), all.len());
            (now, w.skipped, w.pairs)
        };
        for (stall, dull) in [(0.06, false), (0.08, false), (0.15, false), (0.3, false), (0.02, false), (0.07, true)] {
            let (mut one, mut two, mut skipped, mut pairs) = (0.0, 0.0, 0, 0);
            for seed in 1..=20 {
                one += played(seed, stall, dull, false).0 / 20.0;
                let (took, s, p) = played(seed, stall, dull, true);
                (two, skipped, pairs) = (two + took / 20.0, skipped + s, pairs + p);
            }
            println!("the game stands still for {stall}{}: {one:.1} s one by one, {two:.1} s with two ({} of 326 steps), {:.2} skipped", if dull { ", hearing nothing" } else { "" }, pairs / 20, skipped as f64 / 20.0);
            assert!(two < one + 1.0, "{stall}: {two} instead of {one}");
        }
    }

    #[test]
    fn every_caught_form_is_read_from_wherever_it_starts() {
        for seed in 1..=if cfg!(debug_assertions) { 2000 } else { 12000 } {
            let mut g = Game::new(seed);
            let (read, end, took, w) = walk(&mut g);
            assert_eq!(end, End::Done, "game {seed}");
            let all: BTreeMap<i64, Vec<i64>> = (0..LOGS).filter(|&l| g.open[l]).flat_map(|l| g.caught[l].iter().map(|f| (*f, g.looks[f].clone()))).collect();
            // (where no click is lost and nothing is gone back for, each Aniilog is opened once)
            if g.drops == 0 && g.jumps == 0 && g.shy.is_none() && g.button && !g.closes && g.arrow {
                let logs = (0..LOGS).filter(|&l| g.open[l] && !g.caught[l].is_empty()).count();
                assert_eq!(g.opens, logs, "game {seed}: how often an Aniimo's page was opened");
            }
            let wrong: Vec<i64> = all.keys().chain(read.keys()).filter(|f| read.get(f) != all.get(f)).copied().collect();
            assert!(wrong.is_empty(), "game {seed}: {wrong:?} of {:?}, open {:?}", g.caught.each_ref().map(|c| c.len()), g.open);
            assert!(!g.family && w.unread.is_empty() && w.past() == all.len(), "game {seed}");
            // (seven pages for each Aniilog, up to three seconds each, and once more where something was gone back for)
            assert!(took < 260.0 + all.len() as f64, "game {seed}: {took} s for {} forms", all.len());
        }
    }

    #[test]
    fn all_326_forms_take_little_more_than_a_minute() {
        let mut g = Game::new(1);
        (g.open, g.drops, g.closes, g.family, g.arrow) = ([true; LOGS], 0, false, false, true);
        (g.blank, g.stale, g.jumps, g.shy, g.leaves, g.comes) = (0.03, 0.0, 0, None, 0.3, 0.6);
        for (l, n) in [195i64, 102, 20, 9].into_iter().enumerate() {
            g.caught[l] = (0..n).map(|i| 1000 * (l as i64 + 1) + i).collect();
        }
        g.looks = g.caught.iter().flatten().map(|f| (*f, if f % 3 == 0 { vec![f % 12 + 1] } else { vec![] })).collect();
        let i = 194;
        g.at = At::Aniimo { log: 0, i, top: g.top(0, i), tab: 0, list: true };
        g.old = (g.at, false, 0.0, 0.0);
        let (read, end, took, _) = walk(&mut g);
        assert_eq!((read.len(), end), (326, End::Done));
        println!("326 forms in {took:.0} s, {} clicks", g.clicks);
        assert!(took < 80.0, "{took} s");
    }

    #[test]
    fn what_cannot_be_read_is_left_out_and_said() {
        let mut g = Game::new(3);
        (g.open, g.drops) = ([true; LOGS], 0);
        g.caught[0] = (1000..1020).collect();
        for f in 1000..1020 {
            g.looks.insert(f, vec![1]);
        }
        g.at = At::Cards(0);
        g.old = (g.at, g.family, 0.0, 0.0);
        (g.unknown, g.unreadable) = (Some(1004), Some(1009));
        let (read, end, _, w) = walk(&mut g);
        assert_eq!(end, End::Done);
        assert!(!read.contains_key(&1004) && !read.contains_key(&1009) && read.contains_key(&1005) && read.contains_key(&1010) && read.contains_key(&1019));
        assert_eq!(w.unread.into_iter().collect::<Vec<_>>(), [1009]);
    }

    #[test]
    fn it_gives_up_when_the_menu_never_comes() {
        let mut g = Game::new(5);
        (g.at, g.opens_at) = (At::Covered(99), 1e9);
        let (read, end, took, _) = walk(&mut g);
        assert_eq!((read.len(), end, g.clicks, g.escapes, g.shortcuts), (0, End::Lost, 0, 3, 4));
        assert!((17.0..24.0).contains(&took), "{took}");
        // more pages over each other than it closes
        let mut g = Game::new(5);
        g.at = At::Covered(6);
        g.old = (g.at, g.family, 0.0, 0.0);
        let (read, end, ..) = walk(&mut g);
        assert_eq!((read.len(), end, g.clicks, g.escapes), (0, End::Lost, 0, 3));
    }

    #[test]
    fn from_the_world_the_key_opens_it_and_where_it_does_nothing_the_menu_does() {
        for usual_key in [true, false] {
            let mut g = Game::new(12);
            (g.at, g.usual_key) = (At::World, usual_key);
            g.old = (g.at, g.family, 0.0, 0.0);
            assert_eq!(walk(&mut g).1, End::Done);
            assert!((1..=2).contains(&g.shortcuts), "{usual_key}: {}", g.shortcuts);
        }
    }

    #[test]
    fn a_menu_that_is_open_is_used_at_once() {
        for seed in 1..40 {
            let mut g = Game::new(seed);
            g.at = At::Menu;
            g.old = (g.at, g.family, 0.0, 0.0);
            let mut w = Walk::new(0.0);
            let mut now = 0.0;
            let first = loop {
                match w.step(&g.view(now), now).act {
                    Act::Wait => now += 0.1,
                    a => break a,
                }
            };
            assert_eq!(first, Act::Click(pages::MENU_ANIILOG));
            assert!(now < 1.0, "{now}");
        }
    }

    #[test]
    fn it_finds_back_when_something_comes_between() {
        let mut g = Game::new(8);
        g.caught[0] = (1000..1030).collect();
        g.looks.extend((1000..1030).map(|f| (f, vec![])));
        g.at = At::Aniimo { log: 0, i: 12, top: 9, tab: 0, list: true };
        g.old = (g.at, false, 0.0, 0.0);
        let mut w = Walk::new(0.0);
        let mut now = 0.0;
        while now < 5.0 {
            match w.step(&g.view(now), now).act {
                Act::Click(s) => {
                    g.click(s, now);
                    now += 0.2;
                }
                Act::Right => g.right(now),
                _ => {}
            }
            now += 0.1;
        }
        g.at = At::Covered(2);
        g.old = (g.at, false, 0.0, 0.0);
        let end = loop {
            match w.step(&g.view(now), now).act {
                Act::Right => g.right(now),
                Act::Left => g.left(now),
                Act::Shortcut => g.shortcut(now),
                Act::Escape => g.escape(now),
                Act::End(e) => break e,
                Act::Click(s) => {
                    g.click(s, now);
                    now += 0.2;
                }
                Act::Wait => {}
            }
            now += 0.1;
        };
        assert_eq!((end, w.past()), (End::Done, g.caught.iter().zip(g.open).filter(|c| c.1).map(|c| c.0.len()).sum()));
    }
}
