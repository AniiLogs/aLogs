//! Your title, avatar frame and shown badges on the Profile: when they count, and the title's line in all 13 languages.

use alogs_gamedata::gamedata::find_game_data;
use alogs_gamedata::gamewords::{GameText, LANGS, ocr_language, xdf_of};
use alogs_gamedata::titles::{Titles, width};
use alogs_meter::profile_marks::{State, title, title_line};
use alogs_pil::draw::rectangle;
use alogs_pil::ops::gaussian_blur;
use alogs_pil::{Image, Mode};
use alogs_pyval::Value;
use alogs_reader::ocr::Ocr;
use alogs_reader::profile_marks::Marks;
use alogs_reader::text::Font;
use indexmap::IndexMap;
use std::path::{Path, PathBuf};

fn look(v: &[(&'static str, i64)]) -> IndexMap<&'static str, Value> {
    v.iter().map(|(k, v)| (*k, Value::Int(*v))).collect()
}

#[test]
fn a_mark_counts_at_the_second_look_and_goes_once() {
    let mut s = State::default();
    assert!(s.agreed("1", look(&[("headFrame", 14)])).is_empty(), "one look isn't enough");
    let got = s.agreed("1", look(&[("headFrame", 14), ("titles", 3)]));
    assert_eq!(got.keys().copied().collect::<Vec<_>>(), ["headFrame"]);
    assert!(s.news(&got));
    s.sent(&got);
    // a look that misses one takes nothing back, and one that comes later goes by itself
    let got = s.agreed("1", look(&[("titles", 3)]));
    assert_eq!(got.keys().copied().collect::<Vec<_>>(), ["titles"]);
    assert!(s.news(&got));
    s.sent(&got);
    s.agreed("1", look(&[("headFrame", 14)]));
    let got = s.agreed("1", look(&[("headFrame", 14)]));
    assert!(!s.news(&got), "sent already");
    assert!(s.agreed("1", look(&[("headFrame", 2)])).is_empty(), "another frame has to be seen twice too");
    assert!(s.agreed("2", look(&[("headFrame", 2)])).is_empty(), "another UID begins anew");
}

/// The card's top at a height `h`: a name above the title and a signature below it, as the game lays them out.
fn card(h: f64, f: Option<&Font>, size: f64, title: &str) -> Image {
    let k = h * 16.0 / 9.0 / 4800.0;
    let mut im = Image::new(Mode::L, (1300.0 * k) as usize, (760.0 * k) as usize, &[140]);
    rectangle(&mut im, (160.0 * k, 285.0 * k, 1310.0 * k, 576.0 * k), &[238]);
    if let Some(f) = f {
        // a line `px` high is drawn from its top; its capitals' middle is a little below its own
        let mut line = |text: &str, middle: f64, px: f64| f.draw(&mut im, (440.0 * k) as f32, ((middle - px * 0.55) * k) as f32, text, (px * k) as f32, 63);
        line("Kahra", 457.0, 64.0 * size);
        line(title, 523.0, 60.0 * size);
    }
    gaussian_blur(&im.convert(Mode::Rgb), 0.3 * h / 1080.0)
}

#[test]
fn a_blank_line_is_no_title_and_a_dark_screen_is_no_line() {
    for h in [1080.0, 1440.0, 2160.0] {
        let u = h * 16.0 / 9.0;
        assert!(matches!(title_line(&card(h, None, 1.0, ""), u, 0.0), Some(None)), "{h}");
        if let Some(f) = Font::arial_bold() {
            assert!(matches!(title_line(&card(h, Some(&f), 1.15, "Gale-Chasing Angel"), u, 0.0), Some(Some(_))), "{h}");
            assert!(matches!(title_line(&card(h, Some(&f), 1.15, ""), u, 0.0), Some(None)), "{h}: the name alone");
        }
        assert!(title_line(&Image::new(Mode::Rgb, u as usize, h as usize, &[90, 80, 120]), u, 0.0).is_none(), "{h}");
    }
}

/// Every title of the installed game, drawn in Windows' fonts and read by the real OCR helper, in each language. By hand:
/// ALOGS_PROFILE_CACHE=<an icon cache read from the game>. Nothing may be wrong; of a title with a friend's name only the second half counts.
#[test]
#[ignore = "needs the game and the OCR helper"]
fn titles_from_the_game_in_every_language() {
    let Some(cache) = std::env::var_os("ALOGS_PROFILE_CACHE") else { return };
    let exe = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../app/ocr-helper/target/release/ocr-helper.exe");
    let rows = Marks::open(Path::new(&cache)).unwrap().titles;
    let xdf = xdf_of(&find_game_data(None).unwrap()).unwrap();
    // SAFETY: the one test of a run by hand that starts a helper; nothing else reads the environment meanwhile
    unsafe { std::env::set_var("ALOGS_OCR_TEST_LANGS", "en-US") };
    let fonts = PathBuf::from(r"C:\Windows\Fonts");
    let mut wrong = vec![];
    let only = std::env::var("ALOGS_PROFILE_LANG").unwrap_or_default();
    for l in LANGS.iter().filter(|l| only.is_empty() || l.code == only) {
        let file = match l.code {
            "ja_JP" => "YuGothM.ttc",
            "zh_CN" => "msyh.ttc",
            "zh_TW" => "msjh.ttc",
            "ko_KR" => "malgun.ttf",
            "th_TH" => "LeelawUI.ttf",
            _ => "segoeui.ttf",
        };
        // (a font's size here is its whole line's height, the game's that of a letter's square)
        let size = if l.code == "ja_JP" { 1.15 } else { 1.33 };
        let Some(f) = Font::load(&fonts.join(file)) else { continue };
        let text = GameText::from_xdf(&xdf, l.code).unwrap();
        let t = Titles::new(&rows, &text, l.code);
        alogs_reader::ocr::set_language(Some(ocr_language(l.code)));
        let ocr = Ocr::new(&exe).unwrap();
        let (mut right, mut out, mut friends, mut one, mut looks) = (0, 0, [0, 0], 0, vec![]);
        let all = t.shown();
        // every title of one part, and some of two
        let some = all.iter().enumerate().filter(|(i, (_, ids))| ids.len() < 2 || i % 37 == 0).map(|(_, x)| x.clone());
        let some: Vec<_> = some.collect();
        let own = some.len();
        let friend = ["Mirabel", "Kyhra 7", "xXStormXx"].into_iter().enumerate().flat_map(|(n, name)| t.friends(name).into_iter().skip(n).step_by(9));
        for (i, (shown, ids)) in some.into_iter().chain(friend).enumerate() {
            let h = [1080.0, 1440.0, 2160.0][i % 3];
            let Some(Some(line)) = title_line(&card(h, Some(&f), size, &shown), h * 16.0 / 9.0, 0.0) else {
                out += 1;
                continue;
            };
            looks.push(line.long / width(&shown));
            match title(&ocr, &t, &line) {
                None if i >= own => friends[1] += 1,
                None => {
                    out += 1;
                    one += usize::from(ids.len() == 1);
                    if out <= 6 {
                        println!("  {} left out: {shown:?}", l.code);
                    }
                }
                Some(g) if g == ids && i >= own => friends[0] += 1,
                Some(g) if g == ids => right += 1,
                Some(g) => wrong.push(format!("{}: {shown:?} as {g:?}, not {ids:?}", l.code)),
            }
        }
        looks.sort_by(f64::total_cmp);
        println!("  length seen / reckoned: {:.2} to {:.2}, middle {:.2}", looks[0], looks[looks.len() - 1], looks[looks.len() / 2]);
        println!("{} ({} texts): {right} right, {out} left out ({one} of one part), with a friend's name: {} right, {} left out", l.code, t.len(), friends[0], friends[1]);
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}
