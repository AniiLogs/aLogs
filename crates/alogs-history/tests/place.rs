//! A folder of the player's choice: gone, back, moved, stopped half way. No run is ever lost.

use alogs_history::place::{self, INSIDE, MARK, Place};
use alogs_history::run::{Member, Outcome, Run};
use alogs_history::store::{Page, Store};
use alogs_history::{INTERLINK, MATES};
use std::fs;
use std::path::{Path, PathBuf};

const UID: &str = "100000001";

fn folder(name: &str) -> PathBuf {
    let d = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("place-{name}"));
    let _ = fs::remove_dir_all(&d);
    fs::create_dir_all(&d).unwrap();
    d
}

fn run(id: &str, at: f64) -> Run {
    Run::new(id.into(), INTERLINK, at)
}

fn over(id: &str, at: f64) -> Run {
    let mut r = run(id, at);
    r.end(at + 60.0, Outcome::Cleared, None);
    r
}

fn ids(s: &Store) -> Vec<String> {
    s.load(UID).unwrap().runs.into_iter().map(|r| r.id).collect()
}

fn known(p: &Place) -> Vec<String> {
    p.load(UID, p.there()).unwrap().runs.into_iter().map(|r| r.id).collect()
}

/// aLogs' data folder and a chosen one that is ready.
fn chosen(name: &str) -> (PathBuf, PathBuf, Place) {
    let d = folder(name);
    let (data, dir) = (d.join("data"), d.join("Aufnahmen メモ й").join("a b"));
    place::prepare(&dir).unwrap();
    let p = Place::new(&data, Some(&dir));
    (data, dir, p)
}

#[test]
fn a_run_waits_while_the_folder_is_gone_and_joins_the_rest_when_it_is_back() {
    let (_, dir, p) = chosen("gone");
    p.first().put(UID, &over("a", 10.0)).unwrap();
    p.carry().unwrap();
    assert_eq!((ids(p.main()), ids(p.waiting())), (vec!["a".to_string()], vec![]));
    let away = dir.with_file_name("away");
    fs::rename(&dir, &away).unwrap();
    assert!(!p.there());
    p.first().put(UID, &run("b", 20.0)).unwrap();
    assert!(p.carry().is_err() && !dir.exists(), "another drive's folder isn't made up");
    p.first().put(UID, &over("b", 20.0)).unwrap();
    assert_eq!(known(&p), ["b"]);
    // the same letter, another drive
    fs::create_dir_all(&dir).unwrap();
    assert!(!p.there() && p.carry().is_err() && fs::read_dir(&dir).unwrap().count() == 0);
    fs::remove_dir(&dir).unwrap();
    fs::rename(&away, &dir).unwrap();
    assert_eq!(known(&p), ["a", "b"], "both show at once");
    p.carry().unwrap();
    assert_eq!(ids(p.main()), ["a", "b"]);
    assert!(p.main().load(UID).unwrap().runs[1].ended.is_some() && p.waiting().characters().is_empty());
}

#[test]
fn what_is_deleted_stays_deleted_also_when_the_folder_was_gone() {
    let (_, dir, p) = chosen("deleted");
    for r in [over("a", 10.0), over("b", 20.0)] {
        p.first().put(UID, &r).unwrap();
    }
    p.first().write_picture(UID, "a", Page::Result, b"x").unwrap();
    p.carry().unwrap();
    assert!(p.main().picture(UID, "a", Page::Result).is_some());
    // a word about it still on its way
    p.first().put(UID, &over("a", 10.0)).unwrap();
    p.delete(UID, &["a".into()], true).unwrap();
    assert_eq!(known(&p), ["b"]);
    p.first().put(UID, &over("a", 10.0)).unwrap();
    p.carry().unwrap();
    assert_eq!(known(&p), ["b"]);
    // deleted while the folder is away: told to it later, with its picture
    p.main().put_picture(UID, "b", Page::Battle, b"x").unwrap();
    fs::rename(dir.join(MARK), dir.join("x")).unwrap();
    p.delete(UID, &["b".into()], p.there()).unwrap();
    fs::rename(dir.join("x"), dir.join(MARK)).unwrap();
    assert!(known(&p).is_empty());
    p.carry().unwrap();
    assert!(known(&p).is_empty() && p.main().picture(UID, "b", Page::Battle).is_none());
}

#[test]
fn a_picture_finds_its_run_that_went_ahead() {
    let (_, _, p) = chosen("ahead");
    p.first().put(UID, &over("a", 10.0)).unwrap();
    p.carry().unwrap();
    p.first().write_picture(UID, "a", Page::Result, b"x").unwrap();
    p.first().write_picture(UID, "nobody", Page::Result, b"x").unwrap();
    p.carry().unwrap();
    assert_eq!(p.main().pictures(UID).into_keys().collect::<Vec<_>>(), ["a"]);
    assert!(p.waiting().pictures(UID).is_empty());
}

fn filled(dir: &Path) -> Store {
    let s = Store::at(dir.to_path_buf());
    s.put_all(UID, &[over("a", 10.0), over("b", 20.0)]).unwrap();
    s.put_all("100000002", &[over("z", 5.0)]).unwrap();
    s.put_picture(UID, "a", Page::Result, b"first page").unwrap();
    s.put_picture(UID, "a", Page::Battle, b"second page").unwrap();
    s
}

#[test]
fn moving_copies_compares_and_only_then_removes() {
    let d = folder("move");
    let (from, to) = (filled(&d.join("old")), Store::at(d.join("new")));
    fs::write(d.join("old").join("mine.txt"), "x").unwrap();
    place::prepare(to.dir()).unwrap();
    // stopped after each step: the old folder is whole every time, and it can be begun again
    for stop in 1..=3 {
        let e = place::copy(&from, &to, |n, _| n < stop).unwrap_err();
        assert_eq!((e.kind(), ids(&from).len(), from.pictures(UID).len()), (std::io::ErrorKind::Interrupted, 2, 2));
    }
    let mut seen = vec![];
    place::copy(&from, &to, |n, of| { seen.push((n, of)); true }).unwrap();
    assert_eq!(seen.last(), Some(&(4, 4)));
    // a run that came between the copy and the end
    from.put(UID, &over("late", 30.0)).unwrap();
    place::remove_moved(&from, &to).unwrap();
    assert_eq!(ids(&to), ["a", "b", "late"]);
    assert_eq!((to.pictures(UID).len(), to.load("100000002").unwrap().runs.len()), (2, 1));
    assert_eq!(fs::read_dir(d.join("old")).unwrap().flatten().map(|e| e.file_name()).collect::<Vec<_>>(), ["mine.txt"], "somebody else's file stays");
    place::remove_moved(&from, &to).unwrap();
}

#[test]
fn a_stopped_copy_leaves_nothing_behind() {
    let d = folder("undo");
    let (from, to) = (filled(&d.join("old")), Store::at(d.join("new")));
    place::prepare(to.dir()).unwrap();
    assert!(place::copy(&from, &to, |n, _| n < 3).is_err());
    place::undo_copy(&to);
    assert!(!to.dir().exists());
    assert_eq!((ids(&from).len(), from.pictures(UID).len()), (2, 2));
}

#[test]
fn a_folder_with_a_history_keeps_all_of_it() {
    let d = folder("join");
    let (from, to) = (filled(&d.join("old")), Store::at(d.join("new")));
    // the other one: a run of its own, one with more known of the same run, and everything until 15 deleted there once
    to.put(UID, &over("gone there", 12.0)).unwrap();
    to.delete_all(UID, 15.0).unwrap();
    let mut b = over("b", 20.0);
    (b.score, b.stars) = (Some(5), Some(20));
    to.put_all(UID, &[b, over("other", 40.0)]).unwrap();
    place::copy(&from, &to, |_, _| true).unwrap();
    place::remove_moved(&from, &to).unwrap();
    assert_eq!(ids(&to), ["a", "b", "other"], "moving never loses a run to an old deletion");
    assert_eq!(to.load(UID).unwrap().runs[1].score, Some(5));
}

#[test]
fn a_folder_that_refuses_costs_nothing() {
    let d = folder("refuses");
    let from = filled(&d.join("old"));
    // a file where the folder should be, as good as a drive that says no
    fs::write(d.join("new"), "x").unwrap();
    let to = Store::at(d.join("new"));
    assert!(place::prepare(to.dir()).is_err());
    assert!(place::copy(&from, &to, |_, _| true).is_err() && place::remove_moved(&from, &to).is_err());
    assert_eq!((ids(&from).len(), from.pictures(UID).len()), (2, 2));
}

#[test]
fn the_folder_used_is_empty_or_ours() {
    let d = folder("picked");
    let (empty, full, ours, old) = (d.join("empty"), d.join("full"), d.join("ours"), d.join("old"));
    for f in [&empty, &full, &ours, &old] {
        fs::create_dir_all(f).unwrap();
    }
    fs::write(full.join("holiday.jpg"), "x").unwrap();
    place::prepare(&ours).unwrap();
    filled(&old);
    assert_eq!(place::folder_for(&empty), empty);
    assert_eq!(place::folder_for(&full), full.join(INSIDE));
    assert_eq!((place::folder_for(&ours), place::folder_for(&old)), (ours.clone(), old.clone()), "one of an earlier PC is read");
    assert_eq!(place::folder_for(Path::new("C:\\")), Path::new("C:\\").join(INSIDE));
    assert!(place::overlap(&ours, &ours.join("x")) && place::overlap(&ours, &ours) && !place::overlap(&ours, &old));
    // a relative path or aLogs' own folder is no choice
    assert!(!Place::new(&d, Some(Path::new("x"))).is_chosen() && !Place::new(&d, Some(&d.join("history"))).is_chosen());
}

#[test]
fn a_very_long_path_works() {
    let d = folder("long");
    let deep = (0..12).fold(d, |d, i| d.join(format!("{i} a folder with a rather long name")));
    assert!(deep.as_os_str().len() > 400);
    place::prepare(&deep).unwrap();
    let s = filled(&deep);
    assert_eq!((ids(&s).len(), s.pictures(UID).len()), (2, 2));
}

#[test]
fn a_part_taken_out_leaves_the_runs() {
    let d = folder("parts");
    let s = filled(&d);
    let mut r = over("c", 30.0);
    r.party = vec![Member { name: Some("Quillon".into()), me: true, ..Member::default() }, Member { name: Some("Somebody".into()), ..Member::default() }];
    s.put(UID, &r).unwrap();
    let before = s.usage();
    assert_eq!((before.runs, before.result_pictures, before.battle_pictures), (4, 10, 11));
    assert!(before.mates > 0 && before.kinds[INTERLINK] > 21 && before.all > before.kinds[INTERLINK]);
    s.drop_part(UID, alogs_history::BATTLE_PICTURE).unwrap();
    s.drop_part(UID, MATES).unwrap();
    let l = s.load(UID).unwrap();
    assert_eq!((l.runs.len(), l.runs[2].party.len(), l.runs[2].mates_left_out, l.runs[0].mates_left_out), (3, 1, true, false));
    assert!(!fs::read_to_string(s.path(UID).unwrap()).unwrap().contains("Somebody"));
    assert_eq!((s.usage().battle_pictures, s.usage().result_pictures, s.usage().mates), (0, 10, 0));
}
