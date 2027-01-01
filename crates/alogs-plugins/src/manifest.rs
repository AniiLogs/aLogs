//! The plug-in description: `plugin.json` at the top of a plug-in's folder (and of its download). The built-in
//! entries of crates/alogs-protocol/plugins.json have the same shape; the fields only a plug-in of its own has
//! (`version`, `exe`, `args`) are missing there.
//!
//! ```json
//! {
//!   "id": "sanctum",                       // a-z, 0-9 and -, at most 32: its folder's name too
//!   "name": "Sanctum Helper",
//!   "version": "1.0.0",                    // semver; the approved list names the same
//!   "icon": "icon.png",                    // in its folder, or null
//!   "page": "page/index.html",             // its page: an .html file in its folder (shown in a sandboxed frame), or
//!                                          // the page aLogs keeps for it (Sanctum Helper's "sanctum")
//!   "settings": "page/settings.html",      // its General Settings tab, the same way; null: none
//!   "needs": ["capture"],                  // reader / capture / input
//!   "notices": {"sanctum": null},          // each notice kind it sends, with the setting that turns it off
//!   "min_alogs": "0.1.40",                 // the lowest aLogs it works with
//!   "updates": "approved",                 // where its updates come from: "approved" (the owner's signed list) or
//!                                          // "alogs" (built in: it comes with aLogs' own updates)
//!   "exe": "SanctumHelper.exe",            // its program, run while its switch is on
//!   "args": ["--hosted"],                  // and its arguments (aLogs adds --parent <pid> and --data <folder>)
//!   "runs": "game",                        // when: "game" (only while the game is open; missing = this), "page"
//!                                          // (while its page is open in aLogs) or "always" (whenever aLogs runs)
//!   "switch": "/sanctum/enabled", "default": true, "opt_in": false, "log": "sanctum", "about": "...",
//!   "checklist": false,                    // true: pins marked in it and on the player's checklist on the site are one
//!   "sidebar": true                        // false: no sidebar entry; its switch (and settings page) are in its own section
//!                                          // of General Settings › Plug-ins (missing: true)
//!   "full_page": false                     // true: its page is the whole right side, with no name, description or edges
//!                                          // around it, and its sidebar entry has no switch (missing: false)
//! }
//! ```

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

/// Where a plug-in's updates come from.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Updates {
    /// Built into aLogs: it updates with aLogs.
    #[default]
    Alogs,
    /// The owner's signed list of approved plug-ins.
    Approved,
}

/// When aLogs runs a plug-in's program (while its switch is on). The plug-in chooses (owner, 17 Dec 2026: "let
/// plug-ins choose for optimization"; "some plug-ins may not need the game running at all. just access to the game
/// files").
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Runs {
    /// Only while the game is open: started when its window is there, stopped a minute after it goes. For a plug-in
    /// that only does something while you play (what it was before `runs` existed, so missing means this).
    #[default]
    Game,
    /// Only while the player is using it: started when its page is opened in aLogs, stopped a minute after they leave
    /// that page (owner, 17 Dec 2026: runs only when a user is using said plug-in). For a tool the player opens.
    Page,
    /// Whenever aLogs runs, game open or not: for one that has to keep working in the background without the game.
    Always,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Manifest {
    pub id: String,
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    #[serde(default)]
    pub icon: Option<String>,
    pub page: String,
    #[serde(default)]
    pub settings: Option<String>,
    #[serde(default)]
    pub needs: Vec<String>,
    #[serde(default)]
    pub notices: Map<String, Value>,
    #[serde(default)]
    pub min_alogs: Option<String>,
    #[serde(default)]
    pub updates: Updates,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exe: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub args: Vec<String>,
    /// When its program runs: "game" (missing) or "always".
    #[serde(default)]
    pub runs: Runs,
    /// A settings.json pointer; for a plug-in of its own `/plugins/<id>/enabled` unless aLogs keeps its switch.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub switch: Option<String>,
    #[serde(default)]
    pub default: bool,
    #[serde(default)]
    pub opt_in: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub log: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub about: Option<String>,
    /// What it can do, a short line each, listed in its Details (General Settings › Plug-ins). Plain text.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub features: Vec<String>,
    /// It marks pins on the player's checklist on aniilogs.app and reads which are marked, through aLogs (alogs-app
    /// checklist.rs): a field of its own rather than a `needs`, so an aLogs from before it runs the plug-in all the same.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub checklist: bool,
    /// Whether it has a sidebar entry (with its page and switch); false: settings only, its switch (and settings page) in its
    /// own section of General Settings › Plug-ins. Missing: yes, unless aLogs lists it in SETTINGS_ONLY.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sidebar: Option<bool>,
    /// Its page has everything right of the sidebar: no name, description or edges around it, and no switch on its sidebar
    /// entry (owner, 29 Dec 2026, of Mirrorsea Studio: "take away all the edges and the right side is just fully Mirrorsea
    /// Studios"). It is taken out in General Settings › Plug-ins. An aLogs from before the field shows it like any other.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub full_page: bool,
}

/// What a plug-in may ask for.
pub const NEEDS: [&str; 3] = ["reader", "capture", "input"];

/// Plug-ins that moved out of aLogs but whose page and switch aLogs keeps: (id, page, switch). A plug-in of its own
/// may name these only with its own id.
pub const KEPT: [(&str, &str, &str); 1] = [("sanctum", "sanctum", "/sanctum/enabled")];

/// The ids aLogs' own plug-ins have: no plug-in of its own may take them.
pub const BUILT_IN: [&str; 2] = ["dps", "leaderboards"];

/// Plug-ins with no sidebar entry whatever their plugin.json says (owner, 13 Dec 2026, of Aniimo Outings: "we don't
/// need this left side bar menu ... it can just have it's own section/secondary tab in the plug-ins settings"): their
/// switch is in General Settings › Plug-ins. A newer release may say `"sidebar": false` itself.
pub const SETTINGS_ONLY: [&str; 1] = ["aniimo-outings"];

/// The most features Details lists, and the most characters of one.
const FEATURES_MAX: (usize, usize) = (12, 200);

impl Manifest {
    pub fn parse(text: &str) -> Result<Manifest, String> {
        serde_json::from_str(text.trim_start_matches('\u{feff}')).map_err(|e| format!("plugin.json: {e}"))
    }

    /// Its features as Details lists them: no empty ones, at most 12, each at most 200 characters.
    pub fn shown_features(&self) -> Vec<String> {
        self.features.iter().map(|f| f.trim()).filter(|f| !f.is_empty()).take(FEATURES_MAX.0).map(|f| f.chars().take(FEATURES_MAX.1).collect()).collect()
    }

    /// Whether the page is an .html file in its folder (shown in a frame) rather than one aLogs keeps.
    pub fn own_page(&self) -> bool {
        self.page.ends_with(".html")
    }

    /// Whether it has a sidebar entry: `sidebar` (yes when missing), never for one in SETTINGS_ONLY.
    pub fn in_sidebar(&self) -> bool {
        self.sidebar.unwrap_or(true) && !SETTINGS_ONLY.contains(&self.id.as_str())
    }

    /// Its switch: the one aLogs keeps for it, or `/plugins/<id>/enabled`.
    pub fn switch(&self) -> String {
        self.switch.clone().unwrap_or_else(|| format!("/plugins/{}/enabled", self.id))
    }

    /// The checks a plug-in of its own passes before aLogs shows or runs it (approved or not): a usable id, a version,
    /// files only inside its folder, known needs, and no page or switch that belongs to aLogs or another plug-in.
    pub fn check_outside(&self) -> Result<(), String> {
        let id = &self.id;
        if id.is_empty() || id.len() > 32 || !id.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-') {
            return Err(format!("id {id:?}: a-z, 0-9 and - only, at most 32"));
        }
        if BUILT_IN.contains(&id.as_str()) {
            return Err(format!("id {id:?} is one of aLogs' own plug-ins"));
        }
        if self.name.trim().is_empty() || self.name.chars().count() > 40 {
            return Err(format!("{id}: a name of 1 to 40 characters"));
        }
        let version = self.version.as_deref().ok_or_else(|| format!("{id}: no version"))?;
        semver::Version::parse(version).map_err(|e| format!("{id}: version {version:?} ({e})"))?;
        if let Some(min) = &self.min_alogs {
            semver::Version::parse(min).map_err(|e| format!("{id}: min_alogs {min:?} ({e})"))?;
        }
        if self.updates != Updates::Approved {
            return Err(format!("{id}: a plug-in of its own updates from the approved list (\"updates\": \"approved\")"));
        }
        if let Some(need) = self.needs.iter().find(|n| !NEEDS.contains(&n.as_str())) {
            return Err(format!("{id}: unknown need {need:?} (reader, capture or input)"));
        }
        // the meter reads the game for aLogs' own plug-ins only: nothing of it reaches a plug-in of its own yet
        if self.needs.iter().any(|n| n == "reader") {
            return Err(format!("{id}: \"reader\" isn't offered to plug-ins of their own yet (capture and input are)"));
        }
        // "page": its program runs while its page is open, so it needs a page the player can open in the sidebar
        if self.runs == Runs::Page && !self.in_sidebar() {
            return Err(format!("{id}: \"runs\": \"page\" needs a sidebar entry with its page (not \"sidebar\": false)"));
        }
        // without a switch it can only be a tool the player opens: nothing else would say when it may run
        if self.full_page && !(self.runs == Runs::Page && self.own_page() && self.default && !self.opt_in) {
            return Err(format!("{id}: \"full_page\" needs \"runs\": \"page\", an .html page and \"default\": true (it has no switch)"));
        }
        let kept = KEPT.iter().find(|(k, ..)| k == id);
        if self.own_page() {
            inside(&self.page).map_err(|e| format!("{id}: page {e}"))?;
        } else if kept.is_none_or(|(_, page, _)| *page != self.page) {
            return Err(format!("{id}: page {:?} isn't an .html file in its folder", self.page));
        }
        for (what, file) in [("settings", &self.settings), ("icon", &self.icon), ("exe", &self.exe)] {
            if let Some(file) = file {
                inside(file).map_err(|e| format!("{id}: {what} {e}"))?;
            }
        }
        if let Some(sw) = &self.switch {
            if *sw != format!("/plugins/{id}/enabled") && kept.is_none_or(|(.., s)| s != sw) {
                return Err(format!("{id}: switch {sw:?} isn't its own (/plugins/{id}/enabled)"));
            }
        }
        for kind in self.notices.keys() {
            if ["button", "record"].contains(&kind.as_str()) {
                return Err(format!("{id}: notice kind {kind:?} is aLogs' own"));
            }
        }
        Ok(())
    }
}

/// A path inside the plug-in's folder: relative, with no `..`, no drive and nothing odd.
pub fn inside(file: &str) -> Result<(), String> {
    let bad = file.is_empty()
        || file.starts_with(['/', '\\'])
        || file.contains(':')
        || file.split(['/', '\\']).any(|part| part.is_empty() || part == "..")
        || file.chars().any(|c| c.is_control());
    if bad { Err(format!("{file:?} isn't a file inside its folder")) } else { Ok(()) }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sanctum() -> Manifest {
        Manifest::parse(r#"{"id": "sanctum", "name": "Sanctum Helper", "version": "1.0.0", "icon": null, "page": "sanctum",
            "settings": null, "needs": ["capture"], "notices": {"sanctum": null}, "min_alogs": "0.1.40", "updates": "approved",
            "exe": "SanctumHelper.exe", "args": ["--hosted"], "switch": "/sanctum/enabled", "default": true}"#).unwrap()
    }

    /// `runs`: "game" when missing (as before it existed), "always" when it says so; anything else is refused.
    #[test]
    fn runs_with_the_game_unless_it_says_always() {
        assert_eq!(sanctum().runs, Runs::Game);
        let with = |runs: &str| Manifest::parse(&format!(r#"{{"id": "demo", "name": "X", "version": "0.1.0", "page": "page/index.html",
            "updates": "approved", "exe": "x.exe", "runs": {runs}}}"#));
        assert_eq!(with(r#""always""#).unwrap().runs, Runs::Always);
        assert_eq!(with(r#""game""#).unwrap().runs, Runs::Game);
        assert_eq!(with(r#""page""#).unwrap().runs, Runs::Page);
        with(r#""page""#).unwrap().check_outside().unwrap();
        let hidden = Manifest::parse(r#"{"id": "demo", "name": "X", "version": "0.1.0", "page": "page/index.html", "updates": "approved",
            "exe": "x.exe", "runs": "page", "sidebar": false}"#).unwrap();
        assert!(hidden.check_outside().unwrap_err().contains("needs a sidebar entry"));
        assert!(with(r#""sometimes""#).is_err());
    }

    /// A sidebar entry unless plugin.json says `"sidebar": false` or aLogs lists it as settings only (Aniimo Outings).
    #[test]
    fn sidebar_entry_or_settings_only() {
        assert!(sanctum().in_sidebar());
        let own = |id: &str, extra: &str| Manifest::parse(&format!(r#"{{"id": "{id}", "name": "X", "version": "0.1.0", "page": "page/index.html",
            "updates": "approved", "exe": "x.exe"{extra}}}"#)).unwrap();
        assert!(own("demo", "").in_sidebar());
        assert!(!own("demo", r#", "sidebar": false"#).in_sidebar());
        own("demo", r#", "sidebar": false"#).check_outside().unwrap();
        assert!(!own("aniimo-outings", "").in_sidebar(), "0.1.0 says nothing: aLogs keeps it out of the sidebar");
        assert!(!own("aniimo-outings", r#", "sidebar": true"#).in_sidebar());
    }

    /// The whole right side and no switch: only for a tool that runs while its page is open.
    #[test]
    fn full_page_only_for_one_the_player_opens() {
        let own = |extra: &str| Manifest::parse(&format!(r#"{{"id": "demo", "name": "X", "version": "0.1.0", "page": "page/index.html",
            "updates": "approved", "exe": "x.exe"{extra}}}"#)).unwrap();
        assert!(!own("").full_page && !sanctum().full_page);
        let full = own(r#", "runs": "page", "default": true, "full_page": true"#);
        assert!(full.full_page && full.in_sidebar());
        full.check_outside().unwrap();
        // a field this aLogs doesn't know is left aside, as this one is by the versions before it: no "min_alogs" for it
        own(r#", "a_later_field": {"x": 1}"#).check_outside().unwrap();
        for bad in [r#", "default": true, "full_page": true"#, r#", "runs": "page", "full_page": true"#,
            r#", "runs": "page", "default": true, "opt_in": true, "full_page": true"#] {
            assert!(own(bad).check_outside().unwrap_err().contains("full_page"), "{bad}");
        }
    }

    #[test]
    fn features_are_optional_and_kept_short() {
        assert!(sanctum().shown_features().is_empty(), "none given: none shown");
        let mut m = sanctum();
        m.features = vec![" Shows the map ".into(), "  ".into(), "x".repeat(300)];
        m.features.extend((0..20).map(|i| format!("feature {i}")));
        let shown = m.shown_features();
        assert_eq!((shown[0].as_str(), shown[1].len(), shown.len()), ("Shows the map", 200, 12));
        m.check_outside().unwrap();
    }

    #[test]
    fn sanctum_helper_passes() {
        let shipped = sanctum();   // as its own repository (github.com/AniiLogs/SanctumHelper) describes it
        shipped.check_outside().unwrap();
        let built_in: Value = serde_json::from_str(include_str!("../../alogs-protocol/plugins.json")).unwrap();
        let kept: Manifest = serde_json::from_value(built_in["plugins"][1].clone()).unwrap();
        assert_eq!((kept.id.as_str(), kept.updates, &kept.notices, &kept.needs, &kept.min_alogs), ("sanctum", Updates::Approved, &shipped.notices, &shipped.needs, &shipped.min_alogs),
            "aLogs' entry for it agrees with its own description");
        sanctum().check_outside().unwrap();
        assert!(!sanctum().own_page());
        assert_eq!(sanctum().switch(), "/sanctum/enabled");
    }

    #[test]
    fn what_a_plugin_may_not_do() {
        let with = |f: &dyn Fn(&mut Manifest)| {
            let mut m = sanctum();
            f(&mut m);
            m.check_outside()
        };
        assert!(with(&|m| m.id = "dps".into()).is_err(), "aLogs' own id");
        assert!(with(&|m| m.id = "Bad Id".into()).is_err());
        assert!(with(&|m| m.version = None).is_err());
        assert!(with(&|m| m.version = Some("one".into())).is_err());
        assert!(with(&|m| m.needs.push("memory".into())).is_err(), "unknown need");
        assert!(with(&|m| m.exe = Some("..\\other\\x.exe".into())).is_err(), "outside its folder");
        assert!(with(&|m| m.exe = Some("C:\\Windows\\x.exe".into())).is_err());
        assert!(with(&|m| m.switch = Some("/leaderboard/submit".into())).is_err(), "another's switch");
        assert!(with(&|m| m.updates = Updates::Alogs).is_err());
        assert!(with(&|m| { m.notices.insert("record".into(), Value::Null); }).is_err());
        // a plug-in that isn't Sanctum Helper can't take its page
        assert!(with(&|m| m.id = "other".into()).is_err());
        assert!(with(&|m| { m.id = "other".into(); m.page = "page/index.html".into(); m.switch = None; }).is_ok());
        assert_eq!(with(&|m| { m.id = "other".into(); m.page = "a.html".into(); m.switch = None; }).map(|_| ()), Ok(()));
    }

    #[test]
    fn the_built_in_list_has_the_same_shape() {
        let list: Value = serde_json::from_str(include_str!("../../alogs-protocol/plugins.json")).unwrap();
        for p in list["plugins"].as_array().unwrap() {
            let m: Manifest = serde_json::from_value(p.clone()).unwrap_or_else(|e| panic!("{}: {e}", p["id"]));
            for key in ["icon", "settings", "min_alogs", "updates"] {
                assert!(p.get(key).is_some(), "{}: no {key}", m.id);
            }
        }
    }
}
