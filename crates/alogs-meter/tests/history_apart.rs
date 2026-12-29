//! Run History is the player's own (docs/run-history.md): what sends never reads it, it knows nothing of sending, and
//! "Send logs" doesn't take it along. Held on the source itself: the only places that name it are the hooks below.

use std::path::{Path, PathBuf};

fn crates() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
    for e in std::fs::read_dir(dir).unwrap().flatten() {
        let p = e.path();
        if p.is_dir() {
            rust_files(&p, out);
        } else if p.extension().is_some_and(|x| x == "rs") {
            out.push(p);
        }
    }
}

/// Every line outside the record's own code that may name it. They only tell it something (nothing comes back but
/// "is it on"). A new line here is a new way to the record: it must not be in code that sends.
const HOOKS: &[(&str, &str)] = &[
    ("alogs-meter/src/lib.rs", "pub mod history;"),
    ("alogs-meter/src/meter.rs", "/// Run History: the player's own local record (history.rs)."),
    ("alogs-meter/src/meter.rs", "pub history: crate::history::History,"),
    ("alogs-meter/src/meter.rs", "history: Default::default(),"),
    ("alogs-meter/src/meter.rs", "self.history_fight_started();"),
    ("alogs-meter/src/meter.rs", "self.history_fight_ended(&f, ending);"),
    ("alogs-meter/src/meter.rs", "self.history_area();"),
    ("alogs-meter/src/meter.rs", "self.history_tick();"),
    ("alogs-meter/src/meter.rs", "let mode = if mode == \"rest\" && self.history_on() { \"quiet\" } else { mode }; // (Run History needs the game read too)"),
    ("alogs-meter/src/account.rs", "self.history_stop();"),
    ("alogs-meter/src/bin/alogs-meter.rs", "m.history_close();"),
    ("alogs-meter/src/results.rs", "self.history_look(im, name);"),
    ("alogs-meter/src/results.rs", "self.history_summary(f, &s);"),
    ("alogs-meter/src/sim.rs", "self.history_sim_over(&sim, false);"),
    ("alogs-meter/src/sim.rs", "self.history_sim_over(&sim, true);"),
    ("alogs-meter/src/sim.rs", "self.history_sim_more(&sim, shot_rel.as_deref());"),
    ("alogs-meter/src/sim_stages.rs", "self.history_sim_level();"),
    ("alogs-protocol/src/settings.rs", "\"history\": {\"enabled\": true, \"off\": []},"),
];

fn names_it(line: &str) -> bool {
    let l = line.to_lowercase();
    ["alogs_history", "alogs-history", "history::", "history_", "_history", ".history", "\"history", "/history", "history/", "mod history", "history:", "run history"].iter().any(|w| l.contains(w))
}

#[test]
fn only_the_hooks_name_the_record() {
    let mut files = vec![];
    for c in std::fs::read_dir(crates()).unwrap().flatten() {
        if c.file_name() != "alogs-history" && c.path().join("src").is_dir() {
            rust_files(&c.path().join("src"), &mut files);
        }
    }
    assert!(files.iter().any(|f| f.ends_with("submit.rs")) && files.iter().any(|f| f.ends_with("plugin_host.rs")), "the sources are looked through");
    let mut met = vec![false; HOOKS.len()];
    for f in files {
        let rel = f.strip_prefix(crates()).unwrap().to_string_lossy().replace('\\', "/");
        if rel == "alogs-meter/src/history.rs" {
            continue;
        }
        for (n, line) in std::fs::read_to_string(&f).unwrap().lines().enumerate().filter(|(_, l)| names_it(l)) {
            let Some(i) = HOOKS.iter().position(|(file, text)| *file == rel && *text == line.trim()) else {
                panic!("{rel}:{}: names Run History, which only its hooks may: {}", n + 1, line.trim());
            };
            met[i] = true;
        }
    }
    for (i, (file, text)) in HOOKS.iter().enumerate() {
        assert!(met[i], "{file} has no {text:?} any more: take it off this list");
    }
}

/// The record's own code names nothing that sends, signs in or goes over the network.
#[test]
fn the_record_knows_nothing_of_sending() {
    let mut files = vec![crates().join("alogs-meter/src/history.rs")];
    rust_files(&crates().join("alogs-history/src"), &mut files);
    for f in files {
        for (n, line) in std::fs::read_to_string(&f).unwrap().lines().enumerate() {
            let code = line.split("//").next().unwrap().to_lowercase();
            for word in ["submit", "leaderboard", "payload", "token", "enqueue", "http", "upload", "seat_note", "run_link", "pending_run"] {
                assert!(!code.contains(word), "{}:{}: {word}", f.display(), n + 1);
            }
        }
    }
    let deps = std::fs::read_to_string(crates().join("alogs-history/Cargo.toml")).unwrap();
    let mut names: Vec<&str> = deps.split("[dependencies]").nth(1).unwrap().lines().filter_map(|l| l.split_once('=')).map(|(k, _)| k.trim().trim_end_matches(".workspace")).collect();
    names.sort();
    assert_eq!(names, ["csv", "log", "serde", "serde_json"], "no way out of this PC among what it's built with");
}
