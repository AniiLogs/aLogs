//! The pages on which a player changes their profile (menu > their own picture): avatars and frames, titles, profile cards. What
//! they can choose from is what they have; the rest has a lock.

use crate::gallery::{Album, Cell, Grid, Shows, What, lock_at, look};
use crate::journal::{End, Rgb, Sheet, Side, WHITE, ink, said};
use crate::names::{NameReader, ink_of};
use alogs_pil::Image;
use std::cell::OnceCell;

/// What is open.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    /// The profile as others see it, with the button "Edit".
    Shown,
    /// One of the seven signs at the left is chosen. Of its two tabs the second one is open (None: it has none), and which of the
    /// three under them.
    Edit { sign: usize, second: Option<bool>, under: Option<usize> },
}

/// The seven signs at the left: the middle of the first one, and how far apart they are.
const SIGN: (f64, f64) = (196.5, 334.0);
const SIGN_STEP: f64 = 180.85;
const SIGNS: usize = 7;
pub const AVATARS: usize = 1;
pub const TITLES: usize = 2;
pub const CARDS: usize = 3;
/// The two tabs, and the three under them on the titles' page: the middle of each, and where the line under the chosen one is.
const TABS: [f64; 2] = [648.0, 1093.0];
const TAB_Y: f64 = 332.0;
const UNDER: [f64; 3] = [560.0, 864.0, 1158.0];
const UNDER_Y: f64 = 516.0;
const UNDER_LINE: (f64, f64) = (500.0, 560.0);
const CYAN: Rgb = [110, 235, 255];
/// "Edit" at the lower right of the profile as others see it.
const EDIT: (f64, f64) = (3372.0, 1972.0);

pub fn page(im: &Image, s: &Sheet, edit: &str, r: &NameReader) -> Option<Page> {
    // (beside its sign, a disc is white, and dark when it is chosen)
    let disc = |i: usize| {
        let (x, y) = (SIGN.0, SIGN.1 + SIGN_STEP * i as f64);
        let part = s.part(im, (Side::Left, End::Top), (x - 56.0, y - 56.0, x + 56.0, y + 56.0));
        let mut ring: Vec<u32> = (0..48).map(|k| f64::from(k) * std::f64::consts::TAU / 48.0).filter_map(|a| {
            let at = ((56.0 + 48.0 * a.sin()) as usize * part.width + (56.0 + 48.0 * a.cos()) as usize) * 3;
            part.data.get(at..at + 3).map(|p| p.iter().map(|v| u32::from(*v)).sum::<u32>() / 3)
        }).collect();
        ring.sort_unstable();
        ring.get(ring.len() / 2).copied().unwrap_or(0)
    };
    let discs: Vec<u32> = (0..SIGNS).map(disc).collect();
    let chosen: Vec<usize> = (0..SIGNS).filter(|i| discs[*i] <= 115).collect();
    if let [sign] = chosen[..]
        && (0..SIGNS).all(|i| i == sign || discs[i] >= 190)
    {
        let second = if sign == AVATARS || sign == TITLES { second_tab(im, s) } else { None };
        let under = if sign == TITLES && second == Some(false) { under_tab(im, s) } else { None };
        return Some(Page::Edit { sign, second, under });
    }
    let hang = (Side::Right, End::Low);
    let part = s.part(im, hang, (EDIT.0 - 210.0, EDIT.1 - 40.0, EDIT.0 + 210.0, EDIT.1 + 40.0));
    let light = part.data.chunks_exact(3).filter(|p| p.iter().all(|v| *v >= 225)).count() * 3;
    if light < part.data.len() / 2 {
        return None;
    }
    let drawn = r.drawn(edit);
    let line = ink(&part, [62, 63, 80]).and_then(|m| ink_of(&m))?;
    said(&line, &[(edit, drawn.as_ref())], r).map(|_| Page::Shown)
}

/// The chosen one's word is white, the other one's isn't.
fn second_tab(im: &Image, s: &Sheet) -> Option<bool> {
    let bright = |x: f64| {
        let part = s.part(im, (Side::Left, End::Top), (x - 150.0, TAB_Y - 32.0, x + 150.0, TAB_Y + 32.0));
        let mut all: Vec<u8> = part.data.chunks_exact(3).map(|p| p[0].min(p[1]).min(p[2])).collect();
        all.sort_unstable();
        all[all.len() * 96 / 100]
    };
    match TABS.map(bright) {
        [a, b] if a >= 200 && b <= 192 => Some(false),
        [a, b] if b >= 200 && a <= 192 => Some(true),
        _ => None,
    }
}

fn under_tab(im: &Image, s: &Sheet) -> Option<usize> {
    let lit = |x: f64| {
        let part = s.part(im, (Side::Left, End::Top), (x - 90.0, UNDER_LINE.0, x + 90.0, UNDER_LINE.1));
        part.data.chunks_exact(3).filter(|p| (0..3).all(|k| p[k].abs_diff(CYAN[k]) <= 55)).count()
    };
    let all = UNDER.map(lit);
    let most = (0..3).max_by_key(|i| all[*i])?;
    (all[most] >= 500 && (0..3).all(|i| i == most || all[i] * 4 < all[most])).then_some(most)
}

// ---- where to click

pub fn sign_at(s: &Sheet, sign: usize) -> (f64, f64) {
    s.at((Side::Left, End::Top), SIGN.0, SIGN.1 + SIGN_STEP * sign as f64)
}

pub fn tab_at(s: &Sheet, second: bool) -> (f64, f64) {
    s.at((Side::Left, End::Top), TABS[usize::from(second)], TAB_Y)
}

pub fn under_at(s: &Sheet, i: usize) -> (f64, f64) {
    s.at((Side::Left, End::Top), UNDER[i], UNDER_Y)
}

pub fn edit_at(s: &Sheet) -> (f64, f64) {
    s.at((Side::Right, End::Low), EDIT.0, EDIT.1)
}

// ---- the lists

pub const AVATAR_GRID: Grid = Grid { side: Side::Left, columns: &[510.0, 749.5, 989.0, 1228.5], pitch: 230.4, top: 697.0, low: 1795.0, size: (240.0, 240.0), shows: Shows::Round(88.0), lock: (61.5, -61.5), ground: None, wait: None };
pub const FRAME_GRID: Grid = Grid { columns: &[499.0, 738.0, 977.5, 1217.0], size: (144.0, 144.0), shows: Shows::Box(72.0, 72.0, 72.0, 72.0), ..AVATAR_GRID };
/// (its lower part lies in shadow, with the name on it)
pub const CARD_GRID: Grid = Grid { side: Side::Left, columns: &[864.0], pitch: 408.6, top: 254.0, low: 1807.0, size: (998.0, 422.0), shows: Shows::Box(440.0, 178.0, 440.0, 60.0), lock: (408.0, -147.0), ground: None, wait: None };
pub const BASE_GRID: Grid = Grid { side: Side::Left, columns: &[870.0], pitch: 165.3, top: 575.0, low: 1850.0, size: (432.0, 127.0), shows: Shows::Box(216.0, 64.0, 216.0, 64.0), lock: (437.5, -53.0), ground: None, wait: None };
/// (wider, with its name written across: its left end is the same)
pub const OVERALL_GRID: Grid = Grid { columns: &[834.0], top: 434.0, shows: Shows::Box(216.0, 64.0, -86.0, 64.0), lock: (473.5, -56.0), ..BASE_GRID };
/// Titles that are only words: each in a row of its own.
const WORDS: (f64, f64) = (575.0, 1850.0);
const WORDS_X: (f64, f64) = (560.0, 1180.0);
const WORDS_LOCK: f64 = 1307.0;
/// A friend's name can be a title too: it has a sign before it.
const FRIEND_X: (f64, f64) = (470.0, 545.0);

/// One of the lists, with what it can hold.
pub enum Shelf {
    Pictures(Album),
    Words(Words),
}

/// Titles, and each as the game writes it (drawn when they are first looked for).
pub struct Words {
    pub names: Vec<String>,
    drawn: OnceCell<Vec<Option<Image>>>,
}

impl Words {
    pub fn of(names: Vec<String>) -> Words {
        Words { names, drawn: OnceCell::new() }
    }
}

impl Shelf {
    pub fn look(&self, im: &Image, s: &Sheet, r: &NameReader) -> Option<Vec<Cell>> {
        match self {
            Shelf::Pictures(album) => look(im, s, album),
            Shelf::Words(titles) => words(im, s, titles, r),
        }
    }

    /// Over the list, where nothing of it is.
    pub fn beside(&self, s: &Sheet) -> (f64, f64) {
        match self {
            Shelf::Pictures(album) => album.grid.beside(s),
            Shelf::Words(_) => BASE_GRID.beside(s),
        }
    }
}

/// The titles that are words: white where the player has them. What is locked is grey, and so is its name.
fn words(im: &Image, s: &Sheet, titles: &Words, r: &NameReader) -> Option<Vec<Cell>> {
    let hang = (Side::Left, End::Top);
    let (top, low) = (WORDS.0, WORDS.1 + s.high - 2160.0);
    let part = s.part(im, hang, (WORDS_X.0, top, WORDS_X.1, low));
    let white = |y: usize| part.data[y * part.width * 3..(y + 1) * part.width * 3].chunks_exact(3).filter(|p| p.iter().all(|v| *v >= 200)).count();
    let drawn = titles.drawn.get_or_init(|| titles.names.iter().map(|n| r.drawn(n)).collect());
    let texts: Vec<(&str, Option<&Image>)> = titles.names.iter().zip(drawn).map(|(n, d)| (n.as_str(), d.as_ref())).collect();
    let mut cells = vec![];
    let mut from = None;
    for y in 0..=part.height {
        let lit = y < part.height && white(y) >= 2;
        match (lit, from) {
            (true, None) => from = Some(y),
            (false, Some(f)) => {
                // (the chosen one has a frame: thin lines)
                if (16..=64).contains(&(y - f)) && f > 0 && y < part.height {
                    let (a, b) = (top + f as f64, top + y as f64);
                    let friend = s.part(im, hang, (FRIEND_X.0, a, FRIEND_X.1, b)).data.chunks_exact(3).filter(|p| p.iter().all(|v| *v >= 165)).count() >= 60;
                    let line = ink(&s.part(im, hang, (WORDS_X.0 - 60.0, a - 10.0, WORDS_X.1, b + 10.0)), WHITE).and_then(|m| ink_of(&m));
                    if !friend {
                        let what = line.and_then(|l| said(&l, &texts, r)).map_or(What::Unknown, What::Have);
                        cells.push(Cell { row: 0, column: 0, y: (a + b) / 2.0, what, by: 0.0, near: [None; 4] });
                    }
                }
                from = None;
            }
            _ => {}
        }
    }
    let mut y = top;
    while y < low {
        if lock_at(im, s, Side::Left, (WORDS_LOCK, y)) {
            cells.push(Cell { row: 0, column: 0, y: y + 56.0, what: What::Locked, by: 0.0, near: [None; 4] });
            y += 60.0;
        }
        y += 3.0;
    }
    cells.sort_by(|a, b| a.y.total_cmp(&b.y));
    cells.iter_mut().enumerate().for_each(|(i, c)| c.row = i);
    (!cells.is_empty()).then_some(cells)
}
