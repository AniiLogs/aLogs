//! The update feeds the app reads (crates/alogs-app/src/update.rs), the notes that go with a build, and the GitHub
//! calls publishing makes. app/update-feed.mjs until Dec 2026.
//!
//! A feed is Tauri updater JSON with this build's version as "<version>+rc.<n>", its signature (the .sig the build
//! makes next to the installer) and the download URL.
//!   releases: latest.json on the release itself (reached through releases/latest/download/latest.json)
//!   betas:    beta.json on the fixed "update-feed" pre-release; a release points it at itself too, so testers move on

use std::path::Path;
use std::process::{Command, Stdio};

use regex::Regex;
use serde_json::{json, Value};

use crate::paths::Paths;
use crate::{js, Result};

/// Where betas and releases are published.
pub const REPO: &str = "AniiLogs/aniilogs.github.io";
pub const FEED_TAG: &str = "update-feed";
/// What every published build's notes end with.
pub const NOT_SIGNED: &str = "The app isn't code-signed yet, so Windows may say it protected your PC: choose **More info**, then **Run anyway**.";

/// A version's notes from CHANGELOG.md ("## <version>" up to the next "## "), each paragraph and list item on one
/// line; empty when the changelog has no section for it.
pub fn changelog_notes(version: &str, changelog: &str) -> String {
    let changelog = changelog.replace("\r\n", "\n");
    let heading = Regex::new(&format!(r"(?m)^## {}[{}]*$", regex::escape(version), js::SPACE_CLASS)).unwrap();
    let Some(start) = heading.find(&changelog) else { return String::new() };
    // from the line after the heading to the next version's heading
    let rest = changelog[start.start()..].split_once('\n').map_or("", |(_, rest)| rest);
    let end = if rest.starts_with("## ") { Some(0) } else { rest.find("\n## ").map(|at| at + 1) };
    let section = js::trim(&rest[..end.unwrap_or(rest.len())]);
    // The changelog wraps lines for editing; GitHub would keep those breaks, so each paragraph and list item is
    // joined: a line break goes (with the indent after it) unless a blank line, a heading or a list item follows
    let mut notes = String::with_capacity(section.len());
    let mut chars = section.chars().peekable();
    while let Some(c) = chars.next() {
        match (c, chars.peek()) {
            ('\n', Some(&next)) if next != '\n' && next != '#' && next != '-' => {
                notes.push(' ');
                while chars.next_if(|&c| js::is_space(c)).is_some() {}
            }
            _ => notes.push(c),
        }
    }
    notes
}

/// A beta's notes (the owner, 14 Nov: a beta's notes are what changed since the previous beta; a release's,
/// everything since the last release): the items of the version's section that weren't in it when the previous beta
/// was published (`previous`: that changelog), then the whole section. Just the section for a first beta, or when the
/// previous one's changelog isn't known.
pub fn beta_notes(version: &str, beta: u64, changelog: &str, previous: Option<&str>) -> String {
    let all = changelog_notes(version, changelog);
    let Some(previous) = previous.filter(|_| beta >= 2) else { return all };
    let items = |text: &str| -> Vec<String> { text.split('\n').filter(|line| line.starts_with("- ")).map(str::to_string).collect() };
    let before = items(&changelog_notes(version, previous));
    let fresh: Vec<String> = items(&all).into_iter().filter(|line| !before.contains(line)).collect();
    if fresh.is_empty() {
        return all;
    }
    format!("**New in Beta {beta}** (since Beta {}):\n\n{}\n\n**Everything in {version} so far** (since the last release):\n\n{all}", beta - 1, fresh.join("\n"))
}

/// The changelog as it was when beta `beta` - 1 of `version` was published: at the commit that recorded it in
/// betas.json. None when there is no such commit (or no git).
pub fn previous_beta_changelog(paths: &Paths, version: &str, beta: u64) -> Option<String> {
    if beta < 2 {
        return None;
    }
    let git = |args: &[&str]| -> Option<String> {
        let out = Command::new("git").args(args).current_dir(paths.app_dir()).stderr(Stdio::null()).output().ok()?;
        out.status.success().then(|| String::from_utf8_lossy(&out.stdout).into_owned())
    };
    for sha in git(&["log", "--format=%H", "--", "betas.json"])?.split('\n').filter(|sha| !sha.is_empty()) {
        let betas: Value = serde_json::from_str(&git(&["show", &format!("{sha}:app/betas.json")])?).ok()?;
        if betas[version].as_u64() == Some(beta - 1) {
            return git(&["show", &format!("{sha}:app/CHANGELOG.md")]);
        }
    }
    None
}

/// A feed's JSON for a build. `beta` 0: not a beta (the key is left out). `now_ms`: when it is published.
pub fn feed(version: &str, rc: u64, beta: u64, notes: &str, url: &str, installer: &Path, now_ms: u64) -> Result<Value> {
    let sig = crate::sign::signature_file(installer);
    if !sig.exists() {
        return Err(format!("{} is missing: this build wasn't signed for updates (build it with cargo xtask build-rc).", sig.display()));
    }
    let mut feed = json!({ "version": format!("{version}+rc.{rc}") }); // the updater orders builds by this, so it stays the RC number
    if beta > 0 {
        feed["beta"] = json!(beta); // what players call it (B2), shown in the sidebar
    }
    feed["notes"] = json!(notes);
    feed["pub_date"] = json!(js::iso(now_ms));
    feed["platforms"] = json!({ "windows-x86_64": { "signature": js::trim(&crate::read(&sig)?), "url": url } });
    Ok(feed)
}

/// GitHub's API with the login Git already uses on this PC.
pub struct GitHub {
    /// https://api.github.com and https://uploads.github.com (ALOGS_GITHUB_API and ALOGS_GITHUB_UPLOADS name others:
    /// the tests' stand-in)
    pub api: String,
    pub uploads: String,
    token: String,
}

/// An answer from GitHub: its status and its text.
pub struct Answer {
    pub status: u16,
    pub text: String,
}

impl Answer {
    pub fn ok(&self) -> bool {
        (200..300).contains(&self.status)
    }
    pub fn json(&self) -> Value {
        serde_json::from_str(&self.text).unwrap_or(Value::Null)
    }
}

impl GitHub {
    /// The GitHub login Git already uses on this PC (`git credential fill`).
    pub fn sign_in() -> Result<GitHub> {
        let env = |name: &str, default: &str| std::env::var(name).ok().filter(|v| !v.is_empty()).unwrap_or_else(|| default.to_string());
        let mut git = Command::new("git").args(["credential", "fill"]).stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().map_err(|e| format!("git didn't start: {e}"))?;
        {
            use std::io::Write;
            let mut stdin = git.stdin.take().ok_or("git takes no input")?;
            stdin.write_all(b"protocol=https\nhost=github.com\n\n").map_err(|e| e.to_string())?;
        }
        let out = git.wait_with_output().map_err(|e| e.to_string())?;
        let credential = String::from_utf8_lossy(&out.stdout).into_owned();
        let token = credential.lines().find_map(|line| line.strip_prefix("password=")).map(js::trim).filter(|t| !t.is_empty()).ok_or("No GitHub login found for git on this PC.")?.to_string();
        Ok(GitHub { api: env("ALOGS_GITHUB_API", "https://api.github.com"), uploads: env("ALOGS_GITHUB_UPLOADS", "https://uploads.github.com"), token })
    }

    /// One call: whatever GitHub answers comes back as it is; Err only when GitHub wasn't reached.
    pub fn call(&self, method: &str, url: &str, content_type: Option<&str>, body: Option<&[u8]>) -> Result<Answer> {
        let mut request = ureq::request(method, url).set("authorization", &format!("Bearer {}", self.token)).set("accept", "application/vnd.github+json");
        if let Some(content_type) = content_type {
            request = request.set("content-type", content_type);
        }
        let sent = match body {
            Some(body) => request.send_bytes(body),
            None => request.call(),
        };
        match sent {
            Ok(response) | Err(ureq::Error::Status(_, response)) => {
                let status = response.status();
                Ok(Answer { status, text: response.into_string().unwrap_or_default() })
            }
            Err(other) => Err(format!("{method} {url}: GitHub wasn't reached ({other})")),
        }
    }

    /// A call that must work: the JSON GitHub answers (null for no text). A DELETE of what is already gone is fine.
    pub fn api(&self, method: &str, path: &str, body: Option<&Value>) -> Result<Value> {
        let url = format!("{}{path}", self.api);
        let text = body.map(Value::to_string);
        let answer = self.call(method, &url, None, text.as_ref().map(String::as_bytes))?;
        if !answer.ok() && !(method == "DELETE" && answer.status == 404) {
            return Err(format!("{} {url}: {}", answer.status, answer.text.chars().take(300).collect::<String>()));
        }
        Ok(answer.json())
    }

    /// Uploads a file to a release under `name`; the asset GitHub made of it.
    pub fn upload(&self, release: &Value, name: &str, content_type: &str, bytes: &[u8]) -> Result<Value> {
        let url = format!("{}/repos/{REPO}/releases/{}/assets?name={name}", self.uploads, release["id"]);
        let answer = self.call("POST", &url, Some(content_type), Some(bytes))?;
        if !answer.ok() {
            return Err(format!("upload {name}: HTTP {} {}", answer.status, answer.text));
        }
        Ok(answer.json())
    }

    /// Puts `name` (JSON) on the release, replacing a file of that name.
    pub fn put_json(&self, release: &Value, name: &str, json: &Value) -> Result<Value> {
        for asset in release["assets"].as_array().into_iter().flatten().filter(|asset| asset["name"] == name) {
            self.call("DELETE", &format!("{}/repos/{REPO}/releases/assets/{}", self.api, asset["id"]), None, None)?;
        }
        self.upload(release, name, "application/json", js::stringify_indent_1(json).as_bytes())
    }

    /// The beta feed's release (made once): a pre-release that is never "latest".
    pub fn feed_release(&self) -> Result<Value> {
        let found = self.call("GET", &format!("{}/repos/{REPO}/releases/tags/{FEED_TAG}", self.api), None, None)?;
        if found.ok() {
            return Ok(found.json());
        }
        let made = self.call("POST", &format!("{}/repos/{REPO}/releases", self.api), None, Some(json!({
            "tag_name": FEED_TAG, "target_commitish": "main", "name": "aLogs update feed", "prerelease": true, "make_latest": "false",
            "body": "Used by the aLogs app to find beta updates (General › Get beta updates). Nothing to download here.",
        }).to_string().as_bytes()))?;
        if !made.ok() {
            return Err(format!("create {FEED_TAG}: HTTP {} {}", made.status, made.text));
        }
        Ok(made.json())
    }
}

/// The newest numbered test build of `version` in the installers' folder: (file name, RC).
pub fn newest_installer(paths: &Paths, version: &str, with_unnumbered: bool) -> Option<(String, u64)> {
    let numbered = Regex::new(r"^aLogs_(.+)_RC([0-9]+)_x64-setup\.exe$").unwrap();
    let rc = |name: &str| -> Option<u64> {
        if with_unnumbered && name == format!("aLogs_{version}_x64-setup.exe") {
            return Some(0);
        }
        numbered.captures(name).filter(|found| &found[1] == version).and_then(|found| found[2].parse().ok())
    };
    std::fs::read_dir(paths.nsis()).into_iter().flatten().flatten()
        .filter_map(|entry| { let name = entry.file_name().to_string_lossy().into_owned(); rc(&name).map(|rc| (name, rc)) })
        .max_by_key(|(_, rc)| *rc)
}

#[cfg(test)]
mod tests {
    use super::*;

    const CHANGELOG: &str = "# aLogs — patch notes\r\n\r\nHow to write these.\r\n\r\n## 0.2.0  \r\nAn intro\r\n  over two lines.\r\n\r\n### New\r\n- **One:** first\r\n  wrapped line\r\n\twrapped again\r\n- two\r\n\r\n### Fixed\r\n- three\r\n## 0.1.9\r\n### Improved\r\n- four\r\n";

    /// A version's section as release notes: wrapped lines joined, headings, items and blank lines kept.
    #[test]
    fn a_versions_notes_from_the_changelog() {
        assert_eq!(changelog_notes("0.2.0", CHANGELOG), "An intro over two lines.\n\n### New\n- **One:** first wrapped line wrapped again\n- two\n\n### Fixed\n- three");
        assert_eq!(changelog_notes("0.1.9", CHANGELOG), "### Improved\n- four");
        assert_eq!(changelog_notes("0.3.0", CHANGELOG), "", "no section for it");
        assert_eq!(changelog_notes("0.1", CHANGELOG), "", "0.1 isn't 0.1.9");
        assert_eq!(changelog_notes("0.2.0", "## 0.2.0\n## 0.1.9\n- four\n"), "", "an empty section");
        // the real changelog: this version's notes exist and have no wrapped line left in them
        let paths = Paths::here();
        let real = changelog_notes(&paths.version().unwrap(), &crate::read(&paths.app_dir().join("CHANGELOG.md")).unwrap());
        assert!(real.contains("\n- ") || real.starts_with("- ") || real.starts_with("###"), "{real}");
        assert!(real.lines().all(|line| line.is_empty() || !line.starts_with(' ')), "{real}");
    }

    #[test]
    fn a_betas_notes_are_what_is_new_since_the_previous_beta() {
        let before = "## 0.2.0\n### New\n- **One:** first\n  wrapped line\n\twrapped again\n### Fixed\n- three\n";
        let all = changelog_notes("0.2.0", CHANGELOG);
        assert_eq!(beta_notes("0.2.0", 3, CHANGELOG, Some(before)), format!("**New in Beta 3** (since Beta 2):\n\n- two\n\n**Everything in 0.2.0 so far** (since the last release):\n\n{all}"));
        assert_eq!(beta_notes("0.2.0", 1, CHANGELOG, Some(before)), all, "a first beta: the whole section");
        assert_eq!(beta_notes("0.2.0", 3, CHANGELOG, None), all, "the previous beta's changelog isn't known");
        assert_eq!(beta_notes("0.2.0", 3, CHANGELOG, Some(CHANGELOG)), all, "nothing new since");
    }

    #[test]
    fn the_feed_announces_the_build_by_its_rc() {
        let dir = std::env::temp_dir().join(format!("alogs-xtask-feed-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let installer = dir.join("aLogs_0.1.39_RC12_x64-setup.exe");
        let error = feed("0.1.39", 12, 11, "notes", "https://example.invalid/x.exe", &installer, 0).unwrap_err();
        assert!(error.ends_with("x64-setup.exe.sig is missing: this build wasn't signed for updates (build it with cargo xtask build-rc)."), "{error}");
        std::fs::write(crate::sign::signature_file(&installer), "c2lnbmF0dXJl\r\n").unwrap();
        let beta = feed("0.1.39", 12, 11, "the notes", "https://example.invalid/x.exe", &installer, 1_796_622_631_123).unwrap();
        assert_eq!(js::stringify_indent_1(&beta), "{\n \"version\": \"0.1.39+rc.12\",\n \"beta\": 11,\n \"notes\": \"the notes\",\n \"pub_date\": \"2026-12-07T05:50:31.123Z\",\n \"platforms\": {\n  \"windows-x86_64\": {\n   \"signature\": \"c2lnbmF0dXJl\",\n   \"url\": \"https://example.invalid/x.exe\"\n  }\n }\n}");
        let release = feed("0.1.39", 12, 0, "n", "u", &installer, 0).unwrap();
        assert_eq!(release.as_object().unwrap().keys().collect::<Vec<_>>(), ["version", "notes", "pub_date", "platforms"], "a release has no beta number");
        assert_eq!(crate::rc::feed_rc(&beta, "0.1.39"), Some(12), "and the build reads its own RC back from it");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_newest_numbered_build_is_the_one_published() {
        let dir = std::env::temp_dir().join(format!("alogs-xtask-newest-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let paths = Paths::at(&dir);
        assert_eq!(newest_installer(&paths, "0.1.39", false), None);
        std::fs::create_dir_all(paths.nsis()).unwrap();
        for name in ["aLogs_0.1.39_RC9_x64-setup.exe", "aLogs_0.1.39_RC12_x64-setup.exe", "aLogs_0.1.39_RC12_x64-setup.exe.sig", "aLogs_0.1.38_RC40_x64-setup.exe",
            "aLogs_0.1.39_preview-RC9000_x64-setup.exe", "aLogs_0.1.39_x64-setup.exe"] {
            std::fs::write(paths.nsis().join(name), "x").unwrap();
        }
        assert_eq!(newest_installer(&paths, "0.1.39", false), Some(("aLogs_0.1.39_RC12_x64-setup.exe".into(), 12)), "by number, not by name; never a preview");
        assert_eq!(newest_installer(&paths, "0.1.38", true), Some(("aLogs_0.1.38_RC40_x64-setup.exe".into(), 40)));
        assert_eq!(newest_installer(&paths, "0.1.40", false), None);
        std::fs::remove_file(paths.nsis().join("aLogs_0.1.39_RC12_x64-setup.exe")).unwrap();
        std::fs::remove_file(paths.nsis().join("aLogs_0.1.39_RC9_x64-setup.exe")).unwrap();
        assert_eq!(newest_installer(&paths, "0.1.39", true), Some(("aLogs_0.1.39_x64-setup.exe".into(), 0)), "a release takes an unnumbered build when that is all there is");
        assert_eq!(newest_installer(&paths, "0.1.39", false), None);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
