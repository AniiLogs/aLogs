//! The Tauri CLI that builds the app, and where it comes from.
//!
//! It is a Rust program, installed once per PC through cargo:
//!
//!   cargo install tauri-cli --version 2.12.4 --locked
//!
//! Until Dec 2026 it came through npm (`@tauri-apps/cli` in app/package.json, started by Node). Both build PCs must
//! use the same version, the one pinned here; a PC without it, or with another version, is told the line above.

use std::process::Command;

use crate::paths::Paths;
use crate::Result;

/// The Tauri CLI version aLogs is built with.
pub const VERSION: &str = "2.12.4";

/// How to get it.
pub fn install_line() -> String {
    format!("cargo install tauri-cli --version {VERSION} --locked")
}

/// `cargo tauri`, of the pinned version.
#[derive(Debug, PartialEq)]
pub struct Cli;

/// What `cargo tauri --version` prints, to its version ("tauri-cli 2.12.4" -> "2.12.4"); None for anything else.
fn version_in(output: &str) -> Option<String> {
    let mut words = output.split_whitespace();
    (words.next() == Some("tauri-cli")).then(|| words.next().map(str::to_string)).flatten()
}

/// The version of cargo's Tauri CLI, None when cargo has no such command.
fn cargo_version() -> Option<String> {
    let out = Command::new("cargo").args(["tauri", "--version"]).output().ok()?;
    out.status.success().then(|| version_in(&String::from_utf8_lossy(&out.stdout))).flatten()
}

/// The CLI to build with, from the version this PC's cargo has (None: it has none): it must be the pinned one, else
/// what to install.
pub fn choose(cargo: Option<String>) -> Result<Cli> {
    match cargo {
        Some(version) if version == VERSION => Ok(Cli),
        Some(version) => Err(format!("cargo's Tauri CLI is {version}, and aLogs is built with {VERSION}: run {}", install_line())),
        None => Err(format!("No Tauri CLI on this PC: run {}", install_line())),
    }
}

pub fn find() -> Result<Cli> {
    choose(cargo_version())
}

impl Cli {
    /// The line a build prints about it.
    pub fn says(&self) -> String {
        format!("Tauri CLI: cargo tauri {VERSION}")
    }

    /// The command line, as words (for a dry run to print).
    pub fn words(&self, arguments: &[&str]) -> String {
        std::iter::once("cargo tauri").chain(arguments.iter().copied()).collect::<Vec<_>>().join(" ")
    }

    /// The CLI with `arguments` ("build"), to be run in the app's own folder so it works on that app. What
    /// `cargo run` told this program about the xtask crate isn't passed on.
    pub fn command(&self, paths: &Paths, arguments: &[&str]) -> Command {
        let mut command = Command::new("cargo");
        command.arg("tauri").args(arguments).current_dir(paths.krate());
        without_this_crates_variables(&mut command);
        command
    }
}

/// What `cargo run` adds to this program's own environment about the xtask crate (its name, version, folder).
pub fn of_this_crate(name: &str) -> bool {
    ["CARGO_PKG_", "CARGO_MANIFEST_", "CARGO_CRATE_NAME", "CARGO_BIN_NAME", "CARGO_PRIMARY_PACKAGE", "CARGO_SBOM_PATH"].iter().any(|prefix| name.starts_with(prefix))
}

/// A program started from here starts as it would from a prompt: without xtask's own cargo variables.
pub fn without_this_crates_variables(command: &mut Command) {
    for (name, _) in std::env::vars_os() {
        if of_this_crate(&name.to_string_lossy()) {
            command.env_remove(name);
        }
    }
}

/// Runs a step's program to its end; `what` names it when it fails ("the Tauri build").
pub fn finish(mut command: Command, what: &str) -> Result<()> {
    let program = command.get_program().to_string_lossy().into_owned();
    let status = command.status().map_err(|e| format!("{what}: {program} didn't start ({e})"))?;
    if status.success() { Ok(()) } else { Err(format!("{what} failed ({status})")) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_cargos_copy_and_only_the_pinned_version() {
        assert_eq!(choose(Some(VERSION.into())), Ok(Cli));
        let other = choose(Some("2.13.0".into())).unwrap_err();
        assert_eq!(other, "cargo's Tauri CLI is 2.13.0, and aLogs is built with 2.12.4: run cargo install tauri-cli --version 2.12.4 --locked");
        assert_eq!(choose(None).unwrap_err(), "No Tauri CLI on this PC: run cargo install tauri-cli --version 2.12.4 --locked");
    }

    #[test]
    fn what_the_cli_says_and_runs() {
        assert_eq!(version_in("tauri-cli 2.12.4\n").as_deref(), Some("2.12.4"));
        assert_eq!(version_in("tauri-cli 2.12.4 (extra)").as_deref(), Some("2.12.4"));
        assert_eq!(version_in("error: no such command: `tauri`"), None);
        assert_eq!(version_in(""), None);
        assert_eq!(Cli.says(), "Tauri CLI: cargo tauri 2.12.4");
        assert_eq!(Cli.words(&["build"]), "cargo tauri build");
        let paths = Paths::here();
        let cargo = Cli.command(&paths, &["build", "--config", "{}"]);
        assert_eq!((cargo.get_program().to_string_lossy().as_ref(), cargo.get_args().map(|a| a.to_string_lossy().into_owned()).collect::<Vec<_>>()),
            ("cargo", vec!["tauri".to_string(), "build".into(), "--config".into(), "{}".into()]));
        assert_eq!(cargo.get_current_dir(), Some(paths.krate().as_path()));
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
