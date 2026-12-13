//! `cargo xtask resources`: lays out what the Rust app's installer carries, after the programs are built (the OCR
//! helper, the meter: build_app.rs's PROGRAM_STEPS) and before `tauri build`. All of it is git-ignored and replaced
//! as a whole on every build:
//!   crates/alogs-app/resources/meter          alogs-meter.exe, ocr-helper.exe and its model's licence, the meter's
//!                                             data files (crates/alogs-meter/res) and the list of plug-ins
//!                                             (crates/alogs-protocol/plugins.json, the one copy the meter and the app
//!                                             also build in)
//!   crates/alogs-app/resources/plugins        the default plug-ins (DEFAULT_PLUGINS: Sanctum Helper and Aniimo Outings,
//!                                             installed and on out of the box): each
//!                                             one's newest approved release zip and the signed list that approved
//!                                             them, downloaded and checked (plugin.rs bundle_approved); aLogs installs
//!                                             them into its plug-ins folder at its start. Sanctum Helper's code lives
//!                                             in github.com/AniiLogs/SanctumHelper; nothing of it is built here.
//! (resources/vendor, HidHide's driver for the controller blocking earlier versions had, is gone: its folder is
//! removed so an older build's copy never ships)
//! The UI's pictures are tracked where the UI uses them (crates/alogs-app/ui/img): nothing to copy.
//! app/resources.mjs until Dec 2026.

use std::path::{Path, PathBuf};

use crate::paths::Paths;
use crate::Result;

const DATA_FILES: [&str; 6] = [
    "boss_catalog.csv", "boss_rush_grades.csv", "boss_rush_cycles.json", "xn_templates.json", "boss_break.json",
    "game_words.json",   // the game's words in its 13 languages (cargo xtask game-words)
];

fn need(file: PathBuf, how: &str) -> Result<PathBuf> {
    if file.exists() { Ok(file) } else { Err(format!("{} is missing: {how}", file.display())) }
}

/// A folder emptied (the .gitkeep that keeps it in git stays).
pub(crate) fn empty(dir: &Path) -> Result<()> {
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
    lay_out_from(paths, &crate::plugin::list_source(), &crate::plugin::list_pubkey(paths)?)
}

/// lay_out, with the approved list read from `list` and checked with `pubkey`.
fn lay_out_from(paths: &Paths, list: &str, pubkey: &str) -> Result<String> {
    let meter_res = paths.root.join("crates").join("alogs-meter").join("res");
    let plugin_list = paths.root.join("crates").join("alogs-protocol").join("plugins.json");
    let resources = paths.krate().join("resources");
    let ocr_helper = paths.app_dir().join("ocr-helper");

    // each program's own cargo line, from the top of the repository (build_app.rs's PROGRAM_STEPS run the same from app/)
    let meter_exe = need(paths.release().join("alogs-meter.exe"), "build it with cargo build --release -p alogs-meter")?;
    let ocr_exe = need(ocr_helper.join("target").join("release").join("ocr-helper.exe"), "build it with cargo build --release --manifest-path app/ocr-helper/Cargo.toml")?;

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

    // the default plug-ins (Sanctum Helper): their newest approved release zips and the list that approved them, which
    // aLogs installs into its plug-ins folder at its start (plugin_host.rs seed_from_installer)
    let plugins = resources.join("plugins");
    empty(&plugins)?;
    let (bundled, issued) = crate::plugin::bundle_approved(paths, &DEFAULT_PLUGINS, &plugins, list, pubkey)?;
    // (until 10 Dec 2026 the installer carried Sanctum Helper unpacked: an older build's copy never ships)
    let old = resources.join("sanctumhelper");
    if old.exists() {
        std::fs::remove_dir_all(&old).map_err(|e| format!("{}: {e}", old.display()))?;
    }

    let vendor = resources.join("vendor");
    if vendor.exists() {
        std::fs::remove_dir_all(&vendor).map_err(|e| format!("{}: {e}", vendor.display()))?;
    }
    let bundled: Vec<String> = bundled.iter().map(|(id, version)| format!("{id} {version}")).collect();
    Ok(format!("resources: meter {}, plugins: {} {} (approved list of {issued})", megabytes(size(&meter)), bundled.join(", "), megabytes(size(&plugins))))
}

/// The default plug-ins the installer carries, each installed and on out of the box (a player can switch it off):
/// Sanctum Helper, and Aniimo Outings (owner, 13 Dec 2026: "it should be included in aLogs, let's have it defaulted to
/// on"). Each must be on the approved list, or the build stops.
pub const DEFAULT_PLUGINS: [&str; 2] = ["sanctum", "aniimo-outings"];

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
        std::fs::create_dir_all(&dir).unwrap();
        // Sanctum Helper's approved release, on a list signed by a throwaway key
        let (key, pubkey) = crate::sign::tests::test_key(&dir);
        put("release/sanctum/plugin.json", r#"{"id": "sanctum", "name": "Sanctum Helper", "version": "1.0.0", "page": "sanctum",
            "needs": ["capture"], "notices": {"sanctum": null}, "min_alogs": "0.1.40", "updates": "approved",
            "exe": "SanctumHelper.exe", "args": ["--hosted"], "switch": "/sanctum/enabled", "default": true}"#);
        put("release/sanctum/SanctumHelper.exe", "sanctum");
        put("release/sanctum/Assets/layouts.json", "{}");
        put("release/sanctum/Assets/maps/deep/a.png", "art");
        let zip = dir.join("release/sanctum-1.0.0.zip");
        alogs_plugins::package::pack(&dir.join("release/sanctum"), &zip).unwrap();
        let list_file = dir.join("web/approved.json");
        crate::plugin::approve("sanctum", "1.0.0", zip.to_str().unwrap(), Some(zip.to_str().unwrap()), &list_file, &key, &pubkey, 1).unwrap();
        let list = list_file.to_string_lossy().into_owned();
        let lay_out = |paths: &Paths| lay_out_from(paths, &list, &pubkey);
        // every default plug-in must be on the list: one that isn't stops the build
        put("target/release/alogs-meter.exe", "meter");
        put("app/ocr-helper/target/release/ocr-helper.exe", "ocr");
        put("app/ocr-helper/model/LICENSE-model.txt", "licence");
        for name in DATA_FILES {
            put(&format!("crates/alogs-meter/res/{name}"), name);
        }
        put("crates/alogs-protocol/plugins.json", "[]");
        assert!(lay_out(&paths).unwrap_err().contains("aniimo-outings isn't on the approved list"));
        // and on out of the box
        let outings = |default: bool| format!(r#"{{"id": "aniimo-outings", "name": "Aniimo Outings", "version": "0.1.0", "page": "page/index.html",
            "needs": ["capture"], "min_alogs": "0.1.40", "updates": "approved", "exe": "aniimo-outings.exe", "default": {default}}}"#);
        put("release/aniimo-outings/plugin.json", &outings(false));
        put("release/aniimo-outings/aniimo-outings.exe", "outings");
        put("release/aniimo-outings/page/index.html", "<p>outings</p>");
        let outings_zip = dir.join("release/aniimo-outings-0.1.0.zip");
        alogs_plugins::package::pack(&dir.join("release/aniimo-outings"), &outings_zip).unwrap();
        crate::plugin::approve("aniimo-outings", "0.1.0", outings_zip.to_str().unwrap(), Some(outings_zip.to_str().unwrap()), &list_file, &key, &pubkey, 2).unwrap();
        assert!(lay_out(&paths).unwrap_err().contains("a default plug-in is on out of the box"));
        put("release/aniimo-outings/plugin.json", &outings(true));
        let _ = std::fs::remove_file(&outings_zip);
        alogs_plugins::package::pack(&dir.join("release/aniimo-outings"), &outings_zip).unwrap();
        crate::plugin::approve("aniimo-outings", "0.1.0", outings_zip.to_str().unwrap(), Some(outings_zip.to_str().unwrap()), &list_file, &key, &pubkey, 3).unwrap();
        let _ = std::fs::remove_dir_all(dir.join("target/plugin-cache"));
        for file in ["target/release/alogs-meter.exe", "app/ocr-helper/target/release/ocr-helper.exe", "app/ocr-helper/model/LICENSE-model.txt"] {
            std::fs::remove_file(dir.join(file)).unwrap();
        }

        put("target/release/alogs-meter.exe", "meter");
        assert!(lay_out(&paths).unwrap_err().ends_with("ocr-helper.exe is missing: build it with cargo build --release --manifest-path app/ocr-helper/Cargo.toml"));
        put("app/ocr-helper/target/release/ocr-helper.exe", "ocr");
        assert!(lay_out(&paths).unwrap_err().ends_with("LICENSE-model.txt is missing: it comes with app/ocr-helper"));
        put("app/ocr-helper/model/LICENSE-model.txt", "licence");
        for name in DATA_FILES {
            put(&format!("crates/alogs-meter/res/{name}"), name);
        }
        put("crates/alogs-protocol/plugins.json", "[]");
        // what an earlier build left: all of it goes, but for the .gitkeep files
        put("crates/alogs-app/resources/meter/.gitkeep", "");
        put("crates/alogs-app/resources/meter/old.exe", "old");
        put("crates/alogs-app/resources/meter/old/deep.txt", "old");
        put("crates/alogs-app/resources/plugins/.gitkeep", "");
        put("crates/alogs-app/resources/plugins/old-0.9.0.zip", "old");
        put("crates/alogs-app/resources/sanctumhelper/SanctumHelper.exe", "an older build's unpacked copy");
        put("crates/alogs-app/resources/vendor/hidhide/driver.sys", "old");

        // a list signed by another key isn't taken
        let other = dir.join("other");
        std::fs::create_dir_all(&other).unwrap();
        let (_, other_pubkey) = crate::sign::tests::test_key(&other);
        assert!(lay_out_from(&paths, &list, &other_pubkey).unwrap_err().contains("isn't the owner's"));

        let line = lay_out(&paths).unwrap();
        assert_eq!(line, "resources: meter 0.0 MB, plugins: sanctum 1.0.0, aniimo-outings 0.1.0 0.0 MB (approved list of 3)");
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
            "plugins/.gitkeep", "plugins/aniimo-outings-0.1.0.zip", "plugins/aniimo-outings.release.json", "plugins/approved.json",
            "plugins/approved.json.sig", "plugins/sanctum-1.0.0.zip", "plugins/sanctum.release.json",
        ]);
        assert_eq!(std::fs::read_to_string(resources.join("meter/ocr-helper.exe")).unwrap(), "ocr");
        assert_eq!(std::fs::read(resources.join("plugins/sanctum-1.0.0.zip")).unwrap(), std::fs::read(&zip).unwrap(), "the release zip itself");
        assert_eq!(std::fs::read(resources.join("plugins/approved.json")).unwrap(), std::fs::read(&list_file).unwrap());
        // a download that isn't the one the list names: refused (the cache and the address both hold the changed one)
        std::fs::write(&zip, b"changed").unwrap();
        let _ = std::fs::remove_dir_all(dir.join("target/plugin-cache"));
        assert!(lay_out(&paths).unwrap_err().contains("doesn't match the approved list"));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
