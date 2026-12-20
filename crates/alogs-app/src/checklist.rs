//! A plug-in and the player's checklist on aniilogs.app (plugin.json `"checklist": true`; docs/plugin-makers.md): the
//! plug-in says which pins were marked or unmarked, aLogs sends that with the player's own sign-in and hands back what
//! the checklist has. The plug-in never sees the sign-in or the game UID, and only "collected" pins pass, nothing else
//! of the account.
//!
//! In the plug-in's data folder, each file written whole (a .tmp, then renamed):
//! - `checklist\change-<anything that sorts by time>.json`, from the plug-in: `{"character": "<as in state.json>",
//!   "set": [ids], "clear": [ids]}`. aLogs deletes it once the site has it, and keeps it while it can't be sent (no
//!   internet, signed out, another character in the game).
//! - `checklist\state.json`, from aLogs: `{"state": "ok" | "signed_out" | "no_character" | "not_linked" | "offline" |
//!   "dev", "character": "<a name for this character that isn't their UID>" | null, "at": <ms the site was read>,
//!   "completed": [ids]}`.

use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// How often the plug-ins' changes are looked for, and how often the site is asked again while nothing changes here.
const LOOK: Duration = Duration::from_secs(2);
const ASK_EVERY: Duration = Duration::from_secs(120);
/// After the site couldn't be reached.
const RETRY: Duration = Duration::from_secs(30);
/// Ids in one request: the site takes 5,000 and 256 KB.
const AT_ONCE: usize = 1500;

/// A pin marked collected: the only part of the checklist a plug-in reads or changes.
fn is_pin(id: &str) -> bool {
    id.len() <= 200 && (id.starts_with("pin:") || id.starts_with("amber:")) && id.ends_with(":collected") && !id.chars().any(char::is_control)
}

/// What a character is called in the files: the same each time, and not their UID.
fn name_of(uid: &str) -> String {
    let hash = |seed: u64| uid.bytes().chain(*b"aLogs checklist").fold(seed, |h, b| (h ^ u64::from(b)).wrapping_mul(0x100_0000_01b3));
    format!("{:016x}{:016x}", hash(0xcbf2_9ce4_8422_2325), hash(0x9e37_79b9_7f4a_7c15))
}

/// How a request went.
#[derive(Debug, PartialEq)]
pub enum Answer {
    Ok(Value),
    /// The site's answer code.
    Refused(u16),
    NotReached,
}

/// The player's checklist on the site; the tests' stands in for it.
pub trait Site {
    fn completed(&self, uid: &str) -> Answer;
    fn change(&self, uid: &str, set: &[String], clear: &[String]) -> Answer;
}

struct Api {
    url: String,
    token: String,
}

impl Api {
    fn ask(&self, method: &str, uid: &str, body: Option<Value>) -> Answer {
        let request = ureq::request(method, &format!("{}/progress/completed", self.url)).query("uid", uid)
            .set("authorization", &format!("Bearer {}", self.token)).set("user-agent", concat!("aLogs/", env!("CARGO_PKG_VERSION")))
            .timeout(Duration::from_secs(20));
        let answer = match body {
            Some(b) => request.set("content-type", "application/json").send_string(&b.to_string()),
            None => request.call(),
        };
        match answer {
            Ok(r) => r.into_string().ok().and_then(|t| serde_json::from_str(&t).ok()).map_or(Answer::NotReached, Answer::Ok),
            Err(ureq::Error::Status(code, _)) => Answer::Refused(code),
            Err(_) => Answer::NotReached,
        }
    }
}

impl Site for Api {
    fn completed(&self, uid: &str) -> Answer {
        self.ask("GET", uid, None)
    }
    fn change(&self, uid: &str, set: &[String], clear: &[String]) -> Answer {
        self.ask("PATCH", uid, Some(json!({ "set": set, "clear": clear })))
    }
}

/// The sign-in and the character in the game now.
pub struct Who {
    pub signed_in: bool,
    pub uid: Option<String>,
}

/// One plug-in's syncing.
pub struct Sync {
    dir: PathBuf,
    asked: Option<Instant>,
    wait: Duration,
    character: Option<String>,
    written: String,
}

impl Sync {
    pub fn new(data: &Path) -> Sync {
        Sync { dir: data.join("checklist"), asked: None, wait: Duration::ZERO, character: None, written: String::new() }
    }

    fn say(&mut self, state: &str, character: Option<&str>, completed: Option<(u64, Vec<String>)>) {
        let mut now = json!({ "state": state, "character": character });
        match completed {
            Some((at, ids)) => {
                now["at"] = at.into();
                now["completed"] = ids.into();
            }
            // what was last read stays readable while the site can't be reached
            None => {
                let before: Value = serde_json::from_str(&self.written).unwrap_or(Value::Null);
                if character.is_some() && before["character"].as_str() == character {
                    now["at"] = before["at"].clone();
                    now["completed"] = before["completed"].clone();
                }
            }
        }
        let text = now.to_string();
        if text != self.written && crate::plugin_host::write_atomic(&self.dir.join("state.json"), text.as_bytes()).is_ok() {
            self.written = text;
        }
    }

    /// The plug-in's changes for this character, oldest first, and the newest word on each pin.
    fn changes(&self, character: &str) -> (Vec<PathBuf>, BTreeMap<String, bool>) {
        let mut files: Vec<PathBuf> = std::fs::read_dir(&self.dir).into_iter().flatten().flatten().map(|e| e.path())
            .filter(|p| p.file_name().and_then(|n| n.to_str()).is_some_and(|n| n.starts_with("change-") && n.ends_with(".json"))).collect();
        files.sort();
        files.truncate(500);
        let mut taken = vec![];
        let mut pins = BTreeMap::new();
        for file in files {
            let Ok(text) = std::fs::read_to_string(&file) else { continue };
            let Some(change) = serde_json::from_str::<Value>(&text).ok().filter(|c| text.len() <= 1 << 20 && c["character"].is_string()) else {
                let _ = std::fs::remove_file(&file);       // nothing aLogs can read: it would come back forever
                continue;
            };
            if change["character"] != character {
                continue;
            }
            for (key, on) in [("clear", false), ("set", true)] {
                for id in change[key].as_array().into_iter().flatten().filter_map(Value::as_str).filter(|id| is_pin(id)) {
                    pins.insert(id.to_string(), on);
                }
            }
            taken.push(file);
        }
        (taken, pins)
    }

    /// One look: sends what changed and, when it is time, reads the checklist again.
    pub fn look(&mut self, site: Option<&dyn Site>, who: &Who, now_ms: u64) {
        let (Some(site), true) = (site, who.signed_in) else { return self.say("signed_out", None, None) };
        let Some(uid) = who.uid.as_deref().filter(|u| !u.is_empty()) else { return self.say("no_character", None, None) };
        let character = name_of(uid);
        if self.character.as_ref() != Some(&character) {
            (self.character, self.asked, self.wait) = (Some(character.clone()), None, Duration::ZERO);
        }
        let (files, pins) = self.changes(&character);
        let due = self.asked.is_none_or(|t| t.elapsed() >= self.wait);
        // a failed try is waited out; changes go at once otherwise
        if !due && (pins.is_empty() && files.is_empty() || self.wait == RETRY) {
            return;
        }
        self.asked = Some(Instant::now());
        let all: Vec<(String, bool)> = pins.into_iter().collect();
        let mut went = Answer::Ok(Value::Null);
        for part in all.chunks(AT_ONCE) {
            let of = |on: bool| part.iter().filter(|p| p.1 == on).map(|p| p.0.clone()).collect::<Vec<_>>();
            went = site.change(uid, &of(true), &of(false));
            if !matches!(went, Answer::Ok(_)) {
                break;
            }
        }
        if let Answer::Ok(_) = went {
            for f in &files {
                let _ = std::fs::remove_file(f);
            }
            if !all.is_empty() {
                crate::app_log(&format!("checklist: {} pins sent for a plug-in", all.len()));
            }
            went = site.completed(uid);
        }
        match went {
            Answer::Ok(v) => {
                self.wait = ASK_EVERY;
                let mut ids: Vec<String> = v["completed"].as_array().into_iter().flatten().filter_map(Value::as_str).filter(|id| is_pin(id)).map(str::to_string).collect();
                ids.sort();
                self.say("ok", Some(&character), Some((now_ms, ids)));
            }
            Answer::Refused(401) => {
                self.wait = RETRY;
                self.say("signed_out", None, None);
            }
            Answer::Refused(404) => {
                self.wait = RETRY;
                self.say("not_linked", Some(&character), None);
            }
            // the site won't ever take these as they are: set aside, or they would stop everything after them
            Answer::Refused(code @ (400 | 413 | 422)) => {
                self.wait = RETRY;
                crate::app_log(&format!("checklist: the site refused a plug-in's changes ({code}): set aside"));
                for f in &files {
                    let _ = std::fs::rename(f, f.with_extension("refused"));
                }
            }
            Answer::Refused(_) | Answer::NotReached => {
                self.wait = RETRY;
                self.say("offline", Some(&character), None);
            }
        }
    }
}

fn who() -> (Option<Api>, Who) {
    let settings = crate::read_settings();
    let board = &settings["leaderboard"];
    let token = board["token"].as_str().unwrap_or("").trim().to_string();
    let url = board["api_url"].as_str().map(|u| u.trim().trim_end_matches('/')).filter(|u| u.starts_with("https://")).unwrap_or("https://aniilogs-api.pages.dev/api").to_string();
    // the meter's word on the character, while it is fresh
    let status = crate::read_json(&crate::data_dir().join("status.json"));
    let fresh = status["time"].as_f64().is_some_and(|t| (crate::plugin_host::now_ms() as f64 / 1000.0 - t).abs() < 30.0);
    let uid = status["character"]["uid"].as_str().filter(|u| fresh && u.chars().all(|c| c.is_ascii_digit())).map(str::to_string);
    let signed_in = token.starts_with("alb_");
    (signed_in.then_some(Api { url, token }), Who { signed_in, uid })
}

/// The loop: only while a plug-in that asks for it runs.
pub fn start() {
    std::thread::spawn(|| {
        let mut syncs: BTreeMap<String, Sync> = BTreeMap::new();
        loop {
            std::thread::sleep(LOOK);
            let running = crate::plugin_host::with_checklist();
            syncs.retain(|id, _| running.contains(id));
            if running.is_empty() {
                continue;
            }
            let (api, who) = who();
            for id in running {
                let sync = syncs.entry(id.clone()).or_insert_with(|| Sync::new(&crate::plugin_host::data_of(&id)));
                if crate::plugin_host::dev_mode() {
                    // an unsigned plug-in changes nothing of the account
                    sync.say("dev", None, None);
                } else {
                    sync.look(api.as_ref().map(|a| a as &dyn Site), &who, crate::plugin_host::now_ms());
                }
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::{Cell, RefCell};
    use std::collections::BTreeSet;

    #[derive(Default)]
    struct Fake {
        has: RefCell<BTreeSet<String>>,
        down: Cell<bool>,
        code: Cell<u16>,
        asked: Cell<u32>,
    }

    impl Site for Fake {
        fn completed(&self, _: &str) -> Answer {
            self.asked.set(self.asked.get() + 1);
            if self.down.get() { Answer::NotReached } else { Answer::Ok(json!({ "completed": *self.has.borrow() })) }
        }
        fn change(&self, _: &str, set: &[String], clear: &[String]) -> Answer {
            if self.down.get() {
                return Answer::NotReached;
            }
            if self.code.get() != 0 {
                return Answer::Refused(self.code.get());
            }
            let mut has = self.has.borrow_mut();
            has.extend(set.iter().cloned());
            has.retain(|id| !clear.contains(id));
            Answer::Ok(json!({}))
        }
    }

    fn setup(name: &str) -> (Sync, PathBuf) {
        let dir = std::env::temp_dir().join(format!("alogs-checklist-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("checklist")).unwrap();
        (Sync::new(&dir), dir.join("checklist"))
    }

    fn state(dir: &Path) -> Value {
        serde_json::from_str(&std::fs::read_to_string(dir.join("state.json")).unwrap()).unwrap()
    }

    fn me(uid: &str) -> Who {
        Who { signed_in: true, uid: Some(uid.into()) }
    }

    fn change(dir: &Path, n: u32, body: Value) {
        std::fs::write(dir.join(format!("change-{n}.json")), body.to_string()).unwrap();
    }

    const PIN: &str = "pin:astra:chest:C1:collected";
    const AMBER: &str = "amber:overworld:country-of-time:3000:C2:collected";

    #[test]
    fn marks_go_to_the_checklist_and_come_back() {
        let (mut sync, dir) = setup("round");
        let site = Fake::default();
        site.has.borrow_mut().extend([AMBER.to_string(), "aniimo:1:sparkling".into()]);
        sync.look(Some(&site), &me("1"), 5);
        let s = state(&dir);
        assert_eq!((s["state"].as_str(), &s["completed"]), (Some("ok"), &json!([AMBER])), "only pins, nothing else of the account");
        let who = s["character"].as_str().unwrap().to_string();
        assert!(!who.is_empty() && who != "1");
        // the newest word on a pin counts, and only pins pass
        change(&dir, 1, json!({ "character": who, "set": [PIN, "aniimo:2:caught"], "clear": [] }));
        change(&dir, 2, json!({ "character": who, "clear": [AMBER] }));
        sync.look(Some(&site), &me("1"), 6);
        assert_eq!(*site.has.borrow(), BTreeSet::from(["aniimo:1:sparkling".to_string(), PIN.to_string()]));
        assert_eq!(state(&dir)["completed"], json!([PIN]));
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 1, "the changes are gone, the state is left");
        // nothing changed: the site isn't asked at every look
        let before = site.asked.get();
        sync.look(Some(&site), &me("1"), 7);
        assert_eq!(site.asked.get(), before);
    }

    #[test]
    fn what_cant_be_sent_waits_and_goes_to_its_own_character() {
        let (mut sync, dir) = setup("wait");
        let site = Fake::default();
        sync.look(Some(&site), &me("1"), 1);
        let first = state(&dir)["character"].as_str().unwrap().to_string();
        site.down.set(true);
        change(&dir, 1, json!({ "character": first, "set": [PIN] }));
        sync.look(Some(&site), &me("1"), 2);
        assert_eq!(state(&dir)["state"], "offline");
        assert!(dir.join("change-1.json").exists());
        site.down.set(false);
        // another character in the game: not theirs
        sync.look(Some(&site), &me("2"), 3);
        assert!(dir.join("change-1.json").exists() && site.has.borrow().is_empty());
        assert_ne!(state(&dir)["character"], first.as_str());
        sync.look(Some(&site), &me("1"), 4);
        assert!(!dir.join("change-1.json").exists() && site.has.borrow().contains(PIN));
    }

    #[test]
    fn signed_out_or_refused_says_so_and_loses_nothing() {
        let (mut sync, dir) = setup("out");
        sync.look(None, &Who { signed_in: false, uid: None }, 1);
        assert_eq!(state(&dir)["state"], "signed_out");
        let site = Fake::default();
        sync.look(Some(&site), &Who { signed_in: true, uid: None }, 2);
        assert_eq!(state(&dir)["state"], "no_character");
        site.code.set(404);
        change(&dir, 1, json!({ "character": name_of("1"), "set": [PIN] }));
        sync.look(Some(&site), &me("1"), 3);
        assert_eq!(state(&dir)["state"], "not_linked");
        assert!(dir.join("change-1.json").exists());
        std::fs::write(dir.join("change-0.json"), "{half").unwrap();
        site.code.set(400);
        sync.wait = Duration::ZERO;
        sync.look(Some(&site), &me("1"), 4);
        assert!(dir.join("change-1.refused").exists() && !dir.join("change-0.json").exists());
    }
}
