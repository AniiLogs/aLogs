//! The cooldown number in the middle of a skill's circle on the fight screen ("13", "5", "0.6"). White digits over the
//! dimmed icon; a ready skill shows its bright icon instead, whose strokes are far larger than a digit, and a skill that
//! can't be used shows neither. Checked on 180 circles of real fights: every number read was right, none was read where
//! there was none. The digits are matched against the game's own font (gamefont.rs).

use alogs_pil::{Image, Mode, resample::Filter};

/// The circle's middle is read at this size, whatever the window's.
const W: usize = 62;
const H: usize = 40;
/// A digit's picture.
const GW: usize = 10;
const GH: usize = 16;
/// A digit further from every shape than this isn't one.
const WORST: f64 = 0.22;

pub struct Digits {
    shapes: Vec<(char, Vec<f64>)>,
}

struct Part {
    x0: usize,
    y0: usize,
    x1: usize,
    y1: usize,
}

impl Digits {
    /// The digits of the game's own font, as its distance field draws their edges.
    pub fn new(font: &crate::gamefont::GameFont) -> Option<Digits> {
        let px = 4.0 * font.meta["point_size"].as_f64()?;
        Digits::from_pictures(|ch| Some(font.field(&ch.to_string(), px).0.point(|v| ((f64::from(v) - 128.0) / 120.0 + 0.5).clamp(0.0, 1.0) * 255.0)))
    }

    /// Digits drawn bright on black, one picture each.
    pub fn from_pictures(draw: impl Fn(char) -> Option<Image>) -> Option<Digits> {
        let shapes = "0123456789"
            .chars()
            .filter_map(|ch| {
                let g = draw(ch)?;
                let b = g.point(|v| if v > 205 { 255.0 } else { 0.0 }).getbbox()?;
                Some((ch, glyph(&g.crop_i(b.0 as i64, b.1 as i64, b.2 as i64, b.3 as i64))))
            })
            .collect::<Vec<_>>();
        (shapes.len() == 10).then_some(Digits { shapes })
    }

    /// The seconds shown in the circle centred at (x, y) with radius `r` (pixels), or None when it shows no number.
    /// Under a second the game shows a decimal ("0.6").
    pub fn seconds(&self, im: &Image, x: f64, y: f64, r: f64) -> Option<f64> {
        let (x0, y0) = ((x - 0.62 * r) as i64, (y - 0.40 * r) as i64);
        let (x1, y1) = ((x + 0.62 * r) as i64 + 1, (y + 0.40 * r) as i64 + 1);
        if x0 < 0 || y0 < 0 || x1 > im.width as i64 || y1 > im.height as i64 {
            return None;
        }
        let crop = im.crop_i(x0, y0, x1, y1).convert(Mode::Rgb).resize(W, H, Some(Filter::Bilinear));
        let (low, parts) = white_parts(&crop);
        if parts.iter().any(|p| p.y1 - p.y0 > 21 || p.x1 - p.x0 > 14) {
            return None; // a ready skill's icon
        }
        let digits: Vec<&Part> =
            parts.iter().filter(|p| (12..=21).contains(&(p.y1 - p.y0)) && (3..=14).contains(&(p.x1 - p.x0)) && (5..=15).contains(&p.y0)).collect();
        let (first, last) = (digits.first()?, digits.last()?);
        // off the middle: a digit of the number wasn't seen ("7" of "17")
        if digits.len() > 2 || ((first.x0 + last.x1) as f64 / 2.0 - 31.8).abs() > 3.0 || (digits.len() == 2 && last.x0 > first.x1 + 12) {
            return None;
        }
        let dot = digits.len() == 2 && parts.iter().any(|p| p.y1 - p.y0 <= 5 && p.x1 - p.x0 <= 5 && p.y0 >= 18 && p.x0 + 2 >= first.x1 && p.x0 <= last.x0 + 2);
        let text: String = digits.iter().map(|p| self.digit(&low, p)).collect::<Option<String>>()?;
        let n: f64 = text.parse().ok().filter(|_| text != "0")?; // (it never shows a lone 0)
        // (a number never starts with 0 but for a decimal, whose dot can be too small to see)
        Some(if dot || (text.len() == 2 && text.starts_with('0')) { n / 10.0 } else { n })
    }

    fn digit(&self, low: &Image, p: &Part) -> Option<char> {
        let g = glyph(&low.crop_i(p.x0 as i64, p.y0 as i64, p.x1 as i64, p.y1 as i64));
        let one = ((p.x1 - p.x0) as f64) < 0.42 * (p.y1 - p.y0) as f64; // only a "1" is this narrow
        let far = |s: &[f64]| s.iter().zip(&g).map(|(a, b)| (a - b).abs()).sum::<f64>() / g.len() as f64;
        let (d, ch) = self.shapes.iter().filter(|(c, _)| (*c == '1') == one).map(|(c, s)| (far(s), *c)).min_by(|a, b| a.0.total_cmp(&b.0))?;
        (d <= WORST).then_some(ch)
    }
}

/// A digit at one size, its darkest pixel 0 and its brightest 1.
fn glyph(im: &Image) -> Vec<f64> {
    let g = im.resize(GW, GH, Some(Filter::Bilinear));
    let (lo, hi) = g.data.iter().fold((255u8, 0u8), |(l, h), &v| (l.min(v), h.max(v)));
    let span = f64::from(hi.saturating_sub(lo)).max(1.0);
    g.data.iter().map(|&v| f64::from(v - lo) / span).collect()
}

/// The white parts (joined pixels), left to right, and the picture's darkest channel they were found on.
fn white_parts(im: &Image) -> (Image, Vec<Part>) {
    let mut low = Image::new(Mode::L, W, H, &[0]);
    let mut white = [false; W * H];
    for (i, p) in im.data.chunks_exact(3).enumerate() {
        let (l, h) = (p[0].min(p[1]).min(p[2]), p[0].max(p[1]).max(p[2]));
        low.data[i] = l;
        white[i] = l > 205 && h - l < 40;
    }
    let mut parts = Vec::new();
    let mut stack = Vec::new();
    for start in 0..W * H {
        if !std::mem::take(&mut white[start]) {
            continue;
        }
        stack.push(start);
        let mut p = Part { x0: W, y0: H, x1: 0, y1: 0 };
        while let Some(i) = stack.pop() {
            let (x, y) = (i % W, i / W);
            p = Part { x0: p.x0.min(x), y0: p.y0.min(y), x1: p.x1.max(x + 1), y1: p.y1.max(y + 1) };
            for ny in y.saturating_sub(1)..(y + 2).min(H) {
                for nx in x.saturating_sub(1)..(x + 2).min(W) {
                    if std::mem::take(&mut white[ny * W + nx]) {
                        stack.push(ny * W + nx);
                    }
                }
            }
        }
        parts.push(p);
    }
    parts.sort_by_key(|p| p.x0);
    (low, parts)
}
