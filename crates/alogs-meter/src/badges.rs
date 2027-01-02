//! The Badges of the Character screen, for the player's checklist: which badges a character has, and at which level.

use crate::badge_walk::{self as walk, Up, Walk};
use crate::badge_notice::Noticed;
use crate::lists::{Act, Found, Seen, Stop, Way};
use crate::aniimo_page::page_of;
use alogs_capture::win;
use alogs_gamedata::gamewords::{GameText, xdf_of};
use alogs_gamedata::whole::Whole;
use alogs_pil::Image;
use alogs_pyval::Value;
use alogs_reader::aniilog_pages::{self, Kind};
use alogs_reader::badge_notice::{METALS, Pictures};
use alogs_reader::badges::{self as pages, Badge, Badges, Case, Level, PATHS, Ready};
use alogs_reader::game_art;
use alogs_reader::journal::{Sheet, plain};
use alogs_reader::names::NameReader;
use std::collections::{BTreeSet, HashMap, HashSet};
use std::path::Path;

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
    let art = game_art::named(Some(player_log), &names)?;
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
            Some(Level { id, art: None, loose: false, prismatic: of.get("quality").as_i64() == Some(4), never: !gettable(&of) })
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

/// What the game's notice of a new badge can say, each level with its picture: none may be missing, or its notice could be taken for
/// one of another that is much like it.
pub fn noticed(pm: &Path, lang: &str, player_log: &Path) -> Result<(Vec<Noticed>, Pictures), String> {
    let data = Whole::open(pm).map_err(|e| e.to_string())?;
    let text = GameText::from_xdf(&xdf_of(pm).ok_or("the game's words aren't there")?, lang)?;
    let (all, names) = noticed_of(&|name| data.table(name), &|id| text.get(id).map(str::to_string))?;
    let plate = |metal: &str| format!("ui_icon_badge_hudquality_{metal}");
    let plates = PLATES.map(plate);
    let wanted: HashSet<String> = names.values().chain(&plates).cloned().collect();
    let art = game_art::named(Some(player_log), &wanted)?;
    let plates = plates.each_ref().map(|p| art.get(p).cloned());
    let [Some(a), Some(b), Some(c), Some(d)] = plates else { return Err("the notice's plates aren't there".into()) };
    let pictures = Pictures::of(all.iter().filter_map(|n| Some((n.id, n.metal, art.get(names.get(&n.id)?)?))), &[a, b, c, d]);
    if pictures.len() != all.len() {
        return Err(format!("{} of {} pictures", pictures.len(), all.len()));
    }
    Ok((all, pictures))
}

/// The plates of the metals, as their pictures are called.
const PLATES: [&str; METALS] = ["copper", "silver", "gold", "rainbow"];

/// Each level of each badge, and the names of their pictures.
fn noticed_of(table: &dyn Fn(&str) -> Option<Value>, word: &dyn Fn(u32) -> Option<String>) -> Result<(Vec<Noticed>, HashMap<i64, String>), String> {
    let (badges, names) = badges_of(table, word)?;
    let all = table("player_badge_data").ok_or("player_badge_data can't be read")?;
    let of = |id: i64| all.as_dict().and_then(|d| d.get(&Value::Int(id)).cloned()).unwrap_or(Value::None);
    let mut out: Vec<Noticed> = vec![];
    for (path, badge) in badges.paths.iter().enumerate().flat_map(|(p, boxes)| boxes.iter().flat_map(Case::all).map(move |b| (p, b))) {
        for (n, level) in badge.levels.iter().enumerate() {
            let its = of(level.id);
            let metal = its.get("quality").as_i64().and_then(|q| usize::try_from(q - 1).ok()).filter(|m| *m < METALS).ok_or("a badge of no known metal")?;
            let name = its.get("name").as_i64().and_then(|id| word((id & 0xffff_ffff) as u32)).map(|t| plain(&t)).unwrap_or_default();
            out.push(Noticed { id: level.id, metal, name, path, ticks: ticks(&badge.levels[..=n]) });
        }
    }
    Ok((out, names))
}

/// Every level is a tick of its own: who has a badge in gold had it in bronze and silver before.
fn ticks(levels: &[Level]) -> Vec<String> {
    levels.iter().map(|l| format!("badge:{}", l.id)).collect()
}

/// Can this badge be had at all?
fn gettable(of: &Value) -> bool {
    let first = of.get("condition").as_dict().and_then(|d| d.values().next().cloned()).unwrap_or(Value::None);
    let number = |k: i64| first.as_dict().and_then(|d| d.get(&Value::Int(k)).and_then(Value::as_i64));
    number(1).zip(number(2)) != Some(NEVER)
}

// ---- as one of the lists that are gone through (lists.rs)

/// The paths in the file, as the app's page has them.
pub(crate) const NAMES: [&str; PATHS] = ["twining", "victory", "discovery", "splendor", "keepsakes"];
/// The game's key for the Character screen, unless the player changed it: I.
pub(crate) const KEY: u16 = 0x49;
const TAB: usize = 1;

pub struct BadgeWay {
    badges: Badges,
    ready: Ready,
    letters: NameReader,
    walk: Walk,
    up: Up,
    sheet: Option<Sheet>,
}

impl BadgeWay {
    pub fn load(pm: &Path, lang: &str, fonts: &Path, player_log: &Path) -> Result<BadgeWay, String> {
        let icons = fonts.with_file_name("icons");
        let badges = read(pm, lang, player_log, &icons)?;
        let letters = crate::journal::letters(fonts, player_log, badges.tabs.iter().map(String::as_str))?;
        Ok(BadgeWay::new(badges, letters))
    }

    pub fn new(badges: Badges, letters: NameReader) -> BadgeWay {
        BadgeWay { ready: Ready::of(&badges), badges, letters, walk: Walk::new(0.0, [0; PATHS]), up: Up::Nothing, sheet: None }
    }

    fn look(&self, im: &Image, s: &Sheet) -> Option<Up> {
        if let Some(p) = pages::page(im, s, &self.ready) {
            return Some(Up::Page(p));
        }
        pages::open_tab(im, s, &self.badges.tabs, &self.letters).filter(|t| *t != TAB).map(|_| Up::OtherTab)
    }
}

impl Way for BadgeWay {
    fn begin(&mut self, now: f64) {
        self.walk = Walk::new(now, std::array::from_fn(|p| self.badges.paths[p].len()));
    }

    fn see(&mut self, im: &Image) -> Option<Seen> {
        let sheets = Sheet::of((im.width, im.height));
        let found = sheets.iter().find_map(|s| Some((self.look(im, s)?, *s)));
        let menu = || page_of(im).is_some_and(|p| aniilog_pages::kind(im, &p) == Some(Kind::Menu));
        let (up, s) = match found {
            Some(f) => f,
            None => (if menu() { Up::Menu } else { Up::Nothing }, *sheets.first()?),
        };
        let seen = Seen { up: !matches!(up, Up::Nothing | Up::Menu), rest: pages::rest_at(&s) };
        (self.up, self.sheet) = (up, Some(s));
        Some(seen)
    }

    fn step(&mut self, now: f64) -> Act {
        let Some(s) = self.sheet else { return Act::Wait };
        match self.walk.step(&self.up, now) {
            walk::Act::Wait => Act::Wait,
            walk::Act::Tab => Act::Click(pages::tab_at(&s, TAB)),
            walk::Act::Path(p) => Act::Click(pages::path_at(&s, p)),
            walk::Act::Arrow(behind) => Act::Click(pages::arrow_at(&s, behind)),
            walk::Act::Shortcut => Act::Key(KEY),
            walk::Act::Escape => Act::Key(win::VK_ESCAPE),
            walk::Act::End(e) => Act::End(match e {
                walk::Stop::Done => Stop::Done,
                walk::Stop::Lost => Stop::Lost,
                walk::Stop::Stuck => Stop::Stuck,
                walk::Stop::TimeUp => Stop::TimeUp,
            }),
        }
    }

    fn made(&mut self, now: f64) {
        self.walk.made(now);
    }

    fn rest(&self) -> Option<(f64, f64)> {
        Some(pages::arrow_at(self.sheet.as_ref()?, self.walk.rest()?))
    }

    fn repeats(&self) -> bool {
        self.walk.repeats()
    }

    fn past(&self) -> usize {
        self.walk.past()
    }

    fn parts(&self) -> Vec<(&'static str, Found)> {
        (0..PATHS).filter(|p| self.walk.done[*p] || !self.walk.read[*p].is_empty()).map(|path| {
            let boxes = &self.badges.paths[path];
            let of = boxes.iter().flat_map(Case::all).flat_map(|b| &b.levels).filter(|l| !l.never).count();
            let (mut ids, mut unsure) = (BTreeSet::new(), 0);
            for (i, seen) in &self.walk.read[path] {
                for (badge, s) in boxes[*i].all().zip(seen) {
                    match s {
                        pages::Seen::Level(l) => ids.extend(ticks(&badge.levels[..=*l])),
                        pages::Seen::Unclear => unsure += 1,
                        pages::Seen::Hole => {}
                    }
                }
            }
            (NAMES[path], Found { have: ids.len() + unsure, of: of.max(ids.len() + unsure), ids, unsure })
        }).collect()
    }

    fn says(&self) -> String {
        format!("{} clicks made again, {} times something over the page closed", self.walk.repeated, self.walk.shows)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dict(all: Vec<(Value, Value)>) -> Value {
        Value::Dict(all.into_iter().collect())
    }

    fn row(all: &[(&str, Value)]) -> Value {
        dict(all.iter().map(|(k, v)| (Value::Str((*k).into()), v.clone())).collect())
    }

    fn numbers(all: &[i64]) -> Value {
        dict(all.iter().enumerate().map(|(i, v)| (Value::Int(i as i64 + 1), Value::Int(*v))).collect())
    }

    /// Five paths with one box each; the first one has a badge in three metals, the others one in gold.
    fn table(name: &str) -> Option<Value> {
        let badge = |id: i64, metal: i64| (Value::Int(id), row(&[("icon", Value::Str(format!("$Badge_{id}.png"))), ("quality", Value::Int(metal)), ("name", Value::Int(id * 10))]));
        let case = |group: i64| dict(vec![(Value::Int(1), row(&[("resPath", Value::Str("$UI_Node_Personal_Badge_Box1.prefab".into())), ("groupIds", numbers(&[group]))]))]);
        Some(match name {
            "player_badge_main_type_map" => dict((1..=5).map(|p| (Value::Int(p), case(p))).collect()),
            "player_badge_group_map" => dict((1..=5).map(|g| (Value::Int(g), if g == 1 { numbers(&[11, 12, 13]) } else { numbers(&[g * 10 + 1]) })).collect()),
            "player_badge_data" => dict(vec![badge(11, 1), badge(12, 2), badge(13, 3), badge(21, 3), badge(31, 3), badge(41, 3), badge(51, 3)]),
            "gamestring_config_data" => dict(TABS.iter().map(|t| (Value::Str((*t).into()), row(&[("desc", Value::Int(1))]))).collect()),
            _ => return None,
        })
    }

    #[test]
    fn a_new_level_stands_for_those_before_it() {
        let (all, names) = noticed_of(&table, &|id| Some(format!("name {id}"))).unwrap();
        assert_eq!(all.iter().map(|n| (n.id, n.metal, n.path)).collect::<Vec<_>>(), [(11, 0, 0), (12, 1, 0), (13, 2, 0), (21, 2, 1), (31, 2, 2), (41, 2, 3), (51, 2, 4)]);
        assert_eq!(all[1], Noticed { id: 12, metal: 1, name: "name 120".into(), path: 0, ticks: vec!["badge:11".into(), "badge:12".into()] });
        assert_eq!(all[3].ticks, ["badge:21"]);
        assert_eq!(names[&13], "badge_13");
    }
}
