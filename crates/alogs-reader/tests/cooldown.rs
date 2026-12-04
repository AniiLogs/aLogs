//! The cooldown number in a skill's circle, on made-up pictures (real ones: skill_icons.rs).

use alogs_pil::{Image, Mode, draw};
use alogs_reader::{cooldown::Digits, text::Font};

fn font() -> Font {
    let dir = std::path::PathBuf::from(std::env::var_os("WINDIR").unwrap_or(r"C:\Windows".into())).join("Fonts");
    Font::load(&dir.join("segoeuib.ttf")).unwrap()
}

/// A bold Windows font in place of the game's.
fn digits() -> Digits {
    let f = font();
    Digits::from_pictures(|ch| {
        let mut g = Image::new(Mode::L, 90, 110, &[0]);
        f.draw(&mut g, 15.0, 5.0, &ch.to_string(), 60.0, 255);
        // (as coarse as the number on screen)
        let b = g.getbbox()?;
        let d = g.crop_i(b.0 as i64, b.1 as i64, b.2 as i64, b.3 as i64);
        Some(d.resize(d.width * 17 / d.height, 17, Some(alogs_pil::Filter::Bilinear)))
    })
    .unwrap()
}

/// A dimmed circle (radius 50) with `text` in its middle, as tall as the game's.
fn circle(text: &str) -> Image {
    let mut l = Image::new(Mode::L, 120, 120, &[60]);
    let font = font();
    if !text.is_empty() {
        // the digits alone, scaled to a digit height of 17 of the reader's 40 rows (a 40 px tall middle part)
        let mut g = Image::new(Mode::L, 200, 110, &[60]);
        font.draw(&mut g, 10.0, 5.0, text, 60.0, 255);
        let b = g.point(|v| if v > 61 { f64::from(v) } else { 0.0 }).getbbox().unwrap();
        let (w, h) = ((b.2 - b.0) as usize, (b.3 - b.1) as usize);
        let d = g.crop_i(b.0 as i64, b.1 as i64, b.2 as i64, b.3 as i64).resize(w * 17 / h, 17, Some(alogs_pil::resample::Filter::Bilinear));
        l.paste(&d, 60 - (d.width / 2) as i64, 60 - 8);
    }
    l.convert(Mode::Rgb)
}

#[test]
fn reads_the_seconds_and_nothing_else() {
    let d = digits();
    for n in 1..=30 {
        assert_eq!(d.seconds(&circle(&n.to_string()), 60.0, 60.0, 50.0), Some(f64::from(n)), "{n}");
    }
    assert_eq!(d.seconds(&circle(""), 60.0, 60.0, 50.0), None);
    // a ready skill's icon: strokes far larger than a digit
    let mut icon = circle("");
    draw::rectangle(&mut icon, (35.0, 45.0, 85.0, 75.0), &[255, 255, 255]);
    assert_eq!(d.seconds(&icon, 60.0, 60.0, 50.0), None);
    // off the picture's edge
    assert_eq!(d.seconds(&circle("5"), 5.0, 60.0, 50.0), None);
}
