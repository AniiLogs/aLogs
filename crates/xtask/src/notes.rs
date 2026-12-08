//! `cargo xtask notes`: writes the About page's patch notes from app/CHANGELOG.md (the newest five versions) into
//! the app's crates/alogs-app/ui/patch-notes.js. Runs before every build (build_app.rs's prepare), so the notes in
//! the app always match the ones on the GitHub Release. app/patch-notes.mjs until Dec 2026; the file it
//! writes is the same, byte for byte, but for the first line's name of what wrote it.

use std::sync::LazyLock;

use regex::Regex;
use serde::Serialize;

use crate::paths::Paths;
use crate::{js, Result};

/// How many versions the About page shows.
const KEEP: usize = 5;

#[derive(Serialize, Debug, PartialEq)]
pub struct Version {
    pub version: String,
    /// the paragraphs before the first heading, as one line
    pub intro: String,
    pub sections: Vec<Section>,
}

#[derive(Serialize, Debug, PartialEq)]
pub struct Section {
    pub heading: String,
    pub items: Vec<String>,
}

/// Every version in the changelog, newest first as written: "## 0.1.39", then "### New" headings with "- " items
/// (an item's wrapped lines, indented, are joined to it).
pub fn parse(changelog: &str) -> Vec<Version> {
    static VERSION: LazyLock<Regex> = LazyLock::new(|| Regex::new(&format!(r"^## ([0-9]+\.[0-9]+\.[0-9]+)[{}]*$", js::SPACE_CLASS)).unwrap());
    let text = changelog.replace("\r\n", "\n");
    let mut versions: Vec<(Version, Vec<String>)> = Vec::new(); // each with its intro's lines
    let mut in_section = false; // a "### " heading of the current version has been seen
    for line in text.split('\n') {
        if let Some(found) = VERSION.captures(line) {
            versions.push((Version { version: found[1].to_string(), intro: String::new(), sections: Vec::new() }, Vec::new()));
            in_section = false;
            continue;
        }
        // (before the first version: the file's own heading and how-to)
        let Some((current, intro)) = versions.last_mut() else { continue };
        // (JavaScript's `^### (.+)$`: something after the space, and no stray line break inside the line)
        if let Some(heading) = line.strip_prefix("### ").filter(|rest| !rest.is_empty() && !rest.contains(['\r', '\u{2028}', '\u{2029}'])) {
            current.sections.push(Section { heading: js::trim(heading).to_string(), items: Vec::new() });
            in_section = true;
            continue;
        }
        let section = if in_section { current.sections.last_mut() } else { None };
        if let Some(item) = line.strip_prefix("- ") {
            if let Some(section) = section {
                section.items.push(js::trim(item).to_string());
            }
            continue;
        }
        if js::trim(line).is_empty() {
            continue;
        }
        // a wrapped continuation of the last item, or an intro paragraph before the first heading
        match section {
            Some(section) => {
                if let Some(last) = section.items.last_mut().filter(|_| line.starts_with(js::is_space)) {
                    last.push(' ');
                    last.push_str(js::trim(line));
                }
            }
            None => intro.push(js::trim(line).to_string()),
        }
    }
    versions.into_iter().map(|(mut version, intro)| { version.intro = intro.join(" "); version }).collect()
}

/// patch-notes.js for a changelog: the newest KEEP versions.
pub fn patch_notes_js(changelog: &str) -> (String, Vec<String>) {
    let mut notes = parse(changelog);
    notes.truncate(KEEP);
    let js = format!(
        "// Generated from CHANGELOG.md by `cargo xtask notes` - edit the changelog, not this file.\nwindow.PATCH_NOTES = {};\n",
        js::stringify_indent_1(&notes));
    (js, notes.into_iter().map(|v| v.version).collect())
}

/// Whether a translated version says the same things as the English: as many headings, items under each, and an
/// intro or none (a translation behind the English, missing a new item, isn't used: that version shows in English).
fn matches(english: &Version, translated: &Version) -> bool {
    english.sections.len() == translated.sections.len()
        && english.sections.iter().zip(&translated.sections).all(|(a, b)| a.items.len() == b.items.len())
        && english.intro.is_empty() == translated.intro.is_empty()
}

pub type Translated = std::collections::BTreeMap<String, Vec<Version>>;

/// The translated patch notes (docs/languages.md): `app/changelog/<language>.md`, the same `## x.y.z` sections as
/// CHANGELOG.md in that language. For each language, the versions of the newest KEEP that are translated and say the
/// same things as the English; the app shows the English for the rest. Also what was left out, and why.
pub fn translated(changelog: &str, translations: &[(String, String)]) -> (Translated, Vec<String>) {
    let mut english = parse(changelog);
    english.truncate(KEEP);
    let mut out = Translated::new();
    let mut notes = Vec::new();
    for (lang, text) in translations {
        let mut kept = Vec::new();
        for version in parse(text) {
            match english.iter().find(|e| e.version == version.version) {
                Some(e) if matches(e, &version) => kept.push(version),
                Some(_) => notes.push(format!("{lang} {}: not the same headings and items as the English (shown in English)", version.version)),
                None => {}
            }
        }
        for e in &english {
            if !kept.iter().any(|v| v.version == e.version) && !notes.iter().any(|n| n.starts_with(&format!("{lang} {}:", e.version))) {
                notes.push(format!("{lang} {}: not translated (shown in English)", e.version));
            }
        }
        out.insert(lang.clone(), kept);
    }
    (out, notes)
}

/// Every `app/changelog/<language>.md`, by language code (the file's name).
pub fn read_translations(paths: &Paths) -> Result<Vec<(String, String)>> {
    let mut out = Vec::new();
    if let Ok(entries) = std::fs::read_dir(paths.app_dir().join("changelog")) {
        for path in entries.filter_map(std::result::Result::ok).map(|e| e.path()) {
            if path.extension().is_some_and(|x| x == "md") {
                let lang = path.file_stem().unwrap().to_string_lossy().into_owned();
                out.push((lang, crate::read(&path)?));
            }
        }
    }
    out.sort();
    Ok(out)
}

/// What patch-notes.js gets for the translations: `window.PATCH_NOTES_I18N = { "<language>": [versions] }`.
pub fn translated_js(translated: &Translated) -> String {
    format!("// The same notes in aLogs' other languages (app/changelog/<language>.md), where translated.\nwindow.PATCH_NOTES_I18N = {};\n",
        js::stringify_indent_1(translated))
}

pub fn run(paths: &Paths) -> Result<()> {
    let changelog = crate::read(&paths.app_dir().join("CHANGELOG.md"))?;
    let (mut js, versions) = patch_notes_js(&changelog);
    let (translated, notes) = translated(&changelog, &read_translations(paths)?);
    js.push_str(&translated_js(&translated));
    crate::write(&paths.krate().join("ui").join("patch-notes.js"), &js)?;
    println!("patch notes: {}", versions.join(", "));
    for note in notes {
        println!("  translation: {note}");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The changelog as it is gives patch notes the About page can show: five versions, each with something to say,
    /// in a file that is one valid assignment. (Whether the committed patch-notes.js is up to date isn't checked: a
    /// pull request may change the changelog alone, and every build writes the notes again. When this command
    /// replaced patch-notes.mjs, on 7 Dec 2026, both wrote the same file from the same changelog, but for line 1.)
    #[test]
    fn the_changelog_gives_patch_notes() {
        let paths = Paths::here();
        let changelog = crate::read(&paths.app_dir().join("CHANGELOG.md")).unwrap();
        let (js, versions) = patch_notes_js(&changelog);
        assert_eq!(versions.len(), KEEP);
        let json = js.split_once("\nwindow.PATCH_NOTES = ").and_then(|(_, rest)| rest.strip_suffix(";\n")).expect("one assignment");
        let notes: Vec<serde_json::Value> = serde_json::from_str(json).expect("JSON");
        for (note, version) in notes.iter().zip(&versions) {
            assert_eq!(note["version"], version.as_str());
            let items: usize = note["sections"].as_array().unwrap().iter().map(|s| s["items"].as_array().unwrap().len()).sum();
            assert!(items > 0 || !note["intro"].as_str().unwrap().is_empty(), "{version} has no notes");
        }
        let committed = crate::read(&paths.krate().join("ui").join("patch-notes.js")).unwrap().replace("\r\n", "\n");
        if js != committed {
            println!("note: crates/alogs-app/ui/patch-notes.js is behind app/CHANGELOG.md (the next build, or `cargo xtask notes`, writes it again)");
        }
    }

    #[test]
    fn parses_as_the_node_script_did() {
        let text = "# aLogs\r\n\r\nHow to write these.\r\n- not an item of any version\r\n\r\n## 0.2.0  \r\nAn intro\r\n  over two lines.\r\n\r\n\
            - an item before any heading is dropped\r\n### New \r\n- **One:** first\r\n  wrapped line\r\n\twrapped again\r\nnot indented: dropped\r\n- two  \r\n\r\n\
            ### Fixed\r\nnothing under a heading without an item is kept\r\n  not even indented\r\n- three\r\n## 0.1.9\r\n### Improved\r\n- four\r\n## not a version\r\n- five\r\n";
        let got = parse(text);
        let want = vec![
            Version { version: "0.2.0".into(), intro: "An intro over two lines.".into(), sections: vec![
                Section { heading: "New".into(), items: vec!["**One:** first wrapped line wrapped again".into(), "two".into()] },
                Section { heading: "Fixed".into(), items: vec!["three".into()] },
            ] },
            Version { version: "0.1.9".into(), intro: String::new(), sections: vec![Section { heading: "Improved".into(), items: vec!["four".into(), "five".into()] }] },
        ];
        assert_eq!(got, want);
        let (js, versions) = patch_notes_js(text);
        assert_eq!(versions, ["0.2.0", "0.1.9"]);
        assert!(js.starts_with("// Generated from CHANGELOG.md by `cargo xtask notes` - edit the changelog, not this file.\nwindow.PATCH_NOTES = [\n {\n  \"version\": \"0.2.0\",\n  \"intro\": \"An intro over two lines.\",\n  \"sections\": [\n   {\n    \"heading\": \"New\",\n"), "{js}");
        assert!(js.ends_with("\n];\n"), "{js}");
    }

    /// A translated version is used only while it says as much as the English; the rest show in English.
    #[test]
    fn translations_used_while_they_match() {
        let en = "## 1.0.2\n### New\n- a\n- b\n### Fixed\n- c\n## 1.0.1\n### Fixed\n- d\n## 1.0.0\n### New\n- e\n";
        let de = "## 1.0.2\n### Neu\n- A\n- B\n### Behoben\n- C\n## 1.0.1\n### Behoben\n- D\n- zu viel\n## 0.9.0\n### Neu\n- alt\n";
        let (got, notes) = translated(en, &[("de-DE".into(), de.into())]);
        assert_eq!(got["de-DE"].iter().map(|v| v.version.as_str()).collect::<Vec<_>>(), ["1.0.2"]);
        assert_eq!(got["de-DE"][0].sections[0].heading, "Neu");
        assert_eq!(notes, ["de-DE 1.0.1: not the same headings and items as the English (shown in English)", "de-DE 1.0.0: not translated (shown in English)"]);
        assert!(translated_js(&got).contains("window.PATCH_NOTES_I18N = {\n \"de-DE\": [\n"));
    }

    /// The translations in app/changelog parse, and the versions they translate say as much as the English (a
    /// version only behind the English is left out by `cargo xtask notes` and listed here, not failed).
    #[test]
    fn the_translated_changelogs_parse() {
        let paths = Paths::here();
        let changelog = crate::read(&paths.app_dir().join("CHANGELOG.md")).unwrap();
        let translations = read_translations(&paths).unwrap();
        let (got, notes) = translated(&changelog, &translations);
        for (lang, text) in &translations {
            assert!(!parse(text).is_empty(), "app/changelog/{lang}.md has no ## x.y.z section");
            assert!(!got[lang].is_empty() || notes.iter().any(|n| n.starts_with(lang.as_str())), "{lang}");
        }
        for note in notes.iter().filter(|n| n.contains("not the same")) {
            println!("note: {note}");
        }
    }

    #[test]
    fn only_the_newest_five() {
        let text: String = (0..8).map(|n| format!("## 1.0.{}\n### New\n- item {n}\n", 9 - n)).collect();
        assert_eq!(patch_notes_js(&text).1, ["1.0.9", "1.0.8", "1.0.7", "1.0.6", "1.0.5"]);
        assert_eq!(patch_notes_js("no versions").0, "// Generated from CHANGELOG.md by `cargo xtask notes` - edit the changelog, not this file.\nwindow.PATCH_NOTES = [];\n");
    }
}
