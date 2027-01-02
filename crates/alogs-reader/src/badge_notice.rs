//! The notice of a new badge: for about eight seconds it stands low in the middle of the window, the badge's own picture with a plate
//! beside it in its metal's colour, and on that "Badge Obtained" and the badge's name. The picture alone says which badge it is and at
//! which level, in every language; the plate says that it is this notice and not a badge on some page.

use crate::journal::{End, Sheet, Side, far};
use alogs_pil::{Filter, Image, Mode};

/// All is compared by points, one for so many px of a 4K screen: then it makes no difference how large the window is.
const POINT: f64 = 4.1;
/// The picture's upper left corner, in px of a 4K screen from the window's middle and its lower end (at 2160), and its side in points.
const CORNER: (f64, f64) = (1501.0, 1393.0);
const SIDE: usize = 60;
/// It is looked for so many points around that, sideways, and up and down.
const AROUND: (usize, usize) = (20, 10);
/// The plate in points: how far its upper left corner is from the picture's, and its size.
const PLATE: (usize, usize) = (8, 8);
const PLATE_SIZE: (usize, usize) = (161, 47);
/// That part of the window, in points.
const WIDE: usize = 2 * AROUND.0 + PLATE.0 + PLATE_SIZE.0;
const HIGH: usize = 2 * AROUND.1 + SIDE;
/// A point that covers so much is all the picture's own.
const SOLID: u8 = 250;
/// First only so many points of a picture are compared. Those that differ by no more than this in the middle can be it.
const FEW: usize = 48;
const NEAR: i32 = 26;
const MOST: usize = 8;
/// By how much it differs at most from the picture it is (the middle of all its points and colours).
const FITS: f64 = 13.0;
/// Of two that are much alike (two levels of a badge) those points say which it is whose colours are so far apart: there has to be a
/// number of them, and the right one's have to be nearer by far.
const OTHER: i32 = 24;
const POINTS: usize = 24;
const SURER: f64 = 0.6;
/// Two differ by so much that there is no need to ask.
const APART: f64 = 14.0;
/// So strong a point of the plate has to be to count (further to the right all of them are the same dark blue). Such a share of them has
/// to be what it can be there, as the letters cover some; and no other metal's plate fits better by so much.
const STRONG: u8 = 180;
const ROOM: f64 = 9.0;
const SHARE: f64 = 0.55;
const BETTER: f64 = 0.08;

/// The pictures of all badges, ready to be compared, and the plates of the metals: bronze, silver, gold, and all colours.
pub struct Pictures {
    badges: Vec<Look>,
    plates: [Image; METALS],
}

pub const METALS: usize = 4;

struct Look {
    id: i64,
    metal: usize,
    art: Image,
    /// Some of its solid points, from all over it.
    few: Vec<(usize, usize, [u8; 3])>,
}

/// What was seen where the notice stands.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Seen {
    Badge(i64),
    /// Something that is much like one, but it isn't certain which, or whether it is the notice: by how much the nearest differs.
    Unclear(f64),
}

/// Which part of the window a look needs (shares of it).
pub fn needs(im: (usize, usize), s: &Sheet) -> (f64, f64, f64, f64) {
    let ((x0, y0), (x1, y1)) = corners(s);
    (x0 / im.0 as f64, y0 / im.1 as f64, x1 / im.0 as f64, y1 / im.1 as f64)
}

fn corners(s: &Sheet) -> ((f64, f64), (f64, f64)) {
    let (x, y) = (CORNER.0 - AROUND.0 as f64 * POINT, CORNER.1 - AROUND.1 as f64 * POINT);
    let at = |x: f64, y: f64| s.at((Side::Middle, End::Low), x, y);
    (at(x, y), at(x + WIDE as f64 * POINT, y + HIGH as f64 * POINT))
}

/// That part of a picture of the window, in points.
pub fn part(im: &Image, s: &Sheet) -> Image {
    let ((x0, y0), (x1, y1)) = corners(s);
    let part = im.crop_i(x0.round() as i64, y0.round() as i64, x1.round() as i64, y1.round() as i64).convert(Mode::Rgb);
    part.resize(WIDE, HIGH, Some(Filter::Box))
}

fn rgba(im: &Image, i: usize) -> ([u8; 3], u8) {
    let p = &im.data[i * 4..i * 4 + 4];
    ([p[0], p[1], p[2]], p[3])
}

fn apart(a: [u8; 3], b: [u8; 3]) -> i32 {
    (0..3).map(|i| (i32::from(a[i]) - i32::from(b[i])).abs()).sum()
}

impl Pictures {
    /// From the game's own pictures, each badge's with its number and its metal.
    pub fn of<'a>(badges: impl Iterator<Item = (i64, usize, &'a Image)>, plates: &[Image; METALS]) -> Pictures {
        let small = |im: &Image, (w, h): (usize, usize)| im.convert(Mode::Rgba).resize(w, h, Some(Filter::Box));
        let look = |(id, metal, im): (i64, usize, &Image)| {
            let art = small(im, (SIDE, SIDE));
            let solid: Vec<usize> = (0..SIDE * SIDE).filter(|i| art.data[i * 4 + 3] >= SOLID).collect();
            // (from all over it, so that another picture shows after few of them)
            let few: Vec<(usize, usize, [u8; 3])> = (0..FEW).filter_map(|n| solid.get((n * 29 % FEW) * solid.len() / FEW)).map(|i| (i % SIDE, i / SIDE, rgba(&art, *i).0)).collect();
            (solid.len() >= 4 * FEW && metal < METALS).then_some(Look { id, metal, art, few })
        };
        Pictures { badges: badges.filter_map(look).collect(), plates: plates.each_ref().map(|im| small(im, PLATE_SIZE)) }
    }

    pub fn len(&self) -> usize {
        self.badges.len()
    }

    pub fn is_empty(&self) -> bool {
        self.badges.is_empty()
    }

    /// What is there. None: nothing like it.
    pub fn seen(&self, part: &Image) -> Option<Seen> {
        if (part.width, part.height) != (WIDE, HIGH) {
            return None;
        }
        let px = |x: usize, y: usize| -> [u8; 3] { let at = (y * WIDE + x) * 3; [part.data[at], part.data[at + 1], part.data[at + 2]] };
        let mut can: Vec<(i32, usize, (usize, usize))> = self.badges.iter().enumerate().filter_map(|(n, Look { few, .. })| {
            let (mut most, mut best) = (NEAR * 3 * few.len() as i32, None);
            for (dx, dy) in (0..=2 * AROUND.1).flat_map(|dy| (0..=2 * AROUND.0).map(move |dx| (dx, dy))) {
                let mut sum = 0;
                if few.iter().all(|(x, y, c)| { sum += apart(px(dx + x, dy + y), *c); sum < most }) {
                    (most, best) = (sum, Some((sum / few.len() as i32, n, (dx, dy))));
                }
            }
            best
        }).collect();
        can.sort_by_key(|c| c.0);
        // (it can stand between two points: then what is there is the middle of both)
        let between = |(u, v): (usize, usize), x: usize, y: usize| -> [u8; 3] {
            let ((a, b), (u, v)) = (((u / 2 + x).min(WIDE - 1), (v / 2 + y).min(HIGH - 1)), (u % 2, v % 2));
            let (p, q, r, t) = (px(a, b), px((a + u).min(WIDE - 1), b), px(a, (b + v).min(HIGH - 1)), px((a + u).min(WIDE - 1), (b + v).min(HIGH - 1)));
            std::array::from_fn(|i| ((u16::from(p[i]) + u16::from(q[i]) + u16::from(r[i]) + u16::from(t[i]) + 2) / 4) as u8)
        };
        let differs = |art: &Image, at: (usize, usize)| {
            let (sum, n) = (0..SIDE * SIDE).filter(|i| art.data[i * 4 + 3] >= SOLID).fold((0, 0), |(s, n), i| (s + apart(between(at, i % SIDE, i / SIDE), rgba(art, i).0), n + 3));
            f64::from(sum) / f64::from(n.max(1))
        };
        // (places from here on are in halves of a point)
        let best = can.into_iter().take(MOST).flat_map(|(_, n, at)| {
            let near = |a: usize| (2 * a).saturating_sub(1)..=2 * a + 1;
            near(at.1).flat_map(move |v| near(at.0).map(move |u| (n, (u, v))))
        }).map(|(n, at)| (differs(&self.badges[n].art, at), n, at)).min_by(|a, b| a.0.total_cmp(&b.0));
        let (best, n, at) = best?;
        if best > FITS {
            return (best <= 2.0 * FITS).then_some(Seen::Unclear(best));
        }
        let Look { id, art, metal, .. } = &self.badges[n];
        // (at the same place: which of the two is nearer where they have different colours)
        let sooner = |other: &Image| {
            let (mut mine, mut its, mut points) = (0, 0, 0);
            for i in 0..SIDE * SIDE {
                let ((a, s), (b, t)) = (rgba(art, i), rgba(other, i));
                if s >= SOLID && t >= SOLID && far(a, b) >= OTHER {
                    let c = between(at, i % SIDE, i / SIDE);
                    (mine, its, points) = (mine + apart(c, a), its + apart(c, b), points + 1);
                }
            }
            points >= POINTS && f64::from(mine) < f64::from(its) * SURER
        };
        let clear = self.badges.iter().enumerate().filter(|(m, _)| *m != n).all(|(_, other)| differs(&other.art, at) >= best + APART || sooner(&other.art));
        // (the plate says it a second time: its metal is the badge's)
        let plates: [f64; METALS] = std::array::from_fn(|m| plate(&self.plates[m], |x, y| between(at, x, y)));
        let its = plates[*metal] >= SHARE && plates.iter().all(|p| *p <= plates[*metal] + BETTER);
        Some(if clear && its { Seen::Badge(*id) } else { Seen::Unclear(best) })
    }
}

/// Which share of this plate's points can be there: each lets some of what is behind it through.
fn plate(plate: &Image, there: impl Fn(usize, usize) -> [u8; 3]) -> f64 {
    let (mut can, mut all) = (0, 0);
    for i in 0..PLATE_SIZE.0 * PLATE_SIZE.1 {
        let (x, y) = (PLATE.0 + i % PLATE_SIZE.0, PLATE.1 + i / PLATE_SIZE.0);
        let (c, a) = rgba(plate, i);
        if a < STRONG || x < SIDE {
            continue; // (what the badge's picture covers says nothing)
        }
        let (p, a) = (there(x, y), f64::from(a) / 255.0);
        all += 1;
        can += usize::from((0..3).all(|i| (f64::from(c[i]) * a - ROOM..=f64::from(c[i]) * a + 255.0 * (1.0 - a) + ROOM).contains(&f64::from(p[i]))));
    }
    can as f64 / all.max(1) as f64
}

#[cfg(test)]
mod tests {
    use super::*;

    const METAL: [[u8; 3]; METALS] = [[180, 110, 60], [170, 180, 195], [225, 190, 70], [170, 110, 220]];

    /// A badge: a ring of its metal around a field of two colours.
    fn badge(metal: usize, a: [u8; 3], b: [u8; 3]) -> Image {
        let mut im = Image::new(Mode::Rgba, 128, 128, &[0, 0, 0, 0]);
        for i in 0..128 * 128 {
            let (x, y) = ((i % 128) as f64 - 63.5, (i / 128) as f64 - 63.5);
            let r = x.hypot(y);
            let c = if r > 46.0 { METAL[metal] } else if (x * 0.09).sin() * (y * 0.07).cos() > 0.1 { a } else { b };
            if r < 60.0 {
                im.data[i * 4..i * 4 + 4].copy_from_slice(&[c[0], c[1], c[2], 255]);
            }
        }
        im
    }

    /// A plate: its metal's colour, and weaker and darker to the right.
    fn plate(metal: usize) -> Image {
        let mut im = Image::new(Mode::Rgba, 412, 120, &[0, 0, 0, 0]);
        for i in 0..412 * 120 {
            let on = 1.0 - (i % 412) as f64 / 412.0;
            let c: [u8; 3] = std::array::from_fn(|k| (f64::from(METAL[metal][k]) * on + 60.0 * (1.0 - on)) as u8);
            im.data[i * 4..i * 4 + 4].copy_from_slice(&[c[0], c[1], c[2], (128.0 + 100.0 * on) as u8]);
        }
        im
    }

    fn lay(im: &mut Image, over: &Image, (x0, y0): (usize, usize)) {
        for (i, p) in over.data.chunks_exact(4).enumerate() {
            let at = ((y0 + i / over.width) * im.width + x0 + i % over.width) * 3;
            (0..3).for_each(|k| im.data[at + k] = ((u32::from(im.data[at + k]) * u32::from(255 - p[3]) + u32::from(p[k]) * u32::from(p[3])) / 255) as u8);
        }
    }

    /// The world, and over it a badge, with or without its plate, so many px from where the layout has it.
    fn window((w, h): (usize, usize), shown: Option<(&Image, Option<&Image>, (usize, usize))>) -> Image {
        let mut im = Image::new(Mode::Rgb, w, h, &[0, 0, 0]);
        for i in 0..w * h {
            let (x, y) = (i % w * 2160 / h, i / w * 2160 / h);
            let v = 60 + (x / 90 + y / 70) % 5 * 32;
            im.data[i * 3..i * 3 + 3].copy_from_slice(&[v as u8, (v + 18) as u8, (v / 2) as u8]);
        }
        let px = |v: usize| v * h / 2160;
        if let Some((badge, plate, (dx, dy))) = shown {
            let (x, y) = ((w - h * 16 / 9) / 2 + px(1501 + dx), px(1393 + dy));
            if let Some(p) = plate {
                lay(&mut im, &p.resize(px(662), px(192), Some(Filter::Box)), (x + px(31), y + px(31)));
            }
            lay(&mut im, &badge.resize(px(246), px(246), Some(Filter::Box)), (x, y));
        }
        im
    }

    /// Two badges, each in four metals: numbers 10 to 13 and 20 to 23.
    fn all() -> (Vec<(i64, usize, Image)>, [Image; METALS]) {
        let of = |id: i64, a, b| (0..METALS).map(move |m| (id + m as i64, m, badge(m, a, b)));
        (of(10, [60, 120, 200], [240, 240, 220]).chain(of(20, [200, 60, 90], [40, 60, 50])).collect(), std::array::from_fn(plate))
    }

    fn told(im: &Image, known: &Pictures) -> Option<Seen> {
        known.seen(&part(im, &Sheet::of((im.width, im.height))[0]))
    }

    #[test]
    fn the_picture_says_which_badge_it_is_and_at_which_level() {
        let (badges, plates) = all();
        let known = Pictures::of(badges.iter().map(|b| (b.0, b.1, &b.2)), &plates);
        assert_eq!(known.len(), 8);
        for (n, (size, some)) in [((1920, 1080), 8), ((2560, 1440), 3), ((3440, 1440), 2), ((3840, 2160), 1)].into_iter().enumerate() {
            assert_eq!(told(&window(size, None), &known), None, "{size:?}: nothing is there");
            for (id, metal, art) in badges.iter().skip(n).take(some) {
                let away = (7 * n + *metal, 3 * n + 2 * metal);
                assert_eq!(told(&window(size, Some((art, Some(&plates[*metal]), away))), &known), Some(Seen::Badge(*id)), "{size:?}: {id}");
            }
        }
    }

    /// A badge on some page has no such plate; on another metal's plate something is wrong; and one that isn't known is no other one.
    #[test]
    fn what_is_not_certain_is_left_open() {
        let (badges, plates) = all();
        let known = Pictures::of(badges.iter().map(|b| (b.0, b.1, &b.2)), &plates);
        let (size, unclear) = ((1920, 1080), |s: Option<Seen>| !matches!(s, Some(Seen::Badge(_))));
        for (id, metal, art) in &badges {
            assert!(unclear(told(&window(size, Some((art, None, (0, 0)))), &known)), "{id} without a plate");
            assert!(unclear(told(&window(size, Some((art, Some(&plates[(metal + 1) % METALS]), (0, 0)))), &known)), "{id} on another plate");
            let others = Pictures::of(badges.iter().filter(|b| b.0 != *id).map(|b| (b.0, b.1, &b.2)), &plates);
            assert!(unclear(told(&window(size, Some((art, Some(&plates[*metal]), (0, 0)))), &others)), "{id} isn't known");
        }
    }
}
