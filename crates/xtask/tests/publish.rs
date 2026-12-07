//! `cargo xtask share` and `cargo xtask release` against a stand-in for GitHub (this PC only: made-up releases, a
//! made-up checkout, a made-up login; nothing real is read or published). Each case's requests, printed lines and
//! betas.json must be the ones app/share.mjs and app/release.mjs gave for the same case against the same stand-in on
//! 7 Dec 2026, before they left: tests/data/publish_node.json is what the Node scripts did.

use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Arc, Mutex};

use serde_json::{json, Value};

const REPO: &str = "/repos/AniiLogs/aniilogs.github.io";

/// The cases: (name, what GitHub has, the command's arguments).
const CASES: [(&str, &str, &[&str]); 12] = [
    ("beta, the first of its version", "first", &["share", "--beta"]),
    ("beta, into the one already there", "fold", &["share", "--beta"]),
    ("beta, dry run", "fold", &["share", "--beta", "--dry-run"]),
    ("beta, the feed already has this build", "feed-has-it", &["share", "--beta"]),
    ("beta, the feed can't be read", "feed-down", &["share", "--beta"]),
    ("beta, notes only", "fold", &["share", "--beta", "--notes-only"]),
    ("tester link", "fold", &["share", "--test"]),
    ("tester link, no feed release yet", "bare", &["share", "--test"]),
    ("tester link, dry run", "fold", &["share", "--test", "--dry-run"]),
    ("release", "fold", &["release"]),
    ("release, dry run", "fold", &["release", "--dry-run"]),
    ("release, notes only", "released", &["release", "--notes-only"]),
];

#[derive(Default)]
struct GitHub {
    base: String,
    releases: Vec<Value>,
    /// what a download link gives: by "<asset id>/<name>"
    files: BTreeMap<String, Vec<u8>>,
    /// the beta feed as the app reads it (None: not published yet); "down": GitHub answers 503
    feed: Option<String>,
    next_id: u64,
    /// every request, in order, as a line
    log: Vec<String>,
}

impl GitHub {
    fn asset(&mut self, name: &str, bytes: &[u8]) -> Value {
        self.next_id += 1;
        let id = self.next_id;
        self.files.insert(format!("{id}/{name}"), bytes.to_vec());
        json!({ "id": id, "name": name, "size": bytes.len(), "browser_download_url": format!("{}/download/{id}/{name}", self.base) })
    }
    fn release(&mut self, tag: &str, name: &str, body: &str, prerelease: bool, assets: Vec<Value>) -> Value {
        self.next_id += 1;
        json!({ "id": self.next_id, "tag_name": tag, "name": name, "body": body, "prerelease": prerelease, "html_url": format!("https://github.test/releases/tag/{tag}"), "assets": assets })
    }

    /// What GitHub has before a case.
    fn set(&mut self, world: &str) {
        (self.releases, self.files, self.log, self.next_id) = (Vec::new(), BTreeMap::new(), Vec::new(), 100);
        self.feed = Some(json!({ "version": "0.9.0+rc.5", "notes": "the 0.9.0 notes", "pub_date": "2026-11-01T00:00:00.000Z", "platforms": {} }).to_string());
        let released = self.release("companion-v0.9.0", "aLogs 0.9.0", "the 0.9.0 notes", false, vec![]);
        self.releases.push(released);
        if world == "bare" {
            return; // only the last release: no tester link, no beta, no feed release yet
        }
        let old_installer = self.asset("aLogs-Test-Setup.exe", b"an older test build");
        let tester = self.release("test-build", "aLogs test build (1.0.0 B1)", "Test build for testers.", true, vec![old_installer]);
        let older = self.release("test-0.9.0-rc3", "an older tester upload", "", true, vec![]);
        let feed_file = self.asset("beta.json", self.feed.clone().unwrap().as_bytes());
        let feed_release = self.release("update-feed", "aLogs update feed", "Used by the aLogs app.", true, vec![feed_file]);
        let numbered = self.release("companion-v1.0.0-beta.1", "a numbered beta from before", "", true, vec![]);
        let other = self.release("companion-v0.9.0-beta", "another version's beta", "", true, vec![]);
        self.releases.extend([tester, older, feed_release, numbered, other]);
        if world != "first" {
            let beta_installer = self.asset("AniiLogs-Companion-1.0.0-beta-Setup.exe", b"beta 1's installer");
            let beta = self.release("companion-v1.0.0-beta", "aLogs 1.0.0 B1",
                "Public beta of 1.0.0, updated as it goes (this one: 1.0.0 B1, 2026-12-01). For players with \"Get beta updates\" on; the site's Download button stays on the released version.\n\n### New\n- **One:** first\n- two\n\nThe app isn't code-signed yet.", true, vec![beta_installer]);
            self.releases.push(beta);
            self.feed = Some(json!({ "version": "1.0.0+rc.6", "beta": 1, "notes": "beta 1's notes", "pub_date": "2026-12-01T00:00:00.000Z", "platforms": { "windows-x86_64": { "signature": "c2ln", "url": "https://github.test/b1.exe" } } }).to_string());
            let at = self.releases.iter().position(|r| r["tag_name"] == "update-feed").unwrap();
            let feed_file = self.asset("beta.json", self.feed.clone().unwrap().as_bytes());
            self.releases[at]["assets"] = json!([feed_file]);
        }
        match world {
            "feed-has-it" => self.feed = Some(json!({ "version": "1.0.0+rc.7", "beta": 2 }).to_string()),
            "feed-down" => self.feed = Some("down".into()),
            "released" => {
                let done = self.release("companion-v1.0.0", "aLogs 1.0.0", "the notes as they were", false, vec![]);
                self.releases.push(done);
            }
            _ => {}
        }
    }

    fn answer(&mut self, method: &str, path: &str, body: &[u8]) -> (u16, &'static str, Vec<u8>) {
        let ok = |value: Value| (200, "application/json", value.to_string().into_bytes());
        let none = || (404, "application/json", json!({ "message": "Not Found" }).to_string().into_bytes());
        let json_body: Value = serde_json::from_slice(body).unwrap_or(Value::Null);
        let id_of = |text: &str| text.parse::<u64>().unwrap_or(0);
        if let Some(rest) = path.strip_prefix("/download/") {
            return self.files.get(rest).map_or_else(none, |bytes| (200, "application/octet-stream", bytes.clone()));
        }
        if path == "/feed/beta.json" {
            return match self.feed.as_deref() {
                Some("down") => (503, "text/plain", b"Service Unavailable".to_vec()),
                Some(feed) => (200, "application/json", feed.as_bytes().to_vec()),
                None => none(),
            };
        }
        if let Some(rest) = path.strip_prefix(&format!("/uploads{REPO}/releases/")) {
            let (id, name) = rest.split_once("/assets?name=").unwrap_or((rest, ""));
            let asset = self.asset(name, body);
            if name == "beta.json" && self.releases.iter().any(|r| r["id"] == id_of(id) && r["tag_name"] == "update-feed") {
                self.feed = Some(String::from_utf8_lossy(body).into_owned());
            }
            let Some(release) = self.releases.iter_mut().find(|r| r["id"] == id_of(id)) else { return none() };
            release["assets"].as_array_mut().unwrap().push(asset.clone());
            return (201, "application/json", asset.to_string().into_bytes());
        }
        let Some(rest) = path.strip_prefix(&format!("/api{REPO}/")) else { return none() };
        match (method, rest) {
            ("GET", "releases?per_page=100") => ok(Value::Array(self.releases.clone())),
            ("GET", "releases/latest") => self.releases.iter().rev().find(|r| r["prerelease"] == false).cloned().map_or_else(none, ok),
            ("POST", "releases") => {
                let mut made = self.release(json_body["tag_name"].as_str().unwrap_or(""), "", "", false, vec![]);
                for (key, value) in json_body.as_object().into_iter().flatten().filter(|(key, _)| ["name", "body", "prerelease"].contains(&key.as_str())) {
                    made[key] = value.clone();
                }
                self.releases.push(made.clone());
                (201, "application/json", made.to_string().into_bytes())
            }
            _ => {
                if let Some(tag) = rest.strip_prefix("releases/tags/") {
                    return self.releases.iter().find(|r| r["tag_name"] == tag).cloned().map_or_else(none, ok);
                }
                if let Some(id) = rest.strip_prefix("releases/assets/").filter(|_| method == "DELETE") {
                    for release in &mut self.releases {
                        release["assets"].as_array_mut().unwrap().retain(|asset| asset["id"] != id_of(id));
                    }
                    return (204, "application/json", Vec::new());
                }
                if rest.starts_with("git/refs/tags/") && method == "DELETE" {
                    // (a tag that went with its release already: GitHub says 404 for some, which is fine)
                    return if rest.ends_with("rc3") { none() } else { (204, "application/json", Vec::new()) };
                }
                let Some(at) = rest.strip_prefix("releases/").and_then(|id| self.releases.iter().position(|r| r["id"] == id_of(id))) else { return none() };
                match method {
                    "PATCH" => {
                        for (key, value) in json_body.as_object().into_iter().flatten().filter(|(key, _)| key.as_str() != "make_latest") {
                            self.releases[at][key] = value.clone();
                        }
                        ok(self.releases[at].clone())
                    }
                    "DELETE" => {
                        self.releases.remove(at);
                        (204, "application/json", Vec::new())
                    }
                    _ => none(),
                }
            }
        }
    }
}

/// A request as a line for the log: what was asked, and what was sent with it, without what changes from run to
/// run (today's date, the time of publishing, this stand-in's port).
fn line(base: &str, method: &str, path: &str, content_type: &str, auth: &str, body: &[u8]) -> String {
    let today = today();
    let steady = |text: &str| text.replace(base, "<github>").replace(&today, "<today>");
    let sent = if body.is_empty() {
        String::new()
    } else if content_type.starts_with("application/octet-stream") {
        format!(" <{} bytes>", body.len())
    } else {
        match serde_json::from_slice::<Value>(body) {
            Ok(mut json) => {
                if json.get("pub_date").is_some() {
                    json["pub_date"] = json!("<when>");
                }
                format!(" {}", steady(&json.to_string()))
            }
            Err(_) => format!(" {}", steady(&String::from_utf8_lossy(body))),
        }
    };
    let who = if auth == "Bearer made-up-login" { "" } else if auth.is_empty() { " (no login)" } else { " (ANOTHER LOGIN)" };
    format!("{method} {path}{who}{sent}")
}

/// Today's date (UTC), as the commands write it into a build's notes.
fn today() -> String {
    let days = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs() as i64 / 86_400;
    let z = days + 719_468;
    let (era, doe) = (z.div_euclid(146_097), z.rem_euclid(146_097));
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let (day, month) = (doy - (153 * mp + 2) / 5 + 1, if mp < 10 { mp + 3 } else { mp - 9 });
    format!("{:04}-{month:02}-{day:02}", yoe + era * 400 + i64::from(month <= 2))
}

fn serve(mut stream: TcpStream, github: &Arc<Mutex<GitHub>>) {
    let mut request = Vec::new();
    let mut chunk = [0u8; 65536];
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
    let header = |name: &str| head.lines().skip(1).find_map(|l| l.split_once(':').filter(|(k, _)| k.eq_ignore_ascii_case(name)).map(|(_, v)| v.trim().to_string())).unwrap_or_default();
    let length: usize = header("content-length").parse().unwrap_or(0);
    while request.len() < head_end + length {
        match stream.read(&mut chunk) {
            Ok(n) if n > 0 => request.extend_from_slice(&chunk[..n]),
            _ => break,
        }
    }
    let mut first = head.lines().next().unwrap_or("").split(' ');
    let (method, path) = (first.next().unwrap_or("").to_string(), first.next().unwrap_or("").to_string());
    let body = &request[head_end..];
    let mut github = github.lock().unwrap();
    let (status, kind, bytes) = if let Some(rest) = path.strip_prefix("/control/") {
        // by hand: /control/set?<what GitHub has> and /control/log (stand_in_by_hand)
        match rest.split_once('?') {
            Some(("set", world)) => { github.set(world); (200, "text/plain", b"set".to_vec()) }
            _ => (200, "application/json", serde_json::to_vec_pretty(&github.log).unwrap()),
        }
    } else {
        let entry = line(&github.base.clone(), &method, &path, &header("content-type"), &header("authorization"), body);
        github.log.push(entry);
        github.answer(&method, &path, body)
    };
    let reason = match status { 200 => "OK", 201 => "Created", 204 => "No Content", 404 => "Not Found", _ => "Service Unavailable" };
    let _ = stream.write_all(format!("HTTP/1.1 {status} {reason}\r\ncontent-type: {kind}\r\ncontent-length: {}\r\nconnection: close\r\n\r\n", bytes.len()).as_bytes());
    let _ = stream.write_all(&bytes);
}

fn stand_in(port: u16) -> Arc<Mutex<GitHub>> {
    let listener = TcpListener::bind(("127.0.0.1", port)).expect("a port on this PC");
    let github = Arc::new(Mutex::new(GitHub { base: format!("http://{}", listener.local_addr().unwrap()), ..GitHub::default() }));
    let shared = github.clone();
    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            serve(stream, &shared);
        }
    });
    github
}

fn git(dir: &Path, args: &[&str]) {
    let done = Command::new("git").args(["-c", "user.name=stand-in", "-c", "user.email=stand-in@example.invalid", "-c", "core.autocrlf=false", "-c", "commit.gpgsign=false"])
        .args(args).current_dir(dir).output().expect("git");
    assert!(done.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&done.stderr));
}

/// A made-up checkout: version 1.0.0, built as B2 (RC7), with beta 1 recorded two commits ago.
fn checkout(dir: &Path) {
    let _ = std::fs::remove_dir_all(dir);
    let put = |file: &str, text: &str| {
        let path = dir.join(file);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    };
    put("crates/alogs-app/tauri.conf.json", "{\n  \"version\": \"1.0.0\"\n}\n");
    put("app/CHANGELOG.md", "# notes\n\nHow to write these.\n\n## 1.0.0\n\n### New\n- **One:** first\n  wrapped line\n- two\n\n## 0.9.0\n\n### Fixed\n- older\n");
    put("app/betas.json", "{\n  \"_\": \"a note\",\n  \"0.9.0\": 3,\n  \"rc\": {\n    \"0.9.0\": 5\n  }\n}\n");
    git(dir, &["init", "-q"]);
    git(dir, &["add", "-A"]);
    git(dir, &["commit", "-q", "-m", "before any beta of 1.0.0"]);
    put("app/betas.json", "{\n  \"_\": \"a note\",\n  \"0.9.0\": 3,\n  \"rc\": {\n    \"0.9.0\": 5,\n    \"1.0.0\": 6\n  },\n  \"1.0.0\": 1\n}\n");
    git(dir, &["commit", "-q", "-am", "betas.json: 1.0.0 B1 (RC6) is published"]);
    // since beta 1: one more item, and one reworded
    put("app/CHANGELOG.md", "# notes\n\nHow to write these.\n\n## 1.0.0\n\nAn intro\nover two lines.\n\n### New\n- **One:** first\n  wrapped line\n- two, reworded\n\n### Fixed\n- three\n\n## 0.9.0\n\n### Fixed\n- older\n");
    git(dir, &["commit", "-q", "-am", "more notes"]);
    put("crates/alogs-app/build.json", "{\"version\":\"1.0.0\",\"rc\":7,\"beta\":2}\n");
    put("target/release/bundle/nsis/aLogs_1.0.0_RC7_x64-setup.exe", &"a made-up installer ".repeat(200));
    put("target/release/bundle/nsis/aLogs_1.0.0_RC7_x64-setup.exe.sig", "bWFkZS11cCBzaWduYXR1cmU=\n");
    put("target/release/bundle/nsis/aLogs_1.0.0_RC6_x64-setup.exe", "an older build");
}

/// A made-up Git login, so the real one is never asked for.
fn login(command: &mut Command) {
    command.env("GIT_CONFIG_COUNT", "2").env("GIT_CONFIG_KEY_0", "credential.helper").env("GIT_CONFIG_VALUE_0", "")
        .env("GIT_CONFIG_KEY_1", "credential.helper").env("GIT_CONFIG_VALUE_1", "!f() { echo username=stand-in; echo password=made-up-login; }; f")
        .env("GIT_TERMINAL_PROMPT", "0");
}

/// What a case did: the requests, the lines printed, the exit code and betas.json afterwards.
fn outcome(github: &Arc<Mutex<GitHub>>, dir: &Path, base: &str, out: &std::process::Output) -> Value {
    let today = today();
    let steady = |bytes: &[u8]| String::from_utf8_lossy(bytes).replace("\r\n", "\n").replace(&dir.display().to_string(), "<checkout>").replace(base, "<github>").replace(&today, "<today>");
    json!({
        "requests": github.lock().unwrap().log,
        "printed": steady(&out.stdout),
        "error": steady(&out.stderr).lines().find(|l| !l.trim().is_empty()).unwrap_or("").trim_start_matches("Error: "),
        "ok": out.status.success(),
        "betas.json": std::fs::read_to_string(dir.join("app").join("betas.json")).unwrap().replace("\r\n", "\n"),
    })
}

fn scratch(name: &str) -> PathBuf {
    // the temp folder by its long name, as the commands print paths (GitHub's runners give it as C:\Users\RUNNER~1\...)
    let temp = std::env::temp_dir();
    let long = temp.canonicalize().ok().and_then(|path| path.to_str().map(|text| PathBuf::from(text.trim_start_matches(r"\\?\"))));
    long.unwrap_or(temp).join(format!("alogs-xtask-publish-{name}-{}", std::process::id()))
}

/// Every case, as the Rust commands do it, against what the Node scripts did.
#[test]
fn publishing_does_what_the_node_scripts_did() {
    // the record as the scripts wrote it, but for the one build command a message names: `npm run build:rc` went
    // with app/package.json, and the Rust command says its own name there
    let record = include_str!("data/publish_node.json").replace("npm run build:rc", "cargo xtask build-rc");
    let node: Value = serde_json::from_str(&record).expect("publish_node.json");
    let github = stand_in(0);
    let base = github.lock().unwrap().base.clone();
    let dir = scratch("cases");
    let mut differing = Vec::new();
    for (name, world, args) in CASES {
        checkout(&dir);
        github.lock().unwrap().set(world);
        let mut xtask = Command::new(env!("CARGO_BIN_EXE_xtask"));
        xtask.arg("--root").arg(&dir).args(args).current_dir(&dir)
            .env("ALOGS_GITHUB_API", format!("{base}/api")).env("ALOGS_GITHUB_UPLOADS", format!("{base}/uploads")).env("ALOGS_BETA_FEED", format!("{base}/feed/beta.json"));
        login(&mut xtask);
        let rust = outcome(&github, &dir, &base, &xtask.output().expect("xtask runs"));
        if rust != node[name] {
            differing.push(format!("== {name}\n-- Node did:\n{:#}\n-- Rust does:\n{rust:#}", node[name]));
        }
    }
    let _ = std::fs::remove_dir_all(&dir);
    assert!(differing.is_empty(), "{}", differing.join("\n\n"));
}

/// The stand-in on port 8792 for ten minutes with the made-up checkout in %TEMP%\alogs-xtask-publish-by-hand, to run
/// another publisher against it (how publish_node.json was made, with the Node scripts' fetch pointed here):
/// `cargo test -p xtask --test publish stand_in_by_hand -- --ignored --nocapture`. GET /control/set?<world> sets what
/// GitHub has (and clears the log), GET /control/log gives the requests since.
#[test]
#[ignore]
fn stand_in_by_hand() {
    let github = stand_in(8792);
    println!("{}", github.lock().unwrap().base);
    std::thread::sleep(std::time::Duration::from_secs(600));
}

/// The made-up checkout, written to the folder ALOGS_PUBLISH_CHECKOUT names (for the by-hand run above).
#[test]
#[ignore]
fn checkout_by_hand() {
    checkout(Path::new(&std::env::var("ALOGS_PUBLISH_CHECKOUT").expect("ALOGS_PUBLISH_CHECKOUT")));
}
