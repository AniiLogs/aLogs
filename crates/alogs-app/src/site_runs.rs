//! The runs a player's own AniiLogs account has, asked of the site for one game account with that account's own sign-in
//! (docs/accounts.md: never another's). It only ever asks: every request is a GET, and holds the game account's UID, the
//! answer's own cursor or a run's id from such an answer, and the sign-in. What the answers are for isn't known here.
//!
//! What the site says it has is also put into the list of runs that open there (`logs/sent_runs.json`, which the meter
//! writes as it sends).

use alogs_protocol::accounts::Accounts;
use serde_json::{json, Value};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::time::Duration;

const API: &str = "https://aniilogs.app/api";
/// Where the settings point unless somebody changed that: the same site by its older name.
const AS_DELIVERED: &str = "https://aniilogs-api.pages.dev/api";
/// 200 runs are some 500 KB, and a picture is at most about 500 KB.
const MOST: u64 = 16 << 20;
/// No account has this many pages: something answers in a circle.
const PAGES: usize = 500;
/// How many runs the list of those that open on the site holds (the meter's sent_runs.rs).
const REMEMBERED: usize = 2000;

/// Why there is no answer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fault {
    /// The site doesn't take the sign-in (any more).
    SignIn,
    /// There is no such thing on the site.
    None,
    /// Too much at once, or the site is having trouble: later it may work.
    Busy,
    /// It can't be reached, or what answers isn't it.
    Away,
    /// The game account has another sign-in now, or none: it wasn't asked.
    NotItsOwn,
}

/// The site; the tests' stands in for it.
pub trait Site: Send + Sync {
    fn ask_site(&self, path: &str, query: &[(&str, &str)], go: &dyn Fn() -> bool) -> Result<Vec<u8>, Fault>;
}

pub struct Api {
    agent: ureq::Agent,
    url: String,
    token: String,
    /// Whose sign-in it is, to look again before every request.
    uid: String,
    data: PathBuf,
}

/// The site with this game account's own sign-in. None: it has none, or nothing is to be sent for it.
pub fn of(uid: &str, data: &Path, settings: &Value) -> Option<Api> {
    let (_, sign_in) = Accounts::load(data).sign_in_of(uid).map(|(id, s)| (id.to_string(), s.clone()))?;
    let own = settings["leaderboard"]["api_url"].as_str().map(|u| u.trim().trim_end_matches('/')).filter(|u| u.starts_with("https://") && *u != AS_DELIVERED);
    // (connections are used again; a sign-in never goes along to another address)
    let agent = ureq::AgentBuilder::new().timeout_connect(Duration::from_secs(10)).max_idle_connections_per_host(4).redirect_auth_headers(ureq::RedirectAuthHeaders::Never).build();
    Some(Api { agent, url: own.unwrap_or(API).to_string(), token: sign_in.token, uid: uid.to_string(), data: data.to_path_buf() })
}

/// The game accounts with a sign-in of their own.
pub fn signed_in(data: &Path) -> Vec<String> {
    let accounts = Accounts::load(data);
    accounts.characters.keys().filter(|uid| accounts.sign_in_of(uid).is_some()).cloned().collect()
}

impl Site for Api {
    fn ask_site(&self, path: &str, query: &[(&str, &str)], go: &dyn Fn() -> bool) -> Result<Vec<u8>, Fault> {
        // (signed out, switched off or given another sign-in meanwhile: this one is never sent again)
        let accounts = Accounts::read(&self.data).ok_or(Fault::Away)?;
        if accounts.sign_in_of(&self.uid).is_none_or(|(_, s)| s.token != self.token) {
            return Err(Fault::NotItsOwn);
        }
        // (for the whole answer: a picture may take its time on a slow line. ureq has no other limit that also holds for a
        // connection used again)
        let most = Duration::from_secs(if path.starts_with("submissions/") { 120 } else { 30 });
        let mut request = self.agent.get(&format!("{}/leaderboard/{path}", self.url)).set("authorization", &format!("Bearer {}", self.token)).set("user-agent", concat!("aLogs/", env!("CARGO_PKG_VERSION"))).timeout(most);
        for (k, v) in query {
            request = request.query(k, v);
        }
        match request.call() {
            Ok(answer) => {
                let (mut bytes, mut piece, mut from) = (vec![], vec![0; 1 << 15], answer.into_reader().take(MOST + 1));
                loop {
                    match from.read(&mut piece).map_err(|_| Fault::Away)? {
                        0 => break,
                        _ if !go() => return Err(Fault::Away),
                        n => bytes.extend_from_slice(&piece[..n]),
                    }
                }
                if bytes.len() as u64 > MOST { Err(Fault::None) } else { Ok(bytes) }
            }
            Err(ureq::Error::Status(code, _)) => Err(match code {
                401 => Fault::SignIn,
                400 | 404 | 410 => Fault::None,
                429 | 500.. => Fault::Busy,
                _ => Fault::Away,
            }),
            Err(_) => Err(Fault::Away),
        }
    }
}

/// Plain letters, digits and `-_` only: nothing else goes into an address.
fn plain(id: &str) -> bool {
    !id.is_empty() && id.len() <= 100 && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}

/// Every run the site has of this game account, newest first, as it says them. `go` is asked before each page.
pub fn all(site: &dyn Site, uid: &str, go: &dyn Fn() -> bool) -> Result<Vec<Value>, Fault> {
    let mut out: Vec<Value> = vec![];
    let mut before: Option<String> = None;
    for _ in 0..PAGES {
        if !go() {
            return Err(Fault::Away);
        }
        let mut query = vec![("uid", uid)];
        query.extend(before.as_deref().map(|b| ("before", b)));
        let page: Value = serde_json::from_slice(&site.ask_site("characters/runs", &query, go)?).map_err(|_| Fault::Away)?;
        let runs = page["runs"].as_array().ok_or(Fault::Away)?; // (not the site: a sign-in page of some hotel's network)
        out.extend(runs.iter().filter(|r| r["id"].as_str().is_some_and(plain)).cloned());
        let next = page["next"].as_str().filter(|n| !n.is_empty()).map(str::to_string);
        if next.is_none() || next == before || runs.is_empty() {
            return Ok(out);
        }
        before = next;
    }
    Ok(out)
}

/// A run's picture: its result, or Battle Data (`battle`).
pub fn picture(site: &dyn Site, id: &str, battle: bool, go: &dyn Fn() -> bool) -> Result<Vec<u8>, Fault> {
    if !plain(id) {
        return Err(Fault::None);
    }
    site.ask_site(&format!("submissions/{id}/evidence"), if battle { &[("shot", "battle")] } else { &[] }, go)
}

/// Puts these runs of the site into the list of those that open there: each once, by when they were, the newest last.
pub fn note(data: &Path, uid: &str, runs: &[Value]) -> std::io::Result<()> {
    let file = data.join("logs").join("sent_runs.json");
    std::fs::create_dir_all(data.join("logs"))?;
    let _mine = alogs_protocol::settings::lock_beside(&file)?;
    let mut list: Vec<Value> = match std::fs::read(&file) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => vec![],
        // (a list that can't be understood is the meter's to put aside)
        read => serde_json::from_slice::<Value>(&read?)?["runs"].as_array().cloned().ok_or(std::io::ErrorKind::InvalidData)?,
    };
    let key = |r: &Value| (r["kind"].as_str().map(str::to_string), r["clientRunId"].as_str().map(str::to_string), r["gameUid"].as_str().map(str::to_string));
    let mut known: std::collections::HashMap<_, usize> = list.iter().enumerate().map(|(n, r)| (key(r), n)).collect();
    let before = list.clone();
    for r in runs.iter().filter(|r| r["clientRunId"].is_string() && matches!(r["kind"].as_str(), Some("interlink_run" | "sim_run"))) {
        let mut new = json!({ "kind": r["kind"], "clientRunId": r["clientRunId"], "gameUid": uid, "at": r["at"], "link": r["link"] });
        if r["kind"] == "sim_run" && r["timeS"].is_number() {
            new["timeS"] = r["timeS"].clone(); // (which win it is: they can be minutes apart)
        }
        match known.get(&key(&new)) {
            Some(&n) if list[n]["link"].is_null() => list[n]["link"] = new["link"].clone(),
            Some(_) => {}
            None => {
                known.insert(key(&new), list.len());
                list.push(new);
            }
        }
    }
    if list == before {
        return Ok(());
    }
    list.sort_by(|a, b| a["at"].as_f64().unwrap_or(0.0).total_cmp(&b["at"].as_f64().unwrap_or(0.0)));
    let over = list.len().saturating_sub(REMEMBERED);
    list.drain(..over);
    alogs_protocol::settings::write_whole(&file, &json!({ "v": 1, "runs": list }).to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    struct Pages(Vec<Value>, Mutex<Vec<String>>);
    impl Site for Pages {
        fn ask_site(&self, path: &str, query: &[(&str, &str)], _: &dyn Fn() -> bool) -> Result<Vec<u8>, Fault> {
            self.1.lock().unwrap().push(format!("{path} {query:?}"));
            let n = query.iter().find(|(k, _)| *k == "before").map_or(0, |(_, v)| v.trim_start_matches('p').parse().unwrap());
            self.0.get(n).map(|v| v.to_string().into_bytes()).ok_or(Fault::None)
        }
    }

    #[test]
    fn every_page_is_asked_for_once() {
        let site = Pages(vec![json!({ "runs": [{ "id": "a" }, { "id": "../b" }, {}], "next": "p1" }), json!({ "runs": [{ "id": "c" }], "next": null })], Mutex::default());
        assert_eq!(all(&site, "100", &|| true).unwrap(), [json!({ "id": "a" }), json!({ "id": "c" })]);
        assert_eq!(*site.1.lock().unwrap(), [r#"characters/runs [("uid", "100")]"#, r#"characters/runs [("uid", "100"), ("before", "p1")]"#]);
        let circle = Pages(vec![json!({ "runs": [], "next": "p1" }), json!({ "runs": [], "next": "p1" })], Mutex::default());
        assert_eq!(all(&circle, "100", &|| true).unwrap().len(), 0);
        assert_eq!(all(&Pages(vec![json!({ "hello": 1 })], Mutex::default()), "100", &|| true), Err(Fault::Away));
        assert_eq!(all(&site, "100", &|| false), Err(Fault::Away));
        assert_eq!(picture(&circle, "a/../b", false, &|| true), Err(Fault::None));
        let _ = picture(&circle, "a-1", true, &|| true);
        assert_eq!(circle.1.lock().unwrap().last().unwrap(), r#"submissions/a-1/evidence [("shot", "battle")]"#);
    }

    #[test]
    fn each_run_opens_on_the_site_once() {
        let d = std::env::temp_dir().join(format!("alogs-site-runs-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let run = |id: &str, at: i64| json!({ "id": "x", "kind": "interlink_run", "clientRunId": id, "at": at, "link": format!("https://aniilogs.app/{id}"), "players": [1] });
        let list = || serde_json::from_slice::<Value>(&std::fs::read(d.join("logs/sent_runs.json")).unwrap()).unwrap();
        note(&d, "100", &[run("b", 20), run("a", 10), json!({ "kind": "eggheist_match", "clientRunId": "e" })]).unwrap();
        assert_eq!(list(), json!({ "v": 1, "runs": [
            { "kind": "interlink_run", "clientRunId": "a", "gameUid": "100", "at": 10, "link": "https://aniilogs.app/a" },
            { "kind": "interlink_run", "clientRunId": "b", "gameUid": "100", "at": 20, "link": "https://aniilogs.app/b" }] }));
        note(&d, "100", &[run("b", 20), run("a", 10), run("c", 15)]).unwrap();
        note(&d, "200", &[run("a", 10)]).unwrap();
        assert_eq!(list()["runs"].as_array().unwrap().iter().map(|r| r["clientRunId"].as_str().unwrap()).collect::<String>(), "aacb");
        note(&d, "100", &(0..2100).map(|n| run(&format!("m{n}"), 100 + n)).collect::<Vec<_>>()).unwrap();
        assert_eq!((list()["runs"].as_array().unwrap().len(), list()["runs"][1999]["clientRunId"].clone()), (REMEMBERED, json!("m2099")));
        // one that can't be read is left alone
        std::fs::write(d.join("logs/sent_runs.json"), "{").unwrap();
        assert!(note(&d, "100", &[run("a", 1)]).is_err());
        assert_eq!(std::fs::read(d.join("logs/sent_runs.json")).unwrap(), b"{");
        let _ = std::fs::remove_dir_all(d);
    }

    #[test]
    fn only_a_game_accounts_own_sign_in_is_used() {
        let d = std::env::temp_dir().join(format!("alogs-site-who-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        std::fs::write(d.join("accounts.json"), json!({ "sign_ins": { "1": { "token": "alb_one" }, "2": { "token": "alb_two" } },
            "characters": { "100": { "sign_in": "1" }, "200": { "sign_in": "2" }, "300": { "sign_in": "1", "off": true }, "400": {} }, "spare": "1" }).to_string()).unwrap();
        assert_eq!(signed_in(&d), ["100", "200"]);
        let of = |uid: &str, s: Value| super::of(uid, &d, &s).map(|a| (a.token, a.url));
        assert_eq!(of("200", json!({})), Some(("alb_two".into(), API.into())));
        assert_eq!(of("100", json!({ "leaderboard": { "api_url": AS_DELIVERED } })), Some(("alb_one".into(), API.into())));
        assert_eq!(of("100", json!({ "leaderboard": { "api_url": "https://mine.example/api/" } })).unwrap().1, "https://mine.example/api");
        // switched off, signed out or with another sign-in since: it is never sent again (nothing is asked, so no network)
        let kept = super::of("200", &d, &json!({ "leaderboard": { "api_url": "https://mine.example/api" } })).unwrap();
        for now in [json!({ "sign_in": "2", "off": true }), json!({}), json!({ "sign_in": "1" })] {
            std::fs::write(d.join("accounts.json"), json!({ "sign_ins": { "1": { "token": "alb_one" }, "2": { "token": "alb_two" } }, "characters": { "200": now } }).to_string()).unwrap();
            assert_eq!(kept.ask_site("characters/runs", &[], &|| true), Err(Fault::NotItsOwn));
        }
        assert!(of("300", json!({})).is_none() && of("400", json!({})).is_none() && of("500", json!({})).is_none());
        let _ = std::fs::remove_dir_all(d);
    }
}
