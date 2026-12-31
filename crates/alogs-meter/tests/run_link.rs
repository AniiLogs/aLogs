//! "Copy the link to my run" (run_link.rs): the sender against a stand-in for the site, with a stand-in clipboard.

use alogs_meter::run_link::{REMEMBERED, RunLinks, link_to_copy};
use alogs_meter::submit::Submitter;
use alogs_pyval::{Value, dict};
use std::io::{Read, Write};
use std::path::PathBuf;
use std::sync::atomic::Ordering;
use std::sync::mpsc::{Receiver, channel};
use std::sync::{Arc, Mutex};
use std::time::Duration;

type Copied = Arc<Mutex<Vec<String>>>;

fn folder(name: &str) -> PathBuf {
    let data = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&data);
    std::fs::create_dir_all(data.join("logs").join("submit_queue")).unwrap();
    std::fs::create_dir_all(data.join("logs").join("screens")).unwrap();
    // (an account that has been here before: no break counts of past runs to queue)
    std::fs::write(data.join("logs").join("past_breaks_sent"), b"").unwrap();
    data
}

fn v(s: &str) -> Value {
    Value::json_loads(s).unwrap()
}

/// A run's queued record or clip, in the sender's queue.
fn queue(data: &std::path::Path, name: &str, item: &str) {
    std::fs::write(data.join("logs/submit_queue").join(name), item).unwrap();
}
fn record(kind: &str, run: &str, played: i64) -> String {
    format!(r#"{{"endpoint": "submissions", "payload": {{"kind": "{kind}", "clientRunId": "{run}", "playedAt": {played}}}, "queued_at": {played}}}"#)
}

/// Sends what is queued to a site that answers `answers` in order (status, body); gives the asked paths and what the
/// meter's loop was handed. The clipboard takes everything unless `busy`.
fn send_all(data: &std::path::Path, on: bool, answers: &[(u16, &str)], copied: &Copied, busy: bool) -> (Vec<String>, Vec<(Value, Value)>, usize) {
    let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}", l.local_addr().unwrap());
    let answers: Vec<(u16, String)> = answers.iter().map(|(s, b)| (*s, b.to_string())).collect();
    let site = std::thread::spawn(move || {
        let mut asked = vec![];
        for (status, body) in answers {
            let (mut c, _) = l.accept().unwrap();
            c.set_read_timeout(Some(Duration::from_millis(250))).unwrap();
            let (mut all, mut b) = (vec![], [0u8; 4096]);
            while let Ok(n) = c.read(&mut b) {
                if n == 0 {
                    break;
                }
                all.extend_from_slice(&b[..n]);
            }
            asked.push(String::from_utf8_lossy(&all).split(' ').nth(1).unwrap_or("").to_string());
            write!(c, "HTTP/1.1 {status} X\r\nconnection: close\r\ncontent-length: {}\r\n\r\n{body}", body.len()).unwrap();
        }
        asked
    });
    std::fs::write(data.join("settings.json"), format!(r#"{{"leaderboard": {{"submit": true, "token": "alb_test", "api_url": "{url}", "copy_link": {on}}}}}"#)).unwrap();
    alogs_protocol::accounts::Accounts::from_one_sign_in("alb_test", &["1".into()]).save(&data).unwrap();
    let s = Submitter::new(data.to_path_buf());
    let put = copied.clone();
    s.links.lock().unwrap().clipboard = Box::new(move |t| if busy { Err("the clipboard is busy".into()) } else { put.lock().unwrap().push(t.into()); Ok(()) });
    let (tx, rx): (_, Receiver<(Value, Value)>) = channel();
    *s.on_sent.lock().unwrap() = Some(tx);
    let runner = s.clone();
    let sender = std::thread::spawn(move || runner.run());
    // a clip with no file, dropped without a request: it only wakes the sender
    let wake = || s.enqueue_clip(None, "none", "none", 1, 1, 0.0, 0.0, "logs/screens/none.mp4");
    wake();
    let asked = site.join().unwrap();
    std::thread::sleep(Duration::from_millis(300));
    s.stop.store(true, Ordering::SeqCst);
    wake();
    sender.join().unwrap();
    s.finish(Duration::from_secs(5));
    for e in std::fs::read_dir(data.join("logs/submit_queue")).unwrap().flatten() {
        if e.file_name().to_string_lossy().starts_with("none__") {
            let _ = std::fs::remove_file(e.path());
        }
    }
    let left = std::fs::read_dir(data.join("logs/submit_queue")).unwrap().flatten().filter(|e| e.path().extension().is_some_and(|x| x == "json")).count();
    (asked, rx.try_iter().collect(), left)
}

const LINK: &str = "https://aniilogs.app/lb/abcde";
fn taken(link: &str) -> String {
    format!(r#"{{"ok": true, "submissionId": "s1", "link": "{link}"}}"#)
}

#[test]
fn off_by_default_and_off_asks_for_nothing() {
    let data = folder("link-off");
    assert!(matches!(alogs_protocol::settings::defaults().get("leaderboard").get("copy_link"), Value::Bool(false)));
    let copied = Copied::default();
    queue(&data, "sim_run__a.json", &record("sim_run", "a", 100));
    let (asked, sent, left) = send_all(&data, false, &[(201, &taken(LINK))], &copied, false);
    assert_eq!(asked, ["/leaderboard/submissions"]);
    assert!(copied.lock().unwrap().is_empty());
    assert_eq!((sent.len(), left), (1, 0));
    assert!(sent[0].1.get("linkCopied").is_none());
}

#[test]
fn every_kind_of_run_is_copied_once_and_the_newest_stays() {
    let data = folder("link-kinds");
    let copied = Copied::default();
    // in the order the sender takes them: the Egg Heist match, the Interlink runs, the Sim run (the oldest)
    queue(&data, "eggheist_match__e.json", &record("eggheist_match", "e", 200));
    queue(&data, "interlink_run__i1.json", &record("interlink_run", "i1", 300));
    queue(&data, "interlink_run__i2.json", &record("interlink_run", "i2", 400));
    queue(&data, "sim_run__s.json", &record("sim_run", "s", 100));
    let link = |n: &str| taken(&format!("https://aniilogs.app/lb/{n}"));
    let (asked, sent, left) = send_all(&data, true, &[(201, &link("eeeee")), (201, &link("iiii2")), (201, &link("iiii3")), (201, &link("sssss"))], &copied, false);
    assert!(asked.iter().all(|a| a == "/leaderboard/submissions?link=1"), "{asked:?}");
    assert_eq!(copied.lock().unwrap().last().unwrap(), "https://aniilogs.app/lb/iiii3", "the run played last stays on the clipboard");
    assert_eq!(copied.lock().unwrap().len(), 3);
    assert_eq!(sent.iter().map(|s| s.1.get("linkCopied").truthy()).collect::<Vec<_>>(), [true, true, true, false]);
    assert_eq!(left, 0);

    // updates of them, in an aLogs started again: nothing is asked or copied; nor is the one passed over
    queue(&data, "interlink_run__i2.json", &record("interlink_run", "i2", 400));
    queue(&data, "sim_run__s.json", &record("sim_run", "s", 100));
    let (asked, ..) = send_all(&data, true, &[(200, &link("iiii3")), (200, &link("sssss"))], &copied, false);
    assert_eq!(asked, ["/leaderboard/submissions"; 2]);
    assert_eq!(copied.lock().unwrap().len(), 3);
}

#[test]
fn a_rank_and_a_run_note_have_no_link() {
    let links = RunLinks::new(&folder("link-none"));
    for kind in ["eggheist_season", "interlink_best", "interlink_presence"] {
        assert!(!links.asks(&dict([("kind", Value::Str(kind.into())), ("clientRunId", Value::Str("x".into()))])), "{kind}");
    }
    assert!(!links.asks(&v(r#"{"kind": "sim_run"}"#)));
}

#[test]
fn a_failed_or_rejected_send_copies_nothing() {
    for (status, left_queued) in [(503u16, 1), (400, 0)] {
        let data = folder(&format!("link-failed-{status}"));
        let copied = Copied::default();
        queue(&data, "sim_run__a.json", &record("sim_run", "a", 100));
        let (_, sent, left) = send_all(&data, true, &[(status, &taken(LINK))], &copied, false);
        assert!(copied.lock().unwrap().is_empty(), "{status}");
        assert_eq!((sent.len(), left), (0, left_queued), "{status}");
        if status == 503 {
            // it goes through later: copied then
            let (asked, sent, left) = send_all(&data, true, &[(201, &taken(LINK))], &copied, false);
            assert_eq!(asked, ["/leaderboard/submissions?link=1"]);
            assert_eq!(*copied.lock().unwrap(), [LINK]);
            assert_eq!((sent.len(), left), (1, 0));
        }
    }
}

#[test]
fn a_run_held_for_review_copies_nothing_until_an_answer_has_its_link() {
    let data = folder("link-held");
    let copied = Copied::default();
    queue(&data, "sim_run__a.json", &record("sim_run", "a", 100));
    let (_, sent, _) = send_all(&data, true, &[(201, r#"{"ok": true, "submissionId": "s1", "hidden": "check"}"#)], &copied, false);
    assert!(copied.lock().unwrap().is_empty());
    assert!(!sent[0].1.get("linkCopied").truthy());
}

#[test]
fn a_run_that_waits_for_its_clip_is_copied_with_the_clip() {
    let data = folder("link-clip");
    let copied = Copied::default();
    std::fs::write(data.join("logs/screens/c.mp4"), b"mp4").unwrap();
    queue(&data, "sim_run__a.json", &record("sim_run", "a", 100));
    queue(&data, "sim_run__a__clip1.json", r#"{"endpoint": "submissions/clips", "payload": {"kind": "sim_run", "clientRunId": "a", "n": 1, "of": 1, "at": 90.0, "t": 2.0}, "clip": "logs/screens/c.mp4", "queued_at": 101.0}"#);
    let (asked, sent, left) = send_all(&data, true, &[(201, r#"{"ok": true, "submissionId": "s1", "linkAfterClip": true}"#), (200, &taken(LINK))], &copied, false);
    assert_eq!(asked, ["/leaderboard/submissions?link=1", "/leaderboard/submissions/clips?link=1"]);
    assert_eq!(*copied.lock().unwrap(), [LINK]);
    assert_eq!((sent.len(), left), (2, 0));
    assert!(sent[1].1.get("clip").truthy() && sent[1].1.get("linkCopied").truthy());
}

#[test]
fn a_busy_clipboard_never_stops_the_send() {
    let data = folder("link-busy");
    let copied = Copied::default();
    queue(&data, "sim_run__a.json", &record("sim_run", "a", 100));
    queue(&data, "sim_run__b.json", &record("sim_run", "b", 200));
    let (_, sent, left) = send_all(&data, true, &[(201, &taken(LINK)), (201, &taken(LINK))], &copied, true);
    assert_eq!((sent.len(), left), (2, 0), "both went");
    assert!(sent.iter().all(|s| !s.1.get("linkCopied").truthy()), "and nothing says a link was copied");
    // the run's next answer tries again
    queue(&data, "sim_run__b.json", &record("sim_run", "b", 200));
    send_all(&data, true, &[(200, &taken(LINK))], &copied, false);
    assert_eq!(*copied.lock().unwrap(), [LINK]);
}

#[test]
fn only_a_web_link_is_copied_and_a_short_one_in_alogs_language() {
    assert_eq!(link_to_copy(LINK, "en").as_deref(), Some(LINK));
    assert_eq!(link_to_copy(LINK, "fr-FR").as_deref(), Some("https://aniilogs.app/lb/abcde?lang=fr-FR"));
    let own = "https://aniilogs.app/leaderboard/?mode=sim&run=abcdefgh1234";
    assert_eq!(link_to_copy(own, "fr-FR").as_deref(), Some(own));
    for bad in ["", "http://aniilogs.app/lb/abcde", "javascript:alert(1)", "https://aniilogs.app/lb/abcde\nrun this", "https://aniilogs.app/a b"] {
        assert_eq!(link_to_copy(bad, "en"), None, "{bad:?}");
    }
    assert_eq!(link_to_copy(&format!("https://{}", "a".repeat(400)), "en"), None);
}

#[test]
fn the_memory_is_bounded_and_a_clock_set_back_does_not_stop_it() {
    let data = folder("link-memory");
    let mut links = RunLinks::new(&data);
    links.clipboard = Box::new(|_| Ok(()));
    let run = |n: usize| dict([("kind", Value::Str("sim_run".into())), ("clientRunId", Value::Str(format!("r{n}")))]);
    let link = Value::Str(LINK.into());
    for n in 0..REMEMBERED + 5 {
        assert!(links.answered(&run(n), 1000.0 + n as f64, &link, "en", 5000.0));
    }
    let again = RunLinks::new(&data);
    assert!(again.asks(&run(4)) && !again.asks(&run(5)) && !again.asks(&run(REMEMBERED + 4)));
    // a run "played" in a future that was a wrong clock, then one now
    assert!(links.answered(&run(900), 90_000.0, &link, "en", 5000.0));
    assert!(links.answered(&run(901), 5000.0, &link, "en", 5010.0));
}

#[test]
fn a_run_the_site_took_is_remembered_with_its_page() {
    let data = folder("sent-runs");
    let copied = Copied::default();
    let run = |kind: &str, uid: &str| format!(r#"{{"endpoint": "submissions", "uid": "1", "payload": {{"kind": "{kind}", "clientRunId": "r", "gameUid": "{uid}", "playedAt": 100}}, "queued_at": 100}}"#);
    let list = || v(&std::fs::read_to_string(data.join("logs/sent_runs.json")).unwrap());
    queue(&data, "interlink_run__r.json", &run("interlink_run", "1"));
    queue(&data, "zz__r.json", &run("eggheist_season", "1"));
    queue(&data, "sim_run__r.json", &run("sim_run", "1"));
    let (asked, ..) = send_all(&data, false, &[(201, r#"{"submissionId": "s-1"}"#), (201, r#"{"submissionId": "a&b"}"#), (201, r#"{"submissionId": "s-9"}"#)], &copied, false);
    assert!(asked.iter().all(|a| !a.contains('?')), "nothing more is asked of the site: {asked:?}");
    let runs = list().get("runs").as_list().cloned().unwrap();
    let kinds: Vec<String> = runs.iter().map(|r| r.get("kind").py_str()).collect();
    assert_eq!(kinds, ["interlink_run", "sim_run"], "a rank is no run");
    let all = list().json_dumps();
    assert!(!all.contains("a&b"), "an id that isn't one makes no link");
    // sent again: one entry still, now the newest
    queue(&data, "interlink_run__r.json", &run("interlink_run", "1"));
    send_all(&data, false, &[(200, r#"{"submissionId": "s-1", "updated": true}"#)], &copied, false);
    let runs = list().get("runs").as_list().cloned().unwrap();
    assert_eq!(runs.iter().map(|r| r.get("kind").py_str()).collect::<Vec<_>>(), ["sim_run", "interlink_run"]);
    assert_eq!(
        runs.last().unwrap().json_dumps(),
        v(r#"{"kind": "interlink_run", "clientRunId": "r", "gameUid": "1", "at": 100, "link": "https://aniilogs.app/leaderboard/?mode=interlink&run=s-1"}"#).json_dumps()
    );
}

#[test]
fn only_the_newest_sent_runs_are_kept() {
    use alogs_meter::sent_runs::REMEMBERED;
    let data = folder("sent-runs-many");
    let one = |n: usize| format!(r#"{{"kind":"sim_run","clientRunId":"r{n}","gameUid":"1","at":{n},"link":null}}"#);
    let runs: Vec<String> = (0..REMEMBERED).map(one).collect();
    std::fs::write(data.join("logs/sent_runs.json"), format!(r#"{{"v":1,"runs":[{}]}}"#, runs.join(","))).unwrap();
    assert!(note(&data, &new_run(), &v("{}"), WRITTEN));
    let runs = v(&std::fs::read_to_string(data.join("logs/sent_runs.json")).unwrap()).get("runs").as_list().cloned().unwrap();
    assert_eq!((runs.len(), runs[0].get("clientRunId").py_str(), runs.last().unwrap().get("clientRunId").py_str()), (REMEMBERED, "r1".into(), "new".into()));
}

const TWO: &str = r#"{"v": 1, "runs": [{"kind": "sim_run", "clientRunId": "a", "gameUid": "1", "at": 1, "link": null}, {"kind": "sim_run", "clientRunId": "b", "gameUid": "1", "at": 2, "link": null}]}"#;
fn ids(data: &std::path::Path) -> Vec<String> {
    let list = v(&std::fs::read_to_string(data.join("logs/sent_runs.json")).unwrap());
    list.get("runs").as_list().unwrap().iter().map(|r| r.get("clientRunId").py_str()).collect()
}
/// How long a list may take to get onto the disk here: many tests write at once, and 3 s were seen. Nothing waits longer
/// than its list takes.
const WRITTEN: Duration = Duration::from_secs(30);

/// A run the site took, noted by a meter that then closes and waits for `limit`: whether it got into the list.
fn note(data: &std::path::Path, payload: &Value, reply: &Value, limit: Duration) -> bool {
    let list = alogs_meter::sent_runs::SentRuns::new(data);
    list.taken(payload, reply);
    list.finish(limit)
}
fn new_run() -> Value {
    v(r#"{"kind": "sim_run", "clientRunId": "new", "gameUid": "1", "playedAt": 5}"#)
}

#[test]
fn a_damaged_list_of_sent_runs_is_kept_aside() {
    use alogs_meter::sent_runs::DAMAGED;
    for (i, broken) in [TWO[..90].as_bytes().to_vec(), vec![], vec![0; 40], vec![0xff, 0xfe, b'{'], b"{}".to_vec()].into_iter().enumerate() {
        let data = folder(&format!("sent-runs-damaged-{i}"));
        std::fs::write(data.join("logs/sent_runs.json"), &broken).unwrap();
        assert!(note(&data, &new_run(), &v("{}"), WRITTEN));
        assert_eq!(ids(&data), ["new"], "{i}");
        assert_eq!(std::fs::read(data.join("logs").join(DAMAGED)).unwrap(), broken, "{i}");
    }
}

/// Opened so that nobody else can read or replace it, as another program can hold it.
#[cfg(windows)]
fn held(data: &std::path::Path) -> std::fs::File {
    use std::os::windows::fs::OpenOptionsExt;
    std::fs::OpenOptions::new().read(true).share_mode(0).open(data.join("logs/sent_runs.json")).unwrap()
}

#[cfg(windows)]
#[test]
fn a_list_of_sent_runs_that_cannot_be_read_stays_as_it_is() {
    use alogs_meter::sent_runs::DAMAGED;
    let data = folder("sent-runs-held");
    std::fs::write(data.join("logs/sent_runs.json"), TWO).unwrap();
    let mut hold = held(&data);
    assert!(!note(&data, &new_run(), &v("{}"), Duration::from_secs(1)));
    // (read by the one who holds it: once it is free, the first run may get in at any moment)
    let mut kept = String::new();
    hold.read_to_string(&mut kept).unwrap();
    assert_eq!(kept, TWO);
    assert!(!data.join("logs").join(DAMAGED).exists());
    drop(hold);
    assert!(note(&data, &new_run(), &v("{}"), WRITTEN));
    assert_eq!(ids(&data), ["a", "b", "new"]);
}

/// The list is held while two runs go: the second goes right after the first, the meter hears of both, and a meter that
/// closes right then still gets both into the list once it is free.
#[cfg(windows)]
#[test]
fn a_held_list_of_sent_runs_holds_up_no_send() {
    let data = folder("sent-runs-no-wait");
    std::fs::write(data.join("logs/sent_runs.json"), TWO).unwrap();
    for run in ["r1", "r2"] {
        queue(&data, &format!("sim_run__{run}.json"), &format!(r#"{{"endpoint": "submissions", "uid": "1", "payload": {{"kind": "sim_run", "clientRunId": "{run}", "gameUid": "1", "playedAt": 5}}, "queued_at": 5}}"#));
    }
    let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}", l.local_addr().unwrap());
    // how long after the first answer the second record comes
    let site = std::thread::spawn(move || {
        let (mut answered, mut gap) = (std::time::Instant::now(), Duration::ZERO);
        for _ in 0..2 {
            let (mut c, _) = l.accept().unwrap();
            gap = answered.elapsed();
            c.set_read_timeout(Some(Duration::from_millis(250))).unwrap();
            let mut b = [0u8; 4096];
            while c.read(&mut b).is_ok_and(|n| n > 0) {}
            let body = r#"{"submissionId": "s1"}"#;
            write!(c, "HTTP/1.1 201 X\r\nconnection: close\r\ncontent-length: {}\r\n\r\n{body}", body.len()).unwrap();
            answered = std::time::Instant::now();
        }
        gap
    });
    std::fs::write(data.join("settings.json"), format!(r#"{{"leaderboard": {{"submit": true, "token": "alb_test", "api_url": "{url}"}}}}"#)).unwrap();
    alogs_protocol::accounts::Accounts::from_one_sign_in("alb_test", &["1".into()]).save(&data).unwrap();
    let s = Submitter::new(data.to_path_buf());
    let (tx, rx) = channel();
    *s.on_sent.lock().unwrap() = Some(tx);
    let hold = held(&data);
    let runner = s.clone();
    let sender = std::thread::spawn(move || runner.run());
    s.enqueue_clip(None, "none", "none", 1, 1, 0.0, 0.0, "logs/screens/none.mp4");
    let gap = site.join().unwrap();
    // (the list is still held, and is waited for 10 s: a send that waited too would come after them. The disk alone took up
    // to 4 s between two sends, with 15 tests writing at once.)
    assert!(gap < Duration::from_secs(8), "the second record waited {gap:?}");
    for _ in 0..2 {
        rx.recv_timeout(Duration::from_secs(20)).expect("the meter hears of it");
    }
    let free = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(700));
        drop(hold);
    });
    let closing = std::time::Instant::now();
    assert!(s.finish(Duration::from_secs(5)));
    let waited = closing.elapsed();
    free.join().unwrap();
    sender.join().unwrap();
    // closing gives the list 3 s: only a meter that waited them all may have closed before both were in it
    while waited >= Duration::from_secs(3) && ids(&data).len() < 4 && closing.elapsed() < WRITTEN {
        std::thread::sleep(Duration::from_millis(50));
    }
    assert_eq!(ids(&data), ["a", "b", "r1", "r2"]);
}

/// The app has the list (its lock, while it removes an account): the meter waits, then adds to what the app left.
#[test]
fn a_run_sent_while_the_app_changes_the_list_is_added_after_it() {
    let data = folder("sent-runs-app");
    let file = data.join("logs/sent_runs.json");
    std::fs::write(&file, TWO).unwrap();
    let app = alogs_protocol::settings::lock_beside(&file).unwrap();
    let list = alogs_meter::sent_runs::SentRuns::new(&data);
    list.taken(&new_run(), &v("{}"));
    std::thread::sleep(Duration::from_millis(300));
    assert_eq!(ids(&data), ["a", "b"]);
    std::fs::write(&file, r#"{"v": 1, "runs": [{"kind": "sim_run", "clientRunId": "b", "gameUid": "2", "at": 2, "link": null}]}"#).unwrap();
    drop(app);
    assert!(list.finish(WRITTEN));
    assert_eq!(ids(&data), ["b", "new"]);
}
