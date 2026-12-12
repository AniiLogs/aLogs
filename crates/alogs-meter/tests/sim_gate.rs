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
