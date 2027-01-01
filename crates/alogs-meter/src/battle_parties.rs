//! The game's list of Battle Parties (Aniimo page, the party's name at the top left): while the player has it open, each
//! party's name and its four Aniimo with their forms are read and sent to the player's own account, for the Team
//! Builder's import on the site (aLogs issue 546). Sent like the Holo-Battle Sim teams (submit.rs battle_parties).
//!
//! That the list is open is seen without text, so in every language: its light ground stands left and right of darker
//! cards, at a fixed place (`list_open`, a few hundred points of the top part every look has). The list scrolls freely,
//! so the cards are found by that same difference (`cards`), and only whole ones, one pitch apart, are read. Where
//! they don't stand as they should (other window shapes, a layout not known here), nothing is read and nothing sent.
//!
//! About three cards show at a time, and one takes longer to read than to scroll past: while the list is open, each look
//! keeps the pictures of the cards that came by (`battle_parties`), and they are read once it stands still or is closed
//! (`list_read`). The looks are put together by the parties' Aniimo, their CP and the order (`merge`): the names are the
//! player's own, can be changed at any time or given twice, and only help. A later look replaces an earlier one. The list as
//! last known is kept on this PC (`<data>\battle-parties\<uid>.json`), so a glance at three parties doesn't take the
//! others away.

use crate::edges::Edge::Left;
use crate::meter::{Frames, Meter};
use alogs_pil::ops::{Stat, difference, max_filter, min_filter};
use alogs_pil::{Filter, Image, Mode};
use alogs_pyval::{Value, dict};
use alogs_reader::bar::px;
use alogs_reader::icons::Match;
use alogs_reader::prep;
use indexmap::IndexMap;
use serde_json::{Value as J, json};
use std::collections::{BTreeMap, BTreeSet};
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
/// Below the card of the party in use there is one line more, "Deployed" in blue: how much lower the next card is for it, and
/// where the word is (x, and y from the card's bottom).
const IN_USE_FOOT: f64 = 52.5;
const IN_USE: (f64, f64, f64, f64) = (400.0, 10.0, 650.0, 46.0);
/// The line under a party's name: x, and where it is looked for from the card's top; the card's plain ground below it; how
/// many of ten places along it have to show it; and where it is on a card that stands still and isn't in use.
const LINE_X: (f64, f64) = (240.0, 780.0);
const LINE_Y: (f64, f64) = (78.0, 94.0);
const BELOW_LINE: f64 = 99.0;
const LINE_SEEN: usize = 8;
const LINE_AT: f64 = 86.0;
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
/// The list is looked at this often at most while it's open (`OPEN_S` after it was last seen it counts as closed), and each
/// whole card that comes by is kept as a picture. They are read one at a time, once the list has stood still for a moment
/// or is closed: reading one takes longer than a card needs to scroll past.
pub const EVERY_S: f64 = 0.1;
const OPEN_S: f64 = 1.5;
pub const STILL_S: f64 = 0.6;
/// What is kept of a card, from its top left (at 4K 0.7 MB), and how many at most.
const CARD: (f64, f64, f64, f64) = (160.0, -8.0, 870.0, 331.0);
const CARDS_KEPT: usize = 48;
/// How far a point of a card's name or CP may be from the points beside it on another look and still be the same.
const LINE_OFF: u8 = 48;
/// The same for its portraits made small (between two Aniimo it's 20 and more; between two forms it can be less, but then
/// the card's CP is another).
const FACE_OFF: f64 = 12.0;
/// A party with an empty place counts once its card was seen like that for this long (portraits can come in a moment after
/// their card).
pub const EMPTY_S: f64 = 1.0;
/// Sent once nothing new came for this long, or the list is closed.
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

/// A card that came by while the list was open.
struct Card {
    /// Until it's read: its picture, and where in it the list's left edge and the card's top and bottom are.
    pic: Option<(Image, f64, (f64, f64))>,
    k: f64,
    /// To know it again: its four portraits made small, a point higher, as it is and a point lower, its name and its CP.
    faces: [Vec<Image>; 3],
    lines: [Line; 2],
    /// First and last seen like that.
    seen: (f64, f64),
    /// What it says; None: not told.
    party: Option<Party>,
}

/// A line of text as it was drawn, a point more above and below, and the darkest and lightest beside each of its points.
struct Line {
    grey: Image,
    dark: Image,
    light: Image,
}

impl Line {
    fn new(im: &Image, b: (f64, f64, f64, f64)) -> Line {
        let grey = im.crop_i(b.0 as i64, b.1 as i64 - 1, b.2 as i64, b.3 as i64 + 1).convert(Mode::L);
        Line { dark: min_filter(&grey, 3), light: max_filter(&grey, 3), grey }
    }

    /// The same text, this one taken from its row `d` on (1: as it is)?
    fn is(&self, d: usize, o: &Line) -> bool {
        if self.grey.size() != o.grey.size() || self.grey.height < 3 {
            return false;
        }
        let (w, n) = (self.grey.width, self.grey.width * (self.grey.height - 2));
        fn rows(l: &Line, from: usize, n: usize) -> [&[u8]; 3] {
            [&l.grey, &l.dark, &l.light].map(|i| &i.data[from..from + n])
        }
        let (a, b) = (rows(self, d * w, n), rows(o, w, n));
        let off = |a: &[&[u8]; 3], b: &[&[u8]; 3]| {
            let around = b[1].iter().zip(b[2]);
            a[0].iter().zip(around).filter(|(v, (d, l))| **v < d.saturating_sub(LINE_OFF) || **v > l.saturating_add(LINE_OFF)).count()
        };
        off(&a, &b).max(off(&b, &a)) <= 2 + n / 8000
    }
}

impl Card {
    fn new(im: &Image, (top, bottom): (f64, f64), u: f64, left: f64, now: f64) -> Card {
        let k = u / W;
        // (by the line under its name: the edge of the blue card of the party in use is seen a little lower than the others')
        let off = line_under(im, top, k, left).map_or(0.0, |y| (y as f64 - LINE_AT * k).round() - top);
        let (top, bottom) = (top + off, bottom + off);
        let (faces, name) = card_boxes((top, bottom), u, left);
        let (x, y) = ((left + CARD.0 * k).max(0.0).floor(), (top + CARD.1 * k).max(0.0).floor());
        let pic = im.crop_i(x as i64, y as i64, (left + CARD.2 * k).ceil() as i64, (top + CARD.3 * k).ceil() as i64);
        Card {
            pic: Some((pic, left - x, (top - y, bottom - y))),
            k,
            faces: [-1.0, 0.0, 1.0].map(|d| faces.iter().map(|f| face(im, (f.0.0, f.0.1 + d, f.0.2, f.0.3 + d))).collect()),
            lines: [Line::new(im, name), Line::new(im, total_box(top, k, left))],
            seen: (now, now),
            party: None,
        }
    }

    /// The same card, though it stands up to a point higher or lower in its frame? Its name and CP have to be the same to the
    /// point: two parties can have the same four. (Its portraits needn't be: what shines behind them comes a moment later.)
    fn is(&self, o: &Card) -> bool {
        (0..3).any(|d| self.lines.iter().zip(&o.lines).all(|(a, b)| a.is(d, b)))
    }

    /// And do its portraits look the same too?
    fn shows(&self, o: &Card) -> bool {
        self.faces.iter().any(|f| f.iter().zip(&o.faces[1]).all(|(a, b)| apart(a, b) <= FACE_OFF))
    }
}

/// Where a card says the CP of its four together.
fn total_box(top: f64, k: f64, left: f64) -> (f64, f64, f64, f64) {
    (left + TOTAL.0 * k, top + TOTAL.1 * k, left + TOTAL.2 * k, top + TOTAL.3 * k)
}

#[derive(Default)]
pub struct State {
    tried: f64,
    /// The list is open, as far as known, until then.
    open_until: f64,
    /// The cards that came by since it was opened, in what order the looks had them, the last look and when it was new.
    cards: Vec<Card>,
    looks: Vec<Vec<usize>>,
    last: Vec<(usize, f64)>,
    moved: f64,
    /// The four of the parties that the walk through them opened, by the number of their card.
    pub opened: BTreeMap<usize, Vec<(Place, Option<i64>)>>,
    /// The list as known, in runs whose parties follow each other; loaded once for the account that plays.
    pub runs: Vec<Run>,
    pub(crate) loaded: bool,
    /// The file is there: gone later, the player pressed Forget in aLogs.
    kept: bool,
    faces: Vec<(Image, Place)>,
    /// When something new was last read and not sent yet.
    pub changed_at: Option<f64>,
    /// Not taken for the site last time: asked again from then on.
    retry: bool,
    wait_until: f64,
    /// The list as last sent.
    pub(crate) sent: Option<Vec<Party>>,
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
/// way down, and cards beside it for most of it. Pulled down past its top (`past_top`), they begin lower: there are only
/// the ground's dots above them, each of them in sight on one look or two.
pub fn list_open(im: &Image, u: f64, left: f64, h: f64) -> bool {
    const LOOKS: usize = 24;
    let mut card = [false; LOOKS];
    for (i, c) in card.iter_mut().enumerate() {
        let y = h * (LIST_TOP.0 + (LIST_TOP.1 - LIST_TOP.0) * i as f64 / (LOOKS - 1) as f64);
        match darker(im, left, u / W, y as i64) {
            None => return false,
            Some(d) => *c = (DARKER..=150).contains(&d),
        }
    }
    let most = |rows: &[bool]| rows.iter().filter(|c| **c).count() * 3 >= rows.len() * 2;
    most(&card) || card.windows(3).position(|w| w == [true; 3]).is_some_and(|above| above <= LOOKS / 2 && most(&card[above..]))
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
    let whole = |px: f64| (px / CARD_PITCH).round() >= 1.0 && (px / CARD_PITCH - (px / CARD_PITCH).round()).abs() <= 0.03;
    let steps: Vec<f64> = out.windows(2).map(|w| ((w[1].0 + w[1].1) - (w[0].0 + w[0].1)) / 2.0 / k).collect();
    // (one of them is the party in use, and the next one lower for it)
    let feet = steps.iter().filter(|s| !whole(**s) && whole(**s - IN_USE_FOOT)).count();
    (feet <= 1 && steps.iter().filter(|s| !whole(**s)).count() == feet).then_some(out)
}

/// Is this whole card the party that is open on the page? It is blue, the others are a light grey.
pub fn is_open(im: &Image, (top, bottom): (f64, f64), u: f64, left: f64) -> bool {
    let (k, y) = (u / W, (top + (bottom - top) * 0.9) as i64);
    [300.0, 420.0, 540.0].iter().all(|x| {
        let c = px(im, (left + x * k) as i64, y);
        i32::from(c[2]) - i32::from(c[0]) >= 42
    })
}

/// Is this whole card the party in use, as the blue word below it says? (Mostly the one that is open too. An empty party can
/// be open, and another one stays in use.)
pub fn in_use(im: &Image, (_, bottom): (f64, f64), u: f64, left: f64) -> bool {
    let k = u / W;
    let (x0, y0, x1, y1) = (left + IN_USE.0 * k, bottom + IN_USE.1 * k, left + IN_USE.2 * k, bottom + IN_USE.3 * k);
    let blue = |c: [u8; 3]| i32::from(c[2]) - i32::from(c[0]) >= 60 && light(c) < 600;
    let seen = (y0 as i64..y1 as i64).flat_map(|y| (x0 as i64..x1 as i64).map(move |x| (x, y))).filter(|(x, y)| blue(px(im, *x, *y))).count();
    seen as f64 >= 250.0 * k * k
}

/// The party that is open, where its card is only partly in sight: its upper edge, and whether that is above the whole cards.
pub fn open_cut(im: &Image, whole: &[(f64, f64)], u: f64, left: f64, h: f64) -> Option<(f64, bool)> {
    let k = u / W;
    let blue = |y: f64| [300.0, 420.0, 540.0, 660.0].iter().all(|x| {
        let c = px(im, (left + x * k) as i64, y as i64);
        i32::from(c[2]) - i32::from(c[0]) >= 42
    });
    let (first, last) = (whole.first()?, whole.last()?);
    let (gap, step) = ((CARD_PITCH - CARD_H) * k, CARD_PITCH * k);
    let below = [last.1 + gap + 18.0 * k, last.1 + gap + 30.0 * k];
    if below[1] < h * LIST.1 - 38.0 * k && below.into_iter().all(blue) {
        return Some((last.0 + step, false));
    }
    let above = [first.0 - gap - 18.0 * k, first.0 - gap - 30.0 * k];
    (above[1] > h * LIST.0 + 45.0 * k && above.into_iter().all(blue)).then_some((first.0 - step, true))
}

/// Does no other party come after the last whole card? What is below it then is as light as the list's ground: the card that sells
/// another party, or nothing. (False also where too little of it is in sight.)
pub fn none_after(im: &Image, whole: &[(f64, f64)], u: f64, left: f64, h: f64) -> bool {
    let k = u / W;
    let Some(last) = whole.last() else { return false };
    let from = last.1 + (CARD_PITCH - CARD_H) * k + if in_use(im, *last, u, left) { IN_USE_FOOT * k } else { 0.0 };
    let (near, far) = (from + 14.0 * k, from + 40.0 * k);
    far < h * LIST.1 - 38.0 * k && (0..=6).all(|i| darker(im, left, k, (near + (far - near) * f64::from(i) / 6.0) as i64).is_some_and(|d| d < 18))
}

/// Is the list pulled down past its top? After many turns of the wheel it stands lower for a moment, as on a rubber band, with
/// nothing but its ground above the first card, and goes back by itself. (False also where it's too little ground to tell: the word
/// below the one in use is nearly as light.)
pub fn past_top(im: &Image, whole: &[(f64, f64)], u: f64, left: f64, h: f64) -> bool {
    let k = u / W;
    let Some(first) = whole.first() else { return false };
    let (from, to) = (h * LIST_TOP.0 + 2.0 * k, first.0 - 14.0 * k);
    if to - from < (CARD_PITCH - CARD_H + IN_USE_FOOT) * k {
        return false;
    }
    let rows = ((to - from) / (12.0 * k)).floor();
    let dark: Option<Vec<i32>> = (0..=rows as i32).map(|i| darker(im, left, k, (from + (to - from) * f64::from(i) / rows) as i64)).collect();
    // (the lightest card is a little darker than the ground all the way, its dots only here and there)
    dark.is_some_and(|d| d.iter().all(|d| *d < 32) && !d.windows(3).any(|w| w.iter().all(|d| *d >= DARKER)))
}

/// The row of the line under a party's name; None on a card without one.
fn line_under(im: &Image, top: f64, k: f64, left: f64) -> Option<i64> {
    let at = |x: f64, y: i64| light(px(im, (left + x * k) as i64, y));
    let rows = (top + LINE_Y.0 * k).round() as i64..=(top + LINE_Y.1 * k).round() as i64;
    let mut seen: Vec<i64> = (0..10).filter_map(|i| {
        let x = LINE_X.0 + (LINE_X.1 - LINE_X.0) * f64::from(i) / 9.0;
        let (dark, y) = rows.clone().map(|y| (at(x, y), y)).min()?;
        (at(x, (top + BELOW_LINE * k).round() as i64) - dark >= 15).then_some(y)
    }).collect();
    seen.sort_unstable();
    (seen.len() >= LINE_SEEN).then(|| seen[seen.len() / 2])
}

/// Does this whole card show a party (true), or is it an empty one? None: neither for certain. The card that sells another
/// party is no card of these at all: it is as light as the list's ground.
pub fn has_party(im: &Image, (top, bottom): (f64, f64), u: f64, left: f64) -> Option<bool> {
    let k = u / W;
    let at = |x: f64, y: f64| light(px(im, (left + x * k) as i64, y as i64));
    if line_under(im, top, k, left).is_some() {
        return Some(true);
    }
    // the plus sign in an empty one's middle
    let (x, y) = ((CARD_EDGE[0].0 + CARD_EDGE[1].1) / 2.0, (top + bottom) / 2.0);
    let sign = [(0.0, 0.0), (-20.0, 0.0), (20.0, 0.0), (0.0, -20.0), (0.0, 20.0)].map(|(dx, dy)| at(x + dx, y + dy * k));
    let beside = [(-34.0, -34.0), (34.0, -34.0), (-34.0, 34.0), (34.0, 34.0)].map(|(dx, dy)| at(x + dx, y + dy * k));
    let (sign, beside) = (sign.iter().max().copied()?, beside.iter().min().copied()?);
    (beside - sign >= 40).then_some(false)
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
    if !look.iter().flat_map(|p| &p.places).any(known) {
        return; // (empty parties alone: nothing to know them again by, and each look at them would push known ones out)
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

/// Can a place of a card be this Aniimo? (Its portrait may have told the Aniimo but not its form.)
pub(crate) fn can_be(card: &str, name: &str) -> bool {
    card == name || name.strip_prefix(card).is_some_and(|rest| rest.starts_with(" · "))
}

/// Parties whose Aniimo were clicked before the list was read, so that `team_open` had none to give their CP to. `clicked`:
/// Aniimo and CP of the builds read in a party. Where one choice of them alone has the card's Aniimo and together the CP it
/// says, that is each one's. true: new.
pub fn add_cps(runs: &mut [Run], clicked: &[(&str, i64)]) -> bool {
    let mut new = false;
    for p in runs.iter_mut().flatten().filter(|p| p.cp.is_none() && p.places.len() == SLOTS) {
        let Some(total) = p.total else { continue };
        // (all that each place can be; an empty one adds nothing)
        let could: Vec<BTreeSet<Option<(&str, i64)>>> = p.places.iter().map(|q| match q {
            Place::Empty => BTreeSet::from([None]),
            Place::Known(a) => clicked.iter().filter(|c| can_be(a, c.0)).map(|c| Some(*c)).collect(),
            Place::Unknown => BTreeSet::new(),
        }).collect();
        if could.iter().map(BTreeSet::len).product::<usize>() > 10_000 {
            continue;
        }
        let mut ways: Vec<(i64, Vec<Option<(&str, i64)>>)> = vec![(0, vec![])];
        for place in &could {
            ways = ways.iter().flat_map(|(sum, w)| place.iter().map(move |c| (sum + c.map_or(0, |c| c.1), w.iter().copied().chain([*c]).collect()))).collect();
            ways.retain(|w| w.0 <= total);
        }
        ways.retain(|w| w.0 == total);
        if let [(_, one)] = &ways[..] {
            p.places = one.iter().map(|c| c.map_or(Place::Empty, |c| Place::Known(c.0.to_string()))).collect();
            p.cp = Some(one.iter().map(|c| c.map(|c| c.1)).collect());
            new = true;
        }
    }
    new
}

/// The party open on the Aniimo page, its four from top to bottom with each one's CP (None: an empty place), and its name as
/// it stands above them. They belong to the party of the list that has these Aniimo and whose card says their CP together, or,
/// where they were trained since the list was last open, to the only one with these Aniimo and this name. true: new.
pub fn team_open(runs: &mut [Run], four: &[(Place, Option<i64>)], name: &str) -> bool {
    let sum = four.iter().filter_map(|f| f.1).sum::<i64>();
    if four.len() != SLOTS || sum == 0 || four.iter().any(|(p, cp)| known(p) != cp.is_some() || *p == Place::Unknown) {
        return false;
    }
    // (a place without a CP is an empty one only where the card shows it empty: else its CP wasn't read)
    let shows = |p: &Place, q: &Place| match (p, q) {
        (Place::Unknown, q) => *q != Place::Empty,
        (Place::Known(a), Place::Known(b)) => can_be(a, b),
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

/// Does this kind stand in the parties, and each time with another CP than this one's? Then the player put another one there.
pub fn only_others(runs: &[Run], aniimo: &str, cp: i64) -> bool {
    let told = |p: &Party, i: usize| p.cp.as_ref().and_then(|all| all.get(i).copied().flatten());
    let mut said = runs.iter().flatten().flat_map(|p| (0..p.places.len()).filter(|&i| matches!(&p.places[i], Place::Known(n) if n == aniimo)).map(move |i| told(p, i))).peekable();
    said.peek().is_some() && said.all(|c| c.is_some_and(|c| c != cp))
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
    runs_of(&std::fs::read_to_string(path).ok().and_then(|t| serde_json::from_str::<J>(&t).ok()).unwrap_or(J::Null))
}

pub(crate) fn runs_of(v: &J) -> Vec<Run> {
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
    let runs = v.get("runs").and_then(J::as_array).cloned().unwrap_or_default();
    runs.iter().filter_map(|r| r.as_array()?.iter().map(party).collect::<Option<Run>>()).filter(|r| !r.is_empty()).collect()
}

/// A portrait made small, to know it again after the list has moved.
pub fn face(im: &Image, b: (f64, f64, f64, f64)) -> Image {
    im.crop_i(b.0 as i64, b.1 as i64, b.2 as i64, b.3 as i64).convert(Mode::Rgb).resize(24, 24, Some(Filter::Bilinear))
}

pub fn same_face(a: &Image, b: &Image) -> bool {
    apart(a, b) <= SAME_FACE
}

fn apart(a: &Image, b: &Image) -> f64 {
    Stat::new(&difference(a, b), None).mean().iter().copied().fold(0.0, f64::max)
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

    /// A look at the open list: the whole cards that came by are kept, `list_read` reads them.
    pub fn battle_parties(&mut self, im: &Image, now: f64, u: f64, left: f64, h: f64) {
        let Some(uid) = self.uid.clone().filter(|_| self.fight.is_none() && now - self.parties.tried > EVERY_S / 2.0) else { return };
        self.parties.tried = now;
        // (the open party's four lie under the list: they are looked at again once it is closed, now that it is known)
        (self.page.column, self.page.again) = (None, false);
        self.load_icons();
        if self.icons_state.as_deref() != Some("ready") || self.icons.as_ref().is_none_or(|i| i.heads.is_empty()) {
            return;
        }
        self.parties_known(&uid);
        self.list_seen(now);
        let Some(cards) = cards(im, u, left, h).filter(|c| !c.is_empty()) else { return };
        // cards one pitch apart follow each other; anything between two parts them
        let (mut looks, mut last, mut seen): (Vec<Vec<usize>>, f64, Vec<(usize, f64)>) = (vec![vec![]], 0.0, vec![]);
        for c in cards {
            if c.0 - last > CARD_PITCH * u / W * 1.5 {
                looks.push(vec![]);
            }
            last = c.0;
            let card = Card::new(im, c, u, left, now);
            // (two cards on one look are two parties, however much alike)
            let before = self.parties.cards.iter().enumerate().position(|(i, o)| seen.iter().all(|s| s.0 != i) && o.is(&card));
            let i = before.unwrap_or(self.parties.cards.len());
            match before.map(|i| &mut self.parties.cards[i]) {
                Some(o) if o.shows(&card) => o.seen.1 = now,
                // (its pictures have come since: it is read by these)
                Some(o) => (o.pic, o.faces, o.lines, o.seen.1) = (card.pic, card.faces, card.lines, now),
                None => self.parties.cards.push(card),
            }
            seen.push((i, c.0));
            looks.last_mut().unwrap().push(i);
        }
        let was = std::mem::replace(&mut self.parties.last, seen);
        if was.len() != self.parties.last.len() || was.iter().zip(&self.parties.last).any(|(a, b)| a.0 != b.0 || (a.1 - b.1).abs() > 1.0) {
            self.parties.moved = now;
            self.parties.looks.extend(looks.into_iter().filter(|l| !l.is_empty()));
        }
    }

    /// For the walk through the parties (party_tour.rs): the cards of this look, each with its number and its top (px).
    pub(crate) fn cards_seen(&mut self, im: &Image, now: f64, u: f64, left: f64, h: f64) -> &[(usize, f64)] {
        self.parties.tried = 0.0;
        self.battle_parties(im, now, u, left, h);
        &self.parties.last
    }

    /// What a card says but for its name, which takes the longest to read. None: that card isn't there.
    pub(crate) fn card_four(&mut self, i: usize) -> Option<Party> {
        let card = self.parties.cards.get(i)?;
        let (k, (pic, left, c)) = (card.k, card.pic.clone()?);
        let places = card_boxes(c, k * W, left).0.into_iter().map(|p| self.party_face(&pic, p)).collect();
        let total = self.name_reader().and_then(|r| alogs_reader::aniimo_page::plain_number(&pic, total_box(c.0, k, left), k, r));
        Some(Party { name: String::new(), places, total, cp: None })
    }

    /// Cards that came by and aren't read yet?
    pub fn cards_waiting(&self) -> bool {
        self.parties.cards.iter().any(|c| c.pic.is_some())
    }

    /// Is the list open, as far as known?
    pub fn list_up(&self, now: f64) -> bool {
        now < self.parties.open_until
    }

    /// The list, or the Aniimo page that it opens on: whole pictures on every look, so that it is watched from its first moment.
    pub fn list_or_page_up(&self, now: f64) -> bool {
        self.list_up(now) || now < self.page.up_until
    }

    pub fn list_seen(&mut self, now: f64) {
        self.parties.open_until = self.parties.open_until.max(now + OPEN_S);
    }

    /// On every look between fights: the open list, without waiting for the screens' text, and a card that came by on it.
    pub fn list_watch(&mut self, frames: &mut dyn Frames, im: &Image, now: f64) {
        if self.list_or_page_up(now) && self.frame_full && !self.parts_frame {
            if !self.battle_parties_up(im) {
                self.parties.open_until = 0.0;
            } else {
                self.list_seen(now);
                if !self.game_only(frames, "Battle Parties", now) {
                    let (w, h) = (im.width as f64, im.height as f64);
                    let u = w.min(h * 16.0 / 9.0);
                    self.battle_parties(im, now, u, Left.x(w, u), h);
                }
            }
        }
        self.list_read(now);
    }

    /// The next card that came by is read, and what was read put into what is known.
    pub fn list_read(&mut self, now: f64) {
        if self.parties.cards.is_empty() || self.fight.is_some() || self.auto_active() {
            return; // (a card takes a moment to read)
        }
        let open = self.list_up(now);
        let waiting = self.parties.cards.iter().filter(|c| c.pic.is_some()).count();
        if waiting > 0 && (!open || now - self.parties.moved >= STILL_S || waiting >= CARDS_KEPT) {
            self.card_read();
        }
        self.cards_put_together(open, now);
        if !open && self.parties.looks.is_empty() {
            for (i, four) in std::mem::take(&mut self.parties.opened) {
                let name = self.parties.cards.get(i).and_then(|c| c.party.as_ref()).map(|p| p.name.clone());
                if name.is_some_and(|name| team_open(&mut self.parties.runs, &four, &name)) {
                    self.parties_changed(now);
                }
            }
            self.parties.cards.clear();
            self.parties.last.clear();
        }
    }

    fn card_read(&mut self) {
        let Some(i) = self.parties.cards.iter().position(|c| c.pic.is_some()) else { return };
        let k = self.parties.cards[i].k;
        let Some((pic, left, c)) = self.parties.cards[i].pic.take() else { return };
        let (faces, b) = card_boxes(c, k * W, left);
        let id = format!("party{i}");
        let one = |im: Image| IndexMap::from([(id.clone(), im)]);
        let text = self.ocr.read(&one(prep::prep_grey(&pic, b, k * W / 2000.0, 3.0, 24)), &IndexMap::from([(id.clone(), 24)]), &one(prep::grey_crop(&pic, b, 48)));
        let name = clean_name(text.get(&id).map_or("", String::as_str));
        let places: Vec<Place> = faces.into_iter().map(|p| self.party_face(&pic, p)).collect();
        if !name.is_empty() && places.iter().any(|p| *p != Place::Unknown) {
            let total = self.name_reader().and_then(|r| alogs_reader::aniimo_page::plain_number(&pic, total_box(c.0, k, left), k, r));
            self.parties.cards[i].party = Some(Party { name, places, total, cp: None });
        }
    }

    /// The looks whose cards are all read, in their order. A card that isn't told parts the ones around it.
    fn cards_put_together(&mut self, open: bool, now: f64) {
        let before = list(&self.parties.runs);
        let mut cards = 0;
        while let Some(look) = self.parties.looks.first() {
            // (None: not known yet)
            let says = |c: &Card| match &c.party {
                _ if c.pic.is_some() => None,
                Some(p) if p.places.contains(&Place::Empty) && c.seen.1 - c.seen.0 < EMPTY_S => (!open || now - c.seen.1 > EMPTY_S).then_some(None),
                p => Some(p.clone()),
            };
            let Some(all) = look.iter().map(|&i| says(&self.parties.cards[i])).collect::<Option<Vec<_>>>() else { break };
            self.parties.looks.remove(0);
            cards += all.len();
            for run in all.split(Option::is_none) {
                merge(&mut self.parties.runs, run.iter().flatten().cloned().collect());
            }
        }
        if cards == 0 {
            return;
        }
        self.cps_from_builds(now);
        let after = list(&self.parties.runs);
        if after != before || self.parties.sent.is_none() && self.parties.changed_at.is_none() {
            self.parties.changed_at = Some(now);
        }
        let places = after.iter().flat_map(|p| &p.places);
        let said = (after.len(), places.filter(|p| **p == Place::Unknown).count());
        if self.parties.said != Some(said) {
            self.parties.said = Some(said);
            // (how many alone: the names are the player's own words)
            log::info!(target: "meter", "Battle Parties: {} cards came by, {} parties known in {} pieces, {} of their places not", self.parties.cards.len(), said.0, self.parties.runs.len(), said.1);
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

    /// Both lists as kept on this PC, as soon as it's known who plays.
    pub fn teams_known(&mut self, now: f64) {
        if self.parties.loaded && self.page.loaded {
            return;
        }
        let Some(uid) = self.uid.clone() else { return };
        self.parties_known(&uid);
        self.builds_known(&uid);
        self.page.site_since = Some(now);
        self.cps_from_builds(now);
    }

    /// `add_cps` with the builds known.
    pub fn cps_from_builds(&mut self, now: f64) {
        if add_cps(&mut self.parties.runs, &crate::aniimo_page::of_parties(&self.page.builds)) {
            self.parties_changed(now);
            log::info!(target: "meter", "Battle Parties: the CP of each one told by their builds");
        }
    }

    /// Something of the list was learned elsewhere (the open party's CPs: aniimo_page.rs).
    pub fn parties_changed(&mut self, now: f64) {
        self.parties.changed_at = Some(now);
        let runs = &self.parties.runs;
        if crate::aniimo_page::tidy(&mut self.page.builds, &|b| has(runs, &b.aniimo, b.cp)) {
            self.page.changed_at = Some(now);
        }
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
        if !due || !self.team_import() || self.cards_waiting() {
            return;
        }
        let Some(uid) = self.uid.clone() else { return };
        if self.parties.kept && !store_path(&self.env.data, &uid).exists() {
            return self.parties_known(&uid); // (forgotten in aLogs since it was read)
        }
        let all = list(&self.parties.runs);
        if all.is_empty() {
            self.parties.changed_at = None;
            return;
        }
        let taken = !self.site_waits(now) && (self.parties.sent.as_ref() == Some(&all) || self.submitter.as_ref().is_some_and(|s| s.battle_parties(&uid, payload(&all))));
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
