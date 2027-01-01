//! Reading the icon cache (icons.json + PNGs in the data folder) out of the game install: port of `extract` in aLogs
//! B16 `bossbar/icons.py`, with alogs-unity in place of UnityPy. Names come from pmdata.bin, pictures from the
//! sprites in the shipped bundles (by name) and in every bundle of the game's download cache (the newest file wins).
//!
//! One known difference: when an Aniimo's portrait is named by several names equally often, the Python picks
//! whichever its (randomly seeded) set gives first; this takes the first of them in table order.

use crate::bundles;
use crate::icons::{BUFF_SIZE, CACHE_VERSION, HEAD_SIZE, SIM_SIZE, SKILL_SIZE};
use crate::profile_marks::{BADGE_SIZE, FRAME_SIZE, MOVING, at_rest};
use alogs_gamedata::gamedata::{EnglishText, GameText};
use alogs_gamedata::gamewords::{LANGS, Script};
use alogs_gamedata::pmdata::PmData;
use alogs_pil::{Filter, Image, Mode};
use alogs_pyval::Value;
use alogs_unity::{CLASS_SPRITE, Env, Obj};
use indexmap::{IndexMap, IndexSet};
use serde_json::{Value as J, json};
use std::path::{Path, PathBuf};

/// The elements' small signs, by the game's names of the elements.
pub const ELEMENT_PREFIX: &str = "ui_icontmp_element_";
pub const ELEMENTS: [&str; 9] = ["ice", "water", "electric", "fire", "grass", "rock", "wind", "dark", "holy"];

pub const CARD_SIZE: (usize, usize) = (96, 158);
pub const CARD_PREFIX: &str = "ui_img_researchbook_enter_";
pub const BUFF_PREFIXES: &[&str] =
    &["mres_xgui_texture_expng_", "mres_xgui_panel_expng_", "mres_xgui_common_expng_", "ar_xgui_icon_skilli_", "ar_xgui_icon_item_i_"];
pub const HEAD_PREFIXES: &[&str] = &["ar_xgui_image_pet_he_", "ar_xgui_image_petman_"];
pub const FADE_PREFIXES: &[&str] = &["mres_xgui_rpanel_expng_"];
/// The Profile's badges (its avatar frames are in bundles of BUFF_PREFIXES).
pub const BADGE_PREFIXES: &[&str] = &["ar_xgui_icon_person"];
pub const TEAM_FADE: &str = "ui_img_grabeggs_centeritem_mask2";
pub const LEAD_FADE: &str = "ui_img_grabeggs_centeritem_mask1";
/// The Aniimo page's own signs: its personality letters, and the petals and the full star of its Star-Up sign.
pub const LETTERS: &str = "eisntfjp";
pub const LETTER_PREFIX: &str = "ui_icon_petfertility_";
pub const PETAL_OFF: &str = "ui_img_petmanagemennt_starupgrade_partbg";
pub const PETAL_ON: &str = "ui_img_petmanagemennt_starupgrade_partfill";
pub const FULL_STAR: &str = "ui_img_petmanagemennt_starupgrade_starbreak7";
const FADES: [(&str, &str); 2] = [("team", TEAM_FADE), ("lead", LEAD_FADE)];

/// `xpt\d+_m(res|exp)_expng_` at the start of a file name.
fn patch_png(name: &str) -> bool {
    let Some(rest) = name.strip_prefix("xpt") else { return false };
    let digits = rest.bytes().take_while(u8::is_ascii_digit).count();
    digits > 0 && (rest[digits..].starts_with("_mres_expng_") || rest[digits..].starts_with("_mexp_expng_"))
}

fn kind_of(buff_type: &Value) -> Option<&'static str> {
    match buff_type.as_str()? {
        "General" => Some("season"),
        "Special" => Some("offering"),
        _ => None,
    }
}

/// `(r.get('buffIcon') or '').lstrip('$').rsplit('.', 1)[0]`
fn icon_of(v: &Value) -> String {
    let s = if v.truthy() { v.as_str().map(str::to_string).unwrap_or_else(|| v.py_str()) } else { String::new() };
    let s = s.trim_start_matches('$');
    s.rsplit_once('.').map_or(s, |(a, _)| a).to_string()
}

/// A table's row id, a number or one written as text.
fn id_of(v: &Value) -> Option<i64> {
    v.as_i64().or_else(|| v.py_str().parse().ok())
}

fn table(pm: &mut PmData, name: &str) -> Result<Vec<(Value, Value)>, String> {
    let t = pm.table(name).map_err(|e| e.to_string())?;
    Ok(t.as_dict().map(|d| d.iter().map(|(k, v)| (k.clone(), v.clone())).collect()).unwrap_or_default())
}

fn mtime(p: &Path) -> f64 {
    std::fs::metadata(p).and_then(|m| m.modified()).ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map_or(0.0, |d| d.as_secs_f64())
}

/// icons.py `whole`: a sprite as the game draws it, its drawn part put back where it sits in the whole rect.
pub(crate) fn whole(sprite: &alogs_unity::V, img: Image) -> Image {
    let img = img.convert(Mode::Rgba);
    let rect = sprite.get("m_Rect");
    let off = sprite.get("m_RD").get("textureRectOffset");
    let (Some(rw), Some(rh), Some(ox), Some(oy)) = (rect.get("width").as_f64(), rect.get("height").as_f64(), off.get("x").as_f64(), off.get("y").as_f64()) else {
        return img;
    };
    let (w, h) = (rw.round_ties_even() as i64, rh.round_ties_even() as i64);
    let (iw, ih) = (img.width as i64, img.height as i64);
    if (w, h) == (iw, ih) || w < iw || h < ih {
        return img;
    }
    let mut out = Image::new(Mode::Rgba, w as usize, h as usize, &[0, 0, 0, 0]);
    out.paste(&img, ox.round_ties_even() as i64, h - oy.round_ties_even() as i64 - ih);
    out
}

/// icons.py `head_name`: the Aniimo a head portrait (or card art) shows, from its key after the sprite name's prefix.
/// `by_icon`: icon -> [(pet id, name)].
pub fn head_name(key: &str, by_icon: &IndexMap<String, Vec<(String, String)>>) -> Option<String> {
    let icon = key.split('_').next().unwrap_or("");
    let digits = icon.chars().count() == 7 && icon.chars().all(|c| c.is_ascii_digit());
    let keys: Vec<&str> = if digits { vec![icon, &icon[..5]] } else { vec![icon] };
    for k in keys {
        let rows = by_icon.get(k).map(Vec::as_slice).unwrap_or(&[]);
        let k00 = format!("{k}00");
        if let Some((_, n)) = rows.iter().find(|(p, _)| p == k || *p == k00) {
            return Some(n.clone());
        }
        let mut best: Option<(&str, usize)> = None;
        for (_, n) in rows {
            let c = rows.iter().filter(|(_, m)| m == n).count();
            if best.is_none_or(|(_, bc)| c > bc) {
                best = Some((n, c));
            }
        }
        if let Some((n, _)) = best {
            return Some(n.to_string());
        }
    }
    None
}

/// The form a portrait shows ("Prismana Form"), by the rows [id, icon, name, form] of the game's Aniimo that use its icon
/// and have its name: the row whose own icon it is (id = the icon, or it and "00"; as `head_name`), else the form they
/// all have. None when they have none, or not all the same one.
pub fn head_form(key: &str, name: &str, rows: &[[String; 4]]) -> Option<String> {
    let icon = key.split('_').next().unwrap_or("");
    let own = format!("{icon}00");
    if let Some(r) = rows.iter().find(|r| r[1] == icon && r[2] == name && (r[0] == icon || r[0] == own)) {
        return Some(r[3].clone());
    }
    let mut of = rows.iter().filter(|r| r[1] == icon && r[2] == name).map(|r| &r[3]);
    let first = of.next()?;
    of.all(|f| f == first).then(|| first.clone())
}

fn save(img: &Image, p: PathBuf) -> Result<(), String> {
    img.save_png(&p).map_err(|e| format!("{}: {e}", p.display()))
}

/// Writes `<cache_dir>/heads/*.png`, `cards/*.png`, `buffs/*.png`, `sim/*.png`, the fades and icons.json from the
/// game install. Ok(true) when it found heads and buffs; Ok(false) when the game isn't found or has neither.
pub fn extract(cache_dir: &Path, player_log: Option<&Path>) -> Result<bool, String> {
    let Some((pm_path, game)) = bundles::game(player_log) else { return Ok(false) };
    let mut pm = PmData::open(&pm_path).map_err(|e| e.to_string())?;
    let text = EnglishText::open(&pm_path).map_err(|e| e.to_string())?;
    let en = |v: &Value| text.en(v).map_err(|e| e.to_string());

    let buff_rows: Vec<(Value, Value)> = table(&mut pm, "bossrush_buff_data")?.into_iter().filter(|(_, r)| kind_of(r.get("buffType")).is_some()).collect();
    let mut wanted: IndexSet<String> = buff_rows.iter().map(|(_, r)| icon_of(r.get("buffIcon")).to_lowercase()).collect();
    let buff_icons = wanted.clone();
    // Holo-Battle Sim: per series its name, the series icon, its Core gizmo and the Alpha Transformation it unlocks
    let mut sim: IndexMap<String, IndexMap<&str, String>> = IndexMap::new();
    for (sid, r) in table(&mut pm, "random_buff_series_name")? {
        let mut s = IndexMap::new();
        s.insert("name", en(r.get("buffSeriesName"))?);
        s.insert("core", en(r.get("coreBuffName"))?);
        s.insert("series_icon", icon_of(r.get("buffSeriesIcon")).to_lowercase());
        s.insert("core_icon", icon_of(r.get("coreBuffIcon")).to_lowercase());
        sim.insert(sid.py_str(), s);
    }
    for (sid, r) in table(&mut pm, "rogue_transform_data")? {
        if let Some(s) = sim.get_mut(&sid.py_str()) {
            s.insert("transform", en(r.get("transformName"))?);
            s.insert("transform_icon", icon_of(r.get("transformIcon")).to_lowercase());
        }
    }
    for s in sim.values() {
        for (k, v) in s {
            if k.ends_with("_icon") && !v.is_empty() {
                wanted.insert(v.clone());
            }
        }
    }
    // every Aniimo's Core skill (its one skill of rarity 1) and Ultimate: (Aniimo, core or ultimate, skill id, name, icon)
    let params: std::collections::HashMap<String, Value> = table(&mut pm, "ability_param_data")?.into_iter().map(|(k, v)| (k.py_str(), v)).collect();
    let pets: std::collections::HashMap<String, Value> = table(&mut pm, "pet_data")?.into_iter().map(|(k, v)| (k.py_str(), v)).collect();
    let mut skills: Vec<(String, &str, String, String, String)> = Vec::new();
    for (form, row) in table(&mut pm, "pet_skill_data")? {
        let Some(pet) = pets.get(&form.py_str()) else { continue };
        let who = en(pet.get("name"))?;
        for (id, s) in row.as_dict().iter().flat_map(|d| d.iter()) {
            let kind = match s.get("abilityType").as_str() {
                Some("ultimate") => "ultimate",
                Some("skill") if s.get("rarity").as_f64() == Some(1.0) => "core",
                _ => continue,
            };
            let Some(p) = params.get(&id.py_str()) else { continue };
            let icon = icon_of(p.get("icon")).to_lowercase();
            if who.is_empty() || icon.is_empty() || skills.iter().any(|x| x.0 == who && x.1 == kind) {
                continue; // (its forms share both)
            }
            wanted.insert(icon.clone());
            skills.push((who.clone(), kind, id.py_str(), en(p.get("name"))?, icon));
        }
    }
    let skill_icons: IndexSet<String> = skills.iter().map(|s| s.4.clone()).collect();
    // for the Aniimo page (aniimo_page.rs): every form's skills and Ultimate, the held items and the page's own signs.
    // "Name · Form" -> [[picture, "skill" | "core" | "ultimate" | "trait", its number, the number of its name, its element]]; a form without
    // skills of its own has its base form's. (Some have two skills with one picture, and most signs come in several colours: the
    // name under a sign tells for certain.)
    let mut kits: IndexMap<String, Vec<[String; 5]>> = IndexMap::new();
    let elements: std::collections::HashMap<String, String> =
        table(&mut pm, "element_prop_data").unwrap_or_default().into_iter().filter_map(|(id, r)| Some((id.py_str(), r.get("name").as_str()?.to_lowercase()))).collect();
    let mut kit_names: IndexMap<String, Value> = IndexMap::new();
    let traits: std::collections::HashMap<String, Value> = table(&mut pm, "pet_character_data").unwrap_or_default().into_iter().map(|(k, v)| (k.py_str(), v)).collect();
    let mut kit_art: IndexMap<String, usize> = IndexMap::new();
    let form_of: std::collections::HashMap<String, String> =
        table(&mut pm, "pet_form_type_data").unwrap_or_default().into_iter().map(|(id, r)| Ok((id.py_str(), en(r.get("name"))?))).collect::<Result<_, String>>()?;
    let kit_rows: std::collections::HashMap<String, Value> = table(&mut pm, "pet_skill_data")?.into_iter().map(|(k, v)| (k.py_str(), v)).collect();
    // (bosses and people's Aniimo carry the same names, with skills no player's has: a player's has a number of seven digits)
    let mut own: IndexMap<String, (bool, &String, &Value)> = IndexMap::new();
    for (id, pet) in &pets {
        let (name, form) = (en(pet.get("name"))?, form_of.get(&pet.get("formId").py_str()).cloned().unwrap_or_default());
        if name.is_empty() || form.is_empty() {
            continue;
        }
        let this = (id.len() != 7, id, pet);
        let kept = own.entry(format!("{name} · {form}")).or_insert(this);
        if (this.0, this.1) < (kept.0, kept.1) {
            *kept = this;
        }
    }
    for (who, (_, id, pet)) in own {
        let Some(row) = kit_rows.get(id).or_else(|| kit_rows.get(&pet.get("baseFormPet").py_str())) else { continue };
        let kit = kits.entry(who).or_default();
        for (skill, s) in row.as_dict().iter().flat_map(|d| d.iter()) {
            let kind = match s.get("abilityType").as_str() {
                Some("ultimate") => "ultimate",
                Some("skill") if s.get("rarity").as_f64() == Some(1.0) => "core",
                Some("skill") => "skill",
                _ => continue,
            };
            for id in [skill.py_str(), s.get("enhancedSkillId").py_str()] {
                let Some(p) = params.get(&id) else { continue };
                let (icon, called) = (icon_of(p.get("icon")).to_lowercase(), p.get("name"));
                if !icon.is_empty() && !kit.iter().any(|k| k[0] == icon && k[1] == kind && k[3] == called.py_str()) {
                    kit_art.insert(icon.clone(), SKILL_SIZE);
                    kit_names.insert(called.py_str(), called.clone());
                    let element = elements.get(&p.get("elementType").py_str()).cloned().unwrap_or_default();
                    kit.push([icon, kind.into(), skill.py_str(), called.py_str(), element]);
                }
            }
        }
        // (every one has one trait today; the game's file has room for more)
        for (_, id) in pet.get("feature").as_dict().iter().flat_map(|d| d.iter()) {
            let Some(t) = traits.get(&id.py_str()) else { continue };
            let icon = icon_of(t.get("icon")).to_lowercase();
            if !icon.is_empty() && !kit.iter().any(|k| k[1] == "trait" && k[2] == id.py_str()) {
                kit_art.insert(icon.clone(), SKILL_SIZE);
                kit.push([icon, "trait".into(), id.py_str(), t.get("name").py_str(), String::new()]);
            }
        }
    }
    kits.sort_keys();
    let mut item_icons: IndexSet<String> = IndexSet::new();
    let mut item_names: Vec<(String, Value)> = Vec::new();
    let held: std::collections::HashSet<String> = table(&mut pm, "core_carry_data").unwrap_or_default().into_iter().map(|(id, _)| id.py_str()).collect();
    for (id, r) in table(&mut pm, "item_data").unwrap_or_default() {
        let icon = icon_of(r.get("icon")).to_lowercase();
        if held.contains(&id.py_str()) && !icon.is_empty() {
            kit_art.insert(icon.clone(), HEAD_SIZE);
            if item_icons.insert(icon.clone()) {
                item_names.push((icon, r.get("itemName").clone()));
            }
        }
    }
    // what they are called, in each language that the game's own font at hand can write (gamefont.rs)
    let mut held_names = serde_json::Map::new();
    let mut names_of_kits: Vec<(&str, serde_json::Map<String, J>)> = Vec::new();
    for l in LANGS.iter().filter(|l| matches!(l.script, Script::Latin | Script::Cyrillic)) {
        let Ok(text) = GameText::open_lang(&pm_path, l.code) else { continue };
        let of = |v: &Value| text.en(v).ok().map(|n| n.trim().to_string()).filter(|n| !n.is_empty());
        // (an item without a name in the game's text isn't told: its picture alone doesn't do)
        let names: serde_json::Map<String, J> = item_names.iter().filter_map(|(icon, id)| Some((icon.clone(), J::String(of(id)?)))).collect();
        if !names.is_empty() {
            held_names.insert(l.code.into(), names.into());
        }
        names_of_kits.push((l.code, kit_names.iter().filter_map(|(id, v)| Some((id.clone(), J::String(of(v)?)))).collect()));
    }
    kit_art.extend(LETTERS.chars().map(|c| (format!("{LETTER_PREFIX}{c}"), SKILL_SIZE)));
    kit_art.extend([PETAL_OFF, PETAL_ON, FULL_STAR].map(|n| (n.to_string(), 0)));
    kit_art.extend(ELEMENTS.map(|e| (format!("{ELEMENT_PREFIX}{e}"), 0)));
    wanted.extend(kit_art.keys().cloned());
    // every Holo-gizmo by name: series id and rarity
    let mut sim_gizmos = serde_json::Map::new();
    let mut gizmo_ids: std::collections::HashMap<String, String> = std::collections::HashMap::new();
    for (id, r) in table(&mut pm, "random_buff_data")? {
        if !matches!(r, Value::Dict(_)) {
            continue;
        }
        let name = en(r.get("buffName"))?;
        gizmo_ids.entry(id.py_str()).or_insert_with(|| name.clone());
        if !name.is_empty() && !r.get("buffSeries").is_none() && !sim_gizmos.contains_key(&name) {
            // buffRarity 0, 1, 2 (weights 10, 5, 4; a Core stacks 3). The 10 and 5 this matched before were the
            // weights, read in place of the rarity from rows whose values are shared (see PmData::cls).
            let rarity = match r.get("buffRarity").as_f64() {
                Some(0.0) => "Normal",
                Some(1.0) => "Uncommon",
                Some(2.0) => "Core",
                _ => "Special",
            };
            sim_gizmos.insert(name, json!([r.get("buffSeries").py_str(), rarity]));
        }
    }
    // a Core taken again is shown by the name of its level (RogueUtils.getBuffNameAndDesc(buffId, count), as the
    // player's gizmo list calls it in ClientPlayerRogueComponent): rogue_buff_level_info[buffId][level] names a
    // rogue_buff_extend row, whose buffName is that level's. Mostly "<name> α" and "<name> - Final", but not always
    // (build 4168523: "Resonance Knuckles Plus" and "Resonance Knuckles Max"). Level name -> [the Core's name, level].
    let mut sim_gizmo_layers = serde_json::Map::new();
    let extend: std::collections::HashMap<String, Value> = table(&mut pm, "rogue_buff_extend").unwrap_or_default().into_iter().map(|(k, v)| (k.py_str(), v)).collect();
    for (id, levels) in table(&mut pm, "rogue_buff_level_info").unwrap_or_default() {
        let (Some(base), Some(levels)) = (gizmo_ids.get(&id.py_str()), levels.as_dict()) else { continue };
        for (level, row) in levels.iter() {
            let (Some(level), Some(r)) = (level.as_f64(), extend.get(&row.py_str())) else { continue };
            let name = en(r.get("buffName"))?;
            if !name.is_empty() && level >= 2.0 {
                sim_gizmo_layers.insert(name, json!([base, level as i64]));
            }
        }
    }
    // the Sim's levels (rogue_difficulty_data, keyed by roguelike_data.levelId, the key of the client cache's
    // pet_team): level id -> [the trial's English name, its recommended level], as Training Details shows them
    let mut sim_levels = serde_json::Map::new();
    for (id, r) in table(&mut pm, "rogue_difficulty_data").unwrap_or_default() {
        let (Ok(name), Some(lv)) = (en(r.get("levelName")), r.get("recommendLv").as_f64()) else { continue };
        if !name.is_empty() {
            sim_levels.insert(id.py_str(), json!([name, lv as i64]));
        }
    }

    // the Profile screen's badges and avatar frames: id -> its picture's name (a moving frame's: its prefab's, its id negative), and its titles
    let mut profile_art: Vec<(i64, &str, String)> = Vec::new();
    for (id, r) in table(&mut pm, "player_badge_data").unwrap_or_default() {
        if let Some(id) = id_of(&id) {
            profile_art.push((id, "badges", icon_of(r.get("icon")).to_lowercase()));
        }
    }
    for (id, r) in table(&mut pm, "player_head_frame_data").unwrap_or_default() {
        let (Some(id), res) = (id_of(&id), icon_of(r.get("res")).to_lowercase()) else { continue };
        if id == crate::profile_marks::NO_FRAME && res.is_empty() {
            continue;
        }
        let id = if MOVING.iter().any(|m| m.0 == res) { -id } else { id };
        profile_art.push((id, "frames", res));
    }
    let parts = |low: &str| MOVING.iter().find(|m| m.0 == low).map(|m| m.1);
    let profile_wanted: IndexSet<String> = profile_art
        .iter()
        .flat_map(|p| parts(&p.2).map_or_else(|| vec![p.2.clone()], |all| all.iter().map(|x| x.0.to_string()).collect()))
        .filter(|p| !p.is_empty())
        .collect();
    wanted.extend(profile_wanted.iter().cloned());
    let titles: Vec<J> = table(&mut pm, "show_title_data")
        .unwrap_or_default()
        .iter()
        .filter_map(|(id, r)| Some(json!([id_of(id)?, r.get("titleType").as_i64()?, r.get("titleText").as_i64()? & 0xffff_ffff])))
        .collect();

    let shipped: Vec<PathBuf> = bundles::shipped(&game)
        .into_iter()
        .filter(|p| {
            let n = p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
            BUFF_PREFIXES.iter().chain(HEAD_PREFIXES).chain(FADE_PREFIXES).chain(BADGE_PREFIXES).any(|pre| n.starts_with(pre)) || patch_png(&n)
        })
        .collect();
    let patches = bundles::cached(&game);
    // lower name -> (picture, file time); the newest file wins
    let mut art: IndexMap<String, (Image, f64)> = IndexMap::new();
    for f in shipped.iter().chain(&patches) {
        let Ok(env) = Env::load(&[f]) else { continue };
        let stamp = mtime(f);
        let sprites: Vec<Obj> = env.objects().filter(|&o| env.class_id(o) == CLASS_SPRITE).collect();
        for o in sprites {
            let low = env.peek_name(o).unwrap_or_default().to_lowercase();
            let fade = low == TEAM_FADE || low == LEAD_FADE;
            let card = low.starts_with(CARD_PREFIX);
            let head = low.starts_with("ui_pethead_");
            if !(wanted.contains(&low) || fade || card || head) || art.get(&low).is_some_and(|a| a.1 >= stamp) {
                continue;
            }
            let Ok(s) = env.read(o) else { continue };
            let Ok(img) = env.sprite_from(o, &s) else { continue };
            let img = if head || fade || card || buff_icons.contains(&low) || skill_icons.contains(&low) || kit_art.contains_key(&low) || profile_wanted.contains(&low) { whole(&s, img) } else { img.convert(Mode::Rgba) };
            art.insert(low, (img, stamp));
        }
    }
    for sub in ["heads", "buffs", "cards"] {
        std::fs::create_dir_all(cache_dir.join(sub)).map_err(|e| e.to_string())?;
    }
    // heads: named by the game's own tables only
    let mut forms: IndexMap<String, (String, String)> = IndexMap::new();
    // the game's name of each form ("Basic Form", "Prismana Form"), by formId; and [id, icon, name, form] of every Aniimo
    let mut form_names: IndexMap<String, String> = IndexMap::new();
    for (id, r) in table(&mut pm, "pet_form_type_data").unwrap_or_default() {
        let name = en(r.get("name"))?;
        if !name.is_empty() {
            form_names.insert(id.py_str(), name);
        }
    }
    let mut form_rows: Vec<[String; 4]> = Vec::new();
    for t in ["pet_prototype_data", "pet_data"] {
        for (pid, r) in table(&mut pm, t)? {
            if !matches!(r, Value::Dict(_)) || !r.get("iconName").truthy() {
                continue;
            }
            let name = en(r.get("name"))?;
            if name.is_empty() {
                continue;
            }
            let icon = r.get("iconName").py_str().split('_').next().unwrap_or("").to_string();
            if r.get("formId").as_f64().is_some_and(|f| f > 0.0)
                && let Some(form) = form_names.get(&r.get("formId").py_str())
            {
                form_rows.push([pid.py_str(), icon.clone(), name.clone(), form.clone()]);
            }
            forms.entry(pid.py_str()).or_insert((icon, name));
        }
    }
    let mut rows: Vec<(&String, &(String, String))> = forms.iter().collect();
    let num = |k: &str| if !k.is_empty() && k.chars().all(|c| c.is_ascii_digit()) { k.parse::<i128>().unwrap_or(0) } else { 0 };
    rows.sort_by_key(|(k, _)| num(k));
    let mut by_icon: IndexMap<String, Vec<(String, String)>> = IndexMap::new();
    for (pid, (icon, name)) in rows {
        by_icon.entry(icon.clone()).or_default().push((pid.clone(), name.clone()));
    }
    let mut heads = serde_json::Map::new();
    let mut head_forms = serde_json::Map::new();
    for (low, (img, _)) in &art {
        let Some(key) = low.strip_prefix("ui_pethead_") else { continue };
        let Some(name) = head_name(key, &by_icon) else { continue };
        let side = img.width.max(img.height);
        let mut sq = Image::new(Mode::Rgba, side, side, &[0, 0, 0, 0]);
        sq.paste(img, ((side - img.width) / 2) as i64, (side - img.height) as i64);
        save(&sq.resize(HEAD_SIZE, HEAD_SIZE, Some(Filter::Lanczos)), cache_dir.join("heads").join(format!("{key}.png")))?;
        if let Some(form) = head_form(key, &name, &form_rows) {
            head_forms.insert(key.to_string(), J::from(form));
        }
        heads.insert(key.to_string(), J::from(name));
    }
    let mut cards = serde_json::Map::new();
    for (low, (img, _)) in &art {
        let Some(key) = low.strip_prefix(CARD_PREFIX) else { continue };
        let Some(name) = head_name(key, &by_icon) else { continue };
        save(&img.resize(CARD_SIZE.0, CARD_SIZE.1, Some(Filter::Lanczos)), cache_dir.join("cards").join(format!("{key}.png")))?;
        cards.insert(key.to_string(), J::from(name));
    }
    let mut buffs = serde_json::Map::new();
    for (k, r) in &buff_rows {
        let low = icon_of(r.get("buffIcon")).to_lowercase();
        let Some((img, _)) = art.get(&low) else { continue };
        save(&img.resize(BUFF_SIZE, BUFF_SIZE, Some(Filter::Lanczos)), cache_dir.join("buffs").join(format!("{low}.png")))?;
        let mut b = serde_json::Map::new();
        b.insert("name".into(), J::from(en(r.get("buffName"))?));
        b.insert("kind".into(), J::from(kind_of(r.get("buffType")).unwrap_or("")));
        b.insert("icon".into(), J::from(low.clone()));
        let lv = r.get("Bufflevel");
        if lv.truthy() {
            let n = lv.as_i64().or_else(|| lv.as_f64().map(|f| f.trunc() as i64)).or_else(|| lv.as_str().and_then(|s| s.trim().parse().ok()));
            b.insert("level".into(), n.map_or(J::Null, J::from));
        }
        buffs.insert(k.py_str(), J::Object(b));
    }
    std::fs::create_dir_all(cache_dir.join("skills")).map_err(|e| e.to_string())?;
    for low in &skill_icons {
        if let Some((img, _)) = art.get(low) {
            save(&img.resize(SKILL_SIZE, SKILL_SIZE, Some(Filter::Lanczos)), cache_dir.join("skills").join(format!("{low}.png")))?;
        }
    }
    std::fs::create_dir_all(cache_dir.join("kit")).map_err(|e| e.to_string())?;
    for (lang, names) in names_of_kits {
        std::fs::write(cache_dir.join("kit").join(format!("names_{lang}.json")), J::from(names).to_string()).map_err(|e| e.to_string())?;
    }
    for (low, size) in &kit_art {
        if let Some((img, _)) = art.get(low) {
            let img = if *size > 0 { img.resize(*size, *size, Some(Filter::Lanczos)) } else { img.clone() };
            save(&img, cache_dir.join("kit").join(format!("{low}.png")))?;
        }
    }
    let skills: Vec<J> = skills
        .iter()
        .filter(|s| art.contains_key(&s.4))
        .map(|(who, kind, id, name, icon)| json!({ "aniimo": who, "kind": kind, "id": id, "name": name, "icon": icon }))
        .collect();
    for (kind, low) in FADES {
        if let Some((img, _)) = art.get(low) {
            save(&img.split().swap_remove(3), cache_dir.join(format!("{kind}_fade.png")))?;
        }
    }
    std::fs::create_dir_all(cache_dir.join("sim")).map_err(|e| e.to_string())?;
    let mut sim_out = serde_json::Map::new();
    for (sid, s) in &sim {
        let mut entry = serde_json::Map::new();
        for k in ["name", "core", "transform"] {
            if let Some(v) = s.get(k).filter(|v| !v.is_empty()) {
                entry.insert(k.into(), J::from(v.clone()));
            }
        }
        for part in ["series", "core", "transform"] {
            let Some((img, _)) = s.get(format!("{part}_icon").as_str()).and_then(|low| art.get(low)) else { continue };
            let mut img = img.clone();
            if part == "transform" {
                // the head end of a tall portrait, as the round frame shows it
                img = img.crop_i(0, 0, img.width as i64, img.width.min(img.height) as i64);
            }
            save(&img.thumbnail_filter(SIM_SIZE, SIM_SIZE, Filter::Lanczos), cache_dir.join("sim").join(format!("{part}_{sid}.png")))?;
            entry.insert(format!("{part}_art"), J::Bool(true));
        }
        sim_out.insert(sid.clone(), J::Object(entry));
    }
    let mut profile = serde_json::Map::new();
    for (sub, size) in [("badges", BADGE_SIZE), ("frames", FRAME_SIZE)] {
        std::fs::create_dir_all(cache_dir.join(sub)).map_err(|e| e.to_string())?;
        let (mut there, mut missing) = (Vec::new(), Vec::new());
        for (id, _, low) in profile_art.iter().filter(|p| p.1 == sub) {
            let of = |name: &str| art.get(name).map(|a| &a.0);
            let Some(img) = parts(low).map_or_else(|| of(low).cloned(), |all| at_rest(all, of)) else {
                missing.push(*id);
                continue;
            };
            save(&img.resize(size, size, Some(Filter::Box)), cache_dir.join(sub).join(format!("{id}.png")))?;
            there.push(*id);
        }
        profile.insert(sub.into(), json!(there));
        profile.insert(format!("{sub}_missing"), json!(missing));
    }
    profile.insert("titles".into(), J::from(titles));
    // the Special Offerings on offer in each Interlink week: tells apart offerings that share an icon
    let offer_pools: J = alogs_gamedata::gamedata::read_offer_pools(&mut pm).ok().and_then(|v| serde_json::from_str(&v.json_dumps()).ok()).unwrap_or_else(|| json!({}));
    let ok = !heads.is_empty() && !buffs.is_empty();
    let meta = json!({
        "version": CACHE_VERSION, "build": bundles::build(&game), "heads": heads, "head_forms": head_forms, "cards": cards, "buffs": buffs, "sim": sim_out,
        "team_fade": art.contains_key(TEAM_FADE), "lead_fade": art.contains_key(LEAD_FADE), "sim_gizmos": sim_gizmos, "sim_gizmo_layers": sim_gizmo_layers,
        "sim_levels": sim_levels, "offer_pools": offer_pools, "skills": skills, "profile": profile, "kits": kits, "held_items": item_icons, "held_names": held_names,
    });
    std::fs::write(cache_dir.join("icons.json"), meta.to_string()).map_err(|e| e.to_string())?;
    Ok(ok)
}
