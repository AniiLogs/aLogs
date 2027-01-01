//! The game's language: the meter reads the game's screens in whichever of its 13 languages it shows.
//!
//! The game's setting is read from the registry (alogs-gamedata's `gamewords::game_language`) at start and every
//! LANG_RECHECK seconds. With a language other than English:
//! - Windows OCR is asked for that language (`ocr::set_language`, the helpers restart with it), when Windows has OCR
//!   for it (`gamewords::ocr_language`: Vietnamese and Indonesian are read with English OCR, Thai can't be read);
//! - every text the OCR reads, a player's name aside, is put back into the game's English (`gamewords::Canon`), so
//!   every reader of the meter works as it does in English. Its words come from the installed game's own text
//!   (cached in `game_words_cache.json` in the data folder, read again when the game's text changes), else from the
//!   table aLogs ships (`res/game_words.json`), and take in the names the meter matches: the bosses, and once the
//!   game's icons are read, its Aniimo, Training Styles and gizmos.
//!
//! With the game in English (or its setting not found) nothing changes: no `Canon` is active and OCR is English.

use crate::meter::Meter;
use alogs_gamedata::gamewords::{self as gw, Canon, Words};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc::Receiver;

/// How often the game's language setting is looked at again (s).
pub const LANG_RECHECK: f64 = 30.0;

/// The words for one language, and where they came from.
pub struct Loaded {
    pub code: String,
    pub canon: Option<Arc<Canon>>,
    pub source: String,
}

#[derive(Default)]
pub struct GameLang {
    /// The game's language (game code); "en" until known otherwise.
    pub code: String,
    /// Where its words came from ("the game", "aLogs' table", "none").
    pub source: String,
    pub checked: f64,
    job: Option<Receiver<Loaded>>,
    /// The names taken in so far (bosses, then the icons' names).
    names: Vec<String>,
    icons_named: bool,
}

impl GameLang {
    /// The game's language, English until it is known.
    pub fn code_or_english(&self) -> &str {
        if self.code.is_empty() { "en" } else { &self.code }
    }
}

/// The words for `code`: from the installed game's text (cached in the data folder), else from aLogs' table.
pub fn load_words(data: &Path, res: &Path, player_log: Option<&Path>, code: &str, names: &[String]) -> (Words, String) {
    let phrases = gw::phrases_with(names);
    let xdf = alogs_gamedata::gamedata::find_game_data(player_log).and_then(|p| gw::xdf_of(&p));
    if let Some(x) = &xdf {
        match gw::cached_words(&data.join("game_words_cache.json"), x, code, &phrases) {
            Ok((w, fresh)) if !w.is_empty() => {
                if fresh {
                    log::info!(target: "meter", "game language {code}: {} of the game's phrases read from its text", w.len());
                }
                return (w, "the game".into());
            }
            Ok(_) => log::warn!(target: "meter", "game language {code}: the game's text has none of the phrases the meter reads"),
            Err(e) => log::warn!(target: "meter", "game language {code}: the game's text could not be read ({e}): aLogs' own table instead"),
        }
    }
    match gw::shipped_words(&res.join("game_words.json"), code) {
        Some(w) => (w, "aLogs' table".into()),
        None => (vec![], "none".into()),
    }
}

fn load(data: PathBuf, res: PathBuf, player_log: PathBuf, code: String, names: Vec<String>) -> Loaded {
    if code == "en" {
        return Loaded { code, canon: None, source: "English".into() };
    }
    let (w, source) = load_words(&data, &res, Some(&player_log), &code, &names);
    let canon = Canon::new(&code, &w).map(Arc::new);
    Loaded { code, canon, source }
}

/// At the meter's start, before any OCR helper starts: the game's language and the OCR language it wants, and its
/// words from aLogs' table at once (the game's own are read on a thread: `Meter::game_lang_check` takes them in).
/// Returns the language's game code.
pub fn at_start(res: &Path) -> String {
    let code = gw::game_language().unwrap_or_else(|| "en".into());
    apply_ocr_language(&code);
    if code != "en" {
        let w = gw::shipped_words(&res.join("game_words.json"), &code).unwrap_or_default();
        gw::set_active(Canon::new(&code, &w).map(Arc::new));
    }
    say_language(&code);
    code
}

/// The OCR language for a game language; whether it changed.
fn apply_ocr_language(code: &str) -> bool {
    let want = gw::ocr_language(code);
    let before = alogs_reader::ocr::wanted_language();
    alogs_reader::ocr::set_language(Some(want));
    before != alogs_reader::ocr::wanted_language()
}

fn say_language(code: &str) {
    let Some(l) = gw::lang(code) else { return };
    if l.code == "en" {
        log::info!(target: "meter", "game language: English");
        return;
    }
    let ocr = gw::ocr_language(code);
    match gw::readable(code) {
        (false, Some(why)) => log::warn!(target: "meter", "game language: {} ({}): {why}; runs aren't read in it. Set the game to another language (English reads best) to have them recorded and sent", l.english, l.code),
        (_, Some(why)) => log::info!(target: "meter", "game language: {} ({}): {why}; its screens are read through the game's own words", l.english, l.code),
        _ => log::info!(target: "meter", "game language: {} ({}): Windows OCR {ocr}, its screens read through the game's own words", l.english, l.code),
    }
}

impl Meter {
    /// The names the meter matches on screen, in English: the bosses' titles and names, and the game icons' Aniimo,
    /// Training Styles and gizmos once they are read.
    fn lang_names(&self) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        for r in &self.catalog {
            for k in ["bossTitle_en", "name_en"] {
                if let Some(v) = r.get(k).filter(|v| !v.trim().is_empty()) {
                    out.push(v.clone());
                }
            }
        }
        if let Some(ic) = &self.icons {
            out.extend(ic.heads.values().chain(ic.cards.values()).map(|(n, _)| n.clone()));
            if let Some(o) = ic.sim.as_object() {
                out.extend(o.values().filter_map(|v| v.get("name").and_then(|n| n.as_str()).map(str::to_string)));
            }
            if let Some(o) = ic.sim_gizmos.as_object() {
                out.extend(o.keys().cloned());
            }
            if let Some(o) = ic.sim_gizmo_layers.as_object() {
                out.extend(o.keys().cloned());
            }
        }
        let mut seen = std::collections::HashSet::new();
        out.retain(|n| seen.insert(n.clone()));
        out
    }

    fn lang_job(&mut self, code: String) {
        let (tx, rx) = std::sync::mpsc::channel();
        let (data, res, log) = (self.env.data.clone(), self.env.res.clone(), self.args.player_log.clone());
        let names = self.lang_names();
        self.game_lang.names = names.clone();
        std::thread::spawn(move || {
            let _ = tx.send(load(data, res, log, code, names));
        });
        self.game_lang.job = Some(rx);
    }

    /// Every LANG_RECHECK seconds: the game's language setting again (a change: its words and OCR language), the
    /// words read on a thread taken in, and the icons' names added once they are read. Not in a replay.
    pub fn game_lang_check(&mut self, now: f64) {
        if self.args.replay {
            return;
        }
        if let Some(rx) = &self.game_lang.job
            && let Ok(done) = rx.try_recv()
        {
            self.game_lang.job = None;
            self.game_lang_take(done);
        }
        if self.game_lang.job.is_some() {
            return;
        }
        if self.game_lang.code.is_empty() || now - self.game_lang.checked >= LANG_RECHECK {
            self.game_lang.checked = now;
            let code = gw::game_language().unwrap_or_else(|| "en".into());
            if code != self.game_lang.code || self.game_lang.source.is_empty() {
                if !self.game_lang.code.is_empty() && code != self.game_lang.code {
                    log::info!(target: "meter", "game language changed: {} -> {code}", self.game_lang.code);
                }
                self.game_lang.code = code.clone();
                self.lang_job(code);
                return;
            }
        }
        if !self.game_lang.icons_named && self.icons.is_some() && self.game_lang.code != "en" {
            self.game_lang.icons_named = true;
            if self.lang_names().len() > self.game_lang.names.len() {
                let code = self.game_lang.code.clone();
                self.lang_job(code);
            }
        }
    }

    fn game_lang_take(&mut self, done: Loaded) {
        if done.code != self.game_lang.code {
            return; // the setting changed again meanwhile: its own job follows
        }
        if done.code != "en" && self.game_lang.source != done.source {
            log::info!(target: "meter", "game language {}: {} wordings from {}", done.code, done.canon.as_ref().map_or(0, |c| c.len()), done.source);
        }
        self.game_lang.source = done.source;
        gw::set_active(done.canon);
        if apply_ocr_language(&done.code) {
            say_language(&done.code);
            self.ocr_restart_all();
        }
    }
}
