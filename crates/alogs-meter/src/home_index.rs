//! The Home Index, for the player's checklist: which pieces of the Homeland a character has had.

use alogs_gamedata::gamewords::{GameText, xdf_of};
use alogs_gamedata::whole::Whole;
use alogs_pyval::Value;
use alogs_reader::home_index::{Group, Index, PARTS, Piece, Tab};
use alogs_reader::journal::plain;
use std::path::Path;

/// The game's numbers of the categories that are gone through. (The season's own page, 3, shows pieces of the others again.)
const CATEGORIES: [i64; PARTS] = [1, 2, 4, 5];

/// The Home Index as the game's own files have it, in the game's language.
pub fn words(pm: &Path, lang: &str) -> Result<Index, String> {
    let data = Whole::open(pm).map_err(|e| e.to_string())?;
    let text = GameText::from_xdf(&xdf_of(pm).ok_or("the game's words aren't there")?, lang)?;
    index_of(&|name| data.table(name), &|id| text.get(id).map(str::to_string))
}

/// Its tables: category > tab > group > piece. A group's pieces stand as the game puts them: the finer ones first, then by their
/// own number in the list.
fn index_of(table: &dyn Fn(&str) -> Option<Value>, word: &dyn Fn(u32) -> Option<String>) -> Result<Index, String> {
    let get = |name: &str| table(name).ok_or_else(|| format!("{name} can't be read"));
    let (tabs, groups, items, sets) = (get("home_handbook_category_lv2_data")?, get("home_handbook_category_lv3_data")?, get("item_data")?, get("compose_furniture_data")?);
    let said = |id: &Value| id.as_i64().and_then(|id| word((id & 0xffff_ffff) as u32)).map(|t| plain(&t)).unwrap_or_default();
    let row = |t: &Value, id: i64| t.as_dict().and_then(|d| d.get(&Value::Int(id)).cloned()).unwrap_or(Value::None);
    let numbered = |v: &Value| -> Vec<(i64, Value)> { v.as_dict().into_iter().flat_map(|d| d.iter()).filter_map(|(k, v)| Some((k.as_i64()?, v.clone()))).collect() };
    let number = |v: &Value, key: &str| v.get(key).as_i64();
    // (group, whole set, its order, piece)
    let mut all: Vec<(i64, bool, (i64, i64, i64), Piece)> = vec![];
    for (name, set) in [("home_handbook_homeland_data", false), ("home_handbook_product_data", false), ("home_handbook_ornament_set_data", true)] {
        for (id, piece) in numbered(&get(name)?) {
            let Some(group) = number(&piece, "thirdType") else { continue };
            let of = row(if set { &sets } else { &items }, id);
            let (name, fine) = if set { (said(of.get("name")), 0) } else { (said(of.get("itemName")), number(&of, "quality").unwrap_or(1)) };
            let sort = if set { number(&of, "sortId").or(number(&piece, "sortId")) } else { number(&piece, "sortId") }.unwrap_or(id);
            all.push((group, set, (-fine, sort, id), Piece { id, name }));
        }
    }
    all.sort_by_key(|p| (p.0, !p.1, p.2));
    let sorted = |t: &Value, key: &str, of: i64| {
        let mut found: Vec<(i64, i64, Value)> = numbered(t).into_iter().filter(|(_, v)| number(v, key) == Some(of)).map(|(id, v)| (number(&v, "sortId").unwrap_or(id), id, v)).collect();
        found.sort_by_key(|f| (f.0, f.1));
        found
    };
    let mut out = Index::default();
    for (part, category) in CATEGORIES.iter().enumerate() {
        for (_, tab, v) in sorted(&tabs, "firstType", *category) {
            let groups: Vec<Group> = sorted(&groups, "secondType", tab).into_iter().filter_map(|(_, id, g)| {
                let pieces: Vec<&(i64, bool, (i64, i64, i64), Piece)> = all.iter().filter(|p| p.0 == id).collect();
                let sets = pieces.first()?.1;
                Some(Group { name: said(g.get("name")), pieces: pieces.into_iter().filter(|p| p.1 == sets).map(|p| p.3.clone()).collect(), sets })
            }).collect();
            if !groups.is_empty() {
                out.parts[part].push(Tab { name: said(v.get("name")), groups });
            }
        }
    }
    if out.parts.iter().any(Vec::is_empty) { Err("a category has no piece".into()) } else { Ok(out) }
}
