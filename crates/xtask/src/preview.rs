//! `cargo xtask preview [--rc 9000] [--beta 0] [--bundle-only] [--dry-run]`: builds a preview installer of aLogs from
//! the Rust workspace without the update-signing key (a developer's PC, or a build for testers that published
//! builds of the same version mustn't replace). tools/package-preview.ps1 until Dec 2026.
//!
//! The same steps as `npm run build:rc` in app/ (patch notes, the game-data check, the OCR helper, meter and Sanctum
//! Helper, then `cargo xtask resources` laying out what the installer carries), then build.json with a high RC
//! number, so the app's updater doesn't replace this build with a published one of the same version (a newer version
//! still does), and `tauri build` without update artifacts: nothing is signed, and no RC counter or betas.json is
//! touched. Needs `npm install` in app/ and Sanctum Helper's checkout as SanctumHelper/ (see resources.rs).
//! The installer lands in target/release/bundle/nsis/ as aLogs_<version>_preview-RC<n>_x64-setup.exe, a name the
//! publish scripts never pick up.
//! `--bundle-only`: the programs are built and laid out already; only build the app and its installer.
//! `--dry-run`: say what would be done, change nothing.

use std::process::Command;

use crate::paths::Paths;
use crate::{build_app, Result};

/// The steps before the app's own build, as package.json names them.
const STEPS: [&str; 4] = ["notes", "meter:build", "sanctum:build", "resources"];

/// What `tauri build` is told on top of tauri.conf.json: no update artifacts, so nothing is signed.
const NO_UPDATE_ARTIFACTS: &str = r#"{"bundle":{"createUpdaterArtifacts":false}}"#;

#[derive(Debug, PartialEq)]
struct Options {
    rc: u64,
    beta: u64,
    bundle_only: bool,
    dry_run: bool,
}

fn options(args: &[String]) -> Result<Options> {
    let mut options = Options { rc: 9000, beta: 0, bundle_only: false, dry_run: false };
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        let mut number = |name: &str| args.next().and_then(|n| n.parse::<u64>().ok()).ok_or_else(|| format!("{name} needs a number"));
        match arg.to_ascii_lowercase().as_str() {
            "--rc" | "-rc" => options.rc = number("--rc")?,
            "--beta" | "-beta" => options.beta = number("--beta")?,
            "--bundle-only" => options.bundle_only = true,
            "--dry-run" => options.dry_run = true,
            other => return Err(format!("{other:?}: cargo xtask preview [--rc 9000] [--beta 0] [--bundle-only] [--dry-run]")),
        }
    }
    Ok(options)
}

/// build.json's text for a preview, as the script wrote it.
fn build_json(version: &str, rc: u64, beta: u64) -> String {
    format!("{{\"version\":\"{version}\",\"rc\":{rc},\"beta\":{beta}}}")
}

fn preview_name(version: &str, rc: u64) -> String {
    format!("aLogs_{version}_preview-RC{rc}_x64-setup.exe")
}

/// `npm run <step>` in app/.
fn npm_run(paths: &Paths, step: &str) -> Result<()> {
    let mut npm = if cfg!(windows) { let mut cmd = Command::new("cmd"); cmd.args(["/C", "npm"]); cmd } else { Command::new("npm") };
    let status = npm.args(["run", step]).current_dir(paths.app_dir()).status().map_err(|e| format!("npm didn't start: {e}"))?;
    if status.success() { Ok(()) } else { Err(format!("npm run {step} failed")) }
}

pub fn run(paths: &Paths, args: &[String]) -> Result<()> {
    let options = options(args)?;
    let cli = build_app::tauri_cli(paths);
    let version = paths.version()?;
    let built = paths.nsis().join(format!("aLogs_{version}_x64-setup.exe"));
    let preview = paths.nsis().join(preview_name(&version, options.rc));
    if options.dry_run {
        if !cli.exists() {
            println!("[dry run] a preview would stop here: No Tauri CLI in app\\node_modules: run npm install in app\\ first.");
        }
        for step in STEPS.iter().filter(|_| !options.bundle_only) {
            println!("[dry run] would run: npm run {step} (in {})", paths.app_dir().display());
        }
        println!("[dry run] build.json would be {}", build_json(&version, options.rc, options.beta));
        println!("[dry run] would run: node {} build --config {NO_UPDATE_ARTIFACTS} (in {})", cli.display(), paths.krate().display());
        println!("[dry run] the installer would be {}", preview.display());
        return Ok(());
    }
    if !cli.exists() {
        return Err("No Tauri CLI in app\\node_modules: run npm install in app\\ first.".into());
    }
    if !options.bundle_only {
        for step in STEPS {
            npm_run(paths, step)?;
        }
    }
    crate::write(&paths.build_json(), &build_json(&version, options.rc, options.beta))?;
    let mut tauri = build_app::tauri_build(paths);
    tauri.args(["--config", NO_UPDATE_ARTIFACTS]);
    build_app::finish(tauri)?;
    std::fs::rename(&built, &preview).map_err(|e| format!("{}: {e}", built.display()))?;
    let size = std::fs::metadata(&preview).map_or(0, |m| m.len());
    println!("installer: {} ({})", preview.display(), crate::resources::megabytes(size));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(text: &str) -> Vec<String> {
        text.split_whitespace().map(str::to_string).collect()
    }

    #[test]
    fn options_as_the_script_took_them() {
        assert_eq!(options(&[]).unwrap(), Options { rc: 9000, beta: 0, bundle_only: false, dry_run: false });
        assert_eq!(options(&args("--rc 9001 --beta 3")).unwrap(), Options { rc: 9001, beta: 3, bundle_only: false, dry_run: false });
        assert_eq!(options(&args("-Rc 9002 -Beta 1")).unwrap().rc, 9002, "the script's own spelling still works");
        assert!(options(&args("--bundle-only --dry-run")).unwrap().bundle_only);
        assert!(options(&args("--rc")).is_err() && options(&args("--rc many")).is_err() && options(&args("--sign")).is_err());
    }

    /// build.json and the installer's name, as tools/package-preview.ps1 made them: a name the publish scripts never
    /// pick up (they look for _RC<n>_ right after the version).
    #[test]
    fn a_preview_is_numbered_high_and_named_apart() {
        assert_eq!(build_json("0.1.39", 9000, 0), "{\"version\":\"0.1.39\",\"rc\":9000,\"beta\":0}");
        assert_eq!(preview_name("0.1.39", 9000), "aLogs_0.1.39_preview-RC9000_x64-setup.exe");
        let published = regex::Regex::new(r"^aLogs_(.+)_RC(\d+)_x64-setup\.exe$").unwrap();
        let found = published.captures("aLogs_0.1.39_preview-RC9000_x64-setup.exe").map(|c| c[1].to_string());
        assert_ne!(found.as_deref(), Some("0.1.39"), "not taken for a test build of 0.1.39");
        // what the file details then say (exe_version.rs): File version ends in the RC, Product version is plain
        let build: serde_json::Value = serde_json::from_str(&build_json("0.1.39", 9000, 0)).unwrap();
        assert_eq!(crate::exe_version::details("0.1.39", &build), Some(("0.1.39.9000".into(), "0.1.39".into())));
        assert_eq!(NO_UPDATE_ARTIFACTS, serde_json::json!({ "bundle": { "createUpdaterArtifacts": false } }).to_string());
    }
}
