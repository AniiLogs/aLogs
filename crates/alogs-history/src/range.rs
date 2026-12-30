//! Which of the player's runs on the site to get: all of them, those since the season began, or some days (docs/run-history.md).

use crate::from_site::Clock;

/// A season of the game: its number, and when it began (Unix time).
pub struct Season {
    pub n: u32,
    pub since: f64,
}

/// Newest first. One more line after a game update that begins a season; until then the button goes on naming the one
/// before, which stays true.
pub const SEASONS: &[Season] = &[
    Season { n: 2, since: 1_796_868_000.0 }, // 10 December 2026, 02:00 UTC
    Season { n: 1, since: 1_785_528_000.0 }, // 31 July 2026, 20:00 UTC
];

/// The newest season that has begun.
pub fn season(now: f64) -> &'static Season {
    SEASONS.iter().find(|s| s.since <= now).unwrap_or(&SEASONS[SEASONS.len() - 1])
}

/// From a moment on, up to another one that isn't in it any more.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Range {
    pub from: f64,
    pub to: f64,
}

impl Range {
    pub const ALL: Range = Range { from: f64::NEG_INFINITY, to: f64::INFINITY };

    pub fn has(&self, at: f64) -> bool {
        (self.from..self.to).contains(&at)
    }

    /// The last so many days: whole ones of 24 hours, back from now.
    pub fn days(n: u32, now: f64) -> Range {
        Range { from: now - f64::from(n) * 86400.0, ..Range::ALL }
    }

    /// From the first day's beginning to the last one's end, as the PC's calendar has them (`2026-12-10`; one may be
    /// empty). None: no day at all, one that isn't any, or the last before the first. That never means everything.
    pub fn dates(from: &str, to: &str, clock: &Clock) -> Option<Range> {
        if from.is_empty() && to.is_empty() {
            return None;
        }
        let begins = |day: &str| if day.is_empty() { Some(None) } else { begins(day_of(day)?, clock).map(Some) };
        let ends = if to.is_empty() { None } else { Some(begins_after(day_of(to)?, clock)?) };
        let range = Range { from: begins(from)?.unwrap_or(f64::NEG_INFINITY), to: ends.unwrap_or(f64::INFINITY) };
        begins(to)?; // (31 February isn't a day)
        (range.from < range.to).then_some(range)
    }
}

type Day = (u32, u32, u32);

fn day_of(text: &str) -> Option<Day> {
    let part = |r: std::ops::Range<usize>| text.get(r).filter(|p| p.bytes().all(|b| b.is_ascii_digit()))?.parse().ok();
    (text.len() == 10 && &text.as_bytes()[4..5] == b"-" && &text.as_bytes()[7..8] == b"-").then_some(())?;
    Some((part(0..4)?, part(5..7)?, part(8..10)?))
}

/// A day's first moment. Where the clocks go forward at midnight there is no 00:00: it begins later then.
fn begins((y, m, d): Day, clock: &Clock) -> Option<f64> {
    (0..=180).find_map(|min| (clock.unix)(&format!("{y:04}{m:02}{d:02}{:02}{:02}00", min / 60, min % 60)))
}

/// The day's end is the next one's beginning, whether it had 23, 24 or 25 hours.
fn begins_after((y, m, d): Day, clock: &Clock) -> Option<f64> {
    [(y, m, d + 1), (y, m + 1, 1), (y + 1, 1, 1)].into_iter().find_map(|day| begins(day, clock))
}
