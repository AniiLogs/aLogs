//! aLogs' plug-ins: the one list (crates/alogs-protocol/plugins.json) the app and the meter both read - each plug-in's name, page,
//! switch, whether it's opt-in, what it needs and which notices it owns. The button over the game switches the ones it
//! controls (General Settings › The button over the game: button.controls.<id>), and the app builds its plug-in
//! controls and statuses from it (`plugins`).

use serde_json::Value;
use std::sync::OnceLock;

static MANIFEST: OnceLock<Value> = OnceLock::new();

pub fn manifest() -> &'static Value {
    MANIFEST.get_or_init(|| serde_json::from_str(include_str!("../../alogs-protocol/plugins.json")).expect("plugins.json reads"))
}

#[derive(Clone, Debug)]
pub struct Plugin {
    pub id: String,
    pub name: String,
    /// a settings.json pointer, or "meter" for the DPS meter's own switch (overlay_button.json)
    pub switch: String,
    pub default: bool,
    /// on only when the player turns it on (the button's first press never does)
    pub opt_in: bool,
    /// it has a switch in the sidebar; one without (Aniimo Outings) is on whenever aLogs loads it, and only the button
    /// over the game pauses it
    pub sidebar: bool,
    /// its page is the whole right side (Mirrorsea Studio): no switch, and the button leaves it alone, since it runs only
    /// while the player has its page open and nothing on that page could turn it back on
    pub full_page: bool,
}

/// Whether a plugins.json entry counts: a built-in one always; one of its own (`"updates": "approved"`) while aLogs has it
/// and loads it (plugin_host.rs).
fn present(p: &Value) -> bool {
    p["updates"] != "approved" || crate::plugin_host::present(p["id"].as_str().unwrap_or_default())
}

/// plugins.json's plug-ins, then the ones of their own aLogs runs besides Sanctum Helper (plugin_host.rs).
pub fn list() -> Vec<Plugin> {
    let entry = |p: &Value| Plugin {
        id: p["id"].as_str().unwrap_or_default().into(),
        name: p["name"].as_str().unwrap_or_default().into(),
        switch: p["switch"].as_str().unwrap_or_default().into(),
        default: p["default"].as_bool().unwrap_or(false),
        opt_in: p["opt_in"].as_bool().unwrap_or(false),
        sidebar: p["sidebar"].as_bool().unwrap_or(true) && p["full_page"] != true,
        full_page: p["full_page"] == true,
    };
    // a plug-in of its own whose aLogs side is kept here (Sanctum Helper) counts only while it is there and loaded
    let mut out: Vec<Plugin> = manifest()["plugins"].as_array().map(|a| a.iter().filter(|p| present(p)).map(entry).collect()).unwrap_or_default();
    out.extend(crate::plugin_host::list_entries().iter().map(entry));
    out
}

/// Its name as aLogs shows it (the button's notices), in aLogs' language; Sanctum Helper's is a proper name.
pub fn shown_name(p: &Plugin) -> String {
    match p.id.as_str() {
        "dps" => alogs_i18n::t("plugins.name.dps"),
        "leaderboards" => alogs_i18n::t("plugins.name.leaderboards"),
        _ => p.name.clone(),
    }
}

/// Its own switch, as it stands.
pub fn is_on(p: &Plugin, settings: &Value) -> bool {
    if p.switch == "meter" {
        crate::overlay_button::capture_on()
    } else {
        settings.pointer(&p.switch).and_then(Value::as_bool).unwrap_or(p.default)
    }
}

/// Turns its own switch (the meter's through the button's state, the others in settings.json). An error: it wasn't saved.
pub fn set_on(p: &Plugin, on: bool) -> Result<(), String> {
    if p.switch == "meter" {
        crate::overlay_button::set_capture(on);
        Ok(())
    } else {
        crate::write_setting(&p.switch, Value::Bool(on))
    }
}

/// Whether the button over the game switches it (button.controls.<id>, every plug-in unless the player says;
/// never one with the whole page to itself).
pub fn controlled(p: &Plugin, settings: &Value) -> bool {
    !p.full_page && settings.pointer(&format!("/button/controls/{}", p.id)).and_then(Value::as_bool).unwrap_or(true)
}

/// What it does, in aLogs' language (General Settings, the button over the game's list).
pub fn shown_about(id: &str) -> Option<String> {
    Some(match id {
        "dps" => alogs_i18n::t("plugins.about.dps"),
        "sanctum" => alogs_i18n::t("plugins.about.sanctum"),
        "leaderboards" => alogs_i18n::t("plugins.about.leaderboards"),
        _ => return None,
    })
}

/// The list, for the app (its plug-in controls and statuses), with each one's name and about in aLogs' language (the
/// page reloads when the language changes).
#[tauri::command]
pub fn plugins() -> Value {
    let shown: Vec<Plugin> = list();
    let mut out = manifest().clone();
    if let Some(items) = out["plugins"].as_array_mut() {
        // the copy of Sanctum Helper that runs, then the plug-ins of their own besides it (their own page and switch)
        if let (Some(sanctum), Some(r)) = (items.iter_mut().find(|p| p["id"] == "sanctum"), crate::plugin_host::current("sanctum")) {
            sanctum["version"] = Value::String(r.version().into());
        }
        items.retain(present);
        items.extend(crate::plugin_host::list_entries());
    }
    if let Some(items) = out["plugins"].as_array_mut() {
        for item in items {
            let id = item["id"].as_str().unwrap_or_default().to_string();
            if let Some(p) = shown.iter().find(|p| p.id == id) {
                item["name"] = Value::String(shown_name(p));
            }
            if let Some(about) = shown_about(&id) {
                item["about"] = Value::String(about);
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_list_reads() {
        // the built-in ones first; plugin_host's tests may have loaded a plug-in of its own (Aniimo Outings) into the
        // shared host meanwhile, which list() then adds after them
        let ids: Vec<String> = list().iter().map(|p| p.id.clone()).collect();
        assert_eq!(ids[..3], ["dps", "sanctum", "leaderboards"]);
        let lb = list().into_iter().find(|p| p.id == "leaderboards").unwrap();
        assert!(lb.opt_in && !lb.default, "sending is opt-in");
        assert_eq!(lb.switch, "/leaderboard/submit");
        assert!(list().iter().all(|p| p.switch == "meter" || p.switch.starts_with('/')), "switches are pointers or the meter's");
        assert_eq!(controlled(&lb, &serde_json::json!({ "button": { "controls": { "leaderboards": false } } })), false);
        assert!(controlled(&lb, &serde_json::json!({})), "every plug-in by default");
        let shown = plugins();
        // aLogs' own say what they do in its language; a plug-in of its own may leave "about" out (plugin_host's test one
        // does, and may be loaded into the shared host while this runs)
        let own = shown["plugins"].as_array().unwrap().iter().filter(|p| p["outside"] != true);
        assert!(own.clone().any(|p| p["id"] == "dps"));
        assert!(own.into_iter().all(|p| p["about"].as_str().is_some_and(|a| !a.is_empty())), "every plug-in of aLogs' says what it does");
    }
}
