//! aLogs' build, release and developer commands, in Rust: `cargo xtask <command>` from any folder of the repository
//! (the alias is in .cargo/config.toml), or `npm run <name>` in app/, which calls the same commands. They were Node
//! scripts in app/ and tools/ until Dec 2026; each was replaced only once its Rust version gave the same files.

mod js;
mod loader_art;
mod log_reports;
mod notes;
mod paths;
mod rc;

use std::path::Path;
use std::process::ExitCode;

/// A command's outcome: nothing, or what went wrong, in words for whoever ran it.
pub type Result<T> = std::result::Result<T, String>;

const USAGE: &str = "usage: cargo xtask <command>

  notes        write the About page's patch notes from app/CHANGELOG.md (npm run notes)
  loader-art   rebuild the loader's CSS and markup from ui/img/alogs-loader.svg
  rc-number    print the RC number the next build would get, and from what (changes nothing)
  log-reports  players' log reports: list | get <id> | note <id> \"<text>\" | clear <id> (docs/log-reports.md)";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let paths = paths::Paths::here();
    let result = match args.first().map(String::as_str) {
        Some("notes") => notes::run(&paths).map(|()| 0),
        Some("loader-art") => loader_art::run(&paths).map(|()| 0),
        Some("rc-number") => rc::run(&paths).map(|()| 0),
        Some("log-reports") => log_reports::run(&paths, &args[1..]),
        _ => {
            eprintln!("{USAGE}");
            return ExitCode::from(2);
        }
    };
    match result {
        Ok(code) => ExitCode::from(code),
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

/// A text file, or which file couldn't be read.
pub fn read(path: &Path) -> Result<String> {
    std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))
}

pub fn read_json<T: serde::de::DeserializeOwned>(path: &Path) -> Result<T> {
    serde_json::from_str(&read(path)?).map_err(|e| format!("{}: {e}", path.display()))
}

pub fn write(path: &Path, text: &str) -> Result<()> {
    std::fs::write(path, text).map_err(|e| format!("{}: {e}", path.display()))
}
