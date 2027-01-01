//! The Home Index, for the player's checklist: which pieces of the Homeland a character has had.

use alogs_gamedata::gamewords::{GameText, xdf_of};
use alogs_gamedata::whole::Whole;
use alogs_pyval::Value;
use crate::home_walk::{self as walk, PLATES, Up, View, Walk};
use crate::lists::{Act, Found, Seen, Stop, Way};
use alogs_capture::win;
use alogs_pil::Image;
use alogs_reader::home_index::{self as pages, Drawn, Group, Index, PARTS, Piece, Tab};
use alogs_reader::journal::{Sheet, plain};
use alogs_reader::names::NameReader;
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
    let mut goods: std::collections::BTreeSet<i64> = Default::default();
    for (name, set) in [("home_handbook_homeland_data", false), ("home_handbook_product_data", false), ("home_handbook_ornament_set_data", true)] {
        for (id, piece) in numbered(&get(name)?) {
            let Some(group) = number(&piece, "thirdType") else { continue };
            if name == "home_handbook_product_data" {
                goods.insert(group);
            }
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
                Some(Group { name: said(g.get("name")), pieces: pieces.into_iter().filter(|p| p.1 == sets).map(|p| p.3.clone()).collect(), sets, own_page: !goods.contains(&id) })
            }).collect();
            if !groups.is_empty() {
                out.parts[part].push(Tab { name: said(v.get("name")), groups });
            }
        }
    }
    if out.parts.iter().any(Vec::is_empty) { Err("a category has no piece".into()) } else { Ok(out) }
}

/// Its parts in the file, as the app's page has them.
const NAMES: [&str; PARTS] = ["resources", "building", "mutants", "furniture"];
/// The game's key for the Home Index, unless the player changed it: 9. It does something only in the Homeland.
const KEY: u16 = 0x39;

/// The Home Index as one of the lists that are gone through (lists.rs).
pub struct HomeWay {
    index: Index,
    drawn: Drawn,
    letters: NameReader,
    walk: Walk,
    up: Up,
    sheet: Option<Sheet>,
}

impl HomeWay {
    pub fn load(pm: &Path, lang: &str, fonts: &Path, player_log: &Path) -> Result<HomeWay, String> {
        let index = words(pm, lang)?;
        let names = index.parts.iter().flatten().flat_map(|t| &t.groups).flat_map(|g| &g.pieces).map(|p| p.name.as_str());
        let letters = crate::journal::letters(fonts, player_log, names)?;
        Ok(HomeWay::new(index, letters))
    }

    pub fn new(index: Index, letters: NameReader) -> HomeWay {
        HomeWay { index, drawn: Drawn::default(), letters, walk: Walk::new(0.0), up: Up::Nothing, sheet: None }
    }

    fn look(&mut self, im: &Image, s: &Sheet) -> Option<Up> {
        if let Some(c) = pages::covers(im, s, &self.letters) {
            return Some(Up::Covers(c));
        }
        let want = self.walk.want();
        let Some(mut page) = pages::page(im, s, &self.letters) else {
            let (part, (tab, group)) = (want.part?, want.names?);
            let group = &self.index.parts[part][tab].groups[group];
            return pages::own_page(im, s, group, self.walk.opens_card(), &mut self.drawn, &self.letters).map(Up::Own);
        };
        let (mut tab, mut up, mut named) = (None, None, false);
        if let Some(part) = want.part {
            let tabs = &self.index.parts[part];
            tab = pages::open_tab(im, s, tabs.len());
            if let Some(t) = tab {
                if want.up {
                    up = if part == PLATES { Some(0.0) } else { pages::moved_up(im, s, &tabs[t].groups, &self.letters) };
                }
                if let Some((t, g)) = want.names.filter(|w| w.0 == t) {
                    pages::named(im, s, &mut page.cards, (part, t, g), &tabs[t].groups[g], &mut self.drawn, &self.letters);
                    named = true;
                }
            }
        }
        Some(Up::Page(View { page, tab, up, named, end: pages::sign_end(s) }))
    }
}

impl Way for HomeWay {
    fn begin(&mut self, now: f64) {
        self.walk = Walk::new(now);
    }

    fn see(&mut self, im: &Image) -> Option<Seen> {
        let sheets = Sheet::of((im.width, im.height));
        let found = sheets.iter().find_map(|s| Some((self.look(im, s)?, *s)));
        let (up, s) = found.unwrap_or((Up::Nothing, *sheets.first()?));
        // (over the cards the wheel is at hand)
        let seen = Seen { up: up != Up::Nothing, rest: if self.walk.part.is_some() { pages::cards_at(&s) } else { pages::rest_at(&s) } };
        (self.up, self.sheet) = (up, Some(s));
        Some(seen)
    }

    fn step(&mut self, now: f64) -> Act {
        let Some(s) = self.sheet else { return Act::Wait };
        match self.walk.step(&self.up, &self.index, now) {
            walk::Act::Wait => Act::Wait,
            walk::Act::Click(at) => Act::Click(at),
            walk::Act::Tab(i) => Act::Click(pages::tab_at(&s, i, self.walk.part.map_or(1, |p| self.index.parts[p].len()))),
            walk::Act::Group(middle) => Act::Click(pages::group_at(&s, middle)),
            walk::Act::Card(column, top) => {
                let sets = matches!(&self.up, Up::Page(v) if v.page.sets);
                Act::Click(pages::card_at(&s, sets, column, top))
            }
            walk::Act::Groups(by) => Act::Wheel(pages::groups_at(&s), by),
            walk::Act::Cards(by) => Act::Wheel(pages::cards_at(&s), by),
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

    fn repeats(&self) -> bool {
        self.walk.repeats()
    }

    fn past(&self) -> usize {
        self.walk.past()
    }

    fn parts(&self) -> Vec<(&'static str, Found)> {
        let whole = self.walk.found.iter().enumerate().filter_map(|(part, f)| Some((part, f.clone()?)));
        let ticks = |ids: &std::collections::BTreeSet<i64>| ids.iter().map(|id| format!("home:{id}")).collect::<std::collections::BTreeSet<_>>();
        whole.chain(self.walk.partly(&self.index)).flat_map(|(part, f)| {
            let sets = (!f.sets.is_empty()).then(|| ("sets", Found { have: f.sets.len(), of: f.sets.len(), ids: ticks(&f.sets), unsure: 0 }));
            [Some((NAMES[part], Found { have: f.have, of: f.of, ids: ticks(&f.ids), unsure: f.unsure })), sets]
        }).flatten().collect()
    }

    fn says(&self) -> String {
        let open: Vec<String> = self.walk.left.iter().filter_map(|(part, tab, group, n)| { let t = self.index.parts[*part].get(*tab)?; Some(format!("{} > {} {n}", t.name, t.groups.get(*group)?.name)) }).collect();
        format!("{} categories gone through again, {} clicks made again, {} pieces' own pages opened, {} more not told as one; left open: {}", self.walk.again, self.walk.repeated, self.walk.own, self.walk.strange, open.join(", "))
    }
}
