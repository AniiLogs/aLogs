//! `cargo xtask log-reports ...`: log reports players sent with aLogs' "Send logs" button, for AniiLogs developers
//! (and the AI agents they work with) to diagnose a problem and fix it in a pull request. See docs/log-reports.md.
//! tools/log-reports.mjs until Dec 2026: the same commands, the same lines, the same files.
//!
//!   list [--all] [--beta]   newest first: id, UID, when (UTC), size, app build, the player's note and developers'
//!                           notes (--all: cleared reports too; --beta: only testers' Beta Menu sends, with their
//!                           results or bugs)
//!   get <id> [folder]       download a report and unzip it (default: log-reports/<id> at the top of the repository,
//!                           which git ignores), with the player's screenshots (screenshot-1.png, ...) and, for a
//!                           Beta Menu send, beta.json (the test results or the bugs)
//!   note <id> "<text>"      leave a note: what you found, what you changed, the PR
//!   clear <id> | all        administrators only: delete the logs once the fix is in (the report's line and notes
//!                           stay)
//!
//! Needs a developer's own AniiLogs desktop token (alb_...): the ALOGS_DEV_TOKEN environment variable, or the first
//! line of ~/.aniilogs/dev-token. The account must be an administrator (or the owner); anyone else is turned away.
//! ALOGS_API overrides the API (default https://aniilogs-api.pages.dev/api).
//!
//! Players' logs are private: nothing here prints a report's contents, and `get` writes only where it is told.

use std::io::Read;
use std::path::{Path, PathBuf};

use serde_json::{Map, Value};

use crate::paths::Paths;
use crate::{js, Result};

const USAGE: &str = "usage: cargo xtask log-reports list [--all] [--beta] | get <id> [folder] | note <id> \"<text>\" | clear <id>|all";

fn id_ok(id: &str) -> bool {
    (8..=40).contains(&id.len()) && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}

/// A value as JavaScript prints it inside a line (`${value}`).
fn text(value: Option<&Value>) -> String {
    match value {
        None => "undefined".into(),
        Some(Value::String(s)) => s.clone(),
        Some(Value::Array(items)) => items.iter().map(|v| if v.is_null() { String::new() } else { text(Some(v)) }).collect::<Vec<_>>().join(","),
        Some(Value::Object(_)) => "[object Object]".into(),
        Some(other) => other.to_string(), // null, true, false, numbers
    }
}

/// Whether JavaScript takes a value as true (`value ? ... : ...`).
fn truthy(value: Option<&Value>) -> bool {
    match value {
        None | Some(Value::Null) => false,
        Some(Value::Bool(b)) => *b,
        Some(Value::Number(n)) => n.as_f64().is_some_and(|x| x != 0.0 && !x.is_nan()),
        Some(Value::String(s)) => !s.is_empty(),
        Some(_) => true,
    }
}

/// "2026-12-07 05:50 UTC" for a time in seconds since 1970.
fn when(seconds: Option<&Value>) -> String {
    let Some(t) = seconds.and_then(Value::as_f64) else { return "Invalid Date UTC".into() };
    let minutes = ((t * 1000.0).trunc() / 60000.0).floor() as i64;
    let (days, of_day) = (minutes.div_euclid(1440), minutes.rem_euclid(1440));
    // days since 1970-01-01 to a calendar date (Howard Hinnant's civil_from_days)
    let z = days + 719_468;
    let (era, doe) = (z.div_euclid(146_097), z.rem_euclid(146_097));
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let (day, month) = (doy - (153 * mp + 2) / 5 + 1, if mp < 10 { mp + 3 } else { mp - 9 });
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!("{year:04}-{month:02}-{day:02} {:02}:{:02} UTC", of_day / 60, of_day % 60)
}

/// `(bytes / 1024).toFixed(0)`: whole kilobytes, a half rounded up.
fn kilobytes(bytes: Option<&Value>) -> String {
    match bytes.and_then(Value::as_f64) {
        Some(bytes) => {
            let kb = bytes / 1024.0;
            let whole = kb.floor();
            format!("{}", if kb - whole >= 0.5 { whole + 1.0 } else { whole })
        }
        None => "NaN".into(),
    }
}

fn is_beta(report: &Value) -> bool {
    report.get("kind").and_then(Value::as_str).is_some_and(|kind| kind.starts_with("beta"))
}

/// A Beta Menu send in a few lines: what didn't work and every note, or each bug's title.
fn beta_lines(report: &Value) -> Vec<String> {
    let body = report.get("body");
    if let Some(tests) = body.and_then(|b| b.get("tests")).and_then(Value::as_array) {
        return tests.iter().filter(|t| truthy(t.get("tested")) && (t.get("working") == Some(&Value::Bool(false)) || truthy(t.get("note")))).map(|t| {
            let state = if t.get("working") == Some(&Value::Bool(false)) { "NOT WORKING" } else { "working" };
            let note = if truthy(t.get("note")) { format!(" - \"{}\"", text(t.get("note"))) } else { String::new() };
            format!("{state}: {}{note}", text(t.get("title")))
        }).collect();
    }
    if let Some(bugs) = body.and_then(|b| b.get("bugs")).and_then(Value::as_array) {
        return bugs.iter().enumerate().map(|(i, b)| {
            let part = |key: &str, open: &str, close: &str| if truthy(b.get(key)) { format!("{open}{}{close}", text(b.get(key))) } else { String::new() };
            format!("bug {}: {}{}{}{}", i + 1, text(b.get("title")), part("area", " [", "]"), part("severity", " (", ")"), part("screenshots", ", ", " screenshot(s)"))
        }).collect();
    }
    Vec::new()
}

/// The lines `list` prints for the reports the API gave.
fn list_lines(reports: &[Value], only_beta: bool) -> Vec<String> {
    let reports: Vec<&Value> = reports.iter().filter(|r| !only_beta || is_beta(r)).collect();
    if reports.is_empty() {
        return vec!["No log reports.".into()];
    }
    let mut lines = Vec::new();
    for r in reports {
        let cleared = if truthy(r.get("clearedAt")) { format!("  [cleared {}]", when(r.get("clearedAt"))) } else { String::new() };
        let shots = if truthy(r.get("screenshots")) {
            format!("  {} screenshot{}", text(r.get("screenshots")), if r.get("screenshots").and_then(Value::as_f64) == Some(1.0) { "" } else { "s" })
        } else {
            String::new()
        };
        let build = if truthy(r.get("appVersion")) { text(r.get("appVersion")) } else { "?".into() };
        lines.push(format!("{}  UID {}  {}  {} KB  {build}{shots}{cleared}", text(r.get("id")), text(r.get("gameUid")), when(r.get("createdAt")), kilobytes(r.get("sizeBytes"))));
        if is_beta(r) {
            lines.push(format!("    {}: {}", text(r.get("kind")), if truthy(r.get("summary")) { text(r.get("summary")) } else { String::new() }));
            lines.extend(beta_lines(r).into_iter().map(|line| format!("      {line}")));
        }
        if truthy(r.get("note")) {
            lines.push(format!("    player: \"{}\"", text(r.get("note"))));
        }
        for n in r.get("notes").and_then(Value::as_array).into_iter().flatten() {
            lines.push(format!("    {}, {}: {}", text(n.get("author")), when(n.get("createdAt")), text(n.get("note"))));
        }
    }
    lines
}

/// beta.json for a Beta Menu send: its kind and summary, then its results or bugs, as the script wrote it.
fn beta_json(report: &Value) -> String {
    let mut out = Map::new();
    for key in ["kind", "summary"] {
        if let Some(value) = report.get(key) {
            out.insert(key.into(), value.clone());
        }
    }
    for (key, value) in report.get("body").and_then(Value::as_object).into_iter().flatten() {
        out.insert(key.clone(), value.clone());
    }
    js::stringify_indent_1(&Value::Object(out))
}

/// The API with a developer's token.
struct Api {
    base: String,
    token: String,
}

/// An answer that isn't a yes: the API's own words (not signed in as an administrator, no such report ...), or the
/// API not reached at all.
enum Failure {
    Refused(String),
    NotReached(String),
}

impl Api {
    fn request(&self, method: &str, path: &str, body: Option<&Value>) -> std::result::Result<ureq::Response, ureq::Error> {
        let request = ureq::request(method, &format!("{}{path}", self.base)).set("authorization", &format!("Bearer {}", self.token));
        match body {
            Some(body) => request.set("content-type", "application/json").send_string(&body.to_string()),
            None => request.call(),
        }
    }

    fn call(&self, method: &str, path: &str, body: Option<&Value>) -> std::result::Result<ureq::Response, Failure> {
        self.request(method, path, body).map_err(|error| match error {
            ureq::Error::Status(status, response) => {
                let said = response.status_text().to_string();
                let answer: Value = serde_json::from_reader(response.into_reader()).unwrap_or(Value::Null);
                let error = answer.get("error").filter(|e| truthy(Some(e))).map_or(said, |e| text(Some(e)));
                Failure::Refused(format!("{error} ({status})"))
            }
            other => Failure::NotReached(format!("{} not reached: {other}", self.base)),
        })
    }

    fn json(&self, method: &str, path: &str, body: Option<&Value>) -> std::result::Result<Value, Failure> {
        let response = self.call(method, path, body)?;
        serde_json::from_reader(response.into_reader()).map_err(|e| Failure::NotReached(format!("{}{path}: not JSON ({e})", self.base)))
    }
}

fn bytes(response: ureq::Response) -> std::result::Result<Vec<u8>, Failure> {
    let mut out = Vec::new();
    response.into_reader().read_to_end(&mut out).map_err(|e| Failure::NotReached(format!("the download stopped: {e}")))?;
    Ok(out)
}

fn reports_of(answer: &Value) -> &[Value] {
    answer.get("reports").and_then(Value::as_array).map_or(&[], Vec::as_slice)
}

/// The developer's token: ALOGS_DEV_TOKEN, or the first line of ~/.aniilogs/dev-token.
fn token(file: &Path) -> String {
    let all = std::env::var("ALOGS_DEV_TOKEN").ok().filter(|t| !t.is_empty()).or_else(|| std::fs::read_to_string(file).ok()).unwrap_or_default();
    js::trim(all.split('\n').next().unwrap_or("")).to_string()
}

fn get(api: &Api, id: &str, out: &Path) -> std::result::Result<(), Failure> {
    let wrote = |file: PathBuf, data: &[u8]| std::fs::write(&file, data).map_err(|e| Failure::NotReached(format!("{}: {e}", file.display())));
    std::fs::create_dir_all(out).map_err(|e| Failure::NotReached(format!("{}: {e}", out.display())))?;
    let zip = out.join("report.zip");
    wrote(zip.clone(), &bytes(api.call("GET", &format!("/admin/log-reports/{id}"), None)?)?)?;
    // the player's screenshots, numbered from 1 until there are no more (a Beta Menu bug send has up to 30)
    for n in 1..=30 {
        match api.request("GET", &format!("/admin/log-reports/{id}/screenshots/{n}"), None) {
            Ok(shot) => {
                let ext = match shot.header("content-type") {
                    Some("image/png") => "png",
                    Some("image/jpeg") => "jpg",
                    Some("image/webp") => "webp",
                    _ => "img",
                };
                wrote(out.join(format!("screenshot-{n}.{ext}")), &bytes(shot)?)?;
            }
            Err(ureq::Error::Status(404, _)) => break, // no more
            // not the same as no more: say so, and try the next
            Err(ureq::Error::Status(status, _)) => eprintln!("screenshot {n} not fetched ({status}): get this report again for it"),
            Err(other) => return Err(Failure::NotReached(format!("{} not reached: {other}", api.base))),
        }
    }
    // a Beta Menu send: its results or bugs next to the logs
    let all = api.json("GET", "/admin/log-reports?all=1", None)?;
    if let Some(report) = reports_of(&all).iter().find(|r| r.get("id").and_then(Value::as_str) == Some(id)).filter(|r| is_beta(r)) {
        wrote(out.join("beta.json"), beta_json(report).as_bytes())?;
    }
    let unzipped = std::fs::File::open(&zip).ok().and_then(|file| zip::ZipArchive::new(file).ok()).is_some_and(|mut archive| archive.extract(out).is_ok());
    if unzipped {
        println!("{}", out.display());
    } else {
        println!("{} (unzip it yourself: it could not be unzipped here)", zip.display());
    }
    Ok(())
}

/// The command; the process's exit code.
pub fn run(paths: &Paths, args: &[String]) -> Result<u8> {
    let home = std::env::var_os("USERPROFILE").or_else(|| std::env::var_os("HOME")).map(PathBuf::from).unwrap_or_default();
    let token_file = home.join(".aniilogs").join("dev-token");
    let api = Api {
        base: std::env::var("ALOGS_API").ok().filter(|a| !a.is_empty()).unwrap_or_else(|| "https://aniilogs-api.pages.dev/api".into()).trim_end_matches('/').to_string(),
        token: token(&token_file),
    };
    let (action, arg) = (args.first().map(String::as_str), args.get(1).map_or("", String::as_str));
    if api.token.is_empty() && action.is_some() {
        return Err(format!("No developer token: set ALOGS_DEV_TOKEN or put it in {} (see docs/log-reports.md).", token_file.display()));
    }
    let note = js::trim(&args.iter().skip(2).cloned().collect::<Vec<_>>().join(" ")).to_string();
    let done = match action {
        Some("list") => {
            let flag = |name: &str| args[1..].iter().any(|a| a == name);
            api.json("GET", if flag("--all") { "/admin/log-reports?all=1" } else { "/admin/log-reports" }, None).map(|answer| {
                for line in list_lines(reports_of(&answer), flag("--beta")) {
                    println!("{line}");
                }
            })
        }
        Some("note") if id_ok(arg) && !note.is_empty() => {
            api.call("POST", &format!("/admin/log-reports/{arg}/notes"), Some(&serde_json::json!({ "note": note }))).map(|_| println!("note added"))
        }
        Some("get") if id_ok(arg) => {
            // the folder asked for (from where the command was run), else the repository's own git-ignored log-reports/
            let out = match args.get(2) {
                Some(folder) => std::env::current_dir().unwrap_or_default().join(folder),
                None => paths.root.join("log-reports").join(arg),
            };
            get(&api, arg, &out)
        }
        Some("clear") if arg == "all" || id_ok(arg) => {
            let path = if arg == "all" { "/admin/log-reports".to_string() } else { format!("/admin/log-reports/{arg}") };
            api.json("DELETE", &path, None).map(|answer| println!("cleared {}", text(answer.get("cleared"))))
        }
        _ => {
            println!("{USAGE}");
            return Ok(1);
        }
    };
    match done {
        Ok(()) => Ok(0),
        // the API's answer, as it gave it
        Err(Failure::Refused(why)) | Err(Failure::NotReached(why)) => Err(why),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn times_and_sizes_as_the_script_printed_them() {
        assert_eq!(when(Some(&json!(0))), "1970-01-01 00:00 UTC");
        assert_eq!(when(Some(&json!(1_796_622_631))), "2026-12-07 05:50 UTC"); // 2026-12-07T05:50:31Z
        assert_eq!(when(Some(&json!(1_709_251_199.9))), "2024-02-29 23:59 UTC"); // a leap day's last minute
        assert_eq!(when(Some(&json!(951_782_400))), "2000-02-29 00:00 UTC");
        assert_eq!(when(Some(&json!(4_102_444_800_i64))), "2100-01-01 00:00 UTC");
        // toFixed(0): a half goes up (1536 bytes is 1.5 KB -> "2", 2560 is 2.5 -> "3", where rounding to even gives 2)
        for (bytes, kb) in [(0, "0"), (511, "0"), (512, "1"), (1536, "2"), (2560, "3"), (2559, "2"), (1_048_576, "1024")] {
            assert_eq!(kilobytes(Some(&json!(bytes))), kb, "{bytes} bytes");
        }
        assert_eq!(kilobytes(None), "NaN");
    }

    #[test]
    fn ids() {
        assert!(id_ok("abcDEF12") && id_ok("a_b-c_d-0123456789") && id_ok(&"x".repeat(40)));
        assert!(!id_ok("short") && !id_ok(&"x".repeat(41)) && !id_ok("has space1") && !id_ok("../../etc1") && !id_ok(""));
    }

    /// Made-up reports (no player's data): every kind of line `list` prints.
    #[test]
    fn list_prints_the_scripts_lines() {
        let reports = json!([
            { "id": "rep00001", "gameUid": 100200300, "createdAt": 1_796_622_631, "sizeBytes": 1536, "appVersion": "0.1.39 B9 (RC10)", "screenshots": 1,
              "note": "it froze", "notes": [{ "author": "dev", "createdAt": 1_796_622_691, "note": "Found: x. Changed: y." }] },
            { "id": "rep00002", "gameUid": "100200301", "createdAt": 1_796_622_000, "sizeBytes": 204_800, "screenshots": 3, "clearedAt": 1_796_625_600 },
            { "id": "rep00003", "gameUid": null, "createdAt": 1_796_621_000, "sizeBytes": 0, "appVersion": "0.1.39", "kind": "beta-tests", "summary": "2 of 3 working",
              "body": { "tests": [
                  { "title": "World boss clock", "tested": true, "working": true },
                  { "title": "Gizmo scan", "tested": true, "working": false, "note": "stopped at page 2" },
                  { "title": "Tab out", "tested": true, "working": true, "note": "fine on Windows 11" },
                  { "title": "Not tried", "tested": false, "working": false } ] } },
            { "id": "rep00004", "gameUid": 5, "createdAt": 1_796_620_000, "sizeBytes": 2560, "appVersion": "", "kind": "beta-bugs",
              "body": { "bugs": [{ "title": "Overlay flickers", "area": "DPS Meter", "severity": "minor", "screenshots": 2 }, { "title": "Typo" }] } },
        ]);
        let reports = reports.as_array().unwrap();
        assert_eq!(list_lines(reports, false), [
            "rep00001  UID 100200300  2026-12-07 05:50 UTC  2 KB  0.1.39 B9 (RC10)  1 screenshot",
            "    player: \"it froze\"",
            "    dev, 2026-12-07 05:51 UTC: Found: x. Changed: y.",
            "rep00002  UID 100200301  2026-12-07 05:40 UTC  200 KB  ?  3 screenshots  [cleared 2026-12-07 06:40 UTC]",
            "rep00003  UID null  2026-12-07 05:23 UTC  0 KB  0.1.39",
            "    beta-tests: 2 of 3 working",
            "      NOT WORKING: Gizmo scan - \"stopped at page 2\"",
            "      working: Tab out - \"fine on Windows 11\"",
            "rep00004  UID 5  2026-12-07 05:06 UTC  3 KB  ?",
            "    beta-bugs: ",
            "      bug 1: Overlay flickers [DPS Meter] (minor), 2 screenshot(s)",
            "      bug 2: Typo",
        ]);
        let beta = list_lines(reports, true);
        assert_eq!(beta.len(), 8);
        assert!(beta[0].starts_with("rep00003 ") && beta[4].starts_with("rep00004 "));
        assert_eq!(list_lines(&[], false), ["No log reports."]);
        assert_eq!(list_lines(&reports[..2], true), ["No log reports."]);
    }

    #[test]
    fn beta_json_is_kind_summary_then_the_body() {
        let report = json!({ "id": "rep00003", "kind": "beta-tests", "summary": "1 of 1 working", "body": { "build": "0.1.39", "tests": [{ "title": "A", "tested": true }] } });
        assert_eq!(beta_json(&report), "{\n \"kind\": \"beta-tests\",\n \"summary\": \"1 of 1 working\",\n \"build\": \"0.1.39\",\n \"tests\": [\n  {\n   \"title\": \"A\",\n   \"tested\": true\n  }\n ]\n}");
        // no summary on the report: the key is left out, as JSON.stringify leaves out what isn't there
        assert_eq!(beta_json(&json!({ "kind": "beta-bugs", "body": { "bugs": [] } })), "{\n \"kind\": \"beta-bugs\",\n \"bugs\": []\n}");
    }
}
