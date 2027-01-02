//! The Home Index, for the player's checklist: which pieces of the Homeland a character has had.

use crate::gallery_walk::in_order;
use alogs_gamedata::gamewords::{GameText, xdf_of};
use alogs_gamedata::whole::Whole;
use alogs_pyval::Value;
use crate::home_walk::{self as walk, PLATES, Proof, Up, View, Walk};
use crate::lists::{Act, Found, Seen, Stop, Way};
use alogs_capture::win;
use alogs_pil::Image;
use alogs_reader::gallery::{Album, Near};
use alogs_reader::game_art;
use alogs_reader::home_index::{self as pages, Card, Drawn, Group, Index, PARTS, Page, Piece, Tab};
use alogs_reader::journal::{Sheet, plain};
use alogs_reader::names::NameReader;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::path::Path;
use std::sync::Mutex;
use std::sync::mpsc::Receiver;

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
pub(crate) fn index_of(table: &dyn Fn(&str) -> Option<Value>, word: &dyn Fn(u32) -> Option<String>) -> Result<Index, String> {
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
pub(crate) const NAMES: [&str; PARTS] = ["resources", "building", "mutants", "furniture"];
/// The game's key for the Home Index, unless the player changed it: 9. It does something only in the Homeland.
pub(crate) const KEY: u16 = 0x39;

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
/// A picture that differs by more isn't this one, and has to fit so much better than any other.
const FITS: f64 = 34.0;
const AHEAD: f64 = 10.0;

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

    /// The pictures that fit what stands in a small card's place, those that fit about as well as the best one. None: nothing does.
    fn near(&self, part: usize, im: &Image, s: &Sheet, c: &Card, ground: [[f64; 3]; 2]) -> Vec<Near> {
        let Some(p) = self.parts.get(part) else { return vec![] };
        let all = p.album.nearest(im, s, pages::picture_at(c), ground, (!c.has).then_some(pages::DIM));
        let best = all.first().map_or(0.0, |n| n.by);
        all.into_iter().filter(|n| n.by <= FITS && n.by - best < AHEAD && n.there >= CLEARLY).collect()
    }

    /// The same for some cards at once.
    fn near_all(&self, part: usize, im: &Image, s: &Sheet, cards: &[Card]) -> Vec<Look> {
        let one = |c: &Card| { let ground = pages::ground(im, s, c); (self.near(part, im, s, c, ground), ground) };
        if cards.len() <= 3 {
            return cards.iter().map(one).collect();
        }
        std::thread::scope(|t| {
            let all: Vec<_> = cards.chunks(cards.len().div_ceil(AT_ONCE)).map(|some| t.spawn(move || some.iter().map(one).collect::<Vec<Look>>())).collect();
            all.into_iter().flat_map(|h| h.join().unwrap_or_default()).collect()
        })
    }

    /// Which piece of a group each of some cards is, one after the other in the list: by its picture, where that isn't enough by its
    /// name too, and by the order the game puts them in.
    fn pieces(&self, (im, s): (&Image, &Sheet), (part, tab, g): (usize, usize, usize), group: &Group, cards: &[Card], looks: &[Look], d: &mut Drawn, r: &NameReader) -> Vec<Option<usize>> {
        let Some(p) = self.parts.get(part) else { return vec![None; cards.len()] };
        let own = |n: &usize| p.whose[*n].iter().filter(|w| (w.0, w.1) == (tab, g)).map(|w| w.2);
        // (with a picture missing, one that is much like it could stand for it)
        let whole = p.whose.iter().enumerate().filter(|(_, w)| w.iter().any(|w| (w.0, w.1) == (tab, g))).all(|(n, _)| p.album.has(n));
        let places: Vec<(Option<usize>, Vec<(usize, f64)>)> = cards.iter().zip(looks).map(|(c, (near, ground))| {
            let can: Vec<usize> = if whole { near.iter().flat_map(|n| own(&n.which)).collect() } else { (0..group.pieces.len()).collect() };
            let read = match can[..] {
                [] => None,
                [one] if near.len() == 1 && whole => Some(one),
                _ => pages::among(im, s, c, (near.first().map_or(1.0, |n| n.there), *ground), (part, tab, g), group, &can, d, r),
            };
            (read, can.into_iter().map(|piece| (piece, 0.0)).collect())
        }).collect();
        in_order(&places, group.pieces.len())
    }

    /// Whose page this is: the group most of the pictures are of.
    fn whose(&self, part: usize, looks: &[Look]) -> Option<(usize, usize)> {
        let p = self.parts.get(part)?;
        let mut votes: BTreeMap<(usize, usize), usize> = BTreeMap::new();
        for n in looks.iter().filter_map(|(near, _)| near.first()) {
            p.whose[n.which].iter().map(|w| (w.0, w.1)).collect::<BTreeSet<_>>().into_iter().for_each(|g| *votes.entry(g).or_default() += 1);
        }
        let most = votes.values().copied().max()?;
        let mut said = votes.into_iter().filter(|v| v.1 == most).map(|v| v.0);
        said.next().filter(|_| said.next().is_none())
    }

    /// The cards of a page that stands there whole: whose they are, and which piece each one is that the player has. Where nothing is
    /// collected the dim ones say whose page it is.
    pub fn tell(&self, im: &Image, s: &Sheet, part: usize, tabs: &[Tab], cards: &mut [Card], d: &mut Drawn, r: &NameReader) -> Option<(usize, usize)> {
        let has = cards.iter().any(|c| c.has);
        let first = cards.iter().find(|c| c.whole).map(|c| c.row);
        let looked: Vec<usize> = (0..cards.len()).filter(|i| cards[*i].whole && if has { cards[*i].has } else { Some(cards[*i].row) == first }).collect();
        let some: Vec<Card> = looked.iter().map(|i| cards[*i].clone()).collect();
        let looks = self.near_all(part, im, s, &some);
        let (tab, g) = self.whose(part, &looks)?;
        if has {
            let told = self.pieces((im, s), (part, tab, g), &tabs[tab].groups[g], &some, &looks, d, r);
            looked.into_iter().zip(told).for_each(|(i, piece)| cards[i].piece = piece);
        }
        Some((tab, g))
    }

    /// What one look at a group proves that was just opened, by its cards' pictures: all the player has of it is told, down to the first
    /// thing they haven't got; or all that is in sight is, and it goes on below. Only for these groups of a tab.
    pub fn proves(&self, im: &Image, s: &Sheet, page: &Page, (part, tab): (usize, usize), t: &Tab, which: &[usize], d: &mut Drawn, r: &NameReader) -> Option<(Vec<Card>, usize, Proof)> {
        let mut cards = pages::fading(im, s, page);
        let first = cards.first()?;
        let look = self.near_all(part, im, s, std::slice::from_ref(first));
        let (_, g) = self.whose(part, &look).filter(|w| w.0 == tab && which.contains(&w.1))?;
        if !first.has {
            cards.truncate(1);
            return Some((cards, g, Proof::All));
        }
        let end = cards.iter().position(|c| !c.has);
        let n = end.unwrap_or(cards.len());
        let looks = self.near_all(part, im, s, &cards[..n]);
        let group = &t.groups[g];
        // (where a list ends nothing stands in the next place)
        let there = looks.iter().take_while(|l| !l.0.is_empty()).count();
        if there < n && there != group.pieces.len() || n > group.pieces.len() && there != group.pieces.len() {
            return None;
        }
        let n = there.min(n);
        let told = self.pieces((im, s), (part, tab, g), group, &cards[..n], &looks[..n], d, r);
        if told.iter().any(Option::is_none) {
            return None;
        }
        let proof = if end == Some(n) || n == group.pieces.len() { Proof::All } else { Proof::More };
        cards.truncate(if end == Some(n) { n + 1 } else { n });
        cards.iter_mut().zip(told).for_each(|(c, piece)| c.piece = piece);
        Some((cards, g, proof))
    }
}

/// What one look at a group proves by its cards' names, which are there before their pictures: every card the player has is told, one behind the other in the
/// game's order, down to the first one they haven't got. What one look told stays told for the next.
pub fn by_names(im: &Image, s: &Sheet, cards: &[Card], (part, tab): (usize, usize), t: &Tab, which: &[usize], known: &mut Known, d: &mut Drawn, r: &NameReader) -> Option<(Vec<Card>, usize, Proof)> {
    let first = cards.first()?;
    // (the next group is clicked while the cards of this one still come: then theirs are seen first. They go at once, and what was read of
    // them counts no more. Nor does what leads to nothing for a while)
    let out = pages::stands_out(im, s, first);
    known.looks += 1;
    if out < known.out * 0.75 - 2.0 || known.looks.is_multiple_of(STALE) {
        *known = Known { comes: true, looks: known.looks, ..Known::default() };
    }
    known.out = out;
    // (and where they were all there, those that only come are the new ones)
    if !known.comes {
        known.comes = pages::faint(im, s, first).is_none_or(|f| f.comes);
    }
    if !known.comes {
        return None;
    }
    // (behind the first thing the player hasn't got, or the group's last piece, nothing more is of use)
    let end = |k: &Known| k.cards.iter().find(|c| !c.1.0).map(|c| *c.0).or(k.group.map(|g| t.groups[g].pieces.len()).filter(|n| *n < cards.len()));
    for some in (0..cards.len()).collect::<Vec<usize>>().chunks(AT_ONCE * 2) {
        let open: Vec<usize> = some.iter().copied().filter(|n| !known.cards.contains_key(n) && end(known).is_none_or(|e| *n < e)).collect();
        if open.is_empty() {
            continue;
        }
        let seen: Vec<Option<pages::Faint>> = std::thread::scope(|t| {
            let all: Vec<_> = open.chunks(open.len().div_ceil(AT_ONCE)).map(|some| t.spawn(move || some.iter().map(|n| pages::faint(im, s, &cards[*n])).collect::<Vec<_>>())).collect();
            all.into_iter().flat_map(|h| h.join().unwrap_or_default()).collect()
        });
        let mut missing: Option<(usize, Option<(usize, usize)>, bool)> = None;
        for (n, f) in open.into_iter().zip(seen) {
            let Some((f, has)) = f.and_then(|f| { let has = f.has?; Some((f, has)) }) else { continue };
            // (what stands in the places before and behind it, as far as that is known)
            let from = known.cards.range(..n).next_back().and_then(|c| c.1.1).map_or(0, |p| p + 1);
            let to = known.cards.range(n + 1..).find_map(|c| c.1.1).unwrap_or(usize::MAX);
            let of: Vec<(usize, usize)> = which.iter().copied().filter(|g| known.group.is_none_or(|k| k == *g))
                .filter_map(|g| Some((g, pages::by_name(&f.name, (part, tab, g), &t.groups[g], if has { (from, to) } else { (0, usize::MAX) }, d, r)?))).collect();
            let one = if let [one] = of[..] { Some(one) } else { None };
            match one {
                _ if !has => missing = missing.or(Some((n, one, f.dark))),
                Some((g, piece)) => {
                    known.group = Some(g);
                    known.cards.insert(n, (true, Some(piece)));
                }
                None => {}
            }
        }
        // what the player hasn't got stands behind all they have, and the first of it is the first piece that is missing. Where its name
        // can't be read, a card that stays dark says it
        if let Some((n, one, dark)) = missing && known.cards.keys().copied().eq(0..n) {
            let have: BTreeSet<usize> = known.cards.values().filter_map(|c| c.1).collect();
            known.dark = if dark { known.dark + 1 } else { 0 };
            if one.is_some_and(|(_, p)| !have.contains(&p) && (0..p).all(|q| have.contains(&q))) || known.group.is_some() && known.dark >= DARK {
                known.group = known.group.or(one.map(|o| o.0));
                known.cards.insert(n, (false, None));
            }
        }
        // (nothing further down is of use before this is told)
        if some.iter().any(|n| !known.cards.contains_key(n) && end(known).is_none_or(|e| *n < e)) {
            return None;
        }
    }
    let g = known.group?;
    let n = end(known).unwrap_or(cards.len());
    let out: Vec<Card> = known.cards.iter().take_while(|c| *c.0 <= n).filter_map(|(n, (has, piece))| Some(Card { has: *has, piece: *piece, ..cards.get(*n)?.clone() })).collect();
    // (in the game's order, each behind the one before)
    let told: Vec<usize> = out.iter().filter_map(|c| c.piece).collect();
    if told.len() != n || told.windows(2).any(|w| w[0] >= w[1]) {
        known.cards.clear();
        return None;
    }
    Some((out, g, if n < cards.len() || n == t.groups[g].pieces.len() { Proof::All } else { Proof::More }))
}

/// What the looks since the last click told of the group that it opened: for each place from the first on whether the player has what
/// stands there, and which piece it is.
#[derive(Default)]
pub struct Known {
    /// The new cards were seen to come.
    comes: bool,
    /// By how much the first card stood out in the look before, and how many looks there were.
    out: f64,
    looks: usize,
    group: Option<usize>,
    cards: BTreeMap<usize, (bool, Option<usize>)>,
    /// In so many looks one after the other the card behind them was dark.
    dark: usize,
}

const DARK: usize = 2;

/// The pictures that fit one card, and the page's ground beside it.
type Look = (Vec<Near>, [[f64; 3]; 2]);
/// What so many looks couldn't make whole begins anew.
const STALE: usize = 12;
/// The names of more pieces than this take longer to draw than the game takes to answer: they are drawn as they are needed.
const MANY: usize = 130;
/// So many threads look at a page's cards.
const AT_ONCE: usize = 4;
/// By its picture a card is told only once so much of it is there: before that it stands lower, and what the player hasn't got looks as
/// if they had it.
const CLEARLY: f64 = 0.85;

/// The Home Index as one of the lists that are gone through (lists.rs).
pub struct HomeWay {
    index: Index,
    /// They take a few seconds to read, and the first pages can do without.
    pictures: Option<Pictures>,
    loading: Option<Receiver<Result<Pictures, String>>>,
    drawn: Drawn,
    letters: NameReader,
    walk: Walk,
    up: Up,
    sheet: Option<Sheet>,
    size: (usize, usize),
    /// The cards of the look before, as far as they stood there whole.
    before: Vec<Card>,
    known: [Option<walk::Found>; PARTS],
    since: Known,
}

impl HomeWay {
    pub fn load(pm: &Path, lang: &str, fonts: &Path, player_log: &Path) -> Result<HomeWay, String> {
        let index = words(pm, lang)?;
        let names = index.parts.iter().flatten().flat_map(|t| &t.groups).flat_map(|g| &g.pieces).map(|p| p.name.as_str());
        let letters = crate::journal::letters(fonts, player_log, names)?;
        let (send, loading) = std::sync::mpsc::channel();
        let (of, log) = (index.clone(), player_log.to_path_buf());
        std::thread::spawn(move || send.send(Pictures::load(&of, &log)));
        Ok(HomeWay { loading: Some(loading), ..HomeWay::new(index, None, letters) })
    }

    /// The pictures as soon as they are there.
    fn load_pictures(&mut self) {
        match self.loading.as_ref().map(|l| l.try_recv()) {
            Some(Ok(Ok(p))) => {
                log::info!(target: "meter", "Home Index: {} pictures missing", p.missing());
                (self.pictures, self.loading) = (Some(p), None);
            }
            Some(Ok(Err(e))) => {
                log::info!(target: "meter", "Home Index: no pictures ({e})");
                self.loading = None;
            }
            _ => {}
        }
    }

    pub fn new(index: Index, pictures: Option<Pictures>, letters: NameReader) -> HomeWay {
        HomeWay { index, pictures, loading: None, drawn: Drawn::default(), letters, walk: Walk::new(0.0), up: Up::Nothing, sheet: None, size: (0, 0), before: vec![], known: Default::default(), since: Known::default() }
    }

    fn look(&mut self, im: &Image, s: &Sheet) -> Option<Up> {
        self.load_pictures();
        let want = self.walk.want();
        // (on a category's page the overview needn't be looked for first)
        let mut page = match want.part.and_then(|_| pages::page(im, s, &self.letters)) {
            Some(page) => page,
            None => match pages::covers(im, s, &self.letters) {
                Some(c) => return Some(Up::Covers(c)),
                None => pages::page(im, s, &self.letters).filter(|_| want.part.is_none())?,
            },
        };
        let (mut tab, mut up, mut group, mut proof) = (None, None, None, Proof::None);
        if let Some(part) = want.part {
            let tabs = &self.index.parts[part];
            tab = pages::open_tab(im, s, tabs.len());
            if let Some(t) = tab {
                // a group that was just opened proves itself in one look, or its cards aren't all there yet
                let fresh = want.fresh.filter(|f| f.0 == t && tabs[t].groups.get(f.1).is_some_and(|g| !g.sets)).and_then(|(_, at)| {
                    let which = self.walk.can_be(tabs, (t, at));
                    by_names(im, s, &pages::fading(im, s, &page), (part, t), &tabs[t], &which, &mut self.since, &mut self.drawn, &self.letters)
                        .or_else(|| self.pictures.as_ref()?.proves(im, s, &page, (part, t), &tabs[t], &which, &mut self.drawn, &self.letters))
                });
                // (cards that only just come, go or move say nothing yet, but where the wheel moved them)
                let stands = self.before.len() == page.cards.len() && self.before.iter().zip(&page.cards).all(|(a, b)| a.has == b.has && (a.top - b.top).abs() < 4.0);
                self.before = page.cards.clone();
                if let Some((cards, g, p)) = fresh {
                    (page.cards, page.sets, page.ends, group, proof) = (cards, false, false, Some((t, g)), p);
                } else if !page.sets && (stands || want.fresh.is_none()) {
                    group = self.pictures.as_ref().and_then(|p| p.tell(im, s, part, tabs, &mut page.cards, &mut self.drawn, &self.letters));
                } else if let Some(g) = tabs[t].groups.iter().position(|g| g.sets).filter(|_| page.sets) {
                    pages::named(im, s, &mut page.cards, (part, t, g), &tabs[t].groups[g], &mut self.drawn, &self.letters);
                    group = Some((t, g));
                }
                // (the cards and their group's sign say it as well)
                if want.up && (proof == Proof::None || page.sign.is_none()) {
                    up = if part == PLATES { Some(0.0) } else { pages::moved_up(im, s, &tabs[t].groups, &self.letters) };
                }
            }
        }
        Some(Up::Page(View { page, tab, up, group, proof, end: pages::sign_end(s) }))
    }
}

impl Way for HomeWay {
    /// (Only what was all told. The pieces in the whole sets are the game's own matter: they aren't told apart here.)
    fn knows(&mut self, parts: &BTreeMap<String, Found>) {
        let ids = |f: &Found| f.ids.iter().filter_map(|id| id.strip_prefix("home:")?.parse().ok()).collect::<BTreeSet<i64>>();
        let sets = parts.get("sets").map(ids).unwrap_or_default();
        self.known = NAMES.map(|name| {
            let f = parts.get(name).filter(|f| f.have > 0 && f.unsure == 0)?;
            Some(walk::Found { have: f.have, of: f.of, ids: ids(f), sets: if name == NAMES[PARTS - 1] { sets.clone() } else { BTreeSet::new() }, unsure: 0 })
        });
    }

    fn begin(&mut self, now: f64) {
        self.walk = Walk::new(now);
        self.walk.known = self.known.clone();
    }

    fn see(&mut self, im: &Image) -> Option<Seen> {
        let sheets = Sheet::of((im.width, im.height));
        let found = sheets.iter().find_map(|s| Some((self.look(im, s)?, *s)));
        let (up, s) = found.unwrap_or((Up::Nothing, *sheets.first()?));
        // (over the cards the wheel is at hand)
        let seen = Seen { up: up != Up::Nothing, rest: if self.walk.part.is_some() { pages::cards_at(&s) } else { pages::rest_at(&s) } };
        (self.up, self.sheet, self.size) = (up, Some(s), (im.width, im.height));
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

    /// (The game needs a moment to answer: time enough to draw the names that come next.)
    fn made(&mut self, now: f64) {
        self.walk.made(now);
        self.since = Known::default();
        let want = self.walk.want();
        if let Some((part, (tab, at))) = want.part.zip(want.fresh) {
            let groups = &self.index.parts[part][tab].groups;
            let Some(rank) = groups.get(at).map(|g| g.rank) else { return };
            for g in (0..groups.len()).filter(|g| groups[*g].rank == rank && !groups[*g].sets && groups[*g].pieces.len() <= MANY) {
                self.drawn.prepare((part, tab, g), &groups[g], &self.letters);
            }
        }
    }

    /// (The page before the categories is read as a whole, and so is what isn't known yet.)
    fn needs(&self) -> Option<Vec<(f64, f64, f64, f64)>> {
        let s = self.sheet.filter(|_| matches!(self.up, Up::Page(_)))?;
        Some(pages::parts(self.size, &s))
    }

    fn rest(&self) -> Option<(f64, f64)> {
        let s = self.sheet?;
        self.walk.ahead(&self.index, pages::sign_end(&s)).map(|y| pages::group_at(&s, y))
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
        let name = |(part, tab, group): (usize, usize, usize)| { let t = self.index.parts[part].get(tab)?; Some(format!("{} > {}", t.name, t.groups.get(group)?.name)) };
        let open: Vec<String> = self.walk.left.iter().filter_map(|(part, tab, group, n)| Some(format!("{} {n}", name((*part, *tab, *group))?))).collect();
        let mut took = self.walk.took.clone();
        took.sort_by(|a, b| b.0.total_cmp(&a.0));
        let half = took.get(took.len() / 2).map_or(0.0, |t| t.0);
        let slow: Vec<String> = took.iter().take(6).filter_map(|t| Some(format!("{} {:.1}", name(t.1)?, t.0))).collect();
        format!("{} categories gone through again, {} clicks made again; a group in {half:.2} s, the longest: {}; left open: {}", self.walk.again, self.walk.repeated, slow.join(", "), open.join(", "))
    }
}
