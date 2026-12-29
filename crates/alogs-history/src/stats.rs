//! The numbers the tab shows, worked out from the runs when they are shown, and the CSV.

use crate::run::{Outcome, Run};
use serde::Serialize;

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Totals {
    pub attempts: usize,
    pub cleared: usize,
    pub not_cleared: usize,
    pub unknown: usize,
    /// Not over yet.
    pub open: usize,
    /// cleared / (cleared + not cleared), 0 to 1, of the runs recorded as they happened: of earlier ones the
    /// unfinished attempts weren't always written down. None without any.
    pub share: Option<f64>,
    /// How many of the attempts are earlier ones.
    pub earlier: usize,
    pub best_time_s: Option<f64>,
    /// The run with it.
    pub best_run: Option<String>,
    pub best_dps: Option<i64>,
    pub last_at: Option<f64>,
}

pub fn totals<'a>(runs: impl IntoIterator<Item = &'a Run>) -> Totals {
    let mut t = Totals::default();
    let (mut won, mut lost) = (0usize, 0usize);
    for r in runs {
        t.attempts += 1;
        t.earlier += r.earlier as usize;
        match r.result {
            Some(Outcome::Cleared) => {
                t.cleared += 1;
                won += !r.earlier as usize;
                // a run aLogs came to in the middle counts too: the time is the game's own
                if let Some(s) = r.time_s.filter(|s| *s > 0.0)
                    && t.best_time_s.is_none_or(|b| s < b)
                {
                    t.best_time_s = Some(s);
                    t.best_run = Some(r.id.clone());
                }
                t.best_dps = t.best_dps.max(r.team_dps);
            }
            Some(Outcome::NotCleared) => {
                t.not_cleared += 1;
                lost += !r.earlier as usize;
            }
            Some(Outcome::Unknown) => t.unknown += 1,
            None => t.open += 1,
        }
        t.last_at = Some(t.last_at.map_or(r.at, |l| l.max(r.at)));
    }
    t.share = (won + lost > 0).then(|| won as f64 / (won + lost) as f64);
    t
}

/// What runs are counted together: a boss (or a two-boss stage), a training at one difficulty, a
/// challenger in one version (while that isn't known, at one level). A best time is only
/// ever compared inside one.
pub fn group(r: &Run) -> String {
    let boss = |b: &crate::run::Boss| b.id.clone().or_else(|| b.name.clone()).unwrap_or_default();
    let mut key = format!("{}|{}", r.kind, boss(&r.boss));
    if let Some(p) = &r.partner {
        key += &format!("+{}", boss(p));
    }
    if let Some(d) = &r.difficulty {
        key += &format!("|{d}");
    }
    if r.kind == crate::PATHFINDER {
        key += &match (r.version, r.boss_level) {
            (Some(v), _) => format!("|v{v}"),
            (None, Some(l)) => format!("|level {l}"),
            (None, None) => "|?".into(),
        };
    }
    key
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Group {
    pub key: String,
    pub kind: String,
    pub name: Option<String>,
    pub difficulty: Option<String>,
    pub version: Option<i64>,
    /// The level of the run played last.
    pub level: Option<i64>,
    pub totals: Totals,
}

/// Every group with its totals, the one played last first.
pub fn groups(runs: &[Run]) -> Vec<Group> {
    let mut by: Vec<(String, Vec<&Run>)> = vec![];
    for r in runs {
        let k = group(r);
        match by.iter_mut().find(|(g, _)| *g == k) {
            Some((_, l)) => l.push(r),
            None => by.push((k, vec![r])),
        }
    }
    let mut out: Vec<Group> = by
        .into_iter()
        .map(|(key, l)| {
            let r = l[l.len() - 1];
            Group { key, kind: r.kind.clone(), name: r.boss.name.clone(), difficulty: r.difficulty.clone(), version: r.version, level: r.boss_level, totals: totals(l) }
        })
        .collect();
    out.sort_by(|a, b| b.totals.last_at.unwrap_or(0.0).total_cmp(&a.totals.last_at.unwrap_or(0.0)));
    out
}

/// Every run as CSV, for a spreadsheet: `when` writes a time as the player's own clock shows it.
pub fn csv(runs: &[Run], when: impl Fn(f64) -> String) -> String {
    let mut w = csv::WriterBuilder::new().terminator(csv::Terminator::CRLF).from_writer(vec![]);
    let _ = w.write_record([
        "began", "ended", "kind", "boss", "second_boss", "difficulty", "version", "boss_level", "week", "result", "why", "time_s", "own_time_s", "paused_s", "health_left_pct", "damage",
        "team_dps", "score", "stars", "level", "levels", "players", "own_aniimo", "earlier",
    ]);
    fn s<T: ToString>(v: Option<T>) -> String {
        v.map_or(String::new(), |x| x.to_string())
    }
    // a cell that begins like a formula would be one in a spreadsheet: a name can be anything
    let plain = |t: String| if t.starts_with(['=', '+', '-', '@', '\t', '\r']) { format!("'{t}") } else { t };
    let id = |v: serde_json::Value| v.as_str().unwrap_or("").to_string();
    for r in runs {
        let players = r.party.iter().filter_map(|m| m.name.clone()).collect::<Vec<_>>().join("; ");
        let _ = w.write_record([
            when(r.at),
            s(r.ended.map(&when)),
            r.kind.clone(),
            plain(s(r.boss.name.clone())),
            plain(s(r.partner.as_ref().and_then(|p| p.name.clone()))),
            plain(s(r.difficulty.clone())),
            s(r.version),
            s(r.boss_level),
            s(r.week.clone()),
            r.result.map_or("open".into(), |x| id(serde_json::json!(x))),
            r.why.map_or(String::new(), |x| id(serde_json::json!(x))),
            s(r.time_s),
            s(r.own_time_s),
            s(r.paused_s),
            s(r.left.map(|l| (l * 100.0).round())),
            s(r.damage),
            s(r.team_dps),
            s(r.score),
            s(r.stars),
            s(r.level.map(|l| l.n)),
            s(r.level.map(|l| l.of)),
            plain(players),
            plain(r.team.join("; ")),
            if r.earlier { "yes".into() } else { String::new() },
        ]);
    }
    String::from_utf8(w.into_inner().unwrap_or_default()).unwrap_or_default()
}
