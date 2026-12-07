//! `cargo xtask release [--dry-run | --notes-only] [--version x.y.z]` (npm run release): publishes the built
//! installer as the latest GitHub Release, with that version's notes from CHANGELOG.md. app/release.mjs until Dec 2026.
//!   --dry-run     print the release notes and what would be uploaded, publish nothing
//!   (nothing)     create companion-v<version>, upload AniiLogs-Companion-Setup.exe, mark it latest
//!   --notes-only  replace the notes of the existing companion-v<version> release
//!   add --version 0.1.21 to work on an older release (with --dry-run or --notes-only)
//! The Companion page links to releases/latest/download/AniiLogs-Companion-Setup.exe, so the asset name must not change.

use serde_json::json;

use crate::feed::{self, GitHub, NOT_SIGNED, REPO};
use crate::paths::Paths;
use crate::{js, Result};

/// The download's name on every release: the site links to it.
pub const ASSET: &str = "AniiLogs-Companion-Setup.exe";

/// A release's text: the version's notes, then how to install it.
pub fn body(notes: &str) -> String {
    format!("{notes}\n\n## Install\nDownload **{ASSET}** below and run it. It updates an existing install and keeps your settings.\n\n{NOT_SIGNED}")
}

pub fn run(paths: &Paths, args: &[String]) -> Result<()> {
    let has = |flag: &str| args.iter().any(|a| a == flag);
    let (dry_run, notes_only) = (has("--dry-run"), has("--notes-only"));
    let asked = version_asked(args)?;
    if asked.is_some() && !notes_only && !dry_run {
        return Err("--version only goes with --dry-run or --notes-only.".into());
    }
    let version = match asked {
        Some(version) => version,
        None => paths.version()?,
    };
    let tag = format!("companion-v{version}");
    // the newest test build of this version (aLogs_<version>_RC<n>_x64-setup.exe in the workspace's
    // target/release/bundle/nsis, see installers.rs)
    let newest = feed::newest_installer(paths, &version, true);
    let installer = paths.nsis().join(newest.as_ref().map_or_else(|| format!("aLogs_{version}_x64-setup.exe"), |(name, _)| name.clone()));

    // This version's section of the changelog: from "## <version>" up to the next "## ".
    let changelog = crate::read(&paths.app_dir().join("CHANGELOG.md"))?;
    if !has_section(&changelog, &version) {
        return Err(format!("CHANGELOG.md has no \"## {version}\" section: write the patch notes first."));
    }
    let notes = feed::changelog_notes(&version, &changelog);
    let body = body(&notes);

    if !notes_only && !dry_run && !installer.exists() {
        return Err(format!("{} not found: build {version} first.", installer.display()));
    }
    println!("--- {tag} ---\n{body}\n---");
    if !notes_only && installer.exists() {
        println!("asset: {} ({}) as {ASSET}", installer.display(), crate::resources::megabytes(std::fs::metadata(&installer).map_or(0, |m| m.len())));
    }
    if dry_run {
        return Ok(());
    }

    let github = GitHub::sign_in()?;
    if notes_only {
        let release = github.api("GET", &format!("/repos/{REPO}/releases/tags/{tag}"), None)?;
        github.api("PATCH", &format!("/repos/{REPO}/releases/{}", release["id"]), Some(&json!({ "body": body })))?;
        println!("notes updated: {}", release["html_url"].as_str().unwrap_or(""));
        return Ok(());
    }
    let release = github.api("POST", &format!("/repos/{REPO}/releases"), Some(&json!({
        "tag_name": tag, "target_commitish": "main", "name": format!("aLogs {version}"), "body": body, "draft": false, "prerelease": false, "make_latest": "true",
    })))?;
    let bytes = std::fs::read(&installer).map_err(|e| format!("{}: {e}", installer.display()))?;
    let asset = github.upload(&release, ASSET, "application/octet-stream", &bytes)?;
    println!("published {} with {} ({} bytes)", release["html_url"].as_str().unwrap_or(""), asset["name"].as_str().unwrap_or(""), asset["size"]);
    // the app's update feeds: latest.json on this release, and the beta feed points here too (testers move on to it)
    let rc = newest.map_or(0, |(_, rc)| rc);
    let feed_json = feed::feed(&version, rc, 0, &notes, asset["browser_download_url"].as_str().unwrap_or(""), &installer, js::now_ms())?;
    github.put_json(&release, "latest.json", &feed_json)?;
    github.put_json(&github.feed_release()?, "beta.json", &feed_json)?;
    println!("update feeds: {}", feed_json["version"].as_str().unwrap_or(""));
    // this version's betas: the release replaces them
    let all = github.api("GET", &format!("/repos/{REPO}/releases?per_page=100"), None)?;
    for beta in all.as_array().into_iter().flatten().filter(|r| is_beta_of(r["tag_name"].as_str().unwrap_or(""), &tag)) {
        let beta_tag = beta["tag_name"].as_str().unwrap_or("");
        github.call("DELETE", &format!("{}/repos/{REPO}/releases/{}", github.api, beta["id"]), None, None)?;
        github.call("DELETE", &format!("{}/repos/{REPO}/git/refs/tags/{beta_tag}", github.api), None, None)?;
        println!("removed {beta_tag}: the release replaces it");
    }
    Ok(())
}

/// Whether the changelog has a "## <version>" heading.
fn has_section(changelog: &str, version: &str) -> bool {
    regex::Regex::new(&format!(r"(?m)^## {}[{}]*$", regex::escape(version), js::SPACE_CLASS)).unwrap().is_match(&changelog.replace("\r\n", "\n"))
}

/// A release's own betas: companion-v<version>-beta and the numbered ones from before (…-beta.N).
fn is_beta_of(tag_name: &str, tag: &str) -> bool {
    tag_name == format!("{tag}-beta") || tag_name.starts_with(&format!("{tag}-beta."))
}

/// The version named after `--version`, if that was given.
fn version_asked(args: &[String]) -> Result<Option<String>> {
    match args.iter().position(|a| a == "--version") {
        None => Ok(None),
        Some(at) => args.get(at + 1).filter(|v| !v.starts_with("--")).cloned().map(Some).ok_or_else(|| "--version needs a version after it (--version 0.1.21).".to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_releases_text_and_which_betas_it_replaces() {
        assert_eq!(body("### New\n- one"), format!("### New\n- one\n\n## Install\nDownload **AniiLogs-Companion-Setup.exe** below and run it. It updates an existing install and keeps your settings.\n\n{NOT_SIGNED}"));
        let tag = "companion-v0.1.39";
        assert!(is_beta_of("companion-v0.1.39-beta", tag) && is_beta_of("companion-v0.1.39-beta.3", tag));
        for other in ["companion-v0.1.39", "companion-v0.1.39-betax", "companion-v0.1.390-beta", "companion-v0.1.38-beta", "test-build", "update-feed"] {
            assert!(!is_beta_of(other, tag), "{other}");
        }
        assert!(has_section("# notes\r\n\r\n## 0.1.39  \r\n### New\r\n", "0.1.39") && !has_section("## 0.1.390\n", "0.1.39") && !has_section("text ## 0.1.39\n", "0.1.39"));
        let args = |text: &str| text.split_whitespace().map(str::to_string).collect::<Vec<_>>();
        assert_eq!(version_asked(&args("--dry-run --version 0.1.21")).unwrap().as_deref(), Some("0.1.21"));
        assert_eq!(version_asked(&args("--dry-run")).unwrap(), None);
        assert!(version_asked(&args("--dry-run --version")).is_err() && version_asked(&args("--version --dry-run")).is_err());
    }
}
