//! The held item's name on the Aniimo page is told by drawing every item's name in the game's font (aniimo_page.rs
//! `named`): the right one fits far better than the others, whatever size the line has. Made-up names, the synthetic font.

use alogs_pil::{Filter, Image, Mode};
use alogs_reader::aniimo_page::{NAME_AHEAD, NAME_FITS, named};
use alogs_reader::gamefont::{FONT_NAME, GameFont};
use alogs_reader::names::NameReader;
use std::collections::HashMap;
use std::path::PathBuf;

const NAMES: [(&str, &str); 6] = [("a", "Quiet Lantern"), ("b", "Quiet Lanterns"), ("c", "Marble Whistle"), ("d", "Marbled Thistle"), ("e", "Tin Crown"), ("f", "Song of the Long River")];

/// The line's mask as the page shows it: the text at some size with some room around it.
fn line(r: &NameReader, text: &str, px: f64) -> Image {
    let drawn = r.font.field(text, px).0.point(|v| if v > 128 { 255.0 } else { 0.0 });
    let mut out = Image::new(Mode::L, drawn.width + 40, drawn.height + 12, &[0]);
    out.paste(&drawn, 25, 7);
    out
}

#[test]
fn an_items_name_is_told_at_every_size_and_nothing_else_is_taken_for_one() {
    let r = NameReader::new(GameFont::open(&PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/data/font"), FONT_NAME).expect("the synthetic font"));
    let names: HashMap<String, String> = NAMES.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect();
    let sure = |im: &Image| named(im, names.iter(), &r).filter(|n| n.0 >= NAME_FITS && n.1 >= NAME_AHEAD).map(|n| n.2);
    for px in [18.0, 24.0, 32.0, 54.0] {
        for (icon, name) in [NAMES[2], NAMES[3], NAMES[4], NAMES[5]] {
            assert_eq!(sure(&line(&r, name, px)), Some(icon), "{name} at {px}");
        }
        for other in ["Quiet", "Silver Teapot", "Tin", "of the Long"] {
            assert_eq!(sure(&line(&r, other, px)), None, "{other} at {px}");
        }
        // two that differ by one letter: never the wrong one
        for (icon, name) in [NAMES[0], NAMES[1]] {
            assert!(sure(&line(&r, name, px)).is_none_or(|n| n == icon), "{name} at {px}");
        }
    }
    let big = line(&r, "Marble Whistle", 48.0);
    let small = big.resize(big.width * 30 / big.height, 30, Some(Filter::Bilinear));
    assert_eq!(sure(&small), Some("c"), "a line made smaller");
    assert_eq!(sure(&big.resize(big.width / 2, big.height, Some(Filter::Bilinear))), None, "a line squeezed out of shape");
}
