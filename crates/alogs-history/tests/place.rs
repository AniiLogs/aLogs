//! A folder of the player's choice: gone, back, moved, stopped half way. No run is ever lost.

use alogs_history::place::{self, INSIDE, MARK, Place};
use alogs_history::run::{Member, Outcome, Run};
use alogs_history::store::{Page, Store};
use alogs_history::{INTERLINK, MATES, SIM};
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
    place::prepare(&dir, "here").unwrap();
    let p = Place::new(&data, Some(&dir));
    (data, dir, p)
}

#[test]
fn a_run_waits_while_the_folder_is_gone_and_joins_the_rest_when_it_is_back() {
    let (_, dir, p) = chosen("gone");
    p.first().put(UID, &over("a1", 10.0)).unwrap();
    p.carry().unwrap();
    assert_eq!((ids(p.main()), ids(p.waiting())), (vec!["a1".to_string()], vec![]));
    let away = dir.with_file_name("away");
    fs::rename(&dir, &away).unwrap();
    assert!(!p.there());
    p.first().put(UID, &run("b1", 20.0)).unwrap();
    assert!(p.carry().is_err() && !dir.exists(), "another drive's folder isn't made up");
    p.first().put(UID, &over("b1", 20.0)).unwrap();
    assert_eq!(known(&p), ["b1"]);
    // the same letter, another drive
    fs::create_dir_all(&dir).unwrap();
    assert!(!p.there() && p.carry().is_err() && fs::read_dir(&dir).unwrap().count() == 0);
    fs::remove_dir(&dir).unwrap();
    fs::rename(&away, &dir).unwrap();
    assert_eq!(known(&p), ["a1", "b1"], "both show at once");
    p.carry().unwrap();
    assert_eq!(ids(p.main()), ["a1", "b1"]);
    assert!(p.main().load(UID).unwrap().runs[1].ended.is_some() && p.waiting().characters().is_empty());
}

#[test]
fn what_is_deleted_stays_deleted_also_when_the_folder_was_gone() {
    let (_, dir, p) = chosen("deleted-away");
    for r in [over("a1", 10.0), over("b1", 20.0)] {
        p.first().put(UID, &r).unwrap();
    }
    p.first().write_picture(UID, "a1", Page::Result, b"x").unwrap();
    p.carry().unwrap();
    assert!(p.main().picture(UID, "a1", Page::Result).is_some());
    // a word about it still on its way
    p.first().put(UID, &over("a1", 10.0)).unwrap();
    p.delete(UID, &["a1".into()], true).unwrap();
    assert_eq!(known(&p), ["b1"]);
    p.first().put(UID, &over("a1", 10.0)).unwrap();
    p.carry().unwrap();
    assert_eq!(known(&p), ["b1"]);
    // deleted while the folder is away: told to it later, with its picture
    p.main().put_picture(UID, "b1", Page::Battle, b"x").unwrap();
    fs::rename(dir.join(MARK), dir.join("x")).unwrap();
    p.delete(UID, &["b1".into()], p.there()).unwrap();
    fs::rename(dir.join("x"), dir.join(MARK)).unwrap();
    assert!(known(&p).is_empty());
    p.carry().unwrap();
    assert!(known(&p).is_empty() && p.main().picture(UID, "b1", Page::Battle).is_none());
}

#[test]
fn a_picture_finds_its_run_that_went_ahead() {
    let (_, _, p) = chosen("ahead");
    p.first().put(UID, &over("a1", 10.0)).unwrap();
    p.carry().unwrap();
    p.first().write_picture(UID, "a1", Page::Result, b"x").unwrap();
    p.first().write_picture(UID, "n9", Page::Result, b"x").unwrap();
    p.carry().unwrap();
    assert_eq!(p.main().pictures(UID).into_keys().collect::<Vec<_>>(), ["a1"]);
    assert_eq!(p.waiting().pictures(UID).into_keys().collect::<Vec<_>>(), ["n9"], "nobody knows where its run is");
}

fn filled(dir: &Path) -> Store {
    let s = Store::at(dir.to_path_buf());
    s.put_all(UID, &[over("a1", 10.0), over("b1", 20.0)]).unwrap();
    s.put_all("100000002", &[over("z", 5.0)]).unwrap();
    s.put_picture(UID, "a1", Page::Result, b"first page").unwrap();
    s.put_picture(UID, "a1", Page::Battle, b"second page").unwrap();
    s
}

#[test]
fn moving_copies_compares_and_only_then_removes() {
    let d = folder("move");
    let (from, to) = (filled(&d.join("old")), Store::at(d.join("new")));
    fs::write(d.join("old").join("mine.txt"), "x").unwrap();
    place::prepare(to.dir(), "here").unwrap();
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
    assert_eq!(place::bring_late(&from, &to, Some(&Default::default())).unwrap(), 1);
    assert!(place::remove_copied(&from, &to, &mut place::Copied::new()).unwrap());
    assert_eq!(ids(&to), ["a1", "b1", "late"]);
    assert_eq!((to.pictures(UID).len(), to.load("100000002").unwrap().runs.len()), (2, 1));
    assert_eq!(fs::read_dir(d.join("old")).unwrap().flatten().map(|e| e.file_name()).collect::<Vec<_>>(), ["mine.txt"], "somebody else's file stays");
}

/// The stick is pulled, or the share drops out, at any point of the copy: it has failed, whatever was read before.
#[test]
fn an_old_folder_that_goes_away_ends_the_move() {
    for at in 1..=4 {
        let d = folder("goes-away");
        let (from, to) = (filled(&d.join("old")), Store::at(d.join("new")));
        place::prepare(to.dir(), "here").unwrap();
        let pulled = place::copy(&from, &to, |n, of| {
            assert_eq!(of, 4);
            if n == at {
                fs::rename(from.dir(), d.join("away")).unwrap();
            }
            true
        });
        assert_eq!(pulled.unwrap_err().kind(), std::io::ErrorKind::NotFound, "step {at}");
        assert!(place::remove_copied(&from, &to, &mut place::Copied::new()).is_err() && place::copy(&Store::at(d.join("away")), &to, |_, _| true).is_ok());
    }
    // there, but one of its files isn't: the same
    let d = folder("goes-away");
    let (from, to) = (filled(&d.join("old")), Store::at(d.join("new")));
    let hide = |n, _| { if n == 2 { fs::remove_dir_all(from.pictures_dir(UID).unwrap()).unwrap() }; true };
    assert!(place::copy(&from, &to, hide).is_err(), "its run is still in the record: not deleted by anybody");
    // gone for a moment only, just as the second character was read
    let d = folder("goes-away");
    let (from, to) = (filled(&d.join("old")), Store::at(d.join("new")));
    let blink = |n, _| {
        let (file, hidden) = (from.path("100000002").unwrap(), d.join("hidden"));
        let _ = if n == 1 { fs::rename(file, hidden) } else { fs::rename(hidden, file) };
        true
    };
    assert!(place::copy(&from, &to, blink).is_err());
    // or a character that wasn't there as the copy began
    let d = folder("goes-away-later");
    let (from, to) = (filled(&d.join("old")), Store::at(d.join("new")));
    let another = |n, _| {
        if n == 4 {
            from.put("100000003", &over("n1", 1.0)).unwrap(); // the pictures took their time: runs ended meanwhile
            from.put(UID, &over("n2", 90.0)).unwrap();
            from.delete(UID, &["b1".into()]).unwrap();
        }
        true
    };
    let deleted = place::copy(&from, &to, another).unwrap();
    assert_eq!((ids(&to), to.characters().len(), to.pictures(UID).len()), (vec!["a1".to_string(), "n2".into()], 3, 2));
    // and right after it the folder is gone: that isn't "nothing came late"
    fs::rename(from.dir(), d.join("away")).unwrap();
    assert!(place::bring_late(&from, &to, Some(&deleted)).is_err());
}

/// The old folder drops out between a late run's line and its picture: the picture comes first, so neither is forgotten.
#[test]
fn a_late_runs_picture_isnt_forgotten() {
    let d = folder("late-broken-off");
    let (from, to) = (filled(&d.join("old")), Store::at(d.join("new")));
    place::copy(&from, &to, |_, _| true).unwrap();
    from.put(UID, &over("i7", 70.0)).unwrap();
    // (a picture that can't be read, as good as a folder that is gone)
    let picture = from.pictures_dir(UID).unwrap().join("i7.jpg");
    fs::create_dir(&picture).unwrap();
    assert!(place::bring_late(&from, &to, None).is_err());
    assert_eq!(ids(&to), ["a1", "b1"], "not without it");
    fs::remove_dir(&picture).unwrap();
    fs::write(&picture, b"late").unwrap();
    assert_eq!(place::bring_late(&from, &to, None).unwrap(), 1);
    assert!(to.picture(UID, "i7", Page::Result).is_some());
}

/// The folder was full: the run's line still went in, its picture waits. Then another folder is used, without the runs.
#[test]
fn a_waiting_picture_isnt_lost_to_a_folder_without_its_run() {
    let (_, _, p) = chosen("orphan");
    p.first().put(UID, &over("i1", 10.0)).unwrap();
    p.carry().unwrap();
    p.first().write_picture(UID, "i1", Page::Result, b"only here").unwrap();
    fs::rename(p.main().path(UID).unwrap(), p.main().dir().join("elsewhere")).unwrap();
    p.carry().unwrap();
    assert!(p.waiting().picture(UID, "i1", Page::Result).is_some());
    // its run is there again; or was deleted
    fs::rename(p.main().dir().join("elsewhere"), p.main().path(UID).unwrap()).unwrap();
    p.carry().unwrap();
    assert!(p.main().picture(UID, "i1", Page::Result).is_some() && p.waiting().pictures(UID).is_empty());
    p.main().delete(UID, &["i1".into()]).unwrap();
    p.first().write_picture(UID, "i1", Page::Battle, b"late").unwrap();
    p.carry().unwrap();
    assert!(p.waiting().pictures(UID).is_empty() && p.main().pictures(UID).is_empty());
}

#[test]
fn a_run_deleted_during_the_copy_doesnt_end_the_move() {
    let d = folder("deleted-meanwhile");
    let (from, to) = (filled(&d.join("old")), Store::at(d.join("new")));
    place::copy(&from, &to, |n, _| { if n == 2 { from.delete(UID, &["a1".into()]).unwrap() }; true }).unwrap();
    assert!(to.pictures(UID).is_empty());
}

/// What isn't in the new folder byte for byte stays, with everything else of that character.
#[test]
fn what_cant_be_proven_stays_in_the_old_folder() {
    let whole = |s: &Store| (ids(s).len(), s.pictures(UID).len()) == (2, 2);
    let moved = |name: &str, before: &dyn Fn(&Store, &Store), after: &dyn Fn(&Store, &Store)| {
        let d = folder(name);
        let (from, to) = (filled(&d.join("old")), Store::at(d.join("new")));
        place::prepare(from.dir(), "here").unwrap();
        place::prepare(to.dir(), "here").unwrap();
        before(&from, &to);
        place::copy(&from, &to, |_, _| true).unwrap();
        after(&from, &to);
        (place::remove_copied(&from, &to, &mut place::Copied::new()).unwrap(), from)
    };
    let nothing = |_: &Store, _: &Store| {};
    let (all, from) = moved("proven", &nothing, &nothing);
    assert!(all && !from.dir().exists());
    let differs = |_: &Store, to: &Store| to.write_picture(UID, "a1", Page::Battle, b"another one").unwrap();
    let deleted = |_: &Store, to: &Store| to.delete(UID, &["a1".into()]).unwrap();
    let late = |from: &Store, _: &Store| from.put(UID, &over("b1", 21.0)).unwrap();
    let torn = |from: &Store, _: &Store| {
        let path = from.path(UID).unwrap();
        fs::write(&path, fs::read_to_string(&path).unwrap() + "{\"v\": 1, \"op\": \"ru").unwrap();
    };
    for (name, before, after) in [("differs", &differs as &dyn Fn(&Store, &Store), &nothing as &dyn Fn(&Store, &Store)), ("deleted", &nothing, &deleted), ("line", &nothing, &late), ("torn", &torn, &nothing)] {
        let (all, from) = moved(name, before, after);
        assert!(!all && whole(&from) && from.dir().join(MARK).is_file(), "{name}");
        assert_eq!(from.characters(), [UID], "{name}: the other character's are there and go");
    }
}

#[test]
fn a_stopped_copy_leaves_nothing_behind() {
    let d = folder("undo");
    let (from, to) = (filled(&d.join("old")), Store::at(d.join("new")));
    place::prepare(to.dir(), "here").unwrap();
    assert!(place::copy(&from, &to, |n, _| n < 3).is_err());
    place::undo_copy(&to);
    assert!(!to.dir().exists());
    assert_eq!((ids(&from).len(), from.pictures(UID).len()), (2, 2));
}

#[test]
fn a_folder_with_a_history_keeps_all_of_it() {
    let d = folder("join");
    let (from, to) = (filled(&d.join("old")), Store::at(d.join("new")));
    // the other one: a run of its own, one with more known of the same run, and everything deleted there once
    to.put_all(UID, &[over("a1", 10.0), over("gone there", 12.0)]).unwrap();
    to.delete_all(UID).unwrap();
    let mut b = over("b1", 20.0);
    (b.score, b.stars) = (Some(5), Some(20));
    to.put_all(UID, &[b, over("other", 40.0)]).unwrap();
    place::copy(&from, &to, |_, _| true).unwrap();
    // (of b1 the new folder has more: the old state isn't in it, so the old file stays)
    assert!(!place::remove_copied(&from, &to, &mut place::Copied::new()).unwrap() && ids(&from).len() == 2);
    assert_eq!(ids(&to), ["a1", "b1", "other"], "moving never loses a run to an old deletion");
    assert_eq!(to.load(UID).unwrap().runs[1].score, Some(5));
}

#[test]
fn a_folder_that_refuses_costs_nothing() {
    let d = folder("refuses");
    let from = filled(&d.join("old"));
    // a file where the folder should be, as good as a drive that says no
    fs::write(d.join("new"), "x").unwrap();
    let to = Store::at(d.join("new"));
    assert!(place::prepare(to.dir(), "here").is_err());
    assert!(place::copy(&from, &to, |_, _| true).is_err() && place::remove_copied(&from, &to, &mut place::Copied::new()).is_err());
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
    place::prepare(&ours, "here").unwrap();
    filled(&old);
    assert_eq!(place::folder_for(&empty).unwrap(), empty);
    assert_eq!(place::folder_for(&full).unwrap(), full.join(INSIDE));
    assert_eq!((place::folder_for(&ours).unwrap(), place::folder_for(&old).unwrap()), (ours.clone(), old.clone()), "one of an earlier PC is read");
    assert_eq!(place::folder_for(Path::new("C:\\")).unwrap(), Path::new("C:\\").join(INSIDE));
    assert!(place::overlap(&ours, &ours.join("x")) && place::overlap(&ours, &ours) && !place::overlap(&ours, &old));
    // a relative path or aLogs' own folder is no choice
    assert!(!Place::new(&d, Some(Path::new("x"))).is_chosen() && !Place::new(&d, Some(&d.join("history"))).is_chosen());
}

#[test]
fn a_very_long_path_works() {
    let d = folder("long");
    let deep = (0..12).fold(d, |d, i| d.join(format!("{i} a folder with a rather long name")));
    assert!(deep.as_os_str().len() > 400);
    place::prepare(&deep, "here").unwrap();
    let s = filled(&deep);
    assert_eq!((ids(&s).len(), s.pictures(UID).len()), (2, 2));
}

#[test]
fn a_part_taken_out_leaves_the_runs() {
    let d = folder("parts");
    let s = filled(&d);
    let mut r = over("c1", 30.0);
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

#[test]
fn somebody_elses_files_are_never_touched() {
    let d = folder("foreign");
    let dir = d.join("a1");
    fs::create_dir_all(dir.join("pictures").join(UID)).unwrap();
    let log = "an event\n".repeat(400);
    fs::write(dir.join("20261229.jsonl"), &log).unwrap();
    fs::write(dir.join("events.jsonl"), "{\"v\": 2, \"kind\": \"x\"}\n").unwrap();
    assert!(!place::holds_records(&dir).unwrap());
    assert_eq!(place::folder_for(&dir).unwrap(), dir.join(INSIDE));
    // also when the records are in the very same folder
    let (from, to) = (filled(&dir), Store::at(d.join("b1")));
    fs::write(dir.join("pictures").join(UID).join("my photo.jpg"), "x").unwrap();
    assert_eq!(from.characters(), [UID, "100000002"]);
    from.delete(UID, &["b1".into()]).unwrap();
    place::prepare(to.dir(), "here").unwrap();
    place::copy(&from, &to, |_, _| true).unwrap();
    assert!(place::remove_copied(&from, &to, &mut place::Copied::new()).unwrap());
    assert_eq!((ids(&to), to.characters().len()), (vec!["a1".to_string()], 2));
    assert_eq!(fs::read_to_string(dir.join("20261229.jsonl")).unwrap(), log);
    assert!(dir.join("events.jsonl").is_file() && dir.join("pictures").join(UID).join("my photo.jpg").is_file());
}

#[test]
fn what_is_deleted_after_a_move_stays_deleted_though_the_old_copy_is_still_there() {
    let d = folder("left");
    let (from, to) = (filled(&d.join("old")), Store::at(d.join("new")));
    let mut c = over("c1", 30.0);
    c.party = vec![Member { name: Some("Quillon".into()), me: true, ..Member::default() }, Member { name: Some("Somebody".into()), ..Member::default() }];
    from.put(UID, &c).unwrap();
    from.put_picture(UID, "c1", Page::Battle, b"second page").unwrap();
    place::prepare(to.dir(), "here").unwrap();
    place::copy(&from, &to, |_, _| true).unwrap();
    // something stayed there; the player goes on in the new folder
    to.delete(UID, &["a1".into()]).unwrap();
    to.drop_part(UID, MATES).unwrap();
    to.drop_part(UID, alogs_history::BATTLE_PICTURE).unwrap();
    to.delete_all("100000002").unwrap();
    // and something came to the old one late
    c.party[0].dps = Some(9000);
    c.party[0].taken = Some(1);
    from.put_all(UID, &[c, over("i77", 50.0)]).unwrap();
    from.put_picture(UID, "i77", Page::Result, b"late").unwrap();
    let files = || {
        let of = |p: PathBuf| fs::read_dir(p).unwrap().flatten().filter(|e| e.path().is_file()).map(|e| (e.path(), fs::read(e.path()).unwrap())).collect::<std::collections::BTreeMap<_, _>>();
        (of(from.dir().to_path_buf()), of(from.pictures_dir(UID).unwrap()))
    };
    let before = files();
    assert_eq!(place::bring_late(&from, &to, None).unwrap(), 1);
    let l = to.load(UID).unwrap();
    assert_eq!(l.runs.iter().map(|r| r.id.as_str()).collect::<Vec<_>>(), ["b1", "c1", "i77"]);
    assert_eq!((l.runs[1].party.len(), l.runs[1].party[0].dps), (1, Some(9000)));
    assert_eq!(to.pictures(UID).into_keys().collect::<Vec<_>>(), ["i77"]);
    assert!(to.load("100000002").unwrap().runs.is_empty());
    assert!(!fs::read_to_string(to.path(UID).unwrap()).unwrap().contains("Somebody"));
    assert!(files() == before, "a later start takes nothing away");
    assert_eq!(place::bring_late(&from, &to, None).unwrap(), 0);
}

#[test]
fn a_waiting_picture_outlives_other_runs() {
    let (_, _, p) = chosen("waiting-picture");
    p.first().put(UID, &over("i1", 10.0)).unwrap();
    p.carry().unwrap();
    // the drive went before the picture was carried; then another run is deleted
    p.first().write_picture(UID, "i1", Page::Result, b"x").unwrap();
    p.first().put(UID, &over("i2", 20.0)).unwrap();
    p.delete(UID, &["i2".into()], false).unwrap();
    p.carry().unwrap();
    assert_eq!((known(&p), p.main().pictures(UID).len()), (vec!["i1".to_string()], 1));
    // and a part that is taken out goes there too
    p.first().write_picture(UID, "i1", Page::Battle, b"x").unwrap();
    p.drop_part(alogs_history::BATTLE_PICTURE).unwrap();
    p.carry().unwrap();
    assert!(p.main().picture(UID, "i1", Page::Battle).is_none());
}

/// The app and the meter both carry: whatever their order, the newest state of a run is the one that stays.
#[test]
fn two_who_carry_at_once_never_bring_an_older_state_back() {
    let (_, _, p) = chosen("two");
    let other = p.clone();
    let stop = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let end = stop.clone();
    let app = std::thread::spawn(move || {
        while !end.load(std::sync::atomic::Ordering::Relaxed) {
            let _ = other.carry();
        }
    });
    for i in 0..60 {
        let id = format!("i{i}");
        p.first().put(UID, &run(&id, f64::from(i))).unwrap();
        let _ = p.carry();
        p.first().put(UID, &over(&id, f64::from(i))).unwrap();
        let _ = p.carry();
    }
    stop.store(true, std::sync::atomic::Ordering::Relaxed);
    app.join().unwrap();
    p.carry().unwrap();
    let l = p.main().load(UID).unwrap();
    assert_eq!((l.runs.len(), l.runs.iter().filter(|r| r.ended.is_none()).count()), (60, 0));
}

#[test]
fn without_team_mates_the_players_own_card_stays() {
    let mut r = over("a1", 1.0);
    r.cards = vec![Member { me: true, dps: Some(5), ..Member::default() }, Member { dps: Some(6), ..Member::default() }];
    let r = r.without_mates();
    assert_eq!((r.cards.len(), r.cards[0].dps, r.mates_left_out), (1, Some(5), true));
}

/// One folder under two names, as a network drive's letter, its server's name and its address are: nothing goes.
#[test]
fn nothing_is_taken_away_from_the_same_folder_under_another_name() {
    let d = folder("same");
    let from = filled(&d.join("records"));
    place::prepare(from.dir(), "here").unwrap();
    // (mklink takes "/Users" for a switch, and the target folder can be given with such slashes)
    let slashes = |p: &Path| p.to_string_lossy().replace('/', "\\");
    let link = |name: &str, to: &Path| {
        let made = std::process::Command::new("cmd").args(["/c", "mklink", "/J"]).arg(slashes(&d.join(name))).arg(slashes(to)).output().unwrap();
        assert!(made.status.success(), "{made:?}");
        d.join(name)
    };
    let to = Store::at(link("other name", from.dir()));
    let whole = |s: &Store| assert_eq!((ids(s).len(), s.pictures(UID).len(), s.characters().len(), s.dir().join(MARK).is_file()), (2, 2, 2, true));
    place::copy(&from, &to, |_, _| true).unwrap(); // (all of it "is there already")
    let e = place::remove_copied(&from, &to, &mut place::Copied::new()).unwrap_err();
    assert!(place::is_same(&e), "{e}");
    whole(&from);
    // another folder, but its pictures are kept in the first one's
    let half = Store::at(d.join("half"));
    place::prepare(half.dir(), "here").unwrap();
    link(r"half\pictures", &from.dir().join("pictures"));
    place::copy(&from, &half, |_, _| true).unwrap();
    assert!(place::remove_copied(&from, &half, &mut place::Copied::new()).is_err());
    whole(&from);
    // nobody can say: nothing goes either
    let gone = Store::at(d.join("nowhere"));
    assert!(place::apart(from.dir(), gone.dir()).is_err_and(|e| !place::is_same(&e)));
    assert!(place::another(from.dir(), gone.dir()).is_err_and(|e| !place::is_same(&e)));
    assert!(place::another(from.dir(), to.dir()).is_err_and(|e| place::is_same(&e)));
    assert!(place::remove_copied(&from, &gone, &mut place::Copied::new()).is_err());
    whole(&from);
    assert!(fs::read_dir(from.dir()).unwrap().flatten().all(|e| !e.file_name().to_string_lossy().ends_with(".tmp")));
    // (a link goes without what it leads to)
    fs::remove_dir(d.join("half").join("pictures")).unwrap();
    fs::remove_dir(to.dir()).unwrap();
    whole(&from);
}

#[test]
fn another_folder_with_a_mark_isnt_taken_for_the_chosen_one() {
    let d = folder("ids");
    let (dir, data) = (d.join("stick"), d.join("data"));
    let id = place::prepare(&dir, "here").unwrap();
    assert_eq!(place::prepare(&dir, "another").unwrap(), id, "a folder keeps its own");
    let p = Place::new(&data, Some(&dir)).marked(Some(&id));
    p.first().put(UID, &over("a1", 10.0)).unwrap();
    p.carry().unwrap();
    // another stick, used for the same once, under the same letter
    fs::rename(&dir, d.join("away")).unwrap();
    assert_ne!(place::prepare(&dir, "here").unwrap(), id);
    p.first().put(UID, &over("b1", 20.0)).unwrap();
    p.delete(UID, &["a1".into()], p.there()).unwrap();
    assert!(!p.there() && p.carry().is_err() && p.main().characters().is_empty());
    fs::remove_dir_all(&dir).unwrap();
    fs::rename(d.join("away"), &dir).unwrap();
    p.carry().unwrap();
    assert_eq!(known(&p), ["b1"]);
    assert!(Place::new(&data, Some(&dir)).marked(Some("")).there(), "no id noted: the mark alone counts");
}

#[test]
fn the_mark_knows_who_else_uses_the_folder() {
    let dir = folder("shared");
    place::prepare(&dir, "here").unwrap();
    assert!(!place::shared(&dir, "here").unwrap());
    let id = place::prepare(&dir, "there").unwrap();
    assert!(place::shared(&dir, "here").unwrap() && place::shared(&dir, "there").unwrap());
    place::leave(&dir, "here").unwrap();
    assert!(!place::shared(&dir, "there").unwrap());
    assert_eq!(place::prepare(&dir, "there").unwrap(), id);
}

#[test]
fn that_earlier_runs_were_taken_over_is_known_whatever_the_folder() {
    let (data, _, p) = chosen("once");
    assert!(!p.taken_over(UID));
    p.note_taken_over(UID).unwrap();
    assert!(Place::new(&data, None).taken_over(UID) && !p.taken_over("100000002"));
    p.main().put("100000002", &over("a1", 10.0)).unwrap();
    p.delete_all("100000002").unwrap();
    assert!(p.taken_over("100000002"), "deleted: they don't come back");
}

/// A picture that comes a moment after its run, while the move is still going on.
#[test]
fn a_picture_that_comes_late_goes_along() {
    let d = folder("late-picture");
    let (from, to) = (filled(&d.join("from")), Store::at(d.join("to")));
    place::prepare(to.dir(), "here").unwrap();
    place::copy(&from, &to, |n, _| { if n == 4 { from.put_picture(UID, "b1", Page::Battle, b"just now").unwrap(); } true }).unwrap();
    assert_eq!(to.pictures(UID).len(), 3);
    from.put_picture(UID, "b1", Page::Result, b"late").unwrap();
    assert_eq!(place::bring_late(&from, &to, Some(&Default::default())).unwrap(), 0);
    assert!(place::remove_copied(&from, &to, &mut place::Copied::new()).unwrap() && !from.dir().exists());
    assert_eq!(fs::read(to.picture(UID, "b1", Page::Result).unwrap()).unwrap(), b"late");
}

#[test]
fn what_was_deleted_stays_deleted_after_a_move() {
    let d = folder("deleted-then-moved");
    let (from, to) = (filled(&d.join("from")), Store::at(d.join("to")));
    from.put(UID, &over("s50", 5.0)).unwrap();
    from.delete(UID, &["s50".into()]).unwrap();
    // (this one is known in the new folder from before: the deletion is the player's latest word)
    to.put(UID, &over("i60", 6.0)).unwrap();
    from.put(UID, &over("i60", 6.0)).unwrap();
    from.delete(UID, &["i60".into()]).unwrap();
    to.put_picture(UID, "i60", Page::Result, b"old").unwrap();
    place::copy(&from, &to, |_, _| true).unwrap();
    to.put(UID, &over("s50", 5.0)).unwrap(); // (the meter's next word about it)
    assert_eq!(ids(&to), ["a1", "b1"]);
    assert!(to.picture(UID, "i60", Page::Result).is_none());
    // when they were goes along: the site's version of them is told by that
    let noted = |s: &Store| fs::read_to_string(s.path(UID).unwrap()).unwrap().lines().filter(|l| l.contains("gone") && l.contains("ended")).count();
    assert_eq!((noted(&from), noted(&to)), (2, 2));
}

/// Back to a folder that still has the copy of before: what was deleted or taken out since stays so.
#[test]
fn an_older_copy_brings_nothing_back() {
    let d = folder("back");
    let (a, b) = (filled(&d.join("a")), Store::at(d.join("b")));
    let mut c = over("c1", 30.0);
    c.party = vec![Member { name: Some("Quillon".into()), me: true, ..Member::default() }, Member { name: Some("Somebody".into()), ..Member::default() }];
    a.put(UID, &c).unwrap();
    a.put_picture(UID, "c1", Page::Battle, b"second page").unwrap();
    a.put_picture(UID, "c1", Page::Result, b"first page").unwrap();
    a.put_picture(UID, "b1", Page::Battle, b"second page").unwrap();
    place::prepare(a.dir(), "here").unwrap();
    place::prepare(b.dir(), "here").unwrap();
    place::copy(&a, &b, |_, _| true).unwrap();
    b.delete(UID, &["a1".into()]).unwrap();
    b.drop_part(UID, MATES).unwrap();
    // (a picture that lost its run is in nobody's way)
    b.write_picture(UID, "x1", Page::Battle, b"nobody's").unwrap();
    b.drop_part(UID, alogs_history::BATTLE_PICTURE).unwrap();
    place::copy(&b, &a, |_, _| true).unwrap();
    assert_eq!(ids(&a), ["b1", "c1"]);
    assert_eq!(a.pictures(UID).into_keys().collect::<Vec<_>>(), ["c1"]);
    assert!(!fs::read_to_string(a.path(UID).unwrap()).unwrap().contains("Somebody"));
    assert!(place::remove_copied(&b, &a, &mut place::Copied::new()).unwrap(), "and all of it is there");
}

/// The older copy knows more of a run than the folder in use: what was taken out is noted there all the same, for a
/// third folder.
#[test]
fn what_was_taken_out_is_noted_wherever_the_run_goes() {
    let d = folder("third");
    let at = |n: &str| Store::at(d.join(n));
    let (a, b, c) = (at("a"), at("b"), at("c"));
    for s in [&a, &b, &c] {
        s.put(UID, &over("b1", 20.0)).unwrap();
        s.put_picture(UID, "b1", Page::Battle, b"second page").unwrap();
    }
    a.put(UID, &Run { score: Some(5), stars: Some(20), ..over("b1", 20.0) }).unwrap();
    b.drop_part(UID, alogs_history::BATTLE_PICTURE).unwrap();
    place::copy(&b, &a, |_, _| true).unwrap();
    assert!(a.pictures(UID).is_empty() && a.load(UID).unwrap().runs[0].score == Some(5));
    place::copy(&a, &c, |_, _| true).unwrap();
    assert!(c.pictures(UID).is_empty());
}

/// Back to a folder with an outdated state of a run that says more than the last one.
#[test]
fn an_outdated_state_never_wins() {
    let d = folder("outdated");
    let (a, b) = (Store::at(d.join("a")), Store::at(d.join("b")));
    a.put(UID, &Run { score: Some(5), stars: Some(20), ..over("i1", 10.0) }).unwrap();
    place::copy(&a, &b, |_, _| true).unwrap();
    b.put(UID, &Run { score: Some(6), ..over("i1", 10.0) }).unwrap();
    place::copy(&b, &a, |_, _| true).unwrap();
    assert_eq!(a.load(UID).unwrap().runs[0].score, Some(6));
    // (nobody knows the order, and both say as much: the folder in use counts)
    let c = Store::at(d.join("c"));
    c.put(UID, &Run { score: Some(7), ..over("i1", 10.0) }).unwrap();
    place::copy(&b, &c, |_, _| true).unwrap();
    assert_eq!(c.load(UID).unwrap().runs[0].score, Some(6));
}

/// A run begins while the pictures are copied; its later state counts, though the line that was copied left the file.
#[test]
fn a_run_that_began_during_the_copy_isnt_left_unfinished() {
    let d = folder("began");
    let (from, to) = (filled(&d.join("from")), Store::at(d.join("to")));
    let full = Run { score: Some(5), stars: Some(20), ..over("i9", 90.0) };
    let copied = place::copy(&from, &to, |n, _| { if n == 4 { from.put(UID, &full).unwrap() }; true }).unwrap();
    from.put(UID, &Run { score: Some(6), ..over("i9", 90.0) }).unwrap();
    from.delete(UID, &["a1".into()]).unwrap(); // (the outdated lines leave the file)
    place::bring_late(&from, &to, Some(&copied)).unwrap();
    assert_eq!(to.load(UID).unwrap().runs.iter().find(|r| r.id == "i9").unwrap().score, Some(6));
}

/// In one move the order of a run's states is known: the later one counts, also when it says less.
#[test]
fn the_later_state_counts_in_a_move() {
    let d = folder("order");
    let (from, to) = (filled(&d.join("from")), Store::at(d.join("to")));
    let full = |id: &str| Run { score: Some(5), stars: Some(20), ..over(id, 10.0) };
    let less = |id: &str| Run { score: Some(6), ..over(id, 10.0) };
    let score = |id: &str| to.load(UID).unwrap().runs.iter().find(|r| r.id == id).unwrap().score;
    from.put_all(UID, &[full("i1"), full("i2"), full("i3")]).unwrap();
    let copied = place::copy(&from, &to, |_, _| true).unwrap();
    from.put(UID, &less("i1")).unwrap();
    from.put(UID, &less("i3")).unwrap();
    from.delete(UID, &["a1".into()]).unwrap(); // (the outdated lines leave the file)
    to.put(UID, &less("i2")).unwrap(); // (the new one is in use)
    place::bring_late(&from, &to, Some(&copied)).unwrap();
    assert_eq!((score("i1"), score("i2"), score("i3")), (Some(6), Some(6), Some(6)));
    // the names taken out in the old folder meanwhile
    let mates = |r: Run| Run { party: vec![Member { name: Some("Somebody".into()), ..Member::default() }], ..r };
    from.put(UID, &mates(full("i4"))).unwrap();
    let copied = place::copy(&from, &to, |_, _| true).unwrap();
    from.drop_part(UID, MATES).unwrap();
    place::bring_late(&from, &to, Some(&copied)).unwrap();
    assert!(!fs::read_to_string(to.path(UID).unwrap()).unwrap().contains("Somebody"));
}

/// Cut off while it was written: nobody can say who used the folder.
#[test]
fn a_broken_mark_never_says_that_nobody_else_is_there() {
    let d = folder("broken-mark");
    place::prepare(&d, "here").unwrap();
    assert!(!place::shared(&d, "here").unwrap());
    for text in ["", "{\"id\": \"ab", "\0\0\0\0"] {
        fs::write(d.join(MARK), text).unwrap();
        assert!(place::shared(&d, "here").unwrap(), "{text:?}");
        assert!(!place::prepare(&d, "here").unwrap().is_empty() && place::shared(&d, "here").unwrap());
    }
}

/// Back in aLogs' own folder while a run still waits (the disk was full for a moment): what is known of it later goes
/// behind it, so that the waiting line, carried last, isn't an older state that wins.
#[test]
fn back_home_a_later_state_isnt_overtaken_by_one_that_still_waits() {
    let (data, _, p) = chosen("back-home");
    let full = Run { score: Some(5), stars: Some(20), ..over("i1", 10.0) };
    p.first().put(UID, &over("i1", 10.0)).unwrap();
    let home = Place::new(&data, None);
    home.first().put(UID, &full).unwrap();
    assert_eq!(home.load(UID, true).unwrap().runs[0].score, Some(5));
    home.carry().unwrap();
    assert_eq!((home.main().load(UID).unwrap().runs[0].score, home.waits()), (Some(5), false));
    home.first().put(UID, &over("i2", 20.0)).unwrap();
    assert_eq!((ids(home.main()).len(), home.waits()), (2, false), "with nothing on its way it is written there at once");
}

/// A move broke off at its end: the run was in the new folder already, a picture of it wasn't.
#[test]
fn a_later_start_fetches_the_picture_of_a_run_that_went_ahead() {
    let d = folder("picture-behind");
    let (from, to) = (filled(&d.join("old")), Store::at(d.join("new")));
    to.put_all(UID, &[over("a1", 10.0), over("b1", 20.0)]).unwrap();
    to.put_picture(UID, "a1", Page::Battle, b"second page").unwrap();
    to.drop_part(UID, alogs_history::BATTLE_PICTURE).unwrap();
    assert_eq!(place::bring_late(&from, &to, None).unwrap(), 1, "the other character's run");
    assert_eq!(fs::read(to.picture(UID, "a1", Page::Result).unwrap()).unwrap(), b"first page");
    assert!(to.picture(UID, "a1", Page::Battle).is_none(), "what was taken out stays out");
}

/// A run was deleted while a move copied it, and aLogs was closed before the move's end.
#[test]
fn a_later_start_deletes_what_was_deleted_during_a_broken_off_move() {
    let d = folder("deleted-in-a-broken-off-move");
    let (from, to) = (Store::at(d.join("old")), Store::at(d.join("new")));
    for s in [&from, &to] {
        s.put_all(UID, &[over("a1", 10.0), over("b1", 20.0)]).unwrap();
    }
    from.delete(UID, &["a1".into()]).unwrap();
    place::bring_late(&from, &to, None).unwrap();
    assert_eq!(ids(&to).len(), 2, "after a move that ended, the new folder has the last word");
    place::bring_late_and_deleted(&from, &to).unwrap();
    assert_eq!(ids(&to), ["b1"]);
}

/// The meter read the page again during the move, and wrote it where the run was still. Never the other way round.
#[test]
fn a_move_takes_the_later_look_at_a_page() {
    let d = folder("later-look");
    let (from, to) = (filled(&d.join("old")), Store::at(d.join("new")));
    let mut copied = place::copy(&from, &to, |_, _| true).unwrap();
    let look = |s: &Store, jpeg: &[u8]| {
        std::thread::sleep(std::time::Duration::from_millis(20));
        s.write_picture(UID, "a1", Page::Result, jpeg).unwrap();
    };
    let of = |s: &Store| fs::read(s.picture(UID, "a1", Page::Result).unwrap()).unwrap();
    look(&from, b"read again");
    place::bring_late(&from, &to, Some(&copied)).unwrap();
    assert_eq!(of(&to), b"read again");
    look(&to, b"and once more");
    place::bring_late(&from, &to, Some(&copied)).unwrap();
    assert_eq!(of(&to), b"and once more");
    assert!(!place::remove_copied(&from, &to, &mut copied).unwrap(), "the two differ");
}

/// The carry broke off between a run and its picture, and the page was read again since.
#[test]
fn a_picture_that_waits_alone_doesnt_overtake_a_later_one() {
    let p = Place::new(&folder("picture-waits"), None);
    p.main().put(UID, &over("a1", 10.0)).unwrap();
    p.waiting().write_picture(UID, "a1", Page::Result, b"first look").unwrap();
    let s = p.first();
    if s == p.waiting() { s.write_picture(UID, "a1", Page::Result, b"later") } else { s.put_picture(UID, "a1", Page::Result, b"later").map(drop) }.unwrap();
    p.carry().unwrap();
    assert_eq!(fs::read(p.main().picture(UID, "a1", Page::Result).unwrap()).unwrap(), b"later");
    assert!(p.first() == p.main(), "nothing waits any more");
}

/// The run went ahead to the new folder, its pictures are only in the old one still, and the player takes that part out.
#[test]
fn a_part_that_was_taken_out_doesnt_come_back_with_a_picture_left_behind() {
    let d = folder("picture-left-behind");
    let (from, to) = (filled(&d.join("old")), Store::at(d.join("new")));
    from.write_picture(UID, "a1", Page::Battle, b"second page").unwrap();
    to.put_all(UID, &[over("a1", 10.0), over("b1", 20.0), run("open", 30.0)]).unwrap();
    to.drop_part(UID, alogs_history::BATTLE_PICTURE).unwrap();
    place::bring_late(&from, &to, None).unwrap();
    assert!(to.picture(UID, "a1", Page::Battle).is_none());
    assert!(to.picture(UID, "a1", Page::Result).is_some(), "the other page wasn't taken out");
    let noted = |id: &str| !to.load(UID).unwrap().runs.iter().find(|r| r.id == id).unwrap().left_out.is_empty();
    assert!(noted("b1") && !noted("open"), "the picture of a run going on is yet to come");
}

/// Whoever deletes a folder deletes the ones in it.
#[test]
fn a_folder_with_another_record_in_it_is_known() {
    let d = folder("another-inside");
    filled(&d);
    assert!(!place::holds_another(&d), "its own pictures are none");
    fs::create_dir_all(d.join("games").join("empty")).unwrap();
    assert!(!place::holds_another(&d));
    filled(&d.join("games").join(place::INSIDE));
    assert!(place::holds_another(&d));
}

/// "Not there" is never taken for "nobody uses it".
#[test]
fn a_folder_that_isnt_there_says_nothing_of_who_uses_it() {
    let gone = folder("no-answer").join("gone");
    assert!(place::shared(&gone, "me").is_err());
    assert!(place::leave(&gone, "me").is_err() && !gone.exists());
    assert_eq!(place::id_of(&gone).unwrap(), None, "but aLogs' own folder may be gone after a move");
}

/// The question before a move: may what is in the folder be taken away again when the move is stopped?
#[test]
fn a_folder_that_isnt_there_is_no_empty_folder() {
    let d = folder("no-empty");
    assert!(place::holds_records_now(&d.join("gone")).is_err());
    assert!(!place::holds_records(&d.join("gone")).unwrap(), "a copy that was deleted holds none");
    assert!(!place::holds_records_now(&d).unwrap());
    filled(&d);
    assert!(place::holds_records_now(&d).unwrap());
}

#[test]
fn nobody_vouches_for_folders_deeper_than_the_look() {
    let d = folder("deep");
    filled(&d);
    fs::create_dir_all(d.join("a").join("b").join("c")).unwrap();
    assert!(!place::holds_another(&d), "looked at, and nothing there");
    filled(&d.join("a").join("b").join("c").join("d"));
    assert!(place::holds_another(&d));
}

fn site(mut r: Run) -> Run {
    // (what the site has can say more than the record's own)
    (r.earlier, r.from_site, r.damage, r.score, r.team) = (true, true, Some(1), Some(2), vec!["Rookey".into()]);
    r
}

/// A win the record saw itself: its id and its beginning are its first level's.
fn win(id: &str, at: f64) -> Run {
    let mut r = Run::new(id.into(), SIM, at);
    r.time_s = Some(300.0);
    r.end(at + 330.0, Outcome::Cleared, None);
    r
}

/// The site's version of it, sent a little after its end.
fn wins(id: &str, own: &Run) -> Run {
    let at = own.ended.unwrap() + 12.0;
    let mut r = site(Run { id: id.into(), at, ..own.clone() });
    r.end(at, Outcome::Cleared, None);
    r
}

/// The runs of the site were got into one folder, and another one has the player's own record of them.
#[test]
fn the_players_own_run_counts_before_the_sites_when_two_folders_join() {
    let own = [over("i1", 10.0), win("s1", 1000.0)];
    let theirs = [site(over("i1", 10.0)), wins("s2", &own[1]), site(over("i5", 90.0))];
    for own_moves in [true, false] {
        let d = folder(if own_moves { "own-moves" } else { "own-stays" });
        let (a, b) = (Store::at(d.join("a")), Store::at(d.join("b")));
        a.put_all(UID, &own).unwrap();
        b.put_all(UID, &theirs).unwrap();
        a.put_picture(UID, "i1", Page::Result, b"own").unwrap();
        b.put_picture(UID, "s2", Page::Result, b"theirs").unwrap();
        let (from, to) = if own_moves { (&a, &b) } else { (&b, &a) };
        place::copy(from, to, |_, _| true).unwrap();
        let runs = to.load(UID).unwrap().runs;
        assert_eq!(runs.iter().map(|r| (r.id.as_str(), r.from_site)).collect::<Vec<_>>(), [("i1", false), ("i5", true), ("s1", false)], "{own_moves}");
        assert!(!runs[0].earlier && fs::read(to.picture(UID, "i1", Page::Result).unwrap()).unwrap() == b"own");
        assert!(to.picture(UID, "s2", Page::Result).is_none(), "{own_moves}");
        assert_eq!(to.picture(UID, "s1", Page::Result).is_some(), own_moves, "the site's picture of it goes to the own one that has none, where both are");
        // the same again changes nothing
        let was = fs::read(to.path(UID).unwrap()).unwrap();
        place::copy(from, to, |_, _| true).unwrap();
        assert_eq!(fs::read(to.path(UID).unwrap()).unwrap(), was);
    }
}

/// Two PCs share the folder: one waits with the site's version of runs the other has brought its own record of.
#[test]
fn the_sites_version_that_comes_late_never_goes_over_the_players_own() {
    let (_, _, p) = chosen("late-site");
    let own = [over("i1", 10.0), win("s1", 1000.0)];
    p.main().put_all(UID, &own).unwrap();
    p.first().put_all(UID, &[site(over("i1", 10.0)), wins("s2", &own[1]), site(over("i5", 90.0))]).unwrap();
    p.first().write_picture(UID, "s2", Page::Result, b"theirs").unwrap();
    p.carry().unwrap();
    let runs = p.main().load(UID).unwrap().runs;
    assert_eq!(runs.iter().map(|r| (r.id.as_str(), r.from_site)).collect::<Vec<_>>(), [("i1", false), ("i5", true), ("s1", false)]);
    assert_eq!(fs::read(p.main().picture(UID, "s1", Page::Result).unwrap()).unwrap(), b"theirs");
    assert!(!p.waits() && p.waiting().pictures(UID).is_empty(), "nothing goes on waiting");
    // the player's own comes last
    let (_, _, p) = chosen("late-own");
    p.main().put_all(UID, &[site(over("i1", 10.0)), wins("s2", &own[1])]).unwrap();
    p.main().put_picture(UID, "s2", Page::Result, b"theirs").unwrap();
    p.first().put_all(UID, &own).unwrap();
    p.carry().unwrap();
    assert_eq!(p.main().load(UID).unwrap().runs, own);
    assert_eq!(fs::read(p.main().picture(UID, "s1", Page::Result).unwrap()).unwrap(), b"theirs");
}

/// A new folder without the runs of the old one knows what was deleted there, and loses none of its own by it.
#[test]
fn what_was_deleted_is_known_in_a_folder_used_without_the_runs() {
    let d = folder("deleted-known");
    let (a, b) = (Store::at(d.join("a")), Store::at(d.join("b")));
    a.put_all(UID, &[over("i1", 10.0), over("i2", 20.0), over("i3", 30.0)]).unwrap();
    a.delete(UID, &["i1".into(), "i2".into()]).unwrap();
    b.put(UID, &over("i2", 20.0)).unwrap();
    place::bring_deleted(&a, &b).unwrap();
    b.put_all(UID, &[over("i1", 10.0), over("i3", 30.0)]).unwrap();
    assert_eq!(ids(&b), ["i2", "i3"]);
}

/// A picture that can't be deleted now (open in another program) goes with the next look, and so does its run.
#[cfg(windows)]
#[test]
fn a_picture_in_use_keeps_its_old_run_until_the_next_look() {
    use std::os::windows::fs::OpenOptionsExt;
    let (_, _, p) = chosen("older-in-use");
    p.main().put_all(UID, &[over("i1", 10.0), over("i2", 20.0)]).unwrap();
    for id in ["i1", "i2"] {
        p.main().put_picture(UID, id, Page::Result, b"p").unwrap();
    }
    let in_use = fs::OpenOptions::new().read(true).share_mode(1).open(p.main().picture(UID, "i2", Page::Result).unwrap()).unwrap();
    assert!(p.drop_older(100.0).is_err());
    drop(in_use);
    assert_eq!((p.older(100.0).unwrap(), p.drop_older(100.0).unwrap()), (2, 2));
    assert!(known(&p).is_empty() && p.main().pictures(UID).is_empty());
}

/// The player chose how long runs are kept.
#[test]
fn what_is_too_old_goes_with_its_pictures_and_isnt_noted_as_deleted() {
    let (_, dir, p) = chosen("older");
    let mut long = run("i2", 50.0); // begun before, over after
    long.end(120.0, Outcome::Cleared, None);
    let sim = |id: &str, result| Run { result, ..Run::new(id.into(), SIM, 20.0) };
    let (left, lost) = (sim("s6", None), sim("s7", Some(Outcome::Unknown))); // (one may go on; how the other ended nobody saw)
    p.main().put_all(UID, &[over("i1", 10.0), long, over("i3", 200.0), run("i4", 20.0), left, lost]).unwrap();
    for id in ["i1", "i2"] {
        p.main().put_picture(UID, id, Page::Result, b"p").unwrap();
    }
    p.first().put(UID, &over("i5", 30.0)).unwrap();
    p.first().write_picture(UID, "i1", Page::Battle, b"p").unwrap();
    fs::write(dir.join("notes.txt"), "mine").unwrap();
    // over while the folder was away: what the folder says of them is older than they are, or doesn't know that they are over
    let sim_over = |id: &str, at: f64, end: f64| { let mut r = Run::new(id.into(), SIM, at); r.end(end, Outcome::Cleared, None); r };
    p.main().put_all(UID, &[Run::new("s8".into(), SIM, 15.0), Run::new("s9".into(), SIM, 16.0)]).unwrap();
    p.first().put_all(UID, &[sim_over("s8", 15.0, 150.0), sim_over("s9", 16.0, 90.0)]).unwrap();
    p.first().write_picture(UID, "s8", Page::Result, b"p").unwrap();
    assert_eq!(p.older(100.0).unwrap(), 5, "what the player is asked about is what goes");
    assert_eq!(p.drop_older(100.0).unwrap(), 5);
    assert_eq!(known(&p), ["s8", "s6", "i2", "i3"], "what may still go on stays, however old");
    p.carry().unwrap();
    assert!(p.main().picture(UID, "s8", Page::Result).is_some());
    assert!(p.main().picture(UID, "i1", Page::Result).is_none() && p.main().picture(UID, "i2", Page::Result).is_some());
    assert!(!p.waits() && p.waiting().pictures(UID).is_empty() && dir.join("notes.txt").exists());
    assert!(!fs::read_to_string(p.main().path(UID).unwrap()).unwrap().contains("gone"));
    // nothing too old: the file isn't touched
    let was = fs::metadata(p.main().path(UID).unwrap()).unwrap().modified().unwrap();
    assert_eq!((p.older(100.0).unwrap(), p.drop_older(100.0).unwrap()), (0, 0));
    assert_eq!(fs::metadata(p.main().path(UID).unwrap()).unwrap().modified().unwrap(), was);
    // a folder that has just gone is no folder without old runs
    fs::rename(&dir, dir.with_extension("away")).unwrap();
    assert!(p.older(100.0).is_err());
}
