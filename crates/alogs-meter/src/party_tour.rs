//! "Go through my Battle Parties" (My Aniimo): the walk of party_walk.rs in the running game. The player asks for it in the app
//! and switches to the game; the meter takes the mouse once it rests, opens each party and clicks each Aniimo on the panel's
//! first two tabs. What the panel says goes the way of the Aniimo page's own readers (aniimo_page.rs, battle_parties.rs): by
//! portrait and CP, never by a name, only what two looks agree on, and to the player's account as when they click through the
//! pages themselves.
//!
//! "Update" opens only the parties whose cards say something new: another Aniimo, or another CP.
//!
//! It stops at once when the mouse is moved, another window comes to the front or a fight begins.

use crate::aniimo_page::{Build, page_of};
use crate::battle_parties::{self as bp, Party, Place, SLOTS};
use crate::edges::Edge::Left;
use crate::lists::GO_ON_S;
use crate::meter::{Frames, Meter, Out};
use crate::party_walk::{Act, Card, End, Kind, LIST, Read, Row, Stand, Up, View, Walk};
use crate::way_in::{self, Do, To, Veil, WayIn};
use alogs_capture::win;
use alogs_pil::Image;
use alogs_pyval::Value;
use alogs_reader::aniilog_pages::{self as pages, Spot};
use alogs_reader::aniimo_page::{self as page, PANEL, PARTY, Page, Skills, Stats, Tab};
use alogs_reader::bar::px;
use serde_json::{Value as J, json};
use std::collections::{BTreeMap, BTreeSet};

/// The app's button: `{ "request": <when it was pressed>, "uid": …, "update": bool }`; the file taken away again is "Cancel".
const REQUEST_FILE: &str = "party_walk.json";
/// How it stands, for the app's page: `{ "uid", "state": waiting | running | done | stopped, "why", "update", "past", "parties", "home", "at" }`
/// (`home`: the party from before is in use).
const STATE_FILE: &str = "party_walk_state.json";
/// The game's key for the Aniimo page, unless the player changed it: P.
const ANIIMO_KEY: u16 = 0x50;
/// So long the player has to go to the game after pressing the app's button.
const COME_S: f64 = 180.0;
/// The pointer has to rest this long before aLogs takes it, and counts as moved by the player this far (px) from where aLogs
/// left it.
const REST_S: f64 = 0.8;
const MOVED_PX: i32 = 12;
/// The log gets this much of a walk's steps at most.
const STEPS_MAX: usize = 6000;
/// A quick click: the pointer is on its place this long before (it mostly waits there already), the button is down this long, and
/// the pointer stays this long after: a game that draws 30 pictures a second sees each of them.
const HOVER_S: f64 = 0.04;
const PRESS_MS: u64 = 25;
const STAYS_S: f64 = 0.036;
/// So often a card is looked at whose pictures aren't all there yet.
const CARD_LOOKS: usize = 4;
/// A click made once more, after the first one did nothing: the pointer moves a little and stays this long before.
const SLOW_S: f64 = 0.06;
/// Two looks at the same picture: the game showed it at the same time, but for so much. Another one is waited for so long. Not every
/// PC says when that was: there it is the same one where all of these points are the same, and that is waited out only so long.
const SAME_S: f64 = 0.004;
const OTHER_S: f64 = 0.4;
const POINTS: (usize, usize) = (48, 27);
const ALIKE_S: f64 = 0.12;
/// The panel can still show the Aniimo before for a moment: where it says just what it said of that one, it counts only once this
/// one is marked at the left, so long after the click; and the same held item so long after it.
const MARKED_S: f64 = 0.3;
const ITEM_S: f64 = 0.25;

/// The page's three parts at the top right, each where nothing is written on it: "Combat", "Explore", "Aniimo Warehouse".
const PARTS: [[(f64, f64); 2]; 3] = [[(2660.0, 122.0), (2700.0, 100.0)], [(2830.0, 122.0), (3130.0, 122.0)], [(3262.0, 122.0), (3672.0, 122.0)]];

/// Which of the Aniimo page's three parts is open: its sign is dark, the others are light. None: another page.
pub fn part(im: &Image, p: &Page) -> Option<usize> {
    let dot = |(x, y): (f64, f64)| px(im, (p.right + x * p.k) as i64, (p.top + y * p.k) as i64);
    let light = |c: [u8; 3]| c.iter().map(|&v| i32::from(v)).sum::<i32>() / 3;
    // (the dark one is a little blue)
    let dark = |c: [u8; 3]| light(c) < 90 && (8..40).contains(&(i32::from(c[2]) - i32::from(c[0])));
    let mut open = None;
    for (i, at) in PARTS.iter().enumerate() {
        let c = at.map(dot);
        if c.iter().all(|&c| dark(c)) {
            if open.replace(i).is_some() {
                return None;
            }
        } else if !c.iter().all(|&c| light(c) >= 130) {
            return None;
        }
    }
    open
}

#[derive(Default)]
pub struct State {
    /// The last request dealt with, and the walk that is on.
    asked: f64,
    run: Option<Running>,
}

/// One of the open party's four, and its CP. (None: an empty place.)
type Four = Vec<(Place, Option<i64>)>;

/// One of the player's Aniimo as the walk meets it: the game's name of it with its form, its CP, and its level once that was read.
#[derive(Clone)]
struct Who {
    aniimo: String,
    cp: i64,
    level: Option<i64>,
}

/// What one of the panel's tabs says.
#[derive(Clone, PartialEq)]
enum Says {
    First(i64, Stats),
    Second(Skills),
}

impl Says {
    fn whole(&self) -> bool {
        match self {
            Says::First(_, f) => f.star.is_some() && f.personality.is_some() && f.potential.is_some() && f.stats.is_some(),
            Says::Second(s) => s.whole(),
        }
    }
}

/// The pointer: where aLogs left it on the screen, since when it is there, and when the button was last let go of.
#[derive(Default)]
pub(crate) struct Hand {
    pub at: Option<(i32, i32)>,
    pub since: f64,
    let_go: f64,
    /// Since when it isn't where it was left, and how often the game has taken it from there.
    off: Option<f64>,
    taken: usize,
}

/// Where the pointer stands while one of the walk's pages is up.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Stands {
    /// Where aLogs left it.
    There,
    /// It wasn't put anywhere yet, or the game has moved it: it is put there again.
    Place,
    /// Elsewhere: the next picture says whether somebody moved it.
    Unsure,
    Moved,
}

/// Somebody moved the mouse only where it isn't in its place for so long. So often the game may take it.
const ELSEWHERE_S: f64 = 0.12;
const TAKEN: usize = 12;

pub(crate) fn near(a: (i32, i32), b: (i32, i32)) -> bool {
    (a.0 - b.0).abs() <= MOVED_PX && (a.1 - b.1).abs() <= MOVED_PX
}

impl Hand {
    /// To this place, but never before the game has seen the last click.
    pub fn to(&mut self, at: (i32, i32)) {
        if self.at == Some(at) {
            return;
        }
        pause(self.let_go + STAYS_S - time());
        win::move_to(at.0, at.1);
        (self.at, self.since, self.off) = (Some(at), time(), None);
    }

    /// Did somebody move the mouse? Going back into the world the game puts the pointer in the middle of its window, and the picture can
    /// still show the page it was on: so what one picture says isn't enough, and the middle is nobody's doing. `between`: no page was up in
    /// the picture before.
    pub fn stands(&mut self, between: bool, middle: (i32, i32), now: f64) -> Stands {
        self.stands_at(win::pointer(), between, middle, now)
    }

    fn stands_at(&mut self, pointer: (i32, i32), between: bool, middle: (i32, i32), now: f64) -> Stands {
        let Some(left) = self.at else { return Stands::Place };
        if near(pointer, left) {
            self.off = None;
            return Stands::There;
        }
        if between {
            return Stands::Place;
        }
        if near(pointer, middle) && self.taken < TAKEN {
            self.taken += 1;
            return Stands::Place;
        }
        if now - *self.off.get_or_insert(now) < ELSEWHERE_S { Stands::Unsure } else { Stands::Moved }
    }

    /// false: not made, because somebody moved the mouse meanwhile, or the game isn't in front any more.
    pub fn click(&mut self, at: (i32, i32), slow: bool, game: usize) -> bool {
        self.to(at);
        if slow {
            win::wiggle_at(at.0, at.1);
            self.since = time();
        }
        pause(self.since + if slow { SLOW_S } else { HOVER_S } - time());
        if !near(win::pointer(), at) || !win::is_foreground(game) {
            return false;
        }
        win::press_here(if slow { 2 * PRESS_MS } else { PRESS_MS });
        self.let_go = time();
        true
    }
}

/// The time as the meter's looks have it, but right now.
pub(crate) fn time() -> f64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0.0, |d| d.as_secs_f64())
}

fn pause(s: f64) {
    if s > 0.0 {
        std::thread::sleep(std::time::Duration::from_secs_f64(s.min(1.0)));
    }
}

/// A picture of the game: when it was shown, where that is known, a few points of it, and since when it is looked at.
struct Shown {
    at: Option<f64>,
    points: Vec<[u8; 3]>,
    since: f64,
}

impl Shown {
    fn of(im: &Image, at: Option<f64>, now: f64) -> Shown {
        let place = |i: usize, n: usize, size: usize| ((2 * i + 1) * size / (2 * n)) as i64;
        let points = (0..POINTS.1).flat_map(|y| (0..POINTS.0).map(move |x| (x, y))).map(|(x, y)| px(im, place(x, POINTS.0, im.width), place(y, POINTS.1, im.height))).collect();
        Shown { at, points, since: now }
    }

    /// Is this the same one again? And is another one still waited for?
    fn again(&self, now: &Shown) -> (bool, bool) {
        let time = self.at.zip(now.at).is_some_and(|(a, b)| (a - b).abs() < SAME_S);
        let same = time || self.points == now.points;
        (same, same && now.since - self.since < if time { OTHER_S } else { ALIKE_S })
    }
}

struct Running {
    since: f64,
    /// Only what changed: the Aniimo known whole from before, by name and CP.
    update: bool,
    stored: BTreeSet<(String, i64)>,
    walk: Option<Walk>,
    hand: Hand,
    /// Where the player's pointer was, and since when it stands there.
    pointer: ((i32, i32), f64),
    next: f64,
    /// The game takes the mouse (it was moved for that once).
    mouse: bool,
    told: usize,
    /// Which Aniimo the walk's numbers stand for.
    who: Vec<Who>,
    /// What the cards say but for their names, by their numbers (battle_parties.rs), and how often one was looked at whose pictures
    /// weren't all there yet.
    cards: BTreeMap<usize, Option<Party>>,
    looks: BTreeMap<usize, usize>,
    /// The parties all of whose Aniimo were read, with their fours, and for how many cards and Aniimo that was worked out.
    known: ((usize, usize), BTreeMap<usize, Four>),
    /// Whether the list's cards stand still; and the picture looked at last.
    stand: Stand,
    shown: Option<Shown>,
    /// On its way to its first page; then the black that page comes out of lies over it still.
    way_in: Option<WayIn>,
    veil: Veil,
    /// Its steps with their times, for the log.
    steps: String,
    /// Who stands where in the open party, once that is clear; the four as they go to the party's entry; and those of each party
    /// that was open.
    rows: Option<[Row; SLOTS]>,
    four: Option<Four>,
    opened: BTreeMap<usize, Four>,
    /// What the panel said at the look before and of whom, what each tab said of the Aniimo before this one, and a second tab
    /// that was read before the level was known.
    says: Option<(usize, Says)>,
    before: [Option<(usize, Says)>; 2],
    later: BTreeMap<usize, Skills>,
}

impl Meter {
    /// The middle of the game's window on the screen: there the game keeps the pointer while its world is up.
    pub fn middle(&self) -> (i32, i32) {
        (self.origin.0 + self.frame_size.0 as i32 / 2, self.origin.1 + self.frame_size.1 as i32 / 2)
    }
}

impl Running {
    fn new(now: f64, update: bool) -> Running {
        Running { since: now, update, stored: BTreeSet::new(), walk: None, hand: Hand::default(), pointer: (win::pointer(), now), next: 0.0, mouse: false, told: 0, who: vec![], cards: BTreeMap::new(), looks: BTreeMap::new(),
            known: ((0, 0), BTreeMap::new()), stand: Stand::default(), shown: None, way_in: None, veil: Veil::default(), steps: String::new(), rows: None, four: None, opened: BTreeMap::new(), says: None, before: [None, None], later: BTreeMap::new() }
    }

    fn number(&mut self, aniimo: &str, cp: i64, level: Option<i64>) -> usize {
        if let Some(i) = self.who.iter().position(|w| w.cp == cp && w.aniimo == aniimo) {
            self.who[i].level = self.who[i].level.or(level);
            return i;
        }
        self.who.push(Who { aniimo: aniimo.to_string(), cp, level });
        let i = self.who.len() - 1;
        if let Some(walk) = self.walk.as_mut().filter(|_| self.stored.contains(&(aniimo.to_string(), cp))) {
            walk.has(i);
        }
        i
    }

    /// The parties whose cards say that all in them are known already: one choice alone of those Aniimo has their portraits and
    /// together the CP they say.
    fn known(&mut self) -> BTreeSet<usize> {
        let Some(walk) = &self.walk else { return BTreeSet::new() };
        let mut read: Vec<(&str, i64)> = walk.aniimo().filter_map(|i| self.who.get(i)).map(|w| (w.aniimo.as_str(), w.cp)).collect();
        read.extend(self.stored.iter().map(|s| (s.0.as_str(), s.1)));
        read.sort_unstable();
        read.dedup();
        let size = (self.cards.len(), read.len());
        if self.known.0 != size {
            let four = |c: &Party| {
                let mut one = [vec![c.clone()]];
                let p = bp::add_cps(&mut one, &read).then(|| one[0].remove(0))?;
                Some(p.places.into_iter().zip(p.cp?).collect::<Four>())
            };
            self.known = (size, self.cards.iter().filter_map(|(i, c)| Some((*i, four(c.as_ref()?)?))).collect());
        }
        self.known.1.keys().copied().collect()
    }
}

/// The parties in sight whose cards weren't looked at yet (the one that is open was gone through: it needs no look).
fn unread<'a>(cards: &'a [Card], run: &'a Running) -> impl Iterator<Item = usize> + 'a {
    cards.iter().filter(|c| !c.open).filter_map(|c| if let Kind::Party(id) = c.kind { Some(id) } else { None }).filter(|id| !run.cards.contains_key(id))
}

impl State {
    pub fn walking(&self) -> bool {
        self.run.as_ref().is_some_and(|r| r.walk.is_some())
    }

    /// A walk is asked for, or on.
    pub fn asked(&self) -> bool {
        self.run.is_some()
    }
}

impl Meter {
    /// Once a second: the app's button.
    pub fn tour_tick(&mut self, out: &mut dyn Out, now: f64) {
        if self.args.replay {
            return;
        }
        let path = self.env.data.join(REQUEST_FILE);
        let asked = std::fs::read_to_string(&path).ok().and_then(|t| serde_json::from_str::<J>(&t).ok());
        let Some((request, uid)) = asked.as_ref().and_then(|a| Some((a["request"].as_f64()?, a["uid"].as_str()?))) else {
            if self.tour.run.is_some() {
                self.tour_end(out, "cancelled", now);
            }
            return;
        };
        if request == self.tour.asked {
            // (without the game's window, or a picture of it, no look is taken that could end it)
            let front = self.hwnd.is_some_and(win::is_foreground);
            let why = match &self.tour.run {
                None => None,
                Some(_) if self.hwnd.is_none() => Some("no_game"),
                Some(_) if !self.reads_teams() => Some("off"),
                Some(r) if r.walk.is_some() => (!front).then_some("away"),
                Some(r) => (now - r.since > COME_S).then_some("not_there"),
            };
            if let Some(why) = why {
                self.tour_end(out, why, now);
            }
            return;
        }
        self.tour.asked = request;
        let update = asked.as_ref().is_some_and(|a| a["update"] == true);
        if !(-5.0..COME_S).contains(&(now - request)) {
            let _ = std::fs::remove_file(&path); // (from before the meter started)
        } else if self.hwnd.is_none() {
            self.tour_end(out, "no_game", now);
        } else if self.uid.as_deref() != Some(uid) || !self.reads_teams() {
            self.tour_end(out, "off", now);
        } else {
            log::info!(target: "meter", "Battle Party walk: asked for{}, waiting for the game", if update { " (only what changed)" } else { "" });
            self.tour.run = Some(Running::new(now, update));
            self.tour_say("waiting", None, now);
        }
    }

    /// How the walk stands, for the app's page.
    fn tour_say(&mut self, state: &str, why: Option<&str>, now: f64) {
        let run = self.tour.run.as_ref();
        let (past, parties, home) = run.and_then(|r| r.walk.as_ref()).map_or((0, 0, true), |w| (w.aniimo().count(), w.parties(), w.at_home()));
        let said = json!({ "uid": self.uid, "state": state, "why": why, "update": run.is_some_and(|r| r.update), "past": past, "parties": parties, "home": home, "at": now as i64 });
        if let Err(e) = alogs_protocol::settings::write_whole(&self.env.data.join(STATE_FILE), &said.to_string()) {
            log::info!(target: "meter", "Battle Party walk: how it stands wasn't written ({e})");
        }
    }

    pub fn tour_end(&mut self, out: &mut dyn Out, why: &'static str, now: f64) {
        // (the page, and its list where that was left open)
        let list = self.tour.run.as_ref().and_then(|r| r.walk.as_ref()).is_some_and(Walk::list_open);
        self.one_ended(why, 1 + usize::from(list));
        let done = why == "done";
        self.tour_say(if done { "done" } else { "stopped" }, (!done).then_some(why), now);
        let _ = std::fs::remove_file(self.env.data.join(REQUEST_FILE));
        let Some(run) = self.tour.run.take() else { return };
        let Some(walk) = &run.walk else { return };
        // (the cards' names are read now; then each party gets its four's CP, the ones that needn't be opened too)
        self.parties.opened = run.known.1;
        self.parties.opened.extend(run.opened);
        let (past, home) = (walk.aniimo().count(), walk.at_home());
        log::info!(target: "meter", "Battle Party walk: {why}, {past} Aniimo of {} parties gone through in {:.0} s, {} parties opened, {} Aniimo read in part, {} places not clear, the party from before {}",
            walk.parties(), now - run.since, walk.openings, walk.partly(), walk.unclear, if home { "in use" } else { "not in use" });
        log::info!(target: "meter", "Battle Party walk, its steps (s):{}", run.steps);
        let t = alogs_i18n::t;
        let n = past.to_string();
        let (head, detail) = match why {
            "done" if run.update && past == 0 => (t("overlay.tour.done.head"), t("overlay.tour.same")),
            "done" => (t("overlay.tour.done.head"), alogs_i18n::tf("overlay.tour.done.detail", &[("n", &n)])),
            "lost" => (t("overlay.tour.lost.head"), t("overlay.tour.lost.detail")),
            "moved" => (t("overlay.tour.stopped.head"), t("overlay.walk.stopped.moved")),
            _ => (t("overlay.tour.stopped.head"), t("overlay.walk.stopped.detail")),
        };
        let detail = if home { detail } else { t("overlay.tour.other_party") };
        out.out("toast", Value::List(vec![Value::Str(head), Value::Str(detail), Value::Str(if done && home { "#9be27a" } else { "#f0c674" }.into())]));
    }

    /// Everything the walk goes by, out of one picture of the game (`at`: when it showed that); what the panel says is read and kept
    /// on the way.
    fn tour_view(&mut self, im: &Image, p: &Page, at: f64, now: f64) -> View {
        let (w, h) = (im.width as f64, im.height as f64);
        let u = w.min(h * 16.0 / 9.0);
        let left = Left.x(w, u);
        let mut v = View { known: self.tour.run.as_mut().map(Running::known).unwrap_or_default(), ..View::default() };
        match part(im, p) {
            Some(0) if bp::list_open(im, u, left, h) => {
                let (cards, end, past) = self.tour_cards(im, (u, left, h), at, now);
                if let Some(run) = &mut self.tour.run {
                    (run.rows, run.says) = (None, None);
                    v.unsure = unread(&cards, run).collect();
                }
                v.up = Up::List { cards, end, past };
            }
            Some(0) => {
                let (rows, tab, read) = self.tour_party(im, p, at, now);
                (v.up, v.read) = (Up::Party { rows, tab }, read);
            }
            Some(_) => v.up = Up::Elsewhere,
            None if pages::kind(im, p) == Some(pages::Kind::Menu) => v.up = Up::Menu,
            None => {}
        }
        if !matches!(v.up, Up::Party { .. }) && let Some(run) = &mut self.tour.run {
            run.rows = None;
        }
        v
    }

    /// The open list's cards, once they stand still, whether no other one comes after them, and whether it is pulled past its top.
    fn tour_cards(&mut self, im: &Image, (u, left, h): (f64, f64, f64), at: f64, now: f64) -> (Vec<Card>, bool, bool) {
        let nothing = (vec![], false, false);
        let whole = bp::cards(im, u, left, h).unwrap_or_default();
        let k = u / 3840.0;
        let tops: Vec<f64> = whole.iter().map(|c| c.0 / k).collect();
        let Some(run) = &mut self.tour.run else { return nothing };
        if !run.stand.still(&tops, at) {
            return nothing;
        }
        let seen = self.cards_seen(im, now, u, left, h).to_vec();
        let card = |c: &(f64, f64)| {
            let kind = match bp::has_party(im, *c, u, left)? {
                true => Kind::Party(seen.iter().find(|s| s.1 == c.0)?.0),
                false => Kind::Empty,
            };
            Some(Card { kind, top: c.0 / k, open: bp::is_open(im, *c, u, left), in_use: bp::in_use(im, *c, u, left), cut: false })
        };
        let mut cards: Vec<Card> = whole.iter().filter_map(card).collect();
        // (one that isn't clear: the next look)
        if cards.len() != whole.len() {
            return nothing;
        }
        if let Some((top, above)) = bp::open_cut(im, &whole, u, left, h).filter(|_| cards.iter().all(|c| !c.open)) {
            let cut = Card { kind: Kind::Empty, top: top / k, open: true, in_use: false, cut: true };
            cards.insert(if above { 0 } else { cards.len() }, cut);
        }
        (cards, bp::none_after(im, &whole, u, left, h), bp::past_top(im, &whole, u, left, h))
    }

    /// The open party: who stands where, the panel's tab, and what it says of the one that was clicked last.
    fn tour_party(&mut self, im: &Image, p: &Page, at: f64, now: f64) -> ([Row; SLOTS], Option<usize>, Read) {
        let tab = page::tab(im, p);
        let Some(run) = &self.tour.run else { return Default::default() };
        let on = run.walk.as_ref().and_then(Walk::on);
        // (from one Aniimo to the next only the panel changes; who is marked matters only where that stays unclear)
        let (rows, fresh) = match run.rows.filter(|_| on.is_some_and(|o| at - o.1 < MARKED_S)) {
            Some(rows) => (rows, false),
            None => (self.tour_rows(im, p), true),
        };
        let one = on.or_else(|| rows.iter().position(|r| r.chosen).map(|i| (i, at)));
        let read = match (tab, one.filter(|o| at >= o.1)) {
            // (a picture from before the click shows the one before)
            (Some(t), Some((i, since))) if let Some(who) = rows[i].who => self.panel_says(im, p, t, who, at - since, fresh && rows[i].chosen, now),
            _ => Read::Nothing,
        };
        (rows, tab.map(|t| usize::from(t == Tab::Skills)), read)
    }

    /// Who stands where. Where the CPs at the left are together the one the party's card says, they are the card's four; else each
    /// is told by its portrait here.
    fn tour_rows(&mut self, im: &Image, p: &Page) -> [Row; SLOTS] {
        let (column, at) = p.part(im, p.left, PARTY);
        let seen = self.name_reader().map(|r| page::rows(&column, &at, r)).unwrap_or_default();
        let mut rows = [Row::default(); SLOTS];
        if seen.len() != SLOTS {
            return rows;
        }
        let card = self.tour.run.as_ref().and_then(|r| r.cards.get(&r.walk.as_ref()?.open()?)?.clone());
        let card = card.filter(|c| c.total == Some(seen.iter().filter_map(|r| r.cp).sum()) && c.places.iter().zip(&seen).all(|(q, r)| (*q == Place::Empty) == r.cp.is_none()));
        let mut four = vec![];
        for (i, r) in seen.iter().enumerate() {
            let said = card.as_ref().and_then(|c| if let Place::Known(n) = &c.places[i] { n.contains(" · ").then(|| n.clone()) } else { None });
            let name = r.cp.and_then(|_| said.or_else(|| self.page_face(u8::from(r.chosen), &column, &r.portrait)));
            four.push((name.clone().map_or(Place::Empty, Place::Known), r.cp));
            let who = name.zip(r.cp).and_then(|(n, cp)| self.tour.run.as_mut().map(|run| run.number(&n, cp, r.level)));
            rows[i] = Row { there: r.cp.is_some(), who, chosen: r.chosen };
        }
        if let Some(run) = &mut self.tour.run {
            let clear = rows.iter().any(|r| r.there) && rows.iter().all(|r| r.there == r.who.is_some());
            run.rows = clear.then_some(rows);
            if clear {
                run.four = Some(four);
            }
        }
        rows
    }

    /// What the panel's open tab says of this Aniimo, `since` it was clicked. It counts when two looks in a row say the same, and
    /// only when it can't be the one before's: its first tab says the CP, its second one has this kind's own skills.
    #[allow(clippy::too_many_arguments)]
    fn panel_says(&mut self, im: &Image, p: &Page, tab: Tab, who: usize, since: f64, marked: bool, now: f64) -> Read {
        let (panel, at) = p.part(im, p.right, PANEL);
        let Some(one) = self.tour.run.as_ref().map(|r| r.who[who].clone()) else { return Read::Nothing };
        let (Some(r), Some(ic)) = (self.font_reader.as_ref(), self.icons.as_ref()) else { return Read::Nothing };
        let says = match tab {
            Tab::Stats => page::level_and_cp(&panel, &at, r).filter(|(level, cp)| *cp == one.cp && one.level.is_none_or(|l| l == *level)).map(|(level, _)| Says::First(level, page::first_tab(&panel, &at, r, ic))),
            Tab::Skills => ic.kits.get(&one.aniimo).map(|kit| page::second_tab(&panel, &at, r, ic, kit, self.game_lang.code_or_english()))
                .filter(|s| s.ultimate.is_some() || s.skills.iter().any(Option::is_some)).map(Says::Second),
        };
        let t = usize::from(tab == Tab::Skills);
        let Some(run) = &mut self.tour.run else { return Read::Nothing };
        let was = std::mem::replace(&mut run.says, says.clone().map(|s| (who, s)));
        let Some(says) = says.filter(|s| was.is_some_and(|w| w == (who, s.clone()))) else { return Read::Nothing };
        if let Some((_, before)) = run.before[t].as_ref().filter(|b| b.0 != who) {
            let early = match (before, &says) {
                (a, b) if a == b => !marked || since < MARKED_S,
                (Says::Second(a), Says::Second(b)) => (&a.item, a.no_item) == (&b.item, b.no_item) && since < ITEM_S,
                _ => false,
            };
            if early {
                return Read::Nothing;
            }
        }
        let read = if says.whole() { Read::All } else { Read::Some };
        if run.before[t].as_ref().is_some_and(|b| *b == (who, says.clone())) {
            return read; // (kept already)
        }
        run.before[t] = Some((who, says.clone()));
        let build = |level: i64| Build { aniimo: one.aniimo.clone(), at: now as i64, party: true, level, cp: one.cp, ..Build::default() };
        match says {
            Says::First(level, f) => {
                run.who[who].level = Some(level);
                let second = run.later.remove(&who);
                let told = [f.gender.is_some(), f.star.is_some(), f.personality.is_some(), f.potential.is_some(), f.stats.is_some()];
                let new = Build { gender: f.gender, star: f.star, perfect: f.grade.map(|g| g == 4), grade: f.grade, personality: f.personality, potential: f.potential, stats: f.stats, second, ..build(level) };
                self.keep(new, "stats", told.iter().filter(|t| **t).count(), now);
            }
            Says::Second(s) => {
                let told = [s.skills[0].is_some(), s.skills[1].is_some(), s.ultimate.is_some(), s.core_up.is_some(), s.item.is_some() || s.no_item];
                match one.level.or_else(|| self.page.builds.iter().find(|b| b.aniimo == one.aniimo && b.cp == one.cp).map(|b| b.level)) {
                    Some(level) => self.keep(Build { second: Some(s), ..build(level) }, "skills", told.iter().filter(|t| **t).count(), now),
                    None => {
                        if let Some(run) = &mut self.tour.run {
                            run.later.insert(who, s);
                        }
                    }
                }
            }
        }
        read
    }

    /// While the parties are gone through its looks follow at once; the rest of the meter gets its turn every so often.
    pub fn tour_go_on(&mut self, frames: &mut dyn Frames, out: &mut dyn Out) {
        let until = self.env.now() + GO_ON_S;
        frames.set_quick(true);
        while self.tour.walking() && self.env.now() < until && self.walk_look(frames, out, Meter::tour_walk) {}
        frames.set_quick(false);
    }

    /// On every look while the walk is on. True: the look was its own.
    pub fn tour_walk(&mut self, frames: &mut dyn Frames, out: &mut dyn Out, im: &Image, now: f64) -> bool {
        let Some(run) = &mut self.tour.run else { return false };
        let front = self.hwnd.is_some_and(win::is_foreground);
        if run.walk.is_none() {
            return self.tour_start(out, im, front, now);
        }
        let waits = now < run.next;
        if !front {
            self.tour_end(out, "away", now);
            return false;
        }
        if self.fight.is_some() {
            self.tour_end(out, "fight", now);
            return false;
        }
        if waits || self.game_only(frames, "Battle Parties", now) {
            return true;
        }
        let Some(p) = page_of(im) else { return true };
        // (the same picture again says nothing new: what stands still is told by two. Where nothing on the screen moves, no other one
        // comes for a while, and then it does)
        let Some(run) = &mut self.tour.run else { return false };
        let shown = Shown::of(im, frames.frame_time(), now);
        let (same, waits) = run.shown.as_ref().map_or((false, false), |was| was.again(&shown));
        if waits {
            return true;
        }
        let at = shown.at.filter(|_| !same).unwrap_or(now);
        run.shown = Some(shown);
        if let Some(way_in) = &mut run.way_in {
            let act = way_in.look(way_in::sight(im, part(im, &p).is_some()), now);
            if act != Do::Begin {
                if let Some(key) = act.key() {
                    win::press_key(key);
                    run.steps += &format!(" {:.1} to it: Key({key}),", now - run.since);
                }
                return true;
            }
            run.steps += &format!(" (on the way:{})", way_in.told);
            run.way_in = None;
        }
        if run.veil.lies(way_in::light(im), now) {
            return true;
        }
        let v = self.tour_view(im, &p, at, now);
        let origin = self.origin;
        let screen = |s: Spot| (origin.0 + s.x(&p).round() as i32, origin.1 + s.y(&p).round() as i32);
        let middle = self.middle();
        let Some(run) = &mut self.tour.run else { return false };
        // the pointer stays where aLogs left it; in the world the game moves it, so that counts only on the pages
        if v.up == Up::Nothing {
            run.hand.at = None;
        } else {
            match run.hand.stands(false, middle, now) {
                Stands::There => {}
                Stands::Unsure => return true,
                Stands::Moved => {
                    self.tour_end(out, "moved", now);
                    return false;
                }
                Stands::Place => {
                    let at = screen(pages::REST);
                    if !std::mem::replace(&mut run.mouse, true) {
                        win::wiggle_at(at.0, at.1);
                        run.next = now + 0.15;
                    }
                    run.hand.at = None;
                    run.hand.to(at);
                    return true;
                }
            }
        }
        let Some(walk) = &mut run.walk else { return false };
        let before = walk.clone();
        let act = walk.step(&v, at);
        let past = walk.aniimo().count();
        if act != Act::Wait && run.steps.len() < STEPS_MAX {
            let what = if let Act::Wheel(by) = act { format!("Wheel({by})") } else { walk.did() };
            run.steps += &format!(" {:.1} {what},", now - run.since);
        }
        // (opened again, the list says which party it was whose four were seen)
        if let Some(id) = walk.open() {
            match &v.up {
                Up::List { .. } => {
                    if let Some(four) = run.four.take() {
                        run.opened.entry(id).or_insert(four);
                    }
                }
                Up::Party { .. } if walk.openings > 0 && run.rows.is_some() => {
                    if let Some(four) = &run.four {
                        run.opened.insert(id, four.clone());
                    }
                }
                _ => {}
            }
        }
        match act {
            Act::Wait => {
                // the pointer goes on to where the next click will be; and what the next card says is read
                let next = match &v.up {
                    Up::Party { .. } if run.rows.is_some() => {
                        let mut ahead = walk.clone();
                        match ahead.step(&View { read: Read::All, ..v.clone() }, at + 0.1) {
                            Act::Click(s) => Some(screen(s)),
                            _ => None,
                        }
                    }
                    _ => None,
                };
                if let Some(at) = next.filter(|_| time() >= run.hand.let_go + STAYS_S) {
                    run.hand.to(at);
                }
                let card = if let Up::List { cards, .. } = &v.up { unread(cards, run).next() } else { None };
                if let Some(id) = card {
                    let says = self.card_four(id);
                    let clear = says.as_ref().is_some_and(|c| c.total.is_some() && !c.places.contains(&Place::Unknown));
                    if let Some(run) = &mut self.tour.run {
                        let looks = run.looks.entry(id).or_default();
                        *looks += 1;
                        if clear || *looks >= CARD_LOOKS {
                            run.cards.insert(id, says);
                        }
                    }
                }
            }
            Act::Click(s) => {
                let slow = walk.again();
                if !run.hand.click(screen(s), slow, self.hwnd.unwrap_or(0)) {
                    *walk = before; // (that click wasn't made)
                    let away = !self.hwnd.is_some_and(win::is_foreground);
                    self.tour_end(out, if away { "away" } else { "moved" }, now);
                    return false;
                }
            }
            Act::Wheel(by) => {
                let (x, y) = screen(LIST);
                pause(run.hand.let_go + STAYS_S - time());
                win::scroll_at(x, y, by, false);
            }
            Act::Shortcut => win::press_key(ANIIMO_KEY),
            Act::Escape => win::press_key(win::VK_ESCAPE),
            Act::End(e) => {
                self.tour_end(out, match e {
                    End::Done => "done",
                    End::Lost => "lost",
                    End::Stuck => "stuck",
                    End::TimeUp => "time",
                }, now);
                return true;
            }
        }
        if let Some(run) = &mut self.tour.run {
            if let Some(walk) = run.walk.as_mut().filter(|_| act != Act::Wait) {
                walk.made(time());
            }
            if past > run.told {
                run.told = past;
                self.tour_say("running", None, now);
            }
        }
        true
    }

    /// Asked for, and not begun yet: it begins once the game is in front, the mouse rests and nothing else is going on.
    fn tour_start(&mut self, out: &mut dyn Out, im: &Image, front: bool, now: f64) -> bool {
        let Some(run) = &mut self.tour.run else { return false };
        if now - run.since > COME_S {
            self.tour_end(out, "not_there", now);
            return false;
        }
        let at = win::pointer();
        if !front || at != run.pointer.0 {
            run.pointer = (at, now);
        }
        // (right after another one the mouse is still aLogs')
        let follows = self.all.follows(now);
        let rested = follows.is_some() || now - run.pointer.1 >= REST_S;
        // never in the middle of a run, nor while the Aniilogs are gone through
        let run_on = self.types.walking() || self.journal.walking() || self.lists.walking() || self.place(now).is_some_and(|p| p != "world") || self.auto_active() || self.sim.tour.is_some() || self.sim.ctl.is_some();
        if !rested || run_on || self.fight.is_some() || self.egg.hold.is_some() {
            return false;
        }
        self.load_icons();
        self.poll_icons();
        if self.icons_state.as_deref() != Some("ready") || self.icons.as_ref().is_none_or(|i| i.heads.is_empty()) || self.name_reader().is_none() {
            return false;
        }
        if page_of(im).is_none() {
            self.tour_end(out, "window", now); // (higher than 16:9: its places aren't known)
            return false;
        }
        log::info!(target: "meter", "Battle Party walk: begins");
        let t = alogs_i18n::t;
        out.out("toast", Value::List(vec![Value::Str(self.one_of(t("overlay.tour.head"))), Value::Str(t("overlay.walk.detail")), Value::Str("#9be27a".into())]));
        if let Some(uid) = self.uid.clone() {
            self.parties_known(&uid);
            self.builds_known(&uid);
        }
        // (one with something left to read is gone to again)
        let none = vec![];
        let names = self.icons.as_ref().is_some_and(|ic| !ic.kit_names(self.game_lang.code_or_english()).is_empty());
        let known = |b: &&Build| b.told(self.icons.as_ref().and_then(|ic| ic.kits.get(&b.aniimo)).unwrap_or(&none), names);
        let stored = self.page.builds.iter().filter(known).map(|b| (b.aniimo.clone(), b.cp)).collect();
        if let Some(r) = &mut self.tour.run {
            if r.update {
                r.stored = stored;
            }
            (r.walk, r.way_in) = (Some(Walk::new(now)), Some(WayIn::new(To::Key(ANIIMO_KEY, true), follows, now)));
        }
        self.tour_say("running", None, now);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alogs_pil::Mode;

    /// The player's hand ends a walk, the game's own doesn't: back in its world it puts the pointer in the middle of its window.
    #[test]
    fn only_the_player_moves_the_mouse() {
        let (left, middle) = ((3600, 2000), (1920, 1080));
        let mut h = Hand::default();
        assert_eq!(h.stands_at((5, 5), false, middle, 0.0), Stands::Place, "it wasn't put anywhere yet");
        (h.at, h.since) = (Some(left), 1.0);
        assert_eq!(h.stands_at((3604, 1995), false, middle, 1.1), Stands::There);
        // somebody takes the mouse: two pictures have to say so
        assert_eq!(h.stands_at((3000, 1700), false, middle, 2.0), Stands::Unsure);
        assert_eq!(h.stands_at((2900, 1600), false, middle, 2.05), Stands::Unsure);
        assert_eq!(h.stands_at((2900, 1600), false, middle, 2.15), Stands::Moved);
        // (a picture that came too late)
        h.off = None;
        assert_eq!(h.stands_at((2900, 1600), false, middle, 3.0), Stands::Unsure);
        assert_eq!(h.stands_at(left, false, middle, 3.2), Stands::There);
        assert_eq!(h.stands_at((2900, 1600), false, middle, 3.4), Stands::Unsure);
        // the game: out of the world, or in the middle; but it doesn't take it for ever
        h.off = None;
        assert_eq!(h.stands_at((2900, 1600), true, middle, 4.0), Stands::Place);
        for i in 0..TAKEN {
            assert_eq!(h.stands_at((1921, 1078), false, middle, 5.0 + i as f64), Stands::Place);
        }
        assert_eq!(h.stands_at((1921, 1078), false, middle, 60.0), Stands::Unsure);
        assert_eq!(h.stands_at((1921, 1078), false, middle, 61.0), Stands::Moved);
    }

    #[test]
    fn the_same_picture_twice_is_one_look() {
        let mut im = Image::new(Mode::Rgb, 1280, 720, &[0, 0, 0]);
        let look = |im: &Image, at: Option<f64>, now: f64| Shown::of(im, at, now);
        let first = look(&im, Some(10.0), 10.03);
        assert_eq!(first.points.len(), POINTS.0 * POINTS.1);
        // (the time is made of whole milliseconds twice)
        assert_eq!(first.again(&look(&im, Some(10.001), 10.05)), (true, true));
        assert_eq!(first.again(&look(&im, Some(10.0), 10.5)), (true, false), "nothing on the screen moves: it counts again");
        // no word of when it was shown, or a wrong one: the same points
        assert_eq!(first.again(&look(&im, None, 10.05)), (true, true));
        assert_eq!(first.again(&look(&im, Some(10.03), 10.06)), (true, true));
        assert_eq!(first.again(&look(&im, Some(10.03), 10.2)), (true, false));
        // another one
        let (x, y) = (im.width / 2 + im.width / POINTS.0 / 2, im.height / 2);
        let at = (y * im.width + x) * 3;
        im.data[at..at + 3].fill(9);
        assert_eq!(first.again(&look(&im, None, 10.05)), (false, false));
        assert_eq!(first.again(&look(&im, Some(10.025), 10.05)), (false, false));
    }
}
