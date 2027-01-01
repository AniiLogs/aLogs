//! Which controller buttons are held right now (XInput: Xbox controllers, and others through Steam Input), for the
//! screen-capture switch's controller hotkey. The Xbox button comes from XInput's undocumented XInputGetStateEx
//! (xinput1_4.dll ordinal 100); without it, every other button still works.

use std::sync::OnceLock;
use windows::core::{s, PCSTR};
use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryA};

/// The bits: XInput's buttons (Up 0x1, Down 0x2, Left 0x4, Right 0x8, Menu 0x10, View 0x20, LS 0x40, RS 0x80,
/// LB 0x100, RB 0x200, Xbox 0x400, A 0x1000, B 0x2000, X 0x4000, Y 0x8000), plus the triggers pulled past half way.
pub const LT: u32 = 0x1_0000;
pub const RT: u32 = 0x2_0000;
const LB: u32 = 0x100;
const RB: u32 = 0x200;

/// Whether the hotkey `want` was pressed between two looks at the buttons (`before`, then `now`): all of it is held now
/// and wasn't before (a press, not a hold: once until it's let go). Held together with an LB, RB, LT or RT that isn't
/// its own, it is another program's combination (LB + Xbox is a plug-in's, Xbox alone the on/off button's), also once
/// that one is let go first. Any other button may be held (A while running).
pub fn hotkey_pressed(want: u32, before: u32, now: u32) -> bool {
    let all = |held: u32| held & want == want;
    want != 0 && all(now) && !all(before) && now & (LB | RB | LT | RT) & !want == 0
}

#[repr(C)]
#[derive(Default)]
struct Gamepad {
    buttons: u16,
    left_trigger: u8,
    right_trigger: u8,
    thumbs: [i16; 4],
}

#[repr(C)]
#[derive(Default)]
struct XState {
    packet: u32,
    pad: Gamepad,
}

type GetState = unsafe extern "system" fn(u32, *mut XState) -> u32;

fn get_state() -> Option<GetState> {
    static FOUND: OnceLock<Option<GetState>> = OnceLock::new();
    *FOUND.get_or_init(|| unsafe {
        for dll in [s!("xinput1_4.dll"), s!("xinput1_3.dll"), s!("xinput9_1_0.dll")] {
            let Ok(module) = LoadLibraryA(dll) else { continue };
            // ordinal 100: XInputGetStateEx, which also reports the Xbox button
            let f = GetProcAddress(module, PCSTR(100 as *const u8)).or_else(|| GetProcAddress(module, s!("XInputGetState")));
            if let Some(f) = f {
                return Some(std::mem::transmute::<unsafe extern "system" fn() -> isize, GetState>(f));
            }
        }
        None
    })
}

/// The buttons held on any connected controller (0: none, or no XInput).
pub fn held() -> u32 {
    let Some(get) = get_state() else { return 0 };
    let mut all = 0;
    for user in 0..4 {
        let mut state = XState::default();
        if unsafe { get(user, &mut state) } == 0 {
            all |= state.pad.buttons as u32;
            all |= if state.pad.left_trigger > 128 { LT } else { 0 } | if state.pad.right_trigger > 128 { RT } else { 0 };
        }
    }
    all
}

/// What every connected controller is doing, coarsely: its buttons, each trigger pulled at all, and each stick's
/// direction once it is pushed well past its rest (a stick resting a little off centre doesn't count). A change from
/// one look to the next means the player used a controller. None: no XInput or no controller connected.
pub fn activity() -> Option<u64> {
    let get = get_state()?;
    let mut all: Option<u64> = None;
    for user in 0..4u64 {
        let mut state = XState::default();
        if unsafe { get(user as u32, &mut state) } == 0 {
            let p = &state.pad;
            let mut sig = p.buttons as u64 | ((p.left_trigger > TRIGGER_DEAD) as u64) << 16 | ((p.right_trigger > TRIGGER_DEAD) as u64) << 17;
            for (i, &v) in p.thumbs.iter().enumerate() {
                sig |= stick_dir(v) << (18 + i * 2);
            }
            all = Some(all.unwrap_or(0) ^ sig.rotate_left((user * 16) as u32)); // four pads in one number
        }
    }
    all
}

/// A trigger pulled this far (of 255) counts as used.
const TRIGGER_DEAD: u8 = 40;
/// A stick pushed this far (of 32767) counts as used: well past Microsoft's suggested dead zones (7849 and 8689).
const STICK_DEAD: i16 = 12000;

/// One stick axis: 0 resting, 1 pushed one way, 2 the other.
fn stick_dir(v: i16) -> u64 {
    if v > STICK_DEAD { 1 } else if v < -STICK_DEAD { 2 } else { 0 }
}

#[cfg(test)]
mod tests {
    /// How often the hotkey `want` fires as these buttons are held, one look after another.
    fn fires(want: u32, looks: &[u32]) -> usize {
        let mut before = 0;
        looks.iter().filter(|&&now| super::hotkey_pressed(want, std::mem::replace(&mut before, now), now)).count()
    }

    #[test]
    fn the_hotkey_leaves_other_combinations_alone() {
        use super::{LB, LT, RB, RT};
        const XBOX: u32 = 0x400;
        const A: u32 = 0x1000;
        assert_eq!(fires(XBOX, &[XBOX, XBOX, 0]), 1, "Xbox alone, once however long it's held");
        assert_eq!(fires(XBOX, &[XBOX, 0, XBOX]), 2, "pressed again");
        for other in [LB, RB, LT, RT] {
            assert_eq!(fires(XBOX, &[other, other | XBOX, other, 0]), 0, "{other:#x} + Xbox is another combination");
            assert_eq!(fires(XBOX, &[other | XBOX, 0]), 0, "{other:#x} and Xbox in the same look");
            assert_eq!(fires(XBOX, &[other, other | XBOX, XBOX, XBOX, 0]), 0, "{other:#x} let go first");
            assert_eq!(fires(XBOX, &[other, other | XBOX, XBOX, 0, XBOX]), 1, "then Xbox pressed afresh");
            assert_eq!(fires(XBOX, &[XBOX, XBOX | other, XBOX, 0]), 1, "{other:#x} pressed during the hold");
        }
        assert_eq!(fires(LB | XBOX, &[LB, LB | XBOX, 0]), 1, "LB + Xbox as the hotkey");
        assert_eq!(fires(LB | XBOX, &[LB | RB, LB | RB | XBOX, 0]), 0, "its own LB, somebody else's RB");
        assert_eq!(fires(XBOX, &[A, A | XBOX, A, 0]), 1, "A held while running");
        assert_eq!(fires(0, &[0, A, 0]), 0, "no hotkey set");
    }

    #[test]
    fn a_stick_resting_off_centre_is_not_use() {
        use super::stick_dir;
        assert_eq!(stick_dir(3000), 0);
        assert_eq!(stick_dir(-9000), 0);
        assert_eq!(stick_dir(20000), 1);
        assert_eq!(stick_dir(-32768), 2);
    }

    /// XInput loads, and what's held now: `cargo test --bin alogs-app gamepad -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn reads_controllers() {
        assert!(super::get_state().is_some(), "no XInput");
        for _ in 0..20 {
            println!("held {:#x}", super::held());
            std::thread::sleep(std::time::Duration::from_millis(250));
        }
    }
}

#[cfg(test)]
mod watch {
    /// What the controller and Windows' last keyboard/mouse time do while someone plays (for the label under the game
    /// button): `cargo test --bin alogs-app watch_inputs -- --ignored --nocapture`, 20 s.
    #[test]
    #[ignore]
    fn watch_inputs() {
        use windows::Win32::UI::Input::KeyboardAndMouse::{GetLastInputInfo, LASTINPUTINFO};
        use windows::Win32::UI::WindowsAndMessaging::GetCursorPos;
        let (mut pad, mut key, mut cur) = (None, 0u32, (0, 0));
        for i in 0..200 {
            let p = super::activity();
            let mut info = LASTINPUTINFO { cbSize: std::mem::size_of::<LASTINPUTINFO>() as u32, dwTime: 0 };
            let _ = unsafe { GetLastInputInfo(&mut info) };
            let mut pt = windows::Win32::Foundation::POINT::default();
            let _ = unsafe { GetCursorPos(&mut pt) };
            let c = (pt.x, pt.y);
            let mut changes = vec![];
            if i > 0 && p != pad { changes.push(format!("pad {:?}->{:?}", pad, p)); }
            if i > 0 && info.dwTime != key { changes.push(format!("lastinput +{} ms", info.dwTime.wrapping_sub(key))); }
            if i > 0 && c != cur { changes.push(format!("cursor {:?}->{:?}", cur, c)); }
            if !changes.is_empty() { println!("{:5} ms  {}", i * 100, changes.join("  ")); }
            (pad, key, cur) = (p, info.dwTime, c);
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
    }
}
