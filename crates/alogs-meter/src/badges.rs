//! The Badges of the Character screen, for the player's checklist: which badges a character has, and at which level.

use alogs_gamedata::gamewords::{GameText, xdf_of};
use alogs_gamedata::whole::Whole;
use alogs_pil::Image;
use alogs_pyval::Value;
use alogs_reader::badges::{Badge, Badges, Case, Level, PATHS};
use alogs_reader::game_art;
use alogs_reader::journal::plain;
use std::collections::{HashMap, HashSet};
use std::path::Path;

/// The bundles that hold the badges' pictures.
const ART: [&str; 1] = ["ar_xgui_icon_person"];
/// The words on the Character screen's tabs, by the game's names of them.
const TABS: [&str; 3] = ["PERSONAL_TAB_0", "PERSONAL_TAB_BADGE", "PERSONAL_TAB_1"];
/// A badge that nobody can get asks for something that never happens.
const NEVER: (i64, i64) = (8, -1);

/// The badges as the game's own files have them. `icons`: the folder with the small pictures aLogs keeps of them.
pub fn read(pm: &Path, lang: &str, player_log: &Path, icons: &Path) -> Result<Badges, String> {
    let data = Whole::open(pm).map_err(|e| e.to_string())?;
    let text = GameText::from_xdf(&xdf_of(pm).ok_or("the game's words aren't there")?, lang)?;
    let mut badges = badges_of(&|name| data.table(name), &|id| text.get(id).map(str::to_string))?;
    let names: HashSet<String> = badges.1.values().cloned().collect();
    let art = game_art::named(Some(player_log), &ART, &names)?;
    let small = |id: i64| Image::open_png(&icons.join("badges").join(format!("{id}.png")));
    for level in badges.0.paths.iter_mut().flatten().flat_map(|c| c.big.iter_mut().chain(c.badges.iter_mut())).flat_map(|b| b.levels.iter_mut()) {
        level.art = badges.1.get(&level.id).and_then(|name| art.get(name).cloned());
        if level.art.is_none() {
            (level.art, level.loose) = (small(level.id), true);
        }
    }
    Ok(badges.0)
}

/// Its tables, and the name of each badge's picture.
fn badges_of(table: &dyn Fn(&str) -> Option<Value>, word: &dyn Fn(u32) -> Option<String>) -> Result<(Badges, HashMap<i64, String>), String> {
    let get = |name: &str| table(name).ok_or_else(|| format!("{name} can't be read"));
    let (paths, groups, all, strings) = (get("player_badge_main_type_map")?, get("player_badge_group_map")?, get("player_badge_data")?, get("gamestring_config_data")?);
    let row = |t: &Value, id: i64| t.as_dict().and_then(|d| d.get(&Value::Int(id)).cloned()).unwrap_or(Value::None);
    let numbered = |v: &Value| -> Vec<(i64, Value)> {
        let mut all: Vec<(i64, Value)> = v.as_dict().into_iter().flat_map(|d| d.iter()).filter_map(|(k, v)| Some((k.as_i64()?, v.clone()))).collect();
        all.sort_by_key(|r| r.0);
        all
    };
    let mut names = HashMap::new();
    let mut badge = |group: i64| -> Badge {
        let levels = numbered(&row(&groups, group)).into_iter().filter_map(|(_, id)| {
            let id = id.as_i64()?;
            let of = row(&all, id);
            names.insert(id, game_art::name_of(of.get("icon").as_str()?));
            Some(Level { id, art: None, loose: false, prismatic: of.get("quality").as_i64() == Some(4) })
        }).collect();
        Badge { levels }
    };
    let mut out = Badges::default();
    for (path, boxes) in numbered(&paths) {
        let Some(path) = usize::try_from(path - 1).ok().filter(|p| *p < PATHS) else { continue };
        for (_, b) in numbered(&boxes) {
            // ("$UI_Node_Personal_Badge_Box0.prefab")
            let kind = b.get("resPath").as_str().and_then(|p| p.rsplit_once("Box")?.1.split('.').next()?.parse().ok()).ok_or("a box of no known kind")?;
            out.paths[path].push(Case { kind, big: b.get("bigBadgeId").as_i64().map(&mut badge), badges: numbered(b.get("groupIds")).iter().filter_map(|g| g.1.as_i64()).map(&mut badge).collect() });
        }
    }
    if out.paths.iter().any(Vec::is_empty) {
        return Err("a path has no box".into());
    }
    let string = |key: &str| strings.as_dict().and_then(|d| d.get(&Value::Str(key.into()))).and_then(|s| s.get("desc").as_i64()).and_then(|id| word((id & 0xffff_ffff) as u32)).map(|t| plain(&t)).ok_or_else(|| format!("{key} isn't there"));
    for (tab, key) in out.tabs.iter_mut().zip(TABS) {
        *tab = string(key)?;
    }
    Ok((out, names))
}

/// Can this badge be had at all?
pub fn gettable(of: &Value) -> bool {
    let first = of.get("condition").as_dict().and_then(|d| d.values().next().cloned()).unwrap_or(Value::None);
    let number = |k: i64| first.as_dict().and_then(|d| d.get(&Value::Int(k)).and_then(Value::as_i64));
    number(1).zip(number(2)) != Some(NEVER)
}
