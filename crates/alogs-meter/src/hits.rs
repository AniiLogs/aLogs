//! "You're being attacked": while you're tabbed out, the HP number on your HP bar, read 4 times a second from a
//! strip of its own. Port of `hit_watch` and `hp_number` (aLogs B16 `bossbar/fights.py`). The overlay shows the alert
//! while `hit_at` is under 5 s old. The number alone isn't trusted: the text reader loses or swaps a digit now and then,
//! so the length of the bar itself has to agree with it (`bar_share`).

use crate::meter::{Frames, Meter};
use alogs_pil::Image;
use alogs_pyval::Value;
use alogs_reader::ocr::Reader;
use alogs_reader::prep;
use indexmap::IndexMap;
use regex::Regex;
use std::sync::LazyLock;

/// Your HP bar at the bottom middle with its number on it, in the 16:9 UI area.
pub const HP_BAR: (f64, f64, f64, f64) = (0.400, 0.915, 0.604, 0.9519);
pub const HIT_HOLD: i64 = 3;
pub const HIT_BIG: f64 = 0.02;
pub const HIT_AGAIN: f64 = 10.0;
pub const HIT_FLIP: f64 = 30.0;
/// How far the number (current / max) may be from the bar's length: in 24 pictures of the bar they were within 0.008.
pub const BAR_AGREES: f64 = 0.012;
/// From this length on the bar is full, whatever the number says (a full one measures 0.997 or 1).
pub const BAR_FULL: f64 = 0.996;

/// Where HP_BAR is in a window of `w` x `h`, as shares of it. The bar hangs at the bottom edge, in the middle, and is
/// sized by the width in a window taller than 16:9 (16:10, 4:3): it is lower there than the same share of the height.
pub fn hp_area(w: f64, h: f64) -> (f64, f64, f64, f64) {
    let u = w.min(h * 16.0 / 9.0);
    let ux = (w - u) / 2.0;
    // how much of the window's height is above the bottom 16:9 picture
    let over = if w * 9.0 < h * 16.0 { 1.0 - w * 9.0 / 16.0 / h } else { 0.0 };
    let y = |y: f64| y + (1.0 - y) * over;
    ((ux + u * HP_BAR.0) / w, y(HP_BAR.1), (ux + u * HP_BAR.2) / w, y(HP_BAR.3))
}

#[derive(Default)]
pub struct HitState {
    seen: Option<(i64, i64)>,
    pending: Option<(i64, i64)>,
    drop: Option<((i64, i64), i64, Image)>,
    read_at: f64,
    moves: Vec<(f64, i64, i64)>,
    drop_at: f64,
    strip_key: Option<(usize, usize, u64, Vec<u8>)>,
    strip_read: Option<(i64, i64)>,
    strip_bar: Option<(f64, f64)>,
    refused: Option<(i64, i64)>,
}

/// Your HP as the game writes it on the bar ("12643/12694") in a picture of HP_BAR: (current, max), or None.
pub fn hp_number(ocr: &dyn Reader, strip: &Image, u: f64) -> Option<(i64, i64)> {
    static HP_TEXT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(\d[\d ]*)\s*/\s*(\d[\d ]*)").unwrap());
    let (w, h) = (strip.width as f64, strip.height as f64);
    let mut crops = IndexMap::new();
    crops.insert("hp".to_string(), prep::prep_white(strip, (w * 0.30, h * 0.36, w * 0.70, h * 0.80), u / 2000.0, 4.0));
    let text = ocr.read(&crops, &IndexMap::new(), &IndexMap::new()).get("hp").cloned().unwrap_or_default().replace(['O', 'o'], "0");
    let c = HP_TEXT.captures(&text)?;
    Some((c[1].replace(' ', "").parse().ok()?, c[2].replace(' ', "").parse().ok()?))
}

/// How much of your HP bar is filled in a picture of HP_BAR, as the least and the most it can be (0 to 1): the same but
/// where the number covers the bar's end. None when the bar can't be told: a shield turns it pale blue, or something
/// bright shines through its empty part.
pub fn bar_share(strip: &Image) -> Option<(f64, f64)> {
    const N: usize = 372;
    const NUMBER: (f64, f64) = (0.345, 0.655);
    let (w, h) = (strip.width as f64, strip.height as f64);
    if strip.width < 100 || strip.height < 10 {
        return None;
    }
    // the bar bends: its middle runs from 66/81 of the picture's height at the ends up to 49/81 in the centre
    let lit = |x: f64, y: f64| {
        let p = strip.px((x as usize).min(strip.width - 1), (y as usize).min(strip.height - 1));
        let (top, low) = (p[0].max(p[1]).max(p[2]) as u32, p[0].min(p[1]).min(p[2]) as u32);
        top >= 170 && (top - low) * 100 >= 45 * top
    };
    let mut cols = Vec::with_capacity(N);
    for i in 0..N {
        let f = (i as f64 + 0.5) / N as f64;
        if NUMBER.0 < f && f < NUMBER.1 {
            continue;
        }
        let x = (12.5 + f * 744.0) / 784.0 * w;
        let y = (49.0 + 17.0 * (2.0 * f - 1.0).powi(2)) / 81.0 * h;
        let d = 5.0 / 81.0 * h;
        cols.push((i, [y - d, y, y + d].into_iter().filter(|&y| lit(x, y)).count() >= 2));
    }
    // the end that leaves the fewest columns wrong: unlit before it, lit after it
    let mut wrong = cols.iter().filter(|c| c.1).count();
    let mut best = (wrong, 0);
    for &(i, on) in &cols {
        if on { wrong -= 1 } else { wrong += 1 }
        if wrong < best.0 {
            best = (wrong, i + 1);
        }
    }
    if best.0 * 100 > cols.len() * 4 || best.1 == 0 {
        return None;
    }
    let end = best.1 as f64 / N as f64;
    // the last column before the number: the end is somewhere behind it
    let hidden = cols.iter().any(|c| c.0 == best.1) || best.1 == N;
    Some(if hidden { (end, end) } else { (end, NUMBER.1) })
}

fn th(n: i64) -> String {
    let s = n.abs().to_string();
    let mut o = String::new();
    for (i, ch) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 {
            o.push(',');
        }
        o.push(ch);
    }
    if n < 0 { format!("-{o}") } else { o }
}

impl Meter {
    /// While you're tabbed out: a lower HP read HIT_HOLD times in a row is a drop; a big one, or two within HIT_AGAIN
    /// seconds, shows the alert. A number flipping between two readings is a misread, never a hit.
    pub fn hit_watch(&mut self, frames: &mut dyn Frames, now: f64) {
        let fg = self.hwnd.is_some_and(|w| frames.is_foreground(w));
        if self.args.replay || self.args.no_overlay || self.hwnd.is_none() || fg || self.frame_size.1 == 0
            || matches!(self.args.cfg.get("overlay").get("attack_alert"), Value::Bool(false))
        {
            self.hit.seen = None;
            self.hit.pending = None;
            self.hit.drop = None;
            return;
        }
        if now - self.hit.read_at < 0.25 {
            return;
        }
        self.hit.read_at = now;
        let Some(ocr) = self.hp_ocr.as_deref() else { return };
        let (w, h) = (self.frame_size.0 as f64, self.frame_size.1 as f64);
        let u = w.min(h * 16.0 / 9.0);
        let area = hp_area(w, h);
        let Some(strip) = frames.hp_strip(self.hwnd.unwrap(), area) else { return };
        let key = (strip.width, strip.height, u.to_bits(), strip.data.clone());
        let (hp, bar) = if self.hit.strip_key.as_ref() == Some(&key) {
            (self.hit.strip_read, self.hit.strip_bar)
        } else {
            let hp = hp_number(ocr, &strip, u);
            self.hit.strip_key = Some(key);
            self.hit.strip_read = hp;
            self.hit.strip_bar = if hp.is_some() { bar_share(&strip) } else { None };
            (hp, self.hit.strip_bar)
        };
        let Some(hp) = hp.filter(|hp| hp.0 <= hp.1 && hp.1 > 0) else { return };
        let seen = self.hit.seen;
        let share = hp.0 as f64 / hp.1 as f64;
        let misread = match bar {
            Some((least, most)) => share < least - BAR_AGREES || share > most + BAR_AGREES,
            // the bar can't be told: a number a digit shorter, or very low, isn't trusted
            None => hp.0 * 10 < hp.1 || seen.is_some_and(|s| s.1 == hp.1 && hp.0.to_string().len() < s.0.to_string().len()),
        };
        if misread {
            self.hit.drop = None;
            self.hit.pending = None;
            if self.hit.refused != Some(hp) {
                self.hit.refused = Some(hp);
                let bar = bar.map_or("can't be told".to_string(), |b| format!("is {:.0}% full", b.0 * 100.0));
                log::info!(target: "meter", "tabbed out: HP read as {} of {}, a misread (the bar {bar})", th(hp.0), th(hp.1));
            }
            return;
        }
        if seen.is_none_or(|s| hp.1 != s.1 || hp.0 >= s.0) {
            self.hit.drop = None;
            if Some(hp) != self.hit.pending {
                self.hit.pending = Some(hp);
                return;
            }
            if let Some(s) = seen
                && hp != s
            {
                self.hit.moves.push((now, s.0, hp.0));
            }
            self.hit.seen = Some(hp);
            return;
        }
        if bar.is_some_and(|b| b.0 >= BAR_FULL) {
            self.hit.drop = None;
            return;
        }
        let seen = seen.unwrap();
        let n = match &self.hit.drop {
            Some((d, n, _)) if *d == hp => n + 1,
            _ => 1,
        };
        self.hit.drop = Some((hp, n, strip.clone()));
        if n < HIT_HOLD {
            return;
        }
        self.hit.drop = None;
        self.hit.seen = Some(hp);
        let mut moves: Vec<(f64, i64, i64)> = self.hit.moves.iter().copied().filter(|m| now - m.0 < HIT_FLIP).collect();
        let pair = |a: i64, b: i64| (a.min(b), a.max(b));
        let flip = moves.iter().any(|m| pair(m.1, m.2) == pair(seen.0, hp.0));
        let last = self.hit.drop_at;
        moves.push((now, seen.0, hp.0));
        self.hit.moves = moves;
        self.hit.drop_at = now;
        let share = (seen.0 - hp.0) as f64 / hp.1 as f64;
        if flip || (share < HIT_BIG && now - last > HIT_AGAIN) {
            log::info!(target: "meter", "tabbed out: HP {} -> {} of {} not taken for a hit ({})", th(seen.0), th(hp.0), th(hp.1),
                if flip { "it flips between these two (a misread)" } else { "a small drop on its own" });
            return;
        }
        if now - self.hit_at > 5.0 {
            log::info!(target: "meter", "tabbed out: HP {} -> {} of {} ({:.1}%), \"You're being attacked\" shown", th(seen.0), th(hp.0), th(hp.1), share * 100.0);
            let name = crate::results::local(now, "%Y%m%d_%H%M%S");
            crate::results::save_picture(&self.env.data, &strip, "hp_alerts", &name, 1920);
            let d = self.env.data.join("logs").join("hp_alerts");
            if let Ok(rd) = std::fs::read_dir(&d) {
                let mut names: Vec<_> = rd.flatten().map(|e| e.file_name()).collect();
                names.sort();
                let n = names.len();
                for old in names.into_iter().take(n.saturating_sub(10)) {
                    let _ = std::fs::remove_file(d.join(old));
                }
            }
        }
        self.hit_at = now;
    }
}
