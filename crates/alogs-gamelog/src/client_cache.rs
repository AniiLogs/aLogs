//! The game's per-account client cache, `LocalLow\Aniimo\Aniimo\client_cache\<uid>_client_info_bin.zst`: zstd around
//! MessagePack `{records: {1..40: {...}}, version}` (build 4175311, 15-16 Dec 2026). Read only, and only the parts
//! about the player's own Aniimo: other records hold chat read marks and invites with other players' UIDs, which aLogs
//! never reads.
//!
//! - Record 4 `pet_team`: the Holo-Battle Sim team per `roguelike_data.levelId` (ClientPlayerRogueComponent), as Aniimo
//!   instance ids in slot order. No species, levels or stats anywhere on disk: the Sim team screen's portraits are the
//!   only source for the species (the "Aniimo ID learning" plan). The level id is the key of the game's
//!   `rogue_difficulty_data` (26 = Lightning Training, recommended Lv. 73); its "Training Details" screen shows the
//!   team as 5 portraits in this order (16 Dec 2026: 21 levels had 5 ids, 2 had 4). The game may rewrite the file with
//!   a new `version` and the same teams, so a changed level is told by comparing teams, not by the file changing.
//! - Record 10 `PET_NEW_RED_DOT`: instance ids of newly got Aniimo not opened yet.
//!
//! Instance ids are MongoDB ObjectIds (12 bytes, the first 4 the creation time in Unix seconds) that the game writes
//! as 16 characters of base64. aLogs keeps them as the game writes them (case matters).

use rmpv::Value;
use std::collections::BTreeMap;
use std::io::Read;
use std::path::{Path, PathBuf};

/// The folder the game keeps the cache in: `%USERPROFILE%\AppData\LocalLow\Aniimo\Aniimo\client_cache`.
pub fn cache_dir() -> Option<PathBuf> {
    let home = std::env::var_os("USERPROFILE")?;
    Some(PathBuf::from(home).join(r"AppData\LocalLow\Aniimo\Aniimo\client_cache"))
}

/// The cache file of one account.
pub fn cache_file(uid: &str) -> Option<PathBuf> {
    Some(cache_dir()?.join(format!("{uid}_client_info_bin.zst")))
}

/// What aLogs takes from the cache: the player's own Sim teams and new-Aniimo ids. Nothing else is kept.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ClientCache {
    pub version: Option<i64>,
    /// Sim level id -> Aniimo instance ids in slot order, as the game writes them.
    pub sim_teams: BTreeMap<u32, Vec<String>>,
    /// Instance ids of new Aniimo the player has not opened yet (record 10).
    pub new_pets: Vec<String>,
}

#[derive(Debug)]
pub enum CacheError {
    Io(std::io::Error),
    Zstd(String),
    MsgPack(String),
    Shape(&'static str),
}

impl std::fmt::Display for CacheError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CacheError::Io(e) => write!(f, "client cache: {e}"),
            CacheError::Zstd(e) => write!(f, "client cache zstd: {e}"),
            CacheError::MsgPack(e) => write!(f, "client cache MessagePack: {e}"),
            CacheError::Shape(e) => write!(f, "client cache shape: {e}"),
        }
    }
}

impl std::error::Error for CacheError {}

/// Read and decode an account's cache file. The game rewrites it whole, so a read that races a write can fail: retry
/// on the next change.
pub fn read_file(path: &Path) -> Result<ClientCache, CacheError> {
    let bytes = std::fs::read(path).map_err(CacheError::Io)?;
    parse(&bytes)
}

/// Decode the zstd-compressed bytes of a cache file.
pub fn parse(zst: &[u8]) -> Result<ClientCache, CacheError> {
    let mut dec = ruzstd::decoding::StreamingDecoder::new(zst).map_err(|e| CacheError::Zstd(e.to_string()))?;
    let mut raw = Vec::new();
    dec.read_to_end(&mut raw).map_err(|e| CacheError::Zstd(e.to_string()))?;
    parse_msgpack(&raw)
}

/// Decode the MessagePack inside a cache file.
pub fn parse_msgpack(raw: &[u8]) -> Result<ClientCache, CacheError> {
    let root = rmpv::decode::read_value(&mut &raw[..]).map_err(|e| CacheError::MsgPack(e.to_string()))?;
    let root = root.as_map().ok_or(CacheError::Shape("root is not a map"))?;
    let mut out = ClientCache { version: get(root, "version").and_then(Value::as_i64), ..Default::default() };
    let records = get(root, "records").and_then(Value::as_map).ok_or(CacheError::Shape("no records map"))?;
    for (k, rec) in records {
        let Some(rec) = rec.as_map() else { continue };
        match key_int(k) {
            Some(4) => {
                if let Some(teams) = get(rec, "pet_team").and_then(Value::as_map) {
                    for (level, ids) in teams {
                        let Some(level) = key_int(level).and_then(|l| u32::try_from(l).ok()) else { continue };
                        out.sim_teams.insert(level, id_list(ids));
                    }
                }
            }
            Some(10) => {
                // keys are the record's fields; any ObjectId-looking key or value is a new Aniimo
                for (k, v) in rec {
                    for s in [k.as_str(), v.as_str()].into_iter().flatten() {
                        if is_pet_id(s) {
                            out.new_pets.push(s.to_string());
                        }
                    }
                    if let Some(arr) = v.as_array() {
                        out.new_pets.extend(arr.iter().filter_map(Value::as_str).filter(|s| is_pet_id(s)).map(str::to_string));
                    }
                }
            }
            _ => {}
        }
    }
    out.new_pets.sort();
    out.new_pets.dedup();
    Ok(out)
}

/// A map key the game wrote as an integer or as a decimal string.
fn key_int(v: &Value) -> Option<i64> {
    v.as_i64().or_else(|| v.as_str().and_then(|s| s.parse().ok()))
}

fn get<'a>(map: &'a [(Value, Value)], key: &str) -> Option<&'a Value> {
    map.iter().find(|(k, _)| k.as_str() == Some(key)).map(|(_, v)| v)
}

/// A team as the game stores it: an array of ids, or a map slot -> id (in slot order); empty slots dropped.
fn id_list(v: &Value) -> Vec<String> {
    let mut slots: Vec<(i64, &str)> = match v {
        Value::Array(a) => a.iter().enumerate().filter_map(|(i, x)| Some((i as i64, x.as_str()?))).collect(),
        Value::Map(m) => m.iter().filter_map(|(k, x)| Some((key_int(k)?, x.as_str()?))).collect(),
        _ => Vec::new(),
    };
    slots.sort_by_key(|(i, _)| *i);
    slots.into_iter().filter(|(_, s)| is_pet_id(s)).map(|(_, s)| s.to_string()).collect()
}

fn b64(c: u8) -> Option<u32> {
    Some(match c {
        b'A'..=b'Z' => c - b'A',
        b'a'..=b'z' => c - b'a' + 26,
        b'0'..=b'9' => c - b'0' + 52,
        b'-' | b'+' => 62,
        b'_' | b'/' => 63,
        _ => return None,
    } as u32)
}

/// An Aniimo instance id as the game writes it: 16 base64 characters (12 bytes).
pub fn is_pet_id(s: &str) -> bool {
    s.len() == 16 && s.bytes().all(|c| b64(c).is_some())
}

/// The 12 bytes of an instance id (its MongoDB ObjectId).
pub fn pet_id_bytes(id: &str) -> Option<[u8; 12]> {
    if !is_pet_id(id) {
        return None;
    }
    let mut out = [0u8; 12];
    for (i, quad) in id.as_bytes().chunks(4).enumerate() {
        let n = quad.iter().try_fold(0u32, |acc, &c| Some(acc << 6 | b64(c)?))?;
        out[i * 3..i * 3 + 3].copy_from_slice(&n.to_be_bytes()[1..]);
    }
    Some(out)
}

/// The id as the 24 hex digits MongoDB prints.
pub fn pet_id_hex(id: &str) -> Option<String> {
    Some(pet_id_bytes(id)?.iter().map(|b| format!("{b:02x}")).collect())
}

/// When an instance id was made (Unix seconds): the ObjectId's first 4 bytes.
pub fn pet_id_time(id: &str) -> Option<u32> {
    let b = pet_id_bytes(id)?;
    Some(u32::from_be_bytes([b[0], b[1], b[2], b[3]]))
}

/// The Sim levels whose team differs between two reads (a level added, removed or changed): the level just set.
pub fn changed_levels(old: &ClientCache, new: &ClientCache) -> Vec<u32> {
    let mut levels: Vec<u32> = old.sim_teams.keys().chain(new.sim_teams.keys()).copied().collect();
    levels.sort();
    levels.dedup();
    levels.retain(|l| old.sim_teams.get(l) != new.sim_teams.get(l));
    levels
}

/// Ids in `new.new_pets` that were not in `old.new_pets`: Aniimo got since the last read.
pub fn added_new_pets(old: &ClientCache, new: &ClientCache) -> Vec<String> {
    new.new_pets.iter().filter(|id| !old.new_pets.contains(id)).cloned().collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use rmpv::Value as V;

    fn s(x: &str) -> V {
        V::from(x)
    }

    // made-up ids: base64 of 0x675a1b2c then 8 bytes
    const A: &str = "Z1obLAAAAAAAAAAB";
    const B: &str = "Z1obLAAAAAAAAAAC";
    const C: &str = "Z1obLAAAAAAAAA-_";

    fn cache(teams: Vec<(V, V)>, red: Vec<(V, V)>) -> Vec<u8> {
        let root = V::Map(vec![
            (s("version"), V::from(4383)),
            (
                s("records"),
                V::Map(vec![
                    (V::from(4), V::Map(vec![(s("pet_team"), V::Map(teams))])),
                    (V::from(10), V::Map(red)),
                    // a record aLogs must ignore (other players' UIDs live in records like this)
                    (V::from(20), V::Map(vec![(s("123456789"), V::from(1))])),
                ]),
            ),
        ]);
        let mut raw = Vec::new();
        rmpv::encode::write_value(&mut raw, &root).unwrap();
        raw
    }

    #[test]
    fn reads_sim_teams_in_slot_order() {
        let raw = cache(
            vec![
                (V::from(3), V::Array(vec![s(A), s(B), s(C)])),
                (s("12"), V::Map(vec![(V::from(2), s(C)), (V::from(1), s(A)), (V::from(3), s(""))])),
            ],
            vec![(s(B), V::Boolean(true))],
        );
        let c = parse_msgpack(&raw).unwrap();
        assert_eq!(c.version, Some(4383));
        assert_eq!(c.sim_teams[&3], vec![A, B, C]);
        assert_eq!(c.sim_teams[&12], vec![A, C]);
        assert_eq!(c.new_pets, vec![B]);
    }

    #[test]
    fn changed_level_is_the_one_just_set() {
        let a = parse_msgpack(&cache(vec![(V::from(3), V::Array(vec![s(A), s(B)]))], vec![])).unwrap();
        let b = parse_msgpack(&cache(vec![(V::from(3), V::Array(vec![s(B), s(A)])), (V::from(5), V::Array(vec![s(C)]))], vec![(s(C), V::from(1))])).unwrap();
        assert_eq!(changed_levels(&a, &b), vec![3, 5]);
        assert_eq!(changed_levels(&b, &b), Vec::<u32>::new());
        assert_eq!(added_new_pets(&a, &b), vec![C]);
    }

    #[test]
    fn pet_id_time_is_the_first_four_bytes() {
        assert_eq!(pet_id_time(A), Some(0x675a1b2c));
        assert_eq!(pet_id_hex(A).as_deref(), Some("675a1b2c0000000000000001"));
        assert_eq!(pet_id_hex(C).as_deref(), Some("675a1b2c0000000000000fbf"));
        assert_eq!(pet_id_time("nope"), None);
        assert!(!is_pet_id("Z1obLAAAAAAAAAA!"));
    }

    #[test]
    fn bad_input_is_an_error_not_a_panic() {
        assert!(parse(b"not zstd").is_err());
        assert!(parse_msgpack(&[0xc1]).is_err());
    }

    /// The real cache of the account last seen in Player.log: prints the shape of the Sim teams (counts and id times
    /// only, no ids). `cargo test -p alogs-gamelog client_cache::tests::real_cache -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn real_cache() {
        let dir = cache_dir().unwrap();
        let file = std::fs::read_dir(&dir).unwrap().filter_map(Result::ok).map(|e| e.path())
            .filter(|p| p.to_string_lossy().ends_with("_client_info_bin.zst"))
            .max_by_key(|p| p.metadata().and_then(|m| m.modified()).ok()).expect("no cache file");
        let c = read_file(&file).unwrap();
        println!("version {:?}, {} Sim levels, {} new Aniimo ids", c.version, c.sim_teams.len(), c.new_pets.len());
        for (level, ids) in &c.sim_teams {
            println!("level {level}: {} ids", ids.len());
        }
        let mut all: Vec<&String> = c.sim_teams.values().flatten().collect();
        all.sort();
        all.dedup();
        println!("{} distinct ids across all levels", all.len());
        let times: Vec<u32> = all.iter().filter_map(|id| pet_id_time(id)).collect();
        println!("id times: {} decoded, {:?}..{:?}", times.len(), times.iter().min(), times.iter().max());
    }
}
