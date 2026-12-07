//! `cargo xtask build [--release] [--dry-run]`: runs `tauri build` of the Rust app (crates/alogs-app) for a test
//! build. It picks this build's RC number first (crates/alogs-app/build.json, read by the app so its updater can tell
//! builds of the same version apart) and signs the update files with the key kept on this PC
//! (%USERPROFILE%\.tauri\alogs-updater.key, never in the project). `cargo xtask resources` has laid out what the
//! installer carries before this; `cargo xtask clean-installers` then names the installer
//! aLogs_<version>_RC<n>_x64-setup.exe. Everything lands in the workspace's target/release.
//! `--release`: a release build, which is no beta and shows as plain "0.1.28". `--dry-run`: says what it would do
//! (the RC, the beta, the command) and what is missing, and changes nothing. app/tauri-build.mjs until Dec 2026.
//!
//! The Tauri CLI itself is the npm package in app/node_modules (package.json pins it): a Rust program that npm
//! delivers and Node starts. It is run exactly as the script ran it.

use std::path::PathBuf;
use std::process::Command;

use serde_json::{json, Value};

use crate::paths::Paths;
use crate::{rc, sign, Result};

/// The programs the installer must carry, under crates/alogs-app/resources.
const CARRIED: [&str; 3] = ["meter/alogs-meter.exe", "meter/ocr-helper.exe", "sanctumhelper/SanctumHelper.exe"];

/// What players see: the beta this build would be (B1, B2, ...), one past the last one published (betas.json); the
/// RC number stays underneath, counting every build, for the updater. A release build is no beta (0).
pub fn beta_number(betas: &Value, version: &str, release: bool) -> u64 {
    if release { 0 } else { betas[version].as_u64().unwrap_or(0) + 1 }
}

/// build.json's text for a build.
pub fn build_json(version: &str, rc: u64, beta: u64, release: bool) -> String {
    let mut build = json!({ "version": version, "rc": rc, "beta": beta });
    if release {
        build["release"] = Value::Bool(true);
    }
    format!("{build}\n")
}

/// The line that says which build this is.
pub fn building_line(version: &str, rc: u64, beta: u64, release: bool) -> String {
    format!("building {version} {} (RC{rc})", if release { "release".to_string() } else { format!("B{beta}") })
}

/// The Tauri CLI this folder pins (app/package.json), as Node runs it.
pub fn tauri_cli(paths: &Paths) -> PathBuf {
    paths.app_dir().join("node_modules").join("@tauri-apps").join("cli").join("tauri.js")
}

/// `tauri build` by this folder's Tauri CLI, to be run in the app's own folder so it builds that app. What
/// `cargo run` told this program about the xtask crate isn't passed on.
pub fn tauri_build(paths: &Paths) -> Command {
    let mut tauri = Command::new("node");
    tauri.arg(tauri_cli(paths)).arg("build").current_dir(paths.krate());
    for (name, _) in std::env::vars_os() {
        if of_this_crate(&name.to_string_lossy()) {
            tauri.env_remove(name);
        }
    }
    tauri
}

/// Runs the Tauri build to its end.
pub fn finish(mut tauri: Command) -> Result<()> {
    let status = tauri.status().map_err(|e| format!("Node didn't start (it runs the Tauri CLI): {e}"))?;
    if status.success() { Ok(()) } else { Err(format!("the Tauri build failed ({status})")) }
}

/// What stops a build before it starts: a program the installer carries, the signing key or the Tauri CLI missing.
fn missing(paths: &Paths, key: &std::path::Path) -> Vec<String> {
    let mut missing: Vec<String> = CARRIED.iter().filter(|file| !paths.krate().join("resources").join(file).exists())
        .map(|file| format!("crates/alogs-app/resources/{file} is missing: run npm run build:rc (it lays them out with cargo xtask resources)."))
        .collect();
    if !key.exists() {
        missing.push(format!("No update-signing key at {}: run npx tauri signer generate --ci -p \"\" -w \"{}\"", key.display(), key.display()));
    }
    if !tauri_cli(paths).exists() {
        missing.push(format!("No Tauri CLI at {}: run npm install in app/ first.", tauri_cli(paths).display()));
    }
    missing
}

/// What `cargo run` adds to this program's own environment about the xtask crate (its name, version, folder): not
/// passed on, so the Tauri build starts as it does from `npm run`.
fn of_this_crate(name: &str) -> bool {
    ["CARGO_PKG_", "CARGO_MANIFEST_", "CARGO_CRATE_NAME", "CARGO_BIN_NAME", "CARGO_PRIMARY_PACKAGE", "CARGO_SBOM_PATH"].iter().any(|prefix| name.starts_with(prefix))
}

pub fn run(paths: &Paths, args: &[String]) -> Result<()> {
    let (release, dry_run) = (args.iter().any(|a| a == "--release"), args.iter().any(|a| a == "--dry-run"));
    if let Some(other) = args.iter().find(|a| *a != "--release" && *a != "--dry-run") {
        return Err(format!("{other:?}: cargo xtask build [--release] [--dry-run]"));
    }
    let version = paths.version()?;
    let betas: Value = crate::read_json(&paths.app_dir().join("betas.json"))?;
    // the RC numbers of a version keep counting up across both PCs that build (rc.rs)
    let feed = rc::announced_rc(&version, || rc::fetch_feed(rc::BETA_FEED));
    let next = rc::next(paths, &version, &betas, &feed);
    if let Some(error) = &next.feed_error {
        eprintln!("beta feed not reachable ({error}): the RC comes from this PC's counters and betas.json only");
    }
    println!("{}", next.line);
    let (rc, beta) = (next.rc, beta_number(&betas, &version, release));

    let key = sign::key_file();
    let missing = missing(paths, &key);
    if dry_run {
        println!("{}", building_line(&version, rc, beta, release));
        println!("[dry run] build.json would be {}", build_json(&version, rc, beta, release).trim_end());
        println!("[dry run] would run: node {} build (in {})", tauri_cli(paths).display(), paths.krate().display());
        for line in &missing {
            println!("[dry run] a build would stop here: {line}");
        }
        return Ok(());
    }
    if let Some(first) = missing.into_iter().next() {
        return Err(first);
    }

    crate::write(&paths.build_json(), &build_json(&version, rc, beta, release))?;
    println!("{}", building_line(&version, rc, beta, release));
    let mut tauri = tauri_build(paths);
    tauri.env("TAURI_SIGNING_PRIVATE_KEY", crate::read(&key)?).env("TAURI_SIGNING_PRIVATE_KEY_PASSWORD", "");
    finish(tauri)?;

    // The map of this build's functions, kept by RC number: a "window: not answering" line in a player's app.log gives
    // addresses in alogs-app.exe, and only this build's map says which functions those are. Never shipped.
    if paths.map().exists() {
        let maps = paths.bundle().join("maps");
        let kept = maps.join(format!("aLogs_{version}_RC{rc}.map"));
        std::fs::create_dir_all(&maps).and_then(|()| std::fs::copy(paths.map(), &kept)).map_err(|e| format!("{}: {e}", kept.display()))?;
        println!("map: target/release/bundle/maps/aLogs_{version}_RC{rc}.map");
    } else {
        eprintln!("no {}: this build's map wasn't written (crates/alogs-app/build.rs)", paths.map().display());
    }
    // The feeds announce this build as "<version>+rc.<n>" and the updater only installs an update signed for exactly
    // the announced version, so the installer is signed again with that version (sign.rs), then checked.
    let installer = paths.nsis().join(format!("aLogs_{version}_x64-setup.exe"));
    sign::sign_update(&installer, &format!("{version}+rc.{rc}"), &key, sign::now())?;
    println!("update signature: {}", sign::verify_update(&installer, &sign::pubkey(paths)?)?.replace('\t', "  "));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_beta_is_one_past_the_last_published() {
        let betas = json!({ "0.1.37": 46, "rc": { "0.1.37": 58, "0.1.39": 11 }, "0.1.39": 10 });
        assert_eq!(beta_number(&betas, "0.1.39", false), 11);
        assert_eq!(beta_number(&betas, "0.1.40", false), 1, "a version with no beta yet starts at B1");
        assert_eq!(beta_number(&betas, "0.1.39", true), 0, "a release is no beta");
    }

    /// build.json, byte for byte as tauri-build.mjs wrote it (the app's update.rs and exe-version read it).
    #[test]
    fn build_json_as_the_script_wrote_it() {
        assert_eq!(build_json("0.1.39", 12, 11, false), "{\"version\":\"0.1.39\",\"rc\":12,\"beta\":11}\n");
        assert_eq!(build_json("0.1.37", 59, 0, true), "{\"version\":\"0.1.37\",\"rc\":59,\"beta\":0,\"release\":true}\n");
        assert_eq!(building_line("0.1.39", 12, 11, false), "building 0.1.39 B11 (RC12)");
        assert_eq!(building_line("0.1.37", 59, 0, true), "building 0.1.37 release (RC59)");
    }

    #[test]
    fn what_stops_a_build_before_it_starts() {
        let dir = std::env::temp_dir().join(format!("alogs-xtask-build-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let paths = Paths::at(&dir);
        let key = dir.join("no.key");
        let all = missing(&paths, &key);
        assert_eq!(all.len(), 5, "{all:?}");
        assert_eq!(all[0], "crates/alogs-app/resources/meter/alogs-meter.exe is missing: run npm run build:rc (it lays them out with cargo xtask resources).");
        assert!(all[3].starts_with("No update-signing key at ") && all[3].contains("npx tauri signer generate --ci -p \"\" -w "));
        assert!(all[4].starts_with("No Tauri CLI at ") && all[4].ends_with("run npm install in app/ first."));
        for file in CARRIED {
            let path = paths.krate().join("resources").join(file);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, "x").unwrap();
        }
        std::fs::write(&key, "x").unwrap();
        std::fs::create_dir_all(tauri_cli(&paths).parent().unwrap()).unwrap();
        std::fs::write(tauri_cli(&paths), "x").unwrap();
        assert!(missing(&paths, &key).is_empty());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn cargo_runs_own_variables_are_not_passed_on() {
        for name in ["CARGO_PKG_NAME", "CARGO_PKG_VERSION", "CARGO_MANIFEST_DIR", "CARGO_MANIFEST_PATH", "CARGO_CRATE_NAME", "CARGO_BIN_NAME", "CARGO_PRIMARY_PACKAGE"] {
            assert!(of_this_crate(name), "{name}");
        }
        for name in ["CARGO", "CARGO_HOME", "CARGO_TARGET_DIR", "CARGO_INCREMENTAL", "RUSTUP_HOME", "PATH", "TAURI_SIGNING_PRIVATE_KEY"] {
            assert!(!of_this_crate(name), "{name}");
        }
    }
}
