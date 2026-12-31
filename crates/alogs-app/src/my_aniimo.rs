//! The page My Aniimo (ui/my-aniimo.js): what the meter read from the game for the Team Builder and the player's own
//! checklist, and what is still missing. The meter writes one file per character and part (`PARTS`); this only reads
//! them, tolerant of what isn't there yet or isn't known here, and deletes them when the player asks. Everything is about
//! the character being played, or with the game closed the one played last (docs/accounts.md), never "the" sign-in.

use alogs_gamelog::client_cache;
use alogs_protocol::accounts::{Accounts, Standing};
use serde_json::{json, Map, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use tauri::{AppHandle, Manager};

/// The meter's folders, each with `<uid>.json`: what "Forget what was read" deletes.
const PARTS: [&str; 3] = ["battle-parties", "aniimo-builds", "aniilogs"];
/// The page's two switches, at the top of settings.json; both are on until the player says otherwise.
const SWITCHES: [&str; 2] = ["team_import", "aniilog_ticks"];
const SLOTS: usize = 4;

fn file_of(data: &Path, part: &str, uid: &str) -> PathBuf {
    data.join(part).join(format!("{uid}.json"))
}

fn on(settings: &Value, switch: &str) -> bool {
    settings[switch].as_bool().unwrap_or(true)
}

/// Whose page it is.
fn whose(playing: Option<String>, accounts: &Accounts) -> Option<String> {
    playing.or_else(|| accounts.last.clone()).filter(|u| digits(u))
}

fn digits(uid: &str) -> bool {
    !uid.is_empty() && uid.len() <= 24 && uid.bytes().all(|b| b.is_ascii_digit())
}

/// Why nothing is sent for this character, whatever the two switches say; the same questions, in the same order, as the
/// meter's own (submit.rs `takes_teams`).
fn block(settings: &Value, accounts: &Accounts, uid: Option<&str>, dev_mode: bool) -> Option<&'static str> {
    let Some(uid) = uid else { return Some("nobody") };
    if dev_mode {
        return Some("dev");
    }
    if accounts.standing(uid) != Standing::SignedIn {
        return Some("account");
    }
    let board = &settings["leaderboard"];
    if !board["submit"].as_bool().unwrap_or(false) {
        return Some("sending");
    }
    (!board["link_character"].as_bool().unwrap_or(true)).then_some("link")
}

fn list(v: &Value) -> impl Iterator<Item = &Value> {
    v.as_array().into_iter().flatten()
}

/// The parties as they are sent: in the list's order, those with an Aniimo that is known; and which of the four have a
/// whole build. A build counts for a place when it is that Aniimo's and, where both CPs are known, has the same one.
fn parties(file: &Value, builds: &[Value]) -> Vec<Value> {
    let whole = |name: &str, cp: Option<i64>| {
        builds.iter().any(|b| {
            let same = cp.is_none() || b["cp"].as_i64().is_none() || b["cp"].as_i64() == cp;
            b["aniimo"] == name && same && b["stats_known"] == true && b["skills_known"] == true
        })
    };
    list(&file["runs"])
        .flat_map(list)
        .filter_map(|p| {
            let places: Vec<Value> = (0..SLOTS)
                .map(|i| match p["aniimo"][i].as_str() {
                    Some("") => json!({ "empty": true }),
                    Some(n) => json!({ "name": n, "whole": whole(n, p["cp"][i].as_i64()) }),
                    None => json!({}),
                })
                .collect();
            let known = places.iter().any(|x| x["name"].is_string());
            known.then(|| json!({ "name": p["name"].as_str().unwrap_or(""), "places": places }))
        })
        .collect()
}

/// The builds, the newest first. The names of skills and items are only the game's picture names: they stay here.
fn builds(file: &Value) -> Vec<Value> {
    let mut all: Vec<Value> = list(&file["aniimo"])
        .filter(|b| b["aniimo"].as_str().is_some_and(|n| !n.is_empty()))
        .map(|b| {
            let mut out = Map::new();
            for key in ["aniimo", "called", "at", "level", "cp", "star", "personality", "potential"] {
                if let Some(v) = b.get(key).filter(|v| !v.is_null()) {
                    out.insert(key.into(), v.clone());
                }
            }
            out.insert("stats_known".into(), json!(b["stats_at"].is_number()));
            out.insert("skills_known".into(), json!(b["skills_at"].is_number()));
            // (not there: not read; null: the place was seen empty)
            if let Some(item) = b.get("item") {
                out.insert("item".into(), if item.is_null() { json!({ "none": true }) } else { json!({ "level": item["level"] }) });
            }
            Value::Object(out)
        })
        .collect();
    all.sort_by_key(|b| std::cmp::Reverse(b["at"].as_i64().unwrap_or(0)));
    all
}

/// The player's Sim teams in the game's own file, and the Aniimo in them the meter has no name for yet (aniimo_ids.rs
/// learns them from Training Details). None: there is a file and it can't be read.
fn sim(cache: Option<&Path>, learned: &Value, icons: &Value) -> Option<Value> {
    let teams = match cache.filter(|p| p.exists()) {
        Some(p) => client_cache::read_file(p).ok()?.sim_teams,
        None => BTreeMap::new(),
    };
    Some(sim_of(&teams, learned, icons))
}

fn sim_of(teams: &BTreeMap<u32, Vec<String>>, learned: &Value, icons: &Value) -> Value {
    let unnamed = |ids: &[String]| ids.iter().filter(|id| learned["ids"].get(id.as_str()).is_none()).cloned().collect::<BTreeSet<_>>();
    let all: BTreeSet<String> = teams.values().flat_map(|ids| unnamed(ids)).collect();
    let levels: Vec<Value> = teams
        .iter()
        .filter_map(|(level, ids)| {
            let n = unnamed(ids).len();
            let named = &icons["sim_levels"][level.to_string()];
            (n > 0 && named[0].is_string()).then(|| json!({ "name": named[0], "level": named[1], "unnamed": n }))
        })
        .collect();
    json!({ "teams": teams.values().filter(|t| !t.is_empty()).count(), "unnamed": all.len(), "levels": levels })
}

/// The meter's own picture of an Aniimo's head: "Name · Form" by its form, a name alone (or a form there is no picture
/// of) by the usual one.
fn head(icons: &Value, name: &str) -> Option<String> {
    let (species, form) = name.split_once(" · ").map_or((name, "Basic"), |(s, f)| (s, f));
    let plain = |f: &str| f.strip_suffix(" Form").unwrap_or(f).to_lowercase();
    let mut keys: Vec<&String> = icons["heads"].as_object()?.iter().filter(|(_, n)| n.as_str() == Some(species)).map(|(k, _)| k).collect();
    keys.sort_by_key(|k| (k.len(), k.as_str()));
    let with = |form: &str| keys.iter().find(|k| icons["head_forms"][k.as_str()].as_str().is_some_and(|f| plain(f) == plain(form)));
    with(form).or_else(|| with("Basic")).or_else(|| keys.first()).map(|k| k.to_string())
}

fn view_of(data: &Path, settings: &Value, playing: Option<String>, dev_mode: bool, cache: impl Fn(&str) -> Option<PathBuf>) -> Value {
    let accounts = Accounts::load(data);
    let uid = whose(playing, &accounts);
    let icons = crate::read_json(&data.join("icons").join("icons.json"));
    let mut v = json!({
        "uid": uid, "block": block(settings, &accounts, uid.as_deref(), dev_mode),
        "team_import": on(settings, SWITCHES[0]), "aniilog_ticks": on(settings, SWITCHES[1]),
        "parties": [], "builds": [], "aniilogs": {}, "heads": {}, "stored": false,
    });
    let Some(uid) = uid else { return v };
    let [party_file, build_file, log_file] = PARTS.map(|p| crate::read_json(&file_of(data, p, &uid)));
    let builds = builds(&build_file);
    let parties = parties(&party_file, &builds);
    // told to the site: the newer of the two; something waits while one of them wasn't told since it was read
    let sent = |f: &Value| f["sent"].as_i64().filter(|t| *t > 0);
    let newest = builds.first().and_then(|b| b["at"].as_i64());
    let waits = (!parties.is_empty() && sent(&party_file).is_none()) || (!builds.is_empty() && sent(&build_file) < newest.or(Some(1)));
    let names: BTreeSet<&str> = parties.iter().flat_map(|p| list(&p["places"])).filter_map(|x| x["name"].as_str()).chain(builds.iter().filter_map(|b| b["aniimo"].as_str())).collect();
    let heads: Map<String, Value> = names
        .iter()
        .filter_map(|n| {
            let file = data.join("icons").join("heads").join(format!("{}.png", head(&icons, n)?));
            file.is_file().then(|| (n.to_string(), json!(file.to_string_lossy())))
        })
        .collect();
    let learned = crate::read_json(&data.join("aniimo-ids").join(format!("{uid}.json")));
    v["heads"] = Value::Object(heads);
    v["sent"] = json!(sent(&party_file).max(sent(&build_file)));
    v["waits"] = json!(waits);
    v["aniilogs"] = if log_file["aniilogs"].is_object() { log_file["aniilogs"].clone() } else { json!({}) };
    v["last"] = log_file["last"].clone();
    v["sim"] = json!(sim(cache(&uid).as_deref(), &learned, &icons));
    v["stored"] = json!(PARTS.iter().any(|p| file_of(data, p, &uid).exists()));
    v["parties"] = json!(parties);
    v["builds"] = json!(builds);
    v
}

/// Whose page it would be and when each file it is made of last changed: nothing is read for it but accounts.json.
fn stamp_of(data: &Path, playing: Option<String>, dev_mode: bool, cache: impl Fn(&str) -> Option<PathBuf>) -> String {
    let uid = whose(playing, &Accounts::load(data));
    let mut files: Vec<PathBuf> = ["settings.json", "accounts.json", "icons/icons.json"].iter().map(|f| data.join(f)).collect();
    if let Some(u) = &uid {
        files.extend(PARTS.iter().chain(&["aniimo-ids"]).map(|p| file_of(data, p, u)));
        files.extend(cache(u));
    }
    let mut out = format!("{} {dev_mode}", uid.unwrap_or_default());
    for f in files {
        let meta = std::fs::metadata(f).ok();
        let at = meta.as_ref().and_then(|m| m.modified().ok()).and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok());
        out += &format!(" {}:{}", at.map_or(0, |d| d.as_millis()), meta.map_or(0, |m| m.len()));
    }
    out
}

fn forget(data: &Path, uid: &str) -> Result<(), String> {
    if !digits(uid) {
        return Err("no character".into());
    }
    for part in PARTS {
        match std::fs::remove_file(file_of(data, part, uid)) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(e.to_string()),
            _ => {}
        }
    }
    Ok(())
}

/// Everything the page shows, in one answer.
#[tauri::command(async)]
pub fn my_aniimo_view(app: AppHandle) -> Value {
    let data = crate::data_dir();
    let _ = app.asset_protocol_scope().allow_directory(data.join("icons").join("heads"), false);
    let (playing, dev) = (crate::accounts::playing(), crate::plugin_host::dev_mode());
    // (the stamp first: a file that changes while it is read shows with the next look)
    let stamp = stamp_of(&data, playing.clone(), dev, client_cache::cache_file);
    let mut v = view_of(&data, &crate::read_settings(), playing, dev, client_cache::cache_file);
    v["stamp"] = json!(stamp);
    v
}

/// A cheap look at whether the open page is still right.
#[tauri::command(async)]
pub fn my_aniimo_stamp() -> String {
    stamp_of(&crate::data_dir(), crate::accounts::playing(), crate::plugin_host::dev_mode(), client_cache::cache_file)
}

/// One of the page's two switches. The meter picks it up by itself.
#[tauri::command(async)]
pub fn my_aniimo_switch(what: String, on: bool) -> Result<(), String> {
    if !SWITCHES.contains(&what.as_str()) {
        return Err(format!("no switch \"{what}\""));
    }
    crate::write_setting(&format!("/{what}"), json!(on))
}

/// Deletes what was read for this character from this PC. The site keeps what it has.
#[tauri::command(async)]
pub fn my_aniimo_forget(uid: String) -> Result<(), String> {
    forget(&crate::data_dir(), &uid)
}

/// The app's page saves all settings at once from its own copy: these two are only changed in here, so they stay as the
/// file has them.
pub fn keep_own(settings: &mut Value, file: &Value) {
    if let Some(s) = settings.as_object_mut() {
        for key in SWITCHES {
            if let Some(own) = file.get(key) {
                s.insert(key.into(), own.clone());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const UID: &str = "100200300";

    fn folder(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("alogs-my-aniimo-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        for sub in PARTS.iter().chain(&["icons/heads", "aniimo-ids"]) {
            std::fs::create_dir_all(dir.join(sub)).unwrap();
        }
        dir
    }
    fn put(dir: &Path, part: &str, v: Value) {
        std::fs::write(file_of(dir, part, UID), v.to_string()).unwrap();
    }
    fn view(dir: &Path) -> Value {
        view_of(dir, &json!({}), Some(UID.into()), false, |_| None)
    }

    #[test]
    fn a_full_page() {
        let dir = folder("full");
        put(&dir, "battle-parties", json!({ "version": 1, "sent": 50, "runs": [[
            { "name": "Made-up One", "aniimo": ["Celestis · Prismana", "Nimbi", "", null], "cp": [4000, 3000, null, null] },
            { "name": "Nobody known", "aniimo": [null, null, null, null] }], [{ "name": "Battle Party 11", "aniimo": ["Nimbi"] }]] }));
        put(&dir, "aniimo-builds", json!({ "v": 1, "sent": 90, "later": {}, "aniimo": [
            { "aniimo": "Celestis · Prismana", "at": 10, "stats_at": 10, "skills_at": 9, "cp": 4000, "skills": ["ui_x"], "item": { "icon": "ui_y", "level": 15 } },
            { "aniimo": "Nimbi", "at": 80, "stats_at": 80, "skills_at": 80, "cp": 2999, "item": null },
            { "aniimo": "Helmut", "at": 20, "stats_at": 20 }, { "at": 5 }, "no build"] }));
        std::fs::write(dir.join("icons/icons.json"), json!({ "heads": { "1002": "Celestis", "1001": "Celestis" }, "head_forms": { "1001": "Basic Form", "1002": "Prismana Form" } }).to_string()).unwrap();
        std::fs::write(dir.join("icons/heads/1002.png"), "x").unwrap();
        let v = view(&dir);
        let parties = v["parties"].as_array().unwrap();
        assert_eq!(parties.len(), 2);
        assert_eq!(parties[0]["places"], json!([{ "name": "Celestis · Prismana", "whole": true }, { "name": "Nimbi", "whole": false }, { "empty": true }, {}]));
        assert_eq!(parties[1]["places"][0]["whole"], true, "its CP isn't known: the build is that Aniimo's");
        let builds = v["builds"].as_array().unwrap();
        assert_eq!(builds.iter().map(|b| b["aniimo"].as_str().unwrap()).collect::<Vec<_>>(), ["Nimbi", "Helmut", "Celestis · Prismana"]);
        assert_eq!((&builds[0]["item"], &builds[1]["item"], &builds[2]["item"]), (&json!({ "none": true }), &Value::Null, &json!({ "level": 15 })));
        assert!(!v.to_string().contains("ui_"), "picture names stay out of the page");
        assert_eq!((&v["sent"], &v["waits"], &v["stored"]), (&json!(90), &json!(false), &json!(true)));
        assert!(v["heads"]["Celestis · Prismana"].as_str().unwrap().ends_with("1002.png"));
        assert_eq!(v["heads"].as_object().unwrap().len(), 1, "no picture: no entry");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn nothing_there_or_half_written_is_an_empty_page() {
        let dir = folder("empty");
        let v = view(&dir);
        assert_eq!((&v["parties"], &v["builds"], &v["aniilogs"], &v["stored"]), (&json!([]), &json!([]), &json!({}), &json!(false)));
        assert_eq!(v["sim"], json!({ "teams": 0, "unnamed": 0, "levels": [] }));
        for part in PARTS {
            std::fs::write(file_of(&dir, part, UID), "{\"v\": 1, \"aniimo\": [{").unwrap();
        }
        assert_eq!(view(&dir)["parties"], json!([]));
        put(&dir, "aniimo-builds", json!([1, 2]));
        put(&dir, "battle-parties", json!({ "runs": { "a": 1 } }));
        put(&dir, "aniilogs", json!({ "aniilogs": 5 }));
        let v = view(&dir);
        assert_eq!((&v["parties"], &v["builds"], &v["aniilogs"]), (&json!([]), &json!([]), &json!({})));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn what_was_read_since_it_was_sent_waits() {
        let dir = folder("waits");
        put(&dir, "aniimo-builds", json!({ "sent": 90, "aniimo": [{ "aniimo": "Nimbi", "at": 91 }] }));
        assert_eq!(view(&dir)["waits"], true);
        put(&dir, "aniimo-builds", json!({ "sent": 91, "aniimo": [{ "aniimo": "Nimbi", "at": 91 }] }));
        assert_eq!(view(&dir)["waits"], false);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn why_nothing_is_sent() {
        let mut a = Accounts::default();
        let sends = json!({ "leaderboard": { "submit": true } });
        assert_eq!(block(&sends, &a, None, false), Some("nobody"));
        assert_eq!(block(&sends, &a, Some(UID), false), Some("account"));
        a.signed_in(&format!("alb_{}", "a".repeat(48)), "", Some(UID));
        assert_eq!(block(&sends, &a, Some(UID), false), None);
        assert_eq!(block(&sends, &a, Some("999"), false), Some("account"), "another character's sign-in says nothing about this one");
        assert_eq!(block(&sends, &a, Some(UID), true), Some("dev"));
        assert_eq!(block(&json!({}), &a, Some(UID), false), Some("sending"));
        assert_eq!(block(&json!({ "leaderboard": { "submit": true, "link_character": false } }), &a, Some(UID), false), Some("link"));
    }

    #[test]
    fn forgetting_is_for_one_character() {
        let dir = folder("forget");
        put(&dir, "aniilogs", json!({}));
        let other = file_of(&dir, "aniilogs", "7");
        std::fs::write(&other, "{}").unwrap();
        let before = stamp_of(&dir, Some(UID.into()), false, |_| None);
        assert!(forget(&dir, "..\\x").is_err());
        forget(&dir, UID).unwrap();
        assert!(!file_of(&dir, "aniilogs", UID).exists() && other.exists());
        assert_ne!(before, stamp_of(&dir, Some(UID.into()), false, |_| None));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn sim_teams_and_the_aniimo_without_a_name() {
        let teams = BTreeMap::from([(1, vec!["a".to_string(), "b".into()]), (2, vec!["b".into(), "c".into()]), (3, vec![])]);
        let v = sim_of(&teams, &json!({ "ids": { "a": "Nimbi" } }), &json!({ "sim_levels": { "1": ["Grass Training", 50] } }));
        assert_eq!(v, json!({ "teams": 2, "unnamed": 2, "levels": [{ "name": "Grass Training", "level": 50, "unnamed": 1 }] }));
    }

    #[test]
    fn the_switches_are_on_until_switched_and_a_page_that_saves_everything_keeps_them() {
        assert!(on(&json!({}), "team_import") && !on(&json!({ "team_import": false }), "team_import"));
        let mut page = json!({ "app": {}, "team_import": true });
        keep_own(&mut page, &json!({ "team_import": false }));
        assert_eq!(page, json!({ "app": {}, "team_import": false }));
    }
}
