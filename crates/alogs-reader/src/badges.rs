//! The Badges of the Character screen (key I, its second tab): five paths at the left, and in the middle boxes that lie beside each
//! other, turned to with arrows. In a box each badge has its own place. The picture there is that of the highest level the player
//! has; a badge they don't have is a hole.

use crate::journal::{BoxF, End, Rgb, Sheet, Side, far, ink, said};
use crate::names::{NameReader, ink_of};
use alogs_pil::{Filter, Image, Mode};

pub const PATHS: usize = 5;
const HANG: (Side, End) = (Side::Middle, End::Half);

// ---- what the game has

/// One level of a badge: a badge of its own for the game. `loose`: its picture is a small one, where the game's own isn't at hand.
#[derive(Clone, Debug)]
pub struct Level {
    pub id: i64,
    pub art: Option<Image>,
    pub loose: bool,
    /// Its picture shimmers in all colours.
    pub prismatic: bool,
    /// Nobody can get it (yet).
    pub never: bool,
}

/// A badge in its place, the lowest level first.
#[derive(Clone, Debug, Default)]
pub struct Badge {
    pub levels: Vec<Level>,
}

/// One box of a path: which kind of the game's boxes it is, its big badge in the middle where it has one, and the others.
#[derive(Clone, Debug, Default)]
pub struct Case {
    pub kind: usize,
    pub big: Option<Badge>,
    pub badges: Vec<Badge>,
}

impl Case {
    /// Its badges in the order of their places, the big one first.
    pub fn all(&self) -> impl Iterator<Item = &Badge> {
        self.big.iter().chain(&self.badges)
    }
}

/// The five paths with their boxes, and the words on the three tabs of the Character screen: this is the second one's page.
#[derive(Clone, Debug, Default)]
pub struct Badges {
    pub paths: [Vec<Case>; PATHS],
    pub tabs: [String; 3],
}

/// Where a kind of box has its badges: the middle and the size of each picture, as the game's layouts have them.
struct Kind {
    big: Option<(f64, f64, f64)>,
    items: &'static [(f64, f64, f64)],
}

#[rustfmt::skip]
const KINDS: [Kind; 9] = [
    Kind { big: Some((1920.0, 1253.5, 414.0)), items: &[(1338.5, 1468.0, 247.0), (1507.0, 1063.0, 246.0), (1920.0, 889.0, 246.0), (2331.0, 1057.0, 246.0), (2501.5, 1473.5, 247.0), (1058.5, 1468.0, 247.0), (1125.5, 1137.5, 247.0), (1309.0, 865.0, 246.0), (1592.0, 667.0, 246.0), (1920.0, 608.0, 246.0), (2244.0, 679.0, 246.0), (2526.5, 861.5, 247.0), (2710.5, 1141.5, 247.0), (2777.0, 1469.0, 246.0)] },
    Kind { big: None, items: &[(1920.0, 1076.0, 732.0)] },
    Kind { big: None, items: &[(1392.0, 758.5, 414.0), (1099.0, 1080.0, 414.0), (1392.0, 1401.0, 414.0), (2448.0, 758.5, 414.0), (2741.0, 1080.0, 414.0), (2448.0, 1401.0, 414.0)] },
    Kind { big: None, items: &[(1392.0, 758.5, 414.0), (1099.0, 1080.0, 414.0), (1392.0, 1401.0, 414.0), (2448.0, 758.5, 414.0), (2741.0, 1080.0, 414.0), (2448.0, 1401.0, 414.0), (1920.0, 1080.0, 414.0)] },
    Kind { big: None, items: &[(1204.5, 984.0, 571.0), (1921.5, 991.5, 571.0), (2645.5, 991.5, 571.0)] },
    Kind { big: None, items: &[(1604.0, 857.5, 572.0), (1158.5, 1301.5, 571.0), (2244.0, 857.5, 572.0), (2693.5, 1301.5, 571.0)] },
    Kind { big: None, items: &[(1440.0, 694.5, 414.0), (1075.0, 875.0, 414.0), (1075.0, 1285.0, 414.0), (1440.0, 1464.0, 414.0), (2400.0, 694.5, 414.0), (2752.0, 887.0, 414.0), (2765.0, 1285.0, 414.0), (2400.0, 1464.0, 414.0), (1920.0, 1080.0, 414.0)] },
    Kind { big: None, items: &[(1920.0, 1076.0, 732.0)] },
    Kind { big: None, items: &[(1920.0, 1080.0, 572.0), (1086.0, 870.0, 328.0), (1410.0, 735.0, 328.0), (2419.0, 702.0, 328.0), (2755.0, 874.0, 328.0), (2757.0, 1291.0, 328.0), (2419.0, 1453.0, 328.0), (1422.0, 1454.0, 328.0), (1088.0, 1280.0, 328.0)] },
];
/// The boxes stand around this place on the page, so much larger than in their layouts.
const CENTRE: (f64, f64) = (2070.0, 1174.0);
const LARGER: f64 = 1.2;

fn on_page((x, y, size): (f64, f64, f64)) -> (f64, f64, f64) {
    (CENTRE.0 + LARGER * (x - 1920.0), CENTRE.1 + LARGER * (y - 1080.0), LARGER * size)
}

// ---- the pictures

/// Pictures are compared this much smaller than on a 4K screen: then it makes no difference how large the window is.
const SMALLER: f64 = 3.0;
/// So much a picture differs at most from the one it is, in the middle of all its points and colours: measured up to 11 in the
/// smallest window; a prismatic one shimmers, up to 20. Another level's differs by 3 more at least, and a hole by 120.
const FITS: f64 = 15.0;
const FITS_PRISMATIC: f64 = 27.0;
const FITS_LOOSE: f64 = 45.0;
const AHEAD: f64 = 2.2;
const HOLE: f64 = 75.0;
const THREADS: usize = 4;

/// A level's picture at its place's size: the points that are all its own, and their colours.
#[derive(Clone, Debug)]
struct Look {
    points: Vec<(u32, Rgb)>,
    fits: f64,
    shimmers: bool,
}

#[derive(Clone, Debug)]
struct Place {
    at: (f64, f64, f64),
    side: usize,
    levels: Vec<Option<Look>>,
}

/// The boxes with their pictures made ready to be compared.
#[derive(Clone, Debug, Default)]
pub struct Ready {
    paths: [Vec<Vec<Place>>; PATHS],
}

impl Ready {
    pub fn of(b: &Badges) -> Ready {
        Ready { paths: std::array::from_fn(|p| b.paths[p].iter().map(places).collect()) }
    }
}

fn places(case: &Case) -> Vec<Place> {
    let Some(kind) = KINDS.get(case.kind) else { return vec![] };
    let big = case.big.iter().zip(kind.big);
    big.chain(case.badges.iter().zip(kind.items.iter().copied())).map(|(badge, at)| {
        let at = on_page(at);
        let side = (at.2 / SMALLER).round() as usize;
        Place { at, side, levels: badge.levels.iter().map(|l| look(l, side)).collect() }
    }).collect()
}

fn look(level: &Level, side: usize) -> Option<Look> {
    let small = level.art.as_ref()?.convert(Mode::Rgba).resize(side, side, Some(if level.loose { Filter::Bicubic } else { Filter::Box }));
    let points = small.data.chunks_exact(4).enumerate().filter(|(_, p)| p[3] > 240).map(|(i, p)| (i as u32, [p[0], p[1], p[2]])).collect::<Vec<_>>();
    let fits = if level.loose { FITS_LOOSE } else if level.prismatic { FITS_PRISMATIC } else { FITS };
    (points.len() > 200).then_some(Look { points, fits, shimmers: level.prismatic })
}

/// What stands in a badge's place.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Seen {
    Hole,
    /// The badge, at this level (0 is the lowest).
    Level(usize),
    Unclear,
}

/// How light the picture in a place is, and whether it shimmers by itself.
pub type Light = (f64, bool);

fn seen(im: &Image, s: &Sheet, p: &Place) -> (Seen, Light) {
    const NO: Light = (0.0, false);
    let (x, y, size) = p.at;
    let ((x0, y0), (x1, y1)) = (s.at(HANG, x - size / 2.0, y - size / 2.0), s.at(HANG, x + size / 2.0, y + size / 2.0));
    let (w, h) = (im.width as f64, im.height as f64);
    if x0 < 0.0 || y0 < 0.0 || x1 > w || y1 > h {
        return (Seen::Unclear, NO);
    }
    let larger = x1 - x0 < p.side as f64;
    // (only its own part of the picture is resized: a whole one is copied for that first)
    let (left, top) = (x0.floor(), y0.floor());
    let part = im.crop_i(left as i64, top as i64, x1.ceil() as i64, y1.ceil() as i64).convert(Mode::Rgb);
    let Ok(here) = part.try_resize_full(p.side, p.side, Some(if larger { Filter::Bilinear } else { Filter::Box }), Some([x0 - left, y0 - top, x1 - left, y1 - top]), None) else { return (Seen::Unclear, NO) };
    let differs = |l: &Look| {
        let sum: u64 = l.points.iter().map(|(i, c)| { let q = &here.data[*i as usize * 3..][..3]; (0..3).map(|k| u64::from(q[k].abs_diff(c[k]))).sum::<u64>() }).sum();
        sum as f64 / (3 * l.points.len()) as f64
    };
    let all: Vec<Option<f64>> = p.levels.iter().map(|l| l.as_ref().map(differs)).collect();
    if all.iter().any(Option::is_none) {
        // (a level whose picture isn't known: nothing is said but that none is there)
        return (if !all.is_empty() && all.iter().flatten().all(|d| *d >= HOLE) && dark(&here, 50) { Seen::Hole } else { Seen::Unclear }, NO);
    }
    let mut order: Vec<(f64, usize)> = all.into_iter().flatten().enumerate().map(|(i, d)| (d, i)).collect();
    order.sort_by(|a, b| a.0.total_cmp(&b.0));
    let light = |l: &Look| l.points.iter().flat_map(|(i, _)| &here.data[*i as usize * 3..][..3]).map(|v| f64::from(*v)).sum::<f64>() / (3 * l.points.len()) as f64;
    match order[..] {
        [] => (Seen::Unclear, NO),
        [(d, _), ..] if d >= HOLE => (if dark(&here, 50) { Seen::Hole } else { Seen::Unclear }, NO),
        [(d, i), ref rest @ ..] if rest.first().is_none_or(|n| n.0 - d >= AHEAD) => match &p.levels[i] {
            Some(l) if d <= l.fits => (Seen::Level(i), (light(l), l.shimmers)),
            _ => (Seen::Unclear, NO),
        },
        _ => (Seen::Unclear, NO),
    }
}

/// A box's places, read by several threads: on a 4K screen they are 2 million points.
fn all_seen(im: &Image, s: &Sheet, places: &[Place]) -> Vec<(Seen, Light)> {
    std::thread::scope(|t| {
        let some = |p| t.spawn(move || <[Place]>::iter(p).map(|p| seen(im, s, p)).collect::<Vec<_>>());
        let all: Vec<_> = places.chunks(places.len().div_ceil(THREADS).max(1)).map(some).collect();
        all.into_iter().flat_map(|j| j.join().expect("a badge's place is read")).collect()
    })
}

/// Only the cloth of the box and the dark holes in it: less than one point in so many is light.
fn dark(here: &Image, one_in: usize) -> bool {
    let n = here.width * here.height;
    here.data.chunks_exact(3).filter(|p| p.iter().max().is_some_and(|v| *v > 100)).count() * one_in < n
}

// ---- the page

/// The five signs at the left, and the band behind the chosen one: its blue, and where nothing is chosen.
const SIGN_X: f64 = 243.0;
const SIGNS: [f64; PATHS] = [686.0, 927.0, 1160.0, 1405.0, 1643.0];
const BLUE: [f64; PATHS] = [187.0, 175.0, 162.0, 130.0, 129.0];
/// The cloth of the box near its four corners.
const CLOTH: [((f64, f64), Rgb); 4] = [((780.0, 460.0), [42, 43, 62]), ((3320.0, 460.0), [43, 44, 63]), ((780.0, 1910.0), [37, 37, 49]), ((3320.0, 1910.0), [39, 39, 51])];
/// The arrows to the box before and the one behind: the middle of each.
const ARROWS: [(f64, f64); 2] = [(716.0, 1168.5), (3423.0, 1168.5)];
/// The tabs of the Character screen, at its upper right.
const TABS: [f64; 3] = [2519.0, 2990.0, 3464.0];
const TAB_Y: f64 = 121.0;
const TAB_HANG: (Side, End) = (Side::Right, End::Top);
/// Where the badges of all boxes lie, and one light point in so many is less than a single badge has: a box's title has half of that.
const INSIDE: BoxF = (830.0, 480.0, 3270.0, 1880.0);
const LIGHT: usize = 90;

/// The page as it stands there.
#[derive(Clone, Debug)]
pub struct Page {
    pub path: usize,
    /// There is a box before this one, and one behind it.
    pub before: bool,
    pub behind: bool,
    /// Which of the path's boxes it is, and what stands in each of its places, the big one first. None: nothing in it is one of
    /// their badges.
    pub case: Option<(usize, Vec<Seen>)>,
    /// How light each of them is: a badge glows as it comes in.
    pub light: Vec<Light>,
    /// And nothing else lies there either: no other path's box, and none that is still moving.
    pub bare: bool,
}

/// A page that only glows is the same one.
impl PartialEq for Page {
    fn eq(&self, o: &Page) -> bool {
        (self.path, self.before, self.behind, self.bare, &self.case) == (o.path, o.before, o.behind, o.bare, &o.case)
    }
}

fn mean(im: &Image) -> Rgb {
    let n = (im.width * im.height).max(1) as u64;
    std::array::from_fn(|k| (im.data.chunks_exact(3).map(|p| u64::from(p[k])).sum::<u64>() / n) as u8)
}

pub fn page(im: &Image, s: &Sheet, ready: &Ready) -> Option<Page> {
    let colour = |x: f64, y: f64, w: f64, h: f64| mean(&s.part(im, HANG, (x - w, y - h, x + w, y + h)));
    if !CLOTH.iter().all(|((x, y), c)| far(colour(*x, *y, 20.0, 10.0), *c) <= 14) {
        return None;
    }
    let chosen: Vec<usize> = (0..PATHS).filter(|p| f64::from(colour(65.0, SIGNS[*p], 40.0, 50.0)[2]) < BLUE[*p] * 0.66).collect();
    let [path] = chosen[..] else { return None };
    let arrow = |(x, y): (f64, f64)| {
        let part = s.part(im, HANG, (x - 26.0, y - 30.0, x + 26.0, y + 30.0));
        part.data.chunks_exact(3).filter(|p| p.iter().min().is_some_and(|v| *v >= 190)).count() >= 700
    };
    // which box it is, its own badges say
    let here = |v: &Vec<Seen>| v.iter().filter(|s| matches!(s, Seen::Level(_))).count();
    let (mut case, mut light): (Option<(usize, Vec<Seen>)>, Vec<Light>) = (None, vec![]);
    for (i, places) in ready.paths[path].iter().enumerate() {
        let (v, l) = all_seen(im, s, places).into_iter().unzip();
        let n = here(&v);
        if n > case.as_ref().map_or(0, |c| here(&c.1)) {
            (case, light) = (Some((i, v)), l);
        }
        // (two of them in their places are no coincidence)
        if n >= 2 {
            break;
        }
    }
    let bare = case.is_none() && dark(&s.part(im, HANG, INSIDE), LIGHT);
    Some(Page { path, before: arrow(ARROWS[0]), behind: arrow(ARROWS[1]), case, light, bare })
}

/// Which tab of the Character screen is open, told by the words on all three.
pub fn open_tab(im: &Image, s: &Sheet, words: &[String; 3], r: &NameReader) -> Option<usize> {
    let drawn: Vec<Option<Image>> = words.iter().map(|w| r.drawn(w)).collect();
    let texts: Vec<(&str, Option<&Image>)> = words.iter().zip(&drawn).map(|(w, d)| (w.as_str(), d.as_ref())).collect();
    let mut open = None;
    for (i, x) in TABS.iter().enumerate() {
        let b: BoxF = (x - 190.0, TAB_Y - 38.0, x + 190.0, TAB_Y + 38.0);
        let part = s.part(im, TAB_HANG, b);
        let ground = mean(&s.part(im, TAB_HANG, (x - 150.0, 92.0, x - 110.0, 108.0)));
        let chosen = ground.iter().all(|v| *v < 110);
        let line = ink(&part, if chosen { [255, 255, 255] } else { [62, 63, 80] }).and_then(|m| ink_of(&m))?;
        if said(&line, &texts, r) != Some(i) {
            return None;
        }
        if chosen && open.replace(i).is_some() {
            return None;
        }
    }
    open
}

// ---- where to click

pub fn tab_at(s: &Sheet, i: usize) -> (f64, f64) {
    s.at(TAB_HANG, TABS[i], TAB_Y)
}

pub fn path_at(s: &Sheet, path: usize) -> (f64, f64) {
    s.at(HANG, SIGN_X, SIGNS[path])
}

pub fn arrow_at(s: &Sheet, behind: bool) -> (f64, f64) {
    let (x, y) = ARROWS[usize::from(behind)];
    s.at(HANG, x, y)
}

/// Where the pointer is in nothing's way.
pub fn rest_at(s: &Sheet) -> (f64, f64) {
    s.at((Side::Middle, End::Top), 1500.0, 230.0)
}
