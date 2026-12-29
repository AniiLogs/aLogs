//! What counts as an attempt, and how it ended, on made-up fights.

use alogs_history::run::{Boss, Level, Outcome, Run, Why};
use alogs_history::track::*;

fn start(id: &str, at: f64) -> FightStart {
    FightStart { id: id.into(), at, boss: Boss { id: Some("1".into()), name: Some("Made-up Boss".into()) }, boss_level: 70, limit_s: 180.0, ..Default::default() }
}

/// Ended `at`, its bar last seen a second before, `left` of the boss's health left.
fn end(at: f64, left: f64) -> FightEnd {
    FightEnd { at, bar_seen: at - 1.0, hit: true, from_top: true, ending: false, time_s: 60.0, damage: 600, left }
}

fn screen(time: f64, stars: i64) -> Screen {
    Screen { cleared: stars >= 20 && time < 180.0, time_s: Some(time), limit_s: 180.0, stars: Some(stars), star_cap: Some(20), ended_by_leader: false }
}

/// A fight begun and over, ready for what comes next.
fn over(left: f64) -> Tracker {
    let mut t = Tracker::default();
    assert_eq!(t.fight_started(start("a", 1000.0)).len(), 1);
    let (runs, none) = t.fight_ended(end(1060.0, left));
    assert!(none.is_none() && runs.len() == 1 && runs[0].result.is_none());
    t
}

fn how(r: &Run) -> (Option<Outcome>, Option<Why>) {
    (r.result, r.why)
}

#[test]
fn the_result_screen_says_how_it_ended() {
    let not = |w| (Some(Outcome::NotCleared), Some(w));
    let unclear = (Some(Outcome::Unknown), Some(Why::Unclear));
    for (s, want) in [
        (screen(95.0, 20), (Some(Outcome::Cleared), None)),
        (screen(180.0, 12), not(Why::Time)),
        (screen(70.0, 5), not(Why::Early)),
        (Screen { ended_by_leader: true, ..screen(70.0, 5) }, not(Why::Leader)),
        // full stars with no time left: the boss may have gone down in the last second
        (screen(180.0, 20), unclear),
        (Screen { stars: None, ..screen(70.0, 5) }, unclear),
        (Screen { time_s: None, ..screen(70.0, 5) }, unclear),
    ] {
        let mut t = over(0.4);
        let runs = t.screens_read("a", 1062.0, Some(&s), |r| r.score = Some(7));
        assert_eq!(runs.len(), 1);
        assert_eq!(how(&runs[0]), want, "{s:?}");
        assert_eq!(runs[0].score, Some(7));
        assert_eq!(runs[0].id, "a");
    }
}

#[test]
fn a_later_look_at_the_screen_corrects_the_run_and_the_same_look_writes_nothing() {
    let mut t = over(0.0);
    let first = t.screens_read("a", 1062.0, Some(&Screen { stars: None, ..screen(60.0, 0) }), |_| {});
    assert_eq!(first[0].result, Some(Outcome::Unknown));
    let second = t.screens_read("a", 1063.0, Some(&screen(60.0, 20)), |_| {});
    assert_eq!(second[0].result, Some(Outcome::Cleared));
    assert_eq!(second[0].ended, first[0].ended);
    assert!(t.screens_read("a", 1064.0, Some(&screen(60.0, 20)), |_| {}).is_empty());
    // another fight's screen isn't this run's
    assert!(t.screens_read("z", 1065.0, Some(&screen(60.0, 3)), |_| {}).is_empty());
}

#[test]
fn a_fight_left_in_the_middle_is_not_cleared_and_one_nearly_over_is_unknown() {
    let left = |t: &mut Tracker, at: f64| t.area_left(at).pop().map(|r| how(&r)).unwrap();
    assert_eq!(left(&mut over(0.5), 1062.0), (Some(Outcome::NotCleared), Some(Why::Left)));
    let unknown = (Some(Outcome::Unknown), Some(Why::NoResult));
    // the boss was nearly down
    assert_eq!(left(&mut over(0.05), 1062.0), unknown);
    // the bar wasn't seen for long before
    assert_eq!(left(&mut over(0.5), 1060.0 + UNSEEN_S), unknown);
    // its last seconds
    let mut t = Tracker::default();
    t.fight_started(start("a", 1000.0));
    t.fight_ended(FightEnd { ending: true, ..end(1060.0, 0.5) });
    assert_eq!(left(&mut t, 1061.0), unknown);
    // the area changes while the fight is still followed: nothing is decided
    let mut t = Tracker::default();
    t.fight_started(start("a", 1000.0));
    assert!(t.area_left(1002.0).is_empty());
}

#[test]
fn a_result_screen_read_after_the_area_was_left_counts() {
    let mut t = over(0.5);
    assert_eq!(t.area_left(1062.0)[0].result, Some(Outcome::NotCleared));
    assert_eq!(t.screens_read("a", 1063.0, Some(&screen(61.0, 20)), |_| {})[0].result, Some(Outcome::Cleared));
}

#[test]
fn no_result_screen_is_unknown_after_a_while() {
    let mut t = over(0.5);
    assert!(t.tick(1060.0 + RESULT_WAIT_S).is_empty());
    let r = t.tick(1061.0 + RESULT_WAIT_S);
    assert_eq!(how(&r[0]), (Some(Outcome::Unknown), Some(Why::NoResult)));
    assert!(t.tick(9999.0).is_empty());
}

#[test]
fn a_bar_lost_and_found_is_one_attempt() {
    let mut t = over(0.7);
    assert!(t.fight_started(start("b", 1070.0)).is_empty());
    let (runs, _) = t.fight_ended(FightEnd { from_top: false, damage: 900, time_s: 50.0, ..end(1120.0, 0.1) });
    assert_eq!((runs.len(), runs[0].id.as_str(), runs[0].time_s, runs[0].damage), (1, "a", Some(120.0), Some(900)));
    assert!(!runs[0].start_not_seen);
    // the screen names the last fight, the run keeps its own id, on every look
    for (stars, want) in [(3, Outcome::NotCleared), (20, Outcome::Cleared)] {
        let r = t.screens_read("b", 1122.0, Some(&screen(121.0, stars)), |_| {});
        assert_eq!((r[0].id.as_str(), r[0].result), ("a", Some(want)));
    }
}

#[test]
fn a_full_bar_after_hits_is_a_new_attempt() {
    let mut t = over(0.7);
    assert!(t.fight_started(start("b", 1070.0)).is_empty(), "not known yet");
    let (runs, _) = t.fight_ended(end(1120.0, 0.3));
    assert_eq!(runs.iter().map(|r| (r.id.as_str(), r.result)).collect::<Vec<_>>(), [("a", Some(Outcome::Unknown)), ("b", None)]);
    assert_eq!(runs[1].at, 1070.0);
    // the second boss of a stage comes with a full bar too, in the same attempt
    let mut t = over(0.5);
    t.fight_started(FightStart { second: true, ..start("b", 1070.0) });
    let (runs, _) = t.fight_ended(end(1120.0, 0.3));
    assert_eq!((runs.len(), runs[0].id.as_str()), (1, "a"));
}

#[test]
fn a_fight_long_after_is_a_new_attempt() {
    let mut t = over(0.7);
    let runs = t.fight_started(start("b", 1061.0 + SAME_ATTEMPT_S));
    assert_eq!(runs.iter().map(|r| (r.id.as_str(), r.result)).collect::<Vec<_>>(), [("a", Some(Outcome::Unknown)), ("b", None)]);
}

#[test]
fn a_boss_nobody_hit_is_no_attempt() {
    let mut t = Tracker::default();
    t.fight_started(start("a", 1000.0));
    let (runs, none) = t.fight_ended(FightEnd { hit: false, ..end(1010.0, 1.0) });
    assert_eq!((runs.len(), none.as_deref()), (0, Some("a")));
    // but a bar found again for a moment doesn't undo the attempt before it
    let mut t = over(0.5);
    t.fight_started(start("b", 1070.0));
    let (runs, none) = t.fight_ended(FightEnd { hit: false, ..end(1075.0, 0.5) });
    assert_eq!((runs[0].id.as_str(), none), ("a", None));
}

#[test]
fn what_was_going_on_when_alogs_stopped_is_unknown() {
    let mut t = Tracker::default();
    t.fight_started(start("a", 1000.0));
    let r = t.stop_watching(1030.0);
    assert_eq!(how(&r[0]), (Some(Outcome::Unknown), Some(Why::NotWatching)));
    // ... and after a crash, from the file
    let open = Run::new("a".into(), alogs_history::INTERLINK, 1000.0);
    let (_, ended) = Tracker::resume(&[open], 5000.0);
    assert_eq!(how(&ended[0]), (Some(Outcome::Unknown), Some(Why::NotWatching)));
}

// ---- Holo Battle Sim ----

fn at(n: i64) -> Level {
    Level { n, of: 8 }
}

/// A run at level `n`, watched from its start.
fn sim(n: i64) -> Tracker {
    let mut t = Tracker::default();
    for i in 1..=n {
        assert_eq!(t.sim_level("s1", 1000.0 + i as f64, at(i), |_| {}).len(), 1);
    }
    t
}

#[test]
fn a_whole_sim_run_is_one_attempt() {
    let mut t = sim(8);
    let r = t.sim_over("x", 2000.0, true, 700.0, |r| r.boss.name = Some("Made-up Training".into()));
    assert_eq!((r[0].id.as_str(), r[0].result, r[0].time_s, r[0].start_not_seen), ("s1", Some(Outcome::Cleared), Some(700.0), false));
    // the same screen again, and its team later
    assert!(t.sim_over("y", 2040.0, true, 700.0, |_| {}).is_empty());
    assert_eq!(t.sim_more(|r| r.team = vec!["A".into()])[0].id, "s1");
    // the next run is another
    assert_eq!(t.sim_level("s2", 2100.0, at(1), |_| {})[0].id, "s2");
}

#[test]
fn a_new_first_level_ends_the_run_before_it() {
    let ends = |t: &mut Tracker, l: Level| {
        let r = t.sim_level("s2", 3000.0, l, |_| {});
        assert_eq!((r.len(), r[1].id.as_str()), (2, "s2"));
        how(&r[0])
    };
    assert_eq!(ends(&mut sim(5), at(1)), (Some(Outcome::NotCleared), Some(Why::GivenUp)));
    // on its last level it may have been won unseen
    assert_eq!(ends(&mut sim(8), at(1)), (Some(Outcome::Unknown), Some(Why::NoResult)));
    // aLogs wasn't there all the time
    let mut t = sim(5);
    assert!(t.stop_watching(1500.0).is_empty());
    assert_eq!(ends(&mut t, at(1)), (Some(Outcome::Unknown), Some(Why::NotWatching)));
    // a counter that can't follow the last one
    assert_eq!(ends(&mut sim(5), at(3)).0, Some(Outcome::Unknown));
    assert_eq!(ends(&mut sim(5), Level { n: 6, of: 10 }).0, Some(Outcome::Unknown));
}

#[test]
fn a_run_left_for_later_goes_on() {
    let mut open = sim(5).sim_level("s1", 1100.0, at(6), |_| {});
    let (mut t, ended) = Tracker::resume(&[open.remove(0)], 90000.0);
    assert!(ended.is_empty(), "it may still be there in the game");
    // seen again at the level it was left on: nothing new, but watched again
    assert!(t.sim_level("z", 90010.0, at(6), |_| {}).is_empty());
    let r = t.sim_level("s2", 90100.0, at(1), |_| {});
    assert_eq!((r[0].id.as_str(), how(&r[0])), ("s1", (Some(Outcome::NotCleared), Some(Why::GivenUp))));
}

#[test]
fn a_run_seen_from_the_middle_says_so() {
    let mut t = Tracker::default();
    assert!(t.sim_level("s1", 1.0, at(4), |_| {})[0].start_not_seen);
    let mut t = Tracker::default();
    let r = t.sim_over("s1", 1.0, true, 700.0, |_| {});
    assert_eq!((r[0].start_not_seen, r[0].result), (true, Some(Outcome::Cleared)));
}

#[test]
fn a_closing_screen_without_a_victory_is_not_cleared_until_a_look_says_otherwise() {
    let mut t = sim(5);
    assert_eq!(how(&t.sim_over("x", 2000.0, false, 400.0, |_| {})[0]), (Some(Outcome::NotCleared), Some(Why::Settled)));
    assert!(t.sim_over("x", 2030.0, false, 400.0, |_| {}).is_empty());
    let r = t.sim_over("x", 2060.0, true, 400.0, |_| {});
    assert_eq!((r[0].id.as_str(), r[0].result), ("s1", Some(Outcome::Cleared)));
    assert!(t.sim_over("x", 2090.0, false, 400.0, |_| {}).is_empty(), "a victory read once stays one");
}
