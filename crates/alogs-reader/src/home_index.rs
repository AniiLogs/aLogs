//! The game's Home Index: its first page with the categories and how much of each the player has, and a category's page with its
//! tabs above, its groups at the left, a group's pieces as cards, and the category's counter below. A piece the player has is a
//! white card, any other a grey one. Which piece a card is, is told by the game's own words in the game's own letters, and by the
//! order the game puts them in: what the player has first, and both halves in the order of the game's files.
//!
//! All places are px of a 4K screen, from the edge of the window the game hangs each part at (journal.rs, `Sheet`).

use crate::gallery;
use crate::journal::{AHEAD, BoxF, DIGIT_AHEAD, End, FITS, Rgb, Sheet, Side, WHITE, breaks, clear, far, ink, like, lines, lum, one_or_two, rather, said};
use crate::names::{MIN_SCORE, NameReader, characters_at, ink_of};
use alogs_pil::{Image, Mode};
use std::collections::HashMap;

/// Resource Product, Building Materials, Mutant Plant, Furniture: in the order they are gone through.
pub const PARTS: usize = 4;

// ---- the game's words

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Piece {
    /// The game's number of it.
    pub id: i64,
    pub name: String,
    /// The name of its picture. Several can share one: the levels of one thing.
    pub picture: String,
}

/// A group of a tab: its pieces in the order the game puts them.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Group {
    pub name: String,
    pub pieces: Vec<Piece>,
    /// Whole sets, on wider cards.
    pub sets: bool,
    /// The number the game puts the groups of a tab in order by. Those with the same one can stand in any order.
    pub rank: i64,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Tab {
    pub name: String,
    pub groups: Vec<Group>,
}

/// The whole Home Index in the game's language.
#[derive(Clone, Debug, Default)]
pub struct Index {
    pub parts: [Vec<Tab>; PARTS],
}

impl Index {
    /// How many pieces the files have of a category. (The game counts only those that are out.)
    pub fn of(&self, part: usize) -> usize {
        self.parts[part].iter().flat_map(|t| &t.groups).map(|g| g.pieces.len()).sum()
    }
}

// ---- the first page

/// The middle of each category's round sign, a gold star, and of its counter.
const STARS: [(f64, f64); PARTS] = [(387.0, 991.0), (1594.5, 932.5), (1080.5, 1688.5), (2196.5, 1765.5)];
const COUNTERS: [(f64, f64); PARTS] = [(751.0, 1018.0), (1932.0, 959.0), (1445.0, 1715.0), (2561.0, 1793.0)];
const GOLD: Rgb = [250, 210, 125];
/// So much the page moves with a controller.
const HIGHER: f64 = -38.0;

/// Where to click for each category, and how many of its pieces the player has, of how many.
#[derive(Clone, Debug, PartialEq)]
pub struct Covers {
    pub cards: [(f64, f64); PARTS],
    pub counts: [Option<(usize, usize)>; PARTS],
}

pub fn covers(im: &Image, s: &Sheet, r: &NameReader) -> Option<Covers> {
    let hang = (Side::Middle, End::Half);
    let gold = |p: Rgb| far(p, GOLD) <= 30;
    // (with a controller there is a line with its buttons below the page, and all of it stands higher: the stars' lowest points
    // say so)
    let mut ends: Vec<usize> = STARS.iter().filter_map(|(x, y)| {
        let part = s.part(im, hang, (x - 60.0, *y, x + 60.0, y + 96.0));
        (0..part.height).rev().find(|row| (0..part.width).filter(|c| gold(at(&part, *c, *row))).count() >= 5)
    }).collect();
    if ends.len() < PARTS {
        return None;
    }
    ends.sort_unstable();
    let by = if ends[PARTS / 2] >= 60 { 0.0 } else { HIGHER };
    if !STARS.iter().all(|(x, y)| (0.14..0.6).contains(&share(&s.part(im, hang, (x - 90.0, y + by - 90.0, x + 90.0, y + by + 90.0)), gold))) {
        return None;
    }
    let counts = COUNTERS.map(|(x, y)| {
        let y = y + by;
        let part = s.part(im, hang, (x - 180.0, y - 23.0, x + 180.0, y + 26.0));
        both_in(&masked(&part, |p| lum(p) <= 180), r)
    });
    Some(Covers { cards: STARS.map(|(x, y)| s.at(hang, x + 300.0, y + by - 200.0)), counts })
}

fn share(part: &Image, is: impl Fn(Rgb) -> bool) -> f64 {
    part.data.chunks_exact(3).filter(|p| is([p[0], p[1], p[2]])).count() as f64 / (part.width * part.height).max(1) as f64
}

fn masked(part: &Image, is: impl Fn(Rgb) -> bool) -> Image {
    Image::from_raw(Mode::L, part.width, part.height, part.data.chunks_exact(3).map(|p| if is([p[0], p[1], p[2]]) { 255 } else { 0 }).collect())
}

/// "292/1001": both numbers. They can be of two sizes, so each is read by itself, on its side of the stroke.
pub fn both_in(mask: &Image, r: &NameReader) -> Option<(usize, usize)> {
    let line = ink_of(mask)?;
    let signs = characters_at(&line);
    let part = |a: usize, b: usize| ink_of(&line.crop_i(a as i64, 0, b as i64, line.height as i64));
    let read = |a: usize, b: usize| part(a, b).and_then(|p| r.number_in(&p, DIGIT_AHEAD, false, false)).and_then(|n| usize::try_from(n).ok());
    let stroke = |i: &usize| part(signs[*i].0, signs[*i].1).is_some_and(|p| leans(&p));
    let mut all = (1..signs.len().saturating_sub(1)).filter(stroke).filter_map(|i| Some((read(0, signs[i].0)?, read(signs[i + 1].0, line.width)?))).filter(|(n, of)| n <= of);
    all.next().filter(|_| all.next().is_none())
}

/// A stroke that leans to the right: a thin line from the lower left to the upper right.
fn leans(sign: &Image) -> bool {
    let (w, h) = (sign.width, sign.height);
    let row = |y: usize| {
        let lit: Vec<usize> = (0..w).filter(|x| sign.data[y * w + x] > 127).collect();
        lit.first().zip(lit.last()).map(|(a, b)| ((a + b) as f64 / 2.0 / w as f64, (b - a + 1) as f64 / w as f64))
    };
    if w * 10 > h * 7 || h < 8 {
        return false;
    }
    let (Some(top), Some(half), Some(low)) = (row(h / 10), row(h / 2), row(h - 1 - h / 10)) else { return false };
    top.0 > half.0 + 0.12 && half.0 > low.0 + 0.12 && [top, half, low].iter().all(|r| r.1 <= 0.68)
}

// ---- a category's page

/// Its counter's ground.
const ORANGE: Rgb = [255, 156, 81];
/// What is chosen, a tab or a group, is as dark as this.
const DARK: Rgb = [62, 64, 83];
const TEXT: Rgb = [62, 63, 80];

/// The last tab's middle, and how far apart tabs are.
const TAB: (f64, f64) = (3466.0, 121.0);
const TAB_STEP: f64 = 471.0;
/// A group's round sign, or, where the groups have none, the sign its name stands on; and how far apart they are.
const SIGN: (f64, f64) = (207.0, 364.0);
const SIGN_STEP: f64 = 179.25;
const PLATE: (f64, f64) = (378.0, 372.0);
const PLATE_STEP: f64 = 153.0;
/// The groups' list lies between these.
const GROUPS: (f64, f64) = (282.0, 1867.0);
/// The cards' list begins here, and ends so far above the counter.
const LIST_TOP: f64 = 230.0;
const ABOVE: f64 = 98.0;

/// How cards stand: where the first one begins, how wide one is, how far apart they are sideways and down, and how high one is.
#[derive(Clone, Copy, Debug)]
struct Grid {
    x: f64,
    wide: f64,
    step: f64,
    down: f64,
    high: f64,
    /// A card's name, from its upper left corner.
    name: BoxF,
    /// The ground of what the player hasn't got.
    grey: Rgb,
}

const SMALL: Grid = Grid { x: 704.0, wide: 349.0, step: 405.0, down: 512.0, high: 458.0, name: (8.0, 368.0, 341.0, 450.0), grey: [126, 126, 138] };
const WIDE: Grid = Grid { x: 896.0, wide: 756.0, step: 806.5, down: 539.0, high: 485.0, name: (16.0, 396.0, 560.0, 474.0), grey: [144, 144, 154] };
/// One line of a card's name is never higher than this; two are.
const ONE_LINE: usize = 46;
/// More columns than any window has.
const MOST_COLUMNS: usize = 24;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Card {
    pub row: usize,
    pub column: usize,
    /// Its upper edge, in px of a 4K screen from the window's upper end.
    pub top: f64,
    /// All of it is in sight.
    pub whole: bool,
    /// The player has it.
    pub has: bool,
    /// Which piece of the group it is. None: not clear, or not looked at.
    pub piece: Option<usize>,
}

/// A category's page without its names.
#[derive(Clone, Debug, PartialEq)]
pub struct Page {
    /// "292/1001", and the upper edge of its sign.
    pub count: Option<(usize, usize)>,
    pub counter: f64,
    /// The sign of the chosen group: its middle.
    pub sign: Option<f64>,
    pub cards: Vec<Card>,
    /// Its cards are whole sets.
    pub sets: bool,
    /// Nothing stands below its last row: there is room for more.
    pub ends: bool,
    /// So many cards stand side by side where the list goes on.
    pub columns: usize,
}

/// Runs of lines that are so, a few lines between them don't matter: the first and last line of each.
fn runs(n: usize, gap: usize, least: usize, is: impl Fn(usize) -> bool) -> Vec<(usize, usize)> {
    let mut out: Vec<(usize, usize)> = vec![];
    for y in (0..n).filter(|y| is(*y)) {
        match out.last_mut() {
            Some(r) if y - r.1 <= gap => r.1 = y,
            _ => out.push((y, y)),
        }
    }
    out.retain(|r| r.1 - r.0 + 1 >= least);
    out
}

/// The page of a category. None on any other page: it is told by its counter's sign.
pub fn page(im: &Image, s: &Sheet, r: &NameReader) -> Option<Page> {
    let tall = s.high - 2160.0;
    let hang = (Side::Left, End::Low);
    let edge = s.part(im, hang, (712.0, 1780.0, 728.0, 2040.0));
    let orange = |y: usize| (0..16).filter(|x| far(at(&edge, *x, y), ORANGE) <= 22).count() >= 12;
    let signs: Vec<(usize, usize)> = runs(edge.height, 2, 46, orange).into_iter().filter(|(a, b)| b - a <= 64).collect();
    let [(top, low)] = signs[..] else { return None };
    let (top, low) = (1780.0 + top as f64, 1780.0 + low as f64);
    // (its ends are round, and its line goes on to the right: as long as its upper edge is straight, where the numbers reach it too)
    let sign = s.part(im, hang, (704.0, top + 1.0, 1200.0, low));
    let straight = runs(sign.width, 60, 200, |x| (1..4).any(|y| far(at(&sign, x, y), ORANGE) <= 30));
    let count = straight.first().and_then(|(a, b)| both_in(&masked(&sign.crop_i(*a as i64 + 8, 0, *b as i64 - 7, sign.height as i64), |p| far(p, WHITE) <= 72), r));
    let counter = top + tall;
    // the chosen group's sign is dark down its left
    let column = s.part(im, (Side::Left, End::Top), (158.0, GROUPS.0 - 30.0, 174.0, GROUPS.1 + tall + 20.0));
    let dark: Vec<(usize, usize)> = runs(column.height, 3, 44, |y| (0..16).filter(|x| far(at(&column, *x, y), DARK) <= 20).count() >= 9);
    let sign = if let [(a, b)] = dark[..] { Some(GROUPS.0 - 30.0 + (a + b + 1) as f64 / 2.0) } else { None };
    let end = counter - ABOVE;
    let small = cards(im, s, &SMALL, end);
    // (where the cards are wide the first ones begin further right)
    let wide = if small.is_empty() { cards(im, s, &WIDE, end) } else { vec![] };
    let sets = !wide.is_empty();
    let (cards, down) = if sets { (wide, WIDE.down) } else { (small, SMALL.down) };
    let ends = cards.last().is_some_and(|c| c.whole && c.top + down + 30.0 < end);
    Some(Page { count, counter, sign, sets, cards, ends, columns: columns(im.width, s, sets) })
}

fn at(im: &Image, x: usize, y: usize) -> Rgb {
    let i = (y * im.width + x) * 3;
    [im.data[i], im.data[i + 1], im.data[i + 2]]
}

/// The cards in sight, row by row.
fn cards(im: &Image, s: &Sheet, g: &Grid, end: f64) -> Vec<Card> {
    let hang = (Side::Left, End::Top);
    let white = |p: Rgb| p.iter().min().is_some_and(|v| *v >= 242);
    let grey = |p: Rgb| far(p, g.grey) <= 12;
    // down the first column, beside its pictures
    let strip = s.part(im, hang, (g.x + 3.0, LIST_TOP, g.x + 17.0, end));
    let so = |is: &dyn Fn(Rgb) -> bool, y: usize| (0..strip.width).filter(|x| is(at(&strip, *x, y))).count() * 10 >= strip.width * 6;
    // (a card has a notch at its side, and a long name begins that far left. Between two rows there are 54)
    let mut found: Vec<(usize, usize)> = runs(strip.height, 36, 24, |y| so(&white, y));
    found.extend(runs(strip.height, 36, 24, |y| so(&grey, y)));
    found.sort_unstable();
    let mut out: Vec<Card> = vec![];
    for (row, (a, b)) in found.into_iter().enumerate() {
        let (a, b) = (LIST_TOP + a as f64, LIST_TOP + b as f64 + 1.0);
        let whole = (b - a - g.high).abs() <= 16.0;
        // (a row that is partly out of sight is cut off at the list's end)
        let top = if whole { (a + b - g.high) / 2.0 } else if a < LIST_TOP + 40.0 { b - g.high } else { a };
        if b - a > g.high + 14.0 || out.last().is_some_and(|c| top - c.top < g.down - 14.0) {
            return vec![]; // (nothing of the kind)
        }
        for column in 0..MOST_COLUMNS {
            let x = g.x + g.step * column as f64;
            if s.at(hang, x + g.wide, 0.0).0 > im.width as f64 {
                break;
            }
            let part = s.part(im, hang, (x + 4.0, a + 14.0, x + 14.0, (b - 14.0).max(a + 15.0)));
            let (w, n) = (share(&part, white), share(&part, grey));
            if w.max(n) < 0.6 {
                break;
            }
            out.push(Card { row, column, top, whole, has: w > n, piece: None });
        }
    }
    out
}

/// Which tab is open, of so many.
pub fn open_tab(im: &Image, s: &Sheet, tabs: usize) -> Option<usize> {
    let dark = |i: &usize| {
        let x = tab_x(*i, tabs);
        let part = s.part(im, (Side::Right, End::Top), (x - 150.0, 147.0, x + 150.0, 159.0));
        share(&part, |p| lum(p) <= 120) >= 0.6
    };
    let all: Vec<usize> = (0..tabs).filter(dark).collect();
    if let [one] = all[..] { Some(one) } else { None }
}

fn tab_x(i: usize, tabs: usize) -> f64 {
    TAB.0 - TAB_STEP * (tabs - 1 - i) as f64
}

pub fn tab_at(s: &Sheet, i: usize, tabs: usize) -> (f64, f64) {
    s.at((Side::Right, End::Top), tab_x(i, tabs), TAB.1)
}

/// Where a group is clicked, by its sign's middle.
pub fn group_at(s: &Sheet, middle: f64) -> (f64, f64) {
    s.at((Side::Left, End::Top), SIGN.0, middle)
}

/// Over the groups' list and over the cards, for the wheel; and where the pointer is in nothing's way.
pub fn groups_at(s: &Sheet) -> (f64, f64) {
    s.at((Side::Left, End::Half), 400.0, 1100.0)
}

pub fn cards_at(s: &Sheet) -> (f64, f64) {
    s.at((Side::Middle, End::Half), 2100.0, 1100.0)
}

pub fn rest_at(s: &Sheet) -> (f64, f64) {
    s.at((Side::Left, End::Top), 1500.0, 120.0)
}

/// Where a group's sign stands while the list isn't moved, and how far apart they are. `plates`: groups without a round sign.
pub fn sign_at(group: usize, plates: bool) -> f64 {
    if plates { PLATE.1 + PLATE_STEP * group as f64 } else { SIGN.1 + SIGN_STEP * group as f64 }
}

/// As far as a group's sign can stand down the list and be clicked.
pub fn sign_end(s: &Sheet) -> f64 {
    GROUPS.1 + s.high - 2160.0 - 50.0
}

/// How far the groups' list is moved up: told by the names that are clear beside their signs. None: no name is.
pub fn moved_up(im: &Image, s: &Sheet, groups: &[Group], r: &NameReader) -> Option<f64> {
    let drawn: Vec<Option<Image>> = groups.iter().map(|g| r.drawn(&g.name)).collect();
    let texts: Vec<(&str, Option<&Image>)> = groups.iter().zip(&drawn).map(|(g, d)| (g.name.as_str(), d.as_ref())).collect();
    let mut by: Vec<f64> = vec![];
    for band in 0..((s.high - 2160.0 + GROUPS.1 - GROUPS.0) / 300.0).ceil() as usize {
        // (the ground is a picture: a band of it at a time is even enough)
        let top = GROUPS.0 - 20.0 + 300.0 * band as f64;
        let part = s.part(im, (Side::Left, End::Top), (286.0, top, 702.0, top + 360.0));
        let Some(mask) = ink(&part, TEXT) else { continue };
        let lit = |y: usize| mask.data[y * mask.width..(y + 1) * mask.width].iter().any(|v| *v > 127);
        for (a, b) in runs(mask.height, 2, 18, lit).into_iter().filter(|(a, b)| b - a < 64 && *a > 0 && *b + 1 < mask.height) {
            let Some(line) = ink_of(&mask.crop_i(0, a as i64, mask.width as i64, b as i64 + 1)) else { continue };
            if let Some(g) = said(&line, &texts, r) {
                by.push(sign_at(g, false) - (top + (a + b) as f64 / 2.0));
            }
        }
    }
    by.sort_by(f64::total_cmp);
    // (names of other heights stand a few points off the signs' middle)
    let half = by.get(by.len() / 2).copied()?;
    let near = by.iter().filter(|b| (*b - half).abs() <= 16.0).count();
    (near * 2 > by.len()).then(|| if half.abs() <= 16.0 { 0.0 } else { half })
}

// ---- which piece a card is

/// The pieces' names of the group that is looked at, drawn as far as they were needed.
#[derive(Default)]
pub struct Drawn {
    /// The one that is looked at last.
    groups: Vec<Names>,
}

/// Those of one group, by piece and by which part of its name; and how long each name is.
#[derive(Default)]
struct Names {
    of: (usize, usize, usize),
    lines: HashMap<(usize, usize, usize), Option<Image>>,
    long: Vec<f64>,
}

/// So many groups' names are kept: as many as can stand in one place of a tab's list, and the one before.
const KEPT: usize = 5;

impl Drawn {
    fn open(&mut self, which: (usize, usize, usize)) -> &mut Names {
        let at = self.groups.iter().position(|g| g.of == which);
        let group = at.map_or_else(|| Names { of: which, ..Names::default() }, |i| self.groups.remove(i));
        if self.groups.len() >= KEPT {
            self.groups.remove(0);
        }
        self.groups.push(group);
        let last = self.groups.len() - 1;
        &mut self.groups[last]
    }

    fn part(&mut self, piece: usize, (from, to): (usize, usize), name: &str, r: &NameReader) -> Option<&Image> {
        self.groups.last_mut()?.lines.entry((piece, from, to)).or_insert_with(|| r.drawn(name[from..to].trim())).as_ref()
    }

    /// Draws a group's names as the game will set them, before its cards are there.
    pub fn prepare(&mut self, which: (usize, usize, usize), group: &Group, r: &NameReader) {
        let names = self.open(which);
        if !names.long.is_empty() {
            return;
        }
        names.long = group.pieces.iter().map(|p| r.font.width(&p.name, 48.0).max(1.0)).collect();
        for (i, p) in group.pieces.iter().enumerate() {
            for (from, to) in set(&p.name, r) {
                self.part(i, (from, to), &p.name, r);
            }
        }
    }
}

/// How the game sets a name on a small card: in one line, or in two smaller ones with as much as there is room for in the first.
fn set(name: &str, r: &NameReader) -> Vec<(usize, usize)> {
    let wide = SMALL.name.2 - SMALL.name.0 - 8.0;
    let long = |t: &str, px: f64| r.font.width(t.trim(), px);
    if long(name, 40.0) <= wide {
        return vec![(0, name.len())];
    }
    let two = [36.0, 33.0, 30.0].into_iter().find_map(|px| breaks(name).into_iter().filter(|i| long(&name[..*i], px) <= wide).last().filter(|i| long(&name[*i..], px) <= wide));
    two.map_or(vec![], |i| vec![(0, i), (i, name.len())])
}

/// A line that was too long for its card ends in three dots at half its height: what stands before them.
fn before_dots(line: &Image) -> Option<Image> {
    let signs = characters_at(line);
    let dots = signs.len().checked_sub(3).filter(|n| *n > 0)?;
    let small = |s: &(usize, usize, usize)| (s.1 - s.0) * 10 <= line.height * 4 && s.2 * 10 <= line.height * 4;
    signs[dots..].iter().all(small).then(|| ink_of(&line.crop_i(0, 0, signs[dots - 1].1 as i64, line.height as i64)))?
}

/// A small card's name: one line or two. Two stand so close that the tail of a "g" reaches down beside the signs of the second one, so
/// each sign belongs to the line it begins in. Where a tail touches a sign below it, both are parted where they are thinnest.
fn name_lines(mask: &Image) -> Option<Vec<Image>> {
    let two = one_or_two(mask, ONE_LINE)?;
    let (_, top, _, low) = mask.getbbox()?;
    if two.len() < 2 {
        return Some(two);
    }
    let (w, top, low) = (mask.width, top as usize, low as usize);
    let count = |y: usize| mask.data[y * w..(y + 1) * w].iter().filter(|v| **v > 127).count() as i64;
    // the first line ends where its letters have their feet: there the ink is suddenly gone, but for the tails
    let gap = (top + (low - top) * 7 / 20..top + (low - top) * 13 / 20).max_by_key(|y| count(y - 2) + count(y - 1) - count(*y) - count(y + 1))?;
    // a tail is never deeper than that
    let deep = gap + (low - top) / 6;
    let mut left: Vec<bool> = mask.data.iter().map(|v| *v > 127).collect();
    let mut lines = [vec![0u8; left.len()], vec![0u8; left.len()]];
    for from in 0..left.len() {
        let sign = sign_from(&mut left, w, from);
        if sign.is_empty() {
            continue;
        }
        // (row by row, so each sign is come upon where it begins)
        let cut = if from / w >= gap {
            0
        } else if sign.iter().all(|at| at / w <= deep) {
            mask.height
        } else {
            (gap..=deep).rev().min_by_key(|y| sign.iter().filter(|at| *at / w == *y).count()).unwrap_or(gap)
        };
        sign.into_iter().for_each(|at| lines[usize::from(at / w >= cut)][at] = 255);
    }
    lines.into_iter().map(|data| ink_of(&Image::from_raw(Mode::L, w, mask.height, data))).collect()
}

/// How well a card's lines are this name.
fn name_fits(shown: &[Image], piece: usize, name: &str, d: &mut Drawn, r: &NameReader) -> f64 {
    const PX: f64 = 48.0;
    let long = |t: &str| r.font.width(t.trim(), PX).max(1.0);
    let cut = shown.last().and_then(before_dots);
    match (shown, cut) {
        ([one], None) => d.part(piece, (0, name.len()), name, r).map_or(0.0, |i| like(one, i)),
        ([a, b], None) => {
            let first = a.width as f64 / (a.width + b.width) as f64;
            let at: Vec<usize> = breaks(name).into_iter().filter(|i| *i < name.len() && (long(&name[..*i]) / (long(&name[..*i]) + long(&name[*i..])) - first).abs() < 0.07).collect();
            let fit = |d: &mut Drawn, i: usize| Some(like(a, d.part(piece, (0, i), name, r)?).min(like(b, d.part(piece, (i, name.len()), name, r)?)));
            at.into_iter().filter_map(|i| fit(d, i)).fold(0.0, f64::max)
        }
        ([a, _], Some(b)) => {
            // (only as much of the second line as there is room for)
            let ends: Vec<usize> = name.char_indices().map(|c| c.0).chain([name.len()]).collect();
            let mut best = 0.0f64;
            for i in breaks(name).into_iter().filter(|i| *i < name.len()) {
                let want = b.width as f64 * long(&name[..i]) / a.width as f64;
                let near: Vec<usize> = ends.iter().copied().filter(|e| *e > i && *e < name.len() && (long(&name[i..*e]) - want).abs() <= want * 0.12).collect();
                if near.is_empty() {
                    continue;
                }
                let Some(one) = d.part(piece, (0, i), name, r).map(|t| like(a, t)).filter(|f| *f >= FITS) else { continue };
                // (where exactly it was cut shows only in how well it fits)
                let two = near.into_iter().filter_map(|end| d.part(piece, (i, end), name, r).map(|t| like(&b, t))).fold(0.0, f64::max);
                best = best.max(one.min(two));
            }
            best
        }
        _ => 0.0,
    }
}

/// Names the white cards that are whole. Each by its name alone where that is clear; the others by what can stand between their
/// neighbours.
pub fn named(im: &Image, s: &Sheet, cards: &mut [Card], which: (usize, usize, usize), group: &Group, d: &mut Drawn, r: &NameReader) {
    d.open(which);
    let g = if group.sets { WIDE } else { SMALL };
    let mut fits: Vec<(usize, Vec<f64>)> = vec![];
    for (i, c) in cards.iter().enumerate().filter(|(_, c)| c.has && c.whole) {
        let x = g.x + g.step * c.column as f64;
        let b = (x + g.name.0, c.top + g.name.1, x + g.name.2, c.top + g.name.3);
        let part = s.part(im, (Side::Left, End::Top), b);
        let shown = ink(&part, TEXT).and_then(|m| if group.sets { lines(&m).into_iter().next().map(|l| vec![l]) } else { name_lines(&m) }).unwrap_or_default();
        fits.push((i, group.pieces.iter().enumerate().map(|(p, piece)| name_fits(&shown, p, &piece.name, d, r)).collect()));
    }
    let only: Vec<Vec<f64>> = fits.iter().map(|f| f.1.clone()).collect();
    for ((i, _), piece) in fits.iter().zip(told(&only)) {
        cards[*i].piece = piece;
    }
}

/// Where the picture of a small card stands (its middle), and how large it is drawn.
pub const PICTURES: gallery::Grid = gallery::Grid {
    side: Side::Left, columns: &[878.0], pitch: 512.0, top: 0.0, low: 0.0, size: (288.0, 288.0),
    // (over its upper corners lie signs)
    shows: gallery::Shows::Box(140.0, 126.0, 140.0, 140.0), lock: (0.0, 0.0), ground: None, wait: None,
};

/// What the player hasn't got is as good as covered by grey: so much of its own colours is left, and so much grey lies over them.
pub const DIM: gallery::Dim = (0.3, [48, 47, 58]);

pub fn picture_at(c: &Card) -> (f64, f64) {
    (PICTURES.columns[0] + SMALL.step * c.column as f64, c.top + 185.0)
}

/// The first card's upper edge while the list isn't moved.
pub const FIRST: f64 = 303.0;
/// Something the player hasn't got is darker than the page's ground as soon as a third of it is there. Nothing else is.
const DARKER: f64 = 12.0;

/// How many cards stand side by side, and how far apart their rows are.
pub fn columns(wide: usize, s: &Sheet, sets: bool) -> usize {
    let g = if sets { WIDE } else { SMALL };
    (0..MOST_COLUMNS).take_while(|c| s.at((Side::Left, End::Top), g.x + g.step * *c as f64 + g.wide, 0.0).0 <= wide as f64).count()
}

pub fn row_step(sets: bool) -> f64 {
    if sets { WIDE.down } else { SMALL.down }
}

/// The colour most of a part's points have, one by one of its three.
fn mostly(part: &Image) -> [f64; 3] {
    let mut out = [0.0; 3];
    for (c, o) in out.iter_mut().enumerate() {
        let mut one: Vec<u8> = part.data.chunks_exact(3).step_by(5).map(|p| p[c]).collect();
        let half = one.len() / 2;
        *o = if one.is_empty() { 0.0 } else { f64::from(*one.select_nth_unstable(half).1) };
    }
    out
}

/// The page's own colours left and right of a small card. (A group's long name can reach up to the first one: most of the strip is
/// free all the same.)
pub fn ground(im: &Image, s: &Sheet, c: &Card) -> [[f64; 3]; 2] {
    let x = SMALL.x + SMALL.step * c.column as f64;
    [x - 28.0, x + SMALL.wide + 28.0].map(|x| mostly(&s.part(im, (Side::Left, End::Top), (x - 8.0, c.top + 60.0, x + 8.0, c.top + 330.0))))
}

/// What of the window a look at a category's page reads, in px of it: the groups' signs and names, the tabs, the counter, the cards.
pub fn parts(im: (usize, usize), s: &Sheet) -> Vec<(f64, f64, f64, f64)> {
    let (tall, small) = (s.high - 2160.0, &SMALL);
    let right = small.x + small.step * columns(im.0, s, false) as f64 + 40.0;
    let all = [
        ((Side::Left, End::Top), (150.0, 240.0, 712.0, 1910.0 + tall)),
        ((Side::Right, End::Top), (1880.0, 138.0, 3660.0, 168.0)),
        ((Side::Left, End::Low), (690.0, 1766.0, 1216.0, 2052.0)),
        ((Side::Left, End::Top), (650.0, 222.0, right, 1880.0 + tall)),
    ];
    all.map(|(hang, b)| { let ((x0, y0), (x1, y1)) = (s.at(hang, b.0, b.1), s.at(hang, b.2, b.3)); (x0.max(0.0), y0.max(0.0), x1.min(im.0 as f64), y1.min(im.1 as f64)) }).to_vec()
}

/// The places of a list that isn't moved, while its cards are still fading in: whether one is there the pictures say. What the player
/// hasn't got is told by its side, which is darker than the page. None where cards that are there already say that the list is moved.
pub fn fading(im: &Image, s: &Sheet, page: &Page) -> Vec<Card> {
    let (end, columns) = (page.counter - ABOVE, columns(im.width, s, false));
    if page.sets || page.cards.first().is_some_and(|c| c.whole && !(-8.0..=12.0).contains(&(c.top - FIRST))) {
        return vec![];
    }
    let rows = (0..).map(|r| FIRST + SMALL.down * f64::from(r)).take_while(|top| top + SMALL.high <= end + 4.0);
    rows.enumerate().flat_map(|(row, top)| (0..columns).map(move |column| Card { row, column, top, whole: true, has: true, piece: None }))
        .map(|c| { let (card, page) = sides(im, s, &c); Card { has: card > page - DARKER, ..c } }).collect()
}

/// Writing has to be so much darker than what is around it. (Its strokes are narrower than 16 px.)
const WRITTEN: u8 = 9;
/// A card comes in from so far below its place at most, and a sign has more points than this.
const BELOW: usize = 46;
const SPECK: usize = 14;

/// The greatest (or the least) of 16 points in a row or a column: of two, then of two such pairs, and so on.
fn around(v: &mut Vec<u8>, step: usize, pick: impl Fn(u8, u8) -> u8 + Copy) {
    for by in [1, 2, 4, 8].map(|n| n * step) {
        let n = v.len().saturating_sub(by);
        let (to, from) = (&v[..n], &v[by.min(v.len())..]);
        let mut next: Vec<u8> = to.iter().zip(from).map(|(a, b)| pick(*a, *b)).collect();
        next.extend_from_slice(&v[n..]);
        *v = next;
    }
}

/// The writing on a card that only begins to fade in, over a page that is light and dark in places itself: what is darker than all
/// around it, by half as much as the darkest of it.
pub(crate) fn faint_ink(part: &Image) -> Option<(Image, f64)> {
    let (w, h) = (part.width, part.height);
    let here: Vec<u8> = part.data.chunks_exact(3).map(|p| lum([p[0], p[1], p[2]]) as u8).collect();
    // the page without its strokes: the lightest around each point, and of that the darkest. (Each goes 15 points to the right and
    // down, so the second one is laid over the point 15 before.)
    let mut paper = here.clone();
    around(&mut paper, 1, u8::max);
    around(&mut paper, w, u8::max);
    around(&mut paper, 1, u8::min);
    around(&mut paper, w, u8::min);
    let back = 15 * (w + 1);
    let darker: Vec<u8> = (0..w * h).map(|i| if i % w < 15 || i < back { 0 } else { paper[i - back].saturating_sub(here[i]) }).collect();
    let mut some = darker.clone();
    let n = some.len();
    let most = *some.select_nth_unstable(n - 1 - n / 60).1;
    if most < WRITTEN {
        return None;
    }
    let mut left: Vec<bool> = darker.iter().map(|d| *d > most / 2).collect();
    let mut out = vec![0u8; n];
    for from in 0..n {
        if left[from] {
            let sign = sign_from(&mut left, w, from);
            if sign.len() >= SPECK {
                sign.into_iter().for_each(|at| out[at] = 255);
            }
        }
    }
    Some((Image::from_raw(Mode::L, w, h, out), f64::from(most)))
}

/// The points that hang together with this one, taken out of what is left.
fn sign_from(left: &mut [bool], w: usize, from: usize) -> Vec<usize> {
    if !std::mem::take(&mut left[from]) {
        return vec![];
    }
    let (high, mut sign, mut next) = (left.len() / w, vec![from], 0);
    while let Some(at) = sign.get(next).copied() {
        let (x, y) = (at % w, at / w);
        for v in y.saturating_sub(1)..=(y + 1).min(high - 1) {
            for u in x.saturating_sub(1)..=(x + 1).min(w - 1) {
                if std::mem::take(&mut left[v * w + u]) {
                    sign.push(v * w + u);
                }
            }
        }
        next += 1;
    }
    sign
}

/// What a card that is still fading in says: its name, line by line, as far as it can be read, and whether the player has it. (None: that
/// isn't clear yet.)
pub struct Faint {
    pub name: Vec<Image>,
    pub has: Option<bool>,
    /// It is a good deal darker than the page beside it: nothing the player has ever is.
    pub dark: bool,
    /// It isn't all there yet.
    pub comes: bool,
}

/// So light is a card's paper, and so much darker its writing, once it is all there. Over what the player hasn't got lies a dark sheet,
/// which covers so much of it; both come in at the same time.
const PAPER: f64 = 249.0;
const WRITING: f64 = 190.0;
const SHEET: (f64, f64) = (65.0, 0.65);
/// So much darker than the page a card is when half of it is there, with its sheet.
const DARK_BY: f64 = 30.0;
/// Both have to be so far apart to be told from each other.
const APART: f64 = 8.0;
/// A card that is lighter or darker than that isn't all there yet.
const WHOLE: (f64, f64) = (136.0, 244.0);

/// Has the player what stands on a card, of which only some may be there? By how much its writing stands out, and how light the card
/// (`card`) is where the page beside it is so light (`page`). None: both could be.
fn has(written: f64, card: f64, page: f64) -> Option<bool> {
    let there = written / WRITING;
    let white = page + there.min(1.0) * (PAPER - page);
    // (with the sheet over it the writing stands out most when three quarters are there, so there can be two answers. Small writing in a
    // small window stands out less than it should)
    let (dark, by) = SHEET;
    let root = 1.0 - 4.0 * by * there;
    if root < -0.08 {
        return Some(true);
    }
    let root = root.max(0.0).sqrt();
    let covered = |a: f64| (1.0 - by * a) * (page + a * (PAPER - page)) + by * a * dark;
    let grey = [(1.0 - root) / (2.0 * by), (1.0 + root) / (2.0 * by)].into_iter().filter(|a| *a <= 1.25).map(|a| covered(a.min(1.0))).min_by(|a, b| (a - card).abs().total_cmp(&(b - card).abs()))?;
    let (w, g, apart) = ((card - white).abs(), (card - grey).abs(), (white - grey).abs());
    (apart >= APART && w.min(g) <= 0.35 * apart).then_some(w < g)
}

/// By how much a card stands out from the page beside it, lighter or darker: more and more while it comes, and next to nothing when other
/// cards begin to come in its place.
pub fn stands_out(im: &Image, s: &Sheet, c: &Card) -> f64 {
    let (card, page) = sides(im, s, c);
    (card - page).abs()
}

/// A card that is still fading in. It stands lower at first, and comes up to its place.
pub fn faint(im: &Image, s: &Sheet, c: &Card) -> Option<Faint> {
    let (x, high) = (SMALL.x + SMALL.step * c.column as f64, (SMALL.name.3 - SMALL.name.1) as usize);
    let room = 16.0;
    let part = s.part(im, (Side::Left, End::Top), (x + SMALL.name.0 - room, c.top + SMALL.name.1 - room, x + SMALL.name.2 + room, c.top + SMALL.name.3 + BELOW as f64));
    let (mask, written) = faint_ink(&part)?;
    let mask = mask.crop_i(room as i64, room as i64, mask.width as i64 - room as i64, mask.height as i64);
    let (w, free) = (mask.width, |y: usize| mask.data[y * mask.width..(y + 1) * mask.width].iter().all(|v| *v == 0));
    let first = (0..mask.height).find(|y| !free(*y))?;
    // the highest place where nothing is cut off. (Below it comes the card's own edge)
    let by = (0..=BELOW.min(mask.height - high)).step_by(2).find(|by| *by + 2 <= first.max(2) && (0..3).all(|i| free(by + high - 1 - i)));
    let name = by.and_then(|by| name_lines(&mask.crop_i(0, by as i64, w as i64, (by + high) as i64))).unwrap_or_default();
    // (the page is light and dark in places: both sides have to say the same)
    let both = edges(im, s, c);
    let [left, right] = both.map(|(card, page)| has(written, card, page));
    let card = (both[0].0 + both[1].0) / 2.0;
    Some(Faint { name, has: left.filter(|_| left == right), dark: both.iter().all(|(card, page)| card < &(page - DARK_BY)), comes: (WHOLE.0..WHOLE.1).contains(&card) })
}

/// How light a card is at its left side and the page beside it, and the same at its right side.
fn edges(im: &Image, s: &Sheet, c: &Card) -> [(f64, f64); 2] {
    let x = SMALL.x + SMALL.step * c.column as f64;
    let side = |a: f64| mostly(&s.part(im, (Side::Left, End::Top), (x + a, c.top + 60.0, x + a + 12.0, c.top + 300.0))).iter().sum::<f64>() / 3.0;
    [(side(4.0), side(-34.0)), (side(SMALL.wide - 16.0), side(SMALL.wide + 22.0))]
}

/// How light a card is, and the page beside it.
fn sides(im: &Image, s: &Sheet, c: &Card) -> (f64, f64) {
    let [left, right] = edges(im, s, c);
    ((left.0 + right.0) / 2.0, (left.1 + right.1) / 2.0)
}

/// Which piece of its group a card is, by its name alone: one of pieces `from` to `to`. (The game draws a card's picture later than its
/// name.)
pub fn by_name(shown: &[Image], which: (usize, usize, usize), group: &Group, (from, to): (usize, usize), d: &mut Drawn, r: &NameReader) -> Option<usize> {
    if shown.is_empty() {
        return None;
    }
    let names = d.open(which);
    if names.long.is_empty() {
        names.long = group.pieces.iter().map(|p| r.font.width(&p.name, 48.0).max(1.0)).collect();
    }
    let long: f64 = shown.iter().map(|l| l.width as f64).sum();
    let cut = shown.last().and_then(before_dots).is_some();
    let near: Vec<usize> = (from..to.min(group.pieces.len())).filter(|p| about(long, cut, names.long[*p])).collect();
    let fits: Vec<(f64, usize)> = near.into_iter().map(|p| (name_fits(shown, p, &group.pieces[p].name, d, r), p)).collect();
    surest(shown, fits, group, d, r)
}

/// Can what is shown so long be a name that is so long at 48 px? (The game writes them between 28 and 41 px high.) Of one that it cut off
/// nobody can see how long it is: each longer one that begins like it can be the one.
fn about(shown: f64, cut: bool, name: f64) -> bool {
    shown / name <= 0.96 && (cut || shown / name >= 0.55)
}

/// The piece whose name fits best, where each other one fits clearly less well or is told apart by its own signs.
fn surest(shown: &[Image], fits: Vec<(f64, usize)>, group: &Group, d: &mut Drawn, r: &NameReader) -> Option<usize> {
    let (best, one) = fits.iter().copied().filter(|f| f.0 >= FITS).max_by(|a, b| a.0.total_cmp(&b.0))?;
    fits.into_iter().filter(|f| f.1 != one).all(|(f, i)| f <= best - AHEAD || by_signs(shown, (one, &group.pieces[one].name), (i, &group.pieces[i].name), d, r)).then_some(one)
}

/// Which of a few pieces a small card is, by its name: for those whose pictures are the same, or nearly so. Names that differ by a
/// sign or two ("Well (Level 3)") are told by those signs. `there`: how much of the card is there already, over this ground.
pub fn among(im: &Image, s: &Sheet, c: &Card, (there, ground): (f64, [[f64; 3]; 2]), which: (usize, usize, usize), group: &Group, pieces: &[usize], d: &mut Drawn, r: &NameReader) -> Option<usize> {
    d.open(which);
    let x = SMALL.x + SMALL.step * c.column as f64;
    let part = s.part(im, (Side::Left, End::Top), (x + SMALL.name.0, c.top + SMALL.name.1, x + SMALL.name.2, c.top + SMALL.name.3));
    let there = there.clamp(0.0, 1.0);
    let text = [0, 1, 2].map(|k| (f64::from(TEXT[k]) * there + (ground[0][k] + ground[1][k]) / 2.0 * (1.0 - there)).round() as u8);
    let shown = name_lines(&ink(&part, text)?)?;
    if let Some(one) = by_level(shown.last()?, group, pieces, r) {
        return Some(one);
    }
    let fits: Vec<(f64, usize)> = pieces.iter().filter_map(|p| Some((name_fits(&shown, *p, &group.pieces.get(*p)?.name, d, r), *p))).collect();
    surest(&shown, fits, group, d, r)
}

/// Which of some pieces it is whose names differ in one and the same sign ("Well (Level 3)"): the picture says what it is, and only that
/// sign has to be read. It is counted from the end of the last line, and the one behind it has to be right too.
fn by_level(line: &Image, group: &Group, pieces: &[usize], r: &NameReader) -> Option<usize> {
    // (of a name that is cut off that sign may not be there at all)
    if before_dots(line).is_some() {
        return None;
    }
    let names: Vec<Vec<char>> = pieces.iter().filter_map(|p| Some(group.pieces.get(*p)?.name.chars().filter(|c| !c.is_whitespace()).collect())).collect();
    let first = names.first().filter(|f| names.len() > 1 && names.iter().all(|n| n.len() == f.len()))?;
    let differ: Vec<usize> = (0..first.len()).filter(|i| names.iter().any(|n| n[*i] != first[*i])).collect();
    let [at] = differ[..] else { return None };
    let signs = characters_at(line);
    let sign = |i: usize| {
        let (x0, x1, _) = signs.get(signs.len().checked_sub(first.len() - i)?)?;
        ink_of(&line.crop_i(*x0 as i64, 0, *x1 as i64, line.height as i64))
    };
    let own = sign(at)?;
    if at + 1 < first.len() && r.shape_fit(&sign(at + 1)?, first[at + 1], 64) < MIN_SCORE {
        return None;
    }
    clear(names.iter().zip(pieces).map(|(n, p)| (r.shape_fit(&own, n[at], 64), *p)), MIN_SCORE, DIGIT_AHEAD)
}

/// Two texts that differ in one sign, where each sign of the line stands by itself: that sign is the first one's, and clearly not
/// the second one's.
pub(crate) fn one_sign(line: &Image, this: &str, other: &str, r: &NameReader) -> bool {
    let signs = |t: &str| t.chars().filter(|c| !c.is_whitespace()).collect::<Vec<char>>();
    let (a, b, spans) = (signs(this), signs(other), characters_at(line));
    let differ: Vec<usize> = a.iter().zip(&b).enumerate().filter(|(_, (x, y))| x != y).map(|(i, _)| i).collect();
    let ([i], true) = (&differ[..], a.len() == b.len() && a.len() == spans.len()) else { return false };
    let Some(sign) = ink_of(&line.crop_i(spans[*i].0 as i64, 0, spans[*i].1 as i64, line.height as i64)) else { return false };
    let (x, y) = (r.shape_fit(&sign, a[*i], 64), r.shape_fit(&sign, b[*i], 64));
    x >= MIN_SCORE && x - y >= DIGIT_AHEAD
}

/// Is a card's name the first of two rather than the second? Told by the signs they don't share, in the line these stand in.
fn by_signs(shown: &[Image], (this, name): (usize, &str), (other, name_other): (usize, &str), d: &mut Drawn, r: &NameReader) -> bool {
    let parts = |name: &str| -> Option<Vec<(usize, usize)>> {
        let [a, b] = shown else { return Some(vec![(0, name.len())]) };
        let long = |t: &str| r.font.width(t.trim(), 48.0).max(1.0);
        let first = a.width as f64 / (a.width + b.width) as f64;
        let off = |i: &usize| (long(&name[..*i]) / (long(&name[..*i]) + long(&name[*i..])) - first).abs();
        let at = breaks(name).into_iter().filter(|i| *i < name.len()).min_by(|x, y| off(x).total_cmp(&off(y)))?;
        Some(vec![(0, at), (at, name.len())])
    };
    // (of a name that is cut short what differs may not be there at all)
    if shown.last().and_then(before_dots).is_some() {
        return false;
    }
    let (Some(a), Some(b)) = (parts(name), parts(name_other)) else { return false };
    let mut said = false;
    for ((line, p), q) in shown.iter().zip(a).zip(b) {
        let (t, u) = (name[p.0..p.1].trim(), name_other[q.0..q.1].trim());
        if t == u {
            continue;
        }
        if !one_sign(line, t, u, r) {
            let (Some(x), Some(y)) = (d.part(this, p, name, r).cloned(), d.part(other, q, name_other, r).cloned()) else { return false };
            if !rather(line, (t, &x), (u, &y), r) {
                return false;
            }
        }
        said = true;
    }
    said
}

/// Which piece each of some cards is, by how well their names fit each piece, in the game's order.
pub fn told(fits: &[Vec<f64>]) -> Vec<Option<usize>> {
    let best = |f: &[f64], from: usize, to: usize| clear(f.iter().enumerate().take(to).skip(from).map(|(p, v)| (*v, p)), FITS, AHEAD);
    let n = fits.first().map_or(0, Vec::len);
    let mut out: Vec<Option<usize>> = fits.iter().map(|f| best(f, 0, n)).collect();
    // one that breaks the order is wrong, and nobody can say whether it or its neighbour
    let wrong: Vec<usize> = (0..out.len()).filter(|i| {
        let Some(p) = out[*i] else { return false };
        out[..*i].iter().flatten().any(|q| *q >= p) || out[*i + 1..].iter().flatten().any(|q| *q <= p)
    }).collect();
    wrong.iter().for_each(|i| out[*i] = None);
    loop {
        let mut more = false;
        for i in 0..out.len() {
            if out[i].is_some() || wrong.contains(&i) {
                continue;
            }
            // (so many unclear ones stand before and behind it up to the next clear one)
            let before = out[..i].iter().rposition(Option::is_some);
            let behind = out[i + 1..].iter().position(Option::is_some).map(|k| i + 1 + k);
            let from = before.map_or(i, |b| out[b].unwrap_or(0) + i - b);
            let to = behind.map_or(n.saturating_sub(out.len() - 1 - i), |b| (out[b].unwrap_or(n) + 1).saturating_sub(b - i));
            // names that are the same: where there are as many of them as unclear cards, each has its own
            let can: Vec<usize> = (from..to.min(n)).filter(|p| fits[i][*p] >= FITS).collect();
            let one = if let [one] = can[..] { Some(one) } else { best(&fits[i], from.min(n), to.min(n)) };
            if let Some(p) = one {
                out[i] = Some(p);
                more = true;
            }
        }
        if !more {
            return out;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every card at every stage, over dark and light places of the page: never the wrong one, and clear once a sixth of it is there.
    #[test]
    fn what_the_player_has_is_told_while_it_comes() {
        let (dark, by) = SHEET;
        for page in (150..=240).step_by(5).map(f64::from) {
            for there in (5..=100).map(|a| f64::from(a) / 100.0) {
                let (paper, writing) = (page + there * (PAPER - page), there * WRITING);
                let (covered, under) = ((1.0 - by * there) * paper + by * there * dark, (1.0 - by * there) * writing);
                for (off, sharp) in [(-2.0, 1.0), (0.0, 1.0), (2.0, 1.0), (0.0, 0.92), (0.0, 0.85)] {
                    let (w, g) = (has(writing * sharp, paper + off, page), has(under * sharp, covered + off, page));
                    assert!(w != Some(false) && g != Some(true), "{there} of it over {page}, {off} off, {sharp} sharp: {w:?} {g:?}");
                    assert!(there < 0.16 || sharp < 1.0 || w == Some(true) && g == Some(false), "{there} of it over {page}, {off} off: {w:?} {g:?}");
                    assert!(there < 0.97 || w == Some(true) && g == Some(false), "{there} of it over {page}, {off} off, {sharp} sharp: {w:?} {g:?}");
                }
            }
        }
    }

    /// "Huge Multicolored···" can be each of the cottons that begin like that, not only the one that is about as long.
    #[test]
    fn a_name_that_is_cut_off_can_be_each_longer_one() {
        let names = [420.0, 760.0, 1010.0, 1320.0];
        let can = |cut: bool| names.map(|n| about(450.0, cut, n));
        assert_eq!(can(false), [false, true, false, false]);
        assert_eq!(can(true), [false, true, true, true]);
    }

    fn fit(n: usize, good: &[usize]) -> Vec<f64> {
        (0..n).map(|p| if good.contains(&p) { 0.9 } else { 0.2 }).collect()
    }

    #[test]
    fn a_name_is_enough_and_the_order_tells_two_of_the_same_name_apart() {
        assert_eq!(told(&[fit(6, &[1]), fit(6, &[4])]), [Some(1), Some(4)]);
        // pieces 2 and 3 have the same name: both are there
        assert_eq!(told(&[fit(6, &[1]), fit(6, &[2, 3]), fit(6, &[2, 3]), fit(6, &[5])]), [Some(1), Some(2), Some(3), Some(5)]);
        // one of them only: nobody can say which
        assert_eq!(told(&[fit(6, &[1]), fit(6, &[2, 3]), fit(6, &[5])]), [Some(1), None, Some(5)]);
        // one of two far apart: its neighbours say which
        assert_eq!(told(&[fit(6, &[1, 4]), fit(6, &[2]), fit(6, &[5])]), [Some(1), Some(2), Some(5)]);
    }

    #[test]
    fn what_breaks_the_order_is_left_out() {
        assert_eq!(told(&[fit(6, &[4]), fit(6, &[2]), fit(6, &[5])]), [None, None, Some(5)]);
        assert_eq!(told(&[fit(8, &[5]), fit(8, &[2]), fit(8, &[7])]), [None, None, Some(7)]);
        assert!(told(&[]).is_empty());
    }
}
