//! `cargo xtask clean-installers` (npm run clean:installers), after a build: names this version's new installer (and
//! its update signature) as the test build the build numbered (aLogs_0.1.28_RC3_x64-setup.exe + .sig) and deletes
//! every other installer in the workspace's target/release/bundle/nsis, so only the newest one is left. The release
//! and betas upload the newest RC under their own download names. app/clean-installers.mjs until Dec 2026.

use serde_json::Value;

use crate::paths::Paths;
use crate::Result;

/// Names the new installer and removes the others; the lines that say what was done.
pub fn clean(paths: &Paths) -> Result<Vec<String>> {
    let version = paths.version()?;
    let dir = paths.nsis();
    let failed = |what: &std::path::Path, e: std::io::Error| format!("{}: {e}", what.display());
    let built = dir.join(format!("aLogs_{version}_x64-setup.exe"));
    let mut lines = Vec::new();
    let mut keep = None;
    if built.exists() {
        let info: Value = if paths.build_json().exists() { crate::read_json(&paths.build_json())? } else { Value::Null };
        // the number this build was given; a build made without one takes the next
        let rc = match info["rc"].as_u64().filter(|&rc| rc > 0 && info["version"] == version.as_str()) {
            Some(rc) => rc,
            None => paths.last_rc(&version) + 1,
        };
        crate::write(&paths.counter(&version), &rc.to_string())?; // the RC numbers of a version keep counting up
        let name = format!("aLogs_{version}_RC{rc}_x64-setup.exe");
        std::fs::rename(&built, dir.join(&name)).map_err(|e| failed(&built, e))?;
        let signature = dir.join(format!("aLogs_{version}_x64-setup.exe.sig"));
        if signature.exists() {
            std::fs::rename(&signature, dir.join(format!("{name}.sig"))).map_err(|e| failed(&signature, e))?;
        }
        lines.push(format!("test build: {name}"));
        keep = Some(name);
    }
    let names: Vec<String> = std::fs::read_dir(&dir).into_iter().flatten().flatten().map(|entry| entry.file_name().to_string_lossy().into_owned()).collect();
    for name in names {
        let installer = name.ends_with("-setup.exe") || name.ends_with("-setup.exe.sig");
        let kept = keep.as_ref().is_some_and(|keep| name == *keep || name == format!("{keep}.sig"));
        // with no new build, this version's installers stay: only other versions' go
        if installer && !kept && (keep.is_some() || !name.contains(&format!("_{version}_"))) {
            let file = dir.join(&name);
            std::fs::remove_file(&file).map_err(|e| failed(&file, e))?;
            lines.push(format!("removed old installer {name}"));
        }
    }
    Ok(lines)
}

pub fn run(paths: &Paths) -> Result<()> {
    for line in clean(paths)? {
        println!("{line}");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn checkout(name: &str) -> (Paths, std::path::PathBuf) {
        let dir = std::env::temp_dir().join(format!("alogs-xtask-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let paths = Paths::at(&dir);
        std::fs::create_dir_all(paths.nsis()).unwrap();
        std::fs::create_dir_all(paths.krate()).unwrap();
        std::fs::write(paths.conf(), r#"{"version": "0.1.39"}"#).unwrap();
        let nsis = paths.nsis();
        (paths, nsis)
    }
    fn names(dir: &std::path::Path) -> Vec<String> {
        let mut names: Vec<String> = std::fs::read_dir(dir).unwrap().flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect();
        names.sort();
        names
    }

    /// A new build: named by the RC it was built as, the counter moved on, every other installer gone.
    #[test]
    fn the_new_build_is_named_and_the_others_go() {
        let (paths, nsis) = checkout("installers-new");
        for name in ["aLogs_0.1.39_x64-setup.exe", "aLogs_0.1.39_x64-setup.exe.sig", "aLogs_0.1.39_RC10_x64-setup.exe", "aLogs_0.1.39_RC10_x64-setup.exe.sig",
            "aLogs_0.1.38_RC3_x64-setup.exe", "aLogs_0.1.39_preview-RC9000_x64-setup.exe", "notes.txt"] {
            std::fs::write(nsis.join(name), name).unwrap();
        }
        std::fs::write(paths.build_json(), r#"{"version":"0.1.39","rc":12,"beta":10}"#).unwrap();
        let lines = clean(&paths).unwrap();
        assert_eq!(lines[0], "test build: aLogs_0.1.39_RC12_x64-setup.exe");
        let mut removed = lines[1..].to_vec();
        removed.sort();
        assert_eq!(removed, ["removed old installer aLogs_0.1.38_RC3_x64-setup.exe", "removed old installer aLogs_0.1.39_RC10_x64-setup.exe",
            "removed old installer aLogs_0.1.39_RC10_x64-setup.exe.sig", "removed old installer aLogs_0.1.39_preview-RC9000_x64-setup.exe"]);
        assert_eq!(names(&nsis), ["aLogs_0.1.39_RC12_x64-setup.exe", "aLogs_0.1.39_RC12_x64-setup.exe.sig", "notes.txt"]);
        assert_eq!(std::fs::read_to_string(nsis.join("aLogs_0.1.39_RC12_x64-setup.exe")).unwrap(), "aLogs_0.1.39_x64-setup.exe", "the new build, renamed");
        assert_eq!(std::fs::read_to_string(paths.counter("0.1.39")).unwrap(), "12");
        assert_eq!(paths.last_rc("0.1.39"), 12);
        let _ = std::fs::remove_dir_all(&paths.root);
    }

    /// A build made without a number (no build.json, or another version's) takes the next one past the counter.
    #[test]
    fn a_build_without_a_number_takes_the_next() {
        let (paths, nsis) = checkout("installers-next");
        std::fs::write(nsis.join("aLogs_0.1.39_x64-setup.exe"), "new").unwrap();
        std::fs::create_dir_all(paths.bundle()).unwrap();
        std::fs::write(paths.counter("0.1.39"), "7").unwrap();
        std::fs::write(paths.build_json(), r#"{"version":"0.1.38","rc":40}"#).unwrap();
        assert_eq!(clean(&paths).unwrap(), ["test build: aLogs_0.1.39_RC8_x64-setup.exe"]);
        assert_eq!(names(&nsis), ["aLogs_0.1.39_RC8_x64-setup.exe"]);
        let _ = std::fs::remove_dir_all(&paths.root);
    }

    /// Nothing new built: this version's installers stay, other versions' go.
    #[test]
    fn without_a_new_build_only_other_versions_go() {
        let (paths, nsis) = checkout("installers-none");
        for name in ["aLogs_0.1.39_RC10_x64-setup.exe", "aLogs_0.1.39_RC10_x64-setup.exe.sig", "aLogs_0.1.38_RC3_x64-setup.exe", "aLogs_0.1.38_RC3_x64-setup.exe.sig"] {
            std::fs::write(nsis.join(name), name).unwrap();
        }
        let mut lines = clean(&paths).unwrap();
        lines.sort();
        assert_eq!(lines, ["removed old installer aLogs_0.1.38_RC3_x64-setup.exe", "removed old installer aLogs_0.1.38_RC3_x64-setup.exe.sig"]);
        assert_eq!(names(&nsis), ["aLogs_0.1.39_RC10_x64-setup.exe", "aLogs_0.1.39_RC10_x64-setup.exe.sig"]);
        assert!(!paths.counter("0.1.39").exists());
        // and no installer folder at all is nothing to do
        std::fs::remove_dir_all(&nsis).unwrap();
        assert!(clean(&paths).unwrap().is_empty());
        let _ = std::fs::remove_dir_all(&paths.root);
    }
}
