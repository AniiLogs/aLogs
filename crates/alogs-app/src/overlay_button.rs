//! The screen-capture switch on the game: a small button (the aLogs icon, or the player's own picture) that turns
//! screen capture on and off with one click. Bright while capture is on, dim while it's off.
//!
//! - Left click: on / off. Hold Alt and drag it anywhere (unless locked). Locking, your own picture and hiding it
//!   are in General Settings › Screen capture.
//! - It shows only while the game is in front, and never takes the focus from the game when clicked.
//! - It exists only while the game's window is there (game_gate): its window, its mouse hook, its hotkey and its timers
//!   are made when the game is found and gone within a look (2 s) of the game going.
//! - By default it sits in the game's own icon row at the bottom left (one step left of Chat), sized like those
//!   icons, with its hotkey (or controller combo) under it in the game's key label style (no label without one).
//!   Wherever it is, dragged or not, it hides whenever the game hides those icons (menus, the map, cutscenes,
//!   loading and patch screens).
//! - Hotkey (Insert by default, a key the game doesn't use; changeable in General): only while the game is in front.
//!
//! Everything in the icon row is measured on the game's 4K layout, scaled as the game scales it (`ui_scale`) and anchored
//! to the window's bottom left corner like the game's own, on ultrawide screens too.
//!
//! A native layered window rather than a web view: a click on it must not activate it (the game would lose the
//! focus, and Desktop Duplication only captures while the game is in front).
//! Its state lives in `<data>/overlay_button.json`: { capture_on, show, x, y, locked, icon, hotkey_vk, hotkey_label }.

use serde_json::{json, Value};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicIsize, AtomicU32, AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock};

use tauri::{AppHandle, Emitter};
use windows::core::{w, Interface, PCWSTR, PWSTR};
use windows::Win32::Foundation::{COLORREF, HWND, LPARAM, LRESULT, POINT, RECT, SIZE, WPARAM};
use windows::Win32::Graphics::Gdi::{
    ClientToScreen, CreateCompatibleDC, CreateDIBSection, CreateFontW, DeleteDC, DeleteObject, DrawTextW, GdiFlush, GetDC,
    GetTextExtentPoint32W, MonitorFromPoint, ReleaseDC, SelectObject, SetBkMode, SetTextColor, AC_SRC_ALPHA, AC_SRC_OVER,
    BITMAPINFO, BITMAPINFOHEADER, BI_RGB, BLENDFUNCTION, CLEARTYPE_QUALITY, DEFAULT_CHARSET, DIB_RGB_COLORS, DT_CENTER,
    DT_SINGLELINE, DT_VCENTER, MONITOR_DEFAULTTONULL, OUT_DEFAULT_PRECIS, CLIP_DEFAULT_PRECIS, TRANSPARENT,
};
use windows::Win32::Graphics::Imaging::{
    CLSID_WICImagingFactory, GUID_WICPixelFormat32bppPBGRA, IWICBitmapSource, IWICImagingFactory, WICBitmapDitherTypeNone,
    WICBitmapInterpolationModeHighQualityCubic, WICBitmapPaletteTypeMedianCut, WICDecodeMetadataCacheOnDemand,
};
use windows::Win32::System::Com::{CoCreateInstance, CoInitializeEx, CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Controls::Dialogs::{GetOpenFileNameW, OFN_FILEMUSTEXIST, OFN_NOCHANGEDIR, OPENFILENAMEW};
use windows::Win32::UI::HiDpi::{GetDpiForWindow, SetThreadDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2};
use windows::Win32::UI::Input::KeyboardAndMouse::{GetCapture, RegisterHotKey, ReleaseCapture, SetCapture, UnregisterHotKey, HOT_KEY_MODIFIERS, MOD_NOREPEAT};
use windows::Win32::UI::WindowsAndMessaging::*;

const BASE_SIZE: i32 = 44; // the button at 100% display scale (px), when dragged off the icon row
const HOTKEY_ID: i32 = 1;
const VK_INSERT: u32 = 0x2D;

// The game's icon row at 4K (3840x2160 UI area), measured on its HUD: Chat, Photo and Emoticon at x 378 / 505 / 632,
// 127 px apart, icons ~84 px, centred 133 px above the bottom; their key labels are 40 px high pills centred 59 px
// above the bottom, light grey (227) with dark text (37, 44, 53), radius ~8, at least 42 px wide.
const ROW_STEP: f64 = 127.0; // from one icon to the next with a keyboard (a controller's row: ~164)
const ROW_CHAT: f64 = 377.0; // where Chat is until the row has been seen (with the item widget at the far left)
/// The game's icon row moves: Chat is at x 125 at 4K, or 377 with the item widget at the far left (the cube with its
/// count), and the icons after it change with keyboard or controller. The button sits one step left of Chat, wherever
/// Chat is (where the player wanted it), so the row is found in the picture: (x of Chat in 4K units, a controller's
/// row). None: not seen yet.
static ROW: Mutex<Option<(f64, bool)>> = Mutex::new(None);
/// A different row seen once: the button moves only when the next check agrees, so it doesn't follow the icons
/// while the game slides them over (switching between keyboard and controller).
static ROW_NEXT: Mutex<Option<(f64, bool)>> = Mutex::new(None);
const ROW_ICON: f64 = 84.0;
const ROW_ICON_UP: f64 = 133.0;
const ROW_PILL_UP: f64 = 59.0;
const ROW_PILL_H: f64 = 40.0;
const ROW_PILL_MIN_W: f64 = 42.0;
const ROW_FONT: f64 = 34.0;
const PILL_BG: [u8; 3] = [227, 227, 227];
const PILL_TEXT: [u8; 3] = [37, 44, 53];
const WM_REFRESH: u32 = WM_APP + 1;
const TIMER_FOLLOW: usize = 1;
const ROW_CHECK_MS: u32 = 125; // the icon row is looked at 8 times a second (a 1400x135 strip at 4K)
// default: missing this long in fresh pictures, the game hid its icons, so the button goes too. 750 ms, not 300: the
// owner's app.log (29 h) had 2160 misses that came back within 2 s, 792 of them 300 ms or longer (a blink of the button
// each) but only 267 of 750 ms or longer, and testers saw the button blink.
const ROW_GONE_MS: u64 = 750;
/// Saved with hide_ms from 0.1.37 B2 on. A file without it was written while 300 was the default, and every save wrote
/// hide_ms, so a saved 300 there can't be told from never having chosen: it becomes 750 once (one install's 395 of 756
/// hides came back within 2 s at 300). A 300 picked after that is kept.
const HIDE_VERSION: u64 = 2;
fn loaded_hide_ms(saved: Option<u64>, version: Option<u64>) -> u64 {
    match saved {
        None => ROW_GONE_MS,
        Some(300) if version.is_none() => ROW_GONE_MS,
        Some(n) => n.min(2000),
    }
}
// Dev switch button-row-steady: once the row has plainly been there for 2 s with nothing hinting at a change, it's looked
// at 4 times a second, not 8; any hint, or a look that doesn't find it, and it's 8 again at once. Only ever slower while
// the row is there: a row that's missing is looked for as often as always, so the button comes back as quickly as always.
// What it can cost: a row that goes with no hint is first missed up to 250 ms later (125 on average), and the button hides
// that much later; the wait before hiding (hide_ms) still counts from that first miss, on purpose, so a flash over the row
// never hides the button sooner than it does today (counting from earlier would bring back the blinks 750 ms was picked
// against, see ROW_GONE_MS).
const ROW_STEADY_MS: u64 = 2000;
const ROW_SLOW_MS: u32 = 250;

/// How far apart looks at the icon row are now (ms). `seen`: the last look found the row; `steady_ms`: how long since
/// anything changed or hinted at a change. With the switch off, ROW_CHECK_MS whatever else.
fn row_pace(switch_on: bool, seen: bool, steady_ms: u64) -> u32 {
    if switch_on && seen && steady_ms >= ROW_STEADY_MS { ROW_SLOW_MS } else { ROW_CHECK_MS }
}

/// Whether this pass looks: every pass at the usual pace (the timer's own); at the slow one, only once the last look is
/// about that old (the timer comes every 125 ms, give or take Windows' 16 ms, so every second pass).
fn row_due(pace: u32, since_look_ms: u64) -> bool {
    pace <= ROW_CHECK_MS || since_look_ms + (ROW_CHECK_MS / 2) as u64 >= pace as u64
}

/// What a pass sees for nothing that tends to come just before the row changes (button-row-steady): any difference from
/// the last pass and the row is looked at 8 times a second again.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
struct RowHints {
    game: isize,                 // the game's window
    place: (i32, i32, i32, i32), // its client area on the screen: x, y, width, height (moved, resized, full screen)
    pointer: (u32, isize),       // the mouse pointer, showing or not and which: the game shows it as a menu opens
}

unsafe fn row_hints(game: HWND) -> RowHints {
    let (mut rect, mut at) = (RECT::default(), POINT::default());
    let _ = GetClientRect(game, &mut rect);
    let _ = ClientToScreen(game, &mut at);
    let mut pointer = CURSORINFO { cbSize: std::mem::size_of::<CURSORINFO>() as u32, ..Default::default() };
    let _ = GetCursorInfo(&mut pointer);
    RowHints { game: game.0 as isize, place: (at.x, at.y, rect.right, rect.bottom), pointer: (pointer.flags.0, pointer.hCursor.0 as isize) }
}

/// Dev switch button-row-steady: when the icon row is looked at, and what app.log says about it (a line a minute while
/// the row is followed, and one as that stops: counts only). Nothing here touches Windows, so the tests run it on a
/// made-up clock.
///
/// The row is only followed while the game is in front, so the game losing the focus is a gap in the passes: after one
/// it starts over at the usual pace, as it does whenever the passes come late.
#[derive(Default)]
struct RowPace {
    on: bool,          // the switch at the last pass
    hints: Option<RowHints>,
    passed: u64,       // the last pass (ms); a gap means the row wasn't followed for a while: start over at the usual pace
    looked: u64,       // the last look
    seen: bool,        // it found the row
    steady_from: u64,  // since when nothing has changed or hinted at a change
    // since log_from, for app.log
    log_from: u64,
    looks: u32,
    slow_looks: u32,
    sped: [u32; 3],    // hints that ended the slow pace: the pointer, the game's window, anything else
    slow_misses: u32,  // looks at the slow pace that found the row gone: the hides that can have come up to 250 ms late
}

impl RowPace {
    /// One pass of the follow timer while the row is followed. Returns the pace to look at now (None: not this pass)
    /// and a line for app.log when one is due. `nudge`: something else says a change may be coming (a press on the
    /// button, the row seen sliding, the button's own state changed). With the switch off: look, every pass.
    fn pass(&mut self, switch_on: bool, now: u64, hints: RowHints, nudge: bool) -> (Option<u32>, Option<String>) {
        if !switch_on {
            let line = if self.on { self.report(self.passed) } else { None };
            *self = RowPace::default();
            return (Some(ROW_CHECK_MS), line);
        }
        let gap = !self.on || now.saturating_sub(self.passed) > 400;
        let line = if gap {
            let line = self.report(self.passed);
            self.log_from = now;
            line
        } else if now.saturating_sub(self.log_from) >= 60_000 {
            let line = self.report(now);
            self.log_from = now;
            line
        } else {
            None
        };
        let was = self.hints.unwrap_or(hints);
        let why = if was.pointer != hints.pointer {
            Some(0)
        } else if was.game != hints.game || was.place != hints.place {
            Some(1)
        } else if nudge || gap {
            Some(2)
        } else {
            None
        };
        if let Some(why) = why {
            if !gap && row_pace(true, self.seen, now.saturating_sub(self.steady_from)) == ROW_SLOW_MS {
                self.sped[why] += 1;
            }
            self.steady_from = now;
        }
        (self.on, self.hints, self.passed) = (true, Some(hints), now);
        let pace = row_pace(true, self.seen, now.saturating_sub(self.steady_from));
        if !row_due(pace, now.saturating_sub(self.looked)) {
            return (None, line);
        }
        self.looked = now;
        (Some(pace), line)
    }

    /// What the look that `pass` asked for found (None: no picture to tell).
    fn found(&mut self, now: u64, found: Option<bool>, pace: u32) {
        if !self.on {
            return;
        }
        self.looks += 1;
        if pace == ROW_SLOW_MS {
            self.slow_looks += 1;
            if found == Some(false) {
                self.slow_misses += 1;
            }
        }
        let seen = found == Some(true);
        if seen != self.seen {
            (self.seen, self.steady_from) = (seen, now);
        }
    }

    /// The line for app.log, for the time from log_from to `until`; the counts start again.
    fn report(&mut self, until: u64) -> Option<String> {
        let (looks, slow, sped, misses) = (self.looks, self.slow_looks, self.sped, self.slow_misses);
        (self.looks, self.slow_looks, self.sped, self.slow_misses) = (0, 0, [0; 3], 0);
        (looks > 0).then(|| format!(
            "button: icon row checked {looks} times in {} s, {slow} of them at the {ROW_SLOW_MS} ms pace; back to {ROW_CHECK_MS} ms for: the pointer {}, the window {}, something else {}, the row gone {misses}",
            (until.saturating_sub(self.log_from) + 500) / 1000, sped[0], sped[1], sped[2]))
    }
}

const TIMER_PAD: usize = 2; // the controller hotkey, checked 30 times a second while the game is in front
const DRAG_PX: i32 = 4; // movement before a press counts as a drag, not a click

/// The default picture: the app's own icon.
const APP_ICON: &[u8] = include_bytes!("../icons/128x128@2x.png");

/// The DPS meter's switch (Run the DPS meter; kept as "capture_on" in overlay_button.json).
static CAPTURE_ON: AtomicBool = AtomicBool::new(true);
/// Any plug-in on (the DPS meter, Sanctum Helper, sending to the leaderboards): the button is lit; all off: grey.
static ANY_ON: AtomicBool = AtomicBool::new(true);
static WINDOW: AtomicIsize = AtomicIsize::new(0);
/// The button's thread is up (its window and hook with it), and whether it's still wanted (game_gate: the game's window
/// is there). Not wanted, the thread takes its hook off, destroys its window and ends.
static RUNNING: AtomicBool = AtomicBool::new(false);
static WANTED: AtomicBool = AtomicBool::new(false);
/// Low-level hooks set right now (the mouse hook): none without the game.
static HOOKS: AtomicU32 = AtomicU32::new(0);
// Clicks the game takes: while the game holds the mouse (in combat, turning the camera) Windows gives it every click,
// even one on this button over it, so the window never hears it. A low-level mouse hook sees them anyway: a left press
// and release over the shown button that the window didn't get are a click all the same (seen in the 33 ms timer).
static HOOK_DOWN_AT: AtomicU64 = AtomicU64::new(0);   // ms: a left press over the button, seen by the hook
static HOOK_CLICK_AT: AtomicU64 = AtomicU64::new(0);  // ms: ...and its release over the button
static WINDOW_DOWN_AT: AtomicU64 = AtomicU64::new(0); // ms: the last press the window itself got

fn now_ms() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64)
}

/// Whether the game's process runs as administrator (None: Windows won't say). Elevated, it gets keys and clicks that
/// a normal aLogs never sees: the hotkey and the button then do nothing.
fn game_elevated(game: HWND) -> Option<bool> {
    use windows::Win32::Foundation::{CloseHandle, HANDLE};
    use windows::Win32::Security::{GetTokenInformation, TokenElevation, TOKEN_ELEVATION, TOKEN_QUERY};
    use windows::Win32::System::Threading::{OpenProcess, OpenProcessToken, PROCESS_QUERY_LIMITED_INFORMATION};
    unsafe {
        let mut pid = 0u32;
        GetWindowThreadProcessId(game, Some(&mut pid));
        // an elevated process can't even be opened for this from a normal one: that alone says "yes"
        let process = match OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) {
            Ok(p) => p,
            Err(_) => return Some(true),
        };
        let mut token = HANDLE::default();
        let opened = OpenProcessToken(process, TOKEN_QUERY, &mut token).is_ok();
        let _ = CloseHandle(process);
        if !opened { return Some(true); }
        let mut info = TOKEN_ELEVATION::default();
        let mut len = 0u32;
        let ok = GetTokenInformation(token, TokenElevation, Some(&mut info as *mut _ as *mut _), std::mem::size_of::<TOKEN_ELEVATION>() as u32, &mut len).is_ok();
        let _ = CloseHandle(token);
        ok.then_some(info.TokenIsElevated != 0)
    }
}

/// Who has the foreground while the game doesn't: said in app.log as the game loses it and as it gets it back. A
/// player's game lost the foreground 8 times inside one 13-minute match (7 Dec), for 0.6 to 10 s each, and nothing
/// said whether a window of aLogs' own had taken it or something else. A game that isn't in front takes no keys, and
/// may draw slower for as long.
#[derive(Default)]
struct FrontWatch {
    /// Since when the game hasn't been in front (ms; 0: it is).
    away: u64,
    /// The minute, and the lines said in it.
    said: (u64, u32),
}

const FRONT_LINES_A_MINUTE: u32 = 20;

impl FrontWatch {
    /// A look at `now` (ms): the game is in front or it isn't; `who` says what is instead (asked only as it leaves).
    fn pass(&mut self, now: u64, game_front: bool, who: impl FnOnce() -> String) -> Option<String> {
        let line = match (game_front, self.away) {
            (false, 0) => {
                self.away = now.max(1);
                format!("foreground: the game is no longer in front: {}", who())
            }
            (true, since) if since != 0 => {
                self.away = 0;
                format!("foreground: the game is in front again after {} ms", now.saturating_sub(since))
            }
            _ => return None,
        };
        let minute = now / 60_000;
        if self.said.0 != minute {
            self.said = (minute, 0);
        }
        self.said.1 += 1;
        (self.said.1 <= FRONT_LINES_A_MINUTE).then_some(line)
    }
}

/// Windows' own programs whose windows come to the front by themselves or at a key (the taskbar and the task switcher,
/// Start, search, notifications and quick settings, the text input panel, the lock screen, Game Bar, Task Manager, an
/// administrator prompt): named in app.log with their window's class. Lower case.
const WINDOWS_OWN: [&str; 14] = [
    "explorer.exe", "shellexperiencehost.exe", "startmenuexperiencehost.exe", "searchhost.exe", "searchapp.exe", "shellhost.exe",
    "textinputhost.exe", "lockapp.exe", "dwm.exe", "csrss.exe", "gamebar.exe", "gamebarftserver.exe", "taskmgr.exe", "consent.exe",
];

/// What took the foreground, for app.log. `exe`: its program's file name in lower case ("" when Windows won't say),
/// `class`: its window's class. One of aLogs' own windows and one of Windows' own are named, with the class. Any other
/// program's window is "another program" and nothing more: never its name, class or title.
fn front_text(exe: &str, class: &str) -> String {
    if exe.starts_with("alogs") || exe == "sanctumhelper.exe" {
        format!("a window of aLogs' own ({exe}, class {class})")
    } else if WINDOWS_OWN.contains(&exe) {
        format!("Windows' own {exe} (class {class})")
    } else if exe.is_empty() {
        "a program Windows won't name (it runs as administrator, or is protected)".to_string()
    } else {
        "another program".to_string()
    }
}

/// front_text for the window `front` (`button`: our own button's window).
fn front_owner(front: HWND, button: HWND) -> String {
    use windows::Win32::Foundation::CloseHandle;
    use windows::Win32::System::Threading::{OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION};
    if front.is_invalid() {
        return "no window at all".to_string();
    }
    if front == button {
        return "aLogs' own button".to_string();
    }
    unsafe {
        let mut pid = 0u32;
        GetWindowThreadProcessId(front, Some(&mut pid));
        let mut class = [0u16; 128];
        let n = GetClassNameW(front, &mut class).max(0) as usize;
        let class = String::from_utf16_lossy(&class[..n]);
        // the file's name only, never its folder (a folder can hold the Windows user's name)
        let mut exe = String::new();
        if let Ok(process) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) {
            let mut path = [0u16; 1024];
            let mut len = path.len() as u32;
            if QueryFullProcessImageNameW(process, PROCESS_NAME_WIN32, PWSTR(path.as_mut_ptr()), &mut len).is_ok() {
                let full = String::from_utf16_lossy(&path[..len as usize]);
                exe = full.rsplit(['\\', '/']).next().unwrap_or("").to_lowercase();
            }
            let _ = CloseHandle(process);
        }
        front_text(&exe, &class)
    }
}

unsafe extern "system" fn mouse_hook(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code == 0 && (wparam.0 as u32 == WM_LBUTTONDOWN || wparam.0 as u32 == WM_LBUTTONUP) {
        let hwnd = HWND(WINDOW.load(Ordering::SeqCst) as _);
        let info = &*(lparam.0 as *const MSLLHOOKSTRUCT);
        let mut rect = RECT::default();
        if !hwnd.is_invalid() && IsWindowVisible(hwnd).as_bool() && GetWindowRect(hwnd, &mut rect).is_ok()
            && info.pt.x >= rect.left && info.pt.x < rect.right && info.pt.y >= rect.top && info.pt.y < rect.bottom {
            if wparam.0 as u32 == WM_LBUTTONDOWN {
                HOOK_DOWN_AT.store(now_ms(), Ordering::SeqCst);
            } else if HOOK_DOWN_AT.load(Ordering::SeqCst) != 0 {
                HOOK_CLICK_AT.store(now_ms(), Ordering::SeqCst);
            }
        } else if wparam.0 as u32 == WM_LBUTTONUP {
            HOOK_DOWN_AT.store(0, Ordering::SeqCst); // let go somewhere else: not a click on the button
        }
    }
    CallNextHookEx(None, code, wparam, lparam)
}
static APP: OnceLock<AppHandle> = OnceLock::new();
static STATE: Mutex<Option<State>> = Mutex::new(None);

#[derive(Clone)]
struct State {
    show: bool,
    x: Option<i32>,
    y: Option<i32>,
    locked: bool,
    /// Shown whenever the game is in front, without waiting for the game's icon row (for layouts the row check misses)
    always: bool,
    icon: Option<PathBuf>,
    /// Virtual-key code of the hotkey (0: none), its modifiers (MOD_ALT 1, MOD_CONTROL 2, MOD_SHIFT 4) and how its
    /// label reads ("Ins", "Ctrl+Ins").
    hotkey_vk: u32,
    hotkey_mods: u32,
    hotkey_label: String,
    /// The controller's hotkey: the buttons held together (gamepad.rs bits, the Xbox button too; 0: none) and its
    /// label ("LB+RB+Y"), shown under the button while the game shows its controller icons.
    pad_buttons: u32,
    pad_label: String,
    /// How long the game's icon row must be gone before the button goes too (ms; General › The button over the game)
    hide_ms: u64,
    /// The plug-ins the button turned off ({id: was on}), turned back on by its next press.
    resume: Option<serde_json::Map<String, Value>>,
}

fn state_path() -> PathBuf {
    crate::data_dir().join("overlay_button.json")
}

fn load() -> State {
    let v: Value = std::fs::read_to_string(state_path()).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or(json!({}));
    CAPTURE_ON.store(v["capture_on"].as_bool().unwrap_or(true), Ordering::SeqCst);
    State {
        show: v["show"].as_bool().unwrap_or(true),
        x: v["x"].as_i64().map(|n| n as i32),
        y: v["y"].as_i64().map(|n| n as i32),
        locked: v["locked"].as_bool().unwrap_or(false),
        always: v["always"].as_bool().unwrap_or(false),
        icon: v["icon"].as_str().map(PathBuf::from).filter(|p| p.is_file()),
        hotkey_vk: v["hotkey_vk"].as_u64().map_or(VK_INSERT, |n| n as u32),
        hotkey_mods: v["hotkey_mods"].as_u64().unwrap_or(0) as u32,
        hotkey_label: v["hotkey_label"].as_str().unwrap_or("Ins").to_string(),
        pad_buttons: v["pad_buttons"].as_u64().unwrap_or(0) as u32,
        pad_label: v["pad_label"].as_str().unwrap_or("").to_string(),
        hide_ms: loaded_hide_ms(v["hide_ms"].as_u64(), v["hide_v"].as_u64()),
        resume: v["resume"].as_object().cloned(),
    }
}

fn save(s: &State) {
    let v = json!({
        "capture_on": CAPTURE_ON.load(Ordering::SeqCst), "show": s.show, "x": s.x, "y": s.y, "locked": s.locked, "always": s.always,
        "icon": s.icon.as_ref().map(|p| p.to_string_lossy().to_string()),
        "hotkey_vk": s.hotkey_vk, "hotkey_mods": s.hotkey_mods, "hotkey_label": s.hotkey_label,
        "pad_buttons": s.pad_buttons, "pad_label": s.pad_label, "hide_ms": s.hide_ms, "hide_v": HIDE_VERSION, "resume": s.resume,
    });
    let path = state_path();
    let tmp = path.with_extension("json.tmp");
    if std::fs::write(&tmp, serde_json::to_string_pretty(&v).unwrap_or_default()).is_ok() {
        let _ = std::fs::rename(&tmp, &path);
    }
}

fn with_state<T>(f: impl FnOnce(&mut State) -> T) -> T {
    let mut guard = STATE.lock().unwrap();
    let state = guard.get_or_insert_with(load);
    let out = f(state);
    save(state);
    out
}

/// The DPS meter is on (the capture thread tells the meter; Sanctum Helper and the leaderboards have their own switches).
pub fn capture_on() -> bool {
    STATE.lock().unwrap().get_or_insert_with(load);
    CAPTURE_ON.load(Ordering::SeqCst)
}

/// What the app's settings page shows.
pub fn info() -> Value {
    let s = STATE.lock().unwrap().get_or_insert_with(load).clone();
    json!({ "capture_on": capture_on(), "show": s.show, "locked": s.locked, "always": s.always, "custom_icon": s.icon.is_some(),
            "in_row": s.x.is_none(), "hotkey_vk": s.hotkey_vk, "hotkey_label": if s.hotkey_vk == 0 { "" } else { &s.hotkey_label },
            "pad_buttons": s.pad_buttons, "pad_label": if s.pad_buttons == 0 { "" } else { &s.pad_label }, "hide_ms": s.hide_ms })
}

fn changed() {
    let hwnd = WINDOW.load(Ordering::SeqCst);
    if hwnd != 0 {
        unsafe {
            let _ = PostMessageW(Some(HWND(hwnd as _)), WM_REFRESH, WPARAM(0), LPARAM(0));
        }
    }
    if let Some(app) = APP.get() {
        let _ = app.emit("capture-switch", info());
    }
}

/// The button over the game (a click, its key, the controller combo) switches every plug-in it controls (plugins.json;
/// General Settings › The button over the game picks which): with any of them on it turns them all off and remembers
/// which were on; with all off it turns those back on, and every one without a switch of its own in the sidebar. The sidebar and settings switches each control only their own.
fn plugin_on(settings: &Value, pointer: &str, default: bool) -> bool {
    settings.pointer(pointer).and_then(Value::as_bool).unwrap_or(default)
}

pub fn master_toggle() {
    // (what can't be read now can't be switched either: the notice would tell of a switch that never happened)
    let settings = match crate::settings_file::now(&crate::settings_path()) {
        Ok(settings) => settings,
        Err(e) => return crate::app_log(&format!("button: pressed, but nothing was switched: {e}")),
    };
    let ours: Vec<crate::plugins::Plugin> = crate::plugins::list().into_iter().filter(|p| crate::plugins::controlled(p, &settings)).collect();
    if ours.is_empty() {
        crate::app_log("button: pressed, but it controls no plug-in (General Settings › The button over the game)");
        return;
    }
    let now: Vec<bool> = ours.iter().map(|p| crate::plugins::is_on(p, &settings)).collect();
    let kinds: Vec<Kind> = ours.iter().map(Kind::of).collect();
    let to = with_state(|s| {
        let remembered = s.resume.as_ref().map(|r| ours.iter().map(|p| r.get(&p.id).and_then(Value::as_bool).unwrap_or(false)).collect());
        let (to, resume) = next_plugins(&now, remembered, &kinds);
        s.resume = resume.map(|r| ours.iter().zip(r).map(|(p, on)| (p.id.clone(), Value::Bool(on))).collect());
        to
    });
    // its notice first (owner, 19 Dec 2026: "should be instant"): switching everything takes up to 0.3 s
    let any = to.iter().any(|&on| on);
    if plugin_on(&settings, "/notifications/button", true) {
        // which ones it switched: off, the ones that were on; on, the ones turned back on
        let which = if any { &to } else { &now };
        let names: Vec<String> = ours.iter().zip(which).filter(|(_, &w)| w).map(|(p, _)| crate::plugins::shown_name(p)).collect();
        button_notice(any, &names);
    }
    // the settings first, the meter's own switch last (it refreshes the button's look)
    let mut meter = None;
    for (p, (&was, &on)) in ours.iter().zip(now.iter().zip(&to)) {
        if p.switch == "meter" { meter = Some(on); } else if was != on { let _ = crate::plugins::set_on(p, on); } // (app.log says when it fails)
    }
    match meter {
        Some(on) => set_capture(on),
        None => refresh(),
    }
    if any || now.contains(&true) { // (it did something)
        crate::history::alogs_off(!any && !any_plugin_on(&crate::read_settings())); // (last: the player's own record has no switch the button knows)
    }
    if let Some(app) = APP.get() {
        // the app's switches follow (the sidebar's, each plug-in's page)
        let all = crate::read_settings();
        let state: serde_json::Map<String, Value> =
            crate::plugins::list().iter().map(|p| (p.id.clone(), Value::Bool(crate::plugins::is_on(p, &all)))).collect();
        if let Some(on) = state.get("sanctum") { let _ = app.emit("sanctum-switch", on.clone()); }
        let _ = app.emit("plugins-switch", Value::Object(state));
        crate::sanctum::ensure(app, &all);
    }
    let said: Vec<String> = ours.iter().zip(&to).map(|(p, on)| format!("{} {}", p.id, on)).collect();
    crate::app_log(&format!("button: plug-ins switched {} ({})", if any { "on" } else { "off" }, said.join(", ")));
}

/// The button's own notice ("aLogs off" / "aLogs on", General Settings › Notifications › The button over the game):
/// dropped in the meter's notices folder like Sanctum Helper's, and shown in the same style and spot. The meter's
/// process shows every plug-in's notices, even with them all off.
const DOTNET_UNIX_TICKS: u128 = 621_355_968_000_000_000; // 1970-01-01 in .NET ticks

fn button_notice(on: bool, names: &[String]) {
    // (in aLogs' language: the meter shows a notice's text as it comes)
    let list = match names.len() {
        0 => String::new(),
        1 => names[0].to_string(),
        n => alogs_i18n::tf("button.notice.list", &[("first", &names[..n - 1].join(", ")), ("last", &names[n - 1])]),
    };
    let detail = if list.is_empty() {
        String::new()
    } else if on {
        alogs_i18n::tf("button.notice.back_on", &[("list", &list)])
    } else {
        alogs_i18n::tf("button.notice.turned_off", &[("list", &list)])
    };
    let notice_head = if on { alogs_i18n::t("button.notice.on") } else { alogs_i18n::t("button.notice.off") };
    write_notice(&notice_head, &detail, if on { "#5cd18b" } else { "#8a94a6" }, "button", false);
}

/// A notice of aLogs' own on the game (a plug-in updated by itself, General Settings › Plug-ins › Auto update), shown
/// like the button's. Only while the game's window is there: one left with the game closed would show at a later start.
pub(crate) fn game_notice(head: &str, detail: &str, accent: &str, from: &str) -> bool {
    write_notice(head, detail, accent, from, true)
}

fn write_notice(head: &str, detail: &str, accent: &str, from: &str, game_only: bool) -> bool {
    // the game window's client area, so the notice sits on the game even where the resting meter doesn't know it
    let game = HWND(crate::capture::find_game() as _);
    let mut rect = RECT::default();
    let mut corner = POINT::default();
    let screen = (!game.is_invalid() && unsafe { GetClientRect(game, &mut rect) }.is_ok() && rect.bottom >= 100
        && unsafe { ClientToScreen(game, &mut corner) }.as_bool())
        .then(|| json!([corner.x, corner.y, rect.right, rect.bottom]));
    if game_only && screen.is_none() {
        return false;
    }
    let notice = json!({ "head": head, "detail": detail, "accent": accent, "screen": screen, "from": from });
    let dir = crate::data_dir().join("notices");
    let _ = std::fs::create_dir_all(&dir);
    // written whole, then renamed (the meter never reads half a file); named like Sanctum Helper's (.NET ticks: 100 ns
    // since the year 1, 20 digits) so the meter shows them all in the order they came
    let unix = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_nanos() / 100);
    let name = format!("{:020}-{from}", unix + DOTNET_UNIX_TICKS);
    let tmp = dir.join(format!("{name}.tmp"));
    std::fs::write(&tmp, notice.to_string()).is_ok() && std::fs::rename(&tmp, dir.join(format!("{name}.json"))).is_ok()
}

/// How a press of the button treats a plug-in.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Kind {
    /// On and off by its own switch in the sidebar too.
    Switched,
    /// The same, and on only when the player turned it on (sending to the leaderboards).
    OptIn,
    /// No switch of its own but the one that takes it out of aLogs (Aniimo Outings): a press that turns aLogs on always
    /// turns it on, since nothing else would.
    Always,
}

impl Kind {
    fn of(p: &crate::plugins::Plugin) -> Kind {
        if p.opt_in { Kind::OptIn } else if p.sidebar { Kind::Switched } else { Kind::Always }
    }
}

/// aLogs counts as on while a plug-in with a switch the player sees is on (or any, when none has one).
fn any_on(now: &[bool], kinds: &[Kind]) -> bool {
    let seen = kinds.iter().any(|k| *k != Kind::Always);
    now.iter().zip(kinds).any(|(&on, k)| on && (!seen || *k != Kind::Always))
}

/// Is any plug-in with a switch on, also one the player took off the button? That one stays on through a press.
fn any_plugin_on(settings: &Value) -> bool {
    let all: Vec<crate::plugins::Plugin> = crate::plugins::list().into_iter().filter(|p| !p.full_page).collect();
    let now: Vec<bool> = all.iter().map(|p| crate::plugins::is_on(p, settings)).collect();
    any_on(&now, &all.iter().map(Kind::of).collect::<Vec<_>>())
}

/// What a press of the button turns on, for the plug-ins it controls: with any of them on, all off, remembering which
/// were on; with all off, the remembered ones back on. Nothing remembered (they were turned off one by one): the ones
/// that aren't opt-in. One the button turned off itself stays remembered when another was turned on by hand before the
/// next press: forgotten then, it never came back (19 Dec 2026, Aniimo Outings off after every press). Not an opt-in
/// one: that follows only what it was just now. Returns (switched to, remembered).
fn next_plugins(now: &[bool], resume: Option<Vec<bool>>, kinds: &[Kind]) -> (Vec<bool>, Option<Vec<bool>>) {
    let resume = resume.filter(|r| r.len() == now.len());
    if any_on(now, kinds) {
        let keep = (0..now.len()).map(|i| now[i] || (kinds[i] != Kind::OptIn && resume.as_ref().is_some_and(|r| r[i]))).collect();
        (vec![false; now.len()], Some(keep))
    } else {
        let back = resume.filter(|r| r.iter().zip(kinds).any(|(&on, k)| on && *k != Kind::Always));
        let to = (0..now.len()).map(|i| kinds[i] == Kind::Always || back.as_ref().map_or(kinds[i] != Kind::OptIn, |r| r[i])).collect();
        (to, None)
    }
}

/// A plug-in without a switch of its own that was turned off before 0.1.42, when its row's switch only paused it: off
/// for good now, as the player meant it. Left alone while the button has it off (its next press brings it back).
pub fn settle_paused() {
    settle_full_pages();
    let settings = crate::read_settings();
    let resume = STATE.lock().unwrap().get_or_insert_with(load).resume.clone();
    for p in crate::plugins::list().iter().filter(|p| Kind::of(p) == Kind::Always && !p.full_page && !crate::plugins::is_on(p, &settings)) {
        if resume.as_ref().is_some_and(|r| r.get(&p.id).and_then(Value::as_bool) == Some(true)) {
            continue;
        }
        // (not saved: its switch stays off, or the plug-in would run again)
        if crate::write_setting(&format!("/plugins/{}/loaded", p.id), Value::Bool(false)).is_ok() {
            crate::app_log(&format!("plug-ins: {} was switched off: not loaded from now on (General Settings › Plug-ins)", p.id));
            let _ = crate::plugins::set_on(p, true);
        }
    }
}

/// The same for one with the whole page (Mirrorsea Studio), which had a switch in an aLogs or a version from before that:
/// an "off" of the player's own is off for good now (General Settings › Plug-ins), and one of the button's is over, since
/// it doesn't switch it any more. At start, and before the window hears of its plug-ins (one may have become so in an
/// update).
pub fn settle_full_pages() {
    let settings = crate::read_settings();
    for p in crate::plugins::list().iter().filter(|p| p.full_page && !crate::plugins::is_on(p, &settings)) {
        let resume = STATE.lock().unwrap().get_or_insert_with(load).resume.clone();
        for (setting, on) in settle_full(p, &settings, resume.as_ref()) {
            // (not saved: the next one stays too, or a plug-in the player had off would run again)
            if crate::write_setting(&setting, Value::Bool(on)).is_err() {
                break;
            }
            crate::app_log(&format!("plug-ins: {} has no switch any more: {setting} is {on} now", p.id));
        }
    }
}

/// What to write for it: nothing while it is on.
pub fn settle_full(p: &crate::plugins::Plugin, settings: &Value, resume: Option<&serde_json::Map<String, Value>>) -> Vec<(String, bool)> {
    if crate::plugins::is_on(p, settings) {
        return Vec::new();
    }
    let by_button = resume.is_some_and(|r| r.get(&p.id).and_then(Value::as_bool) == Some(true));
    let mut out = if by_button { Vec::new() } else { vec![(format!("/plugins/{}/loaded", p.id), false)] };
    out.push((p.switch.clone(), true));
    out
}

/// Re-checks whether any plug-in the button controls is on, for its look (after the app's switches or settings change).
pub fn refresh() {
    let settings = crate::read_settings();
    let ours: Vec<crate::plugins::Plugin> = crate::plugins::list().into_iter().filter(|p| crate::plugins::controlled(p, &settings)).collect();
    let now: Vec<bool> = ours.iter().map(|p| crate::plugins::is_on(p, &settings)).collect();
    let any = any_on(&now, &ours.iter().map(Kind::of).collect::<Vec<_>>());
    let by_button = STATE.lock().unwrap().get_or_insert_with(load).resume.is_some();
    // (a button that controls nothing any more turns nothing off either)
    crate::history::button_looked(&settings, any || ours.is_empty() || any_plugin_on(&settings), by_button);
    if ANY_ON.swap(any, Ordering::SeqCst) != any {
        changed();
    }
}

pub fn set_capture(on: bool) {
    crate::app_log(&format!("button: capture switched {}", if on { "on" } else { "off" }));
    with_state(|_| CAPTURE_ON.store(on, Ordering::SeqCst));
    eprintln!("screen capture switched {}", if on { "on" } else { "off" });
    changed();
    refresh();
}

pub fn set_shown(show: bool) {
    with_state(|s| s.show = show);
    changed();
}

pub fn set_locked(locked: bool) {
    with_state(|s| s.locked = locked);
    changed();
}

pub fn set_hide_ms(ms: u64) {
    with_state(|s| s.hide_ms = ms.min(2000));
    changed();
}

pub fn set_always(always: bool) {
    with_state(|s| s.always = always);
    changed();
}

/// The hotkey (0: none) and its label under the button.
pub fn set_hotkey(vk: u32, mods: u32, label: &str) {
    with_state(|s| (s.hotkey_vk, s.hotkey_mods, s.hotkey_label) = (vk, mods & 7, label.chars().take(14).collect()));
    changed();
}

/// The controller's hotkey: `buttons` held together (0 clears it).
pub fn set_pad(buttons: u32, label: &str) {
    with_state(|s| (s.pad_buttons, s.pad_label) = (buttons, label.chars().take(14).collect()));
    changed();
}

/// The controller buttons held right now, for General's controller picker.
pub fn pad_held() -> u32 {
    crate::gamepad::held()
}

/// Back into the game's icon row (also for a button lost off screen).
pub fn reset_position() {
    with_state(|s| (s.x, s.y) = (None, None));
    changed();
}

pub fn use_default_icon() {
    with_state(|s| s.icon = None);
    changed();
}

/// Copies the player's picture into the data folder (so it stays if the original moves) and uses it.
fn use_icon(file: &std::path::Path) {
    let ext = file.extension().and_then(|e| e.to_str()).unwrap_or("png").to_lowercase();
    let dest = crate::data_dir().join(format!("overlay_button_icon.{ext}"));
    if std::fs::copy(file, &dest).is_ok() && decode(&std::fs::read(&dest).unwrap_or_default(), 16).is_some() {
        with_state(|s| s.icon = Some(dest));
        changed();
    }
}

/// Keeps the app's handle for the button. Nothing else: the button comes with the game (set_game).
pub fn start(app: AppHandle) {
    let _ = APP.set(app);
}

/// The game's window is there (or not), from the app's look every 2 s (game_gate): the button's thread (its window,
/// mouse hook, hotkey and timers) starts with the game and ends when it goes.
pub fn set_game(found: bool) {
    WANTED.store(found, Ordering::SeqCst);
    if found {
        if !RUNNING.swap(true, Ordering::SeqCst) {
            let started = std::thread::Builder::new().name("overlay-button".into()).spawn(|| {
                unsafe { run() };
                RUNNING.store(false, Ordering::SeqCst);
            });
            if started.is_err() {
                RUNNING.store(false, Ordering::SeqCst);
            }
        }
    } else {
        let hwnd = WINDOW.load(Ordering::SeqCst);
        if hwnd != 0 {
            unsafe {
                let _ = PostMessageW(Some(HWND(hwnd as _)), WM_REFRESH, WPARAM(0), LPARAM(0)); // wakes it to go
            }
        }
    }
}

/// The button's thread is up (tests: never without the game).
#[cfg(test)]
pub fn running() -> bool {
    RUNNING.load(Ordering::SeqCst)
}

/// Low-level hooks the button has set right now.
#[cfg(test)]
pub fn hooks() -> u32 {
    HOOKS.load(Ordering::SeqCst)
}

/// An image file's pixels (premultiplied BGRA), shrunk to fit `size` x `size` with its shape kept, centred.
fn decode(bytes: &[u8], size: u32) -> Option<Vec<u8>> {
    unsafe {
        let factory: IWICImagingFactory = CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER).ok()?;
        let stream = factory.CreateStream().ok()?;
        stream.InitializeFromMemory(bytes).ok()?;
        let decoder = factory.CreateDecoderFromStream(&stream, std::ptr::null(), WICDecodeMetadataCacheOnDemand).ok()?;
        let frame = decoder.GetFrame(0).ok()?;
        let (mut w, mut h) = (0u32, 0u32);
        frame.GetSize(&mut w, &mut h).ok()?;
        if w == 0 || h == 0 {
            return None;
        }
        let scale = size as f64 / w.max(h) as f64;
        let (sw, sh) = (((w as f64 * scale).round() as u32).max(1), ((h as f64 * scale).round() as u32).max(1));
        let scaler = factory.CreateBitmapScaler().ok()?;
        scaler.Initialize(&frame, sw, sh, WICBitmapInterpolationModeHighQualityCubic).ok()?;
        let converter = factory.CreateFormatConverter().ok()?;
        converter
            .Initialize(&scaler, &GUID_WICPixelFormat32bppPBGRA, WICBitmapDitherTypeNone, None, 0.0, WICBitmapPaletteTypeMedianCut)
            .ok()?;
        let source: IWICBitmapSource = converter.cast().ok()?;
        let mut small = vec![0u8; (sw * sh * 4) as usize];
        source.CopyPixels(std::ptr::null(), sw * 4, &mut small).ok()?;
        let mut out = vec![0u8; (size * size * 4) as usize];
        let (ox, oy) = ((size - sw) / 2, (size - sh) / 2);
        for row in 0..sh {
            let from = (row * sw * 4) as usize;
            let to = (((oy + row) * size + ox) * 4) as usize;
            out[to..to + (sw * 4) as usize].copy_from_slice(&small[from..from + (sw * 4) as usize]);
        }
        Some(out)
    }
}

/// The button's picture at `size` px: bright while capture is on; grey and faint while it's off.
fn picture(size: u32) -> Vec<u8> {
    let icon = STATE.lock().unwrap().as_ref().and_then(|s| s.icon.clone());
    let own = icon.and_then(|p| std::fs::read(p).ok()).and_then(|b| decode(&b, size));
    let mut px = match own {
        Some(px) => px,
        // the aLogs icon in its own colours (the player preferred it to a white one like the game's icons)
        None => decode(APP_ICON, size).unwrap_or_else(|| vec![0u8; (size * size * 4) as usize]),
    };
    if !ANY_ON.load(Ordering::SeqCst) {
        for p in px.chunks_exact_mut(4) {
            // premultiplied: grey from the colours, then everything at 40%
            let grey = (p[0] as u32 * 29 + p[1] as u32 * 150 + p[2] as u32 * 77) >> 8;
            let g = (grey * 40 / 100) as u8;
            p[0] = g;
            p[1] = g;
            p[2] = g;
            p[3] = (p[3] as u32 * 40 / 100) as u8;
        }
    }
    px
}

/// Where the button goes and how big: its window rect on screen, the icon's size in it and the key pill (if any).
#[derive(Clone, Copy, PartialEq)]
struct Layout {
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    icon: i32,
    pill: Option<(i32, i32, i32, i32)>, // x, y, w, h inside the window
    font: i32,
}

/// The size the game draws its icons at in a client `w` x `h`, against 4K. A window wider than 16:9 doesn't change it, nor
/// where the icon row is: it hangs at the window's own left edge (or its picture's: `PICTURE_LEFT`).
fn ui_scale(w: i32, h: i32) -> f64 {
    let u = (w as f64).min(h as f64 * 16.0 / 9.0);
    u * 9.0 / 16.0 / 2160.0
}

/// Where the game's picture begins in a window wider than 16:9 (px): 0, or, in full screen at a 16:9 resolution, after
/// the black at its left. Set by the look that finds the icon row.
static PICTURE_LEFT: AtomicU32 = AtomicU32::new(0);

/// Keyboard or controller, from the last device the player used (the game switches the same way): 0 not known yet,
/// 1 keyboard and mouse, 2 controller. Set by `InputWatch` 30 times a second, and by the game's icon row whenever it
/// is on screen (its labels say which the game shows; the row is hidden in menus, on the map, while loading...).
static INPUT_MODE: AtomicU32 = AtomicU32::new(0);
const MODE_KEYBOARD: u32 = 1;
const MODE_CONTROLLER: u32 = 2;

/// Which device was used last: a change on any controller (buttons, triggers, a stick pushed well off centre: XInput)
/// is the controller; a key or mouse button newly pressed, or the pointer moving, is the keyboard and mouse. Both work
/// without administrator rights and without a hook. (Windows' "last input" time was the keyboard's sign until 17 Dec
/// 2026, but Windows moves it for controller input too, every 100 ms while one is used: the label flipped to the key
/// whenever the controller held still for one look.)
#[derive(Default)]
struct InputWatch {
    pad: Option<u64>,
    keys: Option<KeysAndPointer>,
    /// Looks since a controller was last held (a stick pushed, a button or trigger down); large when never.
    since_pad_held: u32,
}

/// The mouse buttons' virtual keys (left, right, middle, X1, X2).
const MOUSE_BUTTONS: [u16; 5] = [0x01, 0x02, 0x04, 0x05, 0x06];
/// While a controller is held, and this many looks after (half a second at 30 a second), the pointer and the mouse
/// buttons are the controller's: the game or Steam Input moves the pointer with a stick and clicks with a button
/// (watched on the owner's PC, 17 Dec 2026: holding a stick moved the pointer, a button pressed the left button).
const PAD_MOUSE_LOOKS: u32 = 15;

/// The keys and mouse buttons held (one bit per virtual key) and where the pointer is.
#[derive(Clone, Copy, Default, PartialEq)]
struct KeysAndPointer {
    held: [u64; 4],
    pointer: (i32, i32),
}

impl KeysAndPointer {
    /// Something pressed since `before` (a key or button that wasn't held), or the pointer moved more than 2 px. With
    /// `keys_only` (a controller is driving the mouse), only keyboard keys count.
    fn used_since(&self, before: &KeysAndPointer, keys_only: bool) -> bool {
        let mut mouse = [0u64; 4];
        if keys_only {
            for vk in MOUSE_BUTTONS {
                mouse[(vk / 64) as usize] |= 1 << (vk % 64);
            }
        }
        let pressed = (0..4).any(|i| self.held[i] & !before.held[i] & !mouse[i] != 0);
        let moved = (self.pointer.0 - before.pointer.0).abs() > 2 || (self.pointer.1 - before.pointer.1).abs() > 2;
        pressed || (moved && !keys_only)
    }
}

impl InputWatch {
    /// One look: what the controllers and the keyboard and mouse do now. Some(mode) when it changes.
    fn look(&mut self, pad: Option<u64>, keys: KeysAndPointer) -> Option<u32> {
        let pad_moved = pad.is_some() && self.pad.is_some() && pad != self.pad;
        let held = pad.is_some_and(|s| s != 0);
        self.since_pad_held = if held { 0 } else { self.since_pad_held.saturating_add(1) };
        let pad_drives_mouse = self.since_pad_held <= PAD_MOUSE_LOOKS;
        let key_used = self.keys.is_some_and(|before| keys.used_since(&before, pad_drives_mouse));
        self.pad = pad;
        self.keys = Some(keys);
        if pad_moved {
            Some(MODE_CONTROLLER)
        } else if key_used {
            Some(MODE_KEYBOARD)
        } else {
            None
        }
    }
}

/// The keys and mouse buttons held right now and the pointer's place. The controller's own virtual keys (0xC3-0xDA,
/// which some drivers report) are left out: they are the controller.
fn keys_and_pointer() -> KeysAndPointer {
    use windows::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState;
    let mut k = KeysAndPointer::default();
    for vk in 1..=0xFEu16 {
        if (0xC3..=0xDA).contains(&vk) {
            continue;
        }
        if unsafe { GetAsyncKeyState(vk as i32) } as u16 & 0x8000 != 0 {
            k.held[(vk / 64) as usize] |= 1 << (vk % 64);
        }
    }
    let mut p = POINT::default();
    if unsafe { GetCursorPos(&mut p) }.is_ok() {
        k.pointer = (p.x, p.y);
    }
    k
}

/// The hotkey under the button: the controller's in controller mode (INPUT_MODE), else the key.
fn label() -> Option<String> {
    let controller = match INPUT_MODE.load(Ordering::SeqCst) {
        MODE_CONTROLLER => true,
        MODE_KEYBOARD => false,
        _ => ROW.lock().unwrap().is_some_and(|r| r.1),
    };
    STATE.lock().unwrap().as_ref().and_then(|s| pick_label(controller, s, crate::pad_icons::label))
}

/// Which hotkey to show: the controller's in controller mode, the key otherwise; whichever is set when only one is
/// (a player who only uses a controller has no key, and the controller's label is all there is to show).
/// The controller's is its buttons' icons where there are `icons` for them (pad_icons.rs), else their names.
fn pick_label(controller: bool, s: &State, icons: impl Fn(u32) -> Option<String>) -> Option<String> {
    let pad = (s.pad_buttons != 0 && !s.pad_label.is_empty()).then(|| icons(s.pad_buttons).unwrap_or_else(|| s.pad_label.clone()));
    let key = (s.hotkey_vk != 0 && !s.hotkey_label.is_empty()).then(|| s.hotkey_label.clone());
    if controller { pad.or(key) } else { key.or(pad) }
}

/// A controller button's icon in a pill this high: its side, and the room between two.
fn pad_icon_size(pill_h: i32) -> (i32, i32) {
    ((pill_h - (pill_h / 10).max(1) * 2).max(1), (pill_h / 8).max(2))
}

/// The pill's width for `text` at `font` px (the game's pills fit their text with ~12 px each side at 4K).
unsafe fn pill_width(text: &str, font: i32, k: f64) -> i32 {
    if let Some(buttons) = crate::pad_icons::buttons(text) {
        let (side, gap) = pad_icon_size((ROW_PILL_H * k).round() as i32);
        let all = buttons.len() as i32 * (side + gap) - gap;
        return (all + (16.0 * k) as i32).max((ROW_PILL_MIN_W * k).round() as i32);
    }
    let dc = CreateCompatibleDC(None);
    let f = CreateFontW(-font, 0, 0, 0, 600, 0, 0, 0, DEFAULT_CHARSET, OUT_DEFAULT_PRECIS, CLIP_DEFAULT_PRECIS, CLEARTYPE_QUALITY, 0, w!("Segoe UI"));
    let old = SelectObject(dc, f.into());
    let wide: Vec<u16> = text.encode_utf16().collect();
    let mut size = SIZE::default();
    let _ = GetTextExtentPoint32W(dc, &wide, &mut size);
    SelectObject(dc, old);
    let _ = DeleteObject(f.into());
    let _ = DeleteDC(dc);
    (size.cx + (24.0 * k) as i32).max((ROW_PILL_MIN_W * k).round() as i32)
}

/// In the game's icon row (no saved spot), or where the player dragged it.
unsafe fn layout(hwnd: HWND, game: HWND) -> Option<Layout> {
    // a saved spot that's no longer on any screen (a monitor unplugged): back in the icon row
    let saved = STATE.lock().unwrap().as_ref().and_then(|s| s.x.zip(s.y)).filter(|&(x, y)| {
        !MonitorFromPoint(POINT { x: x + BASE_SIZE / 2, y: y + BASE_SIZE / 2 }, MONITOR_DEFAULTTONULL).is_invalid()
    });
    let text = label();
    // the game's icon size wherever the button is (dragged, it was drawn at 44 px x display scale: far smaller)
    let mut rect = RECT::default();
    let game_k = (!game.is_invalid() && GetClientRect(game, &mut rect).is_ok() && rect.bottom >= 100)
        .then(|| ui_scale(rect.right, rect.bottom));
    let (k, icon, x0, y_icon) = match saved {
        None => {
            let k = game_k?;
            let mut p = POINT::default();
            let _ = ClientToScreen(game, &mut p);
            let icon = (ROW_ICON * k).round() as i32;
            let chat = ROW.lock().unwrap().map_or(ROW_CHAT, |r| r.0);
            let cx = (p.x + PICTURE_LEFT.load(Ordering::SeqCst) as i32) as f64 + (chat - ROW_STEP) * k;
            let cy = p.y as f64 + rect.bottom as f64 - ROW_ICON_UP * k;
            (k, icon, cx, cy)
        }
        Some((x, y)) => {
            let k = game_k.unwrap_or_else(|| GetDpiForWindow(hwnd).max(96) as f64 / 96.0 * BASE_SIZE as f64 / ROW_ICON);
            let icon = (ROW_ICON * k).round() as i32;
            (k, icon, x as f64 + icon as f64 / 2.0, y as f64 + icon as f64 / 2.0)
        }
    };
    let font = (ROW_FONT * k).round().max(9.0) as i32;
    let pill_h = (ROW_PILL_H * k).round() as i32;
    let pill_w = text.as_deref().map(|t| pill_width(t, font, k));
    let w = icon.max(pill_w.unwrap_or(0));
    let gap = ((ROW_ICON_UP - ROW_PILL_UP) * k - (ROW_ICON + ROW_PILL_H) * k / 2.0).round() as i32;
    let h = icon + pill_w.map_or(0, |_| gap + pill_h);
    let pill = pill_w.map(|pw| ((w - pw) / 2, icon + gap, pw, pill_h));
    Some(Layout { x: (x0 - w as f64 / 2.0).round() as i32, y: (y_icon - icon as f64 / 2.0).round() as i32, w, h, icon, pill, font })
}

/// The key pill: a light grey rounded box with the hotkey in dark text, like the game's own labels.
unsafe fn draw_pill(dc: windows::Win32::Graphics::Gdi::HDC, bits: *mut u8, width: i32, l: &Layout, text: &str) {
    let Some((px, py, pw, ph)) = l.pill else { return };
    let r = (8.0 * ph as f64 / ROW_PILL_H).max(2.0);
    let inside = |x: i32, y: i32| -> f64 {
        // coverage of a pixel by the rounded rectangle (soft edge one pixel wide)
        let (fx, fy) = (x as f64 + 0.5 - px as f64, y as f64 + 0.5 - py as f64);
        let (cx, cy) = (fx.clamp(r, pw as f64 - r), fy.clamp(r, ph as f64 - r));
        let d = ((fx - cx).powi(2) + (fy - cy).powi(2)).sqrt();
        (r + 0.5 - d).clamp(0.0, 1.0)
    };
    for y in py..py + ph {
        for x in px..px + pw {
            let a = inside(x, y);
            let at = ((y * width + x) * 4) as usize;
            for c in 0..3 {
                *bits.add(at + c) = (PILL_BG[2 - c] as f64 * a) as u8;
            }
            *bits.add(at + 3) = (255.0 * a) as u8;
        }
    }
    if let Some(buttons) = crate::pad_icons::buttons(text) {
        // the buttons' icons side by side, over the pill (premultiplied, as the pill is)
        let (side, gap) = pad_icon_size(ph);
        let mut x0 = px + (pw - (buttons.len() as i32 * (side + gap) - gap)) / 2;
        for button in buttons {
            let icon = crate::pad_icons::picture(button).and_then(|png| decode(png, side as u32));
            for (i, p) in icon.iter().flat_map(|icon| icon.chunks_exact(4)).enumerate() {
                let (x, y) = (x0 + i as i32 % side, py + (ph - side) / 2 + i as i32 / side);
                let at = ((y * width + x) * 4) as usize;
                for (c, v) in p.iter().enumerate() {
                    *bits.add(at + c) = (*v as u32 + *bits.add(at + c) as u32 * (255 - p[3] as u32) / 255).min(255) as u8;
                }
            }
            x0 += side + gap;
        }
        return;
    }
    let _ = GdiFlush();
    let f = CreateFontW(-l.font, 0, 0, 0, 600, 0, 0, 0, DEFAULT_CHARSET, OUT_DEFAULT_PRECIS, CLIP_DEFAULT_PRECIS, CLEARTYPE_QUALITY, 0, w!("Segoe UI"));
    let old = SelectObject(dc, f.into());
    SetBkMode(dc, TRANSPARENT);
    SetTextColor(dc, COLORREF(PILL_TEXT[0] as u32 | (PILL_TEXT[1] as u32) << 8 | (PILL_TEXT[2] as u32) << 16));
    let mut wide: Vec<u16> = text.encode_utf16().collect();
    let mut rect = RECT { left: px, top: py, right: px + pw, bottom: py + ph };
    DrawTextW(dc, &mut wide, &mut rect, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
    let _ = GdiFlush();
    SelectObject(dc, old);
    let _ = DeleteObject(f.into());
    // GDI text leaves alpha at 0: the pill is solid, so give every pixel inside it its coverage back
    for y in py..py + ph {
        for x in px..px + pw {
            let at = ((y * width + x) * 4) as usize;
            *bits.add(at + 3) = (255.0 * inside(x, y)) as u8;
        }
    }
}

/// Draws the button (icon, and the key pill under it) at its spot (layered window, per-pixel alpha).
static LAST_LAYOUT: Mutex<Option<Layout>> = Mutex::new(None);

unsafe fn paint(hwnd: HWND, l: &Layout) {
    *LAST_LAYOUT.lock().unwrap() = Some(*l);
    let (w, h) = (l.w.max(1), l.h.max(1));
    let icon = picture(l.icon as u32);
    let screen = GetDC(None);
    let dc = CreateCompatibleDC(Some(screen));
    let info = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: w,
            biHeight: -h,
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB.0,
            ..Default::default()
        },
        ..Default::default()
    };
    let mut bits = std::ptr::null_mut();
    if let Ok(bitmap) = CreateDIBSection(Some(dc), &info, DIB_RGB_COLORS, &mut bits, None, 0) {
        let out = bits as *mut u8;
        std::ptr::write_bytes(out, 0, (w * h * 4) as usize);
        let ox = (w - l.icon) / 2;
        for row in 0..l.icon {
            std::ptr::copy_nonoverlapping(icon.as_ptr().add((row * l.icon * 4) as usize), out.add(((row * w + ox) * 4) as usize), (l.icon * 4) as usize);
        }
        let old = SelectObject(dc, bitmap.into());
        if let Some(text) = label() {
            draw_pill(dc, out, w, l, &text);
            if !ANY_ON.load(Ordering::SeqCst) {
                if let Some((px, py, pw, ph)) = l.pill {
                    for y in py..py + ph {
                        for x in px..px + pw {
                            let at = ((y * w + x) * 4) as usize;
                            for c in 0..4 {
                                *out.add(at + c) = (*out.add(at + c) as u32 * 55 / 100) as u8;
                            }
                        }
                    }
                }
            }
        }
        let blend = BLENDFUNCTION { BlendOp: AC_SRC_OVER as u8, BlendFlags: 0, SourceConstantAlpha: 255, AlphaFormat: AC_SRC_ALPHA as u8 };
        let at = POINT { x: l.x, y: l.y };
        let extent = SIZE { cx: w, cy: h };
        let zero = POINT::default();
        let _ = UpdateLayeredWindow(hwnd, Some(screen), Some(&at), Some(&extent), Some(dc), Some(&zero), COLORREF(0), Some(&blend), ULW_ALPHA);
        SelectObject(dc, old);
        let _ = DeleteObject(bitmap.into());
    }
    let _ = DeleteDC(dc);
    ReleaseDC(None, screen);
}

/// The game's own icon row is showing: its Chat and Emoticon key pills (light grey with a dark key name) are where
/// they belong. Read from the app's shared capture, a small strip at the bottom left.
/// `every`: how far apart the looks are (ms), which is how often the capture copies the strip for us.
fn row_visible(reader: &mut crate::capture::AppReader, game: HWND, every: u32) -> Option<bool> {
    let mut rect = RECT::default();
    if unsafe { GetClientRect(game, &mut rect) }.is_err() || rect.bottom < 100 {
        return None;
    }
    let (cw, ch) = (rect.right as f64, rect.bottom as f64);
    let k = ui_scale(rect.right, rect.bottom);
    // the bottom left at 4K: x 0-1400, y 1985-2120 (the icons, then their key labels)
    // (further in a window wider than 16:9: its picture can begin after black at the left)
    let side = ((cw - ch * 16.0 / 9.0) / 2.0).max(0.0).round();
    let (x0, x1) = (0.0, side + ROW_SCAN_W * k);
    let (y0, y1) = (ch - (2160.0 - ROW_SCAN_TOP) * k, ch - (2160.0 - ROW_SCAN_BOTTOM) * k);
    let share = |v: f64, size: f64| ((v / size).clamp(0.0, 1.0) * 65535.0) as u16;
    let area = [share(x0, cw), share(y0, ch), share(x1, cw), share(y1, ch)];
    let (w, h, px) = reader.read(game.0 as isize, area, every)?;
    // the button itself can be in the picture (Desktop Duplication): its own icon isn't one of the game's. Only when it
    // overlaps the strip: dragged just above Chat it shares Chat's columns, and skipping those lost Chat, which left a
    // controller's two-icon row (Chat, Emoticon) with one icon, so the button hid as soon as a controller was used
    let mut p = POINT::default();
    let _ = unsafe { ClientToScreen(game, &mut p) };
    let (sy0, sy1) = (p.y as f64 + y0, p.y as f64 + y1);
    let skip = LAST_LAYOUT.lock().unwrap().filter(|l| (l.y as f64) < sy1 && ((l.y + l.h) as f64) > sy0)
        .map(|l| ((l.x - p.x) as f64, (l.x + l.w - p.x) as f64));
    let (row, left) = row_in_strip(w, h, &px, (side, x1), k, skip);
    if row.is_some() {
        PICTURE_LEFT.store(left as u32, Ordering::SeqCst);
    }
    if let Some(r) = row {
        let close = |a: (f64, bool), b: (f64, bool)| (a.0 - b.0).abs() < 6.0 && a.1 == b.1;
        let mut seen = ROW.lock().unwrap();
        let mut next = ROW_NEXT.lock().unwrap();
        if seen.is_none() || seen.is_some_and(|s| close(s, r)) || next.is_some_and(|n| close(n, r)) {
            *seen = Some(r); // the first sighting, the same row, or a new one seen twice in a row
            *next = None;
            // the game's own labels say which mode it shows: they confirm or correct the last device used
            INPUT_MODE.store(if r.1 { MODE_CONTROLLER } else { MODE_KEYBOARD }, Ordering::SeqCst);
        } else {
            *next = Some(r);
        }
    }
    Some(row.is_some())
}

/// The icon row in a strip that also holds the `side` px (of `width`) a wide window's picture may begin after, and where
/// that picture begins: at the window's edge, or, when no row is there and the side is black, after it. `skip` in the
/// window's px.
fn row_in_strip(w: u32, h: u32, px: &[u8], (side, width): (f64, f64), k: f64, skip: Option<(f64, f64)>) -> (Option<(f64, bool)>, f64) {
    let from = (side * w as f64 / width).round() as u32;
    if from == 0 || from >= w {
        return (icon_row(w, h, px, skip.map(|(a, b)| (a / k, b / k))), 0.0);
    }
    let wide = w - from;
    let cut = |x0: u32| -> Vec<u8> { (0..h).flat_map(|y| px[((y * w + x0) * 4) as usize..][..(wide * 4) as usize].iter().copied()).collect() };
    let row_at = |x0: u32, left: f64| icon_row(wide, h, &cut(x0), skip.map(|(a, b)| ((a - left) / k, (b - left) / k)));
    if let Some(r) = row_at(0, 0.0) {
        return (Some(r), 0.0);
    }
    let dark = (0..h).flat_map(|y| (0..from).map(move |x| ((y * w + x) * 4) as usize)).filter(|&at| px[at..at + 3].iter().all(|&c| c <= 12)).count();
    if dark as f64 >= 0.875 * (from * h) as f64 { (row_at(from, side), side) } else { (None, 0.0) }
}

const ROW_SCAN_W: f64 = 1400.0;
const ROW_SCAN_TOP: f64 = 1985.0; // icons 84 px high, centred at 2027
const ROW_SCAN_LABELS: f64 = 2082.0; // key labels (pills or controller buttons) 2082-2120
const ROW_SCAN_BOTTOM: f64 = 2120.0;

/// The game's icon row in a picture of the bottom left (BGRA, ROW_SCAN_W x ROW_SCAN_TOP-ROW_SCAN_BOTTOM in 4K units):
/// (x of Chat, its first icon, in 4K units; a controller's row), or None when it isn't there. The icons are white
/// shapes (the same with a keyboard or a controller), each with its key label under it: a light grey pill with dark
/// text, or a dark controller button. Two or more of them from the left edge, evenly apart. `skip`: the button's own
/// spot (4K units), left out.
fn icon_row(w: u32, h: u32, px: &[u8], skip: Option<(f64, f64)>) -> Option<(f64, bool)> {
    let sx = w as f64 / ROW_SCAN_W;
    let to_y = |v: f64| (((v - ROW_SCAN_TOP) / (ROW_SCAN_BOTTOM - ROW_SCAN_TOP) * h as f64) as u32).min(h);
    let (icon_top, icon_bottom, label_top) = (0, to_y(ROW_SCAN_TOP + 84.0), to_y(ROW_SCAN_LABELS));
    let pixel = |x: u32, y: u32| {
        let p = &px[((y * w + x) * 4) as usize..][..3];
        (*p.iter().min().unwrap(), *p.iter().max().unwrap())
    };
    let rows = icon_bottom.saturating_sub(icon_top).max(1);
    let white = |x: u32| (icon_top..icon_bottom).filter(|&y| { let (lo, hi) = pixel(x, y); lo >= 225 && hi - lo < 25 }).count() as u32;
    // runs of columns with some white (an icon), letting small gaps inside one icon join up
    let gap = (12.0 * sx).max(1.0) as u32;
    let mut icons: Vec<(f64, f64, bool)> = Vec::new(); // (left, right) in 4K units, a controller button under it
    let mut run: Option<(u32, u32, u32)> = None;
    let mut keep = |(a, b, sum): (u32, u32, u32)| {
        let width = (b - a + 1) as f64 / sx;
        let fill = sum as f64 / ((b - a + 1) * rows) as f64;
        // an icon's size and fill (the floor, sky or a bright menu isn't a 45-110 px white shape)
        if !(45.0..=110.0).contains(&width) || !(0.2..=0.8).contains(&fill) {
            return;
        }
        // its key label under it: a light grey pill, or a dark controller button with its white ring and letter (a
        // menu's dark background alone isn't one: the Shop's white tab names on dark nearly passed)
        let (mut light, mut dark, mut n) = (0u32, 0u32, 0u32);
        for y in label_top..h {
            for x in a..=b {
                let (lo, hi) = pixel(x, y);
                light += (lo >= 185 && hi - lo < 30) as u32;
                dark += (hi < 110) as u32;
                n += 1;
            }
        }
        let pill = light * 100 >= n * 25;
        let pad_button = dark * 100 >= n * 30 && light * 100 >= n * 4;
        let (left, right) = (a as f64 / sx, b as f64 / sx);
        if skip.is_some_and(|(s0, s1)| left < s1 && right > s0) {
            return;
        }
        if n > 0 && (pill || pad_button) {
            icons.push((left, right, pad_button && !pill));
        }
    };
    for x in 0..w {
        let c = white(x);
        let on = c as f64 >= rows as f64 * 0.12;
        run = match run {
            Some((a, b, sum)) if on || x - b <= gap => Some((a, if on { x } else { b }, sum + c)),
            Some(r) => {
                keep(r);
                on.then_some((x, x, c))
            }
            None => on.then_some((x, x, c)),
        };
    }
    if let Some(r) = run {
        keep(r);
    }
    // the row starts near the left edge; it ends at the first wider gap (the round menu buttons further right)
    let centers: Vec<f64> = icons.iter().map(|(a, b, _)| (a + b) / 2.0).collect();
    if centers.first().map_or(true, |&c| c > 600.0) {
        return None;
    }
    let row = centers.len() >= 2 && (100.0..=200.0).contains(&(centers[1] - centers[0]));
    row.then(|| (centers[0], icons[0].2))
}

struct Press {
    start: POINT,
    window: POINT,
    dragging: bool,
}

static PRESS: Mutex<Option<(i32, i32, i32, i32, bool)>> = Mutex::new(None);

fn press() -> Option<Press> {
    PRESS.lock().unwrap().map(|(sx, sy, wx, wy, d)| Press { start: POINT { x: sx, y: sy }, window: POINT { x: wx, y: wy }, dragging: d })
}

fn set_press(p: Option<Press>) {
    *PRESS.lock().unwrap() = p.map(|p| (p.start.x, p.start.y, p.window.x, p.window.y, p.dragging));
}

/// General Settings › Screen capture › Use your own picture: a file dialog, then that picture on the button.
pub fn choose_icon() {
    if let Some(file) = unsafe { pick_image(HWND::default()) } {
        use_icon(&file);
    }
}

unsafe fn pick_image(owner: HWND) -> Option<PathBuf> {
    let mut file = [0u16; 1024];
    let filter: Vec<u16> = format!("{}\0*.png;*.jpg;*.jpeg;*.gif;*.bmp;*.ico;*.webp\0\0", alogs_i18n::t("button.pick.filter")).encode_utf16().collect();
    let title: Vec<u16> = alogs_i18n::t("button.pick.title").encode_utf16().chain([0]).collect();
    let mut ofn = OPENFILENAMEW {
        lStructSize: std::mem::size_of::<OPENFILENAMEW>() as u32,
        hwndOwner: owner,
        lpstrFilter: PCWSTR(filter.as_ptr()),
        lpstrFile: PWSTR(file.as_mut_ptr()),
        nMaxFile: file.len() as u32,
        lpstrTitle: PCWSTR(title.as_ptr()),
        Flags: OFN_FILEMUSTEXIST | OFN_NOCHANGEDIR,
        ..Default::default()
    };
    if !GetOpenFileNameW(&mut ofn).as_bool() {
        return None;
    }
    let len = file.iter().position(|&c| c == 0).unwrap_or(file.len());
    Some(PathBuf::from(String::from_utf16_lossy(&file[..len])))
}

unsafe extern "system" fn proc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match msg {
        WM_MOUSEACTIVATE => LRESULT(MA_NOACTIVATE as isize), // clicks never take the focus from the game
        WM_SETCURSOR => {
            let locked = STATE.lock().unwrap().as_ref().map_or(false, |s| s.locked);
            let _ = SetCursor(LoadCursorW(None, if locked { IDC_HAND } else { IDC_SIZEALL }).ok());
            LRESULT(1)
        }
        WM_LBUTTONDOWN => {
            WINDOW_DOWN_AT.store(now_ms(), Ordering::SeqCst);
            let mut at = POINT::default();
            let _ = GetCursorPos(&mut at);
            let mut rect = RECT::default();
            let _ = GetWindowRect(hwnd, &mut rect);
            set_press(Some(Press { start: at, window: POINT { x: rect.left, y: rect.top }, dragging: false }));
            SetCapture(hwnd);
            crate::app_log(&format!("button: pressed, plug-ins {}", if ANY_ON.load(Ordering::SeqCst) { "on" } else { "off" }));
            LRESULT(0)
        }
        WM_MOUSEMOVE => {
            if let Some(mut p) = press().filter(|_| GetCapture() == hwnd) {
                let locked = STATE.lock().unwrap().as_ref().map_or(false, |s| s.locked);
                let mut at = POINT::default();
                let _ = GetCursorPos(&mut at);
                let (dx, dy) = (at.x - p.start.x, at.y - p.start.y);
                if !locked && (p.dragging || dx.abs() > DRAG_PX || dy.abs() > DRAG_PX) {
                    p.dragging = true;
                    let _ = SetWindowPos(hwnd, None, p.window.x + dx, p.window.y + dy, 0, 0, SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE);
                    set_press(Some(p));
                }
            }
            LRESULT(0)
        }
        WM_LBUTTONUP => {
            let p = press();
            crate::app_log(&format!("button: released ({})", match &p { Some(q) if q.dragging => "dragged", Some(_) => "a click", None => "no press seen" }));
            set_press(None);
            let _ = ReleaseCapture();
            match p {
                Some(p) if p.dragging => {
                    // the icon's centre where it was let go, as the corner of the icon size used off the row
                    let mut rect = RECT::default();
                    let _ = GetWindowRect(hwnd, &mut rect);
                    let l = LAST_LAYOUT.lock().unwrap().unwrap_or(Layout { x: 0, y: 0, w: rect.right - rect.left, h: 0, icon: BASE_SIZE, pill: None, font: 0 });
                    let base = (BASE_SIZE as f64 * GetDpiForWindow(hwnd).max(96) as f64 / 96.0).round() as i32;
                    let (cx, cy) = (rect.left + l.w / 2, rect.top + l.icon / 2);
                    with_state(|s| (s.x, s.y) = (Some(cx - base / 2), Some(cy - base / 2)));
                }
                Some(_) => master_toggle(),
                None => {}
            }
            LRESULT(0)
        }
        WM_CAPTURECHANGED => {
            if press().is_some() { crate::app_log("button: the press was taken away before the release (mouse capture lost)"); }
            set_press(None); // the press is over even without a button-up (it kept the button showing everywhere)
            LRESULT(0)
        }
        WM_HOTKEY if wparam.0 as i32 == HOTKEY_ID => {
            crate::app_log("button: hotkey pressed");
            master_toggle();
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

unsafe fn run() {
    let _ = SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
    {
        let mut guard = STATE.lock().unwrap();
        guard.get_or_insert_with(load);
    }
    refresh();
    let Ok(module) = GetModuleHandleW(None) else { return };
    let class = w!("aLogsCaptureButton");
    let wc = WNDCLASSW { lpfnWndProc: Some(proc), hInstance: module.into(), lpszClassName: class, ..Default::default() };
    RegisterClassW(&wc);
    if !WANTED.load(Ordering::SeqCst) {
        return; // the game went before the button was made
    }
    let Ok(hwnd) = CreateWindowExW(
        WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
        class,
        w!("aLogs screen capture"),
        WS_POPUP,
        0,
        0,
        BASE_SIZE,
        BASE_SIZE,
        None,
        None,
        Some(module.into()),
        None,
    ) else {
        return;
    };
    WINDOW.store(hwnd.0 as isize, Ordering::SeqCst);
    // in screen captures like every aLogs overlay (General Settings › Overlays show in recordings and screenshots);
    // the row check skips the button's own columns, and the other readers cover its spot (capture.rs, overlay windows)
    let mut excluded: Option<bool> = None;
    let mut in_recordings = (0u64, true); // (read at, the setting)
    let _ = SetTimer(Some(hwnd), TIMER_FOLLOW, ROW_CHECK_MS, None);
    let _ = SetTimer(Some(hwnd), TIMER_PAD, 33, None);
    // the hook on a thread of its own that does nothing else: Windows waits for it on every mouse event, and this
    // thread is sometimes busy (the icon-row check), which would make the whole PC's mouse lag. It ends (the hook off)
    // when this thread asks, as the game goes. And it goes first on the processor: the app runs below normal priority
    // by default, so with the processor full (a player's PC at 70-82% in a match, 7 Dec) this thread waited its turn
    // behind every other program, and every mouse movement of the PC waited with it.
    let (hook_tx, hook_rx) = std::sync::mpsc::channel();
    let hook_thread = std::thread::spawn(move || unsafe {
        use windows_sys::Win32::System::Threading::{GetCurrentThread, GetCurrentThreadId, SetThreadPriority, THREAD_PRIORITY_TIME_CRITICAL};
        // (what alogs-capture's hook_thread_first does, done here: the app has that crate for its tests only, so a
        // call into it compiled in the tests and not in the app itself)
        let first = SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_TIME_CRITICAL) != 0;
        crate::app_log(&format!("button: the mouse hook's thread goes first on the processor: {}", if first { "yes" } else { "no (Windows refused)" }));
        let mut msg = MSG::default();
        let _ = PeekMessageW(&mut msg, None, WM_USER, WM_USER, PM_NOREMOVE); // its message queue, for the WM_QUIT
        let _ = hook_tx.send(GetCurrentThreadId());
        let Ok(hook) = SetWindowsHookExW(WH_MOUSE_LL, Some(mouse_hook), None, 0) else {
            crate::app_log("button: the mouse hook didn't start (clicks the game takes won't reach the button)");
            return;
        };
        HOOKS.fetch_add(1, Ordering::SeqCst);
        while GetMessageW(&mut msg, None, 0, 0).as_bool() {}
        let _ = UnhookWindowsHookEx(hook);
        HOOKS.fetch_sub(1, Ordering::SeqCst);
    });
    let hook_tid = hook_rx.recv().ok();
    let mut pad_was = 0; // the controller buttons held at the last check
    let mut game_in_front = false; // from the last 250 ms check (finding the game window is too slow for 30/s)
    let mut shown = false;
    let mut drawn: Option<(Layout, bool, Option<String>, Option<PathBuf>)> = None;
    let mut hotkey: Option<(u32, u32)> = None; // (key, modifiers), registered while the game is in front
    let mut reader = crate::capture::AppReader::new();
    let mut logged_game: isize = 0; // the game window last noted in app.log
    let mut row_seen = 0u64; // when the game's icon row was last seen (hidden 1.5 s without a picture to tell)
    // when the row went missing in fresh pictures (0: it hasn't): hidden once it's been gone ROW_GONE_MS, so the button
    // leaves with the game's icons (B8: it lingered 1.5 s); a bright flash over the row lasts a frame or two
    let mut row_missed = 0u64;
    let mut pace = RowPace::default(); // Dev switch button-row-steady: how often the row is looked at
    let mut front_watch = FrontWatch::default();
    let mut input_watch = InputWatch::default();
    let mut msg = MSG::default();
    while GetMessageW(&mut msg, None, 0, 0).as_bool() {
        if !WANTED.load(Ordering::SeqCst) {
            break; // the game has gone: everything below goes with it
        }
        if msg.message == WM_TIMER && msg.hwnd == hwnd && msg.wParam.0 == TIMER_PAD {
            let click = HOOK_CLICK_AT.load(Ordering::SeqCst);
            if click != 0 && now_ms().saturating_sub(click) >= 50 {
                let down = HOOK_DOWN_AT.swap(0, Ordering::SeqCst);
                HOOK_CLICK_AT.store(0, Ordering::SeqCst);
                // the window got this press itself (WM_LBUTTONDOWN within a moment of the hook's): it handled it
                if down != 0 && WINDOW_DOWN_AT.load(Ordering::SeqCst) + 250 < down {
                    crate::app_log("button: a click the game held on to - switching from the mouse hook");
                    master_toggle();
                }
            }
            if let Some(mode) = input_watch.look(crate::gamepad::activity(), keys_and_pointer()) {
                if INPUT_MODE.swap(mode, Ordering::SeqCst) != mode {
                    let _ = PostMessageW(Some(hwnd), WM_REFRESH, WPARAM(0), LPARAM(0)); // the label follows at once
                }
            }
            let want = STATE.lock().unwrap().as_ref().map_or(0, |s| s.pad_buttons);
            // followed behind other windows too: a hold that began there is not a press once the game is back in front
            let held = if want != 0 { crate::gamepad::held() } else { 0 };
            if game_in_front && crate::gamepad::hotkey_pressed(want, pad_was, held) {
                master_toggle();
            }
            pad_was = held;
            continue;
        }
        if (msg.message == WM_TIMER && msg.hwnd == hwnd) || (msg.message == WM_REFRESH && msg.hwnd == hwnd) {
            let game = HWND(crate::capture::find_game() as _);
            if !game.is_invalid() && game.0 as isize != logged_game {
                logged_game = game.0 as isize;
                let elevated = game_elevated(game);
                crate::elevated_session::set_game_elevated(elevated);   // the notice and its button (elevated_session.rs)
                crate::app_log(&format!("button: game window found; the game runs as administrator: {}", match elevated {
                    Some(true) if crate::elevated_session::app_elevated() => "yes, and so does aLogs (everything reaches it; nothing to offer)",
                    Some(true) => "yes (Windows then keeps its keys and clicks from aLogs: the Dashboard offers to let the meter and Sanctum Helper reach it)",
                    Some(false) => "no",
                    None => "unknown",
                }));
            }
            let front = GetForegroundWindow();
            // what has the foreground whenever the game loses it, and for how long (FrontWatch)
            if game.is_invalid() {
                front_watch = FrontWatch::default();
            } else if let Some(line) = front_watch.pass(now_ms(), front == game, || front_owner(front, hwnd)) {
                crate::app_log(&line);
            }
            let in_front = !game.is_invalid() && (front == game || front == hwnd || press().is_some());
            game_in_front = !game.is_invalid() && (front == game || front == hwnd);
            let s = STATE.lock().unwrap().clone().unwrap_or_else(load);
            // the hotkey works only while the game is in front, so the key keeps its normal use elsewhere
            let want_key = (in_front && s.hotkey_vk != 0).then_some((s.hotkey_vk, s.hotkey_mods));
            if want_key != hotkey {
                let _ = UnregisterHotKey(Some(hwnd), HOTKEY_ID);
                hotkey = want_key.filter(|&(vk, mods)| {
                    let ok = RegisterHotKey(Some(hwnd), HOTKEY_ID, HOT_KEY_MODIFIERS(mods) | MOD_NOREPEAT, vk).is_ok();
                    if !ok { crate::app_log(&format!("button: the hotkey (key {vk}) couldn't be claimed: another program has it")); }
                    ok
                });
            }
            // in the icon row: only while the game shows it (capture off: we can't see it, so while in front)
            let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64);
            // the row is checked dragged or not: it also tells keyboard from controller (the label under the button)
            if s.show && in_front {
                if let Some(r) = reader.as_mut() {
                    // Dev switch button-row-steady (RowPace). Off: a look on every pass, 125 ms apart, as always
                    let steady = crate::dev::on("button-row-steady");
                    let hints = if steady { row_hints(game) } else { RowHints::default() };
                    let nudge = steady && (msg.message == WM_REFRESH || press().is_some() || ROW_NEXT.lock().unwrap().is_some());
                    let (every, line) = pace.pass(steady, now, hints, nudge);
                    if let Some(line) = line {
                        crate::app_log(&line);
                    }
                    let found = every.map(|every| (row_visible(r, game, every), every));
                    if let Some((found, every)) = found {
                        pace.found(now, found, every);
                    }
                    match found.and_then(|(found, _)| found) {
                        Some(true) => {
                            // a miss that came back within 2 s: how long the game's flashes hide the row (tunes ROW_GONE_MS)
                            if row_missed != 0 && now.saturating_sub(row_missed) < 2000 {
                                crate::app_log(&format!("button: icon row missed for {} ms, then back", now - row_missed));
                            }
                            (row_seen, row_missed) = (now, 0)
                        }
                        Some(false) if row_missed == 0 => row_missed = now,
                        _ => {}
                    }
                }
            }
            // dragged elsewhere too: it's part of the game's HUD, so it hides with the icons (it showed on the patch
            // screen, in menus and on the map); without the app's capture it can't tell, so it stays
            let row = if !(s.show && in_front) {
                false // no need to look (and no capture asked for) while it can't show anyway
            } else if s.always {
                // the player wants it whenever the game is in front (the row is still read for the label)
                true
            } else if reader.is_none() {
                s.x.is_some()
            } else {
                let hide_ms = s.hide_ms;
                (now.saturating_sub(row_seen) < 1500.max(hide_ms) && (row_missed == 0 || now.saturating_sub(row_missed) < hide_ms))
                    || press().is_some()
            };
            let wanted = s.show && in_front && row;
            // out of captures when the player hid overlays from them, or for the moment a proof is taken. (Windows 10
            // drops the window's picture for it: hidden meanwhile, and drawn again below. Not while it is dragged.)
            if now.saturating_sub(in_recordings.0) >= 2000 {
                let v = crate::read_settings().pointer("/overlay/in_recordings").and_then(serde_json::Value::as_bool).unwrap_or(true);
                in_recordings = (now, v);
            }
            let exclude = !in_recordings.1 || reader.as_ref().is_some_and(|r| r.clean_now());
            if excluded.unwrap_or(false) != exclude && press().is_none() {
                if shown {
                    let _ = ShowWindow(hwnd, SW_HIDE);
                    shown = false;
                }
                if !alogs_capture::win::hide_from_capture(hwnd.0 as usize, exclude) && excluded.is_none() {
                    crate::app_log("button: Windows doesn't keep it out of captures");
                }
                (excluded, drawn) = (Some(exclude), None);
            }
            if wanted {
                if let Some(l) = layout(hwnd, game) {
                    let look = (l, ANY_ON.load(Ordering::SeqCst), label(), s.icon.clone());
                    if drawn.as_ref() != Some(&look) && press().map_or(true, |p| !p.dragging) {
                        paint(hwnd, &l);
                        drawn = Some(look);
                    }
                }
            }
            if let Some(r) = reader.as_ref() {
                let spot = LAST_LAYOUT.lock().unwrap().filter(|_| wanted).map(|l| (l.x, l.y, l.x + l.w, l.y + l.h));
                r.publish_overlays(crate::capture::OWNER_APP, spot.as_slice());
            }
            if wanted != shown {
                crate::app_log(&format!("button: {} (game in front {in_front}, row {row})", if wanted { "shown" } else { "hidden" }));
                shown = wanted;
                let _ = ShowWindow(hwnd, if wanted { SW_SHOWNOACTIVATE } else { SW_HIDE });
                if wanted {
                    let _ = SetWindowPos(hwnd, Some(HWND_TOPMOST), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
                }
            }
            continue;
        }
        let _ = TranslateMessage(&msg);
        DispatchMessageW(&msg);
    }
    // the game has gone: the hook off (its thread ends), the hotkey given back, the timers and the window gone
    if let Some(tid) = hook_tid {
        let _ = PostThreadMessageW(tid, WM_QUIT, WPARAM(0), LPARAM(0));
    }
    let _ = hook_thread.join();
    if hotkey.is_some() {
        let _ = UnregisterHotKey(Some(hwnd), HOTKEY_ID);
    }
    let _ = KillTimer(Some(hwnd), TIMER_FOLLOW);
    let _ = KillTimer(Some(hwnd), TIMER_PAD);
    if let Some(r) = reader.as_ref() {
        r.publish_overlays(crate::capture::OWNER_APP, &[]);
    }
    if press().is_some() {
        set_press(None);
        let _ = ReleaseCapture();
    }
    WINDOW.store(0, Ordering::SeqCst);
    let _ = DestroyWindow(hwnd);
    *LAST_LAYOUT.lock().unwrap() = None;
    crate::app_log("button: gone with the game (its window, mouse hook, hotkey and timers)");
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_last_device_used_sets_the_mode() {
        use super::{InputWatch, KeysAndPointer, MODE_CONTROLLER, MODE_KEYBOARD, PAD_MOUSE_LOOKS};
        let idle = KeysAndPointer::default();
        let with = |vk: u16, pointer: (i32, i32)| {
            let mut k = KeysAndPointer { pointer, ..idle };
            k.held[(vk / 64) as usize] |= 1 << (vk % 64);
            k
        };
        let at = |pointer: (i32, i32)| KeysAndPointer { pointer, ..idle };
        let mut w = InputWatch::default();
        assert_eq!(w.look(Some(0), idle), None); // the first look only remembers
        assert_eq!(w.look(Some(0x1000), idle), Some(MODE_CONTROLLER)); // A pressed
        // the controller held still (a stick kept pushed): nothing from the keyboard, so it stays the controller (B28
        // flipped to the key here: Windows' last-input time moves for controller input too)
        assert_eq!(w.look(Some(0x1000), idle), None);
        // a stick held moves the pointer, a button clicks the left mouse button (the game or Steam Input): still the
        // controller (B30 flipped to the key here)
        let stick = Some(1 << 18);
        assert_eq!(w.look(stick, at((40, 0))), Some(MODE_CONTROLLER));
        assert_eq!(w.look(stick, at((80, 10))), None, "the pointer moved by the stick");
        assert_eq!(w.look(stick, with(0x01, (120, 20))), None, "the left button pressed by the controller");
        assert_eq!(w.look(Some(0), at((150, 30))), Some(MODE_CONTROLLER), "let go: the pointer still glides");
        // a keyboard key counts even with a stick held
        assert_eq!(w.look(Some(0), with(0x57, (150, 30))), Some(MODE_KEYBOARD)); // W
        assert_eq!(w.look(Some(0), with(0x57, (150, 30))), None, "W still held: nothing new");
        assert_eq!(w.look(Some(0x1000), idle), Some(MODE_CONTROLLER));
        // the controller left alone: after PAD_MOUSE_LOOKS looks the mouse is the player's again
        for _ in 0..=PAD_MOUSE_LOOKS {
            w.look(Some(0), idle);
        }
        assert_eq!(w.look(Some(0), at((40, 0))), Some(MODE_KEYBOARD), "the mouse moved");
        assert_eq!(w.look(Some(0), at((41, 1))), None, "a pixel or two is not use");
        // no controller connected, then one plugged in: plugging in is not use
        let mut w = InputWatch::default();
        assert_eq!(w.look(None, idle), None);
        assert_eq!(w.look(Some(0), idle), None);
        assert_eq!(w.look(Some(4), idle), Some(MODE_CONTROLLER));
    }

    /// The icon row hangs at the window's left edge and is sized by its height: a 3440x1440 window shows Chat, Photo
    /// and Emoticon (x 125, 252 and 379 at 4K) at 82, 168 and 253 px.
    #[test]
    fn the_icon_row_of_a_wide_window() {
        use super::ui_scale;
        for (at_4k, seen) in [(125.0, 82.0), (252.0, 168.0), (379.0, 253.0)] {
            assert!((at_4k * ui_scale(3440, 1440) - seen).abs() < 2.0, "{at_4k}");
        }
        for (w, h, k) in [(3840, 2160, 1.0), (1920, 1080, 0.5), (2560, 1080, 0.5), (1920, 1200, 0.5), (1280, 720, 1.0 / 3.0)] {
            assert!((ui_scale(w, h) - k).abs() < 1e-9, "{w} x {h}");
        }
    }

    /// The row at the window's own left edge, or at the picture's in full screen at 2560x1440 on a 3440x1440 monitor.
    #[test]
    fn the_icon_row_between_black_sides() {
        use super::{row_in_strip, ui_scale, ROW_SCAN_BOTTOM, ROW_SCAN_TOP, ROW_SCAN_W};
        let k = ui_scale(3440, 1440);
        let (side, width) = (440.0, 440.0 + ROW_SCAN_W * k);
        let (w, h) = (width as u32, ((ROW_SCAN_BOTTOM - ROW_SCAN_TOP) * k) as u32);
        let strip = |left: f64, beside: [u8; 3]| {
            let mut px: Vec<u8> = (0..w * h).flat_map(|i| {
                let c = if ((i % w) as f64) < left { beside } else { [70, 90, 60] };
                [c[0], c[1], c[2], 255]
            }).collect();
            let mut rect = |x0: f64, y0: f64, x1: f64, y1: f64, c: u8| {
                for y in (y0 * k) as u32..((y1 * k) as u32).min(h) {
                    for x in (left + x0 * k) as u32..(left + x1 * k) as u32 {
                        px[((y * w + x) * 4) as usize..][..3].fill(c);
                    }
                }
            };
            for x in [125.0, 252.0, 379.0] {
                for bar in [-36.0, -10.0, 16.0] {
                    rect(x + bar, 8.0, x + bar + 20.0, 76.0, 250); // (an icon: three white strokes)
                }
                rect(x - 36.0, 76.0, x + 36.0, 80.0, 250);
                rect(x - 45.0, 97.0, x + 45.0, 135.0, 210); // its key label
            }
            px
        };
        for (left, beside) in [(0.0, [0; 3]), (440.0, [0; 3])] {
            let (row, at) = row_in_strip(w, h, &strip(left, beside), (side, width), k, None);
            let (chat, pad) = row.unwrap_or_else(|| panic!("no row at {left}"));
            assert!((chat - 125.0).abs() < 6.0 && !pad && at == left, "{left}: Chat at {chat}, picture at {at}");
        }
        assert_eq!(row_in_strip(w, h, &strip(440.0, [70, 90, 60]), (side, width), k, None), (None, 0.0), "the game fills the window");
    }

    #[test]
    fn label_falls_back_to_whichever_hotkey_is_set() {
        use super::{pick_label, State};
        let s = |vk: u32, key: &str, pad: u32, pl: &str| State {
            show: true, x: None, y: None, locked: false, always: false, icon: None, hotkey_vk: vk, hotkey_mods: 0,
            hotkey_label: key.into(), pad_buttons: pad, pad_label: pl.into(), hide_ms: 750, resume: None,
        };
        // controller only (no key): its button shows with a keyboard row too
        assert_eq!(pick_label(false, &s(0, "", 1, "Xbox"), |_| None).as_deref(), Some("Xbox"));
        assert_eq!(pick_label(true, &s(0, "", 1, "Xbox"), |_| None).as_deref(), Some("Xbox"));
        // both: the controller's in controller mode, the key otherwise
        assert_eq!(pick_label(true, &s(45, "Ins", 1, "Xbox"), |_| None).as_deref(), Some("Xbox"));
        assert_eq!(pick_label(false, &s(45, "Ins", 1, "Xbox"), |_| None).as_deref(), Some("Ins"));
        // key only: the key, even in controller mode
        assert_eq!(pick_label(true, &s(45, "Ins", 0, ""), |_| None).as_deref(), Some("Ins"));
        assert_eq!(pick_label(true, &s(0, "", 0, ""), |_| None), None);
        // with icons: the controller's hotkey is those, the key stays a word
        let icons = |b: u32| Some(format!("icon {b}"));
        assert_eq!(pick_label(true, &s(45, "Ins", 1, "Xbox"), icons).as_deref(), Some("icon 1"));
        assert_eq!(pick_label(false, &s(45, "Ins", 1, "Xbox"), icons).as_deref(), Some("Ins"));
    }

    #[test]
    fn the_game_leaving_the_front_and_coming_back_are_each_said_once() {
        let mut w = FrontWatch::default();
        let who = || "another program".to_string();
        assert_eq!(w.pass(1_000, true, who), None, "in front from the start: nothing to say");
        assert_eq!(w.pass(1_125, false, who).as_deref(), Some("foreground: the game is no longer in front: another program"));
        assert_eq!(w.pass(1_250, false, || unreachable!("asked only as the game leaves")), None);
        assert_eq!(w.pass(2_375, true, who).as_deref(), Some("foreground: the game is in front again after 1250 ms"));
        assert_eq!(w.pass(2_500, true, who), None);
        // a game that keeps losing it: 20 lines a minute at most, and the next minute speaks again
        let said = (0..40u64).filter(|i| w.pass(60_000 + i * 125, i % 2 == 1, who).is_some()).count();
        assert_eq!(said, 20);
        assert!(w.pass(120_000, false, who).is_some());
    }

    #[test]
    fn only_alogs_own_and_windows_own_windows_are_named() {
        assert_eq!(front_text("alogs-meter.exe", "aLogsOverlay"), "a window of aLogs' own (alogs-meter.exe, class aLogsOverlay)");
        assert_eq!(front_text("sanctumhelper.exe", "SanctumMap"), "a window of aLogs' own (sanctumhelper.exe, class SanctumMap)");
        assert_eq!(front_text("explorer.exe", "Shell_TrayWnd"), "Windows' own explorer.exe (class Shell_TrayWnd)");
        assert_eq!(front_text("textinputhost.exe", "Windows.UI.Core.CoreWindow"), "Windows' own textinputhost.exe (class Windows.UI.Core.CoreWindow)");
        // any other program: not its name, not its window's class
        assert_eq!(front_text("somebrowser.exe", "SomeBrowser_WidgetWin_1"), "another program");
        assert_eq!(front_text("", "Whatever"), "a program Windows won't name (it runs as administrator, or is protected)");
        assert!(WINDOWS_OWN.iter().all(|n| *n == n.to_lowercase() && n.ends_with(".exe")));
    }

    /// By hand: what is in front on this PC right now, as app.log would say it (and this test's own window's class is
    /// never printed unless it is aLogs' or Windows' own).
    #[test]
    #[ignore]
    fn who_is_in_front_now() {
        let front = unsafe { GetForegroundWindow() };
        println!("in front now: {}", front_owner(front, HWND::default()));
        println!("no window: {}", front_owner(HWND::default(), HWND::default()));
        let shell = unsafe { FindWindowW(w!("Shell_TrayWnd"), PCWSTR::null()) }.unwrap_or_default();
        println!("the taskbar: {}", front_owner(shell, HWND::default()));
    }

    #[test]
    fn button_switches_every_plugin() {
        use Kind::{Always, OptIn, Switched};
        // [DPS meter, Sanctum Helper, leaderboards]
        let kinds = [Switched, Switched, OptIn];
        let v = |a: &[bool]| a.to_vec();
        assert_eq!(next_plugins(&[true, true, true], None, &kinds), (v(&[false; 3]), Some(v(&[true, true, true]))), "all on: all off, remembered");
        assert_eq!(next_plugins(&[false, true, false], None, &kinds), (v(&[false; 3]), Some(v(&[false, true, false]))), "any one on: all off");
        assert_eq!(next_plugins(&[false; 3], Some(v(&[false, true, true])), &kinds), (v(&[false, true, true]), None), "back on: just those");
        assert_eq!(next_plugins(&[false; 3], None, &kinds), (v(&[true, true, false]), None), "nothing remembered: not the opt-in leaderboards");
        assert_eq!(next_plugins(&[false; 3], Some(v(&[false; 3])), &kinds), (v(&[true, true, false]), None), "remembered none: the same");
        // a plug-in turned on by its own switch meanwhile: the press turns it off, and the ones the button had turned off
        // before are still remembered; never sending to the leaderboards, which is the player's alone
        assert_eq!(next_plugins(&[false, false, true], Some(v(&[true, true, false])), &kinds), (v(&[false; 3]), Some(v(&[true, true, true]))));
        assert_eq!(next_plugins(&[true, false, false], Some(v(&[true, true, true])), &kinds), (v(&[false; 3]), Some(v(&[true, true, false]))));
        // Aniimo Outings (no switch of its own) already off, as on 19 Dec 2026: the press that turns aLogs on brings it back
        let with = [Switched, Switched, OptIn, Always];
        let (off, kept) = next_plugins(&[true, true, true, false], None, &with);
        assert_eq!(off, v(&[false; 4]));
        assert_eq!(next_plugins(&off, kept, &with), (v(&[true; 4]), None));
        // and it alone running isn't "aLogs is on": the press turns the rest on, not it off
        assert_eq!(next_plugins(&[false, false, false, true], None, &with), (v(&[true, true, false, true]), None));
        assert_eq!(next_plugins(&[true], None, &[Always]), (v(&[false]), Some(v(&[true]))), "the only one the button controls");
        // the button controlling only two: just those
        assert_eq!(next_plugins(&[false, true], None, &[Switched, Switched]), (v(&[false, false]), Some(v(&[false, true]))));
        assert_eq!(next_plugins(&[false, false], None, &[Switched, Switched]), (v(&[true, true]), None));
    }
    use super::*;

    /// The icon row found in pictures of the game's bottom left (x 0-1400, y 1985-2120 at 4K, scaled to a screen size),
    /// saved as `<width u32><height u32>` + BGRA in the folder ALOGS_ROW_SAMPLES (printed: Chat's x, a controller's row): `ALOGS_ROW_SAMPLES=<dir> cargo test --bin alogs-app icon_row_in_samples -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn icon_row_in_samples() {
        let dir = std::env::var("ALOGS_ROW_SAMPLES").expect("ALOGS_ROW_SAMPLES");
        let mut names: Vec<_> = std::fs::read_dir(&dir).unwrap().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "bgra")).collect();
        names.sort();
        for path in names {
            let data = std::fs::read(&path).unwrap();
            let (w, h) = (u32::from_le_bytes(data[0..4].try_into().unwrap()), u32::from_le_bytes(data[4..8].try_into().unwrap()));
            // the button sat left of Chat in some recordings (x 215-300 at 4K): skipped, as the app skips it
            // (ALOGS_ROW_SKIP="<left>,<right>" in 4K units for another spot, "none" for none)
            let skip = match std::env::var("ALOGS_ROW_SKIP").ok().as_deref() {
                Some("none") => None,
                Some(v) => v.split_once(',').and_then(|(a, b)| Some((a.trim().parse().ok()?, b.trim().parse().ok()?))),
                None => Some((215.0, 300.0)),
            };
            let row = icon_row(w, h, &data[8..], skip);
            println!("{}: {:?}", path.file_name().unwrap().to_string_lossy(), row);
        }
    }

    #[test]
    fn icon_fits_and_dims() {
        unsafe {
            let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        }
        let px = decode(APP_ICON, 44).expect("the app icon decodes");
        assert_eq!(px.len(), 44 * 44 * 4);
        assert!(px.chunks_exact(4).any(|p| p[3] == 255), "solid pixels");
        assert!(px.chunks_exact(4).any(|p| p[3] == 0), "transparent corners");
        // a wide picture keeps its shape: centred, with empty rows above and below
        let wide = {
            let factory: IWICImagingFactory = unsafe { CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER).unwrap() };
            let _ = factory;
            decode(APP_ICON, 20).unwrap()
        };
        assert_eq!(wide.len(), 20 * 20 * 4);
        ANY_ON.store(false, Ordering::SeqCst);
        let dim = picture(44);
        ANY_ON.store(true, Ordering::SeqCst);
        let bright = picture(44);
        let sum = |v: &[u8]| v.chunks_exact(4).map(|p| p[3] as u64).sum::<u64>();
        assert!(sum(&dim) * 2 < sum(&bright), "off is much fainter");
        assert!(dim.chunks_exact(4).all(|p| p[0] == p[1] && p[1] == p[2]), "off is grey");
    }
}

#[cfg(test)]
mod look {
    use super::*;

    /// Draws the button as it sits in the icon row at 4K (on and off) into `<temp>/alogs_button_<on|off>.bgra`
    /// (width, height in the first 8 bytes), to compare with the game's own icons:
    /// `cargo test --bin alogs-app overlay_button::look -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn render_row_button() {
        unsafe {
            let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
            *STATE.lock().unwrap() = Some(State { show: true, x: None, y: None, locked: false, always: false, icon: None, hotkey_vk: VK_INSERT, hotkey_mods: 0, hotkey_label: "Ins".into(), pad_buttons: 0, pad_label: String::new(), hide_ms: ROW_GONE_MS, resume: None });
            let k = std::env::var("ALOGS_K").ok().and_then(|k| k.parse().ok()).unwrap_or(1.0);
            // a controller hotkey's icons instead of the key: its buttons (gamepad.rs bits)
            let pad: Option<u32> = std::env::var("ALOGS_PAD").ok().and_then(|b| b.parse().ok());
            let text = pad.map_or("Ins".to_string(), |b| crate::pad_icons::label(b).expect("Steam's icons"));
            let icon = (ROW_ICON * k).round() as i32;
            let font = (ROW_FONT * k).round() as i32;
            let pill_h = (ROW_PILL_H * k).round() as i32;
            let pw = pill_width(&text, font, k);
            let w = icon.max(pw);
            let gap = ((ROW_ICON_UP - ROW_PILL_UP) * k - (ROW_ICON + ROW_PILL_H) * k / 2.0).round() as i32;
            let l = Layout { x: 0, y: 0, w, h: icon + gap + pill_h, icon, pill: Some(((w - pw) / 2, icon + gap, pw, pill_h)), font };
            for on in [true, false] {
                ANY_ON.store(on, Ordering::SeqCst);
                let pixels = picture(l.icon as u32);
                let dc = CreateCompatibleDC(None);
                let info = BITMAPINFO {
                    bmiHeader: BITMAPINFOHEADER { biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32, biWidth: l.w, biHeight: -l.h, biPlanes: 1, biBitCount: 32, biCompression: BI_RGB.0, ..Default::default() },
                    ..Default::default()
                };
                let mut bits = std::ptr::null_mut();
                let bitmap = CreateDIBSection(Some(dc), &info, DIB_RGB_COLORS, &mut bits, None, 0).unwrap();
                let out = bits as *mut u8;
                std::ptr::write_bytes(out, 0, (l.w * l.h * 4) as usize);
                let ox = (l.w - l.icon) / 2;
                for row in 0..l.icon {
                    std::ptr::copy_nonoverlapping(pixels.as_ptr().add((row * l.icon * 4) as usize), out.add(((row * l.w + ox) * 4) as usize), (l.icon * 4) as usize);
                }
                let old = SelectObject(dc, bitmap.into());
                draw_pill(dc, out, l.w, &l, &text);
                let mut file = (l.w as u32).to_le_bytes().to_vec();
                file.extend((l.h as u32).to_le_bytes());
                file.extend(std::slice::from_raw_parts(out, (l.w * l.h * 4) as usize));
                std::fs::write(std::env::temp_dir().join(format!("alogs_button_{}.bgra", if on { "on" } else { "off" })), file).unwrap();
                SelectObject(dc, old);
                let _ = DeleteObject(bitmap.into());
                let _ = DeleteDC(dc);
            }
        }
    }
}

#[cfg(test)]
mod hide_tests {
    use super::*;

    #[test]
    fn an_old_saved_300_becomes_750_once() {
        assert_eq!(loaded_hide_ms(None, None), ROW_GONE_MS);
        assert_eq!(loaded_hide_ms(Some(300), None), ROW_GONE_MS, "saved before B2: the old default");
        assert_eq!(loaded_hide_ms(Some(300), Some(HIDE_VERSION)), 300, "picked after: kept");
        for other in [0, 150, 750, 1500] {
            assert_eq!(loaded_hide_ms(Some(other), None), other);
            assert_eq!(loaded_hide_ms(Some(other), Some(HIDE_VERSION)), other);
        }
        assert_eq!(loaded_hide_ms(Some(9000), None), 2000);
    }
}

/// Dev switch button-row-steady, on a made-up clock: the follow timer's passes, 125 ms apart.
#[cfg(test)]
mod pace_tests {
    use super::*;

    const HINTS: RowHints = RowHints { game: 7, place: (0, 0, 3840, 2160), pointer: (0, 0) };

    /// Runs passes 125 ms apart from `from` for `ms`, the row found or not as `row` says; returns the paces looked at.
    fn run(pace: &mut RowPace, on: bool, from: u64, ms: u64, row: bool) -> Vec<u32> {
        let mut looks = Vec::new();
        for now in (from..from + ms).step_by(125) {
            if let (Some(every), _) = pace.pass(on, now, HINTS, false) {
                pace.found(now, Some(row), every);
                looks.push(every);
            }
        }
        looks
    }

    #[test]
    fn the_pace_itself() {
        assert_eq!(row_pace(true, true, 2000), 250, "steady for 2 s: 4 times a second");
        assert_eq!(row_pace(true, true, 1999), 125, "not steady long enough yet");
        assert_eq!(row_pace(true, false, 60_000), 125, "a row that's missing is looked for as often as always");
        for (seen, steady) in [(true, 0), (true, 2000), (true, 600_000), (false, 2000)] {
            assert_eq!(row_pace(false, seen, steady), ROW_CHECK_MS, "off: always 125");
        }
        // at the slow pace every second pass looks, whatever Windows does to the timer (about 16 ms either way)
        for since in [0, 109, 125, 141, 187] {
            assert!(!row_due(250, since), "{since}");
        }
        for since in [188, 234, 250, 266, 500] {
            assert!(row_due(250, since), "{since}");
        }
        for since in [0, 1, 125, 300] {
            assert!(row_due(125, since), "the usual pace: every pass");
        }
    }

    #[test]
    fn off_is_a_look_on_every_pass() {
        let mut pace = RowPace::default();
        for now in (0..600_000u64).step_by(125) {
            // the row, the pointer, the nudges: none of it matters
            let hints = RowHints { pointer: ((now / 5000 % 2) as u32, 0), ..HINTS };
            assert_eq!(pace.pass(false, now, hints, now % 1000 == 0), (Some(125), None));
            pace.found(now, Some(now % 20_000 < 15_000), 125);
        }
        assert_eq!((pace.looks, pace.slow_looks, pace.on), (0, 0, false), "nothing kept, nothing to log");
    }

    #[test]
    fn steady_for_2_s_then_every_second_pass() {
        let mut pace = RowPace::default();
        let first = run(&mut pace, true, 10_000, 2000, true);
        assert_eq!(first, vec![125; 16], "2 s at the usual pace first: every one of its 16 passes looks");
        let after = run(&mut pace, true, 12_000, 4000, true);
        assert_eq!(after, vec![250; 16], "then 4 a second, not 8: every second one of the next 32 passes");
    }

    #[test]
    fn a_miss_is_8_a_second_again_until_seen_for_2_s() {
        let mut pace = RowPace::default();
        run(&mut pace, true, 0, 10_000, true);
        // the row goes: the look that finds it gone may be a slow one, every one after it comes at 125
        let gone = run(&mut pace, true, 10_000, 3000, false);
        assert!(gone.len() >= 23, "{gone:?}");
        assert!(gone[1..].iter().all(|&e| e == 125), "{gone:?}");
        assert_eq!(pace.slow_misses, 1);
        // back: 125 for 2 s, then slow again
        let back = run(&mut pace, true, 13_000, 4000, true);
        assert_eq!(back[..16], [125; 16], "{back:?}");
        assert_eq!(back[back.len() - 1], 250);
        // no picture to tell counts as not seen
        let mut now = 17_000;
        let every = loop {
            if let (Some(every), _) = pace.pass(true, now, HINTS, false) {
                break every;
            }
            now += 125;
        };
        pace.found(now, None, every);
        assert_eq!(pace.pass(true, now + 125, HINTS, false).0, Some(125));
    }

    #[test]
    fn every_hint_is_a_look_at_once_and_2_s_at_the_usual_pace() {
        let moved = RowHints { place: (10, 0, 3840, 2160), ..HINTS };
        let resized = RowHints { place: (0, 0, 2560, 1440), ..HINTS };
        let pointer = RowHints { pointer: (1, 0), ..HINTS };
        let other_pointer = RowHints { pointer: (0, 99), ..HINTS };
        let other_game = RowHints { game: 8, ..HINTS };
        for (hints, nudge, counted) in [(moved, false, 1), (resized, false, 1), (other_game, false, 1), (pointer, false, 0), (other_pointer, false, 0), (HINTS, true, 2)] {
            let mut pace = RowPace::default();
            run(&mut pace, true, 0, 10_000, true);
            // on to a pass that looks (at the slow pace by now); the one after it wouldn't, without a hint
            let mut at = 10_000;
            loop {
                if let (Some(every), _) = pace.pass(true, at, HINTS, false) {
                    assert_eq!(every, 250);
                    pace.found(at, Some(true), every);
                    break;
                }
                at += 125;
            }
            at += 125;
            assert_eq!(pace.pass(true, at, hints, nudge).0, Some(125), "{hints:?} {nudge}: a look at once, at the usual pace");
            pace.found(at, Some(true), 125);
            assert_eq!(pace.sped[counted], 1, "{hints:?} {nudge}");
            assert_eq!(pace.sped.iter().sum::<u32>(), 1, "{hints:?} {nudge}");
            // the hint stays as it is (the window stays moved): 2 s of every pass, then slow again
            let mut after = Vec::new();
            for now in (at + 125..at + 4000).step_by(125) {
                if let (Some(every), _) = pace.pass(true, now, hints, false) {
                    pace.found(now, Some(true), every);
                    after.push(every);
                }
            }
            assert_eq!(after[..15], [125; 15], "{after:?}");
            assert_eq!(after[after.len() - 1], 250, "{after:?}");
        }
    }

    #[test]
    fn a_gap_starts_over_at_the_usual_pace() {
        // the game out of the front for 5 s: no passes; the first one back looks, and it's 2 s before it slows again
        let mut pace = RowPace::default();
        run(&mut pace, true, 0, 10_000, true);
        let back = run(&mut pace, true, 15_000, 2000, true);
        assert_eq!(back, vec![125; 16]);
        assert_eq!(run(&mut pace, true, 17_000, 1000, true), vec![250; 4]);
        // the switch turned on mid-game is the same
        let mut pace = RowPace::default();
        run(&mut pace, false, 0, 10_000, true);
        assert_eq!(run(&mut pace, true, 10_000, 2000, true), vec![125; 16]);
    }

    #[test]
    fn late_passes_never_look_less_often() {
        // Windows bunching the timer up to 190 ms apart: every pass looks, so never more than 250 ms between looks
        let mut pace = RowPace::default();
        let mut last: Option<u64> = None;
        for now in (0..20_000u64).step_by(190) {
            if let (Some(every), _) = pace.pass(true, now, HINTS, false) {
                pace.found(now, Some(true), every);
                if let Some(last) = last {
                    assert!(now - last <= 250, "{now}");
                }
                last = Some(now);
            }
        }
        assert!(pace.slow_looks > 0);
    }

    #[test]
    fn a_line_a_minute_with_counts_only() {
        let mut pace = RowPace::default();
        let mut lines = Vec::new();
        for now in (0..=120_000u64).step_by(125) {
            // the pointer shows once, at 30 s
            let hints = if now >= 30_000 { RowHints { pointer: (1, 5), ..HINTS } } else { HINTS };
            let (every, line) = pace.pass(true, now, hints, false);
            lines.extend(line);
            if let Some(every) = every {
                pace.found(now, Some(true), every);
            }
        }
        assert_eq!(lines.len(), 2, "{lines:?}");
        for line in &lines {
            assert!(line.starts_with("button: icon row checked ") && line.contains(" times in 60 s, "), "{line}");
            assert!(line.ends_with(", the window 0, something else 0, the row gone 0"), "{line}");
        }
        assert!(lines[0].contains("back to 125 ms for: the pointer 1,"), "{}", lines[0]);
        assert!(lines[1].contains("checked 240 times in 60 s, 240 of them at the 250 ms pace; back to 125 ms for: the pointer 0,"), "{}", lines[1]);
        // turned off: what's left is said, once
        let mut pace = RowPace::default();
        run(&mut pace, true, 0, 5000, true);
        let (every, line) = pace.pass(false, 5000, HINTS, false);
        assert_eq!(every, Some(125));
        assert!(line.as_deref().is_some_and(|l| l.starts_with("button: icon row checked ") && l.contains(" times in 5 s, ")), "{line:?}");
        assert_eq!(pace.pass(false, 5125, HINTS, false), (Some(125), None));
    }
}

#[cfg(test)]
mod live {
    /// The mode as aLogs would set it, live for 20 s, each change printed:
    /// `cargo test --bin alogs-app watch_mode_live -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn watch_mode_live() {
        let mut w = super::InputWatch::default();
        let mut mode = 0;
        for i in 0..600 {
            if let Some(m) = w.look(crate::gamepad::activity(), super::keys_and_pointer()) {
                if m != mode {
                    println!("{:6} ms  {}", i * 33, if m == super::MODE_CONTROLLER { "controller" } else { "keyboard and mouse" });
                    mode = m;
                }
            }
            std::thread::sleep(std::time::Duration::from_millis(33));
        }
    }
}

#[cfg(test)]
mod live_detail {
    /// What makes the mode change, live for 20 s: the keys newly held, the pointer's move, the controller's change.
    /// `cargo test --bin alogs-app watch_mode_detail -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn watch_mode_detail() {
        let (mut pad, mut keys) = (crate::gamepad::activity(), super::keys_and_pointer());
        for i in 0..600 {
            std::thread::sleep(std::time::Duration::from_millis(33));
            let (p, k) = (crate::gamepad::activity(), super::keys_and_pointer());
            let mut what = vec![];
            for vk in 1..=0xFEu32 {
                let (now, was) = (k.held[(vk / 64) as usize] >> (vk % 64) & 1, keys.held[(vk / 64) as usize] >> (vk % 64) & 1);
                if now == 1 && was == 0 { what.push(format!("key 0x{vk:02X} down")); }
            }
            if (k.pointer.0 - keys.pointer.0).abs() > 2 || (k.pointer.1 - keys.pointer.1).abs() > 2 {
                what.push(format!("pointer {:?}->{:?}", keys.pointer, k.pointer));
            }
            if !what.is_empty() { println!("{:6} ms  {}  (pad changed: {})", i * 33, what.join(", "), p != pad); }
            (pad, keys) = (p, k);
        }
    }
}
