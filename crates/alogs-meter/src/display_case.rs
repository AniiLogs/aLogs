//! Operation: Egg Heist's Display Case, for the checklist: which treasures a player has put into it. Nothing is taken out or put in.

use crate::aniimo_page::page_of;
use crate::case_proof::Told;
use crate::case_walk::{self as walk, Up, Walk};
use crate::lists::{Act, Found, Seen, Stop, Way};
use alogs_capture::win;
use alogs_gamedata::gamewords::{GameText, xdf_of};
use alogs_gamedata::whole::Whole;
use alogs_pil::Image;
use alogs_pyval::Value;
use alogs_reader::aniilog_pages::{self, Kind};
use alogs_reader::display_case::{self as pages, Case, Page, Place, Season};
use alogs_reader::game_art;
use alogs_reader::journal::{End, Sheet, Side, plain};
use alogs_reader::names::NameReader;
use std::collections::{BTreeMap, HashSet};
use std::path::Path;

/// The case as the game's files have it, and the item each name stands for: season > place > name.
pub struct Treasures {
    pub case: Case,
    pub items: Vec<Vec<Vec<i64>>>,
}

/// One place of a season's case, as the game's table has it.
struct Row {
    season: i64,
    sort: i64,
    art: String,
    points: i64,
    items: Vec<(i64, String)>,
}

const BUTTON: &str = "ui_icon_grabeggs_collection";
const SIGN: &str = "ui_img_garbeggs_collection_show_rainbow_icon";

pub fn read(pm: &Path, lang: &str, player_log: &Path) -> Result<Treasures, String> {
    let data = Whole::open(pm).map_err(|e| e.to_string())?;
    let text = GameText::from_xdf(&xdf_of(pm).ok_or("the game's words aren't there")?, lang)?;
    let (rows, title) = rows(&|name| data.table(name), &|id| text.get(id).map(str::to_string))?;
    let bar = |season: i64| format!("ui_img_garbeggs_collection_show_progress_s{season}");
    let names: HashSet<String> = rows.iter().flat_map(|r| [r.art.clone(), bar(r.season)]).chain([BUTTON, SIGN].map(str::to_string)).collect();
    let art = game_art::named(Some(player_log), &names)?;
    let mut seasons: BTreeMap<i64, Vec<&Row>> = BTreeMap::new();
    rows.iter().for_each(|r| seasons.entry(r.season).or_default().push(r));
    let items = seasons.values().map(|all| all.iter().map(|r| r.items.iter().map(|i| i.0).collect()).collect()).collect();
    let seasons = seasons.iter().map(|(number, all)| {
        let places = all.iter().map(|r| Place { names: r.items.iter().map(|i| i.1.clone()).collect(), points: r.points }).collect();
        Season::of(*number, art.get(&bar(*number)), all.iter().map(|r| art.get(&r.art)), places)
    }).collect();
    Ok(Treasures { case: Case::of(seasons, art.get(BUTTON), art.get(SIGN), title), items })
}

fn rows(table: &dyn Fn(&str) -> Option<Value>, word: &dyn Fn(u32) -> Option<String>) -> Result<(Vec<Row>, String), String> {
    let get = |name: &str| table(name).ok_or_else(|| format!("{name} can't be read"));
    let said = |id: &Value| id.as_i64().and_then(|id| word((id & 0xffff_ffff) as u32)).map(|t| plain(&t)).unwrap_or_default();
    let items = get("item_data")?;
    let name = |id: i64| items.as_dict().and_then(|d| d.get(&Value::Int(id))).map(|v| said(v.get("itemName"))).unwrap_or_default();
    let mut rows: Vec<Row> = get("egg_book_Collection_data")?.as_dict().into_iter().flat_map(|d| d.iter()).filter_map(|(_, v)| {
        let group = v.get("collectGroup").as_i64().filter(|g| (1001..1100).contains(g))?;
        let mut of: Vec<(i64, i64)> = v.get("itemId").as_dict()?.iter().filter_map(|(k, v)| Some((k.as_i64()?, v.as_i64()?))).collect();
        of.sort_unstable();
        Some(Row { season: group - 1000, sort: v.get("sort").as_i64()?, art: game_art::name_of(v.get("listImage").as_str()?), points: v.get("point").as_i64()?, items: of.into_iter().map(|(_, id)| (id, name(id))).collect() })
    }).collect();
    rows.sort_by_key(|r| (r.season, r.sort));
    let strings = get("gamestring_config_data")?;
    let title = strings.as_dict().and_then(|d| d.get(&Value::Str("GRAB_EGG_Collection_Title_Detail".into()))).map(|s| said(s.get("desc"))).unwrap_or_default();
    if rows.is_empty() || title.is_empty() || rows.iter().any(|r| r.items.is_empty() || r.items.iter().any(|i| i.1.is_empty())) {
        return Err("the treasures of the Display Case can't be read".into());
    }
    Ok((rows, title))
}

impl Treasures {
    /// For tests: what is open, and what of it is told.
    pub fn say(&self, im: &Image, s: &Sheet, season: Option<usize>, r: &NameReader) -> String {
        match self.case.page(im, s, season, r) {
            None => "nothing of it".into(),
            Some(Page::Heist) => "Egg Heist".into(),
            Some(Page::Case { season, points }) => format!("case of S{}, points {points:?}, first places {:?}", self.case.seasons[season].number, &self.case.places(im, s, season)[..3]),
            Some(Page::Details { here, chosen }) => format!("details; there {here:?}; chosen {:?}", chosen.map(|(a, b, c)| (self.items[a][b][c], self.case.seasons[a].places[b].names[c].clone()))),
        }
    }
}

// ---- as one of the lists that are gone through (lists.rs)

/// Operation: Egg Heist in the game's menu, in its lower half: a label can lie over the upper one.
const MENU_HEIST: (f64, f64) = (3291.0, 1610.0);

pub struct CaseWay {
    treasures: Treasures,
    letters: NameReader,
    walk: Walk,
    up: Up,
    /// Where treasures seem to stand in the open case.
    places: Vec<(f64, f64)>,
    sheet: Option<Sheet>,
    /// How large the window is; and was the last thing done a click, not Esc? (For a report.)
    size: (f64, f64),
    clicked: bool,
}

impl CaseWay {
    pub fn load(pm: &Path, lang: &str, fonts: &Path, player_log: &Path) -> Result<CaseWay, String> {
        let treasures = read(pm, lang, player_log)?;
        if !treasures.case.whole() {
            return Err("some of the game's pictures of the Display Case weren't found".into());
        }
        let letters = crate::journal::letters(fonts, player_log, treasures.case.words())?;
        Ok(CaseWay::new(treasures, letters))
    }

    pub fn new(treasures: Treasures, letters: NameReader) -> CaseWay {
        let walk = Walk::new(worth(&treasures), 0.0);
        CaseWay { treasures, letters, walk, up: Up::Nothing, places: vec![], sheet: None, size: (0.0, 0.0), clicked: false }
    }

    /// Where in the window that is clicked.
    fn place(&self, act: walk::Act) -> Option<(f64, f64)> {
        let s = self.sheet.as_ref()?;
        match act {
            walk::Act::Menu => Some(s.at((Side::Right, End::Top), MENU_HEIST.0, MENU_HEIST.1)),
            walk::Act::Case => Some(pages::button_at(s)),
            walk::Act::Season(i) => Some(self.treasures.case.season_at(s, i)),
            walk::Act::Open(n) if self.places.is_empty() => (n == 0).then(|| pages::rest_at(s)),
            walk::Act::Open(n) => Some(self.places[n % self.places.len()]),
            walk::Act::Aside => Some(pages::rest_at(s)),
            walk::Act::Entry(y) => Some(pages::entry_at(s, y as f64)),
            walk::Act::Wait | walk::Act::Wheel(_) | walk::Act::Escape | walk::Act::End(_) => None,
        }
    }
}

/// What each place of each season counts.
fn worth(t: &Treasures) -> Vec<Vec<i64>> {
    t.case.seasons.iter().map(|s| s.places.iter().map(|p| p.points).collect()).collect()
}

/// A season's part in the file, as the app's page has it.
fn part_of(season: i64) -> &'static str {
    ["s1", "s2", "s3", "s4", "s5", "s6", "s7", "s8"][(season - 1).clamp(0, 7) as usize]
}

impl Way for CaseWay {
    fn begin(&mut self, now: f64) {
        self.walk = Walk::new(worth(&self.treasures), now);
    }

    fn see(&mut self, im: &Image) -> Option<Seen> {
        let sheets = Sheet::of((im.width, im.height));
        let found = sheets.iter().find_map(|s| Some((self.treasures.case.page(im, s, self.walk.season(), &self.letters)?, *s)));
        let menu = || page_of(im).is_some_and(|p| aniilog_pages::kind(im, &p) == Some(Kind::Menu));
        let s = found.as_ref().map_or(*sheets.first()?, |f| f.1);
        self.up = match found.map(|f| f.0) {
            Some(Page::Heist) => Up::Heist,
            Some(Page::Case { season, points }) => {
                self.places = self.treasures.case.places(im, &s, season);
                Up::Case { season, points }
            }
            Some(Page::Details { here, chosen }) => Up::Details { here: here.into_iter().map(|(p, y)| (p, y.round() as i64)).collect(), chosen },
            None if menu() => Up::Menu,
            None => Up::Nothing,
        };
        (self.sheet, self.size) = (Some(s), (im.width as f64, im.height as f64));
        Some(Seen { up: matches!(self.up, Up::Heist | Up::Case { .. } | Up::Details { .. }), rest: pages::rest_at(&s) })
    }

    fn step(&mut self, now: f64) -> Act {
        let act = match self.walk.step(&self.up, now) {
            walk::Act::Wheel(by) => self.sheet.map_or(Act::Wait, |s| Act::Wheel(pages::list_at(&s), by)),
            walk::Act::Escape => Act::Key(win::VK_ESCAPE),
            walk::Act::End(e) => Act::End(match e {
                walk::Stop::Done => Stop::Done,
                walk::Stop::Lost => Stop::Lost,
                walk::Stop::Stuck => Stop::Stuck,
                walk::Stop::TimeUp => Stop::TimeUp,
            }),
            act => self.place(act).map_or(Act::Wait, Act::Click),
        };
        self.clicked = matches!(act, Act::Click(_)) || self.clicked && !matches!(act, Act::Key(_));
        act
    }

    fn rest(&self) -> Option<(f64, f64)> {
        self.place(self.walk.ahead()?)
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
        let all = self.treasures.case.seasons.iter().zip(&self.walk.read).zip(&self.treasures.items);
        all.filter(|((_, r), _)| r.points.is_some() || !r.has.is_empty()).map(|((season, r), items)| {
            let ids: std::collections::BTreeSet<String> = r.has.iter().map(|(place, which)| format!("egg:{}", items[*place][*which])).collect();
            let unsure = r.unsure.len().max(usize::from(r.more));
            (part_of(season.number), Found { have: ids.len() + unsure, of: season.places.len(), ids, unsure })
        }).collect()
    }

    fn says(&self) -> String {
        let seasons: Vec<String> = self.treasures.case.seasons.iter().zip(&self.walk.read).map(|(s, r)| format!("S{}: {} of {} ({} unclear), points {:?}", s.number, r.has.len(), s.places.len(), r.unsure.len().max(usize::from(r.more)), r.points)).collect();
        format!("{}; {} clicks made again", seasons.join("; "), self.walk.repeated)
    }

    fn told(&self) -> Option<Told> {
        let (s, (w, h)) = (self.sheet.as_ref()?, self.size);
        let number = |season: usize| self.treasures.case.seasons[season].number;
        let (said, unclear, parts) = match &self.up {
            Up::Menu => ("the game's menu".into(), false, vec![]),
            Up::Heist => ("the first page".into(), false, vec![]),
            // (after a click of its own this is a page of the case that isn't told. Should it be the game's menu: the corner with the
            // player's name isn't kept)
            Up::Nothing => ("nothing of it".into(), true, if self.clicked { vec![(0.0, 0.0, w - 0.8 * h, h), (w - 0.8 * h, 0.25 * h, w, h)] } else { vec![] }),
            Up::Case { season, points } => (format!("case of S{}, points {points:?}", number(*season)), points.is_none(), vec![(0.0, 0.0, w, h)]),
            Up::Details { here, chosen } => {
                let chosen = chosen.map_or("name not told".into(), |(a, b, c)| format!("S{} place {b}, name {c} (egg:{})", number(a), self.treasures.items[a][b][c]));
                let left = s.at((Side::Left, End::Top), 2500.0, 0.0).0;
                (format!("details, in the list {:?}, {chosen}", here.iter().map(|p| p.0).collect::<Vec<_>>()), chosen.starts_with("name"), vec![(0.0, 0.0, left, h)])
            }
        };
        Some(Told { said, unclear, parts })
    }
}
