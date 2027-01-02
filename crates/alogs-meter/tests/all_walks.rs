//! The one button for everything (all_walks.rs): each that ends is followed by the next one, and the player can end all of it.

use alogs_meter::env::Env;
use alogs_meter::meter::{Args, Meter, Out};
use alogs_meter::submit::Submitter;
use alogs_pyval::Value;
use alogs_reader::ocr::NoOcr;
use std::path::{Path, PathBuf};

const UID: &str = "100200300";
const NOW: f64 = 1_800_000_000.0;
const FILES: [&str; 4] = ["party_walk.json", "aniilog_walk.json", "journal_walk.json", "list_walk.json"];

#[derive(Default)]
struct Said(Vec<Value>);
impl Out for Said {
    fn out(&mut self, kind: &str, v: Value) {
        if kind == "toast" {
            self.0.push(v);
        }
    }
}

/// Nobody is signed in here, so each of them ends at once with "off": that is enough to see what follows what.
fn meter(name: &str) -> (Meter, PathBuf) {
    let data = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&data);
    std::fs::create_dir_all(data.join("logs")).unwrap();
    let env = Env::new(data.join("res"), data.clone());
    env.fixed_now.set(Some(NOW));
    let args = Args { cfg: alogs_protocol::settings::defaults(), duration: 180.0, level: None, boss_id: None, replay: false, no_submit: true, no_debug_frames: true, no_overlay: true, no_auto_click: true, player_log: PathBuf::new() };
    let mut m = Meter::new(env, args, Box::new(NoOcr), None);
    (m.hwnd, m.uid, m.submitter) = (Some(1), Some(UID.into()), Some(Submitter::new(data.clone())));
    (m, data)
}

fn ask(data: &Path, at: f64) {
    std::fs::write(data.join("all_walks.json"), format!(r#"{{"request": {at}, "uid": "{UID}"}}"#)).unwrap();
}

fn state(data: &Path) -> serde_json::Value {
    std::fs::read_to_string(data.join("all_walks_state.json")).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
}

#[test]
fn one_follows_the_other_and_what_could_not_be_done_is_named() {
    let (mut m, data) = meter("all-walks-chain");
    let mut said = Said::default();
    ask(&data, NOW);
    let mut seen = vec![];
    for i in 0..20 {
        m.all_tick(&mut said, NOW + f64::from(i));
        let s = state(&data);
        if s["state"] == "running" {
            assert_eq!((&s["of"], &s["uid"]), (&serde_json::json!(8), &serde_json::json!(UID)));
            seen.push(s["now"].as_str().unwrap().to_string());
        }
        assert!(m.all.due() || s["state"] == "done", "the next one follows at once: {s}");
        if s["state"] == "done" {
            break;
        }
    }
    assert_eq!(seen, ["parties", "aniilog", "journal", "badges", "profile", "case", "wardrobe", "home"]);
    let s = state(&data);
    assert_eq!((s["state"].as_str(), s["left"].as_array().map(Vec::len)), (Some("done"), Some(8)));
    assert_eq!(said.0.len(), 1, "one notice at the end: {:?}", said.0);
    assert!(FILES.iter().chain(&["all_walks.json"]).all(|f| !data.join(f).exists()), "nothing is asked for any more");
    // (and it stays over)
    m.all_tick(&mut said, NOW + 30.0);
    assert_eq!(state(&data), s);
}

#[test]
fn the_player_ends_all_of_it() {
    let (mut m, data) = meter("all-walks-player");
    let mut said = Said::default();
    // the mouse was moved
    ask(&data, NOW);
    m.all_tick(&mut said, NOW);
    m.one_ended("moved", 1);
    m.all_tick(&mut said, NOW + 1.0);
    let s = state(&data);
    assert_eq!((s["state"].as_str(), s["why"].as_str(), s["n"].as_u64()), (Some("stopped"), Some("moved"), Some(1)));
    assert!(!m.all.due() && !data.join("all_walks.json").exists() && said.0.is_empty(), "the one that was stopped says so itself");
    // taken back in the app
    ask(&data, NOW + 5.0);
    m.all_tick(&mut said, NOW + 5.0);
    std::fs::remove_file(data.join("all_walks.json")).unwrap();
    std::fs::write(data.join("party_walk.json"), "{}").unwrap();
    m.all_tick(&mut said, NOW + 6.0);
    assert_eq!(state(&data)["why"], "cancelled");
    assert!(!data.join("party_walk.json").exists(), "the one that is on ends with it");
    // one from long ago is none
    ask(&data, NOW - 1000.0);
    m.all_tick(&mut said, NOW + 10.0);
    assert!(!m.all.due() && !data.join("all_walks.json").exists());
    // aLogs is closed
    ask(&data, NOW + 10.5);
    m.all_tick(&mut said, NOW + 10.5);
    m.all_end(&mut said, "closed", NOW + 10.6);
    assert!(!m.all.asked() && state(&data)["why"] == "closed" && !data.join("all_walks.json").exists());
    // without the game there is nothing to go through
    m.hwnd = None;
    ask(&data, NOW + 11.0);
    m.all_tick(&mut said, NOW + 11.0);
    assert_eq!((state(&data)["state"].as_str(), state(&data)["why"].as_str()), (Some("stopped"), Some("no_game")));
}
