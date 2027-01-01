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

Plug-ins can also be made **outside aLogs**, by anyone, and installed and updated by aLogs on their own (GitHub issue
340; the owner's decisions of 10 Dec 2026). See [Plug-ins of their own](#plug-ins-of-their-own) below, and
[plugin-makers.md](plugin-makers.md) for the people who make one. Sanctum Helper is the first.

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
| The game's list of Battle Parties (each one's name and Aniimo, for the Team Builder's import) | core (sent like the Sim teams, by UID) | `crates/alogs-meter/src/battle_parties.rs` |
| The player's Aniimo as the game's Aniimo page shows them (level, CP, Star Up, stats, potential, personality, skills by the names under their signs, trait, grade, held item, for the Team Builder's import). Only what two looks agree on; an Aniimo is told by its portrait and CP, never by a name. One of a Battle Party or one chosen in the storage, its two tabs in any order; trained since or changed, it takes the place of what was known of it. Kept in `<data>\aniimo-builds\<uid>.json`; off with `team_import`, like the Battle Parties. Whenever somebody starts to play, the app first asks the site for both lists of that game account (`<data>\from-site\<uid>.json`), and the meter puts them to its own: a PC that never read them goes on with what another one read, and nothing is sent before (`crates/alogs-app/src/own_lists.rs`, `crates/alogs-meter/src/from_site.rs`). Both lists wait in the queue behind everything else: 400, 409, 413 and 422 set one aside, any other answer lets it wait ten minutes. The button "Go through my Battle Parties" on My Collections writes `<data>\party_walk.json`; the meter then opens the page (the game's key P, or the menu's tile), goes through the list of parties and clicks each Aniimo in them ("Update": only the parties whose Aniimo or CP aLogs doesn't know yet; neither works without the game's window) once on the first two tabs, never in a run or a fight. A click on a party puts it in use in the game, so the one from before is chosen again at the end; an empty party, the card that sells another one, a card's pencil and the sign that takes an Aniimo out of its party are never clicked. It stops as the walk through the Aniilogs does, and says so when another party is in use then. How it stands: `<data>\party_walk_state.json` | core (sent by UID) | `crates/alogs-meter/src/aniimo_page.rs` (reading, sending), `party_tour.rs` (pictures, clicks), `party_walk.rs` (what to click next) |
| The game's Aniilog share pictures (Aniilog > Overview > Form Mode > share button), ticked on the player's own checklist. Read from the game's Pictures folder, never in a fight; a place counts only when its form's portrait is there in full colours, and a tick is only ever added, once per character. Kept in `<data>\aniilogs\<uid>.json`; off with `aniilog_ticks` | core (sent with the sign-in of the picture's UID) | `crates/alogs-meter/src/aniilog_export.rs` |
| The Sparkling types of each form (Type I to X, Dazzling, Shadow), ticked on the same checklist. Read from the Aniilog's list "Switch Form" whenever it is open in Form Mode; who it is about is told by the marked portrait, and one unclear place means nothing is read. The button "Go through my Aniilogs" on My Collections writes `<data>\aniilog_walk.json`; the meter then goes through all four Aniilogs with the mouse and the keys K (the game's own for the Aniilog; where it was changed, the menu's tile is clicked), Esc and right arrow, never in a run or a fight. It stops as soon as the player moves the mouse or leaves the game, and with a notice when neither the Aniilog nor the game's menu comes up within three tries. Kept in `<data>\sparkling-types\<uid>.json`; off with `aniilog_ticks` | core (sent with the sign-in of the character that plays) | `crates/alogs-meter/src/sparkling_types.rs` (reading, sending, clicks), `aniilog_walk.rs` (what to click next), `crates/alogs-reader/src/aniilog_pages.rs`, `sparkling_list.rs` |
| The pages of the Journey Journal (Writings, Landscapes, Curio), ticked on the same checklist. Only the button "Go through my Journal" on My Collections reads them: it writes `<data>\journal_walk.json`; the meter then opens the Log (L, the game's own key), the Journal and each of its parts with the mouse, in a window of any shape, never in a run or a fight. Entries and pages are told by the game's own words in its own letters, compared in every language, and a part counts as read only when as many pages are found as the game itself counts. (The Dev switch `journal-every-page` takes no shortcut by that count: every page is turned to, for a test with a complete Journal.) It stops as soon as the player moves the mouse or leaves the game. Which tick a page is comes from the site (`GET /api/progress/journal`). Kept in `<data>\journal\<uid>.json`; off with `journal_ticks` | core (sent with the sign-in of the character that plays) | `crates/alogs-reader/src/journal.rs`, `crates/alogs-meter/src/journal.rs`, `journal_walk.rs` (`tests/journal_words.rs` after a game update); `crates/alogs-app/src/my_aniimo.rs` |
| The Lost Sanctum layout, nests, key rooms | Sanctum Helper | its own program and repository, github.com/AniiLogs/SanctumHelper; aLogs keeps its page and launcher (`crates/alogs-app/src/sanctum.rs`, `ui/sanctum.js`) |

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

## The game's saved data (`game-saved.json`)

The game keeps Unity PlayerPrefs in `HKCU\Software\Aniimo\Aniimo`; each account's values are named
`<uid><Key>_h<hash>`. With General Settings › Account › "Read the game's saved data on this PC" on (`game_saved.read`;
its default is `READ_BY_DEFAULT` in `crates/alogs-app/src/game_saved.rs`, the one place it is set, and counts until the
player changes the switch), the app reads that key every 2 s while the game runs (the game gate's helpers phase: with
the game, and through the minute after it). It keeps only the values whose names start with this session's UID
(followed by something other than a digit), taken from Player.log as the meter does, never a remembered one. Other
accounts, values named by other players' UIDs and the game's own settings are skipped.

It writes `%LOCALAPPDATA%\aLogs\meter\game-saved.json` whole (`.tmp`, then rename), only when the values changed:

```json
{"time": 1765650000000, "values": {"CampCarDispatchRewardItemIds_100123": 9}}
```

- Names lose the UID in front and the `_h<digits>` at the end. No UID anywhere in the file.
- DWORD: a number (signed, as Unity's ints); QWORD (Unity's floats, f64 bits): a number; binary (a UTF-8 string with a
  trailing NUL): a string.
- `values` is empty while the UID isn't known yet (before login) or the game has no saved data.
- The file is deleted when the switch goes off or the game has gone. aLogs sends none of it.

Plug-ins read only this file, never the registry, and fall back to the screen when it isn't there. First user: Aniimo Outings, which checks its Trip Rewards reads against `CampCarDispatchRewardItemIds_<itemId>` (that
item's total from the last trip that brought it, never cleared).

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
| `checklist` | Plug-ins of their own: `true` syncs the pins it marks with the player's checklist on aniilogs.app through aLogs (`crates/alogs-app/src/checklist.rs`; the plug-in never gets the sign-in or the UID). Off in developer mode. |
| `sidebar` | Plug-ins of their own: `false` gives it no sidebar entry; its row in General Settings › Plug-ins › Your plug-ins (a row per installed plug-in with its switch; Approved plug-ins, the other tab, has Install) is all it has, and under Details (closed at first) its about line, features, state and settings page if it has one, in aLogs' own look; its page isn't shown (missing: `true`). aLogs keeps Aniimo Outings there whatever its `plugin.json` says (`alogs_plugins::manifest::SETTINGS_ONLY`; owner, 13 Dec 2026). |
| `needs` | `reader`: the meter process must read the game. `capture`: the app's screen capture. `input`: aLogs may take control of the game. |
| `notices` | Each notice kind it owns, with the setting that turns it off (`null`: only its switch). |
| `log` | Its tag in `meter.log` (`[leaderboards] run sent`). The core's lines have none. |
| `icon` | A picture in its folder for its sidebar entry, or `null`. |
| `settings` | Its General Settings tab: an .html file in its folder (plug-ins of their own), or `null` (the built-in ones keep their settings on their page). |
| `min_alogs` | The lowest aLogs it works with, or `null`. |
| `updates` | Where its updates come from: `"alogs"` (built in: it updates with aLogs) or `"approved"` (a plug-in of its own, from the owner's signed list; Sanctum Helper's entry stays here because aLogs keeps its page and switch). |

Every plug-in description has these fields: the built-in entries here and each plug-in's own `plugin.json`
(`crates/alogs-plugins/src/manifest.rs`, which a test holds this list to). A plug-in of its own also has `version`, and
`exe` and `args` when it has a program.

## Rules every plug-in follows

- **Nothing without the game.** While Aniimo's window isn't there, aLogs rests (`crates/alogs-app/src/game_gate.rs`):
  no button over the game and no hooks; the meter, the shared capture and audio and Sanctum Helper's process start
  with the game and stop a minute after it has gone, and Sanctum Helper takes its key hook off as soon as it goes.
- **Its own switch only.** Whether it runs depends on its switch, nothing else. The meter reads the game while any
  plug-in that `needs` the `reader` is on (`plugins.meter_mode`):
  - DPS meter on: the meter reads and shows.
  - DPS meter off, leaderboards on: the meter still reads, but nothing of it shows. Bosses out in the world aren't
    followed.
  - Neither on: the meter rests, unless Run History records something (docs/run-history.md): then it reads as with the
    DPS meter off.
- **The button.** It switches the plug-ins picked in General Settings › The button over the game
  (`button.controls.<id>`, all of them by default).
  - With any of those on, a press turns them all off and remembers which were on (`overlay_button.json` `resume`).
  - The next press turns those back on.
  - Its own notice ("aLogs off" / "aLogs on") is `notifications.button`.
- **Its notices are its own.** A notice of a plug-in that's off, or of a kind its setting turns off, is dropped
  (`plugins.notice_owners`). Where notices show and how they move is the core's
  (`notifications.place`, `locked`; `comes`, `goes`, `moves`, `stays`: `crates/alogs-meter/src/notice_motion.rs`).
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

## Plug-ins of their own

Made outside aLogs, installed and updated by it, one by one (GitHub issue 340). The code: `crates/alogs-plugins`
(the description, the approved list and its signature, the checks on a download), `crates/alogs-app/src/plugin_host.rs`
(installing, updating, running, developer mode) and `crates/xtask/src/plugin.rs` (`plugin-pack`, `plugin-approve`).

### The approved list (owner, 10 Dec 2026: approved list only)
- One JSON file, `approved.json`, names each approved plug-in: id, name, version, lowest aLogs, download URL, sha256 and
  size. `approved.json.sig` beside it is its minisign signature, made with the owner's key (the updater's, kept on his
  PC in `%USERPROFILE%\.tauri`; never in CI or any repository). The signed comment starts with `alogs-plugins-list`, so
  no other signature of that key (an installer's) passes for a list.
- The public key is aLogs' own updater key (`tauri.conf.json`), compiled in. aLogs fetches the list from
  `alogs_plugins::LIST_URL` (no rate limit: our own host) at its start and every 15 minutes while it runs, minimized
  or in the tray too (`CHECK_EVERY`; owner, 11 Dec 2026). It also checks when the Plug-ins tab or a plug-in's page
  opens (at most once a minute), on **Check now** and on About › **Check for updates** (which checks aLogs and every plug-in at once). It never takes a list older (`issued`) than the one it has.
- aLogs installs nothing the list doesn't approve (by name, or by its repository's org: below), and no download whose
  size and sha256 aren't what was approved. A plug-in the newest list no longer approves isn't run any more.
- **How a plug-in ships** (the standard, owner, 10 Dec 2026): it lives in its own repository and ships as a **GitHub
  release** there, its zip (`<id>-<version>.zip`, `plugin.json` at its top) a release asset. aLogs downloads it from
  GitHub.
- **Approval is per plug-in** (owner, 11 Dec 2026: "if it's an approved plug-in, it should go through; automatically,
  including updates").
  - Each list entry names the plug-in's GitHub repository (`repo`). aLogs follows that repository's latest release
    (`GET /repos/<repo>/releases/latest`) and offers it as an update or install (`plugin_host.rs offered`).
  - It installs a release only when (`alogs_plugins::release`):
    - it is that repository's own release (no draft or pre-release), with tag `v<version>` and an asset named
      `<id>-<version>.zip` at `https://github.com/<repo>/releases/download/<tag>/`;
    - the download matches **GitHub's own sha256 digest** of the asset. GitHub computes it on upload, so it is stronger
      than a checksum file the plug-in's own workflow could publish;
    - the zip's `plugin.json` has the same id and version;
    - the version isn't in the entry's `blocked_versions`.
  - What was installed keeps its release record (`<version>.release.json`) with the signed list, and is checked
    against both each time it is about to run.
- **Approval by organisation** (owner, 21 Dec 2026: every plug-in under AniiLogs is approved). The signed list may
  carry `"orgs": ["AniiLogs"]`: every repository that org owns is then approved as a whole, with no entry per plug-in.
  The owner accepted the risk that anyone with write access to the org can ship to every player; the line is signed,
  so taking it off stops it.
  - At each check aLogs lists the org's repositories (`GET /orgs/<org>/repos`, cached like releases) and asks each one
    for its latest release (`plugin_host.rs org_offers`). A repository counts when GitHub gives the org as its owner
    (owner and full name compared exactly but for case), it is public and not a template (the plug-in template's
    `example` isn't a plug-in), and it isn't a listed plug-in's repository. Its latest release counts when it carries
    exactly one asset `<id>-<version>.zip`, read by the same rules as a listed plug-in's (above).
  - **A listed id comes only from its entry:** a plug-in the list names (`sanctum`, `overworld-map`, `aniimo-outings`)
    is never taken from any other repository, in the org or not. An id two org repositories publish is offered by
    neither.
  - Forks and repositories moved to another owner don't count: the owner is another account.
  - The name and lowest aLogs shown before installing come from the repository's `plugin.json` at the release's tag
    (else the repository's name); the zip's own `plugin.json` is then checked as for every plug-in.
  - Installing and running (`alogs_plugins::release::approved_by`, used by `installed::install` and `installed::check`
    before every start): a plug-in the list doesn't name passes only when its kept release record names a repository
    of an org that the signed list kept with it approves, and it is that repository's own asset. With the org line taken
    off the newest list, it stops ("withdrawn").
  - Older aLogs (0.1.43 and before) ignores `orgs` and keeps to the listed plug-ins; the format stays 1.
  - `cargo xtask plugin-approve --org AniiLogs` adds the line and signs the list; `--org AniiLogs --remove` takes it
    off. Like every signing, it uploads nothing.
- **Blocking a version:** `cargo xtask plugin-block <id> <version> [--undo]` re-signs the list with it blocked. aLogs
  never installs it, and a copy that runs it stops until the next release, which is offered at once. Removing a plug-in
  from the list stops it everywhere. A plug-in approved by its org has no entry: its blocked versions go in the list's
  `blocked` (`{"<id>": ["1.0.3"]}`), and `plugin-block <id> "*"` withdraws every version of it.
- **GitHub's limits:** the unauthenticated API allows 60 requests an hour per address.
  - aLogs asks once per approved plug-in at each check (every 15 minutes, page opens at most once a minute), plus once
    per approved org and once per repository of it (at most 50). A repository with no release (a 404) isn't asked
    again within the hour.
  - It keeps the answer with its ETag (`plugins\github-cache.json`) and asks again with `If-None-Match`. An unchanged
    release is a 304, which doesn't count against the limit.
  - When GitHub says to wait (`Retry-After`, or `x-ratelimit-remaining: 0` until `x-ratelimit-reset`), it asks nothing
    about that repository until then.
  - Offline, limited or waiting, it uses the copy kept last time.
- **The pinned version:** each entry still names one version with its download (`version`, `url`, `sha256`, `size`),
  the last one approved by hand. Builds before 0.1.40 B12 install only that, and newer builds fall back to it when
  GitHub can't be read. The list format stays 1, so older builds read the same file.
- **Approving** happens on the owner's PC: `cargo xtask plugin-approve <id> <version> <release-url>`.
  - The release's page is `https://github.com/<owner>/<repo>/releases/tag/<tag>`; an asset's own address or a file
    work too.
  - It records the repository, downloads the asset, checks it against GitHub's digest and its own `plugin.json` (same
    id and version, a valid description), pins it, keeps blocked versions, signs the list and checks the signature
    against the app's public key.
  - It keeps the list and a copy of the download in `builds/plugins/` at the top of the main checkout (git-ignored) and
    uploads nothing: it says what goes where.
- **The installer's copy** of a default plug-in (`cargo xtask resources`) is the release aLogs would offer: the
  repository's latest that passes, else the pinned version. It comes with its record (`<id>.release.json`).
- **Hosting:** only the signed list is ours: R2 `aniilogs-data-prod`, keys `plugins/approved.json` and
  `plugins/approved.json.sig`, served read-only by the site's API at `https://aniilogs.app/api/plugins/...`
  (aniilogs.github.io PR 254; uploaded with `npx wrangler r2 object put ... --remote`, the owner's say-so). The
  route also serves `plugins/<id>/<id>-<version>.zip`, where Sanctum Helper 1.0.0's download is, from before releases
  were the standard; new versions aren't copied there.

### Installing and updating
- **One place, one way** (owner, 10 Dec 2026): every plug-in, Sanctum Helper included, lives only in
  `%LOCALAPPDATA%\aLogs\plugins\<id>\` (no admin rights), unpacked from its approved release zip
  (`alogs_plugins::installed`): `current.json` names the version that runs (and whether it came with the installer or
  as an update); each version keeps its folder `<version>\`, its release zip `<version>.zip` and the signed list that
  approved it (`<version>.approved.json(.sig)`). Their data goes in `%LOCALAPPDATA%\aLogs\plugin-data\<id>\` (Sanctum
  Helper keeps `%LOCALAPPDATA%\SanctumHelper\`).
- Before aLogs runs a copy (at its start, after each update and each new list) it checks it again: the kept list's
  signature, the zip's sha256, and every unpacked file's size and CRC-32 against the zip. A copy changed since it was
  installed is refused (General Settings › Plug-ins says why) and doesn't run; there is no second copy to fall back on.
- **Default plug-ins** ship with every install, installed and on (a player can switch one off, and it stays off):
  Sanctum Helper and Aniimo Outings (owner, 13 Dec 2026), named in `crates/xtask/src/resources.rs` `DEFAULT_PLUGINS`.
  Each must be on the approved list and its `plugin.json` must say `"default": true` (no `opt_in`), or the build
  stops. Its switch, unset, is on: the same for new installs and for existing ones that get it with an update. The
  installer carries their release zips, not the plug-ins: `cargo xtask resources` (in `build-rc`, `build-release` and `preview`) downloads each
  one's newest approved release (checked with the app's public key; size and sha256 against the signed list; kept in
  `target/plugin-cache`) into `resources\plugins` with that list. At aLogs' start (`plugin_host.rs seed_from_installer`)
  each is installed into the plug-ins folder when it is newer than what is there, or nothing is; from then on it is
  updated like any other. An older installer never replaces a newer update. Nothing of Sanctum Helper is built in
  aLogs. `ALOGS_PLUGINS_LIST` (a URL or a file) and `ALOGS_UPDATER_PUBKEY` point the build at a test list.
- Under each plug-in's name in the sidebar, a small line shows its installed version ("v1.0.2"; owner, 11 Dec 2026:
  what version they have at a glance). An update, an update under way or a problem takes that line's place, and the
  version comes back once it is done.
- When the window is too low for every sidebar entry, those from the first plug-in to the last scroll, without a scroll
  bar: a fade and a small arrow show that there are more. The entries above and below them stay as long as two plug-ins
  fit between them, and the bottom (aLogs' update, what aLogs is doing, the account) always shows (owner, 30 Dec 2026;
  `crates/alogs-app/ui/nav-order.js`).
- When the list has a newer version, **"Update available"** shows under the plug-in's name in the sidebar (and in General
  Settings › Plug-ins). A click downloads it, checks it, stops the plug-in, swaps `current.json` and starts it again
  (with the game, as always). Nothing else restarts.
- An update that needs a newer aLogs (`min_alogs`) is downloaded and waits (`pending.json`); the line says "Needs aLogs
  x.y.z", and a click then installs aLogs' own update, which restarts aLogs. The waiting update is swapped in at the next
  start of an aLogs new enough.
- app.log says each step (`plug-ins: ...`).

### General Settings › Plug-ins
- **For everyone** (owner, 11 Dec 2026: "let players install approved plugins normally"). It lists every plug-in
  (version, where it came from, its update, why one is refused), the approved ones not installed (**Install**, one
  click: downloaded, checked and installed like an update, then it has its own sidebar entry) and **Check now**. It's a
  tab here rather than a sidebar entry because the sidebar is where each plug-in has its own place; this is the list
  that manages them, next to aLogs' other settings.
- **Developer mode adds** (`--dev-plugins`, 10 Dec 2026) **Open plug-ins folder**.
- **The switch on a plug-in's row** (General Settings › Plug-ins › Your plug-ins, for everyone since 0.1.42; owner, 19 Dec
  2026: "it's a switch to completely disable or enable the plug-in") is its load switch (`/plugins/<id>/loaded` in
  settings.json, on unless turned off, kept across restarts). Off, aLogs doesn't load it at all: it isn't started, and
  it has no sidebar entry, page, settings tab, place on the button over the game or notices. Turning it back on loads it
  at once: the next look (`plugin_host::ensure`, on every save of the settings) works out what runs again and the window
  shows it, with no restart.
- A plug-in without a sidebar entry (Aniimo Outings) has no other switch: loaded, it is on, and the button over the game's
  "on" press always turns it on.
- That switch is the second of two. The everyday one stays: the switch in the sidebar (`/sanctum/enabled`,
  `/plugins/<id>/enabled`) runs a loaded plug-in or not, and the button over the game turns it off and on. The load switch
  is the one that takes it out of aLogs.
- A plug-in that isn't loaded gets no "Update available" (it has no sidebar entry); the tab says when a newer approved
  version is out. Loading it brings the badge back.
- **Auto update** (owner, 14 Dec 2026: "it should automatically download and install and then restart it (everything i
  would do manually) if it's checked"): a checkbox on each installed plug-in's row (not a developer copy), saved per
  plug-in as `/plugins/<id>/auto_update` in settings.json, **off** unless ticked.
  - Ticked, `plugin_host::auto_tick` looks every 10 s (minimized or in the tray too) whether the plug-in has an approved
    update it may take: newer than what runs, this aLogs new enough for it, nothing under way. It then does what the
    Update button does (`update_blocking`): download, check against the signed list, install, stop the plug-in and
    start the new one. aLogs itself never restarts.
  - **Never in a run** (`plugin_host::in_run`): it waits while any of three says you're in one.
    - **The game's Player.log** (`network::log_in_run`; owner, 14 Dec 2026: "yeah lets add it to squash this future
      issue"): the area you're in is served by a dungeon server, which is what an Egg Heist match (its island and its
      Sanctum), Interlink and the Holo-Battle Sim are. It reads the lines `client 0x.. connect to <...>-dungeon-N-gate...`
      (or `line-N`, `singleworld-N` for the open world) and the `KcpClient(0x..) onResolve ok, address=...` (or
      `TcpClient(0x..) tryConnect endpoint=...`) that follows, with alogs-gamelog's `net::NetLog` (`in_instance`); the
      same follower as General Settings › Network, which reads only what the log gained. It works with the meter off.
      It counts only while the game runs (the log of an earlier session says nothing about now), and says nothing
      until the log has named an area.
    - **The meter's status.json** `in_run` (alogs-meter `Meter::in_run`: a fight or boss bar, an Interlink or
      Holo-Battle Sim scene, an Egg Heist match, a result being read) or a fight.
    - **Sanctum Helper's status** `inRun` (a Sanctum run).
    - Only fresh status files count, so with the game closed it goes ahead. Meanwhile the row says "Updates to
      <version> once you're between runs".
    - **Known limit:** a boss fight out in the open world with the meter off (every plug-in that needs it switched off)
      can't be seen: the open world isn't on a dungeon server, and only the meter reads the boss bar.
  - Done: a notice on the game ("Sanctum Helper updated to 1.0.13", only while the game's window is there) and the same
    in the window. Failed: the old version keeps running and the row says why ("Auto update to … failed, … kept: …");
    that version is tried again after the next check of the list (every 15 minutes, or Check now).
  - Off by default: an update restarts the plug-in, and a player should choose that; the button and "Update available"
    still offer every update to those who don't tick it.

### Running one
- Sanctum Helper as before (below); `sanctum.rs exe()` takes the copy `plugin_host` checked in the plug-ins folder. The
  elevated session (the game runs as administrator) runs the same copy: its broker (alogs-meter `elevated.rs`) finds it
  in the plug-ins folder itself and checks it against the owner's signed list (the key compiled in,
  `alogs_plugins::installed::OWNER_KEY`) right before it starts it; a request never names a program, and an unsigned or
  changed copy never runs elevated.
- Any other with an `exe`: run while its switch (`/plugins/<id>/enabled`, in the sidebar) is on, when its plugin.json
  `runs` says (owner, 17 Dec 2026: the plug-in chooses): `"game"` (missing too) starts it with the game's window and
  keeps it through the minute's grace; `"page"` runs it while its page is open in the window (the window says which
  page is open: `plugin_viewing`) and a minute after; `"always"` runs it whenever aLogs does (`plugin_host::should_run`).
  Started as
  `<exe> <args> --parent <aLogs pid> --data <its data folder>` (also `ALOGS_PLUGIN_DATA`), from its folder, with no
  console (it may open windows of its own); stopped like Sanctum Helper (a `quit` command file, then ended after 3 s); started at most every 10 s.
- Its page and its settings tab are its own .html files, shown in a sandboxed frame (scripts only, no same origin, so no
  `window.__TAURI__`). They talk to aLogs only through messages: [plugin-makers.md](plugin-makers.md).
- A plug-in of its own may need `capture` and `input`; `reader` isn't offered to them yet (nothing of the meter's reads
  reaches a plug-in), and `plugin.json` is refused with it.

### Developer mode (`--dev-plugins`)
- A launch option, like a game's `-dx12`: `alogs-app.exe --dev-plugins` (a shortcut's Target). For that launch only;
  nothing is saved. A second start while aLogs runs only shows the running one, in the mode it started in.
- It also loads unsigned plug-ins from `%LOCALAPPDATA%\aLogs\plugins-dev\<id>\` (its `plugin.json` must still pass the
  same checks). These are never downloaded or updated, and one there takes the place of the approved copy of the same id.
- A banner across aLogs says it is on and names the unsigned plug-ins.
- General Settings › Plug-ins (above) adds Open plug-ins folder.
- **No leaderboard runs are sent while it is on** (owner, 10 Dec 2026): the app starts the meter with
  `ALOGS_DEV_PLUGINS=1` (also through the elevated broker), and the meter's sender (`submit.rs`) then queues no run and
  no clip, sends nothing (presence, character link and the schedule upload included) and leaves what was queued before
  for a normal start. meter.log: `leaderboard submissions: held`. The Leaderboards page says why.

## Sanctum Helper: what aLogs and it agree on

Sanctum Helper is its own program, in its own repository, github.com/AniiLogs/SanctumHelper (Rust, `crates/alogs-sanctum`
there, no .NET needed; its author's first version was C#). aLogs talks to it only through what's listed below, so it can
change freely inside as long as these hold. The aLogs side is `crates/alogs-app/src/sanctum.rs`; the Sanctum Helper side
is its `src/hosted.rs`, `shared_capture.rs` and `notices.rs` (ports of its `Hosted.cs`, `SharedCapture.cs` and
`SharedNotices.cs`). It uses aLogs' shared crates (`alogs-pil`, `alogs-capture`, `alogs-gamedata`) as git dependencies
pinned to an aLogs commit: a change to them reaches it when that repository moves its pin.

### Starting and stopping
- It runs from `%LOCALAPPDATA%\aLogs\plugins\sanctum\<version>\SanctumHelper.exe`, with its `Assets` and `plugin.json`
  beside it, as every plug-in does (above). From 17 Nov to 10 Dec 2026 aLogs built the Rust port itself and bundled it
  in `resources\sanctumhelper` (`crates/alogs-sanctum`, mirrored to that repository by the retired
  `cargo xtask sanctum-mirror`); B16 and older bundled its .NET build.
- Since 0.1.40 it is a plug-in of its own (above), and a default one: the installer carries its newest approved release
  zip, which aLogs installs into the plug-ins folder at its start, and a newer approved release replaces it there.
  Layouts and map art (its `Assets`) come with each release. Its code, its `plugin.json` and its releases live in
  github.com/AniiLogs/SanctumHelper (owner, 10 Dec 2026): that repository's workflow publishes a GitHub release when
  `plugin.json`'s version goes up on its main, and the owner approves it with `plugin-approve`.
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
| `game-maps\current.json` | Sanctum Helper (1.0.24+) | The maps it built from the player's installed game and uses: `{folder, version, made, layouts, pictures, files: [[name, bytes]], ...}`; the build is in `game-maps\<folder>` (`b-<ms>`). aLogs only reads it, for the line under **Build maps**. |
| `game-maps\building.json` | Sanctum Helper (1.0.24+) | A build of those maps: `{state, pace, time, done, total}`, `state` `building` (rewritten every 0.4 s; silent for 5 s, it is gone), `done` or `failed` (with `code`: `no_game` or `error`). |

### Maps built from the installed game (Sanctum Helper 1.0.24+)
- Sanctum Helper reads every Lost Sanctum and the island from the game's own files into `game-maps` (its `build.rs`)
  and uses them in place of the maps that came with it. It does so by itself, behind everything else on the PC,
  when the game's files are not the ones its build is of.
- **Build maps** (Sanctum Helper › General; **Rebuild maps** once a build is there) starts its program as
  `SanctumHelper.exe --build-maps` (`sanctum_build_maps`): a one-shot at full pace that runs beside a Sanctum Helper
  that is running, and with the game closed. It ends with 0 (built), 4 (another build at full pace is going on) or
  5 (not built). aLogs never starts an older Sanctum Helper that way: it would take the argument for nothing.
- The page reads the two files above each second (`sanctum_state`'s `maps`: `can`, `built`, `building`, `failed`).
- A running Sanctum Helper that sees a new build ends between runs, and aLogs starts it again within seconds (as
  after any end): it then has the new maps.

### The live map page (Sanctum Helper 1.0.13+)
- Sanctum Helper serves the whole map with the player on it to a browser (its `web_map.rs`), at
  `http://localhost:47615/` (`WebMapPort`, or the next free of the 10 from it). The page zooms, pans, fits and follows
  in the browser; nothing is drawn while no page is open.
- Other devices on the network: `WebMapNetwork` (off by default) in settings.json; Sanctum Helper then makes
  `WebMapCode` and answers other addresses only with `?code=<it>`. Windows may ask once to let it through the firewall.
- `hosted\status.json` carries `webMap: {local, network}` (network null while the switch is off). aLogs' Sanctum Helper
  page shows them: **Open the live map** on the Status tab, and on the General tab the network switch with the
  address and a Copy button. `open_target` opens only `http://localhost:<port>/` over plain http.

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
