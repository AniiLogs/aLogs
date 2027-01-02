//! The Home Index, for the player's checklist: which pieces of the Homeland a character has had.

use crate::gallery_walk::in_order;
use alogs_gamedata::gamewords::{GameText, xdf_of};
use alogs_gamedata::whole::Whole;
use alogs_pyval::Value;
use crate::home_walk::{self as walk, PLATES, Up, View, Walk};
use crate::lists::{Act, Found, Seen, Stop, Way};
use alogs_capture::win;
use alogs_pil::Image;
use alogs_reader::gallery::{Album, What};
use alogs_reader::game_art;
use alogs_reader::home_index::{self as pages, Card, Drawn, Group, Index, PARTS, Piece, Tab};
use alogs_reader::journal::{Sheet, plain};
use alogs_reader::names::NameReader;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::path::Path;
use std::sync::Mutex;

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
            let picture = [&piece, &of].iter().find_map(|v| v.get("icon").as_str().map(game_art::name_of).filter(|n| !n.is_empty())).unwrap_or_default();
            all.push((group, set, (-fine, sort, id), Piece { id, name, picture }));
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
            let groups: Vec<Group> = sorted(&groups, "secondType", tab).into_iter().filter_map(|(rank, id, g)| {
                let pieces: Vec<&(i64, bool, (i64, i64, i64), Piece)> = all.iter().filter(|p| p.0 == id).collect();
                let sets = pieces.first()?.1;
                Some(Group { name: said(g.get("name")), pieces: pieces.into_iter().filter(|p| p.1 == sets).map(|p| p.3.clone()).collect(), sets, rank })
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

/// A category's pictures, and which pieces each of them stands for: their tab, their group and their number in it.
struct PartPictures {
    whose: Vec<Vec<(usize, usize, usize)>>,
    album: Album,
}

/// The pictures of every small card there can be.
pub struct Pictures {
    parts: Vec<PartPictures>,
}

/// Of each picture's points so many say enough: every third.
const EVERY: usize = 3;
/// A picture that differs by more isn't this one.
const NEARLY: f64 = 32.0;

impl Pictures {
    /// From the game's own files. (Seconds: on a thread of its own. Nothing is kept but what is compared.)
    pub fn load(index: &Index, player_log: &Path) -> Result<Pictures, String> {
        // the category a picture is in, and its number there
        let mut users: HashMap<&str, Vec<(usize, usize)>> = HashMap::new();
        let mut parts: Vec<Mutex<PartPictures>> = vec![];
        for (part, tabs) in index.parts.iter().enumerate() {
            let mut whose: Vec<Vec<(usize, usize, usize)>> = vec![];
            let small = tabs.iter().enumerate().flat_map(|(t, tab)| tab.groups.iter().enumerate().filter(|(_, g)| !g.sets).map(move |(g, group)| (t, g, group)));
            for (t, g, p, piece) in small.flat_map(|(t, g, group)| group.pieces.iter().enumerate().map(move |(p, piece)| (t, g, p, piece))).filter(|p| !p.3.picture.is_empty()) {
                let all = users.entry(&piece.picture).or_default();
                match all.iter().find(|u| u.0 == part) {
                    Some(u) => whose[u.1].push((t, g, p)),
                    None => {
                        all.push((part, whose.len()));
                        whose.push(vec![(t, g, p)]);
                    }
                }
            }
            parts.push(Mutex::new(PartPictures { album: Album::empty(pages::PICTURES, whose.len()), whose }));
        }
        let names: HashSet<String> = users.keys().map(|n| n.to_string()).collect();
        game_art::each(Some(player_log), &names, |name, image| {
            for (part, n) in users.get(name).into_iter().flatten() {
                if let Ok(mut p) = parts[*part].lock() {
                    p.album.set(*n, &image, EVERY);
                }
            }
        })?;
        Ok(Pictures { parts: parts.into_iter().filter_map(|p| p.into_inner().ok()).collect() })
    }

    /// How many pictures weren't found.
    pub fn missing(&self) -> usize {
        self.parts.iter().map(|p| p.album.missing()).sum()
    }

    /// Whose page this is, and which piece each card is that the player has: by its picture, where that isn't enough by its name too, and
    /// by the order the game puts them in. Where nothing is collected the dim ones say whose page it is.
    pub fn tell(&self, im: &Image, s: &Sheet, part: usize, tabs: &[Tab], cards: &mut [Card], d: &mut Drawn, r: &NameReader) -> Option<(usize, usize)> {
        let p = self.parts.get(part)?;
        let has = cards.iter().any(|c| c.has);
        let first = cards.iter().find(|c| c.whole).map(|c| c.row);
        let looked: Vec<usize> = (0..cards.len()).filter(|i| cards[*i].whole && if has { cards[*i].has } else { Some(cards[*i].row) == first }).collect();
        let seen: Vec<(What, Vec<(usize, f64)>)> = looked.iter().map(|i| {
            let (what, near) = p.album.tell(im, s, pages::picture_at(&cards[*i]), (!has).then_some(pages::DIM));
            (what, near.into_iter().filter(|n| n.1 <= NEARLY).collect())
        }).collect();
        // whose page: what most of them say
        let mut votes: BTreeMap<(usize, usize), usize> = BTreeMap::new();
        for (n, _) in seen.iter().filter_map(|(_, near)| near.first()) {
            p.whose[*n].iter().map(|w| (w.0, w.1)).collect::<BTreeSet<_>>().into_iter().for_each(|g| *votes.entry(g).or_default() += 1);
        }
        let most = votes.values().copied().max()?;
        let mut said = votes.into_iter().filter(|v| v.1 == most).map(|v| v.0);
        let (tab, g) = said.next().filter(|_| said.next().is_none())?;
        if !has {
            return Some((tab, g));
        }
        let group = &tabs[tab].groups[g];
        // (with a picture missing, one that is much like it could stand for it)
        let whole = p.whose.iter().enumerate().filter(|(_, w)| w.iter().any(|w| (w.0, w.1) == (tab, g))).all(|(n, _)| p.album.has(n));
        let places: Vec<(Option<usize>, Vec<(usize, f64)>)> = looked.iter().zip(&seen).map(|(i, (what, near))| {
            let as_good = near.iter().filter(|n| Album::as_good(near[0], **n)).flat_map(|n| &p.whose[n.0]);
            let can: Vec<usize> = if whole { as_good.filter(|w| (w.0, w.1) == (tab, g)).map(|w| w.2).collect() } else { (0..group.pieces.len()).collect() };
            let read = match can[..] {
                [one] if matches!(what, What::Have(_)) => Some(one),
                [] => None,
                _ => pages::among(im, s, &cards[*i], (part, tab, g), group, &can, d, r),
            };
            (read, can.into_iter().map(|piece| (piece, 0.0)).collect())
        }).collect();
        looked.iter().zip(in_order(&places, group.pieces.len())).for_each(|(i, piece)| cards[*i].piece = piece);
        Some((tab, g))
    }
}

/// The Home Index as one of the lists that are gone through (lists.rs).
pub struct HomeWay {
    index: Index,
    pictures: Pictures,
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
        let pictures = Pictures::load(&index, player_log)?;
        log::info!(target: "meter", "Home Index: {} pieces, {} pictures missing", index.parts.iter().flatten().flat_map(|t| &t.groups).map(|g| g.pieces.len()).sum::<usize>(), pictures.missing());
        Ok(HomeWay::new(index, pictures, letters))
    }

    pub fn new(index: Index, pictures: Pictures, letters: NameReader) -> HomeWay {
        HomeWay { index, pictures, drawn: Drawn::default(), letters, walk: Walk::new(0.0), up: Up::Nothing, sheet: None }
    }

    fn look(&mut self, im: &Image, s: &Sheet) -> Option<Up> {
        if let Some(c) = pages::covers(im, s, &self.letters) {
            return Some(Up::Covers(c));
        }
        let want = self.walk.want();
        let mut page = pages::page(im, s, &self.letters)?;
        let (mut tab, mut up, mut group) = (None, None, None);
        if let Some(part) = want.part {
            let tabs = &self.index.parts[part];
            tab = pages::open_tab(im, s, tabs.len());
            if let Some(t) = tab {
                if want.up {
                    up = if part == PLATES { Some(0.0) } else { pages::moved_up(im, s, &tabs[t].groups, &self.letters) };
                }
                if !page.sets {
                    group = self.pictures.tell(im, s, part, tabs, &mut page.cards, &mut self.drawn, &self.letters);
                } else if let Some(g) = tabs[t].groups.iter().position(|g| g.sets) {
                    pages::named(im, s, &mut page.cards, (part, t, g), &tabs[t].groups[g], &mut self.drawn, &self.letters);
                    group = Some((t, g));
                }
            }
        }
        Some(Up::Page(View { page, tab, up, group, end: pages::sign_end(s) }))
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
        format!("{} categories gone through again, {} clicks made again; left open: {}", self.walk.again, self.walk.repeated, open.join(", "))
    }
}
