// Desktop app for the aLogs suite. It owns the settings window, starts and stops the boss DPS meter (a packaged
// helper process), shows the meter's live status, and handles start-with-Windows and the tray.
// The meter and this app share one settings.json in the meter's data folder. The app also runs the shared game
// capture (capture.rs) that the meter and Sanctum Helper read frames from.
// With Aniimo not running, aLogs rests (game_gate.rs): only its window, the tray, one look for the game every 2 s,
// the updater and the sign-in.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use serde_json::{json, Value};
use std::fs;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager, State, WindowEvent};
mod accounts;
mod audio;
mod auth;
mod boss_pictures;
mod capture;
mod checklist;
mod dev;
mod diagnostics;
mod elevate;
mod elevated_session;
mod game_gate;
mod game_log_extract;
mod game_saved;
mod gamepad;
mod gpu_capture;
mod photos;
mod hidhide;
mod history;
mod languages;
mod my_aniimo;
mod own_lists;
mod network;
mod overlay_button;
mod pad_icons;
mod plugin_host;
mod plugins;
mod sanctum;
mod settings_file;
mod scale;
mod site;
mod site_runs;
mod small_picture;
mod update;
mod watchdog;

const APP_DIR: &str = "aLogs"; // the suite's short name: data folder, tray; must match alogs-protocol's settings.rs
const FULL_NAME: &str = "aLogs: Aniiloger's Companion App";
const NO_WINDOW: u32 = 0x0800_0000;
const RUN_KEY: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";

/// The meter process. It runs with the game (game_gate: from the game's window being found until a minute after it
/// has gone) while "Run the DPS meter" is on; the app's look every 2 s starts it, and brings it back if it stops.
struct Meter {
    child: Mutex<Option<Child>>,
    quitting: AtomicBool,
    /// A meter asked to stop is still finishing (a record on its way to the leaderboards): the next one waits for it.
    stopping: std::sync::Arc<AtomicBool>,
}

/// How long a meter told to stop (the game gone a minute, or switched off) may take to finish before it is ended: its
/// last record's send has 40 s (each request has a 30 s limit), and a few seconds to close.
const METER_FINISH_S: u64 = 45;

/// "Stop now" for the meter: a named Windows event it checks on every look (ALOGS_STOP_EVENT), so it saves an open
/// fight and exits in a fraction of a second. The meter also stops by itself when this app's process is gone
/// (ALOGS_PARENT), so quitting never has to wait for it.
fn stop_event_name() -> String {
    format!(r"Local\aLogs.MeterStop.{}", std::process::id())
}

fn stop_event() -> isize {
    use windows_sys::Win32::System::Threading::CreateEventW;
    static EVENT: std::sync::OnceLock<isize> = std::sync::OnceLock::new();
    *EVENT.get_or_init(|| {
        let name: Vec<u16> = stop_event_name().encode_utf16().chain(Some(0)).collect();
        unsafe { CreateEventW(std::ptr::null(), 1, 0, name.as_ptr()) as isize }   // manual reset, not set
    })
}

fn signal_meter_stop(on: bool) {
    use windows_sys::Win32::System::Threading::{ResetEvent, SetEvent};
    let event = stop_event();
    if event != 0 {
        unsafe {
            if on { SetEvent(event as _); } else { ResetEvent(event as _); }
        }
    }
}

/// One line in the app's own log (data folder, app.log; in the logs a player sends): what the app itself did, such as
/// the on/off button's clicks, which the meter's log can't show. Never keys typed or where the mouse goes: only what
/// aLogs' own controls did. Kept under 512 KB (the older half goes).
pub(crate) fn app_log(line: &str) {
    use std::io::Write;
    // tests never write to the player's real app.log (they did: plug-in test installs showed up in it, 11 Dec)
    #[cfg(test)]
    let path = {
        let dir = std::env::temp_dir().join("alogs-app-tests");
        let _ = fs::create_dir_all(&dir);
        dir.join("app.log")
    };
    #[cfg(not(test))]
    let path = data_dir().join("app.log");
    if fs::metadata(&path).map_or(false, |m| m.len() > 512 * 1024) {
        if let Ok(old) = fs::read(&path) {
            let _ = fs::write(&path, &old[old.len() / 2..]);
        }
    }
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs_f64()).unwrap_or(0.0);
    if let Ok(mut f) = fs::OpenOptions::new().create(true).append(true).open(&path) {
        let _ = writeln!(f, "{now:.3} {line}");
    }
}

pub(crate) fn data_dir() -> PathBuf {
    let base = std::env::var("LOCALAPPDATA").unwrap_or_else(|_| ".".into());
    let dir = PathBuf::from(base).join(APP_DIR).join("meter");
    let _ = fs::create_dir_all(&dir);
    dir
}

fn settings_path() -> PathBuf {
    data_dir().join("settings.json")
}

/// A new install starts with the leaderboards' Automation on (the owner's call, 25 Dec 2026: opt-out, like the
/// screenshots). It is written down as a choice, and the default for a file without the key stays off, so an aLogs that
/// has run here before keeps what it had, also when nothing was ever changed in it: the meter's status.json tells.
/// Automation does nothing before the player turns on sending.
fn is_new_install(data: &Path) -> bool {
    !data.join("settings.json").exists() && !data.join("status.json").exists()
}

pub(crate) fn read_json(path: &Path) -> Value {
    fs::read_to_string(path)
        .ok()
        .and_then(|text| serde_json::from_str(text.trim_start_matches('\u{feff}')).ok()) // (some editors put a mark first)
        .unwrap_or(Value::Null)
}

/// General Settings › Game window title, trimmed; "Aniimo" when it's empty (an empty one found no window at all).
pub(crate) fn game_title() -> String {
    let title = read_settings().pointer("/game/window_title").and_then(Value::as_str).unwrap_or("").trim().to_string();
    if title.is_empty() { "Aniimo".into() } else { title }
}

/// Held from reading settings.json to having written it back: two changes at once would undo each other.
static WRITING: Mutex<()> = Mutex::new(());

/// Sets one setting (a JSON pointer such as "/sanctum/enabled") in settings.json and writes it back, for the app's own
/// switches (the button over the game turning Sanctum Helper off and on). The meter and Sanctum Helper pick it up.
/// An error: it isn't saved, and the file is as it was (app.log says so too).
pub(crate) fn write_setting(pointer: &str, value: Value) -> Result<(), String> {
    change_settings(pointer, |settings| set_at(settings, pointer, value))
}

/// The same for several settings that belong together, all in one write.
pub(crate) fn write_settings_at(above: &str, values: Vec<(String, Value)>) -> Result<(), String> {
    change_settings(above, |settings| {
        for (key, value) in values {
            set_at(settings, &format!("{above}/{key}"), value);
        }
    })
}

fn change_settings(what: &str, with: impl FnOnce(&mut Value)) -> Result<(), String> {
    let _one = WRITING.lock().unwrap_or_else(|e| e.into_inner());
    let done = settings_file::change(&settings_path(), with);
    if let Err(e) = &done {
        app_log(&format!("settings: {what} not saved: {e}"));
    }
    done
}

fn set_at(settings: &mut Value, pointer: &str, value: Value) {
    let mut at = settings;
    let keys: Vec<&str> = pointer.trim_start_matches('/').split('/').collect();
    for key in &keys[..keys.len() - 1] {
        if !at.get(*key).is_some_and(Value::is_object) { at[*key] = json!({}); }
        at = &mut at[*key];
    }
    at[keys[keys.len() - 1]] = value;
}

// 14 Nov: settings.json kept in memory. read_settings is asked often (the capture thread every 2 s, the watchdog
// twice every 3 s, the button over the game...) and read and parsed the whole file each time; now a look at the
// file's time and size, and a read only when they changed (the meter, a hand edit). This app's own writes
// (save_settings, write_setting, which plugins.rs and update.rs use) put what they wrote here as they replace the
// file, under the same lock as the reads, so the copy is never older than the file, even for two writes in the same
// clock tick. A failed read or parse is never kept (the next ask reads again, as before).
type SettingsKey = (Option<std::time::SystemTime>, u64);
static SETTINGS: Mutex<Option<(SettingsKey, Value)>> = Mutex::new(None);
fn settings_key(path: &Path) -> Option<SettingsKey> {
    fs::metadata(path).ok().map(|m| (m.modified().ok(), m.len()))
}

/// Moves the written `tmp` over settings.json and keeps `settings` (what was written) as the copy in memory.
fn replace_settings(tmp: &Path, path: &Path, settings: &Value) -> std::io::Result<()> {
    let mut cache = SETTINGS.lock().unwrap_or_else(|e| e.into_inner());
    fs::rename(tmp, path)?;
    *cache = match (settings_key(path), settings) {
        (Some(key), Value::Object(_)) => Some((key, settings.clone())),
        _ => None,
    };
    Ok(())
}

pub(crate) fn read_settings() -> Value {
    let path = settings_path();
    let mut cache = SETTINGS.lock().unwrap_or_else(|e| e.into_inner());
    let key = settings_key(&path);
    if let (Some(key), Some((cached, value))) = (key, cache.as_ref()) {
        if key == *cached {
            return value.clone();
        }
    }
    match read_json(&path) {
        Value::Object(map) => {
            let value = Value::Object(map);
            *cache = key.map(|key| (key, value.clone()));
            value
        }
        _ => {
            *cache = None;
            json!({})
        }
    }
}

/// The packaged meter (resources/meter/alogs-meter.exe, the Rust meter; meter.exe in a build from before it); while
/// developing, the workspace's own build next to this exe, with the data files it ships (boss list, xN digits) from
/// crates/alogs-meter/res.
fn meter_command(app: &AppHandle) -> Option<Command> {
    if let Ok(res) = app.path().resource_dir() {
        for name in ["alogs-meter.exe", "meter.exe"] {
            let exe = res.join("resources").join("meter").join(name);
            if exe.exists() {
                return Some(Command::new(exe));
            }
        }
    }
    let me = std::env::current_exe().ok()?;
    let exe = me.with_file_name("alogs-meter.exe");
    if !exe.exists() {
        return None;
    }
    let mut cmd = Command::new(exe);
    // target/<profile>/alogs-app.exe -> the workspace
    if let Some(root) = me.parent().and_then(|p| p.parent()).and_then(|p| p.parent()) {
        let res = root.join("crates").join("alogs-meter").join("res");
        if res.exists() {
            cmd.arg("--res").arg(res);
        }
    }
    Some(cmd)
}

fn meter_running(meter: &State<Meter>) -> bool {
    if elevated_session::meter_running() {
        return true; // the elevated session's (the game runs as administrator)
    }
    let mut guard = meter.child.lock().unwrap();
    match guard.as_mut() {
        Some(child) => match child.try_wait() {
            Ok(None) => true,
            _ => {
                *guard = None;
                false
            }
        },
        None => false,
    }
}

fn stop_meter_inner(meter: &State<Meter>) {
    // the elevated session's meter: told to stop (the stop event reaches it), the broker ends it if it hangs
    if elevated_session::meter_wanted() {
        signal_meter_stop(true);
        elevated_session::want_meter(None);
        for _ in 0..30 {
            if !elevated_session::meter_running() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
    }
    if let Some(mut child) = meter.child.lock().unwrap().take() {
        // asked to stop, it saves and exits within a fraction of a second; forced only if it hangs
        signal_meter_stop(true);
        let pid = child.id().to_string();
        for _ in 0..30 {
            if let Ok(Some(_)) = child.try_wait() {
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
        let _ = Command::new("taskkill").args(["/PID", &pid, "/T", "/F"]).creation_flags(NO_WINDOW).status();
        let _ = child.wait();
    }
}

/// Tells the meter to stop and lets it finish on its own (it saves an open fight, and a record on its way to the
/// leaderboards goes through: alogs-meter's finish_sending), ending it only after METER_FINISH_S. Waited for on a
/// thread of its own; until it has gone no new meter starts (ensure_meter).
fn stop_meter_later(meter: &Meter, mut child: Child) {
    signal_meter_stop(true);
    meter.stopping.store(true, Ordering::SeqCst);
    let stopping = meter.stopping.clone();
    std::thread::spawn(move || {
        let started = std::time::Instant::now();
        let ended = loop {
            if let Ok(Some(_)) = child.try_wait() {
                break true;
            }
            if started.elapsed() >= std::time::Duration::from_secs(METER_FINISH_S) {
                break false;
            }
            std::thread::sleep(std::time::Duration::from_millis(100));
        };
        if !ended {
            let pid = child.id().to_string();
            let _ = Command::new("taskkill").args(["/PID", &pid, "/T", "/F"]).creation_flags(NO_WINDOW).status();
            let _ = child.wait();
            app_log(&format!("meter: still running {METER_FINISH_S} s after it was told to stop: ended"));
        } else if started.elapsed().as_secs() >= 2 {
            app_log(&format!("meter: stopped after {:.0} s (it finished sending first)", started.elapsed().as_secs_f64()));
        }
        stopping.store(false, Ordering::SeqCst);
    });
}

/// Whether the meter should run now: "Run the DPS meter" on, and the game's window there or gone less than a minute
/// (game_gate). Why not, for app.log, when it shouldn't.
fn meter_wanted(enabled: bool, phase: game_gate::Phase) -> Result<(), &'static str> {
    if !enabled {
        Err("it was switched off")
    } else if !phase.helpers() {
        Err("no game: it starts with Aniimo")
    } else {
        Ok(())
    }
}

/// Starts the meter unless it is already running, or stops it when it shouldn't run (meter_wanted). Check and start
/// happen under one lock, so the app's look and a settings restart can never start two.
fn ensure_meter(app: &AppHandle) -> Result<(), String> {
    let meter = app.state::<Meter>();
    if meter.quitting.load(Ordering::SeqCst) {
        return Ok(());
    }
    let mut guard = meter.child.lock().unwrap();
    // DPS Meter > Meter > "Run the DPS meter": off means no meter at all (no overlay, records or submissions); and
    // with no game none either (1 Dec)
    let enabled = read_settings().pointer("/meter/enabled").and_then(Value::as_bool).unwrap_or(true);
    // the game runs as administrator and the player let aLogs reach it: the session's broker runs the meter, elevated
    // (elevated_session.rs); a normal one from before the session stops
    if elevated_session::active() {
        if let Some(child) = guard.take() {
            app_log("meter: the normal meter stops (the elevated session's starts)");
            stop_meter_later(&meter, child);
        }
        match meter_wanted(enabled, game_gate::phase()) {
            Ok(()) if !meter.stopping.load(Ordering::SeqCst) => {
                if !elevated_session::meter_wanted() {
                    signal_meter_stop(false);
                    let res = meter_command(app).and_then(|c| {
                        let args: Vec<_> = c.get_args().map(|a| a.to_os_string()).collect();
                        args.iter().position(|a| a == "--res").and_then(|i| args.get(i + 1)).map(PathBuf::from)
                    });
                    let mut env = vec![
                        ("ALOGS_DATA".to_string(), data_dir().to_string_lossy().into_owned()),
                        ("ALOGS_STOP_EVENT".to_string(), stop_event_name()),
                        ("ALOGS_PARENT".to_string(), std::process::id().to_string()),
                        ("ALOGS_VERSION".to_string(), format!("aLogs-{}+rc.{}", app.package_info().version, update::build_rc())),
                    ];
                    if update::build_beta() > 0 {
                        env.push(("ALOGS_DEV_ON".to_string(), dev::on_file().to_string_lossy().into_owned()));
                    }
                    if plugin_host::dev_mode() {
                        env.push(("ALOGS_DEV_PLUGINS".to_string(), "1".to_string()));   // nothing goes to the leaderboards
                    }
                    elevated_session::want_meter(Some((env, res)));
                }
            }
            Ok(()) => {} // the normal one is still finishing: the next look asks for it
            Err(why) => {
                if elevated_session::meter_wanted() {
                    app_log(&format!("meter: stopping ({why})"));
                    signal_meter_stop(true);
                    elevated_session::want_meter(None);
                }
            }
        }
        return Ok(());
    }
    if let Err(why) = meter_wanted(enabled, game_gate::phase()) {
        if let Some(mut child) = guard.take() {
            if let Ok(None) = child.try_wait() {
                app_log(&format!("meter: stopping ({why})"));
                stop_meter_later(&meter, child);
            }
        }
        return Ok(());
    }
    if let Some(child) = guard.as_mut() {
        if let Ok(None) = child.try_wait() {
            return Ok(());
        }
    }
    if meter.stopping.load(Ordering::SeqCst) {
        return Ok(()); // the last one is still finishing: this one starts at the next look, once it has gone
    }
    let mut cmd = meter_command(app).ok_or_else(|| alogs_i18n::t("meter.start.missing"))?;
    signal_meter_stop(false);
    cmd.env("ALOGS_DATA", data_dir()).env("ALOGS_STOP_EVENT", stop_event_name())
        .env("ALOGS_PARENT", std::process::id().to_string())
        .env("ALOGS_VERSION", format!("aLogs-{}+rc.{}", app.package_info().version, update::build_rc()))
        .creation_flags(NO_WINDOW);
    if update::build_beta() > 0 {
        cmd.env("ALOGS_DEV_ON", dev::on_file());   // the Dev tab's switches: the meter never looks on a release build
    }
    if plugin_host::dev_mode() {
        cmd.env("ALOGS_DEV_PLUGINS", "1");   // plug-in developer mode: the meter sends nothing to the leaderboards
    }
    let child = cmd.spawn().map_err(|e| alogs_i18n::tf("meter.start.failed", &[("error", &e)]))?;
    set_priority(Some(&child), &read_settings());
    *guard = Some(child);
    app_log("meter: started (the game's window is there)");
    Ok(())
}

/// What runs in each phase of the game (game_gate), besides the meter and Sanctum Helper (which also follow their
/// switches): the button over the game (its window, mouse hook, hotkey and timers) only with the game's window there;
/// the shared capture and the audio cues (threads and their mappings) with the game and through the minute after it.
#[derive(Debug, PartialEq)]
struct Plan {
    button: bool,
    capture: bool,
    audio: bool,
}

fn plan(phase: game_gate::Phase) -> Plan {
    Plan { button: phase.hooks(), capture: phase.helpers(), audio: phase.helpers() }
}

fn apply_plan(p: &Plan) {
    overlay_button::set_game(p.button);
    capture::set_running(p.capture);
    audio::set_running(p.audio);
}

/// The app's one look for the game (every game_gate::CHECK_MS): what runs follows it.
fn look_for_game(app: &AppHandle) {
    let found = !capture::find_game().is_null();
    let phase = game_gate::look(found);
    apply_plan(&plan(phase));
    if !found {
        elevated_session::set_game_elevated(None);
    }
    // the elevated session (the game runs as administrator): ended when the game has gone or runs normally again
    elevated_session::tick(phase.helpers());
    let _ = ensure_meter(app);
    accounts::tick();
    let settings = read_settings();
    sanctum::ensure(app, &settings);
    game_saved::ensure(&settings, phase);   // Account › "Read the game's saved data": only while the game runs
    overlay_button::refresh();
}

/// Quits at once: the window goes away, the meter is told to stop, and the app exits without waiting. The meter
/// (stop event, parent gone) and Sanctum Helper (--parent) each notice within a fraction of a second, save and exit.
fn quit_app(app: &AppHandle) {
    app.state::<Meter>().quitting.store(true, Ordering::SeqCst);
    app_log("window: aLogs quit");
    for (_, window) in app.webview_windows() {
        let _ = window.hide();
    }
    signal_meter_stop(true);
    plugin_host::quit_all();
    app.exit(0);
}

/// How much of the PC aLogs, the meter and Sanctum Helper may take when it's busy (General › Priority):
/// "low" (below normal: the game and OBS come first), "normal" or "high" (above normal); not set (the default):
/// left as Windows starts it (normal), so None.
///
/// 14 Nov, the owner's call: this is the one control, and does exactly what it says. The Dev switches
/// priority-game-first (High gave normal) and helpers-below-normal (the meter set its OCR helpers itself) are retired.
fn priority_class(settings: &Value) -> Option<u32> {
    use windows_sys::Win32::System::Threading::{ABOVE_NORMAL_PRIORITY_CLASS, BELOW_NORMAL_PRIORITY_CLASS, NORMAL_PRIORITY_CLASS};
    match settings.pointer("/app/priority").and_then(Value::as_str) {
        Some("low") => Some(BELOW_NORMAL_PRIORITY_CLASS),
        Some("normal") => Some(NORMAL_PRIORITY_CLASS),
        Some("high") => Some(ABOVE_NORMAL_PRIORITY_CLASS),
        // not chosen: lower, so the game (and OBS) always come first (B8; was Windows' normal)
        _ => Some(BELOW_NORMAL_PRIORITY_CLASS),
    }
}

/// Sets the priority of `child` (or, with None, of aLogs itself).
pub(crate) fn set_priority(child: Option<&Child>, settings: &Value) {
    use std::os::windows::io::AsRawHandle;
    use windows_sys::Win32::System::Threading::{GetCurrentProcess, SetPriorityClass};
    let handle = match child {
        Some(c) => c.as_raw_handle() as _,
        None => unsafe { GetCurrentProcess() },
    };
    // not set: back to normal (it may have been set earlier this session)
    let class = priority_class(settings).unwrap_or(windows_sys::Win32::System::Threading::NORMAL_PRIORITY_CLASS);
    unsafe { SetPriorityClass(handle, class) };
}

/// 14 Nov: the meter's running OCR helpers (its child processes) to the class they'd get if the meter started them
/// now, so a Priority change reaches them too (before, they kept what they inherited when they started). Windows
/// passes only below normal (and idle) on to a child; anything else starts it at normal, so: below normal for "low",
/// normal otherwise (always: the meter no longer sets them itself, 14 Nov).
/// Only processes the meter started: their parent is the meter's PID and they started after it (a PID Windows gave
/// the meter may have been an older, gone process's, whose children still name it as their parent).
fn set_helpers_priority(meter: &Child, settings: &Value) {
    use std::os::windows::io::AsRawHandle;
    use windows_sys::Win32::Foundation::{CloseHandle, FILETIME, INVALID_HANDLE_VALUE};
    use windows_sys::Win32::System::Diagnostics::ToolHelp::{CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W, TH32CS_SNAPPROCESS};
    use windows_sys::Win32::System::Threading::{
        GetProcessTimes, OpenProcess, SetPriorityClass, BELOW_NORMAL_PRIORITY_CLASS, NORMAL_PRIORITY_CLASS, PROCESS_QUERY_LIMITED_INFORMATION,
        PROCESS_SET_INFORMATION,
    };
    let class = match priority_class(settings) {
        Some(BELOW_NORMAL_PRIORITY_CLASS) => BELOW_NORMAL_PRIORITY_CLASS,
        _ => NORMAL_PRIORITY_CLASS,
    };
    let started = |h: windows_sys::Win32::Foundation::HANDLE| -> Option<u64> {
        let zero = || FILETIME { dwLowDateTime: 0, dwHighDateTime: 0 };
        let (mut created, mut z1, mut z2, mut z3) = (zero(), zero(), zero(), zero());
        (unsafe { GetProcessTimes(h, &mut created, &mut z1, &mut z2, &mut z3) } != 0)
            .then(|| (u64::from(created.dwHighDateTime) << 32) | u64::from(created.dwLowDateTime))
    };
    let Some(meter_started) = started(meter.as_raw_handle() as _) else { return };
    let meter_pid = meter.id();
    let snap = unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) };
    if snap == INVALID_HANDLE_VALUE {
        return;
    }
    let mut entry = PROCESSENTRY32W { dwSize: std::mem::size_of::<PROCESSENTRY32W>() as u32, ..Default::default() };
    let mut more = unsafe { Process32FirstW(snap, &mut entry) } != 0;
    while more {
        if entry.th32ParentProcessID == meter_pid && entry.th32ProcessID != meter_pid {
            let h = unsafe { OpenProcess(PROCESS_SET_INFORMATION | PROCESS_QUERY_LIMITED_INFORMATION, 0, entry.th32ProcessID) };
            if !h.is_null() {
                if started(h).is_some_and(|t| t >= meter_started) {
                    unsafe { SetPriorityClass(h, class) };
                }
                unsafe { CloseHandle(h) };
            }
        }
        more = unsafe { Process32NextW(snap, &mut entry) } != 0;
    }
    unsafe { CloseHandle(snap) };
}

/// A priority in words, for app.log.
fn priority_name(class: u32) -> &'static str {
    use windows_sys::Win32::System::Threading::{ABOVE_NORMAL_PRIORITY_CLASS, BELOW_NORMAL_PRIORITY_CLASS, NORMAL_PRIORITY_CLASS};
    match class {
        BELOW_NORMAL_PRIORITY_CLASS => "below normal",
        NORMAL_PRIORITY_CLASS => "normal",
        ABOVE_NORMAL_PRIORITY_CLASS => "above normal",
        _ => "something else",
    }
}

fn apply_priority(app: &AppHandle, settings: &Value) {
    use std::os::windows::io::AsRawHandle;
    use windows_sys::Win32::System::Threading::{GetCurrentProcess, GetPriorityClass};
    set_priority(None, settings);
    let meter = app.state::<Meter>().child.lock().unwrap().as_ref().map(|child| {
        set_priority(Some(child), settings);
        set_helpers_priority(child, settings);
        unsafe { GetPriorityClass(child.as_raw_handle() as _) }
    });
    sanctum::set_priority(app, settings);
    // 14 Nov: what Windows then reports, once each time the choice changes (it was said when the retired Dev switch
    // priority-game-first was flipped), so a tester's log shows the Priority setting took
    static SAID: Mutex<Option<String>> = Mutex::new(None);
    let chosen = settings.pointer("/app/priority").and_then(Value::as_str).filter(|p| ["low", "normal", "high"].contains(p)).unwrap_or("not set");
    let mut said = SAID.lock().unwrap();
    if said.as_deref() != Some(chosen) {
        *said = Some(chosen.to_string());
        let own = unsafe { GetPriorityClass(GetCurrentProcess()) };
        app_log(&format!("priority: {chosen}: aLogs now {}, the meter {}", priority_name(own), meter.map_or("not running", priority_name)));
    }
}

#[tauri::command]
fn capture_switch() -> Value {
    overlay_button::info()
}

/// General Settings › Screen capture › Use your own picture (it was in the button's right-click menu, which can't be
/// used in game: the mouse only shows while Alt is held).
#[tauri::command(async)]
fn capture_choose_icon() -> Value {
    overlay_button::choose_icon();
    overlay_button::info()
}

/// The controller buttons held right now (General's controller picker asks while it waits).
#[tauri::command]
fn capture_pad_held() -> u32 {
    overlay_button::pad_held()
}

/// The controller buttons' icons for the picker, from the player's Steam (empty without it: names).
#[tauri::command(async)]
fn capture_pad_icons() -> Value {
    pad_icons::masks()
}

/// The screen-capture switch and its overlay button, from the app's settings page.
#[tauri::command]
fn set_capture_switch(app: AppHandle, capture_on: Option<bool>, show: Option<bool>, locked: Option<bool>, always: Option<bool>, hide_ms: Option<u64>, reset_position: Option<bool>, default_icon: Option<bool>, hotkey: Option<Value>, pad: Option<Value>) -> Value {
    if let Some(on) = capture_on {
        overlay_button::set_capture(on);
        sanctum::ensure(&app, &read_settings());
    }
    if let Some(show) = show {
        overlay_button::set_shown(show);
    }
    if let Some(locked) = locked {
        overlay_button::set_locked(locked);
    }
    if let Some(always) = always {
        overlay_button::set_always(always);
    }
    if let Some(ms) = hide_ms {
        overlay_button::set_hide_ms(ms);
    }
    if reset_position == Some(true) {
        overlay_button::reset_position();
    }
    if default_icon == Some(true) {
        overlay_button::use_default_icon();
    }
    // {vk, mods, label} from General's key picker; vk 0 (or null) clears it: no hotkey, no label under the button
    if let Some(h) = hotkey {
        let vk = h.get("vk").and_then(Value::as_u64).unwrap_or(0) as u32;
        let mods = h.get("mods").and_then(Value::as_u64).unwrap_or(0) as u32;
        overlay_button::set_hotkey(vk, mods, h.get("label").and_then(Value::as_str).unwrap_or(""));
    }
    // {buttons, label} from the controller picker; 0 clears it
    if let Some(p) = pad {
        let buttons = p.get("buttons").and_then(Value::as_u64).unwrap_or(0) as u32;
        overlay_button::set_pad(buttons, p.get("label").and_then(Value::as_str).unwrap_or(""));
    }
    overlay_button::info()
}

/// An error when they can't be read now: the page saves what it got here with its change in it, so an empty answer would
/// become the file.
// (async): it may wait for the file
#[tauri::command(async)]
fn get_settings() -> Result<Value, String> {
    let mut settings = read_settings();
    if settings.as_object().is_none_or(|s| s.is_empty()) {
        settings = settings_file::now(&settings_path())?;
    }
    game_saved::fill_default(&mut settings);   // the switch as it is (its default is set in one place)
    Ok(settings)
}

/// Saves the settings. The meter picks most of them up by itself within a second; only the overlay's and the game
/// window's are set when it starts, so it restarts just for those (a restart ends a fight in progress).
// (async): on a worker thread, not the window's (it showed "Not responding" while this ran)
#[tauri::command(async)]
fn save_settings(app: AppHandle, meter: State<'_, Meter>, mut settings: Value) -> Result<bool, String> {
    let one = WRITING.lock().unwrap_or_else(|e| e.into_inner());
    let old = settings_file::to_change(&settings_path())?;
    history::keep_own(&mut settings, &old);
    my_aniimo::keep_own(&mut settings, &old);
    let text = serde_json::to_string_pretty(&settings).map_err(|e| e.to_string())?;
    let path = settings_path();
    let tmp = path.with_extension("json.tmp");
    fs::write(&tmp, text).map_err(|e| e.to_string())?;
    // the meter may be reading settings.json at that moment (Windows then refuses the replace): try again shortly
    let mut tries = 0;
    while let Err(e) = replace_settings(&tmp, &path, &settings) {   // 14 Nov: also the copy in memory (read_settings)
        tries += 1;
        if tries >= 10 {
            return Err(e.to_string());
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    drop(one);
    let autostart = settings.pointer("/app/start_with_windows").and_then(Value::as_bool).unwrap_or(false);
    set_autostart(autostart)?;
    // the overlay is set up when the meter starts, so most of its settings restart the meter (ending a fight); the
    // DPS window's lock, its reset and its spots the meter reads as they change; 14 Nov: so is result_seconds (how long
    // a fight's result stays up: dps_overlay.py reads meter.args.cfg, which live.py reload_settings replaces, at each
    // fight's end), so changing it no longer ends a fight in progress
    let live = |v: Option<&Value>| {
        let mut v = v.cloned().unwrap_or(Value::Null);
        if let Some(o) = v.as_object_mut() {
            for k in ["dps_locked", "dps_example", "dps_reset", "world_position", "rush_position", "result_seconds"] {
                o.remove(k);
            }
        }
        v
    };
    if old.get("game") != settings.get("game") || live(old.get("overlay")) != live(settings.get("overlay")) {
        stop_meter_inner(&meter);
    }
    ensure_meter(&app)?;
    languages::apply_settings(Some(&app), &settings, true);   // the tray, Sanctum Helper and the page (the meter reads the setting itself)
    sanctum::share_settings(&settings);
    if plugin_host::diagnostic_mode(&old) != plugin_host::diagnostic_mode(&settings) {
        plugin_host::share_diagnostics(&settings);
    }
    gpu_capture::apply_settings(&settings);
    game_saved::ensure(&settings, game_gate::phase());
    sanctum::ensure(&app, &settings);
    overlay_button::refresh();   // the button is lit while any plug-in is on
    apply_priority(&app, &settings);
    Ok(true)
}

/// Where the player dragged the notices to (their place "Custom"), in heights of the game's screen from its top left, for
/// the preview on General Settings › Notifications. The meter keeps it in overlay_positions.json. None: never dragged.
#[tauri::command(async)]
fn notice_spot() -> Option<(f64, f64)> {
    let spots = read_json(&data_dir().join("overlay_positions.json"));
    Some((spots.pointer("/notice/0")?.as_f64()?, spots.pointer("/notice/1")?.as_f64()?))
}

#[tauri::command]
fn get_status(meter: State<Meter>) -> Value {
    let running = meter_running(&meter);
    let mut status = read_json(&data_dir().join("status.json"));
    if !status.is_object() {
        status = json!({});
    }
    status["running"] = json!(running);
    status["accounts"] = accounts::view();   // (no tokens)
    status["data_dir"] = json!(data_dir().to_string_lossy());
    status["borderless_capture"] = json!(capture::borderless_capture());
    let enabled = read_settings().pointer("/meter/enabled").and_then(Value::as_bool).unwrap_or(true);
    resting_status(&mut status, running, enabled, game_gate::phase());
    status
}

/// The status the pages show while the meter rests because Aniimo isn't running (1 Dec): "waiting_for_game", and the
/// plug-ins the meter runs that are on say they wait for the game, not what the last meter wrote before it stopped.
fn resting_status(status: &mut Value, running: bool, enabled: bool, phase: game_gate::Phase) {
    let waiting = !running && enabled && !phase.helpers();
    status["game_found"] = json!(phase == game_gate::Phase::Playing);
    status["waiting_for_game"] = json!(waiting);
    if waiting {
        if let Some(plugins) = status.get_mut("plugins").and_then(Value::as_object_mut) {
            for p in plugins.values_mut() {
                if p.get("on").and_then(Value::as_bool) == Some(true) && p.get("state").and_then(Value::as_str) != Some("failed") {
                    p["state"] = json!("waiting");
                    p["why"] = json!(alogs_i18n::t("meter.plugin.why.no_game"));
                }
            }
        }
    }
}

/// Does this status.json (the meter's, written about once a second) say a fight is on? A boss fight being followed, or the
/// moments after one while aLogs opens and reads its Battle Data. Only one the meter wrote within the last 10 s: a meter
/// that stopped mid-fight left its last one saying "fight" for good.
///
/// What it can't know: a boss out in the world with only the leaderboards on (the meter doesn't follow those), anything
/// with every plug-in off (the meter rests), and Egg Heist or Lost Sanctum runs (no boss bar is followed there).
pub(crate) fn fight_in(status: &Value, now_secs: f64) -> bool {
    let fresh = status.get("time").and_then(Value::as_f64).is_some_and(|t| (now_secs - t).abs() < 10.0);
    fresh && (status.get("fight").is_some_and(Value::is_object) || status.get("auto_battle_data").and_then(Value::as_bool) == Some(true))
}

/// Is a fight on now, by the meter's status.json? One small file read: for the work put off during a fight
/// (the timed update check, photo uploads), asked only when there is something to put off.
pub(crate) fn fight_on() -> bool {
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs_f64()).unwrap_or(0.0);
    fight_in(&read_json(&data_dir().join("status.json")), now)
}

/// Seconds since this was first asked, on a clock that never goes back (Windows' own time can be set back, and a wait
/// counted on it could then last an hour): what FightWait counts on.
pub(crate) fn steady_secs() -> u64 {
    static START: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
    START.get_or_init(std::time::Instant::now).elapsed().as_secs()
}

/// How long after the last sign of a fight work stays put off: bosses that come one after another leave a few seconds
/// with no fight between them, and a result is read and sent just after the last.
pub(crate) const AFTER_FIGHT_S: u64 = 30;

/// Putting one piece of background work off while a fight is on, for the update check and
/// photo uploads. Asked each time the work is about to start: wait, or go. It goes once no fight has been seen for
/// AFTER_FIGHT_S, or once it has waited `ceiling_s` in all, so nothing is put off for good (a status that says "fight"
/// for hours, say). With the switch off it never waits and keeps nothing.
pub(crate) struct FightWait {
    began: Option<u64>,    // when this wait began
    fight_at: Option<u64>, // the last time a fight was seen
}

impl FightWait {
    pub(crate) const fn new() -> Self {
        FightWait { began: None, fight_at: None }
    }

    pub(crate) fn waiting(&self) -> bool {
        self.began.is_some()
    }

    /// (wait?, the seconds a wait that ends with this answer lasted: for app.log). `fight` is only looked at with the
    /// switch on; times are seconds on a clock that doesn't go back (steady_secs).
    pub(crate) fn ask(&mut self, switch_on: bool, fight: bool, now_s: u64, ceiling_s: u64) -> (bool, Option<u64>) {
        if switch_on && fight {
            self.fight_at = Some(now_s);
        }
        let recent = switch_on && self.fight_at.is_some_and(|at| now_s.saturating_sub(at) < AFTER_FIGHT_S);
        let waited = self.began.map(|began| now_s.saturating_sub(began));
        if recent && waited.unwrap_or(0) < ceiling_s {
            self.began.get_or_insert(now_s);
            return (true, None);
        }
        *self = FightWait::new();
        (false, waited)
    }
}

fn set_autostart(on: bool) -> Result<(), String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let mut cmd = Command::new("reg");
    if on {
        cmd.args(["add", RUN_KEY, "/v", APP_DIR, "/t", "REG_SZ", "/d"])
            .arg(format!("\"{}\" --minimized", exe.display()))
            .arg("/f");
    } else {
        cmd.args(["delete", RUN_KEY, "/v", APP_DIR, "/f"]);
    }
    let _ = cmd.creation_flags(NO_WINDOW).status();
    Ok(())
}

/// `http://localhost:<port>/` exactly: Sanctum Helper's live map page (its web_map.rs) on this PC.
fn is_local_page(url: &str) -> bool {
    url.strip_prefix("http://localhost:")
        .and_then(|rest| rest.strip_suffix('/'))
        .is_some_and(|port| !port.is_empty() && port.len() <= 5 && port.bytes().all(|b| b.is_ascii_digit()))
}

/// Opens one of the meter's folders/files, the folder of the game's Player.log, or a web page (https, or Sanctum
/// Helper's live map on localhost) in the default browser.
#[tauri::command]
fn open_target(target: String) -> Result<(), String> {
    let data = data_dir();
    let path = match target.as_str() {
        "data" => data,
        "logs" => data.join("logs"),
        "test_frames" => data.join("logs").join("test_frames"),
        "meter_log" => data.join("logs").join("meter.log"),
        "player_log" => photos::player_log_dirs(&read_settings())
            .into_iter()
            .find(|dir| dir.is_dir())
            .ok_or_else(|| alogs_i18n::t("open.player_log.missing"))?,
        // Sanctum Helper's live map page on this PC: http://localhost:<port>/ and nothing else over plain http
        url if url.starts_with("https://") || is_local_page(url) => {
            Command::new("rundll32").args(["url.dll,FileProtocolHandler", url]).creation_flags(NO_WINDOW).spawn().map_err(|e| e.to_string())?;
            return Ok(());
        }
        _ => return Err(alogs_i18n::t("open.unknown")),
    };
    if target == "test_frames" {
        let _ = fs::create_dir_all(&path); // empty until the first test picture: open it anyway
    }
    if !path.exists() {
        return Err(alogs_i18n::tf("open.not_yet", &[("path", &path.display())]));
    }
    let program = if path.is_dir() { "explorer" } else { "notepad" };
    Command::new(program).arg(path).spawn().map_err(|e| e.to_string())?;
    Ok(())
}

/// Keeps private data out of a "Send logs" report: every file is text, and before it's zipped the Windows user and PC
/// names (in paths like C:\Users\<name>\AppData) become <user>/<pc>, and anything shaped like a sign-in token, a
/// Bearer header, a Discord ID or an email address is masked. The game UID (12 digits) and in-game name stay: they're
/// what a report is about.
struct Scrubber {
    rules: Vec<(regex::Regex, &'static str)>,
    names: Vec<(regex::Regex, &'static str)>,
}

impl Scrubber {
    fn new() -> Scrubber {
        let rule = |pattern: &str, with: &'static str| (regex::Regex::new(pattern).expect("scrub pattern"), with);
        let mut names = Vec::new();
        for (var, with) in [("USERNAME", "<user>"), ("COMPUTERNAME", "<pc>")] {
            if let Ok(name) = std::env::var(var) {
                if name.chars().count() >= 3 {
                    names.push(rule(&format!(r"(?i)\b{}\b", regex::escape(&name)), with));
                    // and as JSON escapes it: letters beyond ASCII as \uXXXX (a name with an accent, say)
                    let escaped: String =
                        name.chars().map(|c| if c.is_ascii() { c.to_string() } else { format!(r"\u{:04x}", c as u32) }).collect();
                    if escaped != name {
                        names.push(rule(&format!("(?i){}", regex::escape(&escaped)), with));
                    }
                }
            }
        }
        Scrubber {
            rules: vec![
                // the user folder's name, also where JSON wrote its letters as \uXXXX (those stopped the old rule)
                rule(r#"(?i)([A-Z]:[\\/]+Users[\\/]+)(?:\\u[0-9a-f]{4}|[^\\/\s"'])+"#, "${1}<user>"),
                rule(r"alb_[A-Za-z0-9_*-]+", "alb_***"),
                rule(r"(?i)\bBearer\s+\S+", "Bearer ***"),
                rule(r"[A-Za-z0-9_-]{32,}", "***"),
                rule(r"\b\d{17,20}\b", "***"),
                rule(r"[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\.[A-Za-z]{2,}", "***@***"),
            ],
            names,
        }
    }

    fn clean(&self, text: &str) -> String {
        // The freeze line's call stack (watchdog.rs) is file names, offsets and function names only, and the rule for
        // long tokens blanked the longer function names (NtUserMsgWaitForMultipleObjectsEx is 33 letters): that part
        // of the line is left as it is, the rest of the line is cleaned like any other.
        if text.contains(watchdog::STACK_MARK) {
            return text
                .split_inclusive('\n')
                .map(|line| match line.split_once(watchdog::STACK_MARK) {
                    Some((head, stack)) => format!("{}{}{stack}", self.clean_part(head), watchdog::STACK_MARK),
                    None => self.clean_part(line),
                })
                .collect();
        }
        self.clean_part(text)
    }

    fn clean_part(&self, text: &str) -> String {
        let mut out = text.to_string();
        for (pattern, with) in self.rules.iter().chain(&self.names) {
            out = pattern.replace_all(&out, *with).into_owned();
        }
        out
    }
}

/// The logs for a "Send logs" report, as a zip (base64), one for the whole app: which build, the meter (meter.log, the
/// newest fight logs, profile notes, status, settings without the leaderboard token) and Sanctum Helper (its log,
/// settings and state). Most useful first; whatever would take it past ~7.5 MB is left out.
// (async): on a worker thread, not the window's (it showed "Not responding" while this ran)
// dev_feedback (Beta Menu > Dev, "Send feedback"): the verdicts on the Dev switches go in as dev-feedback.json.
// The page calls report_sent once the site took the report (the diagnostic pictures in it are then deleted).
#[tauri::command(async)]
fn report_sent() {
    diagnostics::report_sent(&data_dir(), diagnostics::keep_days(&read_settings()), now_secs());
    let _ = fs::remove_dir_all(data_dir().join("logs").join("egg_case"));
}

/// While the list of Egg Heist's Display Case is being tested (to be taken out again): what its last run saw, with Diagnostic mode
/// on. The meter keeps it (case_proof.rs); the player's name and UID aren't on it.
fn egg_case_files(logs: &Path, settings: &Value) -> Vec<(String, PathBuf)> {
    if !plugin_host::diagnostic_mode(settings) {
        return vec![];
    }
    let mut files: Vec<PathBuf> = fs::read_dir(logs.join("egg_case")).map(|dir| dir.flatten().map(|e| e.path()).collect()).unwrap_or_default();
    // (what was done first: it is small)
    files.sort_by_key(|p| (p.extension().is_none_or(|x| x != "txt"), p.clone()));
    files.into_iter().filter_map(|p| Some((format!("egg_case/{}", p.file_name()?.to_str()?), p.clone()))).collect()
}

fn now_secs() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

#[tauri::command(async)]
fn collect_logs(app: AppHandle, dev_feedback: Option<bool>) -> Result<String, String> {
    collect_logs_inner(&app.package_info().version.to_string(), meter_running(&app.state::<Meter>()), dev_feedback.unwrap_or(false))
}

/// The settings as "Send logs" has them.
fn settings_for_report(mut settings: Value) -> Value {
    if let Some(board) = settings.get_mut("leaderboard").and_then(Value::as_object_mut) {
        board.remove("token");                               // the Discord sign-in
    }
    if let Some(game) = settings.get_mut("game").and_then(Value::as_object_mut) {
        game.remove("player_log");                           // a path on this PC
    }
    if let Some(own) = settings.get_mut("history").and_then(Value::as_object_mut) {
        own.retain(|k, _| !["dir", "old", "moved_from", "copy_left"].contains(&k.as_str()));  // folders on this PC (the last two: of early test versions)
    }
    settings
}

fn collect_logs_inner(version: &str, meter_on: bool, dev_feedback: bool) -> Result<String, String> {
    use std::io::Write;
    use base64::Engine;
    const LIMIT: u64 = 7_500_000;
    let data = data_dir();
    let logs = data.join("logs");
    let mut files: Vec<(String, Vec<u8>)> = Vec::new();
    fn add(files: &mut Vec<(String, Vec<u8>)>, name: &str, path: PathBuf) {
        if let Ok(bytes) = fs::read(&path) {
            files.push((name.to_string(), bytes));
        }
    }
    // "(B2, RC 64)"; a release has no name ("(RC 64)", not "(, RC 64)"), a build made without `cargo xtask build` neither
    let mut build = vec![update::build_name()];
    if update::build_number() > 0 { build.push(format!("RC {}", update::build_number())); }
    build.retain(|part| !part.is_empty());
    build.dedup_by_key(|part| part.replace(' ', ""));          // a build named by its RC ("RC53") says it once
    let build = if build.is_empty() { String::new() } else { format!(" ({})", build.join(", ")) };
    let info = format!(
        "aLogs {version}{build}\nmeter running: {meter_on}\nsent: {}\n",
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0),
    );
    files.push(("app.txt".into(), info.into_bytes()));
    if dev_feedback {
        let text = dev::feedback_report(&format!("{version}{build}")).ok_or("There is no new feedback to send.")?;
        files.push(("dev-feedback.json".into(), text.into_bytes()));
    }
    // app.log first: it's small and holds the line a frozen window leaves (watchdog.rs), so it's never the file left out
    add(&mut files, "app.log", data.join("app.log"));
    add(&mut files, "meter.log", logs.join("meter.log"));
    let mut fights: Vec<(std::time::SystemTime, PathBuf)> = fs::read_dir(&logs)
        .map(|dir| {
            dir.flatten()
                .map(|e| e.path())
                .filter(|p| {
                    let name = p.file_name().and_then(|n| n.to_str()).unwrap_or("");
                    name.starts_with('2') && name.ends_with(".csv")     // one per fight: 20261027_185320_AlphaIrisal.csv
                })
                .filter_map(|p| Some((fs::metadata(&p).ok()?.modified().ok()?, p)))
                .collect()
        })
        .unwrap_or_default();
    fights.sort_by(|a, b| b.0.cmp(&a.0));
    for (_, path) in fights.into_iter().take(20) {
        let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("fight.csv").to_string();
        add(&mut files, &format!("fights/{name}"), path);
    }
    for name in ["profile_events.csv", "time_check.csv", "egg_matches.csv"] {
        add(&mut files, name, logs.join(name));
    }
    // the HP bar as read when "You're being attacked" last showed (a few small pictures of the bar only)
    let mut alerts: Vec<PathBuf> = fs::read_dir(logs.join("hp_alerts"))
        .map(|dir| dir.flatten().map(|e| e.path()).collect())
        .unwrap_or_default();
    alerts.sort();
    for path in alerts.into_iter().rev().take(5) {
        let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("alert.jpg").to_string();
        add(&mut files, &format!("hp_alerts/{name}"), path);
    }
    // the top of the screen after a boss bar was lost outside Interlink (the meter keeps a few, with why it wasn't found)
    let mut lost: Vec<PathBuf> = fs::read_dir(logs.join("bar_lost"))
        .map(|dir| dir.flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "jpg")).collect())
        .unwrap_or_default();
    lost.sort();
    for path in lost.into_iter().rev().take(6) {
        let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("lost.jpg").to_string();
        add(&mut files, &format!("bar_lost/{name}"), path.clone());
        add(&mut files, &format!("bar_lost/{}", name.replace(".jpg", ".txt")), path.with_extension("txt"));
    }
    add(&mut files, "status.json", data.join("status.json"));
    let settings = read_settings();
    files.push(("settings.json".into(), serde_json::to_vec_pretty(&settings_for_report(settings.clone())).unwrap_or_default()));
    // with Diagnostic mode for plug-ins on (off unless the player turned it on): our own plug-ins' logs, settings and
    // state, Sanctum Helper's among them; one made by anyone else may run its own reporting (docs/plugin-makers.md)
    let (plugin_logs, plugin_proof) = plugin_host::report_files(&settings);
    for (name, path) in plugin_logs {
        add(&mut files, &name, path);
    }
    // the game's own log: its area and scene lines only (game_log_extract.rs), scrubbed below like the rest
    if let Some(text) = photos::player_log_dirs(&read_settings()).iter().find(|d| d.join("Player.log").is_file()).and_then(|d| game_log_extract::extract(d)) {
        files.push(("game/player-log-areas.txt".into(), text.into_bytes()));
    }
    // the game's own settings (graphics, screen, audio, language, server), none of any account's (game_saved.rs)
    if let Some(text) = game_saved::settings_report_here() {
        files.push(("game/settings.txt".into(), text.into_bytes()));
    }
    add(&mut files, "meter.log.1", logs.join("meter.log.1"));
    for (name, path) in egg_case_files(&logs, &settings) {
        add(&mut files, &name, path);
    }
    // Sanctum Helper's diagnostic pictures, with its switch on (diagnostics.rs): last, so the logs come first
    if let Some(zip) = diagnostics::for_report(&sanctum::sh_dir(), plugin_host::diagnostic_mode(&settings)) {
        files.push(("sanctum/debug.zip".into(), zip));
    }
    // what those plug-ins kept of what they saw: last, so that every log is in before any picture
    for (name, path) in plugin_proof {
        add(&mut files, &name, path);
    }

    // Each file is compressed on its own first to see what it adds, and only added if the report stays under the
    // limit (writing it and then aborting it left stray bytes that could make the whole zip unreadable).
    let scrub = Scrubber::new();
    // (the zip library's errors are English: a sentence in aLogs' language, with it as the detail)
    let zip_failed = |e: &dyn std::fmt::Display| alogs_i18n::tf("report.error.zip", &[("error", e)]);
    let options = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
    let measure = |name: &str, text: &[u8]| -> Result<u64, String> {
        let mut probe = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
        probe.start_file(name, options).map_err(|e| zip_failed(&e))?;
        probe.write_all(text).map_err(|e| zip_failed(&e))?;
        Ok(probe.finish().map_err(|e| zip_failed(&e))?.into_inner().len() as u64)
    };
    let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let mut total = 0u64;
    for (name, bytes) in files {
        // Only text is scrubbed: pictures (and anything that isn't UTF-8) go in as they are, or they'd be ruined.
        let picture = [".jpg", ".jpeg", ".png"].iter().any(|x| name.to_ascii_lowercase().ends_with(x));
        let body = match std::str::from_utf8(&bytes) {
            Ok(text) if !picture => scrub.clean(text).into_bytes(),
            _ => bytes,
        };
        let adds = measure(&name, &body)?;
        if total + adds > LIMIT {
            if name == "sanctum/debug.zip" {
                diagnostics::left_out(); // not in this report: its pictures stay
            }
            continue; // too big for what's left: the rest (smaller) may still fit
        }
        total += adds;
        zip.start_file(name, options).map_err(|e| zip_failed(&e))?;
        zip.write_all(&body).map_err(|e| zip_failed(&e))?;
    }
    let bytes = zip.finish().map_err(|e| zip_failed(&e))?.into_inner();
    Ok(base64::engine::general_purpose::STANDARD.encode(bytes))
}

/// Another account proved this player's UID first (the meter saved what a dispute would send in
/// character_dispute.json): queue the dispute, with the player's note, for the meter to send with the game menu proof.
#[tauri::command]
fn send_character_dispute(note: String) -> Result<(), String> {
    let data = data_dir();
    let text = fs::read_to_string(data.join("character_dispute.json")).map_err(|_| alogs_i18n::t("dispute.none"))?;
    let dispute: Value = serde_json::from_str(&text).map_err(|e| e.to_string())?;
    let uid = dispute["gameUid"].as_str().unwrap_or("").chars().filter(|c| c.is_ascii_digit()).collect::<String>();
    if uid.is_empty() {
        return Err(alogs_i18n::t("dispute.none"));
    }
    let item = serde_json::json!({
        "endpoint": "disputes",
        "payload": { "gameUid": uid, "name": dispute["name"], "note": note.chars().take(500).collect::<String>() },
        "proof": dispute["proof"],
        "queued_at": std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs_f64()).unwrap_or(0.0),
    });
    let queue = data.join("logs").join("submit_queue");
    fs::create_dir_all(&queue).map_err(|e| e.to_string())?;
    fs::write(queue.join(format!("dispute__{uid}.json")), item.to_string()).map_err(|e| e.to_string())?;
    Ok(())
}

/// Link character (Leaderboards › Account): asks the meter to read your name and UID from the game's Profile screen
/// (character_link.json; the meter shows what it read in status.json's character.link), then sends it once you confirm.
/// A proven name changes this way or by a yes to "did you change your name?" (character_renamed), never on its own.
#[tauri::command]
fn character_link(action: String, uid: Option<String>, name: Option<String>) -> Result<(), String> {
    let path = data_dir().join("character_link.json");
    match action.as_str() {
        "request" => {
            let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs_f64()).unwrap_or(0.0);
            fs::write(&path, serde_json::json!({ "request": now }).to_string()).map_err(|e| e.to_string())
        }
        "confirm" => {
            let text = fs::read_to_string(&path).map_err(|_| alogs_i18n::t("link.expired"))?;
            let mut req: Value = serde_json::from_str(&text).map_err(|e| e.to_string())?;
            req["confirm"] = serde_json::json!({ "uid": uid.unwrap_or_default(), "name": name.unwrap_or_default() });
            fs::write(&path, req.to_string()).map_err(|e| e.to_string())
        }
        _ => {
            let _ = fs::remove_file(&path);
            Ok(())
        }
    }
}

/// aLogs' old controller driver (hidhide.rs): whether it's there and ours, for the one-time ask and General Settings'
/// button: {"state": "none" | "theirs" | "ask" | "offer" | "done"}.
#[tauri::command]
async fn controller_driver_state() -> Value {
    hidhide::state()
}

/// Removes aLogs' old controller driver: Windows' admin prompt, once. What the page then says.
#[tauri::command]
async fn remove_controller_driver() -> Result<String, String> {
    hidhide::remove_now()
}

/// The player said not now to removing it: never asked again (General Settings keeps the button).
#[tauri::command]
fn decline_controller_driver_removal() {
    hidhide::decline();
}

/// Windows' English OCR (Windows.Media.Ocr, en-US), by the name Windows' features on demand give an OCR language
/// (Microsoft's "Language and region Features on Demand": Language.OCR~~~<language>~0.0.1.0). It is what the lines
/// Microsoft documents for adding an OCR language pick too (PowerToys Text Extractor, "Install an OCR language pack":
/// Get-WindowsCapability's 'Language.OCR*en-US*'). The meter reads the game's text with it: without it boss names,
/// result screens and Battle Data aren't read, so runs aren't recorded or sent (status.json's ocr; the DPS Meter page
/// and the Dashboard warn).
const OCR_CAPABILITY: &str = "Language.OCR~~~en-US~0.0.1.0";

/// What installs English OCR, run as administrator (elevate.rs: Windows' own admin prompt, asked from Rust): Windows'
/// Dism.exe, by its full path in System32, adding OCR_CAPABILITY to the running Windows. Fixed: nothing from the
/// player or the PC goes in it. /NoRestart: Dism never restarts the PC and never asks to (its question would wait for
/// ever in a window nobody sees); it exits 3010 when Windows wants a restart to finish, 0 when it's in, else with the
/// error (ocr_install_outcome). No /Quiet, with which a forgotten /NoRestart would restart the PC unasked.
/// Until 7 Dec 2026 this was a PowerShell script (Add-WindowsCapability) started by more PowerShell; no script is
/// left, so neither is the case of a managed PC whose PowerShell refuses to start a program (ConstrainedLanguage).
fn ocr_install_command() -> (PathBuf, String) {
    (elevate::system_program("Dism.exe"), format!("/Online /Add-Capability /CapabilityName:{OCR_CAPABILITY} /NoRestart"))
}

/// What the install's outcome means, for the warning: {"state": "installed", "restart": bool}, {"state":
/// "declined", "message"} or {"state": "failed", "message"} (the page adds where to add it by hand), the message in
/// aLogs' language. `run` is elevate::run_as_admin's answer: Dism.exe's exit code, or why it never ran (a declined
/// prompt is told apart from every other failure to start, which says its own error).
fn ocr_install_outcome(run: Result<u32, elevate::Failure>) -> Value {
    ocr_install_outcome_in(run, alogs_i18n::language())
}

/// [`ocr_install_outcome`] with its message in a language: aLogs' for the page, English for app.log.
fn ocr_install_outcome_in(run: Result<u32, elevate::Failure>, lang: &str) -> Value {
    // the messages are in system.json (ocr.install.*); a test makes sure each is there
    let say = |id: &str, hex: &str| alogs_i18n::fill(&alogs_i18n::lookup(lang, id).unwrap_or_else(|| id.to_string()), &[("hex", &hex)]);
    let failed = |id: &str, hex: &str| json!({ "state": "failed", "message": say(id, hex) });
    // Dism.exe exits with the error itself: a Windows error number (740, 87 ...) or an HRESULT (0x800F0954 ...). Shown
    // as an HRESULT either way (740 is 0x800702E4), the form Microsoft's pages list them in
    let hresult = |code: u32| if code > 0xFFFF { code } else { 0x8007_0000 | code };
    let code = match run {
        Ok(0) => return json!({ "state": "installed", "restart": false }),
        Ok(3010) => return json!({ "state": "installed", "restart": true }),
        Err(elevate::Failure::Declined) => return json!({ "state": "declined", "message": say("ocr.install.declined", "") }),
        // not a declined prompt: failed, so the page offers Try again and the Settings path under it
        Err(elevate::Failure::NotStarted(code)) => return failed("ocr.install.failed.not_started", &format!("0x{:08X}", hresult(code))),
        Ok(code) => hresult(code),
    };
    let hex = format!("0x{code:08X}");
    match code {
        0x800F_0954 => failed("ocr.install.failed.managed", &hex),
        0x8024_402C | 0x8024_0438 | 0x8024_401C | 0x8007_2EE7 | 0x8007_2EFD | 0x8007_2EE2 => failed("ocr.install.failed.offline", &hex),
        0x800F_081F | 0x800F_0950 => failed("ocr.install.failed.no_files", &hex),
        // CBS_E_UNKNOWN_UPDATE: a feature name this Windows doesn't have (the PowerShell script's "exit 2")
        0x800F_080C => failed("ocr.install.failed.not_listed", &hex),
        // Microsoft's "Common Windows Update errors": the Windows Update service stopped or isn't running
        0x8007_0422 => failed("ocr.install.failed.update_off", &hex),
        // ERROR_ELEVATION_REQUIRED (Dism's 740): it ran, but not as administrator
        0x8007_02E4 => failed("ocr.install.failed.not_admin", &hex),
        // ERROR_FAIL_REBOOT_REQUIRED ("Restart the system to roll back changes made")
        0x8007_0BC9 => failed("ocr.install.failed.restart_first", &hex),
        _ => failed("ocr.install.failed.other", &hex),
    }
}

/// app.log's line for the install's outcome: its state and what the page said, so a failure's Windows error code
/// (0x800F0954...) is in the logs a player sends with Report a problem (collect_logs), the one thing there that says
/// why it failed; for an install, whether Windows wants a restart. Nothing from the player or the PC is in it.
fn ocr_install_log(outcome: &Value) -> String {
    let state = outcome["state"].as_str().unwrap_or("");
    match outcome["message"].as_str() {
        Some(message) => format!("English OCR: {state}: {message}"),
        None if outcome["restart"] == true => format!("English OCR: {state} (Windows wants a restart to finish)"),
        None => format!("English OCR: {state}"),
    }
}

/// The game's languages Windows has OCR for, by its feature-on-demand tag (as alogs-gamedata's gamewords::LANGS has
/// them; Vietnamese, Indonesian and Thai have none), with their English names.
const OCR_LANGUAGES: [(&str, &str); 9] = [
    ("zh-CN", "Chinese (Simplified)"), ("zh-TW", "Chinese (Traditional)"), ("ko-KR", "Korean"), ("ja-JP", "Japanese"),
    ("ru-RU", "Russian"), ("de-DE", "German"), ("fr-FR", "French"), ("es-ES", "Spanish"), ("pt-PT", "Portuguese"),
];

/// A wanted OCR language's (tag, name) when it is one of OCR_LANGUAGES; None for English or anything else.
fn ocr_language_of(tag: Option<&str>) -> Option<(&'static str, &'static str)> {
    let t = tag?.trim();
    OCR_LANGUAGES.iter().find(|(o, _)| o.eq_ignore_ascii_case(t)).copied()
}

/// [`ocr_install_command`] for one of OCR_LANGUAGES (`tag` only ever comes from that list).
fn ocr_install_command_for(tag: &str) -> (PathBuf, String) {
    (elevate::system_program("Dism.exe"), format!("/Online /Add-Capability /CapabilityName:Language.OCR~~~{tag}~0.0.1.0 /NoRestart"))
}

/// [`ocr_install_outcome_in`] for another language's OCR, named `name` in the message (in `lang`, aLogs' language).
/// It is optional (aLogs' own models read the game's screens without it), so a failure says its error code alone;
/// app.log has the English outcome with its reason.
fn ocr_install_outcome_lang(run: Result<u32, elevate::Failure>, lang: &str, name: &str) -> Value {
    let say = |id: &str, hex: &str| alogs_i18n::fill(&alogs_i18n::lookup(lang, id).unwrap_or_else(|| id.to_string()), &[("language", &name), ("hex", &hex)]);
    let hresult = |code: u32| if code > 0xFFFF { code } else { 0x8007_0000 | code };
    match run {
        Ok(0) => json!({ "state": "installed", "restart": false }),
        Ok(3010) => json!({ "state": "installed", "restart": true }),
        Err(elevate::Failure::Declined) => json!({ "state": "declined", "message": say("ocr.install.lang.declined", "") }),
        Err(elevate::Failure::NotStarted(code)) | Ok(code) => {
            json!({ "state": "failed", "message": say("ocr.install.lang.failed", &format!("0x{:08X}", hresult(code))) })
        }
    }
}

/// The DPS Meter page's "Install English OCR" (shown only when status.json says Windows OCR isn't English). Windows
/// asks for admin approval, then adds it, which can take several minutes: on a worker thread, so the window keeps
/// going (the page shows it working). Once it's in, the meter restarts, so its OCR helper (which picks its language
/// as it starts) reads English; the warning goes when the new meter's status says so. Sanctum Helper, which builds
/// its Windows OCR engine as it starts, restarts too when it runs.
///
/// `language`: with the game in another language, the OCR the meter asks for (status.json's ocr.wanted, "ja-JP"):
/// that language's OCR instead, by the same name pattern. Only the game's languages Windows has OCR for are taken
/// (OCR_LANGUAGES); anything else installs English, as without it.
#[tauri::command(async)]
fn install_english_ocr(app: AppHandle, language: Option<String>, language_name: Option<String>) -> Value {
    let wanted = ocr_language_of(language.as_deref());
    let (program, arguments) = match wanted {
        Some((tag, _)) => ocr_install_command_for(tag),
        None => ocr_install_command(),
    };
    // app.log in English (the language's English name), the page in aLogs' language
    let english = wanted.map_or("English", |w| w.1);
    app_log(&format!("{english} OCR: install pressed (Windows asks for admin approval)"));
    let run = elevate::run_as_admin(&program, &arguments);
    app_log(&ocr_install_log(&ocr_install_outcome_in(run, "en")).replace("English OCR", &format!("{english} OCR")));
    let outcome = match wanted {
        None => ocr_install_outcome(run),
        // its name as the page gave it (in aLogs' language), else its English one
        Some((_, en)) => ocr_install_outcome_lang(run, alogs_i18n::language(), language_name.as_deref().filter(|n| !n.trim().is_empty()).unwrap_or(en)),
    };
    if outcome["state"] == "installed" {
        stop_meter_inner(&app.state::<Meter>());
        let _ = ensure_meter(&app);
        sanctum::restart(&app, &read_settings());
    }
    outcome
}

/// Brings the main window back (tray click, its Open, or aLogs started again while it runs). app.log says why and how
/// it went, so a report shows whether a window that "won't open from the tray" was ever asked to (12 Nov report).
fn show_main(app: &AppHandle, why: &str) {
    // the window, not the webview window: once the Site tab adds its view (site.rs, add_child) the main window holds two
    // webviews, and get_webview_window("main") no longer finds it - Open from the tray then did nothing at all (12 and
    // 14 Nov: "open asked (tray icon click), but there is no main window", after closing to the tray)
    let Some(window) = app.get_window("main") else {
        app_log(&format!("window: open asked ({why}), but there is no main window"));
        return;
    };
    let errors: Vec<String> = [("show", window.show()), ("unminimize", window.unminimize()), ("focus", window.set_focus())]
        .into_iter()
        .filter_map(|(step, r)| r.err().map(|e| format!("{step}: {e}")))
        .collect();
    let visible = window.is_visible().map_or("unknown".to_string(), |v| v.to_string());
    app_log(&format!("window: opened ({why}); visible {visible}{}", if errors.is_empty() { String::new() } else { format!("; failed: {}", errors.join(", ")) }));
}

fn main() {
    // the one admin step left of controller blocking: removing the old driver (the app runs itself elevated for it,
    // once; so does the uninstaller)
    let args: Vec<String> = std::env::args().collect();
    if let Some(at) = args.iter().position(|a| a == "--hidhide") {
        std::process::exit(hidhide::admin_task(&args[at + 1..]));
    }
    let mut context = tauri::generate_context!();
    // an update installing: only the small "Updating aLogs" window (run from a copy outside the install folder)
    if let Some(at) = args.iter().position(|a| a == "--update-splash") {
        context.config_mut().app.windows.clear();
        update::splash(context, args[at + 1..].to_vec());
        return;
    }
    if let Some(at) = args.iter().position(|a| a == "--install-splash") {
        context.config_mut().app.windows.clear();
        update::install_splash(context, args[at + 1..].to_vec());
        return;
    }
    let minimized = std::env::args().any(|a| a == "--minimized");
    // plug-in developer mode, for this launch only (a shortcut's Target: alogs-app.exe --dev-plugins): unsigned plug-ins from
    // %LOCALAPPDATA%\aLogs\plugins-dev load, and nothing is sent to the leaderboards (plugin_host.rs)
    plugin_host::set_dev_mode(args.iter().any(|a| a == "--dev-plugins"));
    tauri::Builder::default()
        // opening aLogs while it runs (hidden in the tray, say) shows that window instead of nothing happening (1 Nov:
        // "I can't get aLogs to appear again even though it's running"); registered first, as the plugin asks
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| show_main(app, "aLogs started again")))
        .manage(Meter { child: Mutex::new(None), quitting: AtomicBool::new(false), stopping: Default::default() })
        .manage(sanctum::Sanctum::new())
        .manage(update::Pending::default())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .invoke_handler({
            let handler: Box<dyn Fn(tauri::ipc::Invoke<tauri::Wry>) -> bool + Send + Sync> = Box::new(tauri::generate_handler![
            accounts::accounts_view, accounts::account_signed_in, accounts::account_name, accounts::account_choose, accounts::account_off, accounts::account_sign_out, accounts::account_forget, accounts::account_switch, accounts::account_auto, accounts::character_renamed,
            get_settings, save_settings, notice_spot, get_status, open_target, capture_switch, set_capture_switch, capture_pad_held, capture_pad_icons, capture_choose_icon,
            auth::auth_listen_start, auth::auth_listen_wait, auth::auth_listen_cancel, auth::auth_window_open, auth::auth_window_close, controller_driver_state, remove_controller_driver, decline_controller_driver_removal, send_character_dispute, character_link, collect_logs, report_sent, photos::game_photos, photos::photos_stamp, photos::photos_wait, site::site_view,
            install_english_ocr,
            languages::i18n_catalogue,
            network::network_state,
            history::history_view, history::history_stamp, history::history_space, history::history_switch, history::history_delete, history::history_delete_all, history::history_delete_part, history::history_older, history::history_keep_days, history::history_export, history::history_open_folder, history::history_copy,
            history::history_open_site, history::history_pick_folder, history::history_move, history::history_moving, history::history_move_stop, history::history_boss_picture,
            history::site::history_site_look, history::site::history_site_get, history::site::history_site_at, history::site::history_site_stop, history::site::history_site_asked,
            my_aniimo::my_aniimo_view, my_aniimo::my_aniimo_stamp, my_aniimo::my_aniimo_switch, my_aniimo::my_aniimo_walk, my_aniimo::my_aniimo_forget,
            plugins::plugins,
            plugin_host::plugin_hosting, plugin_host::plugin_lights, plugin_host::plugin_open_folder, plugin_host::plugin_notes, plugin_host::plugin_update, plugin_host::plugin_check, plugin_host::plugin_state, plugin_host::plugin_viewing, plugin_host::plugin_command, plugin_host::plugin_save,
            elevated_session::elevation_state, elevated_session::elevate_helpers,
            dev::dev_state, dev::dev_set, dev::dev_persistent, dev::dev_feedback_set, dev::dev_feedback_sent,
            sanctum::sanctum_state, sanctum::sanctum_save, sanctum::sanctum_command,
            sanctum::sanctum_layout_image, sanctum::sanctum_render_layout, sanctum::sanctum_icon, sanctum::sanctum_build_maps,
            update::update_state, update::check_update, update::install_update, update::install_update_later,
            update::build_number, update::build_label
            ]);
            // the names of the page's last calls, for the line app.log gets when the window stops answering
            move |invoke| {
                watchdog::command(invoke.message.command());
                handler(invoke)
            }
        })
        .setup(move |app| {
            app_log(&format!("window: aLogs started{}", if minimized { " (in the tray)" } else { "" }));
            watchdog::start(app.handle().clone());
            history::start(app.handle().clone());
            if is_new_install(&data_dir()) {
                let _ = write_setting("/leaderboard/automation", json!(true));
            }
            // sent diagnostic zips past the days chosen (diagnostics.rs)
            diagnostics::prune(&data_dir().join("diagnostics"), diagnostics::keep_days(&read_settings()), now_secs());
            languages::apply_settings(None, &read_settings(), false);   // the tray's text in the app's language
            let show = MenuItem::with_id(app, "show", alogs_i18n::t("tray.open"), true, None::<&str>)?;
            let quit = MenuItem::with_id(app, "quit", alogs_i18n::t("tray.quit"), true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&show, &quit])?;
            app.manage(languages::TrayText { items: Mutex::new(vec![(show.clone(), "tray.open"), (quit.clone(), "tray.quit")]) });
            TrayIconBuilder::with_id("main")
                .icon(app.default_window_icon().cloned().expect("app icon"))
                .tooltip(FULL_NAME)
                .menu(&menu)
                .show_menu_on_left_click(false)
                .on_menu_event(|app, event| match event.id.as_ref() {
                    "show" => show_main(app, "tray menu Open"),
                    "quit" => quit_app(app),
                    _ => {}
                })
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = event {
                        show_main(tray.app_handle(), "tray icon click");
                    }
                })
                .build(app)?;
            accounts::at_start();   // before the meter: each game account's own sign-in
            dev::start();       // before anything a Dev switch guards, and before the meter reads them
            set_priority(None, &read_settings());
            overlay_button::start(app.handle().clone());   // the on/off button over the game: made when the game is found
            // 1 Dec: everything that watches the game comes with it (game_gate): the button (its window, mouse hook and
            // hotkey), the shared capture and audio cues, the meter and Sanctum Helper all start at the first look that
            // finds the game's window; with no game, nothing of them runs.
            update::at_start(app.handle());      // an update set for "next time aLogs opens" installs before the meter starts
            checklist::start();   // a plug-in's marks and the checklist on the site
            plugin_host::start(app.handle());   // which copy of each plug-in runs, before Sanctum Helper is started
            sanctum::share_settings(&read_settings());
            gpu_capture::apply_settings(&read_settings());
            update::start(app.handle());
            languages::start(app.handle().clone());   // "Use the game's language": follows it when it changes in the game
            // aLogs' old controller driver (hidhide.rs): looked for once, off the window's thread; the page asks
            std::thread::spawn(hidhide::at_start);
            let handle = app.handle().clone();
            std::thread::spawn(move || {
                loop {
                    if handle.state::<Meter>().quitting.load(Ordering::SeqCst) {
                        break;
                    }
                    look_for_game(&handle);
                    std::thread::sleep(std::time::Duration::from_millis(game_gate::CHECK_MS));
                }
            });
            if let Some(window) = app.get_window("main") {
                scale::fit(&window);
            }
            if minimized {
                if let Some(window) = app.get_window("main") {
                    let _ = window.hide();
                    app_log("window: started in the tray (with Windows)");
                }
            }
            Ok(())
        })
        .on_window_event(|window, event| {
            if matches!(event, WindowEvent::Resized(_) | WindowEvent::ScaleFactorChanged { .. }) {
                scale::fit(window);
            }
            if let WindowEvent::CloseRequested { api, .. } = event {
                let to_tray = read_settings().pointer("/app/close_to_tray").and_then(Value::as_bool).unwrap_or(true);
                if to_tray {
                    api.prevent_close();
                    let hidden = window.hide();
                    app_log(&format!("window: closed to the tray{}", hidden.err().map_or(String::new(), |e| format!("; hide failed: {e}"))));
                } else {
                    api.prevent_close();
                    quit_app(window.app_handle());
                }
            }
        })
        .run(context)
        .expect("error while running the app");
}


#[cfg(test)]
mod open_target_tests {
    #[test]
    fn only_the_live_map_on_this_pc_opens_over_plain_http() {
        assert!(super::is_local_page("http://localhost:47615/"));
        assert!(super::is_local_page("http://localhost:47624/"));
        for url in ["http://localhost:47615", "http://localhost:/", "http://localhost:47615/x", "http://localhost:47615/?code=a",
            "http://example.com:47615/", "http://192.168.1.2:47615/", "http://localhost:123456/", "file:///C:/x"] {
            assert!(!super::is_local_page(url), "{url}");
        }
    }
}

#[cfg(test)]
mod new_install_tests {
    use alogs_protocol::settings;

    #[test]
    fn automation_starts_on_in_a_new_install_only() {
        let dir = std::env::temp_dir().join(format!("alogs-new-install-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        assert!(super::is_new_install(&dir), "no folder yet");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("app.log"), "window: aLogs started").unwrap();
        assert!(super::is_new_install(&dir), "the app's own first line is no sign of an older one");
        for old in ["status.json", "settings.json"] {
            std::fs::write(dir.join(old), "{}").unwrap();
            assert!(!super::is_new_install(&dir), "{old}");
            std::fs::remove_file(dir.join(old)).unwrap();
        }
        let _ = std::fs::remove_dir_all(&dir);
        // what the meter makes of it: nothing before the player sends records, then everything Automation does by default
        let read = |text: &str| settings::load_from(Some(text));
        assert!(!settings::automation(&read(r#"{"leaderboard": {"automation": true}}"#), None));
        assert!(settings::automation(&read(r#"{"leaderboard": {"automation": true, "submit": true}}"#), Some("egg_auto_next")));
        // an install from before without the key: off, as it was
        assert!(!settings::automation(&read(r#"{"leaderboard": {"submit": true}}"#), None));
    }
}

#[cfg(test)]
mod egg_case_tests {
    use super::{egg_case_files, fs};
    use serde_json::json;

    #[test]
    fn the_display_case_goes_with_a_report_only_with_diagnostic_mode_on() {
        let logs = std::env::temp_dir().join(format!("alogs-app-egg-case-{}", std::process::id()));
        let on = json!({ "app": { "diagnostic_mode": true } });
        assert!(egg_case_files(&logs, &on).is_empty(), "there may be none");
        fs::create_dir_all(logs.join("egg_case")).unwrap();
        for name in ["02.jpg", "steps.txt", "01.jpg"] {
            fs::write(logs.join("egg_case").join(name), name).unwrap();
        }
        assert!(egg_case_files(&logs, &json!({})).is_empty());
        assert!(egg_case_files(&logs, &json!({ "app": { "diagnostic_mode": false } })).is_empty());
        let names: Vec<String> = egg_case_files(&logs, &on).into_iter().map(|f| f.0).collect();
        assert_eq!(names, ["egg_case/steps.txt", "egg_case/01.jpg", "egg_case/02.jpg"]);
        let _ = fs::remove_dir_all(&logs);
    }
}

#[cfg(test)]
mod scrub_tests {
    use super::Scrubber;

    #[test]
    fn user_folder_with_escaped_letters_is_scrubbed() {
        let s = Scrubber::new();
        let line = r#"{"player_log": "C:\Users\Jo\u00e3o\AppData\LocalLow\Aniimo\Player.log"}"#;
        let out = s.clean(line);
        assert!(!out.contains("Jo") && !out.contains("00e3"), "{out}");
        assert!(out.contains("<user>"), "{out}");
        assert_eq!(s.clean(r"C:\Users\Ana\x"), r"C:\Users\<user>\x");
    }

    /// A frozen window's line reaches the report whole: its long function names aren't taken for sign-in tokens,
    /// while the lines around it (and the line's own start) are still cleaned.
    #[test]
    fn freeze_line_keeps_its_call_stack() {
        let s = Scrubber::new();
        let stack = "win32u.dll+0x9a84 (NtUserMsgWaitForMultipleObjectsEx) < alogs-app.exe+0x1f3c20 < ntdll.dll+0x5aa58 (RtlUserThreadStart)";
        let token = "a".repeat(40);
        let text = format!(
            "1.000 sign-in {token}\n2.000 window: not answering for 5 s. The page's last calls: collect_logs 0.4 s ago. {}{stack}\n3.000 again {token}\n",
            crate::watchdog::STACK_MARK
        );
        let out = s.clean(&text);
        assert!(out.contains(stack), "{out}");
        assert!(!out.contains(&token), "{out}");
        assert_eq!(out.lines().count(), 3, "{out}");
    }
}

/// The English OCR install, built but never run (running it changes Windows): the exact program and arguments Windows
/// runs as administrator, and what each outcome tells the player. (The admin prompt itself: elevate.rs's tests.)
#[cfg(test)]
mod ocr_install_tests {
    use super::elevate::Failure;
    use super::{ocr_install_command, ocr_install_command_for, ocr_install_log, ocr_language_of};

    /// The outcome in English (what these tests read; another test may set the process's language meanwhile).
    fn ocr_install_outcome(run: Result<u32, Failure>) -> serde_json::Value {
        super::ocr_install_outcome_in(run, "en")
    }

    /// Every message is in system.json, in English and in every language that has it (never its id): the English
    /// OCR's, and another language's with its name in it (never the placeholder).
    #[test]
    fn every_message_is_in_the_catalogue() {
        let runs = [Err(Failure::Declined), Err(Failure::NotStarted(2)), Ok(0x800F_0954), Ok(0x8024_402C), Ok(0x800F_081F),
            Ok(0x800F_080C), Ok(0x8007_0422), Ok(740), Ok(0x8007_0BC9), Ok(0x8000_4005)];
        for (lang, _) in alogs_i18n::LANGUAGES {
            for run in runs {
                let message = super::ocr_install_outcome_in(run, lang)["message"].as_str().unwrap().to_string();
                assert!(!message.starts_with("ocr.install."), "{lang}: {message}");
                let other = super::ocr_install_outcome_lang(run, lang, "日本語")["message"].as_str().unwrap().to_string();
                assert!(!other.starts_with("ocr.install.") && other.contains("日本語") && !other.contains('{'), "{lang}: {other}");
            }
        }
    }

    /// The game's language's OCR: only a tag of the list (status.json is a file anyone can write), English otherwise,
    /// by the same name pattern as English's.
    #[test]
    fn only_the_games_ocr_languages_install() {
        assert_eq!(ocr_language_of(Some("ja-JP")), Some(("ja-JP", "Japanese")));
        assert_eq!(ocr_language_of(Some("zh-cn")), Some(("zh-CN", "Chinese (Simplified)")));
        assert_eq!(ocr_language_of(Some("en-US")), None);
        assert_eq!(ocr_language_of(Some("th-TH")), None);
        assert_eq!(ocr_language_of(Some("ja-JP~~~x /Quiet")), None);
        assert_eq!(ocr_language_of(None), None);
        let (program, arguments) = ocr_install_command_for("ja-JP");
        assert_eq!(program, ocr_install_command().0);
        assert_eq!(arguments, "/Online /Add-Capability /CapabilityName:Language.OCR~~~ja-JP~0.0.1.0 /NoRestart");
    }

    #[test]
    fn command_is_windows_own_installer_adding_english_ocr() {
        let (program, arguments) = ocr_install_command();
        // Windows' own Dism.exe by its full path: nothing looked up along PATH runs as administrator, and no script
        assert!(program.is_absolute() && program.is_file(), "{program:?}");
        assert_eq!(program.file_name().unwrap(), "Dism.exe");
        assert!(program.parent().unwrap().file_name().unwrap().eq_ignore_ascii_case("System32"), "{program:?}");
        // the running Windows, one feature added: English OCR, by the name Microsoft's pages give an OCR language
        assert_eq!(arguments, "/Online /Add-Capability /CapabilityName:Language.OCR~~~en-US~0.0.1.0 /NoRestart");
        // never a restart of the PC, asked or unasked: /NoRestart is there, and /Quiet (which restarts without it) isn't
        assert!(arguments.split(' ').any(|a| a == "/NoRestart"));
        assert!(!arguments.to_ascii_lowercase().contains("/quiet"));
        assert!(!arguments.to_ascii_lowercase().contains("remove"));
        println!("as administrator: {} {arguments}", program.display());
    }

    #[test]
    fn outcomes() {
        assert_eq!(ocr_install_outcome(Ok(0))["state"], "installed");
        assert_eq!(ocr_install_outcome(Ok(0))["restart"], false);
        assert_eq!(ocr_install_outcome(Ok(3010))["restart"], true);
        let declined = ocr_install_outcome(Err(Failure::Declined));
        assert_eq!(declined["state"], "declined");
        assert!(declined["message"].as_str().unwrap().contains("declined"));
        // a managed PC's update server, offline: the error code, and in plain words what it means
        let managed = ocr_install_outcome(Ok(0x800F_0954));
        assert_eq!(managed["state"], "failed");
        assert!(managed["message"].as_str().unwrap().contains("0x800F0954"), "{managed}");
        assert!(ocr_install_outcome(Ok(0x8024_402C))["message"].as_str().unwrap().contains("internet"));
        assert!(ocr_install_outcome(Ok(0x8000_4005))["message"].as_str().unwrap().contains("0x80004005"));
        // in plain words: Windows Update's service off, a restart Windows needs first, no such feature on this Windows
        let message = |code: u32| ocr_install_outcome(Ok(code))["message"].as_str().unwrap().to_string();
        assert!(message(0x8007_0422).contains("0x80070422") && message(0x8007_0422).contains("Windows Update service is turned off"));
        assert!(message(0x8007_0BC9).contains("restart"));
        assert!(message(0x800F_080C).contains("0x800F080C") && message(0x800F_080C).contains("doesn't list English OCR"));
        // Dism.exe's own small error numbers read as the same errors: 740 (it wasn't run as administrator) is
        // 0x800702E4, 87 (a wrong argument) 0x80070057. An exit code of 2 is no longer "Windows Update doesn't offer it"
        assert!(message(740).contains("0x800702E4") && message(740).contains("administrator"));
        assert_eq!(message(740), message(0x8007_02E4));
        assert!(message(87).contains("0x80070057"));
        assert!(message(2).contains("0x80070002") && !message(2).contains("offer"));
        assert_eq!(ocr_install_outcome(Ok(1223))["state"], "failed", "only the prompt's own answer is 'declined'");
    }

    /// The cases the PowerShell version got wrong before it was fixed, and the one it needed a second path for: a
    /// failure to start is never "declined" (the button then said "press it again" for good), and it says its error.
    #[test]
    fn not_started_is_failed_with_its_error() {
        // ERROR_NO_ASSOCIATION, as a verb Windows lacks gives; ERROR_FILE_NOT_FOUND, no Dism.exe
        for (code, hex) in [(1155, "0x80070483"), (2, "0x80070002")] {
            let outcome = ocr_install_outcome(Err(Failure::NotStarted(code)));
            assert_eq!(outcome["state"], "failed", "{outcome}");
            let message = outcome["message"].as_str().unwrap();
            assert!(message.contains(hex) && message.contains("couldn't start its installer") && !message.contains("declined"), "{message}");
        }
    }

    #[test]
    fn log_line_has_the_error() {
        // app.log (in Report a problem's logs): the error code a failure gives, not only "failed"
        let managed = ocr_install_log(&ocr_install_outcome(Ok(0x800F_0954)));
        assert!(managed.starts_with("English OCR: failed: ") && managed.contains("0x800F0954"), "{managed}");
        assert!(ocr_install_log(&ocr_install_outcome(Ok(0x8000_4005))).contains("0x80004005"));
        assert!(ocr_install_log(&ocr_install_outcome(Err(Failure::Declined))).starts_with("English OCR: declined: "));
        assert!(ocr_install_log(&ocr_install_outcome(Err(Failure::NotStarted(2)))).starts_with("English OCR: failed: Windows couldn't install English OCR (error 0x80070002: "));
        assert_eq!(ocr_install_log(&ocr_install_outcome(Ok(0))), "English OCR: installed");
        assert_eq!(ocr_install_log(&ocr_install_outcome(Ok(3010))), "English OCR: installed (Windows wants a restart to finish)");
    }
}

/// General › Priority: Lower, Normal and Higher give what they say; not chosen gives lower (B8). (14 Nov: the Dev
/// switch priority-game-first is retired, so there's one answer for each.)
#[cfg(test)]
mod priority_tests {
    use super::priority_class;
    use serde_json::json;
    use windows_sys::Win32::System::Threading::{ABOVE_NORMAL_PRIORITY_CLASS, BELOW_NORMAL_PRIORITY_CLASS, NORMAL_PRIORITY_CLASS};

    #[test]
    fn each_choice_is_what_it_says() {
        let class = |p: serde_json::Value| priority_class(&json!({ "app": { "priority": p } }));
        assert_eq!(class(json!("low")), Some(BELOW_NORMAL_PRIORITY_CLASS));
        assert_eq!(class(json!("normal")), Some(NORMAL_PRIORITY_CLASS));
        assert_eq!(class(json!("high")), Some(ABOVE_NORMAL_PRIORITY_CLASS), "Higher is above normal");
        assert_eq!(class(json!("")), Some(BELOW_NORMAL_PRIORITY_CLASS));
        assert_eq!(priority_class(&json!({})), Some(BELOW_NORMAL_PRIORITY_CLASS));
        assert_eq!(priority_class(&json!(null)), Some(BELOW_NORMAL_PRIORITY_CLASS));
    }

    #[test]
    fn the_log_names_them() {
        assert_eq!(super::priority_name(BELOW_NORMAL_PRIORITY_CLASS), "below normal");
        assert_eq!(super::priority_name(NORMAL_PRIORITY_CLASS), "normal");
        assert_eq!(super::priority_name(ABOVE_NORMAL_PRIORITY_CLASS), "above normal");
        assert_eq!(super::priority_name(0), "something else");   // what Windows answers when it can't say
    }
}

/// The update check and photo uploads waiting out a fight: what counts as a fight, and how long work is put off for one.
#[cfg(test)]
mod fight_wait_tests {
    use super::{fight_in, FightWait, AFTER_FIGHT_S};
    use serde_json::json;

    const NOW: f64 = 1_800_000_000.0;

    #[test]
    fn a_fight_is_what_the_meter_says_now() {
        let fight = json!({ "boss": "x", "seconds": 12 });
        assert!(fight_in(&json!({ "time": NOW - 1.0, "fight": fight }), NOW));
        assert!(!fight_in(&json!({ "time": NOW - 1.0, "fight": null }), NOW));
        assert!(!fight_in(&json!({ "time": NOW - 1.0 }), NOW));
        // reading the Battle Data just after one counts too
        assert!(fight_in(&json!({ "time": NOW, "fight": null, "auto_battle_data": true }), NOW));
        assert!(!fight_in(&json!({ "time": NOW, "fight": null, "auto_battle_data": false }), NOW));
        // a meter that stopped mid-fight left the file saying "fight": not believed after 10 s
        assert!(fight_in(&json!({ "time": NOW - 9.0, "fight": fight }), NOW));
        assert!(!fight_in(&json!({ "time": NOW - 11.0, "fight": fight }), NOW));
        assert!(!fight_in(&json!({ "time": NOW - 3600.0, "fight": fight, "auto_battle_data": true }), NOW));
        // no file, a broken one, one without a time: no fight
        assert!(!fight_in(&json!(null), NOW));
        assert!(!fight_in(&json!({ "fight": fight }), NOW));
        assert!(!fight_in(&json!([1, 2]), NOW));
        assert!(!fight_in(&json!({ "time": "soon", "fight": fight }), NOW));
    }

    #[test]
    fn off_never_waits() {
        let mut wait = FightWait::new();
        for now in 0..5000 {
            assert_eq!(wait.ask(false, true, now, 600), (false, None), "{now}");
            assert!(!wait.waiting());
        }
    }

    #[test]
    fn no_fight_no_wait() {
        let mut wait = FightWait::new();
        for now in (0..5000).step_by(5) {
            assert_eq!(wait.ask(true, false, now, 600), (false, None), "{now}");
        }
    }

    #[test]
    fn waits_through_the_fight_and_a_little_after() {
        let mut wait = FightWait::new();
        // a 90 s fight, asked every 5 s from 1000
        for now in (1000..1090).step_by(5) {
            assert_eq!(wait.ask(true, true, now, 600), (true, None), "{now}");
            assert!(wait.waiting());
        }
        // over (last seen at 1085): still waiting until AFTER_FIGHT_S has gone by
        for now in (1090..1085 + AFTER_FIGHT_S).step_by(5) {
            assert_eq!(wait.ask(true, false, now, 600), (true, None), "{now}");
        }
        // then it goes, and says how long it was put off
        assert_eq!(wait.ask(true, false, 1085 + AFTER_FIGHT_S, 600), (false, Some(85 + AFTER_FIGHT_S)));
        assert!(!wait.waiting());
        assert_eq!(wait.ask(true, false, 1200, 600), (false, None), "said once");
    }

    #[test]
    fn the_next_boss_within_the_gap_keeps_it_waiting() {
        let mut wait = FightWait::new();
        assert!(wait.ask(true, true, 0, 600).0);
        assert!(wait.ask(true, false, 20, 600).0, "between two bosses");
        assert!(wait.ask(true, true, 25, 600).0);
        assert!(wait.ask(true, false, 50, 600).0, "counted from the second one");
        assert_eq!(wait.ask(true, false, 55, 600), (false, Some(55)));
    }

    #[test]
    fn never_longer_than_the_ceiling() {
        // a status that says "fight" for an hour: 600 s and it goes
        let mut wait = FightWait::new();
        let mut went = None;
        for now in (0..3600).step_by(5) {
            let (hold, ended) = wait.ask(true, true, now, 600);
            if !hold {
                went = Some((now, ended));
                break;
            }
        }
        assert_eq!(went, Some((600, Some(600))));
        // the work that comes after it gets its own wait, with the same ceiling
        assert_eq!(wait.ask(true, true, 605, 600), (true, None));
        assert_eq!(wait.ask(true, true, 1204, 600), (true, None));
        assert_eq!(wait.ask(true, true, 1205, 600), (false, Some(600)));
    }

    #[test]
    fn turned_off_mid_wait_it_goes_at_once() {
        let mut wait = FightWait::new();
        assert!(wait.ask(true, true, 100, 600).0);
        assert_eq!(wait.ask(false, true, 130, 600), (false, Some(30)));
        assert_eq!(wait.ask(false, true, 135, 600), (false, None));
    }

    #[test]
    fn the_clock_it_runs_on_does_not_go_back() {
        let (a, b) = (super::steady_secs(), super::steady_secs());
        assert!(b >= a && a < 3600, "seconds since the first call, not Windows' time: {a} {b}");
    }
}

/// aLogs rests while Aniimo isn't running (1 Dec): what runs in each phase, the meter's start and stop, and what the
/// pages are told meanwhile.
#[cfg(test)]
mod rest_tests {
    use super::game_gate::{Gate, Phase, GAME_GONE_GRACE_MS};
    use super::{apply_plan, meter_wanted, plan, resting_status, Plan};
    use serde_json::json;

    #[test]
    fn each_phase_runs_what_it_should() {
        assert_eq!(plan(Phase::Resting), Plan { button: false, capture: false, audio: false });
        assert_eq!(plan(Phase::Playing), Plan { button: true, capture: true, audio: true });
        // the game just went: the button and its hooks at once, the capture and audio after the grace
        assert_eq!(plan(Phase::Grace), Plan { button: false, capture: true, audio: true });
    }

    /// aLogs started without the game: its first look finds nothing, and nothing that watches the PC is set up (no
    /// button window, no mouse hook, no capture or audio thread, so no shared mappings).
    #[test]
    fn starting_without_the_game_sets_up_nothing() {
        let mut gate = Gate::new();
        let phase = gate.observe(false, 0);
        assert_eq!(phase, Phase::Resting);
        apply_plan(&plan(phase));
        assert!(!super::overlay_button::running(), "no button thread (window, timers, hotkey)");
        assert_eq!(super::overlay_button::hooks(), 0, "no mouse hook");
        assert!(!super::capture::running(), "no capture thread or mapping");
        assert!(!super::audio::running(), "no audio thread or mapping");
        assert_eq!(meter_wanted(true, phase), Err("no game: it starts with Aniimo"));
    }

    #[test]
    fn the_meter_runs_with_the_game_and_its_switch() {
        assert_eq!(meter_wanted(true, Phase::Playing), Ok(()));
        assert_eq!(meter_wanted(true, Phase::Grace), Ok(()), "a quick restart of the game loses nothing");
        assert!(meter_wanted(true, Phase::Resting).is_err());
        assert_eq!(meter_wanted(false, Phase::Playing), Err("it was switched off"));
        // found, gone, back within the minute: never stopped; gone a whole minute: stopped
        let mut gate = Gate::new();
        let wanted = |gate: &mut Gate, found, at| meter_wanted(true, gate.observe(found, at)).is_ok();
        assert!(!wanted(&mut gate, false, 0));
        assert!(wanted(&mut gate, true, 2_000));
        assert!(wanted(&mut gate, false, 4_000));
        assert!(wanted(&mut gate, true, 40_000));
        assert!(wanted(&mut gate, false, 42_000));
        assert!(wanted(&mut gate, false, 42_000 + GAME_GONE_GRACE_MS - 1));
        assert!(!wanted(&mut gate, false, 42_000 + GAME_GONE_GRACE_MS));
    }

    #[test]
    fn the_pages_hear_waiting_for_aniimo() {
        // what the last meter wrote before it stopped: its plug-ins on
        let left = json!({ "time": 1.0, "plugins": {
            "dps": { "on": true, "state": "on", "why": "" },
            "leaderboards": { "on": false, "state": "off", "why": "" },
            "broken": { "on": true, "state": "failed", "why": "stopped after repeated errors" } } });
        let mut status = left.clone();
        resting_status(&mut status, false, true, Phase::Resting);
        assert_eq!(status["waiting_for_game"], true);
        assert_eq!(status["game_found"], false);
        assert_eq!(status["plugins"]["dps"]["state"], "waiting");
        assert!(status["plugins"]["dps"]["why"].as_str().unwrap().contains("Aniimo"));
        assert_eq!(status["plugins"]["leaderboards"]["state"], "off", "an off one stays off");
        assert_eq!(status["plugins"]["broken"]["state"], "failed", "a failure is still said");
        // running, switched off, or the game there: not waiting for it
        for (running, enabled, phase) in [(true, true, Phase::Playing), (false, false, Phase::Resting), (false, true, Phase::Playing), (false, true, Phase::Grace)] {
            let mut status = left.clone();
            resting_status(&mut status, running, enabled, phase);
            assert_eq!(status["waiting_for_game"], false, "{running} {enabled} {phase:?}");
            assert_eq!(status["plugins"], left["plugins"]);
        }
        let mut status = json!({});
        resting_status(&mut status, false, true, Phase::Playing);
        assert_eq!(status["game_found"], true);
    }
}
