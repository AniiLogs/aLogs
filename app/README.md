# aLogs: Aniiloger's Companion App (desktop app)

The suite's desktop app. "aLogs" is its short name: the program, install and data folders, and the updater use it
(`../crates/alogs-app/tauri.conf.json`, `../crates/alogs-app/src/main.rs` `APP_DIR`,
`../crates/alogs-protocol/src/settings.rs` `APP_DIR`, `../crates/alogs-app/installer-hooks.nsh`), so it must not
change; the full name is what people see (window, About, installer, releases).

This folder holds its patch notes (`CHANGELOG.md`), the beta bookkeeping (`betas.json`) and the native OCR helper
(`ocr-helper/`). The app itself is in the Rust workspace:

- **Tauri 2** shell (Rust, `../crates/alogs-app`) with a plain HTML/JS interface (`../crates/alogs-app/ui`) — WebView2
  comes with Windows.
- Runs the boss DPS meter as a helper process (`resources/meter/alogs-meter.exe`, built from `../crates/alogs-meter`,
  with the data files in `../crates/alogs-meter/res`), and Sanctum Helper as another
  (`resources/sanctumhelper/SanctumHelper.exe`, its newest approved release, downloaded by `cargo xtask resources`;
  its code is github.com/AniiLogs/SanctumHelper).
- Pages: Dashboard (live status, Report a problem), DPS Meter (Meter, Overlay, Captures & logs), Leaderboards,
  Sanctum Helper, AniiLogs (the website), Photos, General Settings, About, and for testers the Beta Menu.
- First run asks whether to submit to the leaderboards (off by default).
- Tray icon; closing the window keeps it in the tray (setting); optional start with Windows.

The app and the meter share `%LOCALAPPDATA%\aLogs\meter\settings.json`; the meter writes `status.json` there for
the dashboard, plus all logs and records under `logs\`.

## Build

Betas and releases are built from the Rust workspace (`../crates`, the app in `../crates/alogs-app`), and the
commands that build and publish them are Rust too: `../crates/xtask` (`cargo xtask` lists them). Each build or
publish is one command, from any folder of the repository:

```
cargo install tauri-cli --version 2.12.4 --locked    # once per PC: the Tauri CLI, a Rust program

cargo xtask build-rc             # a test build: OCR helper, meter, Sanctum Helper, app + NSIS installer, signed for the updater
cargo xtask build-rc --bump      # the same after bumping the version
cargo xtask build-release        # a release build
cargo xtask beta                 # publish the newest test build as the public beta
cargo xtask share --test         # ... or as the tester link
cargo xtask release              # publish the newest build as the latest release
```

Add `--dry-run` to any `cargo xtask` line to see what it would do. A PC that builds needs what the top
[README](../README.md#building) lists (Sanctum Helper's checkout, the Tauri CLI: without it a build stops and says
the install line) and the update-signing key in `%USERPROFILE%\.tauri\alogs-updater.key`. Publishing uses the
GitHub login Git already has on that PC.

These commands were Node scripts in this folder (`npm run build:rc`, `beta`, `release` ...) until Dec 2026. Each was
replaced only after it was checked against its script (the same files, the same requests to GitHub against a
stand-in, the same printed lines); the scripts and `package.json` are in the history, and what the publishing
scripts did is kept in `../crates/xtask/tests/data/publish_node.json`, which the Rust commands are tested against.

Output: `../target/release/bundle/nsis/aLogs_<version>_RC<n>_x64-setup.exe` and its `.sig`, and the build's map in
`../target/release/bundle/maps/`. Two PCs build betas, so the RC number is one past the highest of this PC's last
build of that version (and the B16 app's counter in `src-tauri/target/release/bundle/rc-<version>.txt`, left in a
checkout from before that app left the repository), the RC `betas.json` records as published, and the one the beta
feed announces (`cargo xtask rc-number` prints it and from what; `../crates/xtask/src/rc.rs`); the beta number is
one past `betas.json`. `cargo xtask beta` refuses a build whose RC the feed already has, and records the new RC in
`betas.json` with the beta number.

## Release

Write the version's patch notes in `CHANGELOG.md` first (a `## <version>` section, for players), then:

```
cargo xtask build-release       # the release build: the newest installer of this version is the one that goes up
cargo xtask release --dry-run   # show the notes and the installer that would go up
cargo xtask release             # publish companion-v<version> as the latest GitHub Release
```

The Companion page on the site downloads `releases/latest/download/AniiLogs-Companion-Setup.exe`, so the newest
release is what players get. `cargo xtask release --notes-only` rewrites an existing release's notes.

The installer is per-user (no admin). Controller blocking (HidHide's driver) is gone since 0.1.38: the app removes the
driver an earlier version installed, once, after asking (one admin prompt; General Settings keeps a button if the
player says not now), and the uninstaller still removes it.
