//! Operation: Egg Heist's Display Case: which treasures a player has put into it. One that isn't there stands as a light blue
//! outline in the case, and as a dark one in the list of its details.

use crate::gallery::{Album, Grid, Mark, Shows, What, look};
use crate::journal::{AHEAD, End, FITS, Sheet, Side, clear, ink, like, one_or_two, said, two_fit};
use crate::names::{NameReader, ink_of};
use alogs_pil::{Image, Mode};
use std::cell::OnceCell;

/// One place of the case: what can stand in it (the treasure, and its Collector's Editions), by name; and what it counts.
#[derive(Clone, Debug, PartialEq)]
pub struct Place {
    pub names: Vec<String>,
    pub points: i64,
}

pub struct Season {
    pub number: i64,
    /// The season's picture at the left end of the line of points.
    bar: Option<Mark>,
    /// The list's pictures, in its order: as the places are.
    album: Album,
    pub places: Vec<Place>,
}

impl Season {
    pub fn of<'a>(number: i64, bar: Option<&Image>, art: impl Iterator<Item = Option<&'a Image>>, places: Vec<Place>) -> Season {
        Season { number, bar: bar.and_then(|b| Mark::of(b, (Side::Left, End::Low), (454.0, 1930.0), (576.0, 256.0))), album: Album::of(LIST, art), places }
    }

    /// Something of it can't be told, because the game's pictures for it weren't found.
    pub fn whole(&self) -> bool {
        self.bar.is_some() && self.album.missing() == 0
    }
}

pub struct Case {
    /// Oldest first.
    pub seasons: Vec<Season>,
    /// On the screen's first page: what leads to the case. And the sign beside the name of a treasure that is there.
    button: Option<Mark>,
    sign: Option<Mark>,
    /// The title over a treasure's details.
    title: String,
    /// Every name, and where it belongs: season, place, which of its names.
    names: Vec<(String, (usize, usize, usize))>,
    drawn: OnceCell<Vec<Option<Image>>>,
}

/// What is open.
#[derive(Clone, Debug, PartialEq)]
pub enum Page {
    /// The screen's first page.
    Heist,
    /// The case of a season, and its points.
    Case { season: usize, points: Option<i64> },
    /// One treasure of it from near, with the list at the left: the ones of this season that are there (the place, and how far
    /// down it stands), and what is chosen, if it is there: season, place, which of its names.
    Details { here: Vec<(usize, f64)>, chosen: Option<(usize, usize, usize)> },
}

/// The list at the left of the details.
const LIST: Grid = Grid { side: Side::Left, columns: &[411.0], pitch: 298.0, top: 243.0, low: 2032.0, size: (538.0, 268.0), shows: Shows::Box(260.0, 90.0, 260.0, 90.0), lock: (-230.0, -95.0), ground: None, wait: None };
/// On the first page: the sign on the button that leads to the case.
const BUTTON: (f64, f64) = (203.5, 1767.0);
/// Beside a treasure's name, and where the name is.
const SIGN: (f64, f64) = (819.5, 1889.5);
const NAME: (f64, f64, f64, f64) = (868.0, 1812.0, 2330.0, 1962.0);
/// One line of a name is never higher than this; two are.
const ONE_LINE: usize = 92;
const TITLE: (f64, f64) = (268.0, 1400.0);
const TITLE_ROWS: (f64, f64) = (66.0, 176.0);
const POINTS: (f64, f64, f64, f64) = (572.0, 1836.0, 700.0, 1924.0);
const DARK: [u8; 3] = [72, 74, 90];
/// The signs of the seasons at the left, the newest first.
const SEASON: (f64, f64) = (201.0, 341.0);
const SEASON_STEP: f64 = 185.0;
/// A sign of the game differs by so much at most where it stands. (Measured: up to 15; another one: from 38 on.)
const STANDS: f64 = 24.0;

/// Where the treasures stand in the case, as it is seen in a window that is as wide as 16:9: season 1 and 2, in the list's order.
const STANDS_AT: [&[(f64, f64)]; 2] = [
    &[(1914.0, 360.0), (1362.0, 540.0), (1926.0, 768.0), (2490.0, 600.0), (1368.0, 1080.0), (1950.0, 1290.0), (2520.0, 1110.0), (822.0, 930.0), (3030.0, 930.0), (510.0, 1380.0), (3342.0, 1290.0)],
    &[(1980.0, 300.0), (1320.0, 570.0), (1920.0, 750.0), (2568.0, 600.0), (1260.0, 1110.0), (1932.0, 1350.0), (2550.0, 1230.0)],
];

impl Case {
    pub fn of(seasons: Vec<Season>, button: Option<&Image>, sign: Option<&Image>, title: String) -> Case {
        let names = seasons.iter().enumerate().flat_map(|(s, season)| season.places.iter().enumerate().flat_map(move |(p, place)| place.names.iter().enumerate().map(move |(n, name)| (name.clone(), (s, p, n))))).collect();
        Case {
            button: button.and_then(|b| Mark::of(b, (Side::Left, End::Low), BUTTON, (95.0, 94.0))),
            sign: sign.and_then(|b| Mark::of(b, (Side::Left, End::Low), SIGN, (83.0, 83.0))),
            seasons, title, names, drawn: OnceCell::new(),
        }
    }

    pub fn whole(&self) -> bool {
        self.button.is_some() && self.sign.is_some() && !self.seasons.is_empty() && self.seasons.iter().all(Season::whole)
    }

    pub fn words(&self) -> impl Iterator<Item = &str> {
        self.names.iter().map(|n| n.0.as_str()).chain([self.title.as_str(), "0123456789"])
    }

    /// What is open. In a treasure's details, the list is the one of this season.
    pub fn page(&self, im: &Image, s: &Sheet, season: Option<usize>, r: &NameReader) -> Option<Page> {
        let bar = self.seasons.iter().enumerate().filter_map(|(i, c)| Some((c.bar.as_ref()?.seen(im, s).0, i))).min_by(|a, b| a.0.total_cmp(&b.0));
        if let Some((d, season)) = bar
            && d <= STANDS
        {
            let part = s.part(im, (Side::Left, End::Low), POINTS);
            let points = ink(&part, DARK).and_then(|m| r.number_in(&m, 0.05, false, false)).filter(|n| (0..=self.seasons[season].places.iter().map(|p| p.points).sum()).contains(n));
            return Some(Page::Case { season, points });
        }
        let sign = self.sign.as_ref().is_some_and(|m| m.seen(im, s).0 <= STANDS);
        if sign || self.titled(im, s, r) {
            let here = season.and_then(|i| look(im, s, &self.seasons.get(i)?.album)).unwrap_or_default();
            let here = here.iter().filter_map(|c| if let What::Have(i) = c.what { Some((i, c.y)) } else { None }).collect();
            return Some(Page::Details { here, chosen: if sign { self.name(im, s, r) } else { None } });
        }
        // (white on a dark disc)
        let (d, apart) = self.button.as_ref()?.seen(im, s);
        (d <= STANDS && apart >= 90.0).then_some(Page::Heist)
    }

    /// Does the title over the details stand there? It is as wide as its words are, and something may follow it.
    fn titled(&self, im: &Image, s: &Sheet, r: &NameReader) -> bool {
        let wide = r.font.width(&self.title, TITLE_PX);
        let part = s.part(im, (Side::Left, End::Top), (TITLE.0, TITLE_ROWS.0, (TITLE.0 + wide + 14.0).min(TITLE.1), TITLE_ROWS.1));
        WHITES.iter().filter_map(|least| Some(like(&ink_of(&white(&part, *least)?)?, &r.drawn(&self.title)?))).any(|f| f >= 0.6)
    }

    /// The treasure whose details are shown.
    fn name(&self, im: &Image, s: &Sheet, r: &NameReader) -> Option<(usize, usize, usize)> {
        let drawn = self.drawn.get_or_init(|| self.names.iter().map(|n| r.drawn(&n.0)).collect());
        let texts: Vec<(&str, Option<&Image>)> = self.names.iter().zip(drawn).map(|(n, d)| (n.0.as_str(), d.as_ref())).collect();
        let part = s.part(im, (Side::Left, End::Low), NAME);
        WHITES.iter().find_map(|least| {
            let i = match &one_or_two(&white(&part, *least)?, ONE_LINE)?[..] {
                [line] => said(line, &texts, r),
                [a, b] => clear(self.names.iter().enumerate().map(|(i, n)| (two_fit([a, b], &n.0, r), i)), FITS, AHEAD),
                _ => None,
            };
            i.map(|i| self.names[i].1)
        })
    }

    /// Where to click for a treasure of the case: first where one seems to stand, in full colour.
    pub fn places(&self, im: &Image, s: &Sheet, season: usize) -> Vec<(f64, f64)> {
        let (w, h) = (im.width as f64, im.height as f64);
        // (the case is seen as high as the window is, whatever its width)
        let k = h / 2160.0;
        let Some(all) = self.seasons.get(season).and_then(|c| STANDS_AT.get(usize::try_from(c.number - 1).ok()?)) else { return vec![] };
        let rgb = if im.mode == Mode::Rgb { None } else { Some(im.convert(Mode::Rgb)) };
        let im = rgb.as_ref().unwrap_or(im);
        let mut at: Vec<(f64, (f64, f64))> = all.iter().map(|(x, y)| (w / 2.0 + (x - 1920.0) * k, y * k)).filter(|(x, _)| (0.0..w).contains(x)).map(|(x, y)| {
            let b = 70.0 * k;
            let part = im.crop_i((x - b) as i64, (y - b) as i64, (x + b) as i64, (y + b) as i64);
            // (an outline is always blue)
            let warm = part.data.chunks_exact(3).filter(|p| i32::from(p[0]) > i32::from(p[2]) - 8).count() as f64 / (part.data.len() / 3).max(1) as f64;
            (warm, (x, y))
        }).collect();
        at.sort_by(|a, b| b.0.total_cmp(&a.0));
        let _ = s;
        at.into_iter().map(|a| a.1).collect()
    }

    /// The sign of a season at the left.
    pub fn season_at(&self, s: &Sheet, season: usize) -> (f64, f64) {
        s.at((Side::Left, End::Top), SEASON.0, SEASON.1 + SEASON_STEP * (self.seasons.len() - 1 - season) as f64)
    }
}

const TITLE_PX: f64 = 62.0;

/// The letters are white over whatever stands behind them. In a small window they are so thin that they are less so.
const WHITES: [u8; 3] = [222, 200, 180];

/// What is white in a part of a page that lies over the case: its letters.
fn white(part: &Image, least: u8) -> Option<Image> {
    let m = Image::from_raw(Mode::L, part.width, part.height, part.data.chunks_exact(3).map(|p| if p.iter().all(|v| *v >= least) { 255 } else { 0 }).collect());
    m.getbbox().map(|_| m)
}

/// On the first page: what leads to the case.
pub fn button_at(s: &Sheet) -> (f64, f64) {
    s.at((Side::Left, End::Low), BUTTON.0, BUTTON.1)
}

/// A treasure in the list of the details.
pub fn entry_at(s: &Sheet, y: f64) -> (f64, f64) {
    LIST.at(s, 0, y)
}

/// Beside the list of the details, where the wheel still turns it.
pub fn list_at(s: &Sheet) -> (f64, f64) {
    LIST.at(s, 0, 1100.0)
}

/// Where nothing stands in the case, and nothing is pressed.
pub fn rest_at(s: &Sheet) -> (f64, f64) {
    s.at((Side::Middle, End::Top), 1300.0, 118.0)
}
