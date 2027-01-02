//! The wardrobe, for the checklist: which clothes, accessories and hairstyles a player has. Nothing is put on or taken off.

use crate::aniimo_page::page_of;
use crate::gallery_walk::{self as walk, Order, Up, Walk};
use crate::lists::{Act, Found, Seen, Stop, Way};
use alogs_capture::win;
use alogs_gamedata::whole::Whole;
use alogs_pil::Image;
use alogs_pyval::Value;
use alogs_reader::aniilog_pages::{self, Kind};
use alogs_reader::gallery::{Album, Cell, What, look};
use alogs_reader::game_art;
use alogs_reader::journal::{End, Sheet, Side};
use alogs_reader::wardrobe::{self as pages, ACCESSORY, BOTTOM, CLOTHING, FASHION, GRID, HAIR, HANDS, Page, SHOES, SOCKS, TOP};
use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::path::Path;

/// The game's numbers of the two bodies a character can have: each sees only what is made for it.
const BODIES: [i64; 2] = [11, 21];
/// The kinds of things in the game's table.
const ACCESSORIES: i64 = 1;
const CLOTHES: i64 = 2;
const HAIRS: i64 = 3;
const EFFECTS: i64 = 5;
/// Where the lights under the feet are worn.
const FEET: i64 = 201;
/// Hairstyles that everyone has from the start and that are on the checklist all the same.
const KEPT: [i64; 7] = [1_107_211, 1_107_311, 1_107_411, 1_207_111, 1_207_211, 1_207_311, 1_207_411];

/// One list of the wardrobe: where it is, and for each of the two bodies what can stand in it.
pub struct List {
    pub tab: usize,
    pub section: Option<usize>,
    /// The part of the checklist it belongs to.
    pub part: usize,
    /// Its first place is for wearing none.
    none: bool,
    bodies: [(Album, Vec<Vec<String>>); 2],
}

pub struct Wardrobe {
    pub lists: Vec<List>,
}

/// One thing of a list: its picture, and the ticks it is. In a list they stand as the game puts them: the finer ones first, then
/// the higher number.
#[derive(Clone, Debug)]
struct Thing {
    art: String,
    ticks: Vec<String>,
}

pub fn read(pm: &Path, player_log: &Path) -> Result<Wardrobe, String> {
    let data = Whole::open(pm).map_err(|e| e.to_string())?;
    let all = things(&|name| data.table(name))?;
    let names: HashSet<String> = all.iter().flatten().flatten().map(|t| t.art.clone()).filter(|a| !a.is_empty()).collect();
    let art = game_art::named(Some(player_log), &names)?;
    let places = [(CLOTHING, Some(TOP), 0), (CLOTHING, Some(BOTTOM), 0), (CLOTHING, Some(HANDS), 0), (CLOTHING, Some(SOCKS), 0), (CLOTHING, Some(SHOES), 0), (ACCESSORY, None, 1), (HAIR, Some(0), 2), (FASHION, Some(0), 3)];
    let lists = all.into_iter().zip(places).map(|(bodies, (tab, section, part))| {
        let bodies = bodies.map(|things: Vec<Thing>| (Album::of(GRID, things.iter().map(|t| art.get(&t.art))), things.into_iter().map(|t| t.ticks).collect()));
        List { tab, section, part, none: matches!(tab, HAIR | FASHION), bodies }
    }).collect();
    Ok(Wardrobe { lists })
}

/// Its eight lists by the game's tables, for each body: tops, bottoms, hands, socks, shoes, accessories, hairstyles, lights under the feet.
fn things(table: &dyn Fn(&str) -> Option<Value>) -> Result<Vec<[Vec<Thing>; 2]>, String> {
    let get = |name: &str| table(name).ok_or_else(|| format!("{name} can't be read"));
    let (wear, items, pairs, hairs) = (get("appearance_data")?, get("item_data")?, get("appearance_convert_data")?, get("avatar_hair_suit_data")?);
    let row = |t: &Value, id: i64| t.as_dict().and_then(|d| d.get(&Value::Int(id)).cloned()).unwrap_or(Value::None);
    let numbered = |v: &Value| -> BTreeMap<i64, Value> { v.as_dict().into_iter().flat_map(|d| d.iter()).filter_map(|(k, v)| Some((k.as_i64()?, v.clone()))).collect() };
    let values = |v: &Value| -> Vec<i64> { v.as_dict().map_or_else(|| v.as_i64().into_iter().collect(), |d| d.iter().filter_map(|(_, v)| v.as_i64()).collect()) };
    let icon = |id: i64| row(&items, id).get("icon").as_str().map(game_art::name_of).unwrap_or_default();
    let number = |v: &Value, key: &str| v.get(key).as_i64();
    let sorted = |mut things: Vec<(i64, Thing)>| -> Vec<Thing> {
        things.sort_by_key(|(id, _)| (-number(&row(&items, *id), "quality").unwrap_or(0), -id));
        things.into_iter().map(|t| t.1).collect()
    };
    // (shown to everyone who can have it, or only to who has it; 2: to nobody)
    let shown = |v: &Value| number(v, "showStatus").unwrap_or(1) != 2;
    let wear = numbered(&wear);
    // a piece and the one it becomes for the other body are one on the checklist: the lower number. Where one body has two for the other's
    // one (a dress for a top and trousers), each of the two stands for itself, the second one by its own number, and the one is both
    let tick = |id: i64| -> Vec<String> {
        let targets = row(&pairs, id);
        let [first, second] = BODIES.map(|b| targets.get("targets").as_dict().and_then(|d| d.get(&Value::Int(b)).or_else(|| d.get(&Value::Str(b.to_string().into())))).map(&values).unwrap_or_default());
        let (more, fewer) = if second.len() > first.len() { (second, first) } else { (first, second) };
        let mut all: Vec<Vec<i64>> = more.iter().enumerate().map(|(n, m)| match fewer.get(n) {
            Some(f) => vec![*m.min(f), *m.max(f)],
            None => std::iter::once(*m).chain(fewer.last().copied()).collect(),
        }).filter(|pair| pair.contains(&id)).collect();
        if all.is_empty() {
            all.push(vec![id]);
        }
        if all.iter().flatten().any(|i| wear.get(i).and_then(|v| number(v, "initialClaim")) == Some(1)) {
            return vec![];
        }
        let of = |pair: Vec<i64>| pair.into_iter().find(|i| wear.get(i).is_some_and(shown) && row(&items, *i).as_dict().is_some());
        all.into_iter().filter_map(of).collect::<BTreeSet<i64>>().into_iter().map(|i| format!("wear:{i}")).collect()
    };
    let of = |kind: i64, place: Option<i64>| BODIES.map(|body| {
        let there = |v: &Value| place.is_none_or(|p| number(v, "partId") == Some(p) || kind == EFFECTS && values(v.get("points")).contains(&p));
        sorted(wear.iter().filter(|(_, v)| number(v, "type") == Some(kind) && there(v) && values(v.get("body")).contains(&body) && shown(v))
            .map(|(id, _)| (*id, Thing { art: icon(*id), ticks: tick(*id) })).collect())
    });
    // (a hairstyle counts as the player's once all its parts are)
    let hair = numbered(&hairs);
    let hair = BODIES.map(|body| sorted(hair.iter().filter(|(_, v)| values(v.get("body")).contains(&body)).map(|(id, v)| {
        let on = |p: &i64| wear.get(p).is_some_and(|w| number(w, "type") == Some(HAIRS) && number(w, "showStatus") == Some(1) && (number(w, "initialClaim") != Some(1) || KEPT.contains(p))) && row(&items, *p).as_dict().is_some();
        (*id, Thing { art: v.get("icon").as_str().map_or_else(|| icon(*id), game_art::name_of), ticks: values(v.get("appearanceList")).into_iter().filter(on).map(|p| format!("wear:{p}")).collect() })
    }).collect()));
    let all: Vec<[Vec<Thing>; 2]> = [11, 12, 13, 14, 15].into_iter().map(|p| of(CLOTHES, Some(p))).chain([of(ACCESSORIES, None), hair, of(EFFECTS, Some(FEET))]).collect();
    if all.iter().flatten().any(Vec::is_empty) { Err("a list of the wardrobe is empty".into()) } else { Ok(all) }
}

impl Wardrobe {
    /// For tests: how much there is in each list.
    pub fn about(&self) -> String {
        self.lists.iter().map(|l| l.bodies.iter().map(|(a, t)| format!("{} ({} missing, {} ticks)", t.len(), a.missing(), t.iter().flatten().count())).collect::<Vec<_>>().join(" / ")).collect::<Vec<_>>().join("; ")
    }

    /// For tests: every tick there is.
    pub fn ticks(&self) -> BTreeSet<String> {
        self.lists.iter().flat_map(|l| l.bodies.iter().flat_map(|b| b.1.iter().flatten().cloned())).collect()
    }

    /// For tests: which ones of the open list are there, by their place in its order.
    pub fn numbers(&self, im: &Image, s: &Sheet, body: usize) -> Option<(usize, Vec<What>)> {
        let page = pages::page(im, s)?;
        let i = self.lists.iter().position(|l| page.tab == l.tab && (l.section.is_none() || l.section == page.section))?;
        Some((i, look(im, s, &self.lists[i].bodies[body].0)?.iter().map(|c| c.what).collect()))
    }

    /// For tests: what stands on both sides of each unclear one, and what comes nearest to it.
    pub fn open(&self, im: &Image, s: &Sheet, body: usize) -> Vec<String> {
        let Some(page) = pages::page(im, s) else { return vec![] };
        let Some(l) = self.lists.iter().find(|l| page.tab == l.tab && (l.section.is_none() || l.section == page.section)) else { return vec![] };
        let cells = look(im, s, &l.bodies[body].0).unwrap_or_default();
        let name = |i: usize| format!("{i}({})", l.bodies[body].1[i].first().map_or("-", |t| &t[5..]));
        let side = |c: Option<&Cell>| c.map_or("edge".into(), |c| if let What::Have(i) = c.what { name(i) } else { format!("{:?}", c.what) });
        cells.iter().enumerate().filter(|(_, c)| c.what == What::Unknown).map(|(i, c)| {
            let near: Vec<String> = c.near.iter().flatten().map(|(n, d)| format!("{} {d:.1}", name(*n))).collect();
            format!("{} < ? < {}: {}", side(i.checked_sub(1).and_then(|i| cells.get(i))), side(cells.get(i + 1)), near.join(", "))
        }).collect()
    }

    /// For tests: what is open, and what the list there shows.
    pub fn say(&self, im: &Image, s: &Sheet, body: usize) -> String {
        let Some(page) = pages::page(im, s) else { return "nothing of it".into() };
        let Some(l) = self.lists.iter().find(|l| page.tab == l.tab && (l.section.is_none() || l.section == page.section)) else { return format!("{page:?}") };
        let cells: Vec<Cell> = look(im, s, &l.bodies[body].0).unwrap_or_default();
        let told: Vec<String> = cells.iter().map(|c| match c.what { What::Have(i) => l.bodies[body].1[i].first().map_or("-".into(), |t| t[5..].to_string()), What::Locked => "x".into(), What::Unknown => "?".into(), What::Empty => "_".into() }).collect();
        format!("{page:?} {}", told.join(" "))
    }
}

// ---- as one of the lists that are gone through (lists.rs)

/// Its parts in the file, as the app's page has them.
const NAMES: [&str; 4] = ["clothing", "accessories", "hair", "effects"];
/// Appearance in the game's menu.
const MENU_APPEARANCE: (f64, f64) = (3002.0, 1030.0);
/// So many accessories can be worn at once; of everything else one thing.
const WORN: usize = 10;
/// A click that came late must never be made twice: the second one would take off what is worn.
const AGAIN_S: f64 = 6.0;
/// Whose clothes they are: told by so many more of them that are one body's, or after so many pictures.
const SURE: i32 = 8;
const LOOKS: usize = 30;
/// Which section is open has to be clear: so long that may take.
const SECTION_S: f64 = 12.0;

pub struct WardrobeWay {
    wardrobe: Wardrobe,
    walk: Walk,
    up: Up,
    page: Option<Page>,
    /// The page the last click toward a list was made on.
    from: Option<Page>,
    sheet: Option<Sheet>,
    /// Which of the two bodies, once that is clear; what speaks for the first one; and in how many pictures that was looked for.
    body: Option<usize>,
    votes: (i32, usize),
    /// The section can't be told: nothing is clicked. Since when.
    unclear: Option<f64>,
}

impl WardrobeWay {
    pub fn load(pm: &Path, player_log: &Path) -> Result<WardrobeWay, String> {
        Ok(WardrobeWay::new(read(pm, player_log)?))
    }

    pub fn new(wardrobe: Wardrobe) -> WardrobeWay {
        let walk = WardrobeWay::walk(&wardrobe, 0.0);
        WardrobeWay { wardrobe, walk, up: Up::Nothing, page: None, from: None, sheet: None, body: None, votes: (0, 0), unclear: None }
    }

    /// For tests: as if the lists before this one were read already.
    pub fn from_list(&mut self, shelf: usize) {
        self.walk.shelf = shelf;
    }

    fn walk(w: &Wardrobe, now: f64) -> Walk {
        // (the lights under the feet stand by their numbers alone, locked or not)
        let order = |l: &List| Order { worn: usize::from(l.none) + if l.tab == ACCESSORY { WORN } else { 1 }, all: l.bodies.iter().map(|b| b.1.len()).max().unwrap_or(0) };
        let orders = w.lists.iter().map(|l| (l.tab != FASHION).then(|| order(l))).collect();
        Walk::new(w.lists.iter().map(|l| usize::from(l.none)).collect(), now).in_order(orders, AGAIN_S)
    }

    fn list(&self) -> Option<&List> {
        self.wardrobe.lists.get(self.walk.shelf)
    }

    /// What the wanted list shows, once it is clear whose clothes these are.
    fn cells(&mut self, im: &Image, s: &Sheet) -> Option<Vec<Cell>> {
        let list = self.wardrobe.lists.get(self.walk.shelf)?;
        if self.body.is_none() {
            let has = |b: usize| look(im, s, &list.bodies[b].0).unwrap_or_default().iter().filter(|c| matches!(c.what, What::Have(_))).count() as i32;
            self.votes = (self.votes.0 + has(0) - has(1), self.votes.1 + 1);
            if self.votes.0.abs() >= SURE || self.votes.1 >= LOOKS {
                self.body = Some(usize::from(self.votes.0 < 0));
            }
        }
        look(im, s, &list.bodies[self.body?].0)
    }

    /// The next click toward the wanted list. None: there is none that is safe.
    fn toward(&self, s: &Sheet) -> Option<(f64, f64)> {
        let (list, page) = (self.list()?, self.page?);
        if page.tab != list.tab {
            return Some(pages::tab_at(s, list.tab));
        }
        list.section.filter(|wanted| page.section.is_some_and(|open| open != *wanted)).map(|wanted| pages::section_at(s, wanted))
    }
}

impl Way for WardrobeWay {
    fn begin(&mut self, now: f64) {
        self.walk = WardrobeWay::walk(&self.wardrobe, now);
        (self.body, self.votes, self.unclear, self.from) = (None, (0, 0), None, None);
    }

    fn see(&mut self, im: &Image) -> Option<Seen> {
        let sheets = Sheet::of((im.width, im.height));
        let found = sheets.iter().find_map(|s| Some((pages::page(im, s)?, *s)));
        let s = found.map_or(*sheets.first()?, |f| f.1);
        let page = found.map(|f| f.0);
        let wanted = self.list().map(|l| (l.tab, l.section));
        self.up = match page {
            Some(p) if wanted.is_some_and(|(tab, section)| p.tab == tab && (section.is_none() || p.section == section)) => Up::Shelf(self.cells(im, &s)),
            Some(_) => Up::Elsewhere,
            None if page_of(im).is_some_and(|p| aniilog_pages::kind(im, &p) == Some(Kind::Menu)) => Up::Menu,
            None => Up::Nothing,
        };
        // What is worn stands first, and of clothes one thing at most is worn in a place: that one in the first place says that the list
        // is at its upper end. So does the place for none.
        self.walk.at_top = if let (Up::Shelf(Some(cells)), Some(l)) = (&self.up, self.list())
            && let [first, second, ..] = &cells[..]
        {
            (first.row, first.column) == (0, 0) && if l.none { first.what == What::Empty && matches!(second.what, What::Have(_)) } else { l.tab == CLOTHING && pages::worn(im, &s, first.y) }
        } else {
            false
        };
        (self.page, self.sheet) = (page, Some(s));
        Some(Seen { up: page.is_some(), rest: GRID.beside(&s) })
    }

    fn step(&mut self, now: f64) -> Act {
        let Some(s) = self.sheet else { return Act::Wait };
        // the wanted tab is open, but which of its sections isn't clear: nothing is clicked then
        if self.up == Up::Elsewhere && self.toward(&s).is_none() {
            return if now - *self.unclear.get_or_insert(now) > SECTION_S { Act::End(Stop::Stuck) } else { Act::Wait };
        }
        self.unclear = None;
        let new = self.page.is_some() && self.from.is_some() && self.page != self.from;
        if new {
            self.from = None;
        }
        match self.walk.step(&self.up, new, now) {
            walk::Act::Wait => Act::Wait,
            walk::Act::Menu => Act::Click(s.at((Side::Right, End::Top), MENU_APPEARANCE.0, MENU_APPEARANCE.1)),
            walk::Act::Toward => {
                self.from = self.page;
                self.toward(&s).map_or(Act::Wait, Act::Click)
            }
            walk::Act::Wheel(by) => Act::Wheel(GRID.beside(&s), by),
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

    fn repeats(&self) -> bool {
        self.walk.repeats()
    }

    fn past(&self) -> usize {
        self.walk.past()
    }

    fn parts(&self) -> Vec<(&'static str, Found)> {
        let body = self.body.unwrap_or(0);
        let mut parts: BTreeMap<usize, Found> = BTreeMap::new();
        for (list, read) in self.wardrobe.lists.iter().zip(&self.walk.read).take(self.walk.shelf + 1) {
            let f = parts.entry(list.part).or_default();
            f.ids.extend(read.has.iter().filter_map(|i| list.bodies[body].1.get(*i)).flatten().cloned());
            f.unsure += read.unsure;
        }
        parts.into_iter().filter(|(_, f)| !f.ids.is_empty() || f.unsure > 0).map(|(part, f)| (NAMES[part], Found { have: f.ids.len() + f.unsure, of: 0, ..f })).collect()
    }

    fn says(&self) -> String {
        let lists: Vec<String> = self.walk.read.iter().map(|r| format!("{} ({} unclear)", r.has.len(), r.unsure)).collect();
        format!("its eight lists for body {:?}: {}; {} clicks made again", self.body, lists.join(", "), self.walk.repeated)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A table of the game: its keys are numbers.
    fn table(text: &str) -> Value {
        fn numbered(v: Value) -> Value {
            match v {
                Value::Dict(d) => Value::Dict(d.iter().map(|(k, v)| (k.as_str().and_then(|k| k.parse().ok()).map_or(k.clone(), Value::Int), numbered(v.clone()))).collect()),
                v => v,
            }
        }
        numbered(Value::json_loads(text).expect("a table"))
    }

    /// The tick of a pair is the lower number; where a body has two for the other's one, each of the two has its own, and the one is both.
    #[test]
    fn what_a_piece_ticks() {
        let wear = |id: i64, kind: i64, part: i64, body: i64| format!(r#""{id}": {{"type": {kind}, "partId": {part}, "body": {body}, "points": {{"1": 201}}}}"#);
        // (a dress for a top and trousers; two earrings for one; a hat for a hat; and something in each of the other lists)
        let pieces = [(711, 2, 11, 11), (721, 2, 11, 21), (722, 2, 12, 21), (815, 1, 1, 11), (816, 1, 1, 11), (826, 1, 1, 21), (817, 1, 1, 11), (827, 1, 1, 21), (712, 2, 12, 11), (713, 2, 13, 11), (723, 2, 13, 21), (714, 2, 14, 11),
            (724, 2, 14, 21), (715, 2, 15, 11), (725, 2, 15, 21), (911, 5, 0, 11), (921, 5, 0, 21), (1101, 3, 21, 11), (1201, 3, 21, 21)];
        let pair = |a: &[i64], b: &[i64]| {
            let side = |s: &[i64]| s.iter().enumerate().map(|(i, id)| format!(r#""{}": {id}"#, i + 1)).collect::<Vec<_>>().join(", ");
            a.iter().chain(b).map(|id| format!(r#""{id}": {{"targets": {{"11": {{{}}}, "21": {{{}}}}}}}"#, side(a), side(b))).collect::<Vec<_>>().join(", ")
        };
        let all = things(&|name| Some(table(&match name {
            "appearance_data" => format!("{{{}}}", pieces.map(|(id, kind, part, body)| wear(id, kind, part, body).replace(r#""type": 3"#, r#""showStatus": 1, "type": 3"#)).join(", ")),
            "item_data" => format!("{{{}}}", pieces.map(|p| format!(r#""{}": {{"icon": "x/{}.png", "quality": 3}}"#, p.0, p.0)).join(", ")),
            "appearance_convert_data" => format!("{{{}, {}, {}}}", pair(&[711], &[721, 722]), pair(&[815, 816], &[826]), pair(&[817], &[827])),
            "avatar_hair_suit_data" => r#"{"1": {"body": 11, "icon": "x/a.png", "appearanceList": {"1": 1101}}, "2": {"body": 21, "icon": "x/b.png", "appearanceList": {"1": 1201}}}"#.to_string(),
            name => panic!("{name}"),
        }))).unwrap();
        let ticks = |art: &str| all.iter().flatten().flatten().find(|t| t.art.contains(art)).unwrap_or_else(|| panic!("no {art}")).ticks.join(" ");
        assert_eq!((ticks("711").as_str(), ticks("721").as_str(), ticks("722").as_str()), ("wear:711 wear:722", "wear:711", "wear:722"));
        assert_eq!((ticks("815").as_str(), ticks("816").as_str(), ticks("826").as_str()), ("wear:815", "wear:816", "wear:815 wear:816"));
        assert_eq!((ticks("817").as_str(), ticks("827").as_str(), ticks("712").as_str()), ("wear:817", "wear:817", "wear:712"));
    }
}
