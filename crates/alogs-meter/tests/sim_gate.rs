//! The Holo-Battle Sim's exit gate: a press counts only when the gate's button was on screen right then.

use alogs_meter::sim_tour::gate_press_counts;

/// Looks every 0.15 s from `start`, up while `up(t)`.
fn looks(start: f64, end: f64, up: impl Fn(f64) -> bool) -> Vec<(f64, bool)> {
    let mut v = vec![];
    let mut t = start;
    while t <= end {
        v.push((t, up(t)));
        t += 0.15;
    }
    v
}

#[test]
fn a_press_at_the_gate_counts() {
    // standing at the gate, its button up the whole time
    let l = looks(100.0, 104.0, |_| true);
    assert!(gate_press_counts(&l, 102.03));
}

#[test]
fn a_press_for_the_chest_after_walking_past_the_gate_does_not() {
    // the gate's button up for a second, then the chest's button in its place (12 Dec 2026: 0.6 s later, control
    // taken for 8 s); the press opens the chest and its exchange screen follows
    let l = looks(100.0, 104.0, |t| (100.0..101.0).contains(&t));
    assert!(!gate_press_counts(&l, 101.6));
}

#[test]
fn a_press_just_before_the_first_look_sees_the_button_counts() {
    // the press lands before the next look, which sees the gate's button
    let l = looks(100.0, 104.0, |t| t >= 101.0);
    assert!(gate_press_counts(&l, 100.98));
}

#[test]
fn a_press_with_no_look_yet_after_it_waits() {
    // the last look before the press saw the chest's button, and none has come since: not (yet) the gate
    let l = looks(100.0, 101.5, |t| t < 100.5);
    assert!(!gate_press_counts(&l, 101.55));
}

/// The game's question after a press at the gate ("Redeem Alert"): the inputs go back while it is up, and are taken
/// again once it is confirmed (gone, and no gate button), so the Victory screen can't be skipped.
#[test]
fn the_gate_s_question_is_the_player_s_to_answer() {
    use alogs_meter::sim_tour::{AlertStep::*, GateAlert};
    let mut a = GateAlert::default();
    // no question: nothing happens, ever
    assert!((0..20).all(|i| a.step(f64::from(i) * 0.15, false, i % 2 == 0) == Nothing));
    // confirmed
    assert_eq!(a.step(10.0, true, false), GiveBack);
    assert_eq!(a.step(12.0, true, false), GiveBack);
    assert_eq!(a.step(12.2, false, false), Nothing);
    assert_eq!(a.step(12.4, false, false), Take);
    assert_eq!(a.step(12.6, false, false), Nothing);
    // gone back: the inputs go back even when they were taken while the box faded
    let mut a = GateAlert::default();
    a.step(10.0, true, false);
    a.step(10.2, false, false);
    assert_eq!(a.step(10.4, false, false), Take);
    assert_eq!(a.step(10.6, false, true), Nothing);
    assert_eq!(a.step(10.8, false, true), WentBack);
    assert_eq!(a.step(11.0, false, false), Nothing);
}

/// The question box by its shape, at any size; not a light screen, a band without buttons, or the gate itself.
#[test]
fn the_gate_s_question_is_seen_by_its_shape() {
    use alogs_meter::sim_tour::sim_alert_up;
    use alogs_pil::{Image, Mode};
    let picture = |w: usize, h: usize, back: u8, band: u8, buttons: bool| {
        let mut px = vec![back; w * h * 3];
        let mut fill = |x0: f64, y0: f64, x1: f64, y1: f64, c: [u8; 3]| {
            for y in (h as f64 * y0) as usize..(h as f64 * y1) as usize {
                for x in (w as f64 * x0) as usize..(w as f64 * x1) as usize {
                    px[(y * w + x) * 3..(y * w + x) * 3 + 3].copy_from_slice(&c);
                }
            }
        };
        fill(0.0, 0.366, 1.0, 0.569, [band; 3]);
        if buttons {
            fill(0.3135, 0.581, 0.479, 0.634, [62, 60, 78]);
            fill(0.521, 0.581, 0.6865, 0.634, [62, 60, 78]);
        }
        Image::from_raw(Mode::Rgb, w, h, px)
    };
    assert!(sim_alert_up(&picture(1920, 1080, 120, 230, true)));
    assert!(sim_alert_up(&picture(3840, 2160, 150, 225, true)));
    assert!(!sim_alert_up(&picture(1920, 1080, 120, 230, false)));
    assert!(!sim_alert_up(&picture(1920, 1080, 230, 230, true)));
    assert!(!sim_alert_up(&picture(1920, 1080, 90, 90, true)));
}

/// By hand, on real screens (16:9 PNGs in a folder): which of them the question box is seen on.
#[test]
#[ignore = "needs real screens: ALOGS_ALERT_SHOTS=<folder>"]
fn real_screens_with_the_question() {
    for f in std::fs::read_dir(std::env::var("ALOGS_ALERT_SHOTS").expect("set ALOGS_ALERT_SHOTS")).unwrap().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e == "png")) {
        println!("{} {}", alogs_meter::sim_tour::sim_alert_up(&alogs_pil::Image::open_png(&f).unwrap()), f.file_name().unwrap().to_string_lossy());
    }
}
