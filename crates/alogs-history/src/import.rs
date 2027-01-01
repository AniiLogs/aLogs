//! What a fight's summary (`logs/fights/<fight>.json`, the meter's own notes of its screens) says about a run, and
//! the runs aLogs already had such files of, taken over once.

use crate::run::{Boss, Member, Outcome, Run};
use crate::track::{Screen, by_screen, stars_there_were};
use crate::{INTERLINK, Place, SIM};
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

fn text(v: &Value) -> Option<String> {
    v.as_str().map(str::trim).filter(|s| !s.is_empty() && *s != "None").map(str::to_string)
}

fn whole(v: &Value) -> Option<i64> {
    v.as_i64().or_else(|| v.as_f64().map(|f| f.round() as i64))
}

fn week(summary: &Value) -> Option<String> {
    text(&summary["cycle"]).or_else(|| whole(&summary["cycle"]).map(|i| i.to_string()))
}

/// A fight's id in the record, from its file's name (`20261027_185320_Boss`): the time alone.
pub fn fight_id(file: &str) -> String {
    let stamp: String = file.chars().take_while(|c| c.is_ascii_digit() || *c == '_').collect();
    format!("i{}", stamp.trim_end_matches('_'))
}

/// The summary's result screen, None when none was read. `limit_s` counts where the summary has no clock of its own.
pub fn screen_of(summary: &Value, limit_s: f64) -> Option<Screen> {
    let r = summary.get("result").filter(|r| r.is_object())?;
    let (stars, week) = (whole(&r["rating_stars"]), week(summary).and_then(|w| w.parse().ok()));
    let boss = text(&summary["puppetId"]).or_else(|| whole(&summary["puppetId"]).map(|i| i.to_string()));
    Some(Screen {
        cleared: r["cleared"].as_bool().unwrap_or(false),
        time_s: r["time_s"].as_f64(),
        limit_s: summary["meter"]["time_limit_s"].as_f64().filter(|l| *l > 0.0).unwrap_or(limit_s),
        stars,
        star_cap: whole(&r["star_cap"]).or_else(|| stars_there_were(week, boss.as_deref(), stars)),
        ended_by_leader: r["ended_by_leader"].as_bool().unwrap_or(false),
        score: whole(&r["score"]),
        week,
        two_bosses: summary["meter"]["bosses"].as_array().is_some_and(|b| b.len() > 1),
    })
}

/// The boss with a twin. What the party deals to the twin is in the damage and not in the boss's own bar, so the health
/// left can't be worked out from it.
const WITH_A_TWIN: &str = "80000127";

/// Everything the summary says about the run besides how it ended. What it doesn't say stays as it was.
pub fn facts(summary: &Value, run: &mut Run) {
    fn set<T>(to: &mut Option<T>, v: Option<T>) {
        if v.is_some() {
            *to = v;
        }
    }
    let meter = &summary["meter"];
    let boss = |v: &Value, name: &str| Boss { id: text(&v[name]).or_else(|| whole(&v[name]).map(|i| i.to_string())), name: None };
    if let Some(name) = text(&summary["boss"]) {
        run.boss = Boss { name: Some(name), ..boss(summary, "puppetId") };
    }
    if let Some([_, second]) = meter["bosses"].as_array().map(Vec::as_slice) {
        run.partner = Some(Boss { name: text(&second["name"]), ..boss(second, "id") });
    }
    set(&mut run.boss_level, whole(&summary["level"]));
    set(&mut run.week, week(summary));
    let (max, damage) = (meter["max_hp"].as_f64().filter(|h| *h > 0.0), meter["damage"].as_f64());
    if let (Some(max), Some(damage)) = (max, damage) {
        run.damage = Some(damage as i64);
        let twin = [Some(&run.boss), run.partner.as_ref()].into_iter().flatten().any(|b| b.id.as_deref() == Some(WITH_A_TWIN));
        // (what the meter said as the fight ended is by the bar itself: that stays)
        if run.left.is_none() && !twin {
            run.left = Some(((max - damage) / max).clamp(0.0, 1.0));
        }
    }
    let result = &summary["result"];
    // the game's own time where its screen was read, else the meter's
    let own = run.time_s;
    set(&mut run.time_s, result["time_s"].as_f64().or(own).or_else(|| meter["seconds"].as_f64()));
    if let (Some(d), Some(t)) = (run.damage, run.time_s.filter(|t| *t > 1.0)) {
        run.team_dps = Some((d as f64 / t).round() as i64);
    }
    if let Some(s) = screen_of(summary, 0.0) {
        set(&mut run.score, s.points());
        set(&mut run.stars, s.stars);
        set(&mut run.star_cap, s.star_cap);
    }
    set(&mut run.picture, text(&result["screenshot"]));
    let battle = &summary["battle_data"];
    set(&mut run.battle_picture, text(&battle["screenshot"]));
    let (party, cards) = members(summary);
    if !party.is_empty() {
        (run.party, run.cards) = (party, cards);
    }
    let team = names(&summary["team"]);
    if !team.is_empty() {
        run.team = team;
    }
}

fn names(list: &Value) -> Vec<String> {
    list.as_array().into_iter().flatten().filter_map(|a| text(a).or_else(|| text(&a["name"]))).collect()
}

/// The party, seat by seat of the result screen; its Battle Data and Party screen's cards by the player's place noted in
/// the card (`player`), else by the same name (never by
/// the seat: the screens don't always have the same order). Beside it the cards that fit nobody or more than one.
fn members(summary: &Value) -> (Vec<Member>, Vec<Member>) {
    let list = |v: &Value| v.as_array().cloned().unwrap_or_default();
    let mut out: Vec<Member> = vec![];
    for p in list(&summary["result"]["players"]) {
        out.push(Member {
            name: text(&p["name"]),
            me: p["self"].as_bool().unwrap_or(false),
            ai: p["ai"].as_bool().unwrap_or(false),
            stat: text(&p["stat"]),
            value: whole(&p["value"]),
            ..Member::default()
        });
    }
    fn of<'a>(out: &'a mut Vec<Member>, v: &Value, add: bool) -> Option<&'a mut Member> {
        if let Some(i) = v["player"].as_u64().map(|i| i as usize).filter(|i| *i < out.len()) {
            return out.get_mut(i);
        }
        let name = text(&v["name"])?;
        // two of one name (bots): no telling which is which
        let n = out.iter().filter(|m| m.name.as_ref() == Some(&name)).count();
        if n == 0 && add {
            out.push(Member { name: Some(name.clone()), me: v["self"].as_bool().unwrap_or(false), ai: v["ai"].as_bool().unwrap_or(false), ..Member::default() });
        } else if n != 1 {
            return None;
        }
        out.iter_mut().find(|m| m.name.as_ref() == Some(&name))
    }
    let alone = out.is_empty();
    let mut cards = vec![];
    for p in list(&summary["battle_data"]["players"]) {
        let mut nobody = Member { name: text(&p["name"]), me: p["self"].as_bool().unwrap_or(false), ai: p["ai"].as_bool().unwrap_or(false), ..Member::default() };
        let placed = of(&mut out, &p, alone);
        let found = placed.is_some();
        let m = placed.unwrap_or(&mut nobody);
        m.dps = whole(&p["avg_dps"]);
        m.brk = whole(&p["break"]);
        m.taken = whole(&p["taken"]);
        m.heal = whole(&p["heal"]);
        if !found && nobody.has_battle_data() {
            cards.push(nobody);
        }
    }
    for p in list(&summary["party"]) {
        if let Some(m) = of(&mut out, &p, false) {
            m.aniimo = text(&p["aniimo"]);
            m.cp = whole(&p["cp"]);
        }
    }
    (out, cards)
}

/// The character's UID. None: aLogs didn't know it then (older files have the word None there).
fn whose(summary: &Value) -> Option<String> {
    text(&summary["uid"]).or_else(|| whole(&summary["uid"]).map(|i| i.to_string())).filter(|u| u.chars().all(|c| c.is_ascii_digit()))
}

/// An Interlink run from its summary file, for the character `uid`; `unix` reads the PC's local time. None for
/// another character's, or a fight elsewhere.
pub fn earlier_interlink(file: &str, summary: &Value, uid: &str, limit_s: f64, unix: impl Fn(&str) -> Option<f64>) -> Option<Run> {
    if whose(summary)? != uid || summary["bossrush"].as_bool() != Some(true) {
        return None;
    }
    let at = unix(summary["started"].as_str()?)?;
    let mut run = Run::new(fight_id(file), INTERLINK, at);
    run.earlier = true;
    facts(summary, &mut run);
    let (result, why) = screen_of(summary, limit_s).map_or((Outcome::Unknown, Some(crate::Why::NoResult)), |s| by_screen(&s, run.left));
    if (result, why) == (Outcome::Cleared, None) {
        run.left = Some(0.0);
    }
    run.start_not_seen = summary["meter"]["tracked_from_start"].as_bool() == Some(false);
    run.end(at + run.time_s.unwrap_or(0.0), result, why);
    Some(run)
}

/// Written when a look has taken over everything there was: files from before it are never read for that again.
fn all_looked_at(data: &Path) -> PathBuf {
    data.join("history-earlier-runs")
}

/// The characters that have files of earlier runs which weren't taken over yet.
pub fn still_to_take_over(data: &Path, place: &Place) -> Vec<String> {
    let changed = |p: &Path| std::fs::metadata(p).and_then(|m| m.modified()).ok();
    let done = changed(&all_looked_at(data));
    let newer = |p: &Path| done.is_none_or(|d| changed(p).is_none_or(|c| c >= d));
    let logs = data.join("logs");
    let mut out: Vec<String> = vec![];
    for e in std::fs::read_dir(logs.join("fights")).into_iter().flatten().flatten().filter(|e| e.path().extension().is_some_and(|x| x == "json")) {
        if !newer(&e.path()) {
            continue;
        }
        let Some(v) = std::fs::read(e.path()).ok().and_then(|b| serde_json::from_slice::<Value>(&b).ok()) else { continue };
        if v["bossrush"].as_bool() == Some(true) {
            out.extend(whose(&v));
        }
    }
    let sim = logs.join("sim_runs.csv");
    if newer(&sim) && let Ok(mut rd) = csv::ReaderBuilder::new().flexible(true).from_path(sim) {
        out.extend(rd.records().flatten().filter_map(|row| row.get(1).map(|u| u.trim().to_string())));
    }
    out.sort();
    out.dedup();
    out.retain(|u| place.main().path(u).is_some() && !place.taken_over(u));
    out
}

/// Everything there was at `since` is taken over.
pub fn note_all_taken_over(data: &Path, since: SystemTime) -> std::io::Result<()> {
    std::fs::File::create(all_looked_at(data))?.set_modified(since)
}

/// Every earlier run of a character aLogs has files of, oldest first. Files that can't be read are left out.
/// `whose`: settles whose card is whose in a summary, as for a run that was just played.
pub fn earlier_runs(data: &Path, uid: &str, limit_s: f64, unix: impl Fn(&str) -> Option<f64>, whose: impl Fn(&mut Value)) -> Vec<Run> {
    let logs = data.join("logs");
    let mut out = vec![];
    for e in std::fs::read_dir(logs.join("fights")).into_iter().flatten().flatten() {
        let name = e.file_name().to_string_lossy().into_owned();
        let Some(file) = name.strip_suffix(".json") else { continue };
        let Some(mut v) = std::fs::read(e.path()).ok().and_then(|b| serde_json::from_slice::<Value>(&b).ok()) else { continue };
        whose(&mut v);
        out.extend(earlier_interlink(file, &v, uid, limit_s, &unix));
    }
    // Holo Battle Sim: only wins were written down
    if let Ok(mut rd) = csv::ReaderBuilder::new().flexible(true).from_path(logs.join("sim_runs.csv")) {
        for row in rd.records().flatten() {
            let get = |i: usize| row.get(i).map(str::trim).filter(|s| !s.is_empty() && *s != "None").map(str::to_string);
            if get(1).as_deref() != Some(uid) {
                continue;
            }
            let Some((stamp, at)) = get(0).and_then(|t| unix(&t).map(|u| (t, u))) else { continue };
            let id: String = stamp.chars().filter(char::is_ascii_digit).collect();
            let mut run = Run::new(format!("s{id}"), SIM, at);
            run.earlier = true;
            run.start_not_seen = true;
            run.boss.name = get(2);
            run.difficulty = get(3);
            run.time_s = get(4).and_then(|t| t.parse().ok());
            run.picture = get(5);
            run.end(at, Outcome::Cleared, None);
            out.push(run);
        }
    }
    out.sort_by(|a, b| a.at.total_cmp(&b.at));
    out.dedup_by(|a, b| a.id == b.id);
    out
}
