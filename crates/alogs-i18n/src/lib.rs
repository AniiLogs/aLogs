//! aLogs' languages: the text the app, the meter and Sanctum Helper show, in the game's 13 languages.
//!
//! The text lives in `lang/<language>/<area>.json` (built into this crate, see build.rs): flat objects of stable ids
//! ("dps.overlay.show.title") to text, with `{name}` placeholders. English (`lang/en`) has every id; any id missing
//! or empty in another language falls back to the English text, so nothing ever shows blank or as an id. How it all
//! fits together, and how to add a string: docs/languages.md.
//!
//! The language codes are the AniiLogs website's (`SUPPORTED_LANGUAGES` in its localization.js), so the account's
//! language means the same on both. The game's own codes (its text files, its language setting) map onto them.

use serde_json::Value;
use std::collections::{BTreeSet, HashMap};
use std::fmt::Display;
use std::sync::{Arc, Mutex, OnceLock, RwLock};

include!(concat!(env!("OUT_DIR"), "/catalogues.rs"));

/// The languages, as the website names them: (code, the language's own name). English first, then the site's order.
pub const LANGUAGES: [(&str, &str); 13] = [
    ("en", "English"),
    ("de-DE", "Deutsch"),
    ("es-ES", "Español"),
    ("fr-FR", "Français"),
    ("id-ID", "Bahasa Indonesia"),
    ("zh-CN", "简体中文"),
    ("zh-TW", "繁體中文"),
    ("ja", "日本語"),
    ("ko", "한국어"),
    ("pt-PT", "Português"),
    ("ru-RU", "Русский"),
    ("th-TH", "ไทย"),
    ("vi-VN", "Tiếng Việt"),
];

/// The language every other falls back to.
pub const FALLBACK: &str = "en";

/// The game's code for each language (its text files `Compress_<code>.bin`, Sanctum Helper's `lang/<code>.json`).
const GAME_CODES: [(&str, &str); 13] = [
    ("en", "en"),
    ("de-DE", "de_DE"),
    ("es-ES", "es_ES"),
    ("fr-FR", "fr_FR"),
    ("id-ID", "id_ID"),
    ("zh-CN", "zh_CN"),
    ("zh-TW", "zh_TW"),
    ("ja", "ja_JP"),
    ("ko", "ko_KR"),
    ("pt-PT", "pt_PT"),
    ("ru-RU", "ru_RU"),
    ("th-TH", "th_TH"),
    ("vi-VN", "vi_VN"),
];

/// The game's language setting is an index into this list (Sanctum Helper's `lang.rs` reads it the same way).
const GAME_SETTING_ORDER: [&str; 13] =
    ["zh-CN", "zh-TW", "en", "ko", "ja", "vi-VN", "ru-RU", "de-DE", "fr-FR", "es-ES", "pt-PT", "id-ID", "th-TH"];

/// The language's code as listed in [`LANGUAGES`], from a code as the website, the game or Windows writes it ("de-DE",
/// "de_DE", "de", "ja_JP", "zh-Hant-TW"). None: not one of the game's languages.
pub fn normalize(code: &str) -> Option<&'static str> {
    let code = code.trim();
    if let Some(l) = LANGUAGES.iter().find(|l| l.0 == code) {
        return Some(l.0);
    }
    if let Some(g) = GAME_CODES.iter().find(|g| g.1 == code) {
        return Some(g.0);
    }
    let low = code.replace('_', "-").to_lowercase();
    if low.starts_with("zh") {
        let trad = low.contains("hant") || low.ends_with("-tw") || low.ends_with("-hk") || low.ends_with("-mo");
        return Some(if trad { "zh-TW" } else { "zh-CN" });
    }
    let two = low.split('-').next().unwrap_or("");
    LANGUAGES.iter().map(|l| l.0).find(|c| c.to_lowercase().split('-').next() == Some(two)).filter(|_| !two.is_empty())
}

/// The game's code for a language ("ja" -> "ja_JP"), for its text files.
pub fn game_code(lang: &str) -> &'static str {
    let lang = normalize(lang).unwrap_or(FALLBACK);
    GAME_CODES.iter().find(|g| g.0 == lang).map_or("en", |g| g.1)
}

/// A language's own name ("Deutsch"), or the code itself when it isn't one of them.
pub fn name_of(lang: &str) -> String {
    normalize(lang).and_then(|c| LANGUAGES.iter().find(|l| l.0 == c)).map_or_else(|| lang.to_string(), |l| l.1.to_string())
}

type Catalogue = HashMap<String, String>;

/// One language's own text, as its files have it (no English filled in). Parsed once, when first asked for.
fn own(lang: &str) -> Arc<Catalogue> {
    static CACHE: OnceLock<Mutex<HashMap<String, Arc<Catalogue>>>> = OnceLock::new();
    let cache = CACHE.get_or_init(Default::default);
    if let Some(c) = cache.lock().unwrap().get(lang) {
        return c.clone();
    }
    let mut map = Catalogue::new();
    for (l, area, text) in FILES {
        if *l != lang {
            continue;
        }
        match serde_json::from_str::<Value>(text) {
            Ok(Value::Object(o)) => {
                for (k, v) in o {
                    if let Value::String(s) = v
                        && !s.is_empty()
                    {
                        map.insert(k, s);
                    }
                }
            }
            _ => eprintln!("aLogs i18n: lang/{l}/{area}.json isn't a JSON object of strings"),
        }
    }
    let map = Arc::new(map);
    cache.lock().unwrap().insert(lang.to_string(), map.clone());
    map
}

/// Every id with its text in a language, English filled in wherever the language has none (what the app's pages get).
pub fn strings(lang: &str) -> serde_json::Map<String, Value> {
    let lang = normalize(lang).unwrap_or(FALLBACK);
    let mut out: serde_json::Map<String, Value> = own(FALLBACK).iter().map(|(k, v)| (k.clone(), Value::String(v.clone()))).collect();
    if lang != FALLBACK {
        for (k, v) in own(lang).iter() {
            out.insert(k.clone(), Value::String(v.clone()));
        }
    }
    out
}

/// The text of an id in a language, else in English. None: the id doesn't exist (a test makes sure every id used does).
pub fn lookup(lang: &str, key: &str) -> Option<String> {
    let lang = normalize(lang).unwrap_or(FALLBACK);
    own(lang).get(key).cloned().or_else(|| own(FALLBACK).get(key).cloned())
}

fn current() -> &'static RwLock<&'static str> {
    static C: OnceLock<RwLock<&'static str>> = OnceLock::new();
    C.get_or_init(|| RwLock::new(FALLBACK))
}

/// Sets the language this process shows its text in (a code as [`normalize`] takes it; anything else: English).
pub fn set_language(lang: &str) {
    *current().write().unwrap() = normalize(lang).unwrap_or(FALLBACK);
}

/// The language this process shows its text in.
pub fn language() -> &'static str {
    *current().read().unwrap()
}

/// The text of an id in this process's language. An id that doesn't exist shows as itself (never blank).
pub fn t(key: &str) -> String {
    lookup(language(), key).unwrap_or_else(|| key.to_string())
}

/// [`t`] with its placeholders filled in: `tf("x", &[("n", &3)])` puts 3 for `{n}`.
pub fn tf(key: &str, args: &[(&str, &dyn Display)]) -> String {
    fill(&t(key), args)
}

/// The plural form of an id for a count: `<key>.one`, `.few`, `.many` or `.other` as the language counts (English:
/// one for 1, other for the rest), falling back to `.other`. `{n}` is the count; `args` fill in the rest.
pub fn tn(key: &str, n: i64, args: &[(&str, &dyn Display)]) -> String {
    let lang = language();
    let form = plural_form(lang, n);
    let text = lookup(lang, &format!("{key}.{form}"))
        .or_else(|| lookup(lang, &format!("{key}.other")))
        .unwrap_or_else(|| key.to_string());
    let mut all: Vec<(&str, &dyn Display)> = vec![("n", &n)];
    all.extend_from_slice(args);
    fill(&text, &all)
}

/// Which plural form a count takes in a language (the CLDR rules for whole numbers, for the forms aLogs uses).
pub fn plural_form(lang: &str, n: i64) -> &'static str {
    let n = n.unsigned_abs();
    match normalize(lang).unwrap_or(FALLBACK) {
        // no plural forms
        "zh-CN" | "zh-TW" | "ja" | "ko" | "id-ID" | "th-TH" | "vi-VN" => "other",
        "ru-RU" => {
            let (m10, m100) = (n % 10, n % 100);
            if m10 == 1 && m100 != 11 {
                "one"
            } else if (2..=4).contains(&m10) && !(12..=14).contains(&m100) {
                "few"
            } else {
                "many"
            }
        }
        // French counts 0 and 1 as one
        "fr-FR" if n <= 1 => "one",
        _ if n == 1 => "one",
        _ => "other",
    }
}

/// Puts each `{name}` of `args` into a text.
pub fn fill(text: &str, args: &[(&str, &dyn Display)]) -> String {
    let mut s = text.to_string();
    for (name, value) in args {
        s = s.replace(&format!("{{{name}}}"), &value.to_string());
    }
    s
}

/// The placeholders (`{name}`) a text has.
pub fn placeholders(text: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    let mut rest = text;
    while let Some(a) = rest.find('{') {
        let after = &rest[a + 1..];
        match after.find('}') {
            Some(b) if b > 0 && after[..b].chars().all(|c| c.is_ascii_alphanumeric() || c == '_') => {
                out.insert(after[..b].to_string());
                rest = &after[b + 1..];
            }
            _ => rest = after,
        }
    }
    out
}

/// The language the picker's setting (`app.language`) means: one of the languages as it is; "auto" (or anything
/// else) Windows' display language, else English.
pub fn resolve(setting: &str) -> &'static str {
    normalize(setting).or_else(windows_language).unwrap_or(FALLBACK)
}

/// The language aLogs shows, from its two settings: with "Use the game's language" on (`app.language_follow_game`,
/// on unless turned off) the language picked in Aniimo, whenever it can be read; otherwise the picker's
/// (`app.language`, which follows the AniiLogs account when signed in).
pub fn choose(follow_game: bool, setting: &str) -> &'static str {
    follow_game.then(game_language).flatten().unwrap_or_else(|| resolve(setting))
}

/// [`choose`] from settings.json as the app keeps it.
pub fn from_settings(settings: &Value) -> &'static str {
    let follow = settings.pointer("/app/language_follow_game").and_then(Value::as_bool).unwrap_or(true);
    choose(follow, settings.pointer("/app/language").and_then(Value::as_str).unwrap_or("auto"))
}

/// The language aLogs starts in when nobody picked one: the game's, else Windows', else English.
pub fn detect() -> &'static str {
    game_language().or_else(windows_language).unwrap_or(FALLBACK)
}

/// The language Aniimo is set to, from its saved preferences (Unity keeps them in the registry under
/// HKCU\Software\Aniimo\Aniimo, a value named like `..._language_h<hash>`; reading it doesn't touch the game).
#[cfg(windows)]
pub fn game_language() -> Option<&'static str> {
    use winreg::RegKey;
    use winreg::enums::{HKEY_CURRENT_USER, RegType};
    let key = RegKey::predef(HKEY_CURRENT_USER).open_subkey("Software\\Aniimo\\Aniimo").ok()?;
    let name = key.enum_values().filter_map(Result::ok).map(|(n, _)| n).find(|n| {
        let l = n.to_lowercase();
        l.contains("_language_h") && !l.contains("audio")
    })?;
    let raw = key.get_raw_value(&name).ok()?;
    let i: i64 = match raw.vtype {
        RegType::REG_DWORD if raw.bytes.len() >= 4 => i64::from(i32::from_le_bytes([raw.bytes[0], raw.bytes[1], raw.bytes[2], raw.bytes[3]])),
        RegType::REG_QWORD if raw.bytes.len() >= 8 => i64::from_le_bytes(raw.bytes[..8].try_into().ok()?),
        RegType::REG_SZ | RegType::REG_EXPAND_SZ => {
            let w: Vec<u16> = raw.bytes.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect();
            String::from_utf16_lossy(&w).trim_end_matches(['\0', ' ']).trim().parse().ok()?
        }
        _ => String::from_utf8_lossy(&raw.bytes).trim_end_matches(['\0', ' ']).trim().parse().ok()?,
    };
    usize::try_from(i).ok().and_then(|i| GAME_SETTING_ORDER.get(i)).copied()
}

#[cfg(not(windows))]
pub fn game_language() -> Option<&'static str> {
    None
}

/// Windows' display language, when it is one of the game's.
#[cfg(windows)]
pub fn windows_language() -> Option<&'static str> {
    use windows_sys::Win32::Globalization::{GetUserPreferredUILanguages, MUI_LANGUAGE_NAME};
    let (mut n, mut len) = (0u32, 0u32);
    // SAFETY: the first call only asks for the size; the second fills a buffer of that size.
    unsafe {
        if GetUserPreferredUILanguages(MUI_LANGUAGE_NAME, &mut n, std::ptr::null_mut(), &mut len) == 0 || len == 0 {
            return None;
        }
        let mut buf = vec![0u16; len as usize];
        if GetUserPreferredUILanguages(MUI_LANGUAGE_NAME, &mut n, buf.as_mut_ptr(), &mut len) == 0 {
            return None;
        }
        let first: Vec<u16> = buf.into_iter().take_while(|&c| c != 0).collect();
        normalize(&String::from_utf16_lossy(&first))
    }
}

#[cfg(not(windows))]
pub fn windows_language() -> Option<&'static str> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codes_from_the_site_the_game_and_windows() {
        assert_eq!(normalize("de-DE"), Some("de-DE"));
        assert_eq!(normalize("de_DE"), Some("de-DE"));
        assert_eq!(normalize("de"), Some("de-DE"));
        assert_eq!(normalize("ja_JP"), Some("ja"));
        assert_eq!(normalize("ko-KR"), Some("ko"));
        assert_eq!(normalize("zh-Hant-TW"), Some("zh-TW"));
        assert_eq!(normalize("zh-Hans-CN"), Some("zh-CN"));
        assert_eq!(normalize("pt-BR"), Some("pt-PT"));
        assert_eq!(normalize("en-GB"), Some("en"));
        assert_eq!(normalize("auto"), None);
        assert_eq!(normalize(""), None);
        assert_eq!(normalize("nl-NL"), None);
        assert_eq!(game_code("ja"), "ja_JP");
        assert_eq!(game_code("zh-TW"), "zh_TW");
        assert_eq!(game_code("nonsense"), "en");
        assert_eq!(resolve("fr-FR"), "fr-FR");
    }

    #[test]
    fn placeholders_and_plurals() {
        assert_eq!(placeholders("{n} of {total} ({x y}) {}"), ["n", "total"].iter().map(|s| s.to_string()).collect());
        assert_eq!(fill("{a} and {a}, {b}", &[("a", &1), ("b", &"x")]), "1 and 1, x");
        assert_eq!(plural_form("en", 1), "one");
        assert_eq!(plural_form("en", 0), "other");
        assert_eq!(plural_form("fr-FR", 0), "one");
        assert_eq!(plural_form("ru-RU", 21), "one");
        assert_eq!(plural_form("ru-RU", 3), "few");
        assert_eq!(plural_form("ru-RU", 12), "many");
        assert_eq!(plural_form("ja", 1), "other");
    }

    #[test]
    fn missing_text_falls_back_to_english_then_the_id() {
        set_language("de-DE");
        assert_eq!(t("no.such.id"), "no.such.id");
        let en = own(FALLBACK);
        if let Some((k, v)) = en.iter().next() {
            assert!(!lookup("de-DE", k).unwrap().is_empty());
            assert_eq!(lookup("nonsense", k).as_deref(), Some(v.as_str()));
        }
        set_language("en");
    }
}
