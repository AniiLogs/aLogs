//! `cargo xtask share --test | --beta [--notes-only] [--dry-run]` (`cargo xtask beta` is `share --beta`): publishes
//! the newest test build (the workspace's target/release/bundle/nsis/aLogs_<version>_RC<n>_x64-setup.exe) to GitHub.
//! app/share.mjs until Dec 2026.
//!
//! Tester links and the public beta (B1, B2 ...) are pre-releases, never "latest": they reach only players with "Get
//! beta updates" on (the beta feed, beta.json), while the site's Download button and everyone else's update check
//! (latest.json) stay on the real release (release.rs). The user's rule (2026-10-31): only a pre-release is beta-only.
//!   --test       one fixed tester link, replaced each time: releases/download/test-build/aLogs-Test-Setup.exe
//!   --beta       folds the newest RC into this version's one public beta, "<version> Beta"
//!                (companion-v<version>-beta): same release and link, the installer swapped and the notes replaced
//!                with the version's CHANGELOG.md section; made the first time
//!   --beta --notes-only   only replaces the beta's notes with CHANGELOG.md's (after editing them)
//!   a beta also updates the app's beta feed (feed.rs), so testers get it through the app
//!   add --dry-run to print what would happen, publish nothing

use regex::Regex;
use serde_json::{json, Value};

use crate::feed::{self, GitHub, NOT_SIGNED, REPO};
use crate::paths::Paths;
use crate::{js, rc, Result};

/// What a publish says about itself, worked out before anything is sent.
struct Plan {
    tag: String,
    name: String,
    asset: String,
    body: String,
    /// the releases this one replaces
    stale: Vec<Value>,
    /// the beta this build goes into, when it exists already
    fold: Option<Value>,
}

/// betas.json after a beta is published: the beta number and, under "rc", the RC, neither ever going down.
pub fn record_beta(betas: &mut Value, version: &str, beta: u64, rc: u64) {
    if beta > 0 {
        betas[version] = json!(betas[version].as_u64().unwrap_or(0).max(beta));
    }
    if !betas["rc"].is_object() {
        betas["rc"] = json!({});
    }
    let recorded = rc::recorded_rc(betas, version);
    betas["rc"][version] = json!(recorded.max(rc));
}

fn plan(mode: &str, version: &str, beta: u64, build_name: &str, built: &str, releases: &[Value], beta_notes: &str) -> Plan {
    let tag_of = |r: &Value| r["tag_name"].as_str().unwrap_or("").to_string();
    let mut plan = if mode == "test" {
        // tester uploads from before this command (test-<version>-rc<n>) count as tester links too
        let old_test = Regex::new(r"^test-.+-rc[0-9]+$").unwrap();
        Plan {
            tag: "test-build".into(),
            name: format!("aLogs test build ({version} {build_name})"),
            asset: "aLogs-Test-Setup.exe".into(),
            body: format!("Test build for testers, replaced by each new one (this link always gives the newest). Not a release: {built}."),
            stale: releases.iter().filter(|r| tag_of(r) == "test-build" || old_test.is_match(&tag_of(r))).cloned().collect(),
            fold: None,
        }
    } else {
        // this version's beta, and the numbered betas from before betas were folded into one (companion-v<version>-beta.N)
        let beta_tag = Regex::new(&format!(r"^companion-v{}-beta(\.[0-9]+)?$", regex::escape(version))).unwrap();
        let tag = format!("companion-v{version}-beta");
        let betas: Vec<&Value> = releases.iter().filter(|r| beta_tag.is_match(&tag_of(r))).collect();
        let fold = betas.iter().find(|r| tag_of(r) == tag).map(|r| (*r).clone());
        Plan {
            name: format!("aLogs {version} {}", if beta > 0 { format!("B{beta}") } else { "Beta".into() }),
            asset: format!("AniiLogs-Companion-{version}-beta-Setup.exe"),
            body: format!("Public beta of {version}, updated as it goes (this one: {built}). For players with \"Get beta updates\" on; the site's Download button stays on the released version.\n\n{beta_notes}"),
            stale: betas.iter().filter(|r| tag_of(r) != tag).map(|r| (*r).clone()).collect(), // numbered betas from before go
            fold,
            tag,
        }
    };
    plan.body.push_str(&format!("\n\n{NOT_SIGNED}"));
    plan
}

pub fn run(paths: &Paths, args: &[String]) -> Result<()> {
    let has = |flag: &str| args.iter().any(|a| a == flag);
    let mode = if has("--beta") { "beta" } else if has("--test") { "test" } else { return Err("Use --test (tester link) or --beta (this version's beta).".into()) };
    let (dry_run, notes_only) = (has("--dry-run"), has("--notes-only"));
    let dry = if dry_run { "[dry run] " } else { "" };

    let version = paths.version()?;
    let nsis = paths.nsis();
    let Some((newest, newest_rc)) = feed::newest_installer(paths, &version, false) else {
        return Err(format!("No test build of {version} in {}: run cargo xtask build-rc first.", nsis.display()));
    };
    let installer = nsis.join(&newest);
    // which beta this build is (B2), from the build itself; 0 for a build from before betas were numbered
    let built_as: Value = if paths.build_json().exists() { crate::read_json(&paths.build_json())? } else { Value::Null };
    let beta = if built_as["version"] == version.as_str() && built_as["rc"].as_u64() == Some(newest_rc) { built_as["beta"].as_u64().unwrap_or(0) } else { 0 };
    let build_name = if beta > 0 { format!("B{beta}") } else { format!("RC{newest_rc}") };
    // Both modes point the beta feed at this build, and the app installs a build of the same version only when its RC
    // is higher than the installed one's: a build the feed already has (or passed) is refused, not published for nobody.
    if !notes_only {
        let feed_url = std::env::var("ALOGS_BETA_FEED").ok().filter(|u| !u.is_empty()).unwrap_or_else(|| rc::BETA_FEED.to_string());
        let announced = rc::announced_rc(&version, || rc::fetch_feed(&feed_url));
        if let Some(error) = announced.error {
            return Err(format!("Can't read the beta feed ({error}): nothing published. Try again when GitHub answers."));
        }
        if announced.rc.is_some_and(|feed_rc| newest_rc <= feed_rc) {
            return Err(format!("The beta feed already announces {} and this build is RC{newest_rc} ({newest}): no app would take it. Nothing published. Build again (cargo xtask build-rc): it takes the next number.",
                announced.announced.unwrap_or_default()));
        }
    }

    let github = GitHub::sign_in()?;
    let releases = github.api("GET", &format!("/repos/{REPO}/releases?per_page=100"), None)?;
    let releases = releases.as_array().cloned().unwrap_or_default();
    let changelog = crate::read(&paths.app_dir().join("CHANGELOG.md"))?;
    let beta_notes = feed::beta_notes(&version, beta, &changelog, feed::previous_beta_changelog(paths, &version, beta).as_deref());
    let built = format!("{version} {build_name}, {}", &js::iso(js::now_ms())[..10]);
    let plan = plan(mode, &version, beta, &build_name, &built, &releases, &beta_notes);
    let megabytes = crate::resources::megabytes(std::fs::metadata(&installer).map_or(0, |m| m.len()));

    if notes_only {
        // the notes alone: no build swapped, nothing removed
        let Some(fold) = plan.fold.filter(|_| mode == "beta") else { return Err("--notes-only needs --beta and an existing beta of this version.".into()) };
        // which build it is stays as it was
        let keep = Regex::new(r"(?s)^Public beta of .*?\n\n").unwrap().find(fold["body"].as_str().unwrap_or("")).map_or("", |found| found.as_str()).to_string();
        let notes = format!("{keep}{beta_notes}\n\n{NOT_SIGNED}");
        if !dry_run {
            github.api("PATCH", &format!("/repos/{REPO}/releases/{}", fold["id"]), Some(&json!({ "body": notes })))?;
        }
        // the beta feed's notes too (the app's update notice shows them), the rest of beta.json as it was
        let feed_release = github.feed_release()?;
        let feed_asset = feed_release["assets"].as_array().into_iter().flatten().find(|asset| asset["name"] == "beta.json");
        if let Some(asset) = feed_asset.filter(|_| !dry_run) {
            let url = asset["browser_download_url"].as_str().unwrap_or("");
            let mut current: Value = serde_json::from_str(&rc::fetch_feed(url)?.1).map_err(|e| format!("{url}: not JSON ({e})"))?;
            current["notes"] = json!(notes);
            github.put_json(&feed_release, "beta.json", &current)?;
            println!("beta feed: notes replaced");
        }
        println!("{dry}{}: notes replaced from CHANGELOG.md ({} characters)", plan.name, js::length(&notes));
        return Ok(());
    }

    println!("{dry}{}{}: {} ({megabytes}) as {}, tag {}", plan.name, if plan.fold.is_some() { " (updated in place)" } else { "" }, installer.display(), plan.asset, plan.tag);
    if dry_run {
        // what the release and the beta feed would say
        println!("--- notes ---\n{}\n---", plan.body);
    }
    for release in &plan.stale {
        println!("removing {} ({})", release["tag_name"].as_str().unwrap_or(""), release["name"].as_str().unwrap_or(""));
        if !dry_run {
            github.api("DELETE", &format!("/repos/{REPO}/releases/{}", release["id"]), None)?;
            github.api("DELETE", &format!("/repos/{REPO}/git/refs/tags/{}", release["tag_name"].as_str().unwrap_or("")), None)?;
        }
    }
    if dry_run {
        return Ok(());
    }

    // beta-only: "latest" stays the real release
    let release = match &plan.fold {
        Some(fold) => {
            // same release and link: new notes, the installer swapped
            let release = github.api("PATCH", &format!("/repos/{REPO}/releases/{}", fold["id"]), Some(&json!({ "name": plan.name, "body": plan.body, "prerelease": true, "make_latest": "false" })))?;
            for asset in fold["assets"].as_array().into_iter().flatten() {
                github.api("DELETE", &format!("/repos/{REPO}/releases/assets/{}", asset["id"]), None)?;
            }
            release
        }
        None => github.api("POST", &format!("/repos/{REPO}/releases"), Some(&json!({ "tag_name": plan.tag, "name": plan.name, "body": plan.body, "prerelease": true, "make_latest": "false" })))?,
    };
    let bytes = std::fs::read(&installer).map_err(|e| format!("{}: {e}", installer.display()))?;
    let uploaded = github.upload(&release, &plan.asset, "application/octet-stream", &bytes)?;
    let download = uploaded["browser_download_url"].as_str().unwrap_or("");
    // the beta feed ("Get beta updates") points at this build, tester build or public beta alike
    let feed_json = feed::feed(&version, newest_rc, beta, &plan.body, download, &installer, js::now_ms())?;
    github.put_json(&github.feed_release()?, "beta.json", &feed_json)?;
    println!("beta feed: {} ({build_name})", feed_json["version"].as_str().unwrap_or(""));
    if mode == "beta" {
        // the next build is the next beta, with a higher RC: commit betas.json
        let file = paths.app_dir().join("betas.json");
        let mut betas: Value = crate::read_json(&file)?;
        record_beta(&mut betas, &version, beta, newest_rc);
        crate::write(&file, &format!("{}\n", serde_json::to_string_pretty(&betas).expect("JSON")))?;
        println!("betas.json: {version} B{} (RC{}) published (commit it)", betas[version.as_str()].as_u64().unwrap_or(0), betas["rc"][version.as_str()]);
    }
    let latest = github.api("GET", &format!("/repos/{REPO}/releases/latest"), None).unwrap_or(Value::Null);
    println!("published {}\ndownload  {download} ({} bytes)\nlatest release: {}", release["html_url"].as_str().unwrap_or(""), uploaded["size"],
        latest["tag_name"].as_str().unwrap_or("undefined"));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// betas.json as publishing a beta leaves it: numbers never go down, a new version goes last, and the file's
    /// other keys stay where they are.
    #[test]
    fn betas_json_after_a_beta() {
        let mut betas = json!({ "_": "note", "0.1.37": 46, "rc": { "0.1.37": 58, "0.1.39": 10 }, "0.1.39": 9 });
        record_beta(&mut betas, "0.1.39", 10, 11);
        assert_eq!(serde_json::to_string_pretty(&betas).unwrap(), "{\n  \"_\": \"note\",\n  \"0.1.37\": 46,\n  \"rc\": {\n    \"0.1.37\": 58,\n    \"0.1.39\": 11\n  },\n  \"0.1.39\": 10\n}");
        record_beta(&mut betas, "0.1.39", 9, 8);
        assert_eq!((betas["0.1.39"].clone(), betas["rc"]["0.1.39"].clone()), (json!(10), json!(11)), "an older build published again changes nothing");
        record_beta(&mut betas, "0.1.40", 1, 3);
        assert_eq!(betas.as_object().unwrap().keys().last().unwrap(), "0.1.40");
        assert_eq!(betas["rc"].as_object().unwrap().keys().collect::<Vec<_>>(), ["0.1.37", "0.1.39", "0.1.40"]);
        // a build from before betas were numbered (beta 0): only its RC is recorded
        let mut old = json!({ "0.1.28": 8 });
        record_beta(&mut old, "0.1.29", 0, 5);
        assert_eq!(old, json!({ "0.1.28": 8, "rc": { "0.1.29": 5 } }));
    }

    #[test]
    fn what_a_publish_replaces() {
        let releases = [
            json!({ "id": 1, "tag_name": "companion-v0.1.39-beta", "name": "aLogs 0.1.39 B9" }),
            json!({ "id": 2, "tag_name": "companion-v0.1.39-beta.3", "name": "old numbered beta" }),
            json!({ "id": 3, "tag_name": "companion-v0.1.38-beta", "name": "another version's beta" }),
            json!({ "id": 4, "tag_name": "companion-v0.1.39", "name": "the release" }),
            json!({ "id": 5, "tag_name": "test-build", "name": "tester link" }),
            json!({ "id": 6, "tag_name": "test-0.1.36-rc12", "name": "an older tester upload" }),
            json!({ "id": 7, "tag_name": "update-feed", "name": "aLogs update feed" }),
        ];
        let ids = |list: &[Value]| list.iter().map(|r| r["id"].as_u64().unwrap()).collect::<Vec<_>>();
        let beta = plan("beta", "0.1.39", 10, "B10", "0.1.39 B10, 2026-12-07", &releases, "the notes");
        assert_eq!((beta.tag.as_str(), beta.name.as_str(), beta.asset.as_str()), ("companion-v0.1.39-beta", "aLogs 0.1.39 B10", "AniiLogs-Companion-0.1.39-beta-Setup.exe"));
        assert_eq!(beta.fold.as_ref().map(|r| r["id"].as_u64().unwrap()), Some(1), "the beta is updated in place");
        assert_eq!(ids(&beta.stale), [2], "only this version's numbered betas go: never the release, the feed, or another version's beta");
        assert_eq!(beta.body, format!("Public beta of 0.1.39, updated as it goes (this one: 0.1.39 B10, 2026-12-07). For players with \"Get beta updates\" on; the site's Download button stays on the released version.\n\nthe notes\n\n{NOT_SIGNED}"));
        let first = plan("beta", "0.1.40", 0, "RC3", "0.1.40 RC3, 2026-12-07", &releases, "n");
        assert!(first.fold.is_none() && first.stale.is_empty() && first.name == "aLogs 0.1.40 Beta");
        let test = plan("test", "0.1.39", 10, "B10", "0.1.39 B10, 2026-12-07", &releases, "unused");
        assert_eq!((test.tag.as_str(), test.name.as_str(), test.asset.as_str()), ("test-build", "aLogs test build (0.1.39 B10)", "aLogs-Test-Setup.exe"));
        assert_eq!(ids(&test.stale), [5, 6], "the tester link is made again each time");
        assert!(test.fold.is_none());
        assert_eq!(test.body, format!("Test build for testers, replaced by each new one (this link always gives the newest). Not a release: 0.1.39 B10, 2026-12-07.\n\n{NOT_SIGNED}"));
    }
}
