//! The game's Journey Journal: the Log's button to it, its three parts with their counters, and a part's page with the list at its
//! left and the open entry at its right. The pages are told by their signs and colours. Which entry a row is, and which page of
//! it is open, is told by the game's own words in the game's own letters, so it is the same in every language.
//!
//! All places are px of a 4K screen, from the edge of the window the game hangs each part at: sideways and up and down, so any
//! window will do, a wider one and a higher one too.

use crate::bar::px;
use crate::names::{NameReader, characters_at, drawn_fit, ink_of, overlap};
use alogs_pil::{Filter, Image, Mode};

pub(crate) type Rgb = [u8; 3];
pub(crate) type BoxF = (f64, f64, f64, f64);

/// Writings, Landscapes, Curio.
pub const PARTS: usize = 3;

// ---- the game's words

/// One page of an entry: the game's number of it, its title, and how its text begins.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Page {
    pub id: i64,
    pub title: String,
    pub text: String,
}

/// One line of the list.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Entry {
    pub name: String,
    pub pages: Vec<Page>,
}

/// The whole Journal in the game's language.
#[derive(Clone, Debug, Default)]
pub struct Journal {
    pub parts: [Vec<Entry>; PARTS],
}

impl Journal {
    /// How many pages a part has.
    pub fn of(&self, part: usize) -> usize {
        self.parts[part].iter().map(|e| e.pages.len()).sum()
    }
}

/// A text without the signs that only colour it ("<style=...>"). What the game shows as it stands ("<Thirty>") stays.
pub fn plain(text: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(at) = rest.find('<') {
        let (before, tag) = rest.split_at(at);
        out.push_str(before);
        match tag.find('>').filter(|end| tag[1..*end].starts_with('/') || tag[1..*end].contains('=') || ["b", "i", "u", "s", "br"].contains(&&tag[1..*end])) {
            Some(end) => rest = &tag[end + 1..],
            None => {
                out.push('<');
                rest = &tag[1..];
            }
        }
    }
    out.push_str(rest);
    out
}

/// The words, drawn: the same ones are compared with many lines.
pub struct Drawn {
    pub journal: Journal,
    names: [Vec<Option<Image>>; PARTS],
}

impl Drawn {
    pub fn new(journal: Journal, r: &NameReader) -> Drawn {
        let names = std::array::from_fn(|p| journal.parts[p].iter().map(|e| r.drawn(&e.name)).collect());
        Drawn { journal, names }
    }
}

// ---- the window

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Left,
    Middle,
    Right,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum End {
    Top,
    Half,
    Low,
}

/// Where a part of a page hangs.
pub type Hang = (Side, End);

/// A window as the game lays its pages out in it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sheet {
    /// Its pixels to one of a 4K screen.
    pub k: f64,
    left: f64,
    /// The page's size in px of a 4K screen: 3840 x 2160, or wider, or higher.
    pub wide: f64,
    pub high: f64,
}

/// As wide as the game's layout says its pages get, in px of a 4K screen.
const WIDEST: f64 = 2.6 * 2160.0;
/// 4:3. No screen in use is higher.
const HIGHEST: f64 = 2880.0;

impl Sheet {
    /// The ways the pages can lie in a window of this size. One; two where the window is so wide that they may end before it does
    /// (never seen). None for a window no screen has.
    pub fn of((w, h): (usize, usize)) -> Vec<Sheet> {
        let (w, h) = (w as f64, h as f64);
        let k = (w / 3840.0).min(h / 2160.0);
        if k < 0.25 || h / k > HIGHEST + 1.0 {
            return vec![];
        }
        let mut all = vec![Sheet { k, left: 0.0, wide: w / k, high: h / k }];
        if w / k > WIDEST + 1.0 {
            all.push(Sheet { k, left: (w - WIDEST * k) / 2.0, wide: WIDEST, high: h / k });
        }
        all
    }

    /// A place of the page in the window.
    pub fn at(&self, (side, end): Hang, x: f64, y: f64) -> (f64, f64) {
        let x = x + match side {
            Side::Left => 0.0,
            Side::Middle => (self.wide - 3840.0) / 2.0,
            Side::Right => self.wide - 3840.0,
        };
        let y = y + match end {
            End::Top => 0.0,
            End::Half => (self.high - 2160.0) / 2.0,
            End::Low => self.high - 2160.0,
        };
        (self.left + x * self.k, y * self.k)
    }

    /// A box of the page as it would be on a 4K screen: everything is read from such parts, by the same places and limits.
    pub(crate) fn part(&self, im: &Image, hang: Hang, b: BoxF) -> Image {
        let ((x0, y0), (x1, y1)) = (self.at(hang, b.0, b.1), self.at(hang, b.2, b.3));
        let part = im.crop_i(x0.round() as i64, y0.round() as i64, x1.round() as i64, y1.round() as i64).convert(Mode::Rgb);
        let (w, h) = ((b.2 - b.0).round().max(1.0) as usize, (b.3 - b.1).round().max(1.0) as usize);
        match part.width.cmp(&w) {
            std::cmp::Ordering::Less => part.resize(w, h, Some(Filter::Bicubic)),
            std::cmp::Ordering::Equal if part.height == h => part,
            _ => part.resize(w, h, Some(Filter::Box)),
        }
    }
}

pub(crate) fn lum(p: Rgb) -> i32 {
    (299 * i32::from(p[0]) + 587 * i32::from(p[1]) + 114 * i32::from(p[2])) / 1000
}

pub(crate) fn far(a: Rgb, b: Rgb) -> i32 {
    (0..3).map(|c| (i32::from(a[c]) - i32::from(b[c])).abs()).max().unwrap_or(0)
}

/// How many of the points on a ring around a place are so.
fn ring(im: &Image, (x, y): (f64, f64), r: f64, n: usize, is: impl Fn(Rgb) -> bool) -> usize {
    (0..n).map(|i| i as f64 * std::f64::consts::TAU / n as f64).filter(|a| is(px(im, (x + r * a.cos()).round() as i64, (y + r * a.sin()).round() as i64))).count()
}

// ---- lines of text

/// The letters' colour: of names, texts and the counter; of titles; and the chosen row's.
const INK: Rgb = [94, 99, 112];
const TITLE_INK: Rgb = [64, 64, 80];
pub(crate) const WHITE: Rgb = [255, 255, 255];

/// A part's text, white on black: what is nearer to the letters' colour than to the ground. The ground is the colour in the middle
/// of all (of every fifth point): letters cover little.
pub(crate) fn ink(part: &Image, colour: Rgb) -> Option<Image> {
    let all: Vec<Rgb> = part.data.chunks_exact(3).map(|p| [p[0], p[1], p[2]]).collect();
    let mut ground = [0; 3];
    let mut one: Vec<u8> = vec![0; all.len().div_ceil(5)];
    for (c, g) in ground.iter_mut().enumerate() {
        one.iter_mut().zip(all.iter().step_by(5)).for_each(|(o, p)| *o = p[c]);
        let half = one.len() / 2;
        *g = *one.select_nth_unstable(half).1;
    }
    let near = far(ground, colour) / 2;
    if near < 20 {
        return None;
    }
    Some(Image::from_raw(Mode::L, part.width, part.height, all.iter().map(|p| if far(*p, colour) < near { 255 } else { 0 }).collect()))
}

fn lit_rows(mask: &Image) -> Vec<bool> {
    (0..mask.height).map(|y| mask.data[y * mask.width..(y + 1) * mask.width].iter().any(|v| *v > 127)).collect()
}

/// A name in its box: one line, which is never higher than this, or two where it is too long for one.
pub(crate) fn one_or_two(mask: &Image, one_line: usize) -> Option<Vec<Image>> {
    let (_, top, _, low) = mask.getbbox()?;
    let (top, low) = (top as usize, low as usize);
    let part = |a: usize, b: usize| ink_of(&mask.crop_i(0, a as i64, mask.width as i64, b as i64));
    if low - top <= one_line {
        return Some(vec![part(top, low)?]);
    }
    // the emptiest line near the middle
    let (from, to) = (top + (low - top) * 7 / 20, top + (low - top) * 13 / 20);
    let count = |y: usize| mask.data[y * mask.width..(y + 1) * mask.width].iter().filter(|v| **v > 127).count();
    let gap = (from..to).min_by_key(|y| (count(*y), y.abs_diff((top + low) / 2)))?;
    Some(vec![part(top, gap)?, part(gap, low)?])
}

/// One line of the list's names is never higher than this; two are.
const ONE_LINE: usize = 64;

/// The lines of a text: where there is ink, with nothing between them.
pub(crate) fn lines(mask: &Image) -> Vec<Image> {
    let lit = lit_rows(mask);
    let mut out = vec![];
    let mut from = None;
    for y in 0..=lit.len() {
        match (lit.get(y).copied().unwrap_or(false), from) {
            (true, None) => from = Some(y),
            (false, Some(f)) => {
                if y - f >= 16 {
                    out.extend(ink_of(&mask.crop_i(0, f as i64, mask.width as i64, y as i64)));
                }
                from = None;
            }
            _ => {}
        }
    }
    out
}

/// Where a line of this text can end: between two words, or between any two signs in a script without spaces.
pub(crate) fn breaks(text: &str) -> Vec<usize> {
    let close = |c: char| ('\u{e00}'..='\u{e7f}').contains(&c) || ('\u{2e80}'..='\u{9fff}').contains(&c) || ('\u{f900}'..='\u{ffef}').contains(&c);
    let signs: Vec<(usize, char)> = text.char_indices().collect();
    signs.windows(2).filter(|w| w[1].1.is_whitespace() || close(w[0].1) || close(w[1].1)).map(|w| w[1].0).chain([text.len()]).collect()
}

/// How well a line is a drawn text. (Not worth a whole look when one is much longer than the other, or when next to nothing of
/// their ink lies on each other at every sixth point.)
pub(crate) fn like(line: &Image, drawn: &Image) -> f64 {
    let (a, b) = (line.width as f64 / line.height as f64, drawn.width as f64 / drawn.height as f64);
    if a.min(b) / a.max(b) < 0.8 || rough(line, drawn) < ROUGH { 0.0 } else { drawn_fit(line, drawn) }
}

fn rough(line: &Image, drawn: &Image) -> f64 {
    let (mut both, mut any) = (0, 0);
    let columns: Vec<(usize, usize)> = (0..line.width).step_by(3).map(|x| (x, x * drawn.width / line.width)).collect();
    for y in (0..line.height).step_by(2) {
        let (a, b) = (&line.data[y * line.width..][..line.width], &drawn.data[y * drawn.height / line.height * drawn.width..][..drawn.width]);
        for (x, u) in &columns {
            let (s, t) = (a[*x] > 127, b[*u] > 127);
            both += u32::from(s && t);
            any += u32::from(s || t);
        }
    }
    f64::from(both) / f64::from(any.max(1))
}

/// Texts that are the same share far more than this, also when they lie a point beside each other.
const ROUGH: f64 = 0.3;

/// How well two lines are this name, broken in two. Drawn is only what can be it by the lengths of both.
pub(crate) fn two_fit(shown: [&Image; 2], name: &str, r: &NameReader) -> f64 {
    let long = |text: &str| r.font.width(text, TEXT_PX);
    let first = shown[0].width as f64 / (shown[0].width + shown[1].width) as f64;
    let parts = breaks(name).into_iter().filter(|i| *i < name.len()).map(|i| [name[..i].trim(), name[i..].trim()]);
    let fits = parts.filter(|[a, b]| (long(a) / (long(a) + long(b)).max(1.0) - first).abs() < 0.08);
    fits.filter_map(|[a, b]| Some((like(shown[0], &r.drawn(a)?) + like(shown[1], &r.drawn(b)?)) / 2.0)).fold(0.0, f64::max)
}

/// Is a line the first of two texts rather than the second? Told by the signs they don't share alone: "Part 1" and "Part 2" are
/// nearly the same as a whole.
pub(crate) fn rather(line: &Image, (this, drawn): (&str, &Image), (other, drawn_other): (&str, &Image), r: &NameReader) -> bool {
    let (a, b): (Vec<char>, Vec<char>) = (this.chars().collect(), other.chars().collect());
    let before = a.iter().zip(&b).take_while(|(x, y)| x == y).count();
    let after = a[before..].iter().rev().zip(b[before..].iter().rev()).take_while(|(x, y)| x == y).count();
    let fit = |t: &[char], drawn: &Image| {
        let wide = |c: &[char]| r.font.width(&c.iter().collect::<String>(), TEXT_PX);
        let all = wide(t).max(1.0);
        let (from, to) = (wide(&t[..before]) / all, 1.0 - wide(&t[t.len() - after..]) / all);
        let cut = |im: &Image| {
            let (w, more) = (im.width as f64, im.height as f64 * 0.08);
            im.crop_i((from * w - more).round().max(0.0) as i64, 0, (to * w + more).round().min(w) as i64, im.height as i64)
        };
        let (shown, drawn) = (cut(line), cut(drawn));
        if shown.width == 0 || drawn.width == 0 { 0.0 } else { overlap(&shown, &drawn.resize(shown.width, shown.height, Some(Filter::Nearest)), 1) }
    };
    fit(&a, drawn) - fit(&b, drawn_other) >= RATHER
}

/// Which of these texts a line is, drawn as they are: the one that fits best, when it is clearly ahead of every other one.
pub(crate) fn said(line: &Image, texts: &[(&str, Option<&Image>)], r: &NameReader) -> Option<usize> {
    let fits: Vec<f64> = texts.iter().map(|t| t.1.map_or(0.0, |d| like(line, d))).collect();
    let best = (0..fits.len()).max_by(|a, b| fits[*a].total_cmp(&fits[*b])).filter(|b| fits[*b] >= FITS)?;
    let this = (texts[best].0, texts[best].1?);
    let sure = (0..fits.len()).filter(|i| *i != best && fits[*i] > fits[best] - AHEAD).all(|i| texts[i].1.is_some_and(|d| rather(line, this, (texts[i].0, d), r)));
    sure.then_some(best)
}

/// The best of some, when it fits well and is clearly ahead of the next.
pub(crate) fn clear<T: Copy>(fits: impl Iterator<Item = (f64, T)>, least: f64, ahead: f64) -> Option<T> {
    let (mut best, mut next): (Option<(f64, T)>, f64) = (None, 0.0);
    for f in fits {
        match best {
            Some(b) if f.0 <= b.0 => next = next.max(f.0),
            _ => {
                next = best.map_or(0.0, |b| b.0);
                best = Some(f);
            }
        }
    }
    best.filter(|b| b.0 >= least && b.0 - next >= ahead).map(|b| b.1)
}

/// A line of the page is this name, title or text when it fits so well, and so far ahead of the next one.
pub(crate) const FITS: f64 = 0.62;
pub(crate) const AHEAD: f64 = 0.06;
/// By so much a line has to be one of two texts rather than the other, at the signs they don't share.
const RATHER: f64 = 0.12;
/// The same for a number as a whole: two of them differ in one digit only. (Each is read in two places.)
const COUNT_FITS: f64 = 0.68;
const COUNT_AHEAD: f64 = 0.03;
/// And for one digit.
pub(crate) const DIGIT_AHEAD: f64 = 0.05;

/// "37/85", when a part has 85: digit by digit on both sides of the stroke. Where a small window lets digits touch, the whole.
fn count_in(line: &Image, of: usize, r: &NameReader) -> Option<usize> {
    let signs = characters_at(line);
    let digits = of.to_string().len();
    let read = |from: usize, to: usize| r.number_in(&line.crop_i(from as i64, 0, to as i64, line.height as i64), DIGIT_AHEAD, false, false);
    if let Some(stroke) = signs.len().checked_sub(digits + 1).filter(|i| (1..=digits).contains(i)) {
        let behind = signs[stroke + 1].0;
        if read(behind, line.width) == Some(of as i64)
            && let Some(n) = read(0, signs[stroke].0)
        {
            return usize::try_from(n).ok().filter(|n| *n <= of);
        }
    }
    clear((0..=of).filter_map(|n| Some((drawn_fit(line, &r.drawn(&format!("{n}/{of}"))?), n))), COUNT_FITS, COUNT_AHEAD)
}

// ---- the pages

/// The round button at the Log's upper right, a book with a star and three rings: where to click. None on any other page.
pub fn log_button(im: &Image, s: &Sheet) -> Option<(f64, f64)> {
    const AT: (f64, f64) = (3651.0, 121.0);
    const LIGHT: [(f64, f64); 11] = [(-44.0, 0.0), (44.0, 0.0), (0.0, -42.0), (0.0, 43.0), (-34.0, -20.0), (36.0, -22.0), (-34.0, 20.0), (36.0, 22.0), (-5.0, -1.0), (26.0, -11.0), (26.0, 21.0)];
    const DARK: [(f64, f64); 12] = [(-20.0, -22.0), (0.0, -23.0), (12.0, -22.0), (-20.0, -3.0), (13.0, -2.0), (-20.0, 9.0), (10.0, 9.0), (-20.0, 17.0), (0.0, 17.0), (12.0, 17.0), (26.0, -20.0), (26.0, 1.0)];
    let hang = (Side::Right, End::Top);
    let part = s.part(im, hang, (AT.0 - 64.0, AT.1 - 64.0, AT.0 + 64.0, AT.1 + 64.0));
    let dot = |(x, y): &(f64, f64)| px(&part, (64.0 + x) as i64, (64.0 + y) as i64);
    let plain = |p: Rgb| p.iter().max().zip(p.iter().min()).is_some_and(|(a, b)| a - b <= 24);
    let light = LIGHT.iter().map(dot).filter(|p| lum(*p) >= 205 && plain(*p)).count();
    let dark = DARK.iter().map(dot).filter(|p| lum(*p) <= 125).count();
    (light + 2 >= LIGHT.len() && dark + 2 >= DARK.len()).then(|| s.at(hang, AT.0, AT.1))
}

/// The Journal's first page: where to click for each of its parts, and how many pages of it the player has.
#[derive(Clone, Debug, PartialEq)]
pub struct Covers {
    pub cards: [(f64, f64); PARTS],
    pub counts: [Option<usize>; PARTS],
}

/// The round signs of the three parts, in their colours.
const SIGNS: [((f64, f64), Rgb); PARTS] = [((549.0, 1298.0), [75, 131, 228]), ((1615.0, 1298.0), [139, 155, 60]), ((2666.0, 1298.0), [123, 123, 235])];

pub fn covers(im: &Image, s: &Sheet, d: &Drawn, r: &NameReader) -> Option<Covers> {
    let hang = (Side::Middle, End::Half);
    let sign = |((x, y), colour): ((f64, f64), Rgb)| {
        let part = s.part(im, hang, (x - 100.0, y - 100.0, x + 100.0, y + 100.0));
        ring(&part, (100.0, 100.0), 83.0, 16, |p| far(p, colour) <= 26) >= 11
    };
    if !SIGNS.into_iter().all(sign) {
        return None;
    }
    let counts = std::array::from_fn(|i| {
        let (x, y) = SIGNS[i].0;
        let line = ink_of(&ink(&s.part(im, hang, (x + 98.0, y + 12.0, x + 330.0, y + 62.0)), WHITE)?)?;
        count_in(&line, d.journal.of(i), r)
    });
    Some(Covers { cards: SIGNS.map(|((x, y), _)| s.at(hang, x + 240.0, y - 200.0)), counts })
}

/// A row of a part's list.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Row {
    /// Its middle, in px of a 4K screen from the window's upper end.
    pub middle: f64,
    /// All of it is in sight.
    pub whole: bool,
    pub chosen: bool,
    /// Which entry of the part it is. None: not clear.
    pub entry: Option<usize>,
}

/// The list is between these, and its rows stand this far apart.
const FROM: f64 = 112.0;
const LIST_TOP: f64 = 196.0;
const LIST_LOW: f64 = 2010.0;
pub const PITCH: f64 = 179.25;
/// The dark edge at a row's left.
const EDGE: Rgb = [124, 129, 155];

/// The list's rows, without their names. Empty on any other page.
pub fn rows(im: &Image, s: &Sheet) -> Vec<Row> {
    let hang = (Side::Left, End::Top);
    let part = s.part(im, hang, (FROM, LIST_TOP, 184.0, LIST_LOW + s.high - 2160.0));
    // where it is so down the list, in so many of these columns; a few lines missing don't matter
    let runs = |(x0, x1): (f64, f64), is: &dyn Fn(Rgb) -> bool, wide: usize, least: usize| {
        let (x0, x1) = ((x0 - FROM) as i64, (x1 - FROM) as i64);
        let mut out: Vec<(usize, usize)> = vec![];
        for y in (0..part.height).filter(|y| (x0..x1).filter(|x| is(px(&part, *x, *y as i64))).count() >= wide) {
            match out.last_mut() {
                Some(r) if y - r.1 <= 4 => r.1 = y,
                _ => out.push((y, y)),
            }
        }
        out.retain(|r| r.1 - r.0 >= least);
        out
    };
    let row = |(a, b): (usize, usize), high: f64, by: f64, chosen: bool| {
        let (a, b) = (LIST_TOP + a as f64, LIST_TOP + b as f64 + 1.0);
        let whole = (b - a - high).abs() <= by;
        // (a row that is partly out of sight is cut off at the list's end)
        let middle = if whole { (a + b) / 2.0 } else if a < LIST_TOP + 120.0 { b - high / 2.0 } else { a + high / 2.0 };
        Row { middle, whole, chosen, entry: None }
    };
    // (the chosen one has a pattern of dots there, in other colours at every window size: what stays is that it is dark)
    let mut rows: Vec<Row> = runs((118.0, 152.0), &|p| far(p, EDGE) <= 16, 6, 40).into_iter().map(|r| row(r, 135.0, 15.0, false)).collect();
    rows.extend(runs((153.0, 184.0), &|p| lum(p) <= 128, 22, 60).into_iter().map(|r| row(r, 154.0, 14.0, true)));
    rows.sort_by(|a, b| a.middle.total_cmp(&b.middle));
    // one below the other, as far apart as the list has them (a group's title takes more room), and one of them chosen at most
    let list = rows.windows(2).all(|w| w[1].middle - w[0].middle >= PITCH - 12.0) && rows.iter().filter(|r| r.chosen).count() <= 1 && rows.len() <= 24;
    if list { rows } else { vec![] }
}

/// A part's page: its list with the names, and the counter below it ("Collection Progress 37/85").
#[derive(Clone, Debug, PartialEq)]
pub struct List {
    pub rows: Vec<Row>,
    pub count: Option<usize>,
    /// Where the list ends, as a row's middle: the last one that is whole stands above it.
    pub low: f64,
}

/// An entry has one row. Where two are read as the same one, one of them is wrong, and nobody can say which.
fn once(rows: &mut [Row]) {
    let all: Vec<Option<usize>> = rows.iter().map(|r| r.entry).collect();
    for r in rows.iter_mut().filter(|r| all.iter().filter(|e| **e == r.entry).count() > 1) {
        r.entry = None;
    }
}

/// Where a row is clicked.
pub fn row_at(s: &Sheet, middle: f64) -> (f64, f64) {
    s.at((Side::Left, End::Top), 900.0, middle)
}

/// Over the list, for the wheel.
pub fn list_at(s: &Sheet) -> (f64, f64) {
    s.at((Side::Left, End::Half), 600.0, 1100.0)
}

/// Where the pointer is in nothing's way, on each of the pages.
pub fn rest_at(s: &Sheet) -> (f64, f64) {
    s.at((Side::Left, End::Top), 1130.0, 110.0)
}

/// A part's rows with their names, as the part `part` has them, and the counter.
pub fn named(im: &Image, s: &Sheet, mut rows: Vec<Row>, part: usize, d: &Drawn, r: &NameReader) -> List {
    for row in rows.iter_mut().filter(|r| r.whole) {
        // (the name's box, and a little more: the longest names fill it to its end. Beside the chosen one the page is as light as
        // its letters)
        let b = (174.0, row.middle - 33.0, if row.chosen { 1027.0 } else { 1036.0 }, row.middle + 70.0);
        row.entry = name_in(&s.part(im, (Side::Left, End::Top), b), row.chosen, part, d, r);
    }
    once(&mut rows);
    let counter = s.part(im, (Side::Left, End::Low), (300.0, 1975.0, 1060.0, 2045.0));
    let count = ink(&counter, INK).and_then(|m| count_in(&last_word(&m)?, d.journal.of(part), r));
    List { rows, count, low: LIST_LOW + s.high - 2160.0 - 100.0 }
}

/// Which entry a row's box names.
pub fn name_in(row: &Image, chosen: bool, part: usize, d: &Drawn, r: &NameReader) -> Option<usize> {
    let entries = &d.journal.parts[part];
    let mut mask = ink(row, if chosen { WHITE } else { INK })?;
    if chosen {
        // (its round corner: what is beside it is light too)
        let (w, h) = (mask.width, mask.height);
        (h.saturating_sub(16)..h).for_each(|y| mask.data[(y + 1) * w - 14.min(w)..(y + 1) * w].fill(0));
    }
    let shown = one_or_two(&mask, ONE_LINE)?;
    match &shown[..] {
        [one] => said(one, &entries.iter().zip(&d.names[part]).map(|(e, drawn)| (e.name.as_str(), drawn.as_ref())).collect::<Vec<_>>(), r),
        [a, b] => clear(entries.iter().enumerate().map(|(i, e)| (two_fit([a, b], &e.name, r), i)), FITS, AHEAD),
        _ => None,
    }
}

/// What stands behind a line's last wide gap.
fn last_word(mask: &Image) -> Option<Image> {
    let line = ink_of(mask)?;
    let lit: Vec<bool> = (0..line.width).map(|x| (0..line.height).any(|y| line.data[y * line.width + x] > 127)).collect();
    let (mut x, mut empty) = (line.width, 0);
    while x > 0 {
        x -= 1;
        empty = if lit[x] { 0 } else { empty + 1 };
        if empty > line.height / 4 {
            return ink_of(&line.crop_i((x + empty) as i64, 0, line.width as i64, line.height as i64));
        }
    }
    Some(line)
}

/// The signs at the right half's lower end: how many pages of the open entry the player has, which of them is open, and where to
/// click for another: on its number, or, in a book, on the arrow to the next one.
#[derive(Clone, Debug, PartialEq)]
pub struct Pages {
    pub of: usize,
    pub nth: usize,
    pub book: bool,
    /// For each page; in a book the arrow's place, for all the same.
    pub to: Vec<(f64, f64)>,
}

/// The signs' middle, and how far apart numbers and a book's dots are.
const TURN: (f64, f64) = (2528.0, 1980.0);
const NUMBER_STEP: f64 = 162.0;
const DOT_STEP: f64 = 38.5;
/// More pages than any entry has.
const MOST_PAGES: usize = 13;

pub fn pages(im: &Image, s: &Sheet) -> Option<Pages> {
    let hang = (Side::Middle, End::Low);
    const HALF: f64 = 1120.0;
    let part = s.part(im, hang, (TURN.0 - HALF, TURN.1 - 70.0, TURN.0 + HALF, TURN.1 + 70.0));
    let dark = |p: Rgb| far(p, [61, 61, 80]) <= 30;
    let light = |p: Rgb| lum(p) >= 222;
    let place = |i: usize, n: usize, step: f64| (i as f64 - (n as f64 - 1.0) / 2.0) * step;
    // numbers in round signs: a dark one (the open page's), the others light with a dark number
    let number = |x: f64| {
        let at = (HALF + x, 70.0);
        if ring(&part, at, 42.0, 12, dark) >= 10 {
            return Some(true);
        }
        let inked = (-20..=20).step_by(4).flat_map(|dy| (-16..=16).step_by(4).map(move |dx| (dx, dy))).filter(|(dx, dy)| lum(px(&part, at.0 as i64 + dx, 70 + dy)) < 150).count();
        (ring(&part, at, 42.0, 12, light) >= 10 && (5..=60).contains(&inked)).then_some(false)
    };
    let most = ((HALF - 60.0) * 2.0 / NUMBER_STEP) as usize;
    for n in (1..=most.min(MOST_PAGES)).rev() {
        let signs: Option<Vec<bool>> = (0..n).map(|i| number(place(i, n, NUMBER_STEP))).collect();
        let Some(signs) = signs else { continue };
        let open: Vec<usize> = (0..n).filter(|i| signs[*i]).collect();
        if let [nth] = open[..] {
            return Some(Pages { of: n, nth, book: false, to: (0..n).map(|i| s.at(hang, TURN.0 + place(i, n, NUMBER_STEP), TURN.1)).collect() });
        }
    }
    // a book: a dot for each page (the open one's is white) between two arrows. In a small window one is two points wide
    let dot = |x: f64| {
        let at = |dx: i64, dy: i64| lum(px(&part, (HALF + x).round() as i64 + dx, 70 + dy));
        (-3..=3).filter(|dx| at(*dx, 0) <= 105).count() >= 3 && [(0, 13), (0, -13), (13, 0), (-13, 0)].into_iter().all(|(dx, dy)| at(dx, dy) >= 150)
    };
    // an arrow that leads somewhere is a light sign with a dark tip; one that doesn't only a thin ring with a grey one
    let arrow = |x: f64| {
        let at = (HALF + x, 70.0);
        let tip = (-14..=18).any(|dx| dark(px(&part, at.0 as i64 + dx, 70)));
        ring(&part, at, 42.0, 12, light) >= 10 && tip
    };
    let idle = |x: f64| {
        let dot = |a: f64, r: f64| lum(px(&part, (HALF + x + r * a.cos()).round() as i64, (70.0 + r * a.sin()).round() as i64));
        let on = |a: f64| (47..=53).map(|r| dot(a, f64::from(r))).min().unwrap_or(0) + 9 <= dot(a, 41.0).min(dot(a, 60.0));
        let around = (0..16).map(|i| f64::from(i) * std::f64::consts::TAU / 16.0);
        let ground = around.clone().map(|a| dot(a, 41.0)).sum::<i32>() / 16;
        let tip = (-16..=16).map(|dx| lum(px(&part, (HALF + x).round() as i64 + dx, 70))).min().unwrap_or(0);
        around.filter(|a| on(*a)).count() >= 11 && (ground - 130..=ground - 30).contains(&tip)
    };
    for n in (1..=MOST_PAGES).rev() {
        let dots: Vec<bool> = (0..n).map(|i| dot(place(i, n, DOT_STEP))).collect();
        let open: Vec<usize> = (0..n).filter(|i| !dots[*i]).collect();
        let [nth] = open[..] else { continue };
        // (no dot beside the row: it would be a longer one)
        if n > 1 && (dot(place(0, n, DOT_STEP) - DOT_STEP) || dot(place(n - 1, n, DOT_STEP) + DOT_STEP)) {
            continue;
        }
        let side = 100.5 + DOT_STEP / 2.0 * (n as f64 - 1.0);
        // the arrows say the same: back from every page but the first, on from every page but the last
        let says = |x: f64, leads: bool| if leads { arrow(x) } else { !arrow(x) && idle(x) };
        if says(-side, nth > 0) && says(side, nth + 1 < n) {
            return Some(Pages { of: n, nth, book: true, to: vec![s.at(hang, TURN.0 + side, TURN.1); n] });
        }
    }
    None
}

/// Which page of an entry is open, by its title; where several have the same, by how its text begins. None: not clear.
pub fn open_page(im: &Image, s: &Sheet, book: bool, all: &[Page], r: &NameReader) -> Option<i64> {
    let same = |a: &str, b: &str| a.trim() == b.trim();
    if all.iter().enumerate().all(|(i, a)| all[..i].iter().all(|b| !same(&a.title, &b.title))) {
        let (hang, b) = if book { ((Side::Left, End::Top), (1340.0, 262.0, 3700.0, 352.0)) } else { ((Side::Middle, End::Top), (1400.0, 1372.0, 3660.0, 1478.0)) };
        return title_in(&s.part(im, hang, b), all, r);
    }
    text_in(&s.part(im, (Side::Left, End::Top), (1340.0, 432.0, 3740.0, 652.0)), all, r)
}

/// Which page has the title in this box.
pub fn title_in(title: &Image, all: &[Page], r: &NameReader) -> Option<i64> {
    let line = ink_of(&ink(title, TITLE_INK)?)?;
    let drawn: Vec<Option<Image>> = all.iter().map(|p| r.drawn(p.title.trim())).collect();
    said(&line, &all.iter().zip(&drawn).map(|(p, d)| (p.title.trim(), d.as_ref())).collect::<Vec<_>>(), r).map(|i| all[i].id)
}

/// Which page has the text whose beginning is in this box: its first two lines.
pub fn text_in(text: &Image, all: &[Page], r: &NameReader) -> Option<i64> {
    let shown = lines(&ink(text, INK)?);
    let shown = shown.get(..2).or(shown.get(..1))?;
    // as each page's text would stand there: what its first line says, and its second
    let of = |p: &Page| -> Vec<String> {
        let mut parts = p.text.lines().map(str::trim).filter(|l| !l.is_empty());
        let mut rest = parts.next().unwrap_or("").to_string();
        let mut out = vec![];
        for line in shown {
            let end = begins(line, &rest, r);
            out.push(rest[..end].trim().to_string());
            rest = Some(rest[end..].trim().to_string()).filter(|t| !t.is_empty()).or_else(|| parts.next().map(str::to_string)).unwrap_or_default();
        }
        out
    };
    let texts: Vec<Vec<String>> = all.iter().map(of).collect();
    // each line by itself: none may say another page than the others do
    let mut page = None;
    for (n, line) in shown.iter().enumerate() {
        let drawn: Vec<Option<Image>> = texts.iter().map(|t| r.drawn(&t[n])).collect();
        match said(line, &texts.iter().zip(&drawn).map(|(t, d)| (t[n].as_str(), d.as_ref())).collect::<Vec<_>>(), r) {
            Some(i) if page.is_none_or(|p| p == i) => page = Some(i),
            Some(_) => return None,
            None => {}
        }
    }
    page.map(|i| all[i].id)
}

/// Where in this text a line ends that begins with it.
fn begins(line: &Image, text: &str, r: &NameReader) -> usize {
    // the text's letters have one size: of the beginnings, those about as wide as the line
    let wide = |t: &str| r.font.width(t, TEXT_PX);
    let mut ends: Vec<(f64, usize)> = breaks(text).into_iter().map(|i| ((wide(&text[..i]) - line.width as f64).abs(), i)).collect();
    ends.sort_by(|a, b| a.0.total_cmp(&b.0));
    ends.truncate(3);
    ends.into_iter().filter_map(|(_, i)| Some((drawn_fit(line, &r.drawn(text[..i].trim())?), i))).fold((0.0, text.len()), |a, b| if b.0 > a.0 { b } else { a }).1
}

/// The size of the text's letters in px of a 4K screen.
const TEXT_PX: f64 = 48.0;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_modern_window_has_its_sheet() {
        for (w, h, wide, high) in [(1280, 720, 3840.0, 2160.0), (1920, 1080, 3840.0, 2160.0), (2560, 1440, 3840.0, 2160.0), (3840, 2160, 3840.0, 2160.0), (1920, 1200, 3840.0, 2400.0),
            (2560, 1600, 3840.0, 2400.0), (1280, 800, 3840.0, 2400.0), (2880, 1800, 3840.0, 2400.0), (3440, 1440, 5160.0, 2160.0), (2560, 1080, 5120.0, 2160.0), (3000, 2000, 3840.0, 2560.0),
            (1600, 1200, 3840.0, 2880.0)] {
            let all = Sheet::of((w, h));
            assert_eq!(all.len(), 1, "{w}x{h}");
            assert!((all[0].wide - wide).abs() < 1.0 && (all[0].high - high).abs() < 1.0, "{w}x{h}: {:?}", all[0]);
        }
        // so wide that the pages may end before the window does
        let all = Sheet::of((5120, 1440));
        assert_eq!(all.len(), 2);
        assert!((all[0].wide - 7680.0).abs() < 1.0 && (all[1].wide - 5616.0).abs() < 1.0);
        assert_eq!(all[1].at((Side::Left, End::Top), 0.0, 0.0), (688.0, 0.0));
        assert!(Sheet::of((1080, 1920)).is_empty());
        assert!(Sheet::of((300, 200)).is_empty());
    }

    #[test]
    fn each_part_hangs_at_its_edge() {
        let s = Sheet::of((3440, 1440))[0];
        assert_eq!(s.at((Side::Right, End::Top), 3840.0, 0.0), (3440.0, 0.0));
        assert_eq!(s.at((Side::Middle, End::Low), 1920.0, 2160.0), (1720.0, 1440.0));
        let s = Sheet::of((1920, 1200))[0];
        assert_eq!(s.at((Side::Left, End::Low), 0.0, 2160.0), (0.0, 1200.0));
        assert_eq!(s.at((Side::Middle, End::Half), 1920.0, 1080.0), (960.0, 600.0));
    }

    /// A window with parts of the Journal painted where the game hangs them.
    struct Paint {
        im: Image,
        s: Sheet,
    }

    impl Paint {
        fn new(size: (usize, usize)) -> Paint {
            Paint { im: Image::new(Mode::Rgb, size.0, size.1, &[205, 216, 214]), s: Sheet::of(size)[0] }
        }
        fn fill(&mut self, hang: Hang, b: BoxF, c: Rgb) {
            let ((x0, y0), (x1, y1)) = (self.s.at(hang, b.0, b.1), self.s.at(hang, b.2, b.3));
            for y in y0.round() as usize..(y1.round() as usize).min(self.im.height) {
                for x in x0.round() as usize..(x1.round() as usize).min(self.im.width) {
                    let i = (y * self.im.width + x) * 3;
                    self.im.data[i..i + 3].copy_from_slice(&c);
                }
            }
        }
        fn disc(&mut self, hang: Hang, (x, y): (f64, f64), r: f64, c: Rgb) {
            let mut dy = -r;
            while dy < r {
                let w = (r * r - dy * dy).max(0.0).sqrt();
                self.fill(hang, (x - w, y + dy, x + w, y + dy + 4.0), c);
                dy += 4.0;
            }
        }
        /// A list moved up by `off`, its second row the chosen one.
        fn list(&mut self, off: f64, rows: usize) {
            let top = (Side::Left, End::Top);
            let end = LIST_LOW - 23.0 + self.s.high - 2160.0;
            for i in 0..rows {
                let m = 430.5 + i as f64 * PITCH - off;
                let (a, b) = ((m - 77.0).max(221.0), (m + 77.0).min(end));
                if b - a < 10.0 {
                    continue;
                }
                if i == 1 {
                    self.fill(top, (146.0, a, 1030.0, b), [60, 60, 84]);
                } else {
                    self.fill(top, (150.0, a, 1030.0, b), [222, 228, 236]);
                    self.fill(top, (136.0, (m - 64.5).max(221.0), 150.0, (m + 65.0).min(end)), EDGE);
                }
            }
        }
    }

    const WINDOWS: [(usize, usize); 17] = [(1280, 720), (1366, 768), (1600, 900), (1920, 1080), (2560, 1440), (3840, 2160), (1280, 800), (1920, 1200), (2560, 1600), (2880, 1800), (3000, 2000), (1600, 1200),
        (2560, 1080), (3440, 1440), (3840, 1600), (5120, 1440), (3840, 1080)];

    /// The list's own place in the game's layout, as far as rows are clicked and the wheel is turned over it; and the pointer rests beside it.
    #[test]
    fn clicks_and_the_wheel_are_on_the_list_and_the_pointer_rests_beside_it() {
        for size in WINDOWS {
            for s in Sheet::of(size) {
                let ((x0, y0), (x1, y1)) = (s.at((Side::Left, End::Top), 111.0, 221.0), s.at((Side::Left, End::Low), 1033.0, 1987.0));
                let on = |(x, y): (f64, f64)| (x0..x1).contains(&x) && (y0..y1).contains(&y);
                assert!(on(list_at(&s)) && on(row_at(&s, 430.0)) && on(row_at(&s, 1872.0 + s.high - 2160.0)), "{size:?}");
                let rest = rest_at(&s);
                assert!(!on(rest) && rest.0 > 0.0 && rest.0 < size.0 as f64 && rest.1 > 0.0 && rest.1 < y0, "{size:?}");
            }
        }
    }

    #[test]
    fn the_list_in_every_window() {
        for size in WINDOWS {
            let mut p = Paint::new(size);
            p.list(0.0, 14);
            let got = rows(&p.im, &p.s);
            let whole: Vec<&Row> = got.iter().filter(|r| r.whole).collect();
            let fit = ((p.s.high - 2160.0 + 1987.0 - 221.0 - 56.0) / PITCH) as usize;
            assert!(whole.len() >= fit.min(14) - 1, "{size:?}: {} of {fit}", whole.len());
            for (i, r) in whole.iter().enumerate() {
                assert!((r.middle - 430.5 - i as f64 * PITCH).abs() < 4.0, "{size:?}: {r:?}");
                assert_eq!(r.chosen, i == 1, "{size:?}");
            }
            // moved by less than a row: the first is cut off
            let mut p = Paint::new(size);
            p.list(170.0, 14);
            let got = rows(&p.im, &p.s);
            assert!(!got[0].whole && got[1].whole && got[1].chosen, "{size:?}: {got:?}");
            assert!(rows(&Paint::new(size).im, &p.s).is_empty());
        }
    }

    #[test]
    fn the_open_entrys_signs_in_every_window() {
        let low = (Side::Middle, End::Low);
        for size in WINDOWS {
            for n in 1..=9 {
                let nth = n / 2;
                let mut p = Paint::new(size);
                for i in 0..n {
                    let x = TURN.0 + (i as f64 - (n as f64 - 1.0) / 2.0) * NUMBER_STEP;
                    p.disc(low, (x, TURN.1), 51.0, if i == nth { [61, 61, 80] } else { [248, 249, 241] });
                    p.fill(low, (x - 6.0, TURN.1 - 20.0, x + 6.0, TURN.1 + 20.0), if i == nth { [250, 250, 250] } else { [61, 61, 80] });
                }
                let got = pages(&p.im, &p.s).unwrap_or_else(|| panic!("{size:?}, {n} numbers"));
                assert_eq!((got.of, got.nth, got.book, got.to.len()), (n, nth, false, n), "{size:?}");
                let x = p.s.at(low, TURN.0 - (n as f64 - 1.0) / 2.0 * NUMBER_STEP, TURN.1);
                assert!((got.to[0].0 - x.0).abs() < 1.0 && (got.to[0].1 - x.1).abs() < 1.0);
            }
            for (n, nth) in [(1, 0), (2, 0), (2, 1), (3, 1), (5, 4), (9, 0), (9, 5)] {
                let mut p = Paint::new(size);
                let side = 100.5 + DOT_STEP / 2.0 * (n as f64 - 1.0);
                for (x, on) in [(-side, nth > 0), (side, nth + 1 < n)] {
                    if on {
                        p.disc(low, (TURN.0 + x, TURN.1), 51.0, [248, 248, 246]);
                        p.fill(low, (TURN.0 + x - 8.0, TURN.1 - 12.0, TURN.0 + x + 8.0, TURN.1 + 12.0), [61, 61, 80]);
                    } else {
                        p.disc(low, (TURN.0 + x, TURN.1), 52.0, [168, 176, 172]);
                        p.disc(low, (TURN.0 + x, TURN.1), 48.0, [205, 216, 214]);
                        p.fill(low, (TURN.0 + x - 8.0, TURN.1 - 12.0, TURN.0 + x + 8.0, TURN.1 + 12.0), [150, 152, 152]);
                    }
                }
                for i in 0..n {
                    let x = TURN.0 + (i as f64 - (n as f64 - 1.0) / 2.0) * DOT_STEP;
                    p.disc(low, (x, TURN.1), 7.0, if i == nth { [255, 255, 255] } else { [61, 61, 80] });
                }
                let got = pages(&p.im, &p.s).unwrap_or_else(|| panic!("{size:?}, {nth} of {n} dots"));
                assert_eq!((got.of, got.nth, got.book), (n, nth, true), "{size:?}");
            }
            assert_eq!(pages(&Paint::new(size).im, &Sheet::of(size)[0]), None, "{size:?}: nothing there");
        }
    }

    #[test]
    fn only_the_signs_that_colour_a_text_go() {
        assert_eq!(plain("My dream of a <style=Hint_BgD>\"Beautiful Voice Perfume\"</style> might"), "My dream of a \"Beautiful Voice Perfume\" might");
        assert_eq!(plain("<Thirty>\nAfter my birthday"), "<Thirty>\nAfter my birthday");
        assert_eq!(plain("a < b, <b>c</b>"), "a < b, c");
        assert_eq!(plain("open <"), "open <");
    }

    #[test]
    fn a_line_ends_between_words_or_signs() {
        assert_eq!(breaks("one two"), [3, 7]);
        assert_eq!(breaks("花の手紙").len(), 4);
        assert_eq!(breaks(""), [0]);
    }

    #[test]
    fn the_best_one_has_to_be_ahead() {
        assert_eq!(clear([(0.7, 1), (0.9, 2), (0.5, 3)].into_iter(), 0.6, 0.1), Some(2));
        assert_eq!(clear([(0.9, 1), (0.85, 2)].into_iter(), 0.6, 0.1), None);
        assert_eq!(clear([(0.85, 2), (0.9, 1)].into_iter(), 0.6, 0.1), None);
        assert_eq!(clear([(0.5, 1)].into_iter(), 0.6, 0.1), None);
    }
}
