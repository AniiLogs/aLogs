//! Aniimo ID learning (aLogs issue 427): which species each of the player's own Aniimo instance ids is, so their
//! Holo-Battle Sim teams can later be imported on the site. The game's client cache (alogs_gamelog::client_cache)
//! holds each Sim level's team only as instance ids; the Training Details screen shows the same team as portraits,
//! which sim_details.rs already names. Paired in order, the two teach the ids their species.
//!
//! The screen keeps the cache's order but leaves out an id of an Aniimo the player no longer has (17 Dec 2026: a
//! level with 5 ids showed 4 portraits and an empty slot). So the pairing is by order only when the screen shows as
//! many Aniimo as the cache holds, or when ids already learned leave one way to line them up (of the ways that fit,
//! the one using the most known ids, and only when no other uses as many); else the level isn't learned this time. Ids already learned check every pairing: one that disagrees drops the pairing, never overwrites.
//!
//! What's learned stays on this PC (`<data>\aniimo-ids\<uid>.json`), and is read only while the
//! Training Details screen is up: one small file read per new read of that screen. The ids are never sent; once a
//! read teaches or confirms something, each level's team goes to the site as species only (`teams`, for the Team
//! Builder's "Import from game"), while leaderboard sending is on.

use crate::meter::Meter;
use alogs_gamelog::client_cache::{self, ClientCache};
use alogs_reader::icons::Match;
use serde_json::{Value as J, json};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// A portrait whose best match scores under this is an empty slot (17 Dec: 0.09 for an empty slot, 0.88-0.96 for
/// the Aniimo); between this and tile_sure, the slot isn't known and nothing is learned from the read.
pub const EMPTY_BELOW: f64 = 0.3;

/// One Training Details slot as read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Slot {
    Aniimo(String),
    Empty,
    Unsure,
}

pub fn slot_of(r: &Option<Match>) -> Slot {
    if crate::party_icons::tile_sure(r) {
        Slot::Aniimo(r.as_ref().unwrap().0.clone())
    } else if r.as_ref().is_none_or(|r| r.1 < EMPTY_BELOW) {
        Slot::Empty
    } else {
        Slot::Unsure
    }
}

/// What a pairing of the shown Aniimo with the cache's ids came to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Pairing {
    /// One way to line them up: the ids newly learned (id, species) and how many ids already known it confirmed.
    Paired { learned: Vec<(String, String)>, confirmed: usize },
    /// Fewer shown than in the cache and more than one way to line them up.
    Ambiguous,
    /// No way to line them up that fits what's known (or more shown than the cache holds): the cache and the screen
    /// aren't the same team yet, or a portrait was misread.
    Conflict,
}

/// Every order-keeping way to give the `n` shown Aniimo `n` of the `m` ids: the ids' indices, one per shown Aniimo.
fn alignments(n: usize, m: usize) -> Vec<Vec<usize>> {
    fn go(n: usize, m: usize, from: usize, cur: &mut Vec<usize>, out: &mut Vec<Vec<usize>>) {
        if cur.len() == n {
            out.push(cur.clone());
            return;
        }
        let left = n - cur.len();
        for j in from..=m - left {
            cur.push(j);
            go(n, m, j + 1, cur, out);
            cur.pop();
        }
    }
    let mut out = vec![];
    if n <= m {
        go(n, m, 0, &mut vec![], &mut out);
    }
    out
}

/// Pair the Aniimo shown, in slot order, with a level's ids from the cache, by the rule in this module's notes.
pub fn pair(shown: &[String], ids: &[String], known: &BTreeMap<String, String>) -> Pairing {
    if shown.len() > ids.len() {
        return Pairing::Conflict;
    }
    let fits = |a: &Vec<usize>| a.iter().zip(shown).all(|(&j, s)| known.get(&ids[j]).is_none_or(|k| k == s));
    // of the ways that fit, those using the most known ids: a known id whose species shows where it can be is that
    // Aniimo, not one left out while an unknown id of the same species takes its place
    let uses = |a: &Vec<usize>| a.iter().filter(|&&j| known.contains_key(&ids[j])).count();
    let mut fitting: Vec<Vec<usize>> = alignments(shown.len(), ids.len()).into_iter().filter(fits).collect();
    let most = fitting.iter().map(uses).max().unwrap_or(0);
    fitting.retain(|a| uses(a) == most);
    match fitting.as_slice() {
        [] => Pairing::Conflict,
        [a] => {
            let (mut learned, mut confirmed) = (vec![], 0);
            for (&j, s) in a.iter().zip(shown) {
                if known.contains_key(&ids[j]) {
                    confirmed += 1;
                } else {
                    learned.push((ids[j].clone(), s.clone()));
                }
            }
            Pairing::Paired { learned, confirmed }
        }
        _ => Pairing::Ambiguous,
    }
}

/// The Sim level id (the cache's pet_team key) of a trial at a recommended level, from the game's level list
/// (`Icons::sim_levels`: id -> [name, level]); None unless exactly one level fits.
pub fn level_id(sim_levels: &J, trial: &str, level: i64) -> Option<u32> {
    let key = |s: &str| s.to_lowercase().chars().filter(char::is_ascii_alphanumeric).collect::<String>();
    let want = key(trial);
    let mut hits = sim_levels.as_object()?.iter().filter(|(_, v)| {
        v.get(0).and_then(J::as_str).is_some_and(|n| key(n) == want) && v.get(1).and_then(J::as_i64) == Some(level)
    });
    let (id, _) = hits.next()?;
    if hits.next().is_some() {
        return None;
    }
    id.parse().ok()
}

/// The file of one account's learned ids.
pub fn store_path(data: &Path, uid: &str) -> PathBuf {
    data.join("aniimo-ids").join(format!("{uid}.json"))
}

/// The ids learned so far: id -> species ({} when there's no file or it can't be read).
pub fn load(path: &Path) -> BTreeMap<String, String> {
    let Ok(text) = std::fs::read_to_string(path) else { return BTreeMap::new() };
    let Ok(v) = serde_json::from_str::<J>(&text) else { return BTreeMap::new() };
    v.get("ids").and_then(J::as_object).map_or_else(BTreeMap::new, |m| {
        m.iter().filter_map(|(k, v)| Some((k.clone(), v.as_str()?.to_string()))).collect()
    })
}

/// Write the learned ids (through a temporary file, so a crash never leaves half a file).
pub fn save(path: &Path, ids: &BTreeMap<String, String>) -> std::io::Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, serde_json::to_string_pretty(&json!({ "version": 1, "ids": ids }))?)?;
    std::fs::rename(&tmp, path)
}

/// One Training Details read against the cache: pair, and add what's newly learned to the store. Returns the pairing
/// (None when the screen's slots can't be used or the cache has no team for the level).
pub fn learn(cache: &ClientCache, level: u32, slots: &[Slot], store: &Path) -> Option<Pairing> {
    if slots.contains(&Slot::Unsure) {
        return None;
    }
    let shown: Vec<String> = slots.iter().filter_map(|s| if let Slot::Aniimo(n) = s { Some(n.clone()) } else { None }).collect();
    let ids = cache.sim_teams.get(&level)?;
    if shown.is_empty() || ids.is_empty() {
        return None;
    }
    let mut known = load(store);
    let p = pair(&shown, ids, &known);
    if let Pairing::Paired { learned, .. } = &p
        && !learned.is_empty()
    {
        known.extend(learned.iter().cloned());
        if let Err(e) = save(store, &known) {
            log::info!(target: "meter", "Aniimo ids: not saved ({e})");
        }
    }
    Some(p)
}

/// Each Sim level's team as species in slot order (None for an id not learned yet), for the levels with at least one
/// learned id: what the site's Team Builder imports. The game's ids stay here.
pub fn teams(cache: &ClientCache, known: &BTreeMap<String, String>) -> BTreeMap<u32, Vec<Option<String>>> {
    cache
        .sim_teams
        .iter()
        .map(|(level, ids)| (*level, ids.iter().map(|id| known.get(id).cloned()).collect::<Vec<_>>()))
        .filter(|(_, team)| team.iter().any(Option::is_some))
        .collect()
}

/// The teams as the site takes them: [{ levelId, trial, level, aniimo: [species | null] }], the trial's name and
/// recommended level from the game's level list (`Icons::sim_levels`) when it has the level.
pub fn teams_payload(teams: &BTreeMap<u32, Vec<Option<String>>>, sim_levels: &J) -> alogs_pyval::Value {
    use alogs_pyval::{Value, dict};
    Value::List(
        teams
            .iter()
            .map(|(level, team)| {
                let named = sim_levels.get(level.to_string());
                let trial = named.and_then(|v| v.get(0)).and_then(J::as_str).map_or(Value::None, |s| Value::Str(s.into()));
                let rec = named.and_then(|v| v.get(1)).and_then(J::as_i64).map_or(Value::None, Value::Int);
                let aniimo = team.iter().map(|s| s.clone().map_or(Value::None, Value::Str)).collect();
                dict([("levelId", Value::Int(*level as i64)), ("trial", trial), ("level", rec), ("aniimo", Value::List(aniimo))])
            })
            .collect(),
    )
}

impl Meter {
    /// Learn from a Training Details read: `slots` = this read's five portraits, `trial` and `level` the screen's.
    /// Tried once per different read (the same screen read again does nothing).
    pub fn learn_aniimo_ids(&mut self, trial: &str, level: i64, slots: Vec<Slot>) {
        let (Some(uid), Some(ic)) = (self.uid.clone(), self.icons.as_ref()) else { return };
        let Some(level_id) = level_id(&ic.sim_levels, trial, level) else { return };
        let key = (level_id, slots.clone());
        if self.sim.ids_tried.as_ref() == Some(&key) {
            return;
        }
        self.sim.ids_tried = Some(key);
        let Some(file) = client_cache::cache_file(&uid) else { return };
        let cache = match client_cache::read_file(&file) {
            Ok(c) => c,
            Err(e) => {
                log::info!(target: "meter", "Aniimo ids: the game's cache not read ({e})");
                return;
            }
        };
        let shown = slots.iter().filter(|s| matches!(s, Slot::Aniimo(_))).count();
        let held = cache.sim_teams.get(&level_id).map_or(0, Vec::len);
        let store = store_path(&self.env.data, &uid);
        let said = match learn(&cache, level_id, &slots, &store) {
            None => return,
            Some(Pairing::Paired { learned, confirmed }) => {
                // the teams as species go to the site's Team Builder when they changed since the last time
                let all = teams(&cache, &load(&store));
                let key = format!("{uid}\u{1f}{all:?}");
                if self.sim.teams_sent.as_deref() != Some(key.as_str())
                    && let Some(s) = &self.submitter
                {
                    s.sim_teams(&uid, teams_payload(&all, &ic.sim_levels));
                    self.sim.teams_sent = Some(key);
                }
                format!("{} learned, {confirmed} confirmed", learned.len())
            }
            Some(Pairing::Ambiguous) => "more than one way to pair them: not learned".into(),
            Some(Pairing::Conflict) => "they don't fit what's known: not learned".into(),
        };
        log::info!(target: "meter", "Aniimo ids: Sim level {level_id} ({trial} Lv. {level}): {shown} shown, {held} in the game's cache: {said}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(v: &[&str]) -> Vec<String> {
        v.iter().map(|x| x.to_string()).collect()
    }

    fn known(v: &[(&str, &str)]) -> BTreeMap<String, String> {
        v.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect()
    }

    /// The site gets species per level (never the ids): an unlearned id is null, a level with none learned is left out.
    #[test]
    fn teams_go_as_species_per_level() {
        let cache = ClientCache {
            version: None,
            sim_teams: [(26, s(&["a", "b", "x"])), (23, s(&["y", "z"]))].into_iter().collect(),
            new_pets: vec![],
        };
        let all = teams(&cache, &known(&[("a", "Turbo"), ("b", "Wavwal")]));
        assert_eq!(all.len(), 1);
        assert_eq!(all[&26], vec![Some("Turbo".to_string()), Some("Wavwal".to_string()), None]);
        let levels = json!({ "26": ["Training of Water", 40] });
        let sent = teams_payload(&all, &levels).json_dumps();
        assert!(sent.contains("\"levelId\": 26") || sent.contains("\"levelId\":26"), "{sent}");
        assert!(sent.contains("Training of Water") && sent.contains("Turbo") && sent.contains("null"), "{sent}");
        assert!(!sent.contains("\"a\"") && !sent.contains("\"x\""), "no ids: {sent}");
    }

    #[test]
    fn as_many_shown_as_held_pairs_in_order() {
        let p = pair(&s(&["Frostwingel", "Sugartini", "Wavwal", "Somniwing", "Turbo"]), &s(&["a", "b", "c", "d", "e"]), &BTreeMap::new());
        assert_eq!(p, Pairing::Paired { learned: vec![("a".into(), "Frostwingel".into()), ("b".into(), "Sugartini".into()), ("c".into(), "Wavwal".into()), ("d".into(), "Somniwing".into()), ("e".into(), "Turbo".into())], confirmed: 0 });
    }

    /// 17 Dec 2026: level 23's 5 ids, 4 shown; the four known ids leave one way, the third id left out.
    #[test]
    fn known_ids_fix_the_alignment_when_one_is_left_out() {
        let k = known(&[("a", "Frostwingel"), ("b", "Sugartini"), ("e", "Somniwing"), ("d", "Turbo")]);
        let p = pair(&s(&["Frostwingel", "Sugartini", "Turbo", "Somniwing"]), &s(&["a", "b", "x", "d", "e"]), &k);
        assert_eq!(p, Pairing::Paired { learned: vec![], confirmed: 4 });
    }

    #[test]
    fn fewer_shown_without_known_ids_is_ambiguous() {
        assert_eq!(pair(&s(&["Turbo", "Somniwing"]), &s(&["a", "b", "c"]), &BTreeMap::new()), Pairing::Ambiguous);
        // one known id pins it: Turbo is a, so Somniwing is b or c: still two ways
        assert_eq!(pair(&s(&["Turbo", "Somniwing"]), &s(&["a", "b", "c"]), &known(&[("a", "Turbo")])), Pairing::Ambiguous);
        // c known as something else: Somniwing is b
        assert_eq!(pair(&s(&["Turbo", "Somniwing"]), &s(&["a", "b", "c"]), &known(&[("a", "Turbo"), ("c", "Wavwal")])),
            Pairing::Paired { learned: vec![("b".into(), "Somniwing".into())], confirmed: 1 });
    }

    #[test]
    fn a_disagreeing_known_id_drops_the_pairing() {
        assert_eq!(pair(&s(&["Turbo", "Somniwing"]), &s(&["a", "b"]), &known(&[("a", "Somniwing")])), Pairing::Conflict);
        assert_eq!(pair(&s(&["Turbo", "Somniwing", "Wavwal"]), &s(&["a", "b"]), &BTreeMap::new()), Pairing::Conflict);
    }

    #[test]
    fn slots_empty_unsure_or_named() {
        let m = |s: f64, margin: f64| Some(("Turbo".to_string(), s, margin, "1026204".to_string()));
        assert_eq!(slot_of(&m(0.95, 0.3)), Slot::Aniimo("Turbo".into()));
        assert_eq!(slot_of(&m(0.09, 0.02)), Slot::Empty);
        assert_eq!(slot_of(&None), Slot::Empty);
        assert_eq!(slot_of(&m(0.5, 0.05)), Slot::Unsure);
    }

    #[test]
    fn level_id_by_trial_and_level() {
        let levels = json!({ "16": ["Lightning Training", 50], "23": ["Lightning Training", 65], "26": ["Lightning Training", 73], "1": ["Grass Training", 50] });
        assert_eq!(level_id(&levels, "Lightning Training", 73), Some(26));
        assert_eq!(level_id(&levels, "lightning  training", 65), Some(23));
        assert_eq!(level_id(&levels, "Lightning Training", 60), None);
        let twice = json!({ "2": ["Fire Training", 50], "3": ["Fire Training", 50] });
        assert_eq!(level_id(&twice, "Fire Training", 50), None);
    }

    #[test]
    fn learns_into_the_store_and_checks_against_it() {
        let dir = std::env::temp_dir().join(format!("alogs-aniimo-ids-{}", std::process::id()));
        let store = store_path(&dir, "100200300");
        let _ = std::fs::remove_file(&store);
        let mut cache = ClientCache::default();
        cache.sim_teams.insert(26, s(&["a", "b", "c"]));
        cache.sim_teams.insert(23, s(&["a", "x", "b"]));
        let named = |v: &[&str]| v.iter().map(|n| if n.is_empty() { Slot::Empty } else { Slot::Aniimo(n.to_string()) }).collect::<Vec<_>>();
        // an unsure slot: nothing
        assert_eq!(learn(&cache, 26, &[Slot::Aniimo("Turbo".into()), Slot::Unsure], &store), None);
        assert!(!store.exists());
        let p = learn(&cache, 26, &named(&["Turbo", "Wavwal", "Somniwing", "", ""]), &store).unwrap();
        assert!(matches!(p, Pairing::Paired { ref learned, confirmed: 0 } if learned.len() == 3));
        assert_eq!(load(&store), known(&[("a", "Turbo"), ("b", "Wavwal"), ("c", "Somniwing")]));
        // level 23 shows two of them, its middle id left out: confirmed, nothing new
        assert_eq!(learn(&cache, 23, &named(&["Turbo", "Wavwal", ""]), &store), Some(Pairing::Paired { learned: vec![], confirmed: 2 }));
        // a misread portrait disagrees: dropped, the store unchanged
        assert_eq!(learn(&cache, 26, &named(&["Turbo", "Turbo", "Somniwing"]), &store), Some(Pairing::Conflict));
        assert_eq!(load(&store).len(), 3);
        // no team for the level: nothing
        assert_eq!(learn(&cache, 7, &named(&["Turbo"]), &store), None);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
