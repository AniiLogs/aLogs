//! The player's own Battle Parties and Aniimo as their AniiLogs account has them, fetched once whenever somebody starts to
//! play: the meter puts them to what this PC knows (alogs-meter: from_site.rs), so that a PC that never read them goes on
//! with what another one read. The site keeps both lists for each game account (its UID), and only the sign-in that game
//! account has here gets them.

use crate::site_runs::{self, Fault, Site};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, Instant};

/// The meter's folder for it: `<uid>.json`, the answer, until the meter has taken it; and `<uid>.cleared`, when the player
/// cleared My Collections: nothing from before that comes back.
const FOLDER: &str = "from-site";
/// Nobody signed in for who plays, or the site didn't answer: asked again after so long.
const AGAIN: Duration = Duration::from_secs(30);
/// The same where the site didn't take the sign-in: until the player signs in again.
const SIGNED_OUT: Duration = Duration::from_secs(120);

fn file(data: &Path, uid: &str, end: &str) -> PathBuf {
    data.join(FOLDER).join(format!("{uid}.{end}"))
}

fn list(v: &Value) -> impl Iterator<Item = &Value> {
    v.as_array().into_iter().flatten()
}

/// My Collections was cleared for this game account.
pub fn cleared(data: &Path, uid: &str, now: f64) -> Result<(), String> {
    let _ = std::fs::remove_file(file(data, uid, "json"));
    std::fs::create_dir_all(data.join(FOLDER)).and_then(|()| std::fs::write(file(data, uid, "cleared"), (now as i64).to_string())).map_err(|e| e.to_string())
}

/// The game account is removed from this PC.
pub fn remove(data: &Path, uid: &str) {
    for end in ["json", "cleared"] {
        let _ = std::fs::remove_file(file(data, uid, end));
    }
}

/// Asks the site for both lists of this game account and leaves them for the meter with this number; how many that are. Also left
/// when there are none: the meter sends nothing of its own before it knows.
fn fetch(data: &Path, uid: &str, meter: u64, site: &dyn Site, now: f64) -> Result<(usize, usize), Fault> {
    let ask = |what: &str| match site.ask_site(what, &[], &|| true) {
        // (something else than the site can answer too, a hotel's page for one)
        Ok(text) => serde_json::from_slice::<Value>(&text).map_err(|_| Fault::Away),
        // (a site that has no such thing: nothing to wait for)
        Err(Fault::None) => Ok(Value::Null),
        Err(e) => Err(e),
    };
    let (parties, aniimo) = (ask("characters/battle-parties")?, ask("characters/aniimo")?);
    let since = std::fs::read_to_string(file(data, uid, "cleared")).ok().and_then(|t| t.trim().parse::<i64>().ok()).unwrap_or(0);
    let own = |v: &&Value| v["gameUid"] == uid;
    // (an answer without the names the meter goes by is no use)
    let parties: Vec<&Value> = list(&parties["parties"]).filter(own).filter(|p| p["aniimo"].is_array() && p["updatedAt"].as_i64().unwrap_or(0) > since).collect();
    let sent = parties.iter().filter_map(|p| p["updatedAt"].as_i64()).max();
    let run: Vec<Value> = parties.iter().map(|p| json!({ "name": p["name"], "aniimo": p["aniimo"], "cp": p["cp"] })).collect();
    let aniimo = list(&aniimo["characters"]).find(own);
    let builds: Vec<&Value> = aniimo.into_iter().flat_map(|c| list(&c["aniimo"])).filter(|b| b["aniimo"].is_string() && b["at"].as_i64().unwrap_or(0) > since).collect();
    let said = json!({
        "version": 1, "asked": now, "meter": meter,
        "parties": { "sent": sent, "runs": if run.is_empty() { json!([]) } else { json!([run]) } },
        "aniimo": { "sent": aniimo.map(|c| &c["updatedAt"]), "aniimo": builds },
    });
    std::fs::create_dir_all(data.join(FOLDER)).map_err(|_| Fault::Away)?;
    alogs_protocol::settings::write_whole(&file(data, uid, "json"), &said.to_string()).map_err(|_| Fault::Away)?;
    Ok((parties.len(), builds.len()))
}

/// Who was asked for last and for which meter (each waits for an answer of its own), and when that is to be done again (None:
/// it is done).
type Asked = Option<((String, u64), Option<Instant>)>;
static ASKED: Mutex<Asked> = Mutex::new(None);

fn due(asked: &Asked, playing: (&str, u64), now: Instant) -> bool {
    asked.as_ref().is_none_or(|((uid, meter), again)| (uid.as_str(), *meter) != playing || again.is_some_and(|t| now >= t))
}

/// With every look for the game: who plays now, if anybody does, and the number of the meter that says so.
pub fn tick(playing: Option<(&str, u64)>) {
    let mut asked = ASKED.lock().unwrap_or_else(|e| e.into_inner());
    let Some((uid, meter)) = playing else {
        *asked = None; // (the next one to play is asked for again)
        return;
    };
    if !due(&asked, (uid, meter), Instant::now()) {
        return;
    }
    *asked = Some(((uid.to_string(), meter), None));
    let uid = uid.to_string();
    std::thread::spawn(move || {
        let data = crate::data_dir();
        let settings = crate::read_settings();
        let site = site_runs::of(&uid, &data, &settings).filter(|_| crate::my_aniimo::sends(&data, &settings, &uid));
        let now = crate::plugin_host::now_ms() as f64 / 1000.0;
        match site.map(|site| fetch(&data, &uid, meter, &site, now)) {
            Some(Ok((parties, aniimo))) => crate::app_log(&format!("own lists: {parties} Battle Parties and {aniimo} Aniimo from the site")),
            other => {
                let after = if matches!(other, Some(Err(Fault::SignIn))) { SIGNED_OUT } else { AGAIN };
                if let Some(Err(e)) = other {
                    crate::app_log(&format!("own lists: no answer from the site ({e:?}), asked again"));
                }
                if let Some(a) = ASKED.lock().unwrap_or_else(|e| e.into_inner()).as_mut().filter(|a| a.0 == (uid.clone(), meter)) {
                    a.1 = Some(Instant::now() + after);
                }
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Fake(Result<Value, Fault>, Result<Value, Fault>);
    impl Site for Fake {
        fn ask_site(&self, path: &str, _: &[(&str, &str)], _: &dyn Fn() -> bool) -> Result<Vec<u8>, Fault> {
            let said = match path {
                "characters/battle-parties" => &self.0,
                "characters/aniimo" => &self.1,
                _ => panic!("{path}"),
            };
            said.clone().map(|v| v.to_string().into_bytes())
        }
    }

    const UID: &str = "100200300";

    #[test]
    fn asked_once_for_each_start_and_again_where_nobody_answered() {
        let now = Instant::now();
        let asked = |again: Option<Instant>| Some(((UID.to_string(), 7), again));
        assert!(due(&None, (UID, 7), now) && !due(&asked(None), (UID, 7), now), "once");
        assert!(due(&asked(None), (UID, 8), now) && due(&asked(None), ("999", 7), now), "another meter, another player");
        assert!(!due(&asked(Some(now + AGAIN)), (UID, 7), now) && due(&asked(Some(now)), (UID, 7), now));
    }

    #[test]
    fn only_this_game_accounts_lists_are_left_for_the_meter() {
        let data = std::env::temp_dir().join("alogs-own-lists");
        let _ = std::fs::remove_dir_all(&data);
        let party = |uid: &str, name: &str, at: i64| json!({ "gameUid": uid, "character": "Briar", "name": name, "updatedAt": at, "forms": ["9000101", "", "", ""], "aniimo": ["Nimbi · Basic Form", "", "", ""], "cp": [3000, null, null, null] });
        let build = |at: i64| json!({ "form": "9000101", "aniimo": "Nimbi · Basic Form", "at": at, "level": 70, "cp": 3000 });
        let site = Fake(Ok(json!({ "parties": [party(UID, "Mine", 50), party("999", "Another's", 60)] })),
                        Ok(json!({ "characters": [{ "gameUid": "999", "updatedAt": 60, "aniimo": [build(60)] }, { "gameUid": UID, "updatedAt": 55, "aniimo": [build(40), build(50)] }] })));
        let left = || serde_json::from_str::<Value>(&std::fs::read_to_string(file(&data, UID, "json")).unwrap()).unwrap();
        assert_eq!(fetch(&data, UID, 7, &site, 100.0), Ok((1, 2)));
        let v = left();
        assert_eq!((&v["asked"], &v["parties"]["sent"], &v["parties"]["runs"][0][0]["name"], &v["aniimo"]["sent"]), (&json!(100.0), &json!(50), &json!("Mine"), &json!(55)));
        assert_eq!(v["parties"]["runs"].as_array().unwrap().len(), 1);
        // cleared since: only what was read after that
        cleared(&data, UID, 45.0).unwrap();
        assert!(!file(&data, UID, "json").exists());
        assert_eq!(fetch(&data, UID, 7, &site, 100.0), Ok((1, 1)));
        cleared(&data, UID, 70.0).unwrap();
        assert_eq!((fetch(&data, UID, 7, &site, 100.0), left()["parties"]["runs"].clone()), (Ok((0, 0)), json!([])));
        remove(&data, UID);
        assert!(!file(&data, UID, "json").exists() && !file(&data, UID, "cleared").exists());
        // a site without it, or without the names: the meter needn't wait; one that is busy or away is asked again
        assert_eq!(fetch(&data, UID, 7, &Fake(Err(Fault::None), Err(Fault::None)), 7.0), Ok((0, 0)));
        assert_eq!((left()["asked"].clone(), left()["meter"].clone()), (json!(7.0), json!(7)));
        let plain = Fake(Ok(json!({ "parties": [{ "gameUid": UID, "name": "Mine", "updatedAt": 50, "forms": ["1", "", "", ""], "cp": [] }] })), Ok(json!({ "characters": [{ "gameUid": UID, "updatedAt": 5, "aniimo": [{ "form": "1", "at": 4 }] }] })));
        assert_eq!(fetch(&data, UID, 7, &plain, 8.0), Ok((0, 0)));
        remove(&data, UID);
        for later in [Fault::Busy, Fault::Away, Fault::NotItsOwn, Fault::SignIn] {
            assert_eq!(fetch(&data, UID, 7, &Fake(Ok(json!({})), Err(later)), 9.0), Err(later));
            assert!(!file(&data, UID, "json").exists());
        }
        let _ = std::fs::remove_dir_all(&data);
    }
}
