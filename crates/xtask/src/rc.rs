//! Which RC number a build gets (app/rc-number.mjs until Dec 2026). Two PCs build and publish betas, and the app's
//! updater installs a build of the same version only when its RC is higher than the installed one's
//! (crates/alogs-app/src/update.rs), so the number can't come from one PC's counter alone: a build is one past the
//! highest of
//!   - this PC's own counters (Paths::last_rc: the Rust build's and the B16 app's),
//!   - the RC recorded in the repository for the last published beta (betas.json "rc", written by publishing a beta),
//!   - the RC the beta feed announces now (beta.json on the update-feed release), when it can be reached.
//! The feed's number only counts for the same version (a feed still on an older version says nothing about this one).
//!
//! `cargo xtask rc-number` prints the number the next build would get, and from what; it changes nothing.

use std::sync::LazyLock;
use std::time::Duration;

use regex::Regex;
use serde_json::Value;

use crate::paths::Paths;
use crate::Result;

/// The beta feed the app reads ("Get beta updates"), the same one update.rs checks.
pub const BETA_FEED: &str = "https://github.com/AniiLogs/aniilogs.github.io/releases/download/update-feed/beta.json";

/// The RC a feed's JSON announces for `version` ("0.1.37+rc.25" -> 25), None for another version or none.
pub fn feed_rc(json: &Value, version: &str) -> Option<u64> {
    static ANNOUNCED: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^([0-9]+\.[0-9]+\.[0-9]+)(?:\+rc\.([0-9]+))?$").unwrap());
    let found = ANNOUNCED.captures(json.get("version")?.as_str()?)?;
    (&found[1] == version).then(|| found.get(2).map_or(Some(0), |rc| rc.as_str().parse().ok())).flatten()
}

/// The RC betas.json records as last published for `version` (0 when none is recorded).
pub fn recorded_rc(betas: &Value, version: &str) -> u64 {
    match betas.get("rc").and_then(|rc| rc.get(version)) {
        Some(Value::String(text)) => crate::js::trim(text).parse().unwrap_or(0),
        Some(number) => number.as_u64().unwrap_or(0),
        None => 0,
    }
}

/// The next build's RC: one past the highest known one (the feed's left out when it couldn't be read: None).
pub fn next_rc(local: u64, recorded: u64, feed: Option<u64>) -> u64 {
    local.max(recorded).max(feed.unwrap_or(0)) + 1
}

/// What the beta feed says about a version.
#[derive(Debug, Default, PartialEq)]
pub struct Announced {
    /// its RC for this version (None: no feed yet, another version, or not read)
    pub rc: Option<u64>,
    /// the version it announces, as written ("0.1.37+rc.25")
    pub announced: Option<String>,
    /// why it couldn't be read (no network, GitHub down, not JSON)
    pub error: Option<String>,
}

/// What the beta feed announces for `version`. `fetch` gets the feed: Ok with the HTTP status and the body, or Err
/// with why it couldn't be reached.
pub fn announced_rc(version: &str, fetch: impl FnOnce() -> std::result::Result<(u16, String), String>) -> Announced {
    match fetch() {
        Err(error) => Announced { error: Some(error), ..Announced::default() },
        Ok((404, _)) => Announced::default(), // no beta feed published yet
        Ok((status, _)) if !(200..300).contains(&status) => Announced { error: Some(format!("HTTP {status}")), ..Announced::default() },
        Ok((_, body)) => match serde_json::from_str::<Value>(&body) {
            Ok(json) => Announced { rc: feed_rc(&json, version), announced: json.get("version").and_then(Value::as_str).map(str::to_string), error: None },
            Err(error) => Announced { error: Some(format!("the feed isn't JSON ({error})")), ..Announced::default() },
        },
    }
}

/// The feed at `url`, read over the network: 10 seconds at most, and not from a cache.
pub fn fetch_feed(url: &str) -> std::result::Result<(u16, String), String> {
    match ureq::get(url).set("cache-control", "no-cache").timeout(Duration::from_secs(10)).call() {
        Ok(response) => {
            let status = response.status();
            response.into_string().map(|body| (status, body)).map_err(|e| e.to_string())
        }
        Err(ureq::Error::Status(status, _)) => Ok((status, String::new())),
        Err(error) => Err(error.to_string()),
    }
}

/// The next build's RC and the line that says where it comes from (the first thing a build prints).
pub struct Next {
    #[cfg_attr(not(test), allow(dead_code))] // the build takes it once it is a command here too (tauri-build.mjs still builds)
    pub rc: u64,
    pub line: String,
    /// set when the beta feed couldn't be read: the number then comes from this PC and betas.json only
    pub feed_error: Option<String>,
}

pub fn next(paths: &Paths, version: &str, betas: &Value, feed: &Announced) -> Next {
    let local = paths.last_rc(version);
    let recorded = recorded_rc(betas, version);
    let rc = next_rc(local, recorded, feed.rc);
    let said = match (&feed.error, feed.rc) {
        (Some(_), _) => "not read".to_string(),
        (None, None) => format!("nothing for {version}"),
        (None, Some(rc)) => format!("RC{rc}"),
    };
    Next {
        rc,
        line: format!("RC{rc}: one past this PC's last build (RC{local}), betas.json (RC{recorded}) and the beta feed ({said})"),
        feed_error: feed.error.clone(),
    }
}

/// `cargo xtask rc-number`: the RC the next build of this version would get. Reads only.
pub fn run(paths: &Paths) -> Result<()> {
    let version = paths.version()?;
    let betas: Value = crate::read_json(&paths.app_dir().join("betas.json"))?;
    let feed = announced_rc(&version, || fetch_feed(BETA_FEED));
    let next = next(paths, &version, &betas, &feed);
    if let Some(error) = &next.feed_error {
        eprintln!("beta feed not reachable ({error}): the RC comes from this PC's counters and betas.json only");
    }
    println!("{}", next.line);
    Ok(())
}

/// app/rc-number.test.mjs, test for test.
#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn feed_of(json: Value, status: u16) -> impl FnOnce() -> std::result::Result<(u16, String), String> {
        move || Ok((status, json.to_string()))
    }
    fn offline() -> std::result::Result<(u16, String), String> {
        Err("getaddrinfo ENOTFOUND github.com".into())
    }

    #[test]
    fn local_24_recorded_25_feed_25_gives_26() {
        assert_eq!(next_rc(24, 25, Some(25)), 26);
    }

    #[test]
    fn feed_unreachable_still_gives_26_from_the_recorded_number() {
        let feed = announced_rc("0.1.37", offline);
        assert_eq!(feed.rc, None);
        assert!(feed.error.as_deref().unwrap().contains("ENOTFOUND"));
        assert_eq!(next_rc(24, 25, feed.rc), 26);
    }

    #[test]
    fn the_highest_of_the_three_wins_whichever_it_is() {
        assert_eq!(next_rc(30, 25, Some(25)), 31);
        assert_eq!(next_rc(24, 25, Some(40)), 41);
        assert_eq!(next_rc(0, 0, None), 1);
    }

    #[test]
    fn the_feeds_rc_counts_only_for_the_same_version() {
        assert_eq!(feed_rc(&json!({ "version": "0.1.37+rc.25" }), "0.1.37"), Some(25));
        assert_eq!(feed_rc(&json!({ "version": "0.1.36+rc.33" }), "0.1.37"), None);
        assert_eq!(feed_rc(&json!({ "version": "0.1.37" }), "0.1.37"), Some(0));
        assert_eq!(feed_rc(&json!({}), "0.1.37"), None);
        assert_eq!(feed_rc(&Value::Null, "0.1.37"), None);
        assert_eq!(announced_rc("0.1.37", feed_of(json!({ "version": "0.1.37+rc.25", "beta": 18 }), 200)).rc, Some(25));
        let other = announced_rc("0.1.38", feed_of(json!({ "version": "0.1.37+rc.25" }), 200));
        assert_eq!((other.rc, other.announced.as_deref(), other.error), (None, Some("0.1.37+rc.25"), None));
    }

    #[test]
    fn no_feed_yet_404_is_no_number_not_an_error_other_failures_are_errors() {
        assert_eq!(announced_rc("0.1.37", feed_of(Value::Null, 404)), Announced::default());
        let down = announced_rc("0.1.37", feed_of(Value::Null, 503));
        assert_eq!(down.rc, None);
        assert_eq!(down.error.as_deref(), Some("HTTP 503"));
        // (not in the Node tests) a page that isn't JSON is an error too, not "nothing for this version"
        let page = announced_rc("0.1.37", || Ok((200, "<html>".into())));
        assert!(page.rc.is_none() && page.error.is_some());
    }

    #[test]
    fn betas_jsons_recorded_rc() {
        assert_eq!(recorded_rc(&json!({ "0.1.37": 18, "rc": { "0.1.37": 25 } }), "0.1.37"), 25);
        assert_eq!(recorded_rc(&json!({ "0.1.37": 18 }), "0.1.37"), 0);
        assert_eq!(recorded_rc(&json!({ "rc": { "0.1.36": 33 } }), "0.1.37"), 0);
    }

    /// The line a build starts with, in each of the feed's three states.
    #[test]
    fn the_line_says_where_the_number_comes_from() {
        let nowhere = Paths::at(std::env::temp_dir().join("alogs-xtask-no-such-checkout")); // no counters: RC0
        let betas = json!({ "rc": { "0.1.39": 10 } });
        let read = next(&nowhere, "0.1.39", &betas, &Announced { rc: Some(12), announced: Some("0.1.39+rc.12".into()), error: None });
        assert_eq!((read.rc, read.line.as_str()), (13, "RC13: one past this PC's last build (RC0), betas.json (RC10) and the beta feed (RC12)"));
        let other = next(&nowhere, "0.1.39", &betas, &Announced { rc: None, announced: Some("0.1.38+rc.3".into()), error: None });
        assert_eq!((other.rc, other.line.as_str()), (11, "RC11: one past this PC's last build (RC0), betas.json (RC10) and the beta feed (nothing for 0.1.39)"));
        let down = next(&nowhere, "0.1.39", &betas, &Announced { error: Some("HTTP 503".into()), ..Announced::default() });
        assert_eq!((down.rc, down.line.as_str()), (11, "RC11: one past this PC's last build (RC0), betas.json (RC10) and the beta feed (not read)"));
        assert_eq!(down.feed_error.as_deref(), Some("HTTP 503"));
    }
}
