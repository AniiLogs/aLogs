//! aLogs rests while Aniimo isn't running (1 Dec, the owner's call: "if aniimo isn't up, aLogs should not do
//! anything"). With the game's window not found, the app keeps only its own window and tray, this one look for the
//! game every CHECK_MS, the updater and the sign-in: no button over the game (its window, mouse hook, hotkey and
//! timers), no meter (so no OCR helpers, overlays or log reading), no shared capture or audio, no Sanctum Helper.
//!
//! A minimized game still has its window, so it counts as running: nothing of a running game ever pauses.
//!
//! - Playing: the game's window is there. Everything runs.
//! - Grace: it went less than GAME_GONE_GRACE_MS ago (an alt-tab, a crash, a restart of the game). The button and its
//!   hooks are gone already (and Sanctum Helper's key hook, which it takes off itself), but the meter, the capture and
//!   audio threads and Sanctum Helper's process keep running, so a quick restart loses nothing.
//! - Resting: never seen since aLogs started, or gone for the whole grace. Nothing of the above runs.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

/// How long after the game's window has gone the meter, the capture and Sanctum Helper keep running (one minute,
/// as Sanctum Helper's since 14 Nov).
pub const GAME_GONE_GRACE_MS: u64 = 60_000;
/// How often the app looks for the game's window (one EnumWindows).
pub const CHECK_MS: u64 = 2_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Resting,
    Playing,
    Grace,
}

impl Phase {
    /// The button over the game, its mouse hook, hotkey and timers: only while the game's window is there.
    pub fn hooks(self) -> bool {
        self == Phase::Playing
    }

    /// The meter, the shared capture and audio, Sanctum Helper's process: with the game, and through the grace.
    pub fn helpers(self) -> bool {
        self != Phase::Resting
    }

    fn name(self) -> &'static str {
        match self {
            Phase::Resting => "resting (no game)",
            Phase::Playing => "the game's window is there",
            Phase::Grace => "the game's window has gone (a minute's grace)",
        }
    }
}

/// When the game was last missed, from looks at its window.
#[derive(Default)]
pub struct Gate {
    seen: bool,
    gone_at: Option<u64>,
}

impl Gate {
    pub const fn new() -> Gate {
        Gate { seen: false, gone_at: None }
    }

    /// One look: was the game's window found (`now_ms` on any clock that doesn't go back)?
    pub fn observe(&mut self, found: bool, now_ms: u64) -> Phase {
        if found {
            self.seen = true;
            self.gone_at = None;
            return Phase::Playing;
        }
        if !self.seen {
            return Phase::Resting;
        }
        let at = *self.gone_at.get_or_insert(now_ms);
        if now_ms.saturating_sub(at) < GAME_GONE_GRACE_MS { Phase::Grace } else { Phase::Resting }
    }

    /// How long the game's window has been gone (ms), 0 while it's there or before it was ever seen.
    pub fn gone_for(&self, now_ms: u64) -> u64 {
        self.gone_at.map_or(0, |at| now_ms.saturating_sub(at))
    }
}

static GATE: Mutex<(Gate, Phase)> = Mutex::new((Gate::new(), Phase::Resting));

fn steady_ms() -> u64 {
    static START: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
    START.get_or_init(std::time::Instant::now).elapsed().as_millis() as u64
}

/// The app's look at the game (every CHECK_MS): the phase it gives; app.log says each change.
pub fn look(found: bool) -> Phase {
    let mut gate = GATE.lock().unwrap_or_else(|e| e.into_inner());
    let phase = gate.0.observe(found, steady_ms());
    if phase != gate.1 {
        gate.1 = phase;
        crate::app_log(&format!("game: {}", phase.name()));
    }
    phase
}

/// How long the game's window has been gone (ms) at the last look, 0 while it's there.
pub fn gone_for() -> u64 {
    GATE.lock().unwrap_or_else(|e| e.into_inner()).0.gone_for(steady_ms())
}

/// The phase from the last look (Resting before the first).
pub fn phase() -> Phase {
    GATE.lock().unwrap_or_else(|e| e.into_inner()).1
}

/// One background thread that runs only while wanted (the shared capture, audio cues): `set(true)` starts it if it
/// isn't running, `set(false)` asks it to end; the thread checks `wanted()` on every round and ends when it says no.
pub struct Worker {
    want: AtomicBool,
    running: AtomicBool,
}

impl Worker {
    pub const fn new() -> Worker {
        Worker { want: AtomicBool::new(false), running: AtomicBool::new(false) }
    }

    pub fn wanted(&self) -> bool {
        self.want.load(Ordering::SeqCst)
    }

    #[cfg(test)]
    pub fn running(&self) -> bool {
        self.running.load(Ordering::SeqCst)
    }

    /// Wanted or not; `spawn` starts the thread (running `body`) when it's wanted and not running. A thread still
    /// ending when it's wanted again keeps going if it hasn't seen it, or is started anew at the next set.
    pub fn set(&'static self, on: bool, name: &str, body: fn()) {
        self.want.store(on, Ordering::SeqCst);
        if on && !self.running.swap(true, Ordering::SeqCst) {
            let started = std::thread::Builder::new().name(name.into()).spawn(move || {
                body();
                self.running.store(false, Ordering::SeqCst);
            });
            if started.is_err() {
                self.running.store(false, Ordering::SeqCst);
            }
        }
    }
}

/// The game found, gone, back: what runs at each look.
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_before_the_game_is_seen() {
        let mut gate = Gate::new();
        for now in (0..10 * GAME_GONE_GRACE_MS).step_by(2000) {
            let phase = gate.observe(false, now);
            assert_eq!(phase, Phase::Resting, "{now}");
            assert!(!phase.hooks() && !phase.helpers());
        }
    }

    #[test]
    fn found_everything_runs() {
        let mut gate = Gate::new();
        let phase = gate.observe(true, 5_000);
        assert_eq!(phase, Phase::Playing);
        assert!(phase.hooks() && phase.helpers());
    }

    #[test]
    fn gone_the_hooks_go_at_once_the_helpers_after_the_grace() {
        let mut gate = Gate::new();
        assert_eq!(gate.observe(true, 0), Phase::Playing);
        assert_eq!(gate.observe(true, 2_000), Phase::Playing);
        // the first look without it: the hooks off, the helpers kept
        let first = gate.observe(false, 4_000);
        assert_eq!(first, Phase::Grace);
        assert!(!first.hooks() && first.helpers());
        assert_eq!(gate.gone_for(4_000), 0);
        assert_eq!(gate.observe(false, 4_000 + GAME_GONE_GRACE_MS - 1), Phase::Grace, "an alt-tab or a restart: kept");
        assert_eq!(gate.gone_for(4_000 + GAME_GONE_GRACE_MS - 1), GAME_GONE_GRACE_MS - 1);
        let rest = gate.observe(false, 4_000 + GAME_GONE_GRACE_MS);
        assert_eq!(rest, Phase::Resting, "a minute: everything stops");
        assert!(!rest.hooks() && !rest.helpers());
        assert_eq!(gate.observe(false, 4_000 + 10 * GAME_GONE_GRACE_MS), Phase::Resting);
    }

    #[test]
    fn back_within_the_grace_keeps_running_and_counts_afresh() {
        let mut gate = Gate::new();
        gate.observe(true, 0);
        assert_eq!(gate.observe(false, 10_000), Phase::Grace);
        assert_eq!(gate.observe(false, 50_000), Phase::Grace);
        assert_eq!(gate.observe(true, 52_000), Phase::Playing, "back: the hooks again");
        assert_eq!(gate.gone_for(52_000), 0);
        assert_eq!(gate.observe(false, 60_000), Phase::Grace, "gone again: a new minute");
        assert_eq!(gate.observe(false, 60_000 + GAME_GONE_GRACE_MS - 1), Phase::Grace);
        assert_eq!(gate.observe(false, 60_000 + GAME_GONE_GRACE_MS), Phase::Resting);
        // and after resting, the game starting again
        assert_eq!(gate.observe(true, 500_000), Phase::Playing);
    }

    #[test]
    fn a_worker_runs_only_while_wanted() {
        static W: Worker = Worker::new();
        fn body() {
            while W.wanted() {
                std::thread::sleep(std::time::Duration::from_millis(5));
            }
        }
        W.set(false, "test-worker", body);
        assert!(!W.running(), "not wanted: never started");
        W.set(true, "test-worker", body);
        assert!(W.running());
        W.set(true, "test-worker", body); // one thread, not two
        W.set(false, "test-worker", body);
        let until = std::time::Instant::now() + std::time::Duration::from_secs(5);
        while W.running() && std::time::Instant::now() < until {
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        assert!(!W.running(), "asked to end: ended");
    }
}
