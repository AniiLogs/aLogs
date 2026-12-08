//! A screen box cut into text lines for a line model (the PaddleOCR models read one line at a time; Windows OCR finds
//! the lines itself). Used when the game shows a language Windows has no OCR installed for (main.rs `ScreenReader`).
//!
//! The cut is a plain XY cut on the box's ink: the box is split into columns at wide empty gaps (a Battle Data card's
//! labels and its values, two cards side by side), each column into lines at empty rows, and each line trimmed to its
//! ink. Columns go left to right, lines top to bottom, as Windows OCR gives a box's lines. Thin rows of ink alone
//! (accents, Thai vowel and tone marks over and under a line) stay with the line next to them.

/// A part of the box: x0..x1, y0..y1 in its pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Piece {
    pub x0: usize,
    pub y0: usize,
    pub x1: usize,
    pub y1: usize,
}

/// Is the text light on a dark box (then the ink is the light pixels)?
pub fn light_on_dark(grey: &[u8]) -> bool {
    !grey.is_empty() && grey.iter().map(|&v| v as u64).sum::<u64>() / (grey.len() as u64) < 128
}

/// Runs of `true` in `on` (start, end), runs closer than `join` merged.
fn runs(on: &[bool], join: usize) -> Vec<(usize, usize)> {
    let mut out: Vec<(usize, usize)> = Vec::new();
    let mut i = 0;
    while i < on.len() {
        if !on[i] {
            i += 1;
            continue;
        }
        let s = i;
        while i < on.len() && on[i] {
            i += 1;
        }
        match out.last_mut() {
            Some(last) if s - last.1 <= join => last.1 = i,
            _ => out.push((s, i)),
        }
    }
    out
}

/// The lines of rows y0..y1 between columns x0..x1: thin runs (marks) joined to the nearest line.
fn lines(ink: &dyn Fn(usize, usize) -> bool, x0: usize, x1: usize, y0: usize, y1: usize) -> Vec<(usize, usize)> {
    let width = x1 - x0;
    let least = (width / 400).max(1);
    let on: Vec<bool> = (y0..y1).map(|y| (x0..x1).filter(|&x| ink(x, y)).count() >= least).collect();
    let mut rs: Vec<(usize, usize)> = runs(&on, 2).into_iter().map(|(a, b)| (a + y0, b + y0)).collect();
    let tallest = rs.iter().map(|r| r.1 - r.0).max().unwrap_or(0);
    if tallest == 0 {
        return vec![];
    }
    // marks: a run under a third of the tallest goes to the line nearest it, when that one is close
    let thin = |r: &(usize, usize)| (r.1 - r.0) * 3 < tallest;
    let mut i = 0;
    while i < rs.len() {
        if !thin(&rs[i]) || rs.len() == 1 {
            i += 1;
            continue;
        }
        let gap_up = (i > 0).then(|| rs[i].0 - rs[i - 1].1);
        let gap_down = (i + 1 < rs.len()).then(|| rs[i + 1].0 - rs[i].1);
        let near = tallest * 2 / 3 + 1;
        match (gap_up, gap_down) {
            (Some(u), d) if u <= near && d.is_none_or(|d| u <= d) => {
                rs[i - 1].1 = rs[i].1;
                rs.remove(i);
            }
            (_, Some(d)) if d <= near => {
                rs[i + 1].0 = rs[i].0;
                rs.remove(i);
            }
            _ => {
                rs.remove(i); // a speck far from any line
            }
        }
    }
    rs
}

/// The box's text lines, columns left to right, each line top to bottom, trimmed to its ink with a little margin.
pub fn pieces(w: usize, h: usize, grey: &[u8]) -> Vec<Piece> {
    if w == 0 || h == 0 || grey.len() < w * h {
        return vec![];
    }
    let light = light_on_dark(grey);
    let ink = move |x: usize, y: usize| {
        let v = grey[y * w + x];
        if light { v > 127 } else { v < 128 }
    };
    let all = lines(&ink, 0, w, 0, h);
    if all.is_empty() {
        return vec![];
    }
    let mut heights: Vec<usize> = all.iter().map(|r| r.1 - r.0).collect();
    heights.sort_unstable();
    let line_h = heights[heights.len() / 2].max(4);
    // columns: split at empty gaps at least about a line high (words in a line are closer than that)
    let on: Vec<bool> = (0..w).map(|x| all.iter().any(|r| (r.0..r.1).any(|y| ink(x, y)))).collect();
    let cols = runs(&on, (line_h * 9 / 10).max(6));
    let pad = (line_h / 6).max(3);
    let mut out = Vec::new();
    for (cx0, cx1) in cols {
        for (ly0, ly1) in lines(&ink, cx0, cx1, 0, h) {
            // trimmed to this line's own ink
            let xs: Vec<usize> = (cx0..cx1).filter(|&x| (ly0..ly1).any(|y| ink(x, y))).collect();
            let (Some(&a), Some(&b)) = (xs.first(), xs.last()) else { continue };
            out.push(Piece { x0: a.saturating_sub(pad), y0: ly0.saturating_sub(pad), x1: (b + 1 + pad).min(w), y1: (ly1 + pad).min(h) });
        }
    }
    out
}

/// A piece cut out as its own grey image, dark text on white (the models read that best).
pub fn cut(w: usize, grey: &[u8], p: &Piece, light: bool) -> (usize, usize, Vec<u8>) {
    let (pw, ph) = (p.x1 - p.x0, p.y1 - p.y0);
    let mut out = Vec::with_capacity(pw * ph);
    for y in p.y0..p.y1 {
        for x in p.x0..p.x1 {
            let v = grey[y * w + x];
            out.push(if light { 255 - v } else { v });
        }
    }
    (pw, ph, out)
}

/// The first and last column with ink in a cut piece (dark text on white), as (first, last + 1).
pub fn ink_span(w: usize, h: usize, grey: &[u8]) -> (usize, usize) {
    let ink = |x: usize| (0..h).any(|y| grey[y * w + x] < 128);
    let a = (0..w).find(|&x| ink(x)).unwrap_or(0);
    let b = (0..w).rev().find(|&x| ink(x)).map_or(a, |x| x + 1);
    (a, b)
}

/// Does this read look like a number (the HP, a counter, a timer, "Lv.60", "x21", "1P"): digits with separators and
/// at most a few of the letters those use? Such a read is kept as Windows OCR gave it, the fast reader.
pub fn number_like(s: &str) -> bool {
    let t = s.trim();
    let letters = t.chars().filter(|c| c.is_alphabetic()).count();
    !t.is_empty()
        && t.chars().any(|c| c.is_ascii_digit())
        && letters <= 3
        && t.chars().all(|c| c.is_ascii_digit() || c.is_whitespace() || ",.:/%+-×()[]'#".contains(c) || "xXLlvVPpOoSsIi".contains(c))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A white box with dark rectangles ("words") at (x0, y0, x1, y1).
    fn boxed(w: usize, h: usize, blocks: &[(usize, usize, usize, usize)]) -> Vec<u8> {
        let mut g = vec![255u8; w * h];
        for &(x0, y0, x1, y1) in blocks {
            for y in y0..y1 {
                for x in x0..x1 {
                    g[y * w + x] = 0;
                }
            }
        }
        g
    }

    #[test]
    fn one_line_is_one_piece() {
        let g = boxed(300, 60, &[(20, 20, 80, 40), (90, 20, 150, 40)]);
        let p = pieces(300, 60, &g);
        assert_eq!(p.len(), 1, "{p:?}");
        assert!(p[0].x0 <= 20 && p[0].x1 >= 150);
    }

    #[test]
    fn two_lines_and_marks() {
        // two lines of 20 px, a 4 px mark over the first (a Thai tone mark): two pieces, the mark with its line
        let g = boxed(300, 120, &[(20, 10, 40, 14), (20, 17, 120, 37), (20, 70, 140, 90)]);
        let p = pieces(300, 120, &g);
        assert_eq!(p.len(), 2, "{p:?}");
        assert!(p[0].y0 <= 10 && p[0].y1 >= 37 && p[1].y0 >= 40);
    }

    #[test]
    fn columns_then_lines() {
        // two cards side by side, each a label column and a value column of two lines
        let blocks = [
            (10, 10, 90, 30), (10, 50, 90, 70), (130, 10, 170, 30), (130, 50, 170, 70),
            (260, 10, 340, 30), (260, 50, 340, 70), (380, 10, 420, 30), (380, 50, 420, 70),
        ];
        let p = pieces(460, 90, &boxed(460, 90, &blocks));
        assert_eq!(p.len(), 8, "{p:?}");
        // the first card's labels first, top to bottom, then its values
        assert!(p[0].x0 < 20 && p[0].y0 < 15 && p[1].x0 < 20 && p[1].y0 > 40 && p[2].x0 > 100);
    }

    #[test]
    fn light_text_on_dark_is_cut_too() {
        let mut g = boxed(200, 50, &[(20, 15, 120, 35)]);
        g.iter_mut().for_each(|v| *v = 255 - *v);
        assert!(light_on_dark(&g));
        let p = pieces(200, 50, &g);
        assert_eq!(p.len(), 1);
        let (_, _, c) = cut(200, &g, &p[0], true);
        assert!(c.iter().any(|&v| v == 0) && c.iter().any(|&v| v == 255));
    }

    #[test]
    fn numbers() {
        for s in ["12643/12694", "x21", "Lv.60", "4:59", "1,359,195", "1P", "60 60 60"] {
            assert!(number_like(s), "{s}");
        }
        for s in ["", "Battle Data", "Lv.60 Sherro", "ab", "-"] {
            assert!(!number_like(s), "{s}");
        }
    }
}
