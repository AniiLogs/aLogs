//! The game's Aniimo page (menu > Aniimo > Combat): what it shows of the chosen Aniimo, for the Team Builder's import.
//!
//! The rule here: only what is certain. Nothing is read by the player's own names (Aniimo and parties can be renamed) or by
//! words (13 languages): an Aniimo is known by its portrait and its skills' pictures, everything else are digits, colours
//! and the game's own signs. What doesn't fit clearly is None ("not read"), never the likeliest guess.
//!
//! The page: at the left the open Battle Party's name and its four Aniimo with level and CP; in the middle the storage; at the
//! right a panel about the chosen Aniimo with three tabs. Its first tab has level, CP, the six stats with their potentials,
//! Star-Up, personality and gender; the second one the held item and the skills.

use crate::bar::px;
use crate::icons::{Icons, KitSkill};
use crate::icons_extract::{ELEMENT_PREFIX, ELEMENTS, LETTER_PREFIX, LETTERS, PETAL_OFF, PETAL_ON};
use crate::names::{NameReader, characters_at};
use alogs_pil::{Filter, Image, Mode};
use std::collections::HashMap;

type Rgb = [u8; 3];
type BoxF = (f64, f64, f64, f64);

/// Where the page is in a window's picture. All places below are px of a 3840x2160 screen, x from the left end of the 16:9
/// picture at that edge of the window its part hangs at.
#[derive(Clone, Copy, Debug)]
pub struct Page {
    /// Pixels here to one of a 4K screen.
    pub k: f64,
    pub left: f64,
    pub middle: f64,
    pub right: f64,
    /// Where the page's upper end is (0; above the picture where that is only a part of the window).
    pub top: f64,
}

impl Page {
    pub fn at(&self, edge: f64, b: BoxF) -> BoxF {
        (edge + b.0 * self.k, self.top + b.1 * self.k, edge + b.2 * self.k, self.top + b.3 * self.k)
    }
    /// The box around a middle, `w` and `h` its half sides.
    fn around(&self, edge: f64, (x, y): (f64, f64), w: f64, h: f64) -> BoxF {
        self.at(edge, (x - w, y - h, x + w, y + h))
    }
    fn dot(&self, im: &Image, edge: f64, x: f64, y: f64) -> Rgb {
        px(im, (edge + x * self.k) as i64, (self.top + y * self.k) as i64)
    }
    /// The part `b` of the page (at `edge`) as it would be on a 4K screen, and where the page is in it: everything below is read
    /// from such a part, so a window of any size is read by the same places and limits.
    pub fn part(&self, im: &Image, edge: f64, b: BoxF) -> (Image, Page) {
        let (x0, y0, x1, y1) = whole(self.at(edge, b));
        let part = im.crop_i(x0, y0, x1, y1).convert(Mode::Rgb);
        let (w, h) = ((b.2 - b.0).round() as usize, (b.3 - b.1).round() as usize);
        let part = match part.width.cmp(&w) {
            std::cmp::Ordering::Less => part.resize(w, h, Some(Filter::Bicubic)),
            std::cmp::Ordering::Equal => part,
            std::cmp::Ordering::Greater => part.resize(w, h, Some(Filter::Box)),
        };
        let shift = |e: f64| (e - edge) / self.k - b.0;
        (part, Page { k: 1.0, left: shift(self.left), middle: shift(self.middle), right: shift(self.right), top: -b.1 })
    }
}

/// The panel's tabs that are read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tab {
    Stats,
    Skills,
}

/// The panel's tabs along their upper edge, above their signs: the open one is white there, the others grey. (The third says
/// nothing that isn't on the first two.)
const TABS: [(Option<Tab>, [f64; 2]); 3] = [(Some(Tab::Stats), [2884.0, 3060.0]), (Some(Tab::Skills), [3166.0, 3232.0]), (None, [3340.0, 3404.0])];
const TAB_Y: f64 = 293.0;
/// The panel's white head, under the tabs.
const HEAD_Y: f64 = 374.0;
const HEAD_X: [f64; 4] = [2920.0, 3040.0, 3220.0, 3420.0];

const LEVEL: (f64, f64) = (3574.0, 476.5);
const CP: BoxF = (3476.0, 628.0, 3670.0, 685.0);
/// The six stats in the order used everywhere here: HP, ATK, P.DEF, REGEN, M.DEF, BREAK. The number's middle, and the middle
/// of the round sign with its potential.
pub const STATS: usize = 6;
const NUMBERS: [(f64, f64); STATS] = [(3283.5, 995.0), (3534.5, 1120.0), (3535.0, 1414.0), (3284.0, 1520.0), (3032.5, 1408.0), (3032.0, 1118.0)];
const NODES: [(f64, f64); STATS] = [(3284.0, 1050.0), (3437.3, 1143.5), (3437.3, 1314.8), (3284.0, 1410.0), (3130.3, 1314.8), (3130.3, 1143.5)];
/// The most a potential can be (pet_prop_level_max): then the sign shows a crown in place of the number.
pub const POTENTIAL_MAX: i64 = 20;
const LETTER_X: [f64; 4] = [2911.3, 2963.4, 3015.4, 3067.4];
const LETTER_Y: f64 = 749.0;
/// Half the side a letter's picture is drawn with, as wide as the round sign around it.
const LETTER_R: f64 = 23.0;
/// The Star-Up sign: its middle, half the side of the square compared, px to one of its layout's units, the disc behind it.
const STAR: (f64, f64) = (2908.0, 439.0);
const STAR_R: f64 = 34.0;
const STAR_UNIT: f64 = 0.2825;
const STAR_DISC: f64 = 26.0;
const DISC: Rgb = [221, 218, 235];
const HEAD: Rgb = [250, 249, 245];
const NAME_Y: (f64, f64) = (402.0, 470.0);
const NAME_X: (f64, f64) = (2948.0, 3470.0);
/// The ribbon that says how good it is, right of its word.
const RIBBON: [(f64, f64); 4] = [(3180.0, 632.0), (3180.0, 676.0), (3262.0, 640.0), (3262.0, 668.0)];
/// Along its upper edge, over the word however long that is; and the ground above and below it.
const RIBBON_TOP: [(f64, f64); 4] = [(3180.0, 625.0), (3210.0, 625.0), (3240.0, 625.0), (3262.0, 625.0)];
const RIBBON_GROUND: [(f64, f64); 4] = [(3180.0, 604.0), (3262.0, 604.0), (3180.0, 708.0), (3262.0, 708.0)];

fn lum(p: Rgb) -> i32 {
    (299 * i32::from(p[0]) + 587 * i32::from(p[1]) + 114 * i32::from(p[2])) / 1000
}
fn far(a: Rgb, b: Rgb) -> i32 {
    (0..3).map(|c| (i32::from(a[c]) - i32::from(b[c])).abs()).max().unwrap_or(0)
}
fn median(mut v: Vec<Rgb>) -> Rgb {
    let mut out = [0; 3];
    for (c, o) in out.iter_mut().enumerate() {
        v.sort_unstable_by_key(|p| p[c]);
        *o = v.get(v.len() / 2).map_or(0, |p| p[c]);
    }
    out
}
fn whole(b: BoxF) -> (i64, i64, i64, i64) {
    (b.0.round() as i64, b.1.round() as i64, b.2.round() as i64, b.3.round() as i64)
}

/// The ground a text stands on: the middle colour of its box's first and last lines.
fn ground(im: &Image, b: BoxF) -> Rgb {
    let (x0, y0, x1, y1) = whole(b);
    median((x0..x1).flat_map(|x| [y0, y0 + 1, y1 - 2, y1 - 1].map(|y| px(im, x, y))).collect())
}

/// A box's text, white on black: what is nearer to the text's colour than to the ground. None without text that stands out.
fn ink(im: &Image, b: BoxF, ground: Rgb, lighter: bool, least: i32) -> Option<Image> {
    ink_within(im, b, ground, lighter, least, 50)
}

/// As `ink`, of all that is no further from the text's colour than `share` percent of the way to the ground.
fn ink_within(im: &Image, b: BoxF, ground: Rgb, lighter: bool, least: i32, share: i32) -> Option<Image> {
    let (x0, y0, x1, y1) = whole(b);
    if x1 - x0 < 6 || y1 - y0 < 6 {
        return None;
    }
    let sign = if lighter { 1 } else { -1 };
    let all: Vec<Rgb> = (y0..y1).flat_map(|y| (x0..x1).map(move |x| (x, y))).map(|(x, y)| px(im, x, y)).collect();
    let mut order: Vec<Rgb> = all.clone();
    order.sort_unstable_by_key(|p| -sign * lum(*p));
    order.truncate((all.len() / 25).max(5));
    let text = median(order);
    if (lum(text) - lum(ground)) * sign < least {
        return None;
    }
    let near = far(text, ground) * share / 100;
    Some(Image::from_raw(Mode::L, (x1 - x0) as usize, (y1 - y0) as usize, all.iter().map(|p| if far(*p, text) < near { 255 } else { 0 }).collect()))
}

/// A number alone at the right end of a box of any screen (`k` of its px are one of a 4K screen), dark or light on plain ground.
pub fn plain_number(im: &Image, b: BoxF, k: f64, r: &NameReader) -> Option<i64> {
    plain_count(im, b, k, r).filter(|&n| n > 0)
}

/// `plain_number` where it can be 0.
pub fn plain_count(im: &Image, b: BoxF, k: f64, r: &NameReader) -> Option<i64> {
    let whole_box = (0.0, 0.0, (b.2 - b.0) / k, (b.3 - b.1) / k);
    let (part, _) = Page { k, left: b.0, middle: b.0, right: b.0, top: b.1 }.part(im, b.0, whole_box);
    let all = (0.0, 0.0, part.width as f64, part.height as f64);
    let ground = median((0..part.width as i64).flat_map(|x| [px(&part, x, 1), px(&part, x, part.height as i64 - 2)]).collect());
    [false, true].into_iter().find_map(|lighter| r.number_in(&ink(&part, all, ground, lighter, 40)?, AHEAD, true, false))
}

/// How clear the best digit has to be ahead of the next one.
const AHEAD: f64 = 0.05;

/// Which of the panel's tabs is open; None where the panel isn't there (or not as it's known here), or with its third tab.
pub fn tab(im: &Image, p: &Page) -> Option<Tab> {
    let white = |c: Rgb| c.iter().all(|&v| v >= 236) && far(c, [c[0]; 3]) <= 14;
    if !HEAD_X.iter().all(|&x| white(p.dot(im, p.right, x, HEAD_Y))) {
        return None;
    }
    let mut open = None;
    for (tab, xs) in TABS {
        let c = xs.map(|x| p.dot(im, p.right, x, TAB_Y));
        if c.iter().all(|&c| white(c)) {
            if open.replace(tab).is_some() {
                return None;
            }
        } else if !c.iter().all(|&c| lum(c) <= 232) {
            return None;
        }
    }
    open.flatten()
}

/// The chosen Aniimo's level and CP, in the panel's head. (While a catch is being checked the CP is "???": None.)
pub fn level_and_cp(im: &Image, p: &Page, r: &NameReader) -> Option<(i64, i64)> {
    let b = p.around(p.right, LEVEL, 46.0, 31.0);
    let level = r.number_in(&ink(im, b, ground(im, b), false, 90)?, AHEAD, false, false)?;
    let b = p.at(p.right, CP);
    let cp = r.number_in(&ink(im, b, ground(im, b), false, 90)?, AHEAD, true, false)?;
    ((1..=100).contains(&level) && cp > 0).then_some((level, cp))
}

/// The six stats as numbers.
pub fn stats(im: &Image, p: &Page, r: &NameReader) -> Option<[i64; STATS]> {
    let mut out = [0; STATS];
    for (at, o) in NUMBERS.into_iter().zip(&mut out) {
        let b = p.around(p.right, at, 76.0, 25.0);
        *o = r.number_in(&ink(im, b, ground(im, b), false, 60)?, AHEAD, false, false)?;
    }
    Some(out)
}

/// How much this mask is the crown in a full potential's sign: the share its outline, laid over the drawn part, has in common
/// with it.
fn crown(mask: &Image) -> f64 {
    const LINE: [(f64, f64); 7] = [(0.0, 0.16), (0.28, 0.36), (0.5, 0.0), (0.72, 0.36), (1.0, 0.16), (0.9, 1.0), (0.1, 1.0)];
    let Some(b) = mask.getbbox() else { return 0.0 };
    let (w, h) = ((b.2 - b.0) as f64, (b.3 - b.1) as f64);
    if h < 5.0 || !(1.0..1.45).contains(&(w / h)) {
        return 0.0;
    }
    let inside = |x: f64, y: f64| {
        let mut on = false;
        for (i, &(x1, y1)) in LINE.iter().enumerate() {
            let (x2, y2) = LINE[(i + 1) % LINE.len()];
            if (y1 > y) != (y2 > y) && x < (x2 - x1) * (y - y1) / (y2 - y1) + x1 {
                on = !on;
            }
        }
        on
    };
    let (mut both, mut one) = (0u32, 0u32);
    for y in b.1..b.3 {
        for x in b.0..b.2 {
            let (a, c) = (mask.data[y * mask.width + x] != 0, inside((x - b.0) as f64 / w + 0.5 / w, (y - b.1) as f64 / h + 0.5 / h));
            both += u32::from(a && c);
            one += u32::from(a || c);
        }
    }
    both as f64 / f64::from(one.max(1))
}

/// The potential in one round sign: dark with a yellow number once it was trained, white with a dark one before, a crown at
/// the most.
fn potential(im: &Image, p: &Page, r: &NameReader, at: (f64, f64)) -> Option<i64> {
    // the sign's own ground: a ring inside its edge, outside the number
    let ring: Vec<Rgb> = (0..24).map(|i| f64::from(i) * std::f64::consts::TAU / 24.0).map(|a| p.dot(im, p.right, at.0 + 20.5 * a.cos(), at.1 + 20.5 * a.sin())).collect();
    let ground = median(ring);
    let trained = match lum(ground) {
        0..=115 => true,
        228..=255 => false,
        _ => return None,
    };
    let mut mask = ink(im, p.around(p.right, at, 18.0, 15.0), ground, trained, 80)?;
    let (w, h) = (mask.width, mask.height);
    for (i, v) in mask.data.iter_mut().enumerate() {
        if ((i % w) as f64 + 0.5 - w as f64 / 2.0).hypot((i / w) as f64 + 0.5 - h as f64 / 2.0) > 20.5 * p.k {
            *v = 0;
        }
    }
    if trained && crown(&mask) >= 0.85 {
        return Some(POTENTIAL_MAX);
    }
    r.number_in(&mask, AHEAD, false, false).filter(|n| (0..POTENTIAL_MAX).contains(n))
}

/// All six potentials, or None when one of them isn't clear.
pub fn potentials(im: &Image, p: &Page, r: &NameReader) -> Option<[i64; STATS]> {
    let mut out = [0; STATS];
    for (at, o) in NODES.into_iter().zip(&mut out) {
        *o = potential(im, p, r, at)?;
    }
    Some(out)
}

/// How alike two square RGB pictures are where `seen` says so (x and y in shares of their half side, from the middle), -1 to 1:
/// all three colours together, each around its own mean. (`icons::ncc` counts in whole steps of 8 bits, too coarse for signs of
/// few flat colours.)
fn alike(a: &Image, b: &Image, seen: impl Fn(f64, f64) -> bool) -> f64 {
    let half = a.width as f64 / 2.0;
    let at: Vec<usize> = (0..a.width * a.height)
        .filter(|i| seen(((i % a.width) as f64 + 0.5 - half) / half, ((i / a.width) as f64 + 0.5 - half) / half))
        .collect();
    let n = at.len().max(1) as f64;
    let (mut ab, mut aa, mut bb) = (0.0, 0.0, 0.0);
    for c in 0..3 {
        let (ma, mb) = at.iter().fold((0.0, 0.0), |m, i| (m.0 + f64::from(a.data[i * 3 + c]) / n, m.1 + f64::from(b.data[i * 3 + c]) / n));
        for i in &at {
            let (x, y) = (f64::from(a.data[i * 3 + c]) - ma, f64::from(b.data[i * 3 + c]) - mb);
            ab += x * y;
            aa += x * x;
            bb += y * y;
        }
    }
    ab / ((aa * bb).sqrt() + 1e-6)
}

/// So far ahead of the next one a picture has to be; nearer than that, the two are compared where they differ.
const ART_AHEAD: f64 = 0.1;
/// So many points each way are compared of a picture.
const GRID: usize = 40;

/// A place as it looks, and a little beside it each way: the game's art isn't drawn on whole px in every window.
fn looks(im: &Image, b: BoxF) -> Vec<Image> {
    let step = (b.2 - b.0) / GRID as f64;
    (-1..=1)
        .flat_map(|y| (-1..=1).map(move |x| (f64::from(x) * step, f64::from(y) * step)))
        .map(|(dx, dy)| im.crop(b.0 + dx, b.1 + dy, b.2 + dx, b.3 + dy).convert(Mode::Rgb).resize(GRID, GRID, Some(Filter::Bilinear)))
        .collect()
}

/// A picture of the game's art on this ground, as big as `looks`.
fn drawn(art: &Image, ground: Rgb) -> Image {
    let mut on = Image::new(Mode::Rgba, GRID, GRID, &[ground[0], ground[1], ground[2], 255]);
    on.alpha_composite(&art.resize(GRID, GRID, Some(Filter::Box)), 0, 0);
    on.convert(Mode::Rgb)
}

/// Of two pictures that are nearly the same: is the place clearly this one and not the other, where the two differ?
fn rather(look: &Image, this: &Image, other: &Image, seen: impl Fn(f64, f64) -> bool) -> bool {
    let half = GRID as f64 / 2.0;
    let at = |im: &Image, i: usize| -> Rgb { [im.data[i * 3], im.data[i * 3 + 1], im.data[i * 3 + 2]] };
    let (mut n, mut to_this, mut to_other) = (0, 0, 0);
    for i in (0..GRID * GRID).filter(|i| seen(((i % GRID) as f64 + 0.5 - half) / half, ((i / GRID) as f64 + 0.5 - half) / half)) {
        let (a, b, l) = (at(this, i), at(other, i), at(look, i));
        if far(a, b) >= 40 {
            n += 1;
            to_this += far(l, a);
            to_other += far(l, b);
        }
    }
    n >= 12 && to_this * 2 <= to_other
}

/// The pictures that may lie at a place, the best one first: how well it fits (-1 to 1), at which of `looks`, its name and it.
/// Only those near the best, and none where that one doesn't fit well or one of them all is missing.
type Fit<'a> = (f64, usize, &'a str, Image);
fn fitting<'a>(looks: &[Image], ground: Rgb, names: impl Iterator<Item = &'a str>, ic: &Icons, least: f64, seen: impl Fn(f64, f64) -> bool + Copy) -> Option<Vec<Fit<'a>>> {
    let mut fits: Vec<Fit> = Vec::new();
    for name in names {
        let art = drawn(&ic.kit_picture(name)?, ground);
        let (fit, look) = looks.iter().enumerate().map(|(i, l)| (alike(l, &art, seen), i)).max_by(|a, b| a.0.total_cmp(&b.0))?;
        fits.push((fit, look, name, art));
    }
    fits.sort_by(|a, b| b.0.total_cmp(&a.0));
    let best = fits.first().map(|f| f.0).filter(|f| *f >= least)?;
    fits.retain(|f| best - f.0 < ART_AHEAD);
    Some(fits)
}

/// The picture that lies at a place, of those it can be: how well it fits (-1 to 1) and its name. None where it doesn't fit well,
/// where another one might be it as well, or where one of them is missing (without it there is no telling that it isn't that one).
pub fn picture_at<'a>(im: &Image, b: BoxF, ground: Rgb, names: impl Iterator<Item = &'a str>, ic: &Icons, least: f64, seen: impl Fn(f64, f64) -> bool + Copy) -> Option<(f64, String)> {
    let looks = looks(im, b);
    let fits = fitting(&looks, ground, names, ic, least, seen)?;
    let best = &fits[0];
    fits[1..].iter().all(|f| rather(&looks[best.1], &best.3, &f.3, seen)).then(|| (best.0, best.2.to_string()))
}

/// The personality as its letters ("ISFJ"): up to four round signs, one of each pair at most, in the game's own order.
pub fn personality(im: &Image, p: &Page, ic: &Icons) -> Option<String> {
    const PINK: Rgb = [232, 121, 179];
    const BLUE: Rgb = [106, 178, 238];
    let mut out = String::new();
    let mut ended = false;
    for x in LETTER_X {
        // the sign's own colour, near its edge
        let ring: Vec<Rgb> = (0..16).map(|i| f64::from(i) * std::f64::consts::TAU / 16.0).map(|a| p.dot(im, p.right, x + 19.5 * a.cos(), LETTER_Y + 19.5 * a.sin())).collect();
        let colour = median(ring);
        let (pink, blue) = (far(colour, PINK) <= 30, far(colour, BLUE) <= 30);
        if !pink && !blue {
            ended = true;
            continue;
        }
        if ended {
            return None;
        }
        let b = p.around(p.right, (x, LETTER_Y), LETTER_R, LETTER_R);
        let names: Vec<String> = LETTERS.chars().filter(|c| "infp".contains(*c) == pink).map(|c| format!("{LETTER_PREFIX}{c}")).collect();
        let sign = picture_at(im, b, colour, names.iter().map(String::as_str), ic, 0.7, |x, y| x.hypot(y) <= 0.85)?;
        out.push(sign.1.chars().last()?.to_ascii_uppercase());
    }
    // one of a pair at most, the pairs one after the other
    let pair = |c: char| ["EI", "SN", "TF", "JP"].iter().position(|p| p.contains(c)).unwrap_or(9);
    let pairs: Vec<usize> = out.chars().map(pair).collect();
    pairs.windows(2).all(|w| w[0] < w[1]).then_some(out)
}

/// The sign after the name, 'm' or 'f'; None where there is none (some Aniimo have no gender) or it can't be told.
pub fn gender(im: &Image, p: &Page) -> Option<char> {
    let (x0, y0, x1, y1) = whole(p.at(p.right, (NAME_X.0, NAME_Y.0, NAME_X.1, NAME_Y.1)));
    let mut found = None;
    for (sign, colour) in [('m', [90, 168, 254]), ('f', [253, 107, 179])] {
        // each column's pixels of just this colour
        let cols: Vec<usize> = (x0..x1).map(|x| (y0..y1).filter(|&y| far(px(im, x, y), colour) <= 16).count()).collect();
        let (Some(a), Some(b)) = (cols.iter().position(|&c| c > 0), cols.iter().rposition(|&c| c > 0)) else { continue };
        let (wide, all) = ((b + 1 - a) as f64 / p.k, cols.iter().sum::<usize>() as f64 / (p.k * p.k));
        // one sign as big as the game draws it, and nothing else of that colour in the line (a coloured name is wider)
        if (38.0..=56.0).contains(&wide) && (420.0..=1500.0).contains(&all) {
            if found.replace(sign).is_some() {
                return None;
            }
        } else if wide > 8.0 {
            return None;
        }
    }
    found
}

/// The Star-Up sign's parts for a stage: (x, y, turn in degrees), y down, in the layout's units.
fn petals(stage: usize) -> &'static [(f64, f64, f64)] {
    match stage {
        1 => &[(0.0, 0.0, 0.0)],
        2 => &[(0.0, -64.0, 0.0), (0.0, 64.0, 180.0)],
        3 => &[(0.0, -64.0, 0.0), (-56.5, 36.0, -120.0), (56.5, 36.0, 120.0)],
        4 => &[(0.0, -64.0, 0.0), (-64.0, 0.0, -90.0), (0.0, 64.0, 180.0), (64.0, 0.0, 90.0)],
        5 => &[(0.0, -64.0, 0.0), (-61.3, -17.3, -72.0), (-40.9, 53.3, -144.0), (40.9, 53.3, 144.0), (61.3, -17.3, 72.0)],
        _ => &[(0.0, -64.0, 0.0), (-56.5, -36.0, -60.0), (-56.5, 36.0, -120.0), (0.0, 64.0, 180.0), (56.5, 36.0, 120.0), (56.5, -36.0, 60.0)],
    }
}

/// One of the sign's part pictures, turned and laid at its place in an `n` pixels wide square (`unit`: pixels to one of the
/// layout's units).
fn lay(out: &mut Image, art: &Image, (px_, py, turn): (f64, f64, f64), unit: f64) {
    const PART: (f64, f64) = (96.0, 144.0);
    let n = out.width;
    let (s, c) = turn.to_radians().sin_cos();
    let mut part = Image::new(Mode::Rgba, n, n, &[0, 0, 0, 0]);
    for y in 0..n {
        for x in 0..n {
            // nine looks into the part's picture for each pixel, turned back
            let mut sum = [0u32; 4];
            for i in 0..9 {
                let (ox, oy) = (f64::from(i % 3) / 3.0 + 1.0 / 6.0, f64::from(i / 3) / 3.0 + 1.0 / 6.0);
                let (dx, dy) = ((x as f64 + ox - n as f64 / 2.0) / unit - px_, (y as f64 + oy - n as f64 / 2.0) / unit - py);
                let (u, v) = (dx * c + dy * s, -dx * s + dy * c);
                let (ax, ay) = ((u / PART.0 + 0.5) * art.width as f64, (v / PART.1 + 0.5) * art.height as f64);
                if ax >= 0.0 && ay >= 0.0 && ax < art.width as f64 && ay < art.height as f64 {
                    let q = art.px(ax as usize, ay as usize);
                    for b in 0..3 {
                        sum[b] += u32::from(q[b]) * u32::from(q[3]);
                    }
                    sum[3] += u32::from(q[3]);
                }
            }
            if sum[3] > 0 {
                part.px_mut(x, y).copy_from_slice(&[(sum[0] / sum[3]) as u8, (sum[1] / sum[3]) as u8, (sum[2] / sum[3]) as u8, (sum[3] / 9) as u8]);
            }
        }
    }
    out.alpha_composite(&part, 0, 0);
}

/// The Star-Up sign in front of the name: (stage, level in it), as the Team Builder counts them; (7, 0) is the full star.
/// Then how well it fits, and how far that is ahead of the next.
///
/// The signs of stage 1 to 6 are put together from the game's own two part pictures as the game does it (every part unlit, a
/// lit one over it); the full star shimmers in its own colours, so it's known by those: nothing else there is that blue.
pub fn star(im: &Image, p: &Page, ic: &Icons) -> Option<((i64, i64), f64, f64)> {
    const N: usize = 34;
    let (on, off) = (ic.kit_picture(PETAL_ON)?, ic.kit_picture(PETAL_OFF)?);
    let b = p.around(p.right, STAR, STAR_R, STAR_R);
    let step = p.k * STAR_R * 2.0 / N as f64;
    let looks: Vec<Image> = [(0.0, 0.0), (0.5, 0.0), (-0.5, 0.0), (0.0, 0.5), (0.0, -0.5)]
        .into_iter()
        .map(|(dx, dy)| im.crop(b.0 + dx * step, b.1 + dy * step, b.2 + dx * step, b.3 + dy * step).convert(Mode::Rgb).resize(N, N, Some(Filter::Box)))
        .collect();
    let blue = looks[0].data.chunks(3).filter(|c| i32::from(c[2]) - i32::from(c[0]) >= 100).count() as f64 / (N * N) as f64;
    if blue >= 0.08 {
        return Some(((7, 0), blue, blue));
    }
    let unit = STAR_UNIT * N as f64 / (2.0 * STAR_R);
    let mut ground = Image::new(Mode::Rgba, N, N, &[HEAD[0], HEAD[1], HEAD[2], 255]);
    for i in 0..N * N {
        let (x, y) = ((i % N) as f64 + 0.5 - N as f64 / 2.0, (i / N) as f64 + 0.5 - N as f64 / 2.0);
        if x.hypot(y) <= STAR_DISC * N as f64 / (2.0 * STAR_R) {
            ground.px_mut(i % N, i / N)[..3].copy_from_slice(&DISC);
        }
    }
    let mut fits: Vec<(f64, (i64, i64))> = Vec::new();
    for stage in 1..=6usize {
        let mut sign = ground.clone();
        for &at in petals(stage) {
            lay(&mut sign, &off, at, unit);
        }
        for lit in 0..=stage {
            if lit > 0 {
                lay(&mut sign, &on, petals(stage)[lit - 1], unit);
            }
            let flat = sign.convert(Mode::Rgb);
            fits.push((looks.iter().map(|l| alike(l, &flat, |x, y| x.hypot(y) <= 1.0)).fold(-1.0, f64::max), (stage as i64, lit as i64)));
        }
    }
    fits.sort_by(|a, b| b.0.total_cmp(&a.0));
    Some((fits[0].1, fits[0].0, fits[0].0 - fits[1].0))
}

/// How good it is, by the colour of the ribbon with the word for it under the head: 1 Common (green), 2 Good (blue), 3 Elite
/// (purple), 4 Perfect (yellow). None where no ribbon of one colour stands out from the ground above and below it.
pub fn grade(im: &Image, p: &Page) -> Option<i64> {
    let dots = |at: &[(f64, f64)]| -> Vec<Rgb> { at.iter().map(|&(x, y)| p.dot(im, p.right, x, y)).collect() };
    let yellow = |c: &Rgb| c[0] >= 244 && c[1] >= 226 && (120..=200).contains(&c[2]);
    if [&RIBBON[..], &RIBBON_TOP[..]].iter().any(|at| dots(at).iter().all(yellow)) {
        return Some(4);
    }
    let c = dots(&RIBBON_TOP);
    if c.iter().any(|o| far(*o, c[0]) > 8) || dots(&RIBBON_GROUND).iter().any(|g| far(*g, c[0]) < 24) {
        return None;
    }
    let [r, g, b] = c[0].map(i32::from);
    match () {
        () if b >= g + 30 && g >= r + 20 => Some(2),
        () if b >= r + 30 && r >= g + 20 => Some(3),
        () if g >= r + 30 && g >= b + 20 => Some(1),
        () => None,
    }
}

/// Where the game has a switch that shows the stats and potentials of the highest level instead of the real ones. It isn't
/// shown today: the place is empty ground.
const PREVIEW: BoxF = (3469.0, 1542.0, 3665.0, 1622.0);

/// Is there nothing at that place? (The panel's ground changes by a few steps there; anything drawn on it by far more.)
fn no_preview(im: &Image, p: &Page) -> bool {
    let (x0, y0, x1, y1) = whole(p.at(p.right, PREVIEW));
    let mut all: Vec<i32> = (y0..y1).flat_map(|y| (x0..x1).map(move |x| (x, y))).map(|(x, y)| lum(px(im, x, y))).collect();
    all.sort_unstable();
    let share = all.len() / 100;
    all.len() > 100 && all[all.len() - 1 - share] - all[share] <= 24
}

/// Everything of the panel's first tab.
#[derive(Clone, Debug, PartialEq)]
pub struct Stats {
    pub stats: Option<[i64; STATS]>,
    pub potential: Option<[i64; STATS]>,
    pub personality: Option<String>,
    pub gender: Option<char>,
    pub star: Option<(i64, i64)>,
    /// 1 Common, 2 Good, 3 Elite, 4 Perfect.
    pub grade: Option<i64>,
}

/// How clearly a Star-Up sign must fit, and be ahead of the next.
const STAR_FITS: f64 = 0.8;
const STAR_AHEAD: f64 = 0.03;

pub fn first_tab(im: &Image, p: &Page, r: &NameReader, ic: &Icons) -> Stats {
    let potential = potentials(im, p, r);
    // (six at their highest may be the preview: then neither they nor the stats say anything of this Aniimo)
    let real = potential != Some([POTENTIAL_MAX; STATS]) || no_preview(im, p);
    Stats {
        stats: stats(im, p, r).filter(|_| real),
        potential: potential.filter(|_| real),
        personality: personality(im, p, ic).filter(|l| !l.is_empty()),
        gender: gender(im, p),
        star: star(im, p, ic).filter(|s| s.0.0 == 7 || (s.1 >= STAR_FITS && s.2 >= STAR_AHEAD)).map(|s| s.0),
        grade: grade(im, p),
    }
}

/// The middles of the second tab's round signs: the skills on Q and E, and the Ultimate; half the side of the picture in each.
const SKILLS: [(f64, f64); 2] = [(3033.5, 1151.5), (3532.0, 1151.5)];
const ULTIMATE: (f64, f64) = (3283.0, 907.0);
const SKILL_R: f64 = 82.0;
const SKILL_DISC: Rgb = [99, 99, 113];
/// Under each of them stands its name on a light label: how far to each side it can go, and from where to where, from the sign's
/// middle (the trait's picture is not far under the Ultimate's). The label is as wide as its name, and the sign's own light lies
/// over a part of it; the letters have a colour of their own, and nothing else there is as dark.
const TITLE: (f64, f64) = (124.0, 99.0);
const TITLE_END: (f64, f64) = (172.0, 150.0);
const TITLE_GROUND: Rgb = [236, 237, 242];
const TITLE_INK: Rgb = [64, 64, 80];
/// At each skill's lower end hangs its element's sign, in the middle or left of another sign: their middles from the skill's, half
/// the side of its picture (the disc is smaller than that), and how well it must fit.
const ELEMENT_AT: [(f64, f64); 2] = [(1.5, 75.5), (-22.0, 75.0)];
const ELEMENT_R: f64 = 30.5;
const ELEMENT_FITS: f64 = 0.8;
/// The trait's round picture, in the middle of the three.
const TRAIT: (f64, f64) = (3284.0, 1151.0);
const TRAIT_R: f64 = 77.0;
const TRAIT_FITS: f64 = 0.85;
/// The middle of the diamond at the upper end of a Core skill's ring, above the sign's middle: light in an enhanced one, as dark
/// as the sign in one that isn't.
const DIAMOND_Y: f64 = -88.5;
/// The held item: its sign's middle, half the side of its picture, how far from the middle its coloured ring is.
const ITEM: (f64, f64) = (2996.0, 486.0);
const ITEM_R: f64 = 83.0;
const ITEM_RING: f64 = 76.0;
/// The line with the item's name and, at its end, its level ("+15"): it moves up where the sign of the item's contract hangs
/// under it, else it's in the middle. Above `NAME_TOP` there are letters only when it is up.
const ITEM_NAMES: [BoxF; 2] = [(3090.0, 420.0, 3660.0, 480.0), (3090.0, 451.5, 3660.0, 511.5)];
const NAME_TOP: f64 = 450.0;
/// How well an item's name must fit in the game's font, and how far ahead of every other item's (on real pages the right one
/// fits 0.71 to 0.82, with the next one 0.33 to 0.50 behind).
pub const NAME_FITS: f64 = 0.5;
pub const NAME_AHEAD: f64 = 0.15;
/// A Rare item can be raised so many levels, an Epic one twice and a Legendary one three times as many.
const LEVELS_EACH: i64 = 5;
/// How well a skill's picture must fit, and an item's (with its shadow on the light in its ring).
const SKILL_FITS: f64 = 0.85;
const ITEM_FITS: f64 = 0.7;

/// What the panel's second tab says; what isn't there wasn't clear.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Skills {
    /// The skills on Q and E, by the names of their pictures.
    pub skills: [Option<String>; 2],
    /// Their numbers in the game, where the name under the sign told: some Aniimo have two skills with one picture.
    pub ids: [Option<String>; 2],
    /// The trait, by the name of its picture.
    pub talent: Option<String>,
    pub ultimate: Option<String>,
    /// Is the Core skill enhanced? Only told where it is one of the two.
    pub core_up: Option<bool>,
    pub item: Option<Held>,
    /// It holds none, as the page says: that is something else than one that wasn't clear.
    pub no_item: bool,
}

impl Skills {
    /// Is nothing left to read of it, for an Aniimo with this kit? The same rule as the site's import and the app's page; and
    /// where the skills' names can be read (`names`), which of two with one picture a skill is has to be told too.
    pub fn told(&self, kit: &[KitSkill], names: bool) -> bool {
        let of = |icon: &str| -> Vec<&KitSkill> { kit.iter().filter(|k| k.icon == icon && (k.kind == "skill" || k.kind == "core")).collect() };
        let sure = |i: usize| self.skills[i].as_ref().is_some_and(|s| !names || self.ids[i].is_some() || of(s).windows(2).all(|w| w[0].id == w[1].id));
        // (a Core skill that can be enhanced is there twice: it and its enhanced one)
        let core = self.skills.iter().flatten().any(|s| of(s).iter().filter(|k| k.kind == "core").count() > 1);
        sure(0) && sure(1) && (self.item.is_some() || self.no_item) && (!core || self.core_up.is_some())
    }

    /// Is all of it told?
    pub fn whole(&self) -> bool {
        self.skills.iter().all(Option::is_some) && self.ultimate.is_some() && self.core_up.is_some() && (self.item.is_some() || self.no_item)
    }
}

/// A held item: its picture's name, its quality (3 Rare, 4 Epic, 5 Legendary) and its level.
#[derive(Clone, Debug, PartialEq)]
pub struct Held {
    pub icon: String,
    pub quality: i64,
    pub level: i64,
}

/// The part of a skill's sign its picture is seen in: the element's sign lies over its lower end, a label or the Core skill's
/// diamond over its upper one.
fn skill_seen(x: f64, y: f64) -> bool {
    x.hypot(y) <= 0.86 && (-0.78..=0.48).contains(&y)
}

/// The name on the label under a sign, its lines white on black: one, or two where it is too long for one; and is it cut off
/// (`…` at its end, which isn't in the picture then)?
fn title(im: &Image, p: &Page, at: (f64, f64)) -> Option<(Vec<Image>, bool)> {
    let end = if at.1 < SKILLS[0].1 { TITLE_END.1 } else { TITLE_END.0 };
    let b = p.at(p.right, (at.0 - TITLE.0, at.1 + TITLE.1, at.0 + TITLE.0, at.1 + end));
    let (x0, y0, x1, y1) = whole(b);
    let all: Vec<Rgb> = (y0..y1).flat_map(|y| (x0..x1).map(move |x| (x, y))).map(|(x, y)| px(im, x, y)).collect();
    if far(*all.iter().min_by_key(|c| lum(**c))?, TITLE_INK) > 48 {
        return None;
    }
    let half = far(TITLE_INK, TITLE_GROUND) / 2;
    let mask = Image::from_raw(Mode::L, (x1 - x0) as usize, (y1 - y0) as usize, all.iter().map(|c| if far(*c, TITLE_INK) < half { 255 } else { 0 }).collect());
    let (left, top, right, low) = mask.getbbox()?;
    let mask = mask.crop_i(left as i64, top as i64, right as i64, low as i64);
    let (w, high) = (mask.width, mask.height);
    let lit = |y: usize| mask.data[y * w..(y + 1) * w].iter().any(|&v| v > 127);
    // (a gap with much above it and below it; an accent over a letter isn't a line)
    let gap = (high / 3..high - high / 3).find(|&y| !lit(y));
    let part = |a: usize, b: usize| mask.crop_i(0, a as i64, w as i64, b as i64);
    let mut lines = gap.map_or_else(|| vec![part(0, high)], |y| vec![part(0, y), part(y, high)]);
    // three small dots, one like the other, at the end of the last line
    let last = lines.pop()?;
    let signs = characters_at(&last);
    let tall = signs.iter().map(|s| s.2).max()?;
    let dots = signs.len().checked_sub(3).filter(|n| {
        let d = &signs[*n..];
        let near = |a: usize, b: usize| a.abs_diff(b) <= 1 + tall / 12;
        *n > 1 && d.iter().all(|s| s.2 * 3 <= tall && (s.1 - s.0) * 3 <= tall && near(s.2, d[0].2) && near(s.1 - s.0, d[0].1 - d[0].0)) && near(d[1].0 - d[0].0, d[2].0 - d[1].0)
    });
    lines.push(dots.map_or_else(|| last.clone(), |n| last.crop_i(0, 0, signs[n].0 as i64, last.height as i64)));
    Some((lines, dots.is_some()))
}

/// How well these lines are this name: in one, or broken between two of its words; and where it is cut off, its beginning.
fn title_fits((lines, cut): &(Vec<Image>, bool), name: &str, r: &NameReader) -> f64 {
    let words: Vec<&str> = name.split_whitespace().collect();
    // the beginnings of a text with about as many letters as the line shows
    let begins = |line: &Image, text: &str| {
        let shown = characters_at(line).len();
        let letters = |t: &str| t.chars().filter(|c| !c.is_whitespace()).count();
        text.char_indices().map(|(i, _)| text[..i].trim_end()).filter(|t| (shown..shown + 4).contains(&letters(t))).map(|t| r.line_fit(line, t)).fold(0.0, f64::max)
    };
    let end = |line: &Image, text: &str| if *cut { begins(line, text) } else { r.line_fit(line, text) };
    match &lines[..] {
        [one] => end(one, name),
        [a, b] => (1..words.len()).map(|i| (r.line_fit(a, &words[..i].join(" ")) + end(b, &words[i..].join(" "))) / 2.0).fold(0.0, f64::max),
        _ => 0.0,
    }
}

/// Of these, the one whose name stands under the sign: how well it fits, and how far it is ahead of the next name. None in a
/// language the game's font at hand can't write.
pub fn titled<'a>(im: &Image, p: &Page, at: (f64, f64), can: &[&'a KitSkill], names: &HashMap<String, String>, r: &NameReader) -> Option<(f64, f64, &'a KitSkill)> {
    let called: Vec<(&str, &KitSkill)> = can.iter().map(|k| Some((names.get(&k.name)?.as_str(), *k))).collect::<Option<_>>()?;
    if !called.iter().all(|c| r.font.covers(c.0)) {
        return None;
    }
    let shown = title(im, p, at)?;
    let mut fits: Vec<(f64, &str, &KitSkill)> = called.iter().map(|(name, k)| (title_fits(&shown, name, r), *name, *k)).collect();
    fits.sort_by(|a, b| b.0.total_cmp(&a.0));
    let best = *fits.first()?;
    let next = fits.iter().find(|f| f.1 != best.1).map_or(0.0, |f| f.0);
    Some((best.0, best.0 - next, best.2))
}

/// The element whose sign hangs at the lower end of a skill's.
pub fn element(im: &Image, p: &Page, at: (f64, f64), ic: &Icons) -> Option<&'static str> {
    let names = ELEMENTS.map(|e| format!("{ELEMENT_PREFIX}{e}"));
    ELEMENT_AT.iter().find_map(|d| {
        let b = p.around(p.right, (at.0 + d.0, at.1 + d.1), ELEMENT_R, ELEMENT_R);
        let found = picture_at(im, b, SKILL_DISC, names.iter().map(String::as_str), ic, ELEMENT_FITS, |x, y| x.hypot(y) <= 0.62)?.1;
        ELEMENTS.into_iter().find(|e| found.ends_with(e))
    })
}

/// The skill whose sign this is, of those this Aniimo can have there: its picture, and its number where its name or its element
/// told it.
fn skill(im: &Image, p: &Page, at: (f64, f64), ic: &Icons, r: &NameReader, can: &[&KitSkill], names: &HashMap<String, String>) -> (Option<String>, Option<String>) {
    let ring = (0..24).map(|i| f64::from(i) * std::f64::consts::TAU / 24.0).filter(|a| a.sin().abs() < 0.6);
    let disc = median(ring.map(|a| p.dot(im, p.right, at.0 + 77.0 * a.cos(), at.1 + 77.0 * a.sin())).collect());
    if far(disc, SKILL_DISC) > 16 {
        return (None, None);
    }
    let b = p.around(p.right, at, SKILL_R, SKILL_R);
    // its name decides, which nobody can change; the picture has to be one of that skill's too (an enhanced one can have another
    // than before, by the same name)
    if let Some((_, _, k)) = titled(im, p, at, can, names, r).filter(|t| t.0 >= NAME_FITS && t.1 >= NAME_AHEAD) {
        let named: Vec<&&KitSkill> = can.iter().filter(|o| names.get(&o.name) == names.get(&k.name)).collect();
        let looks = looks(im, b);
        let fit = |o: &KitSkill| ic.kit_picture(&o.icon).map(|art| drawn(&art, disc)).map_or(-1.0, |art| looks.iter().map(|l| alike(l, &art, skill_seen)).fold(-1.0, f64::max));
        let best = named.iter().map(|o| (fit(o), *o)).max_by(|a, b| a.0.total_cmp(&b.0)).filter(|f| f.0 >= SKILL_FITS);
        let twice = named.iter().any(|o| o.id != k.id);
        return best.map_or((None, None), |(_, o)| (Some(o.icon.clone()), (!twice).then(|| o.id.clone())));
    }
    let mut pictures: Vec<&str> = can.iter().map(|k| k.icon.as_str()).collect();
    pictures.sort_unstable();
    pictures.dedup();
    // several with this picture, or with its shape in another colour: most of them differ by their element
    let near = fitting(&looks(im, b), disc, pictures.iter().copied(), ic, SKILL_FITS, skill_seen).unwrap_or_default();
    let could: Vec<&&KitSkill> = can.iter().filter(|k| near.iter().any(|n| n.2 == k.icon)).collect();
    let one = |of: &[&&KitSkill]| of.windows(2).all(|w| w[0].id == w[1].id);
    if !one(&could)
        && let Some(e) = element(im, p, at, ic)
    {
        let left: Vec<&&KitSkill> = could.iter().filter(|k| k.element == e).copied().collect();
        if left.is_empty() {
            return (None, None); // (none of them has the element that is shown: something is misread)
        }
        if one(&left) {
            return (Some(left[0].icon.clone()), Some(left[0].id.clone()));
        }
    }
    (picture_at(im, b, disc, pictures.into_iter(), ic, SKILL_FITS, skill_seen).map(|f| f.1), None)
}

/// The quality a held item's ring has the colour of.
fn quality(im: &Image, p: &Page) -> Option<i64> {
    let ring = median((0..32).map(|i| f64::from(i) * std::f64::consts::TAU / 32.0).map(|a| p.dot(im, p.right, ITEM.0 + ITEM_RING * a.cos(), ITEM.1 + ITEM_RING * a.sin())).collect());
    let [r, g, b] = ring.map(i32::from);
    let (hi, lo) = (r.max(g).max(b), r.min(g).min(b));
    if hi - lo < 60 {
        return None;
    }
    match (r, g, b) {
        _ if hi == r && g - b > 60 && r - g < 110 => Some(5),
        _ if hi == b && r - g > 25 => Some(4),
        _ if hi == b && g - r > 25 => Some(3),
        _ => None,
    }
}

/// "No held items equipped": a plain grey disc within a white ring, where a held item has its picture within the ring of its
/// quality's colour.
fn nothing_held(im: &Image, p: &Page) -> bool {
    let at = |r: f64| (0..16).map(move |i| f64::from(i) * std::f64::consts::TAU / 16.0).map(move |a| p.dot(im, p.right, ITEM.0 + r * a.cos(), ITEM.1 + r * a.sin()));
    let plain = |c: Rgb| c.iter().max().zip(c.iter().min()).is_some_and(|(a, b)| a - b <= 10);
    let share = |r: f64, is: &dyn Fn(Rgb) -> bool| at(r).filter(|c| is(*c)).count();
    [55.0, 60.0].iter().all(|r| share(*r, &|c| plain(c) && (196..=222).contains(&lum(c))) >= 15) && share(ITEM_RING, &|c| plain(c) && lum(c) >= 232) >= 15
}

/// A line's plus sign near its end: from where to where.
fn plus_sign(mask: &Image) -> Option<(usize, usize)> {
    let signs = characters_at(mask);
    let tall = signs.iter().map(|s| s.2).max()?;
    signs.iter().rev().take(4).find(|&&(x0, x1, h)| {
        let (w, lit) = (x1 - x0, |x: usize, y: usize| mask.data[y * mask.width + x] > 127);
        // lower than a digit, as wide as high, and nothing in its corners
        let Some(b) = mask.crop_i(x0 as i64, 0, x1 as i64, mask.height as i64).getbbox() else { return false };
        let (top, low) = (b.1, b.3);
        h * 10 <= tall * 9 && (h * 4 / 5..=h * 5 / 4).contains(&w) && low - top >= 6
            && [(x0, top), (x1 - 1, top), (x0, low - 1), (x1 - 1, low - 1)].iter().all(|&(x, y)| !lit(x, y))
            && lit((x0 + x1) / 2, top) && lit(x0, (top + low) / 2)
    }).map(|s| (s.0, s.1))
}

/// Which of these names (picture -> name) a line's words are nearest to, in the game's font: how well it fits, how far it is
/// ahead of the next one, and its picture.
pub fn named<'a>(words: &Image, names: impl Iterator<Item = (&'a String, &'a String)>, r: &NameReader) -> Option<(f64, f64, &'a str)> {
    let mut fits: Vec<(f64, &str)> = names.map(|(icon, name)| (r.line_fit(words, name), icon.as_str())).collect();
    fits.sort_by(|a, b| b.0.total_cmp(&a.0));
    let next = fits.get(1).map_or(0.0, |f| f.0);
    fits.first().map(|f| (f.0, f.0 - next, f.1))
}

/// The held item in the box above the skills. Its name has to agree with its picture (a player can't change it), in a
/// language the game's font at hand can write.
fn held(im: &Image, p: &Page, r: &NameReader, ic: &Icons, lang: &str) -> Option<Held> {
    let quality = quality(im, p)?;
    // (its picture lies on the ring's light inside)
    let ground = [253, 246, 236];
    let (_, icon) = picture_at(im, p.around(p.right, ITEM, ITEM_R, ITEM_R), ground, ic.held_items.iter().map(String::as_str), ic, ITEM_FITS, |x, y| x.hypot(y) <= 0.78)?;
    let top = p.at(p.right, (ITEM_NAMES[0].0, ITEM_NAMES[0].1, ITEM_NAMES[0].2, NAME_TOP));
    let b = p.at(p.right, ITEM_NAMES[usize::from(ink(im, top, self::ground(im, top), false, 90).is_none())]);
    let line = self::ground(im, b);
    // (in a small window the plus sign runs into the digit behind it: only the darkest part of each keeps them apart)
    let (words, level) = [50, 36, 24].into_iter().find_map(|share| {
        let mask = ink_within(im, b, line, false, 90, share)?;
        let (x0, x1) = plus_sign(&mask)?;
        let part = |a: usize, b: usize| mask.crop_i(a as i64, 0, b as i64, mask.height as i64);
        Some((part(0, x0), r.number_in(&part(x1, mask.width), AHEAD, true, false)?))
    })?;
    if let Some(names) = ic.held_names.get(lang).filter(|n| n.values().all(|t| r.font.covers(t))) {
        named(&words, names.iter(), r).filter(|n| n.0 >= NAME_FITS && n.1 >= NAME_AHEAD && n.2 == icon)?;
    }
    if !(0..=LEVELS_EACH * (quality - 2)).contains(&level) {
        return None;
    }
    Some(Held { icon, quality, level })
}

/// Everything of the panel's second tab. `kit`: the skills this Aniimo can have (`Icons::kits`); `lang`: the game's language.
pub fn second_tab(im: &Image, p: &Page, r: &NameReader, ic: &Icons, kit: &[KitSkill], lang: &str) -> Skills {
    let names = ic.kit_names(lang);
    let of = |kinds: &[&str]| -> Vec<&KitSkill> { kit.iter().filter(|k| kinds.contains(&k.kind.as_str())).collect() };
    let (two, last) = (of(&["skill", "core"]), of(&["ultimate"]));
    let [(q, q_id), (e, e_id)] = SKILLS.map(|at| skill(im, p, at, ic, r, &two, &names));
    let skills = [q, e];
    let core = |name: &Option<String>| name.as_ref().is_some_and(|n| kit.iter().any(|k| k.icon == *n && k.kind == "core"));
    let core_up = SKILLS.iter().zip(&skills).find(|s| core(s.1)).and_then(|(at, _)| {
        let c = p.dot(im, p.right, at.0, at.1 + DIAMOND_Y);
        // (it shines white now and then)
        if far(c, [87, 87, 107]) <= 14 { Some(false) } else { (c[1] >= 200 && c[2] >= 200).then_some(true) }
    });
    let no_item = nothing_held(im, p);
    let traits = of(&["trait"]);
    let around = p.around(p.right, TRAIT, TRAIT_R, TRAIT_R);
    let talent = picture_at(im, around, HEAD, traits.iter().map(|k| k.icon.as_str()), ic, TRAIT_FITS, |x, y| x.hypot(y) <= 0.86).map(|f| f.1);
    let ultimate = skill(im, p, ULTIMATE, ic, r, &last, &names).0;
    Skills { skills, ids: [q_id, e_id], talent, ultimate, core_up, item: if no_item { None } else { held(im, p, r, ic, lang) }, no_item }
}

/// The part of the page the panel is in.
pub const PANEL: BoxF = (2830.0, 270.0, 3700.0, 1640.0);

/// A portrait on the page: the part of it nothing lies over, and the square of its whole picture (x, y, side).
pub type Portrait = (BoxF, (f64, f64, f64));

/// One of the four Aniimo at the left.
#[derive(Clone, Debug)]
pub struct Row {
    /// The one the panel shows.
    pub chosen: bool,
    pub level: Option<i64>,
    pub cp: Option<i64>,
    pub portrait: Portrait,
}

const ROWS: usize = 4;
const ROW_PITCH: f64 = 311.6;
/// The part of the page the four are in, and the storage's.
pub const PARTY: BoxF = (60.0, 400.0, 1000.0, 1640.0);
pub const STORAGE: BoxF = (1000.0, 280.0, 2820.0, 1800.0);

/// The four Aniimo at the left; empty while the list of parties lies over them. The chosen one's card is white and a little
/// larger, further left and higher.
pub fn rows(im: &Image, p: &Page, r: &NameReader) -> Vec<Row> {
    let mut out = Vec::new();
    for i in 0..ROWS {
        let y = i as f64 * ROW_PITCH;
        // the level's dark pill: the chosen one's begins where the others still show their card
        let pill = |x: f64, y1: f64| lum(p.dot(im, p.left, x, y + y1));
        let card = [(640.0, 622.0), (760.0, 628.0)].map(|(x, y1)| p.dot(im, p.left, x, y + y1));
        // (the party list's panel and cards are bluish)
        if card.iter().any(|c| i32::from(c[2]) - i32::from(c[0]) > 8 && lum(*c) > 200) {
            return vec![];
        }
        let chosen = pill(337.0, 584.0) <= 112 && card.iter().all(|c| lum(*c) >= 232);
        let (pill, b, square, window) = if chosen {
            ((345.0, y + 562.0, 457.0, y + 604.0), (552.0, y + 553.0, 716.0, y + 609.0), (212.0, y + 512.0, 308.0), (146.0, y + 501.0, 292.0, y + 612.0))
        } else {
            ((358.0, y + 575.0, 471.0, y + 615.0), (560.0, y + 566.0, 716.0, y + 620.0), (238.0, y + 536.0, 272.0), (163.0, y + 514.0, 301.0, y + 622.0))
        };
        // (the pill is as wide as the level in it, and the CP stands behind it)
        let (from, low, usual) = if chosen { (360.0, 600.0, 463.0) } else { (372.0, 611.0, 475.0) };
        let off = pill_end(im, p, from, y + low).map_or(0.0, |x| x - usual).clamp(-60.0, 30.0);
        let (pill, b) = if off < -8.0 || off > 12.0 { ((pill.0, pill.1, pill.2 + off, pill.3), (b.0 + off, b.1, b.2, b.3)) } else { (pill, b) };
        let b = p.at(p.left, b);
        let cp = ink(im, b, ground(im, b), false, 40).and_then(|m| r.number_in(&m, AHEAD, true, false)).filter(|&n| n > 0);
        let level = level_in(im, p.at(p.left, pill), r);
        let (sx, sy, _, _) = p.at(p.left, (square.0 - square.2 / 2.0, square.1 - square.2 / 2.0, 0.0, 0.0));
        out.push(Row { chosen, level, cp, portrait: (p.at(p.left, window), (sx, sy, square.2 * p.k)) });
    }
    out
}

/// Where the dark pill with the level ends, along its lower edge where no digit is.
fn pill_end(im: &Image, p: &Page, from: f64, y: f64) -> Option<f64> {
    let at = |x: f64| lum(p.dot(im, p.left, x, y));
    let (dark, light) = (at(from), at(548.0).max(at(700.0)));
    let half = (dark + light) / 2;
    if light - dark < 24 {
        return None;
    }
    (0..160).map(|i| from + f64::from(i)).find(|&x| at(x) > half && at(x + 1.0) > half && at(x + 2.0) > half)
}

/// The level on a row's pill: the digits behind the dot of "Lv.70".
fn level_in(im: &Image, b: BoxF, r: &NameReader) -> Option<i64> {
    let mask = ink(im, b, ground(im, b), true, 60)?;
    let signs = characters_at(&mask);
    let tall = signs.iter().map(|s| s.2).max()?;
    let dot = signs.iter().rfind(|s| s.2 * 3 <= tall)?;
    r.number_in(&mask.crop_i(dot.1 as i64, 0, mask.width as i64, mask.height as i64), AHEAD, true, false).filter(|l| (1..=100).contains(l))
}

/// The CP on a tile's light pill under its picture (`y`: somewhere in it), and the pill's lower end. None: it says something else.
fn tile_cp(im: &Image, x: i64, y: i64, r: &NameReader) -> Option<(i64, i64)> {
    // (between its element signs and the number only its ground is seen, down to its lower end)
    let beside = |y: i64| median((-13..-7).map(|i| px(im, x + i, y)).collect());
    let ground = median((-8..8).map(|i| beside(y + i)).collect());
    let low = (y..y + 50).find(|&y| far(beside(y), ground) > 24)?;
    if lum(ground) < 215 {
        return None;
    }
    // (no number without such a sign is a CP)
    let bright = |c: Rgb| c.iter().max().unwrap_or(&0) - c.iter().min().unwrap_or(&0) > 90;
    let sign = (low - 46..low - 14).step_by(4).flat_map(|y| (x - 84..x - 20).step_by(4).map(move |x| (x, y))).filter(|&(x, y)| bright(px(im, x, y))).count();
    if sign < 12 {
        return None;
    }
    let end = (x + 24..x + 150).find(|&x| far(px(im, x, low - 8), ground) > 24)?;
    let b = ((x - 14) as f64, (low - 56) as f64, end as f64, (low - 10) as f64);
    r.number_in(&ink(im, b, ground, false, 60)?, AHEAD, true, false).filter(|&n| n > 0).map(|cp| (cp, low))
}

/// The chosen Aniimo of the storage, where one is chosen: its portrait, and its CP where the tile says it (in some of the storage's
/// orders it says the level, the number or the day instead). Its tile has a white ring that grows and shrinks a little all the time,
/// and the portrait with it; both upright sides of the ring say where it is, whatever the storage's view and however far it's
/// scrolled.
pub fn chosen_tile(im: &Image, p: &Page, r: &NameReader) -> Option<(Option<i64>, Portrait)> {
    // how far apart the ring's sides are where it's at its widest, and how much closer they come
    const WIDEST: i64 = 259;
    const CLOSER: i64 = 24;
    let white = |x: i64, y: i64| px(im, x, y).iter().all(|&v| v >= 240);
    let (w, h) = (im.width as i64, im.height as i64);
    // the ring's two sides: (middle of the left one, of the right one, first line, last line)
    let mut sides: Vec<(i64, i64, i64, i64)> = Vec::new();
    for y in (0..h).step_by(4) {
        let mut runs: Vec<i64> = Vec::new();
        let mut x = 0;
        while x < w {
            let from = x;
            while x < w && white(x, y) {
                x += 1;
            }
            if (8..=24).contains(&(x - from)) {
                runs.push((from + x) / 2);
            }
            x += 1;
        }
        for (i, &a) in runs.iter().enumerate() {
            for &b in runs[i + 1..].iter().filter(|&&b| (WIDEST - CLOSER..=WIDEST + 4).contains(&(b - a))) {
                match sides.iter_mut().find(|s| (s.0 - a).abs() <= 3 && (s.1 - b).abs() <= 3 && y - s.3 <= 10) {
                    Some(s) => s.3 = y,
                    None => sides.push((a, b, y, y)),
                }
            }
        }
    }
    let mut rings = sides.into_iter().filter(|s| (60..=140).contains(&(s.3 - s.2)));
    let (Some(ring), None) = (rings.next(), rings.next()) else { return None };
    let x = (ring.0 + ring.1) / 2;
    let middle = (ring.2 + ring.3) / 2;
    let (cp, cy) = match tile_cp(im, x, middle + 138, r) {
        Some((cp, low)) => (Some(cp), (low - 170) as f64),
        None => (None, (middle - 3) as f64),
    };
    let cx = x as f64;
    let side = 416.0 * (ring.1 - ring.0) as f64 / WIDEST as f64;
    Some((cp, ((cx - 90.0, cy - 58.0, cx + 90.0, cy + 26.0), (cx - side / 2.0, cy + 8.0 - side / 2.0, side)))).filter(|_| p.k == 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    const WHITE: Rgb = [250, 250, 248];
    const GREY: Rgb = [205, 210, 220];

    fn fill(im: &mut Image, b: BoxF, c: Rgb) {
        let (x0, y0, x1, y1) = whole(b);
        for y in y0..y1 {
            for x in x0..x1 {
                let at = (y as usize * im.width + x as usize) * 3;
                im.data[at..at + 3].copy_from_slice(&c);
            }
        }
    }
    /// A page as big as a window `h` high, its panel drawn with this tab open.
    fn page(h: usize, open: Option<Tab>) -> (Image, Page) {
        let w = h * 16 / 9;
        let mut im = Image::from_raw(Mode::Rgb, w, h, [60, 75, 110].repeat(w * h));
        let p = Page { k: w as f64 / 3840.0, left: 0.0, middle: 0.0, right: 0.0, top: 0.0 };
        fill(&mut im, p.at(0.0, (2830.0, 330.0, 3700.0, 1640.0)), GREY);
        fill(&mut im, p.at(0.0, (2830.0, 340.0, 3700.0, 480.0)), WHITE);
        for (tab, xs) in TABS {
            let ground = if open.is_some() && tab == open { WHITE } else { [160, 165, 180] };
            fill(&mut im, p.at(0.0, (xs[0] - 30.0, 275.0, xs[1] + 30.0, 312.0)), ground);
        }
        (im, p)
    }

    #[test]
    fn the_open_tab_is_told_and_no_other_page_is_taken_for_it() {
        for h in [2160, 1440, 1080, 720] {
            for open in [Tab::Stats, Tab::Skills] {
                let (im, p) = page(h, Some(open));
                assert_eq!(tab(&im, &p), Some(open), "{h}");
            }
            let (im, p) = page(h, None);
            assert_eq!(tab(&im, &p), None, "no tab open");
            let plain = Image::from_raw(Mode::Rgb, im.width, im.height, [255; 3].repeat(im.width * im.height));
            assert_eq!(tab(&plain, &p), None, "a white screen has every tab open");
        }
    }

    #[test]
    fn the_sign_after_the_name() {
        for h in [2160, 1440, 1080] {
            for (colour, told) in [([90, 168, 254], Some('m')), ([253, 107, 179], Some('f')), ([90, 90, 254], None)] {
                let (mut im, p) = page(h, Some(Tab::Stats));
                fill(&mut im, p.at(0.0, (3300.0, 415.0, 3345.0, 440.0)), colour);
                assert_eq!(gender(&im, &p), told, "{h}");
                // a name in that colour is no sign
                fill(&mut im, p.at(0.0, (3000.0, 415.0, 3345.0, 440.0)), colour);
                assert_eq!(gender(&im, &p), None, "{h}");
            }
        }
    }

    #[test]
    fn something_at_the_previews_place_is_seen() {
        for h in [2160, 1440, 1080, 720] {
            let (mut im, p) = page(h, Some(Tab::Stats));
            assert!(no_preview(&im, &p), "{h}");
            fill(&mut im, p.at(0.0, (3500.0, 1560.0, 3560.0, 1600.0)), [64, 64, 80]);
            assert!(!no_preview(&im, &p), "{h}");
        }
    }
}
