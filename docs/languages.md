# Languages

aLogs shows itself in the game's 13 languages: English, Deutsch, Español, Français, Bahasa Indonesia, 简体中文,
繁體中文, 日本語, 한국어, Português, Русский, ไทย, Tiếng Việt. The codes are the AniiLogs website's
(`SUPPORTED_LANGUAGES` in its `public/explorer/localization.js`): `en`, `de-DE`, `es-ES`, `fr-FR`, `id-ID`, `zh-CN`,
`zh-TW`, `ja`, `ko`, `pt-PT`, `ru-RU`, `th-TH`, `vi-VN`. The game's own codes (`de_DE`, `ja_JP`, `ko_KR`...) map onto
them (`alogs_i18n::game_code`, `normalize`).

Translated: every page of the app, the tray, the update and install windows, the installer's screens, the meter's
overlay (DPS window, HP labels, notices, status lines), Sanctum Helper's maps and notices, and the patch notes.
Not translated: log files and anything sent to the server; the Beta Menu and its Dev tab (testers only); GitHub's
release notes (`cargo xtask release`, English). What aLogs **reads** from the game follows the game's own language,
whatever the app's: [game-languages-test.md](game-languages-test.md).

## Which language

Two settings in General Settings › General › Language (`settings.json` `app`):

- **Use the game's language** (`language_follow_game`, on by default): the language picked in Aniimo. The game
  keeps it in the registry, `HKCU\Software\Aniimo\Aniimo`, a value named `<...>_language_h<hash>` (not the one with
  `audio`), REG_BINARY text such as `"2\0"`: an index into the game's list zh_CN, zh_TW, en, ko, ja, vi, ru, de, fr,
  es, pt, id, th (`alogs_i18n::game_language`). aLogs looks again every 5 seconds (the app, `languages.rs`; the meter,
  `alogs-meter/src/language.rs`), so changing it in the game changes aLogs within seconds. Player.log names a
  language too (`[XPatchLocalization] ... xpatch language: en`, and `?language=en` in the maintenance check), but
  only for the patcher and only seen in English so far: not used.
- **aLogs' language** (`language`, a code; nothing picked = English): used while the option is off, and while the
  game's setting can't be read (the game never started on this PC). Signed in, it is the AniiLogs account's language,
  the same as the website's (below).

**Windows' own language is never used** (the owner's call, 8 Dec 2026), not even on a first start: game, then
account or picker, then English. `alogs_i18n::choose` / `from_settings` is the one place that decides; the app, the
meter, Sanctum Helper (through the app) and the update windows all ask it.

The installer can't run aLogs yet, so it reads the same registry value itself (`ALogsGameLanguage` in
`crates/alogs-app/installer-template.nsi`, through `reg.exe` because NSIS can't read REG_BINARY) and shows its
language box with that language first (English when there's none). The choice is remembered (the box isn't shown
again, and the uninstaller uses it) and handed to aLogs' "Installing aLogs" window (`--install-splash <installer>
<folder> <language>`, `alogs_i18n::force_language`). Updates and silent installs show no box.

## Sync with the website

The language is an account preference, stored with the theme in `profiles.preferences_json` (`$.language`), so it
needed no migration. `GET /api/account/preferences` returns `{ showPresence, theme, nameShown, language }`
(`language`: a code, or null when never picked); `POST` (or `PUT`) `{ "language": "<code>" }` sets it (400 for
anything else). Both work with the site's session and the app's desktop token, like the theme (`accountPreferences`
in the site's `src/index.js`; tests in `test/character-stats.test.js`).

- **The site** (`public/theme-shell.js`, on every page): signed in, a language picked in the site's picker is sent
  (`aniilogs:languagechange`); when a page opens it reads the account's and, if it differs from the browser's,
  takes it and reloads once. Nothing on the account yet: the browser's own pick (if it made one) is sent. Signed
  out, the site keeps using localStorage as before. Inside the app (`?embed=app&lang=<code>`, `site.rs`) the site
  shows the app's language and sends nothing; a language picked in the site's bar there stays until the app's changes.
- **The app** (`app.js`, the language section): it reads the account's language when it opens, after signing in,
  when the window comes to the front and every 5 minutes (even from the tray). `app.language_account` is the
  language both last agreed on:
  - the account's differs from it: the website (or another PC) changed it, so aLogs takes it (`app.language`);
  - the picker differs from the account's while they last agreed: picked here offline, so aLogs sends it now.
  - A language picked in the app is sent at once. The game's language is never sent: with "Use the game's
    language" on, the account keeps what was picked on the website or in the picker.

When the language aLogs shows changes (settings saved, the game's language changed), the app sets the tray's text,
tells Sanctum Helper (its own `Language` setting, `sanctum.rs share_language`) and sends the page
`language-changed`, which reloads it on the same page. The meter reads the settings and the game's language
itself.

## The catalogues

`crates/alogs-i18n/lang/<code>/<area>.json`, one flat JSON object per file: a stable id → the text.

| Area | What |
| --- | --- |
| `page.json` | the main window's HTML (`index.html`) |
| `app.json` | what `app.js` writes (states, toasts, the language section) |
| `sanctum.json` | the Sanctum Helper page (`sanctum.js`) |
| `perf.json` | General Settings › Performance (`perf-options.js`, `perf.js`) |
| `updater.json` | the update and install windows, `update.rs`, the searchable lists (`combobox.js`) |
| `overlay.json` | the meter: overlay, notices, Dashboard status lines |
| `system.json` | the app's Rust: tray, the button over the game, messages from commands |
| `server.json` | the AniiLogs server's messages, `server.<code>` for the `code` its error replies carry (`serverText` in `i18n.js`, `alogs_i18n::server_message` in the meter); a copy of the website's `public/i18n/<code>/api.json` (`api.<code>` there): copy it again when the site adds codes. An unknown code shows the server's English. |

- Ids are lowercase and dotted (`dps.overlay.show.title`), named after where they show; one id, one meaning.
- `{name}` placeholders, filled in by the code. Plurals: `<id>.one`, `.few`, `.many`, `.other` by the language's
  rules (`alogs_i18n::plural_form`, `Intl.PluralRules` on the pages); `{n}` is the count. English has `.one` and
  `.other`; Chinese, Japanese, Korean, Indonesian, Thai and Vietnamese need only `.other`; Russian has all four.
- Markup: only `<strong>`, `<em>`, `<code>`, `<br>` (shown with `data-i18n-html`); the same tags as the English.
- English (`lang/en`) is the source and has every id. Any id a language lacks shows in English; an id nobody
  wrote shows as itself (the test below makes sure that never ships).
- `build.rs` builds every file into the crate, so the app, the meter and Sanctum Helper carry the same text.

### Looking text up

- **Pages** (`ui/i18n.js`, loaded first; every page script waits for `window.alogsI18n.ready`): the app's
  `i18n_catalogue` command gives the language's ids with English filled in. In HTML: `data-i18n="id"` (text),
  `data-i18n-html`, `data-i18n-title`, `-placeholder`, `-aria-label`, `-alt`; keep the English in the HTML too (it
  shows until the catalogue is in). In JS: `const { t, tn } = window.alogsI18n;` then `t("id", { name })`,
  `tn("id", n, { ... })`, or `window.alogsI18n.apply(element)` after building elements with `data-i18n`.
- **Rust**: `alogs_i18n::t("id")`, `tf("id", &[("name", &value)])`, `tn("id", n, &[...])`, in the process's
  language (`set_language`). Write the full path (`alogs_i18n::t(`) so the test finds the id.
- **Game names** use the game's own words: Sanctum Helper's terms come from its `game_terms.json`; bosses' names
  the meter read in English go through `alogs-meter/src/language.rs game_name`, from the game's text tables
  (`alogs_gamedata::gamedata::GameText::open_lang`, `boss_names`: `I18N/Compress_<code>.bin` in LuaScripts.xdf).
  Translators take mode and screen names (Holo-Battle Interlink, Battle Data, BREAK...) from the game's text files.

### Fonts

The pages use WebView2's fonts. The overlays draw their own text: the meter in the game's font (UI_Font_Europe) when
it has every letter, else Segoe UI; Sanctum Helper in Segoe UI. A letter Segoe UI lacks comes from Windows' font for
the language's script (Microsoft YaHei, Microsoft JhengHei, Yu Gothic, Malgun Gothic, Leelawadee UI;
`alogs_reader::text::use_script_of`, Sanctum Helper's `overlay/text.rs`). The text isn't shaped, so Thai's stacked
marks sit where the font puts them. Notices have about 313 px at 1080p and cut a longer line with "…":
`cargo test -p alogs-meter --test notice_widths -- --ignored --nocapture` lists the lines that would be cut.

### Tests

`cargo test -p alogs-i18n`: every id in every language, the same placeholders and tags as the English, nothing
empty, no id in two files, and every id the pages (`data-i18n*`, `t(...)`) and the Rust code (`i18n::t*(...)`) ask
for exists in English.

## Adding or changing a string

1. Pick an id and put the English in the right `lang/en/<area>.json`.
2. Use it: `data-i18n="id"` / `t("id")` on a page, `alogs_i18n::t("id")` in Rust. Whole sentences with
   placeholders, never text glued from pieces (word order differs).
3. Add the same id to the 12 other `lang/<code>/<area>.json` (the test fails until every language has it). Use the
   game's wording for its terms (the game's text files) and the website's for its words. Changing the English
   meaning of an id means translating it again in every language.
4. `cargo test -p alogs-i18n`; for a notice also the notice widths above.

## Patch notes

`app/CHANGELOG.md` stays the English source (and GitHub's release notes). `app/changelog/<code>.md` holds the same
`## x.y.z` sections in each language: the same `###` headings in the same order, the same number of `- ` items
under each, one line per item, the bold lead kept. `cargo xtask notes` (run by every build) adds them to
`ui/patch-notes.js` as `PATCH_NOTES_I18N`, and the About page shows a version in the app's language when it is
translated and says as much as the English; otherwise (not translated yet, or an item added to the English since)
that version shows in English, and `cargo xtask notes` lists it. Translate a version's notes once its English
section is final for the release (betas may show the newest version in English meanwhile).

## Messages from the server

The AniiLogs server answers an error with a stable `code` beside its English `error` (`{ "error": "...", "code":
"...", "params": { ... } }`). aLogs shows the catalogue's `server.<code>` (`lang/<code>/server.json`), its
placeholders filled from `params` and the reply's other plain fields; without a code (an older server) or with one
this build doesn't know yet, the server's English `error`. The pages use `serverText(body, fallback)` (`ui/i18n.js`:
sign-in, presence and theme, photos, Report a problem), the meter `alogs_i18n::server_message` (the Dashboard's
Leaderboards line: "not taken by the server: …", "waiting: …"; a 429 there is the daily record limit and has its own
text). Library errors (the updater's, the zip's) show as a sentence in aLogs' language with the library's English as
the detail in parentheses.

## Sanctum Helper's strings

Sanctum Helper's own strings are its translations (`SanctumHelper/.../Assets/lang/<code>.json`, English-keyed), kept
by its author; aLogs sets its language. Texts aLogs' port shows that those files don't have yet are in
`crates/alogs-sanctum/lang/<code>.json` in its repository, github.com/AniiLogs/SanctumHelper (the same form, built into
the program; Sanctum Helper's own translation wins
when both have one): tell its author which, so they can move into its files. The Sanctum Helper page's own lines
(difficulty source, key names) come from the port as codes or in its language.

## Not covered yet

- What the meter reads from the game (rank names read by OCR) shows as the game wrote it.
- Log files, the Beta Menu and its Dev tab, and the Sanctum Helper page's "Last map match" (beta builds only) stay
  English.
