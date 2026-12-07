//! The Tauri CLI that builds the app, and where it comes from.
//!
//! It is a Rust program. Until Dec 2026 it came only through npm (`@tauri-apps/cli` in app/package.json, started by
//! Node); now cargo's own copy is used when it is installed, so a build needs no Node:
//!
//!   cargo install tauri-cli --version 2.12.4 --locked
//!
//! A PC that hasn't installed it yet still builds with the npm copy in app/node_modules, and is told the line above.
//! Both build PCs must use the same version, the one pinned here (and in app/package.json while that file lives).

use std::path::PathBuf;
use std::process::Command;

use crate::paths::Paths;
use crate::Result;

/// The Tauri CLI version aLogs is built with.
pub const VERSION: &str = "2.12.4";

/// How to get cargo's copy.
pub fn install_line() -> String {
    format!("cargo install tauri-cli --version {VERSION} --locked")
}

/// Which copy of the Tauri CLI runs.
#[derive(Debug, PartialEq)]
pub enum Cli {
    /// `cargo tauri`, of the pinned version
    Cargo,
    /// the npm copy, started by Node: its tauri.js
    Npm(PathBuf),
}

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

/// The npm copy in app/node_modules (its tauri.js) and its version, when it is there.
fn npm_copy(paths: &Paths) -> Option<(PathBuf, String)> {
    let dir = paths.app_dir().join("node_modules").join("@tauri-apps").join("cli");
    let package: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(dir.join("package.json")).ok()?).ok()?;
    let js = dir.join("tauri.js");
    js.exists().then(|| (js, package["version"].as_str().unwrap_or("").to_string()))
}

/// The copy to build with, from what this PC has: cargo's when it is installed (it must be the pinned version), else
/// the npm copy, else what to install.
pub fn choose(cargo: Option<String>, npm: Option<(PathBuf, String)>) -> Result<Cli> {
    match (cargo, npm) {
        (Some(version), _) if version == VERSION => Ok(Cli::Cargo),
        (Some(version), _) => Err(format!("cargo's Tauri CLI is {version}, and aLogs is built with {VERSION}: run {}", install_line())),
        (None, Some((js, version))) if version == VERSION => Ok(Cli::Npm(js)),
        (None, Some((_, version))) => Err(format!("The Tauri CLI in app/node_modules is {version}, and aLogs is built with {VERSION}: run {}", install_line())),
        (None, None) => Err(format!("No Tauri CLI on this PC: run {}", install_line())),
    }
}

pub fn find(paths: &Paths) -> Result<Cli> {
    choose(cargo_version(), npm_copy(paths))
}

impl Cli {
    /// The line a build prints about it.
    pub fn says(&self) -> String {
        match self {
            Cli::Cargo => format!("Tauri CLI: cargo tauri {VERSION}"),
            Cli::Npm(_) => format!("Tauri CLI: the npm copy in app/node_modules ({VERSION}), started by Node: cargo has none. `{}` puts it in cargo, and builds then need no Node.", install_line()),
        }
    }

    /// The command line, as words (for a dry run to print).
    pub fn words(&self, arguments: &[&str]) -> String {
        let start = match self {
            Cli::Cargo => "cargo tauri".to_string(),
            Cli::Npm(js) => format!("node {}", js.display()),
        };
        std::iter::once(start).chain(arguments.iter().map(|a| a.to_string())).collect::<Vec<_>>().join(" ")
    }

    /// The CLI with `arguments` ("build"), to be run in the app's own folder so it works on that app. What
    /// `cargo run` told this program about the xtask crate isn't passed on.
    pub fn command(&self, paths: &Paths, arguments: &[&str]) -> Command {
        let mut command = match self {
            Cli::Cargo => {
                let mut cargo = Command::new("cargo");
                cargo.arg("tauri");
                cargo
            }
            Cli::Npm(js) => {
                let mut node = Command::new("node");
                node.arg(js);
                node
            }
        };
        command.args(arguments).current_dir(paths.krate());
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
    fn cargos_copy_first_then_npms_and_always_the_pinned_version() {
        let npm = |version: &str| Some((PathBuf::from("tauri.js"), version.to_string()));
        assert_eq!(choose(Some(VERSION.into()), None), Ok(Cli::Cargo));
        assert_eq!(choose(Some(VERSION.into()), npm(VERSION)), Ok(Cli::Cargo), "cargo's when both are there");
        assert_eq!(choose(None, npm(VERSION)), Ok(Cli::Npm("tauri.js".into())), "a PC that hasn't installed cargo's yet still builds");
        let other = choose(Some("2.13.0".into()), npm(VERSION)).unwrap_err();
        assert!(other.starts_with("cargo's Tauri CLI is 2.13.0, and aLogs is built with 2.12.4: run cargo install tauri-cli --version 2.12.4 --locked"), "{other}");
        assert!(choose(None, npm("2.11.0")).unwrap_err().contains("in app/node_modules is 2.11.0"));
        assert_eq!(choose(None, None).unwrap_err(), "No Tauri CLI on this PC: run cargo install tauri-cli --version 2.12.4 --locked");
    }

    #[test]
    fn what_the_cli_says_and_runs() {
        assert_eq!(version_in("tauri-cli 2.12.4\n").as_deref(), Some("2.12.4"));
        assert_eq!(version_in("tauri-cli 2.12.4 (extra)").as_deref(), Some("2.12.4"));
        assert_eq!(version_in("error: no such command: `tauri`"), None);
        assert_eq!(version_in(""), None);
        assert_eq!(Cli::Cargo.says(), "Tauri CLI: cargo tauri 2.12.4");
        assert!(Cli::Npm("x".into()).says().contains("cargo install tauri-cli --version 2.12.4 --locked"));
        assert_eq!(Cli::Cargo.words(&["build"]), "cargo tauri build");
        let paths = Paths::here();
        let cargo = Cli::Cargo.command(&paths, &["build", "--config", "{}"]);
        assert_eq!((cargo.get_program().to_string_lossy().as_ref(), cargo.get_args().map(|a| a.to_string_lossy().into_owned()).collect::<Vec<_>>()),
            ("cargo", vec!["tauri".to_string(), "build".into(), "--config".into(), "{}".into()]));
        assert_eq!(cargo.get_current_dir(), Some(paths.krate().as_path()));
        let npm = Cli::Npm("C:/x/tauri.js".into()).command(&paths, &["build"]);
        assert_eq!((npm.get_program().to_string_lossy().as_ref(), npm.get_args().count()), ("node", 2));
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

    /// While app/package.json still pins the npm copy, it pins the same version as this.
    #[test]
    fn the_npm_pin_is_the_same_version() {
        let package = Paths::here().app_dir().join("package.json");
        let Ok(text) = std::fs::read_to_string(&package) else { return };
        let json: serde_json::Value = serde_json::from_str(&text).unwrap();
        if let Some(pinned) = json["devDependencies"]["@tauri-apps/cli"].as_str() {
            assert_eq!(pinned, VERSION, "app/package.json and tauri_cli::VERSION must name the same Tauri CLI");
        }
    }
}
