//! Drawing a short label in a TrueType font (the label `prep_labelled` prints before a lone number for OCR, and the
//! meter's overlay text when the game's font isn't there or lacks a letter).
//!
//! Known difference: Pillow draws with FreeType; this uses ab_glyph, so the label's pixels differ slightly. Only
//! Windows OCR reads them (the label is dropped from the read, `after_label`).
//!
//! A letter the font doesn't have (Chinese, Japanese, Korean or Thai in Segoe UI) is drawn in Windows' own font for
//! that language's script, picked with [`use_script_of`] (aLogs' language, docs/languages.md); a font that has every
//! letter draws exactly as before. ab_glyph doesn't shape text: Thai's stacked marks sit where the font puts them.

use ab_glyph::{Font as _, FontVec, GlyphId, PxScale, ScaleFont};
use alogs_pil::Image;
use std::collections::HashMap;
use std::sync::{Mutex, RwLock};

pub struct Font {
    font: FontVec,
}

/// The font for the letters the main one lacks (None: none, as before).
static FALLBACK: RwLock<Option<&'static Font>> = RwLock::new(None);

/// Windows' fonts for a language's script, best first (fonts it always has, or the language's own when installed).
fn script_fonts(lang: &str) -> &'static [&'static str] {
    match lang {
        "zh-CN" => &["msyh.ttc", "simsun.ttc"],
        "zh-TW" => &["msjh.ttc", "mingliu.ttc"],
        "ja" => &["YuGothM.ttc", "meiryo.ttc", "msgothic.ttc"],
        "ko" => &["malgun.ttf", "gulim.ttc"],
        "th-TH" => &["LeelawUI.ttf", "leelawad.ttf", "tahoma.ttf"],
        _ => &[],
    }
}

/// Draws letters Segoe UI lacks in Windows' font for a language's script ("zh-CN", "ja", "ko", "th-TH"; the
/// website's codes). Loaded once per language, when first asked for; other languages need none.
pub fn use_script_of(lang: &str) {
    static LOADED: Mutex<Option<HashMap<String, Option<&'static Font>>>> = Mutex::new(None);
    let mut loaded = LOADED.lock().unwrap();
    let map = loaded.get_or_insert_with(HashMap::new);
    let font = *map.entry(lang.to_string()).or_insert_with(|| {
        let dir = std::env::var_os("WINDIR").map_or_else(|| std::path::PathBuf::from(r"C:\Windows"), std::path::PathBuf::from).join("Fonts");
        script_fonts(lang).iter().find_map(|name| {
            let data = std::fs::read(dir.join(name)).ok()?;
            let font = FontVec::try_from_vec_and_index(data, 0).ok()?;
            Some(&*Box::leak(Box::new(Font { font })))
        })
    });
    *FALLBACK.write().unwrap() = font;
}

impl Font {
    pub fn load(path: &std::path::Path) -> Option<Font> {
        let data = std::fs::read(path).ok()?;
        Some(Font { font: FontVec::try_from_vec(data).ok()? })
    }

    /// `ImageFont.truetype('arialbd.ttf')`: Windows' Arial Bold.
    pub fn arial_bold() -> Option<Font> {
        let dir = std::env::var_os("WINDIR").map_or_else(|| std::path::PathBuf::from(r"C:\Windows"), std::path::PathBuf::from);
        Font::load(&dir.join("Fonts").join("arialbd.ttf"))
    }

    /// The font that draws a letter and its glyph: this one, or the script's when this one lacks it.
    fn pick(&self, c: char) -> (&FontVec, GlyphId) {
        let id = self.font.glyph_id(c);
        if id.0 == 0 && !c.is_whitespace()
            && let Some(f) = *FALLBACK.read().unwrap()
        {
            let other = f.font.glyph_id(c);
            if other.0 != 0 {
                return (&f.font, other);
            }
        }
        (&self.font, id)
    }

    /// `font.getlength(text)` at `px` pixels.
    pub fn length(&self, text: &str, px: f32) -> f32 {
        let mut w = 0.0;
        let mut prev: Option<(*const FontVec, GlyphId)> = None;
        for c in text.chars() {
            let (font, id) = self.pick(c);
            let f = font.as_scaled(PxScale::from(px));
            if let Some((pf, p)) = prev
                && std::ptr::eq(pf, font)
            {
                w += f.kern(p, id);
            }
            w += f.h_advance(id);
            prev = Some((font, id));
        }
        w
    }

    /// `ImageDraw.text((x, y), text, fill=ink)` on an L image: (x, y) is the top left of the text's line box.
    pub fn draw(&self, im: &mut Image, x: f32, y: f32, text: &str, px: f32, ink: u8) {
        let mut pen = x;
        let base = y + self.font.as_scaled(PxScale::from(px)).ascent();
        let mut prev: Option<(*const FontVec, GlyphId)> = None;
        for c in text.chars() {
            let (font, id) = self.pick(c);
            let f = font.as_scaled(PxScale::from(px));
            if let Some((pf, p)) = prev
                && std::ptr::eq(pf, font)
            {
                pen += f.kern(p, id);
            }
            let g = id.with_scale_and_position(PxScale::from(px), ab_glyph::point(pen, base));
            if let Some(o) = font.outline_glyph(g) {
                let bb = o.px_bounds();
                o.draw(|gx, gy, cov| {
                    let (xx, yy) = (bb.min.x as i64 + i64::from(gx), bb.min.y as i64 + i64::from(gy));
                    if xx >= 0 && yy >= 0 && (xx as usize) < im.width && (yy as usize) < im.height && cov > 0.0 {
                        let p = im.px_mut(xx as usize, yy as usize);
                        let a = cov.min(1.0);
                        p[0] = (f32::from(p[0]) * (1.0 - a) + f32::from(ink) * a).round() as u8;
                    }
                });
            }
            pen += f.h_advance(id);
            prev = Some((font, id));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Letters Segoe UI lacks come from the language's font once it is picked; Latin text measures as before.
    /// (Skips itself on a PC without these Windows fonts.)
    #[test]
    fn script_letters_come_from_the_languages_font() {
        let dir = std::path::PathBuf::from(std::env::var("WINDIR").unwrap_or_else(|_| r"C:\Windows".into())).join("Fonts");
        let Some(segoe) = Font::load(&dir.join("segoeui.ttf")) else { return };
        if !dir.join("malgun.ttf").exists() {
            return;
        }
        let latin = segoe.length("Team DPS", 16.0);
        use_script_of("ko");
        assert_eq!(segoe.length("Team DPS", 16.0), latin, "a font with every letter draws as before");
        let mut im = Image::new(alogs_pil::Mode::L, 120, 30, &[0]);
        segoe.draw(&mut im, 2.0, 2.0, "팀 피해", 16.0, 255);
        assert!(im.data.iter().any(|&v| v > 128), "Korean drawn");
        assert!(segoe.length("팀 피해", 16.0) > 20.0);
        use_script_of("en");
    }
}
