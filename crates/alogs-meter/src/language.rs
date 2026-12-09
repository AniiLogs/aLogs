//! The meter's text (its overlay, notices and status lines) in aLogs' language (docs/languages.md): the same two
//! settings as the app (`app.language_follow_game`, on unless turned off, and `app.language`), and the game's own
//! language looked at again every few seconds, so a change in the game shows here too.

use alogs_pyval::Value;
use std::sync::Mutex;
use std::time::{Duration, Instant};

const LOOK_EVERY: Duration = Duration::from_secs(5);

/// Sets the meter's language from settings.json as the meter has it.
pub fn apply(cfg: &Value) {
    let app = cfg.get("app");
    let follow = !matches!(app.get("language_follow_game"), Value::Bool(false));
    let setting = app.get("language").as_str().map(String::from).unwrap_or_default();
    let lang = alogs_i18n::choose(follow, &setting);
    if lang != alogs_i18n::language() {
        alogs_i18n::set_language(lang);
        alogs_reader::text::use_script_of(lang);   // its letters Segoe UI lacks (Chinese, Japanese, Korean, Thai)
        log::info!(target: "meter", "language: {lang}");
    }
}

/// [`apply`] at most every few seconds (the game's language is a registry read), for the meter's loop.
pub fn tick(cfg: &Value) {
    static LAST: Mutex<Option<Instant>> = Mutex::new(None);
    let mut last = LAST.lock().unwrap();
    if last.is_none_or(|t| t.elapsed() >= LOOK_EVERY) {
        *last = Some(Instant::now());
        drop(last);
        apply(cfg);
    }
}

static PLAYER_LOG: Mutex<Option<std::path::PathBuf>> = Mutex::new(None);

/// The game's log, which names its install (where its text is), for [`game_name`].
pub fn set_player_log(path: &std::path::Path) {
    *PLAYER_LOG.lock().unwrap() = Some(path.to_path_buf());
}

/// The bosses' names in a language: (language, English -> that language), or None while being read.
type Names = Option<(&'static str, std::collections::HashMap<String, String>)>;
static NAMES: Mutex<Names> = Mutex::new(None);
static READING: Mutex<Option<&'static str>> = Mutex::new(None);

/// A game name the meter read in English (a boss's name or title) as the game writes it in aLogs' language, from the
/// game's own text (gamedata::boss_names). The English name in English, when it isn't a boss's, and until the
/// language's names are read (once per language, off the meter's thread: a second or so).
pub fn game_name(english: &str) -> String {
    let lang = alogs_i18n::language();
    if lang == alogs_i18n::FALLBACK || english.is_empty() {
        return english.to_string();
    }
    if let Some((l, names)) = &*NAMES.lock().unwrap()
        && *l == lang
    {
        return names.get(english).cloned().unwrap_or_else(|| english.to_string());
    }
    let mut reading = READING.lock().unwrap();
    if *reading != Some(lang) {
        *reading = Some(lang);
        let log = PLAYER_LOG.lock().unwrap().clone();
        std::thread::spawn(move || {
            let names = alogs_gamedata::gamedata::find_game_data(log.as_deref())
                .ok_or_else(|| "the game's data wasn't found".to_string())
                .and_then(|pm| alogs_gamedata::gamedata::boss_names(&pm, alogs_i18n::game_code(lang)).map_err(|e| e.0));
            match names {
                Ok(names) => {
                    log::info!(target: "meter", "game names in {lang}: {} bosses", names.len());
                    *NAMES.lock().unwrap() = Some((lang, names));
                }
                Err(e) => {
                    log::info!(target: "meter", "game names in {lang}: not read ({e}), shown in English");
                    *NAMES.lock().unwrap() = Some((lang, Default::default()));
                }
            }
        });
    }
    english.to_string()
}
