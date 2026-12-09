//! The elevated session's broker (elevated.rs), run for real but not elevated: it answers in its state file, ignores a
//! request naming a program of its own, and ends when the app asks, removing its state and saying so in meter.log.

use std::process::Command;
use std::time::{Duration, Instant};

fn wait(what: &str, limit: Duration, mut done: impl FnMut() -> bool) {
    let t = Instant::now();
    while !done() {
        assert!(t.elapsed() < limit, "{what}: not within {limit:?}");
        std::thread::sleep(Duration::from_millis(100));
    }
}

#[test]
fn the_broker_answers_and_ends_when_asked() {
    let data = std::env::temp_dir().join(format!("alogs-broker-test-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&data);
    std::fs::create_dir_all(data.join("elevated")).unwrap();
    // a request with nothing to run, and a program and variables of its own, which the broker must not take
    std::fs::write(
        data.join("elevated").join("request.json"),
        r#"{"time": 1, "end": false, "exe": "C:\\Windows\\System32\\cmd.exe", "meter": null, "sanctum": null}"#,
    )
    .unwrap();
    let mut broker = Command::new(env!("CARGO_BIN_EXE_alogs-meter"))
        .args(["--elevated-broker", "--app-pid", &std::process::id().to_string(), "--data"])
        .arg(&data)
        .spawn()
        .unwrap();
    let state = data.join("elevated").join("state.json");
    wait("its first state", Duration::from_secs(10), || state.exists());
    let s: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&state).unwrap()).unwrap();
    assert_eq!(s["meter"]["running"], false);
    assert_eq!(s["sanctum"]["running"], false);
    assert_eq!(s["ending"], false);
    std::fs::write(data.join("elevated").join("request.json"), r#"{"time": 2, "end": true}"#).unwrap();
    let mut code = None;
    wait("its end", Duration::from_secs(10), || {
        code = broker.try_wait().unwrap();
        code.is_some()
    });
    assert_eq!(code.unwrap().code(), Some(0));
    assert!(!state.exists(), "its state goes with it");
    let log = std::fs::read_to_string(data.join("logs").join("meter.log")).unwrap();
    assert!(log.contains("elevated: broker started") && log.contains("elevated: broker ended"), "{log}");
    let _ = std::fs::remove_dir_all(&data);
}

#[test]
fn the_broker_needs_its_app_and_folder() {
    let out = Command::new(env!("CARGO_BIN_EXE_alogs-meter")).args(["--elevated-broker"]).status().unwrap();
    assert_eq!(out.code(), Some(2));
}
