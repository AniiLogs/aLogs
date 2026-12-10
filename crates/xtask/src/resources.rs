//! `cargo xtask resources`: lays out what the Rust app's installer carries, after the programs are built (the OCR
//! helper, the meter, Sanctum Helper: build_app.rs's PROGRAM_STEPS) and before `tauri build`. All of it is
//! git-ignored and replaced as a whole on every build:
//!   crates/alogs-app/resources/meter          alogs-meter.exe, ocr-helper.exe and its model's licence, the meter's
//!                                             data files (crates/alogs-meter/res) and the list of plug-ins
//!                                             (crates/alogs-protocol/plugins.json, the one copy the meter and the app
//!                                             also build in)
//!   crates/alogs-app/resources/sanctumhelper  SanctumHelper.exe and its Assets (the game's map art: from the Sanctum
//!                                             Helper checkout, SanctumHelper/ at the top of the repository, never
//!                                             committed)
//! (resources/vendor, HidHide's driver for the controller blocking earlier versions had, is gone: its folder is
//! removed so an older build's copy never ships)
//! The UI's pictures are tracked where the UI uses them (crates/alogs-app/ui/img): nothing to copy.
//! app/resources.mjs until Dec 2026.

use std::path::{Path, PathBuf};
use std::process::Command;

use crate::paths::Paths;
use crate::Result;

const DATA_FILES: [&str; 6] = [
    "boss_catalog.csv", "boss_rush_grades.csv", "boss_rush_cycles.json", "xn_templates.json", "boss_break.json",
    "game_words.json",   // the game's words in its 13 languages (cargo xtask game-words)
];

/// Sanctum Helper's Assets: the checkout at the top of this repository, or, in a git worktree
/// (.claude/worktrees/...), the one at the top of the main checkout.
pub(crate) fn sanctum_assets(paths: &Paths) -> Result<PathBuf> {
    let rel = Path::new("SanctumHelper").join("app").join("SanctumHelper").join("Assets");
    let mut tops = vec![paths.root.clone()];
    // (not a git checkout, or no git: only the folder itself)
    if let Ok(git) = Command::new("git").args(["rev-parse", "--path-format=absolute", "--git-common-dir"]).current_dir(&paths.root).output() {
        let common = String::from_utf8_lossy(&git.stdout).trim().to_string();
        if git.status.success() && !common.is_empty() {
            tops.push(Path::new(&common).join(".."));
        }
    }
    tops.iter().map(|top| top.join(&rel)).find(|dir| dir.join("layouts.json").exists()).ok_or_else(|| format!(
        "Sanctum Helper's Assets (its map art) aren't here: check out https://github.com/AniiLogs/SanctumHelper as SanctumHelper/ at the top of the repository ({}). It is git-ignored: the game's art is never committed.",
        paths.root.join("SanctumHelper").display()))
}

fn need(file: PathBuf, how: &str) -> Result<PathBuf> {
    if file.exists() { Ok(file) } else { Err(format!("{} is missing: {how}", file.display())) }
}

/// A folder emptied (the .gitkeep that keeps it in git stays).
fn empty(dir: &Path) -> Result<()> {
    let failed = |e: std::io::Error| format!("{}: {e}", dir.display());
    std::fs::create_dir_all(dir).map_err(failed)?;
    for entry in std::fs::read_dir(dir).map_err(failed)?.flatten() {
        if entry.file_name() != ".gitkeep" {
            let path = entry.path();
            if path.is_dir() { std::fs::remove_dir_all(&path) } else { std::fs::remove_file(&path) }.map_err(|e| format!("{}: {e}", path.display()))?;
        }
    }
    Ok(())
}

/// A file, or a folder with everything in it, copied over whatever is there.
pub(crate) fn copy(from: &Path, to: &Path) -> Result<()> {
    let failed = |e: std::io::Error| format!("{} -> {}: {e}", from.display(), to.display());
    if from.is_dir() {
        std::fs::create_dir_all(to).map_err(failed)?;
        for entry in std::fs::read_dir(from).map_err(failed)?.flatten() {
            copy(&entry.path(), &to.join(entry.file_name()))?;
        }
        Ok(())
    } else {
        std::fs::copy(from, to).map(|_| ()).map_err(failed)
    }
}

fn size(dir: &Path) -> u64 {
    std::fs::read_dir(dir).into_iter().flatten().flatten().map(|entry| {
        let path = entry.path();
        if path.is_dir() { size(&path) } else { entry.metadata().map_or(0, |m| m.len()) }
    }).sum()
}

/// "12.3 MB": megabytes to one decimal, a half rounded up (as the script's toFixed(1) printed it).
pub fn megabytes(bytes: u64) -> String {
    let tenths = (bytes * 20 + 1_048_576) / (2 * 1_048_576);
    format!("{}.{} MB", tenths / 10, tenths % 10)
}

/// Lays the resources out; the line that says what went in.
pub fn lay_out(paths: &Paths) -> Result<String> {
    let meter_res = paths.root.join("crates").join("alogs-meter").join("res");
    let plugin_list = paths.root.join("crates").join("alogs-protocol").join("plugins.json");
    let resources = paths.krate().join("resources");
    let ocr_helper = paths.app_dir().join("ocr-helper");

    // each program's own cargo line, from the top of the repository (build_app.rs's PROGRAM_STEPS run the same from app/)
    let meter_exe = need(paths.release().join("alogs-meter.exe"), "build it with cargo build --release -p alogs-meter")?;
    let ocr_exe = need(ocr_helper.join("target").join("release").join("ocr-helper.exe"), "build it with cargo build --release --manifest-path app/ocr-helper/Cargo.toml")?;
    let sanctum_exe = need(paths.release().join("SanctumHelper.exe"), "build it with cargo build --release -p alogs-sanctum")?;
    let assets = sanctum_assets(paths)?;

    let meter = resources.join("meter");
    empty(&meter)?;
    copy(&meter_exe, &meter.join("alogs-meter.exe"))?;
    copy(&ocr_exe, &meter.join("ocr-helper.exe"))?;
    // the name models' licence (Apache-2.0)
    copy(&need(ocr_helper.join("model").join("LICENSE-model.txt"), "it comes with app/ocr-helper")?, &meter.join("LICENSE-model.txt"))?;
    for name in DATA_FILES {
        copy(&need(meter_res.join(name), "it comes with crates/alogs-meter/res")?, &meter.join(name))?;
    }
    copy(&need(plugin_list, "it comes with crates/alogs-protocol")?, &meter.join("plugins.json"))?;

    let sanctum = resources.join("sanctumhelper");
    empty(&sanctum)?;
    copy(&sanctum_exe, &sanctum.join("SanctumHelper.exe"))?;
    copy(&assets, &sanctum.join("Assets"))?;
    // its plug-in description: the version aLogs runs until a newer approved one is downloaded (plugin_host.rs)
    copy(&need(paths.root.join("crates").join("alogs-sanctum").join("plugin.json"), "it comes with crates/alogs-sanctum")?, &sanctum.join("plugin.json"))?;

    let vendor = resources.join("vendor");
    if vendor.exists() {
        std::fs::remove_dir_all(&vendor).map_err(|e| format!("{}: {e}", vendor.display()))?;
    }
    Ok(format!("resources: meter {}, sanctumhelper {} (Assets from {})", megabytes(size(&meter)), megabytes(size(&sanctum)), assets.display()))
}

pub fn run(paths: &Paths) -> Result<()> {
    println!("{}", lay_out(paths)?);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn megabytes_to_one_decimal_a_half_up() {
        assert_eq!(megabytes(0), "0.0 MB");
        assert_eq!(megabytes(1_048_576), "1.0 MB");
        assert_eq!(megabytes(52_428), "0.0 MB"); // 0.04999...
        assert_eq!(megabytes(52_429), "0.1 MB"); // just past 0.05
        assert_eq!(megabytes(2_359_296), "2.3 MB"); // 2.25 exactly: up, where rounding to even gives 2.2
        assert_eq!(megabytes(45 * 1_048_576 + 996_147), "45.9 MB"); // 45.94999...
        assert_eq!(megabytes(45 * 1_048_576 + 996_148), "46.0 MB"); // 45.95000...
    }

    /// A made-up checkout: what goes in, what is left alone, what is cleared, and what each missing piece says.
    #[test]
    fn lays_out_what_the_installer_carries() {
        let dir = std::env::temp_dir().join(format!("alogs-xtask-resources-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let paths = Paths::at(&dir);
        let put = |file: &str, text: &str| {
            let path = dir.join(file);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, text).unwrap();
        };
        put("target/release/alogs-meter.exe", "meter");
        assert!(lay_out(&paths).unwrap_err().ends_with("ocr-helper.exe is missing: build it with cargo build --release --manifest-path app/ocr-helper/Cargo.toml"));
        put("app/ocr-helper/target/release/ocr-helper.exe", "ocr");
        put("target/release/SanctumHelper.exe", "sanctum");
        assert!(lay_out(&paths).unwrap_err().starts_with("Sanctum Helper's Assets (its map art) aren't here: check out https://github.com/AniiLogs/SanctumHelper as SanctumHelper/"));
        put("SanctumHelper/app/SanctumHelper/Assets/layouts.json", "{}");
        put("SanctumHelper/app/SanctumHelper/Assets/maps/deep/a.png", "art");
        assert!(lay_out(&paths).unwrap_err().ends_with("LICENSE-model.txt is missing: it comes with app/ocr-helper"));
        put("app/ocr-helper/model/LICENSE-model.txt", "licence");
        for name in DATA_FILES {
            put(&format!("crates/alogs-meter/res/{name}"), name);
        }
        put("crates/alogs-protocol/plugins.json", "[]");
        put("crates/alogs-sanctum/plugin.json", "{}");
        // what an earlier build left: all of it goes, but for the .gitkeep files
        put("crates/alogs-app/resources/meter/.gitkeep", "");
        put("crates/alogs-app/resources/meter/old.exe", "old");
        put("crates/alogs-app/resources/meter/old/deep.txt", "old");
        put("crates/alogs-app/resources/sanctumhelper/.gitkeep", "");
        put("crates/alogs-app/resources/sanctumhelper/Assets/gone.png", "old");
        put("crates/alogs-app/resources/vendor/hidhide/driver.sys", "old");

        let line = lay_out(&paths).unwrap();
        assert_eq!(line, format!("resources: meter 0.0 MB, sanctumhelper 0.0 MB (Assets from {})", dir.join("SanctumHelper").join("app").join("SanctumHelper").join("Assets").display()));
        let mut found = Vec::new();
        fn walk(dir: &Path, under: &Path, found: &mut Vec<String>) {
            for entry in std::fs::read_dir(dir).unwrap().flatten() {
                let path = entry.path();
                if path.is_dir() { walk(&path, under, found) } else { found.push(path.strip_prefix(under).unwrap().to_string_lossy().replace('\\', "/")) }
            }
        }
        let resources = dir.join("crates/alogs-app/resources");
        walk(&resources, &resources, &mut found);
        found.sort();
        assert_eq!(found, [
            "meter/.gitkeep", "meter/LICENSE-model.txt", "meter/alogs-meter.exe", "meter/boss_break.json", "meter/boss_catalog.csv", "meter/boss_rush_cycles.json",
            "meter/boss_rush_grades.csv", "meter/game_words.json", "meter/ocr-helper.exe", "meter/plugins.json", "meter/xn_templates.json",
            "sanctumhelper/.gitkeep", "sanctumhelper/Assets/layouts.json", "sanctumhelper/Assets/maps/deep/a.png", "sanctumhelper/SanctumHelper.exe", "sanctumhelper/plugin.json",
        ]);
        assert_eq!(std::fs::read_to_string(resources.join("meter/ocr-helper.exe")).unwrap(), "ocr");
        assert_eq!(std::fs::read_to_string(resources.join("sanctumhelper/Assets/maps/deep/a.png")).unwrap(), "art");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
