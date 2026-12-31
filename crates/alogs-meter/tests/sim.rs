//! Holo-Battle Sim's end screen with a stand-in OCR: a win is noted once in sim_runs.csv, the same win still up isn't noted
//! again, and a defeat isn't noted, whether its title is read or not.

use alogs_meter::env::Env;
use alogs_meter::meter::{Args, Frames, Meter, Out};
use alogs_meter::results_parse::sim_won;
use alogs_pil::{Image, Mode};
use alogs_pyval::Value;
use alogs_reader::ocr::Reader;
use indexmap::IndexMap;
use std::path::PathBuf;

struct FakeOcr(IndexMap<String, String>);
impl Reader for FakeOcr {
    fn read(&self, images: &IndexMap<String, Image>, _: &IndexMap<String, usize>, _: &IndexMap<String, Image>) -> IndexMap<String, String> {
        images.keys().map(|k| (k.clone(), self.0.get(k).cloned().unwrap_or_default())).collect()
    }
    fn cached(&self, _: &IndexMap<String, Image>, _: &IndexMap<String, usize>) -> bool { true }
    fn language(&self) -> Option<String> { Some("en-US".into()) }
    fn started(&self) -> bool { true }
}

struct NoFrames;
impl Frames for NoFrames {
    fn grab(&mut self, _: usize, _: Option<f64>) -> Option<Image> { None }
    fn window(&mut self) -> Option<usize> { None }
}

#[derive(Default)]
struct Log(Vec<(String, Value)>);
impl Out for Log {
    fn out(&mut self, kind: &str, data: Value) { self.0.push((kind.to_string(), data)); }
}

fn meter(name: &str, title: &str) -> Meter {
    meter_reading(name, &[("title", title)])
}

fn meter_reading(name: &str, more: &[(&str, &str)]) -> Meter {
    let data = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&data);
    std::fs::create_dir_all(&data).unwrap();
    let env = Env::new(data.join("res"), data);
    env.fixed_now.set(Some(1_800_000_000.0));
    let mut cfg = alogs_protocol::settings::defaults();
    if let Value::Dict(d) = &mut cfg { d.insert("capture".into(), alogs_pyval::dict([("keep_hours", Value::Int(0))])); }
    let args = Args { cfg, duration: 180.0, level: None, boss_id: None, replay: true,
                      no_submit: true, no_debug_frames: true, no_overlay: true, no_auto_click: true, player_log: PathBuf::new() };
    let ocr: IndexMap<String, String> = [("w", "Battle time 00:05:25 Earth Training - Hard")]
        .iter().chain(more).map(|(k, v)| (k.to_string(), v.to_string())).collect();
    let mut m = Meter::new(env, args, Box::new(FakeOcr(ocr)), None);
    m.uid = Some("1".into());
    m
}

#[test]
fn a_victory_is_noted_once() {
    let mut m = meter("sim-win", "Victory");
    let im = Image::new(Mode::Rgb, 1920, 1080, &[40, 40, 40]);
    let mut log = Log::default();
    let t = 1_800_000_000.0;
    // the coins and shares haven't faded in (none read): it waits up to 1.5 s for them
    m.sim_result(&mut NoFrames, &mut log, &im, t, 1920.0, 0.0, 1080.0);
    assert!(!m.env.data.join("logs/sim_runs.csv").exists());
    m.sim_result(&mut NoFrames, &mut log, &im, t + 2.0, 1920.0, 0.0, 1080.0);
    let csv = std::fs::read_to_string(m.env.data.join("logs/sim_runs.csv")).unwrap();
    assert_eq!(csv.lines().count(), 2, "{csv}");
    assert!(csv.contains(",1,Earth Training,Hard,325,"), "{csv}");
    assert!(log.0.iter().any(|(k, v)| k == "status" && v.py_str() == "Holo-Battle Sim recorded: Earth Training - Hard in 325 s"), "{:?}", log.0);
    // the same win still up 40 s later: read again, not noted again
    m.sim_result(&mut NoFrames, &mut log, &im, t + 40.0, 1920.0, 0.0, 1080.0);
    assert_eq!(std::fs::read_to_string(m.env.data.join("logs/sim_runs.csv")).unwrap().lines().count(), 2);
}

#[test]
fn a_defeat_is_not_noted() {
    let mut m = meter("sim-loss", "Defeat");
    let im = Image::new(Mode::Rgb, 1920, 1080, &[40, 40, 40]);
    m.sim_result(&mut NoFrames, &mut Log::default(), &im, 1_800_000_000.0, 1920.0, 0.0, 1080.0);
    assert!(!m.env.data.join("logs/sim_runs.csv").exists());
}

const DARK: [u8; 3] = [40, 44, 70];
const PANEL: [u8; 3] = [250, 250, 252];
const GOLD: [u8; 3] = [228, 204, 130];
const GREY: [u8; 3] = [144, 145, 161];

/// An end screen as the game hangs it in its window: the panel's white stripe, the bar with its bright letters ("MVP"), and
/// the title, gold on a win.
fn end_screen(w: usize, h: usize, panel: [u8; 3], bar: [u8; 3]) -> Image {
    let title = if bar[0] as i32 - bar[2] as i32 > 45 { [250, 225, 150] } else { [235, 235, 240] };
    drawn_screen(w, h, &[(STRIPE, panel), (BAR, bar), (LETTERS, [250, 250, 245]), (TITLE, title)])
}

const STRIPE: [f64; 4] = [0.1173, 0.2433, 0.139, 0.8211];
const BAR: [f64; 4] = [0.139, 0.2452, 0.4166, 0.3015];
const LETTERS: [f64; 4] = [0.34, 0.262, 0.355, 0.286];
const TITLE: [f64; 4] = [0.48, 0.15, 0.525, 0.18];

fn drawn_screen(w: usize, h: usize, parts: &[([f64; 4], [u8; 3])]) -> Image {
    let u = (w as f64).min(h as f64 * 16.0 / 9.0);
    let (x, y) = (|share: f64| (w as f64 / 2.0 + (share - 0.5) * u) as usize, |share: f64| (h as f64 / 2.0 + (share - 0.5) * u * 9.0 / 16.0) as usize);
    let mut im = Image::new(Mode::Rgb, w, h, &DARK);
    for &([x0, y0, x1, y1], color) in parts {
        for row in y(y0)..y(y1) {
            im.data[(row * w + x(x0)) * 3..(row * w + x(x1)) * 3].copy_from_slice(&color.repeat(x(x1) - x(x0)));
        }
    }
    im
}

fn told(im: &Image) -> Option<bool> {
    let (w, h) = (im.width as f64, im.height as f64);
    let u = w.min(h * 16.0 / 9.0);
    sim_won(im, u, (w - u) / 2.0, h)
}

#[test]
fn a_golden_bar_is_a_win_and_a_grey_one_a_loss_in_every_window() {
    for (w, h) in [(1280, 720), (1920, 1080), (3840, 2160), (1920, 810), (3440, 1440), (1920, 1200), (1280, 960)] {
        assert_eq!(told(&end_screen(w, h, PANEL, GOLD)), Some(true), "{w} x {h}");
        assert_eq!(told(&end_screen(w, h, PANEL, GREY)), Some(false), "{w} x {h}");
    }
}

#[test]
fn a_screen_that_doesnt_say_it_isnt_guessed() {
    let mix = |c: [u8; 3], to: u8, share: f64| c.map(|v| (v as f64 + (to as f64 - v as f64) * share) as u8);
    for (what, panel, bar) in [
        ("another screen", DARK, GOLD),
        ("another screen", DARK, GREY),
        ("white all over", [255; 3], [255; 3]),
        ("a win almost white", mix(PANEL, 255, 0.8), mix(GOLD, 255, 0.8)),
        ("half black", mix(PANEL, 0, 0.5), mix(GOLD, 0, 0.5)),
        ("a win without colors", PANEL, [210; 3]),
        ("a loss without colors", PANEL, [147; 3]),
    ] {
        assert_eq!(told(&end_screen(1280, 720, panel, bar)), None, "{what}");
    }
    // a win whose bar hasn't faded in yet: the tile behind it is grey, but the letters aren't there, or the title is gold
    let tile = [149, 149, 161];
    let gold_title = [250, 225, 150];
    assert_eq!(told(&drawn_screen(1280, 720, &[(STRIPE, PANEL), (BAR, tile), (TITLE, gold_title)])), None);
    assert_eq!(told(&drawn_screen(1280, 720, &[(STRIPE, PANEL), (BAR, tile), (LETTERS, PANEL), (TITLE, gold_title)])), None);
    assert_eq!(told(&drawn_screen(1280, 720, &[(STRIPE, PANEL), (BAR, tile)])), None);
    // something grey over the bar of a win
    assert_eq!(told(&drawn_screen(1280, 720, &[(STRIPE, PANEL), (BAR, GOLD), (LETTERS, PANEL), ([0.3, 0.24, 0.45, 0.31], [96, 98, 108])])), None);
}

/// The end screen looked at for some seconds: were a win and a message noted?
fn noted(name: &str, im: &Image, more: &[(&str, &str)]) -> bool {
    let mut m = meter_reading(name, more);
    let mut log = Log::default();
    for t in [0.0, 2.0, 4.5] {
        m.sim_result(&mut NoFrames, &mut log, im, 1_800_000_000.0 + t, im.width as f64, 0.0, im.height as f64);
    }
    let csv = m.env.data.join("logs/sim_runs.csv").exists();
    assert_eq!(csv, log.0.iter().any(|(k, v)| k == "status" && v.py_str().starts_with("Holo-Battle Sim recorded")), "{:?}", log.0);
    csv
}

#[test]
fn a_win_that_looks_like_a_loss_while_it_fades_in_counts() {
    let mut m = meter_reading("sim-fades-in", &[("title", "")]);
    let (early, win) = (end_screen(1280, 720, PANEL, GREY), end_screen(1280, 720, PANEL, GOLD));
    for (t, im) in [(0.0, &early), (0.3, &early), (0.6, &win), (1.0, &win), (1.6, &win)] {
        m.sim_result(&mut NoFrames, &mut Log::default(), im, 1_800_000_000.0 + t, 1280.0, 0.0, 720.0);
    }
    assert!(m.env.data.join("logs/sim_runs.csv").exists());
}

#[test]
fn a_run_isnt_a_win_because_its_title_isnt_read() {
    let team = [("c0w", "Lv.70 Hummin"), ("c1w", "Lv.70 Jabster"), ("c2w", "Lv.70 Tromber"), ("c3w", "Lv.70 Blazen")];
    let with = |title: &'static str| -> Vec<(&'static str, &'static str)> { team.iter().copied().chain([("title", title)]).collect() };
    let (win, loss, blank) = (end_screen(1280, 720, PANEL, GOLD), end_screen(1280, 720, PANEL, GREY), Image::new(Mode::Rgb, 1280, 720, &DARK));
    for (name, im, title, won) in [
        ("sim-title-gone-loss", &loss, "", false),
        ("sim-title-odd-loss", &loss, "FAILED", false),
        ("sim-title-loss", &loss, "Defeat", false),
        ("sim-title-gone-win", &win, "", true),
        ("sim-title-win", &win, "Victory", true),
        ("sim-title-only-win", &blank, "Victory", true),
        // neither the bar nor the title says it, or they disagree: left alone
        ("sim-title-gone", &blank, "", false),
        ("sim-disagree-1", &loss, "Victory", false),
        ("sim-disagree-2", &win, "Defeat", false),
    ] {
        assert_eq!(noted(name, im, &with(title)), won, "{name}");
    }
}
