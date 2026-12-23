# aLogs: Aniiloger's Companion App

aLogs is an unofficial companion app for the game Aniimo, on Windows 10 and 11. It shows a DPS meter over boss
fights, keeps your results, draws the Lost Sanctum's map in Egg Heist and, if you turn that on, sends your records to
the [AniiLogs](https://aniilogs.app) leaderboards. A community project, not affiliated with Aniimo or its developers.

**What it reads from the game:** its picture, its sound during boss fights (Aniimo's only, and nothing is recorded),
its own text log, and some of its files: boss data, fonts, icons, and the photos you take in the game. It never
reads or writes the game's memory, never looks at its network traffic and changes none of its files. It presses the
game's buttons for you only if you turn Automation on (see Leaderboards below).

![The DPS window next to the boss bar, with made-up numbers](crates/alogs-app/ui/img/world-map.jpg)

## What it does

Each part has its own switch, and none needs another.

### DPS meter

- **DPS window:** team DPS, DPS over the last 5 seconds, team damage and fight time, worked out from the boss's HP
  bar. It shows wherever a boss bar does: the open world, Holo-Battle Interlink and the Holo-Battle Sim.
- **HP labels on the boss bar:** HP left in % and in numbers, and the BREAK gauge.
- **Yours to place:** a spot for each mode, or drag it anywhere and lock it. An example window lets you place it
  without a fight, and you choose how dark its background is.
- **After a boss in the open world,** the final numbers stay up for as long as you set.
- **Boss kill sound** (a switch): in the open world, the sound the game plays with the killing blow times the end
  of the fight.
- **"You're being attacked":** an alert when you lose HP while you're tabbed out of the game.

### Your records, on your PC

- **Every boss fight is logged,** reading by reading, and your results, Battle Data numbers and scores are saved
  as the game shows them. A short note on the screen says what was saved.
- **Report a problem** (Dashboard): sends your logs to the developers, with a note and screenshots if you like.
  Your Windows user name, PC name, sign-in and e-mail addresses are taken out first.

### Leaderboards and profile (optional, off until you turn it on)

- **Sign in with Discord** and link your character: one UID belongs to one AniiLogs account.
- **Your records go to the [AniiLogs leaderboards](https://aniilogs.app/leaderboard/)** under your in-game name:
  Holo-Battle Interlink runs (score, stars, time, team DPS and every player's Battle Data), Holo-Battle Sim wins
  (your team and gizmos) and Egg Heist matches and rank.
- **Screenshots go with a run** (the switch "Attach the screenshots as proof", on unless you turn it off):
  pictures of the screens the run was read from, which are the result, Battle Data and the Sim's Victory and Gizmo
  screens. Anyone can open them from your entry on the leaderboards.
- **A small notice over the game** when a record is sent, and when it moved your ranking.
- **Automation** (its own switch, off by default): when a run ends, aLogs presses the game's buttons for you, such
  as View Battle Data, the Sim's Gizmo screen and Next after an Egg Heist match, and holds your own presses for
  those seconds so no screen is skipped. Ctrl+Shift+F12 gives them back at once.
- **Online status** on your profile (a switch): Online, AFK or Offline.
- **Photos:** the photos you take in Aniimo go to your AniiLogs profile, the ones you pick or every new one by
  itself.
- **The AniiLogs website** in a tab of the app, with the same themes.

### Sanctum Helper (Egg Heist)

- **The Lost Sanctum's layout on your map:** nests, key rooms and where you are. Sanctum Helper is
  [sargeeva's project](https://github.com/sargeeva/SanctumHelper) (MIT), a default plug-in that comes with aLogs and
  updates on its own from its repository's releases ([AniiLogs/SanctumHelper](https://github.com/AniiLogs/SanctumHelper)).

### The app itself

- **A button over the game,** in the game's own icon row: one press (or its hotkey, Ins, or a controller button)
  turns aLogs' parts off, the next brings them back.
- **It rests while Aniimo isn't running:** nothing over your screen and no keyboard or mouse watching. The meter
  and Sanctum Helper start with the game and stop a minute after it closes.
- **In your language, and the game's:** the game's screens are read in all 13 of its languages, with nothing to
  install ([docs/game-languages-test.md](docs/game-languages-test.md)); player names in Latin, Korean, Cyrillic,
  Chinese, Japanese and Thai letters. All of aLogs shows in the game's 13 languages, following the language you play
  Aniimo in (or the one you pick, the same as on the AniiLogs website when signed in;
  [docs/languages.md](docs/languages.md)).
- **Overlays in recordings and screenshots, or not:** you choose.
- **Also:** a tray icon, start with Windows, where notices show, a Performance tab that makes aLogs lighter or
  finer, and a setup guide on the first start.

### Updates and betas

- **aLogs updates itself:** it checks for a new version, downloads it in the background and installs it when you
  say so, now or the next time it opens. Every update is signed and checked before it installs.
- **Get beta updates** (About): public betas of the next version, before it is released.

## Make a plug-in

aLogs is built as **a core and plug-ins**, so anyone can add to it. The core does the hard, shared work once; each
plug-in uses as much of it as it needs, next to the others, without getting in their way. That is why Sanctum Helper
moved out into a repository of its own: it is a plug-in like any you could make.

**What the core gives every plug-in:**

- **The game's picture**, captured once and shared ([docs/shared-capture.md](docs/shared-capture.md)). Plug-ins read
  it; none captures the screen on its own, so ten plug-ins cost the game no more than one.
- **Notices over the game**, in the same place and style as aLogs' own, queued so two plug-ins never draw over each
  other.
- **A place in aLogs:** a sidebar entry with an on/off switch and its version, its own page, a General Settings tab,
  and the button over the game, which turns it off and on with the rest.
- **Starting and stopping its program** when the plug-in chose (`runs`: with the game, while its page is open, or whenever aLogs runs), and its
  own data folder. Its program runs on its own: if it crashes, aLogs
  and the other plug-ins carry on, and aLogs starts it again (at most every 10 seconds).
- **Installs and updates:** players install it from General Settings › Plug-ins, and every release you publish on
  GitHub reaches them within about 15 minutes.

**How it works for you:**

1. Start from the template, [AniiLogs/aLogs-plugin-template](https://github.com/AniiLogs/aLogs-plugin-template)
   (**Use this template**): a working plug-in with its program, page, settings page and release workflow.
2. Build it in your own public GitHub repository, against aLogs started in developer mode (`--dev-plugins`), which
   runs your plug-in unsigned and sends nothing to the leaderboards meanwhile.
3. Publish each version as a GitHub release with its zip.
4. Open an issue here titled "Plug-in: <name>". Once it is approved, it is on the signed approved list: every player can
   install it, and **every later release reaches them on its own**, with nothing to approve again.

What a plug-in may and may not do (it never touches the game's memory, network or files, and never plays for the
player), the `plugin.json` format, how its page talks to aLogs, and the whole workflow:
**[docs/plugin-makers.md](docs/plugin-makers.md)**. A working example is
[Sanctum Helper](https://github.com/AniiLogs/SanctumHelper), which builds and publishes its releases by itself.

## Download and install

1. Download **AniiLogs-Companion-Setup.exe** from [aniilogs.app/companion](https://aniilogs.app/companion/), or
   straight from the [latest release](https://github.com/AniiLogs/aniilogs.github.io/releases/latest).
2. Run it. The app isn't code-signed yet, so Windows may say it protected your PC: choose **More info**, then
   **Run anyway**.
3. It installs for your Windows user only and asks for no administrator rights.

After that it updates itself. What changed in each version: [app/CHANGELOG.md](app/CHANGELOG.md).

## Building it

On Windows. Everything is built by Cargo: no Node.js, Python or .NET SDK.

1. Install Git, Rust (stable, MSVC: [rustup.rs](https://rustup.rs)) and [CMake](https://cmake.org/download/) (it builds SDL,
   which reads controllers' extra buttons).
2. Get the code. Sanctum Helper isn't built here: the build downloads its newest approved release
   (docs/plugins.md).

   ```
   git clone https://github.com/AniiLogs/aLogs
   cd aLogs
   ```

3. Install the Tauri CLI, itself a Rust program. Every PC that builds runs this once, a second build PC too:

   ```
   cargo install tauri-cli --version 2.12.4 --locked
   ```

4. Build, from any folder of the repository:

   ```
   cargo xtask preview
   ```

   The installer is `target/release/bundle/nsis/aLogs_<version>_preview-RC9000_x64-setup.exe`. It is unsigned and
   needs no key.

`cargo xtask` alone lists every command, and `cargo xtask preview --dry-run` says what a build would do and what is
missing. A build writes the About page's patch notes, builds the OCR helper, checks the shipped boss data against
the installed game (without the game, only what needs no game), builds the meter, takes Sanctum Helper's approved
release, lays out what the installer carries, then builds the app and its installer.

Betas and releases are built with `cargo xtask build-rc` and `cargo xtask build-release`, signed for the
self-updater with a key that stays on the maintainer's PCs, and published by the maintainer: see
[app/README.md](app/README.md). A second PC that builds them needs the same two things: the Tauri CLI line
above, and that key.

## For developers

- **Where things are:** the app, the meter and Sanctum Helper are one Cargo workspace in [`crates/`](crates); the
  build and developer commands are [`crates/xtask`](crates/xtask); the patch notes, the list of published betas and
  the OCR helper are in [`app/`](app).
- **Tests:** `cargo test --workspace` is what GitHub runs on every pull request. Some tests compare with the old
  app and skip themselves without its checkouts:

  ```
  git clone https://github.com/AniiLogs/aLogs reference/aLogs && git -C reference/aLogs checkout e340b39
  ```

- **How we work:** [docs/working-together.md](docs/working-together.md): claim an issue, a branch of your own, a
  pull request that merges itself once the tests pass. AI agents start at [AGENTS.md](AGENTS.md).
- **Making a plug-in:** [docs/plugin-makers.md](docs/plugin-makers.md). The plug-ins and what each owns:
  [docs/plugins.md](docs/plugins.md). How the game's picture is shared between
  them: [docs/shared-capture.md](docs/shared-capture.md).
- **Languages:** every player-facing text has an id in `crates/alogs-i18n/lang/<language>/`; how to add one and how
  the language is chosen and shared with the website: [docs/languages.md](docs/languages.md).
- **Fixing what players report:** [docs/log-reports.md](docs/log-reports.md). Players' logs are private: they never
  go into the repository, an issue or a pull request.

## The Rust rewrite

aLogs was a Python meter inside a Tauri app until 0.1.37 B16. Since 17 Nov 2026 every beta and release is built
from the Rust workspace in `crates/`, and the old app is only in the history. The plan the rewrite followed, and how
the Rust code is checked against the old app, is in [docs/rewrite-plan.md](docs/rewrite-plan.md).

## License

[MIT](LICENSE), except the third-party parts named in it.
