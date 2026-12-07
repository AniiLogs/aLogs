//! `cargo xtask version-bump [patch|minor|major]` (npm run version:bump): bumps the patch version (0.1.0 -> 0.1.1)
//! everywhere the Rust build reads it, so every build installs as an upgrade over the previous one:
//! crates/alogs-app/tauri.conf.json (the installer and updater), crates/alogs-app/Cargo.toml, the workspace's
//! Cargo.toml (every other crate's version.workspace), the workspace crates in Cargo.lock, and app/package.json.
//! `minor` or `major` bumps those instead. Every file is checked before any is written, so a file not looking as
//! expected changes nothing. app/bump-version.mjs until Dec 2026.

use std::path::{Path, PathBuf};

use regex::Regex;
use serde_json::Value;

use crate::paths::Paths;
use crate::Result;

/// The files to write, each with its new text; nothing is written until all are known.
#[derive(Default)]
struct Writes(Vec<(PathBuf, String)>);

impl Writes {
    fn text(&self, file: &Path) -> Result<String> {
        match self.0.iter().find(|(path, _)| path == file) {
            Some((_, text)) => Ok(text.clone()),
            None => crate::read(file),
        }
    }
    fn set(&mut self, file: &Path, text: String) {
        match self.0.iter_mut().find(|(path, _)| path == file) {
            Some(entry) => entry.1 = text,
            None => self.0.push((file.to_path_buf(), text)),
        }
    }
    /// A file's text with a replacement that must happen (the first match), keeping its line endings. `to` is the
    /// new text for the match, given what the pattern's first group took.
    fn replace(&mut self, file: &Path, pattern: &str, current: &str, to: impl Fn(&str) -> String) -> Result<()> {
        let text = self.text(file)?;
        let regex = Regex::new(pattern).map_err(|e| e.to_string())?;
        let Some(found) = regex.captures(&text) else {
            return Err(format!("{}: no version {current} where it was expected ({pattern}); nothing changed", file.display()));
        };
        let whole = found.get(0).unwrap();
        let new = to(found.get(1).map_or("", |group| group.as_str()));
        self.set(file, format!("{}{new}{}", &text[..whole.start()], &text[whole.end()..]));
        Ok(())
    }
}

/// The version after `current`: its patch, minor or major number one up.
fn next_version(current: &str, part: &str) -> Result<String> {
    let numbers: Vec<u64> = current.split('.').map(|n| n.parse().map_err(|_| format!("the version {current:?} isn't three numbers"))).collect::<Result<_>>()?;
    let [major, minor, patch] = numbers[..] else { return Err(format!("the version {current:?} isn't three numbers")) };
    Ok(match part {
        "major" => format!("{}.0.0", major + 1),
        "minor" => format!("{major}.{}.0", minor + 1),
        "patch" => format!("{major}.{minor}.{}", patch + 1),
        other => return Err(format!("{other:?}: patch (the default), minor or major")),
    })
}

/// The names of the workspace's own crates: every folder in crates/ with a Cargo.toml.
fn workspace_crates(paths: &Paths) -> Result<Vec<String>> {
    let crates = paths.root.join("crates");
    let name = Regex::new(r#"(?m)^name = "([^"]+)""#).unwrap();
    let mut names = Vec::new();
    for entry in std::fs::read_dir(&crates).map_err(|e| format!("{}: {e}", crates.display()))?.flatten() {
        if let Ok(manifest) = std::fs::read_to_string(entry.path().join("Cargo.toml")) {
            names.extend(name.captures(&manifest).map(|found| found[1].to_string()));
        }
    }
    names.sort();
    Ok(names)
}

/// The bump, and the line that says what it did.
pub fn bump(paths: &Paths, part: &str) -> Result<String> {
    let mut conf: Value = crate::read_json(&paths.conf())?;
    let current = conf["version"].as_str().ok_or_else(|| format!("{}: no version", paths.conf().display()))?.to_string();
    let next = next_version(&current, part)?;
    let escaped = regex::escape(&current);
    let quoted = |before: &str| format!("{before}\"{next}\"");
    let mut writes = Writes::default();

    conf["version"] = Value::String(next.clone());
    writes.set(&paths.conf(), format!("{}\n", serde_json::to_string_pretty(&conf).expect("JSON")));
    writes.replace(&paths.krate().join("Cargo.toml"), &format!(r#"(?m)^(version = )"{escaped}""#), &current, quoted)?;
    // [workspace.package] version = "..." (the version line under that heading)
    writes.replace(&paths.root.join("Cargo.toml"), &format!(r#"(?m)^(\[workspace\.package\][^\[]*?^version = )"{escaped}""#), &current, quoted)?;
    // the workspace's own crates in Cargo.lock, so a --locked build agrees
    let names = workspace_crates(paths)?;
    for name in &names {
        let pattern = format!(r#"(?m)(^\[\[package\]\]\r?\nname = "{}"\r?\nversion = )"{escaped}""#, regex::escape(name));
        writes.replace(&paths.root.join("Cargo.lock"), &pattern, &current, quoted)?;
    }
    let package = paths.app_dir().join("package.json");
    let package_text = crate::read(&package)?;
    let mut json: Value = serde_json::from_str(&package_text).map_err(|e| format!("{}: {e}", package.display()))?;
    json["version"] = Value::String(next.clone());
    let out = format!("{}\n", serde_json::to_string_pretty(&json).expect("JSON"));
    writes.set(&package, if package_text.contains("\r\n") { out.replace('\n', "\r\n") } else { out });

    for (file, text) in &writes.0 {
        crate::write(file, text)?;
    }
    Ok(format!("version {current} -> {next} ({} workspace crates in Cargo.lock)", names.len()))
}

pub fn run(paths: &Paths, args: &[String]) -> Result<()> {
    println!("{}", bump(paths, args.first().map_or("patch", String::as_str))?);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn next_versions() {
        assert_eq!(next_version("0.1.39", "patch").unwrap(), "0.1.40");
        assert_eq!(next_version("0.1.39", "minor").unwrap(), "0.2.0");
        assert_eq!(next_version("0.1.39", "major").unwrap(), "1.0.0");
        assert!(next_version("0.1", "patch").is_err() && next_version("0.1.x", "patch").is_err() && next_version("0.1.39", "tiny").is_err());
    }

    /// A copy of this checkout's own version files in a folder of its own.
    fn copy_of_the_version_files(name: &str) -> Paths {
        let (here, dir) = (Paths::here(), std::env::temp_dir().join(format!("alogs-xtask-{name}-{}", std::process::id())));
        let _ = std::fs::remove_dir_all(&dir);
        let mut files = vec!["Cargo.toml".to_string(), "Cargo.lock".into(), "app/package.json".into(), "crates/alogs-app/tauri.conf.json".into()];
        for entry in std::fs::read_dir(here.root.join("crates")).unwrap().flatten() {
            if entry.path().join("Cargo.toml").is_file() {
                files.push(format!("crates/{}/Cargo.toml", entry.file_name().to_string_lossy()));
            }
        }
        for file in files {
            std::fs::create_dir_all(dir.join(&file).parent().unwrap()).unwrap();
            std::fs::copy(here.root.join(&file), dir.join(&file)).unwrap();
        }
        Paths::at(dir)
    }

    /// On a copy of this checkout's files: only the version changes, in every place a build reads it, and the rest
    /// of each file stays as it was, byte for byte.
    #[test]
    fn bumps_every_place_and_nothing_else() {
        let (here, copy) = (Paths::here(), copy_of_the_version_files("bump"));
        let current = here.version().unwrap();
        let next = next_version(&current, "patch").unwrap();
        let line = bump(&copy, "patch").unwrap();
        let crates = workspace_crates(&here).unwrap();
        assert_eq!(line, format!("version {current} -> {next} ({} workspace crates in Cargo.lock)", crates.len()));
        assert!(crates.contains(&"alogs-app".to_string()) && crates.contains(&"xtask".to_string()));
        assert_eq!(copy.version().unwrap(), next);
        // how many times the version was written in each file, and that nothing else moved
        let changed = |file: &str| {
            let (before, after) = (crate::read(&here.root.join(file)).unwrap(), crate::read(&copy.root.join(file)).unwrap());
            let (old, new): (Vec<&str>, Vec<&str>) = (before.split('\n').collect(), after.split('\n').collect());
            assert_eq!(old.len(), new.len(), "{file}: lines");
            let differing: Vec<(&str, &str)> = old.into_iter().zip(new).filter(|(a, b)| a != b).collect();
            for (a, b) in &differing {
                assert_eq!(a.replace(&format!("\"{current}\""), &format!("\"{next}\"")), *b, "{file}");
            }
            differing.len()
        };
        assert_eq!(changed("crates/alogs-app/tauri.conf.json"), 1);
        assert_eq!(changed("crates/alogs-app/Cargo.toml"), 1);
        assert_eq!(changed("Cargo.toml"), 1);
        assert_eq!(changed("app/package.json"), 1);
        assert_eq!(changed("Cargo.lock"), crates.len(), "one entry a workspace crate");
        // the next bump finds every place again, and a minor bump starts the patch number over
        assert!(bump(&copy, "minor").unwrap().starts_with(&format!("version {next} -> ")));
        assert!(copy.version().unwrap().ends_with(".0"));
        let _ = std::fs::remove_dir_all(&copy.root);
    }

    /// A file that doesn't look as expected stops the bump before anything is written.
    #[test]
    fn a_file_without_the_version_changes_nothing() {
        let copy = copy_of_the_version_files("bump-stop");
        let lock = copy.root.join("Cargo.lock");
        let text = crate::read(&lock).unwrap().replace("name = \"alogs-meter\"\nversion = ", "name = \"alogs-meter\"\nversion  = ");
        std::fs::write(&lock, &text).unwrap();
        let before = copy.version().unwrap();
        let error = bump(&copy, "patch").unwrap_err();
        assert!(error.contains("Cargo.lock") && error.contains("nothing changed"), "{error}");
        assert_eq!(copy.version().unwrap(), before);
        assert!(crate::read(&copy.root.join("Cargo.toml")).unwrap().contains(&format!("version = \"{before}\"")));
        let _ = std::fs::remove_dir_all(&copy.root);
    }
}
