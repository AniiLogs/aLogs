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
    let (_, dir, p) = chosen("deleted");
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
    assert!(p.waiting().pictures(UID).is_empty());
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
    place::remove_moved(&from, &to, 0.0).unwrap();
    assert_eq!(ids(&to), ["a1", "b1", "late"]);
    assert_eq!((to.pictures(UID).len(), to.load("100000002").unwrap().runs.len()), (2, 1));
    assert_eq!(fs::read_dir(d.join("old")).unwrap().flatten().map(|e| e.file_name()).collect::<Vec<_>>(), ["mine.txt"], "somebody else's file stays");
    place::remove_moved(&from, &to, 0.0).unwrap();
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
    place::remove_moved(&from, &to, 0.0).unwrap();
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
    assert!(place::copy(&from, &to, |_, _| true).is_err() && place::remove_moved(&from, &to, 0.0).is_err());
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
    place::remove_moved(&from, &to, 0.0).unwrap();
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
    let hour_ago = std::time::SystemTime::now() - std::time::Duration::from_secs(3600);
    for stem in from.pictures(UID).into_keys() {
        fs::File::options().write(true).open(from.pictures_dir(UID).unwrap().join(format!("{stem}.jpg"))).unwrap().set_modified(hour_ago).unwrap();
    }
    let began = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs_f64();
    place::prepare(to.dir(), "here").unwrap();
    place::copy(&from, &to, |_, _| true).unwrap();
    // the old copy couldn't be taken away; the player goes on in the new folder
    to.delete(UID, &["a1".into()]).unwrap();
    to.drop_part(UID, MATES).unwrap();
    to.drop_part(UID, alogs_history::BATTLE_PICTURE).unwrap();
    to.delete_all("100000002").unwrap();
    // and something came to the old one late
    c.party[0].dps = Some(9000);
    c.party[0].taken = Some(1);
    from.put(UID, &c).unwrap();
    from.put_picture(UID, "b1", Page::Result, b"late").unwrap();
    place::remove_moved(&from, &to, began).unwrap();
    let l = to.load(UID).unwrap();
    assert_eq!(l.runs.iter().map(|r| r.id.as_str()).collect::<Vec<_>>(), ["b1", "c1"]);
    assert_eq!((l.runs[1].party.len(), l.runs[1].party[0].dps), (1, Some(9000)));
    assert_eq!(to.pictures(UID).into_keys().collect::<Vec<_>>(), ["b1"]);
    assert!(to.load("100000002").unwrap().runs.is_empty() && !from.dir().exists());
    assert!(!fs::read_to_string(to.path(UID).unwrap()).unwrap().contains("Somebody"));
}

#[test]
fn an_old_folder_on_a_drive_that_is_gone_is_for_later() {
    let d = folder("later");
    let to = Store::at(d.join("new"));
    assert!(place::remove_moved(&Store::at(d.join("stick").join("runs")), &to, 0.0).is_err());
    fs::create_dir_all(d.join("stick")).unwrap();
    place::remove_moved(&Store::at(d.join("stick").join("runs")), &to, 0.0).unwrap();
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
    let long_ago = std::time::SystemTime::now() - std::time::Duration::from_secs(3600);
    for stem in from.pictures(UID).into_keys() {
        fs::File::options().write(true).open(from.pictures_dir(UID).unwrap().join(format!("{stem}.jpg"))).unwrap().set_modified(long_ago).unwrap();
    }
    place::prepare(from.dir(), "here").unwrap();
    let link = |name: &str, to: &Path| {
        let made = std::process::Command::new("cmd").args(["/c", "mklink", "/J"]).arg(d.join(name)).arg(to).output().unwrap();
        assert!(made.status.success(), "{made:?}");
        d.join(name)
    };
    let to = Store::at(link("other name", from.dir()));
    let whole = |s: &Store| assert_eq!((ids(s).len(), s.pictures(UID).len(), s.characters().len(), s.dir().join(MARK).is_file()), (2, 2, 2, true));
    place::copy(&from, &to, |_, _| true).unwrap(); // (all of it "is there already")
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs_f64();
    let e = place::remove_moved(&from, &to, now).unwrap_err();
    assert!(place::is_same(&e), "{e}");
    whole(&from);
    // another folder, but its pictures are kept in the first one's
    let half = Store::at(d.join("half"));
    place::prepare(half.dir(), "here").unwrap();
    link(r"half\pictures", &from.dir().join("pictures"));
    place::copy(&from, &half, |_, _| true).unwrap();
    assert!(place::remove_moved(&from, &half, now).is_err());
    whole(&from);
    // nobody can say: nothing goes either
    let gone = Store::at(d.join("nowhere"));
    assert!(place::apart(from.dir(), gone.dir()).is_err_and(|e| !place::is_same(&e)));
    assert!(place::remove_moved(&from, &gone, now).is_err());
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

/// A run that comes late, with a picture older than the copy (another stick's, or a server's clock is behind).
#[test]
fn a_picture_that_wasnt_copied_is_never_taken_for_one_taken_out() {
    let d = folder("late-picture");
    let (from, to) = (filled(&d.join("from")), Store::at(d.join("to")));
    place::prepare(to.dir(), "here").unwrap();
    place::copy(&from, &to, |_, _| true).unwrap();
    from.put(UID, &over("i77", 50.0)).unwrap();
    from.put_picture(UID, "i77", Page::Result, b"late").unwrap();
    let old = fs::File::options().write(true).open(from.picture(UID, "i77", Page::Result).unwrap()).unwrap();
    old.set_modified(std::time::SystemTime::now() - std::time::Duration::from_secs(3600)).unwrap();
    drop(old);
    place::remove_moved(&from, &to, place::clock(to.dir()).unwrap()).unwrap();
    assert_eq!(fs::read(to.picture(UID, "i77", Page::Result).unwrap()).unwrap(), b"late");
    assert!(!from.dir().exists());
}

#[test]
fn what_was_deleted_stays_deleted_after_a_move() {
    let d = folder("deleted-then-moved");
    let (from, to) = (filled(&d.join("from")), Store::at(d.join("to")));
    from.put(UID, &over("s50", 5.0)).unwrap();
    from.delete(UID, &["s50".into()]).unwrap();
    // (this one was deleted there and is known in the new folder: it stays)
    to.put(UID, &over("i60", 6.0)).unwrap();
    from.put(UID, &over("i60", 6.0)).unwrap();
    from.delete(UID, &["i60".into()]).unwrap();
    place::copy(&from, &to, |_, _| true).unwrap();
    to.put(UID, &over("s50", 5.0)).unwrap(); // (the meter's next word about it)
    assert!(!ids(&to).iter().any(|i| i == "s50") && ids(&to).iter().any(|i| i == "i60"), "{:?}", ids(&to));
}
