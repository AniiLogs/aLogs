//! The buttons XInput has no word for: Flydigi's M1-M4, LM and RM, a DualSense Edge's paddles, the back buttons of
//! 8BitDo's Pro 2, Pro 3 and Ultimate 2. They are read with SDL (zlib licence), which knows these controllers.
//!
//! Only while somebody asks (the hotkey has such a button and the game runs, or General's picker waits for one): SDL
//! starts then, and ends `KEEP_MS` after the last question. A Flydigi controller has to be told that a program reads it,
//! as Steam tells it too, and nobody's controller gets that for nothing. Everything of SDL's that isn't needed for these
//! is off: the other controllers aren't opened, PlayStation ones aren't put in the mode that DirectInput games can't
//! read, and Windows' timer stays as it is.

use sdl3_sys::everything::*;
use std::ffi::{CStr, CString};
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering::SeqCst};
use std::time::Duration;

pub const M1: u32 = 0x10_0000;
pub const M2: u32 = 0x20_0000;
pub const M3: u32 = 0x40_0000;
pub const M4: u32 = 0x80_0000;
pub const LM: u32 = 0x100_0000;
pub const RM: u32 = 0x200_0000;
pub const ALL: u32 = M1 | M2 | M3 | M4 | LM | RM;

/// SDL's names for them. LM and RM only on a Flydigi: on another controller those two are something else.
const BUTTONS: [(u32, SDL_GamepadButton, bool); 6] = [
    (M1, SDL_GAMEPAD_BUTTON_RIGHT_PADDLE1, false), (M2, SDL_GAMEPAD_BUTTON_LEFT_PADDLE1, false),
    (M3, SDL_GAMEPAD_BUTTON_RIGHT_PADDLE2, false), (M4, SDL_GAMEPAD_BUTTON_LEFT_PADDLE2, false),
    (LM, SDL_GAMEPAD_BUTTON_MISC2, true), (RM, SDL_GAMEPAD_BUTTON_MISC3, true),
];
const FLYDIGI: [u16; 2] = [0x04B4, 0x37D7];

const HINTS: [(&str, &str); 14] = [
    ("SDL_NO_SIGNAL_HANDLERS", "1"),
    ("SDL_TIMER_RESOLUTION", "0"),
    ("SDL_JOYSTICK_ALLOW_BACKGROUND_EVENTS", "1"),
    ("SDL_XINPUT_ENABLED", "0"),
    ("SDL_JOYSTICK_RAWINPUT", "0"),
    ("SDL_JOYSTICK_DIRECTINPUT", "0"),
    ("SDL_JOYSTICK_WGI", "0"),
    ("SDL_JOYSTICK_GAMEINPUT", "0"),
    ("SDL_JOYSTICK_ENHANCED_REPORTS", "0"),
    ("SDL_JOYSTICK_HIDAPI", "0"),
    ("SDL_JOYSTICK_HIDAPI_FLYDIGI", "1"),
    ("SDL_JOYSTICK_HIDAPI_PS5", "1"),
    ("SDL_JOYSTICK_HIDAPI_PS5_PLAYER_LED", "0"),
    ("SDL_JOYSTICK_HIDAPI_8BITDO", "1"),
];

/// Read on for this long after the last question.
const KEEP_MS: u64 = 15_000;

static HELD: AtomicU32 = AtomicU32::new(0);
static UNTIL: AtomicU64 = AtomicU64::new(0);
static RUNNING: AtomicBool = AtomicBool::new(false);

fn now_ms() -> u64 {
    static START: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
    START.get_or_init(std::time::Instant::now).elapsed().as_millis() as u64
}

/// The extra buttons held right now on any controller. The first question starts the reading: its answer is none.
pub fn held() -> u32 {
    UNTIL.store(now_ms() + KEEP_MS, SeqCst);
    if !RUNNING.swap(true, SeqCst) {
        let started = std::thread::Builder::new().name("extra pad buttons".into()).spawn(|| {
            read();
            HELD.store(0, SeqCst);
            RUNNING.store(false, SeqCst);
        });
        if started.is_err() {
            RUNNING.store(false, SeqCst);
        }
    }
    HELD.load(SeqCst)
}

/// Which of them a controller with these SDL buttons pressed holds.
fn bits(vendor: u16, down: impl Fn(SDL_GamepadButton) -> bool) -> u32 {
    BUTTONS.iter().filter(|(_, b, flydigi)| (!flydigi || FLYDIGI.contains(&vendor)) && down(*b)).fold(0, |all, b| all | b.0)
}

fn read() {
    let asked = || now_ms() < UNTIL.load(SeqCst);
    unsafe {
        for (name, value) in HINTS {
            let (name, value) = (CString::new(name).unwrap(), CString::new(value).unwrap());
            SDL_SetHint(name.as_ptr(), value.as_ptr());
        }
        if !SDL_Init(SDL_INIT_GAMEPAD) {
            crate::app_log(&format!("extra controller buttons: SDL didn't start: {}", CStr::from_ptr(SDL_GetError()).to_string_lossy()));
            // not again at once, thirty times a second
            while asked() {
                std::thread::sleep(Duration::from_secs(1));
            }
            return;
        }
        let mut pads: Vec<(SDL_JoystickID, *mut SDL_Gamepad, u16)> = Vec::new();
        let mut look = 0u32;
        while asked() {
            SDL_UpdateGamepads();
            // controllers that came and went: twice a second
            if look % 32 == 0 {
                pads.retain(|&(_, pad, _)| {
                    let there = SDL_GamepadConnected(pad);
                    if !there {
                        SDL_CloseGamepad(pad);
                    }
                    there
                });
                let mut count = 0;
                let ids = SDL_GetGamepads(&mut count);
                for i in 0..if ids.is_null() { 0 } else { count as usize } {
                    let id = *ids.add(i);
                    if pads.iter().any(|p| p.0 == id) {
                        continue;
                    }
                    let pad = SDL_OpenGamepad(id);
                    if pad.is_null() {
                        continue;
                    }
                    let vendor = SDL_GetGamepadVendor(pad);
                    let has = bits(vendor, |b| SDL_GamepadHasButton(pad, b));
                    let name = SDL_GetGamepadName(pad);
                    let name = if name.is_null() { "?".into() } else { CStr::from_ptr(name).to_string_lossy() };
                    crate::app_log(&format!("extra controller buttons: {name} ({vendor:04x}:{:04x}) has {}", SDL_GetGamepadProduct(pad), has.count_ones()));
                    pads.push((id, pad, vendor));
                }
                SDL_free(ids.cast());
            }
            look = look.wrapping_add(1);
            HELD.store(pads.iter().fold(0, |all, &(_, pad, vendor)| all | bits(vendor, |b| SDL_GetGamepadButton(pad, b))), SeqCst);
            // what SDL queues for a program with a window: nobody reads it here
            SDL_FlushEvents(SDL_EVENT_FIRST.0, SDL_EVENT_LAST.0);
            std::thread::sleep(Duration::from_millis(16));
        }
        for (_, pad, _) in pads {
            SDL_CloseGamepad(pad);
        }
        SDL_Quit();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lm_and_rm_are_a_flydigis_only() {
        assert_eq!(bits(0x37D7, |_| true), ALL);
        assert_eq!(bits(0x054C, |_| true), M1 | M2 | M3 | M4);
        assert_eq!(bits(0x37D7, |b| b == SDL_GAMEPAD_BUTTON_MISC3), RM);
        assert_eq!(bits(0x37D7, |_| false), 0);
        assert_eq!(ALL & 0x3_FFFF, 0, "none of XInput's bits");
    }

    /// By hand: the extra buttons as they are pressed, for `ALOGS_SECS` (20); then that the reading ends by itself.
    /// `cargo test --bin alogs-app extra_pads -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn pressed_now() {
        let secs = std::env::var("ALOGS_SECS").ok().and_then(|s| s.parse().ok()).unwrap_or(20);
        let end = std::time::Instant::now() + Duration::from_secs(secs);
        let mut was = (0, 0);
        while std::time::Instant::now() < end {
            let now = (held(), crate::gamepad::held());
            if now != was {
                println!("extra {:#09x}, XInput {:#07x}", now.0, now.1);
                was = now;
            }
            std::thread::sleep(Duration::from_millis(33));
        }
        UNTIL.store(0, SeqCst);
        std::thread::sleep(Duration::from_millis(1500));
        assert!(!RUNNING.load(SeqCst), "ended");
    }
}
