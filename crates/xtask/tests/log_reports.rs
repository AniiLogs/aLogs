//! `cargo xtask log-reports` against a stand-in for the AniiLogs API (this PC only, made-up reports: no player's
//! data, no real token): every command, what it prints, what it sends and the files it writes. The lines and files
//! expected here are the ones tools/log-reports.mjs gave against the same stand-in on 7 Dec 2026, before it left.

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::{Arc, Mutex};

use serde_json::{json, Value};

const TOKEN: &str = "alb_made_up_token_for_the_stand_in";
const BETA: &str = "rep00003";

fn reports(all: bool) -> Value {
    let mut list = vec![
        json!({ "id": "rep00001", "gameUid": 100200300, "createdAt": 1_796_622_631, "sizeBytes": 1536, "appVersion": "0.1.39 B9 (RC10)", "screenshots": 1,
            "note": "it froze", "notes": [{ "author": "dev", "createdAt": 1_796_622_691, "note": "Found: x. Changed: y." }] }),
        json!({ "id": BETA, "gameUid": null, "createdAt": 1_796_621_000, "sizeBytes": 0, "appVersion": "0.1.39", "kind": "beta-tests", "summary": "2 of 3 working",
            "body": { "build": "0.1.39", "tests": [
                { "title": "World boss clock", "tested": true, "working": true },
                { "title": "Gizmo scan", "tested": true, "working": false, "note": "stopped at page 2" },
                { "title": "Tab out", "tested": true, "working": true, "note": "fine on Windows 11" },
                { "title": "Not tried", "tested": false, "working": false } ] } }),
        json!({ "id": "rep00004", "gameUid": 5, "createdAt": 1_796_620_000, "sizeBytes": 2560, "appVersion": "", "kind": "beta-bugs", "summary": "2 bugs",
            "body": { "bugs": [{ "title": "Overlay flickers", "area": "DPS Meter", "severity": "minor", "screenshots": 2 }, { "title": "Typo" }] } }),
    ];
    if all {
        list.insert(1, json!({ "id": "rep00002", "gameUid": "100200301", "createdAt": 1_796_622_000, "sizeBytes": 204_800, "screenshots": 3, "clearedAt": 1_796_625_600 }));
    }
    json!({ "reports": list })
}

/// A report's zip: two made-up logs, one in a folder.
fn report_zip() -> Vec<u8> {
    let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let options = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
    for (name, text) in [("build.txt", "0.1.39 B9 (RC10)\n"), ("logs/meter.log", "12:00:00 meter: a made-up line\n12:00:01 meter: another\n")] {
        zip.start_file(name, options).unwrap();
        zip.write_all(text.as_bytes()).unwrap();
    }
    zip.finish().unwrap().into_inner()
}

/// What the stand-in was asked: (method, path, body).
type Asked = Arc<Mutex<Vec<(String, String, String)>>>;

fn answer(method: &str, path: &str, token: &str) -> (u16, &'static str, &'static str, Vec<u8>) {
    let json = |status, reason, value: Value| (status, reason, "application/json", value.to_string().into_bytes());
    if token != format!("Bearer {TOKEN}") {
        return json(403, "Forbidden", json!({ "error": "Administrators only." }));
    }
    match (method, path) {
        ("GET", "/api/admin/log-reports") => json(200, "OK", reports(false)),
        ("GET", "/api/admin/log-reports?all=1") => json(200, "OK", reports(true)),
        ("GET", "/api/admin/log-reports/rep00001" | "/api/admin/log-reports/rep00003") => (200, "OK", "application/zip", report_zip()),
        ("GET", "/api/admin/log-reports/rep00001/screenshots/1") => (200, "OK", "image/png", b"made-up png".to_vec()),
        ("GET", "/api/admin/log-reports/rep00001/screenshots/2") => (200, "OK", "image/jpeg", b"made-up jpeg".to_vec()),
        ("GET", "/api/admin/log-reports/rep00001/screenshots/3") => (500, "Internal Server Error", "text/plain", b"oops".to_vec()),
        ("GET", "/api/admin/log-reports/rep00001/screenshots/4") => (200, "OK", "image/webp", b"made-up webp".to_vec()),
        ("GET", "/api/admin/log-reports/rep00001/screenshots/5") => (200, "OK", "image/gif", b"made-up gif".to_vec()),
        ("POST", "/api/admin/log-reports/rep00001/notes") => json(200, "OK", json!({ "ok": true })),
        ("DELETE", "/api/admin/log-reports/rep00001") => json(200, "OK", json!({ "cleared": 1 })),
        ("DELETE", "/api/admin/log-reports") => json(200, "OK", json!({ "cleared": 3 })),
        // a report that isn't there: the API's words; anything else: a plain 404 with no JSON
        ("GET", "/api/admin/log-reports/rep0missing") => json(404, "Not Found", json!({ "error": "No such report." })),
        _ => (404, "Not Found", "text/plain", b"nothing here".to_vec()),
    }
}

fn serve(mut stream: TcpStream, asked: &Asked) {
    let mut request = Vec::new();
    let mut chunk = [0u8; 4096];
    let head_end = loop {
        if let Some(at) = request.windows(4).position(|w| w == b"\r\n\r\n") {
            break at + 4;
        }
        match stream.read(&mut chunk) {
            Ok(n) if n > 0 => request.extend_from_slice(&chunk[..n]),
            _ => return,
        }
    };
    let head = String::from_utf8_lossy(&request[..head_end]).to_string();
    let header = |name: &str| head.lines().skip(1).find_map(|line| line.split_once(':').filter(|(k, _)| k.eq_ignore_ascii_case(name)).map(|(_, v)| v.trim().to_string()));
    let length: usize = header("content-length").and_then(|v| v.parse().ok()).unwrap_or(0);
    while request.len() < head_end + length {
        match stream.read(&mut chunk) {
            Ok(n) if n > 0 => request.extend_from_slice(&chunk[..n]),
            _ => break,
        }
    }
    let mut first = head.lines().next().unwrap_or("").split(' ');
    let (method, path) = (first.next().unwrap_or("").to_string(), first.next().unwrap_or("").to_string());
    let body = String::from_utf8_lossy(&request[head_end..]).to_string();
    let (status, reason, kind, bytes) = answer(&method, &path, &header("authorization").unwrap_or_default());
    asked.lock().unwrap().push((method, path, body));
    let _ = stream.write_all(format!("HTTP/1.1 {status} {reason}\r\ncontent-type: {kind}\r\ncontent-length: {}\r\nconnection: close\r\n\r\n", bytes.len()).as_bytes());
    let _ = stream.write_all(&bytes);
}

/// The stand-in, listening on this PC only; its address as ALOGS_API takes it.
fn stand_in(port: u16) -> (String, Asked) {
    let listener = TcpListener::bind(("127.0.0.1", port)).expect("a port on this PC");
    let api = format!("http://{}/api", listener.local_addr().unwrap());
    let asked: Asked = Arc::default();
    let record = asked.clone();
    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            serve(stream, &record);
        }
    });
    (api, asked)
}

fn xtask(api: &str, token: &str, cwd: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_xtask")).arg("log-reports").args(args).current_dir(cwd)
        .env("ALOGS_API", api).env("ALOGS_DEV_TOKEN", token).output().expect("xtask runs")
}

fn said(output: &Output) -> (String, String, i32) {
    let text = |bytes: &[u8]| String::from_utf8_lossy(bytes).replace("\r\n", "\n");
    (text(&output.stdout), text(&output.stderr), output.status.code().unwrap_or(-1))
}

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("alogs-xtask-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

const LIST: &str = "rep00001  UID 100200300  2026-12-07 05:50 UTC  2 KB  0.1.39 B9 (RC10)  1 screenshot
    player: \"it froze\"
    dev, 2026-12-07 05:51 UTC: Found: x. Changed: y.
rep00003  UID null  2026-12-07 05:23 UTC  0 KB  0.1.39
    beta-tests: 2 of 3 working
      NOT WORKING: Gizmo scan - \"stopped at page 2\"
      working: Tab out - \"fine on Windows 11\"
rep00004  UID 5  2026-12-07 05:06 UTC  3 KB  ?
    beta-bugs: 2 bugs
      bug 1: Overlay flickers [DPS Meter] (minor), 2 screenshot(s)
      bug 2: Typo
";

#[test]
fn list_note_clear_and_refusals() {
    let (api, asked) = stand_in(0);
    let cwd = scratch("list");
    assert_eq!(said(&xtask(&api, TOKEN, &cwd, &["list"])), (LIST.to_string(), String::new(), 0));
    let (all, _, _) = said(&xtask(&api, TOKEN, &cwd, &["list", "--all"]));
    assert!(all.contains("\nrep00002  UID 100200301  2026-12-07 05:40 UTC  200 KB  ?  3 screenshots  [cleared 2026-12-07 06:40 UTC]\n"), "{all}");
    assert_eq!(all.lines().count(), LIST.lines().count() + 1);
    let (beta, _, _) = said(&xtask(&api, TOKEN, &cwd, &["list", "--beta"]));
    assert_eq!(beta, LIST.split_once("rep00003").map(|(_, rest)| format!("rep00003{rest}")).unwrap());

    // a note: every word after the id, as one text
    assert_eq!(said(&xtask(&api, TOKEN, &cwd, &["note", "rep00001", " Found: a.", "Changed: b. "])), ("note added\n".into(), String::new(), 0));
    assert_eq!(asked.lock().unwrap().last().unwrap(), &("POST".to_string(), "/api/admin/log-reports/rep00001/notes".to_string(), r#"{"note":"Found: a. Changed: b."}"#.to_string()));
    assert_eq!(said(&xtask(&api, TOKEN, &cwd, &["clear", "rep00001"])), ("cleared 1\n".into(), String::new(), 0));
    assert_eq!(said(&xtask(&api, TOKEN, &cwd, &["clear", "all"])), ("cleared 3\n".into(), String::new(), 0));
    assert_eq!(asked.lock().unwrap().last().unwrap(), &("DELETE".to_string(), "/api/admin/log-reports".to_string(), String::new()));

    // turned away: the API's own words and its status, exit 1; nothing asked without a usable command
    assert_eq!(said(&xtask(&api, "alb_someone_else", &cwd, &["list"])), (String::new(), "Administrators only. (403)\n".into(), 1));
    assert_eq!(said(&xtask(&api, TOKEN, &cwd, &["get", "rep0missing", "out"])), (String::new(), "No such report. (404)\n".into(), 1));
    assert_eq!(said(&xtask(&api, TOKEN, &cwd, &["note", "rep0notthere", "x"])), (String::new(), "Not Found (404)\n".into(), 1));
    let before = asked.lock().unwrap().len();
    for bad in [&["note", "rep00001"][..], &["note", "short", "text"], &["get", "../../up"], &["clear"], &["nonsense"], &[]] {
        let (out, err, code) = said(&xtask(&api, TOKEN, &cwd, bad));
        assert_eq!((out.as_str(), err.as_str(), code), ("usage: cargo xtask log-reports list [--all] [--beta] | get <id> [folder] | note <id> \"<text>\" | clear <id>|all\n", "", 1), "{bad:?}");
    }
    assert_eq!(asked.lock().unwrap().len(), before, "a command that isn't one asks the API nothing");
    let _ = std::fs::remove_dir_all(&cwd);
}

#[test]
fn get_writes_the_report_its_screenshots_and_a_beta_sends_results() {
    let (api, _) = stand_in(0);
    let cwd = scratch("get");
    // a folder given: from where the command was run
    let (out, err, code) = said(&xtask(&api, TOKEN, &cwd, &["get", "rep00001", "one"]));
    let folder = cwd.join("one");
    assert_eq!((out.trim_end(), code), (folder.to_str().unwrap(), 0), "{err}");
    // screenshot 3 failed (not "no more"): said, and the rest still fetched; an unknown picture type is kept as .img
    assert_eq!(err, "screenshot 3 not fetched (500): get this report again for it\n");
    let mut names: Vec<String> = std::fs::read_dir(&folder).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).collect();
    names.sort();
    assert_eq!(names, ["build.txt", "logs", "report.zip", "screenshot-1.png", "screenshot-2.jpg", "screenshot-4.webp", "screenshot-5.img"]);
    assert_eq!(std::fs::read(folder.join("report.zip")).unwrap(), report_zip());
    assert_eq!(std::fs::read_to_string(folder.join("logs").join("meter.log")).unwrap(), "12:00:00 meter: a made-up line\n12:00:01 meter: another\n");
    assert_eq!(std::fs::read(folder.join("screenshot-2.jpg")).unwrap(), b"made-up jpeg");
    assert!(!folder.join("beta.json").exists(), "not a Beta Menu send");

    // a Beta Menu send: its results beside the logs
    let (_, err, code) = said(&xtask(&api, TOKEN, &cwd, &["get", BETA, "two"]));
    assert_eq!((err.as_str(), code), ("", 0));
    let beta: String = std::fs::read_to_string(cwd.join("two").join("beta.json")).unwrap();
    assert!(beta.starts_with("{\n \"kind\": \"beta-tests\",\n \"summary\": \"2 of 3 working\",\n \"build\": \"0.1.39\",\n \"tests\": [\n  {\n   \"title\": \"World boss clock\",\n"), "{beta}");
    assert!(beta.ends_with("\n ]\n}"), "{beta}");
    assert!(cwd.join("two").join("build.txt").is_file());
    let _ = std::fs::remove_dir_all(&cwd);
}

#[test]
fn no_token_is_said_before_anything_is_asked() {
    let (api, asked) = stand_in(0);
    let cwd = scratch("token");
    // (USERPROFILE and HOME point at the empty folder, so no token file of the PC's own is found)
    let output = Command::new(env!("CARGO_BIN_EXE_xtask")).args(["log-reports", "list"]).current_dir(&cwd)
        .env("ALOGS_API", &api).env_remove("ALOGS_DEV_TOKEN").env("USERPROFILE", &cwd).env("HOME", &cwd).output().unwrap();
    let (out, err, code) = said(&output);
    assert_eq!((out.as_str(), code), ("", 1));
    assert_eq!(err, format!("No developer token: set ALOGS_DEV_TOKEN or put it in {} (see docs/log-reports.md).\n", cwd.join(".aniilogs").join("dev-token").display()));
    assert!(asked.lock().unwrap().is_empty());
    // the first line of the token file is the token
    std::fs::create_dir_all(cwd.join(".aniilogs")).unwrap();
    std::fs::write(cwd.join(".aniilogs").join("dev-token"), format!("  {TOKEN} \r\nsecond line\r\n")).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_xtask")).args(["log-reports", "clear", "rep00001"]).current_dir(&cwd)
        .env("ALOGS_API", &api).env_remove("ALOGS_DEV_TOKEN").env("USERPROFILE", &cwd).env("HOME", &cwd).output().unwrap();
    assert_eq!(said(&output), ("cleared 1\n".into(), String::new(), 0));
    let _ = std::fs::remove_dir_all(&cwd);
}

/// The stand-in on port 8791 for two minutes, to try another client against it by hand (how the Node script's lines
/// and files were compared with these): `cargo test -p xtask --test log_reports stand_in_by_hand -- --ignored`,
/// then ALOGS_API=http://127.0.0.1:8791/api and ALOGS_DEV_TOKEN as TOKEN above.
#[test]
#[ignore]
fn stand_in_by_hand() {
    let (api, _) = stand_in(8791);
    println!("{api}");
    std::thread::sleep(std::time::Duration::from_secs(120));
}
