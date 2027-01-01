//! The game's Aniimo page with its panel at the right: while the player has it open, the Aniimo it shows is read whole
//! (first tab: level, CP, the six stats and potentials, personality, gender, Star-Up; second tab: the skills and the held item)
//! and sent to the player's own account, for the Team Builder's import on the site (aLogs issue 546). Kept and sent like the
//! Battle Parties (battle_parties.rs).
//!
//! Only what is certain counts. Who the panel shows is said by the portrait of the chosen one, in the open party at the
//! left or in the storage, never by a name (the player can change those), and the CP beside that portrait has to be the
//! panel's; two looks in a row have to read the same. What can't be told for sure is left out.
//!
//! The second tab says neither level nor CP: what it shows is put to the build of the Aniimo chosen at the left (portrait, level
//! and CP stand there), or in the storage only to the one the first tab showed just before, with the same tile still chosen.
//!
//! The four at the left are the open Battle Party's: each one's CP is kept with that party, so that a build is only ever
//! shown at the place whose Aniimo has its CP. Several of a kind, trained for different parties, stay apart by that.

use crate::battle_parties::{self as bp, Place, SLOTS};
use crate::edges::Edge::{Left, Middle, Right};
use crate::meter::Meter;
use alogs_pil::Image;
use alogs_pyval::Value;
use alogs_reader::aniimo_page::{self as page, PANEL, PARTY, Page, Portrait, STORAGE, Tab};
use alogs_reader::prep;
use indexmap::IndexMap;
use serde_json::{Value as J, json};
use std::path::{Path, PathBuf};

/// At most a look this often; what was read goes once nothing new came for this long, or the page is closed.
pub const EVERY_S: f64 = 0.25;
pub const SETTLED_S: f64 = 4.0;
/// Not taken (no sign-in, sending off): asked again after this.
const RETRY_S: f64 = 30.0;
/// So many looks at the same Aniimo (or party) are tried until it is known who it is.
const TRIES: u32 = 6;
/// The site takes this many; more than that, the ones seen longest ago go first.
pub const BUILDS_MAX: usize = 400;
/// No Aniimo has more CP than this at level 60 with nothing put into it: the strongest one, caught with the best potential
/// there is, has 1,693 (game build 4263658). One with less that is in no party was only looked at, and goes before the others.
const BUILT_CP: i64 = 1700;
const FACES_KEPT: usize = 128;
/// The open party's name, above its four (px of a 3840x2160 screen).
const PARTY_NAME: (f64, f64, f64, f64) = (168.0, 300.0, 826.0, 366.0);

/// One Aniimo of the player's as it was read: only what was certain is there.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Build {
    /// "Name · Form", the game's own, by its portrait.
    pub aniimo: String,
    pub at: i64,
    /// Seen in one of the player's Battle Parties, not only in storage.
    pub party: bool,
    pub level: i64,
    pub cp: i64,
    pub gender: Option<char>,
    pub star: Option<(i64, i64)>,
    pub perfect: bool,
    pub personality: Option<String>,
    pub potential: Option<[i64; 6]>,
    pub stats: Option<[i64; 6]>,
    /// The skills and the held item, as the second tab showed them last.
    pub second: Option<page::Skills>,
}

impl Build {
    /// As it's kept and sent: only what was told is in it.
    pub fn json(&self) -> J {
        let mut v = json!({ "aniimo": self.aniimo, "at": self.at, "party": self.party, "level": self.level, "cp": self.cp });
        let mut put = |k: &str, x: Option<J>| {
            if let Some(x) = x {
                v[k] = x;
            }
        };
        put("gender", self.gender.map(|g| json!(g.to_string())));
        put("star", self.star.map(|s| json!([s.0, s.1])));
        put("perfect", self.perfect.then_some(json!(true)));
        put("personality", self.personality.as_ref().map(|p| json!(p)));
        put("potential", self.potential.map(|p| json!(p)));
        put("stats", self.stats.map(|s| json!(s)));
        if let Some(s) = &self.second {
            put("skills", Some(json!(s.skills)));
            put("ultimate", s.ultimate.as_ref().map(|u| json!(u)));
            put("core_up", s.core_up.map(|c| json!(c)));
            put("item", s.item.as_ref().map(|i| json!({ "icon": i.icon, "quality": i.quality, "level": i.level })));
        }
        v
    }

    fn from(v: &J) -> Option<Build> {
        let six = |k: &str| v.get(k)?.as_array()?.iter().map(J::as_i64).collect::<Option<Vec<_>>>()?.try_into().ok();
        let text = |v: &J, k: &str| v.get(k).and_then(J::as_str).map(str::to_string);
        let second = v.get("skills").and_then(J::as_array).map(|s| page::Skills {
            skills: [0, 1].map(|i| s.get(i).and_then(J::as_str).map(str::to_string)),
            ultimate: text(v, "ultimate"),
            core_up: v.get("core_up").and_then(J::as_bool),
            item: v.get("item").and_then(|i| Some(page::Held { icon: text(i, "icon")?, quality: i.get("quality")?.as_i64()?, level: i.get("level")?.as_i64()? })),
        });
        let star = v.get("star").and_then(J::as_array).and_then(|s| Some((s.first()?.as_i64()?, s.get(1)?.as_i64()?)));
        Some(Build {
            aniimo: v.get("aniimo")?.as_str().filter(|n| !n.is_empty())?.to_string(),
            at: v.get("at")?.as_i64()?,
            party: v.get("party").and_then(J::as_bool).unwrap_or(false),
            level: v.get("level")?.as_i64()?,
            cp: v.get("cp")?.as_i64()?,
            gender: v.get("gender").and_then(J::as_str).and_then(|g| g.chars().next()).filter(|g| matches!(g, 'm' | 'f')),
            star,
            perfect: v.get("perfect").and_then(J::as_bool).unwrap_or(false),
            personality: text(v, "personality"),
            potential: six("potential"),
            stats: six("stats"),
            second,
        })
    }
}

/// Which Aniimo is chosen, and where: a place of the open party, or a tile of the storage (its middle).
#[derive(Debug, Clone, PartialEq)]
struct Chosen {
    aniimo: String,
    level: Option<i64>,
    cp: i64,
    spot: Spot,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Spot {
    Row(usize),
    Tile(i64, i64),
}

impl Chosen {
    /// Still the same one? (A chosen tile grows and shrinks a little.)
    fn still(&self, now: &Chosen) -> bool {
        let there = match (self.spot, now.spot) {
            (Spot::Row(a), Spot::Row(b)) => a == b,
            (Spot::Tile(x, y), Spot::Tile(x1, y1)) => (x - x1).abs() <= 12 && (y - y1).abs() <= 12,
            _ => false,
        };
        there && (&self.aniimo, self.cp) == (&now.aniimo, now.cp)
    }
    fn party(&self) -> bool {
        matches!(self.spot, Spot::Row(_))
    }
}

/// A tab of the panel was read for the one at this place of the open party, `all`: nothing of it was unclear.
pub(crate) struct Told {
    pub row: usize,
    pub aniimo: String,
    pub cp: i64,
    pub all: bool,
}

/// What the panel's first tab says of the Aniimo it shows.
#[derive(Debug, Clone, PartialEq)]
struct Shown {
    level: i64,
    cp: i64,
    first: page::Stats,
}

#[derive(Default)]
pub struct State {
    tried: f64,
    /// The page is open, as far as known, until then: the list of parties opens on it.
    pub up_until: f64,
    /// What the panel showed at the look before, how many looks in a row, and whether it's done with.
    shown: Option<(Shown, u32, bool)>,
    /// The one the first tab showed last, as it was read there.
    last: Option<(Chosen, Build)>,
    /// The second tab's: whose, what it said at the look before, how many looks in a row, and whether it's done with.
    second: Option<(Chosen, page::Skills, u32, bool)>,
    /// The same for the open party's column, by its small picture.
    pub column: Option<(Image, u32, bool)>,
    /// A look read something new: the next one soon (pacing.rs).
    pub again: bool,
    pub builds: Vec<Build>,
    pub(crate) loaded: bool,
    /// The file is there: gone later, the player pressed Forget in aLogs.
    kept: bool,
    faces: Vec<(u8, Image, Place)>,
    pub changed_at: Option<f64>,
    /// Not taken for the site last time: asked again from then on.
    retry: bool,
    wait_until: f64,
    sent: Option<Vec<J>>,
}

/// Do two readings of one value go together? One that wasn't told does with any.
fn agree<T: PartialEq>(a: &Option<T>, b: &Option<T>) -> bool {
    a.is_none() || b.is_none() || a == b
}

/// Put one reading into what is known; true: something new. The same Aniimo at the same level and CP is completed by it, unless
/// something read before says otherwise (another of its kind with the same CP by chance). One it can have been before it was
/// trained is taken out, except while a party still has it (`used`: another copy of the player's).
pub fn put(builds: &mut Vec<Build>, new: &Build, used: &dyn Fn(&Build) -> bool) -> bool {
    // (with the same CP the potentials are the same: six at their highest next to lower ones are the game's preview of the
    // highest level, never the Aniimo's own)
    let one = |b: &Build| (&b.aniimo, b.level, b.cp) == (&new.aniimo, new.level, new.cp);
    let top = |b: &Build| b.potential == Some([page::POTENTIAL_MAX; page::STATS]);
    if top(new) && builds.iter().any(|b| one(b) && b.potential.is_some() && !top(b)) {
        return false;
    }
    let before = builds.clone();
    if new.potential.is_some() && !top(new) {
        builds.retain(|b| !(one(b) && top(b)));
    }
    let same = |b: &Build| {
        (&b.aniimo, b.level, b.cp) == (&new.aniimo, new.level, new.cp) && agree(&b.potential, &new.potential)
            && agree(&b.personality, &new.personality) && agree(&b.gender, &new.gender) && agree(&b.star, &new.star)
    };
    let fits: Vec<usize> = (0..builds.len()).filter(|&i| same(&builds[i])).collect();
    let sure = |i: &&usize| new.potential.is_some() && builds[**i].potential == new.potential;
    let old = if fits.len() == 1 { fits.first() } else { fits.iter().find(sure) }.copied();
    if old.is_none() && !fits.is_empty() && new.potential.is_none() {
        return false; // (several it could be: no telling which)
    }
    let mut now = new.clone();
    if let Some(i) = old {
        let old = builds.remove(i);
        now.party |= old.party;
        now.perfect |= old.perfect;
        now.gender = now.gender.or(old.gender);
        now.star = now.star.or(old.star);
        now.personality = now.personality.or(old.personality);
        now.potential = now.potential.or(old.potential);
        now.stats = now.stats.or(old.stats);
        // (skills and held item can be changed: the last look at them counts, as a whole)
        now.second = now.second.or(old.second);
    }
    // (its letters never change, nothing of it ever goes down)
    let trained = |b: &Build| {
        b.aniimo == now.aniimo && b.personality.is_some() && b.personality == now.personality && b.gender == now.gender && b.level <= now.level
            && matches!((b.potential, now.potential), (Some(x), Some(y)) if x.iter().zip(y).all(|(a, b)| *a <= b))
            && matches!((b.star, now.star), (Some(x), Some(y)) if x <= y)
    };
    builds.retain(|b| used(b) || !trained(b));
    builds.push(now);
    while builds.len() > BUILDS_MAX {
        let oldest = (0..builds.len() - 1).min_by_key(|&i| (used(&builds[i]), builds[i].cp > BUILT_CP, builds[i].at)).unwrap_or(0);
        builds.remove(oldest);
    }
    // (only seen again: nothing new)
    let plain = |all: &[Build]| {
        let mut all: Vec<Build> = all.iter().map(|b| Build { at: 0, ..b.clone() }).collect();
        all.sort_by(|a, b| (&a.aniimo, a.cp, a.level, &a.potential).cmp(&(&b.aniimo, b.cp, b.level, &b.potential)));
        all
    };
    plain(&before) != plain(builds)
}

pub fn store_path(data: &Path, uid: &str) -> PathBuf {
    data.join("aniimo-builds").join(format!("{uid}.json"))
}

pub fn load(path: &Path) -> Vec<Build> {
    let v = std::fs::read_to_string(path).ok().and_then(|t| serde_json::from_str::<J>(&t).ok()).unwrap_or(J::Null);
    v.get("aniimo").and_then(J::as_array).into_iter().flatten().filter_map(Build::from).collect()
}

pub fn save(path: &Path, builds: &[J], sent: Option<f64>) -> std::io::Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, serde_json::to_string_pretty(&json!({ "version": 1, "sent": sent.map(|s| s as i64), "aniimo": builds }))?)?;
    std::fs::rename(&tmp, path)
}

/// Where the page is in this window; None in one higher than 16:9, where its places aren't known.
pub(crate) fn page_of(im: &Image) -> Option<Page> {
    let (w, h) = (im.width as f64, im.height as f64);
    let u = w.min(h * 16.0 / 9.0);
    (h * 16.0 / 9.0 <= w + 4.0).then(|| Page { k: u / 3840.0, left: Left.x(w, u), middle: Middle.x(w, u), right: Right.x(w, u), top: 0.0 })
}

impl Meter {
    /// Is the page open with its panel, and to be read: as for the Battle Parties, a few points of the picture alone.
    pub fn aniimo_page_up(&mut self, im: &Image) -> bool {
        self.fight.is_none() && self.uid.is_some() && !self.auto_active() && page_of(im).is_some_and(|p| page::tab(im, &p).is_some())
            && self.reads_teams()
    }

    /// A look at the open page.
    pub fn aniimo_page(&mut self, im: &Image, now: f64) {
        let (Some(uid), Some(p)) = (self.uid.clone(), page_of(im)) else { return };
        if self.fight.is_some() || now - self.page.tried < EVERY_S {
            return;
        }
        self.page.tried = now;
        self.load_icons();
        if self.icons_state.as_deref() != Some("ready") || self.icons.as_ref().is_none_or(|i| i.heads.is_empty()) || self.name_reader().is_none() {
            return;
        }
        self.parties_known(&uid);
        self.builds_known(&uid);
        self.page.again = false;
        self.open_party(im, &p, now);
        match page::tab(im, &p) {
            Some(Tab::Stats) => {
                self.page.second = None;
                self.first_tab(im, &p, now);
            }
            Some(Tab::Skills) => {
                self.page.shown = None;
                self.second_tab(im, &p, now);
            }
            None => (self.page.shown, self.page.second) = (None, None),
        }
    }

    fn first_tab(&mut self, im: &Image, p: &Page, now: f64) {
        let (panel, at) = p.part(im, p.right, PANEL);
        let (Some(r), Some(ic)) = (self.font_reader.as_ref(), self.icons.as_ref()) else { return };
        let Some((level, cp)) = page::level_and_cp(&panel, &at, r) else {
            self.page.shown = None;
            return;
        };
        let shown = Shown { level, cp, first: page::first_tab(&panel, &at, r, ic) };
        let looks = match &mut self.page.shown {
            Some((s, _, true)) if *s == shown => return,
            Some((s, n, _)) if *s == shown => {
                *n += 1;
                *n
            }
            _ => {
                self.page.shown = Some((shown, 1, false));
                self.page.again = true;
                return;
            }
        };
        let who = self.chosen(im, p).filter(|c| c.cp == cp && c.level.is_none_or(|l| l == level));
        if let Some(s) = &mut self.page.shown {
            s.2 = who.is_some() || looks >= TRIES;
        }
        let Some(who) = who else {
            self.page.last = None;
            self.page.again = looks < TRIES;
            return;
        };
        let f = shown.first;
        let new = Build { aniimo: who.aniimo.clone(), at: now as i64, party: who.party(), level, cp, gender: f.gender, star: f.star, perfect: f.perfect, personality: f.personality,
                          potential: f.potential, stats: f.stats, second: None };
        self.page.last = Some((who, new.clone()));
        let told = [new.gender.is_some(), new.star.is_some(), new.personality.is_some(), new.potential.is_some(), new.stats.is_some()];
        self.keep(new, "stats", told.iter().filter(|t| **t).count(), now);
    }

    fn second_tab(&mut self, im: &Image, p: &Page, now: f64) {
        let Some(who) = self.chosen(im, p) else {
            self.page.second = None;
            return;
        };
        let before = self.page.second.take().filter(|s| s.0.still(&who));
        if before.as_ref().is_some_and(|s| s.3) {
            self.page.second = before;
            return;
        }
        // whose skills these are: the one of the first tab, or this place of the party by its level and CP
        let whose = match &self.page.last {
            Some((c, b)) if c.still(&who) => Some(b.clone()),
            _ => who.level.filter(|_| who.party()).map(|level| Build { aniimo: who.aniimo.clone(), party: true, level, cp: who.cp, ..Build::default() }),
        };
        let (Some(r), Some(ic)) = (self.font_reader.as_ref(), self.icons.as_ref()) else { return };
        let (Some(whose), Some(kit)) = (whose, ic.kits.get(&who.aniimo)) else {
            self.page.second = Some((who, page::Skills::default(), 1, true));
            return;
        };
        let (panel, at) = p.part(im, p.right, PANEL);
        let said = page::second_tab(&panel, &at, r, ic, kit, self.game_lang.code_or_english());
        let same = before.as_ref().is_some_and(|s| s.1 == said);
        let looks = before.map_or(0, |s| s.2) + 1;
        let done = same && said != page::Skills::default();
        self.page.again = !done && looks < TRIES;
        self.page.second = Some((who, said.clone(), looks, done || looks >= TRIES));
        if done {
            let told = [said.skills[0].is_some(), said.skills[1].is_some(), said.ultimate.is_some(), said.core_up.is_some(), said.item.is_some()];
            self.keep(Build { at: now as i64, second: Some(said), ..whose }, "skills", told.iter().filter(|t| **t).count(), now);
        }
    }

    /// For the walk through the parties (party_tour.rs), on each of its looks: what the panel's open tab says of the one chosen in
    /// the party is read as on a usual look. None: nothing certain yet.
    pub(crate) fn panel_read(&mut self, im: &Image, p: &Page, tab: Tab, now: f64) -> Option<Told> {
        let told = |c: &Chosen, all: bool| match c.spot {
            Spot::Row(row) => Some(Told { row, aniimo: c.aniimo.clone(), cp: c.cp, all }),
            Spot::Tile(..) => None,
        };
        match tab {
            Tab::Stats => {
                self.page.second = None;
                // (given up before it was clear whose it is: again)
                if self.page.last.is_none() && matches!(self.page.shown, Some((_, _, true))) {
                    self.page.shown = None;
                }
                self.first_tab(im, p, now);
                let (c, b) = self.page.last.as_ref().filter(|_| matches!(self.page.shown, Some((_, _, true))))?;
                told(c, b.star.is_some() && b.personality.is_some() && b.potential.is_some() && b.stats.is_some())
            }
            Tab::Skills => {
                self.page.shown = None;
                let all = |s: &page::Skills| s.skills.iter().all(Option::is_some) && s.ultimate.is_some() && s.core_up.is_some() && s.item.is_some();
                // (its pictures come in after its words: looked at again until all of it is there)
                if let Some(s) = self.page.second.as_mut().filter(|s| s.3 && !all(&s.1)) {
                    (s.2, s.3) = (0, false);
                }
                self.second_tab(im, p, now);
                let s = self.page.second.as_ref().filter(|s| s.3)?;
                told(&s.0, all(&s.1))
            }
        }
    }

    /// Puts a reading to what is known. (Whose it is stays out of the log: which Aniimo a player has is theirs.)
    fn keep(&mut self, new: Build, what: &str, told: usize, now: f64) {
        let party = new.party;
        let parties = &self.parties.runs;
        if put(&mut self.page.builds, &new, &|b| bp::has(parties, &b.aniimo, b.cp)) {
            self.page.changed_at = Some(now);
            log::info!(target: "meter", "Aniimo page: {what} read ({told} of 5 parts, {}), {} known", if party { "in the open party" } else { "in storage" }, self.page.builds.len());
            self.cps_from_builds(now);
        }
    }

    /// The Aniimo chosen at the left or in the storage: who it is by its portrait, with the CP beside that.
    fn chosen(&mut self, im: &Image, p: &Page) -> Option<Chosen> {
        let (column, at) = p.part(im, p.left, PARTY);
        let rows = page::rows(&column, &at, self.font_reader.as_ref()?);
        if let Some(i) = rows.iter().position(|r| r.chosen) {
            let row = &rows[i];
            if rows.iter().filter(|r| r.chosen).count() > 1 {
                return None;
            }
            let aniimo = self.page_face(1, &column, &row.portrait)?;
            return Some(Chosen { aniimo, level: row.level, cp: row.cp?, spot: Spot::Row(i) });
        }
        let (storage, at) = p.part(im, p.middle, STORAGE);
        let (cp, portrait) = page::chosen_tile(&storage, &at, self.font_reader.as_ref()?)?;
        let (x, y, side) = portrait.1;
        let aniimo = self.page_face(2, &storage, &portrait)?;
        Some(Chosen { aniimo, level: None, cp, spot: Spot::Tile((x + side / 2.0) as i64, (y + side / 2.0) as i64) })
    }

    /// The open party's four with each one's CP, once two looks show the same column: they belong to a party of the list.
    fn open_party(&mut self, im: &Image, p: &Page, now: f64) {
        if self.cards_waiting() {
            return; // (the list it's in is still being read)
        }
        let small = bp::face(im, p.at(p.left, PARTY));
        let looks = match &mut self.page.column {
            Some((s, _, true)) if bp::same_face(s, &small) => return,
            Some((s, n, _)) if bp::same_face(s, &small) => {
                *n += 1;
                *n
            }
            _ => {
                self.page.column = Some((small, 1, false));
                self.page.again = true;
                return;
            }
        };
        let done = self.party_column(im, p, now);
        if let Some(c) = &mut self.page.column {
            c.2 = done || looks >= TRIES;
        }
        self.page.again |= !done && looks < TRIES;
    }

    fn party_column(&mut self, im: &Image, p: &Page, now: f64) -> bool {
        let (column, at) = p.part(im, p.left, PARTY);
        let Some(r) = self.font_reader.as_ref() else { return false };
        let rows = page::rows(&column, &at, r);
        if rows.len() != SLOTS || rows.iter().all(|r| r.cp.is_none()) {
            return false; // (the list of parties lies over it, or nobody is in it)
        }
        let mut four = vec![];
        for row in &rows {
            // (a place without a CP counts as empty: only where the list has the party like that is it taken, `team_open`)
            if row.cp.is_none() {
                four.push((Place::Empty, None));
                continue;
            }
            let Some(name) = self.page_face(u8::from(row.chosen), &column, &row.portrait) else { return false };
            four.push((Place::Known(name), row.cp));
        }
        let b = p.at(p.left, PARTY_NAME);
        let crop = |f: fn(&Image, (f64, f64, f64, f64), f64) -> Image| IndexMap::from([("party0".to_string(), f(im, b, p.k))]);
        let (names, grey) = (crop(|im, b, k| prep::prep_grey(im, b, k * 1.92, 3.0, 24)), crop(|im, b, _| prep::grey_crop(im, b, 48)));
        let text = self.ocr.read(&names, &IndexMap::from([("party0".to_string(), 24)]), &grey);
        let name = bp::clean_name(text.get("party0").map_or("", String::as_str));
        if bp::team_open(&mut self.parties.runs, &four, &name) {
            self.parties_changed(now);
        }
        true
    }

    /// Who a portrait of the page shows, with the form; None unless both are clear. `kind`: a row, the chosen row, a tile
    /// (each shows a different part of the portrait).
    pub(crate) fn page_face(&mut self, kind: u8, part: &Image, portrait: &Portrait) -> Option<String> {
        let small = bp::face(part, portrait.0);
        let known = |p: &Place| if let Place::Known(n) = p { n.contains(" · ").then(|| n.clone()) } else { None };
        if let Some(f) = self.page.faces.iter().find(|f| f.0 == kind && bp::same_face(&f.1, &small)) {
            return known(&f.2);
        }
        let place = self.who(part, *portrait);
        let name = known(&place)?;
        if self.page.faces.len() >= FACES_KEPT {
            self.page.faces.remove(0);
        }
        self.page.faces.push((kind, small, place));
        Some(name)
    }

    /// The builds kept on this PC, read once; gone from there, the player had them forgotten.
    pub fn builds_known(&mut self, uid: &str) {
        let path = store_path(&self.env.data, uid);
        if !self.page.loaded {
            self.page.loaded = true;
            self.page.builds = load(&path);
            self.page.kept = path.exists();
        } else if self.page.kept && !path.exists() {
            log::info!(target: "meter", "Aniimo page: what was read was deleted, starting again");
            self.page = State { loaded: true, tried: self.page.tried, faces: std::mem::take(&mut self.page.faces), ..State::default() };
        }
    }

    /// What was read goes once nothing new came for a moment, or the page is closed (`open`), and only when it isn't what went
    /// last.
    pub fn aniimo_page_send(&mut self, open: bool, now: f64) {
        if !open {
            (self.page.shown, self.page.second, self.page.last) = (None, None, None);
            (self.page.column, self.page.again) = (None, false);
            if let Some(ic) = &self.icons {
                ic.drop_kit();
            }
        }
        let due = match self.page.changed_at {
            Some(at) => !open || now - at >= SETTLED_S,
            None => self.page.retry && now >= self.page.wait_until,
        };
        if !due || !self.team_import() {
            return;
        }
        let Some(uid) = self.uid.clone() else { return };
        if self.page.kept && !store_path(&self.env.data, &uid).exists() {
            return self.builds_known(&uid); // (forgotten in aLogs since it was read)
        }
        let runs = &self.parties.runs;
        let all: Vec<J> = self.page.builds.iter().map(|b| Build { party: b.party || bp::has(runs, &b.aniimo, b.cp), ..b.clone() }.json()).collect();
        let list = Value::List(all.iter().map(Value::from_json).collect());
        let taken = self.page.sent.as_ref() == Some(&all) || self.submitter.as_ref().is_some_and(|s| s.aniimo_builds(&uid, list));
        if self.page.changed_at.is_none() && !taken {
            self.page.wait_until = now + RETRY_S; // (kept already)
            return;
        }
        match save(&store_path(&self.env.data, &uid), &all, taken.then_some(now)) {
            Ok(()) => self.page.kept = true,
            Err(e) => log::info!(target: "meter", "Aniimo page: not kept ({e})"),
        }
        (self.page.changed_at, self.page.retry) = (None, !taken);
        if taken {
            self.page.sent = Some(all);
        } else {
            self.page.wait_until = now + RETRY_S;
        }
    }
}
