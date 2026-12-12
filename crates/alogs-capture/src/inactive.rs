//! Keeps the controller away from the game while aLogs has control of an end screen (built-in Windows, no admin, no
//! driver): the game is told it is inactive, with the messages Windows sends a window that stops being the active one,
//! while it really stays the window in front. The game reads no controller while it believes it isn't the active
//! window (17 Nov, on the running game: the controller did nothing for the 20 s it was told so, and worked again after
//! the active set). Nothing on the screen changes: no window of ours and no focus change, so no taskbar over a
//! borderless game and no change of capture method.
//!
//! Our own pointer moves, clicks and scrolls need nothing: the game takes them while it is told it is inactive (17 Nov,
//! on the running game: a scroll, a click, and a click on a spot the pointer was brought to while the controller was
//! being pressed and did nothing). A key press of ours hasn't been tried that way, so the game is told it is active for
//! its moment (`lend` / `back`). The game is told it is active again at `stop`, or after `seconds` whatever happens.
//!
//! Told once was not enough (11 Dec, game build 4168523, a Sim win on a controller): told inactive at the Victory
//! screen, the game still took the player's controller about 1.5 s later, on the Gizmo screen aLogs had just opened,
//! which closed. Whatever made the game believe it is active again (a screen of its own, a look at the window in front
//! that came at the wrong moment), it is now told it is inactive again every RETELL_MS for as long as the hold lasts,
//! not only when it comes back to the front. And the controller's presses in a hold are counted (XInput, read only) and
//! logged at its end, so a log shows whether the player pressed anything while the game was told so.
//!
//! Hiding the controller (HidHide) can't do this: the driver only refuses a new open, and a running game has the
//! controller open already (17 Nov: 1228 input changes read through an open handle in 15 s of hiding). The focus guard
//! this replaces (B16 to B21) took the real focus with an invisible window: about 30 focus changes in a 12 s scan,
//! the taskbar showing at each.

use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering::SeqCst};
use std::sync::{Arc, Mutex};

/// After the game is told it is active: this long (s) before our key press, so it takes it.
pub const LEND_SETTLE: f64 = 0.15;
/// After our key press: this long (s) before the game is told it is inactive again, so the press is in.
pub const LEND_AFTER: f64 = 0.12;
/// How often (ms) the watch looks: at the time limit, and for a game that has come back to the front.
const WATCH_MS: u64 = 20;
/// How often (ms) a game in front is told it is inactive again while the hold lasts.
pub const RETELL_MS: u64 = 100;

fn now_ms() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64)
}

fn sleep(seconds: f64) {
    std::thread::sleep(std::time::Duration::from_secs_f64(seconds));
}

#[derive(Default)]
struct Inner {
    game: AtomicUsize,
    stop_at: AtomicU64,
    /// The game has been told it is inactive, and not yet told otherwise for good.
    on: AtomicBool,
    /// Counts the takes, so the watch of an earlier one knows it is over.
    round: AtomicU64,
    /// How many key presses of ours have the game told it is active right now. Its lock puts every tell in order.
    lent: Mutex<u32>,
    /// When (ms) this hold began, and the controller's presses seen in it: count, and the first's time from its start.
    since: AtomicU64,
    presses: AtomicU64,
    first_press: AtomicU64,
    /// Tests: told again this often (ms) instead of RETELL_MS (0: RETELL_MS).
    #[cfg(test)]
    retell_ms: AtomicU64,
    /// Tests: a window that can never be the one in front counts as in front.
    #[cfg(test)]
    as_if_front: AtomicBool,
}

#[derive(Clone, Default)]
pub struct Inactive(Arc<Inner>);

impl Inactive {
    /// Is the game told it is inactive now (a key press's moment included)?
    pub fn on(&self) -> bool {
        self.0.on.load(SeqCst)
    }

    /// Only a game that is really in front is told anything: one that isn't has it from Windows already, and Windows
    /// tells it when it is active again.
    fn in_front(&self) -> bool {
        #[cfg(test)]
        if self.0.as_if_front.load(SeqCst) {
            return true;
        }
        let game = self.0.game.load(SeqCst);
        game != 0 && crate::win::imp_foreground() == game
    }

    /// Tell `game` it is inactive for at most `seconds` (again from now when it's on). False when its window didn't
    /// take the message: nothing is changed then, and the controller still reaches the game.
    pub fn take(&self, game: usize, seconds: f64) -> bool {
        let i = &self.0;
        let mut lent = i.lent.lock().unwrap();
        i.stop_at.store(now_ms() + (seconds * 1000.0) as u64, SeqCst);
        if i.on.load(SeqCst) {
            return true;
        }
        i.game.store(game, SeqCst);
        *lent = 0;
        let front = self.in_front();
        if front && !imp::tell(game, false) {
            log::info!(target: "meter", "the game's window didn't take the message (Windows error {}): the controller still reaches the game", imp::last_error());
            i.stop_at.store(0, SeqCst);
            return false;
        }
        i.on.store(true, SeqCst);
        i.since.store(now_ms(), SeqCst);
        i.presses.store(0, SeqCst);
        i.first_press.store(0, SeqCst);
        let round = i.round.fetch_add(1, SeqCst) + 1;
        drop(lent);
        let me = self.clone();
        std::thread::spawn(move || me.watch(round));
        log::info!(target: "meter", "{}", if front {
            "the game is told it is inactive: it stays in front and reads no controller"
        } else {
            "the game isn't in front: it is told it is inactive as soon as it is"
        });
        true
    }

    fn retell_ms(&self) -> u64 {
        #[cfg(test)]
        if self.0.retell_ms.load(SeqCst) != 0 {
            return self.0.retell_ms.load(SeqCst);
        }
        RETELL_MS
    }

    /// The game is told it is active again, before this returns. Nothing when it's off.
    pub fn stop(&self) {
        self.end(None);
    }

    /// Until the time limit: a game in front is told it is inactive again every RETELL_MS, and at once when it comes
    /// back to the front (Windows has just told it it is active). The controller's presses are counted meanwhile.
    fn watch(&self, round: u64) {
        let i = &self.0;
        let mut was_front = self.in_front();
        let mut told_at = now_ms();
        let mut pad = imp::Pad::default();
        loop {
            std::thread::sleep(std::time::Duration::from_millis(WATCH_MS));
            if i.round.load(SeqCst) != round || !i.on.load(SeqCst) {
                return;
            }
            let t = now_ms();
            let pressed = pad.presses();
            if pressed > 0 && i.presses.fetch_add(pressed, SeqCst) == 0 {
                i.first_press.store(t.saturating_sub(i.since.load(SeqCst)).max(1), SeqCst);
            }
            if t >= i.stop_at.load(SeqCst) {
                self.end(Some(round));
                continue; // (given more time since that look: it goes on; ended: the next look returns)
            }
            let front = self.in_front();
            if front && (!was_front || t.saturating_sub(told_at) >= self.retell_ms()) {
                let lent = i.lent.lock().unwrap();
                if *lent == 0 && i.on.load(SeqCst) && i.round.load(SeqCst) == round {
                    imp::tell(i.game.load(SeqCst), false);
                    told_at = t;
                }
            }
            was_front = front;
        }
    }

    /// The controller's presses seen in the hold that ended, and the first's time (s) from its start.
    fn presses_said(&self) -> String {
        let i = &self.0;
        match i.presses.swap(0, SeqCst) {
            0 => "no controller press in it".into(),
            n => format!("{n} controller press{} in it, the first {:.1} s after it began", if n == 1 { "" } else { "es" },
                i.first_press.load(SeqCst) as f64 / 1000.0),
        }
    }

    /// `timed_out`: the watch of this round found the time up (checked again here, in order with a take).
    fn end(&self, timed_out: Option<u64>) {
        let i = &self.0;
        let mut lent = i.lent.lock().unwrap();
        if let Some(round) = timed_out
            && (i.round.load(SeqCst) != round || now_ms() < i.stop_at.load(SeqCst))
        {
            return;
        }
        if !i.on.swap(false, SeqCst) {
            return;
        }
        i.stop_at.store(0, SeqCst);
        *lent = 0;
        let told = self.in_front() && imp::tell(i.game.load(SeqCst), true);
        log::info!(target: "meter", "{} ({})", if told { "the game is told it is active again" } else { "the game is no longer told it is inactive (it isn't in front: Windows tells it when it is)" },
            self.presses_said());
    }

    /// Right after a click or scroll of ours: a game in front is told it is inactive again at once, in case the click
    /// made it believe it is active (the owner, 11 Dec: "the controller interrupted the mouse inputs"). Nothing when
    /// it's off or a key press of ours has it told active.
    pub fn again(&self) {
        let i = &self.0;
        let lent = i.lent.lock().unwrap();
        if *lent == 0 && i.on.load(SeqCst) && self.in_front() {
            imp::tell(i.game.load(SeqCst), false);
        }
    }

    /// The game is told it is active for a key press of ours; `back` tells it otherwise again. Nothing when it's off.
    pub fn lend(&self) {
        let i = &self.0;
        let mut lent = i.lent.lock().unwrap();
        if !i.on.load(SeqCst) {
            return;
        }
        *lent += 1;
        if *lent == 1 && self.in_front() && imp::tell(i.game.load(SeqCst), true) {
            sleep(LEND_SETTLE);
        }
    }

    pub fn back(&self) {
        let i = &self.0;
        let mut lent = i.lent.lock().unwrap();
        if *lent == 0 {
            return;
        }
        *lent -= 1;
        if *lent == 0 && i.on.load(SeqCst) && now_ms() < i.stop_at.load(SeqCst) {
            sleep(LEND_AFTER);
            if self.in_front() {
                imp::tell(i.game.load(SeqCst), false);
            }
        }
    }
}

#[cfg(windows)]
mod imp {
    use windows_sys::Win32::Foundation::{GetLastError, HWND};
    use windows_sys::Win32::UI::WindowsAndMessaging::{PostMessageW, WM_ACTIVATE, WM_ACTIVATEAPP, WM_KILLFOCUS, WM_NCACTIVATE, WM_SETFOCUS};

    /// The messages Windows sends a window that stops being the active one (`active` false) or becomes it, in Windows'
    /// order: the set tried on the running game. Posted, so a busy game never holds us up. False when the window
    /// didn't take the first of them (it is gone, or runs as administrator while we don't).
    pub fn tell(game: usize, active: bool) -> bool {
        if game == 0 {
            return false; // (no window: a post to "no window" would land in our own thread's queue)
        }
        let on = usize::from(active);
        let set = [(WM_NCACTIVATE, on), (WM_ACTIVATE, on), (WM_ACTIVATEAPP, on), (if active { WM_SETFOCUS } else { WM_KILLFOCUS }, 0)];
        set.iter().all(|&(message, w)| unsafe { PostMessageW(game as HWND, message, w, 0) } != 0)
    }

    pub fn last_error() -> u32 {
        unsafe { GetLastError() }
    }

    /// The controller's buttons, read (XInput, nothing changed): presses counted from what each connected pad held at
    /// the last look. An empty slot is asked again only every 2 s (XInput is slow on one).
    #[derive(Default)]
    pub struct Pad {
        held: [Option<u16>; 4],
        empty_at: [u64; 4],
    }

    impl Pad {
        /// Buttons pressed since the last look, on every pad.
        pub fn presses(&mut self) -> u64 {
            use windows_sys::Win32::UI::Input::XboxController::{XINPUT_STATE, XInputGetState};
            let t = super::now_ms();
            let mut n = 0;
            for slot in 0..4 {
                if self.held[slot].is_none() && t.saturating_sub(self.empty_at[slot]) < 2000 {
                    continue;
                }
                let mut s: XINPUT_STATE = unsafe { std::mem::zeroed() };
                if unsafe { XInputGetState(slot as u32, &mut s) } != 0 {
                    self.held[slot] = None;
                    self.empty_at[slot] = t;
                    continue;
                }
                let now = s.Gamepad.wButtons;
                if let Some(was) = self.held[slot] {
                    n += u64::from((now & !was).count_ones());
                }
                self.held[slot] = Some(now);
            }
            n
        }
    }
}

#[cfg(not(windows))]
mod imp {
    pub fn tell(_: usize, _: bool) -> bool {
        false
    }
    pub fn last_error() -> u32 {
        0
    }
    #[derive(Default)]
    pub struct Pad;
    impl Pad {
        pub fn presses(&mut self) -> u64 {
            0
        }
    }
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
    use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows_sys::Win32::UI::WindowsAndMessaging::*;

    thread_local! {
        static GOT: RefCell<Vec<(u32, usize)>> = const { RefCell::new(Vec::new()) };
    }

    const INACTIVE: [(u32, usize); 4] = [(WM_NCACTIVATE, 0), (WM_ACTIVATE, 0), (WM_ACTIVATEAPP, 0), (WM_KILLFOCUS, 0)];
    const ACTIVE: [(u32, usize); 4] = [(WM_NCACTIVATE, 1), (WM_ACTIVATE, 1), (WM_ACTIVATEAPP, 1), (WM_SETFOCUS, 0)];

    unsafe extern "system" fn proc_(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
        if matches!(m, WM_NCACTIVATE | WM_ACTIVATE | WM_ACTIVATEAPP | WM_KILLFOCUS | WM_SETFOCUS) {
            GOT.with(|g| g.borrow_mut().push((m, w)));
            return 0;
        }
        unsafe { DefWindowProcW(h, m, w, l) }
    }

    /// A message-only window of this thread, in the game's place: it notes what it is told.
    fn window() -> usize {
        let class: Vec<u16> = "aLogsInactiveTest".encode_utf16().chain([0]).collect();
        let h = unsafe {
            let module = GetModuleHandleW(std::ptr::null());
            let wc = WNDCLASSW { style: 0, lpfnWndProc: Some(proc_), cbClsExtra: 0, cbWndExtra: 0, hInstance: module, hIcon: std::ptr::null_mut(),
                hCursor: std::ptr::null_mut(), hbrBackground: std::ptr::null_mut(), lpszMenuName: std::ptr::null(), lpszClassName: class.as_ptr() };
            RegisterClassW(&wc);
            CreateWindowExW(0, class.as_ptr(), class.as_ptr(), 0, 0, 0, 0, 0, HWND_MESSAGE, std::ptr::null_mut(), module, std::ptr::null())
        };
        assert!(!h.is_null());
        h as usize
    }

    /// What the window has been told since the last ask, in order.
    fn got() -> Vec<(u32, usize)> {
        unsafe {
            let mut msg: MSG = std::mem::zeroed();
            while PeekMessageW(&mut msg, std::ptr::null_mut(), 0, 0, PM_REMOVE) != 0 {
                DispatchMessageW(&msg);
            }
        }
        GOT.with(|g| std::mem::take(&mut *g.borrow_mut()))
    }

    fn wait(ms: u64) {
        std::thread::sleep(std::time::Duration::from_millis(ms));
    }

    // One test, in order: each part leaves the window told what the next one starts from.
    #[test]
    fn the_game_is_told_inactive_for_the_hold_and_active_for_a_key_press_of_ours() {
        let h = window();
        got();
        assert!(imp::tell(h, false));
        assert_eq!(got(), INACTIVE);
        assert!(imp::tell(h, true));
        assert_eq!(got(), ACTIVE);
        assert!(!imp::tell(0, false), "no window: nothing told");

        let g = Inactive::default();
        g.0.as_if_front.store(true, SeqCst);
        g.0.retell_ms.store(1_000_000, SeqCst); // (told again: its own part, below)
        assert!(g.take(h, 30.0));
        assert!(g.on());
        assert_eq!(got(), INACTIVE);
        assert!(g.take(h, 30.0), "taken again: more time, nothing told twice");
        assert!(got().is_empty());
        // right after a click of ours: told again at once
        g.again();
        assert_eq!(got(), INACTIVE);

        // a key press of ours: active for its moment, inactive after
        g.lend();
        assert_eq!(got(), ACTIVE);
        g.back();
        assert_eq!(got(), INACTIVE);
        // one inside another: told once
        g.lend();
        g.lend();
        g.back();
        assert_eq!(got(), ACTIVE);
        g.back();
        assert_eq!(got(), INACTIVE);

        g.stop();
        assert!(!g.on());
        assert_eq!(got(), ACTIVE, "told active before stop returns");
        g.stop();
        g.lend();
        g.back();
        g.again();
        assert!(got().is_empty(), "off: nothing is told");

        // the time limit ends it, whatever happens
        assert!(g.take(h, 0.05));
        assert_eq!(got(), INACTIVE);
        wait(300);
        assert_eq!(got(), ACTIVE);
        assert!(!g.on());

        // a game that isn't in front is told nothing; when it comes to the front it is told again
        g.0.as_if_front.store(false, SeqCst);
        assert!(g.take(h, 30.0));
        wait(100);
        assert!(got().is_empty());
        g.lend();
        g.back();
        assert!(got().is_empty());
        g.0.as_if_front.store(true, SeqCst);
        wait(200);
        assert_eq!(got(), INACTIVE);
        g.0.as_if_front.store(false, SeqCst);
        g.stop();
        assert!(got().is_empty(), "not in front at the end: Windows tells it when it is");

        // told inactive again and again while the hold lasts (11 Dec: told once, the game took the controller again)
        g.0.as_if_front.store(true, SeqCst);
        g.0.retell_ms.store(60, SeqCst);
        assert!(g.take(h, 30.0));
        wait(400);
        let told = got();
        assert!(told.len() >= 4 * 3 && told.chunks(4).all(|c| c == INACTIVE), "told again every 60 ms: {told:?}");
        // not while a key press of ours has it told active
        g.lend();
        assert_eq!(got(), ACTIVE);
        wait(250);
        assert!(got().is_empty(), "lent: not told inactive again");
        g.back();
        assert_eq!(got()[..4], INACTIVE);
        g.stop();
        assert_eq!(got().last_chunk::<4>(), Some(&ACTIVE));
        wait(250);
        assert!(got().is_empty(), "stopped: nothing told again");
        g.0.retell_ms.store(1_000_000, SeqCst);

        // a window that is gone: nothing changed
        g.0.as_if_front.store(true, SeqCst);
        unsafe { DestroyWindow(h as HWND) };
        assert!(!g.take(h, 30.0));
        assert!(!g.on());
    }
}
