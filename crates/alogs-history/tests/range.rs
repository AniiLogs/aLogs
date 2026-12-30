//! The days a player picks, by any clock.

use alogs_history::from_site::Clock;
use alogs_history::range::{Range, SEASONS, season};

/// Seconds since 1 January 2026, 00:00, of a plain calendar without any change of the clocks.
fn plain(digits: &str) -> Option<f64> {
    let n = |r: std::ops::Range<usize>| digits[r].parse::<u32>().unwrap();
    let (y, m, d) = (n(0..4), n(4..6), n(6..8));
    let long = [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
    if !(2026..=2027).contains(&y) || !(1..=12).contains(&m) || d < 1 || d > long[m as usize - 1] {
        return None;
    }
    let days = (y - 2026) * 365 + long[..m as usize - 1].iter().sum::<u32>() + d - 1;
    Some(f64::from(days) * 86400.0 + f64::from(n(8..10) * 3600 + n(10..12) * 60 + n(12..14)))
}

fn dates(from: &str, to: &str, unix: &dyn Fn(&str) -> Option<f64>) -> Option<Range> {
    Range::dates(from, to, &Clock { digits: &|_| String::new(), unix })
}

const H: f64 = 3600.0;

#[test]
fn both_days_are_in_it_from_their_first_moment_to_their_last() {
    let r = dates("2026-12-10", "2026-12-12", &plain).unwrap();
    let begins = plain("20261210000000").unwrap();
    assert_eq!((r.from, r.to), (begins, begins + 72.0 * H));
    assert!(r.has(begins) && !r.has(begins - 0.5) && r.has(begins + 72.0 * H - 0.5) && !r.has(begins + 72.0 * H));
    // the ends of a month, of a year and of February
    for (day, next) in [("2026-04-30", "20260501"), ("2026-12-31", "20270101"), ("2026-02-28", "20260301")] {
        assert_eq!(dates(day, day, &plain).unwrap().to, plain(&format!("{next}000000")).unwrap());
    }
}

#[test]
fn one_side_can_stay_open_but_nothing_is_never_everything() {
    assert_eq!(dates("2026-12-10", "", &plain).unwrap().to, f64::INFINITY);
    assert_eq!(dates("", "2026-12-10", &plain).unwrap().from, f64::NEG_INFINITY);
    for (from, to) in [("", ""), ("2026-12-11", "2026-12-10"), ("2026-02-30", ""), ("", "2026-02-30"), ("", "2026-13-01"), ("10.12.2026", ""), ("2026-12-1é", ""), ("2026-1é-1", ""), ("?", "2026-12-10"), ("2026-12-10", "?")] {
        assert_eq!(dates(from, to, &plain), None, "{from} {to}");
    }
}

#[test]
fn a_day_of_23_or_25_hours_is_a_whole_day() {
    // 29 March: from 02:00 on an hour less; 25 October: from 03:00 on an hour more
    let zone = |d: &str| {
        let at = plain(d)?;
        let (less, more) = (plain("20260329020000")?, plain("20261025030000")?);
        if (less..less + H).contains(&at) { None } else { Some(if at < less || at >= more { at } else { at - H }) }
    };
    let long = |day: &str| { let r = dates(day, day, &zone).unwrap(); (r.to - r.from) / H };
    assert_eq!(["2026-03-28", "2026-03-29", "2026-03-30", "2026-10-25", "2026-10-26"].map(long), [24.0, 23.0, 24.0, 25.0, 24.0]);
    // where the clocks go forward at midnight, the day begins at one, and the one before ends then
    let at_midnight = |d: &str| { let at = plain(d)?; let less = plain("20260329000000")?; if (less..less + H).contains(&at) { None } else { Some(if at < less { at } else { at - H }) } };
    let (before, day) = (dates("2026-03-28", "2026-03-28", &at_midnight).unwrap(), dates("2026-03-29", "2026-03-29", &at_midnight).unwrap());
    assert_eq!((before.to, day.to - day.from, before.to - before.from), (day.from, 23.0 * H, 24.0 * H));
}

#[test]
fn the_newest_season_that_has_begun() {
    assert!(SEASONS.windows(2).all(|s| s[0].since > s[1].since && s[0].n > s[1].n), "newest first");
    let two = SEASONS.iter().find(|s| s.n == 2).unwrap().since;
    assert_eq!([two - 1.0, two, 0.0].map(|now| season(now).n), [1, 2, 1]);
}
