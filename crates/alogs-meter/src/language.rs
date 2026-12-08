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

/// A game name the meter read in English (a boss's title) as the game writes it in aLogs' language, from the game's
/// own text files; the English name when it isn't known.
pub fn game_name(english: &str) -> String {
    english.to_string()
}
