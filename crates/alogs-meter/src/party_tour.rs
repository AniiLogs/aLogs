//! "Go through my Battle Parties" (My Aniimo): the walk of party_walk.rs in the running game. The player asks for it in the app
//! and switches to the game; the meter takes the mouse once it rests, opens each party, clicks each Aniimo on the panel's
//! first two tabs, and leaves the reading to the readers of the Aniimo page (aniimo_page.rs, battle_parties.rs), which go by
//! portrait and CP and keep only what is certain. What was read goes to the player's account as it does when they click
//! through the pages themselves.
//!
//! It stops at once when the mouse is moved, another window comes to the front or a fight begins.

use crate::aniimo_page::page_of;
use crate::battle_parties::{self as bp, Party, Place, SLOTS};
use crate::edges::Edge::Left;
use crate::meter::{Frames, Meter, Out};
use crate::party_walk::{Act, Card, End, Kind, LIST, Read, Row, Up, View, Walk};
use alogs_capture::win;
use alogs_pil::Image;
use alogs_pyval::Value;
use alogs_reader::aniilog_pages::{self as pages, Spot};
use alogs_reader::aniimo_page::{self as page, PARTY, Page, Tab};
use alogs_reader::bar::px;
use serde_json::{Value as J, json};
use std::collections::{BTreeMap, BTreeSet};

/// The app's button: `{ "request": <when it was pressed>, "uid": … }`; the file taken away again is "Cancel".
const REQUEST_FILE: &str = "party_walk.json";
/// How it stands, for the app's page: `{ "uid", "state": waiting | running | done | stopped, "why", "past", "parties", "at" }`.
const STATE_FILE: &str = "party_walk_state.json";
/// The game's key for the Aniimo page, unless the player changed it: P.
const ANIIMO_KEY: u16 = 0x50;
/// So long the player has to go to the game after pressing the app's button.
const COME_S: f64 = 180.0;
/// The pointer has to rest this long before aLogs takes it, and counts as moved by the player this far (px) from where aLogs
/// left it.
const REST_S: f64 = 0.8;
/// The log gets this much of a walk's steps at most.
const STEPS_MAX: usize = 6000;
const MOVED_PX: i32 = 12;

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

struct Running {
    since: f64,
    walk: Option<Walk>,
    /// Where aLogs left the pointer on the screen, and since when it stands where it is.
    rest: Option<(i32, i32)>,
    pointer: ((i32, i32), f64),
    next: f64,
    /// The game takes the mouse (it was moved for that once).
    mouse: bool,
    told: usize,
    /// Which Aniimo the walk's numbers stand for: the game's name of it with its form, its level and CP.
    who: Vec<(String, i64, i64)>,
    /// What the cards say but for their names, by their numbers (battle_parties.rs).
    cards: BTreeMap<usize, Option<Party>>,
    /// The parties all of whose Aniimo were read, and for how many cards and Aniimo that was worked out.
    known: ((usize, usize), BTreeSet<usize>),
    /// Where the list's cards stood at the look before: they count once they stand still.
    tops: Vec<f64>,
    /// Its steps with their times, for the log.
    steps: String,
    /// The four seen last, and those of each party that was open.
    four: Option<Four>,
    opened: BTreeMap<usize, Four>,
}

impl Running {
    fn number(&mut self, who: (String, i64, i64)) -> usize {
        self.who.iter().position(|w| *w == who).unwrap_or_else(|| {
            self.who.push(who);
            self.who.len() - 1
        })
    }

    /// The parties whose cards say that all in them were read already: one choice alone of the Aniimo read by now has their
    /// portraits and together the CP they say.
    fn known(&mut self) -> BTreeSet<usize> {
        let Some(walk) = &self.walk else { return BTreeSet::new() };
        let read: Vec<(&str, i64)> = walk.aniimo().filter_map(|i| self.who.get(i)).map(|w| (w.0.as_str(), w.2)).collect();
        let size = (self.cards.len(), read.len());
        if self.known.0 != size {
            let all = self.cards.iter().filter(|(_, c)| c.as_ref().is_some_and(|c| bp::add_cps(&mut [vec![c.clone()]], &read)));
            self.known = (size, all.map(|c| *c.0).collect());
        }
        self.known.1.clone()
    }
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
            return;
        }
        self.tour.asked = request;
        if self.uid.as_deref() != Some(uid) || !self.reads_teams() {
            self.tour_end(out, "off", now);
        } else if !(-5.0..COME_S).contains(&(now - request)) {
            let _ = std::fs::remove_file(&path); // (from before the meter started)
        } else {
            log::info!(target: "meter", "Battle Party walk: asked for, waiting for the game");
            self.tour.run = Some(Running { since: now, walk: None, rest: None, pointer: (win::pointer(), now), next: 0.0, mouse: false, told: 0, who: vec![], cards: BTreeMap::new(),
                known: ((0, 0), BTreeSet::new()), tops: vec![], steps: String::new(), four: None, opened: BTreeMap::new() });
            self.tour_say("waiting", None, now);
        }
    }

    /// How the walk stands, for the app's page.
    fn tour_say(&mut self, state: &str, why: Option<&str>, now: f64) {
        let walk = self.tour.run.as_ref().and_then(|r| r.walk.as_ref());
        let (past, parties) = walk.map_or((0, 0), |w| (w.aniimo().count(), w.parties()));
        let said = json!({ "uid": self.uid, "state": state, "why": why, "past": past, "parties": parties, "at": now as i64 });
        if let Err(e) = alogs_protocol::settings::write_whole(&self.env.data.join(STATE_FILE), &said.to_string()) {
            log::info!(target: "meter", "Battle Party walk: how it stands wasn't written ({e})");
        }
    }

    pub fn tour_end(&mut self, out: &mut dyn Out, why: &'static str, now: f64) {
        let done = why == "done";
        self.tour_say(if done { "done" } else { "stopped" }, (!done).then_some(why), now);
        let _ = std::fs::remove_file(self.env.data.join(REQUEST_FILE));
        let Some(run) = self.tour.run.take() else { return };
        let Some(walk) = &run.walk else { return };
        // (the cards' names are read now; then each party gets its four's CP)
        self.parties.opened = run.opened;
        let (past, home) = (walk.aniimo().count(), walk.at_home());
        log::info!(target: "meter", "Battle Party walk: {why}, {past} Aniimo of {} parties gone through in {:.0} s, {} parties opened, {} Aniimo read in part, {} places not clear, the party from before {}",
            walk.parties(), now - run.since, walk.openings, walk.partly(), walk.unclear, if home { "in use" } else { "not in use" });
        log::info!(target: "meter", "Battle Party walk, its steps (s):{}", run.steps);
        let t = alogs_i18n::t;
        let n = past.to_string();
        let (head, detail) = match why {
            "done" => (t("overlay.tour.done.head"), alogs_i18n::tf("overlay.tour.done.detail", &[("n", &n)])),
            "lost" => (t("overlay.tour.lost.head"), t("overlay.tour.lost.detail")),
            "moved" => (t("overlay.tour.stopped.head"), t("overlay.walk.stopped.moved")),
            _ => (t("overlay.tour.stopped.head"), t("overlay.walk.stopped.detail")),
        };
        let detail = if home { detail } else { t("overlay.tour.other_party") };
        out.out("toast", Value::List(vec![Value::Str(head), Value::Str(detail), Value::Str(if done && home { "#9be27a" } else { "#f0c674" }.into())]));
    }

    /// Everything the walk goes by, out of one picture of the game; what the panel says is read and kept on the way.
    fn tour_view(&mut self, im: &Image, p: &Page, now: f64) -> View {
        let (w, h) = (im.width as f64, im.height as f64);
        let u = w.min(h * 16.0 / 9.0);
        let left = Left.x(w, u);
        let mut v = View { up: Up::Nothing, read: Read::Nothing, known: self.tour.run.as_mut().map(Running::known).unwrap_or_default() };
        v.up = match part(im, p) {
            Some(0) if bp::list_open(im, u, left, h) => Up::List(self.tour_cards(im, u, left, h, now)),
            Some(0) => return self.tour_party(im, p, v, now),
            Some(_) => Up::Elsewhere,
            None if pages::kind(im, p) == Some(pages::Kind::Menu) => Up::Menu,
            None => Up::Nothing,
        };
        v
    }

    fn tour_cards(&mut self, im: &Image, u: f64, left: f64, h: f64, now: f64) -> Vec<Card> {
        let cards = bp::cards(im, u, left, h).unwrap_or_default();
        let (tops, k) = (cards.iter().map(|c| c.0).collect::<Vec<_>>(), u / 3840.0);
        if cards.is_empty() || self.tour.run.as_mut().is_none_or(|r| std::mem::replace(&mut r.tops, tops.clone()) != tops) {
            return vec![];
        }
        let seen = self.cards_seen(im, now, u, left, h).to_vec();
        let card = |c: (f64, f64)| {
            let kind = match bp::has_party(im, c, u, left)? {
                true => Kind::Party(seen.iter().find(|s| s.1 == c.0)?.0),
                false => Kind::Empty,
            };
            Some(Card { kind, top: c.0 / k, open: bp::is_open(im, c, u, left), in_use: bp::in_use(im, c, u, left) })
        };
        cards.into_iter().filter_map(card).collect()
    }

    fn tour_party(&mut self, im: &Image, p: &Page, mut v: View, now: f64) -> View {
        let (column, at) = p.part(im, p.left, PARTY);
        let seen = self.name_reader().map(|r| page::rows(&column, &at, r)).unwrap_or_default();
        let (mut rows, mut four) = ([Row::default(); SLOTS], vec![]);
        for (i, r) in seen.iter().enumerate().take(SLOTS) {
            let who = r.cp.zip(r.level).and_then(|(cp, level)| Some((self.page_face(u8::from(r.chosen), &column, &r.portrait)?, level, cp)));
            four.push((who.as_ref().map_or(Place::Empty, |w| Place::Known(w.0.clone())), r.cp));
            let number = who.and_then(|w| self.tour.run.as_mut().map(|run| run.number(w)));
            rows[i] = Row { there: r.cp.is_some(), who: number, chosen: r.chosen };
        }
        if let Some(run) = &mut self.tour.run
            && rows.iter().any(|r| r.there) && rows.iter().all(|r| r.there == r.who.is_some())
        {
            run.four = Some(four);
        }
        let tab = page::tab(im, p);
        if let Some(told) = tab.and_then(|t| self.panel_read(im, p, t, now))
            && rows[told.row].chosen && let Some(run) = &self.tour.run
            && rows[told.row].who.is_some_and(|w| run.who[w].0 == told.aniimo && run.who[w].2 == told.cp)
        {
            v.read = if told.all { Read::All } else { Read::Some };
        }
        v.up = Up::Party { rows, tab: tab.map(|t| usize::from(t == Tab::Skills)) };
        v
    }

    /// On every look while the walk is on. True: the look was its own.
    pub fn tour_walk(&mut self, frames: &mut dyn Frames, out: &mut dyn Out, im: &Image, now: f64) -> bool {
        let Some(run) = &mut self.tour.run else { return false };
        let front = self.hwnd.is_some_and(win::is_foreground);
        if run.walk.is_none() {
            if now - run.since > COME_S {
                self.tour_end(out, "not_there", now);
                return false;
            }
            let at = win::pointer();
            if !front || at != run.pointer.0 {
                run.pointer = (at, now);
            }
            let rested = now - run.pointer.1 >= REST_S;
            // never in the middle of a run, nor while the Aniilogs are gone through
            let run_on = self.types.walking() || self.place(now).is_some_and(|p| p != "world") || self.auto_active() || self.sim.tour.is_some() || self.sim.ctl.is_some();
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
            out.out("toast", Value::List(vec![Value::Str(t("overlay.tour.head")), Value::Str(t("overlay.walk.detail")), Value::Str("#9be27a".into())]));
            if let Some(uid) = self.uid.clone() {
                self.parties_known(&uid);
                self.builds_known(&uid);
            }
            if let Some(r) = &mut self.tour.run {
                r.walk = Some(Walk::new(now));
            }
            self.tour_say("running", None, now);
            return true;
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
        let v = self.tour_view(im, &p, now);
        let (origin, edge) = (self.origin, |s: Spot| (s.x(&p), s.y(&p)));
        let screen = |s: Spot| {
            let (x, y) = edge(s);
            (origin.0 + x.round() as i32, origin.1 + y.round() as i32)
        };
        let Some(run) = &mut self.tour.run else { return false };
        // the pointer rests where nothing is under it; in the world the game moves it, so it counts only on the pages
        if v.up == Up::Nothing {
            run.rest = None;
        } else if let Some((x, y)) = run.rest {
            let at = win::pointer();
            if (at.0 - x).abs() > MOVED_PX || (at.1 - y).abs() > MOVED_PX {
                self.tour_end(out, "moved", now);
                return false;
            }
        } else {
            let (x, y) = screen(pages::REST);
            if std::mem::replace(&mut run.mouse, true) {
                win::move_to(x, y);
            } else {
                win::wiggle_at(x, y);
                run.next = now + 0.3;
            }
            run.rest = Some((x, y));
            return true;
        }
        let Some(walk) = &mut run.walk else { return false };
        let act = walk.step(&v, now);
        let past = walk.aniimo().count();
        if act != Act::Wait && run.steps.len() < STEPS_MAX {
            let what = if let Act::Wheel(by) = act { format!("Wheel({by})") } else { walk.did() };
            run.steps += &format!(" {:.1} {what},", now - run.since);
        }
        // (opened again, the list says which party it was whose four were seen)
        if let Some(id) = walk.open() {
            match &v.up {
                Up::List(_) => {
                    if let Some(four) = run.four.take() {
                        run.opened.entry(id).or_insert(four);
                    }
                }
                Up::Party { .. } if walk.openings > 0 => {
                    if let Some(four) = &run.four {
                        run.opened.insert(id, four.clone());
                    }
                }
                _ => {}
            }
        }
        match act {
            // meanwhile, what the next card says
            Act::Wait => {
                let next = if let Up::List(cards) = &v.up {
                    cards.iter().find_map(|c| if let Kind::Party(id) = c.kind { Some(id).filter(|id| !run.cards.contains_key(id)) } else { None })
                } else {
                    None
                };
                if let Some(id) = next {
                    let card = self.card_four(id);
                    if let Some(run) = &mut self.tour.run {
                        run.cards.insert(id, card);
                    }
                }
            }
            Act::Click(s) => {
                let (x, y) = screen(s);
                win::click_at(x, y, false);
            }
            Act::Wheel(by) => {
                let (x, y) = screen(LIST);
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
        if act != Act::Wait
            && let Some(walk) = self.tour.run.as_mut().and_then(|r| r.walk.as_mut())
        {
            walk.made(self.env.now());
        }
        if let Some(r) = &mut self.tour.run
            && past > r.told
        {
            r.told = past;
            self.tour_say("running", None, now);
        }
        true
    }
}
