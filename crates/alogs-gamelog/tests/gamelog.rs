//! Parity with aLogs B16 `core.py` (LogWatcher, last_uid, scene_of, interlink_score, same_name) and Python's difflib,
//! from goldens written by tools/gen_gamelog_goldens.py on a made-up log.

use alogs_gamelog::{Event, FixedClock, LogWatcher, interlink_score, last_uid, same_name, scene_of};
use serde_json::{Value as J, json};
use std::path::PathBuf;

fn data() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/data")
}
fn goldens() -> J {
    serde_json::from_str(&std::fs::read_to_string(data().join("gamelog_goldens.json")).unwrap()).unwrap()
}

fn ev(e: &Event) -> J {
    let opt = |s: &Option<String>| s.as_ref().map_or(J::Null, |s| json!(s));
    let d = |d: &Option<f64>| d.map_or(J::Null, |d| json!(d));
    match e {
        Event::NewSession => json!(["new_session"]),
        Event::Uid(u) => json!(["uid", u, null]),
        Event::Enter(s, x) => json!(["enter", s, d(x)]),
        Event::Leave(s, x) => json!(["leave", s, d(x)]),
        Event::BossRush(s, x) => json!(["bossrush", opt(s), d(x)]),
        Event::HoloSim(s, x) => json!(["holosim", opt(s), d(x)]),
        Event::Dungeon(s, x) => json!(["dungeon", s, d(x)]),
    }
}

#[test]
fn feeds_match_reference() {
    let g = goldens();
    let now = g["now"].as_f64().unwrap();
    let log = std::fs::read(data().join("made_up.log")).unwrap();
    for case in g["feeds"].as_array().unwrap() {
        let label = format!("{} prefill {}", case["cut"], case["prefill"]);
        let mut w = LogWatcher::new(data().join("made_up.log"), Box::new(FixedClock(now)));
        for _ in 0..case["prefill"].as_u64().unwrap() {
            w.delays.push_back(0.0);
        }
        let mut at = 0;
        for n in case["sizes"].as_array().unwrap() {
            let n = n.as_u64().unwrap() as usize;
            w.feed(&log[at..at + n]);
            at += n;
        }
        let want = &case["result"];
        let got: Vec<J> = w.events.iter().map(ev).collect();
        let want_ev = want["events"].as_array().unwrap();
        assert_eq!(got.len(), want_ev.len(), "{label}: event count");
        for (i, (a, b)) in got.iter().zip(want_ev).enumerate() {
            assert_eq!(a, b, "{label}: event {i}");
        }
        assert_eq!(w.uid.as_deref(), want["uid"].as_str(), "{label}: uid");
        assert_eq!(w.current.as_deref(), want["current"].as_str(), "{label}: current");
        let delays: Vec<f64> = want["delays"].as_array().unwrap().iter().map(|d| d.as_f64().unwrap()).collect();
        assert_eq!(w.delays.iter().copied().collect::<Vec<_>>(), delays, "{label}: delays");
        let buf: Vec<u8> = want["buf"].as_str().unwrap().chars().map(|c| c as u32 as u8).collect();
        assert_eq!(w.buf, buf, "{label}: unfinished line");
    }
}

#[test]
fn look_back_and_uids_match_reference() {
    let g = goldens();
    for case in g["look_back"].as_array().unwrap() {
        let mut w = LogWatcher::new(data().join("made_up.log"), Box::new(FixedClock(0.0)));
        w.look_back(case["size"].as_u64().unwrap(), case["span"].as_u64().unwrap());
        let got: Vec<J> = w.events.iter().map(ev).collect();
        assert_eq!(J::Array(got), case["events"], "look_back {case}");
        assert_eq!(w.current.as_deref(), case["current"].as_str());
    }
    assert_eq!(last_uid(&data().join("made_up.log")).as_deref(), g["last_uid"].as_str());
    // (the Python took the newest homeland id here; it can be a friend's, so it says nothing about who plays)
    assert!(g["last_uid_spaces"].is_string());
    assert_eq!(last_uid(&data().join("spaces.log")), None);
    for c in g["scene_of"].as_array().unwrap() {
        assert_eq!(scene_of(c[0].as_str()), c[1].as_i64(), "scene_of {}", c[0]);
    }
}

#[test]
fn interlink_score_matches_reference() {
    let g = goldens();
    for c in g["interlink_score"].as_array().unwrap() {
        let got = interlink_score(c[0].as_i64(), c[1].as_i64(), c[2].as_i64(), c[3].as_bool().unwrap());
        assert_eq!(got, c[4].as_i64(), "interlink_score{c}");
    }
}

#[test]
fn same_name_and_difflib_match_reference() {
    let g = goldens();
    for c in g["same_name"].as_array().unwrap() {
        assert_eq!(same_name(c[0].as_str(), c[1].as_str()), c[2].as_bool().unwrap(), "same_name {} {}", c[0], c[1]);
    }
    for c in g["ratio"].as_array().unwrap() {
        let got = alogs_gamelog::difflib::ratio(c[0].as_str().unwrap(), c[1].as_str().unwrap());
        assert_eq!(got.to_bits(), c[2].as_f64().unwrap().to_bits(), "ratio {} / {}", c[0], c[1]);
    }
}

#[test]
fn poll_follows_a_growing_log() {
    let path = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("player.log");
    std::fs::write(&path, b"old createVoxelScene new>>>id:1-100000000001-550\nfb_bossrush\n").unwrap();
    let mut w = LogWatcher::new(path.clone(), Box::new(FixedClock(0.0)));
    let pos = w.poll(None);
    assert_eq!(
        w.take_events(),
        vec![
            Event::Enter("1-100000000001-550".into(), None),
            Event::BossRush(Some("1-100000000001-550".into()), None)
        ]
    );
    use std::io::Write;
    let mut f = std::fs::OpenOptions::new().append(true).open(&path).unwrap();
    f.write_all(b"net callerId=1234567 x\nclearSpace is_destroy:true id:9-9-9\nhalf a li").unwrap();
    let pos = w.poll(pos);
    assert_eq!(w.take_events(), vec![Event::Uid("1234567".into()), Event::Leave("9-9-9".into(), None)]);
    std::fs::write(&path, b"new\n").unwrap(); // the game started again: a new, shorter log
    let pos2 = w.poll(pos);
    assert_eq!(pos2, Some(4));
    assert!(w.buf.is_empty());
    assert_eq!(w.take_events(), vec![Event::NewSession]);
    assert_eq!(w.uid, None);
}

/// The game started again on the same PC: nothing of the last session's account is kept, the login already in the new
/// log is read, and the same account logging in again is said again.
#[test]
fn a_new_session_says_who_plays_again() {
    let path = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("player_session.log");
    let login = |uid: &str| format!("[0x21 connect to http://a.example.com:80/us/prod/pet_jewelry/{uid}?x=1\n");
    std::fs::write(&path, "x".repeat(500) + "\n").unwrap();
    let mut w = LogWatcher::new(path.clone(), Box::new(FixedClock(0.0)));
    let mut pos = w.poll(None);
    use std::io::Write;
    std::fs::OpenOptions::new().append(true).open(&path).unwrap().write_all(login("111111111").as_bytes()).unwrap();
    pos = w.poll(pos);
    assert_eq!(w.take_events(), vec![Event::Uid("111111111".into())]);
    for uid in ["111111111", "222222222"] {
        std::fs::write(&path, login(uid)).unwrap();
        pos = Some(pos.unwrap().max(10_000));      // (the last session's log was longer)
        pos = w.poll(pos);
        assert_eq!(w.take_events(), vec![Event::NewSession, Event::Uid(uid.into())]);
    }
}

/// A long session names you only at its login: found however far back it is, across the edges of what is read at a
/// time; the newest one counts, and never a half-written one or whose homeland you visit.
#[test]
fn the_uid_is_found_however_far_back() {
    let path = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("player_long.log");
    let mut text = String::from("a createVoxelScene new>>>id:1-999999999-550\n");
    text += "[0x21 connect to http://a.example.com:80/us/prod/pet_jewelry/111111111?x=1\n";
    text += "[0x22 connect to http://a.example.com:443/us/prod/ClientInfo/222222222_client_info_bin?x=1\n";
    text += &"a line of the game's that says nothing\n".repeat(400);
    text += "b createVoxelScene new>>>id:1-999999999-550\n";
    std::fs::write(&path, &text).unwrap();
    for step in [1000, 1024, 7777, 1 << 20] {
        assert_eq!(alogs_gamelog::last_uid_by(&path, step).as_deref(), Some("222222222"), "{step}");
    }
    std::fs::write(&path, text + "x /prod/pet_jewelry/3333333").unwrap();
    assert_eq!(last_uid(&path).as_deref(), Some("222222222"));
}

/// An area loaded after a connect to a dungeon server is instanced content (an Egg Heist match); one loaded after a
/// connect to the shared world or a world of your own is the open world, whose ids look the same.
#[test]
fn areas_on_a_dungeon_server_are_told_from_the_open_world() {
    let mut w = LogWatcher::new(PathBuf::from("none"), Box::new(FixedClock(0.0)));
    w.feed(b"client 0x1e0 connect to worldx-us-prod-line-3-gate.example.com 21000]
createVoxelScene new>>>id:axOpenWorld1
");
    assert_eq!(w.take_events(), vec![Event::Enter("axOpenWorld1".into(), None)]);
    w.feed(b"client 0x1e1 connect to worldx-us-prod-dungeon-3000-gate.example.com 21000]
createVoxelScene new>>>id:axMatchIsland
");
    assert_eq!(w.take_events(), vec![Event::Dungeon("axMatchIsland".into(), None), Event::Enter("axMatchIsland".into(), None)]);
    // inside the match the next area comes without a new connect: still the dungeon server
    w.feed(b"createVoxelScene new>>>id:axMatchSanctum
");
    assert_eq!(w.take_events(), vec![Event::Dungeon("axMatchSanctum".into(), None), Event::Enter("axMatchSanctum".into(), None)]);
    w.feed(b"client 0x1e2 connect to worldx-us-prod-singleworld-1002-gate.example.com 21000]
createVoxelScene new>>>id:axOwnWorld
");
    assert_eq!(w.take_events(), vec![Event::Enter("axOwnWorld".into(), None)]);
    // started in the middle of a match: the look back says so too
    let mut w = LogWatcher::new(PathBuf::from("none"), Box::new(FixedClock(0.0)));
    w.look_back_in(b"connect to worldx-us-prod-line-3-gate.x 1]
createVoxelScene new>>>id:axA
connect to worldx-us-prod-dungeon-7-gate.x 1]
createVoxelScene new>>>id:axB
");
    assert_eq!(w.take_events(), vec![Event::Dungeon("axB".into(), None), Event::Enter("axB".into(), None)]);
    let mut w = LogWatcher::new(PathBuf::from("none"), Box::new(FixedClock(0.0)));
    w.look_back_in(b"connect to worldx-us-prod-dungeon-7-gate.x 1]
createVoxelScene new>>>id:axB
connect to worldx-us-prod-line-3-gate.x 1]
createVoxelScene new>>>id:axA
");
    assert_eq!(w.take_events(), vec![Event::Enter("axA".into(), None)]);
}

/// Build 4168523 writes your UID only on the asset downloads after login, which are "connect to" lines: they give the
/// UID live (a meter started before login had none until it was restarted, 11 Dec), and they are no server.
#[test]
fn uid_from_the_asset_downloads_after_login() {
    let mut w = LogWatcher::new(PathBuf::from("none"), Box::new(FixedClock(0.0)));
    w.feed(b"client 0x1e0 connect to worldx-us-prod-line-3-gate.example.com 21000]
[0x21 connect to http://worldx-global-assets.example.com:80/us/prod/pet_jewelry/123456789?x-oss-date=1&x-oss-expires=300
[0x22 connect to http://worldx-global-assets.example.com:443/us/prod/ClientInfo/123456789_client_info_bin?x-oss-date=1
createVoxelScene new>>>id:axOpenWorld1
");
    assert_eq!(w.take_events(), vec![Event::Uid("123456789".into()), Event::Enter("axOpenWorld1".into(), None)]);
    assert_eq!(w.dungeon, Some(false));
    // another character's login (a second server): the new UID
    w.feed(b"[0x23 connect to http://worldx-global-assets.example.com:443/us/prod/ClientInfo/987654321_client_info_bin?x=1
");
    assert_eq!(w.take_events(), vec![Event::Uid("987654321".into())]);
}

/// Europe names its servers the other way round from Americas and Apac (the game's Network/conf.json, build 4057889:
/// `eu-prod-ms.worldx-gate.<domain>` for the message server), so a dungeon area there is told from the kind in the
/// name, wherever it sits; the message server is no area.
#[test]
fn europe_server_names_are_read_too() {
    let mut w = LogWatcher::new(PathBuf::from("none"), Box::new(FixedClock(0.0)));
    w.feed(b"client 0x1a3 connect to eu-prod-ms.worldx-gate.example.com 10000]
client 0x1e0 connect to eu-prod-line-2001.worldx-gate.example.com 21000]
createVoxelScene new>>>id:axOpenWorld1
");
    assert_eq!(w.take_events(), vec![Event::Enter("axOpenWorld1".into(), None)]);
    w.feed(b"client 0x1e1 connect to eu-prod-dungeon-3000.worldx-gate.example.com 21000]
createVoxelScene new>>>id:axMatchIsland
");
    assert_eq!(w.take_events(), vec![Event::Dungeon("axMatchIsland".into(), None), Event::Enter("axMatchIsland".into(), None)]);
    let mut w = LogWatcher::new(PathBuf::from("none"), Box::new(FixedClock(0.0)));
    w.look_back_in(b"connect to eu-prod-singleworld-1002.worldx-gate.x 1]
createVoxelScene new>>>id:axA
connect to eu-prod-dungeon-7.worldx-gate.x 1]
createVoxelScene new>>>id:axB
");
    assert_eq!(w.take_events(), vec![Event::Dungeon("axB".into(), None), Event::Enter("axB".into(), None)]);
}
