# Plug-ins

aLogs is a core with plug-ins. Each plug-in has its own switch and settings page, and owns its notices and log lines.
None depends on another being on. The core is what they share: the game reader, the screen capture, the notices
window and the button over the game.

The list of plug-ins is [`crates/alogs-protocol/plugins.json`](../crates/alogs-protocol/plugins.json), the one copy:
the app builds it in (`crates/alogs-app/src/plugins.rs`, the `plugins` command), so does the meter
(`crates/alogs-protocol/src/plugins.rs`, which reads the copy the installer puts beside it first), and
`cargo xtask resources` (crates/xtask) ships it. Everything that treats the plug-ins as a set uses this list, so a new plug-in doesn't
need new wiring there:
- the button over the game, and its choice of which plug-ins it controls;
- the sidebar statuses;
- the toast owners;
- whether the meter process reads the game.

## Who owns what

| Part | Owner | Code |
| --- | --- | --- |
| Reading loop, OCR, game log, names, settings, diagnostics | core | `crates/alogs-meter/src/meter.rs`, `screens.rs`, `diag.rs`; `crates/alogs-reader`, `alogs-gamelog`, `alogs-protocol` |
| The game's language: the OCR language and its words put back into English for every reader ([game-languages-test.md](game-languages-test.md)) | core | `crates/alogs-meter/src/game_lang.rs`, `crates/alogs-gamedata/src/gamewords.rs` |
| Following a boss fight on its HP bar | core (the DPS meter shows it; the leaderboards send it) | `crates/alogs-meter/src/fights.rs` |
| Reading end screens into runs (result, Battle Data, Holo-Battle Sim, Egg Heist, Challenge Stats) | core (the DPS meter keeps them as your results; the leaderboards send them) | `crates/alogs-meter/src/results.rs`, `sim.rs`, `egg.rs` |
| Notices over the game, for every plug-in | core | `crates/alogs-meter/src/overlay.rs`, `crates/alogs-protocol/src/notices.rs` |
| The button over the game | core | `crates/alogs-app/src/overlay_button.rs` |
| The boss kill sound (Audio cues, on the DPS meter's page) | DPS meter | `crates/alogs-app/src/audio.rs` |
| Screen capture | core | `crates/alogs-app/src/capture.rs`, [shared-capture.md](shared-capture.md) |
| DPS window, HP labels, end-screen notes, "You're being attacked" | DPS meter | `crates/alogs-meter/src/overlay.rs` |
| Deciding and sending runs, proof automation, character link, online status | Leaderboards | `crates/alogs-meter/src/leaderboards.rs`, `submit.rs` |
| A Holo-Battle Sim run's levels (`extra.stages`, below) | core (the leaderboards send it with the win) | `crates/alogs-meter/src/sim_stages.rs` |
| A Holo-Battle Sim run's Training Details (`extra.setup.prep`, below) | core (the leaderboards send it with the win) | `crates/alogs-meter/src/sim_details.rs` |
| The Lost Sanctum layout, nests, key rooms | Sanctum Helper | its own program, ported to Rust in `crates/alogs-sanctum` (its map art from the `SanctumHelper/` checkout) |

## A Holo-Battle Sim run's levels (`extra.stages`)

A `sim_run` (`payloads::sim_payload`) carries `extra.stages`: the run's levels as the meter saw them, raw, for the
site's checks (aLogs judges nothing and shows nothing). No key at all when the meter saw nothing of the run.

```
stages: {
  of: N | null,                 // the counter's N, from the newest level seen
  visits: [{                    // one per entry into a Sim space, oldest first; at most 12 (the newest)
    enteredAt, leftAt?,         // unix seconds, one decimal; leftAt missing while still inside (or aLogs closed)
    fromStart,                  // false: the meter started in the middle of this visit
    levels: [{n, of, t}],       // every change of the "n/N" counter, read on two looks in a row (or one, see below); at most 40
    areas:  [{t}],              // every area start in the Sim's space (the game's log); at most 80
    fights: [{t, s, damage, id, defeated, breaks}],  // fights followed to their end: t = end, s = length, id = puppet id; at most 80
    reads:  {made, counter}     // level reads made, and how many read a plausible counter
  }],
  cut?: true                    // something was left out to stay within the bounds
}
```

- The counter is read about once a second in a Sim room (the exit gate watch's own reads count in its place), whether
  or not the `sim_gate` automation is on. In a fight or with a boss bar up it rides along with the bar's text read, on
  the bar's background OCR helper. After an area start the next read is made at once, and one read of the level after
  the last one within 10 s of the area start is that level (the area start is its second look).
- A run can be paused, left and continued: the record is kept per UID in `logs/sim_stages.json` in the meter's data
  folder (whole file, written at each visit, level, area start and fight, read counts at most every 30 s). A visit
  continues it when its first level has the same N and n not lower than the last one kept; 1/N or another N starts a
  new record. A record whose last visit is over 14 days old is dropped when loaded, and it is cleared once its win is
  sent.
- Whether area starts are levels or levels + 1 isn't settled: they are sent as they came.

## A Holo-Battle Sim run's Training Details (`extra.setup.prep`)

The Training Details screen (the last one before "Start Training") is read while it is up: the trial, its level, the
Training Style and the five slots. The last read is sent with the next win as `extra.setup.prep`, then dropped (a read
over 2 hours old is no run's). No key when the screen wasn't read.

```
prep: {
  trial: "Earth Training" | null,
  level: 73 | null,
  difficulty: "Trial" | null,   // from the level: Easy 50, Normal 55, Hard 60, Challenge 65 (63 in Season 1), Trial 73
  style: "Energy" | null,
  party: [{slot: 1-5, name: "Irisalis" | null, cp: 4234 | null, swap?: true}],  // always five; names from the head art
  mismatch?: ["trial", "difficulty"]   // what disagreed with the Victory screen (the run keeps the Victory's)
}
```

- `swap: true` marks the one Aniimo of the five that isn't in the Victory screen's `setup.team`, only when all five
  are named and exactly one is missing from the team.
- When the Victory screen's art gave no `setup.style`, the prep's style (and its `core`) stands in, unless there is a
  `mismatch`.

## The game's build (`extra.game`)

Every record the leaderboards send (`interlink_run`, `interlink_presence`, `interlink_week`, `interlink_best`,
`sim_run`, `eggheist_match`, `eggheist_season`) carries `extra.game: {build, patch?, patchAction?}`: the game's build
from Player.log's version line (`scm[...]`), and the patch the game was offered with what it did about it
(`cliVer` line), when there was one. Numbers and the game's own word only. No key at all while the build isn't known
(no Player.log yet, or no version line in its head). Runs take it when their record is made (`Meter::game_build_now`,
`payloads::game_of`); the others when they are built (`payloads::with_game`).

## When the game runs as administrator

Windows (UIPI) then keeps a normal aLogs' keys and clicks from the game and keeps the game's keyboard from aLogs'
hooks: Sanctum Helper's hold key (Left Ctrl) and controller button and the meter's automation do nothing. The button
over the game sees it (`overlay_button.rs game_elevated`, app.log "the game runs as administrator: yes"), and the
Dashboard and the Sanctum Helper page show a notice (`elevated_session.rs elevation_state`): start the game normally,
or **Let aLogs reach the game** (`elevate_helpers`).

- **One admin prompt** (`elevate::start_as_admin`) starts `alogs-meter.exe --elevated-broker --app-pid <app> --data
  <folder> [--localappdata <folder>]` (alogs-meter `elevated.rs`). The broker starts the meter and Sanctum Helper as
  the app asks; they are elevated because it is. The app and its window never are.
- **The two talk through files in the data folder:** the app writes `elevated/request.json` (what should run: the
  meter's environment from a fixed list, Sanctum Helper's `--assets`/`--dev`, `end`), the broker writes
  `elevated/state.json` every half second (what runs). A request names no program: the broker runs only its own exe
  and Sanctum Helper next to it. While a session runs, `ensure_meter` and `sanctum::ensure` hand their starts and stops
  to it.
- **Everything else crosses the integrity boundary as it is,** because the normal app creates it and the elevated
  side only opens it (an elevated process may open a normal one's objects, the other way round it may not): the
  meter's stop event, the shared capture and audio mappings, the app's process (`ALOGS_PARENT`, `--parent`), and the
  settings, status, notices and command files (files take the data folder's permissions, so the app keeps reading,
  writing and deleting what the elevated side wrote).
- **It ends** when the game has gone (game_gate's minute) or runs normally again: the app signals the meter's stop event,
  sends Sanctum Helper `quit`, and sets `end`; the broker ends them if they don't stop, removes its state and exits.
  It also ends when the app's process is gone. The next start of each is a normal one; nothing stays elevated.
- A declined prompt leaves the notice up with a line saying so. app.log and meter.log say each step (`elevated: ...`).

## The list's fields

| Field | Meaning |
| --- | --- |
| `id`, `name`, `page` | How the plug-in is known, and its page in the app (`data-page`). |
| `switch` | A `settings.json` pointer (`/leaderboard/submit`), or `"meter"` for the DPS meter's own switch (`overlay_button.json` `capture_on`). |
| `default` | Its switch before the player touches it. |
| `opt_in` | Never turned on except by the player. A press of the button with nothing remembered skips it. |
| `needs` | `reader`: the meter process must read the game. `capture`: the app's screen capture. `input`: aLogs may take control of the game. |
| `notices` | Each notice kind it owns, with the setting that turns it off (`null`: only its switch). |
| `log` | Its tag in `meter.log` (`[leaderboards] run sent`). The core's lines have none. |

## Rules every plug-in follows

- **Nothing without the game.** While Aniimo's window isn't there, aLogs rests (`crates/alogs-app/src/game_gate.rs`):
  no button over the game and no hooks; the meter, the shared capture and audio and Sanctum Helper's process start
  with the game and stop a minute after it has gone, and Sanctum Helper takes its key hook off as soon as it goes.
- **Its own switch only.** Whether it runs depends on its switch, nothing else. The meter reads the game while any
  plug-in that `needs` the `reader` is on (`plugins.meter_mode`):
  - DPS meter on: the meter reads and shows.
  - DPS meter off, leaderboards on: the meter still reads, but nothing of it shows. Bosses out in the world aren't
    followed.
  - Neither on: the meter rests.
- **The button.** It switches the plug-ins picked in General Settings › The button over the game
  (`button.controls.<id>`, all of them by default).
  - With any of those on, a press turns them all off and remembers which were on (`overlay_button.json` `resume`).
  - The next press turns those back on.
  - Its own notice ("aLogs off" / "aLogs on") is `notifications.button`.
- **Its notices are its own.** A notice of a plug-in that's off, or of a kind its setting turns off, is dropped
  (`plugins.notice_owners`). Where notices show is the core's (`notifications.place`, `motion`, `locked`).
- **Its errors are its own.** The core calls a plug-in's code through `plugins.guarded`:
  - An error there is logged under the plug-in's tag and counted, and the reading loop carries on.
  - Three errors within a minute stop the plug-in until its switch is turned off and on again, or aLogs restarts.
  - The sidebar then shows "Stopped after errors".
  - The DPS overlay's window loop counts its errors the same way.
- **Its status.** The meter writes each plug-in's state to `status.json` under `plugins`:
  `on`, `off`, `resting`, `waiting`, `attention` or `failed`, with a reason. The app shows a short line under the
  plug-in's name in the sidebar when it needs a look.

## Adding a plug-in

1. Add it to `crates/alogs-protocol/plugins.json`. The app's test `plugins::tests::the_list_reads` lists the ids, so
   update it too.
2. Give it a page in `crates/alogs-app/ui/index.html`, with `data-page` matching `page`, and a sidebar switch.
3. If it runs inside the meter:
   - Put its code in a module of its own in `crates/alogs-meter/src/`, an `impl Meter` block (see `leaderboards.rs`).
   - Log with `log::info!(target: "meter", ...)`.
   - Wrap the methods the core calls with `Health::guarded` (`crates/alogs-protocol/src/plugins.rs`, tested in
     `alogs-protocol`'s tests). B16's meter wrapped each plug-in's methods this way; the Rust meter doesn't call it
     yet, so wire it in with the new plug-in.
4. If it's its own program: start and stop it from the app like Sanctum Helper (below). It reads the game picture
   from the shared capture ([shared-capture.md](shared-capture.md)) and hands its notices over the same way.

## Adding a Dev switch

A proposed change that testers can try alone (Beta Menu › Dev, beta builds only). With its switch off, the code does exactly
what it did before. All are off at every start, except what a tester made Persistent.

1. Add it to [`crates/alogs-app/ui/dev-options.json`](../crates/alogs-app/ui/dev-options.json), in its section's place: `id`; `plugin` (`core`, `dps`
   or `leaderboards`, whoever owns the code in the table above); `section` (`No known risk`, `Low risk`, `High risk`);
   `area` (`CPU`, `Smoothness`, `Accuracy`, `Memory`, `Speed`); `title`, `what`, `gain`, `risk`, `tested` for players, in plain
   words, no file names; `revision` (1). Be honest: `tested` says `Not tested yet` unless you tested it, and what you
   tested it on.
2. Guard the change: `self.dev.on("<id>")` in the meter (`DevFlags`, `crates/alogs-protocol/src/devflags.rs`: at most
   one look at the file a second, never fails; put cheap conditions first), `crate::dev::on("<id>")` in the app.
3. Test it on and off. `dev::tests::the_list_is_complete` (`crates/alogs-app`) checks the list's fields; nothing checks
   yet that an id the code asks for is in the list (B16's Python test did).

**Raise `revision` only when the switch's behaviour changes.** That turns it off for everyone who made it Persistent, and
the tab says which changed so they can test it again. Rewording its text isn't a change. A new id starts fresh.

**How did it go?** Next to each switch a tester picks Better, No difference, Worse or Broke something and can add a note
(needed for the last two). The app keeps that with how long the switch was on while the game was open
(`dev-verdicts.json`, by id, `sanctum:<id>` for Sanctum Helper's), for that revision only: a raised revision starts both
again. **Send feedback** sends what hasn't gone up yet, for all four tabs, as one report on the same route as Report a
problem: `dev-feedback.json` inside the logs (each verdict, note, revision and minutes on, what is on now, the build) and
a summary as the report's note. So give every switch a log line its verdict can be checked against: one whose effect can't
be seen in the logs can't become the default.

On a release build `dev::start` loads nothing, every switch reads off and the meter isn't told about the list
(`ALOGS_DEV_ON`). Files, in the meter's data folder: `dev-persistent.json` (`{id: revision}`) and `dev-on.json` (what's on
now, for the meter). Sanctum Helper's own switches (`Dev.cs` in its C# program) were not ported and are dropped for
now: its Rust port lists none and has none on, so the tab shows only aLogs' own.

## Sanctum Helper: what aLogs and it agree on

Sanctum Helper is its own program. Its author's project is C# (.NET 9); aLogs runs its Rust port
(`crates/alogs-sanctum`, no .NET needed) and talks to it only through what's listed below, so it can change freely
inside as long as these hold. The aLogs side is
`crates/alogs-app/src/sanctum.rs`. The Sanctum Helper side is `Hosted.cs`, `SharedCapture.cs` and `SharedNotices.cs`,
ported to `crates/alogs-sanctum/src/hosted.rs`, `shared_capture.rs` and `notices.rs`.

### Starting and stopping
- aLogs bundles it as `resources\sanctumhelper\SanctumHelper.exe`: since 17 Nov 2026 the Rust port
  (`crates/alogs-sanctum`, laid out with its `Assets` by `cargo xtask resources` (crates/xtask)), which needs no .NET; B16 and older
  bundled this project's .NET build (made by `app/build-sanctum.ps1`, which left the repository with the B16 app).
- aLogs starts it as `SanctumHelper.exe --hosted --parent <aLogs pid>`, with the working folder set to the exe's
  folder and no console window. Hosted, it has no tray icon or settings window of its own. It quits when the parent
  is gone.
- aLogs starts it while its switch (`/sanctum/enabled` in aLogs' settings) is on and the game's window is there, and
  stops it when the switch goes off or a minute after the game's window has gone (`game_gate.rs`). It looks every
  2 s and starts it again if it stopped.
- **Exit code 3:** a standalone copy is already running (its single-instance lock). aLogs waits 15 s before trying
  again and tells the player.
- **To stop it**, aLogs writes a `quit` command (below) and waits up to 3 s for it to save and exit, then ends the
  process.

### Files (all under `%LOCALAPPDATA%\SanctumHelper\`)
| File | Written by | What |
| --- | --- | --- |
| `settings.json` | both | Its options. The Sanctum Helper page edits them (`sanctum_save`, merged key by key; `Layers` merged inside). It reloads the file when it changes. aLogs keeps `WindowTitle` and `RecordableOverlay` in step with its own General Settings (`share_settings`). |
| `hosted\info.json` | Sanctum Helper | The choices its page offers (languages, layers...). |
| `hosted\status.json` | Sanctum Helper | What it sees. It must carry `time` (ms since 1970); one older than 5 s counts as not running. The meter reads `inRun` (an Egg Heist run is on) to know where you are: while it is on, the meter isn't idle (it looks and reads more often, `diag.rs` `idle`), takes whole pictures (`pacing.rs`) and skips the boxes that can't show in Egg Heist (`screens.rs` `place`). Egg Heist's input hold doesn't use it: that starts when the end screen is spotted (`egg.rs`). |
| `hosted\cmd-<ms>-<pid>.json` | aLogs | A command: written to `.tmp` then renamed. Sanctum Helper picks it up and deletes it. `{"command": ...}` is one of `new-run`, `position-map`, `capture-key`, `capture-pad`, `clear-pad`, `render-layout` (`layout`, `width`, `height`), `open-logs`, `quit`. |

### Notices
- While the meter's `status.json` (`%LOCALAPPDATA%\aLogs\meter\status.json`) says `"notices": true` and is under
  5 s old, Sanctum Helper hands its notices to aLogs instead of showing its own.
- Each notice is a JSON file in `%LOCALAPPDATA%\aLogs\meter\notices\`, written whole then renamed. Its name starts
  with .NET ticks (20 digits), so notices sort by time.
- Contents: `{head, detail, accent: "#rrggbb", screen: [x, y, w, h] of the game's client area or null, from: "sanctum"}`.
- `from` is the notice kind in `plugins.json`. aLogs drops `sanctum` notices while Sanctum Helper's switch is off.
  Sanctum Helper's own "Notifications" option (`ShowNotifications`) decides whether it sends any at all.

### The game picture
- It reads the game from aLogs' shared capture (`Local\aLogs.Capture.v2`) and never captures on its own while aLogs
  runs. See [shared-capture.md](shared-capture.md) for the layout and how to ask for an area.
- The DPS meter's switch doesn't affect it: the capture serves whoever asks.
