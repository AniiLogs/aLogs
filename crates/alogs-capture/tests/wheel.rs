//! The mouse wheel over our own windows: one event for one notch, whatever the mouse.

use alogs_capture::layered::wheel_notches;

fn turn(steps: &[i32]) -> Vec<i32> {
    let mut rest = 0;
    steps.iter().map(|d| wheel_notches(&mut rest, *d)).collect()
}

#[test]
fn a_notch_counts_once_however_finely_the_mouse_reports_it() {
    assert_eq!(turn(&[120, 120, -120]), [1, 1, -1]);
    // a finely stepped wheel: eight parts of 15 are one notch, not eight
    assert_eq!(turn(&[15; 8]), [0, 0, 0, 0, 0, 0, 0, 1]);
    assert_eq!(turn(&[-30; 8]).iter().sum::<i32>(), -2);
    // a quick turn: several notches in one message
    assert_eq!(turn(&[360, -240]), [3, -2]);
}

#[test]
fn turning_back_starts_a_new_notch() {
    assert_eq!(turn(&[90, -120]), [0, -1]);
    assert_eq!(turn(&[90, -30, -90]), [0, 0, -1]);
}
