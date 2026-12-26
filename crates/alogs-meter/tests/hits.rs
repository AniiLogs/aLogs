//! "You're being attacked" with a stand-in HP reader: a drop read three times in a row raises it; a number flipping
//! between two readings (a misread), a small drop on its own and a number the bar's length doesn't agree with don't.

use alogs_meter::env::Env;
use alogs_meter::hits::{bar_share, hp_area, HP_BAR};
use alogs_meter::meter::{Args, Frames, Meter};
use alogs_pil::{Image, Mode};
use alogs_reader::ocr::{NoOcr, Reader};
use indexmap::IndexMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

struct HpOcr(Arc<Mutex<String>>);
impl Reader for HpOcr {
    fn read(&self, images: &IndexMap<String, Image>, _: &IndexMap<String, usize>, _: &IndexMap<String, Image>) -> IndexMap<String, String> {
        images.keys().map(|k| (k.clone(), self.0.lock().unwrap().clone())).collect()
    }
    fn cached(&self, _: &IndexMap<String, Image>, _: &IndexMap<String, usize>) -> bool { true }
    fn language(&self) -> Option<String> { Some("en-US".into()) }
    fn started(&self) -> bool { true }
}

/// A picture of your HP bar filled to `share` over a dark ground, as wide as at 4K, the number's place left empty.
fn strip(share: f64, w: usize, fill: [u8; 3]) -> Image {
    let h = w * 81 / 784;
    let mut im = Image::new(Mode::Rgb, w, h, &[60, 55, 70]);
    for x in 0..w {
        let f = (x as f64 / w as f64 * 784.0 - 12.5) / 744.0;
        if !(0.0..share).contains(&f) || (0.36..0.64).contains(&f) {
            continue;
        }
        let y = (49.0 + 17.0 * (2.0 * f - 1.0).powi(2)) / 81.0 * h as f64;
        let d = 10.0 / 81.0 * h as f64;
        for y in (y - d) as usize..((y + d) as usize).min(h) {
            im.putpixel(x, y, &fill);
        }
    }
    im
}

const GREEN: [u8; 3] = [140, 225, 90];

/// Tabbed out, with the bar filled to the second value (none: no bar to be told); each strip differs so every read goes to the OCR.
struct Away(u8, Option<f64>);
impl Frames for Away {
    fn grab(&mut self, _: usize, _: Option<f64>) -> Option<Image> { None }
    fn window(&mut self) -> Option<usize> { Some(1) }
    fn is_foreground(&self, _: usize) -> bool { false }
    fn hp_strip(&mut self, _: usize, _: (f64, f64, f64, f64)) -> Option<Image> {
        self.0 = self.0.wrapping_add(1);
        let mut im = self.1.map_or_else(|| Image::new(Mode::Rgb, 80, 16, &[0, 0, 0]), |s| strip(s, 784, GREEN));
        im.putpixel(0, 0, &[self.0, 0, 0]);
        Some(im)
    }
}

fn meter(name: &str) -> (Meter, Arc<Mutex<String>>) {
    let data = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&data);
    std::fs::create_dir_all(&data).unwrap();
    let env = Env::new(data.join("res"), data);
    env.fixed_now.set(Some(1_800_000_000.0));
    let args = Args { cfg: alogs_protocol::settings::defaults(), duration: 180.0, level: None, boss_id: None, replay: false,
                      no_submit: true, no_debug_frames: true, no_overlay: false, no_auto_click: true, player_log: PathBuf::new() };
    let mut m = Meter::new(env, args, Box::new(NoOcr), None);
    let text = Arc::new(Mutex::new(String::new()));
    m.hp_ocr = Some(Box::new(HpOcr(text.clone())));
    m.hwnd = Some(1);
    m.frame_size = (1920, 1080);
    (m, text)
}

fn feed(m: &mut Meter, f: &mut Away, text: &Arc<Mutex<String>>, reads: &[&str], t: &mut f64) {
    for r in reads {
        *text.lock().unwrap() = r.to_string();
        m.hit_watch(f, *t);
        *t += 0.3;
    }
}

#[test]
fn a_big_drop_raises_the_alert() {
    let (mut m, text) = meter("hits-big");
    let mut f = Away(0, None);
    let mut t = 1_800_000_000.0;
    feed(&mut m, &mut f, &text, &["12694/12694", "12694/12694"], &mut t);
    feed(&mut m, &mut f, &text, &["12000/12694", "12000/12694"], &mut t);
    assert_eq!(m.hit_at, 0.0, "two reads aren't enough");
    feed(&mut m, &mut f, &text, &["12000/12694"], &mut t);
    assert!(m.hit_at > 0.0);
}

#[test]
fn a_misread_flipping_back_and_forth_is_not_a_hit() {
    let (mut m, text) = meter("hits-flip");
    let mut f = Away(0, None);
    let mut t = 1_800_000_000.0;
    feed(&mut m, &mut f, &text, &["11390/12694", "11390/12694"], &mut t);
    feed(&mut m, &mut f, &text, &["11356/12694"; 3], &mut t);      // small, on its own: not taken
    feed(&mut m, &mut f, &text, &["11390/12694"; 2], &mut t);      // back up
    feed(&mut m, &mut f, &text, &["11356/12694"; 3], &mut t);      // the same two again: a flip
    assert_eq!(m.hit_at, 0.0);
}

#[test]
fn the_bar_s_length_is_read() {
    for w in [392, 523, 784] {
        for want in [0.05, 0.22, 0.32, 0.72, 0.9, 1.0] {
            let (least, most) = bar_share(&strip(want, w, GREEN)).unwrap();
            assert!((least - want).abs() < 0.008 && least == most, "{want} at {w}: {least} to {most}");
        }
        let (least, most) = bar_share(&strip(0.5, w, GREEN)).unwrap();
        assert!(least < 0.36 && most > 0.64, "its end is behind the number: {least} to {most}");
        assert_eq!(bar_share(&strip(0.8, w, [140, 235, 215])), None, "a shield's pale blue");
    }
}

/// The bar hangs at the window's bottom edge: a window taller than 16:9 has it as far from there, in shares of its width, as a 16:9 one.
#[test]
fn the_bar_is_looked_for_at_the_bottom_edge() {
    for (w, h) in [(1280, 720), (1920, 1080), (2560, 1440), (3840, 2160), (2560, 1080), (3440, 1440), (5120, 1440)] {
        let a = hp_area(w as f64, h as f64);
        assert_eq!((a.1, a.3), (HP_BAR.1, HP_BAR.3), "{w}x{h}");
        assert!(w * 9 != h * 16 || (a.0, a.2) == (HP_BAR.0, HP_BAR.2), "{w}x{h}");
    }
    for (w, h) in [(1920, 1200), (2560, 1600), (1280, 800), (1680, 1050), (1920, 1440), (1280, 1024)] {
        // a 16:9 picture of the bar at the bottom of the window
        let at = w * 9 / 16;
        let bar = strip(0.72, (w as f64 * (HP_BAR.2 - HP_BAR.0)).round() as usize, GREEN);
        let mut im = Image::new(Mode::Rgb, w, h, &[60, 55, 70]);
        im.paste(&bar, (w as f64 * HP_BAR.0).round() as i64, (h - at) as i64 + (at as f64 * HP_BAR.1).round() as i64);
        let share = |(x0, y0, x1, y1): (f64, f64, f64, f64)| {
            let (x, y) = ((x0 * w as f64).round() as i64, (y0 * h as f64).round() as i64);
            bar_share(&im.crop_i(x, y, (x1 * w as f64).round() as i64, (y1 * h as f64).round() as i64))
        };
        let (least, most) = share(hp_area(w as f64, h as f64)).unwrap_or_else(|| panic!("{w}x{h}: no bar"));
        assert!((least - 0.72).abs() < 0.012 && least == most, "{w}x{h}: {least} to {most}");
    }
}

#[test]
fn a_lost_or_swapped_digit_is_not_a_hit() {
    for (name, bar) in [("hits-digit", Some(1.0)), ("hits-digit-shield", None)] {
        let (mut m, text) = meter(name);
        let mut f = Away(0, bar);
        let mut t = 1_800_000_000.0;
        feed(&mut m, &mut f, &text, &["15395/15395"; 2], &mut t);
        feed(&mut m, &mut f, &text, &["1595/15395"; 5], &mut t);
        feed(&mut m, &mut f, &text, &["5395/15395"; 5], &mut t);
        if bar.is_some() {
            feed(&mut m, &mut f, &text, &["13395/15395"; 5], &mut t);
            feed(&mut m, &mut f, &text, &["15393/15395"; 5], &mut t);
        }
        assert_eq!(m.hit_at, 0.0, "{name}");
    }
}

#[test]
fn a_real_hit_the_bar_shows_too_raises_the_alert() {
    let (mut m, text) = meter("hits-real");
    let mut f = Away(0, Some(1.0));
    let mut t = 1_800_000_000.0;
    feed(&mut m, &mut f, &text, &["15395/15395"; 2], &mut t);
    f.1 = Some(0.87);
    feed(&mut m, &mut f, &text, &["3395/15395"; 3], &mut t);      // misread
    assert_eq!(m.hit_at, 0.0);
    feed(&mut m, &mut f, &text, &["13395/15395"; 3], &mut t);
    assert!(m.hit_at > 0.0, "87% on both");
    m.hit_at = 0.0;
    f.1 = Some(0.06);
    feed(&mut m, &mut f, &text, &["924/15395"; 3], &mut t);
    assert!(m.hit_at > 0.0, "nearly gone, and the bar agrees");
}

#[test]
fn switched_off_it_stays_quiet() {
    let (mut m, text) = meter("hits-off");
    if let alogs_pyval::Value::Dict(d) = &mut m.args.cfg { d.insert("overlay".into(), alogs_pyval::dict([("attack_alert", alogs_pyval::Value::Bool(false))])); }
    let mut f = Away(0, Some(1.0));
    let mut t = 1_800_000_000.0;
    feed(&mut m, &mut f, &text, &["12694/12694"; 2], &mut t);
    f.1 = Some(0.7);
    feed(&mut m, &mut f, &text, &["8886/12694"; 4], &mut t);
    assert_eq!(m.hit_at, 0.0);
    assert_eq!(f.0, 0, "your HP isn't read either");
}

#[test]
fn the_kill_sound_counts_in_its_window_once() {
    let (mut m, _) = meter("hits-kill");
    if let alogs_pyval::Value::Dict(d) = &mut m.args.cfg { d.insert("audio_cues".into(), alogs_pyval::dict([("boss_kill", alogs_pyval::Value::Bool(true))])); }
    m.catch_seen = 1000.0;
    m.audio_cue = Some((7, 996.0, 0.8));
    assert_eq!(m.kill_sound(), Some(996.0));
    assert_eq!(m.kill_sound(), None, "one cue dates one kill");
    m.audio_cue = Some((8, 999.0, 0.8));
    assert_eq!(m.kill_sound(), None, "too close to the countdown");
}
