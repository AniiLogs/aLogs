//! One run, as its lines in the file add up.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Outcome {
    Cleared,
    NotCleared,
    /// aLogs didn't see how it ended.
    Unknown,
}

/// Why a run ended without a clear, or why its result isn't known.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Why {
    /// The time ran out.
    Time,
    /// The leader ended it.
    Leader,
    /// It ended before the time was over: everyone was down or somebody ended it (the screen doesn't say which).
    Early,
    /// The area was left in mid-fight.
    Left,
    /// All of the player's own were down (a Pathfinder Challenge says so; Interlink's result screen doesn't).
    Lost,
    /// The run's closing screen came without a victory.
    Settled,
    /// A new run was begun in its place.
    GivenUp,
    /// Unknown: aLogs or its meter was closed or off, or another character signed in.
    NotWatching,
    /// Unknown: no result screen was read.
    NoResult,
    /// Unknown: the result screen could mean either.
    Unclear,
    /// A reason a newer aLogs wrote down.
    #[serde(other)]
    Other,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Boss {
    pub id: Option<String>,
    pub name: Option<String>,
}

/// Somebody in the party, as the result and Battle Data screens showed them.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Member {
    pub name: Option<String>,
    #[serde(skip_serializing_if = "is_false")]
    pub me: bool,
    #[serde(skip_serializing_if = "is_false")]
    pub ai: bool,
    pub aniimo: Option<String>,
    pub cp: Option<i64>,
    /// The highlight under their name on the result screen, and its number.
    pub stat: Option<String>,
    pub value: Option<i64>,
    pub dps: Option<i64>,
    #[serde(rename = "break")]
    pub brk: Option<i64>,
    pub taken: Option<i64>,
    pub heal: Option<i64>,
}

impl Member {
    /// Was any of their four Battle Data numbers read?
    pub fn has_battle_data(&self) -> bool {
        self.dps.or(self.brk).or(self.taken).or(self.heal).is_some()
    }
}

fn is_false(b: &bool) -> bool {
    !*b
}

/// A level of a run, "6 of 8".
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Level {
    pub n: i64,
    pub of: i64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Run {
    pub id: String,
    pub kind: String,
    /// When it began, unix seconds.
    pub at: f64,
    /// aLogs came to it in the middle: what happened before isn't known.
    #[serde(default, skip_serializing_if = "is_false")]
    pub start_not_seen: bool,
    /// Taken over from the files of an aLogs that had no Run History.
    #[serde(default, skip_serializing_if = "is_false")]
    pub earlier: bool,
    /// It came from the player's account on the site (from_site.rs).
    #[serde(default, skip_serializing_if = "is_false")]
    pub from_site: bool,
    /// None: it isn't over.
    #[serde(default)]
    pub result: Option<Outcome>,
    #[serde(default)]
    pub why: Option<Why>,
    #[serde(default)]
    pub ended: Option<f64>,
    /// The boss, or the training's name.
    #[serde(default)]
    pub boss: Boss,
    /// The second boss of a two-boss stage.
    #[serde(default)]
    pub partner: Option<Boss>,
    #[serde(default)]
    pub boss_level: Option<i64>,
    #[serde(default)]
    pub difficulty: Option<String>,
    /// Which of the challenger's versions, 1 to 3 (Pathfinder Challenges).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version: Option<i64>,
    /// The Interlink week's id.
    #[serde(default)]
    pub week: Option<String>,
    #[serde(default)]
    pub time_s: Option<f64>,
    /// The same by aLogs' own clock, and how long the fight stood still, where the game shows no time of its own.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub own_time_s: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub paused_s: Option<f64>,
    #[serde(default)]
    pub damage: Option<i64>,
    #[serde(default)]
    pub team_dps: Option<i64>,
    /// The share of the boss's health left when its bar was last seen, 0 to 1.
    #[serde(default)]
    pub left: Option<f64>,
    #[serde(default)]
    pub score: Option<i64>,
    #[serde(default)]
    pub stars: Option<i64>,
    #[serde(default)]
    pub star_cap: Option<i64>,
    /// The last level seen (Holo Battle Sim).
    #[serde(default)]
    pub level: Option<Level>,
    #[serde(default)]
    pub party: Vec<Member>,
    /// Battle Data cards that can't be told to anybody in the party (two of one name).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub cards: Vec<Member>,
    /// The others in the party weren't kept: the player has that switched off.
    #[serde(default, skip_serializing_if = "is_false")]
    pub mates_left_out: bool,
    /// Its pictures the player had taken out (`RESULT_PICTURE`, `BATTLE_PICTURE`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub left_out: Vec<String>,
    /// The player's own Aniimo.
    #[serde(default)]
    pub team: Vec<String>,
    /// Pictures, relative to aLogs' data folder. They are aLogs' own and may be gone.
    #[serde(default)]
    pub picture: Option<String>,
    #[serde(default)]
    pub battle_picture: Option<String>,
}

impl Run {
    pub fn new(id: String, kind: &str, at: f64) -> Run {
        Run {
            id,
            kind: kind.into(),
            at,
            start_not_seen: false,
            earlier: false,
            from_site: false,
            result: None,
            why: None,
            ended: None,
            boss: Boss::default(),
            partner: None,
            boss_level: None,
            difficulty: None,
            version: None,
            week: None,
            time_s: None,
            own_time_s: None,
            paused_s: None,
            damage: None,
            team_dps: None,
            left: None,
            score: None,
            stars: None,
            star_cap: None,
            level: None,
            party: vec![],
            cards: vec![],
            mates_left_out: false,
            left_out: vec![],
            team: vec![],
            picture: None,
            battle_picture: None,
        }
    }

    /// Is it over since before this time? (One without an end goes by its beginning. But a Holo Battle Sim run that isn't
    /// over can still go on, however long ago it began.)
    pub fn older_than(&self, before: f64) -> bool {
        let open = self.kind == crate::SIM && self.result.is_none();
        !open && self.ended.unwrap_or(self.at).max(self.at) < before
    }

    /// Leaves everybody else out of it.
    pub fn without_mates(mut self) -> Run {
        let all = self.party.len() + self.cards.len();
        self.party.retain(|m| m.me);
        self.cards.retain(|m| m.me);
        self.mates_left_out |= self.party.len() + self.cards.len() < all;
        self
    }

    /// Notes that this picture was taken out.
    pub fn without(mut self, picture: &str) -> Run {
        if !self.left_out.iter().any(|p| p == picture) {
            self.left_out.push(picture.into());
        }
        self
    }

    pub fn end(&mut self, at: f64, result: Outcome, why: Option<Why>) {
        self.ended = Some(at);
        self.result = Some(result);
        self.why = why;
    }
}
