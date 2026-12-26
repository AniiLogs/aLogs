# Log reports: fixing what players report

Players send their logs from aLogs (Dashboard › Report a problem › **Send logs**), with an optional note about what
went wrong. Developers, and the AI agents they work with, download those reports, find the cause, and fix it in a
pull request to this repository.

## Who can read them

Only AniiLogs **administrators** (and the owner). The developer role is not enough: testers have it too, so players'
logs stay with fewer people. Everyone else can send reports but never read them. Ask the maintainer for access.
Administrators read reports and leave notes on them; only the maintainer clears them.

Testers' Beta Menu sends (test results and bug reports from aLogs) are reports too, of kind `beta-tests` or
`beta-bugs`, read the same way.

## Setup (once)

1. Sign in on [aniilogs.app](https://aniilogs.app) with Discord, open your account page, and under
   **Desktop app tokens** create a token (label it e.g. "log reports"). It's shown once: copy it.
2. Save it where the tool looks for it, outside any repository:
   - Windows: `%USERPROFILE%\.aniilogs\dev-token` (just the token, on one line)
   - macOS/Linux: `~/.aniilogs/dev-token`
   - or set `ALOGS_DEV_TOKEN` for the session.

Never commit the token or paste it into a chat, issue or PR. Revoke it on the same page if it leaks.

## Commands (Rust: `cargo xtask`, from any folder of the repository)

```
cargo xtask log-reports list                 # open reports, newest first: id, UID, time (UTC), size, app build,
                                             # screenshots, the player's note and every developer's notes
cargo xtask log-reports list --all           # cleared reports too (their notes stay; their logs are gone)
cargo xtask log-reports list --beta          # testers' Beta Menu sends only: what didn't work, notes, bug titles
cargo xtask log-reports get <id> [folder]    # download and unzip (default log-reports/<id> at the top of the repository, which git ignores),
                                             # with the player's screenshots (screenshot-1.png, ...) and, for a
                                             # Beta Menu send, beta.json (the test results or the bugs)
cargo xtask log-reports note <id> "<text>"   # leave a note on it (see below)
cargo xtask log-reports clear <id>           # maintainer only: delete its logs once the fix is in
```

A report's logs are deleted automatically after 30 days; its line and notes stay.

## What's in a report

The logs are text. Private data is scrubbed by the app before sending: no Discord sign-in, Windows user or PC name,
tokens, Discord IDs or emails. The game UID and in-game name stay, since the report is about that character.
A player may add up to 5 screenshots of their own (PNG, JPEG or WebP); those are sent as they chose them, so treat
them like the logs: private, never copied into code, commits, issues or PRs.

| File | What it is |
|---|---|
| `app.txt` | App version and build (beta and RC), whether the meter was running, when it was sent (unix time) |
| `app.log` | The app's own log: what it started and stopped and why, and the line a frozen window leaves (below) |
| `meter.log`, `meter.log.1` | The meter's log (rotates at 5 MB). `INFO` lines are the story: fights started and ended, the kill and how it was dated, BREAKs, result screens, Battle Data, Catch Countdown, profile notes, leaderboard sends. `DEBUG` lines are per-look details such as why no boss bar was found. |
| `fights/<date>_<time>_<Boss>.csv` | One per boss fight (the 20 newest), about 10 rows a second: `wall_s` (seconds since the bar appeared), `timer_s`/`timer_ocr` (Interlink timer), `xn_ocr`/`segment` (Interlink xN bar), `fill_pct` (bar fill read), `fill_rgb`/`edge_rgb` (colours at the bar's start and fill edge), `team_damage`, `avg_dps`, `dps_5s`, `note` (events), `break_left_pct`, `break_phase` (drain, broken, refill). The last row says how the fight ended. |
| `profile_events.csv` | Profile notes: level and EXP from the EXP card, catches |
| `time_check.csv`, `egg_matches.csv` | Fight time compared with the game's Battle Data; Egg Heist end screens |
| `hp_alerts/`, `bar_lost/` | A few small pictures the meter kept: the boss bar when "You're being attacked" last showed, and the top of the screen after a boss bar was lost outside Interlink (each with a `.txt` saying why it wasn't found) |
| `status.json` | The meter's state when it was sent: game window, capture, current fight, character |
| `settings.json` | The meter's settings (sign-in removed) |
| `sanctum/` | Since 0.1.44 B2 only with Diagnostic mode on (always before): Sanctum Helper's `log.txt` (and `log.txt.1`), settings and state, and `report/`, its newest 10 proof pictures. `debug.zip` also comes with its own "Save screenshots when matching fails" switch on |
| `plugins/<id>/` | Since 0.1.44 B2, with Diagnostic mode on (General Settings › Performance › Diagnostics), for each AniiLogs plug-in besides Sanctum Helper (e.g. `plugins/overworld-map/` for Idyll Helper): its `log.txt` (and `log.txt.1`), `settings.json`, `status.json` (its state) and `report/`, the newest 10 proof files it kept (pictures of what it saw). Other plug-ins aren't in it (they may run their own reporting). Code: `from_our_org` in `crates/alogs-app/src/plugin_host.rs` |
| `game/player-log-areas.txt` | Since 0.1.40 B2: the game's own log (`Player-prev.log`, then `Player.log`), its area and scene lines only: area loads and ends (`createVoxelScene`, `clearSpace`), server connects (host names only; web addresses lose their path and query), `Level_`, `scene=`, `Config=`, `XGIProbe`, `[ABDIAG]`, `fb_`, `GrabEggs` lines and the "Couldn't create a Convex Mesh" lines written after a load. No call stacks. The newest 2 MB of them, scrubbed like every file (the light-probe loader's scene id is split by a `.` so the token mask leaves it). Code: `crates/alogs-app/src/game_log_extract.rs` |
| `game/settings.txt` | Since 0.1.40 B27: the game's own settings from its saved preferences (registry): first whether Baked Global Illumination is on for the graphics quality in use, then the settings profile's values (`CBT2_*`: graphics, fps cap, DLSS, frame generation, resolution, screen mode, volumes, controls, language), Unity's `Screenmanager *` and the server name. No account's values and no name holding a UID. Code: `settings_report` in `crates/alogs-app/src/game_saved.rs` |
| `dev-feedback.json` | Only in a Beta Menu › Dev "Send feedback" report: the testers' verdicts on the Dev switches |

A report holds at most about 7.5 MB: files go in most useful first, and one that would take it past that is left
out.

Where the code lives: the Rust workspace in `crates/`: the meter is `crates/alogs-meter`, the app `crates/alogs-app`
(Rust in `src/`, UI in `ui/`); Sanctum Helper is in github.com/AniiLogs/SanctumHelper (`crates/alogs-sanctum` there).
Every build since 0.1.37 B19 (17 Nov 2026) is
built from it. A report from 0.1.37 B16 or older comes from the Python meter and the app that left the repository
that day: that code is gone, so the report can't lead to a fix. Leave a note saying which build it is, for the
maintainer to clear it.

## Working on a fix

- Read the player's note and any notes already on the report (someone may be on it), then `meter.log` around the
  fight they mean (the fight CSV's file name is its start time), then that fight's CSV.
- Fix the cause in a branch and open a PR. Describe the problem and the fix in your own words.
- **Always leave a note** on every report you worked on, even if you found nothing or didn't finish, so the
  maintainer has the record:
  `cargo xtask log-reports note <id> "Found: … Changed: … PR: <link> Verified: how / not yet"`.
  One report, one or more notes; a report you only looked at gets a note saying what you ruled out.
- **Don't clear reports.** The maintainer reads the notes and clears a report once its fix is in.
- **Never put report contents in the repository, an issue or a PR:** no log excerpts with UIDs or names, no
  attached files. PRs are public; the reports are not. Quote numbers and timings, not identities. A note is
  private (developers only), but keep UIDs and names out of it too.

## A window that froze

When the window doesn't answer for 5 s, the app writes a line to `app.log` (`crates/alogs-app/src/watchdog.rs`), and again
at 30 s:

    window: not answering for 5 s. The page's last calls: collect_logs 0.4 s ago, ... The window's thread is at:
    ntdll.dll+0xa1024 (NtWaitForSingleObject) < KERNELBASE.dll+0x... < alogs-app.exe+0x1a2b3c < ...

Innermost call first. System files come with the function's name. For `alogs-app.exe+0x...`, look the offset up in that
build's map: `target/release/bundle/maps/aLogs_<version>_RC<n>.map` on the PC that built it (the report's
`app.txt` says the RC). In the map, a function's "Rva+Base" minus the preferred load address (the first lines) is its
offset; the frame is in the function with the largest offset not above the frame's. `window: answering again after N s`
means it came back by itself; no such line and a new `window: aLogs started` means the player closed it. A `panic on
thread ...` line is a crash inside the app.
