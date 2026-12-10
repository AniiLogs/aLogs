//! `cargo xtask sanctum-mirror [<checkout>] [--check]`: Sanctum Helper's code, as aLogs builds it, into a checkout of
//! github.com/AniiLogs/SanctumHelper (default: SanctumHelper/ at the top of this repository), so that repository shows
//! the code that runs (owner, 10 Dec 2026: "Mirror aLogs' code"). Sanctum Helper is built from aLogs
//! (crates/alogs-sanctum, `cargo build --release -p alogs-sanctum`); the mirror carries it with the aLogs crates it uses,
//! a workspace Cargo.toml and Cargo.lock taken from aLogs', so `cargo build --release -p alogs-sanctum` works there too.
//! The layouts, map art and data tools stay where they are in that repository (aLogs' build reads them from there).
//!
//! It mirrors: every file under each crate is copied, files no longer in aLogs are removed, `target/` is never touched.
//! With `--check` it only says what would change. Commit and open the pull request in the Sanctum Helper checkout.

use crate::paths::Paths;
use crate::Result;
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

/// alogs-sanctum and the aLogs crates it builds with (its path dependencies, and theirs), and alogs-plugins, whose
/// `plugin-pack` packs its download there (that repository's build workflow).
const CRATES: &[&str] = &["alogs-sanctum", "alogs-pil", "alogs-capture", "alogs-gamedata", "alogs-pyval", "alogs-i18n", "alogs-plugins"];

pub fn run(paths: &Paths, args: &[String]) -> Result<()> {
    let check = args.iter().any(|a| a == "--check");
    if let Some(other) = args.iter().find(|a| a.starts_with("--") && *a != "--check") {
        return Err(format!("{other:?}: cargo xtask sanctum-mirror [<checkout>] [--check]"));
    }
    let dest = args.iter().find(|a| !a.starts_with("--")).map(PathBuf::from).unwrap_or_else(|| paths.root.join("SanctumHelper"));
    if !dest.join(".git").exists() {
        return Err(format!("{} isn't a checkout of github.com/AniiLogs/SanctumHelper", dest.display()));
    }
    let mut changes = Vec::new();
    for name in CRATES {
        let from = paths.root.join("crates").join(name);
        if !from.join("Cargo.toml").exists() {
            return Err(format!("{} not found: the crate list here is out of date", from.display()));
        }
        mirror_dir(&from, &dest.join("crates").join(name), check, &mut changes)?;
    }
    let manifest = workspace_manifest(&read(&paths.root.join("Cargo.toml"))?)?;
    put(&dest.join("Cargo.toml"), manifest.as_bytes(), check, &mut changes)?;
    put(&dest.join("Cargo.lock"), &fs::read(paths.root.join("Cargo.lock")).map_err(|e| format!("Cargo.lock: {e}"))?, check, &mut changes)?;
    let commit = Command::new("git").arg("-C").arg(&paths.root).args(["rev-parse", "HEAD"]).output().ok()
        .filter(|o| o.status.success()).map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string()).unwrap_or_else(|| "?".into());
    let note = format!("The code here is a mirror of Sanctum Helper as aLogs builds it (github.com/AniiLogs/aLogs, crates/alogs-sanctum and \
                        the aLogs crates it uses), written by `cargo xtask sanctum-mirror` in aLogs.\nMirrored from aLogs commit {commit}.\n\
                        Change the code in aLogs, then mirror it here; the layouts, map art and tools in app/ and tools/ belong to this repository.\n");
    // the commit line changes on every mirror; only write it when something else did
    if !changes.is_empty() {
        put(&dest.join("MIRROR.md"), note.as_bytes(), check, &mut changes)?;
    }
    if changes.is_empty() {
        println!("{}: the mirror already matches aLogs", dest.display());
    } else {
        for c in &changes {
            println!("{}{c}", if check { "would " } else { "" });
        }
        println!("{} file(s) {} in {}", changes.len(), if check { "would change" } else { "changed" }, dest.display());
    }
    Ok(())
}

/// aLogs' Cargo.toml for the mirror: the same workspace settings, its members only the mirrored crates.
fn workspace_manifest(root: &str) -> Result<String> {
    let mut out = String::from("# Written by `cargo xtask sanctum-mirror` in aLogs (github.com/AniiLogs/aLogs) from its own Cargo.toml.\n");
    let mut seen_members = false;
    for line in root.lines() {
        let t = line.trim_start();
        if t.starts_with("members") {
            let list = CRATES.iter().map(|c| format!("\"crates/{c}\"")).collect::<Vec<_>>().join(", ");
            out.push_str(&format!("members = [{list}]\n"));
            seen_members = true;
        } else if t.starts_with("exclude") {
            continue;
        } else {
            out.push_str(line);
            out.push('\n');
        }
    }
    if seen_members { Ok(out) } else { Err("aLogs' Cargo.toml has no members line".into()) }
}

fn mirror_dir(from: &Path, to: &Path, check: bool, changes: &mut Vec<String>) -> Result<()> {
    let have = files(from)?;
    let there = if to.exists() { files(to)? } else { BTreeSet::new() };
    for rel in &have {
        let bytes = fs::read(from.join(rel)).map_err(|e| format!("{}: {e}", from.join(rel).display()))?;
        put(&to.join(rel), &bytes, check, changes)?;
    }
    for rel in there.difference(&have) {
        changes.push(format!("remove {}", to.join(rel).display()));
        if !check {
            fs::remove_file(to.join(rel)).map_err(|e| format!("{}: {e}", to.join(rel).display()))?;
        }
    }
    Ok(())
}

/// Every file under `dir`, relative to it, but not under target/.
fn files(dir: &Path) -> Result<BTreeSet<PathBuf>> {
    let mut out = BTreeSet::new();
    let mut todo = vec![PathBuf::new()];
    while let Some(rel) = todo.pop() {
        for entry in fs::read_dir(dir.join(&rel)).map_err(|e| format!("{}: {e}", dir.join(&rel).display()))? {
            let entry = entry.map_err(|e| e.to_string())?;
            let name = rel.join(entry.file_name());
            if entry.file_name() == "target" {
                continue;
            }
            if entry.file_type().map_err(|e| e.to_string())?.is_dir() {
                todo.push(name);
            } else {
                out.insert(name);
            }
        }
    }
    Ok(out)
}

fn put(path: &Path, bytes: &[u8], check: bool, changes: &mut Vec<String>) -> Result<()> {
    if fs::read(path).ok().as_deref() == Some(bytes) {
        return Ok(());
    }
    changes.push(format!("write {}", path.display()));
    if !check {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
        }
        fs::write(path, bytes).map_err(|e| format!("{}: {e}", path.display()))?;
    }
    Ok(())
}

fn read(path: &Path) -> Result<String> {
    fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_workspace_lists_only_the_mirrored_crates() {
        let root = "[workspace]\nresolver = \"3\"\nmembers = [\"crates/*\"]\nexclude = [\"reference\"]\n\n[workspace.package]\nversion = \"0.1.40\"\n";
        let out = workspace_manifest(root).unwrap();
        assert!(out.contains("members = [\"crates/alogs-sanctum\", \"crates/alogs-pil\""));
        assert!(!out.contains("exclude"));
        assert!(out.contains("version = \"0.1.40\""));
    }
}
