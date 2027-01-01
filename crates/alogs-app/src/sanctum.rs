//! Sanctum Helper as an aLogs module. The app runs it with `--hosted --parent <pid>`: no tray icon or settings
//! window of its own. Its options stay in its own settings.json (%LOCALAPPDATA%\SanctumHelper), which the
//! Sanctum Helper page edits; it reloads them live. hosted\info.json lists the choices, hosted\status.json what
//! it sees, and hosted\cmd-*.json files ask it to do things (see Hosted.cs in the Sanctum Helper source).

use serde_json::{json, Map, Value};
use std::fs;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};
use tauri::{AppHandle, Manager, State};

const NO_WINDOW: u32 = 0x0800_0000;
/// Exit code Sanctum Helper uses when a standalone copy is already running.
const EXIT_STANDALONE_RUNNING: i32 = 3;
// 14 Nov, the owner's call: Sanctum Helper runs with the game, not whenever aLogs does. It starts once the game's
// window is there (the app's look, every 2 s) and stops game_gate::GAME_GONE_GRACE_MS after it's gone: room for an
// alt-tab, a crash or a restart of the game (a minimized game still has its window, so that never counts as gone).
// 1 Dec: its keyboard (and mouse) hook comes off as soon as the game's window goes; Sanctum Helper does that itself.

pub struct Sanctum {
    child: Mutex<Option<Child>>,
    /// A standalone Sanctum Helper holds its single-instance lock; retried every so often.
    blocked_until: AtomicU64,
    blocked: AtomicBool,
}

impl Sanctum {
    pub fn new() -> Sanctum {
        Sanctum { child: Mutex::new(None), blocked_until: AtomicU64::new(0), blocked: AtomicBool::new(false) }
    }
}

/// Whether the game's window is there (visible or minimized), found as the shared capture finds it.
fn game_open() -> bool {
    !crate::capture::find_game().is_null()
}

fn now_ms() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0)
}

pub(crate) fn sh_dir() -> PathBuf {
    PathBuf::from(std::env::var("LOCALAPPDATA").unwrap_or_else(|_| ".".into())).join("SanctumHelper")
}

fn hosted_dir() -> PathBuf {
    sh_dir().join("hosted")
}

fn read_json(path: &PathBuf) -> Value {
    fs::read_to_string(path).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or(Value::Null)
}

/// The first Sanctum Helper that builds its maps from the player's own installed game (its `--build-maps`). An older
/// one takes the argument for nothing and starts as a second helper, so it is never started that way.
const BUILDS_MAPS_FROM: &str = "1.0.24";

fn builds_maps(version: Option<&str>) -> bool {
    version.is_some_and(|v| !alogs_plugins::newer(BUILDS_MAPS_FROM, v))
}

/// What the Sanctum Helper page shows of the maps built from the installed game (Sanctum Helper's build.rs keeps
/// them in `game-maps` in its folder): `can` (this Sanctum Helper builds them), `built` (the build in use: the game's
/// build it is of, its maps, pictures and bytes, when it was made), `building` (one going on right now: how far it
/// is), `failed` (why the last one came to nothing, unless a build was made since).
fn maps_state(dir: &Path, version: Option<&str>, now: u64) -> Value {
    let current = read_json(&dir.join("current.json"));
    let folder = current["folder"].as_str().filter(|f| f.strip_prefix("b-").is_some_and(|n| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit())));
    let built = folder.filter(|f| dir.join(f).join("layouts.json").exists()).map(|_| {
        let bytes: u64 = current["files"].as_array().map_or(0, |files| files.iter().filter_map(|f| f[1].as_u64()).sum());
        json!({ "version": current["version"], "layouts": current["layouts"], "pictures": current["pictures"], "bytes": bytes, "made": current["made"] })
    });
    let said = read_json(&dir.join("building.json"));
    // (a build says how far it is every half second: one silent for 5 s is gone)
    let alive = said["state"] == "building" && said["time"].as_u64().is_some_and(|t| now.saturating_sub(t) < 5000);
    let building = alive.then(|| json!({ "done": said["done"], "total": said["total"], "pace": said["pace"] }));
    let failed = (said["state"] == "failed" && said["time"].as_u64() > current["made"].as_u64()).then(|| json!({ "code": said["code"] }));
    json!({ "can": builds_maps(version), "built": built, "building": building, "failed": failed })
}

/// Sanctum Helper's Dev switches that are on right now, each with its revision and title, and the ids of those made
/// persistent: nothing unless it's running (a status file left by an earlier run doesn't count). For the Dev tab's count
/// of how long each was on, and the feedback sent from there.
pub(crate) fn dev_switches() -> (Vec<(String, u64, String)>, Vec<String>) {
    let status = read_json(&hosted_dir().join("status.json"));
    if !status.get("time").and_then(Value::as_u64).is_some_and(|t| now_ms().saturating_sub(t) < 5000) {
        return (Vec::new(), Vec::new());
    }
    let ids = |list: &Value| -> Vec<String> { list.as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_string).collect() };
    let on = ids(&status["devOn"]);
    if on.is_empty() {
        return (Vec::new(), ids(&status["devPersistent"]));
    }
    let info = read_json(&hosted_dir().join("info.json"));
    let option = |id: &str| info["dev"].as_array().and_then(|all| all.iter().find(|o| o["id"] == id));
    let on = on
        .into_iter()
        .map(|id| {
            let found = option(&id);
            let title = found.and_then(|o| o["title"].as_str()).unwrap_or(&id).to_string();
            (id.clone(), found.and_then(|o| o["revision"].as_u64()).unwrap_or(0), title)
        })
        .collect();
    (on, ids(&status["devPersistent"]))
}

/// The Sanctum Helper aLogs runs: the copy in its plug-ins folder that plugin_host.rs checked (installed there from the
/// installer's approved release at aLogs' start, or a newer approved release downloaded since; in developer mode an
/// unsigned one from plugins-dev), its Assets beside it. One place, one way, as for every plug-in (owner, 10 Dec 2026).
/// Its code lives in github.com/AniiLogs/SanctumHelper. The second value is an Assets folder to pass when it isn't
/// beside the exe (none now).
fn exe(_app: &AppHandle) -> Option<(PathBuf, Option<PathBuf>)> {
    crate::plugin_host::current("sanctum").and_then(|r| r.exe()).map(|exe| (exe, None))
}

/// Sanctum Helper's own switch alone: it doesn't depend on the DPS meter or the leaderboards (the button over the game
/// turns it off and back on through this same setting).
pub fn enabled(settings: &Value) -> bool {
    // and loaded at all (General Settings › Plug-ins, developer mode): one not loaded never runs
    settings.pointer("/sanctum/enabled").and_then(Value::as_bool).unwrap_or(true) && crate::plugin_host::loaded("sanctum", settings)
}

/// General › Priority for a running Sanctum Helper.
pub fn set_priority(app: &AppHandle, settings: &Value) {
    if let Some(child) = app.state::<Sanctum>().child.lock().unwrap().as_ref() {
        crate::set_priority(Some(child), settings);
    }
}

/// Starts Sanctum Helper if it is enabled, the game's window is there and it isn't running; stops it when it was
/// turned off, or GAME_GONE_GRACE_MS after the game's window went (14 Nov, the owner's call: it used to run whenever
/// aLogs did), by the app's last look at the game (game_gate). app.log says why each time it starts or stops.
pub fn ensure(app: &AppHandle, settings: &Value) {
    crate::plugin_host::ensure(settings);   // the plug-ins of their own besides this one, the same way
    if crate::plugin_host::swapping("sanctum") {
        return;   // an update stops every copy and swaps the version in; it calls this again when it's done
    }
    let state = app.state::<Sanctum>();
    let phase = crate::game_gate::phase();
    let mut guard = state.child.lock().unwrap();
    // the game runs as administrator and the player let aLogs reach it: the elevated session's broker runs Sanctum
    // Helper (elevated_session.rs), started and stopped as here; a normal one from before the session stops
    if crate::elevated_session::active() {
        if let Some(mut child) = guard.take() {
            stop_child(&mut child);
            crate::app_log("Sanctum Helper: the normal one stopped (the elevated session's starts)");
        }
        let wanted = crate::elevated_session::sanctum_wanted();
        let want = enabled(settings) && (phase == crate::game_gate::Phase::Playing || (wanted && phase.helpers()));
        if want && !wanted {
            let assets = exe(app).and_then(|(_, a)| a);
            // the broker runs only the Sanctum Helper beside it (the installer's): a request never names a program, so a
            // copy downloaded from the approved list runs in normal sessions only
            crate::elevated_session::want_sanctum(Some((assets, crate::update::build_beta() > 0)));
            let _ = baked_gi();
        } else if !want && wanted {
            quit_hosted();   // it saves and quits; the broker ends it if it doesn't
            crate::elevated_session::want_sanctum(None);
        }
        return;
    }
    if let Some(child) = guard.as_mut() {
        match child.try_wait() {
            Ok(None) => {
                let why = if !enabled(settings) {
                    Some("it was turned off".to_string())
                } else if !phase.helpers() {
                    Some(format!("the game's window has been gone for {} s", crate::game_gate::gone_for() / 1000))
                } else {
                    None
                };
                if let Some(why) = why {
                    stop_child(child);
                    *guard = None;
                    crate::app_log(&format!("Sanctum Helper: stopped ({why})"));
                }
                return;
            }
            Ok(Some(status)) => {
                if status.code() == Some(EXIT_STANDALONE_RUNNING) {
                    state.blocked_until.store(now_ms() + 15_000, Ordering::SeqCst);
                    if !state.blocked.swap(true, Ordering::SeqCst) {
                        crate::app_log("Sanctum Helper: another copy of it is running on its own; trying again every 15 s");
                    }
                } else {
                    crate::app_log(&format!("Sanctum Helper: it ended by itself (exit code {:?})", status.code()));
                }
                *guard = None;
            }
            Err(_) => *guard = None,
        }
    }
    // not until the game's window is there: within the watchdog's 3 s of it appearing
    if !enabled(settings) || phase != crate::game_gate::Phase::Playing || now_ms() < state.blocked_until.load(Ordering::SeqCst) {
        return;
    }
    let Some((path, assets)) = exe(app) else { return };
    let mut cmd = Command::new(&path);
    cmd.args(["--hosted", "--parent", &std::process::id().to_string()]).creation_flags(NO_WINDOW);
    cmd.env("ALOGS_DIAGNOSTICS", crate::plugin_host::tell_diagnostics(&sh_dir(), settings));   // Diagnostic mode for plug-ins
    if let Some(a) = assets {
        cmd.arg("--assets").arg(a);
    }
    if crate::update::build_beta() > 0 {
        cmd.arg("--dev");   // the Dev tab's persistent switches are only ever loaded on a beta
    }
    if let Some(dir) = path.parent() {
        cmd.current_dir(dir);
    }
    match cmd.spawn() {
        Ok(child) => {
            state.blocked.store(false, Ordering::SeqCst);
            crate::set_priority(Some(&child), settings);
            crate::app_log("Sanctum Helper: started (it's on and the game's window is open)");
            let _ = baked_gi();   // app.log: whether the game names each Sanctum as it loads
            *guard = Some(child);
        }
        Err(e) => crate::app_log(&format!("Sanctum Helper: could not start ({e})")),
    }
}

/// Restarts Sanctum Helper when it's running (asked to quit, so it saves first), so it starts afresh: after the app
/// installs English OCR (install_english_ocr). It reads the Party screen with Windows OCR and builds its engine once,
/// as it starts (Engine.cs `OcrService ocr = new(...)`; again only when the game language changes), so until then it
/// kept reading with no OCR language, or the user's own. Not running (off, or no .NET): nothing to do.
pub fn restart(app: &AppHandle, settings: &Value) {
    if crate::elevated_session::sanctum_running() {
        quit_hosted();   // the elevated session's: it quits, and the broker starts it again (it's still wanted)
        crate::app_log("Sanctum Helper: asked to quit (restarting it, for the OCR language; the broker starts it again)");
        return;
    }
    {
        let state = app.state::<Sanctum>();
        let mut guard = state.child.lock().unwrap();
        let Some(child) = guard.as_mut() else { return };
        if !matches!(child.try_wait(), Ok(None)) {
            return;                                                  // it stopped: the watchdog's ensure starts it
        }
        stop_child(child);
        *guard = None;
        crate::app_log("Sanctum Helper: stopped (restarting it, for the OCR language)");
    }
    ensure(app, settings);
}

/// The game's "Baked Global Illumination" setting (alogs_i18n::game_baked_gi), read again at most every 10 s; app.log
/// says what it is the first time and whenever it changes. With it on, the game names each Sanctum in its log as it
/// loads, and Sanctum Helper shows that Sanctum's map at once; off, it waits to recognise the minimap. None: not known.
pub fn baked_gi() -> Option<bool> {
    use std::sync::Mutex;
    static CACHE: Mutex<Option<(u64, Option<bool>)>> = Mutex::new(None); // (read at, value)
    let now = now_ms();
    let mut c = CACHE.lock().unwrap();
    if let Some((at, v)) = *c {
        if now.saturating_sub(at) < 10_000 {
            return v;
        }
    }
    let v = alogs_i18n::game_baked_gi();
    if c.map_or(true, |(_, old)| old != v) {
        crate::app_log(&format!("Sanctum Helper: the game's Baked Global Illumination is {}", match v {
            Some(true) => "on (the game names each Sanctum in its log as it loads: its map shows at once)",
            Some(false) => "off (the Sanctum Helper page suggests turning it on: the game then names each Sanctum as it loads)",
            None => "not known (the game's settings can't be read)",
        }));
    }
    *c = Some((now, v));
    v
}

/// Asks the running Sanctum Helper to save and quit (its command files: an elevated one reads them too).
pub fn quit_hosted() {
    let _ = write_command(Map::from_iter([("command".to_string(), json!("quit"))]));
}

/// Stops a normal (not elevated) Sanctum Helper now: the elevated session starts (elevated_session.rs).
pub fn stop_normal(app: &AppHandle) {
    let state = app.state::<Sanctum>();
    let mut guard = state.child.lock().unwrap();
    if let Some(mut child) = guard.take() {
        if matches!(child.try_wait(), Ok(None)) {
            stop_child(&mut child);
            crate::app_log("Sanctum Helper: stopped (the elevated session starts it again)");
        }
    }
}

fn stop_child(child: &mut Child) {
    let pid = child.id().to_string();
    // asked to close (it saves first); a windowless hosted process ignores a plain taskkill, so that was always forced
    quit_hosted();
    for _ in 0..30 {
        if let Ok(Some(_)) = child.try_wait() {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
    let _ = Command::new("taskkill").args(["/PID", &pid, "/T", "/F"]).creation_flags(NO_WINDOW).status();
    let _ = child.wait();
}

/// Everything the Sanctum Helper page shows: its settings, the choices (info) and what it sees (status).
#[tauri::command]
pub fn sanctum_state(app: AppHandle, state: State<Sanctum>) -> Value {
    let running = state.child.lock().unwrap().as_mut().map_or(false, |c| matches!(c.try_wait(), Ok(None)))
        || crate::elevated_session::sanctum_running();
    let game = game_open();
    let mut status = read_json(&hosted_dir().join("status.json"));
    // A status file left by an earlier run doesn't count.
    let fresh = status.get("time").and_then(Value::as_u64).map_or(false, |t| now_ms().saturating_sub(t) < 5000);
    if !fresh {
        status = Value::Null;
    }
    let version = crate::plugin_host::current("sanctum").map(|r| r.version().to_string());
    json!({
        "installed": exe(&app).is_some(),
        // the maps built from the installed game, and the Build maps button (the General tab)
        "maps": maps_state(&sh_dir().join("game-maps"), version.as_deref(), now_ms()),
        // which copy runs (plugin_host.rs): its version, and bundled / approved / dev
        "version": version,
        "source": crate::plugin_host::current("sanctum").map(|r| format!("{:?}", r.source).to_lowercase()),
        "running": running && fresh,
        "starting": running && !fresh,
        "standaloneRunning": state.blocked.load(Ordering::SeqCst),
        // 14 Nov: not running because the game isn't open: it starts with the game (the page says so, not "Starting…")
        "gameOpen": game,
        "waitingForGame": !running && !game,
        "settings": read_json(&sh_dir().join("settings.json")),
        "info": read_json(&hosted_dir().join("info.json")),
        "status": status,
        "folder": sh_dir().to_string_lossy(),
        "beta": crate::update::build_beta() > 0,
        // the game's Baked Global Illumination (null: not known): the page's tip when it's off
        "bakedGi": baked_gi(),
    })
}

/// The settings aLogs and Sanctum Helper share, set once in General Settings: the game window's title, whether
/// overlays show in recordings and screenshots. Copied into Sanctum Helper's settings.json when they differ (it picks
/// up its file's changes), at start and whenever aLogs' settings are saved.
pub fn share_settings(settings: &Value) {
    let title = settings.pointer("/game/window_title").and_then(Value::as_str).filter(|t| !t.trim().is_empty()).unwrap_or("Aniimo");
    // overlay.in_recordings replaced the meter's own overlay.hide_from_capture (the opposite)
    let in_recordings = settings.pointer("/overlay/in_recordings").and_then(Value::as_bool)
        .unwrap_or_else(|| !settings.pointer("/overlay/hide_from_capture").and_then(Value::as_bool).unwrap_or(false));
    let current = read_json(&sh_dir().join("settings.json"));
    if current.get("WindowTitle").and_then(Value::as_str) != Some(title) || current.get("RecordableOverlay").and_then(Value::as_bool) != Some(in_recordings) {
        let _ = sanctum_save(serde_json::json!({ "WindowTitle": title, "RecordableOverlay": in_recordings }));
    }
}

/// Sanctum Helper's overlays and notices in aLogs' language (docs/languages.md): its own `Language` setting, in its
/// codes ("de_DE"), written when it differs. It reloads its settings by itself.
pub fn share_language(lang: &str) {
    let code = alogs_i18n::game_code(lang);
    if read_json(&sh_dir().join("settings.json")).get("Language").and_then(Value::as_str) != Some(code) {
        let _ = sanctum_save(serde_json::json!({ "Language": code }));
    }
}

/// Changes some of Sanctum Helper's settings (a partial object, merged into its settings.json).
#[tauri::command]
pub fn sanctum_save(changes: Value) -> Result<Value, String> {
    let Value::Object(changes) = changes else { return Err(alogs_i18n::t("sanctum.error.bad_settings")) };
    let path = sh_dir().join("settings.json");
    let mut settings = match read_json(&path) {
        Value::Object(map) => map,
        _ => Map::new(),
    };
    for (key, value) in changes {
        // Layers is a dictionary: merge it so one switch doesn't drop the others.
        if let (Some(Value::Object(old)), Value::Object(new)) = (settings.get_mut(&key), &value) {
            for (k, v) in new {
                old.insert(k.clone(), v.clone());
            }
        } else {
            settings.insert(key, value);
        }
    }
    let _ = fs::create_dir_all(sh_dir());
    let text = serde_json::to_string_pretty(&Value::Object(settings.clone())).map_err(|e| e.to_string())?;
    let tmp = path.with_extension("json.tmp");
    fs::write(&tmp, text).map_err(|e| e.to_string())?;
    fs::rename(&tmp, &path).map_err(|e| e.to_string())?;
    Ok(Value::Object(settings))
}

/// Asks the running Sanctum Helper to do something: new-run, position-map, capture-key, capture-pad,
/// clear-pad, render-layout { layout, width, height }, open-logs.
/// 14 Nov: it runs only with the game, so while it's stopped a command would wait for nobody (it clears old ones as it
/// starts): open-logs opens its folder from here, anything else says it starts with the game.
#[tauri::command]
pub fn sanctum_command(state: State<Sanctum>, command: String, args: Option<Value>) -> Result<(), String> {
    const ALLOWED: [&str; 9] = ["dev-set", "dev-persistent", "new-run", "position-map", "capture-key", "capture-pad", "clear-pad", "render-layout", "open-logs"];
    if !ALLOWED.contains(&command.as_str()) {
        return Err(alogs_i18n::t("sanctum.error.unknown_command"));
    }
    let running = state.child.lock().unwrap().as_mut().map_or(false, |c| matches!(c.try_wait(), Ok(None)))
        || crate::elevated_session::sanctum_running();
    if !running {
        if command == "open-logs" {
            let _ = fs::create_dir_all(sh_dir());
            Command::new("explorer").arg(sh_dir()).spawn().map_err(|e| e.to_string())?;
            return Ok(());
        }
        return Err(alogs_i18n::t("sanctum.error.not_running"));
    }
    let mut body = match args {
        Some(Value::Object(map)) => map,
        _ => Map::new(),
    };
    body.insert("command".into(), json!(command));
    write_command(body)
}

/// A command for the running Sanctum Helper: a small file in its hosted folder, which it picks up and deletes.
fn write_command(body: Map<String, Value>) -> Result<(), String> {
    let dir = hosted_dir();
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let name = format!("cmd-{}-{}", now_ms(), std::process::id());
    let tmp = dir.join(format!("{name}.tmp"));
    fs::write(&tmp, Value::Object(body).to_string()).map_err(|e| e.to_string())?;
    fs::rename(&tmp, dir.join(format!("{name}.json"))).map_err(|e| e.to_string())?;
    Ok(())
}

fn data_url(path: &PathBuf) -> Option<String> {
    use base64::Engine as _;
    let bytes = fs::read(path).ok()?;
    Some(format!("data:image/png;base64,{}", base64::engine::general_purpose::STANDARD.encode(bytes)))
}

/// A picture rendered by Sanctum Helper for the layout browser (after a render-layout command), if it is there.
#[tauri::command]
pub fn sanctum_layout_image(layout: u32) -> Option<String> {
    data_url(&hosted_dir().join(format!("layout-{layout}.png")))
}

/// The layout browser's picture of one layout while Sanctum Helper isn't running (it only runs with the game, since
/// 0.1.38): Sanctum Helper's one-shot `--render-layout <n> <out.png>` draws it and exits, so the browser works with
/// the game closed. Drawn fresh each time, so a picture left from an older build's layouts is never shown.
#[tauri::command]
pub async fn sanctum_render_layout(app: AppHandle, layout: u32) -> Option<String> {
    let (path, assets) = exe(&app)?;
    let dir = hosted_dir();
    fs::create_dir_all(&dir).ok()?;
    let out = dir.join(format!("layout-{layout}.png"));
    let mut cmd = Command::new(&path);
    cmd.arg("--render-layout").arg(layout.to_string()).arg(&out).creation_flags(NO_WINDOW);
    if let Some(a) = assets {
        cmd.arg("--assets").arg(a);
    }
    if let Some(parent) = path.parent() {
        cmd.current_dir(parent);
    }
    let _ = fs::remove_file(&out);
    let status = tauri::async_runtime::spawn_blocking(move || cmd.status()).await.ok()?.ok()?;
    if !status.success() {
        return None;
    }
    data_url(&out)
}

/// The Build maps button (Sanctum Helper page, General): Sanctum Helper's own one-shot `--build-maps` reads every Lost
/// Sanctum and the island from the installed game into its folder, at full pace, and ends. It runs beside a Sanctum
/// Helper that is running, and with the game closed. The page follows it through `sanctum_state`'s `maps`.
#[tauri::command]
pub fn sanctum_build_maps(app: AppHandle) -> Result<(), String> {
    let version = crate::plugin_host::current("sanctum").map(|r| r.version().to_string());
    if !builds_maps(version.as_deref()) || crate::plugin_host::swapping("sanctum") {
        return Err(alogs_i18n::t("sanctum.error.cannot_build_maps"));
    }
    let Some((path, _)) = exe(&app) else { return Err(alogs_i18n::t("sanctum.error.cannot_build_maps")) };
    let mut cmd = Command::new(&path);
    cmd.arg("--build-maps").creation_flags(NO_WINDOW);
    if let Some(parent) = path.parent() {
        cmd.current_dir(parent);
    }
    cmd.spawn().map_err(|e| e.to_string())?;
    crate::app_log("Sanctum Helper: building its maps from the installed game (the Build maps button)");
    Ok(())
}

/// One of Sanctum Helper's marker icons (Assets/icons/<name>.png).
#[tauri::command]
pub fn sanctum_icon(app: AppHandle, name: String) -> Option<String> {
    if !name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
        return None;
    }
    let (path, assets) = exe(&app)?;
    let dir = assets.unwrap_or_else(|| path.with_file_name("Assets")).join("icons");
    data_url(&dir.join(format!("{name}.png")))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What the page shows of the maps built from the game, from the two files Sanctum Helper keeps about them.
    #[test]
    fn the_maps_state_follows_sanctum_helpers_files() {
        let dir = std::env::temp_dir().join(format!("alogs-sanctum-maps-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        // nothing built yet; only a Sanctum Helper that knows `--build-maps` is offered the button
        let none = maps_state(&dir, Some("1.0.24"), 10_000);
        assert_eq!(none, json!({ "can": true, "built": null, "building": null, "failed": null }));
        for (version, can) in [(Some("1.0.23"), false), (Some("1.0.24"), true), (Some("1.1.0"), true), (Some("2.0.0"), true), (Some("not a version"), false), (None, false)] {
            assert_eq!(maps_state(&dir, version, 10_000)["can"], json!(can), "{version:?}");
        }
        // a build going on says how far it is; one that has been silent for 5 s is gone
        fs::write(dir.join("building.json"), json!({ "state": "building", "pace": "full", "time": 9_000, "done": 12, "total": 90 }).to_string()).unwrap();
        assert_eq!(maps_state(&dir, Some("1.0.24"), 10_000)["building"], json!({ "done": 12, "total": 90, "pace": "full" }));
        assert_eq!(maps_state(&dir, Some("1.0.24"), 14_001)["building"], Value::Null);
        // built: the build `current.json` names, when its folder is there
        let current = json!({ "folder": "b-7000", "version": "4192295", "made": 7_000, "layouts": 45, "pictures": 89, "files": [["layouts.json", 1_000], ["maps/20031.png", 2_000]] });
        fs::write(dir.join("current.json"), current.to_string()).unwrap();
        assert_eq!(maps_state(&dir, Some("1.0.24"), 10_000)["built"], Value::Null, "its folder isn't there");
        fs::create_dir_all(dir.join("b-7000")).unwrap();
        fs::write(dir.join("b-7000").join("layouts.json"), "{}").unwrap();
        assert_eq!(maps_state(&dir, Some("1.0.24"), 10_000)["built"], json!({ "version": "4192295", "layouts": 45, "pictures": 89, "bytes": 3_000, "made": 7_000 }));
        // a folder named to lead elsewhere is no build
        let mut elsewhere = current.clone();
        elsewhere["folder"] = json!("..\\b-7000");
        fs::write(dir.join("current.json"), elsewhere.to_string()).unwrap();
        assert_eq!(maps_state(&dir, Some("1.0.24"), 10_000)["built"], Value::Null);
        fs::write(dir.join("current.json"), current.to_string()).unwrap();
        // a build that failed after the one in use says why; one that failed before it is history
        fs::write(dir.join("building.json"), json!({ "state": "failed", "time": 8_000, "code": "no_game", "error": "no installed game found" }).to_string()).unwrap();
        let failed = maps_state(&dir, Some("1.0.24"), 10_000);
        assert_eq!((&failed["failed"], &failed["building"]), (&json!({ "code": "no_game" }), &Value::Null));
        fs::write(dir.join("building.json"), json!({ "state": "failed", "time": 6_000, "code": "error" }).to_string()).unwrap();
        assert_eq!(maps_state(&dir, Some("1.0.24"), 10_000)["failed"], Value::Null);
        fs::write(dir.join("building.json"), json!({ "state": "done", "time": 9_500 }).to_string()).unwrap();
        let done = maps_state(&dir, Some("1.0.24"), 10_000);
        assert!(done["failed"].is_null() && done["building"].is_null() && done["built"]["layouts"] == 45);
        let _ = fs::remove_dir_all(&dir);
    }
}
