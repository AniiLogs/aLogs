//! Changing settings.json without losing what is in it. `read_settings` answers `{}` when the file can't be read at
//! that moment, which is fine for a look and fatal for a write: the next file would hold the one new value and nothing
//! else. So whoever writes starts from here.

use serde_json::{json, Value};
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::time::Duration;

const LOOKS: usize = 10;
const BETWEEN: Duration = Duration::from_millis(50);

/// What the file holds.
enum Found {
    Settings(Value),
    /// The same text at every look, and no settings: it won't get better by waiting.
    Broken(Vec<u8>),
}

/// The settings in `text`, with or without a byte order mark (some editors write one). None: not a JSON object.
fn parse(text: &[u8]) -> Option<Value> {
    serde_json::from_slice(text.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(text)).ok().filter(Value::is_object)
}

/// Looks for up to half a second. An error: the file is there, but another program holds it or is still writing it.
fn look(path: &Path) -> Result<Found, String> {
    let (mut missing, mut first, mut last) = (0, None, Err(String::new()));
    for n in 0..LOOKS {
        if n > 0 {
            std::thread::sleep(BETWEEN);
        }
        match std::fs::read(path) {
            Ok(text) => {
                if let Some(settings) = parse(&text) {
                    return Ok(Found::Settings(settings));
                }
                missing = 0;
                first.get_or_insert_with(|| text.clone());
                last = Ok(text);
            }
            Err(e) if e.kind() == ErrorKind::NotFound => {
                // the first start; twice in a row, as a program that replaces the file may take it away for an instant
                missing += 1;
                if missing == 2 {
                    return Ok(Found::Settings(json!({})));
                }
                last = Err(e.to_string());
            }
            Err(e) => {
                missing = 0;
                last = Err(e.to_string());
            }
        }
    }
    match last {
        Ok(text) if first.as_ref() == Some(&text) => Ok(Found::Broken(text)),
        Ok(_) => Err("settings.json is being written by another program".into()),
        Err(e) => Err(format!("settings.json: {e}")),
    }
}

/// The settings as they are (`{}`: none yet, or a broken file), or an error when they can't be read now.
pub fn now(path: &Path) -> Result<Value, String> {
    look(path).map(|found| match found {
        Found::Settings(settings) => settings,
        Found::Broken(_) => json!({}),
    })
}

/// [`now`] for whoever writes the file next: a broken one is kept under another name first.
pub fn to_change(path: &Path) -> Result<Value, String> {
    match look(path)? {
        Found::Settings(settings) => Ok(settings),
        Found::Broken(text) => {
            let kept = keep(path, &text).map_err(|e| format!("settings.json: {e}"))?;
            crate::app_log(&format!("settings: settings.json was broken; kept as {}", kept.file_name().unwrap_or_default().to_string_lossy()));
            Ok(json!({}))
        }
    }
}

/// Writes `text` to settings.broken.json, or settings.broken-2.json and so on; never over another one.
fn keep(path: &Path, text: &[u8]) -> std::io::Result<PathBuf> {
    use std::io::Write;
    let mut n = 1;
    loop {
        let to = path.with_extension(if n == 1 { "broken.json".into() } else { format!("broken-{n}.json") });
        match std::fs::OpenOptions::new().write(true).create_new(true).open(&to) {
            Ok(mut file) => {
                if let Err(e) = file.write_all(text).and_then(|()| file.sync_all()) {
                    drop(file);
                    let _ = std::fs::remove_file(&to); // (only a part of it)
                    return Err(e);
                }
                return Ok(to);
            }
            // (kept already, when the write after it failed)
            Err(e) if e.kind() == ErrorKind::AlreadyExists => {
                if std::fs::read(&to).is_ok_and(|had| had == text) {
                    return Ok(to);
                }
                n += 1;
            }
            Err(e) => return Err(e),
        }
    }
}

/// Reads the file, changes the settings and writes them back. An error: nothing was changed.
pub fn change(path: &Path, with: impl FnOnce(&mut Value)) -> Result<(), String> {
    let mut settings = to_change(path)?;
    with(&mut settings);
    let text = serde_json::to_string_pretty(&settings).map_err(|e| e.to_string())?;
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, text).map_err(|e| e.to_string())?;
    // the meter may be reading settings.json at that moment (Windows then refuses the replace): try again shortly
    let mut tries = 0;
    while let Err(e) = crate::replace_settings(&tmp, path, &settings) {
        tries += 1;
        if tries >= LOOKS {
            return Err(e.to_string());
        }
        std::thread::sleep(BETWEEN);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    const WHOLE: &str = r#"{"overlay": {"show": false}, "sanctum": {"enabled": true, "keep": 7}}"#;

    fn folder(name: &str) -> (PathBuf, PathBuf) {
        let dir = std::env::temp_dir().join(format!("alogs-settings-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let file = dir.join("settings.json");
        (dir, file)
    }

    fn sanctum_off(path: &Path) -> Result<(), String> {
        change(path, |s| crate::set_at(s, "/sanctum/enabled", json!(false)))
    }

    fn read(path: &Path) -> Value {
        serde_json::from_slice(&fs::read(path).unwrap()).unwrap()
    }

    fn changed() -> Value {
        json!({ "overlay": { "show": false }, "sanctum": { "enabled": false, "keep": 7 } })
    }

    /// Nobody else may open the file while this is held, as with a backup or antivirus program.
    fn hold(path: &Path) -> fs::File {
        use std::os::windows::fs::OpenOptionsExt;
        fs::OpenOptions::new().read(true).share_mode(0).open(path).unwrap()
    }

    #[test]
    fn a_locked_file_is_left_as_it_is() {
        let (dir, file) = folder("locked");
        fs::write(&file, WHOLE).unwrap();
        let held = hold(&file);
        assert!(sanctum_off(&file).is_err() && now(&file).is_err());
        drop(held);
        assert_eq!(fs::read_to_string(&file).unwrap(), WHOLE);
        assert_eq!(fs::read_dir(&dir).unwrap().count(), 1, "nothing else was written");
        let _ = fs::remove_dir_all(dir);
    }

    /// Held only until the replace: the read fails, the write wouldn't. This is how the settings got lost.
    #[test]
    fn a_file_locked_for_a_moment_keeps_everything() {
        let (dir, file) = folder("moment");
        fs::write(&file, WHOLE).unwrap();
        let held = hold(&file);
        let free = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(120));
            drop(held);
        });
        assert_eq!(sanctum_off(&file), Ok(()));
        free.join().unwrap();
        assert_eq!(read(&file), changed());
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn a_half_written_file_is_waited_for() {
        let (dir, file) = folder("half");
        fs::write(&file, &WHOLE[..40]).unwrap();
        let rest = file.clone();
        let writer = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(120));
            fs::write(rest, WHOLE).unwrap();
        });
        assert_eq!(sanctum_off(&file), Ok(()));
        writer.join().unwrap();
        assert_eq!(read(&file), changed());
        assert!(!dir.join("settings.broken.json").exists());
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn a_broken_file_is_kept() {
        let (dir, file) = folder("broken");
        let half = &WHOLE[..40];
        fs::write(&file, half).unwrap();
        assert_eq!(now(&file), Ok(json!({})));
        assert_eq!(fs::read_to_string(&file).unwrap(), half, "a look changes nothing");
        // twice, as when the write after it failed: one copy
        assert!(to_change(&file).is_ok() && to_change(&file).is_ok());
        assert_eq!(sanctum_off(&file), Ok(()));
        assert_eq!(read(&file), json!({ "sanctum": { "enabled": false } }));
        assert_eq!(fs::read_to_string(dir.join("settings.broken.json")).unwrap(), half);
        assert!(!dir.join("settings.broken-2.json").exists());
        // another one later never replaces the first; an empty file or a list is no settings file either
        for (n, text) in [(2, ""), (3, "[1]")] {
            fs::write(&file, text).unwrap();
            assert_eq!(sanctum_off(&file), Ok(()));
            assert_eq!(fs::read_to_string(dir.join(format!("settings.broken-{n}.json"))).unwrap(), text);
        }
        assert_eq!(fs::read_to_string(dir.join("settings.broken.json")).unwrap(), half);
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn a_byte_order_mark_is_no_fault() {
        let (dir, file) = folder("bom");
        fs::write(&file, format!("\u{feff}{WHOLE}")).unwrap();
        assert_eq!(crate::read_json(&file), serde_json::from_str::<Value>(WHOLE).unwrap());
        assert_eq!(sanctum_off(&file), Ok(()));
        assert_eq!(read(&file), changed());
        assert!(!dir.join("settings.broken.json").exists());
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn no_file_and_an_empty_object_are_a_first_start() {
        let (dir, file) = folder("first");
        for text in [None, Some("{}")] {
            let _ = fs::remove_file(&file);
            if let Some(text) = text {
                fs::write(&file, text).unwrap();
            }
            assert_eq!(now(&file), Ok(json!({})));
            assert_eq!(sanctum_off(&file), Ok(()));
            assert_eq!(read(&file), json!({ "sanctum": { "enabled": false } }));
        }
        assert_eq!(fs::read_dir(&dir).unwrap().count(), 1);
        let _ = fs::remove_dir_all(dir);
    }
}
