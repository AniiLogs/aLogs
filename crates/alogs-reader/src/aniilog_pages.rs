//! Which page of the game's Aniilog a picture shows, and where on it is clicked. Told by the pages' fixed parts and not by
//! their words, so it is the same in every language. All places are px of a 3840x2160 screen; each hangs at one of the
//! window's edges or its middle, as the game lays them out.

use crate::aniimo_page::Page;
use crate::bar::px;
use alogs_pil::Image;

type Rgb = [u8; 3];

/// Where a place hangs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hang {
    Left,
    Middle,
    Right,
}

/// A place to click.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spot(pub Hang, pub f64, pub f64);

/// The round sign beside each page's title: back.
pub const BACK: Spot = Spot(Hang::Left, 197.0, 120.0);
/// Form Mode / Family Mode.
pub const MODE: Spot = Spot(Hang::Right, 3481.0, 120.0);
/// The two arrows beside the Aniilog's picture, to "Select Aniilog": a region's stand at the left, a season's in the middle.
pub fn other_aniilog(season: bool) -> Spot {
    Spot(Hang::Middle, if season { 1623.0 } else { 443.0 }, 1870.0)
}
/// An Aniimo's first page, "Field Notes", in the column at the left.
pub const FIELD_NOTES: Spot = Spot(Hang::Left, 191.0, 343.0);
/// On "Field Notes": the form's name, which opens the list of its looks. Where the open list has a button of its own ("Apply
/// to Form Mode Index"), so it is clicked only while `Kind::Notes` is what the picture shows.
pub const FORM_NAME: Spot = Spot(Hang::Right, 3258.0, 1975.0);
/// "Aniilog" in the game's menu (Esc).
pub const MENU_ANIILOG: Spot = Spot(Hang::Right, 2605.0, 715.0);
/// Nothing is there on an Aniimo's pages: the title bar between the title and the row of portraits. The pointer rests here.
pub const REST: Spot = Spot(Hang::Middle, 1300.0, 118.0);

/// "Select Aniilog": the cards in the game's order. The last one shows only its left edge, or, once scrolled, the first one
/// only its right edge.
pub fn aniilog_card(i: usize, scrolled: bool) -> Spot {
    let x = match (i, scrolled) {
        (0, true) => 480.0,
        (_, true) => 235.0 + 915.0 * i as f64,
        (3.., false) => 3350.0,
        (_, false) => 857.0 + 915.0 * i as f64,
    };
    Spot(Hang::Middle, x, 1000.0)
}

/// "Aniilog Overview": the circles of its first three rows, one for each form of the Aniilog (middles; the grid hangs in the
/// middle), and how far from its middle a circle's disc is seen under every portrait: straight down.
const CIRCLES: [(usize, f64, f64); 3] = [(9, 714.0, 402.0), (8, 864.6, 676.0), (9, 714.0, 948.0)];
const CIRCLE_STEP: f64 = 301.2;
const DISC: f64 = 112.0;
const BESIDE: f64 = 150.0;

/// Where the Aniilog's own cards are tried, one place after the other: they stand 470 apart, wherever the list was left.
pub const CARD_TRIES: usize = 8;
pub fn card(i: usize) -> Spot {
    Spot(Hang::Middle, 900.0 + 330.0 * (i % CARD_TRIES) as f64, 1000.0)
}

impl Spot {
    pub fn x(self, p: &Page) -> f64 {
        (match self.0 {
            Hang::Left => p.left,
            Hang::Middle => p.middle,
            Hang::Right => p.right,
        }) + self.1 * p.k
    }
    pub fn y(self, p: &Page) -> f64 {
        p.top + self.2 * p.k
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// The Aniilog with a card for each Aniimo: a region's or a season's.
    Cards { family: bool, season: bool },
    /// "Select Aniilog", and whether its cards are scrolled to their end. (None: neither, or another page with the switch.)
    Choose { family: bool, scrolled: Option<bool> },
    /// "Aniilog Overview", at its top.
    Overview { family: bool },
    /// An Aniimo's first page, "Field Notes".
    Notes,
    /// ... with the list of its looks open.
    Looks,
    /// Another of an Aniimo's pages.
    Other,
    /// The game's menu (Esc).
    Menu,
}

fn lum(p: Rgb) -> f64 {
    (f64::from(p[0]) + f64::from(p[1]) + f64::from(p[2])) / 3.0
}

fn near(p: Rgb, q: Rgb, by: i32) -> bool {
    (0..3).all(|c| (i32::from(p[c]) - i32::from(q[c])).abs() <= by)
}

/// The white part of the Form Mode / Family Mode switch is at its left (Family) or its right (Form). None: no switch there.
fn family(dot: &dyn Fn(f64, f64) -> Rgb) -> Option<bool> {
    const WHITE: Rgb = [246, 246, 246];
    let white = |xs: &[f64]| xs.iter().all(|&x| near(dot(x, 92.0), WHITE, 12));
    // (the dark part lets the page's colour through)
    let dark = |xs: &[f64]| xs.iter().all(|&x| lum(dot(x, 92.0)) < 140.0);
    if white(&[3290.0, 3330.0, 3400.0, 3480.0]) && dark(&[3630.0, 3670.0]) {
        Some(true)
    } else if white(&[3400.0, 3480.0, 3560.0, 3630.0]) && dark(&[3290.0, 3330.0]) {
        Some(false)
    } else {
        None
    }
}

/// The game's menu: its light tiles, all of one colour, with dark gaps between them. (It leans a little after the pointer, and
/// a tile can wear a note: most of them do.)
fn menu(dot: &dyn Fn(f64, f64) -> Rgb) -> bool {
    const TILES: [(f64, f64); 9] = [(2795.0, 480.0), (2920.0, 765.0), (3190.0, 765.0), (3190.0, 1035.0), (2592.0, 960.0), (2795.0, 1230.0), (3190.0, 1290.0),
        (3050.0, 1770.0), (2675.0, 1530.0)];
    const GAPS: [(f64, f64); 8] = [(3144.0, 765.0), (3143.0, 1035.0), (3146.0, 1290.0), (2876.0, 1035.0), (3448.0, 765.0), (3448.0, 1035.0), (3448.0, 1290.0), (3020.0, 876.0)];
    let tiles = TILES.map(|(x, y)| dot(x, y));
    let mut by_light = tiles;
    by_light.sort_by(|a, b| lum(*a).total_cmp(&lum(*b)));
    let usual = by_light[TILES.len() / 2];
    let cool = i32::from(usual[2]) - i32::from(usual[0]);
    lum(usual) > 110.0 && (4..45).contains(&cool) && tiles.iter().filter(|t| near(**t, usual, 26)).count() + 2 >= TILES.len()
        && GAPS.iter().filter(|&&(x, y)| lum(dot(x, y)) < lum(usual) - 45.0).count() + 3 >= GAPS.len()
}

/// The world: the sign of the game's menu stands at the upper right, as in no page over it: a white disc with a round hole, through which
/// what is behind it is seen.
pub fn world(im: &Image, p: &Page) -> bool {
    const WHITE: [(f64, f64); 5] = [(3677.0, 99.0), (3687.0, 66.0), (3707.0, 63.0), (3687.0, 123.0), (3707.0, 131.0)];
    const BEHIND: [(f64, f64); 2] = [(3715.0, 97.0), (3653.0, 96.0)];
    let dot = |(x, y): (f64, f64)| px(im, (p.right + x * p.k).round() as i64, (p.top + y * p.k).round() as i64);
    let white = WHITE.map(|at| i32::from(dot(at).into_iter().min().unwrap_or(0)));
    let least = white.into_iter().min().unwrap_or(0);
    least >= 210 && BEHIND.iter().all(|at| lum(dot(*at)) < f64::from(least) - 25.0)
}

/// The page a picture of the whole window shows; None: none of the Aniilog's.
pub fn kind(im: &Image, p: &Page) -> Option<Kind> {
    let at = |x0: f64, x: f64, y: f64| px(im, (x0 + x * p.k).round() as i64, (p.top + y * p.k).round() as i64);
    let left = |x: f64, y: f64| at(p.left, x, y);
    let middle = |x: f64, y: f64| at(p.middle, x, y);
    let right = |x: f64, y: f64| at(p.right, x, y);
    // (a little of what is behind it comes through)
    let slate = |c: Rgb| (70.0..125.0).contains(&lum(c)) && i32::from(c[2]) - i32::from(c[0]) >= 6 && (i32::from(c[0]) - i32::from(c[1])).abs() <= 6;
    if let Some(family) = family(&right) {
        // the dark strip with the two arrows, left of the Aniilog's picture, and light beside it
        let strip = |x0: f64| {
            [(-18.0, 1890.0), (18.0, 1890.0), (-3.0, 1830.0)].iter().all(|&(x, y)| slate(middle(x0 + x, y))) && lum(middle(x0 - 55.0, 1890.0)) > lum(middle(x0 - 18.0, 1890.0)) + 30.0
        };
        if let Some(season) = [false, true].into_iter().find(|&s| strip(other_aniilog(s).1)) {
            return Some(Kind::Cards { family, season });
        }
        // a full first row of circles: each one's disc is another shade than the page over and under it
        let (n, x0, y) = CIRCLES[0];
        let edges = (0..n).filter(|&i| {
            let x = x0 + CIRCLE_STEP * i as f64;
            [1.0, -1.0].iter().all(|s| (lum(middle(x, y + s * DISC)) - lum(middle(x, y + s * BESIDE))).abs() >= 12.0)
        });
        if edges.count() + 1 >= n {
            return Some(Kind::Overview { family });
        }
        // between two cards there is only the page's smooth ground
        let smooth = |x: f64| {
            let c: Vec<Rgb> = (0..24).map(|i| middle(x, 620.0 + 40.0 * f64::from(i))).collect();
            c.windows(2).all(|w| near(w[0], w[1], 14))
        };
        let scrolled = match (smooth(650.0), smooth(1290.0)) {
            (false, true) => Some(false),
            (true, false) => Some(true),
            _ => None,
        };
        return Some(Kind::Choose { family, scrolled });
    }
    // An Aniimo's pages. The Aniimo itself stands before all of them, and its wings and flames come through the bars at the
    // top and the left (Infergon's did, and the page was lost): so the two the walk stays on go by their own parts alone.
    // The list of looks: the cross that closes it, and its light panel.
    const CROSS: Rgb = [54, 73, 116];
    if [(3643.0, 334.0), (3625.0, 316.0), (3661.0, 352.0), (3625.0, 352.0), (3661.0, 316.0)].iter().all(|&(x, y)| near(right(x, y), CROSS, 40))
        && [(3643.0, 305.0), (3643.0, 363.0), (3500.0, 334.0)].iter().all(|&(x, y)| lum(right(x, y)) > 190.0)
        && [(2790.0, 1200.0), (3680.0, 1700.0)].iter().all(|&(x, y)| lum(right(x, y)) > 165.0)
    {
        return Some(Kind::Looks);
    }
    // "Field Notes": the first sign is the chosen one (light), and the form's name is there, a light bar with a dark round
    // sign at its left
    let first = [(140.0, 343.0), (242.0, 343.0)].iter().all(|&(x, y)| lum(left(x, y)) > 205.0);
    let name = [(3100.0, 1945.0), (3300.0, 1945.0), (3500.0, 1945.0), (3580.0, 1975.0)].iter().all(|&(x, y)| lum(right(x, y)) > 205.0) && lum(right(2950.0, 1945.0)) < 110.0;
    if first && name {
        return Some(Kind::Notes);
    }
    // another one: the column of signs at the left, darker than what is beside it, under the light title bar
    // (as long as it has signs, and the chosen one's place is light)
    let column = slate(left(140.0, 700.0)) && slate(left(242.0, 700.0)) && [500.0, 900.0].iter().any(|&y| slate(left(140.0, y)) && slate(left(242.0, y)));
    let beside = [(100.0, 700.0), (282.0, 700.0)].iter().all(|&(x, y)| lum(left(x, y)) > lum(left(140.0, 700.0)) + 30.0);
    // (left of the middle, where aLogs' own notices are)
    let bar = [(1000.0, 118.0), (1300.0, 118.0)].iter().all(|&(x, y)| lum(middle(x, y)) > 195.0);
    if column && beside && bar {
        return Some(Kind::Other);
    }
    menu(&right).then_some(Kind::Menu)
}

/// On "Aniilog Overview": the forms of the first rows that the player has, in the Aniilog's order. (A form that isn't caught
/// lies under a dark veil.)
pub fn caught_circles(im: &Image, p: &Page) -> Vec<Spot> {
    let at = |x: f64, y: f64| lum(px(im, (p.middle + x * p.k).round() as i64, (p.top + y * p.k).round() as i64));
    let light = |x: f64, y: f64| at(x, y + DISC) > 190.0 && at(x - 0.64 * DISC, y + 0.77 * DISC) > 150.0;
    // (the page's own ground is as light further down, but nothing is drawn on it)
    let drawn = |x: f64, y: f64| {
        let c = [(0.0, 0.0), (-45.0, 0.0), (45.0, 0.0), (0.0, -45.0), (0.0, 45.0), (-30.0, 30.0), (30.0, 30.0), (-30.0, -25.0), (30.0, -25.0)].map(|(dx, dy)| at(x + dx, y + dy));
        c.iter().copied().fold(f64::MIN, f64::max) - c.iter().copied().fold(f64::MAX, f64::min) > 25.0
    };
    let all = CIRCLES.iter().flat_map(|&(n, x0, y)| (0..n).map(move |i| (x0 + CIRCLE_STEP * i as f64, y)));
    all.filter(|&(x, y)| light(x, y) && drawn(x, y)).map(|(x, y)| Spot(Hang::Middle, x, y)).collect()
}

/// The button "Overview" beside the Aniilog's title: a dark pill, as far to the right as the title is long. (Not there while
/// the game is played with a controller.)
pub fn overview_button(im: &Image, p: &Page) -> Option<Spot> {
    let pill = |y: f64| -> Option<(f64, f64)> {
        let dark = |x: f64| {
            let c = px(im, (p.left + x * p.k).round() as i64, (p.top + y * p.k).round() as i64);
            lum(c) < 128.0 && i32::from(c[2]) - i32::from(c[0]) < 62
        };
        let mut from = None;
        for i in 0..460 {
            let x = 320.0 + 3.0 * f64::from(i);
            match (dark(x), from) {
                (true, None) => from = Some(x),
                (false, Some(f)) if x - f > 150.0 => return Some((f, x)),
                (false, Some(_)) => from = None,
                _ => {}
            }
        }
        None
    };
    // (above and under its word)
    let (a, b) = (pill(91.0)?, pill(149.0)?);
    ((a.0 - b.0).abs() < 13.0 && (a.1 - b.1).abs() < 13.0).then(|| Spot(Hang::Left, (a.0 + a.1) / 2.0, 120.0))
}

#[cfg(test)]
mod tests {
    use super::*;
    use alogs_pil::Mode;

    const FORM: Rgb = [116, 121, 205];
    const FAMILY: Rgb = [101, 140, 201];
    const SLATE: Rgb = [92, 92, 116];
    const LIGHT: Rgb = [232, 235, 246];

    /// A page of the game in a window `h` high and `wide` px (of 4K) wider than 16:9.
    struct Pic {
        im: Image,
        p: Page,
    }

    impl Pic {
        fn new(h: usize, wide: f64, ground: Rgb) -> Pic {
            let k = h as f64 / 2160.0;
            let w = ((3840.0 + wide) * k).round() as usize;
            let p = Page { k, left: 0.0, middle: wide * k / 2.0, right: wide * k, top: 0.0 };
            Pic { im: Image::from_raw(Mode::Rgb, w, h, ground.repeat(w * h)), p }
        }
        fn fill(&mut self, hang: Hang, x: std::ops::Range<f64>, y: std::ops::Range<f64>, c: Rgb) {
            let (a, b) = (Spot(hang, x.start, y.start), Spot(hang, x.end, y.end));
            let (x0, x1) = (a.x(&self.p).round() as usize, b.x(&self.p).round() as usize);
            for y in a.y(&self.p).round() as usize..b.y(&self.p).round() as usize {
                for x in x0..x1.min(self.im.width) {
                    let at = (y * self.im.width + x) * 3;
                    self.im.data[at..at + 3].copy_from_slice(&c);
                }
            }
        }
        fn switch(&mut self, family: bool) {
            self.fill(Hang::Right, 3261.0..3701.0, 79.0..160.0, [95, 99, 139]);
            let white = if family { 3267.0..3593.0 } else { 3370.0..3696.0 };
            self.fill(Hang::Right, white, 81.0..158.0, [246, 246, 246]);
        }
        /// Something with a drawing on it.
        fn card(&mut self, x: std::ops::Range<f64>, y: std::ops::Range<f64>) {
            let mut at = y.start;
            while at < y.end {
                let n = ((at - y.start) / 40.0) as u8;
                self.fill(Hang::Middle, x.clone(), at..(at + 40.0).min(y.end), [40 + 53 * (n % 4), 200 - 41 * (n % 3), 90 + 60 * (n % 2)]);
                at += 40.0;
            }
        }
        fn kind(&self) -> Option<Kind> {
            kind(&self.im, &self.p)
        }
        fn aniimo(h: usize, wide: f64) -> Pic {
            let mut c = Pic::new(h, wide, [205, 209, 226]);
            c.fill(Hang::Left, 126.0..256.0, 259.0..1250.0, SLATE);
            c
        }
    }

    /// Windows of every height, and the wide ones, where each part keeps to its edge.
    fn windows() -> impl Iterator<Item = (usize, f64)> {
        [2160, 1440, 1080, 720].into_iter().flat_map(|h| [(h, 0.0), (h, 1200.0)])
    }

    #[test]
    fn the_aniilog_and_its_two_modes() {
        for (h, wide) in windows() {
            for (family, ground) in [(false, FORM), (true, FAMILY)] {
                for season in [false, true] {
                    let mut c = Pic::new(h, wide, ground);
                    c.switch(family);
                    c.card(180.0..3700.0, 412.0..1590.0);
                    let x = other_aniilog(season).1;
                    c.fill(Hang::Middle, x - 38.0..x + 38.0, 1808.0..2042.0, SLATE);
                    assert_eq!(c.kind(), Some(Kind::Cards { family, season }), "{h} {wide}");
                    assert_eq!(overview_button(&c.im, &c.p), None);
                    c.fill(Hang::Left, 515.0..807.0, 82.0..158.0, [88, 90, 127]);
                    let Some(Spot(Hang::Left, x, _)) = overview_button(&c.im, &c.p) else { panic!("no button at {h} {wide}") };
                    assert!((x - 661.0).abs() < 8.0, "{h}: {x}");
                }
                for (scrolled, cards) in [(false, [555.0..1170.0, 1470.0..2085.0, 2385.0..3000.0, 3293.0..3414.0]), (true, [420.0..543.0, 840.0..1461.0, 1755.0..2370.0, 2670.0..3288.0])] {
                    let mut c = Pic::new(h, wide, ground);
                    c.switch(family);
                    for (i, x) in cards.into_iter().enumerate() {
                        assert!(x.contains(&aniilog_card(i, scrolled).1), "card {i} is clicked beside it");
                        c.card(x, 551.0..1671.0);
                    }
                    assert_eq!(c.kind(), Some(Kind::Choose { family, scrolled: Some(scrolled) }), "{h} {wide}");
                }
                // (still sliding: neither)
                let mut c = Pic::new(h, wide, ground);
                c.switch(family);
                c.card(300.0..3500.0, 551.0..1671.0);
                assert_eq!(c.kind(), Some(Kind::Choose { family, scrolled: None }));
            }
        }
    }

    #[test]
    fn the_overview_and_who_is_caught_there() {
        for (h, wide) in windows() {
            let mut c = Pic::new(h, wide, FORM);
            c.switch(false);
            let dark = [0usize, 4, 5, 9, 20];
            let all = CIRCLES.iter().flat_map(|&(n, x0, y)| (0..n).map(move |i| (x0 + CIRCLE_STEP * i as f64, y)));
            for (i, (x, y)) in all.enumerate() {
                // (a portrait covers all of the disc but its lower edge)
                let (disc, face) = if dark.contains(&i) { ([68, 70, 74], [30, 30, 32]) } else { ([224, 224, 226], [120, 90, 60]) };
                c.fill(Hang::Middle, x - 110.0..x + 110.0, y - 122.0..y + 122.0, disc);
                c.fill(Hang::Middle, x - 60.0..x + 60.0, y - 122.0..y + 70.0, face);
                c.fill(Hang::Middle, x - 50.0..x - 20.0, y - 40.0..y - 10.0, [20, 20, 30]);
            }
            assert_eq!(c.kind(), Some(Kind::Overview { family: false }), "{h} {wide}");
            let caught = caught_circles(&c.im, &c.p);
            assert_eq!(caught.len(), 26 - dark.len(), "{h} {wide}");
            assert_eq!(caught[0], Spot(Hang::Middle, 714.0 + CIRCLE_STEP, 402.0));
            // an Aniilog of one row, on ground as light as the discs
            let mut c = Pic::new(h, wide, FORM);
            c.fill(Hang::Middle, 0.0..3840.0, 560.0..2160.0, [226, 224, 246]);
            c.switch(false);
            for i in 0..9 {
                let x = 714.0 + CIRCLE_STEP * f64::from(i);
                c.fill(Hang::Middle, x - 110.0..x + 110.0, 280.0..524.0, [224, 224, 226]);
                c.fill(Hang::Middle, x - 60.0..x + 10.0, 300.0..480.0, [120, 90, 60]);
            }
            assert_eq!((c.kind(), caught_circles(&c.im, &c.p).len()), (Some(Kind::Overview { family: false }), 9), "{h} {wide}");
        }
    }

    #[test]
    fn an_aniimos_pages() {
        for (h, wide) in windows() {
            let mut notes = Pic::aniimo(h, wide);
            notes.fill(Hang::Left, 128.0..254.0, 261.0..424.0, [240, 241, 246]);
            notes.fill(Hang::Right, 2906.0..3610.0, 1935.0..2015.0, LIGHT);
            notes.fill(Hang::Right, 2915.0..2985.0, 1938.0..2012.0, [61, 61, 80]);
            assert_eq!(notes.kind(), Some(Kind::Notes), "{h} {wide}");
            // the list lies over the form's name
            let mut looks = notes;
            looks.fill(Hang::Right, 2720.0..3800.0, 260.0..2060.0, LIGHT);
            for (x, y) in [(3643.0, 334.0), (3625.0, 316.0), (3661.0, 352.0), (3625.0, 352.0), (3661.0, 316.0)] {
                looks.fill(Hang::Right, x - 8.0..x + 8.0, y - 8.0..y + 8.0, [54, 73, 116]);
            }
            assert_eq!(looks.kind(), Some(Kind::Looks), "{h} {wide}");
            let mut other = Pic::aniimo(h, wide);
            other.fill(Hang::Left, 128.0..254.0, 425.0..590.0, [240, 241, 246]);
            assert_eq!(other.kind(), Some(Kind::Other), "{h} {wide}");
        }
    }

    #[test]
    fn the_games_menu() {
        for (h, wide) in windows() {
            for lean in [-12.0, 0.0, 12.0] {
                let mut c = Pic::new(h, wide, [18, 28, 42]);
                for (x, y) in [(2352.0..2858.0, 618.0..858.0), (2395.0..2605.0, 375.0..595.0), (2640.0..3132.0, 360.0..590.0), (2895.0..3125.0, 625.0..858.0),
                    (3164.0..3398.0, 625.0..858.0), (2375.0..2856.0, 895.0..1122.0), (2895.0..3122.0, 895.0..1128.0), (3162.0..3396.0, 895.0..1130.0), (2635.0..3126.0, 1165.0..1390.0),
                    (3164.0..3398.0, 1170.0..1400.0), (2645.0..2872.0, 1425.0..1640.0), (2915.0..3415.0, 1690.0..1905.0)] {
                    c.fill(Hang::Right, x.start + lean..x.end + lean, y, [168, 171, 181]);
                }
                assert_eq!(c.kind(), Some(Kind::Menu), "{h} {wide} {lean}");
                // a note over one of its tiles, and another hanging into a gap
                c.fill(Hang::Right, 3060.0..3300.0, 1190.0..1330.0, [225, 196, 80]);
                assert_eq!(c.kind(), Some(Kind::Menu), "{h} {wide} {lean} with notes");
            }
        }
    }

    #[test]
    fn nothing_else_is_taken_for_one_of_them() {
        for c in [[0; 3], [255; 3], [128; 3], FORM, FAMILY, SLATE, LIGHT, [170, 172, 182], [40, 90, 30]] {
            assert_eq!(Pic::new(720, 0.0, c).kind(), None, "{c:?}");
        }
        let mut n: u32 = 7;
        for _ in 0..60 {
            let mut c = Pic::new(270, 0.0, [0; 3]);
            for b in c.im.data.chunks_exact_mut(3) {
                n = n.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                b.copy_from_slice(&[(n >> 24) as u8, (n >> 16) as u8, (n >> 8) as u8]);
            }
            assert_eq!(c.kind(), None);
        }
    }
}
