//! The game's screens in other languages read end to end: the game's own wordings drawn in Windows' fonts for each
//! script, read by the real OCR helper (app/ocr-helper, built with `cargo build --release` there; the test skips
//! without it) as on a PC with no Windows OCR for the game's language (only English: ALOGS_OCR_TEST_LANGS), so aLogs'
//! own models read the screens, then put back into English and handed to the meter's readers. Also how long a whole
//! screen read takes that way.
//!
//! Windows' fonts stand in for the game's (the game's are in its bundles); Thai is drawn without shaping (marks over
//! and under letters where the font puts them), so this is harder than the game's own text, if anything.

use alogs_gamedata::gamewords::{self as gw, Canon, Words, shipped_words};
use alogs_meter::results_parse as rp;
use alogs_meter::screens::screen_spotted;
use alogs_pil::{Image, Mode};
use alogs_reader::ocr::{Ocr, Reader};
use alogs_reader::text::Font;
use indexmap::IndexMap;
use std::path::PathBuf;
use std::time::Instant;

fn helper() -> Option<PathBuf> {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../app/ocr-helper/target/release/ocr-helper.exe");
    p.exists().then_some(p)
}

fn font(file: &str) -> Option<Font> {
    let dir = std::env::var_os("WINDIR").map_or_else(|| PathBuf::from(r"C:\Windows"), PathBuf::from);
    Font::load(&dir.join("Fonts").join(file))
}

/// Lines drawn dark on white, as the meter's prepared boxes are: (x, y, text) at `px`.
fn drawn(f: &Font, w: usize, h: usize, px: f32, texts: &[(f32, f32, String)]) -> Image {
    let mut im = Image::new(Mode::L, w, h, &[255]);
    for (x, y, t) in texts {
        f.draw(&mut im, *x, *y, t, px, 0);
    }
    im
}

fn first(w: &Words, en: &str, value: &str) -> String {
    let v = w.iter().find(|p| p.0 == en).and_then(|p| p.1.first()).unwrap_or_else(|| panic!("no wording of {en:?}"));
    v.replace("{0}", value).replace("%s", value).replace("%d", value)
}

#[test]
fn screens_read_by_alogs_own_models() {
    let Some(exe) = helper() else {
        eprintln!("skipped: no app/ocr-helper/target/release/ocr-helper.exe (cargo build --release in app/ocr-helper)");
        return;
    };
    // a PC whose only Windows OCR is English: every other language read by the models
    // SAFETY: the one test of this binary; nothing else reads the environment while it is set (the helper, a child
    // process, gets it)
    unsafe { std::env::set_var("ALOGS_OCR_TEST_LANGS", "en-US") };
    let cases = [("ja_JP", "YuGothM.ttc"), ("zh_CN", "msyh.ttc"), ("zh_TW", "msjh.ttc"), ("ko_KR", "malgun.ttf"), ("ru_RU", "arial.ttf"), ("th_TH", "LeelawUI.ttf")];
    let table = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("res").join("game_words.json");
    let mut bad = vec![];
    let mut report = vec![];
    for (code, file) in cases {
        let Some(f) = font(file) else {
            eprintln!("{code}: no {file}, skipped");
            continue;
        };
        let words = shipped_words(&table, code).unwrap();
        gw::set_active(Canon::new(code, &words).map(std::sync::Arc::new));
        alogs_reader::ocr::set_language(Some(gw::ocr_language(code)));
        let ocr = Ocr::new(&exe).unwrap();
        let engine = ocr.engine().unwrap_or_default();
        if !engine.starts_with("model:") {
            bad.push(format!("{code}: helper reads with {engine:?}, not a model"));
            continue;
        }
        // a whole screen read: the 18 boxes of screens.rs, these with text, the rest blank
        let px = 56.0;
        let line = |t: String| drawn(&f, 1400, 100, px, &[(30.0, 15.0, t)]);
        let mut crops: IndexMap<String, Image> = IndexMap::new();
        crops.insert("h".into(), line(first(&words, "Battle Data", "")));
        crops.insert("lbl".into(), drawn(&f, 1800, 100, px, &[(30.0, 15.0, first(&words, "Challenge Score", "")), (1000.0, 15.0, first(&words, "Challenge Completion Time", ""))]));
        crops.insert("cs".into(), line(first(&words, "Challenge Stats", "")));
        crops.insert("cc".into(), line(first(&words, "Catch Countdown", "")));
        crops.insert("et".into(), line(first(&words, "Tap anywhere to continue", "")));
        crops.insert("sv".into(), line(first(&words, "Battle time {0}", "00:05:25")));
        crops.insert("bar".into(), line(format!("{} {}", first(&words, "Lv. {0}", "60"), first(&words, "Young Omega Sherro", ""))));
        crops.insert("hp".into(), line("12643/12694".into()));
        // Battle Data: two cards, each labels then values
        let labels = ["Average DPS", "BREAK Value", "Damage Taken", "Heal Amount"].map(|l| first(&words, l, ""));
        let mut texts = vec![];
        for (card, vals) in [(0.0f32, ["1,359,195", "67,800", "90", "1"]), (1300.0, ["2,000", "3", "4", "5"])] {
            for (i, l) in labels.iter().enumerate() {
                texts.push((card + 20.0, 20.0 + i as f32 * 90.0, l.clone()));
                texts.push((card + 800.0, 20.0 + i as f32 * 90.0, vals[i].to_string()));
            }
        }
        crops.insert("d".into(), drawn(&f, 2600, 400, px, &texts));
        for k in ["me", "uid", "eh", "pl", "pe", "pc", "pb", "ep", "es", "td"] {
            crops.insert(k.into(), Image::new(Mode::L, 400, 80, &[255]));
        }
        let (none, raws): (IndexMap<String, usize>, IndexMap<String, Image>) = (IndexMap::new(), IndexMap::new());
        let t0 = Instant::now();
        let got = ocr.read(&crops, &none, &raws);
        let cold = t0.elapsed().as_secs_f64();
        let t1 = Instant::now();
        let _ = ocr.read(&crops, &none, &raws);
        let warm = t1.elapsed().as_secs_f64();
        // another screen of the same boxes, new text: the model loaded, nothing cached (a screen as it comes up)
        let mut other = crops.clone();
        for (k, en) in [("h", "Rank Info"), ("cs", "Training Details"), ("cc", "Profile"), ("et", "Adventure Successful"), ("sv", "Holo-Battle Interlink")] {
            other.insert(k.into(), line(first(&words, en, "")));
        }
        other.insert("d".into(), drawn(&f, 2600, 400, px, &texts.iter().map(|(x, y, t)| (*x, *y + 3.0, t.clone())).collect::<Vec<_>>()));
        let t2 = Instant::now();
        let _ = ocr.read(&other, &none, &raws);
        let fresh = t2.elapsed().as_secs_f64();
        report.push(format!("{code} ({engine}): whole screen read {:.2} s first (models loading), {:.2} s for a new screen, {:.3} s for the same again (cached lines)", cold, fresh, warm));
        let g = |k: &str| got.get(k).cloned().unwrap_or_default();
        let spot = |k: &str| screen_spotted(&[(k.to_string(), g(k))].into_iter().collect());
        for (k, want) in [("h", "Battle Data"), ("lbl", "result"), ("cs", "challenge"), ("cc", "Catch Countdown"), ("et", "Egg Heist"), ("sv", "Holo-Battle Sim result")] {
            if spot(k) != Some(want) {
                bad.push(format!("{code} {k}: read {:?}, spotted {:?}, not {want}", g(k), spot(k)));
            }
        }
        let (level, name) = alogs_reader::parse::parse_title(Some(&g("bar")));
        if level != Some(60) || name != "Young Omega Sherro" {
            bad.push(format!("{code} boss title: read {:?} -> {level:?} {name:?}", g("bar")));
        }
        if g("hp").replace(' ', "") != "12643/12694" {
            bad.push(format!("{code} HP: read {:?}", g("hp")));
        }
        let cards = rp::parse_battle_data(Some(&g("d")));
        let dps: Vec<Option<i64>> = cards.iter().map(|c| c.get("avg_dps").as_i64()).collect();
        if dps != [Some(1_359_195), Some(2_000)] {
            bad.push(format!("{code} Battle Data: read {:?} -> {dps:?}", g("d")));
        }
    }
    gw::set_active(None);
    for r in &report {
        eprintln!("{r}");
    }
    assert!(bad.is_empty(), "{} misses:\n{}", bad.len(), bad.join("\n"));
}
