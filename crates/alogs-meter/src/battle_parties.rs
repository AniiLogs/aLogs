//! The game's list of Battle Parties (Aniimo page, the party's name at the top left): while the player has it open, each
//! party's name and its four Aniimo with their forms are read and sent to the player's own account, for the Team
//! Builder's import on the site (aLogs issue 546). Sent like the Holo-Battle Sim teams (submit.rs battle_parties).
//!
//! That the list is open is seen without text, so in every language: its light ground stands left and right of darker
//! cards, at a fixed place (`list_open`, a few hundred points of the top part every look has). The list scrolls freely,
//! so the cards are found by that same difference (`cards`), and only whole ones, one pitch apart, are read. Where
//! they don't stand as they should (other window shapes, a layout not known here), nothing is read and nothing sent.
//!
//! About three cards show at a time. What each look reads is put together by the parties' Aniimo, their CP and the order
//! (`merge`): the names are the player's own, can be changed at any time or given twice, and only help. A later look replaces
//! an earlier one. The list as last known is kept on this PC (`<data>\battle-parties\<uid>.json`), so a
//! glance at three parties doesn't take the others away.

use crate::edges::Edge::Left;
use crate::meter::Meter;
use alogs_pil::ops::{Stat, difference};
use alogs_pil::{Filter, Image, Mode};
use alogs_pyval::{Value, dict};
use alogs_reader::bar::px;
use alogs_reader::icons::Match;
use alogs_reader::prep;
use indexmap::IndexMap;
use serde_json::{Value as J, json};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// The game's own most (sys_config_data MAX_FORMATION_COUNT), and how many Aniimo a party has.
pub const PARTIES_MAX: usize = 16;
pub const SLOTS: usize = 4;
/// All places in px of a 3840x2160 screen, x from the left edge; measured on a real picture of the list.
const W: f64 = 3840.0;
/// The list's light ground beside the cards, and the cards' own edges where nothing is ever drawn.
const GROUND: [f64; 2] = [155.0, 903.0];
const CARD_EDGE: [(f64, f64); 2] = [(174.0, 202.0), (852.0, 880.0)];
/// Where the list can be (shares of the height), and the part of it the frame's top part has (from under its round corners,
/// which end at 433 of 2160 px).
const LIST: (f64, f64) = (0.185, 0.825);
const LIST_TOP: (f64, f64) = (0.206, 0.41);
/// A card's height and the step to the next one.
pub const CARD_H: f64 = 323.0;
pub const CARD_PITCH: f64 = 350.5;
/// A portrait's middle: x, and y as a share of the card's height; the art's square; what of it is compared.
pub const PORTRAIT_X: [f64; SLOTS] = [277.0, 445.0, 613.0, 781.0];
pub const PORTRAIT_Y: f64 = 0.568;
pub const ART: (f64, f64) = (209.0, 3.0);
const WINDOW: (f64, f64) = (44.0, 46.0);
/// The party's name, right of its pencil: x, and y from the card's top.
pub const NAME: (f64, f64, f64, f64) = (276.0, 10.0, 846.0, 82.0);
/// The four's CP together, at the card's lower right: x, and y from the card's top.
pub const TOTAL: (f64, f64, f64, f64) = (727.0, 268.0, 853.0, 318.0);
/// The ground is lighter than a card by this much at least (sum of red, green and blue: 65 on a card, 21 on the chosen
/// one, about 0 between two).
const DARKER: i32 = 12;
/// A portrait is known from this score on, this far ahead of the next Aniimo (the real ones: 0.87 to 0.96, 0.2 ahead;
/// a look between two portraits once gave 0.62, 0.19 ahead).
const SCORE: f64 = 0.8;
const AHEAD: f64 = 0.15;
/// A portrait whose small picture differs by less than this from one read before is the same (two forms: see the tests).
const SAME_FACE: f64 = 4.0;
const FACES_KEPT: usize = 128;
/// At most a look this often; sent once nothing new came for this long, or the list is closed.
pub const EVERY_S: f64 = 1.0;
pub const SETTLED_S: f64 = 4.0;
/// Not taken (no sign-in, sending off): asked again after this.
const RETRY_S: f64 = 30.0;

/// One of a party's four places.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Place {
    /// "Name · Form", or the name alone while its form isn't clear.
    Known(String),
    Empty,
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Party {
    /// As the player calls it: shown, never what decides that two readings are the same party.
    pub name: String,
    pub places: Vec<Place>,
    /// The CP of all its Aniimo together, from its card.
    pub total: Option<i64>,
    /// Each one's CP, from the Aniimo page while this party was open there (`team_open`): together exactly `total`.
    pub cp: Option<Vec<Option<i64>>>,
}

/// Parties known to follow each other in the list.
pub type Run = Vec<Party>;

#[derive(Default)]
pub struct State {
    tried: f64,
    /// The list as known, in runs whose parties follow each other; loaded once for the account that plays.
    pub runs: Vec<Run>,
    loaded: bool,
    /// The file is there: gone later, the player pressed Forget in aLogs.
    kept: bool,
    faces: Vec<(Image, Place)>,
    /// A party with an empty place counts once two looks agree (portraits can come in a moment after their card).
    empties: HashMap<String, Vec<Place>>,
    /// When something new was last read and not sent yet.
    changed_at: Option<f64>,
    /// Not taken for the site last time: asked again from then on.
    retry: bool,
    wait_until: f64,
    /// The list as last sent.
    sent: Option<Vec<Party>>,
    said: Option<(usize, usize)>,
}

fn light(p: [u8; 3]) -> i32 {
    p.iter().map(|&c| i32::from(c)).sum()
}

/// How much darker the cards' edges are than the ground beside them at the height `y` (px), at the side that shows it
/// more (the list's corners are tinted, which can hide the edge of the chosen card, itself nearly as light as the
/// ground); None where the ground isn't the list's.
fn darker(im: &Image, x0: f64, k: f64, y: i64) -> Option<i32> {
    let mut most = i32::MIN;
    for (g, (a, b)) in GROUND.into_iter().zip(CARD_EDGE) {
        let ground = px(im, (x0 + g * k) as i64, y);
        if ground.iter().any(|&c| c < 180) || ground[2] < 225 || ground[2] < ground[0] {
            return None;
        }
        let edge: i32 = (0..8).map(|i| light(px(im, (x0 + (a + (b - a) * f64::from(i) / 7.0) * k) as i64, y))).sum::<i32>() / 8;
        most = most.max(light(ground) - edge);
    }
    Some(most)
}

/// Is the list of Battle Parties open? Looks at the frame's top part alone: the ground at both sides of the cards all the
/// way down, and cards beside it for most of it.
pub fn list_open(im: &Image, u: f64, left: f64, h: f64) -> bool {
    const LOOKS: i32 = 24;
    let mut card = 0;
    for i in 0..LOOKS {
        let y = h * (LIST_TOP.0 + (LIST_TOP.1 - LIST_TOP.0) * f64::from(i) / f64::from(LOOKS - 1));
        match darker(im, left, u / W, y as i64) {
            None => return false,
            Some(d) if (DARKER..=150).contains(&d) => card += 1,
            _ => {}
        }
    }
    card * 3 >= LOOKS * 2
}

/// The whole cards from top to bottom, (top, bottom) in px. None when they don't stand one pitch apart: not the list as
/// it's known here.
pub fn cards(im: &Image, u: f64, left: f64, h: f64) -> Option<Vec<(f64, f64)>> {
    let k = u / W;
    let (high, off) = (CARD_H * k, (CARD_H * k * 0.018).max(2.0));
    let (mut out, mut run) = (vec![], Vec::<(i64, i32)>::new());
    let end = (h * LIST.1) as i64;
    for y in (h * LIST.0) as i64..=end {
        if y < end && let Some(d) = darker(im, left, k, y).filter(|d| *d >= DARKER) {
            run.push((y, d));
        } else if run.last().is_some_and(|l| y == end || (y - l.0) as f64 > 6.0 * k) {
            // its ends are where it is half as dark as itself: the glow and the tint around it don't count
            let mut all: Vec<i32> = run.iter().map(|r| r.1).collect();
            all.sort_unstable();
            let half = all[all.len() / 2] / 2;
            let ends = (run.iter().find(|r| r.1 >= half), run.iter().rfind(|r| r.1 >= half));
            if let (Some(a), Some(b)) = ends
                && ((b.0 + 1 - a.0) as f64 - high).abs() <= off
            {
                out.push((a.0 as f64, b.0 as f64 + 1.0));
            }
            run.clear();
        }
    }
    let steps = |a: &(f64, f64), b: &(f64, f64)| ((b.0 + b.1) - (a.0 + a.1)) / 2.0 / (CARD_PITCH * k);
    out.windows(2).all(|w| (steps(&w[0], &w[1]) - steps(&w[0], &w[1]).round()).abs() <= 0.03).then_some(out)
}

/// A card's portraits: (what is compared, the art's square), and its name's box.
type Portrait = ((f64, f64, f64, f64), (f64, f64, f64));
pub fn card_boxes((top, bottom): (f64, f64), u: f64, left: f64) -> ([Portrait; SLOTS], (f64, f64, f64, f64)) {
    let k = u / W;
    let cy = top + (bottom - top) * PORTRAIT_Y;
    let faces = PORTRAIT_X.map(|x| {
        let cx = left + x * k;
        ((cx - WINDOW.0 * k, cy - WINDOW.1 * k, cx + WINDOW.0 * k, cy + WINDOW.1 * k), (cx - ART.0 * k / 2.0, cy + (ART.1 - ART.0 / 2.0) * k, ART.0 * k))
    });
    (faces, (left + NAME.0 * k, top + NAME.1 * k, left + NAME.2 * k, top + NAME.3 * k))
}

/// A name as it's kept: one line, at most 40 letters.
pub fn clean_name(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(40).collect::<String>().trim().to_string()
}

pub fn place_of(r: &Option<Match>) -> Place {
    match r {
        Some(r) if r.1 >= SCORE && r.2 >= AHEAD => Place::Known(r.0.clone()),
        Some(r) if r.1 >= crate::aniimo_ids::EMPTY_BELOW => Place::Unknown,
        _ => Place::Empty,
    }
}

fn known(p: &Place) -> bool {
    matches!(p, Place::Known(_))
}

/// How much says that two readings are the same party. Its four Aniimo and their CP do; its name the least, and only that name
/// or a neighbour that fits too makes it certain: a player can have the same four in two parties.
fn alike(a: &Party, b: &Party) -> i32 {
    let name = a.name == b.name;
    let pairs = || a.places.iter().zip(&b.places);
    let shared = pairs().filter(|(p, q)| known(p) && p == q).count();
    if a.places.len() != b.places.len() || shared == 0 || !pairs().all(|(p, q)| p == q || *p == Place::Unknown || *q == Place::Unknown) {
        return i32::from(name);
    }
    2 * i32::from(name) + match (a.total, b.total) {
        (Some(x), Some(y)) if x == y => 4,
        (Some(_), Some(_)) if a.places != b.places && shared < SLOTS - 1 => 1,
        _ => 3,
    }
}

/// From here on a look's parties are ones of a known run; for each that is another one there (none is ever deleted in the game,
/// and their order is fixed) as much again.
const ALIKE: i32 = 5;

/// Where a look's parties lie in a run of known ones (the look's first at this index of the run).
fn place_in(run: &Run, look: &Run) -> Option<isize> {
    let mut best: Option<((i32, i32), isize)> = None;
    for at in 1 - look.len() as isize..run.len() as isize {
        let (mut sure, mut others) = (0, 0);
        for (i, p) in look.iter().enumerate() {
            let Some(q) = usize::try_from(at + i as isize).ok().and_then(|j| run.get(j)) else { continue };
            let s = alike(p, q);
            sure += s;
            others += i32::from(s == 0);
        }
        if sure >= ALIKE * (1 + others) && best.is_none_or(|b| (sure, -others) > b.0) {
            best = Some(((sure, -others), at));
        }
    }
    best.map(|b| b.1)
}

/// A party read again: the new look counts. While its Aniimo's CP together is what it was, nothing changed in it, so a place
/// this look couldn't tell and each one's CP stay as they were known.
fn newer(old: &Party, new: &Party) -> Party {
    let mut p = new.clone();
    if alike(old, new) < 3 {
        return p;
    }
    if new.total.is_some() && new.total == old.total {
        p.places.clone_from(&old.places);
        for (place, now) in p.places.iter_mut().zip(&new.places).filter(|(_, now)| known(now)) {
            place.clone_from(now);
        }
        p.cp.clone_from(&old.cp);
    } else if new.total.is_none() && new.places == old.places {
        (p.total, p.cp) = (old.total, old.cp.clone());
    }
    p
}

/// One look's parties (they follow each other) put into the known list.
pub fn merge(runs: &mut Vec<Run>, look: Run) {
    if look.is_empty() {
        return;
    }
    let mut now = look;
    let mut home = None;
    while let Some((i, at)) = runs.iter().enumerate().find_map(|(i, r)| place_in(r, &now).map(|at| (i, at))) {
        let old = runs.remove(i);
        let shift = (-at).max(0) as usize;
        let from = at.max(0) as usize;
        let mut one: Run = now[..shift].to_vec();
        one.extend(old.iter().cloned());
        for (j, p) in now.iter().enumerate().skip(shift) {
            if let Some(was) = one.get(from + j) {
                one[from + j] = newer(was, p);
            } else {
                one.push(p.clone());
            }
        }
        now = one;
        home = Some(home.map_or(i, |h: usize| h.min(i)));
    }
    let mut at = home.unwrap_or(runs.len()).min(runs.len());
    runs.insert(at, now);
    // more than the game has: what this look didn't see goes first, the oldest before the others
    while runs.len() > 1 && runs.iter().map(Vec::len).sum::<usize>() > PARTIES_MAX {
        let i = usize::from(at == 0);
        runs.remove(i);
        at -= usize::from(i < at);
    }
}

/// The party open on the Aniimo page, its four from top to bottom with each one's CP (None: an empty place), and its name as
/// it stands above them. They belong to the party of the list that has these Aniimo and whose card says their CP together, or,
/// where they were trained since the list was last open, to the only one with these Aniimo and this name. true: new.
pub fn team_open(runs: &mut [Run], four: &[(Place, Option<i64>)], name: &str) -> bool {
    let sum = four.iter().filter_map(|f| f.1).sum::<i64>();
    if four.len() != SLOTS || sum == 0 || four.iter().any(|(p, cp)| known(p) != cp.is_some() || *p == Place::Unknown) {
        return false;
    }
    // (a card's portrait may have told the Aniimo but not its form)
    let shows = |p: &Place, q: &Place| match (p, q) {
        (Place::Unknown, _) => true,
        (Place::Known(a), Place::Known(b)) => a == b || b.strip_prefix(a.as_str()).is_some_and(|rest| rest.starts_with(" · ")),
        (p, q) => p == q,
    };
    let same = |p: &Party| p.places.len() == SLOTS && p.places.iter().zip(four).all(|(p, (q, _))| shows(p, q));
    let sums = runs.iter().flatten().any(|p| same(p) && p.total == Some(sum));
    let named = !name.is_empty() && runs.iter().flatten().filter(|p| same(p) && p.name == name).count() == 1;
    let (places, cp): (Vec<Place>, Vec<Option<i64>>) = four.iter().cloned().unzip();
    let mut new = false;
    for p in runs.iter_mut().flatten().filter(|p| if sums { p.total == Some(sum) } else { named && p.name == name }) {
        if !same(p) || (p.cp.as_ref() == Some(&cp) && p.places == places && p.total == Some(sum)) {
            continue;
        }
        (p.places, p.cp, p.total) = (places.clone(), Some(cp.clone()), Some(sum));
        new = true;
    }
    new
}

/// Does a party have this Aniimo with this CP?
pub fn has(runs: &[Run], aniimo: &str, cp: i64) -> bool {
    let at = |p: &Party| p.cp.iter().any(|all| p.places.iter().zip(all).any(|(q, c)| *c == Some(cp) && matches!(q, Place::Known(n) if n == aniimo)));
    runs.iter().flatten().any(at)
}

/// The parties to send: those with an Aniimo that is known, in the list's order.
pub fn list(runs: &[Run]) -> Vec<Party> {
    runs.iter().flatten().filter(|p| p.places.iter().any(|p| matches!(p, Place::Known(_)))).take(PARTIES_MAX).cloned().collect()
}

/// As the site takes them: [{ name, aniimo: ["Name · Form" | "Name" | "" (empty) | null (not known)], cp: [number | null] }],
/// `cp` only where it's known.
pub fn payload(parties: &[Party]) -> Value {
    let place = |p: &Place| match p {
        Place::Known(n) => Value::Str(n.clone()),
        Place::Empty => Value::Str(String::new()),
        Place::Unknown => Value::None,
    };
    let party = |p: &Party| {
        let mut v = vec![("name", Value::Str(p.name.clone())), ("aniimo", Value::List(p.places.iter().map(place).collect()))];
        if let Some(cp) = &p.cp {
            v.push(("cp", Value::List(cp.iter().map(|c| c.map_or(Value::None, Value::Int)).collect())));
        }
        dict(v)
    };
    Value::List(parties.iter().map(party).collect())
}

pub fn store_path(data: &Path, uid: &str) -> PathBuf {
    data.join("battle-parties").join(format!("{uid}.json"))
}

pub fn save(path: &Path, runs: &[Run], sent: Option<f64>) -> std::io::Result<()> {
    let place = |p: &Place| match p {
        Place::Known(n) => json!(n),
        Place::Empty => json!(""),
        Place::Unknown => J::Null,
    };
    let runs: Vec<Vec<J>> = runs.iter().map(|r| r.iter().map(|p| json!({ "name": p.name, "aniimo": p.places.iter().map(place).collect::<Vec<_>>(), "total": p.total, "cp": p.cp })).collect()).collect();
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, serde_json::to_string_pretty(&json!({ "version": 1, "sent": sent.map(|s| s as i64), "runs": runs }))?)?;
    std::fs::rename(&tmp, path)
}

/// The list as last kept, [] without a file that can be read.
pub fn load(path: &Path) -> Vec<Run> {
    let place = |v: &J| match v.as_str() {
        Some("") => Place::Empty,
        Some(n) => Place::Known(n.to_string()),
        None => Place::Unknown,
    };
    let party = |v: &J| {
        let places: Vec<Place> = v.get("aniimo")?.as_array()?.iter().map(place).collect();
        let cp = v.get("cp").and_then(J::as_array).map(|c| c.iter().map(J::as_i64).collect::<Vec<_>>()).filter(|c| c.len() == SLOTS);
        (places.len() == SLOTS).then_some(Party { name: v.get("name")?.as_str()?.to_string(), places, total: v.get("total").and_then(J::as_i64), cp })
    };
    let v = std::fs::read_to_string(path).ok().and_then(|t| serde_json::from_str::<J>(&t).ok()).unwrap_or(J::Null);
    let runs = v.get("runs").and_then(J::as_array).cloned().unwrap_or_default();
    runs.iter().filter_map(|r| r.as_array()?.iter().map(party).collect::<Option<Run>>()).filter(|r| !r.is_empty()).collect()
}

/// A portrait made small, to know it again after the list has moved.
pub fn face(im: &Image, b: (f64, f64, f64, f64)) -> Image {
    im.crop_i(b.0 as i64, b.1 as i64, b.2 as i64, b.3 as i64).convert(Mode::Rgb).resize(24, 24, Some(Filter::Bilinear))
}

pub fn same_face(a: &Image, b: &Image) -> bool {
    Stat::new(&difference(a, b), None).mean().iter().copied().fold(0.0, f64::max) <= SAME_FACE
}

impl Meter {
    /// Is the list open, and to be read: no fight, nothing of aLogs' own going on, the account that plays known, and its
    /// teams wanted (sending on, signed in).
    pub fn battle_parties_up(&mut self, im: &Image) -> bool {
        if self.fight.is_some() || self.uid.is_none() || self.auto_active() {
            return false;
        }
        let (w, h) = (im.width as f64, im.height as f64);
        let u = w.min(h * 16.0 / 9.0);
        list_open(im, u, Left.x(w, u), h) && self.reads_teams()
    }

    /// My Aniimo > Teams for the Team Builder: on?
    pub(crate) fn team_import(&self) -> bool {
        !matches!(self.args.cfg.get("team_import"), Value::Bool(false))
    }

    /// Are the player's parties and Aniimo to be read: switched on, and there is an account they can go to?
    pub(crate) fn reads_teams(&self) -> bool {
        self.team_import() && self.submitter.as_ref().is_none_or(|s| s.takes_teams(self.uid.as_deref().unwrap_or("")))
    }

    /// A look at the open list: its whole cards read and put into what is known.
    pub fn battle_parties(&mut self, im: &Image, now: f64, u: f64, left: f64, h: f64) {
        let Some(uid) = self.uid.clone().filter(|_| self.fight.is_none() && now - self.parties.tried >= EVERY_S) else { return };
        self.parties.tried = now;
        // (the open party's four lie under the list: they are looked at again once it is closed, now that it is known)
        self.page.column = None;
        self.load_icons();
        if self.icons_state.as_deref() != Some("ready") || self.icons.as_ref().is_none_or(|i| i.heads.is_empty()) {
            return;
        }
        let Some(cards) = cards(im, u, left, h).filter(|c| !c.is_empty()) else { return };
        self.parties_known(&uid);
        let (mut names, mut grey, mut pads) = (IndexMap::new(), IndexMap::new(), IndexMap::new());
        for (i, c) in cards.iter().enumerate() {
            let b = card_boxes(*c, u, left).1;
            names.insert(format!("party{i}"), prep::prep_grey(im, b, u / 2000.0, 3.0, 24));
            grey.insert(format!("party{i}"), prep::grey_crop(im, b, 48));
            pads.insert(format!("party{i}"), 24);
        }
        let text = self.ocr.read(&names, &pads, &grey);
        let before = list(&self.parties.runs);
        // cards one pitch apart that were read whole follow each other; anything between two parts them
        let (mut looks, mut last): (Vec<Run>, f64) = (vec![vec![]], 0.0);
        for (i, c) in cards.iter().enumerate() {
            if c.0 - last > CARD_PITCH * u / W * 1.5 {
                looks.push(vec![]);
            }
            last = c.0;
            let name = clean_name(text.get(&format!("party{i}")).map_or("", String::as_str));
            let places: Vec<Place> = card_boxes(*c, u, left).0.into_iter().map(|p| self.party_face(im, p)).collect();
            let settled = !places.contains(&Place::Empty) || self.parties.empties.insert(name.clone(), places.clone()).as_ref() == Some(&places);
            if name.is_empty() || !settled || places.iter().all(|p| *p == Place::Unknown) {
                looks.push(vec![]);
            } else {
                let b = (left + TOTAL.0 * u / W, c.0 + TOTAL.1 * u / W, left + TOTAL.2 * u / W, c.0 + TOTAL.3 * u / W);
                let total = self.name_reader().and_then(|r| alogs_reader::aniimo_page::plain_number(im, b, u / W, r));
                looks.last_mut().unwrap().push(Party { name, places, total, cp: None });
            }
        }
        for look in looks {
            merge(&mut self.parties.runs, look);
        }
        let after = list(&self.parties.runs);
        if after != before || self.parties.sent.is_none() && self.parties.changed_at.is_none() {
            self.parties.changed_at = Some(now);
        }
        let places = after.iter().flat_map(|p| &p.places);
        let said = (after.len(), places.filter(|p| **p == Place::Unknown).count());
        if self.parties.said != Some(said) {
            self.parties.said = Some(said);
            // (how many alone: the names are the player's own words)
            log::info!(target: "meter", "Battle Parties: {} whole cards on this look, {} parties known, {} of their places not", cards.len(), said.0, said.1);
        }
    }

    /// The list kept on this PC, read once; gone from there, the player had it forgotten.
    pub fn parties_known(&mut self, uid: &str) {
        let path = store_path(&self.env.data, uid);
        if !self.parties.loaded {
            self.parties.loaded = true;
            self.parties.runs = load(&path);
            self.parties.kept = path.exists();
        } else if self.parties.kept && !path.exists() {
            log::info!(target: "meter", "Battle Parties: what was read was deleted, starting again");
            self.parties = State { loaded: true, tried: self.parties.tried, faces: std::mem::take(&mut self.parties.faces), ..State::default() };
        }
    }

    /// Something of the list was learned elsewhere (the open party's CPs: aniimo_page.rs).
    pub fn parties_changed(&mut self, now: f64) {
        self.parties.changed_at = Some(now);
    }

    /// Who a portrait shows; one seen before is known again without looking through every Aniimo.
    fn party_face(&mut self, im: &Image, portrait: Portrait) -> Place {
        let small = face(im, portrait.0);
        if let Some(f) = self.parties.faces.iter().find(|f| same_face(&f.0, &small)) {
            return f.1.clone();
        }
        let place = self.who(im, portrait);
        if !known(&place) {
            return place;
        }
        if self.parties.faces.len() >= FACES_KEPT {
            self.parties.faces.remove(0);
        }
        self.parties.faces.push((small, place.clone()));
        place
    }

    /// The Aniimo a portrait shows, with its form where that is clear too.
    pub fn who(&self, im: &Image, (window, square): Portrait) -> Place {
        let Some(ic) = &self.icons else { return Place::Unknown };
        match place_of(&ic.head(im, window, square, 40, "")) {
            Place::Known(name) => {
                let form = ic.head_form(im, window, square, 40, "", &name).filter(|f| f.1 >= crate::party_icons::FORM_AHEAD);
                Place::Known(form.map_or(name.clone(), |f| format!("{name} · {}", f.0)))
            }
            other => other,
        }
    }

    /// What was read goes once nothing new came for a moment, or the list is closed (`open`), and only when it isn't what
    /// went last.
    pub fn battle_parties_send(&mut self, open: bool, now: f64) {
        let due = match self.parties.changed_at {
            Some(at) => !open || now - at >= SETTLED_S,
            None => self.parties.retry && now >= self.parties.wait_until,
        };
        if !due || !self.team_import() {
            return;
        }
        let Some(uid) = self.uid.clone() else { return };
        let all = list(&self.parties.runs);
        if all.is_empty() {
            self.parties.changed_at = None;
            return;
        }
        let taken = self.parties.sent.as_ref() == Some(&all) || self.submitter.as_ref().is_some_and(|s| s.battle_parties(&uid, payload(&all)));
        if self.parties.changed_at.is_none() && !taken {
            self.parties.wait_until = now + RETRY_S; // (kept already)
            return;
        }
        match save(&store_path(&self.env.data, &uid), &self.parties.runs, taken.then_some(now)) {
            Ok(()) => self.parties.kept = true,
            Err(e) => log::info!(target: "meter", "Battle Parties: not kept ({e})"),
        }
        (self.parties.changed_at, self.parties.retry) = (None, !taken);
        if taken {
            self.parties.sent = Some(all);
        } else {
            self.parties.wait_until = now + RETRY_S;
        }
    }
}
