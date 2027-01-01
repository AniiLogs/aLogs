//! Every name, title and beginning of a text of the Journey Journal in every language of the game, drawn with the game's own letters as
//! its pages write them, and read back. Needs the installed game: after a game update `cargo test --release -p alogs-meter --test
//! journal_words -- --ignored --nocapture`.

use alogs_gamedata::gamewords::LANGS;
use alogs_meter::journal::Tools;
use alogs_pil::{Filter, Image, Mode};
use alogs_reader::journal::{PARTS, Page, name_in, text_in, title_in};
use alogs_reader::names::NameReader;

type Rgb = [u8; 3];

/// Lines of text on the game's ground (which isn't even), as a window of this size shows them.
fn shown(lines: &[(String, f64)], size: (usize, usize), ink: Rgb, ground: Rgb, k: f64, r: &NameReader) -> Image {
    let (w, h) = size;
    let mut im = Image::new(Mode::Rgb, w, h, &ground);
    for y in 0..h {
        for x in 0..w {
            let by = ((x / 9 + y / 7) % 2) as i32 * 5 - (x * 26 / w) as i32 + ((x * 7919 + y * 104_729) % 7) as i32;
            for c in 0..3 {
                im.data[(y * w + x) * 3 + c] = (i32::from(ground[c]) + by).clamp(0, 255) as u8;
            }
        }
    }
    // (its first letter begins here in the game, and its first line stands on this)
    let left = if h == 103 { 17 } else { 5 };
    let mut line = match h {
        103 => lines[0].1 * 1.035,
        96 => 18.0 + lines[0].1 * 0.74,
        _ => 15.0 + lines[0].1 * 0.74,
    };
    for (text, px) in lines {
        let (field, base) = r.font.field(text, *px);
        let first = (0..field.width).find(|x| (0..field.height).any(|y| field.data[y * field.width + x] > 120)).unwrap_or(0);
        for y in 0..field.height {
            for x in first.saturating_sub(2)..field.width {
                let (tx, ty) = (x + left - first, (line - base + y as f64).round() as i64);
                if tx >= w || ty < 0 || ty as usize >= h {
                    continue;
                }
                let a = ((f64::from(field.data[y * field.width + x]) - 104.0) / 48.0).clamp(0.0, 1.0);
                for c in 0..3 {
                    let p = &mut im.data[(ty as usize * w + tx) * 3 + c];
                    *p = (f64::from(*p) * (1.0 - a) + f64::from(ink[c]) * a).round() as u8;
                }
            }
        }
        line += px * if h == 103 { 1.2 } else { 1.44 };
    }
    if k >= 1.0 {
        return im;
    }
    im.resize((w as f64 * k).round() as usize, (h as f64 * k).round() as usize, Some(Filter::Box)).resize(w, h, Some(Filter::Bicubic))
}

/// Broken where a line would get wider than this.
fn broken(text: &str, px: f64, wide: f64, r: &NameReader) -> Vec<String> {
    let spaced = text.contains(' ');
    let signs: Vec<char> = text.chars().collect();
    let (mut out, mut from, mut last) = (vec![], 0, None);
    let mut i = 0;
    while i < signs.len() {
        if signs[i].is_whitespace() || (!spaced && i > from) {
            last = Some(i);
        }
        if r.font.width(&signs[from..=i].iter().collect::<String>(), px) > wide
            && let Some(at) = last.take().filter(|a| *a > from)
        {
            out.push(signs[from..at].iter().collect::<String>().trim().to_string());
            (from, i) = (at, at);
        }
        i += 1;
    }
    out.push(signs[from..].iter().collect::<String>().trim().to_string());
    out
}

/// A name in its box: as large as it goes in one line, or smaller in two.
fn name_lines(name: &str, r: &NameReader) -> Vec<(String, f64)> {
    const BOX: f64 = 835.0;
    let one = BOX / r.font.width(name, 1.0);
    if one >= 40.8 {
        return vec![(name.into(), one.min(51.2))];
    }
    let px = (0..20).map(|i| 40.8 - f64::from(i) * 0.5).find(|px| broken(name, *px, BOX, r).len() <= 2).unwrap_or(32.0);
    broken(name, px, BOX, r).into_iter().map(|l| (l, px)).collect()
}

#[test]
#[ignore = "needs the installed game"]
fn every_word_of_the_journal_in_every_language() {
    let log = std::path::PathBuf::from(std::env::var("USERPROFILE").unwrap()).join("AppData/LocalLow/Aniimo/Aniimo/Player.log");
    let pm = alogs_gamedata::gamedata::find_game_data(Some(&log)).expect("the game");
    let fonts = std::env::temp_dir().join("alogs-journal-fonts");
    std::fs::create_dir_all(&fonts).unwrap();
    let only = std::env::var("LANGS_ONLY").ok();
    let (mut wrong, mut blank) = (vec![], 0);
    let langs: Vec<&str> = LANGS.iter().map(|l| l.code).filter(|c| only.as_ref().is_none_or(|o| o.split(',').any(|o| o == *c))).collect();
    std::thread::scope(|s| {
        let (pm, log, fonts) = (&pm, &log, &fonts);
        // (the fonts once, before all want them)
        Tools::load(pm, "ja_JP", fonts, log).unwrap();
        let jobs: Vec<_> = langs.iter().map(|code| s.spawn(move || one_language(pm, code, fonts, log))).collect();
        for j in jobs {
            let (w, b) = j.join().unwrap();
            wrong.extend(w);
            blank += b;
        }
    });
    assert!(wrong.is_empty(), "{wrong:#?}");
    println!("nothing wrong, {blank} blank");
}

fn one_language(pm: &std::path::Path, code: &str, fonts: &std::path::Path, log: &std::path::Path) -> (Vec<String>, usize) {
    let t = Tools::load(pm, code, fonts, log).unwrap();
    let (r, j) = (&t.letters, &t.words.journal);
    let (mut wrong, mut blank, mut seen) = (vec![], vec![], [0; 3]);
    for k in [1.0, 2.0 / 3.0, 0.5, 1.0 / 3.0] {
        let mut say = |what: usize, got: Option<String>, want: &str| {
            seen[what] += 1;
            match got {
                Some(g) if g != want => wrong.push(format!("{code} {k:.2}: {want} read as {g}")),
                None => blank.push(format!("{k:.2} {want}")),
                _ => {}
            }
        };
        for part in 0..PARTS {
            for (i, e) in j.parts[part].iter().enumerate() {
                let chosen = i % 4 == 0;
                let (ink, ground) = if chosen { ([255, 255, 255], [60, 60, 84]) } else { ([94, 99, 112], [[218, 228, 240], [193, 206, 209], [186, 198, 197]][i % 3]) };
                let row = shown(&name_lines(&e.name, r), (if chosen { 853 } else { 862 }, 103), ink, ground, k, r);
                say(0, name_in(&row, chosen, part, &t.words, r).map(|i| j.parts[part][i].name.clone()), &e.name);
                if e.pages.len() < 2 {
                    continue;
                }
                let name = |id: i64| format!("{} {}", e.name, 1 + e.pages.iter().position(|p| p.id == id).unwrap());
                let same = |a: &Page, b: &Page| a.title.trim() == b.title.trim();
                let by_title = e.pages.iter().enumerate().all(|(i, a)| e.pages[..i].iter().all(|b| !same(a, b)));
                for p in &e.pages {
                    if by_title {
                        let px = (2260.0 / r.font.width(p.title.trim(), 1.0)).min(64.0);
                        let title = shown(&[(p.title.trim().into(), px)], (2360, 96), [64, 64, 80], [177, 199, 230], k, r);
                        say(1, title_in(&title, &e.pages, r).map(name), &name(p.id));
                    } else {
                        let lines: Vec<(String, f64)> = p.text.lines().map(str::trim).filter(|l| !l.is_empty()).flat_map(|l| broken(l, 48.0, 2380.0, r)).map(|l| (l, 48.0)).take(3).collect();
                        let text = shown(&lines, (2400, 220), [94, 99, 112], [162, 188, 224], k, r);
                        say(2, text_in(&text, &e.pages, r).map(name), &name(p.id));
                    }
                }
            }
        }
    }
    println!("{code}: {} names, {} titles, {} texts read, {} wrong, {} blank {:?}", seen[0], seen[1], seen[2], wrong.len(), blank.len(), blank.iter().take(6).collect::<Vec<_>>());
    (wrong, blank.len())
}
