//! The clips a run sends (clips.rs): when they start, which are a run's own, and their way to the site. No recording:
//! the files are made up (the recorder itself: alogs-capture's clip test).

use alogs_meter::clips::{self, CLIP_S, EGG_MAX_CLIPS, MAX_CLIPS, Of, max_clips, start_of};
use alogs_meter::env::Env;
use alogs_meter::meter::{Args, Meter};
use alogs_meter::submit::{Account, Submitter};
use alogs_pil::Image;
use alogs_pyval::{Value, dict};
use alogs_reader::ocr::Reader;
use indexmap::IndexMap;
use std::path::{Path, PathBuf};

struct NoOcr;
impl Reader for NoOcr {
    fn read(&self, images: &IndexMap<String, Image>, _: &IndexMap<String, usize>, _: &IndexMap<String, Image>) -> IndexMap<String, String> {
        images.keys().map(|k| (k.clone(), String::new())).collect()
    }
    fn cached(&self, _: &IndexMap<String, Image>, _: &IndexMap<String, usize>) -> bool { true }
    fn language(&self) -> Option<String> { Some("en-US".into()) }
    fn started(&self) -> bool { true }
}

fn meter(name: &str) -> (Meter, PathBuf) {
    let data = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&data);
    std::fs::create_dir_all(data.join("logs/screens")).unwrap();
    let args = Args { cfg: alogs_protocol::settings::defaults(), duration: 180.0, level: None, boss_id: None, replay: true,
                      no_submit: true, no_debug_frames: true, no_overlay: true, no_auto_click: true, player_log: PathBuf::new() };
    let mut m = Meter::new(Env::new(data.join("res"), data.clone()), args, Box::new(NoOcr), None);
    m.args.replay = false;
    std::fs::write(data.join("settings.json"), r#"{"leaderboard": {"submit": true, "token": "alb_test", "api_url": "http://127.0.0.1:9", "include_screenshots": false}}"#).unwrap();
    alogs_protocol::accounts::Accounts::from_one_sign_in("alb_test", &["1".into()]).save(&data).unwrap();
    m.uid = Some("1".into());
    m.submitter = Some(Submitter::new(data.clone()));
    m.submitter.as_ref().unwrap().set_player(m.uid.as_deref());
    (m, data)
}

fn clip(data: &Path, name: &str) {
    std::fs::write(data.join("logs/screens").join(name), b"mp4").unwrap();
}

fn queued(data: &Path) -> Vec<Value> {
    let mut f: Vec<_> = std::fs::read_dir(data.join("logs/submit_queue")).unwrap().flatten().map(|e| e.path()).collect();
    f.sort();
    f.iter().map(|p| Value::json_loads(&std::fs::read_to_string(p).unwrap()).unwrap()).collect()
}

#[test]
fn the_moments_are_random_inside_each_window_and_never_overlap() {
    for of in [Of::Interlink, Of::Egg] {
        for k in 0..max_clips(of) {
            let (first, last) = (start_of(of, k, 0.0).unwrap(), start_of(of, k, 1.0).unwrap());
            assert!(last > first + 20.0, "{of:?} {k}: not a moment anyone can wait for");
            if let Some(next) = start_of(of, k + 1, 0.0) {
                assert!(last + CLIP_S < next, "{of:?} {k}");
            }
        }
        assert_eq!(start_of(of, max_clips(of), 0.5), None);
        // one in every minute
        for k in 0..max_clips(of) {
            assert!(start_of(of, k, 1.0).unwrap() + CLIP_S <= 60.0 * (k as f64 + 1.0), "{of:?} {k}: inside its minute");
        }
    }
    assert_eq!((MAX_CLIPS, EGG_MAX_CLIPS), (6, 20));
    // a kill in a minute has one; a Sim boss has its one from its first seconds
    assert!(start_of(Of::Interlink, 0, 1.0).unwrap() + CLIP_S < 45.0);
    assert!(start_of(Of::Sim, 0, 1.0).unwrap() <= 3.0);
    assert_eq!(start_of(Of::Sim, 1, 0.0), None);
}

#[test]
fn a_runs_own_clips_follow_it_once_screenshots_on_or_off() {
    let (mut m, data) = meter("clips-send");
    for n in ["clip_20261210_120000_OmegaJeburst_1796000012_12.mp4", "clip_20261210_120000_OmegaJeburst_1796000082_82.mp4",
              "clip_20261210_110000_OmegaJeburst_1795990000_9.mp4", "clip_sim_1796000300_2.mp4", "clip_sim_1795000000_2.mp4",
              "clip_20261210_120000_OmegaJeburst_1796000150_150.part.mp4"] {
        clip(&data, n);
    }
    let run = dict([("kind", Value::Str("interlink_run".into())), ("clientRunId", Value::Str("20261210_120000_OmegaJeburst".into()))]);
    m.clips_send(&run);
    m.clips_send(&run);
    let q = queued(&data);
    assert_eq!(q.len(), 2, "its own two, once");
    assert_eq!(q[0].get("endpoint").py_str(), "submissions/clips");
    assert_eq!(q[0].get("payload").json_dumps(),
        r#"{"kind": "interlink_run", "clientRunId": "20261210_120000_OmegaJeburst", "n": 1, "of": 2, "at": 1796000012.0, "t": 12.0}"#);
    assert_eq!(q[1].get("clip").py_str(), "logs/screens/clip_20261210_120000_OmegaJeburst_1796000082_82.mp4");
    // a Sim run: those recorded since it was entered
    let visits = Value::json_loads(r#"{"stages": {"visits": [{"enteredAt": 1796000200.5}]}}"#).unwrap();
    m.clips_send(&dict([("kind", Value::Str("sim_run".into())), ("clientRunId", Value::Str("sim-1-5".into())), ("extra", visits)]));
    assert_eq!(queued(&data).iter().filter(|i| i.get("payload").get("kind").py_str() == "sim_run").count(), 1);
    // nothing else has clips, and a run without any queues nothing
    m.clips_send(&dict([("kind", Value::Str("eggheist_season".into())), ("clientRunId", Value::Str("x".into()))]));
    m.clips_send(&dict([("kind", Value::Str("interlink_run".into())), ("clientRunId", Value::Str("other".into()))]));
    assert_eq!(queued(&data).len(), 3);
    assert_eq!(clips::on_disk(&data, "sim", 0.0).len(), 2);
}

/// The sender: the clip goes as an MP4 part after the run, and its file goes with it.
#[test]
fn a_clip_is_sent_as_an_mp4_and_its_file_removed() {
    use std::io::{Read, Write};
    let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}", l.local_addr().unwrap());
    let got = std::thread::spawn(move || {
        let (mut c, _) = l.accept().unwrap();
        c.set_read_timeout(Some(std::time::Duration::from_millis(400))).unwrap();
        let (mut all, mut b) = (vec![], [0u8; 4096]);
        while let Ok(n) = c.read(&mut b) {
            if n == 0 { break }
            all.extend_from_slice(&b[..n]);
        }
        c.write_all(b"HTTP/1.1 200 OK\r\ncontent-length: 2\r\n\r\n{}").unwrap();
        all
    });
    let (_, data) = meter("clips-sender");
    clip(&data, "clip_sim_1_2.mp4");
    let s = Submitter::new(data.clone());
    std::fs::write(data.join("settings.json"), format!(r#"{{"leaderboard": {{"submit": true, "token": "alb_test", "api_url": "{url}"}}}}"#)).unwrap();
    alogs_protocol::accounts::Accounts::from_one_sign_in("alb_test", &["1".into()]).save(&data).unwrap();
    s.enqueue_clip(Some("1"), "sim_run", "sim-1-5", 1, 1, 1.0, 2.0, "logs/screens/clip_sim_1_2.mp4");
    let runner = s.clone();
    std::thread::spawn(move || runner.run());
    let text = String::from_utf8_lossy(&got.join().unwrap()).into_owned();
    assert!(text.starts_with("POST /leaderboard/submissions/clips "), "{text}");
    assert!(text.contains("name=\"clip\"; filename=\"clip.mp4\"\r\nContent-Type: video/mp4\r\n\r\nmp4"));
    for _ in 0..100 {
        if s.pending() == 0 && !data.join("logs/screens/clip_sim_1_2.mp4").exists() { break }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    assert!(!data.join("logs/screens/clip_sim_1_2.mp4").exists());
    s.stop.store(true, std::sync::atomic::Ordering::Relaxed);
}

/// Egg Heist clips are recorded in a match only: an area on a dungeon server. The open world's areas have random ids
/// like a match's, and recording them (until 7 Dec) meant a 1080p clip every minute for as long as anyone played.
#[test]
fn the_open_world_records_no_clips_an_egg_heist_match_does() {
    use alogs_gamelog::Event;
    let (mut m, _data) = meter("clips-open-world");
    let (tx, rx) = std::sync::mpsc::channel();
    m.events = Some(rx);
    struct Sink;
    impl alogs_meter::meter::Out for Sink {
        fn out(&mut self, _: &str, _: Value) {}
    }
    let mut log = Sink;
    // the open world: no Dungeon event after its Enter
    tx.send(Event::Enter("axOpenWorld1".into(), None)).unwrap();
    m.game_events(&mut log);
    m.clips_tick(1_000.0);
    assert!(!m.clips.egg_match(), "the open world is not a match");
    assert!(m.clips.egg_since().is_none());
    // an Egg Heist match: an area on a dungeon server
    tx.send(Event::Dungeon("axMatch".into(), None)).unwrap();
    tx.send(Event::Enter("axMatch".into(), None)).unwrap();
    m.game_events(&mut log);
    m.clips_tick(2_000.0);
    assert!(m.clips.egg_match());
    assert_eq!(m.clips.egg_since().map(|e| e.1), Some(2_000.0));
    // on from the island to the Sanctum: the same match, its clips and count go on
    tx.send(Event::Dungeon("axSanctum".into(), None)).unwrap();
    tx.send(Event::Enter("axSanctum".into(), None)).unwrap();
    m.game_events(&mut log);
    m.clips_tick(2_400.0);
    assert!(m.clips.egg_match());
    assert_eq!(m.clips.egg_since().map(|e| e.1), Some(2_000.0), "one match, island and Sanctum");
    // back in the open world before the match is sent: recording stops, but the match's clips stay its own
    tx.send(Event::Enter("axOpenWorld2".into(), None)).unwrap();
    m.game_events(&mut log);
    m.clips_tick(2_700.0);
    assert!(!m.clips.egg_match());
    assert_eq!(m.clips.egg_since().map(|e| e.1), Some(2_000.0), "kept for the match's send");
}

struct Quiet;
impl alogs_meter::meter::Out for Quiet {
    fn out(&mut self, _: &str, _: Value) {}
}

/// The game enters an area on a dungeon server (an Egg Heist match's island or Sanctum).
fn enter_match_area(m: &mut Meter, tx: &std::sync::mpsc::Sender<alogs_gamelog::Event>, id: &str) {
    tx.send(alogs_gamelog::Event::Dungeon(id.into(), None)).unwrap();
    tx.send(alogs_gamelog::Event::Enter(id.into(), None)).unwrap();
    m.game_events(&mut Quiet);
}

fn egg_match(id: &str) -> Value {
    dict([("kind", Value::Str("eggheist_match".into())), ("clientRunId", Value::Str(id.into()))])
}

/// A match is its island and its Sanctum, and the result screen can come back on the island (7 Dec: a 13-minute match
/// recorded 14 clips and sent none, because coming back to the island counted as a new match). Its clips go with it
/// once; the next area after that, or a third area, is the next match.
#[test]
fn a_match_is_its_island_and_its_sanctum_and_the_next_area_is_the_next_match() {
    let (mut m, data) = meter("clips-egg-areas");
    let (tx, rx) = std::sync::mpsc::channel();
    m.events = Some(rx);
    enter_match_area(&mut m, &tx, "axIsland");
    m.clips_tick(1_000.0);
    enter_match_area(&mut m, &tx, "axSanctum");
    m.clips_tick(1_030.0);
    enter_match_area(&mut m, &tx, "axIsland");
    m.clips_tick(1_800.0);
    assert!(m.clips.egg_match());
    assert_eq!(m.clips.egg_since().map(|e| e.1), Some(1_000.0), "back on the island: the same match");
    // its result is queued there: every clip since the match began goes with it, and nothing more is recorded
    for n in ["clip_egg_1010_10.mp4", "clip_egg_1090_90.mp4", "clip_egg_1700_700.mp4", "clip_egg_900_30.mp4"] {
        clip(&data, n);
    }
    m.clips_send(&egg_match("egg-1-1800"));
    assert_eq!(queued(&data).len(), 3, "the match's three, not the one from before it");
    assert!(!m.clips.egg_match(), "the match is over");
    m.clips_tick(1_805.0);
    assert!(!m.clips.egg_match(), "still on the island after the result: no new match");
    // straight into another match, with no open world between: a new one, with clips of its own
    enter_match_area(&mut m, &tx, "axIsland2");
    m.clips_tick(1_900.0);
    assert!(m.clips.egg_match());
    assert_eq!(m.clips.egg_since().map(|e| e.1), Some(1_900.0));
    // a third area with nothing sent (the match before was given up): a new match too
    enter_match_area(&mut m, &tx, "axSanctum2");
    m.clips_tick(1_930.0);
    enter_match_area(&mut m, &tx, "axIsland3");
    m.clips_tick(2_500.0);
    assert_eq!(m.clips.egg_since().map(|e| e.1), Some(2_500.0));
}

/// A run's result is queued while a clip is still being recorded: the meter doesn't wait for it (it held the meter,
/// and the player's inputs at the result screen, for the rest of the clip: up to 10 s, in one match of six). The clip
/// is ended, and the run's clips are queued by the look that finds it written.
#[test]
fn a_result_never_waits_for_the_clip_being_recorded() {
    let (mut m, data) = meter("clips-no-wait");
    let (tx, rx) = std::sync::mpsc::channel();
    m.events = Some(rx);
    m.hwnd = Some(1); // (no game: the recorder finds no picture, and keeps looking for its 10 s)
    enter_match_area(&mut m, &tx, "axIsland");
    m.clips_tick(1_000.0);
    m.clips_tick(1_100.0); // its first clip is due and starts
    clip(&data, "clip_egg_1050_50.mp4");
    let t0 = std::time::Instant::now();
    m.clips_send(&egg_match("egg-1-1100"));
    assert!(t0.elapsed().as_secs_f64() < 1.0, "waited {:?} for the clip", t0.elapsed());
    // the looks go on; the one that finds the clip ended queues the run's clips, once
    let mut n = 0;
    for _ in 0..60 {
        std::thread::sleep(std::time::Duration::from_millis(50));
        m.clips_tick(1_101.0);
        m.clips_send(&egg_match("egg-1-1100"));
        n = std::fs::read_dir(data.join("logs/submit_queue")).map_or(0, |rd| rd.count());
        if n > 0 {
            break;
        }
    }
    assert_eq!(n, 1);
    assert!(t0.elapsed().as_secs_f64() < 3.0, "the clip was ended, not waited out: {:?}", t0.elapsed());
}

/// Since build 4157649 (10 Dec 2026) the game's log names no area's server, so no area is known as a match from it.
/// Until it names a dungeon server, the screen decides: the first area after the Egg Heist Party screen is the match's
/// island, the next its Sanctum; the result screen or a homeland ends it, and the open world is never a match.
#[test]
fn with_no_dungeon_server_named_the_party_screen_starts_the_match() {
    use alogs_gamelog::Event;
    let (mut m, _data) = meter("clips-egg-no-server");
    let (tx, rx) = std::sync::mpsc::channel();
    m.events = Some(rx);
    let enter = |m: &mut Meter, id: &str| {
        tx.send(Event::Enter(id.into(), None)).unwrap();
        m.game_events(&mut Quiet);
    };
    // the open world, no Party screen: not a match
    enter(&mut m, "axOpenWorld1");
    m.clips_tick(1_000.0);
    assert!(!m.clips.egg_match());
    // a look at the Party screen long ago starts nothing
    let now = m.env.now();
    m.egg_party_seen(now - 3_600.0);
    enter(&mut m, "axOpenWorld2");
    m.clips_tick(1_100.0);
    assert!(!m.clips.egg_match(), "an hour after the Party screen: not its match");
    // the Party screen, then the match: island, Sanctum, back to the island
    m.egg_party_seen(m.env.now());
    enter(&mut m, "axIsland");
    m.clips_tick(2_000.0);
    assert!(m.clips.egg_match(), "the first area after the Party screen is the island");
    enter(&mut m, "axSanctum");
    m.clips_tick(2_400.0);
    assert!(m.clips.egg_match(), "the next is its Sanctum");
    assert_eq!(m.clips.egg_since().map(|e| e.1), Some(2_000.0), "one match");
    enter(&mut m, "axIsland");
    m.clips_tick(2_700.0);
    assert!(m.clips.egg_match(), "back on the island for the result");
    // the result is read; the open world after it is no match
    m.egg_match_over();
    enter(&mut m, "axOpenWorld3");
    m.clips_tick(3_000.0);
    assert!(!m.clips.egg_match(), "the open world after the match");
    // a match left early for a homeland: the area after the homeland is no match either
    m.egg_party_seen(m.env.now());
    enter(&mut m, "axIsland2");
    enter(&mut m, "100-1234-550");
    enter(&mut m, "axOpenWorld4");
    m.clips_tick(4_000.0);
    assert!(!m.clips.egg_match(), "a homeland ends the match");
    // once the log names a dungeon server, it decides again
    tx.send(Event::Dungeon("axIsland3".into(), None)).unwrap();
    enter(&mut m, "axIsland3");
    m.egg_party_seen(m.env.now());
    enter(&mut m, "axOpenWorld5");
    m.clips_tick(5_000.0);
    assert!(!m.clips.egg_match(), "the log names its servers: the Party screen marks nothing");
}
