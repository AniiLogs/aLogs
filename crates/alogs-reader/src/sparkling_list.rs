//! The Aniilog's list of one Aniimo's looks ("Switch Form", opened with the form's name on its Field Notes): which Sparkling
//! types of the form marked at the top are owned.
//!
//! Only what is certain counts, and nothing is read by words (13 languages): the list's fields stand in fixed places in the
//! game's own order, a type that is missing has a grey sign and a lock, one that is owned a coloured sign and no lock. A
//! field that is neither, or anything where nothing should be, and nothing of the list is read.

use crate::aniimo_page::Page;
use crate::bar::px;
use alogs_pil::Image;

type Rgb = [u8; 3];

/// The fields: two to a row, their round signs' middles, px of a 3840x2160 screen.
const FIELD_X: [f64; 2] = [2861.0, 3303.0];
const FIELD_Y: f64 = 547.0;
const FIELD_STEP: f64 = 144.0;
/// All the rows between the list's head and the button under it.
const ROWS: usize = 8;
/// With the Aniilog in Family Mode the Aniimo's forms stand above the looks, in rows of their own: the looks are lower by
/// this, and by a row more for every two forms.
const FAMILY_LOWER: f64 = 233.0;
/// How far from its middle a sign's ground is looked at (outside of the star), and where the lock's body is from there (beside its keyhole).
const SIGN_R: f64 = 31.0;
/// ... and here the field around it.
const OUTSIDE_R: f64 = 44.0;
const LOCK: (f64, f64) = (337.0, -26.0);
const GROUND: (f64, f64) = (300.0, -47.0);

/// The row of portraits above: their middles' height, how far apart they are, and what of it is in the window.
pub const PORTRAIT_Y: f64 = 115.0;
pub const PORTRAIT_STEP: f64 = 171.3;
pub const PORTRAITS_X: (f64, f64) = (2419.0, 3619.0);
/// The side of the square a portrait's picture is drawn in: the marked one, and the others.
pub const PORTRAIT_SIDE: f64 = 224.0;
pub const OTHER_SIDE: f64 = 204.0;
/// The marked one stands on a dark tile that comes down from the window's upper edge, this wide.
const TILE_W: (i64, i64) = (160, 176);
const TILE_Y: [f64; 3] = [3.0, 6.0, 10.0];

/// What one place of the list shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Field {
    /// The first one: the form as it usually looks.
    Common,
    Owned,
    Missing,
    /// No field there.
    Empty,
}

fn lum(p: Rgb) -> f64 {
    (f64::from(p[0]) + f64::from(p[1]) + f64::from(p[2])) / 3.0
}
fn apart(p: Rgb) -> f64 {
    f64::from(p.iter().max().unwrap() - p.iter().min().unwrap())
}
fn far(a: Rgb, b: Rgb) -> i32 {
    (0..3).map(|c| (i32::from(a[c]) - i32::from(b[c])).abs()).max().unwrap_or(0)
}

/// A point of the page's right part.
fn dot(im: &Image, p: &Page, x: f64, y: f64) -> Rgb {
    px(im, (p.right + x * p.k).round() as i64, (p.top + y * p.k).round() as i64)
}

/// The field whose sign is around this middle; None: it is none of the four.
fn field(im: &Image, p: &Page, (cx, cy): (f64, f64)) -> Option<Field> {
    let ground = dot(im, p, cx + GROUND.0, cy + GROUND.1);
    // the sign's ground between the star's points
    let mut sign = [[0u8; 3]; 12];
    for (i, s) in sign.iter_mut().enumerate() {
        let a = std::f64::consts::FRAC_PI_4 + std::f64::consts::FRAC_PI_2 * (i / 3) as f64 + 0.35 * ((i % 3) as f64 - 1.0);
        *s = dot(im, p, cx + SIGN_R * a.cos(), cy + SIGN_R * a.sin());
    }
    // (the panel lets the world behind it through: where no field is, that is what a place looks like, so it is told by
    // there being no edge of a sign)
    let around = |i: usize| {
        let a = std::f64::consts::FRAC_PI_4 + std::f64::consts::FRAC_PI_2 * i as f64;
        dot(im, p, cx + OUTSIDE_R * a.cos(), cy + OUTSIDE_R * a.sin())
    };
    let of = |f: &dyn Fn(Rgb) -> f64| sign.iter().map(|&s| f(s)).sum::<f64>() / sign.len() as f64;
    let (colour, light) = (of(&apart), of(&lum));
    let mut lock = [0.0; 6];
    for (i, l) in lock.iter_mut().enumerate() {
        *l = lum(ground) - lum(dot(im, p, cx + LOCK.0 + [-11.0, 11.0][i % 2], cy + LOCK.1 + [-7.0, 0.0, 7.0][i / 2]));
    }
    let (locked, open) = (lock.iter().all(|&l| l > 24.0), lock.iter().all(|&l| l.abs() < 10.0));
    let even = |by: f64| sign.iter().all(|&s| (lum(s) - light).abs() < by);
    if locked && colour < 20.0 && even(8.0) && lum(ground) - light > 24.0 {
        Some(Field::Missing)
    } else if !open {
        None
    } else if colour > 34.0 && !(sign.iter().all(|s| far(*s, [174, 201, 238]) < 16)) {
        Some(Field::Owned)
    } else if (0..4).all(|i| far(sign[3 * i + 1], around(i)) < 11) {
        Some(Field::Empty)
    } else if even(12.0) && lum(ground) - light > 5.0 {
        // (grey, or on the light blue of the look that is shown now)
        Some(Field::Common)
    } else {
        None
    }
}

fn at(i: usize, lower: f64) -> (f64, f64) {
    (FIELD_X[i % 2], FIELD_Y + lower + FIELD_STEP * (i / 2) as f64)
}

/// The list as far as it shows in the upper part of a window: `lower`, how much lower than usual it begins.
fn begins(im: &Image, p: &Page, lower: f64, fields: usize) -> bool {
    field(im, p, at(0, lower)) == Some(Field::Common) && (1..fields).all(|i| matches!(field(im, p, at(i, lower)), Some(Field::Owned | Field::Missing)))
}

/// Is the list open, as the Aniilog's Form Mode shows it? A few points of the window's upper part.
pub fn up(im: &Image, p: &Page) -> bool {
    begins(im, p, 0.0, 6)
}

/// Is it open in Family Mode, where the Aniimo's forms stand above it?
pub fn up_in_family_mode(im: &Image, p: &Page) -> bool {
    !up(im, p) && (0..4).any(|rows| begins(im, p, FAMILY_LOWER + FIELD_STEP * f64::from(rows), 4))
}

/// All the places of the list, as they are seen (for tests and for finding out why a list isn't read).
pub fn fields(im: &Image, p: &Page) -> Vec<Option<Field>> {
    (0..ROWS * 2).map(|i| field(im, p, at(i, 0.0))).collect()
}

/// Which of the form's looks after the usual one are owned, in the list's order. None: not all of it is certain.
pub fn looks(im: &Image, p: &Page) -> Option<Vec<bool>> {
    let all = fields(im, p).into_iter().collect::<Option<Vec<_>>>()?;
    let n = all.iter().position(|f| *f == Field::Empty)?;
    let good = all[0] == Field::Common && all[1..n.max(1)].iter().all(|f| matches!(f, Field::Owned | Field::Missing)) && all[n..].iter().all(|f| *f == Field::Empty);
    good.then(|| all[1..n].iter().map(|f| *f == Field::Owned).collect())
}

/// The middle of the marked portrait in the row at the top, px of a 4K screen (as all places here).
pub fn marked(im: &Image, p: &Page) -> Option<f64> {
    let (x0, x1) = (PORTRAITS_X.0 as i64 - 20, PORTRAITS_X.1 as i64 + 20);
    let mut found = vec![];
    for y in TILE_Y {
        let mut from = None;
        let mut runs = vec![];
        for x in x0..=x1 {
            let dark = x < x1 && dot(im, p, x as f64, y).iter().all(|&c| c < 125);
            match (dark, from) {
                (true, None) => from = Some(x),
                (false, Some(f)) => {
                    if (TILE_W.0..=TILE_W.1).contains(&(x - f)) {
                        runs.push((f + x - 1) as f64 / 2.0);
                    }
                    from = None;
                }
                _ => {}
            }
        }
        if let [one] = runs[..] {
            found.push(one);
        }
    }
    // (at two of three heights, where something of another program lies over it)
    found.iter().find(|a| found.iter().filter(|b| (*a - **b).abs() <= 2.0).count() >= 2).copied()
}

/// The portrait around this middle, drawn `drawn` big, `side` px wide, as big as the game's own pictures of them are compared
/// with.
pub fn portrait(im: &Image, p: &Page, middle: f64, drawn: f64, side: usize) -> Image {
    let r = drawn / 2.0;
    let (x0, y0) = (p.right + (middle - r) * p.k, p.top + (PORTRAIT_Y - r) * p.k);
    let s = drawn * p.k;
    let part = im.crop_i(x0.round() as i64, y0.round() as i64, (x0 + s).round() as i64, (y0 + s).round() as i64).convert(alogs_pil::Mode::Rgb);
    let how = if part.width >= side { alogs_pil::Filter::Box } else { alogs_pil::Filter::Bicubic };
    part.resize(side, side, Some(how))
}

/// Is there a portrait around this middle, whole or cut a little at the row's end? (Each stands on a disc of another colour
/// than the bar's. Its lower half is looked at: another program's numbers can lie over the window's upper edge.)
pub fn portrait_there(im: &Image, p: &Page, middle: f64) -> bool {
    if middle - 80.0 < PORTRAITS_X.0 || middle + 20.0 > PORTRAITS_X.1 {
        return false;
    }
    let bar = dot(im, p, middle, PORTRAIT_Y + 88.0);
    let disc = [-60.0f64, -40.0, -20.0, 0.0, 20.0, 40.0, 60.0].map(|a| (68.0 * a.to_radians().sin(), 68.0 * a.to_radians().cos()));
    disc.iter().filter(|(x, y)| middle + x < PORTRAITS_X.1 - 2.0 && far(dot(im, p, middle + x, PORTRAIT_Y + y), bar) >= 5).count() >= 4
}

#[cfg(test)]
mod tests {
    use super::*;
    use alogs_pil::Mode;

    const PANEL: Rgb = [214, 220, 236];
    const FIELD: Rgb = [226, 229, 241];
    const GREY: Rgb = [174, 175, 183];

    struct Pic {
        im: Image,
        p: Page,
    }

    impl Pic {
        fn new(h: usize) -> Pic {
            let w = h * 16 / 9;
            let p = Page { k: w as f64 / 3840.0, left: 0.0, middle: 0.0, right: 0.0, top: 0.0 };
            Pic { im: Image::from_raw(Mode::Rgb, w, h, PANEL.repeat(w * h)), p }
        }
        fn fill(&mut self, x: std::ops::Range<f64>, y: std::ops::Range<f64>, c: Rgb) {
            let at = |v: f64| (v * self.p.k).round() as usize;
            for y in at(y.start)..at(y.end) {
                for x in at(x.start)..at(x.end).min(self.im.width) {
                    let i = (y * self.im.width + x) * 3;
                    self.im.data[i..i + 3].copy_from_slice(&c);
                }
            }
        }
        fn round(&mut self, x: f64, y: f64, r: f64, c: Rgb) {
            let k = self.p.k;
            for py in ((y - r) * k).floor() as i64..=((y + r) * k).ceil() as i64 {
                for px in ((x - r) * k).floor() as i64..=((x + r) * k).ceil() as i64 {
                    if ((px as f64 / k - x).powi(2) + (py as f64 / k - y).powi(2)).sqrt() <= r && px >= 0 && py >= 0 {
                        let i = (py as usize * self.im.width + px as usize) * 3;
                        self.im.data[i..i + 3].copy_from_slice(&c);
                    }
                }
            }
        }
        /// The list: the usual look and `looks` (owned or not), from `lower` on.
        fn list(&mut self, looks: &[bool], lower: f64) {
            for i in 0..=looks.len() {
                let (x, y) = at(i, lower);
                self.fill(x - 60.0..x + 365.0, y - 58.0..y + 58.0, FIELD);
                let owned = i == 0 || looks[i - 1];
                self.round(x, y, 38.0, if i == 0 { [201, 203, 216] } else if owned { [201, 172, 160] } else { GREY });
                if !owned {
                    self.fill(x + 322.0..x + 352.0, y - 36.0..y - 15.0, [168, 172, 186]);
                }
            }
        }
    }

    fn some(n: usize, seed: usize) -> Vec<bool> {
        (0..n).map(|i| (i * 7 + seed * 5) % 11 < 4).collect()
    }

    #[test]
    fn owned_is_told_from_missing_for_every_look() {
        for h in [2160, 1440, 1080, 720] {
            for seed in 0..6 {
                let mut c = Pic::new(h);
                let all = some(12, seed);
                c.list(&all, 0.0);
                assert!(up(&c.im, &c.p) && !up_in_family_mode(&c.im, &c.p), "{h}");
                assert_eq!(looks(&c.im, &c.p), Some(all), "{h}");
            }
            // a form with no other looks
            let mut c = Pic::new(h);
            c.list(&[], 0.0);
            assert_eq!(looks(&c.im, &c.p), Some(vec![]), "{h}");
        }
    }

    #[test]
    fn one_unclear_place_and_nothing_is_read() {
        let all = some(12, 1);
        let i = all.iter().position(|o| !o).unwrap() + 1;
        let (x, y) = at(i, 0.0);
        // a grey sign without a lock, a coloured one with a lock, half a sign
        for what in 0..3 {
            let mut c = Pic::new(1440);
            c.list(&all, 0.0);
            match what {
                0 => c.fill(x + 322.0..x + 352.0, y - 36.0..y - 15.0, FIELD),
                1 => c.round(x, y, 38.0, [201, 172, 160]),
                _ => c.fill(x - 40.0..x, y - 40.0..y + 40.0, [90, 40, 160]),
            }
            assert_eq!(looks(&c.im, &c.p), None, "{what}");
        }
        // something after the last one
        let mut c = Pic::new(1440);
        c.list(&all, 0.0);
        let (x, y) = at(15, 0.0);
        c.round(x, y, 38.0, GREY);
        assert_eq!(looks(&c.im, &c.p), None);
        assert_eq!(looks(&Pic::new(1440).im, &c.p), None, "an empty panel");
    }

    #[test]
    fn family_mode_is_told_and_not_read() {
        for h in [2160, 1080] {
            for rows in 0..4 {
                let mut c = Pic::new(h);
                c.list(&some(12, 2), FAMILY_LOWER + FIELD_STEP * f64::from(rows));
                assert!(up_in_family_mode(&c.im, &c.p) && !up(&c.im, &c.p), "{h} {rows}");
                assert_eq!(looks(&c.im, &c.p), None);
            }
        }
    }

    #[test]
    fn the_marked_portrait_and_its_neighbours() {
        for h in [2160, 1440, 1080, 720] {
            let mut c = Pic::new(h);
            let first = 2535.5;
            for i in 0..5 {
                c.round(first + PORTRAIT_STEP * f64::from(i), PORTRAIT_Y, 75.0, [225, 225, 225]);
            }
            let m = first + PORTRAIT_STEP;
            c.fill(m - 84.0..m + 84.0, 0.0..110.0, [62, 62, 80]);
            let found = marked(&c.im, &c.p).unwrap();
            assert!((found - m).abs() < 4.0, "{h}: {found}");
            let there = |k: i32| portrait_there(&c.im, &c.p, found + PORTRAIT_STEP * f64::from(k));
            assert_eq!([-2, -1, 1, 2, 3, 4, 5].map(there), [false, true, true, true, true, false, false], "{h}");
        }
    }
}
