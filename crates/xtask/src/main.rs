//! aLogs' build, release and developer commands, in Rust: `cargo xtask <command>` from any folder of the repository
//! (the alias is in .cargo/config.toml). They were Node scripts in app/ and tools/ until Dec 2026 (`npm run <name>`);
//! each was replaced only once its Rust version gave the same files.

mod build_app;
mod exe_version;
mod feed;
mod game_words;
mod installers;
mod js;
mod loader_art;
mod log_reports;
mod notes;
mod paths;
mod plugin;
mod preview;
mod rc;
mod release;
mod resources;
mod share;
mod sign;
mod tauri_cli;
mod version;

use std::path::Path;
use std::process::ExitCode;

/// A command's outcome: nothing, or what went wrong, in words for whoever ran it.
pub type Result<T> = std::result::Result<T, String>;

const USAGE: &str = "usage: cargo xtask <command>

Building and publishing:
  build-rc          a whole test build: programs, app, installer, signed and named by its RC; [--bump] [--dry-run]
                    (with --bump the version is bumped first)
  build-release     the same as a release build; [--dry-run]
  beta              publish the newest test build as the public beta; [--notes-only] [--dry-run]
  share             publish the newest test build: --test (the tester link) or --beta; [--notes-only] [--dry-run]
  release           publish the newest build as the latest release: [--dry-run] [--notes-only] [--version x.y.z]
  preview           an unsigned preview installer, no signing key needed: [--rc 9000] [--beta 0] [--bundle-only] [--dry-run]

Single steps of a build:
  notes             write the About page's patch notes from app/CHANGELOG.md
  version-bump      bump the version everywhere a build reads it: patch (default), minor or major
  resources         lay out what the installer carries, after the programs are built
  build             only the app and its installer, numbered and signed: [--release] [--dry-run]
  exe-version       write this build into alogs-app.exe's file details (the Tauri build runs it before bundling)
  clean-installers  name the new installer by its RC and remove the others

Other:
  rc-number         print the RC number the next build would get, and from what (changes nothing)
  sign-update       sign an update file for a version: <file> <version> [key file]
  verify-update     check an update file's signature as the app's updater will: <file> [public key]
  loader-art        rebuild the loader's CSS and markup from ui/img/alogs-loader.svg
  game-words        the game's words in its 13 languages, from its text, into crates/alogs-meter/res/game_words.json:
                    [--xdf <LuaScripts.xdf> | --dump <text folder>] [--check]
  log-reports       players' log reports: list | get <id> | note <id> \"<text>\" | clear <id> (docs/log-reports.md)
  plugin-pack       a plug-in's folder as the zip aLogs downloads: <folder> [<out.zip>]
  plugin-approve    put a plug-in on the approved list and sign it with the owner's key (nothing is uploaded):
                    <id> <version> <release-url | download-url | file> [--url <download url>] [--list <approved.json>]
                    (approval is per plug-in: a release page records its repository, and every later release there
                    reaches players)
                    or --org <GitHub org> [--remove]: approve every repository of an org as a whole (or no longer)
  plugin-block      withdraw a version of an approved plug-in (or give it back) and sign the list again:
                    <id> <version | * (every version of one approved by its org)> [--undo] [--list <approved.json>]

  --root <folder> first: work on another checkout of the repository than the one this was built in";

fn main() -> ExitCode {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let paths = if args.first().is_some_and(|a| a == "--root") && args.len() >= 2 {
        let root = args.remove(1);
        args.remove(0);
        paths::Paths::at(root)
    } else {
        paths::Paths::here()
    };
    let result = match args.first().map(String::as_str) {
        Some("notes") => notes::run(&paths).map(|()| 0),
        Some("version-bump") => version::run(&paths, &args[1..]).map(|()| 0),
        Some("resources") => resources::run(&paths).map(|()| 0),
        Some("build-rc") => build_app::run_whole(&paths, false, &args[1..]).map(|()| 0),
        Some("build-release") => build_app::run_whole(&paths, true, &args[1..]).map(|()| 0),
        Some("build") => build_app::run(&paths, &args[1..]).map(|()| 0),
        Some("beta") => share::run(&paths, &[&["--beta".to_string()], &args[1..]].concat()).map(|()| 0),
        Some("preview") => preview::run(&paths, &args[1..]).map(|()| 0),
        Some("exe-version") => exe_version::run(&paths, &args[1..]).map(|()| 0),
        Some("sign-update") => sign::run_sign(&args[1..]).map(|()| 0),
        Some("verify-update") => sign::run_verify(&paths, &args[1..]).map(|()| 0),
        Some("clean-installers") => installers::run(&paths).map(|()| 0),
        Some("share") => share::run(&paths, &args[1..]).map(|()| 0),
        Some("release") => release::run(&paths, &args[1..]).map(|()| 0),
        Some("rc-number") => rc::run(&paths).map(|()| 0),
        Some("loader-art") => loader_art::run(&paths).map(|()| 0),
        Some("game-words") => game_words::run(&paths, &args[1..]).map(|()| 0),
        Some("log-reports") => log_reports::run(&paths, &args[1..]),
        Some("plugin-pack") => plugin::run_pack(&paths, &args[1..]).map(|()| 0),
        Some("plugin-approve") => plugin::run_approve(&paths, &args[1..]).map(|()| 0),
        Some("plugin-block") => plugin::run_block(&paths, &args[1..]).map(|()| 0),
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
