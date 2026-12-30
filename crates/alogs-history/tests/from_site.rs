//! Runs of the site against the record: which is which, what is missing, and what they become. Made up, all of it.

use alogs_history::from_site::{Clock, Here, Missing, Theirs, missing, read};
use alogs_history::run::{Outcome, Run, Why};
use alogs_history::store::Page;
use alogs_history::{Choice, INTERLINK, Place, RESULT_PICTURE, SIM};
use serde_json::{Value, json};
use std::collections::HashSet;
use std::path::PathBuf;

/// A PC on UTC: 20260101HHMMSS and back.
const DAY: f64 = 1_767_225_600.0;
fn digits(t: f64) -> String {
    let s = (t - DAY) as i64;
    format!("20260101{:02}{:02}{:02}", s / 3600, s / 60 % 60, s % 60)
}
fn unix(d: &str) -> Option<f64> {
    let n = |r: std::ops::Range<usize>| d.get(r)?.parse::<f64>().ok();
    (d.starts_with("20260101")).then_some(DAY + n(8..10)? * 3600.0 + n(10..12)? * 60.0 + n(12..14)?)
}
fn clock<'a>() -> Clock<'a> {
    Clock { digits: &digits, unix: &unix }
}

fn fight(stamp: &str, more: Value) -> Value {
    let at = unix(&stamp.replace('_', "")).unwrap();
    let mut v = json!({ "id": format!("a-{stamp}"), "clientRunId": format!("{stamp}_Made_Up"), "kind": "interlink_run", "at": at, "week": "9001",
        "boss": { "id": "1", "name": "Made-up Boss", "level": 75 }, "second": { "id": "", "name": "" }, "trial": null, "difficulty": null,
        "timeS": 100.0, "timeLimitS": 180, "cleared": true, "score": 27500, "stars": 20, "starCap": 20, "endedByLeader": false, "fromStart": true, "damage": 5_000_000,
        "players": [{ "name": "Ann", "self": true, "ai": false, "stat": "Damage dealt", "value": 900, "avgDps": 40, "breakValue": 3, "damageTaken": 2, "heal": 1 },
                    { "name": "Ben", "self": false, "ai": false, "stat": null, "value": null, "avgDps": null, "breakValue": null, "damageTaken": null, "heal": null }],
        "lineup": [{ "slot": 1, "name": "Ben", "self": false, "ai": false, "aniimo": "Rookey", "aniimoLevel": 60, "cp": 1234, "team": [] }],
        "team": ["Sherro", "Rookey"], "pictures": ["result", "battle"], "link": "https://aniilogs.app/leaderboard/?mode=interlink&run=x" });
    v.as_object_mut().unwrap().extend(more.as_object().cloned().unwrap_or_default());
    v
}

fn win(at: f64, time: f64) -> Value {
    json!({ "id": format!("s-{at}-{time}"), "clientRunId": format!("sim-100-{at}"), "kind": "sim_run", "at": at, "trial": "Made-up Training", "difficulty": "Hard", "timeS": time,
        "cleared": true, "team": ["Rookey"], "pictures": ["result", "battle"], "players": [], "lineup": [] })
}

fn all(list: &[Value]) -> Vec<Theirs> {
    list.iter().map(|v| read(v, &clock()).unwrap()).collect()
}

fn here(runs: Vec<Run>) -> Here {
    Here { runs, gone: HashSet::new(), pictures: HashSet::new(), since: f64::INFINITY }
}

fn ids(m: &Missing) -> Vec<&str> {
    m.runs.iter().map(|r| r.id.as_str()).collect()
}

fn sim(id: &str, at: f64, time: f64, earlier: bool) -> Run {
    let mut r = Run::new(id.into(), SIM, at);
    (r.earlier, r.time_s) = (earlier, Some(time));
    r.end(if earlier { at } else { at + time + 30.0 }, Outcome::Cleared, None);
    r
}

#[test]
fn a_run_of_the_site_is_told_by_the_records_own_rules() {
    let t = read(&fight("20260101_080000", json!({})), &clock()).unwrap();
    let r = &t.run;
    assert_eq!((r.id.as_str(), r.kind.as_str(), r.at, r.earlier, r.from_site), ("i20260101_080000", INTERLINK, DAY + 28800.0, true, true));
    assert_eq!((r.result, r.why, r.left, r.team_dps, r.boss_level, r.week.as_deref()), (Some(Outcome::Cleared), None, Some(0.0), Some(50_000), Some(75), Some("9001")));
    assert_eq!((r.party[0].me, r.party[0].dps, r.party[0].brk, r.party[1].dps, r.party[1].aniimo.as_deref(), r.party[1].cp), (true, Some(40), Some(3), None, Some("Rookey"), Some(1234)));
    assert!(r.partner.is_none() && r.boss.name.as_deref() == Some("Made-up Boss") && t.pictures == [Page::Result, Page::Battle]);
    assert_eq!(r.team, ["Rookey"], "without their own lead");
    let how = |more: Value| { let r = read(&fight("20260101_080000", more), &clock()).unwrap().run; (r.result.unwrap(), r.why) };
    assert_eq!(how(json!({ "score": 20000, "timeS": 180.0 })), (Outcome::NotCleared, Some(Why::Time)), "the points say it was alive, whatever the site says");
    assert_eq!(how(json!({ "cleared": null, "score": 9000, "stars": 9 })), (Outcome::NotCleared, Some(Why::Early)));
    assert_eq!(how(json!({ "cleared": null, "score": null, "stars": null, "timeS": null, "players": [] })), (Outcome::Unknown, Some(Why::NoResult)));
    let two = read(&fight("20260101_080000", json!({ "second": { "id": "2", "name": "Another" }, "fromStart": false })), &clock()).unwrap().run;
    assert!(two.partner.unwrap().name.as_deref() == Some("Another") && two.start_not_seen);

    let s = read(&win(DAY + 100.0, 321.45), &clock()).unwrap();
    assert_eq!((s.run.id.as_str(), s.run.boss.name.as_deref(), s.run.difficulty.as_deref(), s.run.time_s, s.run.ended), ("s20260101000140", Some("Made-up Training"), Some("Hard"), Some(321.45), Some(DAY + 100.0)));
    assert_eq!((s.run.result, s.pictures, s.run.team), (Some(Outcome::Cleared), vec![Page::Result], vec!["Rookey".to_string()]));

    // nearly nothing said is still a run; without what tells which one it is, or of another kind, it is none
    assert!(read(&json!({ "id": "x", "clientRunId": "20260101_080000", "kind": "interlink_run", "at": 5 }), &clock()).is_some());
    for bad in [json!({}), json!({ "id": "x", "clientRunId": "20260101_080000", "kind": "interlink_run" }), json!({ "id": "x", "clientRunId": "boss", "kind": "interlink_run", "at": 5 }),
        json!({ "id": "x", "clientRunId": "eggheist-5", "kind": "eggheist_match", "at": 5 }), json!({ "id": 5, "clientRunId": null, "kind": "sim_run", "at": 5 })] {
        assert!(read(&bad, &clock()).is_none(), "{bad}");
    }
}

#[test]
fn only_what_isnt_here_is_missing() {
    let mut old = Run::new("i20260101_080000".into(), INTERLINK, 5.0);
    old.earlier = true;
    let mut h = here(vec![old, sim("s20260101000140", DAY + 100.0, 321.45, true)]);
    h.gone = ["i20260101_100000", "s20260101010000"].map(String::from).into();
    h.pictures = ["i20260101_080000".to_string()].into();
    let theirs = all(&[fight("20260101_080000", json!({})), fight("20260101_090000", json!({})), fight("20260101_100000", json!({})),
        win(DAY + 101.0, 321.46), win(DAY + 200.0, 321.45), win(DAY + 3601.0, 50.0)]);
    let m = missing(&theirs, &h, &Choice::default(), &clock());
    assert_eq!((m.all, ids(&m)), (6, vec!["i20260101_090000", "s20260101000320"]), "minutes apart is another run, whatever its time");
    let pictures: Vec<_> = m.pictures.iter().map(|p| p.page.stem(&p.id)).collect();
    assert_eq!(pictures, ["i20260101_090000", "i20260101_090000.battle", "i20260101_080000.battle", "s20260101000320", "s20260101000140"], "newest first");
    // brought in, nothing is missing any more
    h.runs.extend(m.runs.clone());
    h.pictures.extend(pictures);
    assert!(missing(&theirs, &h, &Choice::default(), &clock()).is_empty());
}

#[test]
fn two_sim_wins_of_one_second_stay_two() {
    let theirs = all(&[win(DAY + 100.0, 300.0), win(DAY + 100.0, 200.0), win(DAY + 100.0, 200.0)]);
    let mut h = here(vec![]);
    let m = missing(&theirs, &h, &Choice::default(), &clock());
    assert_eq!((ids(&m), m.pictures.len()), (vec!["s20260101000140", "s20260101000140_1"], 2));
    assert_eq!(m.runs.iter().map(|r| r.time_s).collect::<Vec<_>>(), [Some(300.0), Some(200.0)]);
    h.runs = m.runs;
    assert!(missing(&theirs, &h, &Choice::default(), &clock()).runs.is_empty());
    // one of them is here
    let m = missing(&theirs, &here(vec![sim("s20260101000140", DAY + 100.0, 200.0, true)]), &Choice::default(), &clock());
    assert_eq!((ids(&m), m.runs[0].time_s), (vec!["s20260101000140_1"], Some(300.0)));
}

/// What the record saw itself has the time it began, and is sent a little after its end.
#[test]
fn runs_the_record_saw_itself_are_found_too() {
    let began = DAY + 3600.0;
    let own = sim("s20260101010000", began, 300.0, false); // over at + 330
    let mut lost = Run::new("i20260101_080000".into(), INTERLINK, DAY + 28800.0);
    lost.end(DAY + 28980.0, Outcome::NotCleared, None);
    let theirs = |after: f64, time: f64| all(&[win(began + 330.0 + after, time), fight("20260101_080110", json!({ "fromStart": false }))]);
    let runs = |h: &Here, after: f64, time: f64| missing(&theirs(after, time), h, &Choice::default(), &clock()).runs.len();
    let h = here(vec![own, lost]);
    assert_eq!((runs(&h, 40.0, 300.01), runs(&h, 40.0, 301.0), runs(&h, 200.0, 300.0)), (0, 1, 1));
    // deleted, only its id is left
    let mut h = here(vec![]);
    h.gone = ["s20260101010000", "i20260101_080000"].map(String::from).into();
    h.since = DAY;
    assert_eq!((runs(&h, 40.0, 300.0), runs(&h, 700.0, 300.0)), (0, 1));
    // an id from before the record is when that run was over: the next run, minutes later, isn't it
    h.since = DAY + 80000.0;
    assert_eq!(runs(&h, 40.0, 300.0), 2);
}

#[test]
fn what_the_player_switched_off_isnt_missing() {
    let theirs = all(&[fight("20260101_080000", json!({})), fight("20260101_090000", json!({})), win(DAY + 100.0, 300.0)]);
    let h = here(vec![Run::new("i20260101_080000".into(), INTERLINK, 5.0).without(RESULT_PICTURE)]);
    let with = |off: &[&str], without: &[&str]| missing(&theirs, &h, &Choice { on: true, off: off.iter().map(|s| s.to_string()).collect(), without: without.iter().map(|s| s.to_string()).collect() }, &clock());
    let m = with(&[], &[]);
    assert_eq!((m.runs.len(), m.pictures.len()), (2, 4), "one picture was taken out by the player");
    let m = with(&[SIM], &["battle_picture", "mates"]);
    assert_eq!((m.all, m.runs.len(), m.pictures.len()), (2, 1, 1));
    assert!(m.runs[0].mates_left_out && m.runs[0].party.iter().all(|p| p.me) && m.runs[0].party.len() == 1);
    assert!(with(&[SIM, INTERLINK], &[]).is_empty());
}

#[test]
fn deleted_while_the_folder_was_away_counts_as_deleted() {
    let data = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("from-site-gone");
    let _ = std::fs::remove_dir_all(&data);
    let dir = data.join("chosen");
    let id = alogs_history::place::prepare(&dir, "here").unwrap();
    let place = Place::new(&data, Some(&dir)).marked(Some(&id));
    place.main().put("100", &Run::new("i20260101_080000".into(), INTERLINK, 5.0)).unwrap();
    place.delete("100", &["i20260101_080000".into()], false).unwrap();
    place.waiting().write_picture("100", "i20260101_090000", Page::Battle, b"x").unwrap();
    let h = Here::read(&place, "100", 0.0).unwrap();
    assert!(h.runs.is_empty() && h.gone.contains("i20260101_080000") && h.pictures.contains("i20260101_090000.battle"));
    assert!(missing(&all(&[fight("20260101_080000", json!({}))]), &h, &Choice::default(), &clock()).is_empty());
    std::fs::remove_dir_all(&data).unwrap();
}

#[test]
fn what_an_earlier_run_lacks_is_added_and_nothing_else() {
    let mut old = read(&fight("20260101_080000", json!({ "week": "4001", "players": [], "lineup": [], "starCap": null, "stars": 9, "score": 79_100, "timeS": 90.0 })), &clock()).unwrap().run;
    (old.from_site, old.star_cap) = (false, None);
    assert_eq!((old.score, old.star_cap, old.party.len()), (None, None, 0));
    let mut full = old.clone();
    (full.id, full.score, full.star_cap) = ("i20260101_090000".into(), Some(9_999), Some(40));
    full.party = vec![alogs_history::run::Member { name: Some("Anna".into()), me: true, ..Default::default() }];
    let mut seen = sim("s1", DAY + 5000.0 - 320.0 - 40.0, 320.0, false);
    seen.team.clear();
    let h = here(vec![old.clone(), full.clone(), sim("s20260101000140", DAY + 100.0, 321.45, true), seen]);
    let known = json!({ "week": "4001", "stars": 9, "starCap": 20, "score": 9_100, "timeS": 91.0, "second": { "id": "2", "name": "Another" } });
    let theirs = all(&[fight("20260101_080000", known.clone()), fight("20260101_090000", known.clone()), win(DAY + 100.0, 321.45), win(DAY + 5000.0, 320.0)]);
    let m = missing(&theirs, &h, &Choice::default(), &clock());
    assert!(m.runs.is_empty());
    let [a, b, c] = &m.filled[..] else { panic!("{:?}", m.filled) }; // (the one the record saw itself is left alone)
    let theirs_a = &theirs[0].run;
    assert_eq!(*a, Run { score: Some(9_100), star_cap: Some(20), partner: theirs_a.partner.clone(), party: theirs_a.party.clone(), ..old.clone() });
    assert_eq!(*b, Run { partner: theirs_a.partner.clone(), ..full.clone() });
    assert_eq!((c.id.as_str(), c.team.as_slice(), c.from_site), ("s20260101000140", &["Rookey".to_string()][..], false));
    // once, and no reason to ask
    let again = missing(&theirs, &here(m.filled.clone()), &Choice::default(), &clock());
    assert!(again.filled.is_empty());
    let mut pictures = again;
    pictures.pictures.clear();
    pictures.runs.clear();
    pictures.filled = m.filled.clone();
    assert!(pictures.is_empty());
    // points of other stars aren't its own, and team mates stay out where they are switched off
    let other = missing(&all(&[fight("20260101_080000", json!({ "week": "4001", "stars": 10, "score": 10_100 }))]), &here(vec![old.clone()]), &Choice { without: vec!["mates".into()], ..Choice::default() }, &clock());
    assert_eq!((other.filled[0].score, other.filled[0].party.len(), other.filled[0].mates_left_out), (None, 1, true));
    let mut taken_out = old;
    taken_out.mates_left_out = true;
    assert!(missing(&theirs[..1], &here(vec![taken_out]), &Choice::default(), &clock()).filled[0].party.is_empty());
}

/// The note that the older files were taken over can be younger than the record itself.
#[test]
fn a_deleted_run_of_a_record_older_than_its_note_stays_deleted() {
    let data = std::env::temp_dir().join(format!("alogs-from-site-since-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&data);
    let place = Place::new(&data, None);
    let (first, second) = (sim("s20260101010000", DAY + 3600.0, 300.0, false), sim("s20260101020000", DAY + 7200.0, 310.0, false));
    place.first().put_all("100", &[first.clone(), second.clone()]).unwrap();
    place.delete("100", &[second.id], true).unwrap();
    let h = Here::read(&place, "100", DAY + 50_000.0).unwrap();
    assert_eq!((h.since, h.runs.len()), (DAY + 3600.0, 1));
    assert!(missing(&all(&[win(DAY + 7200.0 + 340.0, 310.0)]), &h, &Choice::default(), &clock()).runs.is_empty());
    let _ = std::fs::remove_dir_all(data);
}
