//! General Settings › Account › "Read the game's saved data on this PC" (13 Dec 2026, the owner's word).
//!
//! The game keeps Unity PlayerPrefs in HKCU\Software\Aniimo\Aniimo. Per-account values are named
//! "<uid><Key>_h<hash>". While the switch is on and the game runs (the game_gate helpers phase: with the game, and
//! through the minute after it), every READ_MS this reads the values whose names start with this session's UID
//! (from Player.log, as the meter takes it; never a remembered one) and writes them to
//! %LOCALAPPDATA%\aLogs\meter\game-saved.json, whole and only when they changed:
//!
//! `{"time": <ms>, "values": {"CampCarDispatchRewardItemIds_100123": 9, ...}}`
//!
//! Names lose the UID in front and the "_h<hash>" at the end; no UID is anywhere in the file. Every other value
//! (other accounts, the values named by other players' UIDs, the game's own settings) is skipped. The file is deleted
//! when the switch goes off or the game has gone. aLogs sends none of it: plug-ins read the file (docs/plugins.md).

use serde_json::{json, Map, Value};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// The switch's default while the player hasn't touched it. The one place it is set: the page shows what
/// [`fill_default`] puts in the settings it gets. On (the owner's call, 14 Dec 2026: "On by default").
pub const READ_BY_DEFAULT: bool = true;
/// The setting, and its path in `user_set` once the player changed it.
const SETTING: &str = "game_saved.read";
/// How often the values are read (one enumeration of the game's key).
const READ_MS: u64 = 2_000;
/// The game's PlayerPrefs key under HKCU.
const KEY: &str = r"Software\Aniimo\Aniimo";
pub const FILE: &str = "game-saved.json";

/// Whether the switch is on: the player's own choice, else [`READ_BY_DEFAULT`] (so a later default reaches everyone
/// who never chose).
pub fn wanted(settings: &Value) -> bool {
    let chosen = settings.get("user_set").and_then(Value::as_array).is_some_and(|l| l.iter().any(|v| v.as_str() == Some(SETTING)));
    let stored = settings.pointer("/game_saved/read").and_then(Value::as_bool);
    match (chosen, stored) {
        (true, Some(on)) => on,
        _ => READ_BY_DEFAULT,
    }
}

/// The settings as the page gets them: the switch shows what [`wanted`] decides.
pub fn fill_default(settings: &mut Value) {
    let on = wanted(settings);
    if let Some(o) = settings.as_object_mut() {
        let group = o.entry("game_saved").or_insert_with(|| json!({}));
        if !group.is_object() {
            *group = json!({});
        }
        group["read"] = json!(on);
    }
}

/// One value as the registry holds it.
#[derive(Debug, Clone, PartialEq)]
pub enum Raw {
    Dword(u32),
    Qword(u64),
    Binary(Vec<u8>),
}

/// A value's name without `uid` in front and "_h<digits>" at the end, or None when it isn't this account's: the name
/// must start with the UID followed by something other than a digit (so UID 123 never takes 1234's values).
pub fn own_name<'a>(name: &'a str, uid: &str) -> Option<&'a str> {
    if uid.is_empty() {
        return None;
    }
    let rest = name.strip_prefix(uid)?;
    if rest.is_empty() || rest.starts_with(|c: char| c.is_ascii_digit()) {
        return None;
    }
    match rest.rfind("_h") {
        Some(at) if at > 0 && rest.len() > at + 2 && rest[at + 2..].bytes().all(|b| b.is_ascii_digit()) => Some(&rest[..at]),
        _ => Some(rest),
    }
}

/// A value for the file: DWORD and QWORD (Unity's floats, f64 bits) numbers, binary a string (UTF-8, its trailing
/// NUL dropped). None for what can't be shown (a QWORD that isn't a finite number).
pub fn to_json(raw: &Raw) -> Option<Value> {
    match raw {
        Raw::Dword(v) => Some(json!(*v as i32)),
        Raw::Qword(bits) => {
            let f = f64::from_bits(*bits);
            serde_json::Number::from_f64(f).map(Value::Number)
        }
        Raw::Binary(bytes) => {
            let end = bytes.iter().rposition(|&b| b != 0).map_or(0, |i| i + 1);
            Some(Value::String(String::from_utf8_lossy(&bytes[..end]).into_owned()))
        }
    }
}

/// This account's values, by their short names (sorted).
pub fn values(all: &[(String, Raw)], uid: &str) -> BTreeMap<String, Value> {
    all.iter()
        .filter_map(|(name, raw)| Some((own_name(name, uid)?.to_string(), to_json(raw)?)))
        .collect()
}

/// The game's own settings, for a log report (`game/settings.txt`, main.rs `collect_logs`): graphics, screen, audio,
/// controls, language and server, so a report about lag, capture or a slow Sanctum map shows how the game is set up
/// (owner, 15 Dec 2026). Only values that belong to no account: the settings profile's (the prefix of its language
/// value, "CBT2_"), Unity's "Screenmanager ..." and a few plain ones. A name holding a run of 6+ digits (a UID: one
/// profile value is named by the player's UID) is left out, and so is everything else (every per-account value, the
/// game's analytics flags). One "name = value" line each, sorted, "_h<hash>" dropped; first the Baked Global
/// Illumination setting as the game uses it (alogs_i18n::game_baked_gi). Empty when the game never ran here.
pub fn settings_report(all: &[(String, Raw)], baked_gi: Option<bool>) -> String {
    const PLAIN: [&str; 12] = ["serverName", "serverId", "pcResolution", "pcScreenMode", "VideoQuality", "VideoQualityRecommend",
        "Antialiasing", "xgiConfigRecipeInt", "UnityGraphicsQuality", "UnitySelectMonitor", "ClientPetCountLimit", "ClientPlayerCountLimit"];
    let bare = |name: &str| -> String {
        match name.rfind("_h") {
            Some(at) if name.len() > at + 2 && name[at + 2..].bytes().all(|b| b.is_ascii_digit()) => name[..at].to_string(),
            _ => name.to_string(),
        }
    };
    let profile = all.iter().map(|(n, _)| bare(n)).find_map(|n| {
        let at = n.find("_language")?;
        (at > 0 && n.len() == at + "_language".len()).then(|| n[..=at].to_string())
    });
    let has_uid = |name: &str| name.as_bytes().split(|b| !b.is_ascii_digit()).any(|run| run.len() >= 6);
    if all.is_empty() {
        return String::new();
    }
    let mut lines: Vec<String> = all.iter()
        .filter_map(|(name, raw)| {
            let name = bare(name);
            let kept = profile.as_deref().is_some_and(|p| name.starts_with(p)) || name.starts_with("Screenmanager ") || PLAIN.contains(&name.as_str());
            if !kept || has_uid(&name) {
                return None;
            }
            let value = match to_json(raw)? { Value::String(s) => s, v => v.to_string() };
            Some(format!("{name} = {value}"))
        })
        .collect();
    lines.sort();
    let gi = match baked_gi { Some(true) => "on", Some(false) => "off", None => "unknown" };
    format!("Baked Global Illumination (for the graphics quality in use): {gi}\n\n{}\n", lines.join("\n"))
}

/// [`settings_report`] for this PC's game, or None when the game's key isn't there.
pub fn settings_report_here() -> Option<String> {
    let all = read_registry()?;
    let text = settings_report(&all, alogs_i18n::game_baked_gi());
    (!text.is_empty()).then_some(text)
}

/// The file's text for these values.
pub fn file_text(values: &BTreeMap<String, Value>, time_ms: u64) -> String {
    let map: Map<String, Value> = values.iter().map(|(k, v)| (k.clone(), v.clone())).collect();
    json!({ "time": time_ms, "values": map }).to_string()
}

/// Writes `text` to `path` whole: a .tmp first, then put in its place.
pub fn write_whole(path: &Path, text: &str) -> std::io::Result<()> {
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, text)?;
    std::fs::rename(&tmp, path)
}

/// Follows Player.log for this session's UID: back from its end once, then only what the game added; a log that got
/// shorter (the game started again) is read afresh.
#[derive(Default)]
pub struct UidFollower {
    path: Option<PathBuf>,
    read_to: u64,
    carry: Vec<u8>,
    uid: Option<String>,
}

impl UidFollower {
    pub fn uid(&mut self, path: &Path) -> Option<String> {
        use std::io::{Read, Seek, SeekFrom};
        let size = std::fs::metadata(path).ok()?.len();
        if self.path.as_deref() != Some(path) || size < self.read_to {
            *self = UidFollower { path: Some(path.to_path_buf()), ..Default::default() };
            self.uid = alogs_gamelog::last_uid(path);
            // a line the game is still writing (not taken above) is read whole next time
            let mut f = std::fs::File::open(path).ok()?;
            let from = size.saturating_sub(64 << 10);
            f.seek(SeekFrom::Start(from)).ok()?;
            let mut end = Vec::new();
            f.take(size - from).read_to_end(&mut end).ok()?;
            self.read_to = end.iter().rposition(|&b| b == b'\n').map_or(size, |i| from + i as u64 + 1);
            return self.uid.clone();
        }
        if size > self.read_to {
            let mut f = std::fs::File::open(path).ok()?;
            f.seek(SeekFrom::Start(self.read_to)).ok()?;
            let mut added = std::mem::take(&mut self.carry);
            f.take(size - self.read_to).read_to_end(&mut added).ok()?;
            self.read_to = size;
            // a line cut at the end waits for the rest
            let whole = added.iter().rposition(|&b| b == b'\n').map_or(0, |i| i + 1);
            self.carry = added.split_off(whole);
            if self.carry.len() > 1 << 20 {
                self.carry.clear();
            }
            if let Some(uid) = alogs_gamelog::last_uid_in(&added) {
                self.uid = Some(uid);
            }
        }
        self.uid.clone()
    }
}

/// Every value under the game's key (None when there is no key: the game never ran on this PC).
#[cfg(windows)]
fn read_registry() -> Option<Vec<(String, Raw)>> {
    use windows_sys::Win32::System::Registry::*;
    let key_name: Vec<u16> = KEY.encode_utf16().chain(Some(0)).collect();
    let mut key: HKEY = std::ptr::null_mut();
    if unsafe { RegOpenKeyExW(HKEY_CURRENT_USER, key_name.as_ptr(), 0, KEY_QUERY_VALUE, &mut key) } != 0 {
        return None;
    }
    let (mut count, mut name_max, mut data_max) = (0u32, 0u32, 0u32);
    let info = unsafe {
        RegQueryInfoKeyW(key, std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null(), std::ptr::null_mut(), std::ptr::null_mut(),
            std::ptr::null_mut(), &mut count, &mut name_max, &mut data_max, std::ptr::null_mut(), std::ptr::null_mut())
    };
    let mut out = Vec::new();
    if info == 0 {
        let mut name = vec![0u16; name_max as usize + 1];
        let mut data = vec![0u8; data_max as usize + 1];
        for i in 0..count {
            let mut name_len = name.len() as u32;
            let mut data_len = data.len() as u32;
            let mut kind = 0u32;
            let r = unsafe { RegEnumValueW(key, i, name.as_mut_ptr(), &mut name_len, std::ptr::null(), &mut kind, data.as_mut_ptr(), &mut data_len) };
            if r != 0 {
                continue;   // grew meanwhile (ERROR_MORE_DATA) or gone: the next read gets it
            }
            let d = &data[..data_len as usize];
            let raw = match kind {
                REG_DWORD if d.len() == 4 => Raw::Dword(u32::from_le_bytes(d.try_into().unwrap())),
                // Unity saves a float as a double in 8 bytes, and Aniimo's are typed REG_DWORD (the volumes)
                REG_QWORD | REG_DWORD if d.len() == 8 => Raw::Qword(u64::from_le_bytes(d.try_into().unwrap())),
                REG_BINARY => Raw::Binary(d.to_vec()),
                _ => continue,
            };
            out.push((String::from_utf16_lossy(&name[..name_len as usize]), raw));
        }
    }
    unsafe { RegCloseKey(key) };
    Some(out)
}

#[cfg(not(windows))]
fn read_registry() -> Option<Vec<(String, Raw)>> {
    None
}

fn file_path() -> PathBuf {
    crate::data_dir().join(FILE)
}

fn now_ms() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64)
}

static WORKER: crate::game_gate::Worker = crate::game_gate::Worker::new();

/// At each look for the game and each save: read while the switch is on and the game runs, else no reading and
/// no file.
pub fn ensure(settings: &Value, phase: crate::game_gate::Phase) {
    let on = wanted(settings) && phase.helpers();
    WORKER.set(on, "game-saved", run);
    if !on {
        let _ = std::fs::remove_file(file_path());
    }
}

fn run() {
    crate::app_log("game saved data: reading");
    let path = file_path();
    let mut follower = UidFollower::default();
    let mut last: Option<BTreeMap<String, Value>> = None;
    while WORKER.wanted() {
        let log = crate::photos::player_log_dirs(&crate::read_settings()).into_iter().map(|d| d.join("Player.log")).find(|p| p.is_file());
        let uid = log.and_then(|p| follower.uid(&p));
        let now = match (uid, read_registry()) {
            (Some(uid), Some(all)) => values(&all, &uid),
            _ => BTreeMap::new(),   // not logged in yet, or no saved data: an empty file, so plug-ins know it's on
        };
        if last.as_ref() != Some(&now) {
            if write_whole(&path, &file_text(&now, now_ms())).is_ok() {
                last = Some(now);
            }
        }
        // in steps, so turning it off ends the thread soon
        for _ in 0..(READ_MS / 250) {
            if !WORKER.wanted() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(250));
        }
    }
    let _ = std::fs::remove_file(&path);
    crate::app_log("game saved data: stopped, file removed");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_this_accounts_names_without_uid_or_hash() {
        let uid = "1234567";
        assert_eq!(own_name("1234567CampCarDispatchRewardItemIds_100123_h3012345678", uid), Some("CampCarDispatchRewardItemIds_100123"));
        assert_eq!(own_name("1234567SomeKey", uid), Some("SomeKey"), "no hash: kept as it is");
        assert_eq!(own_name("1234567Key_hx_h12", uid), Some("Key_hx"));
        assert_eq!(own_name("1234567Key_h", uid), Some("Key_h"), "no digits after _h: not a hash");
        assert_eq!(own_name("12345678Friend_h1", uid), None, "a longer UID that starts the same");
        assert_eq!(own_name("7654321Key_h1", uid), None, "another account");
        assert_eq!(own_name("Screenmanager Resolution Width_h182942802", uid), None, "the game's own settings");
        assert_eq!(own_name("1234567", uid), None);
        assert_eq!(own_name("1234567Key_h1", ""), None, "no UID yet: nothing");
    }

    #[test]
    fn the_settings_report_has_the_games_settings_and_no_account() {
        let all = vec![
            ("CBT2_language_h1".to_string(), Raw::Binary(b"2\0".to_vec())),
            ("CBT2_targetFramerate_h2".to_string(), Raw::Dword(120)),
            ("CBT2_pcResolution_h3".to_string(), Raw::Binary(b"3840x2160\0".to_vec())),
            ("CBT2_bgm_bus_volume_h4".to_string(), Raw::Qword(37.0f64.to_bits())),
            ("CBT2_TeamSpeechSpeakType123456789012_h5".to_string(), Raw::Dword(1)),
            ("Screenmanager Resolution Width_h6".to_string(), Raw::Dword(3840)),
            ("serverName_h7".to_string(), Raw::Binary(b"EN-Official\0".to_vec())),
            ("oversea_serverName_fp_account_global:123456789012_h8".to_string(), Raw::Binary(b"Aniimo-Americas\0".to_vec())),
            ("123456789012CampCarDispatchRewardItemIds_551002_h9".to_string(), Raw::Dword(4)),
            ("123456789012FriendshipValue123456789099_h10".to_string(), Raw::Dword(4279)),
            ("abcdefghijklmnop_ARKCARN_PHOTO_PATH_1017101_h11".to_string(), Raw::Binary(b"C:/x.png\0".to_vec())),
            ("BI_LoadingLaunchCount_h12".to_string(), Raw::Dword(60)),
        ];
        let text = settings_report(&all, Some(false));
        assert!(text.starts_with("Baked Global Illumination (for the graphics quality in use): off\n"));
        for line in ["CBT2_language = 2", "CBT2_targetFramerate = 120", "CBT2_pcResolution = 3840x2160", "CBT2_bgm_bus_volume = 37.0",
            "Screenmanager Resolution Width = 3840", "serverName = EN-Official"] {
            assert!(text.lines().any(|l| l == line), "{line} missing:\n{text}");
        }
        for gone in ["123456789", "Camp", "Friendship", "PHOTO", "BI_", "Americas"] {
            assert!(!text.contains(gone), "{gone} got in:\n{text}");
        }
        assert_eq!(settings_report(&[], Some(true)), "", "no game here: nothing");
    }

    #[test]
    fn values_by_kind() {
        assert_eq!(to_json(&Raw::Dword(9)), Some(json!(9)));
        assert_eq!(to_json(&Raw::Dword(u32::MAX)), Some(json!(-1)), "Unity's ints are signed");
        assert_eq!(to_json(&Raw::Qword(1.5f64.to_bits())), Some(json!(1.5)));
        assert_eq!(to_json(&Raw::Qword(f64::NAN.to_bits())), None);
        assert_eq!(to_json(&Raw::Binary(b"hello\0".to_vec())), Some(json!("hello")));
        assert_eq!(to_json(&Raw::Binary(Vec::new())), Some(json!("")));
    }

    #[test]
    fn the_file_has_no_uid() {
        let uid = "1234567";
        let all = vec![
            ("1234567CampCarDispatchRewardItemIds_100123_h11".to_string(), Raw::Dword(9)),
            ("1234567Name_h22".to_string(), Raw::Binary(b"x\0".to_vec())),
            ("7654321CampCarDispatchRewardItemIds_100123_h11".to_string(), Raw::Dword(4)),
            ("1234567Friend7654321_h33".to_string(), Raw::Dword(1)),
        ];
        let v = values(&all, uid);
        assert_eq!(v.len(), 3);
        let text = file_text(&v, 1_700_000_000_000);
        let parsed: Value = serde_json::from_str(&text).unwrap();
        assert_eq!(parsed["time"], json!(1_700_000_000_000u64));
        assert_eq!(parsed["values"]["CampCarDispatchRewardItemIds_100123"], json!(9));
        assert_eq!(parsed["values"]["Name"], json!("x"));
        assert!(!text.contains(uid));
    }

    #[test]
    fn the_switch_follows_the_players_choice_else_the_default() {
        assert_eq!(wanted(&json!({})), READ_BY_DEFAULT);
        assert_eq!(wanted(&json!({"game_saved": {"read": !READ_BY_DEFAULT}})), READ_BY_DEFAULT, "saved but never chosen");
        for on in [true, false] {
            assert_eq!(wanted(&json!({"game_saved": {"read": on}, "user_set": ["game_saved.read"]})), on);
        }
        let mut s = json!({"game_saved": {"read": !READ_BY_DEFAULT}});
        fill_default(&mut s);
        assert_eq!(s["game_saved"]["read"], json!(READ_BY_DEFAULT));
    }

    /// On a PC with the game: the key reads, by kind (counts only, no names or values).
    /// `cargo test -p alogs-app game_saved -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn the_games_key_reads() {
        let all = read_registry().expect("no game key on this PC");
        let count = |f: fn(&Raw) -> bool| all.iter().filter(|(_, r)| f(r)).count();
        println!("{} values: {} DWORD, {} QWORD, {} binary", all.len(), count(|r| matches!(r, Raw::Dword(_))),
            count(|r| matches!(r, Raw::Qword(_))), count(|r| matches!(r, Raw::Binary(_))));
        assert!(!all.is_empty());
    }

    #[test]
    fn written_whole_and_followed_uid() {
        let dir = std::env::temp_dir().join(format!("alogs-game-saved-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join(FILE);
        write_whole(&file, "{}").unwrap();
        write_whole(&file, "{\"a\":1}").unwrap();
        assert_eq!(std::fs::read_to_string(&file).unwrap(), "{\"a\":1}");

        // the UID follows the log as it grows, and afresh when it starts over
        let log = dir.join("Player.log");
        std::fs::write(&log, "nothing yet\n").unwrap();
        let mut f = UidFollower::default();
        assert_eq!(f.uid(&log), None);
        let append = |text: &str| {
            use std::io::Write;
            std::fs::OpenOptions::new().append(true).open(&log).unwrap().write_all(text.as_bytes()).unwrap();
        };
        append("call callerId=1111111 ok\n");
        assert_eq!(f.uid(&log).as_deref(), Some("1111111"));
        append("call callerId=22222");   // cut mid-line: waits for the rest
        assert_eq!(f.uid(&log).as_deref(), Some("1111111"));
        append("22 ok\n");
        assert_eq!(f.uid(&log).as_deref(), Some("2222222"));
        append("no uid here\n");
        assert_eq!(f.uid(&log).as_deref(), Some("2222222"), "kept");
        std::fs::write(&log, "x callerId=3333333\n").unwrap();   // the game started again: a new, shorter log
        assert_eq!(f.uid(&log).as_deref(), Some("3333333"));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
