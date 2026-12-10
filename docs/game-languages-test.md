# The game's languages: how the screens are read, and what to screenshot

Aniimo can show its text in 13 languages. aLogs reads the game's screens in any of them (0.1.40). This page says how,
what is known to work, what is still untested, and which screenshots would test it for real.

## How it works

- **The game's language** is read from the game's own setting (the registry, `HKCU\Software\Aniimo\Aniimo`, a value
  named `*_language_h*`: 0 = zh_CN ... 12 = th_TH), when the meter starts and every 30 s after
  (`crates/alogs-gamedata/src/gamewords.rs` `game_language`, `crates/alogs-meter/src/game_lang.rs`). Never from Windows'
  language: when the game's setting can't be read, English. Sanctum Helper's "Auto" game language follows the same rule
  now (its fallback to Windows' display language is gone).
- **Reading the text, with nothing to install:** the meter's OCR helpers are started with `ALOGS_OCR_LANG=<tag>`
  (`app/ocr-helper`).
  - When Windows' OCR for that language is installed (Chinese, Japanese, Korean, Russian, German, French, Spanish,
    Portuguese), Windows reads the screens, as fast as English.
  - When it isn't, aLogs' own models, shipped inside `ocr-helper.exe`, read the screens: Chinese and Japanese the
    PP-OCRv6 model, Korean the Korean one, Russian the Cyrillic one, Thai the Thai one (`th_PP-OCRv5_mobile_rec`, shipped
    since 8 Dec 2026; Windows has no Thai OCR at all). Each box is cut into lines; a line English OCR reads as a number
    keeps that read (numbers stay on the fast reader). See `app/ocr-helper/model/README.md`, "The game's screens".
  - German, French, Spanish and Portuguese without their Windows OCR, and Vietnamese and Indonesian (Windows has no OCR
    for them), are read by English OCR: only accents are lost, and the matching ignores accents.
  - The DPS Meter page and the Dashboard offer **Install <language> OCR** (the same Dism command as English OCR,
    `Language.OCR~~~<tag>~0.0.1.0`) as an optional speed-up while a model reads the screens; nothing is missing without it.
- **The game's words put back into English:** every text the OCR reads, except a player's name, goes through
  `gamewords::Canon` before any reader of the meter sees it. Each of the game's phrases the readers look for
  (`PHRASES`, the Sim's stages and Egg Heist's modes in `FAMILIES`, and the names the meter matches: bosses, Aniimo,
  Training Styles, gizmos) is found in its localized form and replaced by the game's English: "戦闘データ" becomes
  "Battle Data", "60级 年轻的星骑士首领" becomes "Lv. 60 Young Omega Sherro", "1.359.195" becomes "1,359,195". The
  matching is per script: no spaces in Chinese and Japanese (Windows OCR spaces their letters out), accents and case
  ignored, word bounds in Latin and Cyrillic, one wrong letter in five forgiven in long Latin words and one in four in
  Chinese, Japanese and Korean. Every reader of the meter (screen detection, result screen, Battle Data, Sim, Egg Heist,
  rank, Party, profile, boss bar) then works as it does in English. With the game in English nothing of this runs.
- **Where the words come from:** the player's installed game (`LuaScripts.xdf`, `Data/I18N/Compress_<lang>.bin` and
  `NewTextMap_<lang>.json`): every text id whose English is one of the phrases gives its text in the player's language.
  A game update's new wording follows by itself (cached in the meter's data folder, `game_words_cache.json`, read again
  when the game's text file changes). aLogs also ships the same table, built from build 4057889's text
  (`crates/alogs-meter/res/game_words.json`, `cargo xtask game-words`), used until the game's own words are read or
  when they can't be.
- **Sanctum Helper** reads its party line with the game's terms already (`game_terms.json`); its "Victory Conditions"
  check goes through the same table now (`crates/alogs-sanctum/src/game_words.rs` in github.com/AniiLogs/SanctumHelper).

## Per language

| Game language | Screens read by | Screens (detection and parsing) | Player names |
| --- | --- | --- | --- |
| English | Windows OCR en-US | as before | as before |
| 简体中文 zh_CN | Windows zh-CN if installed, else the PP-OCRv6 model | game words | the name model (PP-OCRv6 reads Chinese), else Windows OCR; no check against the game's font |
| 繁體中文 zh_TW | Windows zh-TW if installed, else the PP-OCRv6 model | game words | as zh_CN |
| 한국어 ko_KR | Windows ko-KR if installed, else the Korean model | game words | the Korean model, checked against the game's Korean font (as before) |
| 日本語 ja_JP | Windows ja-JP if installed, else the PP-OCRv6 model | game words | the name model (reads kana and kanji), else Windows OCR; no font check |
| Tiếng Việt vi_VN | English OCR (Windows has no Vietnamese OCR) | game words, matched without accents | the Latin model, without most tone marks (below) |
| Русский ru_RU | Windows ru-RU if installed, else the Cyrillic model | game words | the Cyrillic model, checked against the game's font (as before) |
| Deutsch de_DE | Windows de-DE if installed, else English OCR | game words | the Latin model |
| Français fr_FR | Windows fr-FR if installed, else English OCR | game words | the Latin model |
| Español es_ES | Windows es-ES if installed, else English OCR | game words | the Latin model |
| Português pt_PT | Windows pt-PT if installed, else English OCR | game words | the Latin model |
| Bahasa Indonesia id_ID | English OCR (Windows has no Indonesian OCR) | game words | the Latin model |
| ไทย th_TH | the Thai model (Windows has no Thai OCR) | game words | the Thai model (a read with Thai letters takes the Latin model's place); no check against the game's font |

**Vietnamese tone marks:** no model aLogs ships writes them. The PP-OCRv6 model's alphabet has 1 of the 45 Vietnamese
letters with a tone mark (it has ă, đ, ơ, ư), PaddleOCR's `latin_PP-OCRv5_mobile_rec` none of them, and Windows has no
Vietnamese OCR. The screens don't need them (the game's words are matched without accents), but a Vietnamese player's
name is read and sent without its tone marks. No further model for now (owner, 8 Dec 2026).

Windows OCR's languages are Microsoft's "Language.OCR" features on demand; Vietnamese, Indonesian and Thai are not
among them. Only en-US was installed on the PC this was built on, so no other Windows OCR language was tried: every
non-Latin language was tested through aLogs' own models (below).

## Tested, and not

Tested (`cargo test -p alogs-meter --test game_languages`, `cargo test -p alogs-gamedata`), for all 12 languages
besides English, with the game's own wordings made to look like OCR output (Chinese and Japanese spaced out and with
full-width digits, Latin without accents, one wrong letter in long words):
- every screen the meter spots: Battle Data, Rank Info, Profile, Party, Holo-Battle Interlink, Training Details and its
  Start Training button, the result screen's labels, Challenge Stats, Catch Countdown, Egg Heist's end screen (both
  outcomes) and rank screen, the Sim's Victory line;
- the result screen's eight highlights and the Last Strike; Battle Data's cards with localized numbers
  (1.359.195, 1 359 195); the boss bar's "Lv. 60 <boss>" in each language's form ("60级", "Ур. 60", "Niv. 60"); the
  Sim's time and stage; Egg Heist's ranks and difficulties; the Sim's Victory prompt; Sanctum Helper's Victory
  Conditions (and not Escape Condition);
- player names and numbers are left alone, and the matching takes about 0.03 ms a box.

Tested end to end (`cargo test -p alogs-meter --test game_languages_ocr`, which needs `app/ocr-helper` built with
`cargo build --release` and skips without it): the game's wordings drawn in Windows' fonts (Yu Gothic, Microsoft
YaHei and JhengHei, Malgun Gothic, Arial, Leelawadee UI; Thai without shaping) and read by the real OCR helper as on a
PC whose only Windows OCR is English, so aLogs' own models read Japanese, Chinese (both), Korean, Russian and Thai. In
each, Battle Data's title, the result labels, Challenge Stats, Catch Countdown, the rank screen's line, the Sim's
Battle time line, a boss title "Lv. 60 Young Omega Sherro", the HP number and two Battle Data cards (labels by the
model, values by English OCR) all read right. A whole screen read (the 18 boxes, 9 with text), on this PC:

| Language (model) | first read (models load) | a new screen | the same screen again |
| --- | --- | --- | --- |
| Japanese (PP-OCRv6) | 2.62 s | 0.81 s | 0.05 s |
| Chinese, Simplified (PP-OCRv6) | 2.16 s | 0.45 s | 0.04 s |
| Chinese, Traditional (PP-OCRv6) | 2.42 s | 0.44 s | 0.04 s |
| Korean (Korean) | 2.34 s | 0.46 s | 0.04 s |
| Russian (Cyrillic) | 3.22 s | 0.97 s | 0.09 s |
| Thai (Thai) | 1.91 s | 0.68 s | 0.05 s |

The screens are read on their own background helper (`screen_bg`), so this delays when a screen is spotted, never a
look; Windows' OCR for the language, where it exists and is installed, is faster (about 10 ms a box).

Untested, because no screenshot of the game in another language was at hand:
- **which of the game's wordings each screen really shows.** One English phrase often has several text ids, each
  translated on its own; all of them are matched, so a wrong pick shouldn't miss, but a screen whose text isn't from the
  game's text tables at all (drawn into a picture, or built by code) would be.
- **how Windows OCR and aLogs' models read the game's own font** (spaces, look-alike letters, Thai shaping), and
  whether the game formats its numbers (Battle Data, HP, profile) with the language's separators.
- **the layouts:** a longer German or Russian word can wrap or move a box the meter reads at fixed places.
- **dates** (the Egg Heist season header is read as MM/DD/YYYY) and the Party screen's "CP" in other languages.
- **names in Chinese and Japanese** (the name model reads them, but they were never checked against real screens).
- **gizmo names, Training Styles and Aniimo names** on the Sim screens: matched once the game's icons are read.

## Screenshots to take

Full-screen PNGs (Print Screen in the game, or Keep screenshots in aLogs), at the game's normal resolution, one set
per language. Start with **Spanish, Japanese, Simplified Chinese, Korean, Russian and Thai**, then German, French,
Portuguese, Traditional Chinese, Vietnamese and Indonesian. For each language (Aniimo › Settings › Language):

1. **Holo-Battle Interlink**
   - the battle prep screen (boss chosen, its score pill top right, the Left/Right label);
   - the Party screen (Environment info and every card's name, Lv and CP);
   - a fight with the boss bar up (its "Lv.60 <name>" title, HP numbers, BREAK gauge and xN counter);
   - the result screen (highlights, score and time, the New Best Record banner if you get one);
   - Battle Data (all four cards' Average DPS, BREAK, Damage Taken and Heal Amount);
   - the Challenge Stats screen.
2. **Holo-Battle Sim**
   - Training Details (the trial, level, Training Style, five slots and the Start Training button);
   - a level's counter ("n/N"), the exit gate's End Holo-Battle Sim button;
   - the Victory screen (Battle time line, team cards, shares, coins, gizmo counts) and the Gizmo screen with All.
3. **Egg Heist**
   - the Party screen with the Operation: Egg Heist header;
   - the end screen (Adventure Successful and, once, Adventure Failed), with Loot This Match;
   - the rank screen ("Tap anywhere to continue") and Rank Info (rank title, Rank Points, season badge and dates);
   - the HUD's Escape Condition panel, and in another mode the Victory Conditions panel (Sanctum Helper).
4. **The open world**
   - a world boss's bar; the Catch Countdown; the EXP card after a level-up ("Level 64"); a catch card;
   - the menu (Esc) with your name and UID, and your Profile.

With these, each screen can be read through the meter offline (`--replay` style tests, as the English ones in
`crates/alogs-meter/tests`), which tests the reading itself rather than the words.
