//! The wardrobe (menu > Appearance > Character): its tabs at the lower end, the sections at the left, and the list beside them. What
//! the player has stands first and in full colour, the rest is dim and has a lock. A click on the section that is open already
//! takes off what is worn of it: only another one may ever be clicked.

use crate::gallery::{Grid, Shows};
use crate::journal::{End, Sheet, Side};
use alogs_pil::Image;

/// The tabs at the lower end.
pub const CLOTHING: usize = 0;
pub const ACCESSORY: usize = 1;
pub const HAIR: usize = 2;
pub const FASHION: usize = 4;
const TABS: usize = 5;
/// The sections of the clothes: the whole sets, and one for each place they are worn at.
pub const SECTIONS: usize = 7;
pub const TOP: usize = 1;
pub const BOTTOM: usize = 2;
pub const HANDS: usize = 4;
pub const SOCKS: usize = 5;
pub const SHOES: usize = 6;

/// What is open. Which section is None where that isn't clear.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Page {
    pub tab: usize,
    pub section: Option<usize>,
}

/// The middle of the first tab and how far apart they are; over the open one lies a white line.
const TAB: (f64, f64) = (594.0, 2021.0);
const TAB_STEP: f64 = 400.0;
const TAB_LINE: (f64, f64) = (1955.0, 1980.0);
/// At the upper end the character's own pages are open: their tab is dark, and the one beside it light.
const CHARACTER: (f64, f64) = (2200.0, 120.0);
const BESIDE: (f64, f64) = (2350.0, 120.0);
/// The magnifying glass over the list: a white disc.
const SEARCH: (f64, f64) = (404.5, 330.5);
/// The middle of the first section and how far apart they are; the open one has a white frame.
const SECTION: (f64, f64) = (229.0, 371.8);
const SECTION_STEP: f64 = 200.2;

pub const GRID: Grid = Grid {
    side: Side::Left, columns: &[487.8, 750.1, 1012.5], pitch: 326.3, top: 419.5, low: 1826.0, size: (220.0, 220.0),
    // (in its corners there can be signs: new, worn, a lock, colours)
    shows: Shows::Box(108.0, 90.0, 108.0, 82.0), lock: (-82.0, -113.0), ground: Some(115.0), wait: Some(619.0),
};

/// What is worn has a blue disc with a white tick at its upper right corner.
const WORN: (f64, f64) = (82.0, -116.0);

/// Is the first piece of a row worn, with the row's middle there?
pub fn worn(im: &Image, s: &Sheet, y: f64) -> bool {
    let (x, y) = (GRID.columns[0] + WORN.0, y + WORN.1);
    let part = s.part(im, (GRID.side, End::Top), (x - 22.0, y - 22.0, x + 22.0, y + 22.0));
    let share = |is: &dyn Fn(&[u8]) -> bool| part.data.chunks_exact(3).filter(|p| is(p)).count() * 300 / part.data.len().max(1);
    share(&|p| p[2] > 200 && p[1] > 120 && p[2] > p[0].saturating_add(70)) >= 35 && share(&|p| least(p) > 225) >= 4
}

/// The darkest of a point's three colours.
fn least(p: &[u8]) -> u32 {
    u32::from(p[0].min(p[1]).min(p[2]))
}

pub fn page(im: &Image, s: &Sheet) -> Option<Page> {
    // the glass: a list of things to wear is open
    let part = s.part(im, (Side::Left, End::Top), (SEARCH.0 - 45.0, SEARCH.1 - 45.0, SEARCH.0 + 45.0, SEARCH.1 + 45.0));
    let white = (0..32).filter(|i| {
        let a = f64::from(*i) * std::f64::consts::TAU / 32.0;
        let at = ((45.0 + 36.0 * a.sin()) as usize * part.width + (45.0 + 36.0 * a.cos()) as usize) * 3;
        part.data.get(at..at + 3).is_some_and(|p| least(p) >= 205)
    }).count();
    if white < 30 {
        return None;
    }
    let light = |(x, y): (f64, f64)| {
        let part = s.part(im, (Side::Right, End::Top), (x - 20.0, y - 20.0, x + 20.0, y + 20.0));
        part.data.iter().map(|v| u32::from(*v)).sum::<u32>() / part.data.len().max(1) as u32
    };
    if light(CHARACTER) > 100 || light(BESIDE) < 125 {
        return None;
    }
    // the line over a tab: the lightest of its rows
    let line = |i: usize| {
        let x = TAB.0 + TAB_STEP * i as f64;
        let part = s.part(im, (Side::Left, End::Low), (x - 120.0, TAB_LINE.0, x + 120.0, TAB_LINE.1));
        part.data.chunks_exact(part.width * 3).map(|row| row.chunks_exact(3).map(least).sum::<u32>() / part.width as u32).max().unwrap_or(0)
    };
    let tab = ahead((0..TABS).map(line), 205, 22)?;
    // the frame around a section: the lightest column at its left edge, and row at its upper one
    let frame = |i: usize| {
        let (x, y) = (SECTION.0, SECTION.1 + SECTION_STEP * i as f64);
        let side = s.part(im, (Side::Left, End::Top), (x - 98.0, y - 55.0, x - 72.0, y + 55.0));
        let column = |c: usize| (0..side.height).map(|r| least(&side.data[(r * side.width + c) * 3..])).sum::<u32>() / side.height as u32;
        let top = s.part(im, (Side::Left, End::Top), (x - 55.0, y - 98.0, x + 55.0, y - 72.0));
        let row = top.data.chunks_exact(top.width * 3).map(|row| row.chunks_exact(3).map(least).sum::<u32>() / top.width as u32).max().unwrap_or(0);
        (0..side.width).map(column).max().unwrap_or(0).min(row)
    };
    Some(Page { tab, section: ahead((0..if tab == CLOTHING { SECTIONS } else { 3 }).map(frame), 190, 28) })
}

/// The one that is clearly the lightest.
fn ahead(all: impl Iterator<Item = u32>, least: u32, by: u32) -> Option<usize> {
    let all: Vec<u32> = all.collect();
    let best = (0..all.len()).max_by_key(|i| all[*i])?;
    (all[best] >= least && all.iter().enumerate().all(|(i, v)| i == best || v + by <= all[best])).then_some(best)
}

pub fn tab_at(s: &Sheet, tab: usize) -> (f64, f64) {
    s.at((Side::Left, End::Low), TAB.0 + TAB_STEP * tab as f64, TAB.1)
}

pub fn section_at(s: &Sheet, section: usize) -> (f64, f64) {
    s.at((Side::Left, End::Top), SECTION.0, SECTION.1 + SECTION_STEP * section as f64)
}
