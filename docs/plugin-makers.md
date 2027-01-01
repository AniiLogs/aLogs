# Making a plug-in for aLogs

aLogs can run plug-ins made by anyone. A plug-in gets its own entry in aLogs' sidebar with an on/off switch, its own
page, a General Settings tab if it has settings, and "Update available" under its name when a newer approved version is
out. aLogs installs only plug-ins on its **approved list**, which the AniiLogs owner signs after looking at each one
(a plug-in in the AniiLogs organization on GitHub is approved with it: [Sending one in](#sending-one-in)).
While you make one, aLogs' **developer mode** runs yours unsigned.

**Start from the template:** [github.com/AniiLogs/aLogs-plugin-template](https://github.com/AniiLogs/aLogs-plugin-template)
(**Use this template** on GitHub). It is everything below in a working plug-in: a small Rust program (status file,
commands, settings, quitting with aLogs, the shared capture's header, a notice), its page and settings page, and the
workflow that publishes a release whenever `plugin.json`'s version goes up.

How aLogs does all this, for its own developers: [plugins.md](plugins.md#plug-ins-of-their-own).

## The idea: one core, many plug-ins

aLogs keeps the hard, shared work in its **core**, and everything a player turns on or off is a **plug-in** on top of
it. The core does each job once, for everyone; a plug-in asks for what it needs and leaves the rest alone. That lets
plug-ins by different people run side by side without clashing, and it is why Sanctum Helper moved out into its own
repository (github.com/AniiLogs/SanctumHelper): the same footing as yours.

| The core does | So a plug-in | Never |
| --- | --- | --- |
| Captures the game once and shares the picture (`needs: ["capture"]`) | reads the shared picture | captures the screen itself while aLogs runs |
| Shows notices over the game, queued, in the player's chosen place | writes a notice file with its own kind | draws its own window over another plug-in's |
| Gives it a sidebar entry, switch, version line, page and settings tab | puts its interface there | needs another plug-in to be on |
| Starts its program when it chose (`runs`: with the game, while its page is open, or whenever aLogs runs) and stops it after | keeps state in its own data folder | writes in another plug-in's folder or its own install folder |
| Installs and updates it from its GitHub releases | publishes a release for each version | updates itself or downloads code |
| Runs its program apart, and starts it again if it exits (at most every 10 s) | handles its own errors | takes aLogs or another plug-in down with it |

The game reads aLogs' meter makes (`needs: ["reader"]`) aren't offered to plug-ins yet. If your plug-in needs something
the core doesn't give, open an issue: shared work belongs in the core, so the next plug-in gets it too.

## What a plug-in is

A folder with `plugin.json` at its top, the files it names, and anything else it needs:

```
my-plugin\
  plugin.json
  my-plugin.exe          (optional: its program, run with the game, while its page is open, or always: `runs`)
  page\index.html        (its page in aLogs)
  page\settings.html     (optional: its General Settings tab)
  page\app.js, icon.png, ...
```

`plugin.json`:

```json
{
  "id": "my-plugin",
  "name": "My plug-in",
  "version": "1.0.0",
  "icon": "icon.png",
  "page": "page/index.html",
  "settings": "page/settings.html",
  "needs": ["capture"],
  "notices": { "my-plugin": null },
  "min_alogs": "0.1.40",
  "updates": "approved",
  "exe": "my-plugin.exe",
  "args": [],
  "runs": "game",
  "default": true,
  "opt_in": false,
  "about": "One line on what it does, shown in aLogs.",
  "features": ["Shows X on the map", "Counts Y during a run"]
}
```

- `id`: a-z, 0-9 and `-`, at most 32 characters. It can't be one of aLogs' own (`dps`, `leaderboards`).
- `version`: semver (`1.2.3`). Raise it for every build you send in.
- `about` and `features` (aLogs 0.1.46 or newer lists the features): what the plug-in's **Details** in General Settings ›
  Plug-ins shows. A feature is one short line of plain text, at most 200 characters, 12 at most. Its row also links to
  its repository (**Git Source**).
- `page`, `settings`, `icon`, `exe`: files inside the folder (no `..`, no drive letters). `settings` and `icon` may be
  `null`.
- `needs`: `capture` (the game picture from aLogs' shared capture) and `input` (it may press keys or buttons for the
  player, only where the rules below allow). `reader` (the meter's reads of the game) isn't offered to plug-ins yet.
- `checklist` (optional, `false` when missing; aLogs 0.1.42): `true` lets it mark pins on the player's checklist on
  aniilogs.app and read which are marked, through aLogs (below). An older aLogs ignores the field, so the plug-in must
  work without it.
- `runs`: when its program runs (its switch being on). **Choose the one that fits, for the player's PC's sake:**
  - `"game"` (also when missing): only while the game is open. aLogs starts it when the game's window appears and
    stops it a minute after the window goes. Pick this for anything that only does something while the player plays
    (reading the screen, notices over the game): it costs nothing the rest of the time.
  - `"page"`: only while the player is using it: aLogs starts it when they open its page in aLogs (its sidebar entry)
    and stops it a minute after they leave that page. Pick this for a tool the player opens and works in (an app of
    its own, a viewer for the game's files): nothing runs while they're elsewhere. It needs a sidebar entry (not
    `"sidebar": false`).
  - `"always"`: whenever aLogs runs, game open or not. Only for a plug-in that has to keep working in the background
    without the game; most that don't need the game want `"page"`.
- `notices`: each notice kind you send (below). `button` and `record` are aLogs' own.
- `min_alogs`: the oldest aLogs it works with.
- `default`: whether its switch starts on; `opt_in: true` keeps it off until the player turns it on.
- `full_page` (optional, `false` when missing; from the next aLogs after 0.1.49): `true` gives its page everything right of
  the sidebar, with no name, description or edges around it. Only for a tool the player opens and works in: it needs
  `"runs": "page"`, an `.html` page and `"default": true`, because its sidebar entry has no switch. A light is in its place,
  green while it runs. If it opens an app that can outlive its program, say which in `hosted\app.json` (below). It is taken
  out in General Settings › Plug-ins. An older aLogs ignores the field.
- `sidebar` (optional, `true` when missing): `false` gives it no sidebar entry. Its switch is then on its row in General
  Settings › Plug-ins (the same list every plug-in is in, its version under its name), with a Details button that opens
  its `about` line, its state and its settings page (if it has one), in aLogs' own look; its page isn't shown. For a plug-in that works quietly and needs no more than on and off (Aniimo Outings is one).

`cargo xtask plugin-pack <folder>` (in a checkout of github.com/AniiLogs/aLogs) checks `plugin.json` and packs the
folder as the zip aLogs downloads.

## How a plug-in talks to aLogs

**Its program** (if it has an `exe`) runs while its switch is on, when `runs` says: with the game, while its page is
open, or whenever aLogs runs. aLogs starts it as

```
my-plugin.exe <args> --parent <aLogs' process id> --data <its data folder>
```

with its folder as the working folder and no console. Quit when the parent process is gone.

**A plug-in with an interface, or an app of its own,** lives in aLogs like everything else there: its name and version
in the left sidebar, and the right side for its page. An app that already exists can be packed as a plug-in and aLogs
houses it: put its interface in its page (the `.html` page aLogs shows), and choose `"runs": "page"` so its program
runs only while that page is open. Its program may also open windows of its own when that page can't hold what it
needs. This is how plug-ins look today, not a hard rule: if a plug-in needs a richer or different interface, open an
issue and the core can grow for it.

The shared capture and the game's saved data are there only while the game runs, whatever `runs` says.

- **The game's installed files:** a plug-in may read the files the game installed on the PC (its art, tables and
  other assets), with the game open or not. Read them only: never change, move, lock or delete them.

- **Its data folder** (`--data`, also `ALOGS_PLUGIN_DATA`; `%LOCALAPPDATA%\aLogs\plugin-data\<id>\`) is where it keeps
  everything it writes. Don't write into its install folder: aLogs checks those files against the approved download
  and refuses a changed copy.
- `settings.json` there holds its settings. Its page changes them (below); re-read the file when it changes.
- `hosted\status.json`: what it wants its page to show. Write it whole (to a `.tmp`, then rename) at least every few
  seconds, with `"time"` (milliseconds since 1970): one older than 5 s counts as not running.
- `hosted\app.json` (optional, with `full_page`): `{"pid": 1234, "exe": "C:\\...\\app.exe"}`, the app it opened, and
  `{"pid": 0}` when none is open. The light in the sidebar is green while that program runs, also after yours has stopped,
  so leave the file there. Without it, the light is green while your program runs.
- `hosted\cmd-*.json`: commands from its page, `{"command": "...", "from": "page", ...}`. Pick each up and delete it.
  `{"command": "quit"}` comes from aLogs itself: save and exit within 3 s, or it is ended.
- **Diagnostic mode** (one global switch, General Settings › Performance › Diagnostics, off by default): the player's
  choice to help fix plug-ins. Read it from `ALOGS_DIAGNOSTICS` (`1` or `0`) at start, and from `hosted\diagnostics.json`
  (`{"on": true}`), which aLogs rewrites whenever the player changes it. With it off, keep no pictures for reports.
  With it on, for plug-ins of the AniiLogs org, a report the player sends from aLogs carries
  `log.txt`, `log.txt.1` and any other `*.log`, `settings.json` and `hosted\status.json` from here, plus the newest
  10 files in `report\`: the proof a plug-in keeps of what it saw (small pictures of the minimap when it lost its place,
  say). Write a log line for every decision worth checking later, keep `report\` small and delete old files from it
  yourself. Never write a sign-in, token or anything private there. Text is scrubbed before it's sent; pictures aren't.
  aLogs' report carries no other plug-in's files. A plug-in made by anyone else may build its own way of getting
  reports back, following this same switch, as long as its page tells the player what it sends, where and why (see
  What isn't allowed).
- **The game picture:** read aLogs' shared capture (`Local\aLogs.Capture.v2`, [shared-capture.md](shared-capture.md));
  never capture the screen on your own while aLogs runs.
  Call `SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2)` before anything else in your program:
  without it, a PC with display scaling above 100% tells you a smaller game window than it is, the picture never fits
  what you ask for, and what you draw lands in the wrong place. Test at 150%.
- **Notices over the game:** a JSON file in `%LOCALAPPDATA%\aLogs\meter\notices\`, written whole then renamed, named so
  it sorts by time: `{head, detail, accent: "#rrggbb", screen: null, from: "<a kind from your notices>"}`. Only while
  `%LOCALAPPDATA%\aLogs\meter\status.json` says `"notices": true` and is under 5 s old.
- **The game's saved data:** `%LOCALAPPDATA%\aLogs\meter\game-saved.json`, there only while the player has
  General Settings › Account › "Read the game's saved data on this PC" on and the game runs. Read it; never read the
  game's registry key yourself. `{"time": <ms>, "values": {"<Key>": <number or string>, ...}}`: the game's saved
  values for the character being played, names without the UID and the `_h<hash>` end. No file: the switch is off or
  the game isn't running, so fall back to what you read from the screen. Use it to check your own reads; don't send
  it anywhere. More in [plugins.md](plugins.md#the-games-saved-data-game-savedjson).

- **The player's checklist on aniilogs.app** (`"checklist": true`): aLogs sends with the player's own sign-in, so your
  plug-in never asks for one and never sees the UID. Only "collected" pins pass (`pin:<map>:<item>:<coordinate
  key>:collected`, `amber:...:collected`, the website's own ids). Say on your page that marks go to their account, and
  let the player turn it off.
  - Read `checklist\state.json` in your data folder: `{"state", "character", "at", "completed": [ids]}`. `state`: `ok`,
    `signed_out`, `no_character` (none in the game yet), `not_linked` (the character isn't on their account), `offline`
    (what was last read stays) or `dev` (developer mode: nothing is synced). `character` names the character without
    their UID: marks belong to one character, so keep them apart by it. No file: an aLogs from before this.
  - To mark or unmark, write `checklist\change-<time>.json`: `{"character": "<from state.json>", "set": [ids], "clear":
    [ids]}`. aLogs deletes it once the site has it and then writes the new state; until then it waits (no internet,
    another character in the game). On the site the newest change to a pin wins.

**Its page and settings tab** are its own HTML, shown in a sandboxed frame: scripts run, but the frame has no access to
aLogs, the player's files or the network beyond what HTML allows. It talks to aLogs with `postMessage`; each answer
carries back the `request` you sent:

```js
let n = 0;
const ask = (message) => parent.postMessage({ ...message, request: ++n }, "*");
window.addEventListener("message", (event) => {
  if (!event.data || !event.data.alogs) return;
  // {alogs: 1, request, ok: true, state | settings} or {alogs: 1, request, ok: false, error}
});
ask({ type: "state" });                                   // -> state: {id, version, language, theme, running, status, settings}
ask({ type: "command", body: { command: "new-run" } });   // -> a hosted\cmd-*.json file for its program
ask({ type: "save", changes: { opacity: 0.8 } });          // -> merged into its settings.json; settings: the whole file
```

`status` is the program's `hosted\status.json` (null while it isn't running), `settings` its `settings.json`. Ask for the
state every second or two while the page is open.

`theme` is the theme the player chose for aLogs, so your page can look like the rest of the app: `{"scheme": "dark" or
"light", "colors": {"--bg", "--bg-2", "--panel", "--panel-2", "--line", "--text", "--muted", "--accent", "--accent-2",
"--gold", "--coral", "--accent-text", "--gold-text", "--coral-text", "--on-accent"}}`, each a CSS colour. Write your
style with these variables, and set them (and `color-scheme`) on your page's root when they come. When the player
changes the theme, aLogs also sends `{alogs: 1, request: null, theme}` at once. Older versions of aLogs send no `theme`:
give each variable a default in your style.

**Two rules for its pages.** They are part of aLogs to the player, so they look and read like it:

- **Follow the player's theme.** Use the colours aLogs sends (`theme`, above) for everything on the page, never fixed
  ones, and check it in Meadow, the light theme, too. The
  [template](https://github.com/AniiLogs/aLogs-plugin-template)'s `page/alogs.js` and `page/style.css` already do this.
- **Write for someone who has never seen your plug-in.** Every setting says what it does and what on and off mean, in
  short, complete sentences, with the same word for the same thing everywhere.

## Developer mode

Start aLogs with `--dev-plugins` (in a shortcut: Target `"...\aLogs\alogs-app.exe" --dev-plugins`). For that launch only:

- aLogs also loads unsigned plug-ins from `%LOCALAPPDATA%\aLogs\plugins-dev\<id>\` (the folder named as its `id`). Put
  your plug-in's folder there, and restart aLogs (with `--dev-plugins` again) to load your changes.
- A banner across aLogs says developer mode is on and names the unsigned plug-ins.
- **Nothing is sent to the leaderboards** while it is on, because an unsigned plug-in could change what aLogs reads. Runs
  played then are never sent; anything queued before waits for a normal start.
- Plug-ins in `plugins-dev` are never downloaded or updated. One there takes the place of an approved copy of the same id.
- **General Settings › Plug-ins** (where every player installs and updates approved plug-ins) adds, in developer mode
  only: a switch per plug-in that loads it into aLogs or not at all (off: no sidebar entry, page or anything over the
  game; kept after a restart), and **Open plug-ins folder** (`%LOCALAPPDATA%\aLogs\plugins`, where installed plug-ins
  live, each unpacked from its approved release).

## What isn't allowed

A plug-in is refused, or taken off the approved list, if it:

- reads or changes the game's memory or its network traffic (including packet capture or proxies), or changes, moves,
  locks or deletes any of the game's files (reading its installed files is fine);
- runs `"always"` when it only does something while the game is open (choose `runs` for the player's PC, above);
- plays for the player: aiming, moving, fighting, farming or answering for them, or anything that acts without the
  player in front of it. `input` is for the kind of help aLogs itself gives (opening a screen the player asked for),
  nothing more;
- changes what aLogs reads or sends to the leaderboards, or sends anything about other players;
- sends the player's data anywhere they weren't clearly told about (say what, where and why on its page), or takes their
  Discord sign-in or any password;
- hides what it does, downloads and runs code that wasn't approved, or updates itself outside aLogs.

## Sending one in

Every plug-in ships the same way: **its own GitHub repository, and a GitHub release there for each version.**

Your repository can be anywhere on GitHub, in the AniiLogs organization or not: the approved list takes any
`owner/name` repository.

**In the AniiLogs organization, there is nothing to send in** (owner, 21 Dec 2026). The signed list approves every
repository AniiLogs owns as a whole, so a plug-in published there (steps 1 and 2 below) shows up in General Settings ›
Plug-ins for every player at the next check, usually within 15 minutes, with no entry of its own. Treat your first
release there as going out to everyone. What still applies:
- your id must not be one the list already names (`sanctum`, `overworld-map`, `aniimo-outings`): those come only from
  their own repositories, and an id two AniiLogs repositories publish is offered by neither;
- the repository must be public and not a template, and the release must carry exactly one `<id>-<version>.zip`;
- a fork in your own account, or a repository moved out of AniiLogs, isn't approved by this: send it in as below;
- the owner can still block a version or the whole plug-in (step 6), or take the organization's approval away.

1. Put the source in a public GitHub repository, with a short README: what it does, what it reads, what it writes, and
   what it sends anywhere.
2. For each version, publish a **GitHub release** whose assets include the plug-in's zip, named `<id>-<version>.zip`
   (for example `sanctum-1.0.1.zip`), with `plugin.json` at its top. Pack it with `plugin-pack` (aLogs'
   `cargo xtask plugin-pack <folder> <id>-<version>.zip`, or `cargo install --git https://github.com/AniiLogs/aLogs
   alogs-plugins --bin plugin-pack`), which checks `plugin.json` first. Your repository's workflow can do all of it on
   its own, with no key: see github.com/AniiLogs/SanctumHelper's `.github/workflows/build.yml`, which publishes a
   release whenever `plugin.json`'s version goes up on main.
   **Every version needs patch notes:** a `CHANGELOG.md` at the top of your repository, with a `## <version>` section
   for each release, newest first, and its changes as `- ` lines under `### New`, `### Improved` and `### Fixed`. Write
   for players: what is different for them, not how you did it. aLogs shows it under General Settings › Plug-ins ›
   Patch notes, read from your repository's default branch, so a new version's notes show before it is installed. Versions
   above your latest release aren't shown. The example's workflow puts the version's section on the GitHub release and
   the file in the zip (for when a player is offline), and fails when the version has no section.
3. Open an issue at github.com/AniiLogs/aLogs titled "Plug-in: <name>", with the release's link.
4. AniiLogs looks at the code and the release. **Approval is for your plug-in, not one version** (owner, 11 Dec 2026):
   the owner puts it on the signed approved list with your repository (`cargo xtask plugin-approve <id> <version>
   <release link>` on his PC). Players can then install it from General Settings › Plug-ins.

   **Pinned instead** (the owner's choice, for a plug-in from outside AniiLogs he wants to check each time): `cargo
   xtask plugin-approve <id> <version> <release link> --pinned` puts no repository on the entry, so only that version
   installs and step 5 doesn't apply: each later version waits until the owner approves it the same way. (An entry
   with a repository lets every release published there reach players.)
5. **From then on, every release you publish reaches players.** aLogs looks at your repository's latest release and
   shows "Update available" under your plug-in's name, usually within 15 minutes. It looks at its start, every 15
   minutes while it runs (minimized or in the tray too), when a player opens General Settings › Plug-ins or your
   plug-in's page, and on Check now or About › Check for updates. Nobody approves each version, so
   treat every release as going out to everyone. aLogs installs a release only when:
   - it is your repository's own release (no draft or pre-release), with a tag `v<version>` and an asset named
     `<id>-<version>.zip`;
   - the download matches GitHub's own sha256 digest of that asset;
   - the zip's `plugin.json` has your id and that version;
   - the owner hasn't blocked that version.

   Players who tick **Auto update** on your plug-in's row in General Settings › Plug-ins (off unless they do) get each
   release with no click. aLogs waits until they are between runs (no Sanctum run, Egg Heist match or Interlink fight)
   or the game is closed, then installs it and restarts your plug-in: your program is asked to quit (a `quit` command)
   and started again from the new version. Handle `quit` promptly and keep nothing you need only in memory.
6. **The owner can still stop a release.** He can block a version (`cargo xtask plugin-block <id> <version>`; for a
   plug-in approved with the AniiLogs organization, `"*"` blocks every version of it). aLogs then
   never installs it, and a copy that runs it stops until your next release, which is offered at once. Taking your
   plug-in off the list stops it everywhere.
7. Never replace a release's asset: publish a new version instead. aLogs checks every download against GitHub's digest.
