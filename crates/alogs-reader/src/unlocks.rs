//! The notice the game shows at the left when something comes into the player's Home Index for the first time: a light pill with the
//! thing's picture on a round ground, "Home Index Unlocked", its name and the points it gives. It stays for about five seconds, and two
//! can stand there at once. A long name is cut off there, so which thing it is takes both: its name and its picture.

use crate::home_index::{faint_ink, one_sign};
use crate::journal::{End, Sheet, Side, breaks, like, lum, rather};
use crate::names::{NameReader, drawn_fit, ink_of};
use alogs_pil::{Filter, Image, Mode};
use std::collections::BTreeMap;

/// Where these notices stand, in px of a 4K screen from the window's left end and lower end (at 2160).
const LIST: (f64, f64, f64, f64) = (94.0, 1190.0, 880.0, 1766.0);

/// A line of a notice: from and to, sideways from the notice's left end; its middle, from the upper end; and how far it can reach up and
/// down from there.
struct Line {
    from: f64,
    to: f64,
    middle: f64,
    up: f64,
    down: f64,
}

const TITLE: Line = Line { from: 180.0, to: 716.0, middle: 46.0, up: 40.0, down: 36.0 };
const NAME: Line = Line { from: 180.0, to: 596.0, middle: 119.0, up: 34.0, down: 40.0 };
/// What is written is told by what is around it, so far to the left and up.
const AROUND: f64 = 15.0;
/// The pill is at least so light, whatever is behind it, and what is written on it is darker than that.
const PAPER: i32 = 150;
const WRITTEN: i32 = 128;
/// A line is so high, and it begins so near its left end.
const HIGH: (usize, usize) = (16, 76);
const BEGINS: usize = 40;
/// The title is the game's own words, in thicker letters than aLogs draws: they fit by more than that, other words by far less.
const TITLE_FITS: f64 = 0.5;
/// Both lines are written no smaller than this, and have so much room: of a longer text only the words that fit in stand there. Where it
/// is close, nobody knows which it is.
const SMALLEST: f64 = 40.0;
const TITLE_ROOM: f64 = 522.0;
const NAME_ROOM: f64 = 400.0;
const CLOSE: f64 = 0.03;
/// Names that fit so well, and about as well as the best one, can be it.
const NAME_FITS: f64 = 0.5;
const ABOUT: f64 = 0.1;
/// The picture, as large as it is drawn, from the notice's upper left corner; how much a point of it has to cover to count; by how much
/// the right one differs at most, and by how much more every other one.
const PICTURE: (f64, f64, f64) = (2.0, 2.0, 160.0);
const SOLID: u8 = 200;
const DIFFERS: f64 = 30.0;
const APART: f64 = 8.0;
/// Of two with the same picture the one whose name fits better by so much is it.
const AHEAD: f64 = 0.06;

/// Which part of the window a look needs (shares of it), for a window of one of these shapes.
pub fn needs(im: (usize, usize), s: &Sheet) -> (f64, f64, f64, f64) {
    let hang = (Side::Left, End::Low);
    let ((x0, y0), (x1, y1)) = (s.at(hang, LIST.0, LIST.1), s.at(hang, LIST.2, LIST.3));
    (x0 / im.0 as f64, y0 / im.1 as f64, x1 / im.0 as f64, y1 / im.1 as f64)
}

/// That part of a picture of the window, as large as on a 4K screen.
pub fn part(im: &Image, s: &Sheet) -> Image {
    s.part(im, (Side::Left, End::Low), LIST)
}

fn light(im: &Image, x: f64, y: f64) -> Option<i32> {
    let (x, y) = (x.round(), y.round());
    let inside = x >= 0.0 && y >= 0.0 && x < im.width as f64 && y < im.height as f64;
    inside.then(|| (y as usize * im.width + x as usize) * 3).and_then(|at| im.data.get(at..at + 3)).map(|p| lum([p[0], p[1], p[2]]))
}

/// Can a line be there, with its middle at `y`: something dark on a light ground?
fn written(im: &Image, l: &Line, y: f64) -> bool {
    let (n, m) = (32, 7);
    let spots = (0..n * m).map(|i| (l.from + (l.to - l.from) * (f64::from(i % n) + 0.5) / f64::from(n), y - l.up + (l.up + l.down) * (f64::from(i / n) + 0.5) / f64::from(m)));
    let (mut paper, mut ink) = (0, 0);
    for v in spots.filter_map(|(x, y)| light(im, x, y)) {
        paper += i32::from(v >= PAPER);
        ink += i32::from(v < WRITTEN);
    }
    paper * 100 >= n * m * 62 && ink >= 3
}

/// Is there anything that could be one of them? Cheap: for each look.
pub fn could_be(part: &Image) -> bool {
    middles(part).any(|y| written(part, &TITLE, y) && written(part, &NAME, y + NAME.middle - TITLE.middle))
}

/// Where a title's middle can be.
fn middles(part: &Image) -> impl Iterator<Item = f64> + use<> {
    let (from, to) = (TITLE.up + AROUND, part.height as f64 - (NAME.middle - TITLE.middle) - NAME.down);
    (0..).map(move |i| from + 6.0 * f64::from(i)).take_while(move |y| *y <= to)
}

/// What is written there, and where its middle really is.
fn read(part: &Image, l: &Line, y: f64) -> Option<(Image, f64)> {
    let top = y - l.up - AROUND;
    let (mask, _) = faint_ink(&part.crop_i((l.from - AROUND) as i64, top.round() as i64, l.to as i64, (y + l.down).round() as i64))?;
    let (x0, y0, _, y1) = mask.getbbox()?;
    let (x0, y0, y1) = (x0 as usize, y0 as usize, y1 as usize);
    // (all of it, and nothing that comes in from above or below)
    let whole = y0 > AROUND as usize && y1 + 1 < mask.height && (HIGH.0..=HIGH.1).contains(&(y1 - y0)) && x0 <= AROUND as usize + BEGINS;
    Some((ink_of(&mask)?, top + (y0 + y1) as f64 / 2.0)).filter(|_| whole)
}

/// One of them.
pub struct Notice {
    pub name: Image,
    /// Its upper end, in that part of the picture.
    top: f64,
}

/// The ones that are there, from above. (`titles`: how the game's words can stand there, drawn.)
pub fn notices(part: &Image, titles: &[Image]) -> Vec<Notice> {
    let (mut out, mut free) = (vec![], 0.0);
    for y in middles(part) {
        if y < free || !written(part, &TITLE, y) || !written(part, &NAME, y + NAME.middle - TITLE.middle) {
            continue;
        }
        let Some((_, middle)) = read(part, &TITLE, y).filter(|(line, _)| titles.iter().any(|t| drawn_fit(line, t) >= TITLE_FITS)) else { continue };
        if let Some((name, _)) = read(part, &NAME, middle + NAME.middle - TITLE.middle) {
            out.push(Notice { name, top: middle - TITLE.middle });
            free = middle + 120.0;
        }
    }
    out
}

/// How a text can stand in a line with so much room: all of it, or as many of its words as fit in.
fn stands(text: &str, room: f64, r: &NameReader) -> Vec<String> {
    let (text, long) = (text.trim(), |t: &str| r.font.width(t, SMALLEST));
    let cut = |room: f64| {
        let words = breaks(text).into_iter().filter(|i| *i < text.len() && long(text[..*i].trim_end()) <= room).last();
        // (one word that is too long is broken anywhere)
        let end = words.or_else(|| text.char_indices().map(|c| c.0).filter(|i| *i > 0 && long(&text[..*i]) <= room).last());
        text[..end.unwrap_or(text.len())].trim_end().to_string()
    };
    let one = |room: f64| if long(text) <= room { text.to_string() } else { cut(room) };
    let mut all = vec![one(room * (1.0 - CLOSE)), one(room), one(room * (1.0 + CLOSE))];
    all.dedup();
    all
}

/// The title as it can stand there, drawn.
pub fn titles(title: &str, r: &NameReader) -> Vec<Image> {
    stands(title, TITLE_ROOM, r).iter().filter_map(|t| r.drawn(t)).collect()
}

/// Names as they can stand in such a notice, and whose each is.
pub struct Names {
    shown: Vec<Shown>,
}

struct Shown {
    text: String,
    /// How many times as long as high it is, drawn.
    long: f64,
    whose: Vec<usize>,
}

impl Names {
    pub fn of<'a>(names: impl Iterator<Item = &'a str>, r: &NameReader) -> Names {
        let mut all: BTreeMap<String, Vec<usize>> = BTreeMap::new();
        for (i, name) in names.enumerate() {
            stands(name, NAME_ROOM, r).into_iter().filter(|t| !t.is_empty()).for_each(|t| all.entry(t).or_default().push(i));
        }
        let long = |t: &str| r.drawn(t).map_or(0.0, |d| d.width as f64 / d.height.max(1) as f64);
        Names { shown: all.into_iter().map(|(text, whose)| Shown { long: long(&text), text, whose }).collect() }
    }

    /// How many different texts there are.
    pub fn len(&self) -> usize {
        self.shown.len()
    }

    pub fn is_empty(&self) -> bool {
        self.shown.is_empty()
    }

    /// Whose name it can be: the best first.
    pub fn near(&self, line: &Image, r: &NameReader) -> Vec<Near> {
        let long = line.width as f64 / line.height.max(1) as f64;
        let can = |s: &Shown| s.long.min(long) / s.long.max(long) >= 0.86;
        let mut fits: Vec<(f64, usize)> = self.shown.iter().enumerate().filter(|(_, s)| can(s)).filter_map(|(i, s)| Some((like(line, &r.drawn(&s.text)?), i))).filter(|f| f.0 >= NAME_FITS).collect();
        fits.sort_by(|a, b| b.0.total_cmp(&a.0));
        let best = fits.first().map_or(0.0, |f| f.0);
        let mut out: Vec<Near> = vec![];
        for (fits, shown) in fits.into_iter().filter(|f| f.0 >= best - ABOUT) {
            for i in &self.shown[shown].whose {
                if out.iter().all(|o| o.which != *i) {
                    out.push(Near { which: *i, fits, shown });
                }
            }
        }
        out
    }

    /// Which one it is, each with by how much its picture differs. None: that isn't certain.
    pub fn settled(&self, line: &Image, all: &[(Near, f64)], r: &NameReader) -> Option<usize> {
        let best = all.iter().map(|a| a.1).min_by(f64::total_cmp).filter(|d| *d <= DIFFERS)?;
        let alike: Vec<&Near> = all.iter().filter(|a| a.1 < best + APART).map(|a| &a.0).collect();
        // (the names of two levels of a thing differ by one sign, and by that they are told)
        let sooner = |a: &Near, b: &Near| {
            let (t, u) = (self.shown[a.shown].text.as_str(), self.shown[b.shown].text.as_str());
            a.fits >= b.fits + AHEAD || t != u && (one_sign(line, t, u, r) || r.drawn(t).zip(r.drawn(u)).is_some_and(|(x, y)| rather(line, (t, &x), (u, &y), r)))
        };
        alike.iter().find(|a| alike.iter().all(|b| b.which == a.which || sooner(a, b))).map(|a| a.which)
    }
}

/// A name that fits: whose it is, how well, and how it stands there.
#[derive(Clone, Copy, Debug)]
pub struct Near {
    pub which: usize,
    pub fits: f64,
    shown: usize,
}

/// By how much a picture of the game differs from the one on a notice. None: it has next to nothing solid.
pub fn differs(part: &Image, n: &Notice, art: &Image) -> Option<f64> {
    const STEP: usize = 4;
    let side = PICTURE.2 as usize;
    let art = art.convert(Mode::Rgba).resize(side, side, Some(Filter::Box));
    let solid: Vec<(usize, usize, [i32; 3])> = (0..side * side).filter(|i| (i % side) % STEP == 0 && (i / side) % STEP == 0).filter_map(|i| {
        let p = &art.data[i * 4..i * 4 + 4];
        (p[3] >= SOLID).then(|| (i % side, i / side, [i32::from(p[0]), i32::from(p[1]), i32::from(p[2])]))
    }).collect();
    if solid.len() < 40 {
        return None;
    }
    let at = |dx: i64, dy: i64| {
        let (x0, y0) = (PICTURE.0 as i64 + dx, (n.top + PICTURE.1).round() as i64 + dy);
        let sum: i32 = solid.iter().map(|(x, y, c)| {
            let (x, y) = (x0 + *x as i64, y0 + *y as i64);
            if x < 0 || y < 0 || x >= part.width as i64 || y >= part.height as i64 {
                return 3 * 128;
            }
            let p = &part.data[(y as usize * part.width + x as usize) * 3..][..3];
            (0..3).map(|i| (i32::from(p[i]) - c[i]).abs()).sum()
        }).sum();
        f64::from(sum) / (3 * solid.len()) as f64
    };
    (-3..=3).flat_map(|u| (-3..=3).map(move |v| (2 * u, 2 * v))).map(|(u, v)| at(u, v)).min_by(f64::total_cmp)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gamefont::{FONT_NAME, GameFont};

    /// Letters as thin as the game's (those of tests/data/font are blobs): each of its own strokes between nine points.
    fn letters() -> NameReader {
        let dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/data/font");
        let mut f = GameFont::open(&dir, FONT_NAME).expect("the synthetic font");
        const W: usize = 30;
        const H: usize = 44;
        const PAD: usize = 10;
        let signs: Vec<char> = ('0'..='9').chain('A'..='Z').chain('a'..='z').chain("()-".chars()).collect();
        let (cw, ch) = (W + 2 * PAD + 4, H + 2 * PAD + 4);
        let high = ch * signs.len();
        let mut atlas = Image::new(Mode::L, cw, high, &[0]);
        let strokes: Vec<[(f64, f64); 2]> = (0..3).flat_map(|i| (0..2).flat_map(move |k| [[(f64::from(k), f64::from(i)), (f64::from(k + 1), f64::from(i))], [(f64::from(i), f64::from(k)), (f64::from(i), f64::from(k + 1))]])).collect();
        f.glyphs.clear();
        for (n, c) in signs.iter().enumerate() {
            let mut which = (*c as u32).wrapping_mul(2_654_435_761) >> 11;
            while (which & 0xfff).count_ones() < 5 {
                which = which.wrapping_mul(31).wrapping_add(7);
            }
            for (y, x) in (0..ch).flat_map(|y| (0..cw).map(move |x| (y, x))) {
                let (u, v) = (x as f64 - (PAD + 2) as f64, y as f64 - (PAD + 2) as f64);
                let far = strokes.iter().enumerate().filter(|(i, _)| which >> i & 1 == 1).map(|(_, [a, b])| {
                    let at = |p: &(f64, f64)| (p.0 * W as f64 / 2.0, p.1 * H as f64 / 2.0);
                    let ((ax, ay), (bx, by)) = (at(a), at(b));
                    (u - u.clamp(ax.min(bx), ax.max(bx))).hypot(v - v.clamp(ay.min(by), ay.max(by)))
                }).fold(f64::INFINITY, f64::min);
                atlas.data[(n * ch + y) * cw + x] = (128.0 + (3.2 - far) * 12.8).clamp(0.0, 255.0) as u8;
            }
            f.glyphs.insert(*c as u32, [(PAD + 2) as f64, (high - n * ch - ch + PAD + 2) as f64, W as f64, H as f64, 3.0, H as f64, W as f64 + 7.0]);
        }
        f.glyphs.insert(' ' as u32, [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 20.0]);
        (f.atlas, f.others) = (atlas, vec![]);
        for (key, v) in [("padding", PAD as f64), ("point_size", 64.0), ("ascent", 52.0), ("descent", -12.0), ("atlas_height", high as f64)] {
            f.meta[key] = serde_json::json!(v);
        }
        NameReader::new(f)
    }

    fn blend(im: &mut Image, x: i64, y: i64, c: [f64; 3], a: f64) {
        if x >= 0 && y >= 0 && x < im.width as i64 && y < im.height as i64 && a > 0.0 {
            let at = (y as usize * im.width + x as usize) * 3;
            (0..3).for_each(|i| im.data[at + i] = (f64::from(im.data[at + i]) * (1.0 - a) + c[i] * a).round() as u8);
        }
    }

    /// A text with its middle there, as large as fits in the room (no smaller than 40, no larger than `most`).
    fn write(im: &mut Image, r: &NameReader, text: &str, (x, middle): (f64, f64), room: f64, most: f64, c: [f64; 3]) {
        let px = (40..=most as i64).rev().map(|p| p as f64).find(|p| r.font.width(text, *p) <= room).unwrap_or(SMALLEST);
        let (f, _) = r.font.field(text, px);
        let (_, y0, _, y1) = f.point(|v| if v > 128 { 255.0 } else { 0.0 }).getbbox().unwrap();
        let top = middle - f64::from(y0 as i32 + y1 as i32) / 2.0;
        for (i, v) in f.data.iter().enumerate() {
            blend(im, (x + (i % f.width) as f64) as i64, (top + (i / f.width) as f64) as i64, c, ((f64::from(*v) - 116.0) / 24.0).clamp(0.0, 1.0));
        }
    }

    /// A thing's picture: two colours in a ring.
    fn art(a: [u8; 3], b: [u8; 3]) -> Image {
        let mut im = Image::new(Mode::Rgba, 64, 64, &[0, 0, 0, 0]);
        for i in 0..64 * 64 {
            let (x, y) = ((i % 64) as f64 - 31.5, (i / 64) as f64 - 31.5);
            if (x * x + y * y).sqrt() < 26.0 {
                let c = if x > y { a } else { b };
                im.data[i * 4..i * 4 + 4].copy_from_slice(&[c[0], c[1], c[2], 255]);
            }
        }
        im
    }

    /// The world, and over it notices: how far down each is, the thing's picture, and its name.
    fn window((w, h): (usize, usize), r: &NameReader, all: &[(f64, &Image, &str)]) -> Image {
        let mut im = Image::new(Mode::Rgb, 3840 * w * 9 / (16 * h), 2160, &[0, 0, 0]);
        for i in 0..im.data.len() / 3 {
            let (x, y) = (i % im.width, i / im.width);
            let v = 70 + ((x / 90 + y / 70) % 5) * 28;
            im.data[i * 3..i * 3 + 3].copy_from_slice(&[v as u8, (v + 18) as u8, (v / 2) as u8]);
        }
        for (top, art, name) in all {
            let (x0, y0) = (94.0, 1190.0 + top);
            for (y, x) in (0..166).flat_map(|y| (0..780).map(move |x| (y, x))) {
                let (u, v) = ((f64::from(x) - 83.0).min(0.0) + (f64::from(x) - 697.0).max(0.0), f64::from(y) - 83.0);
                blend(&mut im, x0 as i64 + i64::from(x), y0 as i64 + i64::from(y), [243.0, 245.0, 255.0], if (u * u + v * v).sqrt() <= 83.0 { 0.7 } else { 0.0 });
            }
            let big = art.resize(160, 160, Some(Filter::Bicubic));
            for (i, p) in big.data.chunks_exact(4).enumerate() {
                blend(&mut im, x0 as i64 + 2 + (i % 160) as i64, y0 as i64 + 2 + (i / 160) as i64, [p[0], p[1], p[2]].map(f64::from), f64::from(p[3]) / 255.0);
            }
            write(&mut im, r, "New Thing Found", (x0 + 188.0, y0 + 46.0), TITLE_ROOM, 64.0, [61.0, 61.0, 80.0]);
            write(&mut im, r, name, (x0 + 188.0, y0 + 119.0), NAME_ROOM, 60.0, [93.0, 99.0, 113.0]);
        }
        im.resize(w, h, Some(Filter::Box))
    }

    fn told(im: &Image, r: &NameReader, things: &[(&str, &Image)]) -> Vec<Option<usize>> {
        let s = Sheet::of((im.width, im.height))[0];
        let part = part(im, &s);
        let names = Names::of(things.iter().map(|t| t.0), r);
        if !could_be(&part) {
            return vec![];
        }
        notices(&part, &titles("New Thing Found", r)).iter().map(|n| {
            let all: Vec<(Near, f64)> = names.near(&n.name, r).into_iter().filter_map(|c| Some((c, differs(&part, n, things[c.which].1)?))).collect();
            names.settled(&n.name, &all, r)
        }).collect()
    }

    #[test]
    fn a_notice_says_which_thing_is_new() {
        let r = letters();
        let (red, blue, green) = (art([200, 40, 40], [240, 200, 60]), art([40, 60, 200], [90, 220, 230]), art([40, 160, 60], [20, 60, 30]));
        let things = [("Rose Bread", &red), ("Rose Broth", &blue), ("Well (Level 3)", &green), ("Well (Level 7)", &green), ("Stone Path", &red)];
        for size in [(3840, 2160), (2560, 1440), (1920, 1080), (3440, 1440)] {
            assert_eq!(told(&window(size, &r, &[]), &r, &things), [], "{size:?}: nothing is there");
            for (i, (name, art)) in things.iter().enumerate() {
                assert_eq!(told(&window(size, &r, &[(60.0 + 50.0 * i as f64, art, name)]), &r, &things), [Some(i)], "{size:?}: {name}");
            }
            assert_eq!(told(&window(size, &r, &[(20.0, &blue, "Rose Broth"), (210.0, &red, "Stone Path")]), &r, &things), [Some(1), Some(4)], "{size:?}: two at once");
        }
    }

    /// Name and picture have to agree, and where both leave two open, nothing is said.
    #[test]
    fn what_is_not_certain_is_left_open() {
        let r = letters();
        let (red, blue) = (art([200, 40, 40], [240, 200, 60]), art([40, 60, 200], [90, 220, 230]));
        let size = (2560, 1440);
        // the right name with another thing's picture; a thing that isn't known; two things with one name and one picture
        assert_eq!(told(&window(size, &r, &[(80.0, &blue, "Rose Bread")]), &r, &[("Rose Bread", &red), ("Stone Path", &blue)]), [None]);
        assert_eq!(told(&window(size, &r, &[(80.0, &red, "Magic Lamp")]), &r, &[("Rose Bread", &red), ("Stone Path", &blue)]), [None]);
        assert_eq!(told(&window(size, &r, &[(80.0, &red, "Rose Bread")]), &r, &[("Rose Bread", &red), ("Rose Bread", &red)]), [None]);
        // (the same name, but pictures that differ)
        assert_eq!(told(&window(size, &r, &[(80.0, &red, "Rose Bread")]), &r, &[("Rose Bread", &blue), ("Rose Bread", &red)]), [Some(1)]);
    }

    /// A long name is cut off after a word; where it is close nobody knows whether it is.
    #[test]
    fn a_long_name_stands_there_as_far_as_it_fits() {
        let r = letters();
        let long = |t: &str| r.font.width(t, SMALLEST);
        let name = "Serene Courtyard Square Edged Paving";
        let shown = stands(name, NAME_ROOM, &r);
        assert!(!shown.is_empty() && shown.iter().all(|s| name.starts_with(s.as_str()) && s.len() < name.len() && long(s) <= NAME_ROOM * (1.0 + CLOSE) && !s.ends_with(' ')), "{shown:?}");
        assert_eq!(stands("Rose Bread", NAME_ROOM, &r), ["Rose Bread"]);
        let just = long("Rose Bread Two");
        assert_eq!(stands("Rose Bread Two", just * 1.01, &r), ["Rose Bread", "Rose Bread Two"]);
    }
}
