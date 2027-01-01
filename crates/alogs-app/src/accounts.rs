//! Which game account is being played on this PC, and whose sign-in goes with it (alogs_protocol::accounts holds the
//! rules; docs/accounts.md). The app is the only one that writes accounts.json; the meter reads it. The page never gets
//! another person's token, only the names of the sign-ins kept here.

use alogs_protocol::accounts::{known_uids, Accounts};
use serde_json::{json, Value};
use std::path::Path;
use std::sync::Mutex;

/// One change at a time (the game's tick and the page's buttons).
static WRITING: Mutex<()> = Mutex::new(());
/// The meter writes status.json about once a second: older than this, it says nothing about who plays now.
const FRESH_S: f64 = 30.0;
const WINDOW_FRESH_S: f64 = 6.0;

fn digits(uid: &str) -> bool {
    !uid.is_empty() && uid.len() <= 24 && uid.bytes().all(|b| b.is_ascii_digit())
}

/// The game account being played, by the meter's word from the game's log this session. None: not known (now).
fn playing_in(status: &Value, now: f64) -> Option<String> {
    let fresh = status["time"].as_f64().is_some_and(|t| (now - t).abs() < FRESH_S);
    status["character"]["uid"].as_str().filter(|u| fresh && digits(u)).map(str::to_string)
}

/// Is the game's window there, the standalone one or Steam's, by the meter's word a moment ago?
pub fn game_runs(data: &Path) -> bool {
    let status = crate::read_json(&data.join("status.json"));
    let now = crate::plugin_host::now_ms() as f64 / 1000.0;
    status["game_window"] == true && status["time"].as_f64().is_some_and(|t| (now - t).abs() < WINDOW_FRESH_S)
}

pub fn playing() -> Option<String> {
    playing_in(&crate::read_json(&crate::data_dir().join("status.json")), crate::plugin_host::now_ms() as f64 / 1000.0)
}

/// The game account being played with its own sign-in, whatever account the pages show; the game closed: the one shown.
pub fn current() -> (Option<String>, Option<String>) {
    let uid = playing();
    let accounts = Accounts::load(&crate::data_dir());
    let sign_in = match &uid {
        Some(u) => accounts.sign_in_of(u),
        None => accounts.shown(None),
    };
    (sign_in.map(|(_, s)| s.token.clone()), uid)
}

/// The first start after 0.1.44: the one sign-in of settings.json moves to accounts.json. Before the meter starts, so
/// it never runs without one that was there. A token found in settings.json later (an older aLogs was used meanwhile)
/// only joins the list.
fn migrate(data: &Path, token: &str) -> std::io::Result<bool> {
    if !token.trim().starts_with("alb_") {
        return Ok(false);
    }
    let accounts = match Accounts::read(data) {
        Some(mut a) => {
            let spare = a.spare.clone();
            a.signed_in(token.trim(), "", None);
            a.spare = spare;
            a
        }
        None => Accounts::from_one_sign_in(token, &known_uids(data)),
    };
    accounts.save(data)?;
    Ok(true)
}

pub fn at_start() {
    let _one = WRITING.lock().unwrap_or_else(|e| e.into_inner());
    let settings = crate::read_settings();
    let token = settings.pointer("/leaderboard/token").and_then(Value::as_str).unwrap_or("").to_string();
    match migrate(&crate::data_dir(), &token) {
        // only once it is safely in accounts.json
        Ok(true) => {
            // (not saved: it stays in both, and the next start does this again)
            if crate::write_setting("/leaderboard/token", json!("")).is_ok() {
                crate::app_log("accounts: the sign-in moved from the settings to the game accounts it is for");
            }
        }
        Ok(false) => {}
        Err(e) => crate::app_log(&format!("accounts: the sign-in couldn't be moved yet: {e}")),
    }
}

/// With every look for the game: who plays is noted (and a first account gets the sign-in that waited for it).
pub fn tick() {
    static LAST: Mutex<Option<String>> = Mutex::new(None);
    let status = crate::read_json(&crate::data_dir().join("status.json"));
    let now = playing_in(&status, crate::plugin_host::now_ms() as f64 / 1000.0);
    crate::own_lists::tick(now.as_deref().map(|uid| (uid, status["pid"].as_u64().unwrap_or(0))));
    let logged_in = std::mem::replace(&mut *LAST.lock().unwrap_or_else(|e| e.into_inner()), now.clone()) != now;
    let Some(uid) = now else { return };
    let data = crate::data_dir();
    let _one = WRITING.lock().unwrap_or_else(|e| e.into_inner());
    let mut accounts = Accounts::load(&data);
    let played = accounts.played(&uid, &known_uids(&data));
    if (logged_in && accounts.logged_in(&uid)) || played {
        if let Err(e) = accounts.save(&data) {
            crate::app_log(&format!("accounts: not saved: {e}"));
        }
    }
}

fn names(data: &Path) -> Value {
    crate::read_json(&data.join("characters.json"))
}

fn name_in(names: &Value, uid: &str) -> Value {
    let one = &names[uid];
    one.as_str().or_else(|| one["name"].as_str()).map_or(Value::Null, |n| json!(n))
}

/// A game account's name as the screen showed it.
pub fn name_of(uid: &str) -> Option<String> {
    name_in(&names(&crate::data_dir()), uid).as_str().map(str::to_string)
}

/// What the page shows: no tokens in it.
fn view_of(data: &Path, playing: Option<&str>) -> Value {
    let accounts = Accounts::load(data);
    let names = names(data);
    let mut uids = known_uids(data);
    uids.extend(accounts.characters.keys().cloned());
    uids.extend(playing.map(str::to_string));
    uids.retain(|u| digits(u));
    uids.sort();
    uids.dedup();
    let uid = playing.or(accounts.last.as_deref());
    let shown = accounts.shown(playing);
    json!({
        "playing": playing,
        "uid": uid,
        "name": uid.map_or(Value::Null, |u| name_in(&names, u)),
        "state": uid.map(|u| accounts.standing(u).id()),
        "sign_in": shown.map(|(id, _)| id),
        "auto": accounts.auto,
        "sign_ins": accounts.sign_ins.iter().map(|(id, s)| json!({ "id": id, "name": s.name })).collect::<Vec<_>>(),
        "characters": uids.iter().map(|u| json!({
            "uid": u, "name": name_in(&names, u), "state": accounts.standing(u).id(),
            "sign_in": accounts.sign_in_of(u).map(|(id, _)| id), "playing": playing == Some(u),
        })).collect::<Vec<_>>(),
    })
}

/// For get_status: the page notices a switch by it.
pub fn view() -> Value {
    view_of(&crate::data_dir(), playing().as_deref())
}

/// The view, with the token of the account shown (only that one).
#[tauri::command]
pub fn accounts_view() -> Value {
    let playing = playing();
    let data = crate::data_dir();
    let mut v = view_of(&data, playing.as_deref());
    v["token"] = json!(Accounts::load(&data).shown(playing.as_deref()).map_or("", |(_, s)| s.token.as_str()));
    v
}

fn change<T>(what: impl FnOnce(&mut Accounts, &Path) -> T) -> Result<T, String> {
    let data = crate::data_dir();
    let _one = WRITING.lock().unwrap_or_else(|e| e.into_inner());
    let mut accounts = Accounts::load(&data);
    let out = what(&mut accounts, &data);
    accounts.save(&data).map_err(|e| e.to_string())?;
    Ok(out)
}

/// A finished sign-in, for the game account it was started for (`uid`). With none: kept in the list, or for the first
/// game account played on a PC that has seen none; with exactly one seen here it is that one's.
#[tauri::command(async)]
pub fn account_signed_in(token: String, name: String, uid: Option<String>) -> Result<(), String> {
    change(|a, data| {
        let known = known_uids(data);
        let uid = uid.filter(|u| digits(u)).or_else(|| match known.as_slice() {
            // (a second person added to the list never takes over a game account that has a sign-in)
            [one] if a.characters.is_empty() => Some(one.clone()),
            _ => None,
        });
        let id = a.signed_in(token.trim(), &name, uid.as_deref());
        // signed in for the game account being played: the pages show it
        if let (Some(id), true) = (&id, uid.is_some() && uid == playing()) {
            a.picked = if a.auto { None } else { Some(id.clone()) };
        }
        id.is_some()
    })?
    .then_some(())
    .ok_or_else(|| alogs_i18n::t("account.token.invalid"))
}

/// The Discord name, once the site has said it.
#[tauri::command(async)]
pub fn account_name(id: String, name: String) -> Result<(), String> {
    let data = crate::data_dir();
    if Accounts::load(&data).sign_ins.get(&id).is_none_or(|s| s.name == name) {
        return Ok(());
    }
    change(|a, _| {
        if let Some(s) = a.sign_ins.get_mut(&id) {
            s.name = name;
        }
    })
}

#[tauri::command(async)]
pub fn account_choose(uid: String, id: String) -> Result<(), String> {
    change(|a, _| if digits(&uid) { a.choose(&uid, &id) })
}

/// The switcher: the pages show this sign-in; what each game account's records go with stays.
#[tauri::command(async)]
pub fn account_switch(id: String) -> Result<(), String> {
    change(|a, _| a.switch_to(&id))
}

#[tauri::command(async)]
pub fn account_auto(on: bool) -> Result<(), String> {
    change(|a, _| a.set_auto(on, playing().as_deref()))
}

/// The player's answer to "did you change your name?" (the meter asks through status.json's character.rename, and reads
/// this): only for the name and game account it asked about.
#[tauri::command(async)]
pub fn character_renamed(uid: String, name: String, yes: bool) -> Result<(), String> {
    let answer = json!({ "uid": uid, "name": name, "yes": yes }).to_string();
    alogs_protocol::settings::write_whole(&crate::data_dir().join("character_rename.json"), &answer).map_err(|e| e.to_string())
}

/// Nothing is sent for this game account.
#[tauri::command(async)]
pub fn account_off(uid: String) -> Result<(), String> {
    change(|a, _| if digits(&uid) { a.turn_off(&uid) })
}

/// Signs one Discord account (or, with none given, every one) out of this PC. Returns their tokens, for the page to end
/// on the site.
#[tauri::command(async)]
pub fn account_sign_out(id: Option<String>) -> Result<Vec<String>, String> {
    change(|a, _| {
        let ids = id.map_or_else(|| a.sign_ins.keys().cloned().collect(), |id| vec![id]);
        ids.iter().filter_map(|id| {
            let token = a.sign_ins.get(id)?.token.clone();
            a.sign_out(id);
            Some(token)
        }).collect()
    })
}

/// Removes a game account from this PC: its saved name, its Aniimo, its choice, what still waited to be sent for it, and its
/// sign-in when no other game account here uses it (its token, to be ended on the site). Its records on the site stay.
#[tauri::command(async)]
pub fn account_forget(uid: String) -> Result<Option<String>, String> {
    if !digits(&uid) || playing().as_deref() == Some(uid.as_str()) {
        return Err(alogs_i18n::t("accounts.forget.playing"));
    }
    change(|a, data| {
        forget_files(data, &uid);
        a.forget(&uid)
    })
}

fn forget_files(data: &Path, uid: &str) {
    crate::my_aniimo::remove(data, uid);
    let mut names = names(data);
    if names.as_object_mut().is_some_and(|n| n.remove(uid).is_some()) {
        let _ = alogs_protocol::settings::write_whole(&data.join("characters.json"), &names.to_string());
    }
    for path in std::fs::read_dir(data.join("logs").join("submit_queue")).into_iter().flatten().flatten().map(|e| e.path()) {
        let item = crate::read_json(&path);
        if [&item["uid"], &item["payload"]["gameUid"]].iter().any(|u| u.as_str() == Some(uid)) {
            let _ = std::fs::remove_file(&path);
        }
    }
    // (the meter may be writing it, or another program holding it: tried for up to 3 s)
    for look in 1..=15 {
        match forget_sent(data, uid) {
            Ok(()) => break,
            Err(e) if look == 15 => eprintln!("the list of sent runs keeps a removed account's: {e}"),
            Err(_) => std::thread::sleep(std::time::Duration::from_millis(200)),
        }
    }
}

/// Takes a game account's runs out of the list of runs the site has taken (the meter's sent_runs.rs), alone with it.
fn forget_sent(data: &Path, uid: &str) -> std::io::Result<()> {
    let sent = data.join("logs").join("sent_runs.json");
    let _mine = alogs_protocol::settings::lock_beside(&sent)?;
    // a damaged one kept aside can't be sorted by account: it goes whole when it names this one
    let aside = data.join("logs").join("sent_runs.bad.json");
    if std::fs::read(&aside).is_ok_and(|b| String::from_utf8_lossy(&b).contains(uid)) {
        std::fs::remove_file(&aside)?;
    }
    let bytes = match std::fs::read(&sent) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        read => read?,
    };
    let mut list: Value = serde_json::from_slice(&bytes).unwrap_or_default();
    if let Some(runs) = list.get_mut("runs").and_then(Value::as_array_mut) {
        let all = runs.len();
        runs.retain(|r| r["gameUid"].as_str() != Some(uid));
        if runs.len() < all {
            alogs_protocol::settings::write_whole(&sent, &list.to_string())?;
        }
    }
    Ok(())
}

/// How the site view tells whose session it may keep: one key per sign-in, and per game account without one. A PC with
/// no sign-in at all keeps one key, so signing in on the site itself lasts as it did.
pub fn site_key() -> (String, bool) {
    let uid = playing();
    let accounts = Accounts::load(&crate::data_dir());
    let shared = accounts.sign_ins.len() > 1 || known_uids(&crate::data_dir()).len() > 1;
    let key = match (accounts.shown(uid.as_deref()), uid.or(accounts.last.clone())) {
        (Some((id, _)), _) => format!("s{id}"),
        (None, Some(uid)) if shared => format!("u{uid}"),
        _ => "none".into(),
    };
    (key, shared)
}

/// Another Discord account is signed in here: the next sign-in starts without the last person's Discord session.
pub fn has_sign_in() -> bool {
    !Accounts::load(&crate::data_dir()).sign_ins.is_empty()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dir(name: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("alogs-accounts-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("logs/submit_queue")).unwrap();
        d
    }

    #[test]
    fn an_install_with_one_game_account_keeps_its_sign_in_and_name() {
        let d = dir("one");
        std::fs::write(d.join("characters.json"), r#"{"111": {"name": "Ann", "verified": true}}"#).unwrap();
        assert!(migrate(&d, "alb_one").unwrap());
        let v = view_of(&d, Some("111"));
        assert_eq!((v["state"].as_str(), v["name"].as_str()), (Some("signed_in"), Some("Ann")));
        assert_eq!(view_of(&d, None)["state"], "signed_in", "the game closed: still shown signed in");
        assert!(!v.to_string().contains("alb_"), "no token in what the page polls");
        assert!(!migrate(&d, "").unwrap(), "done once");
        let _ = std::fs::remove_dir_all(d);
    }

    #[test]
    fn an_install_with_several_keeps_the_sign_in_and_asks_whose_it_is() {
        let d = dir("several");
        std::fs::write(d.join("characters.json"), r#"{"111": {"name": "Ann", "verified": true}, "222": "Ben"}"#).unwrap();
        migrate(&d, "alb_one").unwrap();
        for uid in ["111", "222"] {
            let v = view_of(&d, Some(uid));
            assert_eq!((v["state"].as_str(), v["sign_ins"].as_array().unwrap().len()), (Some("not_chosen"), 1));
        }
        let _ = std::fs::remove_dir_all(d);
    }

    #[test]
    fn removing_one_leaves_the_other_whole() {
        let d = dir("forget");
        std::fs::write(d.join("characters.json"), r#"{"111": {"name": "Ann", "verified": true}, "222": "Ben"}"#).unwrap();
        std::fs::write(d.join("logs/submit_queue/a.json"), r#"{"payload": {"gameUid": "111"}}"#).unwrap();
        std::fs::write(d.join("logs/submit_queue/b.json"), r#"{"uid": "222", "payload": {}}"#).unwrap();
        std::fs::write(d.join("logs/sent_runs.bad.json"), r#"{"runs": [{"gameUid": "222"#).unwrap();
        std::fs::write(d.join("logs/sent_runs.json"), r#"{"v": 1, "runs": [{"gameUid": "111"}, {"gameUid": "222"}]}"#).unwrap();
        forget_files(&d, "222");
        assert!(d.join("logs/submit_queue/a.json").exists() && !d.join("logs/submit_queue/b.json").exists());
        assert!(!d.join("logs/sent_runs.bad.json").exists());
        assert_eq!(crate::read_json(&d.join("logs/sent_runs.json"))["runs"], serde_json::json!([{"gameUid": "111"}]));
        assert_eq!(known_uids(&d), ["111"]);
        let _ = std::fs::remove_dir_all(d);
    }

    /// The meter has the list (its lock) while an account is removed: the run it adds meanwhile stays.
    #[test]
    fn a_run_the_meter_adds_while_an_account_is_removed_stays() {
        let d = dir("forget-lock");
        let sent = d.join("logs/sent_runs.json");
        std::fs::write(&sent, r#"{"v": 1, "runs": [{"gameUid": "222"}]}"#).unwrap();
        let mine = alogs_protocol::settings::lock_beside(&sent).unwrap();
        let d2 = d.clone();
        let app = std::thread::spawn(move || forget_files(&d2, "222"));
        std::thread::sleep(std::time::Duration::from_millis(500));
        assert!(!app.is_finished(), "it waits for its turn");
        std::fs::write(&sent, r#"{"v": 1, "runs": [{"gameUid": "222"}, {"gameUid": "111"}]}"#).unwrap();
        drop(mine);
        app.join().unwrap();
        assert_eq!(crate::read_json(&sent)["runs"], serde_json::json!([{"gameUid": "111"}]));
        let _ = std::fs::remove_dir_all(d);
    }

    #[test]
    fn only_a_fresh_word_says_who_plays() {
        let s = json!({ "time": 100.0, "character": { "uid": "111" } });
        assert_eq!(playing_in(&s, 110.0).as_deref(), Some("111"));
        assert_eq!(playing_in(&s, 200.0), None);
        assert_eq!(playing_in(&json!({ "time": 100.0, "character": { "uid": null } }), 100.0), None);
    }
}
