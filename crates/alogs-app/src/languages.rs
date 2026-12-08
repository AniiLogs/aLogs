//! The app's language (docs/languages.md). Two settings choose it (alogs_i18n::from_settings): General Settings ›
//! General › "Use the game's language" (`app.language_follow_game`, on by default: the language picked in Aniimo,
//! followed when it changes there) and the picker under it (`app.language`: "auto" or one of the website's codes,
//! which the page keeps in step with the AniiLogs account, app.js syncLanguage).
//!
//! This side gives the pages their text (`i18n_catalogue`), puts the tray in the language, hands it to Sanctum
//! Helper, and looks every few seconds whether the game's language changed: then the window reloads itself in the new
//! one (the "language-changed" event). The meter reads the same settings and the game's language itself.

use serde_json::{Value, json};
use std::sync::Mutex;
use std::time::Duration;
use tauri::menu::MenuItem;
use tauri::{AppHandle, Emitter, Manager, Wry};

/// How often the game's language is looked at (one registry read).
const LOOK_EVERY: Duration = Duration::from_secs(5);

/// The tray menu's items, so their text can change with the language.
pub struct TrayText {
    pub items: Mutex<Vec<(MenuItem<Wry>, &'static str)>>,
}

/// The picker's setting as saved ("auto" when there is none).
pub fn setting(settings: &Value) -> String {
    settings.pointer("/app/language").and_then(Value::as_str).filter(|s| !s.is_empty()).unwrap_or("auto").to_string()
}

fn follow_game(settings: &Value) -> bool {
    settings.pointer("/app/language_follow_game").and_then(Value::as_bool).unwrap_or(true)
}

/// Sets this process's language from the settings. When it changed: the tray's text, Sanctum Helper's language and
/// (with `tell_page`) the window, which reloads itself in it. True when it changed.
pub fn apply_settings(app: Option<&AppHandle>, settings: &Value, tell_page: bool) -> bool {
    let before = alogs_i18n::language();
    let lang = alogs_i18n::from_settings(settings);
    alogs_i18n::set_language(lang);
    crate::sanctum::share_language(lang);
    if before == lang {
        return false;
    }
    crate::app_log(&format!("language: {lang}"));
    if let Some(app) = app {
        if let Some(tray) = app.try_state::<TrayText>() {
            for (item, key) in tray.items.lock().unwrap().iter() {
                let _ = item.set_text(alogs_i18n::t(key));
            }
        }
        if tell_page {
            let _ = app.emit_to("main", "language-changed", lang);
        }
    }
    true
}

/// Looks at the game's language every few seconds, for "Use the game's language".
pub fn start(app: AppHandle) {
    std::thread::spawn(move || {
        loop {
            std::thread::sleep(LOOK_EVERY);
            let settings = crate::read_settings();
            if follow_game(&settings) {
                apply_settings(Some(&app), &settings, true);
            }
        }
    });
}

/// The page's text: every id in the app's language (English where it has none), the languages to pick from, and
/// what "auto" and the game's language are right now.
#[tauri::command]
pub fn i18n_catalogue(app: AppHandle) -> Value {
    let settings = crate::read_settings();
    apply_settings(Some(&app), &settings, false);
    let lang = alogs_i18n::language();
    json!({
        "lang": lang,
        "setting": setting(&settings),
        "followGame": follow_game(&settings),
        "auto": alogs_i18n::resolve("auto"),
        "game": alogs_i18n::game_language(),
        "languages": alogs_i18n::LANGUAGES.iter().map(|l| [l.0, l.1]).collect::<Vec<_>>(),
        "strings": alogs_i18n::strings(lang),
    })
}
