//! "Let aLogs reach the game" (0.1.40): when the game runs as administrator, Windows (UIPI) keeps a normal aLogs from
//! sending it keys and clicks and from hearing its keyboard, so Sanctum Helper's hold key (Left Ctrl) and controller
//! button and the meter's automation (View Battle Data, Egg Heist's Next, holding inputs) do nothing. The Dashboard and
//! the Sanctum Helper page then say so (`elevation_state`), with the simplest fix (start the game normally) and a
//! button (`elevate_helpers`): one Windows admin prompt, after which only the meter and Sanctum Helper run elevated, for
//! this game session. This app and its window never do.
//!
//! The prompt starts alogs-meter.exe as the session's broker (`--elevated-broker`, alogs-meter's elevated.rs); the
//! broker starts and stops the meter and Sanctum Helper as this app asks, through two files in the data folder:
//! `elevated/request.json` (written here, every look) and `elevated/state.json` (the broker's, every half second).
//! While the session runs, ensure_meter and sanctum::ensure hand their starts and stops to it (`want_meter`,
//! `want_sanctum`) instead of starting the programs themselves. Everything else the programs share with this app is
//! created here and only opened by them (the stop event, the shared capture and audio, this process, the settings,
//! status, notices and command files), which an elevated process may do.
//!
//! The session ends (`keep_session`) when the game has gone (game_gate's minute after its window) or runs normally
//! again: the broker stops the two, and the next start of each is a normal one. Nothing stays elevated, and a
//! session never outlives this app (the broker ends with it).

use serde_json::{Value, json};
use std::path::PathBuf;
use std::sync::Mutex;
use std::sync::atomic::{AtomicI8, Ordering};

/// The session, as this app sees it.
#[derive(Clone, Debug, PartialEq)]
pub enum Session {
    Off,
    /// Windows' admin prompt is up.
    Prompting,
    /// The player said No on it.
    Declined,
    /// Windows couldn't start the broker: its error ("0x80070002").
    Failed(String),
    /// The broker runs: its process, and when it started (ms).
    Running { broker: u32, since: u64 },
    /// Asked to end: since when (ms).
    Ending { broker: u32, since: u64 },
}

/// What this app wants the broker to run.
#[derive(Clone, Debug, Default, PartialEq)]
struct Want {
    meter: Option<(Vec<(String, String)>, Option<PathBuf>)>,
    sanctum: Option<(Option<PathBuf>, bool)>,
}

static SESSION: Mutex<Session> = Mutex::new(Session::Off);
static WANT: Mutex<Want> = Mutex::new(Want { meter: None, sanctum: None });
/// The game's process runs as administrator: 1 yes, 0 no, -1 not known (no game window, or Windows won't say).
static GAME_ELEVATED: AtomicI8 = AtomicI8::new(-1);

/// A broker that hasn't written its state yet is given this long (ms).
const BROKER_START_MS: u64 = 10_000;
/// The broker's state counts as current for this long (it writes it every half second).
const STATE_FRESH_MS: u64 = 5_000;
/// An ending session waits at most this long for the broker to go (the meter may take 45 s to send its last record).
const ENDING_MAX_MS: u64 = 70_000;

fn now_ms() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64)
}

fn dir() -> PathBuf {
    crate::data_dir().join("elevated")
}

/// The button over the game's look at the game's process (overlay_button game_elevated), each time it finds the game's
/// window; None when there's no game window.
pub fn set_game_elevated(v: Option<bool>) {
    GAME_ELEVATED.store(v.map_or(-1, i8::from), Ordering::SeqCst);
}

pub fn game_elevated() -> Option<bool> {
    match GAME_ELEVATED.load(Ordering::SeqCst) {
        1 => Some(true),
        0 => Some(false),
        _ => None,
    }
}

pub fn session() -> Session {
    SESSION.lock().unwrap().clone()
}

fn set_session(s: Session) {
    *SESSION.lock().unwrap() = s;
}

/// Whether the notice shows: the game runs as administrator, the meter or Sanctum Helper is on, and no session runs
/// (it stays up while the prompt is up, and after a No or a failure, with a line saying so). Never while aLogs itself
/// runs as administrator: the meter, Sanctum Helper and every plug-in it starts are then elevated too and reach the
/// game already (two players were asked again and again on 13 Dec).
pub fn show_notice(game_elevated: Option<bool>, session: &Session, helpers_on: bool, app_elevated: bool) -> bool {
    !app_elevated && helpers_on && game_elevated == Some(true) && !matches!(session, Session::Running { .. } | Session::Ending { .. })
}

/// Whether this aLogs runs as administrator (started with Run as administrator, or from an elevated program). Read
/// once: a process's elevation never changes. False when Windows won't say.
pub fn app_elevated() -> bool {
    static ELEVATED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ELEVATED.get_or_init(|| {
        use windows::Win32::Foundation::{CloseHandle, HANDLE};
        use windows::Win32::Security::{GetTokenInformation, TokenElevation, TOKEN_ELEVATION, TOKEN_QUERY};
        use windows::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};
        unsafe {
            let mut token = HANDLE::default();
            if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token).is_err() {
                return false;
            }
            let mut info = TOKEN_ELEVATION::default();
            let mut len = 0u32;
            let ok = GetTokenInformation(token, TokenElevation, Some(&mut info as *mut _ as *mut _), std::mem::size_of::<TOKEN_ELEVATION>() as u32, &mut len).is_ok();
            let _ = CloseHandle(token);
            ok && info.TokenIsElevated != 0
        }
    })
}

/// Whether a running session goes on: while the game is there (or in game_gate's minute after its window went) and
/// not known to run normally.
pub fn keep_session(game_around: bool, game_elevated: Option<bool>) -> bool {
    game_around && game_elevated != Some(false)
}

/// Whether the broker is there, by its state file (written every half second) or, just after its start, by the time
/// it has had to write it.
pub fn broker_alive(state: &Value, started: u64, now: u64) -> bool {
    let time = state.get("time").and_then(Value::as_u64).unwrap_or(0);
    now.saturating_sub(time) < STATE_FRESH_MS || now.saturating_sub(started) < BROKER_START_MS
}

fn read_state() -> Value {
    std::fs::read_to_string(dir().join("state.json")).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or(Value::Null)
}

/// A session runs (or is ending): the meter and Sanctum Helper are the broker's to start and stop.
pub fn active() -> bool {
    matches!(session(), Session::Running { .. } | Session::Ending { .. })
}

fn runs(what: &str) -> bool {
    let s = read_state();
    active() && now_ms().saturating_sub(s.get("time").and_then(Value::as_u64).unwrap_or(0)) < STATE_FRESH_MS
        && s.pointer(&format!("/{what}/running")).and_then(Value::as_bool).unwrap_or(false)
}

/// The broker's meter runs.
pub fn meter_running() -> bool {
    runs("meter")
}

/// The broker's Sanctum Helper runs.
pub fn sanctum_running() -> bool {
    runs("sanctum")
}

/// Whether the meter is asked of the broker now.
pub fn meter_wanted() -> bool {
    WANT.lock().unwrap().meter.is_some()
}

pub fn sanctum_wanted() -> bool {
    WANT.lock().unwrap().sanctum.is_some()
}

/// The meter for the broker to run (its environment, a workspace build's `--res`), or None.
pub fn want_meter(spec: Option<(Vec<(String, String)>, Option<PathBuf>)>) {
    let changed = {
        let mut w = WANT.lock().unwrap();
        let changed = w.meter.is_some() != spec.is_some();
        w.meter = spec;
        changed
    };
    if changed {
        crate::app_log(&format!("elevated: meter {}", if meter_wanted() { "asked of the broker" } else { "to stop (told the broker)" }));
        write_request();
    }
}

/// Sanctum Helper for the broker to run (its `--assets`, `--dev`), or None.
pub fn want_sanctum(spec: Option<(Option<PathBuf>, bool)>) {
    let changed = {
        let mut w = WANT.lock().unwrap();
        let changed = w.sanctum.is_some() != spec.is_some();
        w.sanctum = spec;
        changed
    };
    if changed {
        crate::app_log(&format!("elevated: Sanctum Helper {}", if sanctum_wanted() { "asked of the broker" } else { "to stop (told the broker)" }));
        write_request();
    }
}

/// The request file: what should run, and whether the session ends. Written whole, then renamed.
fn write_request() {
    let end = matches!(session(), Session::Ending { .. });
    let w = WANT.lock().unwrap().clone();
    let j = json!({
        "time": now_ms(),
        "end": end,
        "meter": w.meter.as_ref().map(|(env, res)| json!({
            "env": env.iter().map(|(k, v)| (k.clone(), Value::String(v.clone()))).collect::<serde_json::Map<String, Value>>(),
            "res": res.as_ref().map(|r| r.to_string_lossy().into_owned()),
        })),
        "sanctum": w.sanctum.as_ref().map(|(assets, dev)| json!({
            "assets": assets.as_ref().map(|a| a.to_string_lossy().into_owned()),
            "dev": dev,
        })),
    });
    let d = dir();
    let _ = std::fs::create_dir_all(&d);
    let tmp = d.join("request.json.tmp");
    if std::fs::write(&tmp, j.to_string()).is_ok() {
        let _ = std::fs::rename(&tmp, d.join("request.json"));
    }
}

/// Each of the app's looks at the game (before the meter's and Sanctum Helper's): ends the session when it's no longer
/// needed, notices a broker that has gone, and keeps the request current.
pub fn tick(game_around: bool) {
    let now = now_ms();
    match session() {
        Session::Running { broker, since } => {
            if !broker_alive(&read_state(), since, now) {
                crate::app_log("elevated: the broker has gone; the meter and Sanctum Helper start normally again");
                set_session(Session::Off);
                *WANT.lock().unwrap() = Want::default();
                return;
            }
            if !keep_session(game_around, game_elevated()) {
                let why = if game_around { "the game runs normally now" } else { "the game has closed" };
                crate::app_log(&format!("elevated: ending the session ({why})"));
                set_session(Session::Ending { broker, since: now });
                // both told to finish now (the meter saves and sends what it has; Sanctum Helper saves), the broker ends
                // them if they don't
                crate::signal_meter_stop(true);
                crate::sanctum::quit_hosted();
            }
            write_request();
        }
        Session::Ending { since, .. } => {
            let state = read_state();
            let fresh = now.saturating_sub(state.get("time").and_then(Value::as_u64).unwrap_or(0)) < STATE_FRESH_MS;
            if !fresh || now.saturating_sub(since) > ENDING_MAX_MS {
                crate::app_log("elevated: session over; the meter and Sanctum Helper start normally from now on");
                set_session(Session::Off);
                *WANT.lock().unwrap() = Want::default();
                let _ = std::fs::remove_file(dir().join("request.json"));
            } else {
                write_request();
            }
        }
        // a new game run that isn't elevated: a No or a failure from before doesn't stay on screen
        Session::Declined | Session::Failed(_) if !game_around || game_elevated() == Some(false) => set_session(Session::Off),
        _ => {}
    }
}

/// The broker's command line: this app's process, its data folder and its LOCALAPPDATA (Sanctum Helper's folder is
/// there; the elevated side may run under another account when Windows asked for an administrator's password).
pub fn broker_params(app_pid: u32, data: &str, localappdata: Option<&str>) -> String {
    let mut p = format!("--elevated-broker --app-pid {app_pid} --data \"{data}\"");
    if let Some(l) = localappdata.filter(|l| !l.is_empty()) {
        p.push_str(&format!(" --localappdata \"{l}\""));
    }
    p
}

/// The notice's state for the pages: whether it shows, and the session.
#[tauri::command]
pub fn elevation_state() -> Value {
    let settings = crate::read_settings();
    let helpers_on = settings.pointer("/meter/enabled").and_then(Value::as_bool).unwrap_or(true) || crate::sanctum::enabled(&settings);
    let game_there = crate::game_gate::phase() == crate::game_gate::Phase::Playing;
    let s = session();
    json!({
        "show": game_there && show_notice(game_elevated(), &s, helpers_on, app_elevated()),
        "gameElevated": game_elevated(),
        "session": match &s {
            Session::Off => "off",
            Session::Prompting => "prompting",
            Session::Declined => "declined",
            Session::Failed(_) => "failed",
            Session::Running { .. } => "running",
            Session::Ending { .. } => "ending",
        },
        "error": match &s { Session::Failed(hex) => Value::String(hex.clone()), _ => Value::Null },
    })
}

/// The notice's button: Windows' admin prompt, once, for the broker; then the normal meter and Sanctum Helper stop and
/// the broker starts them elevated (the app's next look asks it). The page's new state.
#[tauri::command(async)]
pub fn elevate_helpers(app: tauri::AppHandle) -> Value {
    use tauri::Manager;
    // an elevated aLogs needs no broker: a page shown before this was known must not restart the meter for nothing
    if active() || app_elevated() {
        return elevation_state();
    }
    let Some(exe) = crate::meter_command(&app).map(|c| PathBuf::from(c.get_program())) else {
        crate::app_log("elevated: the meter's program isn't there; nothing to start");
        set_session(Session::Failed("0x80070002".into()));
        return elevation_state();
    };
    set_session(Session::Prompting);
    crate::app_log("elevated: \"Let aLogs reach the game\" pressed (Windows asks for admin approval)");
    *WANT.lock().unwrap() = Want::default();
    let _ = std::fs::remove_file(dir().join("state.json"));
    write_request();
    let data = crate::data_dir().to_string_lossy().into_owned();
    let local = std::env::var("LOCALAPPDATA").ok();
    match crate::elevate::start_as_admin(&exe, &broker_params(std::process::id(), &data, local.as_deref())) {
        Ok(pid) => {
            crate::app_log(&format!("elevated: broker started (process {pid}); the meter and Sanctum Helper restart with administrator rights for this game session"));
            set_session(Session::Running { broker: pid, since: now_ms() });
            // the normal ones stop now; the next look asks the broker for them
            crate::stop_meter_inner(&app.state::<crate::Meter>());
            crate::sanctum::stop_normal(&app);
        }
        Err(crate::elevate::Failure::Declined) => {
            crate::app_log("elevated: declined (Windows' admin prompt was answered No)");
            set_session(Session::Declined);
        }
        Err(crate::elevate::Failure::NotStarted(code)) => {
            let hex = format!("0x{:08X}", if code > 0xFFFF { code } else { 0x8007_0000 | code });
            crate::app_log(&format!("elevated: Windows couldn't start the broker (error {hex})"));
            set_session(Session::Failed(hex));
        }
    }
    elevation_state()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_notice_shows_only_for_an_elevated_game_with_no_session() {
        let running = Session::Running { broker: 1, since: 0 };
        assert!(show_notice(Some(true), &Session::Off, true, false));
        assert!(show_notice(Some(true), &Session::Declined, true, false), "a No keeps it up, with its line");
        assert!(show_notice(Some(true), &Session::Prompting, true, false));
        assert!(show_notice(Some(true), &Session::Failed("0x1".into()), true, false));
        assert!(!show_notice(Some(true), &running, true, false), "the session runs: nothing to fix");
        assert!(!show_notice(Some(true), &Session::Ending { broker: 1, since: 0 }, true, false));
        assert!(!show_notice(Some(false), &Session::Off, true, false), "a game run normally");
        assert!(!show_notice(None, &Session::Off, true, false), "no game, or Windows won't say");
        assert!(!show_notice(Some(true), &Session::Off, false, false), "neither the meter nor Sanctum Helper is on");
        assert!(!show_notice(Some(true), &Session::Off, true, true), "aLogs runs as administrator: all of it reaches the game");
    }

    #[test]
    fn this_process_elevation_is_read() {
        // the test runner is normally not elevated; either way Windows answers and the answer stays the same
        assert_eq!(app_elevated(), app_elevated());
    }

    #[test]
    fn the_session_lasts_as_long_as_the_elevated_game() {
        assert!(keep_session(true, Some(true)));
        assert!(keep_session(true, None), "between two looks at the game's process");
        assert!(!keep_session(true, Some(false)), "the game runs normally again: back to normal");
        assert!(!keep_session(false, Some(true)), "the game has gone: back to normal");
    }

    #[test]
    fn a_broker_counts_while_its_state_is_fresh() {
        let state = json!({"time": 100_000});
        assert!(broker_alive(&state, 0, 101_000));
        assert!(!broker_alive(&state, 0, 100_000 + STATE_FRESH_MS));
        assert!(broker_alive(&Value::Null, 50_000, 55_000), "just started: no state yet");
        assert!(!broker_alive(&Value::Null, 50_000, 50_000 + BROKER_START_MS));
    }

    #[test]
    fn the_broker_gets_this_app_and_its_folders_quoted() {
        assert_eq!(
            broker_params(42, r"C:\Users\A B\AppData\Local\aLogs\meter", Some(r"C:\Users\A B\AppData\Local")),
            r#"--elevated-broker --app-pid 42 --data "C:\Users\A B\AppData\Local\aLogs\meter" --localappdata "C:\Users\A B\AppData\Local""#
        );
        assert_eq!(broker_params(1, "D", None), r#"--elevated-broker --app-pid 1 --data "D""#);
    }

    #[test]
    fn game_elevation_is_remembered() {
        set_game_elevated(Some(true));
        assert_eq!(game_elevated(), Some(true));
        set_game_elevated(None);
        assert_eq!(game_elevated(), None);
    }
}
