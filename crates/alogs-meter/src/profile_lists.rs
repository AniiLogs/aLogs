//! What a player can put on their profile, for the checklist: which avatars, avatar frames, titles and profile cards they have.

use crate::aniimo_page::page_of;
use crate::gallery_walk::{self as walk, Up, Walk};
use crate::lists::{Act, Found, Seen, Stop, Way};
use alogs_capture::win;
use alogs_gamedata::gamewords::{GameText, xdf_of};
use alogs_gamedata::whole::Whole;
use alogs_pil::Image;
use alogs_pyval::Value;
use alogs_reader::aniilog_pages::{self, Kind};
use alogs_reader::gallery::{Album, Cell, Grid, What};
use alogs_reader::game_art;
use alogs_reader::journal::{End, Sheet, Side, plain};
use alogs_reader::names::NameReader;
use alogs_reader::profile_edit::{self as pages, AVATARS, CARDS, Page, Shelf, TITLES, Words};
use alogs_reader::profile_marks::{MOVING, at_rest};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::path::Path;

/// Its parts in the file, as the app's page has them.
const NAMES: [&str; 4] = ["avatars", "frames", "titles", "cards"];
/// One's own picture in the game's menu: it leads to the profile.
const MENU_PICTURE: (f64, f64) = (2440.0, 222.0);

/// A click on a sign or a tab does nothing but open it: it can be made again soon. So long its tabs may take to be told.
const AGAIN_S: f64 = 0.6;
const TABS_S: f64 = 0.5;

/// Where a list is: its sign at the left, which of the two tabs, and which of the three under them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Where {
    sign: usize,
    second: Option<bool>,
    under: Option<usize>,
}

/// One list: where it is, what it can hold, the part it belongs to, and the tick each of its things is (None: it has none).
struct List {
    at: Where,
    shelf: Shelf,
    part: usize,
    ticks: Vec<Option<String>>,
    /// Everybody has these.
    given: Vec<String>,
    /// So many of its places are empty: "None", and what has no picture.
    blanks: usize,
}

/// What the game's tables say of one thing a list can hold.
struct Thing {
    id: i64,
    /// Its picture's name, or what it is called.
    art: String,
    name: String,
    /// Everybody has it.
    given: bool,
    tick: bool,
}

pub struct Profile {
    lists: Vec<List>,
    /// What stands on the button that leads to these pages.
    edit: String,
}

pub fn read(pm: &Path, lang: &str, player_log: &Path) -> Result<Profile, String> {
    let data = Whole::open(pm).map_err(|e| e.to_string())?;
    let text = GameText::from_xdf(&xdf_of(pm).ok_or("the game's words aren't there")?, lang)?;
    let (kinds, edit) = things(&|name| data.table(name), &|id| text.get(id).map(str::to_string))?;
    let moving = |name: &str| MOVING.iter().find(|m| m.0 == name).map(|m| m.1);
    let names: HashSet<String> = kinds.iter().flatten().flat_map(|t| moving(&t.art).map_or_else(|| vec![t.art.clone()], |parts| parts.iter().map(|p| p.0.to_string()).collect())).filter(|n| !n.is_empty()).collect();
    let art = game_art::named(Some(player_log), &names)?;
    let moved: HashMap<&str, Image> = MOVING.iter().filter_map(|(name, parts)| Some((*name, at_rest(parts, |n| art.get(n))?))).collect();
    let picture = |name: &str| art.get(name).or_else(|| moved.get(name));
    let list = |kind: usize, part: usize, at: Where, grid: Option<Grid>| {
        let all = &kinds[kind];
        let tick = |t: &Thing| t.tick.then(|| format!("{}:{}", ["avatar", "frame", "title", "card"][part], t.id));
        let shelf = match grid {
            Some(g) => Shelf::Pictures(Album::of(g, all.iter().map(|t| picture(&t.art)))),
            None => Shelf::Words(Words::of(all.iter().map(|t| t.name.clone()).collect())),
        };
        // (the titles that are pictures begin with an empty row too)
        let blanks = if grid.is_some() { all.iter().filter(|t| t.art.is_empty()).count() + usize::from(part == 2) } else { 0 };
        List { at, shelf, part, ticks: all.iter().map(tick).collect(), given: all.iter().filter(|t| t.given).filter_map(tick).collect(), blanks }
    };
    let at = |sign: usize, second: Option<bool>, under: Option<usize>| Where { sign, second, under };
    Ok(Profile {
        edit,
        lists: vec![
            list(0, 0, at(AVATARS, Some(false), None), Some(pages::AVATAR_GRID)),
            list(1, 1, at(AVATARS, Some(true), None), Some(pages::FRAME_GRID)),
            list(2, 2, at(TITLES, Some(false), Some(0)), None),
            list(3, 2, at(TITLES, Some(false), Some(1)), None),
            list(5, 2, at(TITLES, Some(false), Some(2)), Some(pages::BASE_GRID)),
            list(4, 2, at(TITLES, Some(true), None), Some(pages::OVERALL_GRID)),
            list(6, 3, at(CARDS, None, None), Some(pages::CARD_GRID)),
        ],
    })
}

/// Avatars, frames, the titles of the game's four kinds (1 and 2 are words, 3 and 4 pictures), and cards; and the word "Edit".
fn things(table: &dyn Fn(&str) -> Option<Value>, word: &dyn Fn(u32) -> Option<String>) -> Result<([Vec<Thing>; 7], String), String> {
    let get = |name: &str| table(name).ok_or_else(|| format!("{name} can't be read"));
    let said = |id: &Value| id.as_i64().and_then(|id| word((id & 0xffff_ffff) as u32)).map(|t| plain(&t)).unwrap_or_default();
    let numbered = |v: &Value| -> Vec<(i64, Value)> {
        let mut all: Vec<(i64, Value)> = v.as_dict().into_iter().flat_map(|d| d.iter()).filter_map(|(k, v)| Some((k.as_i64()?, v.clone()))).collect();
        all.sort_by_key(|r| r.0);
        all
    };
    let given = |v: &Value| v.get("defaultUnlock").as_i64() == Some(1);
    let art = |v: &Value, key: &str| v.get(key).as_str().map(|a| game_art::name_of(a.trim_end_matches(".prefab"))).unwrap_or_default();
    let pictures = |name: &str| -> Result<Vec<Thing>, String> { Ok(numbered(&get(name)?).into_iter().map(|(id, v)| Thing { id, art: art(&v, "res"), name: String::new(), given: given(&v), tick: true }).collect()) };
    // (a title that comes with a badge is ticked with the badge)
    let of_badges: HashSet<i64> = numbered(&get("player_badge_data")?).iter().filter_map(|(_, v)| v.get("title").as_i64()).collect();
    let titles = numbered(&get("show_title_data")?);
    let kind = |kind: i64| -> Vec<Thing> {
        titles.iter().filter(|(_, v)| v.get("titleType").as_i64() == Some(kind) || kind < 3 && v.get("titleType").as_i64() == Some(0))
            .map(|(id, v)| Thing { id: *id, art: if kind < 3 { String::new() } else { art(v, "bgRes") }, name: said(v.get("titleText")), given: given(v), tick: v.get("titleType").as_i64() != Some(0) && !of_badges.contains(id) }).collect()
    };
    let strings = get("gamestring_config_data")?;
    let edit = strings.as_dict().and_then(|d| d.get(&Value::Str("EDIT".into()))).map(|s| said(s.get("desc"))).filter(|t| !t.is_empty()).ok_or("the word Edit isn't there")?;
    let all = [pictures("player_head_icon_data")?, pictures("player_head_frame_data")?, kind(1), kind(2), kind(3), kind(4), pictures("card_background_data")?];
    if all.iter().any(Vec::is_empty) { Err("a list is empty".into()) } else { Ok((all, edit)) }
}

impl Profile {
    fn blanks(&self) -> Vec<usize> {
        self.lists.iter().map(|l| l.blanks).collect()
    }

    /// For tests: how much there is in each list.
    pub fn about(&self) -> String {
        self.lists.iter().map(|l| match &l.shelf {
            Shelf::Pictures(a) => format!("{} pictures ({} missing), {} ticks", l.ticks.len(), a.missing(), l.ticks.iter().flatten().count()),
            Shelf::Words(w) => format!("{} words, {} ticks", w.names.len(), l.ticks.iter().flatten().count()),
        }).collect::<Vec<_>>().join("; ")
    }

    /// For tests: what is open, and what the list there shows.
    pub fn say(&self, im: &Image, s: &Sheet, r: &NameReader) -> String {
        let Some(page) = pages::page(im, s, &self.edit, r) else { return "nothing of it".into() };
        let Some(l) = self.lists.iter().find(|l| page == Page::Edit { sign: l.at.sign, second: l.at.second, under: l.at.under }) else { return format!("{page:?}") };
        let name = |i: usize| if let Shelf::Words(w) = &l.shelf { w.names[i].clone() } else { l.ticks[i].clone().unwrap_or_else(|| "-".into()) };
        let cells = l.shelf.look(im, s, r).unwrap_or_default();
        let told: Vec<String> = cells.iter().map(|c| match c.what { What::Have(i) => name(i), What::Locked => "x".into(), What::Unknown => "?".into(), What::Empty => "_".into() }).collect();
        format!("{:?} {}", l.at, told.join(" | "))
    }
}

// ---- as one of the lists that are gone through (lists.rs)

pub struct ProfileWay {
    profile: Profile,
    letters: NameReader,
    walk: Walk,
    up: Up,
    page: Option<Page>,
    /// The page the last click toward a list was made on.
    from: Option<Page>,
    sheet: Option<Sheet>,
    /// The wanted sign is chosen, but which of its tabs isn't clear. Since when.
    unclear: Option<f64>,
}

impl ProfileWay {
    pub fn load(pm: &Path, lang: &str, fonts: &Path, player_log: &Path) -> Result<ProfileWay, String> {
        let profile = read(pm, lang, player_log)?;
        let words = profile.lists.iter().filter_map(|l| if let Shelf::Words(w) = &l.shelf { Some(&w.names) } else { None }).flatten().map(String::as_str);
        let letters = crate::journal::letters(fonts, player_log, words)?;
        Ok(ProfileWay::new(profile, letters))
    }

    pub fn new(profile: Profile, letters: NameReader) -> ProfileWay {
        let walk = Walk::new(profile.blanks(), 0.0);
        ProfileWay { profile, letters, walk, up: Up::Nothing, page: None, from: None, sheet: None, unclear: None }
    }

    fn list(&self) -> Option<&List> {
        self.profile.lists.get(self.walk.shelf)
    }

    /// The pages of the profile that are open, and the wanted list when it is one of them.
    fn look(&self, im: &Image, s: &Sheet) -> Option<(Page, Option<Vec<Cell>>)> {
        let page = pages::page(im, s, &self.profile.edit, &self.letters)?;
        let list = self.list().filter(|l| page == Page::Edit { sign: l.at.sign, second: l.at.second, under: l.at.under });
        Some((page, list.and_then(|l| l.shelf.look(im, s, &self.letters))))
    }

    /// Is the wanted sign chosen, and still unclear which of the tabs is open?
    fn coming(&self) -> bool {
        let Some((at, Page::Edit { sign, second, under })) = self.list().map(|l| l.at).zip(self.page) else { return false };
        sign == at.sign && (at.second.is_some() && second.is_none() || second == at.second && at.under.is_some() && under.is_none())
    }

    /// The next click toward the wanted list.
    fn toward(&self, s: &Sheet) -> (f64, f64) {
        let Some(at) = self.list().map(|l| l.at) else { return pages::edit_at(s) };
        match self.page {
            Some(Page::Edit { sign, .. }) if sign != at.sign => pages::sign_at(s, at.sign),
            Some(Page::Edit { second, .. }) if at.second.is_some() && second != at.second => pages::tab_at(s, at.second == Some(true)),
            Some(Page::Edit { .. }) => at.under.map_or_else(|| pages::sign_at(s, at.sign), |u| pages::under_at(s, u)),
            _ => pages::edit_at(s),
        }
    }
}

impl Way for ProfileWay {
    fn begin(&mut self, now: f64) {
        self.walk = Walk::new(self.profile.blanks(), now);
    }

    fn see(&mut self, im: &Image) -> Option<Seen> {
        let sheets = Sheet::of((im.width, im.height));
        let found = sheets.iter().find_map(|s| Some((self.look(im, s)?, *s)));
        let menu = || page_of(im).is_some_and(|p| aniilog_pages::kind(im, &p) == Some(Kind::Menu));
        let first = *sheets.first()?;
        let (up, page, s) = match found {
            Some(((page, cells), s)) => {
                let here = self.list().is_some_and(|l| page == Page::Edit { sign: l.at.sign, second: l.at.second, under: l.at.under });
                (if here { Up::Shelf(cells) } else { Up::Elsewhere }, Some(page), s)
            }
            None => (if menu() { Up::Menu } else { Up::Nothing }, None, first),
        };
        // (one that the pointer is on is drawn larger: it waits beside them, where the wheel still turns the list)
        let rest = self.list().map_or_else(|| pages::edit_at(&s), |l| l.shelf.beside(&s));
        let seen = Seen { up: page.is_some(), rest };
        // (what everybody has from the start has the lowest number, and stands first: then the list is at its upper end)
        self.walk.at_top = if let Up::Shelf(Some(cells)) = &up { cells.first().is_some_and(|c| (c.row, c.column, c.what) == (0, 0, What::Have(0))) } else { false };
        (self.up, self.page, self.sheet) = (up, page, Some(s));
        Some(seen)
    }

    fn step(&mut self, now: f64) -> Act {
        let Some(s) = self.sheet else { return Act::Wait };
        if self.list().is_none() {
            return Act::End(Stop::Done);
        }
        if !self.coming() {
            self.unclear = None;
        } else if now - *self.unclear.get_or_insert(now) < TABS_S {
            return Act::Wait;
        }
        // (where "Edit" was, the next page has a button that changes something: that one is never clicked twice in a hurry)
        self.walk.again = if matches!(self.page, Some(Page::Edit { .. })) { AGAIN_S } else { walk::AGAIN_S };
        let new = self.page.is_some() && self.from.is_some() && self.page != self.from;
        if new {
            self.from = None;
        }
        match self.walk.step(&self.up, new, now) {
            walk::Act::Wait => Act::Wait,
            walk::Act::Menu => Act::Click(s.at((Side::Right, End::Top), MENU_PICTURE.0, MENU_PICTURE.1)),
            walk::Act::Toward => {
                self.from = self.page;
                Act::Click(self.toward(&s))
            }
            walk::Act::Wheel(by) => Act::Wheel(self.list().map_or_else(|| pages::edit_at(&s), |l| l.shelf.beside(&s)), by),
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

    /// (a title that comes with a badge is ticked there, not here)
    fn past(&self) -> usize {
        self.profile.lists.iter().zip(&self.walk.read).map(|(l, r)| r.has.iter().filter(|i| l.ticks[**i].is_some()).count()).sum()
    }

    fn parts(&self) -> Vec<(&'static str, Found)> {
        let mut parts: BTreeMap<usize, Found> = BTreeMap::new();
        for (list, read) in self.profile.lists.iter().zip(&self.walk.read).take(self.walk.shelf + 1).filter(|(_, r)| !r.has.is_empty()) {
            let f = parts.entry(list.part).or_default();
            f.ids.extend(read.has.iter().filter_map(|i| list.ticks[*i].clone()).chain(list.given.iter().cloned()));
            f.unsure += read.unsure;
        }
        parts.into_iter().map(|(part, f)| (NAMES[part], Found { have: f.ids.len() + f.unsure, of: 0, ..f })).collect()
    }

    fn says(&self) -> String {
        let lists: Vec<String> = self.walk.read.iter().map(|r| format!("{} ({} unclear)", r.has.len(), r.unsure)).collect();
        let without: BTreeSet<usize> = self.profile.lists.iter().map(|l| if let Shelf::Pictures(a) = &l.shelf { a.missing() } else { 0 }).collect();
        format!("its seven lists: {}; {} clicks made again; at most {} pictures of a list weren't found", lists.join(", "), self.walk.repeated, without.last().unwrap_or(&0))
    }
}
