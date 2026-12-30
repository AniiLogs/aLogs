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
    Screen { cleared: stars >= 20 && time < 180.0, time_s: Some(time), limit_s: 180.0, stars: Some(stars), star_cap: Some(20), ended_by_leader: false, score: None, week: None, two_bosses: false }
}

/// The same with its points, in a week with one boss.
fn points(time: f64, cap: i64, score: i64) -> Screen {
    Screen { cleared: time < 180.0, stars: Some(cap), star_cap: Some(cap), score: Some(score), week: Some(4001), ..screen(time, cap) }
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
        (Screen { ended_by_leader: true, ..screen(95.0, 20) }, (Some(Outcome::Cleared), Some(Why::Leader))),
        // full stars with no time left: the boss may have gone down in the last second
        (screen(180.0, 20), unclear),
        (Screen { stars: None, ..screen(70.0, 5) }, unclear),
        (Screen { time_s: None, ..screen(70.0, 5) }, unclear),
    ] {
        let mut t = over(0.05);
        let runs = t.screens_read("a", 1062.0, Some(&s), |r| r.score = Some(7));
        assert_eq!(runs.len(), 1);
        assert_eq!(how(&runs[0]), want, "{s:?}");
        assert_eq!(runs[0].score, Some(7));
        assert_eq!(runs[0].id, "a");
    }
}

/// The game gives the last points only when the boss goes down: they say what the time and the stars can't.
#[test]
fn the_points_say_whether_the_boss_went_down() {
    let (time, early, unclear) = ((Outcome::NotCleared, Some(Why::Time)), (Outcome::NotCleared, Some(Why::Early)), (Outcome::Unknown, Some(Why::Unclear)));
    let (down, by_leader) = ((Outcome::Cleared, None), (Outcome::Cleared, Some(Why::Leader)));
    let left_by = |s: Screen| Screen { ended_by_leader: true, ..s };
    for (s, want) in [
        // down, also in the last second
        (points(95.0, 20, 25_000), down),
        (points(180.0, 20, 25_000), down),
        (points(180.0, 40, 50_000), down),
        (points(180.0, 20, 31_234), down),
        (Screen { time_s: None, cleared: false, ..points(0.0, 20, 25_000) }, down),
        // alive
        (points(180.0, 20, 22_500), time),
        (points(180.0, 40, 45_000), time),
        (points(177.0, 20, 22_210), early),
        (points(177.0, 40, 40_000), early),
        (left_by(points(95.0, 20, 20_400)), by_leader),
        (left_by(points(180.0, 20, 20_400)), time),
        (points(0.0, 20, 20_400), unclear),
        // points that can't be: as without them
        (points(180.0, 20, 23_700), unclear),
        (points(95.0, 20, 24_999), down),
        (points(95.0, 20, 2_250), down),
        (Screen { score: None, ..points(180.0, 20, 0) }, unclear),
        // where they mean something else, or nobody knows: the same
        (Screen { week: Some(3012), ..points(180.0, 20, 20_400) }, unclear),
        (Screen { week: None, ..points(180.0, 20, 20_400) }, unclear),
        (Screen { two_bosses: true, ..points(180.0, 20, 20_400) }, unclear),
        (Screen { two_bosses: true, ..points(180.0, 40, 50_000) }, unclear),
        (Screen { week: Some(4004), ..points(180.0, 40, 50_000) }, unclear),
        (Screen { week: Some(6000), ..points(180.0, 40, 50_000) }, unclear),
        (Screen { week: Some(4004), ..points(180.0, 20, 25_000) }, down),
        (Screen { star_cap: Some(20), ..points(180.0, 40, 50_000) }, unclear),
        // without all the stars nothing changes
        (Screen { cleared: false, stars: Some(12), ..points(95.0, 20, 12_000) }, early),
        (Screen { cleared: true, stars: Some(26), ..points(95.0, 40, 26_454) }, early),
    ] {
        assert_eq!(by_screen(&s, Some(0.05)), want, "{s:?}");
    }
}

/// A look that didn't read the points goes by those of the look before.
#[test]
fn points_read_once_count_for_the_next_look() {
    let mut t = over(0.17);
    let look = |s: &Screen| { let score = s.score; move |r: &mut Run| if score.is_some() { r.score = score } };
    let first = points(177.0, 20, 22_210);
    assert_eq!(how(&t.screens_read("a", 1062.0, Some(&first), look(&first))[0]), (Some(Outcome::NotCleared), Some(Why::Early)));
    let next = Screen { score: None, ..first };
    assert!(t.screens_read("a", 1062.5, Some(&next), look(&next)).is_empty());
    // and the health left is gone once they say so
    let mut t = over(0.05);
    let down = points(180.0, 20, 25_000);
    let r = &t.screens_read("a", 1062.0, Some(&down), look(&down))[0];
    assert_eq!((how(r), r.left), ((Some(Outcome::Cleared), None), Some(0.0)));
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
    let left = |t: &mut Tracker, at: f64| t.area_left(at, false).pop().map(|r| how(&r)).unwrap();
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
    // 12% left and nobody looked for 12 s: at that pace it can have gone down
    assert_eq!(left(&mut over(0.12), 1071.0), unknown);
    // the area changes while the fight is still followed: nothing is decided
    let mut t = Tracker::default();
    t.fight_started(start("a", 1000.0));
    assert!(t.area_left(1002.0, false).is_empty());
}

#[test]
fn a_result_screen_read_after_the_area_was_left_counts() {
    let mut t = over(0.5);
    assert_eq!(t.area_left(1062.0, false)[0].result, Some(Outcome::NotCleared));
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
    let (_, ended) = Tracker::left_open(&[open]);
    assert_eq!(how(&ended[0]), (Some(Outcome::Unknown), Some(Why::NotWatching)));
    assert_eq!(ended[0].ended, None, "nobody saw when");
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
    // on its last level it may have been won unseen, on the one before that as well if that was missed too
    assert_eq!(ends(&mut sim(8), at(1)), (Some(Outcome::Unknown), Some(Why::NoResult)));
    assert_eq!(ends(&mut sim(7), at(1)), (Some(Outcome::Unknown), Some(Why::NoResult)));
    assert_eq!(ends(&mut sim(6), at(1)), (Some(Outcome::NotCleared), Some(Why::GivenUp)));
    // the meter took no looks for a while (the PC slept)
    let mut t = sim(5);
    t.tick(1100.0);
    t.tick(1101.0);
    t.tick(1102.0 + GAP_S);
    assert_eq!(ends(&mut t, at(1)), (Some(Outcome::Unknown), Some(Why::NotWatching)));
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
    let (left, ended) = Tracker::left_open(&[open.remove(0)]);
    assert!(ended.is_empty(), "it may still be there in the game");
    let mut t = Tracker::default();
    assert!(t.resume_sim(left.unwrap()).0.is_empty());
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

// ---- Pathfinder Challenges (events as the meter's reader will give them) ----

fn duel(id: &str, at: f64) -> Duel {
    Duel { id: id.into(), at, npc: Boss { id: Some("1".into()), name: Some("Made-up Challenger".into()) }, version: Some(3), level: Some(65), team: vec![] }
}

fn duel_end(at: f64, result: DuelResult) -> DuelEnd {
    DuelEnd { at, result, time_s: Some(80.0), own_time_s: Some(80.4), paused_s: Some(3.0), watched: true, picture: None }
}

#[test]
fn a_duel_is_an_attempt_and_ends_as_the_game_says() {
    for (result, want) in [
        (DuelResult::Won, (Some(Outcome::Cleared), None)),
        (DuelResult::Lost, (Some(Outcome::NotCleared), Some(Why::Lost))),
        (DuelResult::TimedOut, (Some(Outcome::NotCleared), Some(Why::Time))),
        (DuelResult::Left, (Some(Outcome::NotCleared), Some(Why::Left))),
        (DuelResult::Unknown, (Some(Outcome::Unknown), Some(Why::NoResult))),
    ] {
        let mut t = Tracker::default();
        assert!(t.duel_started(duel("d1", 100.0))[0].result.is_none());
        assert!(t.duel_started(duel("d1", 100.0)).is_empty(), "told twice");
        let r = t.duel_over(duel("d1", 100.0), duel_end(190.0, result));
        assert_eq!((r.len(), how(&r[0])), (1, want));
        assert_eq!(r[0].time_s.is_some(), result == DuelResult::Won, "only a win has a time");
        assert_eq!((r[0].kind.as_str(), r[0].version, r[0].boss_level, r[0].ended), (alogs_history::PATHFINDER, Some(3), Some(65), Some(190.0)));
    }
}

#[test]
fn a_retry_is_another_attempt_and_a_later_word_corrects_one() {
    let mut t = Tracker::default();
    t.duel_started(duel("d1", 100.0));
    // begun again, and nobody saw how the first one ended
    let r = t.duel_started(duel("d2", 200.0));
    assert_eq!(r.iter().map(|r| (r.id.as_str(), r.result)).collect::<Vec<_>>(), [("d1", Some(Outcome::Unknown)), ("d2", None)]);
    assert_eq!(t.duel_over(duel("d2", 200.0), duel_end(290.0, DuelResult::Unknown))[0].result, Some(Outcome::Unknown));
    // what is known stays when the later word doesn't have it
    let r = t.duel_over(Duel { version: None, level: None, npc: Boss::default(), ..duel("d2", 200.0) }, duel_end(290.0, DuelResult::Won));
    assert_eq!((r[0].result, r[0].version, r[0].boss.name.as_deref()), (Some(Outcome::Cleared), Some(3), Some("Made-up Challenger")));
    assert!(t.duel_over(duel("d2", 200.0), duel_end(290.0, DuelResult::Won)).is_empty(), "nothing new");
}

#[test]
fn a_duel_cut_off_is_unknown_and_one_never_begun_here_isnt_taken() {
    let mut t = Tracker::default();
    t.duel_started(duel("d1", 100.0));
    assert_eq!(how(&t.stop_watching(130.0)[0]), (Some(Outcome::Unknown), Some(Why::NotWatching)));
    // its end comes after another character signed in
    assert!(t.duel_over(duel("d1", 100.0), duel_end(190.0, DuelResult::Won)).is_empty());
    // one that was over isn't touched by aLogs closing
    t.duel_started(duel("d2", 200.0));
    t.duel_over(duel("d2", 200.0), duel_end(290.0, DuelResult::Won));
    assert!(t.stop_watching(300.0).is_empty());
    let mut half = duel_end(290.0, DuelResult::Won);
    half.watched = false;
    t.duel_started(duel("d3", 400.0));
    let r = t.duel_over(duel("d3", 400.0), half);
    assert_eq!((r[0].start_not_seen, r[0].result), (true, Some(Outcome::Cleared)));
}

#[test]
fn a_title_read_anew_gives_the_attempt_its_boss() {
    let other = |id: &str, at: f64| FightStart { boss: Boss { id: Some("2".into()), name: Some("The Right One".into()) }, boss_level: 80, ..start(id, at) };
    let mut t = Tracker::default();
    t.fight_started(start("a", 1000.0));
    t.fight_ended(FightEnd { hit: false, ..end(1003.0, 1.0) });
    // (nobody had hit it: that attempt is taken out, the next one is the first)
    let r = t.fight_started(other("b", 1003.0));
    assert_eq!((r.len(), r[0].boss.id.as_deref()), (1, Some("2")));

    let mut t = over(0.9);
    t.fight_started(other("b", 1061.0));
    let (r, _) = t.fight_ended(FightEnd { from_top: false, ..end(1100.0, 0.4) });
    assert_eq!((r.len(), r[0].id.as_str(), r[0].boss.id.as_deref(), r[0].boss_level), (1, "a", Some("2"), Some(80)));

    // a new attempt at another boss: each keeps its own
    let mut t = over(0.9);
    t.fight_started(other("b", 1061.0));
    let (r, _) = t.fight_ended(end(1100.0, 0.4));
    assert_eq!(r.iter().map(|r| r.boss.id.as_deref().unwrap()).collect::<Vec<_>>(), ["1", "2"]);
}

#[test]
fn another_training_is_another_run() {
    let named = |n: &'static str| move |r: &mut Run| r.boss.name = Some(n.into());
    let mut t = Tracker::default();
    t.sim_level("s1", 1000.0, at(1), named("One"));
    assert!(t.sim_level("s2", 1100.0, at(1), named("One")).is_empty(), "looks the same: taken for one");
    let r = t.sim_level("s3", 1200.0, at(1), named("Two"));
    assert_eq!(r.iter().map(|r| (r.id.as_str(), r.result)).collect::<Vec<_>>(), [("s1", Some(Outcome::NotCleared)), ("s3", None)]);

    // a run left open, and aLogs comes back to another training's victory
    let mut t = Tracker::default();
    let mut left = Run::new("s1".into(), alogs_history::SIM, 1.0);
    left.boss.name = Some("One".into());
    t.resume_sim(left);
    let r = t.sim_over("s9", 9000.0, true, 700.0, named("Two"));
    assert_eq!(r.iter().map(|r| (r.id.as_str(), r.result, r.start_not_seen)).collect::<Vec<_>>(), [("s1", Some(Outcome::Unknown), false), ("s9", Some(Outcome::Cleared), true)]);

    // watched all along, the closing screen has the last word on the name
    let mut t = Tracker::default();
    t.sim_level("s1", 1000.0, at(1), named("Misread"));
    let r = t.sim_over("s9", 1700.0, true, 700.0, named("One"));
    assert_eq!((r.len(), r[0].id.as_str(), r[0].boss.name.as_deref()), (1, "s1", Some("One")));
}

#[test]
fn a_kind_switched_off_ends_only_its_own() {
    let mut t = Tracker::default();
    t.fight_started(start("a", 1000.0));
    t.duel_started(duel("d1", 1000.0));
    assert_eq!(t.stop_kind(alogs_history::PATHFINDER, 1010.0).iter().map(|r| r.id.as_str()).collect::<Vec<_>>(), ["d1"]);
    assert_eq!(t.fight_ended(end(1060.0, 0.5)).0.len(), 1);
}

#[test]
fn full_stars_at_the_end_of_the_clock_are_no_clear_with_health_left() {
    // (the stars are full from half the boss's health on)
    for (left, want) in [(0.4, (Some(Outcome::NotCleared), Some(Why::Time))), (0.1, (Some(Outcome::NotCleared), Some(Why::Time))), (0.09, (Some(Outcome::Unknown), Some(Why::Unclear))), (0.0, (Some(Outcome::Unknown), Some(Why::Unclear)))] {
        let runs = over(left).screens_read("a", 1062.0, Some(&screen(180.0, 20)), |_| {});
        assert_eq!(how(&runs[0]), want, "{left}");
    }
    // a time that makes no sense says nothing
    assert_eq!(how(&over(0.4).screens_read("a", 1062.0, Some(&Screen { cleared: false, ..screen(0.0, 20) }), |_| {})[0]), (Some(Outcome::Unknown), Some(Why::Unclear)));
}

/// The first digit of the level counter dropped (11/16 read as 1/16, 14/16 as 4/16): still the same run.
#[test]
fn a_level_misread_doesnt_split_a_sim_run() {
    let of16 = |n: i64| Level { n, of: 16 };
    let at_level = |n: i64| {
        let mut t = Tracker::default();
        (1..=n).for_each(|i| drop(t.sim_level("s1", 1000.0 + i as f64, of16(i), |_| {})));
        t
    };
    for (kept, read) in [(11, 1), (10, 1), (14, 4), (16, 6)] {
        let mut t = at_level(kept);
        assert!(t.sim_level("s2", 2000.0, of16(read), |_| {}).is_empty(), "{kept} read as {read}: not known yet");
        assert!(t.sim_level("s3", 2010.0, of16(kept), |_| {}).is_empty());
        let r = t.sim_over("x", 2100.0, true, 900.0, |_| {});
        assert_eq!((r.len(), r[0].id.as_str(), r[0].result), (1, "s1", Some(Outcome::Cleared)));
    }
    // it was another run after all: the next level says so, and it began when the counter went back
    let mut t = at_level(11);
    t.sim_level("s2", 2000.0, of16(1), |_| {});
    let r = t.sim_level("s3", 2060.0, of16(2), |_| {});
    assert_eq!(r.iter().map(|r| (r.id.as_str(), r.at, how(r))).collect::<Vec<_>>(), [("s1", 1001.0, (Some(Outcome::NotCleared), Some(Why::GivenUp))), ("s2", 2000.0, (None, None))]);
    assert_eq!((r[0].ended, r[1].level, r[1].start_not_seen), (Some(2000.0), Some(of16(2)), false));
    // Training Details just before it: no doubt
    let mut t = at_level(11);
    assert_eq!(t.sim_level("s2", 2000.0, of16(1), |r| r.boss.name = Some("Made-up Training".into())).len(), 2);
    // a level the misreading can't give
    assert_eq!(at_level(14).sim_level("s2", 2000.0, of16(2), |_| {}).len(), 2);
}

#[test]
fn a_run_read_from_the_file_after_its_next_level_was_seen_is_one() {
    let mut left = Run::new("s1".into(), alogs_history::SIM, 1.0);
    left.level = Some(at(5));
    let mut t = Tracker::default();
    t.sim_level("s2", 900.0, at(6), |_| {});
    let (runs, none) = t.resume_sim(left.clone());
    assert_eq!((runs.len(), runs[0].id.as_str(), runs[0].at, runs[0].level, runs[0].start_not_seen, none.as_deref()), (1, "s1", 1.0, Some(at(6)), false, Some("s2")));
    assert_eq!(t.sim_level("s3", 950.0, at(7), |_| {})[0].id, "s1");
    // one that begins at its first level is another
    let mut t = Tracker::default();
    t.sim_level("s2", 900.0, at(1), |_| {});
    let (runs, none) = t.resume_sim(left);
    assert_eq!((runs[0].id.as_str(), how(&runs[0]), none), ("s1", (Some(Outcome::Unknown), Some(Why::NotWatching)), None));
}

#[test]
fn a_poorer_look_at_a_screen_that_came_back_takes_no_result_away() {
    let mut t = over(0.0);
    assert_eq!(t.screens_read("a", 1062.0, Some(&screen(95.0, 20)), |r| r.score = Some(4321))[0].result, Some(Outcome::Cleared));
    // caught in the fade: nothing read, or too few stars
    assert!(t.screens_read("a", 1100.0, Some(&Screen { stars: None, ..screen(95.0, 0) }), |_| {}).is_empty());
    assert!(t.screens_read("a", 1100.5, Some(&screen(95.0, 2)), |r| (r.stars, r.score) = (Some(2), Some(1))).is_empty());
    // a run that wasn't cleared keeps that too, and what a better look says still counts
    let mut t = over(0.5);
    t.screens_read("a", 1062.0, Some(&screen(60.0, 3)), |_| {});
    assert!(t.screens_read("a", 1100.0, Some(&Screen { time_s: None, ..screen(0.0, 3) }), |_| {}).is_empty());
    assert_eq!(t.screens_read("a", 1100.5, Some(&screen(60.0, 20)), |_| {})[0].result, Some(Outcome::Cleared));
    // the looks at one appearance correct each other
    let mut t = over(0.5);
    t.screens_read("a", 1062.0, Some(&screen(60.0, 20)), |_| {});
    assert_eq!(t.screens_read("a", 1062.5, Some(&screen(60.0, 2)), |_| {})[0].result, Some(Outcome::NotCleared));
}

/// The first look misread the time. The next one reads all of it, and what it says is "nobody knows": that counts.
#[test]
fn a_whole_look_corrects_the_first_one_to_unknown() {
    let whole = Screen { cleared: false, ..screen(180.0, 20) };
    let first = |t: &mut Tracker| assert_eq!(how(&t.screens_read("a", 1062.0, Some(&screen(60.0, 20)), |_| {})[0]), (Some(Outcome::Cleared), None));
    let mut t = over(0.05);
    first(&mut t);
    let r = t.screens_read("a", 1062.5, Some(&whole), |r| r.time_s = Some(180.0));
    assert_eq!((how(&r[0]), r[0].time_s), ((Some(Outcome::Unknown), Some(Why::Unclear)), Some(180.0)));
    // but not one that read only a part, nor one much later
    for (at, look) in [(1062.5, Screen { time_s: None, ..whole.clone() }), (1062.5, Screen { star_cap: None, ..whole.clone() }), (1200.0, whole)] {
        let mut t = over(0.05);
        first(&mut t);
        assert!(t.screens_read("a", at, Some(&look), |_| {}).iter().all(|r| r.result == Some(Outcome::Cleared)), "{at} {look:?}");
    }
}

/// How many stars there were by then wasn't seen: full ones would be a clear.
#[test]
fn a_fight_the_leader_ended_without_its_result_screen_is_unknown() {
    assert_eq!(how(&over(0.5).area_left(1062.0, true)[0]), (Some(Outcome::Unknown), Some(Why::NoResult)));
}

#[test]
fn the_sim_run_going_on_ends_as_its_kind_is_switched_off() {
    let mut t = sim(5);
    let r = t.switched_off(alogs_history::SIM, 2000.0);
    assert_eq!((r.len(), how(&r[0]), r[0].ended), (1, (Some(Outcome::Unknown), Some(Why::NotWatching)), Some(2000.0)));
    assert_eq!(t.sim_level("s2", 2100.0, at(6), |_| {}).len(), 1, "seen again it is another");
}

/// The first look said cleared, and that was wrong: what the bar said of the boss's health counts again.
#[test]
fn a_corrected_clear_doesnt_keep_its_nothing_left() {
    let mut t = over(0.5);
    assert_eq!(t.screens_read("a", 1062.0, Some(&screen(60.0, 20)), |_| {})[0].left, Some(0.0));
    let r = t.screens_read("a", 1062.5, Some(&screen(60.0, 2)), |_| {});
    assert_eq!((r[0].result, r[0].left), (Some(Outcome::NotCleared), Some(0.5)));
    // full stars, and no time left on the clock after all
    let mut t = over(0.5);
    t.screens_read("a", 1062.0, Some(&screen(60.0, 20)), |_| {});
    let r = t.screens_read("a", 1062.5, Some(&Screen { cleared: false, ..screen(180.0, 20) }), |_| {});
    assert_eq!((how(&r[0]), r[0].left), ((Some(Outcome::NotCleared), Some(Why::Time)), Some(0.5)));
}

/// The counter went from 11/16 to 1/16 and the closing screen came: that was another run, given up on its first level.
#[test]
fn a_run_ended_on_its_first_level_isnt_put_on_the_one_before() {
    let of16 = |n: i64| Level { n, of: 16 };
    let mut t = Tracker::default();
    (1..=11).for_each(|i| drop(t.sim_level("s1", 1000.0 + i as f64, of16(i), |_| {})));
    assert!(t.sim_level("s2", 2000.0, of16(1), |_| {}).is_empty());
    let r = t.sim_over("x", 2100.0, false, 90.0, |r| r.boss.name = Some("Made-up Training".into()));
    let last = |id: &str| r.iter().rev().find(|r| r.id == id).unwrap();
    assert_eq!((how(last("s1")), last("s1").level, last("s1").boss.name.clone()), ((Some(Outcome::NotCleared), Some(Why::GivenUp)), Some(of16(11)), None));
    assert_eq!((how(last("s2")), last("s2").time_s, last("s2").level), ((Some(Outcome::NotCleared), Some(Why::Settled)), Some(90.0), Some(of16(1))));
}

#[test]
fn a_run_read_late_from_the_file_is_never_there_twice() {
    // left on its first level, and there it goes on
    let mut left = Run::new("s1".into(), alogs_history::SIM, 1.0);
    left.level = Some(at(1));
    let mut t = Tracker::default();
    t.sim_level("s2", 900.0, at(1), |_| {});
    let (runs, none) = t.resume_sim(left);
    assert_eq!((runs.len(), runs[0].id.as_str(), runs[0].at, runs[0].result, none.as_deref()), (1, "s1", 1.0, None, Some("s2")));
    // only its Victory was seen before the file came
    let mut left = Run::new("s1".into(), alogs_history::SIM, 1.0);
    (left.level, left.difficulty) = (Some(at(5)), Some("Hard".into()));
    let mut t = Tracker::default();
    t.sim_over("s9", 900.0, true, 700.0, |r| r.boss.name = Some("Made-up Training".into()));
    let (runs, none) = t.resume_sim(left);
    let r = &runs[0];
    assert_eq!((runs.len(), r.id.as_str(), r.at, r.result, r.start_not_seen, none.as_deref()), (1, "s9", 1.0, Some(Outcome::Cleared), false, Some("s1")));
    assert_eq!((r.level.map(|l| l.n == l.of), r.difficulty.as_deref(), r.boss.name.as_deref()), (Some(true), Some("Hard"), Some("Made-up Training")));
    // it went on for some levels and was won before the file came
    let went_on = |kept: i64, seen: std::ops::RangeInclusive<i64>, won: bool| {
        let mut left = Run::new("s1".into(), alogs_history::SIM, 1.0);
        left.level = Some(at(kept));
        let mut t = Tracker::default();
        for n in seen {
            t.sim_level("s9", 800.0 + n as f64, at(n), |_| {});
        }
        t.sim_over("s9", 900.0, won, 700.0, |_| {});
        t.resume_sim(left)
    };
    let (runs, none) = went_on(5, 6..=8, true);
    assert_eq!((runs.len(), runs[0].id.as_str(), runs[0].at, runs[0].result, runs[0].start_not_seen, none.as_deref()), (1, "s9", 1.0, Some(Outcome::Cleared), false, Some("s1")));
    // (one that was further on already is another run)
    let (runs, none) = went_on(5, 2..=3, false);
    assert_eq!((runs.len(), runs[0].id.as_str(), none), (1, "s1", None));
}
