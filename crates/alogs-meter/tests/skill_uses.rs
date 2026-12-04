//! Counting a skill's uses from its cooldown, read once a second (made-up times).

use alogs_meter::skill_uses::{Cooldown, SkillUses};

fn uses(looks: &[(f64, f64)]) -> i64 {
    let mut c = Cooldown::default();
    for (t, left) in looks {
        c.look(*left, *t);
    }
    c.uses
}

#[test]
fn counts_each_cooldown_once() {
    // used at 10 s (20 s cooldown) and again at 31 s, with a ready icon between (no number)
    let one: Vec<(f64, f64)> = (0..20).map(|i| (10.0 + f64::from(i), f64::from(20 - i))).collect();
    assert_eq!(uses(&one), 1);
    let two: Vec<(f64, f64)> = one.iter().copied().chain((0..20).map(|i| (31.0 + f64::from(i), f64::from(20 - i)))).collect();
    assert_eq!(uses(&two), 2);
    // used again the moment it was ready: never seen ready, the number just goes up
    let at_once: Vec<(f64, f64)> = one.iter().copied().chain((0..10).map(|i| (30.0 + f64::from(i), f64::from(20 - i)))).collect();
    assert_eq!(uses(&at_once), 2);
}

#[test]
fn a_misread_a_pause_or_a_gap_adds_nothing() {
    // one look misreads 7 as 17
    assert_eq!(uses(&[(0.0, 9.0), (1.0, 8.0), (2.0, 17.0), (3.0, 6.0), (4.0, 5.0)]), 1);
    // the game holds the fight for 5 s: the number stands still
    assert_eq!(uses(&[(0.0, 9.0), (1.0, 8.0), (2.0, 8.0), (3.0, 8.0), (4.0, 8.0), (5.0, 8.0), (6.0, 7.0), (7.0, 6.0)]), 1);
    // effects hide it for 4 s of the same cooldown
    assert_eq!(uses(&[(0.0, 12.0), (1.0, 11.0), (5.0, 7.0), (6.0, 6.0)]), 1);
    // hidden for longer than was left: it ran out, so a number again is another use
    assert_eq!(uses(&[(0.0, 6.0), (1.0, 5.0), (12.0, 5.0), (13.0, 4.0)]), 2);
}

#[test]
fn a_look_needs_the_top_part_and_four_small_squares() {
    for size in [(1920, 1080), (3840, 2160), (2560, 1080), (1920, 1200)] {
        let parts = SkillUses::parts(size, 0.42);
        assert_eq!((parts.len(), parts[0]), (5, (0.0, 0.0, 1.0, 0.42)));
        let area: f64 = parts[1..].iter().map(|p| (p.2 - p.0) * (p.3 - p.1)).sum();
        assert!(parts.iter().all(|p| p.0 >= 0.0 && p.1 >= 0.0 && p.2 <= 1.0 && p.3 <= 1.0 && p.0 < p.2 && p.1 < p.3));
        assert!(area < 0.01, "{area}");
    }
}
