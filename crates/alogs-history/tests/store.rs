//! The file: nothing is lost by a crash, what is deleted is gone, and what a newer aLogs wrote stays.

use alogs_history::run::{Outcome, Run, Why};
use alogs_history::store::{Page, Store, VERSION};
use alogs_history::INTERLINK;
use serde_json::{Value, json};
use std::fs;
use std::io::Write;
use std::path::PathBuf;

const UID: &str = "100200300";

fn fresh(name: &str) -> (PathBuf, Store) {
    let d = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("history-store-{name}"));
    let _ = fs::remove_dir_all(&d);
    fs::create_dir_all(&d).unwrap();
    (d.clone(), Store::new(&d))
}

fn run(id: &str, at: f64) -> Run {
    Run::new(id.into(), INTERLINK, at)
}

fn add(s: &Store, bytes: &[u8]) {
    fs::OpenOptions::new().append(true).open(s.path(UID).unwrap()).unwrap().write_all(bytes).unwrap();
}

#[test]
fn a_runs_last_line_counts_and_runs_come_by_time() {
    let (_, s) = fresh("last");
    s.put(UID, &run("b1", 20.0)).unwrap();
    s.put(UID, &run("a1", 10.0)).unwrap();
    let mut b = run("b1", 20.0);
    b.end(30.0, Outcome::Cleared, None);
    s.put(UID, &b).unwrap();
    let l = s.load(UID).unwrap();
    assert_eq!(l.runs.iter().map(|r| r.id.as_str()).collect::<Vec<_>>(), ["a1", "b1"]);
    assert_eq!(l.runs[1], b);
    assert_eq!((l.torn, l.newer, l.taken_over), (0, 0, false));
}

#[test]
fn a_torn_line_costs_only_itself() {
    let (_, s) = fresh("torn");
    s.put(UID, &run("a1", 10.0)).unwrap();
    s.put(UID, &run("b1", 20.0)).unwrap();
    let whole = fs::read(s.path(UID).unwrap()).unwrap();
    let first = whole.iter().position(|b| *b == b'\n').unwrap() + 1;
    // cut off after every byte of the last line, then written on: the first run and the new one are always there
    for cut in first..whole.len() {
        fs::write(s.path(UID).unwrap(), &whole[..cut]).unwrap();
        s.put(UID, &run("c1", 30.0)).unwrap();
        let ids: Vec<String> = s.load(UID).unwrap().runs.into_iter().map(|r| r.id).collect();
        // (only the line's end is missing: the line itself is whole)
        let want: &[&str] = if cut == whole.len() - 1 { &["a1", "b1", "c1"] } else { &["a1", "c1"] };
        assert_eq!(ids, want, "cut at {cut}");
    }
}

#[test]
fn a_block_of_zeros_after_a_power_cut_is_stepped_over() {
    let (_, s) = fresh("zeros");
    s.put(UID, &run("a1", 10.0)).unwrap();
    add(&s, &[0u8; 512]);
    s.put(UID, &run("b1", 20.0)).unwrap();
    assert_eq!(s.load(UID).unwrap().runs.len(), 2);
    add(&s, b"\xff\xfe not text \xc3\n[1,2]\n{\"v\":1,\"op\":\"run\",\"run\":{\"id\":7}}\n");
    let l = s.load(UID).unwrap();
    assert_eq!((l.runs.len(), l.torn), (2, 3));
}

#[test]
fn a_deleted_run_is_gone_from_the_disk_and_stays_gone() {
    let (d, s) = fresh("delete");
    let mut a = run("a1", 10.0);
    a.boss.name = Some("Madeupboss".into());
    s.put(UID, &a).unwrap();
    s.put(UID, &run("b1", 20.0)).unwrap();
    s.delete(UID, &["a1".into()]).unwrap();
    assert!(!fs::read_to_string(s.path(UID).unwrap()).unwrap().contains("Madeupboss"));
    // the meter, still knowing the run, writes about it once more
    s.put(UID, &a).unwrap();
    assert_eq!(s.load(UID).unwrap().runs.iter().map(|r| r.id.clone()).collect::<Vec<_>>(), ["b1"]);
    s.delete(UID, &[]).unwrap();
    assert!(!fs::read_to_string(s.path(UID).unwrap()).unwrap().contains("Madeupboss"));
    let left: Vec<_> = fs::read_dir(d.join(alogs_history::FOLDER)).unwrap().flatten().map(|e| e.file_name().into_string().unwrap()).collect();
    assert!(left.iter().all(|f| !f.ends_with(".tmp")), "{left:?}");
}

#[test]
fn everything_deleted_begins_again_without_the_earlier_runs() {
    let (_, s) = fresh("all");
    s.put(UID, &run("a1", 10.0)).unwrap();
    s.put(UID, &run("b1", 9e9)).unwrap(); // (recorded while the PC's clock was far ahead)
    s.delete_all(UID).unwrap();
    s.put(UID, &run("a1", 10.0)).unwrap(); // (the meter's last word about it)
    s.put(UID, &run("c1", 6.0)).unwrap(); // (the clock is right again: earlier than what was deleted)
    let l = s.load(UID).unwrap();
    assert_eq!(l.runs.iter().map(|r| r.id.as_str()).collect::<Vec<_>>(), ["c1"]);
    assert!(l.taken_over, "older files aren't taken over again");
}

#[test]
fn a_newer_alogs_line_is_kept_and_not_shown() {
    let (_, s) = fresh("newer");
    s.put(UID, &run("a1", 10.0)).unwrap();
    let newer = format!("{{\"v\":{},\"op\":\"something\",\"x\":1}}", VERSION + 1);
    add(&s, format!("{newer}\n").as_bytes());
    s.delete(UID, &["a1".into()]).unwrap();
    let l = s.load(UID).unwrap();
    assert_eq!((l.runs.len(), l.newer), (0, 1));
    assert!(fs::read_to_string(s.path(UID).unwrap()).unwrap().contains(&newer));
}

#[test]
fn many_old_lines_leave_the_file() {
    let (_, s) = fresh("tidy");
    s.put_all(UID, &vec![run("a1", 10.0); 400]).unwrap();
    s.put(UID, &run("b1", 20.0)).unwrap();
    let before = s.load(UID).unwrap().runs;
    s.tidy(UID).unwrap();
    assert_eq!(fs::read_to_string(s.path(UID).unwrap()).unwrap().lines().count(), 2);
    assert_eq!(s.load(UID).unwrap().runs, before);
}

#[test]
fn two_writers_at_once_lose_nothing() {
    let (_, s) = fresh("two");
    let threads: Vec<_> = (0..4)
        .map(|w| {
            let s = s.clone();
            std::thread::spawn(move || {
                for i in 0..15 {
                    s.put(UID, &run(&format!("{w}-{i}"), (w * 100 + i) as f64)).unwrap();
                    if i % 5 == 4 {
                        s.delete(UID, &[format!("{w}-{}", i - 1)]).unwrap();
                    }
                }
            })
        })
        .collect();
    threads.into_iter().for_each(|t| t.join().unwrap());
    let l = s.load(UID).unwrap();
    assert_eq!((l.runs.len(), l.torn), (4 * 12, 0));
}

#[test]
fn each_character_has_a_file_and_only_plain_ids_do() {
    let (_, s) = fresh("uids");
    assert!(s.characters().is_empty() && s.load(UID).unwrap().runs.is_empty());
    s.put("1", &run("a1", 1.0)).unwrap();
    s.put("2", &run("b1", 2.0)).unwrap();
    assert_eq!(s.characters(), ["1", "2"]);
    assert_eq!(s.load("1").unwrap().runs[0].id, "a1");
    for bad in ["", "../x", "a/b", "a.b", "a b"] {
        assert!(s.put(bad, &run("a1", 1.0)).is_err(), "{bad}");
    }
}

#[test]
fn a_picture_goes_with_its_run() {
    let (d, s) = fresh("pictures");
    s.put_all(UID, &[run("a1", 10.0), run("b1", 20.0)]).unwrap();
    for id in ["a1", "b1", "n9"] {
        s.put_picture(UID, id, Page::Result, b"made-up").unwrap();
    }
    s.put_picture(UID, "a1", Page::Result, b"again").unwrap();
    assert_eq!(fs::read(s.picture(UID, "a1", Page::Result).unwrap()).unwrap(), b"again");
    assert!(s.picture(UID, "n9", Page::Result).is_none(), "no run, no picture");
    assert_eq!(s.pictures(UID).values().sum::<u64>(), 5 + 7);
    s.delete(UID, &["a1".into()]).unwrap();
    // a look at the deleted run's result, still on its way
    s.put_picture(UID, "a1", Page::Result, b"late").unwrap();
    assert!(s.picture(UID, "a1", Page::Result).is_none() && s.picture(UID, "b1", Page::Result).is_some());
    s.delete_all(UID).unwrap();
    assert!(s.pictures(UID).is_empty());
    for bad in ["../x", "", "a/b", "a.b", "1", "a", "i1x", "IMG_1"] {
        assert!(s.put_picture(UID, bad, Page::Result, b"x").is_err() && s.picture(UID, bad, Page::Result).is_none());
    }
    assert!(d.join("history").exists());
}

#[test]
fn deleting_everything_takes_the_pictures_beside_a_newer_alogs_lines_too() {
    let (_, s) = fresh("newer-pictures");
    s.put_all(UID, &[run("a1", 10.0)]).unwrap();
    s.put_picture(UID, "a1", Page::Result, b"made-up").unwrap();
    s.write_picture(UID, "b1", Page::Result, b"made-up").unwrap(); // (of a run only the newer aLogs can read)
    add(&s, format!("{{\"v\":{},\"op\":\"something\"}}\n", VERSION + 1).as_bytes());
    s.delete_all(UID).unwrap();
    assert_eq!(s.pictures(UID).into_keys().collect::<Vec<_>>(), ["b1"]);
}

/// The player can put anything into the open folder: only what is named like a picture of a run ever goes.
#[test]
fn no_file_that_isnt_a_runs_picture_is_deleted() {
    let (_, s) = fresh("foreign-pictures");
    s.put_all(UID, &[run("i1", 10.0), run("i2", 20.0)]).unwrap();
    for (id, page) in [("i1", Page::Result), ("i1", Page::Battle), ("i2", Page::Result), ("i3", Page::Result)] {
        s.write_picture(UID, id, page, b"x").unwrap();
    }
    let dir = s.pictures_dir(UID).unwrap();
    fs::write(dir.join("i4.battle.tmp"), "half written").unwrap();
    let theirs = ["20261229_boss.png", "01.jpg", "IMG_1234.jpg", "i20261227_185320 - Copy.jpg", "i1.png", "a1.txt", "x.jpg"];
    for t in theirs {
        fs::write(dir.join(t), "theirs").unwrap();
    }
    s.delete(UID, &["i2".into()]).unwrap(); // (and the sweep: no run has i3 and i4)
    let there = || { let mut l: Vec<String> = fs::read_dir(&dir).unwrap().flatten().map(|e| e.file_name().into_string().unwrap()).collect(); l.sort(); l };
    let with = |ours: &[&str]| { let mut l: Vec<String> = theirs.iter().chain(ours).map(|t| t.to_string()).collect(); l.sort(); l };
    assert_eq!(there(), with(&["i1.battle.jpg", "i1.jpg"]));
    s.drop_part(UID, alogs_history::RESULT_PICTURE).unwrap();
    assert_eq!(there(), with(&["i1.battle.jpg"]));
    assert_eq!(s.pictures(UID).len(), 1, "nor counted, nor moved");
    s.delete_all(UID).unwrap();
    assert_eq!(there(), with(&[]));
}

/// Somebody else's file was locked as it was looked at, and so taken for a record: it is read again before it is
/// written anew, and refused.
#[test]
fn a_file_that_isnt_a_record_is_never_rewritten() {
    let (_, s) = fresh("foreign-file");
    fs::create_dir_all(s.dir()).unwrap();
    let log = "an event\n".repeat(400);
    fs::write(s.path(UID).unwrap(), &log).unwrap();
    assert!(s.tidy(UID).is_err() && s.delete_all(UID).is_err() && s.delete(UID, &["i1".into()]).is_err() && s.drop_part(UID, alogs_history::MATES).is_err());
    assert_eq!(fs::read_to_string(s.path(UID).unwrap()).unwrap(), log);
}

/// Lines as the first Run History of a test version wrote them (made-up values): they are seen by today's rules.
#[test]
fn runs_an_older_version_took_over_go_by_todays_rules() {
    let (_, s) = fresh("older-rules");
    let line = |id: &str, more: Value| {
        let mut run = json!({ "id": id, "kind": "interlink", "at": 10.0, "earlier": true, "result": "cleared", "why": null, "ended": 105.0, "boss": { "id": "80000112", "name": "Made-up" }, "week": "4000",
            "time_s": 95.0, "damage": 5, "left": 0.0, "score": 26454, "stars": 26, "star_cap": null, "party": [], "team": [] });
        run.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
        json!({ "op": "run", "run": run, "v": 1 }).to_string()
    };
    std::fs::create_dir_all(s.dir()).unwrap();
    let side = json!({ "id": "1", "name": "Made-up" });
    std::fs::write(s.path(UID).unwrap(), [
        line("i1", json!({})),
        line("i2", json!({ "result": "unknown", "why": "unclear", "time_s": 180.0, "stars": 14, "score": 74399, "left": 0.4, "boss": side })),
        line("i3", json!({ "result": "unknown", "why": "no_result", "time_s": 50.0, "stars": null, "score": null, "left": 0.4 })),
        line("i4", json!({ "score": 47000, "stars": 40, "star_cap": 40 })),
        line("i5", json!({ "result": "not_cleared", "why": "leader", "stars": 14, "score": 14100, "boss": side, "left": 0.3 })),
        line("i6", json!({ "earlier": false, "result": "not_cleared", "why": "early", "stars": 14, "star_cap": 20, "score": 74399, "boss": side, "left": 0.3 })),
    ].join("\n") + "\n").unwrap();
    let runs = s.load(UID).unwrap().runs;
    let of = |n: usize| (runs[n].result.unwrap(), runs[n].why, runs[n].star_cap, runs[n].score, runs[n].left);
    let not = |w| (Outcome::NotCleared, Some(w));
    assert_eq!(of(0), (not(Why::Early).0, not(Why::Early).1, Some(40), Some(26454), None), "26 of 40 stars are no clear, and its bar isn't known");
    assert_eq!(of(1), (not(Why::Time).0, not(Why::Time).1, Some(20), None, Some(0.4)), "a 1 read as a 7");
    assert_eq!(of(2), (Outcome::Unknown, Some(Why::NoResult), None, None, Some(0.4)));
    assert_eq!(of(3), (Outcome::Cleared, None, Some(40), Some(47000), Some(0.0)));
    assert_eq!(of(4), (not(Why::Leader).0, not(Why::Leader).1, Some(20), Some(14100), Some(0.3)));
    assert_eq!(of(5), (not(Why::Early).0, not(Why::Early).1, Some(20), None, Some(0.3)), "one the record saw itself: only its points");
    // what the player did stays, and a second look says the same
    s.delete(UID, &["i4".into()]).unwrap();
    s.drop_part(UID, alogs_history::RESULT_PICTURE).unwrap();
    let again = s.load(UID).unwrap().runs;
    assert_eq!((again.len(), &again[0].why, again[0].star_cap, again[0].left_out.len()), (5, &Some(Why::Early), Some(40), 1));
}
