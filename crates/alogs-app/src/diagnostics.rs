//! Sanctum Helper's diagnostic pictures in Report a problem. With its "Save screenshots when matching fails" switch on
//! (Sanctum Helper page › Detection › Troubleshooting), Sanctum Helper keeps the minimap pictures it couldn't place you
//! on in `<its folder>/debug`. A report then carries the newest of them (as many as fit DEBUG_BUDGET) as
//! `sanctum/debug.zip`. Once the report is sent, those pictures are deleted from that folder and the zip stays in
//! `<aLogs data>/diagnostics`, until it is older than the days the player chose (settings.sanctum.diagnostics_keep_days;
//! 0 keeps them). With the switch off nothing is added and nothing is deleted. Diagnostic mode for plug-ins (General
//! Settings › Performance › Diagnostics) turns it on too.

use serde_json::Value;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

/// The most the pictures may add to a report (the whole report stays under its own limit, collect_logs_inner).
pub const DEBUG_BUDGET: u64 = 4_000_000;
/// The last part of Sanctum Helper's info.txt that goes with them (its line for each picture: scores and places).
const INFO_TAIL: usize = 200_000;
/// Days a sent zip is kept when the player hasn't chosen.
pub const KEEP_DAYS_DEFAULT: u64 = 14;
const ZIP_PREFIX: &str = "sanctum-debug-";

/// What the last report added: the pictures in it and the zip, waiting for the report to be sent.
static PENDING: Mutex<Option<(Vec<PathBuf>, Vec<u8>)>> = Mutex::new(None);

/// Sanctum Helper's "Save screenshots when matching fails" (its settings.json, SaveDebugFrames).
pub fn frames_on(sh: &Path) -> bool {
    std::fs::read_to_string(sh.join("settings.json"))
        .ok()
        .and_then(|t| serde_json::from_str::<Value>(&t).ok())
        .and_then(|v| v["SaveDebugFrames"].as_bool())
        .unwrap_or(false)
}

/// The newest pictures in `dir` that fit `budget`, with the end of its info.txt: the zip and the pictures in it.
/// None without any picture.
pub fn zip_frames(dir: &Path, budget: u64) -> Option<(Vec<u8>, Vec<PathBuf>)> {
    let mut pics: Vec<(std::time::SystemTime, PathBuf, u64)> = std::fs::read_dir(dir)
        .ok()?
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().and_then(|x| x.to_str()).is_some_and(|x| ["png", "jpg", "jpeg"].contains(&x.to_ascii_lowercase().as_str())))
        .filter_map(|p| {
            let m = std::fs::metadata(&p).ok()?;
            Some((m.modified().ok()?, p, m.len()))
        })
        .collect();
    pics.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| b.1.cmp(&a.1)));
    let info = std::fs::read(dir.join("info.txt")).ok().map(|b| b[b.len().saturating_sub(INFO_TAIL)..].to_vec());
    let mut used = info.as_ref().map_or(0, |b| b.len() as u64);
    let mut taken = vec![];
    for (_, p, size) in pics {
        if used + size > budget {
            continue; // a smaller one may still fit
        }
        used += size;
        taken.push(p);
    }
    if taken.is_empty() {
        return None;
    }
    // pictures are already compressed: stored as they are
    let stored = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    for p in &taken {
        let bytes = std::fs::read(p).ok()?;
        zip.start_file(p.file_name()?.to_string_lossy(), stored).ok()?;
        zip.write_all(&bytes).ok()?;
    }
    if let Some(info) = info {
        let text = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
        zip.start_file("info.txt", text).ok()?;
        zip.write_all(&info).ok()?;
    }
    Some((zip.finish().ok()?.into_inner(), taken))
}

/// For a report being made: the zip to add (None with both switches off or no pictures), remembered until it's sent.
/// `all`: Diagnostic mode for all of our plug-ins is on (plugin_host::diagnostic_mode), the other switch that counts.
pub fn for_report(sh: &Path, all: bool) -> Option<Vec<u8>> {
    *PENDING.lock().unwrap() = None;
    if !frames_on(sh) && !all {
        return None;
    }
    let (bytes, taken) = zip_frames(&sh.join("debug"), DEBUG_BUDGET)?;
    *PENDING.lock().unwrap() = Some((taken, bytes.clone()));
    Some(bytes)
}

/// The report didn't take the zip (no room left in it): nothing to delete when it's sent.
pub fn left_out() {
    *PENDING.lock().unwrap() = None;
}

/// The report went: its pictures are deleted, its zip kept in `<data>/diagnostics`, and old zips cleared.
pub fn report_sent(data: &Path, keep_days: u64, now_s: u64) {
    if let Some((taken, bytes)) = PENDING.lock().unwrap().take() {
        let dir = data.join("diagnostics");
        if std::fs::create_dir_all(&dir).is_ok() {
            let _ = std::fs::write(dir.join(format!("{ZIP_PREFIX}{now_s}.zip")), bytes);
        }
        for p in taken {
            let _ = std::fs::remove_file(p);
        }
    }
    prune(&data.join("diagnostics"), keep_days, now_s);
}

/// Sent zips older than `keep_days` (by the time in their name) are deleted; 0 keeps them all.
pub fn prune(dir: &Path, keep_days: u64, now_s: u64) {
    if keep_days == 0 {
        return;
    }
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    for p in entries.flatten().map(|e| e.path()) {
        let name = p.file_name().and_then(|n| n.to_str()).unwrap_or("");
        let at = name.strip_prefix(ZIP_PREFIX).and_then(|r| r.strip_suffix(".zip")).and_then(|s| s.parse::<u64>().ok());
        if at.is_some_and(|at| now_s.saturating_sub(at) > keep_days * 86_400) {
            let _ = std::fs::remove_file(&p);
        }
    }
}

/// The player's choice (General settings' sanctum.diagnostics_keep_days), else KEEP_DAYS_DEFAULT.
pub fn keep_days(settings: &Value) -> u64 {
    settings["sanctum"]["diagnostics_keep_days"].as_u64().unwrap_or(KEEP_DAYS_DEFAULT)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dir(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("alogs-diag-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn the_newest_pictures_that_fit_go_in() {
        let d = dir("fit");
        for (i, size) in [(1, 600), (2, 600), (3, 600)] {
            std::fs::write(d.join(format!("{i}.png")), vec![7u8; size]).unwrap();
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        std::fs::write(d.join("info.txt"), "line\n").unwrap();
        let (zip, taken) = zip_frames(&d, 1300).unwrap();
        let names: Vec<_> = taken.iter().map(|p| p.file_name().unwrap().to_string_lossy().into_owned()).collect();
        assert_eq!(names, ["3.png", "2.png"], "the two newest fit, the oldest doesn't");
        let mut z = zip::ZipArchive::new(std::io::Cursor::new(zip)).unwrap();
        assert!(z.by_name("info.txt").is_ok() && z.by_name("3.png").is_ok() && z.by_name("1.png").is_err());
        assert!(zip_frames(&dir("empty"), 1300).is_none(), "no pictures, no zip");
    }

    #[test]
    fn only_with_the_switch_on_and_deleted_once_sent() {
        let sh = dir("sh");
        let data = dir("data");
        std::fs::create_dir_all(sh.join("debug")).unwrap();
        std::fs::write(sh.join("debug").join("a.png"), [1u8; 10]).unwrap();
        std::fs::write(sh.join("settings.json"), r#"{"SaveDebugFrames": false}"#).unwrap();
        assert!(for_report(&sh, false).is_none(), "switch off: nothing added");
        report_sent(&data, 14, 1_800_000_000);
        assert!(sh.join("debug").join("a.png").exists(), "switch off: nothing deleted");
        assert!(for_report(&sh, true).is_some(), "Diagnostic mode for all plug-ins counts as well");
        std::fs::write(sh.join("settings.json"), r#"{"SaveDebugFrames": true}"#).unwrap();
        assert!(for_report(&sh, false).is_some());
        report_sent(&data, 14, 1_800_000_000);
        assert!(!sh.join("debug").join("a.png").exists(), "sent: the picture is gone");
        assert!(data.join("diagnostics").join("sanctum-debug-1800000000.zip").exists(), "and its zip kept");
    }

    #[test]
    fn old_zips_go_after_the_chosen_days() {
        let d = dir("prune");
        let day = 86_400;
        let now = 1_800_000_000;
        for age in [1, 13, 15] {
            std::fs::write(d.join(format!("sanctum-debug-{}.zip", now - age * day)), b"z").unwrap();
        }
        std::fs::write(d.join("other.zip"), b"z").unwrap();
        prune(&d, 0, now);
        assert_eq!(std::fs::read_dir(&d).unwrap().count(), 4, "0 keeps them all");
        prune(&d, 14, now);
        let mut left: Vec<_> = std::fs::read_dir(&d).unwrap().flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect();
        left.sort();
        assert_eq!(left, [format!("other.zip"), format!("sanctum-debug-{}.zip", now - 13 * day), format!("sanctum-debug-{}.zip", now - day)]);
        assert_eq!(keep_days(&serde_json::json!({})), KEEP_DAYS_DEFAULT);
        assert_eq!(keep_days(&serde_json::json!({"sanctum": {"diagnostics_keep_days": 30}})), 30);
    }
}
