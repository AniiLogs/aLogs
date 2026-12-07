//! Building the app.
//!
//! `cargo xtask build-rc [--bump] [--dry-run]` and `cargo xtask build-release [--dry-run]`: a whole test build, or a
//! release build, with nothing but cargo. What `npm run build:rc`, `npm run build` (with `--bump`: the version is
//! bumped first) and `npm run build:release` did as a chain of npm steps, and what those names run now: the patch
//! notes, the OCR helper, the game-data check (a difference stops the build), the meter, Sanctum Helper, the
//! installer's resources, the app and its installer, and the installer named by its RC.
//!
//! `cargo xtask build [--release] [--dry-run]`: only the app and its installer (`tauri build` of crates/alogs-app),
//! after the steps before it. It picks this build's RC number first (crates/alogs-app/build.json, read by the app so
//! its updater can tell builds of the same version apart) and signs the update files with the key kept on this PC
//! (%USERPROFILE%\.tauri\alogs-updater.key, never in the project). Everything lands in the workspace's
//! target/release. `--release`: a release build, which is no beta and shows as plain "0.1.28". `--dry-run`: says
//! what it would do (the RC, the beta, the commands) and what is missing, and changes nothing.
//! app/tauri-build.mjs until Dec 2026.
//!
//! The Tauri CLI is cargo's (`cargo tauri`), or the npm copy on a PC that hasn't installed cargo's: tauri_cli.rs.

use std::process::Command;

use serde_json::{json, Value};

use crate::paths::Paths;
use crate::tauri_cli::{self, Cli};
use crate::{installers, notes, rc, resources, sign, version, Result};

/// The programs the installer must carry, under crates/alogs-app/resources.
const CARRIED: [&str; 3] = ["meter/alogs-meter.exe", "meter/ocr-helper.exe", "sanctumhelper/SanctumHelper.exe"];

/// The programs built before the app, each by cargo, run in app/ as package.json's steps ran them (ocr:build,
/// check:data, meter:build, sanctum:build): what it is, and cargo's arguments.
pub const PROGRAM_STEPS: [(&str, &str); 4] = [
    ("the OCR helper", "build --release --manifest-path ocr-helper/Cargo.toml"),
    ("the game-data check", "run --release --quiet --manifest-path ../Cargo.toml -p alogs-gamedata --example check_data -- ../crates/alogs-meter/res"),
    ("the meter", "build --release --manifest-path ../Cargo.toml -p alogs-meter"),
    ("Sanctum Helper", "build --release --manifest-path ../Cargo.toml -p alogs-sanctum"),
];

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

/// What stops a build before it starts: a program the installer carries, the signing key or the Tauri CLI missing.
fn missing(paths: &Paths, key: &std::path::Path, cli: &Result<Cli>) -> Vec<String> {
    let mut missing: Vec<String> = CARRIED.iter().filter(|file| !paths.krate().join("resources").join(file).exists())
        .map(|file| format!("crates/alogs-app/resources/{file} is missing: run cargo xtask build-rc (or npm run build:rc), which builds the programs and lays them out."))
        .collect();
    if !key.exists() {
        missing.push(format!("No update-signing key at {}: run cargo tauri signer generate --ci -p \"\" -w \"{}\"", key.display(), key.display()));
    }
    missing.extend(cli.as_ref().err().cloned());
    missing
}

/// The steps before the app's own build: the patch notes, the programs, the installer's resources.
pub fn prepare(paths: &Paths, dry_run: bool) -> Result<()> {
    if dry_run {
        println!("[dry run] would write the patch notes from app/CHANGELOG.md");
    } else {
        notes::run(paths)?;
    }
    for (what, arguments) in PROGRAM_STEPS {
        if dry_run {
            println!("[dry run] would run: cargo {arguments} (in {}; {what})", paths.app_dir().display());
            continue;
        }
        let mut cargo = Command::new("cargo");
        cargo.args(arguments.split(' ')).current_dir(paths.app_dir());
        tauri_cli::without_this_crates_variables(&mut cargo);
        tauri_cli::finish(cargo, what)?;
    }
    if dry_run {
        println!("[dry run] would lay out the installer's resources in {}", paths.krate().join("resources").display());
    } else {
        resources::run(paths)?;
    }
    Ok(())
}

/// `cargo xtask build-rc [--bump] [--dry-run]` and `cargo xtask build-release [--dry-run]`: the whole build.
pub fn run_whole(paths: &Paths, release: bool, args: &[String]) -> Result<()> {
    let has = |flag: &str| args.iter().any(|a| a == flag);
    let (bump, dry_run) = (has("--bump"), has("--dry-run"));
    let name = if release { "build-release" } else { "build-rc" };
    if let Some(other) = args.iter().find(|a| *a != "--dry-run" && (release || *a != "--bump")) {
        return Err(format!("{other:?}: cargo xtask {name} {}[--dry-run]", if release { "" } else { "[--bump] " }));
    }
    if bump {
        if dry_run {
            println!("[dry run] would bump the version (now {})", paths.version()?);
        } else {
            println!("{}", version::bump(paths, "patch")?);
        }
    }
    prepare(paths, dry_run)?;
    let mut app: Vec<String> = Vec::new();
    app.extend(release.then(|| "--release".to_string()));
    app.extend(dry_run.then(|| "--dry-run".to_string()));
    run(paths, &app)?;
    if dry_run {
        println!("[dry run] would name the new installer by its RC and remove the others");
        return Ok(());
    }
    installers::run(paths)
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
    let cli = tauri_cli::find(paths);
    let missing = missing(paths, &key, &cli);
    if dry_run {
        println!("{}", building_line(&version, rc, beta, release));
        println!("[dry run] build.json would be {}", build_json(&version, rc, beta, release).trim_end());
        if let Ok(cli) = &cli {
            println!("[dry run] {}", cli.says());
            println!("[dry run] would run: {} (in {})", cli.words(&["build"]), paths.krate().display());
        }
        for line in &missing {
            println!("[dry run] a build would stop here: {line}");
        }
        return Ok(());
    }
    if let Some(first) = missing.into_iter().next() {
        return Err(first);
    }
    let cli = cli?;

    crate::write(&paths.build_json(), &build_json(&version, rc, beta, release))?;
    println!("{}", building_line(&version, rc, beta, release));
    println!("{}", cli.says());
    let mut tauri = cli.command(paths, &["build"]);
    tauri.env("TAURI_SIGNING_PRIVATE_KEY", crate::read(&key)?).env("TAURI_SIGNING_PRIVATE_KEY_PASSWORD", "");
    tauri_cli::finish(tauri, "the Tauri build")?;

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
        let no_cli = tauri_cli::choose(None, None);
        let all = missing(&paths, &key, &no_cli);
        assert_eq!(all.len(), 5, "{all:?}");
        assert_eq!(all[0], "crates/alogs-app/resources/meter/alogs-meter.exe is missing: run cargo xtask build-rc (or npm run build:rc), which builds the programs and lays them out.");
        assert!(all[3].starts_with("No update-signing key at ") && all[3].contains("cargo tauri signer generate --ci -p \"\" -w "));
        assert_eq!(all[4], "No Tauri CLI on this PC: run cargo install tauri-cli --version 2.12.4 --locked");
        for file in CARRIED {
            let path = paths.krate().join("resources").join(file);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, "x").unwrap();
        }
        std::fs::write(&key, "x").unwrap();
        assert!(missing(&paths, &key, &Ok(Cli::Cargo)).is_empty());
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The programs are built by the same cargo commands package.json's steps run (while that file lives): the two
    /// ways of building must not drift apart.
    #[test]
    fn the_program_steps_are_package_jsons() {
        let package = Paths::here().app_dir().join("package.json");
        let Ok(text) = std::fs::read_to_string(&package) else { return };
        let json: Value = serde_json::from_str(&text).unwrap();
        let script = |name: &str| json["scripts"][name].as_str().unwrap_or_else(|| panic!("no {name} in package.json")).to_string();
        let step = |at: usize| format!("cargo {}", PROGRAM_STEPS[at].1);
        assert_eq!(step(0), script("ocr:build"));
        assert_eq!(step(1), script("check:data"));
        assert_eq!(format!("npm run ocr:build && npm run check:data && {}", step(2)), script("meter:build"));
        assert_eq!(step(3), script("sanctum:build"));
    }
}
