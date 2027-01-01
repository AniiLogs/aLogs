//! The share pictures the game writes from its Aniilog (Aniilog > Overview > Form Mode > share button): which forms are
//! caught and which show their Sparkling look is read from them and ticked on the player's own checklist on the site.
//!
//! Such a picture lies with the photos (`<install>\Pictures\<yy-mm-dd>\<time><id>.png`), 1080 wide, as high as it has
//! rows. Its order is the Aniilog's own, so each place is one form (`aniilogs`, out of the game's tables). How a place
//! is drawn (UI_Node_PetManual_Overview_ItemCell, page "State" of build 4263658): caught = the portrait as it is; only
//! discovered = the same portrait under a veil of 70%; not found = its shape in one dark colour under the veil. So a
//! place counts as caught only when its own form's portrait is there, best of all the Aniilog's, in its full colours.
//! A Sparkling look has a glow around the circle in place of the plain shadow; Dazzling and Shadow Sparkling have
//! grounds and rings of their own colours, the types I to X all look the same. Each shows only where the player picked that
//! look, so a plain circle says nothing.
//!
//! The picture's head has the game's own counts (caught, with a Sparkling look, Prismana): a reading that says more than
//! they do is wrong somewhere, and nothing of that picture is taken.
//!
//! Only ever adds ticks, each at most once per character (`given`): one the player takes away stays away. What was read
//! is kept in `<data>\aniilogs\<uid>.json`. Everything runs on a thread of its own at the lowest priority.

use crate::meter::Meter;
use crate::sparkling_types::{self, Types};
use crate::submit::Submitter;
use alogs_gamedata::pmdata::PmData;
use alogs_pil::{Filter, Image, Mode};
use alogs_protocol::accounts::Accounts;
use alogs_pyval::Value;
use alogs_reader::aniimo_page::plain_count;
use alogs_reader::gamefont::{FONT_NAME, GameFont};
use alogs_reader::names::NameReader;
use alogs_reader::ocr::{Ocr, Reader};
use alogs_reader::{bundles, prep};
use indexmap::IndexMap;
use serde_json::{Value as J, json};
use std::collections::{BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime};

/// The game's Aniilogs (map_area_config_data): Breezy Plains, Whisperwake Isles, Season 1 and Season 2 Keepsakes.
pub const AREAS: [&str; 4] = ["300001", "300301", "1000", "1001"];
/// The picture's places in px, measured on two real pictures.
pub const WIDTH: usize = 1080;
pub const FIRST_Y: f64 = 495.0;
pub const ROW: f64 = 101.32;
pub const STEP: f64 = 105.75;
/// Rows of eight and of seven take turns: where each starts.
pub const ROWS: [(usize, f64); 2] = [(8, 169.5), (7, 222.4)];
/// Below the last row's middle there is at least this much.
const FOOTER: f64 = 150.0;
const LOWEST: usize = 640;
/// The portrait's side (512 of the cell's 360 units, the circle 85.8 px), and the part of it that is compared.
pub const ART: usize = 122;
const FACE_R: i32 = 36;
/// The ring around a circle against the ground beyond it, as a sum of red, green and blue: 127 plain ones -16.9 to
/// -11.8, 68 with the Sparkling glow +6.7 to +45, the bare ground 0.
const GLOW: f32 = 3.0;
const RING: f32 = 2.0;
/// The inner edge of a circle, where its ground shows, by the look: on four real pictures (326 circles) no edge is further than
/// 14 from its own look's, none nearer than 20 to another's.
const EDGES: [(Shine, [f32; 3]); 5] = [
    (Shine::Plain, [215.0, 214.0, 221.0]),
    (Shine::Sparkling, [242.0, 209.0, 222.0]),
    (Shine::Dazzling, [231.0, 235.0, 251.0]),
    (Shine::Shadow, [153.0, 60.0, 153.0]),
    (Shine::Veiled, [133.0, 132.0, 146.0]),
];
const EDGE_NEAR: f32 = 17.0;
const EDGE_AHEAD: f32 = 6.0;
/// A caught form's portrait: how well it fits (195 real ones: 0.86 and up), how far ahead of the Aniilog's other forms
/// (0.071 and up), and how strong its colours are against the art (0.88 to 1.03; under the veil 0.3).
const FITS: f32 = 0.75;
const AHEAD: f32 = 0.03;
const COLOURS: std::ops::Range<f32> = 0.8..1.25;

const LOOK_S: f64 = 10.0;
/// A picture this new may still be being written.
const SETTLED_S: f64 = 3.0;
const RETRY_S: f64 = 60.0;
/// The site refused (not signed in, not linked): asked again after this.
const REFUSED_S: f64 = 600.0;
/// A picture on which the OCR helper says nothing at all is let go of after so many looks (it may be the helper).
const SILENT_MAX: u8 = 3;
const READ_KEPT: usize = 500;

/// One place of an Aniilog.
#[derive(Debug, Clone, PartialEq)]
pub struct Form {
    pub id: i64,
    pub icon: String,
}

/// What a circle's ground and ring show.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shine {
    Plain,
    Sparkling,
    Dazzling,
    Shadow,
    Veiled,
}

/// What a picture's places say.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Reading {
    pub area: String,
    pub places: usize,
    pub caught: Vec<i64>,
    /// Caught, and shown in a Sparkling look (any of them); those of the Dazzling and of the Shadow look again below.
    pub sparkling: Vec<i64>,
    pub dazzling: Vec<i64>,
    pub shadow: Vec<i64>,
    /// The Sparkling ones that have no types in the game: theirs comes only through Aniimo Transmog.
    pub typeless: Vec<i64>,
    /// Places clearly not caught yet.
    pub missing: usize,
}

impl Reading {
    /// The checklist's ids for all this. Sparkling is ticked with one of its types, as on the site: of them a picture tells only
    /// Dazzling and Shadow, the others stand in the form's own list (sparkling_types.rs). Forms without any types are ticked by
    /// their look.
    fn ids(&self) -> impl Iterator<Item = String> {
        let of = |forms: &[i64], state: &str| -> Vec<String> { forms.iter().map(|f| format!("aniimo:{f}:{state}")).collect() };
        let told: Vec<i64> = self.sparkling.iter().copied().filter(|f| [&self.dazzling, &self.shadow, &self.typeless].iter().any(|l| l.contains(f))).collect();
        [of(&self.caught, "standard"), of(&told, "sparkling"), of(&self.dazzling, "dazzling"), of(&self.shadow, "shadow")].into_iter().flatten()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Problem {
    Species,
    OtherUid,
    Unreadable,
    UnknownAniilog,
}

impl Problem {
    pub fn word(self) -> &'static str {
        match self {
            Problem::Species => "species",
            Problem::OtherUid => "other_uid",
            Problem::Unreadable => "unreadable",
            Problem::UnknownAniilog => "unknown_aniilog",
        }
    }
}

/// The game's Aniilogs: the forms of each in the order it shows them, and how many places its Species Mode has.
#[derive(Debug, Clone, Default)]
pub struct Aniilogs {
    pub forms: Vec<(String, Vec<Form>)>,
    pub species: Vec<usize>,
    /// The forms whose Sparkling has types.
    pub typed: BTreeSet<i64>,
}

/// From the game's tables, as PetResearchUtils.tryGetPetInfos_allForm lists them: every form of the area whose Aniimo
/// has a page, by the Aniimo's research number, then by form id.
pub fn aniilogs(pm: &mut PmData) -> Result<Aniilogs, String> {
    let mut table = |n: &str| pm.table(n).map_err(|e| e.to_string());
    let (forms, species) = (table("pet_research_country_form_list")?, table("pet_research_country_species_list")?);
    let (pages, pets) = (table("pet_research_content_data")?, table("pet_prototype_data")?);
    let rows = |t: &Value| -> HashMap<String, Value> { t.as_dict().map(|d| d.iter().map(|(k, v)| (k.py_str(), v.clone())).collect()).unwrap_or_default() };
    let (forms, species, pages, pets) = (rows(&forms), rows(&species), rows(&pages), rows(&pets));
    let ids = |v: Option<&Value>| -> Vec<i64> {
        match v {
            Some(Value::List(l)) => l.iter().filter_map(Value::as_i64).collect(),
            Some(Value::Dict(d)) => d.iter().filter_map(|(_, v)| v.as_i64()).collect(),
            _ => vec![],
        }
    };
    let typed = sparkling_types::looks_of(pm)?.into_iter().filter(|(_, looks)| looks.iter().any(|l| (1..=12).contains(l))).map(|(form, _)| form).collect();
    let mut out = Aniilogs { typed, ..Aniilogs::default() };
    for area in AREAS {
        let mut all: Vec<(i64, Form)> = ids(forms.get(area))
            .into_iter()
            .filter_map(|id| {
                let pet = pets.get(&id.to_string())?;
                let base = pet.get("baseFormPet").as_i64().unwrap_or(id);
                let number = pages.get(&base.to_string())?.get("number").as_i64()?;
                Some((number, Form { id, icon: pet.get("iconName").py_str() }))
            })
            .collect();
        all.sort_by_key(|(n, f)| (*n, f.id));
        if !all.is_empty() {
            out.forms.push((area.to_string(), all.into_iter().map(|a| a.1).collect()));
        }
        out.species.push(ids(species.get(area)).iter().filter(|i| pages.get(&i.to_string()).is_some_and(|p| p.get("isShow").as_i64() != Some(0))).count());
    }
    Ok(out)
}

fn px(im: &Image, x: i32, y: i32) -> [f32; 3] {
    let p = im.px(x.clamp(0, im.width as i32 - 1) as usize, y.clamp(0, im.height as i32 - 1) as usize);
    [f32::from(p[0]), f32::from(p[1]), f32::from(p[2])]
}

/// The look a circle's edge shows; None when it isn't clearly one of them.
fn shine(im: &Image, (cx, cy): (f64, f64)) -> Option<Shine> {
    const N: usize = 120;
    let mut mean = [0.0f32; 3];
    for i in 0..N {
        let a = i as f64 / N as f64 * std::f64::consts::TAU;
        for r in [41.5, 42.5] {
            let p = px(im, (cx + r * a.cos()).round() as i32, (cy + r * a.sin()).round() as i32);
            for k in 0..3 {
                mean[k] += p[k] / (2 * N) as f32;
            }
        }
    }
    let mut all = EDGES.map(|(shine, c)| ((0..3).map(|k| (mean[k] - c[k]).abs()).fold(0.0, f32::max), shine));
    all.sort_by(|a, b| a.0.total_cmp(&b.0));
    (all[0].0 <= EDGE_NEAR && all[1].0 >= all[0].0 + EDGE_AHEAD).then_some(all[0].1)
}

/// How much lighter the ring just outside a circle is than the ground beyond it.
pub fn ring(im: &Image, (cx, cy): (f64, f64)) -> f32 {
    const N: usize = 120;
    let at = |r: f64| -> f32 {
        (0..N).map(|i| {
            let a = i as f64 / N as f64 * std::f64::consts::TAU;
            px(im, (cx + r * a.cos()).round() as i32, (cy + r * a.sin()).round() as i32).iter().sum::<f32>()
        }).sum::<f32>() / N as f32
    };
    (at(44.0) + at(45.0) + at(46.0)) / 3.0 - (at(51.0) + at(52.0)) / 2.0
}

/// The middles of the picture's places in order; None when it isn't such a picture.
pub fn places(im: &Image) -> Option<Vec<(f64, f64)>> {
    if im.width != WIDTH || im.height < LOWEST {
        return None;
    }
    let there = |c: (f64, f64)| ring(im, c).abs() >= RING;
    let row_at = |row: usize| -> Vec<(f64, f64)> {
        let (cap, x0) = ROWS[row % 2];
        let y = FIRST_Y + row as f64 * ROW;
        if y + FOOTER > im.height as f64 {
            return vec![];
        }
        let cell = |x0: f64, i: usize| (x0 + i as f64 * STEP, y);
        // the last row is as long as it is, from the left; or in the middle, should the game ever do that
        if there(cell(x0, 0)) {
            let n = (0..cap).rfind(|&i| there(cell(x0, i))).map_or(0, |i| i + 1);
            return (0..n).map(|i| cell(x0, i)).collect();
        }
        let middle = |k: usize| x0 + (cap - k) as f64 * STEP / 2.0;
        let k = (1..cap).rev().find(|&k| (0..k).all(|i| there(cell(middle(k), i)))).unwrap_or(0);
        (0..k).map(|i| cell(middle(k), i)).collect()
    };
    let mut out = row_at(0);
    if out.len() != ROWS[0].0 {
        return None;
    }
    for row in 1.. {
        let cells = row_at(row);
        let last = cells.len() < ROWS[row % 2].0;
        out.extend(cells);
        if last {
            break;
        }
    }
    Some(out)
}

/// A portrait made ready to be compared: the points of it that nothing shows through, as (x, y from the middle, colour).
pub struct Face(Vec<(i32, i32, [f32; 3])>);

pub fn face(art: &Image) -> Face {
    let a = art.convert(Mode::Rgba).resize(ART, ART, Some(Filter::Bilinear));
    let half = ART as i32 / 2;
    let mut out = vec![];
    for y in (-FACE_R..=FACE_R).step_by(2) {
        for x in (-FACE_R..=FACE_R).step_by(2) {
            let p = a.px((x + half) as usize, (y + half) as usize);
            // (two forms are see-through everywhere: 78% and up)
            if x * x + y * y < FACE_R * FACE_R && p[3] > 198 {
                out.push((x, y, [f32::from(p[0]), f32::from(p[1]), f32::from(p[2])]));
            }
        }
    }
    Face(out)
}

/// (how well the portrait fits here, -1 to 1; how strong its colours are against the art's, 1 = the same).
pub fn fit(im: &Image, (cx, cy): (i32, i32), face: &Face) -> (f32, f32) {
    let n = face.0.len() as f32 * 3.0;
    if n < 300.0 {
        return (-1.0, 0.0);
    }
    let (mut a, mut b, mut aa, mut bb, mut ab) = (0.0f32, 0.0f32, 0.0f32, 0.0f32, 0.0f32);
    for (x, y, art) in &face.0 {
        let p = px(im, cx + x, cy + y);
        for k in 0..3 {
            // (around the middle, so that single precision is enough)
            let (u, v) = (p[k] - 128.0, art[k] - 128.0);
            a += u;
            b += v;
            aa += u * u;
            bb += v * v;
            ab += u * v;
        }
    }
    let (va, vb, cov) = (aa / n - (a / n).powi(2), bb / n - (b / n).powi(2), ab / n - a * b / n / n);
    (cov / ((va * vb).max(0.0).sqrt() + 1e-3), cov / (vb + 1e-3))
}

/// Which forms the picture shows as caught, and which of them in a Sparkling look. `art`: a portrait by its name.
pub fn read_places(im: &Image, all: &Aniilogs, art: &dyn Fn(&str) -> Option<Image>) -> Option<Result<Reading, Problem>> {
    let cells = places(im)?;
    let Some((area, forms)) = all.forms.iter().find(|a| a.1.len() == cells.len()) else {
        return Some(Err(if all.species.contains(&cells.len()) { Problem::Species } else { Problem::UnknownAniilog }));
    };
    let faces: Vec<Option<Face>> = forms.iter().map(|f| art(&f.icon).map(|a| face(&a))).collect();
    let mut out = Reading { area: area.clone(), places: cells.len(), ..Default::default() };
    let mut known = 0;
    for (i, (&c, form)) in cells.iter().zip(forms).enumerate() {
        let at = (c.0.round() as i32, c.1.round() as i32);
        let fits = faces[i].as_ref().map(|own| fit(im, at, own)).filter(|&(s, _)| {
            s >= FITS && !faces.iter().enumerate().any(|(j, f)| j != i && f.as_ref().is_some_and(|f| fit(im, at, f).0 > s - AHEAD))
        });
        known += usize::from(fits.is_some());
        let full = fits.is_some_and(|f| COLOURS.contains(&f.1));
        let shine = shine(im, c);
        if shine == Some(Shine::Veiled) {
            // (a veil over full colours is neither)
            out.missing += usize::from(!full);
        } else if full {
            out.caught.push(form.id);
            if shine == Some(Shine::Shadow) || ring(im, c) > GLOW {
                out.sparkling.push(form.id);
                if !all.typed.contains(&form.id) {
                    out.typeless.push(form.id);
                }
                match shine {
                    Some(Shine::Dazzling) => out.dazzling.push(form.id),
                    Some(Shine::Shadow) => out.shadow.push(form.id),
                    _ => {}
                }
            }
        }
    }
    // not one of its forms where it should be: another Aniilog with as many places
    Some(if known == 0 { Err(Problem::UnknownAniilog) } else { Ok(out) })
}

/// The game's own three counts in the head (forms caught, forms with a Sparkling look, Prismana Forms), each behind its
/// round dark sign; they move with the numbers' widths, so the signs are looked for (above and below the numbers' height).
pub fn counts(im: &Image, r: &NameReader) -> Option<[i64; 3]> {
    let dark = |x: usize, y: usize| im.px(x, y)[..3].iter().all(|&c| c < 80);
    let signs = |y: usize| -> Vec<f64> {
        let (mut out, mut from) = (vec![], None);
        for x in 660..975 {
            match (dark(x, y), from) {
                (true, None) => from = Some(x),
                (false, Some(a)) => {
                    if (13..=26).contains(&(x - a)) {
                        out.push((a + x - 1) as f64 / 2.0);
                    }
                    from = None;
                }
                _ => {}
            }
        }
        out
    };
    let (up, down) = (signs(340), signs(369));
    if up.len() != 3 || down.len() != 3 || up.iter().zip(&down).any(|(a, b)| (a - b).abs() > 2.0) {
        return None;
    }
    let n = |i: usize| plain_count(im, (up[i] + 19.0, 341.0, up.get(i + 1).map_or(972.0, |x| x - 19.0), 369.0), 0.5, r);
    let all = [n(0)?, n(1)?, n(2)?];
    (all[1] <= all[0] && all[2] <= all[0]).then_some(all)
}

/// The UID line, cut out twice for the OCR.
fn head_crops(im: &Image) -> IndexMap<String, Image> {
    let mut out = IndexMap::new();
    for (n, y0) in [("uid0", 340.0), ("uid1", 343.0)] {
        out.insert(n.to_string(), prep::prep_labelled(im, (104.0, y0, 480.0, 374.0), 1.0, "Player", if n == "uid0" { 3.0 } else { 4.0 }));
    }
    out
}

/// The UID in an OCR line: its longest run of digits, look-alikes taken for them.
pub fn uid_in(line: &str) -> Option<String> {
    let tail = line.rsplit_once([':', '：']).map_or(line, |x| x.1);
    let digits: String = tail.chars().filter(|c| !c.is_whitespace()).map(|c| match c {
        'O' | 'o' => '0',
        'l' | 'I' | '|' => '1',
        c => c,
    }).collect();
    digits.split(|c: char| !c.is_ascii_digit()).filter(|d| d.len() >= 6).max_by_key(|d| d.len()).map(String::from)
}

/// Whose picture it is: the one of `known` that a reading shows, or why not.
pub fn whose(readings: &[Option<String>], known: &[String]) -> Result<String, Problem> {
    if let Some(u) = known.iter().find(|u| readings.iter().flatten().any(|r| r == *u)) {
        return Ok(u.clone());
    }
    // somebody else's only when it was read the same twice
    let same = readings.len() > 1 && readings[0].is_some() && readings.iter().all(|r| *r == readings[0]);
    Err(if same { Problem::OtherUid } else { Problem::Unreadable })
}

// ---- what is kept

pub fn store_path(data: &Path, uid: &str) -> PathBuf {
    data.join("aniilogs").join(format!("{uid}.json"))
}

/// `<data>\aniilogs\<uid>.json`. Beside what the page "My Aniimo" shows: `given`, the ids this character ever got or was
/// seen to have (never sent again), and each Aniilog's `waiting` ones, not at the site yet.
#[derive(Debug, Clone, PartialEq)]
pub struct Store(J);

fn texts(v: &J) -> Vec<String> {
    v.as_array().into_iter().flatten().filter_map(J::as_str).map(String::from).collect()
}

impl Store {
    pub fn load(path: &Path) -> Store {
        let v = std::fs::read_to_string(path).ok().and_then(|t| serde_json::from_str::<J>(&t).ok()).filter(|v| v["v"] == 1 && v["aniilogs"].is_object());
        Store(v.unwrap_or_else(|| json!({ "v": 1, "read": [], "aniilogs": {}, "last": null, "given": [] })))
    }

    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        alogs_protocol::settings::write_whole(path, &self.0.to_string())
    }

    pub fn has_read(&self, key: &str) -> bool {
        self.0["read"].as_array().is_some_and(|r| r.iter().any(|k| k == key))
    }

    fn mark_read(&mut self, key: &str) {
        let mut all = texts(&self.0["read"]);
        all.push(key.to_string());
        let from = all.len().saturating_sub(READ_KEPT);
        self.0["read"] = json!(all[from..]);
    }

    /// When the picture of the Aniilog with this many places was taken, if one was read.
    fn newest(&self, places: usize) -> Option<i64> {
        self.0["aniilogs"].as_object()?.values().find(|a| a["places"] == places)?["at"].as_i64()
    }

    fn outcome(&mut self, at: i64, problem: Option<Problem>) {
        if self.0["last"]["at"].as_i64().is_none_or(|l| at >= l) {
            self.0["last"] = json!({ "at": at, "problem": problem.map(Problem::word) });
        }
    }

    /// The site keeps its ticks when what was read is deleted here ("Forget" in aLogs), and so does this: nothing is ticked twice.
    pub fn forget(&mut self) {
        (self.0["aniilogs"], self.0["last"]) = (json!({}), J::Null);
    }

    pub fn take(&mut self, file: &str, at: i64, r: &Reading, counts: Option<[i64; 3]>) {
        let given: BTreeSet<String> = texts(&self.0["given"]).into_iter().collect();
        let mut waiting: BTreeSet<String> = texts(&self.0["aniilogs"][&r.area]["waiting"]).into_iter().collect();
        waiting.extend(r.ids().filter(|i| !given.contains(i)));
        let mut one = json!({ "file": file, "at": at, "places": r.places, "caught": r.caught.len(), "sparkling": r.sparkling.len(),
            "dazzling": r.dazzling.len(), "shadow": r.shadow.len(), "missing": r.missing, "unsure": r.places - r.caught.len() - r.missing,
            "looks": { "sparkling": r.sparkling, "dazzling": r.dazzling, "shadow": r.shadow, "typeless": r.typeless }, "ticks": waiting.len(), "waiting": waiting });
        if let Some(c) = counts {
            one["totals"] = json!(c);
        }
        self.0["aniilogs"][&r.area] = one;
        self.outcome(at, None);
    }

    /// The ids that aren't at the site yet.
    pub fn waiting(&self) -> BTreeSet<String> {
        self.0["aniilogs"].as_object().into_iter().flat_map(|a| a.values()).flat_map(|a| texts(&a["waiting"])).collect()
    }

    /// The site has them now; `new` are the ones it didn't have before (`ticks`; until now all that waited).
    fn went(&mut self, new: &BTreeSet<String>, now: i64) {
        let mut given: BTreeSet<String> = texts(&self.0["given"]).into_iter().collect();
        for (_, a) in self.0["aniilogs"].as_object_mut().into_iter().flatten() {
            let ids = texts(&a["waiting"]);
            if a["sent"].is_null() || !ids.is_empty() {
                a["ticks"] = json!(ids.iter().filter(|i| new.contains(*i)).count());
                a["sent"] = json!(now);
            }
            given.extend(ids);
            a["waiting"] = json!([]);
        }
        self.0["given"] = json!(given);
    }
}

// ---- the checklist on the site

/// The player's checklist; the tests' stands in for it. Err: the site's answer code, 0 = not reached.
pub trait Checklist {
    fn completed(&self, uid: &str) -> Result<Vec<String>, u16>;
    fn add(&self, uid: &str, set: &[&String]) -> Result<(), u16>;
}

pub(crate) struct Site<'a>(pub &'a Submitter);

impl Site<'_> {
    fn ask(&self, method: &str, uid: &str, body: Option<J>) -> Result<J, u16> {
        self.at(method, "progress/completed", uid, body)
    }

    /// Something else the site says about its checklist.
    pub fn get(&self, path: &str, uid: &str) -> Result<J, u16> {
        self.at("GET", path, uid, None)
    }

    fn at(&self, method: &str, path: &str, uid: &str, body: Option<J>) -> Result<J, u16> {
        // (asked anew each time: signed out, or sending off, since the last look)
        let acct = self.0.account_of(uid).filter(|a| a.submit && a.link_character && !self.0.dev_plugins && !self.0.silent()).ok_or(401u16)?;
        let r = ureq::request(method, &format!("{}/{path}", acct.api_url))
            .query("uid", uid)
            .set("authorization", &format!("Bearer {}", acct.token))
            .set("user-agent", &self.0.client_version)
            .timeout(Duration::from_secs(20));
        let r = match body {
            Some(b) => r.set("content-type", "application/json").send_string(&b.to_string()),
            None => r.call(),
        };
        match r {
            Ok(r) => r.into_string().ok().and_then(|t| serde_json::from_str(&t).ok()).ok_or(0),
            Err(ureq::Error::Status(code, _)) => Err(code),
            Err(_) => Err(0),
        }
    }
}

impl Checklist for Site<'_> {
    fn completed(&self, uid: &str) -> Result<Vec<String>, u16> {
        let v = self.ask("GET", uid, None)?;
        // (an answer without the list isn't an empty list)
        if v["completed"].is_array() { Ok(texts(&v["completed"])) } else { Err(0) }
    }
    fn add(&self, uid: &str, set: &[&String]) -> Result<(), u16> {
        self.ask("PATCH", uid, Some(json!({ "set": set, "clear": [] }))).map(drop)
    }
}

/// Sends what waits: only what the checklist hasn't. The number of new ticks.
pub fn send(store: &mut Store, uid: &str, site: &dyn Checklist, now: i64) -> Result<usize, u16> {
    let waiting = store.waiting();
    let has: BTreeSet<String> = site.completed(uid)?.into_iter().collect();
    let new: BTreeSet<String> = waiting.difference(&has).cloned().collect();
    if !new.is_empty() {
        site.add(uid, &new.iter().collect::<Vec<_>>())?;
    }
    store.went(&new, now);
    Ok(new.len())
}

// ---- finding and reading

/// What stays known between two looks.
#[derive(Default)]
struct Known {
    uid: String,
    /// The game's data file and its install folder, and when they were looked for (that reads the game's log).
    game: Option<(PathBuf, PathBuf)>,
    game_at: f64,
    /// Each day's folder as it was when all in it was dealt with.
    days: HashMap<PathBuf, SystemTime>,
    aniilogs: Option<(Option<String>, Aniilogs)>,
    send_after: f64,
    refused: Option<u16>,
    /// A picture waits for the game's portraits to be cached.
    needs_icons: bool,
    /// Something a look needs wasn't there: none before then.
    look_after: f64,
    /// The picture the OCR helper said nothing about, and how often.
    silent: (String, u8),
}

/// The meter's side of it.
#[derive(Default)]
pub struct State {
    next: f64,
    known: Arc<Mutex<Known>>,
}

impl State {
    /// The next look right away: something new waits for the site.
    pub fn soon(&mut self) {
        self.next = 0.0;
    }
}

struct Look {
    data: PathBuf,
    res: PathBuf,
    player_log: PathBuf,
    uid: String,
    submitter: Arc<Submitter>,
    icons_ready: bool,
    /// The types read from the Aniilog's lists (sparkling_types.rs), once none is open.
    types: Option<Arc<Mutex<Types>>>,
    now: f64,
}

struct Picture {
    path: PathBuf,
    key: String,
    at: i64,
    height: usize,
}

fn unix(t: SystemTime) -> f64 {
    t.duration_since(SystemTime::UNIX_EPOCH).map_or(0.0, |d| d.as_secs_f64())
}

/// `<yyyymmddHHMMSS><32 hex>.png`
fn is_ours(name: &str) -> bool {
    let Some(stem) = name.strip_suffix(".png") else { return false };
    stem.len() == 46 && stem.is_ascii() && stem[..14].bytes().all(|b| b.is_ascii_digit()) && stem[14..].bytes().all(|b| b.is_ascii_hexdigit())
}

/// A PNG's size out of its first bytes.
fn png_size(path: &Path) -> Option<(usize, usize)> {
    use std::io::Read;
    let mut b = [0u8; 24];
    std::fs::File::open(path).ok()?.read_exact(&mut b).ok()?;
    let n = |i: usize| u32::from_be_bytes([b[i], b[i + 1], b[i + 2], b[i + 3]]) as usize;
    (b[..8] == *b"\x89PNG\r\n\x1a\n").then(|| (n(16), n(20)))
}

/// The share pictures in the day folders that changed since they were last done with, newest first; the folders; and
/// whether something is still being written.
fn new_pictures(pictures: &Path, days: &HashMap<PathBuf, SystemTime>, read: &dyn Fn(&str) -> bool, now: f64) -> (Vec<Picture>, Vec<(PathBuf, SystemTime)>, bool) {
    let (mut out, mut folders, mut early) = (vec![], vec![], false);
    for day in std::fs::read_dir(pictures).into_iter().flatten().flatten() {
        let Some(stamp) = std::fs::metadata(day.path()).ok().filter(|m| m.is_dir()).and_then(|m| m.modified().ok()) else { continue };
        if days.get(&day.path()) == Some(&stamp) {
            continue;
        }
        for f in std::fs::read_dir(day.path()).into_iter().flatten().flatten() {
            let name = f.file_name().to_string_lossy().into_owned();
            // (read from the file, not the folder's list, which can still say 0 bytes)
            let Some(m) = is_ours(&name).then(|| std::fs::metadata(f.path()).ok()).flatten() else { continue };
            let (at, key) = (m.modified().map_or(0.0, unix), format!("{name}:{}", m.len()));
            if read(&key) {
                continue;
            }
            if (0.0..SETTLED_S).contains(&(now - at)) {
                early = true;
                continue;
            }
            if let Some((WIDTH, height)) = png_size(&f.path()).filter(|s| s.1 >= LOWEST) {
                out.push(Picture { path: f.path(), key, at: at as i64, height });
            }
        }
        folders.push((day.path(), stamp));
    }
    out.sort_by_key(|p| std::cmp::Reverse(p.at));
    (out, folders, early)
}

/// How many places a picture of this height has room for: (fewest, most).
fn room(height: usize) -> (usize, usize) {
    let rows = ((height as f64 - 706.0) / ROW).round().max(0.0) as usize + 1;
    let of = |n: usize| (0..n).map(|r| ROWS[r % 2].0).sum::<usize>();
    (of(rows - 1) + 1, of(rows))
}

/// Are the cached portraits of this game build?
fn icons_current(dir: &Path, game: &Path) -> bool {
    let meta = std::fs::read_to_string(dir.join("icons.json")).ok().and_then(|t| serde_json::from_str::<J>(&t).ok()).unwrap_or(J::Null);
    let build = bundles::build(game);
    meta["version"].as_i64() == Some(alogs_reader::icons::CACHE_VERSION) && (build.is_none() || meta["build"].as_str() == build.as_deref())
}

impl Look {
    fn go(&self, k: &mut Known) {
        if k.uid != self.uid {
            // (what is known of the game stays)
            *k = Known { uid: self.uid.clone(), game: k.game.take(), game_at: k.game_at, aniilogs: k.aniilogs.take(), ..Default::default() };
        }
        if k.game.as_ref().is_none_or(|g| !g.0.exists()) && (k.game_at == 0.0 || self.now - k.game_at > REFUSED_S) {
            k.game = bundles::game(Some(&self.player_log));
            k.game_at = self.now;
        }
        if let Some((pm, game)) = k.game.clone().filter(|_| self.now >= k.look_after)
            && let Err(wait) = self.look(k, &pm, &game)
        {
            k.look_after = self.now + wait;
        }
        self.send_waiting(k);
        self.send_types(k);
    }

    /// Err: not possible now, the next look only after so many seconds.
    fn look(&self, k: &mut Known, pm: &Path, game: &Path) -> Result<(), f64> {
        let path = store_path(&self.data, &self.uid);
        let mut store = Store::load(&path);
        let (found, folders, early) = new_pictures(&game.join("Pictures"), &k.days, &|key| store.has_read(key), self.now);
        if !found.is_empty() {
            if !self.icons_ready && !icons_current(&self.data.join("icons"), game) {
                k.needs_icons = true;
                return Ok(());
            }
            k.needs_icons = false;
            let build = bundles::build(game);
            if k.aniilogs.as_ref().is_none_or(|a| a.0 != build) {
                match PmData::open(pm).map_err(|e| e.to_string()).and_then(|mut p| aniilogs(&mut p)) {
                    Ok(a) => k.aniilogs = Some((build, a)),
                    Err(_) => {
                        log::info!(target: "meter", "Aniilog pictures: the game's tables can't be read now");
                        return Err(RETRY_S);
                    }
                }
            }
            let all = &k.aniilogs.as_ref().unwrap().1;
            let mut ocr = None;
            for p in &found {
                // an older picture of an Aniilog that is read already says nothing new
                let (least, most) = room(p.height);
                let older = all.forms.iter().map(|f| f.1.len()).filter(|n| (least..=most).contains(n)).any(|n| store.newest(n).is_some_and(|at| at >= p.at));
                if !older {
                    self.read(p, all, &mut store, &mut ocr, &mut k.silent)?;
                }
                store.mark_read(&p.key);
                if store.save(&path).is_err() {
                    log::info!(target: "meter", "Aniilog pictures: what was read can't be kept");
                    return Err(RETRY_S);
                }
            }
        }
        if !early {
            k.days.extend(folders);
        }
        Ok(())
    }

    /// Reads one picture into the store of its character. Err: as `look`.
    fn read(&self, p: &Picture, all: &Aniilogs, store: &mut Store, ocr: &mut Option<Ocr>, silent: &mut (String, u8)) -> Result<(), f64> {
        let started = std::time::Instant::now();
        let Some(im) = Image::open_png(&p.path) else {
            // (a file somebody still has open; one that stays broken is let go of)
            return if self.now - (p.at as f64) < REFUSED_S { Err(LOOK_S) } else { Ok(()) };
        };
        let heads = self.data.join("icons").join("heads");
        let Some(reading) = read_places(&im, all, &|icon| Image::open_png(&heads.join(format!("{icon}.png")))) else {
            return Ok(());        // some other picture of this width
        };
        let say = |store: &mut Store, problem: Problem| {
            log::info!(target: "meter", "Aniilog picture: not read ({})", problem.word());
            store.outcome(p.at, Some(problem));
            Ok(())
        };
        let reading = match reading {
            Ok(r) => r,
            Err(e) => return say(store, e),
        };
        if ocr.is_none() {
            *ocr = Ocr::new(&self.res.join("ocr-helper.exe")).ok();
        }
        let Some(ocr) = ocr else {
            log::info!(target: "meter", "Aniilog picture: waits, no OCR helper");
            return Err(REFUSED_S);
        };
        let uid = match read_uid(&im, ocr, &self.known_uids()) {
            Some(Ok(u)) => u,
            Some(Err(e)) => return say(store, e),
            None => {
                *silent = (p.key.clone(), if silent.0 == p.key { silent.1 + 1 } else { 1 });
                if silent.1 >= SILENT_MAX {
                    return say(store, Problem::Unreadable);
                }
                log::info!(target: "meter", "Aniilog picture: waits, the OCR helper said nothing");
                return Err(RETRY_S);
            }
        };
        let font = GameFont::load(&self.data.join("gamefont"), Some(&self.player_log), FONT_NAME).ok().map(NameReader::new);
        let totals = font.as_ref().and_then(|r| counts(&im, r));
        if totals.is_some_and(|t| reading.caught.len() as i64 > t[0] || reading.sparkling.len() as i64 > t[1]) {
            return say(store, Problem::Unreadable);
        }
        log::info!(target: "meter", "Aniilog picture: {} of {} places caught, {} not yet, {} Sparkling looks; the game counts {:?} ({:.1} s)", reading.caught.len(),
            reading.places, reading.missing, reading.sparkling.len(), totals, started.elapsed().as_secs_f64());
        let file = p.path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        if uid == self.uid {
            store.take(&file, p.at, &reading, totals);
            return Ok(());
        }
        // another character that is signed in on this PC: kept as its own
        let path = store_path(&self.data, &uid);
        let mut theirs = Store::load(&path);
        if !theirs.has_read(&p.key) && theirs.newest(reading.places).is_none_or(|at| at < p.at) {
            theirs.take(&file, p.at, &reading, totals);
            theirs.mark_read(&p.key);
            return theirs.save(&path).map_err(|_| RETRY_S);
        }
        Ok(())
    }

    /// The character that plays, and those with a sign-in here.
    fn known_uids(&self) -> Vec<String> {
        let mut out = vec![self.uid.clone()];
        if let Some(a) = Accounts::read(&self.data) {
            out.extend(a.characters.keys().filter(|u| **u != self.uid && a.sign_in_of(u).is_some()).cloned());
        }
        out
    }

    fn send_waiting(&self, k: &mut Known) {
        let path = store_path(&self.data, &self.uid);
        // (another character's wait until it plays)
        if self.now < k.send_after || !path.exists() || !self.submitter.account_of(&self.uid).is_some_and(|a| a.submit && a.link_character) {
            return;
        }
        let mut store = Store::load(&path);
        if store.waiting().is_empty() {
            return;
        }
        match send(&mut store, &self.uid, &Site(&self.submitter), self.now as i64) {
            Ok(n) => {
                k.refused = None;
                let _ = store.save(&path);
                log::info!(target: "meter", "Aniilog picture: {n} new ticks on the checklist");
            }
            Err(code) => {
                k.send_after = self.now + if code == 0 || code >= 500 { RETRY_S } else { REFUSED_S };
                if k.refused.replace(code) != Some(code) {
                    log::info!(target: "meter", "Aniilog picture: the checklist wasn't reached ({code}), tried again later");
                }
            }
        }
    }
}

impl Look {
    fn send_types(&self, k: &mut Known) {
        let Some(types) = self.types.as_ref().filter(|_| self.now >= k.send_after) else { return };
        if !self.submitter.account_of(&self.uid).is_some_and(|a| a.submit && a.link_character) {
            return;
        }
        match sparkling_types::send(types, &self.data, &self.uid, &Site(&self.submitter), self.now as i64) {
            Ok(None) => {}
            Ok(Some(n)) => {
                k.refused = None;
                log::info!(target: "meter", "Sparkling types: {n} new ticks on the checklist");
            }
            Err(code) => {
                k.send_after = self.now + if code == 0 || code >= 500 { RETRY_S } else { REFUSED_S };
                if k.refused.replace(code) != Some(code) {
                    log::info!(target: "meter", "Sparkling types: the checklist wasn't reached ({code}), tried again later");
                }
            }
        }
    }
}

/// Whose picture it is; None: the OCR helper said nothing at all.
fn read_uid(im: &Image, ocr: &dyn Reader, known: &[String]) -> Option<Result<String, Problem>> {
    let text = ocr.read(&head_crops(im), &IndexMap::new(), &IndexMap::new());
    let line = |n: &str| text.get(n).map_or("", String::as_str);
    if line("uid0").is_empty() && line("uid1").is_empty() {
        return None;
    }
    let uids = [uid_in(line("uid0")), uid_in(line("uid1"))];
    Some(whose(&uids, known))
}

impl Meter {
    /// Once a second from the loop: starts a look for new Aniilog pictures, at most every ten seconds and never in a
    /// fight.
    pub fn aniilog_tick(&mut self, now: f64) {
        if now < self.aniilog.next || self.fight.is_some() || self.args.replay {
            return;
        }
        self.aniilog.next = now + LOOK_S;
        if matches!(self.args.cfg.get("aniilog_ticks"), Value::Bool(false)) {
            return;
        }
        let (Some(uid), Some(submitter)) = (self.uid.clone(), self.submitter.clone().filter(|s| !s.dev_plugins && !s.silent())) else { return };
        let known = self.aniilog.known.clone();
        // (still at the last look: that one goes on)
        let Ok(needs_icons) = known.try_lock().map(|k| k.needs_icons) else { return };
        if needs_icons {
            self.load_icons();
            self.poll_icons(); // (a resting meter's look doesn't)
            if self.icons_state.as_deref() != Some("ready") {
                return;
            }
        }
        let look = Look { data: self.env.data.clone(), res: self.env.res.clone(), player_log: self.args.player_log.clone(), uid, submitter,
            icons_ready: needs_icons, types: self.types.quiet(now).then(|| self.types.types.clone()), now };
        let _ = std::thread::Builder::new().name("aniilog".into()).spawn(move || {
            alogs_capture::input::background_thread();
            let mut k = known.lock().unwrap_or_else(|e| e.into_inner());
            look.go(&mut k);
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    /// A made-up portrait: patches of colour, another one for each number.
    fn portrait(n: usize) -> Image {
        let mut im = Image::new(Mode::Rgba, 96, 96, &[0, 0, 0, 0]);
        let mut seed = n as u32 * 7919 + 17;
        let mut colours = vec![];
        for _ in 0..36 {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            colours.push([(seed >> 24) as u8, (seed >> 16) as u8, (seed >> 11) as u8, 255]);
        }
        for y in 4..92 {
            for x in 4..92 {
                im.px_mut(x, y).copy_from_slice(&colours[y / 16 * 6 + x / 16]);
            }
        }
        im
    }

    fn some_aniilogs() -> Aniilogs {
        let of = |from: usize, n: usize| (0..n).map(|i| Form { id: (from + i) as i64, icon: (from + i).to_string() }).collect();
        // (all have types but the one that gets its look only through Aniimo Transmog)
        Aniilogs { forms: vec![("1000".into(), of(100, 20)), ("1001".into(), of(200, 9))], species: vec![17, 8], typed: (100..209).filter(|f| *f != 111).collect() }
    }

    /// How a place is drawn: `Plain` = caught, `Veiled` = only discovered.
    #[derive(Clone, Copy, PartialEq)]
    enum Place {
        Caught(Shine),
        NotFound,
    }
    const CAUGHT: Place = Place::Caught(Shine::Plain);

    /// A share picture as the game lays it out, its places drawn as `looks` says.
    fn picture(from: usize, looks: &[Place]) -> Image {
        let (mut left, mut rows) = (looks.len(), 0);
        while left > 0 {
            left = left.saturating_sub(ROWS[rows % 2].0);
            rows += 1;
        }
        let mut im = Image::new(Mode::Rgba, WIDTH, (706.0 + (rows - 1) as f64 * ROW) as usize, &[228, 238, 246, 255]);
        let (mut row, mut col) = (0, 0);
        for (i, look) in looks.iter().enumerate() {
            let (cx, cy) = (ROWS[row % 2].1 + col as f64 * STEP, FIRST_Y + row as f64 * ROW);
            let art = portrait(from + i).resize(ART, ART, Some(Filter::Bilinear));
            for y in -50i32..=50 {
                for x in -50i32..=50 {
                    let d = f64::from(x * x + y * y).sqrt();
                    let q = im.px_mut((cx.round() as i32 + x) as usize, (cy.round() as i32 + y) as usize);
                    let shown = if let Place::Caught(l) = look { *l } else { Shine::Veiled };
                    let rim = EDGES.iter().find(|e| e.0 == shown).unwrap().1.map(|v| v as u8);
                    if (41.0..=43.0).contains(&d) {
                        q[..3].copy_from_slice(&rim);
                    } else if d <= 42.0 {
                        let a = art.px((x + 61) as usize, (y + 61) as usize);
                        let mut c = if a[3] > 128 { [a[0], a[1], a[2]] } else { [250, 250, 250] };
                        if *look == Place::NotFound && a[3] > 128 {
                            c = [3, 5, 34];
                        }
                        if shown == Shine::Veiled {
                            c = [0, 1, 2].map(|k| (f64::from(c[k]) * 0.3 + [61.0, 61.0, 80.0][k] * 0.7) as u8);
                        }
                        q[..3].copy_from_slice(&c);
                    } else if d < 48.0 {
                        let by = if matches!(shown, Shine::Sparkling | Shine::Dazzling) { 6 } else { -5 };
                        for c in &mut q[..3] {
                            *c = (i32::from(*c) + by) as u8;
                        }
                    }
                }
            }
            col += 1;
            if col == ROWS[row % 2].0 {
                (row, col) = (row + 1, 0);
            }
        }
        im
    }

    fn art(icon: &str) -> Option<Image> {
        icon.parse().ok().map(portrait)
    }

    #[test]
    fn only_portraits_in_full_colours_are_caught_and_only_a_glow_is_sparkling() {
        let mut looks = vec![CAUGHT; 20];
        (looks[1], looks[9], looks[19]) = (Place::Caught(Shine::Sparkling), Place::Caught(Shine::Veiled), Place::NotFound);
        (looks[4], looks[7], looks[11]) = (Place::Caught(Shine::Dazzling), Place::Caught(Shine::Shadow), Place::Caught(Shine::Sparkling));
        let r = read_places(&picture(100, &looks), &some_aniilogs(), &art).unwrap().unwrap();
        assert_eq!((r.area.as_str(), r.places, r.caught.len()), ("1000", 20, 18));
        assert!(!r.caught.contains(&109) && !r.caught.contains(&119));
        assert_eq!((&r.sparkling, &r.dazzling, &r.shadow, &r.typeless), (&vec![101, 104, 107, 111], &vec![104], &vec![107], &vec![111]));
        let ids = |form: &str| r.ids().filter_map(|i| i.strip_prefix(&format!("aniimo:{form}:")).map(String::from)).collect::<Vec<_>>();
        assert_eq!((ids("107"), ids("104")), (vec!["standard".to_string(), "sparkling".into(), "shadow".into()], vec!["standard".to_string(), "sparkling".into(), "dazzling".into()]));
        assert_eq!((ids("101"), ids("111")), (vec!["standard".to_string()], vec!["standard".to_string(), "sparkling".into()]), "which type it is isn't told; the other one has none");
    }

    #[test]
    fn another_number_of_places_is_species_mode_or_not_known() {
        let read = |n: usize| read_places(&picture(100, &vec![CAUGHT; n]), &some_aniilogs(), &art);
        assert_eq!(read(17), Some(Err(Problem::Species)));
        assert_eq!(read(19), Some(Err(Problem::UnknownAniilog)));
        // as many places as an Aniilog has, but not its forms
        assert_eq!(read(9), Some(Err(Problem::UnknownAniilog)));
        assert_eq!(read_places(&picture(200, &[CAUGHT; 9]), &some_aniilogs(), &art).unwrap().unwrap().caught.len(), 9);
        // a photo of the same width
        assert_eq!(read_places(&Image::new(Mode::Rgba, WIDTH, 1920, &[90, 120, 60, 255]), &some_aniilogs(), &art), None);
    }

    #[test]
    fn whose_picture_it_is() {
        let some = |s: &str| Some(s.to_string());
        let known = ["123456789".to_string(), "987654321".to_string()];
        assert_eq!(uid_in("Player UID: 123 456 789"), some("123456789"));
        assert_eq!(uid_in("Player UID: l23456789"), some("123456789"));
        assert_eq!(uid_in("Player UID:"), None);
        assert_eq!(whose(&[some("12345678"), some("123456789")], &known), Ok(known[0].clone()));
        assert_eq!(whose(&[some("987654321"), None], &known), Ok(known[1].clone()));
        assert_eq!(whose(&[some("555555555"), some("555555555")], &known), Err(Problem::OtherUid));
        assert_eq!(whose(&[some("555555555"), some("555555556")], &known), Err(Problem::Unreadable));
        assert_eq!(whose(&[None, None], &known), Err(Problem::Unreadable));
    }

    #[derive(Default)]
    struct Fake {
        has: RefCell<BTreeSet<String>>,
        sent: RefCell<Vec<usize>>,
        down: bool,
    }

    impl Checklist for Fake {
        fn completed(&self, _: &str) -> Result<Vec<String>, u16> {
            if self.down { Err(0) } else { Ok(self.has.borrow().iter().cloned().collect()) }
        }
        fn add(&self, _: &str, set: &[&String]) -> Result<(), u16> {
            self.sent.borrow_mut().push(set.len());
            self.has.borrow_mut().extend(set.iter().map(|s| s.to_string()));
            Ok(())
        }
    }

    #[test]
    fn a_tick_taken_away_stays_away() {
        let dir = std::env::temp_dir().join(format!("alogs-aniilog-{}", std::process::id()));
        let path = store_path(&dir, "123456789");
        let mut store = Store::load(&path);
        let r = |caught: &[i64], sparkling: &[i64]| Reading { area: "1000".into(), places: 20, caught: caught.to_vec(), sparkling: sparkling.to_vec(), typeless: sparkling.to_vec(), missing: 5, ..Default::default() };
        store.take("a.png", 100, &r(&[1, 2, 3], &[2]), Some([3, 1, 0]));
        let site = Fake { has: RefCell::new(["aniimo:1:standard".to_string()].into()), ..Default::default() };
        // not reached: it waits, also over a restart
        assert_eq!(send(&mut store, "123456789", &Fake { down: true, ..Default::default() }, 110), Err(0));
        store.mark_read("a.png:1");
        store.save(&path).unwrap();
        let mut store = Store::load(&path);
        assert!(store.has_read("a.png:1") && store.waiting().len() == 4);
        assert_eq!(send(&mut store, "123456789", &site, 120), Ok(3));
        assert_eq!((store.0["aniilogs"]["1000"]["ticks"].as_i64(), store.0["aniilogs"]["1000"]["sent"].as_i64()), (Some(3), Some(120)));
        assert_eq!((&store.0["aniilogs"]["1000"]["unsure"], &store.0["aniilogs"]["1000"]["totals"]), (&json!(12), &json!([3, 1, 0])));
        // the player takes one away that was sent and one that was there before; only the new form goes with the next picture
        site.has.borrow_mut().clear();
        store.take("b.png", 200, &r(&[1, 2, 3, 4], &[2]), None);
        assert_eq!(send(&mut store, "123456789", &site, 210), Ok(1));
        assert_eq!(*site.sent.borrow(), vec![3, 1]);
        assert_eq!(*site.has.borrow(), BTreeSet::from(["aniimo:4:standard".to_string()]));
        // nothing new: nothing sent, and it says when that was seen
        store.take("c.png", 300, &r(&[1, 2, 3, 4], &[2]), None);
        assert!(store.waiting().is_empty());
        // an older picture's trouble doesn't hide the newest one's outcome
        store.outcome(250, Some(Problem::OtherUid));
        assert_eq!(store.0["last"], json!({ "at": 300, "problem": null }));
        // forgotten here: what the player took away on the site still isn't ticked again by the next picture
        store.forget();
        assert!(store.newest(20).is_none() && store.has_read("a.png:1"));
        store.take("d.png", 400, &r(&[1, 2, 3, 4, 5], &[2]), None);
        assert_eq!(store.waiting(), BTreeSet::from(["aniimo:5:standard".to_string()]));
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn share_pictures_are_found_once_newest_first() {
        let dir = std::env::temp_dir().join(format!("alogs-aniilog-find-{}", std::process::id()));
        let day = dir.join("26-12-31");
        std::fs::create_dir_all(&day).unwrap();
        let name = |n: u32| format!("202612310000{n:02}{}.png", "0a".repeat(16));
        for (n, w) in [(1, WIDTH), (2, WIDTH), (3, 700)] {
            Image::new(Mode::Rgba, w, 807, &[9, 9, 9, 255]).save_png(&day.join(name(n))).unwrap();
            let f = std::fs::File::options().write(true).open(day.join(name(n))).unwrap();
            f.set_modified(SystemTime::UNIX_EPOCH + Duration::from_secs(1000 + u64::from(n))).unwrap();
        }
        std::fs::write(day.join("PlayerPhotoMetaInfo.json"), "{}").unwrap();
        let (found, folders, early) = new_pictures(&dir, &HashMap::new(), &|_| false, 5000.0);
        assert_eq!((found.iter().map(|p| p.at).collect::<Vec<_>>(), folders.len(), early), (vec![1002, 1001], 1, false));
        let read = found[0].key.clone();
        assert_eq!(new_pictures(&dir, &HashMap::new(), &|k| k == read, 5000.0).0.len(), 1);
        assert!(new_pictures(&dir, &folders.into_iter().collect(), &|_| false, 5000.0).0.is_empty(), "a folder that didn't change isn't looked through");
        assert!(new_pictures(&dir, &HashMap::new(), &|_| false, 1003.0).2, "just written: later");
        assert_eq!((room(3239), room(807)), ((189, 195), (9, 15)));
        let _ = std::fs::remove_dir_all(dir);
    }

    /// Real pictures, only where their folder is named (ANIILOG_PICTURES, private: only numbers are printed), with this
    /// PC's game and the meter's data folder (ANIILOG_DATA).
    #[test]
    fn real_pictures() {
        let (Ok(pictures), Ok(data)) = (std::env::var("ANIILOG_PICTURES"), std::env::var("ANIILOG_DATA")) else { return };
        let data = PathBuf::from(data);
        let t = std::time::Instant::now();
        let (pm, _) = bundles::game(None).expect("the game");
        let all = aniilogs(&mut PmData::open(&pm).unwrap()).unwrap();
        println!("tables {:.2} s, forms {:?}, species {:?}", t.elapsed().as_secs_f64(), all.forms.iter().map(|f| f.1.len()).collect::<Vec<_>>(), all.species);
        if let Ok(order) = std::env::var("ANIILOG_ORDER") {
            let order: J = serde_json::from_str(&std::fs::read_to_string(order).unwrap()).unwrap();
            for (name, rows) in order.as_object().unwrap() {
                let ours = &all.forms.iter().find(|f| name.starts_with(&format!("{} ", f.0))).unwrap().1;
                assert_eq!(ours.iter().map(|f| f.id.to_string()).collect::<Vec<_>>(), rows.as_array().unwrap().iter().map(|r| r[0].as_str().unwrap().to_string()).collect::<Vec<_>>());
            }
        }
        let known = alogs_protocol::accounts::known_uids(&data);
        let mut n = 0;
        for f in std::fs::read_dir(pictures).unwrap().flatten().filter(|f| png_size(&f.path()).is_some_and(|s| s.0 == WIDTH)) {
            let t = std::time::Instant::now();
            let im = Image::open_png(&f.path()).unwrap();
            let opened = t.elapsed().as_secs_f64();
            let art = |icon: &str| Image::open_png(&data.join("icons").join("heads").join(format!("{icon}.png")));
            let r = read_places(&im, &all, &art).unwrap().unwrap();
            println!("{} places, {} caught, {} Sparkling ({} Dazzling, {} Shadow); open {opened:.2} s, all {:.2} s", r.places, r.caught.len(), r.sparkling.len(), r.dazzling.len(), r.shadow.len(), t.elapsed().as_secs_f64());
            // how far the numbers are from their limits
            let forms = &all.forms.iter().find(|f| f.0 == r.area).unwrap().1;
            let faces: Vec<Face> = forms.iter().map(|f| face(&art(&f.icon).unwrap())).collect();
            let (mut least, mut ahead, mut colours) = (1.0f32, 1.0f32, (9.0f32, 0.0f32));
            for (i, c) in places(&im).unwrap().iter().enumerate() {
                let at = (c.0.round() as i32, c.1.round() as i32);
                let own = fit(&im, at, &faces[i]);
                let next = faces.iter().enumerate().filter(|f| f.0 != i).map(|f| fit(&im, at, f.1).0).fold(-1.0, f32::max);
                least = least.min(own.0);
                ahead = ahead.min(own.0 - next);
                colours = (colours.0.min(own.1), colours.1.max(own.1));
            }
            println!("  worst fit {least:.3}, least ahead {ahead:.3}, colours {:.2} to {:.2}", colours.0, colours.1);
            let font = GameFont::load(&data.join("gamefont"), None, FONT_NAME).ok().map(NameReader::new);
            println!("  {} not caught; the game counts {:?}", r.missing, font.as_ref().and_then(|f| counts(&im, f)));
            if let Ok(ocr) = std::env::var("ANIILOG_OCR") {
                let ocr = Ocr::new(Path::new(&ocr)).unwrap();
                let t = std::time::Instant::now();
                println!("  UID known: {:?}, {:.2} s", read_uid(&im, &ocr, &known).map(|u| u.map(|_| ())), t.elapsed().as_secs_f64());
            }
            n += 1;
        }
        println!("{n} pictures");
        // the whole way in a data folder of its own, nobody signed in: read once, kept, nothing sent
        let Ok(res) = std::env::var("ANIILOG_OCR").map(|o| PathBuf::from(o).parent().unwrap().to_path_buf()) else { return };
        let dir = std::env::temp_dir().join(format!("alogs-aniilog-real-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("icons").join("heads")).unwrap();
        std::fs::copy(data.join("icons").join("icons.json"), dir.join("icons").join("icons.json")).unwrap();
        std::fs::create_dir_all(dir.join("gamefont")).unwrap();
        for f in std::fs::read_dir(data.join("gamefont")).unwrap().flatten() {
            std::fs::copy(f.path(), dir.join("gamefont").join(f.file_name())).unwrap();
        }
        for f in std::fs::read_dir(data.join("icons").join("heads")).unwrap().flatten() {
            std::fs::copy(f.path(), dir.join("icons").join("heads").join(f.file_name())).unwrap();
        }
        let now = unix(SystemTime::now());
        for uid in known {
            let look = super::Look { data: dir.clone(), res: res.clone(), player_log: PathBuf::new(), uid: uid.clone(), submitter: Submitter::new(dir.clone()), types: None, icons_ready: true, now };
            let mut k = Known::default();
            for _ in 0..2 {
                let t = std::time::Instant::now();
                look.go(&mut k);
                let s = Store::load(&store_path(&dir, &uid));
                let parts: Vec<String> = s.0["aniilogs"].as_object().unwrap().iter().map(|(a, v)| format!("{a}: {} of {}, {} Sparkling, unsure {}, sent {}", v["caught"], v["places"], v["sparkling"], v["unsure"], v["sent"])).collect();
                println!("a look {:.3} s: {} read, {} wait, last {}, {parts:?}", t.elapsed().as_secs_f64(), texts(&s.0["read"]).len(), s.waiting().len(), s.0["last"]["problem"]);
            }
        }
        let _ = std::fs::remove_dir_all(dir);
    }
}
