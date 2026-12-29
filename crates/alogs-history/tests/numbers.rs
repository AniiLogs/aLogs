//! Earlier runs taken over, the numbers shown, and the CSV.

use alogs_history::import::{earlier_runs, facts, fight_id};
use alogs_history::run::{Outcome, Run, Why};
use alogs_history::stats::{csv, groups, totals};
use alogs_history::{Choice, INTERLINK, KINDS, SIM, State};
use serde_json::{Value, json};
use std::fs;
use std::path::PathBuf;

fn summary(uid: &str, started: &str, stars: i64, time: i64) -> Value {
    json!({
        "boss": "Made-up Boss", "puppetId": "2101", "level": 70, "uid": uid, "cycle": "c1", "started": started, "bossrush": true,
        "meter": {"max_hp": 1000, "damage": 750, "seconds": 91.0, "dps": 8, "tracked_from_start": true, "time_limit_s": null},
        "result": {"rating_stars": stars, "star_cap": 20, "score": 1234, "time_s": time, "cleared": stars >= 20 && time < 180, "ended_by_leader": false,
            "new_best": true, "screenshot": "logs/screens/r.jpg",
            "players": [{"slot": 0, "name": "One", "self": true, "stat": "DMG Dealt", "value": 500}, {"slot": 1, "name": "Two", "value": 250}]},
        "battle_data": {"players": [{"slot": 0, "name": "Two", "avg_dps": 3}, {"slot": 1, "name": "One", "avg_dps": 5}], "screenshot": "logs/battle_data/b.jpg"},
        "party": [{"slot": 0, "name": "One", "aniimo": "Celestis", "cp": 3000}],
        "submit": true, "sent": true, "late_until": 5.0
    })
}

fn unix(t: &str) -> Option<f64> {
    t.get(17..19)?.parse::<f64>().ok().map(|s| 1000.0 + s)
}

#[test]
fn earlier_runs_are_taken_over_for_their_own_character() {
    let d = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("history-import");
    let _ = fs::remove_dir_all(&d);
    fs::create_dir_all(d.join("logs/fights")).unwrap();
    let put = |name: &str, v: &Value| fs::write(d.join("logs/fights").join(name), v.to_string()).unwrap();
    put("20270115_080003_MadeupBoss.json", &summary("1", "2027-01-15 08:00:03", 20, 95));
    put("20270115_080001_MadeupBoss.json", &summary("1", "2027-01-15 08:00:01", 7, 180));
    put("20270115_080002_MadeupBoss.json", &summary("2", "2027-01-15 08:00:02", 20, 95));
    let mut world = summary("1", "2027-01-15 08:00:04", 20, 95);
    world["bossrush"] = json!(false);
    put("20270115_080004_World.json", &world);
    fs::write(d.join("logs/fights/20270115_080005_Torn.json"), "{\"boss\": \"Ma").unwrap();
    fs::write(
        d.join("logs/sim_runs.csv"),
        "time,uid,trial,difficulty,time_s,screenshot\r\n2027-01-15 08:00:09,1,Made-up Training,Hard,325,\r\n2027-01-15 08:00:10,None,Made-up Training,Hard,325,\r\n",
    )
    .unwrap();
    let runs = earlier_runs(&d, "1", 180.0, unix);
    let got: Vec<_> = runs.iter().map(|r| (r.id.as_str(), r.kind.as_str(), r.result.unwrap(), r.why)).collect();
    assert_eq!(
        got,
        [
            ("i20270115_080001", INTERLINK, Outcome::NotCleared, Some(Why::Time)),
            ("i20270115_080003", INTERLINK, Outcome::Cleared, None),
            ("s20270115080009", SIM, Outcome::Cleared, None),
        ]
    );
    assert!(runs.iter().all(|r| r.earlier));
    assert_eq!(earlier_runs(&d, "3", 180.0, unix), vec![]);
}

#[test]
fn a_summary_gives_its_facts_by_name_and_nothing_of_sending() {
    let mut r = Run::new(fight_id("20270115_080003_MadeupBoss"), INTERLINK, 1.0);
    facts(&summary("1", "2027-01-15 08:00:03", 20, 95), &mut r);
    assert_eq!((r.boss.id.as_deref(), r.boss.name.as_deref(), r.week.as_deref()), (Some("2101"), Some("Made-up Boss"), Some("c1")));
    assert_eq!((r.time_s, r.damage, r.team_dps, r.left, r.stars), (Some(95.0), Some(750), Some(8), Some(0.25), Some(20)));
    let one = &r.party[0];
    assert_eq!((one.me, one.dps, one.value, one.aniimo.as_deref(), one.cp), (true, Some(5), Some(500), Some("Celestis"), Some(3000)));
    assert_eq!((r.party[1].dps, r.party[1].aniimo.as_deref()), (Some(3), None));
    let line = serde_json::to_string(&r).unwrap();
    for word in ["submit", "sent", "late_until", "new_best", "uid"] {
        assert!(!line.contains(word), "{word}: {line}");
    }
}

fn done(id: &str, at: f64, result: Option<Outcome>, time: f64) -> Run {
    let mut r = Run::new(id.into(), INTERLINK, at);
    r.boss.id = Some("1".into());
    r.time_s = Some(time);
    r.result = result;
    r
}

#[test]
fn the_share_of_clears_leaves_out_what_isnt_known() {
    use Outcome::*;
    let mut old = done("old", 1.0, Some(Cleared), 200.0);
    old.earlier = true;
    let runs = [
        old,
        done("a", 2.0, Some(NotCleared), 20.0),
        done("b", 3.0, Some(Cleared), 99.0),
        done("c", 4.0, Some(Cleared), 88.0),
        done("d", 5.0, Some(Unknown), 5.0),
        done("e", 6.0, None, 5.0),
        done("f", 7.0, Some(NotCleared), 30.0),
    ];
    let t = totals(&runs);
    assert_eq!((t.attempts, t.cleared, t.not_cleared, t.unknown, t.open, t.earlier), (7, 3, 2, 1, 1, 1));
    assert_eq!(t.share, Some(0.5));
    assert_eq!((t.best_time_s, t.best_run.as_deref()), (Some(88.0), Some("c")));
    assert_eq!(totals(&[]).share, None);
}

#[test]
fn trainings_of_different_difficulties_are_apart() {
    let mk = |id: &str, at: f64, d: &str| {
        let mut r = Run::new(id.into(), SIM, at);
        r.boss.name = Some("Made-up Training".into());
        r.difficulty = Some(d.into());
        r
    };
    let g = groups(&[mk("a", 1.0, "Hard"), mk("b", 3.0, "Easy"), mk("c", 2.0, "Hard")]);
    assert_eq!(g.iter().map(|g| (g.difficulty.as_deref().unwrap(), g.totals.attempts)).collect::<Vec<_>>(), [("Easy", 1), ("Hard", 2)]);
}

#[test]
fn the_csv_has_a_line_a_run_and_no_formulas() {
    let mut r = done("a", 2.0, Some(Outcome::NotCleared), 20.0);
    r.why = Some(Why::Time);
    r.boss.name = Some("=1+1".into());
    let text = csv(&[r], |t| format!("t{t}"));
    let mut lines = text.lines();
    let head = lines.next().unwrap().split(',').count();
    let row = lines.next().unwrap();
    assert_eq!(row.split(',').count(), head);
    assert!(row.starts_with("t2,") && row.contains("not_cleared,time") && row.contains(",'=1+1,"), "{row}");
}

#[test]
fn only_kinds_alogs_can_read_are_recorded() {
    let all = Choice::default();
    for k in KINDS {
        assert_eq!(all.records(k.id), k.state == State::Recorded, "{}", k.id);
    }
    let c = Choice { on: true, off: vec![SIM.into()] };
    assert!(c.records(INTERLINK) && !c.records(SIM) && c.records_any());
    assert!(!Choice { on: false, off: vec![] }.records_any());
}

#[test]
fn a_challengers_versions_are_apart() {
    let mk = |id: &str, version: Option<i64>, level: Option<i64>| {
        let mut r = Run::new(id.into(), alogs_history::PATHFINDER, 1.0);
        r.boss.id = Some("1".into());
        (r.version, r.boss_level) = (version, level);
        r
    };
    let g = groups(&[mk("a", Some(3), Some(65)), mk("b", Some(3), None), mk("c", Some(1), Some(25)), mk("d", None, Some(65)), mk("e", None, Some(50)), mk("f", None, None)]);
    assert_eq!(g.iter().map(|g| g.totals.attempts).collect::<Vec<_>>(), [2, 1, 1, 1, 1]);
}
