//! The Run History page (docs/run-history.md): the player's own local record of attempts and clears, which the meter
//! writes and this page shows, deletes from and exports. All of it stays on this PC: nothing here goes anywhere, and
//! no other part of the app reads the record (alogs-meter's tests/history_apart.rs holds that).

use alogs_history::stats::{self, Filter};
use alogs_history::{Choice, State, Store, KINDS};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use tauri::{AppHandle, Manager};

fn store() -> Store {
    Store::new(&crate::data_dir())
}

fn now() -> f64 {
    crate::plugin_host::now_ms() as f64 / 1000.0
}

/// `history` in settings.json, as the meter reads it.
fn choice(settings: &Value) -> Choice {
    let h = &settings["history"];
    Choice {
        on: h["enabled"].as_bool().unwrap_or(true),
        off: h["off"].as_array().into_iter().flatten().filter_map(|k| k.as_str().map(str::to_string)).collect(),
    }
}

fn show_earlier(settings: &Value) -> bool {
    settings["history"]["show_earlier"].as_bool().unwrap_or(true)
}

/// Changes whenever a character's file does.
fn stamp(store: &Store, uid: &str) -> String {
    let meta = store.path(uid).and_then(|p| std::fs::metadata(p).ok());
    let changed = meta.as_ref().and_then(|m| m.modified().ok()).and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok());
    format!("{uid} {} {}", meta.map_or(0, |m| m.len()), changed.map_or(0, |d| d.as_millis()))
}

/// The characters with a record and the one being played, and the one to show: the one asked for, else the one being
/// played, else the one recorded last.
fn whose(store: &Store, asked: Option<&str>, playing: Option<String>) -> (Vec<String>, Option<String>) {
    let mut uids = store.characters();
    if let Some(p) = playing.clone().filter(|p| store.path(p).is_some() && !uids.contains(p)) {
        uids.push(p);
    }
    let last = |u: &&String| store.path(u).and_then(|p| std::fs::metadata(p).ok()?.modified().ok());
    let uid = asked.filter(|a| uids.iter().any(|u| u == a)).map(str::to_string).or(playing.filter(|p| uids.contains(p))).or_else(|| uids.iter().max_by_key(last).cloned());
    (uids, uid)
}

fn page_of(store: &Store, settings: &Value, asked: Option<&str>, playing: Option<String>, filter: &Filter) -> Result<Value, String> {
    let choice = choice(settings);
    let (uids, uid) = whose(store, asked, playing);
    // the stamp from before the read: a line written meanwhile shows with the next look
    let stamp = uid.as_deref().map_or(String::new(), |u| stamp(store, u));
    let loaded = uid.as_deref().map(|u| store.load(u)).transpose().map_err(|e| e.to_string())?.unwrap_or_default();
    let of_kind = |id: &str| loaded.runs.iter().filter(|r| r.kind == id).count();
    let kinds: Vec<Value> = KINDS
        .iter()
        .filter(|k| k.state != State::Hidden)
        .map(|k| json!({ "id": k.id, "name": k.name, "read": k.state == State::Recorded, "on": choice.shows(k.id), "runs": of_kind(k.id) }))
        .collect();
    let (runs, earlier) = (loaded.runs.len(), loaded.runs.iter().filter(|r| r.earlier).count());
    let mut page = json!(stats::page(stats::shown(loaded.runs, &choice, show_earlier(settings)), filter));
    for row in page["rows"].as_array_mut().into_iter().flatten() {
        // the small copy kept with the run; the pictures in logs/ come and go
        let small = uid.as_deref().and_then(|u| store.picture(u, row["id"].as_str()?));
        row["picture"] = json!(small);
        row.as_object_mut().expect("a run").remove("battle_picture");
    }
    let space = uid.as_deref().map_or((0, 0), |u| store.space(u));
    Ok(json!({
        "on": choice.on, "show_earlier": show_earlier(settings), "kinds": kinds, "uid": uid, "stamp": stamp,
        "characters": uids, "runs": runs, "earlier_runs": earlier, "newer": loaded.newer,
        "space": space.0 + space.1, "page": page,
    }))
}

/// Everything the page shows. Read fresh each time: the file is the meter's.
#[tauri::command(async)]
pub fn history_view(app: AppHandle, uid: Option<String>, filter: Filter) -> Result<Value, String> {
    let store = store();
    let pictures = store.dir().join("pictures");
    if pictures.is_dir() {
        let _ = app.asset_protocol_scope().allow_directory(&pictures, true); // the page may show the small pictures
    }
    let mut v = page_of(&store, &crate::read_settings(), uid.as_deref(), crate::accounts::playing(), &filter)?;
    let named: Vec<Value> = v["characters"].as_array().into_iter().flatten().filter_map(Value::as_str).map(|u| json!({ "uid": u, "name": crate::accounts::name_of(u) })).collect();
    v["characters"] = json!(named);
    Ok(v)
}

/// A cheap look at whether the open page is still right: the character it would show, and its file.
#[tauri::command(async)]
pub fn history_stamp(uid: Option<String>) -> String {
    let store = store();
    whose(&store, uid.as_deref(), crate::accounts::playing()).1.map_or(String::new(), |u| stamp(&store, &u))
}

/// The page's switches: a kind's, `earlier` for the earlier runs, or all of it without a name.
#[tauri::command(async)]
pub fn history_switch(what: Option<String>, on: bool) {
    match what.as_deref() {
        None => crate::write_setting("/history/enabled", json!(on)),
        Some("earlier") => crate::write_setting("/history/show_earlier", json!(on)),
        Some(id) if alogs_history::kind(id).is_some() => {
            let mut off = choice(&crate::read_settings()).off;
            off.retain(|k| k != id);
            if !on {
                off.push(id.to_string());
            }
            crate::write_setting("/history/off", json!(off));
        }
        Some(_) => {}
    }
}

/// Deletes one run and its picture, for good.
#[tauri::command(async)]
pub fn history_delete(uid: String, id: String) -> Result<(), String> {
    store().delete(&uid, &[id]).map_err(|e| e.to_string())
}

fn delete_all(store: &Store, uid: Option<&str>, now: f64) -> std::io::Result<()> {
    let uids = uid.map_or_else(|| store.characters(), |u| vec![u.to_string()]);
    uids.iter().try_for_each(|u| store.delete_all(u, now))
}

/// Deletes every run of a character, or with none given of all of them, for good.
#[tauri::command(async)]
pub fn history_delete_all(uid: Option<String>) -> Result<(), String> {
    delete_all(&store(), uid.as_deref(), now()).map_err(|e| e.to_string())
}

fn local(at: f64) -> String {
    chrono::DateTime::from_timestamp(at as i64, 0).map_or(String::new(), |t| t.with_timezone(&chrono::Local).format("%Y-%m-%d %H:%M:%S").to_string())
}

/// The runs the page has (whatever its filters) as a table, with the mark that tells Excel the text is UTF-8.
fn table(store: &Store, settings: &Value, uid: &str) -> std::io::Result<(usize, String)> {
    let runs = stats::shown(store.load(uid)?.runs, &choice(settings), show_earlier(settings));
    Ok((runs.len(), format!("\u{feff}{}", stats::csv(&runs, local))))
}

/// Asks where to, then writes the table there. None: the player closed the question.
#[tauri::command(async)]
pub fn history_export(uid: String) -> Result<Option<Value>, String> {
    let (runs, text) = table(&store(), &crate::read_settings(), &uid).map_err(|e| e.to_string())?;
    let name = format!("{} {}.csv", alogs_i18n::t("history.export.file"), &local(now())[..10]);
    let Some(path) = ask_where(&name) else { return Ok(None) };
    std::fs::write(&path, text).map_err(|e| e.to_string())?;
    Ok(Some(json!({ "runs": runs, "file": path.file_name().map(|n| n.to_string_lossy().into_owned()) })))
}

fn ask_where(name: &str) -> Option<PathBuf> {
    use windows::core::{PCWSTR, PWSTR};
    use windows::Win32::UI::Controls::Dialogs::{GetSaveFileNameW, OFN_HIDEREADONLY, OFN_NOCHANGEDIR, OFN_OVERWRITEPROMPT, OFN_PATHMUSTEXIST, OPENFILENAMEW};
    let wide = |t: &str| t.encode_utf16().chain([0]).collect::<Vec<u16>>();
    let (filter, title, ext) = (wide("CSV\0*.csv\0"), wide(&alogs_i18n::t("history.export")), wide("csv"));
    let mut file = wide(&name.replace(|c: char| "<>:\"/\\|?*".contains(c), "-"));
    file.resize(1024, 0);
    let mut ofn = OPENFILENAMEW {
        lStructSize: std::mem::size_of::<OPENFILENAMEW>() as u32,
        lpstrFilter: PCWSTR(filter.as_ptr()),
        lpstrFile: PWSTR(file.as_mut_ptr()),
        nMaxFile: file.len() as u32,
        lpstrTitle: PCWSTR(title.as_ptr()),
        lpstrDefExt: PCWSTR(ext.as_ptr()),
        Flags: OFN_OVERWRITEPROMPT | OFN_PATHMUSTEXIST | OFN_HIDEREADONLY | OFN_NOCHANGEDIR,
        ..Default::default()
    };
    if !unsafe { GetSaveFileNameW(&mut ofn) }.as_bool() {
        return None;
    }
    let len = file.iter().position(|&c| c == 0).unwrap_or(file.len());
    Some(PathBuf::from(String::from_utf16_lossy(&file[..len])))
}

#[tauri::command(async)]
pub fn history_open_folder() -> Result<(), String> {
    open(store().dir()).map_err(|e| e.to_string())
}

fn open(dir: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(dir)?; // empty until the first run: open it anyway
    std::process::Command::new("explorer").arg(dir).spawn().map(|_| ())
}

#[cfg(test)]
mod tests {
    use super::*;
    use alogs_history::{Outcome, Run, INTERLINK, SIM};

    fn dir(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("alogs-history-page-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    fn run(id: &str, kind: &str, at: f64, won: bool) -> Run {
        let mut r = Run::new(id.into(), kind, at);
        r.boss.name = Some(if kind == SIM { "A Training" } else { "A Boss" }.into());
        r.time_s = Some(at);
        r.end(at + 100.0, if won { Outcome::Cleared } else { Outcome::NotCleared }, None);
        r
    }

    fn filled(name: &str) -> (PathBuf, Store) {
        let d = dir(name);
        let s = Store::new(&d);
        s.put_all("100", &[run("i1", INTERLINK, 100.0, true), run("i2", INTERLINK, 90.0, false), run("s3", SIM, 300.0, true)]).unwrap();
        s.put_all("200", &[run("i9", INTERLINK, 900.0, true)]).unwrap();
        (d, s)
    }

    #[test]
    fn the_page_shows_the_character_asked_for_or_the_one_playing() {
        let (d, s) = filled("whose");
        let page = |asked: Option<&str>, playing: Option<&str>| page_of(&s, &json!({}), asked, playing.map(str::to_string), &Filter::default()).unwrap();
        assert_eq!(page(Some("200"), Some("100"))["uid"], "200");
        assert_eq!(page(None, Some("100"))["uid"], "100");
        assert_eq!(page(Some("999"), Some("100"))["uid"], "100", "one without a record is never shown");
        // playing for the first time: an empty page of its own, not somebody else's runs
        let first = page(None, Some("300"));
        assert_eq!((first["uid"].as_str(), first["runs"].as_u64()), (Some("300"), Some(0)));
        assert_eq!(page_of(&Store::new(&d.join("none")), &json!({}), None, None, &Filter::default()).unwrap()["uid"], Value::Null);
        let _ = std::fs::remove_dir_all(d);
    }

    #[test]
    fn a_kind_switched_off_leaves_the_page_and_the_table_but_not_the_file() {
        let (d, s) = filled("off");
        let off = json!({ "history": { "enabled": true, "off": [SIM] } });
        let v = page_of(&s, &off, Some("100"), None, &Filter::default()).unwrap();
        assert_eq!(v["page"]["rows"].as_array().unwrap().len(), 2);
        assert_eq!(v["runs"], 3);
        let sim = v["kinds"].as_array().unwrap().iter().find(|k| k["id"] == SIM).unwrap();
        assert_eq!((sim["on"].as_bool(), sim["runs"].as_u64()), (Some(false), Some(1)));
        assert_eq!(table(&s, &off, "100").unwrap().0, 2);
        let (n, text) = table(&s, &json!({}), "100").unwrap();
        assert_eq!((n, text.lines().count()), (3, 4));
        assert!(text.starts_with('\u{feff}'));
        let _ = std::fs::remove_dir_all(d);
    }

    #[test]
    fn deleting_one_character_leaves_the_other() {
        let (d, s) = filled("wipe");
        let left = |u: &str| s.load(u).unwrap().runs.len();
        delete_all(&s, Some("100"), 1000.0).unwrap();
        assert_eq!((left("100"), left("200")), (0, 1));
        delete_all(&s, None, 1000.0).unwrap();
        assert_eq!(left("200"), 0);
        let _ = std::fs::remove_dir_all(d);
    }

    #[test]
    fn the_stamp_changes_with_the_file() {
        let (d, s) = filled("stamp");
        let before = stamp(&s, "100");
        assert_eq!(before, stamp(&s, "100"));
        s.put("100", &run("i4", INTERLINK, 400.0, true)).unwrap();
        assert_ne!(before, stamp(&s, "100"));
        let _ = std::fs::remove_dir_all(d);
    }
}
