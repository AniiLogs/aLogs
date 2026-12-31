//! The four badges and the avatar frame on the Profile screen, told by the game's own pictures of them (put in the icon
//! cache by `icons_extract`; none ship with aLogs).
//!
//! A mark counts only when it is sure: its picture has to fit, and against every other one it has to be clearly the
//! nearer (many badges come in bronze, silver, gold and Prismana and differ by their rim alone). Anything else is None,
//! which is not "empty": an empty place (id 0) and an avatar without a frame (id 1) have to be seen as such.

use alogs_pil::{Filter, Image, Mode};
use serde_json::Value as J;
use std::path::Path;

/// The working sizes the cache keeps the pictures in.
pub const BADGE_SIZE: usize = 48;
pub const FRAME_SIZE: usize = 64;
/// The game's units: a 16:9 picture is 4800 of them wide. The places are from the game's own layout
/// (UI_Pb_InfoPlayer_Main, build 4238634) and hang at the window's left edge.
pub const UNITS: f64 = 4800.0;
pub const BADGES: [(f64, f64); 4] = [(341.0, 1045.0), (613.0, 1045.0), (887.0, 1045.0), (1160.0, 1045.0)];
/// A badge's picture, and the round place it lies on.
const BADGE_UNITS: f64 = 170.0;
const PLACE_RADIUS: f64 = 104.0;
pub const AVATAR: (f64, f64) = (299.0, 431.0);
const FRAME_UNITS: f64 = 275.5;
/// The avatar's own picture ends here (a radius).
const AVATAR_RADIUS: f64 = 116.5;

/// The frame an avatar has when none was picked.
pub const NO_FRAME: i64 = 1;
/// A part of a moving frame: its picture, and where it lies in a square of 512 (middle x, middle y, width, height).
pub type Part = (&'static str, [f64; 4]);
const WHOLE: [f64; 4] = [256.0, 256.0, 512.0, 512.0];
/// The game's moving frames are built of several parts: (the frame's prefab, its parts from the lowest up, as they lie
/// at rest). They only sway a little (up to 10 of the 512, some degrees); the glow, sparks and petals over them aren't
/// here.
pub const MOVING: [(&str, &[Part]); 4] = [
    (
        "ui_node_headframe_plant",
        &[
            ("ui_img_headframe_plant_bg", [248.0, 280.0, 460.0, 440.0]),
            ("ui_img_headframe_plant_yezi_01", [363.0, 406.0, 80.0, 76.0]),
            ("ui_img_headframe_plant_yezi_02", [451.0, 316.0, 60.0, 86.0]),
        ],
    ),
    (
        "ui_node_headframe_celestial",
        &[
            ("ui_img_headframe_celestial_bg", WHOLE),
            ("ui_img_headframe_celestial_left1", WHOLE),
            ("ui_img_headframe_celestial_right7", WHOLE),
            ("ui_img_headframe_celestial_right6", [457.0, 288.0, 106.0, 70.0]),
            ("ui_img_headframe_celestial_right5_02", [351.0, 434.0, 184.0, 80.0]),
            ("ui_img_headframe_celestial_right5", [439.0, 342.0, 174.0, 78.0]),
            ("ui_img_headframe_celestial_right5_01", [274.0, 450.0, 152.0, 68.0]),
            ("ui_img_headframe_celestial_right2", WHOLE),
            ("ui_img_headframe_celestial_right1", WHOLE),
            ("ui_img_headframe_celestial_left2", WHOLE),
            ("ui_img_headframe_celestial_left3", WHOLE),
            ("ui_img_headframe_celestial_left4", WHOLE),
        ],
    ),
    (
        "ui_node_headframe_vampire",
        &[
            ("ui_node_headframe_vampire_candlelight", WHOLE),
            ("ui_node_headframe_vampire_bg", WHOLE),
            ("ui_node_headframe_vampire_bg2", WHOLE),
            ("ui_node_headframe_vampire_flower", WHOLE),
        ],
    ),
    (
        "ui_node_headframe_christmas",
        &[
            ("ui_node_headframe_christmas_bg", WHOLE),
            ("ui_node_headframe_christmas_left_tang", WHOLE),
            ("ui_node_headframe_christmas_bottom", WHOLE),
            ("ui_node_headframe_christmas_right_up", WHOLE),
            ("ui_node_headframe_christmas_right_xing", WHOLE),
        ],
    ),
];

/// A moving frame in one picture, as it is at rest. None when one of its parts isn't there.
pub fn at_rest<'a>(parts: &[Part], picture: impl Fn(&str) -> Option<&'a Image>) -> Option<Image> {
    let mut all = Image::new(Mode::Rgba, 512, 512, &[0, 0, 0, 0]);
    for (name, [x, y, w, h]) in parts {
        let part = picture(name)?.convert(Mode::Rgba).resize(*w as usize, *h as usize, Some(Filter::Bicubic));
        all.alpha_composite(&part, (x - w / 2.0) as i64, (y - h / 2.0) as i64);
    }
    Some(all)
}

/// The mean difference (0-255) up to which a picture fits.
const FITS: f64 = 16.0;
/// How much nearer the best has to be than each other one: 0.5 is halfway between the two, 1 is exactly the best.
const NEARER: f64 = 0.7;
/// The share of a moving frame's points that has to fit: its parts sway, and light and petals pass over it.
const STILL: f64 = 0.7;
/// Two pictures closer than this (squared difference over all points) can't be told apart on a screen.
const APART: f64 = 20_000.0;

/// A picture: colours times their cover, and the cover (0-1), per point.
struct Art {
    id: i64,
    colour: Vec<f32>,
    cover: Vec<f32>,
}

impl Art {
    fn new(id: i64, im: &Image) -> Art {
        let im = im.convert(Mode::Rgba);
        let (mut colour, mut cover) = (Vec::with_capacity(im.width * im.height * 3), Vec::with_capacity(im.width * im.height));
        for p in im.data.chunks_exact(4) {
            let a = f32::from(p[3]) / 255.0;
            colour.extend(p[..3].iter().map(|&c| f32::from(c) * a));
            cover.push(a);
        }
        Art { id, colour, cover }
    }
}

/// The game's badges and avatar frames.
pub struct Marks {
    badges: Vec<Art>,
    /// Badges whose picture the game hasn't got here: one of theirs can't be told from its kin.
    badges_missing: Vec<i64>,
    /// Frames; a moving one's id is negative here.
    frames: Vec<Art>,
    frames_all: bool,
    /// The rows of the game's title table: (id, type, text id).
    pub titles: Vec<(i64, i64, u32)>,
}

/// A square of the screen around a place, `units` wide, at `n` x `n` points of RGB. None off the picture.
fn square(im: &Image, u: f64, ux: f64, at: (f64, f64), units: f64, n: usize) -> Option<Vec<f32>> {
    let k = u / UNITS;
    let (x, y, r) = (ux + at.0 * k, at.1 * k, units * k / 2.0);
    let (x0, y0, x1, y1) = ((x - r).floor() - 1.0, (y - r).floor() - 1.0, (x + r).ceil() + 1.0, (y + r).ceil() + 1.0);
    if x0 < 0.0 || y0 < 0.0 || x1 > im.width as f64 || y1 > im.height as f64 || r < 8.0 {
        return None;
    }
    let c = im.crop(x0, y0, x1, y1).convert(Mode::Rgb);
    let c = c.resize_full(n, n, Some(Filter::Box), Some([x - r - x0, y - r - y0, x + r - x0, y + r - y0]), None);
    Some(c.data.iter().map(|&v| f32::from(v)).collect())
}

/// How far each point of an `n` x `n` square, `units` wide, is from its middle, and at which angle (0 right, 90 down).
fn polar(n: usize, units: f64) -> Vec<(f64, f64)> {
    let k = units / n as f64;
    let c = |i: usize| (i as f64 + 0.5) * k - units / 2.0;
    (0..n * n).map(|i| (c(i % n).hypot(c(i / n)), c(i / n).atan2(c(i % n)).to_degrees())).collect()
}

/// The middle colour of some points.
fn median(px: &[f32], which: impl Iterator<Item = usize>) -> Option<[f32; 3]> {
    let which: Vec<usize> = which.collect();
    if which.is_empty() {
        return None;
    }
    let of = |band: usize| {
        let mut v: Vec<f32> = which.iter().map(|&i| px[i * 3 + band]).collect();
        v.sort_by(f32::total_cmp);
        v[v.len() / 2]
    };
    Some([of(0), of(1), of(2)])
}

fn off(px: &[f32], i: usize, colour: [f32; 3]) -> f32 {
    (0..3).map(|b| (px[i * 3 + b] - colour[b]).abs()).fold(0.0, f32::max)
}

fn light(c: [f32; 3]) -> f32 {
    (c[0] + c[1] + c[2]) / 3.0
}

/// A little beside its place, for what rounding and the screen's size do.
const NEAR: [f64; 3] = [0.0, -2.5, 2.5];

impl Marks {
    /// From the icon cache; None when it has none.
    pub fn open(cache_dir: &Path) -> Option<Marks> {
        let meta: J = serde_json::from_str(&std::fs::read_to_string(cache_dir.join("icons.json")).ok()?).ok()?;
        let p = meta.get("profile")?;
        let ids = |k: &str| -> Vec<i64> { p[k].as_array().into_iter().flatten().filter_map(J::as_i64).collect() };
        let art = |sub: &str, ids: Vec<i64>| -> Option<Vec<Art>> {
            ids.into_iter().map(|id| Image::open_png(&cache_dir.join(sub).join(format!("{id}.png"))).map(|im| Art::new(id, &im))).collect()
        };
        Some(Marks {
            badges: art("badges", ids("badges"))?,
            badges_missing: ids("badges_missing"),
            frames: art("frames", ids("frames"))?,
            frames_all: ids("frames_missing").is_empty(),
            titles: p["titles"].as_array().into_iter().flatten().filter_map(|r| Some((r[0].as_i64()?, r[1].as_i64()?, u32::try_from(r[2].as_i64()?).ok()?))).collect(),
        })
    }

    pub fn counts(&self) -> (usize, usize, usize) {
        (self.badges.len(), self.frames.len(), self.titles.len())
    }

    /// The badge at one place (its middle, in units): its id, 0 when the place is empty, None when neither is sure.
    pub fn badge(&self, im: &Image, u: f64, ux: f64, at: (f64, f64)) -> Option<i64> {
        let wide = square(im, u, ux, at, PLACE_RADIUS * 2.4, 72)?;
        let rings = polar(72, PLACE_RADIUS * 2.4);
        let ring = |a: f64, b: f64| rings.iter().enumerate().filter(move |(_, p)| p.0 >= a && p.0 <= b).map(|(i, _)| i);
        let ground = median(&wide, ring(90.0, 99.0))?;
        // the place itself has to be there: a darker disc on a lighter card, one colour all round
        let round = ring(90.0, 99.0).filter(|&i| off(&wide, i, ground) > 24.0).count();
        if light(median(&wide, ring(110.0, 122.0))?) - light(ground) < 8.0 || round * 5 > ring(90.0, 99.0).count() {
            return None;
        }
        // empty: nothing in it but, at most, the game's faint cross (white at a fifth)
        let inside = ring(0.0, 88.0).count();
        if ring(0.0, 88.0).filter(|&i| off(&wide, i, ground) > 42.0).count() * 200 <= inside {
            return Some(0);
        }
        let at_middle = square(im, u, ux, at, BADGE_UNITS, BADGE_SIZE)?;
        let shown = |a: &Art| -> Vec<f32> { (0..a.colour.len()).map(|i| a.colour[i] + (1.0 - a.cover[i / 3]) * ground[i % 3]).collect() };
        let mean = |p: &[f32], look: &[f32]| p.iter().zip(look).map(|(a, b)| f64::from((a - b).abs())).sum::<f64>() / p.len() as f64;
        let pictures: Vec<Vec<f32>> = self.badges.iter().map(shown).collect();
        let first = (0..pictures.len()).min_by(|&a, &b| mean(&pictures[a], &at_middle).total_cmp(&mean(&pictures[b], &at_middle)))?;
        // (where the best one fits best, the others are compared there too)
        let mut look = at_middle;
        let mut fit = mean(&pictures[first], &look);
        for dx in NEAR {
            for dy in NEAR {
                let l = square(im, u, ux, (at.0 + dx, at.1 + dy), BADGE_UNITS, BADGE_SIZE)?;
                let f = mean(&pictures[first], &l);
                if f < fit {
                    (fit, look) = (f, l);
                }
            }
        }
        let best = (0..pictures.len()).min_by(|&a, &b| mean(&pictures[a], &look).total_cmp(&mean(&pictures[b], &look)))?;
        if mean(&pictures[best], &look) > FITS {
            return None;
        }
        let sure = (0..pictures.len()).all(|k| k == best || nearer(&pictures[best], &pictures[k], &look, |_| true));
        let id = self.badges[best].id;
        (sure && !self.badges_missing.iter().any(|m| m / 10 == id / 10)).then_some(id)
    }

    /// The four places from left to right; None unless each of them is sure.
    pub fn badges(&self, im: &Image, u: f64, ux: f64) -> Option<[i64; 4]> {
        let mut out = [0; 4];
        for (o, at) in out.iter_mut().zip(BADGES) {
            *o = self.badge(im, u, ux, at)?;
        }
        Some(out)
    }

    /// The avatar's frame: its id, `NO_FRAME` when there is none, None when it isn't sure.
    pub fn frame(&self, im: &Image, u: f64, ux: f64) -> Option<i64> {
        // the frame's solid points alone: through the others the player's avatar shows
        let apart = |a: &Art, i: usize, look: &[f32]| (0..3).map(|b| f64::from((a.colour[i * 3 + b] / a.cover[i] - look[i * 3 + b]).abs())).sum::<f64>() / 3.0;
        // how far off it is, and the points that says it by: all of them, of a moving one those that fit best
        let fit = |a: &Art, look: &[f32]| -> (f64, Vec<bool>) {
            let mut by: Vec<(f64, usize)> = (0..a.cover.len()).filter(|&i| a.cover[i] > 0.9).map(|i| (apart(a, i, look), i)).collect();
            let mut used = vec![false; a.cover.len()];
            if a.id < 0 {
                by.sort_by(|x, y| x.0.total_cmp(&y.0));
                by.truncate((by.len() as f64 * STILL) as usize);
            }
            if by.len() < 40 {
                return (255.0, used);
            }
            by.iter().for_each(|p| used[p.1] = true);
            (by.iter().map(|p| p.0).sum::<f64>() / by.len() as f64, used)
        };
        let mut best: Option<(f64, usize, Vec<f32>, Vec<bool>)> = None;
        for dx in NEAR {
            for dy in NEAR {
                let look = square(im, u, ux, (AVATAR.0 + dx, AVATAR.1 + dy), FRAME_UNITS, FRAME_SIZE)?;
                for (k, a) in self.frames.iter().enumerate() {
                    let (f, used) = fit(a, &look);
                    if best.as_ref().is_none_or(|b| f < b.0) {
                        best = Some((f, k, look.clone(), used));
                    }
                }
            }
        }
        let (d, best, look, used) = best?;
        if d <= FITS {
            let a = &self.frames[best];
            let sure = self.frames.iter().enumerate().all(|(k, o)| {
                k == best || fit(o, &look).0 > 2.0 * FITS || nearer(&a.colour, &o.colour, &look, |i| used[i] && o.cover[i] > 0.9)
            });
            return sure.then_some(a.id.abs());
        }
        // none: no frame comes near, where frames reach past the avatar there is only the light card (at its right and
        // below; elsewhere the card ends close to it), and the avatar itself reaches its own edge all round: a screen a
        // little out of place, or a light avatar, says nothing
        if !self.frames_all || d < 2.0 * FITS {
            return None;
        }
        let wide = square(im, u, ux, AVATAR, 280.0, 140)?;
        let rings = polar(140, 280.0);
        let beside = || rings.iter().enumerate().filter(|(_, p)| p.0 > AVATAR_RADIUS + 5.0 && p.0 < 138.0 && (-5.0..=95.0).contains(&p.1)).map(|(i, _)| i);
        let card = median(&wide, beside())?;
        let marked = beside().filter(|&i| off(&wide, i, card) > 20.0).count();
        let rim = || rings.iter().enumerate().filter(|(_, p)| p.0 > AVATAR_RADIUS - 9.0 && p.0 < AVATAR_RADIUS - 3.0).map(|(i, _)| i);
        let bare = rim().filter(|&i| off(&wide, i, card) <= 20.0).count();
        (light(card) > 190.0 && marked == 0 && bare * 50 <= rim().count()).then_some(NO_FRAME)
    }
}

/// Is what is seen clearly nearer to `a` than to `b`, over the points `which` allows?
fn nearer(a: &[f32], b: &[f32], look: &[f32], which: impl Fn(usize) -> bool) -> bool {
    let (mut apart, mut along) = (0.0f64, 0.0f64);
    for i in (0..a.len()).filter(|i| which(i / 3)) {
        let d = f64::from(a[i] - b[i]);
        apart += d * d;
        along += d * f64::from(look[i] - b[i]);
    }
    apart >= APART && along >= NEARER * apart
}
