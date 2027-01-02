//! The page My Collections (ui/my-aniimo.js): what the meter read from the game for the Team Builder and the player's own
//! checklist, and what is still missing. The meter writes one file per character and part (`PARTS`); this only reads
//! them, tolerant of what isn't there yet or isn't known here, and deletes them when the player asks. Everything is about
//! the character being played, or with the game closed the one played last (docs/accounts.md), never "the" sign-in.

use alogs_gamelog::client_cache;
use alogs_protocol::accounts::{Accounts, Standing};
use serde_json::{json, Map, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use tauri::{AppHandle, Manager};

/// The meter's folders, each with `<uid>.json`: what "Forget what was read" deletes.
const PARTS: [&str; 3] = ["battle-parties", "aniimo-builds", "aniilogs"];
/// The Sparkling types of each form (alogs-meter: sparkling_types.rs), and the request to go through the Aniilogs for them.
const TYPES: &str = "sparkling-types";
const WALK: &str = "aniilog_walk.json";
/// The pages of the Journey Journal that were found, its three parts, and the request to go through it for them.
const JOURNAL: &str = "journal";
const JOURNAL_PARTS: [&str; 3] = ["writings", "landscapes", "curio"];
const JOURNAL_WALK: &str = "journal_walk.json";
/// The game's other lists with their parts, what was found in them, and the request to go through one of them (alogs-meter: lists.rs).
const LISTS: &str = "lists";
const LIST_PARTS: [(&str, &[&str]); 5] = [("home", &["resources", "building", "mutants", "furniture"]), ("badges", &["twining", "victory", "discovery", "splendor", "keepsakes"]),
    ("profile", &["avatars", "frames", "titles", "cards"]), ("case", &["s1", "s2"]), ("wardrobe", &["clothing", "accessories", "hair", "effects"])];
const LIST_WALK: &str = "list_walk.json";
/// The request to go through the Battle Parties, and how that stands (alogs-meter: party_tour.rs).
const TOUR: &str = "party_walk.json";
const TOUR_STATE: &str = "party_walk_state.json";
/// The request to go through all of them one after the other, and how that stands (alogs-meter: all_walks.rs).
const ALL: &str = "all_walks.json";
const ALL_STATE: &str = "all_walks_state.json";
/// A request nobody took up after so long: the meter lets go of it after three minutes itself (COME_S).
const ASKED_S: f64 = 200.0;
/// How long a walk can take at most, with some time to spare (alogs-meter: party_walk.rs, aniilog_walk.rs).
const LONGEST_S: f64 = 900.0;
/// The page's switches, at the top of settings.json; they are on until the player says otherwise.
const SWITCHES: [&str; 4] = ["team_import", "aniilog_ticks", "journal_ticks", "list_ticks"];
/// Its lists in the meter's queue (submit.rs), in the order of the first two folders.
const QUEUED: [&str; 2] = ["parties__", "aniimo__"];
const SLOTS: usize = 4;

fn file_of(data: &Path, part: &str, uid: &str) -> PathBuf {
    data.join(part).join(format!("{uid}.json"))
}

fn on(settings: &Value, switch: &str) -> bool {
    settings[switch].as_bool().unwrap_or(true)
}

/// Whose page it is.
fn whose(playing: Option<String>, accounts: &Accounts) -> Option<String> {
    playing.or_else(|| accounts.last.clone()).filter(|u| digits(u))
}

fn digits(uid: &str) -> bool {
    !uid.is_empty() && uid.len() <= 24 && uid.bytes().all(|b| b.is_ascii_digit())
}

/// Why nothing is sent for this character, whatever the switches say; the same questions, in the same order, as the
/// meter's own (submit.rs `takes_teams`).
fn block(settings: &Value, accounts: &Accounts, uid: Option<&str>, dev_mode: bool) -> Option<&'static str> {
    let Some(uid) = uid else { return Some("nobody") };
    if dev_mode {
        return Some("dev");
    }
    if accounts.standing(uid) != Standing::SignedIn {
        return Some("account");
    }
    let board = &settings["leaderboard"];
    if !board["submit"].as_bool().unwrap_or(false) {
        return Some("sending");
    }
    (!board["link_character"].as_bool().unwrap_or(true)).then_some("link")
}

/// Are this character's lists sent, and so to be fetched too?
pub fn sends(data: &Path, settings: &Value, uid: &str) -> bool {
    on(settings, SWITCHES[0]) && block(settings, &Accounts::load(data), Some(uid), crate::plugin_host::dev_mode()).is_none()
}

fn list(v: &Value) -> impl Iterator<Item = &Value> {
    v.as_array().into_iter().flatten()
}

/// The parties as they are sent: in the list's order, those with an Aniimo that is known; and which of the four have a
/// build. One stands at a place only when it is that Aniimo's and has the CP that place has: a player can have several of a
/// kind, so without the place's CP none does (the same rule as the site's import). The list is read in pieces when it was
/// scrolled too fast: what may lie between two of them isn't known, and the page says so there (`gap`).
fn parties(file: &Value, builds: &[Value]) -> Vec<Value> {
    let read = |name: &str, cp: Option<i64>| cp.is_some() && builds.iter().any(|b| b["aniimo"] == name && b["cp"].as_i64() == cp && b["stats_known"] == true && b["skills_known"] == true);
    let mut out: Vec<Value> = vec![];
    for run in list(&file["runs"]) {
        let mut gap = !out.is_empty();
        for p in list(run) {
            let places: Vec<Value> = (0..SLOTS)
                .map(|i| match p["aniimo"][i].as_str() {
                    Some("") => json!({ "empty": true }),
                    Some(n) => json!({ "name": n, "read": read(n, p["cp"][i].as_i64()) }),
                    None => json!({}),
                })
                .collect();
            let known = places.iter().any(|x| x["name"].is_string());
            if known {
                let mut one = json!({ "name": p["name"].as_str().unwrap_or(""), "places": places });
                if std::mem::take(&mut gap) {
                    one["gap"] = json!(true);
                }
                out.push(one);
            }
        }
    }
    out
}

/// Is nothing left to read of its second tab? The same rule as the site's import and the meter's (`Skills::told`): both skills;
/// the held item, or that it has none; and of a Core skill that can be enhanced (it's in the kit twice then) whether it is.
fn second_tab_known(b: &Value, kit: &Value) -> bool {
    let core = list(&b["skills"]).any(|s| list(kit).filter(|k| k[0] == *s && k[1] == "core").count() > 1);
    b["skills"][0].is_string() && b["skills"][1].is_string() && b.get("item").is_some() && (!core || b["core_up"].is_boolean())
}

/// The builds, the newest first. Skills and held items are the names of the game's pictures of them.
fn builds(file: &Value, icons: &Value) -> Vec<Value> {
    let mut all: Vec<Value> = list(&file["aniimo"])
        .filter(|b| b["aniimo"].as_str().is_some_and(|n| !n.is_empty()))
        .map(|b| {
            let mut out = Map::new();
            for key in ["aniimo", "at", "party", "level", "cp", "gender", "star", "personality", "potential", "stats"] {
                if let Some(v) = b.get(key).filter(|v| !v.is_null()) {
                    out.insert(key.into(), v.clone());
                }
            }
            // (what wasn't clear is left out by the meter: open that tab once more. The site's import calls the same Aniimo not read)
            out.insert("stats_known".into(), json!(["star", "personality", "potential", "perfect"].iter().all(|k| !b[k].is_null())));
            out.insert("skills_known".into(), json!(second_tab_known(b, &icons["kits"][b["aniimo"].as_str().unwrap_or("")])));
            if let Some(skills) = b["skills"].as_array() {
                let kit = &icons["kits"][b["aniimo"].as_str().unwrap_or("")];
                let core = |s: &Value| list(kit).any(|k| k[0] == *s && k[1] == "core");
                let one = |s: &Value| json!({ "picture": s, "enhanced": b["core_up"] == true && core(s) });
                out.insert("skills".into(), skills.iter().map(one).collect());
                out.insert("ultimate".into(), json!({ "picture": b["ultimate"] }));
                // (not there: not told; null: the place was seen empty)
                let item = b.get("item").map(|i| if i.is_null() { json!({ "none": true }) } else { json!({ "picture": i["icon"], "quality": i["quality"], "level": i["level"] }) });
                out.insert("item".into(), item.unwrap_or_else(|| json!({})));
            }
            Value::Object(out)
        })
        .collect();
    all.sort_by_key(|b| std::cmp::Reverse(b["at"].as_i64().unwrap_or(0)));
    all
}

/// The player's Sim teams in the game's own file, and the Aniimo in them the meter has no name for yet (aniimo_ids.rs
/// learns them from Training Details). None: there is a file and it can't be read.
fn sim(cache: Option<&Path>, learned: &Value, icons: &Value) -> Option<Value> {
    let teams = match cache.filter(|p| p.exists()) {
        Some(p) => client_cache::read_file(p).ok()?.sim_teams,
        None => BTreeMap::new(),
    };
    Some(sim_of(&teams, learned, icons))
}

fn sim_of(teams: &BTreeMap<u32, Vec<String>>, learned: &Value, icons: &Value) -> Value {
    let unnamed = |ids: &[String]| ids.iter().filter(|id| learned["ids"].get(id.as_str()).is_none()).cloned().collect::<BTreeSet<_>>();
    let all: BTreeSet<String> = teams.values().flat_map(|ids| unnamed(ids)).collect();
    let levels: Vec<Value> = teams
        .iter()
        .filter_map(|(level, ids)| {
            let n = unnamed(ids).len();
            let named = &icons["sim_levels"][level.to_string()];
            (n > 0 && named[0].is_string()).then(|| json!({ "name": named[0], "level": named[1], "unnamed": n }))
        })
        .collect();
    json!({ "teams": teams.values().filter(|t| !t.is_empty()).count(), "unnamed": all.len(), "levels": levels })
}

/// The meter's own picture of an Aniimo's head: "Name · Form" by its form, a name alone (or a form there is no picture
/// of) by the usual one.
fn head(icons: &Value, name: &str) -> Option<String> {
    let (species, form) = name.split_once(" · ").map_or((name, "Basic"), |(s, f)| (s, f));
    let plain = |f: &str| f.strip_suffix(" Form").unwrap_or(f).to_lowercase();
    let mut keys: Vec<&String> = icons["heads"].as_object()?.iter().filter(|(_, n)| n.as_str() == Some(species)).map(|(k, _)| k).collect();
    keys.sort_by_key(|k| (k.len(), k.as_str()));
    let with = |form: &str| keys.iter().find(|k| icons["head_forms"][k.as_str()].as_str().is_some_and(|f| plain(f) == plain(form)));
    with(form).or_else(|| with("Basic")).or_else(|| keys.first()).map(|k| k.to_string())
}

/// How a walk through the game's pages stands. That comes from the meter (`said`); until it has seen a request, or when none is
/// there any more, the request itself says it.
fn walk_of(data: &Path, request: &str, said: &Value) -> Value {
    walk_asked(crate::read_json(&data.join(request))["request"].as_f64(), said)
}

fn walk_asked(asked: Option<f64>, said: &Value) -> Value {
    let on = said["state"] == "waiting" || said["state"] == "running";
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0.0, |d| d.as_secs_f64());
    match asked {
        Some(at) if said["at"].as_f64().is_none_or(|t| t < at.floor()) => {
            if now - at < ASKED_S { json!({ "state": "waiting" }) } else { json!({ "state": "stopped", "why": "not_there" }) }
        }
        None if on => Value::Null,
        // (the meter ended without a word: a walk never takes so long)
        _ if on && said["at"].as_f64().is_some_and(|t| now - t > LONGEST_S) => json!({ "state": "stopped" }),
        _ => said.clone(),
    }
}

/// The walk through this character's Battle Parties (TOUR), or through everything (ALL).
fn told(data: &Path, request: &str, state: &str, uid: &str) -> Value {
    let said = crate::read_json(&data.join(state));
    let own = said["uid"] == uid;
    walk_of(data, request, if own { &said } else { &Value::Null })
}

/// The Sparkling types as the page shows them.
fn types(data: &Path, uid: &str) -> Value {
    let f = crate::read_json(&file_of(data, TYPES, uid));
    let forms = f["forms"].as_object();
    let own = |v: &Value| list(v).count();
    let walk = walk_of(data, WALK, &f["walk"]);
    json!({ "forms": forms.map_or(0, |f| f.len()), "types": forms.into_iter().flatten().map(|(_, v)| own(v)).sum::<usize>(), "ticks": f["ticks"],
        "waits": own(&f["waiting"]) > 0, "at": f["at"], "walk": walk })
}

/// The Journey Journal as the page shows it: of each part that was read how many pages were found, of how many, and how many
/// weren't clear; never which ones.
fn journal(data: &Path, uid: &str) -> Value {
    let f = crate::read_json(&file_of(data, JOURNAL, uid));
    let part = |name: &str| {
        let p = &f["parts"][name];
        p["have"].as_u64().map(|have| (name.to_string(), json!({ "have": have, "of": p["of"].as_u64(), "unsure": p["unsure"].as_u64().unwrap_or(0) })))
    };
    let parts: Map<String, Value> = JOURNAL_PARTS.into_iter().filter_map(part).collect();
    json!({ "parts": parts, "ticks": f["ticks"], "waits": list(&f["waiting"]).next().is_some(), "at": f["at"], "walk": walk_of(data, JOURNAL_WALK, &f["walk"]) })
}

/// The other lists as the page shows them, each like the Journal.
fn lists(data: &Path, uid: &str) -> Value {
    let f = crate::read_json(&file_of(data, LISTS, uid));
    let asked = crate::read_json(&data.join(LIST_WALK));
    let given: BTreeSet<&str> = list(&f["given"]).filter_map(Value::as_str).collect();
    let one = |(name, parts): (&str, &[&str])| {
        let of = &f["lists"][name];
        let read: Map<String, Value> = parts.iter().filter_map(|part| {
            let p = &of["parts"][*part];
            p["have"].as_u64().map(|have| (part.to_string(), json!({ "have": have, "of": p["of"].as_u64(), "unsure": p["unsure"].as_u64().unwrap_or(0) })))
        }).collect();
        let waits = parts.iter().flat_map(|part| list(&of["parts"][*part]["ids"])).filter_map(Value::as_str).any(|id| !given.contains(id));
        // (there is one request for all of them)
        let walk = walk_asked(asked["request"].as_f64().filter(|_| asked["list"] == name), &of["walk"]);
        (name.to_string(), json!({ "parts": read, "ticks": of["ticks"], "waits": waits, "at": of["at"], "walk": walk }))
    };
    Value::Object(LIST_PARTS.into_iter().map(one).collect())
}

/// How many Sparkling ones an Aniilog has by its picture and by the types that were read of its forms together: the picture shows
/// only the look that is picked.
fn with_types(logs: &mut Value, areas: &Value) {
    for (area, a) in logs.as_object_mut().into_iter().flatten().filter(|(_, a)| a.is_object()) {
        for look in ["sparkling", "dazzling", "shadow"] {
            let forms: BTreeSet<i64> = list(&a["looks"][look]).chain(list(&areas[area.as_str()][look])).filter_map(Value::as_i64).collect();
            // (a picture that an older aLogs read says only how many it shows)
            let n = (forms.len() as i64).max(a[look].as_i64().unwrap_or(0));
            a[look] = json!(n);
            // (what the game counted in the picture can be older than the types)
            if look == "sparkling" && a["totals"][1].as_i64().is_some_and(|t| t < n) {
                a["totals"][1] = json!(n);
            }
        }
        // (the picture shows them, and no type of theirs is known: not ticked)
        let ids = |v: &Value| list(v).filter_map(Value::as_i64).collect::<BTreeSet<i64>>();
        let told: BTreeSet<i64> = ["dazzling", "shadow", "typeless"].iter().flat_map(|l| ids(&a["looks"][l])).chain(ids(&areas[area.as_str()]["sparkling"])).collect();
        a["untold"] = json!(ids(&a["looks"]["sparkling"]).difference(&told).count());
    }
}

fn view_of(data: &Path, settings: &Value, playing: Option<String>, dev_mode: bool, cache: impl Fn(&str) -> Option<PathBuf>) -> Value {
    let accounts = Accounts::load(data);
    let uid = whose(playing, &accounts);
    let icons = crate::read_json(&data.join("icons").join("icons.json"));
    let mut v = json!({
        "uid": uid, "block": block(settings, &accounts, uid.as_deref(), dev_mode),
        "team_import": on(settings, SWITCHES[0]), "aniilog_ticks": on(settings, SWITCHES[1]), "journal_ticks": on(settings, SWITCHES[2]), "list_ticks": on(settings, SWITCHES[3]), "diagnostic": crate::plugin_host::diagnostic_mode(settings),
        "game": crate::accounts::game_runs(data),
        "parties": [], "builds": [], "aniilogs": {}, "types": {}, "journal": { "parts": {} }, "lists": {}, "tour": null, "all": null, "heads": {}, "pictures": {}, "stored": false,
    });
    let Some(uid) = uid else { return v };
    let [party_file, build_file, log_file] = PARTS.map(|p| crate::read_json(&file_of(data, p, &uid)));
    let builds = builds(&build_file, &icons);
    let parties = parties(&party_file, &builds);
    // told to the site: the newer of the two; something waits while one of them wasn't told since it was read
    let sent = |f: &Value, kind: &str| f["sent"].as_i64().filter(|t| *t > 0 && waiting(data, kind, &uid).is_empty());
    let (parties_sent, builds_sent) = (sent(&party_file, QUEUED[0]), sent(&build_file, QUEUED[1]));
    let newest = builds.first().and_then(|b| b["at"].as_i64());
    let waits = (!parties.is_empty() && parties_sent.is_none()) || (!builds.is_empty() && builds_sent < newest.or(Some(1)));
    let names: BTreeSet<&str> = parties.iter().flat_map(|p| list(&p["places"])).filter_map(|x| x["name"].as_str()).chain(builds.iter().filter_map(|b| b["aniimo"].as_str())).collect();
    let heads: Map<String, Value> = names
        .iter()
        .filter_map(|n| {
            let file = data.join("icons").join("heads").join(format!("{}.png", head(&icons, n)?));
            file.is_file().then(|| (n.to_string(), json!(file.to_string_lossy())))
        })
        .collect();
    // (a name out of the file becomes a path: only what the game's pictures are called)
    let plain = |n: &&str| !n.is_empty() && n.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_');
    let shown = |b: &Value| list(&b["skills"]).chain([&b["ultimate"], &b["item"]]).filter_map(|x| x["picture"].as_str()).filter(plain).map(str::to_string).collect::<Vec<_>>();
    let pictures: Map<String, Value> = builds
        .iter()
        .flat_map(shown)
        .collect::<BTreeSet<_>>()
        .into_iter()
        .filter_map(|n| {
            let file = data.join("icons").join("kit").join(format!("{n}.png"));
            file.is_file().then(|| (n, json!(file.to_string_lossy())))
        })
        .collect();
    let learned = crate::read_json(&data.join("aniimo-ids").join(format!("{uid}.json")));
    v["heads"] = Value::Object(heads);
    v["pictures"] = Value::Object(pictures);
    v["sent"] = json!(parties_sent.max(builds_sent));
    v["waits"] = json!(waits);
    v["aniilogs"] = if log_file["aniilogs"].is_object() { log_file["aniilogs"].clone() } else { json!({}) };
    with_types(&mut v["aniilogs"], &crate::read_json(&file_of(data, TYPES, &uid))["areas"]);
    v["last"] = log_file["last"].clone();
    v["types"] = types(data, &uid);
    v["journal"] = journal(data, &uid);
    v["lists"] = lists(data, &uid);
    v["tour"] = told(data, TOUR, TOUR_STATE, &uid);
    v["all"] = told(data, ALL, ALL_STATE, &uid);
    v["sim"] = json!(sim(cache(&uid).as_deref(), &learned, &icons));
    v["stored"] = json!(!party_file.is_null() || !build_file.is_null() || log_file["aniilogs"].as_object().is_some_and(|a| !a.is_empty())
        || v["types"]["forms"] != 0 || [&v["journal"]].into_iter().chain(v["lists"].as_object().into_iter().flat_map(|l| l.values())).any(|l| l["parts"].as_object().is_some_and(|p| !p.is_empty())));
    v["parties"] = json!(parties);
    v["builds"] = json!(builds);
    v
}

/// The lists that still lie in the meter's queue (submit.rs): the site doesn't have them yet, or turned them down.
fn in_queue(data: &Path, kind: &str) -> Vec<PathBuf> {
    let dir = std::fs::read_dir(data.join("logs").join("submit_queue"));
    dir.map(|d| d.flatten().filter(|e| e.file_name().to_string_lossy().starts_with(kind)).map(|e| e.path()).collect()).unwrap_or_default()
}

fn waiting(data: &Path, kind: &str, uid: &str) -> Vec<PathBuf> {
    in_queue(data, kind).into_iter().filter(|p| crate::read_json(p)["payload"]["gameUid"] == uid).collect()
}

/// Whose page it would be and when each file it is made of last changed: nothing is read for it but accounts.json.
fn stamp_of(data: &Path, playing: Option<String>, dev_mode: bool, cache: impl Fn(&str) -> Option<PathBuf>) -> String {
    let uid = whose(playing, &Accounts::load(data));
    let mut files: Vec<PathBuf> = ["settings.json", "accounts.json", "icons/icons.json", WALK, TOUR, TOUR_STATE, JOURNAL_WALK, LIST_WALK, ALL, ALL_STATE].iter().map(|f| data.join(f)).collect();
    if let Some(u) = &uid {
        files.extend(PARTS.iter().chain(&["aniimo-ids", TYPES, JOURNAL, LISTS]).map(|p| file_of(data, p, u)));
        files.extend(cache(u));
    }
    let mut out = format!("{} {dev_mode} {} {}", uid.unwrap_or_default(), crate::accounts::game_runs(data), QUEUED.iter().map(|kind| in_queue(data, kind).len()).sum::<usize>());
    for f in files {
        let meta = std::fs::metadata(f).ok();
        let at = meta.as_ref().and_then(|m| m.modified().ok()).and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok());
        out += &format!(" {}:{}", at.map_or(0, |d| d.as_millis()), meta.map_or(0, |m| m.len()));
    }
    out
}

fn forget(data: &Path, uid: &str) -> Result<(), String> {
    if !digits(uid) {
        return Err("no character".into());
    }
    let gone = |file: PathBuf| match std::fs::remove_file(file) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e.to_string()),
        _ => Ok(()),
    };
    let [parties, builds, logs] = PARTS.map(|part| file_of(data, part, uid));
    gone(parties)?;
    gone(builds)?;
    crate::own_lists::cleared(data, uid, crate::plugin_host::now_ms() as f64 / 1000.0)?;
    for file in QUEUED.iter().flat_map(|kind| waiting(data, kind, uid)) {
        gone(file)?;
    }
    // (the meter keeps these in its hands: it lets go of what it knows when the file says nothing)
    for (part, holds) in [(TYPES, "forms"), (JOURNAL, "parts"), (LISTS, "lists")] {
        let file = file_of(data, part, uid);
        let given = crate::read_json(&file)["given"].clone();
        if list(&given).next().is_none() {
            gone(file)?;
        } else {
            let mut kept = json!({ "v": 1, "waiting": [], "given": given });
            kept[holds] = json!({});
            alogs_protocol::settings::write_whole(&file, &kept.to_string()).map_err(|e| e.to_string())?;
        }
    }
    // which ticks were given and which pictures read stays: else a tick the player took away on the site would come back, and
    // the pictures still in the game's folder would be read again when the meter starts next
    let mut kept = crate::read_json(&logs);
    if ["given", "read"].iter().all(|k| list(&kept[k]).next().is_none()) {
        return gone(logs);
    }
    (kept["aniilogs"], kept["last"]) = (json!({}), Value::Null);
    alogs_protocol::settings::write_whole(&logs, &kept.to_string()).map_err(|e| e.to_string())
}

/// A game account that is removed from this PC (accounts.rs): all that is known of its collections goes with it.
pub fn remove(data: &Path, uid: &str) {
    for part in PARTS.into_iter().chain(["aniimo-ids", TYPES, JOURNAL, LISTS]) {
        let _ = std::fs::remove_file(file_of(data, part, uid));
    }
    crate::own_lists::remove(data, uid);
    for state in [TOUR_STATE, ALL_STATE] {
        if crate::read_json(&data.join(state))["uid"] == uid {
            let _ = std::fs::remove_file(data.join(state));
        }
    }
}

/// Everything the page shows, in one answer.
#[tauri::command(async)]
pub fn my_aniimo_view(app: AppHandle) -> Value {
    let data = crate::data_dir();
    for part in ["heads", "kit"] {
        let _ = app.asset_protocol_scope().allow_directory(data.join("icons").join(part), false);
    }
    let (playing, dev) = (crate::accounts::playing(), crate::plugin_host::dev_mode());
    // (the stamp first: a file that changes while it is read shows with the next look)
    let stamp = stamp_of(&data, playing.clone(), dev, client_cache::cache_file);
    let mut v = view_of(&data, &crate::read_settings(), playing, dev, client_cache::cache_file);
    v["stamp"] = json!(stamp);
    v
}

/// A cheap look at whether the open page is still right.
#[tauri::command(async)]
pub fn my_aniimo_stamp() -> String {
    stamp_of(&crate::data_dir(), crate::accounts::playing(), crate::plugin_host::dev_mode(), client_cache::cache_file)
}

/// One of the page's switches. The meter picks it up by itself.
#[tauri::command(async)]
pub fn my_aniimo_switch(what: String, on: bool) -> Result<(), String> {
    if !SWITCHES.contains(&what.as_str()) {
        return Err(format!("no switch \"{what}\""));
    }
    crate::write_setting(&format!("/{what}"), json!(on))
}

/// "Go through my Aniilogs", or `parties`: "Go through my Battle Parties" (`update`: only what changed), or `journal`: "Go
/// through my Journal", or `list`: one of the other lists, or `all`: everything one after the other. The game comes to
/// the front; the meter finds the request and starts once it is there. Taken away again, it stops. Never without the game running.
#[tauri::command(async)]
pub fn my_aniimo_walk(uid: String, on: bool, parties: Option<bool>, update: Option<bool>, journal: Option<bool>, list: Option<String>, all: Option<bool>) -> Result<(), String> {
    let data = crate::data_dir();
    if list.as_deref().is_some_and(|l| LIST_PARTS.iter().all(|(name, _)| *name != l)) {
        return Err("no such list".into());
    }
    let file = data.join(match (journal, parties) {
        _ if all == Some(true) => ALL,
        _ if list.is_some() => LIST_WALK,
        (Some(true), _) => JOURNAL_WALK,
        (_, Some(true)) => TOUR,
        _ => WALK,
    });
    if !on {
        return match std::fs::remove_file(file) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e.to_string()),
            _ => Ok(()),
        };
    }
    if !digits(&uid) {
        return Err("no character".into());
    }
    if !crate::accounts::game_runs(&data) {
        return Err(alogs_i18n::t("mine.walk.no_game"));
    }
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0.0, |d| d.as_secs_f64());
    alogs_protocol::settings::write_whole(&file, &json!({ "request": now, "uid": uid, "update": update == Some(true), "list": list }).to_string()).map_err(|e| e.to_string())?;
    // (right after the player's click in aLogs Windows lets it. Where that fails, they switch to the game themselves)
    let game = crate::capture::find_game();
    if !game.is_null() {
        alogs_capture::layered::bring_back(game as usize);
    }
    Ok(())
}

/// Deletes what was read for this character from this PC. The site keeps what it has.
#[tauri::command(async)]
pub fn my_aniimo_forget(uid: String) -> Result<(), String> {
    forget(&crate::data_dir(), &uid)
}

/// The app's page saves all settings at once from its own copy: these are only changed in here, so they stay as the
/// file has them.
pub fn keep_own(settings: &mut Value, file: &Value) {
    if let Some(s) = settings.as_object_mut() {
        for key in SWITCHES {
            if let Some(own) = file.get(key) {
                s.insert(key.into(), own.clone());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const UID: &str = "100200300";

    fn folder(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("alogs-my-aniimo-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        for sub in PARTS.iter().chain(&["icons/heads", "icons/kit", "aniimo-ids"]) {
            std::fs::create_dir_all(dir.join(sub)).unwrap();
        }
        dir
    }
    fn put(dir: &Path, part: &str, v: Value) {
        std::fs::write(file_of(dir, part, UID), v.to_string()).unwrap();
    }
    fn view(dir: &Path) -> Value {
        view_of(dir, &json!({}), Some(UID.into()), false, |_| None)
    }

    #[test]
    fn a_full_page() {
        let dir = folder("full");
        put(&dir, "battle-parties", json!({ "version": 1, "sent": 50, "runs": [[
            { "name": "Made-up One", "aniimo": ["Celestis · Prismana", "Nimbi", "", null], "cp": [4000, 3000, null, null] },
            { "name": "Nobody known", "aniimo": [null, null, null, null] }], [{ "name": "Battle Party 11", "aniimo": ["Nimbi"] }]] }));
        put(&dir, "aniimo-builds", json!({ "version": 1, "sent": 90, "aniimo": [
            { "aniimo": "Celestis · Prismana", "at": 10, "party": true, "cp": 4000, "star": [7, 0], "personality": "ISFJ", "potential": [20, 20, 20, 20, 20, 20],
              "perfect": false, "skills": ["ui_core", "ui_other"], "ultimate": "ui_../../accounts", "core_up": true, "item": { "icon": "ui_item", "quality": 5, "level": 15 } },
            { "aniimo": "Nimbi", "at": 80, "party": false, "cp": 2999, "star": [1, 0], "personality": "ENTJ", "skills": [null, null], "item": null },
            { "aniimo": "Helmut", "at": 20 }, { "at": 5 }, "no build"] }));
        std::fs::write(dir.join("icons/icons.json"), json!({ "heads": { "1002": "Celestis", "1001": "Celestis" }, "head_forms": { "1001": "Basic Form", "1002": "Prismana Form" },
            "kits": { "Celestis · Prismana": [["ui_core", "core"], ["ui_other", "skill"]] } }).to_string()).unwrap();
        for picture in ["heads/1002", "kit/ui_core", "kit/ui_item", "kit/ui_other"] {
            std::fs::write(dir.join(format!("icons/{picture}.png")), "x").unwrap();
        }
        let v = view(&dir);
        let parties = v["parties"].as_array().unwrap();
        assert_eq!(parties.len(), 2);
        assert_eq!(parties[0]["places"], json!([{ "name": "Celestis · Prismana", "read": true }, { "name": "Nimbi", "read": false }, { "empty": true }, {}]));
        assert_eq!(parties[1]["places"][0]["read"], false, "its CP isn't known: it can be another one of its kind");
        assert_eq!((&parties[0]["gap"], &parties[1]["gap"]), (&Value::Null, &json!(true)), "another piece of the list: there may be more between");
        let builds = v["builds"].as_array().unwrap();
        assert_eq!(builds.iter().map(|b| b["aniimo"].as_str().unwrap()).collect::<Vec<_>>(), ["Nimbi", "Helmut", "Celestis · Prismana"]);
        assert_eq!((&builds[0]["item"], &builds[1]["item"], &builds[2]["item"]), (&json!({ "none": true }), &Value::Null, &json!({ "picture": "ui_item", "quality": 5, "level": 15 })));
        assert_eq!(builds.iter().map(|b| (b["stats_known"] == true, b["skills_known"] == true)).collect::<Vec<_>>(), [(false, false), (false, false), (true, true)]);
        assert_eq!((&builds[0]["skills"][1], &builds[2]["skills"]), (&json!({ "picture": null, "enhanced": false }), &json!([{ "picture": "ui_core", "enhanced": true }, { "picture": "ui_other", "enhanced": false }])));
        assert_eq!(v["pictures"].as_object().unwrap().keys().collect::<Vec<_>>(), ["ui_core", "ui_item", "ui_other"], "only what is shown, and no other file of this PC");
        assert_eq!((&v["sent"], &v["waits"], &v["stored"]), (&json!(90), &json!(false), &json!(true)));
        assert!(v["heads"]["Celestis · Prismana"].as_str().unwrap().ends_with("1002.png"));
        assert_eq!(v["heads"].as_object().unwrap().len(), 1, "no picture: no entry");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// "Read" means the same here as in the site's import: a party whose Aniimo has one skill that wasn't told isn't done.
    #[test]
    fn an_aniimo_is_read_when_nothing_is_left_to_read_of_it() {
        let kit = json!([["bounce", "skill", "80", "a"], ["soft", "skill", "81", "b"], ["twin", "skill", "82", "c"], ["twin", "skill", "83", "d"], ["wave", "core", "90", "e"], ["wave", "core", "90", "f"]]);
        let whole = json!({ "aniimo": "Made-up", "cp": 3081, "star": [5, 5], "perfect": true, "personality": "ISTP", "potential": [1, 1, 1, 1, 1, 1], "core_up": false, "item": null });
        let read = |change: Value| {
            let mut b = whole.clone();
            b.as_object_mut().unwrap().extend(change.as_object().unwrap().clone());
            let b = builds(&json!({ "aniimo": [b] }), &json!({ "kits": { "Made-up": kit } }));
            let there = parties(&json!({ "runs": [[{ "name": "", "aniimo": ["Made-up"], "cp": [3081] }]] }), &b)[0]["places"][0]["read"] == true;
            (b[0]["stats_known"] == true, b[0]["skills_known"] == true, there)
        };
        assert_eq!(read(json!({ "skills": ["wave", "bounce"] })), (true, true, true));
        assert_eq!(read(json!({ "skills": ["wave", null] })), (true, false, false), "one skill wasn't told");
        assert_eq!(read(json!({ "skills": ["wave", "twin"] })), (true, true, true), "two of its skills have this picture: looking again tells no more");
        assert_eq!(read(json!({ "skills": ["wave", "bounce"], "core_up": null })), (true, false, false), "enhanced or not?");
        assert_eq!(read(json!({ "skills": ["soft", "bounce"], "core_up": null })), (true, true, true), "no Core skill among them");
        assert_eq!(read(json!({ "skills": ["wave", "bounce"], "perfect": null })), (false, true, false));
        assert_eq!(read(json!({})), (true, false, false), "its second tab wasn't open yet");
    }

    #[test]
    fn nothing_there_or_half_written_is_an_empty_page() {
        let dir = folder("empty");
        let v = view(&dir);
        assert_eq!((&v["parties"], &v["builds"], &v["aniilogs"], &v["stored"]), (&json!([]), &json!([]), &json!({}), &json!(false)));
        assert_eq!(v["sim"], json!({ "teams": 0, "unnamed": 0, "levels": [] }));
        for part in PARTS {
            std::fs::write(file_of(&dir, part, UID), "{\"v\": 1, \"aniimo\": [{").unwrap();
        }
        assert_eq!(view(&dir)["parties"], json!([]));
        put(&dir, "aniimo-builds", json!([1, 2]));
        put(&dir, "battle-parties", json!({ "runs": { "a": 1 } }));
        put(&dir, "aniilogs", json!({ "aniilogs": 5 }));
        let v = view(&dir);
        assert_eq!((&v["parties"], &v["builds"], &v["aniilogs"]), (&json!([]), &json!([]), &json!({})));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn what_was_read_since_it_was_sent_waits() {
        let dir = folder("waits");
        put(&dir, "aniimo-builds", json!({ "sent": 90, "aniimo": [{ "aniimo": "Nimbi", "at": 91 }] }));
        assert_eq!(view(&dir)["waits"], true);
        put(&dir, "aniimo-builds", json!({ "sent": 91, "aniimo": [{ "aniimo": "Nimbi", "at": 91 }] }));
        assert_eq!(view(&dir)["waits"], false);
        // still in the meter's queue: not sent, whatever the file says; another character's list there is none of this one's
        let queue = dir.join("logs").join("submit_queue");
        std::fs::create_dir_all(&queue).unwrap();
        let before = stamp_of(&dir, Some(UID.into()), false, |_| None);
        std::fs::write(queue.join("aniimo__1.json"), json!({ "payload": { "gameUid": "7" } }).to_string()).unwrap();
        assert_eq!((&view(&dir)["waits"], &view(&dir)["sent"]), (&json!(false), &json!(91)));
        std::fs::write(queue.join("aniimo__2.json"), json!({ "payload": { "gameUid": UID } }).to_string()).unwrap();
        assert_eq!((&view(&dir)["waits"], &view(&dir)["sent"]), (&json!(true), &Value::Null));
        assert_ne!(before, stamp_of(&dir, Some(UID.into()), false, |_| None), "the page looks again");
        forget(&dir, UID).unwrap();
        assert!(!queue.join("aniimo__2.json").exists() && queue.join("aniimo__1.json").exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn why_nothing_is_sent() {
        let mut a = Accounts::default();
        let sends = json!({ "leaderboard": { "submit": true } });
        assert_eq!(block(&sends, &a, None, false), Some("nobody"));
        assert_eq!(block(&sends, &a, Some(UID), false), Some("account"));
        a.signed_in(&format!("alb_{}", "a".repeat(48)), "", Some(UID));
        assert_eq!(block(&sends, &a, Some(UID), false), None);
        assert_eq!(block(&sends, &a, Some("999"), false), Some("account"), "another character's sign-in says nothing about this one");
        assert_eq!(block(&sends, &a, Some(UID), true), Some("dev"));
        assert_eq!(block(&json!({}), &a, Some(UID), false), Some("sending"));
        assert_eq!(block(&json!({ "leaderboard": { "submit": true, "link_character": false } }), &a, Some(UID), false), Some("link"));
    }

    #[test]
    fn forgetting_is_for_one_character() {
        let dir = folder("forget");
        put(&dir, "aniilogs", json!({}));
        put(&dir, "aniimo-builds", json!({}));
        let other = file_of(&dir, "aniilogs", "7");
        std::fs::write(&other, "{}").unwrap();
        let before = stamp_of(&dir, Some(UID.into()), false, |_| None);
        assert!(forget(&dir, "..\\x").is_err());
        forget(&dir, UID).unwrap();
        assert!(!file_of(&dir, "aniilogs", UID).exists() && !file_of(&dir, "aniimo-builds", UID).exists() && other.exists());
        assert_ne!(before, stamp_of(&dir, Some(UID.into()), false, |_| None));
        // the ticks given stay known, so that one the player took away isn't given again; the page is empty all the same
        put(&dir, "aniilogs", json!({ "v": 1, "read": ["a:1"], "aniilogs": { "1000": { "caught": 3 } }, "last": { "at": 5 }, "given": ["aniimo:1:standard"] }));
        assert_eq!(view(&dir)["stored"], true);
        forget(&dir, UID).unwrap();
        assert_eq!(crate::read_json(&file_of(&dir, "aniilogs", UID)), json!({ "v": 1, "read": ["a:1"], "aniilogs": {}, "last": null, "given": ["aniimo:1:standard"] }));
        assert_eq!((&view(&dir)["stored"], &view(&dir)["aniilogs"]), (&json!(false), &json!({})));
        // nor are the pictures read again, though no tick was given yet
        put(&dir, "aniilogs", json!({ "v": 1, "read": ["a:1"], "aniilogs": { "1000": { "caught": 3 } }, "last": null, "given": [] }));
        forget(&dir, UID).unwrap();
        assert_eq!(crate::read_json(&file_of(&dir, "aniilogs", UID)), json!({ "v": 1, "read": ["a:1"], "aniilogs": {}, "last": null, "given": [] }));
        // the whole account removed from this PC: nothing of it is left, the other one's stays
        put(&dir, "battle-parties", json!({}));
        put(&dir, "aniimo-ids", json!({}));
        remove(&dir, UID);
        assert!(["battle-parties", "aniimo-builds", "aniilogs", "aniimo-ids"].iter().all(|p| !file_of(&dir, p, UID).exists()) && other.exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_sparkling_types_and_the_walk_for_them() {
        let dir = folder("types");
        std::fs::create_dir_all(dir.join(TYPES)).unwrap();
        let types = |v: Value| put(&dir, TYPES, v);
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs_f64();
        types(json!({ "v": 1, "forms": { "7": [6, 10], "8": [] }, "waiting": [], "given": ["aniimo:7:type6"], "ticks": 3, "walk": { "state": "running", "past": 40, "at": now as i64 } }));
        let ask = |at: f64| std::fs::write(dir.join(WALK), json!({ "request": at, "uid": UID }).to_string()).unwrap();
        // the meter was closed in the middle of a walk: none is on
        let v = view(&dir)["types"].clone();
        assert_eq!((&v["forms"], &v["types"], &v["ticks"], &v["walk"], &v["waits"]), (&json!(2), &json!(2), &json!(3), &Value::Null, &json!(false)));
        // asked for, and the meter hasn't said anything yet
        ask(now + 2.5);
        assert_eq!(view(&dir)["types"]["walk"], json!({ "state": "waiting" }));
        ask(now - 9.5);
        assert_eq!(view(&dir)["types"]["walk"]["state"], "running");
        // (nor does it for minutes: it isn't running)
        types(json!({ "v": 1, "forms": { "7": [6] }, "waiting": [], "given": ["aniimo:7:type6"] }));
        ask(now - 300.0);
        assert_eq!(view(&dir)["types"]["walk"], json!({ "state": "stopped", "why": "not_there" }));
        // an Aniilog's row counts what its picture shows and what was read of its forms, each form once
        let rows = json!({ "1000": { "caught": 20, "places": 20, "sparkling": 2, "dazzling": 0, "shadow": 1, "totals": [20, 3, 1], "looks": { "sparkling": [7, 9], "dazzling": [], "shadow": [9] } },
            "1001": { "caught": 8, "places": 9, "sparkling": 5, "dazzling": 1, "shadow": 0, "totals": [8, 7, 6] }, "300001": 3 });
        put(&dir, "aniilogs", json!({ "v": 1, "read": [], "aniilogs": rows, "last": null, "given": [] }));
        types(json!({ "v": 1, "forms": { "7": [6], "8": [11], "9": [] }, "waiting": [], "given": ["aniimo:7:type6"],
            "areas": { "1000": { "sparkling": [7, 8, 10, 11], "dazzling": [8], "shadow": [] }, "1001": { "sparkling": [20], "dazzling": [], "shadow": [] } } }));
        let v = view(&dir)["aniilogs"].clone();
        let row = |a: &str| (v[a]["sparkling"].clone(), v[a]["dazzling"].clone(), v[a]["shadow"].clone(), v[a]["totals"][1].clone());
        assert_eq!(row("1000"), (json!(5), json!(1), json!(1), json!(5)), "7 and 9 in the picture, 7, 8, 10 and 11 by their types");
        assert_eq!(row("1001"), (json!(5), json!(1), json!(0), json!(7)), "an older picture says only how many");
        assert_eq!((&v["1000"]["untold"], &v["1001"]["untold"]), (&json!(0), &json!(0)), "9 is a Shadow one");
        types(json!({ "v": 1, "forms": {}, "waiting": [], "given": [] }));
        assert_eq!(view(&dir)["aniilogs"]["1000"]["untold"], json!(1), "of 7 the picture tells no type");
        put(&dir, "aniilogs", json!({}));
        types(json!({ "v": 1, "forms": { "7": [6] }, "waiting": [], "given": ["aniimo:7:type6"] }));
        // cleared: only which ticks were given stays
        std::fs::remove_file(dir.join(WALK)).unwrap();
        forget(&dir, UID).unwrap();
        assert_eq!(crate::read_json(&file_of(&dir, TYPES, UID)), json!({ "v": 1, "forms": {}, "waiting": [], "given": ["aniimo:7:type6"] }));
        assert_eq!(view(&dir)["types"]["forms"], 0);
        remove(&dir, UID);
        assert!(!file_of(&dir, TYPES, UID).exists());
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn the_journey_journal_and_the_walk_through_it() {
        let dir = folder("journal");
        std::fs::create_dir_all(dir.join(JOURNAL)).unwrap();
        assert_eq!(view(&dir)["journal"], json!({ "parts": {}, "ticks": null, "waits": false, "at": null, "walk": null }), "nothing read yet");
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs_f64();
        let before = stamp_of(&dir, Some(UID.into()), false, |_| None);
        put(&dir, JOURNAL, json!({ "v": 1, "parts": { "writings": { "have": 2, "of": 9, "ids": [5, 6], "unsure": 1 }, "landscapes": { "have": 3, "of": 3, "ids": [7, 8, 9] }, "curio": "half" },
            "waiting": ["page:5"], "given": ["page:6"], "at": 40, "sent": 41, "ticks": 4, "walk": { "state": "stopped", "why": "moved", "n": 5, "at": now as i64 } }));
        assert_ne!(before, stamp_of(&dir, Some(UID.into()), false, |_| None), "the page looks again");
        let v = view(&dir);
        assert_eq!(v["journal"]["parts"], json!({ "writings": { "have": 2, "of": 9, "unsure": 1 }, "landscapes": { "have": 3, "of": 3, "unsure": 0 } }));
        assert_eq!((&v["journal"]["ticks"], &v["journal"]["waits"], &v["journal"]["at"], &v["journal"]["walk"]["why"]), (&json!(4), &json!(true), &json!(40), &json!("moved")));
        assert_eq!((&v["stored"], &v["types"]["walk"]), (&json!(true), &Value::Null), "the Aniilogs' walk is another one");
        // asked for: the page waits for the meter, and only the Journal does
        let before = stamp_of(&dir, Some(UID.into()), false, |_| None);
        std::fs::write(dir.join(JOURNAL_WALK), json!({ "request": now + 2.5, "uid": UID }).to_string()).unwrap();
        assert_ne!(before, stamp_of(&dir, Some(UID.into()), false, |_| None));
        let v = view(&dir);
        assert_eq!((&v["journal"]["walk"], &v["types"]["walk"], &v["tour"]), (&json!({ "state": "waiting" }), &Value::Null, &Value::Null));
        std::fs::remove_file(dir.join(JOURNAL_WALK)).unwrap();
        // cleared: only which ticks were given stays, and with none nothing
        forget(&dir, UID).unwrap();
        assert_eq!(crate::read_json(&file_of(&dir, JOURNAL, UID)), json!({ "v": 1, "parts": {}, "waiting": [], "given": ["page:6"] }));
        assert_eq!((&view(&dir)["journal"]["parts"], &view(&dir)["stored"]), (&json!({}), &json!(false)));
        put(&dir, JOURNAL, json!({ "v": 1, "parts": { "curio": { "have": 0, "of": 4 } }, "waiting": [], "given": [] }));
        assert_eq!(view(&dir)["stored"], true);
        forget(&dir, UID).unwrap();
        assert!(!file_of(&dir, JOURNAL, UID).exists());
        put(&dir, JOURNAL, json!({ "v": 1, "parts": {}, "given": ["page:6"] }));
        remove(&dir, UID);
        assert!(!file_of(&dir, JOURNAL, UID).exists());
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn the_other_lists_and_the_walks_through_them() {
        let dir = folder("lists");
        std::fs::create_dir_all(dir.join(LISTS)).unwrap();
        assert_eq!(view(&dir)["lists"]["home"], json!({ "parts": {}, "ticks": null, "waits": false, "at": null, "walk": null }), "nothing read yet");
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs_f64();
        let before = stamp_of(&dir, Some(UID.into()), false, |_| None);
        put(&dir, LISTS, json!({ "v": 1, "lists": { "home": { "parts": { "building": { "have": 2, "of": 9, "ids": ["home:5"], "unsure": 1 }, "furniture": "half", "other": { "have": 1 } },
            "at": 40, "ticks": 4, "walk": { "state": "done", "n": 5, "at": now as i64 } } }, "given": ["home:6"] }));
        assert_ne!(before, stamp_of(&dir, Some(UID.into()), false, |_| None), "the page looks again");
        let v = view(&dir);
        let home = &v["lists"]["home"];
        assert_eq!((&home["parts"], &home["ticks"], &home["waits"], &home["at"]), (&json!({ "building": { "have": 2, "of": 9, "unsure": 1 } }), &json!(4), &json!(true), &json!(40)));
        assert_eq!((&home["walk"]["state"], &v["stored"], &v["list_ticks"]), (&json!("done"), &json!(true), &json!(true)));
        // asked for: only that list's walk waits, and no other one does
        let before = stamp_of(&dir, Some(UID.into()), false, |_| None);
        let ask = |list: &str| std::fs::write(dir.join(LIST_WALK), json!({ "request": now + 2.5, "uid": UID, "list": list }).to_string()).unwrap();
        ask("home");
        assert_ne!(before, stamp_of(&dir, Some(UID.into()), false, |_| None));
        let v = view(&dir);
        assert_eq!((&v["lists"]["home"]["walk"], &v["journal"]["walk"], &v["types"]["walk"], &v["tour"]), (&json!({ "state": "waiting" }), &Value::Null, &Value::Null, &Value::Null));
        ask("another");
        assert_eq!(view(&dir)["lists"]["home"]["walk"]["state"], "done");
        std::fs::remove_file(dir.join(LIST_WALK)).unwrap();
        // cleared: only which ticks were given stays
        put(&dir, LISTS, json!({ "v": 1, "lists": { "home": { "parts": { "building": { "have": 1, "of": 9, "ids": ["home:6"] } } } }, "given": ["home:6"] }));
        assert_eq!(view(&dir)["lists"]["home"]["waits"], false);
        forget(&dir, UID).unwrap();
        assert_eq!(crate::read_json(&file_of(&dir, LISTS, UID)), json!({ "v": 1, "lists": {}, "waiting": [], "given": ["home:6"] }));
        assert_eq!((&view(&dir)["lists"]["home"]["parts"], &view(&dir)["stored"]), (&json!({}), &json!(false)));
        remove(&dir, UID);
        assert!(!file_of(&dir, LISTS, UID).exists());
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn the_walk_through_the_battle_parties() {
        let dir = folder("tour");
        // the buttons are there for a running game alone: its window is seen, a moment ago
        let status = |v: Value| std::fs::write(dir.join("status.json"), v.to_string()).unwrap();
        let (t, before) = (std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs_f64(), view(&dir)["game"].clone());
        assert_eq!(before, json!(false));
        for (v, runs) in [(json!({ "time": t, "game_window": true }), true), (json!({ "time": t, "game_window": false }), false), (json!({ "time": t - 60.0, "game_window": true }), false)] {
            status(v.clone());
            assert_eq!(view(&dir)["game"], json!(runs), "{v}");
        }
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs_f64();
        let write = |file: &str, v: Value| std::fs::write(dir.join(file), v.to_string()).unwrap();
        assert_eq!(view(&dir)["tour"], Value::Null);
        write(TOUR, json!({ "request": now, "uid": UID }));
        assert_eq!(view(&dir)["tour"], json!({ "state": "waiting" }));
        let said = json!({ "uid": UID, "state": "running", "why": null, "past": 7, "parties": 11, "at": now as i64 + 1 });
        write(TOUR_STATE, said.clone());
        assert_eq!(view(&dir)["tour"], said);
        // (the meter ended without a word, a while ago)
        write(TOUR, json!({ "request": now - 1500.0, "uid": UID }));
        write(TOUR_STATE, json!({ "uid": UID, "state": "running", "past": 7, "at": now as i64 - 1000 }));
        assert_eq!(view(&dir)["tour"], json!({ "state": "stopped" }));
        write(TOUR_STATE, said);
        // (the meter was closed in the middle of it)
        std::fs::remove_file(dir.join(TOUR)).unwrap();
        assert_eq!(view(&dir)["tour"], Value::Null);
        write(TOUR_STATE, json!({ "uid": UID, "state": "stopped", "why": "moved", "past": 7, "parties": 11, "at": now as i64 }));
        assert_eq!(view(&dir)["tour"]["why"], "moved");
        // another character's says nothing here, and goes with that one
        write(TOUR_STATE, json!({ "uid": "900", "state": "done", "at": now as i64 }));
        assert_eq!(view(&dir)["tour"], Value::Null);
        remove(&dir, UID);
        assert!(dir.join(TOUR_STATE).exists());
        remove(&dir, "900");
        assert!(!dir.join(TOUR_STATE).exists());
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn sim_teams_and_the_aniimo_without_a_name() {
        let teams = BTreeMap::from([(1, vec!["a".to_string(), "b".into()]), (2, vec!["b".into(), "c".into()]), (3, vec![])]);
        let v = sim_of(&teams, &json!({ "ids": { "a": "Nimbi" } }), &json!({ "sim_levels": { "1": ["Grass Training", 50] } }));
        assert_eq!(v, json!({ "teams": 2, "unnamed": 2, "levels": [{ "name": "Grass Training", "level": 50, "unnamed": 1 }] }));
    }

    #[test]
    fn the_switches_are_on_until_switched_and_a_page_that_saves_everything_keeps_them() {
        assert!(on(&json!({}), "team_import") && !on(&json!({ "team_import": false }), "team_import"));
        let mut page = json!({ "app": {}, "team_import": true });
        keep_own(&mut page, &json!({ "team_import": false, "journal_ticks": false, "list_ticks": false }));
        assert_eq!(page, json!({ "app": {}, "team_import": false, "journal_ticks": false, "list_ticks": false }));
    }
}
