//! Run History: a local record of the player's own attempts and clears (docs/run-history.md).
//!
//! It is apart from submissions both ways: nothing that sends uses this crate or opens its files, and nothing here
//! knows of sending (alogs-meter's tests/history_apart.rs holds that). It never logs what it holds: meter.log is part
//! of "Send logs", this record isn't.
//!
//! - `run`: one run, as its lines in the file add up.
//! - `store`: the file, one per character: only appended to, or rewritten whole.
//! - `place`: where the files are: aLogs' own folder or one the player chose, and what happens while that one is gone.
//! - `track`: what counts as an attempt and how it ended.
//! - `import`: runs aLogs already had files of, taken over once.
//! - `from_site`: runs the player's account on the site has and this PC lacks.
//! - `range`: which of those to get, by time, and the game's seasons.
//! - `stats`: the numbers the tab shows, and the CSV.

#[cfg(feature = "faults")]
pub mod disk;
#[cfg(not(feature = "faults"))]
mod disk;
pub mod from_site;
pub mod import;
pub mod place;
pub mod range;
pub mod run;
pub mod stats;
pub mod store;
pub mod track;

pub use place::Place;
pub use run::{Outcome, Run, Why};
pub use store::Store;

/// The name shown to players, here and nowhere else.
pub const NAME: &str = "Run History";
/// The folder beside `logs/`, in aLogs' data folder.
pub const FOLDER: &str = "history";

/// A kind of run that can be recorded. A new one is one more entry in `KINDS` (and the code that sees it happen).
pub struct Kind {
    /// In files and settings. Never changed.
    pub id: &'static str,
    pub name: &'static str,
    pub state: State,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum State {
    /// Recorded unless the player switched it off.
    Recorded,
    /// Shown as not read yet: aLogs can't recognise it so far.
    NotReadYet,
    /// Prepared, neither recorded nor shown.
    Hidden,
}

pub const INTERLINK: &str = "interlink";
pub const SIM: &str = "holo_sim";
pub const PATHFINDER: &str = "pathfinder";
pub const EGG_HEIST: &str = "egg_heist";

pub const KINDS: &[Kind] = &[
    Kind { id: INTERLINK, name: "Interlink", state: State::Recorded },
    Kind { id: SIM, name: "Holo Battle Sim", state: State::Recorded },
    Kind { id: PATHFINDER, name: "Pathfinder Challenges", state: State::NotReadYet },
    Kind { id: EGG_HEIST, name: "Egg Heist", state: State::Hidden },
];

pub fn kind(id: &str) -> Option<&'static Kind> {
    KINDS.iter().find(|k| k.id == id)
}

/// What can be left out of a run: only what takes room. A run's own result always stays.
pub const RESULT_PICTURE: &str = "result_picture";
/// The picture of Interlink's second result page. Its numbers are always kept.
pub const BATTLE_PICTURE: &str = "battle_picture";
/// Everybody else in the party: their names, Aniimo and numbers.
pub const MATES: &str = "mates";
pub const PARTS: &[&str] = &[RESULT_PICTURE, BATTLE_PICTURE, MATES];

/// What the player chose (`history` in settings.json): keep runs at all, and the kinds and parts switched off.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Choice {
    pub on: bool,
    pub off: Vec<String>,
    pub without: Vec<String>,
}

impl Default for Choice {
    fn default() -> Choice {
        Choice { on: true, off: vec![], without: vec![] }
    }
}

impl Choice {
    /// Is a run of this kind written down?
    pub fn records(&self, id: &str) -> bool {
        self.on && kind(id).is_some_and(|k| k.state == State::Recorded) && !self.off.iter().any(|o| o == id)
    }

    /// Has the tab a place for this kind? One that is switched off leaves it; its runs stay in the file.
    pub fn shows(&self, id: &str) -> bool {
        kind(id).is_some_and(|k| k.state != State::Hidden) && !self.off.iter().any(|o| o == id)
    }

    /// Is this part of a run kept?
    pub fn keeps(&self, part: &str) -> bool {
        !self.without.iter().any(|w| w == part)
    }

    pub fn records_any(&self) -> bool {
        KINDS.iter().any(|k| self.records(k.id))
    }
}
