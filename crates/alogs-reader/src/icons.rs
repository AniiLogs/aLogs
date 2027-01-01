//! The game's own pictures behind the Party and Victory screens' icons (head portraits, card art, buff icons, Holo-
//! Battle Sim pictures) and the matchers that use them. Port of aLogs B16 `bossbar/icons.py`: the cache
//! (icons.json + PNGs in the data folder) is read here, and written from the game's Unity bundles by
//! `icons_extract::extract` when it's missing or from another game build (`Icons::load`).

use alogs_pil::ops::{darker, difference, lighter, multiply, subtract};
use alogs_pil::{Filter, Image, Mode};
use indexmap::IndexMap;
use serde_json::Value as J;
use std::cell::RefCell;
use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;

/// 13: `sim_gizmo_layers`, the names of a Core taken again (11 Dec 2026). 14: `sim_levels`, the Sim's level ids
/// by trial name and recommended level (17 Dec 2026). 15: `head_forms`, the form each portrait shows (25 Dec 2026).
/// 16: `profile`, the badges, avatar frames and titles of the Profile screen (26 Dec 2026). 17: its moving frames whole
/// (30 Dec 2026). 18: `kits` and `held_items`, every form's skills and the held items, for the Aniimo page (31 Dec 2026).
/// 19: `held_names`, what the held items are called. 20: `kits` with every skill's number and name, and the traits
/// (1 Jan 2027). 21: with every skill's element, and the elements' signs.
pub const CACHE_VERSION: i64 = 21;
pub const HEAD_SIZE: usize = 96;
pub const BUFF_SIZE: usize = 64;
pub const SIM_SIZE: usize = 96;
pub const SKILL_SIZE: usize = 64;

type BoxF = (f64, f64, f64, f64);

fn r(v: f64) -> i64 {
    v.round_ties_even() as i64
}

/// `count`, `mean` and `var` per band, as ImageStat (and icons.Stat) give them.
struct St {
    count: Vec<u64>,
    mean: Vec<f64>,
    var: Vec<f64>,
}

fn stat(img: &Image, mask: Option<&Image>) -> St {
    let h = img.histogram(mask);
    let (mut count, mut mean, mut var) = (vec![], vec![], vec![]);
    for band in h.chunks(256) {
        let n: u64 = band.iter().sum();
        let s = band.iter().enumerate().map(|(j, &c)| j as u64 * c).sum::<u64>() as f64;
        let s2 = band.iter().enumerate().map(|(j, &c)| (j * j) as u64 * c).sum::<u64>() as f64;
        count.push(n);
        mean.push(if n > 0 { s / n as f64 } else { 0.0 });
        var.push(if n > 0 { (s2 - s.powf(2.0) / n as f64) / n as f64 } else { 0.0 });
    }
    St { count, mean, var }
}

/// Masked normalized correlation of two same-size RGB images, averaged over the channels (-1..1).
pub fn ncc(a: &Image, b: &Image, mask: &Image) -> f64 {
    let (sa, sb) = (stat(a, Some(mask)), stat(b, Some(mask)));
    if sa.count[0] == 0 {
        return -1.0;
    }
    let cross = stat(&multiply(a, b), Some(mask)).mean;
    let mut out = 0.0;
    for k in 0..3 {
        let cov = cross[k] * 255.0 - sa.mean[k] * sb.mean[k];
        out += cov / ((sa.var[k] * sb.var[k]).powf(0.5) + 1e-6);
    }
    out / 3.0
}

/// Masked normalized correlation over all three channels together (-1..1).
pub fn ncc_pooled(a: &Image, b: &Image, mask: &Image) -> f64 {
    let (sa, sb) = (stat(a, Some(mask)), stat(b, Some(mask)));
    if sa.count[0] == 0 {
        return -1.0;
    }
    let cross = stat(&multiply(a, b), Some(mask)).mean;
    let ma = sa.mean.iter().sum::<f64>() / 3.0;
    let mb = sb.mean.iter().sum::<f64>() / 3.0;
    let cov = (0..3).map(|k| cross[k] * 255.0).sum::<f64>() / 3.0 - ma * mb;
    let va = (0..3).map(|k| sa.var[k] + sa.mean[k].powi(2)).sum::<f64>() / 3.0 - ma * ma;
    let vb = (0..3).map(|k| sb.var[k] + sb.mean[k].powi(2)).sum::<f64>() / 3.0 - mb * mb;
    cov / ((va * vb).powf(0.5) + 1e-6)
}

fn alpha(im: &Image) -> Image {
    im.split().pop().unwrap()
}
fn above(t: u8) -> impl Fn(u8) -> f64 {
    move |v| if v > t { 255.0 } else { 0.0 }
}
fn crop_int(im: &Image, b: BoxF) -> Image {
    im.crop_i(b.0 as i64, b.1 as i64, b.2 as i64, b.3 as i64)
}
fn rgb3(c: &Image) -> (Image, Image, Image) {
    let mut s = c.split().into_iter();
    (s.next().unwrap(), s.next().unwrap(), s.next().unwrap())
}

/// `(key, score, margin over the next name, its own key)` of a match.
pub type Match = (String, f64, f64, String);

fn ranked(best: IndexMap<String, (f64, String)>) -> Option<Match> {
    let mut v: Vec<(String, (f64, String))> = best.into_iter().collect();
    v.sort_by(|a, b| b.1.0.total_cmp(&a.1.0)); // stable: ties keep their order
    let (name, (s, key)) = v.first()?.clone();
    Some((name, s, s - v.get(1).map_or(-1.0, |x| x.1.0), key))
}

/// sorted(((score, key)...), reverse=True)
fn desc_keys(mut v: Vec<(f64, String)>) -> Vec<(f64, String)> {
    v.sort_by(|a, b| b.0.total_cmp(&a.0).then(b.1.cmp(&a.1)));
    v
}

/// An Aniimo's Core skill or Ultimate, as the game's tables name it.
pub struct Skill {
    pub aniimo: String,
    /// "core" or "ultimate"
    pub kind: String,
    pub id: String,
    pub name: String,
    pub icon: String,
}

/// A skill or trait an Aniimo can have, as the game's files say.
#[derive(Clone, Debug, PartialEq)]
pub struct KitSkill {
    /// Its picture's name.
    pub icon: String,
    /// "skill", "core", "ultimate" or "trait".
    pub kind: String,
    /// Its number in the game (an enhanced skill has the one of the skill it was).
    pub id: String,
    /// The number of its name in the game's texts (`Icons::kit_names`).
    pub name: String,
    /// Its element ("ice", "water"...); nothing for a trait.
    pub element: String,
}

pub struct Icons {
    pub build: J,
    pub heads: IndexMap<String, (String, Image)>,
    /// Head key -> the form it shows, as the game names it ("Prismana Form").
    pub head_forms: HashMap<String, String>,
    pub cards: IndexMap<String, (String, Image)>,
    pub buffs: IndexMap<String, J>,
    buff_art: HashMap<String, Image>,
    pub sim: J,
    pub sim_gizmos: J,
    /// A Core taken again, by the name the game shows for it -> [the Core's name, its level (2 or 3)].
    pub sim_gizmo_layers: J,
    /// The Sim's levels: level id -> [the trial's English name, its recommended level].
    pub sim_levels: J,
    /// Interlink week -> the Special Offering ids a player can pick that week (the game's own pick list).
    pub offer_pools: HashMap<String, Vec<String>>,
    pub skills: Vec<Skill>,
    /// "Name · Form" -> the skills and traits it can have (the Aniimo page).
    pub kits: HashMap<String, Vec<KitSkill>>,
    /// The pictures of the Aniimo's held items (three qualities share one).
    pub held_items: Vec<String>,
    /// The game's language ("en", "de_DE"...) -> such a picture -> the item's name.
    pub held_names: HashMap<String, HashMap<String, String>>,
    dir: std::path::PathBuf,
    kit_art: RefCell<HashMap<String, Option<Image>>>,
    kit_names: RefCell<Option<(String, Arc<HashMap<String, String>>)>>,
    skill_art: IndexMap<String, Image>,
    sim_art: IndexMap<(String, String), Image>,
    fades: HashMap<String, Image>,
    sized: RefCell<HashMap<(String, usize), Image>>,
    faded: RefCell<HashMap<(usize, String), Image>>,
    cuts: RefCell<HashMap<(String, usize, (i64, i64, i64, i64), String), Option<(Image, Option<Image>, Image)>>>,
    card_sized: RefCell<HashMap<(String, usize, usize), Image>>,
    digits: RefCell<Option<IndexMap<char, Vec<Image>>>>,
    skill_sized: RefCell<HashMap<(String, usize), Vec<f32>>>,
}

/// What shows in one card's window, made small, and where the whole art lies over it at that size.
struct CardLook {
    crop: Image,
    w0: f64,
    h0: f64,
    ox0: f64,
    oy0: f64,
}

impl CardLook {
    fn new(im: &Image, window: BoxF, art: BoxF, n: usize) -> CardLook {
        let (x0, y0, x1, y1) = window;
        let h = r(n as f64 * (y1 - y0) / (x1 - x0)).max(4) as usize;
        let k = n as f64 / (x1 - x0);
        let crop = crop_int(im, window).convert(Mode::Rgb).resize(n, h, Some(Filter::Bilinear));
        CardLook { crop, w0: art.2 * k, h0: art.3 * k, ox0: (art.0 - x0) * k, oy0: (art.1 - y0) * k }
    }
}

fn fade_of(kind: &str) -> (&'static str, f64) {
    if kind == "lead" { ("ui_img_grabeggs_centeritem_mask1", 1.0) } else { ("ui_img_grabeggs_centeritem_mask2", 208.0 / 204.0) }
}

impl Icons {
    /// Is this fade ('team', 'lead') in the cache?
    pub fn has_fade(&self, kind: &str) -> bool {
        self.fades.contains_key(kind)
    }

    /// Are the Holo-Battle Sim pictures cached?
    pub fn has_sim_art(&self) -> bool {
        !self.sim_art.is_empty()
    }

    /// The cached icons, read from the game again when it was updated since (icons.py `Icons.load`); the error says
    /// why when the game can't be read.
    pub fn load(cache_dir: &Path, player_log: Option<&Path>) -> Result<Icons, String> {
        if let Some(icons) = Icons::open(cache_dir) {
            let Some((_, game)) = crate::bundles::game(player_log) else { return Ok(icons) };
            match crate::bundles::build(&game) {
                None => return Ok(icons),
                Some(b) if icons.build.as_str() == Some(b.as_str()) => return Ok(icons),
                _ => {}
            }
        }
        match crate::icons_extract::extract(cache_dir, player_log) {
            Ok(true) => Icons::open(cache_dir).ok_or_else(|| "the extracted icons can't be read".to_string()),
            Ok(false) => Err("the game install was not found".into()),
            Err(e) => Err(e),
        }
    }

    /// The cached pictures in `cache_dir`, or None when the cache is missing or from another version.
    pub fn open(cache_dir: &Path) -> Option<Icons> {
        let meta: J = serde_json::from_str(&std::fs::read_to_string(cache_dir.join("icons.json")).ok()?).ok()?;
        if meta.get("version").and_then(J::as_i64) != Some(CACHE_VERSION) {
            return None;
        }
        let png = |p: std::path::PathBuf| Image::open_png(&p).map(|i| i.convert(Mode::Rgba));
        let mut heads = IndexMap::new();
        for (k, n) in meta["heads"].as_object()? {
            heads.insert(k.clone(), (n.as_str().unwrap_or("").to_string(), png(cache_dir.join("heads").join(format!("{k}.png")))?));
        }
        let mut cards = IndexMap::new();
        if let Some(c) = meta.get("cards").and_then(J::as_object) {
            for (k, n) in c {
                cards.insert(k.clone(), (n.as_str().unwrap_or("").to_string(), png(cache_dir.join("cards").join(format!("{k}.png")))?));
            }
        }
        let buffs: IndexMap<String, J> = meta["buffs"].as_object()?.iter().map(|(k, v)| (k.clone(), v.clone())).collect();
        let mut buff_art = HashMap::new();
        for b in buffs.values() {
            let icon = b["icon"].as_str()?.to_string();
            if !buff_art.contains_key(&icon) {
                buff_art.insert(icon.clone(), alpha(&png(cache_dir.join("buffs").join(format!("{icon}.png")))?));
            }
        }
        let mut skills = Vec::new();
        let mut skill_art = IndexMap::new();
        for s in meta.get("skills").and_then(J::as_array).into_iter().flatten() {
            let g = |k: &str| s[k].as_str().unwrap_or("").to_string();
            let icon = g("icon");
            if !skill_art.contains_key(&icon) {
                skill_art.insert(icon.clone(), png(cache_dir.join("skills").join(format!("{icon}.png")))?);
            }
            skills.push(Skill { aniimo: g("aniimo"), kind: g("kind"), id: g("id"), name: g("name"), icon });
        }
        let sim = meta.get("sim").cloned().unwrap_or(J::Object(Default::default()));
        let mut sim_art = IndexMap::new();
        if let Some(s) = sim.as_object() {
            for (sid, v) in s {
                for part in ["series", "core", "transform"] {
                    if v.get(format!("{part}_art")).is_some_and(|a| !a.is_null() && a != &J::Bool(false) && a != "") {
                        sim_art.insert((part.to_string(), sid.clone()), png(cache_dir.join("sim").join(format!("{part}_{sid}.png")))?);
                    }
                }
            }
        }
        let mut fades = HashMap::new();
        for k in ["team", "lead"] {
            if meta.get(format!("{k}_fade")).is_some_and(|v| v.as_bool() != Some(false) && !v.is_null()) {
                fades.insert(k.to_string(), Image::open_png(&cache_dir.join(format!("{k}_fade.png")))?.convert(Mode::L));
            }
        }
        Some(Icons {
            build: meta.get("build").cloned().unwrap_or(J::Null),
            heads,
            head_forms: meta.get("head_forms").and_then(J::as_object).map(|m| m.iter().filter_map(|(k, v)| Some((k.clone(), v.as_str()?.to_string()))).collect()).unwrap_or_default(),
            cards,
            buffs,
            buff_art,
            sim_gizmos: meta.get("sim_gizmos").cloned().unwrap_or(J::Object(Default::default())),
            sim_gizmo_layers: meta.get("sim_gizmo_layers").cloned().unwrap_or(J::Object(Default::default())),
            sim_levels: meta.get("sim_levels").cloned().unwrap_or(J::Object(Default::default())),
            offer_pools: meta.get("offer_pools").and_then(J::as_object).map(|m| m.iter().map(|(k, v)| (k.clone(), v.as_array().map(|a| a.iter().map(|x| x.as_i64().map_or_else(|| x.as_str().unwrap_or("").to_string(), |i| i.to_string())).collect()).unwrap_or_default())).collect()).unwrap_or_default(),
            skills,
            kits: meta
                .get("kits")
                .and_then(|k| serde_json::from_value::<HashMap<String, Vec<[String; 5]>>>(k.clone()).ok())
                .map(|m| m.into_iter().map(|(who, all)| (who, all.into_iter().map(|[icon, kind, id, name, element]| KitSkill { icon, kind, id, name, element }).collect())).collect())
                .unwrap_or_default(),
            held_items: meta.get("held_items").and_then(|k| serde_json::from_value(k.clone()).ok()).unwrap_or_default(),
            held_names: meta.get("held_names").and_then(|k| serde_json::from_value(k.clone()).ok()).unwrap_or_default(),
            dir: cache_dir.to_path_buf(),
            kit_art: RefCell::new(HashMap::new()),
            kit_names: RefCell::new(None),
            skill_art,
            sim,
            sim_art,
            fades,
            sized: RefCell::new(HashMap::new()),
            faded: RefCell::new(HashMap::new()),
            cuts: RefCell::new(HashMap::new()),
            card_sized: RefCell::new(HashMap::new()),
            skill_sized: RefCell::new(HashMap::new()),
            digits: RefCell::new(None),
        })
    }

    fn head_sized(&self, key: &str, side: usize) -> Image {
        let k = (key.to_string(), side);
        if let Some(i) = self.sized.borrow().get(&k) {
            return i.clone();
        }
        let i = self.heads[key].1.resize(side, side, Some(Filter::Bilinear));
        self.sized.borrow_mut().insert(k, i.clone());
        i
    }

    fn fade(&self, side: usize, kind: &str) -> Image {
        let k = (side, kind.to_string());
        if let Some(i) = self.faded.borrow().get(&k) {
            return i.clone();
        }
        let big = r(side as f64 * fade_of(kind).1) as usize;
        let o = ((big as i64 - side as i64).div_euclid(2)) as i64;
        let i = self.fades[kind].resize(big, big, Some(Filter::Bilinear)).crop_i(o, o, o + side as i64, o + side as i64);
        self.faded.borrow_mut().insert(k, i.clone());
        i
    }

    fn cut(&self, key: &str, side: usize, bx: (i64, i64, i64, i64), fade: &str) -> Option<(Image, Option<Image>, Image)> {
        let k = (key.to_string(), side, bx, fade.to_string());
        if let Some(c) = self.cuts.borrow().get(&k) {
            return c.clone();
        }
        let part = self.head_sized(key, side).crop_i(bx.0, bx.1, bx.2, bx.3);
        let (shown, mask, least) = if !fade.is_empty() {
            let shown = multiply(&alpha(&part), &self.fade(side, fade).crop_i(bx.0, bx.1, bx.2, bx.3));
            let mask = shown.point(above(64));
            (Some(shown), mask, 0.15)
        } else {
            (None, alpha(&part).point(above(200)), 0.3)
        };
        let frac = 255.0 * mask.histogram(None)[255] as f64 / (mask.width * mask.height) as f64;
        let cut = if frac < least * 255.0 { None } else { Some((part.convert(Mode::Rgb), shown, mask)) };
        let mut cuts = self.cuts.borrow_mut();
        if cuts.len() >= 6000 {
            cuts.clear();
        }
        cuts.insert(k, cut.clone());
        cut
    }

    /// How well a head's picture fits what shows through `window`: (head key, scale, dx, dy) -> the match. The head's
    /// picture lies at `square` = (x, y, side) before its scale and shift.
    fn head_look<'a>(&'a self, im: &Image, window: BoxF, square: (f64, f64, f64), n: usize, fade: &'a str) -> impl Fn(&str, f64, i64, i64) -> f64 + 'a {
        let (x0, y0, x1, y1) = window;
        let h = r(n as f64 * (y1 - y0) / (x1 - x0)).max(4) as usize;
        let k = n as f64 / (x1 - x0);
        let crop = crop_int(im, window).convert(Mode::Rgb).resize(n, h, Some(Filter::Bilinear));
        let fade = if self.fades.contains_key(fade) { fade } else { "" };
        let card = if fade.is_empty() {
            None
        } else {
            let m = alogs_pil::ops::Stat::new(&crop, None).mean();
            Some(Image::new(Mode::Rgb, n, h, &[m[0] as u8, m[1] as u8, m[2] as u8]))
        };
        let side0 = square.2 * k;
        let (ox0, oy0) = ((square.0 - x0) * k, (square.1 - y0) * k);
        move |key: &str, scale: f64, dx: i64, dy: i64| -> f64 {
            let side = (side0 * scale) as i64;
            let ox = r(ox0 + (side0 - side as f64) / 2.0) + dx;
            let oy = r(oy0 + (side0 - side as f64) / 2.0) + dy;
            if ox > 0 || oy > 0 || ox + side < n as i64 || oy + side < h as i64 {
                return -1.0;
            }
            let bx = (-ox, -oy, -ox + n as i64, -oy + h as i64);
            let Some((rgb, shown, mask)) = self.cut(key, side as usize, bx, fade) else { return -1.0 };
            match (&card, shown) {
                (Some(c), Some(s)) => ncc_pooled(&crop, &Image::composite(&rgb, c, &s), &mask),
                _ => ncc_pooled(&crop, &rgb, &mask),
            }
        }
    }

    /// A head's best match over small changes of size and place.
    fn head_best(score: &impl Fn(&str, f64, i64, i64) -> f64, key: &str) -> f64 {
        let mut s = f64::NEG_INFINITY;
        for sc in [0.95, 1.0, 1.05] {
            for dx in -2..=2 {
                for dy in -2..=2 {
                    s = s.max(score(key, sc, dx, dy));
                }
            }
        }
        s
    }

    /// The Aniimo whose portrait shows through `window`; `square` = (x, y, side) of its whole square. `fade`: "",
    /// "team" or "lead".
    pub fn head(&self, im: &Image, window: BoxF, square: (f64, f64, f64), n: usize, fade: &str) -> Option<Match> {
        let score = self.head_look(im, window, square, n, fade);
        let first = desc_keys(self.heads.keys().map(|key| (score(key, 1.0, 0, 0), key.clone())).collect());
        let mut best: IndexMap<String, (f64, String)> = IndexMap::new();
        for (_, key) in first.into_iter().take(12) {
            let s = Self::head_best(&score, &key);
            let name = self.heads[&key].0.clone();
            if s > best.get(&name).map_or(-2.0, |b| b.0) {
                best.insert(name, (s, key));
            }
        }
        ranked(best)
    }

    /// The form in which the Aniimo `name` shows through `window` (as `head` takes it): (form, how far it's ahead of
    /// that Aniimo's next form, 1 when it has no other). None when the best fitting portrait's form isn't known.
    pub fn head_form(&self, im: &Image, window: BoxF, square: (f64, f64, f64), n: usize, fade: &str, name: &str) -> Option<(String, f64)> {
        let score = self.head_look(im, window, square, n, fade);
        let mut best: IndexMap<&str, f64> = IndexMap::new(); // form ("" when not known) -> its best portrait's match
        for (key, _) in self.heads.iter().filter(|(_, h)| h.0 == name) {
            let s = Self::head_best(&score, key);
            let b = best.entry(self.head_forms.get(key).map_or("", String::as_str)).or_insert(f64::NEG_INFINITY);
            *b = b.max(s);
        }
        let (form, s) = best.iter().max_by(|a, b| a.1.total_cmp(b.1)).map(|(f, s)| (*f, *s))?;
        let next = best.iter().filter(|(f, _)| **f != form).map(|(_, s)| *s).fold(f64::NEG_INFINITY, f64::max);
        (!form.is_empty()).then(|| (form.to_string(), if next.is_finite() { s - next } else { 1.0 }))
    }

    fn card_sized(&self, key: &str, w: usize, h: usize) -> Image {
        let k = (key.to_string(), w, h);
        if let Some(i) = self.card_sized.borrow().get(&k) {
            return i.clone();
        }
        let mut c = self.card_sized.borrow_mut();
        if c.len() > 4000 {
            c.clear();
        }
        let i = self.cards[key].1.resize(w, h, Some(Filter::Bilinear));
        c.insert(k, i.clone());
        i
    }

    /// How well one card art fits what shows in a card's window, the art a little bigger or smaller and a pixel or two
    /// off its place.
    fn card_score(&self, look: &CardLook, key: &str, scale: f64, dx: i64, dy: i64) -> f64 {
        let (n, h) = (look.crop.width, look.crop.height);
        let (w, hh) = (((look.w0 * scale) as i64).max(1), ((look.h0 * scale) as i64).max(1));
        let ox = r(look.ox0 + (look.w0 - w as f64) / 2.0) + dx;
        let oy = r(look.oy0 + (look.h0 - hh as f64) / 2.0) + dy;
        if ox > 0 || oy > 0 || ox + w < n as i64 || oy + hh < h as i64 {
            return -1.0;
        }
        let part = self.card_sized(key, w as usize, hh as usize).crop_i(-ox, -oy, -ox + n as i64, -oy + h as i64);
        let mask = alpha(&part).point(above(200));
        if (mask.histogram(None)[255] as f64) < 0.3 * (n * h) as f64 {
            return -1.0;
        }
        ncc_pooled(&look.crop, &part.convert(Mode::Rgb), &mask)
    }

    /// One card art's best fit over the sizes and places tried.
    fn card_fit(&self, look: &CardLook, key: &str) -> f64 {
        let mut s = f64::NEG_INFINITY;
        for sc in [0.96, 1.0, 1.04] {
            for dx in -2..=2 {
                for dy in -2..=2 {
                    s = s.max(self.card_score(look, key, sc, dx, dy));
                }
            }
        }
        s
    }

    /// The Aniimo whose card art shows in `window`; `art` = (x, y, w, h) of the whole art.
    pub fn card(&self, im: &Image, window: BoxF, art: BoxF, n: usize) -> Option<Match> {
        if self.cards.is_empty() {
            return None;
        }
        let look = CardLook::new(im, window, art, n);
        let first = desc_keys(self.cards.keys().map(|key| (self.card_score(&look, key, 1.0, 0, 0), key.clone())).collect());
        let mut best: IndexMap<String, (f64, String)> = IndexMap::new();
        for (_, key) in first.into_iter().take(12) {
            let s = self.card_fit(&look, &key);
            let name = self.cards[&key].0.clone();
            if s > best.get(&name).map_or(-2.0, |b| b.0) {
                best.insert(name, (s, key));
            }
        }
        ranked(best)
    }

    /// Every Aniimo's card art made the size it shows at in one card slot (`window`, `art` and `n` as `card` takes
    /// them), ahead of a match: what every card has in common is its slot, the same window onto the same place of
    /// whichever art is in it, so each art's part for a slot can be made before any card is on screen. `card` spent
    /// most of its time making them (0.53 of 0.65 s for the five slots, 17 Nov); found ready, it tries all 313 arts
    /// for a card in about 23 ms. At most `budget` arts are made a call (a third of a millisecond each), counted
    /// down; the number still to make is returned.
    pub fn warm_cards(&self, window: BoxF, art: BoxF, n: usize, budget: &mut usize) -> usize {
        let k = n as f64 / (window.2 - window.0);
        let (w, h) = (((art.2 * k) as i64).max(1) as usize, ((art.3 * k) as i64).max(1) as usize);
        let mut left = 0;
        for key in self.cards.keys() {
            if self.card_sized.borrow().contains_key(&(key.clone(), w, h)) {
                continue;
            }
            if *budget == 0 {
                left += 1;
                continue;
            }
            *budget -= 1;
            self.card_sized(key, w, h);
        }
        left
    }

    /// How well the card art of the Aniimo called `name` fits what shows in `window` (the same score `card` gives its
    /// winner), or None when the game has no card art under that name. One Aniimo's art is tried, not all of them: for
    /// a card whose name is already read, this says in a few ms whether the art agrees.
    pub fn card_of(&self, im: &Image, window: BoxF, art: BoxF, n: usize, name: &str) -> Option<f64> {
        self.card_form_of(im, window, art, n, name).map(|(score, _)| score)
    }

    /// `card_of` with the art that fits best: its key, the form of that Aniimo whose card it is (the game has a card
    /// art for each form: Jabster's are 10403, 1040301, 1040302 and 1040303). The first key wins a tie.
    pub fn card_form_of(&self, im: &Image, window: BoxF, art: BoxF, n: usize, name: &str) -> Option<(f64, String)> {
        let keys: Vec<&String> = self.cards.iter().filter(|(_, (called, _))| called == name).map(|(key, _)| key).collect();
        if keys.is_empty() {
            return None;
        }
        let look = CardLook::new(im, window, art, n);
        keys.into_iter().map(|key| (self.card_fit(&look, key), key.clone())).fold(None, |best: Option<(f64, String)>, x| match best {
            Some(b) if b.0 >= x.0 => Some(b),
            _ => Some(x),
        })
    }

    fn badge_look(rad: f64) -> (Image, Image, i64) {
        let k = (rad * 2.0).round_ties_even() / 2.0;
        let n = ((k * 1.2) as usize) * 2 + 1;
        let c = (n / 2) as f64;
        let mut img = Image::new(Mode::Rgb, n, n, &[128, 128, 128]);
        let mut mask = Image::new(Mode::L, n, n, &[0]);
        for (t, col) in [(1.07, [220u8, 220, 220]), (0.97, [60, 60, 75])] {
            let e = (c - k * t, c - k * t, c + k * t, c + k * t);
            alogs_pil::draw::ellipse(&mut img, e, Some(&col), None, 1);
            alogs_pil::draw::ellipse(&mut mask, e, Some(&[255]), None, 1);
        }
        let e = (c - k * 0.7, c - k * 0.7, c + k * 0.7, c + k * 0.7);
        alogs_pil::draw::ellipse(&mut img, e, Some(&[128, 128, 128]), None, 1);
        alogs_pil::draw::ellipse(&mut mask, e, Some(&[0]), None, 1);
        (img, mask, c as i64)
    }

    /// The centre of the skill badge nearest (x, y): (score, x, y).
    pub fn badge(&self, im: &Image, x: f64, y: f64, rad: f64, reach: i64, reach_y: Option<i64>, step: usize) -> (f64, f64, f64) {
        let (img, mask, c) = Self::badge_look(rad);
        let n = img.width as i64;
        let ry = reach_y.unwrap_or(reach);
        let at = |px: f64, py: f64| {
            let (x0, y0) = (r(px) - c, r(py) - c);
            ncc(&im.crop_i(x0, y0, x0 + n, y0 + n).convert(Mode::Rgb), &img, &mask)
        };
        // max() over (score, x, y): ties go to the larger x, then y
        let better = |a: (f64, f64, f64), b: (f64, f64, f64)| (a.0, a.1, a.2).partial_cmp(&(b.0, b.1, b.2)) == Some(std::cmp::Ordering::Greater);
        let mut best: Option<(f64, f64, f64)> = None;
        let mut dx = -reach;
        while dx <= reach {
            let mut dy = -ry;
            while dy <= ry {
                let cand = (at(x + dx as f64, y + dy as f64), x + dx as f64, y + dy as f64);
                if best.is_none_or(|b| better(cand, b)) {
                    best = Some(cand);
                }
                dy += step as i64;
            }
            dx += step as i64;
        }
        let mut best = best.unwrap();
        for _ in 0..(if step > 2 { 2 } else { 1 }) {
            let mut nb: Option<(f64, f64, f64)> = None;
            for dx in [-1.0, 0.0, 1.0] {
                for dy in [-1.0, 0.0, 1.0] {
                    let cand = (at(best.1 + dx, best.2 + dy), best.1 + dx, best.2 + dy);
                    if nb.is_none_or(|b| better(cand, b)) {
                        nb = Some(cand);
                    }
                }
            }
            best = nb.unwrap();
        }
        best
    }

    /// The series whose white glyph shows in `box`: (series id, overlap, margin), or None for an empty slot.
    pub fn sim_glyph(&self, im: &Image, b: BoxF) -> Option<(String, f64, f64)> {
        let crop = crop_int(im, b).convert(Mode::Rgb);
        let (rr, g, bb) = rgb3(&crop);
        let low = darker(&darker(&rr, &g), &bb);
        let high = lighter(&lighter(&rr, &g), &bb);
        let white = multiply(&low.point(above(200)), &subtract(&high, &low, 1.0, 0).point(|v| if v < 40 { 255.0 } else { 0.0 }));
        let outline = |m: &Image| -> Option<Image> {
            let m = m.point(above(128));
            let bx = m.getbbox()?;
            Some(m.crop_i(bx.0 as i64, bx.1 as i64, bx.2 as i64, bx.3 as i64).resize(48, 48, None).point(above(128)))
        };
        let shape = outline(&white)?;
        if shape.histogram(None)[255] < 200 {
            return None;
        }
        let mut res = Vec::new();
        for ((part, sid), art) in &self.sim_art {
            if part != "series" {
                continue;
            }
            let Some(rf) = outline(&alpha(art)) else { continue };
            let both = darker(&shape, &rf).histogram(None)[255];
            let either = lighter(&shape, &rf).histogram(None)[255];
            res.push((if either > 0 { both as f64 / either as f64 } else { 0.0 }, sid.clone()));
        }
        let res = desc_keys(res);
        let (s, sid) = res.first()?.clone();
        Some((sid, s, s - res.get(1).map_or(0.0, |x| x.0)))
    }

    /// The series whose Alpha Transformation shows in the Victory screen's round frame (`b`: the square around it):
    /// (series id, score, margin). The frame cuts a circle out of the portrait, a little under its top and 1.28 times the
    /// frame's width across; only the portrait's own pixels are compared, never what shows through around it. On 75 real
    /// Victory screens: the right alpha 0.68 to 0.91 and 0.49 or more ahead, everything else 0.43 at most.
    pub fn sim_alpha(&self, im: &Image, b: BoxF) -> Option<(String, f64, f64)> {
        const N: usize = 80;
        let crop = crop_int(im, b).convert(Mode::Rgb).resize(N, N, Some(Filter::Bilinear));
        let mut disc = Image::new(Mode::L, N, N, &[0]);
        alogs_pil::draw::ellipse(&mut disc, (5.0, 5.0, 75.0, 75.0), Some(&[255]), None, 1);
        let mut res = Vec::new();
        for ((_, sid), art) in self.sim_art.iter().filter(|((part, _), _)| part == "transform") {
            let mut best = -1.0f64;
            for side in [98usize, 102, 106] {
                let g = art.resize(side, (side * art.height / art.width.max(1)).max(1), Some(Filter::Bilinear));
                let (rgb, solid) = (g.convert(Mode::Rgb), alpha(&g).point(above(200)));
                let x = (N as i64 - side as i64) / 2;
                for dy in [-24i64, -21, -18, -15] {
                    let y = (N as i64 - g.height as i64) / 2 + dy;
                    let mut full = Image::new(Mode::Rgb, N, N, &[0, 0, 0]);
                    let mut mask = Image::new(Mode::L, N, N, &[0]);
                    full.paste(&rgb, x, y);
                    mask.paste(&solid, x, y);
                    best = best.max(ncc(&crop, &full, &darker(&mask, &disc)));
                }
            }
            res.push((best, sid.clone()));
        }
        let res = desc_keys(res);
        let (s, sid) = res.first()?.clone();
        Some((sid, s, s - res.get(1).map_or(-1.0, |x| x.0)))
    }

    /// The series whose `part` picture ("core") shows in `box`: (series id, score, margin).
    pub fn sim_picture(&self, im: &Image, b: BoxF, part: &str) -> Option<(String, f64, f64)> {
        const N: usize = 80;
        let crop = crop_int(im, b).convert(Mode::Rgb).resize(N, N, Some(Filter::Bilinear));
        let mut res = Vec::new();
        for ((p, sid), art) in &self.sim_art {
            if p != part {
                continue;
            }
            let mut best = -1.0f64;
            for side in [52usize, 58, 64, 70] {
                let g = art.thumbnail_filter(side, side, Filter::Bilinear);
                let mask = alpha(&g).point(above(160));
                let rgb = g.convert(Mode::Rgb);
                for dx in (-8..=8).step_by(4) {
                    for dy in (-8..=8).step_by(4) {
                        let x = (N as i64 - g.width as i64).div_euclid(2) + dx;
                        let y = (N as i64 - g.height as i64).div_euclid(2) + dy;
                        if x < 0 || y < 0 || x + g.width as i64 > N as i64 || y + g.height as i64 > N as i64 {
                            continue;
                        }
                        best = best.max(ncc(&crop.crop_i(x, y, x + g.width as i64, y + g.height as i64), &rgb, &mask));
                    }
                }
            }
            res.push((best, sid.clone()));
        }
        let res = desc_keys(res);
        let (s, sid) = res.first()?.clone();
        Some((sid, s, s - res.get(1).map_or(-1.0, |x| x.0)))
    }

    /// The buff of `kind` ("season" / "offering") whose white glyph shows in `box`: (icon, score, margin).
    pub fn buff(&self, im: &Image, b: BoxF, kind: &str, text_below: bool) -> Option<(String, f64, f64)> {
        let n = BUFF_SIZE;
        let crop = crop_int(im, b).convert(Mode::Rgb).resize(n, n, Some(Filter::Bilinear));
        let (rr, g, bb) = rgb3(&crop);
        let white = darker(&darker(&rr, &g), &bb);
        let white = Image::merge(Mode::Rgb, &[white.clone(), white.clone(), white]);
        let mut mask = Image::new(Mode::L, n, n, &[0]);
        let nf = n as f64;
        if text_below {
            alogs_pil::draw::rectangle(&mut mask, (0.0, 0.0, nf, (nf * 0.62).trunc()), &[255]);
        } else {
            alogs_pil::draw::ellipse(&mut mask, (nf * 0.1, nf * 0.1, nf * 0.9, nf * 0.9), Some(&[255]), None, 1);
        }
        let (sides, dxs, dys): ((f64, f64), Vec<i64>, Vec<i64>) = if text_below {
            ((0.98, 1.08), (-2..3).step_by(2).collect(), (-4..7).step_by(2).collect())
        } else {
            ((0.8, 0.96), (-2..5).step_by(2).collect(), (-4..9).step_by(2).collect())
        };
        // a set of icons: Python's iteration order is its hash order; sorted here (only ties could differ)
        let icons: std::collections::BTreeSet<String> =
            self.buffs.values().filter(|b| b["kind"].as_str() == Some(kind)).filter_map(|b| b["icon"].as_str().map(String::from)).collect();
        let mut res = Vec::new();
        for icon in icons {
            let mut best = -1.0f64;
            let mut side = (nf * sides.0) as usize;
            while side <= (nf * sides.1) as usize {
                let g = self.buff_art[&icon].resize(side, side, Some(Filter::Bilinear));
                let x0 = (n as i64 - side as i64).div_euclid(2);
                for &dx in &dxs {
                    for &dy in &dys {
                        let mut rf = Image::new(Mode::L, n, n, &[0]);
                        rf.paste(&g, x0 + dx, x0 + dy);
                        best = best.max(ncc(&white, &Image::merge(Mode::Rgb, &[rf.clone(), rf.clone(), rf]), &mask));
                    }
                }
                side += 2;
            }
            res.push((best, icon));
        }
        let res = desc_keys(res);
        let (s, icon) = res.first()?.clone();
        Some((icon, s, s - res.get(1).map_or(-1.0, |x| x.0)))
    }

    /// The buff ids for an icon.
    pub fn buffs_named(&self, icon: &str, kind: &str, level: Option<i64>) -> Vec<String> {
        self.buffs
            .iter()
            .filter(|(_, b)| b["icon"].as_str() == Some(icon) && b["kind"].as_str() == Some(kind) && level.is_none_or(|l| b.get("level").and_then(J::as_i64) == Some(l)))
            .map(|(k, _)| k.clone())
            .collect()
    }

    /// The Special Offering ids an offering icon can be in an Interlink week: of the offerings with that icon, the ones
    /// the game offers that week. Several offerings share an icon, but never within one week's pick list. All of them
    /// when the week or its list isn't known; None when the list is known and none of them is on it (the icon was
    /// misread: the game offers only what is on the list).
    pub fn offerings_for(&self, icon: &str, cycle: Option<&str>) -> Option<Vec<String>> {
        let ids = self.buffs_named(icon, "offering", None);
        let Some(pool) = cycle.and_then(|c| self.offer_pools.get(c)) else { return Some(ids) };
        let on: Vec<String> = ids.iter().filter(|k| pool.contains(k)).cloned().collect();
        (!on.is_empty()).then_some(on)
    }

    /// A picture of the Aniimo page (a skill, a held item, one of the page's signs) by its name; read when it's first asked
    /// for: hardly anybody needs all of them, and only on that page.
    pub fn kit_picture(&self, name: &str) -> Option<Image> {
        let mut kept = self.kit_art.borrow_mut();
        kept.entry(name.to_string()).or_insert_with(|| Image::open_png(&self.dir.join("kit").join(format!("{name}.png"))).map(|i| i.convert(Mode::Rgba))).clone()
    }

    /// What the skills are called in the game's language ("en", "de_DE"...): number of the name -> name. Nothing in one the
    /// game's own font at hand can't write.
    pub fn kit_names(&self, lang: &str) -> Arc<HashMap<String, String>> {
        let mut kept = self.kit_names.borrow_mut();
        if kept.as_ref().is_none_or(|k| k.0 != lang) {
            let read = std::fs::read(self.dir.join("kit").join(format!("names_{lang}.json"))).ok().and_then(|t| serde_json::from_slice(&t).ok());
            *kept = Some((lang.to_string(), Arc::new(read.unwrap_or_default())));
        }
        kept.as_ref().map(|k| k.1.clone()).unwrap_or_default()
    }

    /// Lets go of the Aniimo page's pictures and names (its page was left).
    pub fn drop_kit(&self) {
        self.kit_art.borrow_mut().clear();
        self.kit_names.replace(None);
    }

    /// Which Aniimo's Core skill (or Ultimate) a ready skill's circle shows, centred at (x, y) with radius `r` (pixels):
    /// (its place in `skills`, how well its icon fits, how far ahead of the next). A skill on cooldown or that can't be
    /// used fits none of them.
    pub fn skill(&self, im: &Image, (x, y, r): (f64, f64, f64), kind: &str) -> Option<(usize, f64, f64)> {
        const N: usize = 44;
        let inside = |i: usize| {
            let (a, b) = ((i % N) as f64 - 21.5, (i / N) as f64 - 21.5);
            a * a + b * b < (0.8 * 22.0) * (0.8 * 22.0)
        };
        // the pixels inside the circle, each channel about its mean, the whole at length 1
        let norm = |im: &Image| {
            let mut v: Vec<f32> = im.data.chunks_exact(3).enumerate().filter(|(i, _)| inside(*i)).flat_map(|(_, p)| [p[0], p[1], p[2]]).map(f32::from).collect();
            for c in 0..3 {
                let m = v.iter().skip(c).step_by(3).sum::<f32>() / (v.len() / 3) as f32;
                v.iter_mut().skip(c).step_by(3).for_each(|x| *x -= m);
            }
            let len = v.iter().map(|x| x * x).sum::<f32>().sqrt().max(1e-6);
            v.iter_mut().for_each(|x| *x /= len);
            v
        };
        let side = if kind == "core" { 40 } else { 35 };
        let mut sized = self.skill_sized.borrow_mut();
        // the look, shifted by up to one of its 44 pixels
        let px = 2.0 * r / N as f64;
        let looks: Vec<Vec<f32>> = (-1..=1)
            .flat_map(|dy| (-1..=1).map(move |dx| (f64::from(dx) * px, f64::from(dy) * px)))
            .map(|(dx, dy)| norm(&crop_int(im, (x - r + dx, y - r + dy, x + r + dx, y + r + dy)).convert(Mode::Rgb).resize(N, N, Some(Filter::Bilinear))))
            .collect();
        let mut best: Vec<(f64, usize)> = Vec::new();
        let mut seen: Vec<&str> = Vec::new();
        for (i, s) in self.skills.iter().enumerate().filter(|(_, s)| s.kind == kind) {
            if seen.contains(&s.icon.as_str()) {
                continue;
            }
            seen.push(&s.icon);
            let t = sized.entry((s.icon.clone(), side)).or_insert_with(|| {
                let art = self.skill_art[&s.icon].resize(side, side, Some(Filter::Bilinear));
                let mut on = Image::new(Mode::Rgb, N, N, &[0, 0, 0]);
                let at = (N - side) / 2;
                for (k, p) in art.data.chunks_exact(4).enumerate() {
                    let o = 3 * ((k / side + at) * N + k % side + at);
                    for c in 0..3 {
                        on.data[o + c] = (u16::from(p[c]) * u16::from(p[3]) / 255) as u8;
                    }
                }
                norm(&on)
            });
            let fit = looks.iter().map(|l| l.iter().zip(t.iter()).map(|(a, b)| a * b).sum::<f32>()).fold(f32::MIN, f32::max);
            best.push((f64::from(fit), i));
        }
        best.sort_by(|a, b| b.0.total_cmp(&a.0));
        let (s, i) = *best.first()?;
        Some((i, s, s - best.get(1).map_or(-1.0, |b| b.0)))
    }

    /// A lone white digit in `box` (a Season Buff's "Lv. N"): (digit, distance, margin) or None.
    pub fn digit(&self, im: &Image, b: BoxF) -> Option<(char, f64, f64)> {
        if self.digits.borrow().is_none() {
            let mut d: IndexMap<char, Vec<Image>> = IndexMap::new();
            let dir = std::env::var_os("WINDIR").map_or_else(|| std::path::PathBuf::from(r"C:\Windows"), std::path::PathBuf::from).join("Fonts");
            for fname in ["arialbd.ttf", "seguisb.ttf", "segoeui.ttf", "arial.ttf"] {
                let Some(font) = crate::text::Font::load(&dir.join(fname)) else { continue };
                for ch in "123456789".chars() {
                    let mut g = Image::new(Mode::L, 60, 80, &[0]);
                    font.draw(&mut g, 8.0, 0.0, &ch.to_string(), 60.0, 255);
                    if let Some(s) = shape(&g.point(above(128))) {
                        d.entry(ch).or_default().push(s);
                    }
                }
            }
            *self.digits.borrow_mut() = Some(d);
        }
        let crop = crop_int(im, b).convert(Mode::Rgb);
        let (rr, g, bb) = rgb3(&crop);
        let low = darker(&darker(&rr, &g), &bb);
        let high = lighter(&lighter(&rr, &g), &bb);
        let grey = subtract(&high, &low, 1.0, 0).point(|v| if v < 45 { 255.0 } else { 0.0 });
        let mut mask = multiply(&low.point(above(200)), &grey);
        let top = (mask.height as f64 * 0.18) as i64;
        let mw = mask.width as f64;
        alogs_pil::draw::rectangle(&mut mask, (0.0, 0.0, mw, top as f64), &[0]);
        let s = shape(&mask)?;
        let digits = self.digits.borrow();
        let mut res: Vec<(f64, char)> = digits
            .as_ref()?
            .iter()
            .map(|(d, ts)| {
                let m = ts.iter().map(|t| alogs_pil::ops::Stat::new(&difference(&s, t), None).mean()[0] / 255.0).fold(f64::INFINITY, f64::min);
                (m, *d)
            })
            .collect();
        res.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        if res.len() < 2 {
            return None;
        }
        Some((res[0].1, res[0].0, res[1].0 - res[0].0))
    }
}

/// A glyph's white pixels, cropped to them and set to 14x20 (None when there's hardly anything).
fn shape(mask: &Image) -> Option<Image> {
    let b = mask.getbbox()?;
    if (b.2 - b.0) * (b.3 - b.1) < 8 {
        return None;
    }
    Some(mask.crop_i(b.0 as i64, b.1 as i64, b.2 as i64, b.3 as i64).resize(14, 20, Some(Filter::Bilinear)))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A made-up portrait: a solid shape with its own colours, nothing around it.
    fn portrait(seed: usize) -> Image {
        let mut im = Image::new(Mode::Rgba, 96, 96, &[0, 0, 0, 0]);
        for y in 8..96 {
            for x in 10..86 {
                let v = |k: usize| ((((x + seed * 13) / (9 + seed * 4 + k)) * 71 + ((y + k * 7) / (7 + seed * 3)) * 53 + seed * 37 * (k + 1)) % 220) as u8 + 20;
                im.putpixel(x, y, &[v(0), v(1), v(2), 255]);
            }
        }
        im
    }

    #[test]
    fn the_alpha_in_the_round_frame_names_its_series_and_an_empty_frame_names_none() {
        let dir = std::env::temp_dir().join(format!("alogs-sim-alpha-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("sim")).unwrap();
        let mut sim = serde_json::Map::new();
        for sid in 0..4usize {
            portrait(sid).save_png(&dir.join("sim").join(format!("transform_{sid}.png"))).unwrap();
            sim.insert(sid.to_string(), json_entry(sid));
        }
        let meta = serde_json::json!({ "version": CACHE_VERSION, "heads": {}, "cards": {}, "buffs": {}, "sim": sim });
        std::fs::write(dir.join("icons.json"), meta.to_string()).unwrap();
        let ic = Icons::open(&dir).expect("the made-up icons");
        let _ = std::fs::remove_dir_all(&dir);
        let b = (437.0, 221.0, 563.0, 347.0);
        for sid in 0..4usize {
            let mut screen = Image::new(Mode::Rgb, 1000, 600, &[190, 180, 130]);
            let art = portrait(sid).resize(160, 160, Some(Filter::Bilinear));
            screen.paste_mask(&art, 420, 172, Some(&art));
            let (got, score, margin) = ic.sim_alpha(&screen, b).unwrap();
            assert_eq!(got, sid.to_string());
            assert!(score >= 0.58 && margin >= 0.15, "{sid}: {score:.2} by {margin:.2}");
        }
        let empty = ic.sim_alpha(&Image::new(Mode::Rgb, 1000, 600, &[190, 180, 130]), b).unwrap();
        assert!(empty.1 < 0.3, "an empty frame: {:.2}", empty.1);
    }

    fn json_entry(sid: usize) -> J {
        serde_json::json!({ "name": format!("Style {sid}"), "transform": format!("Alpha {sid}"), "transform_art": true })
    }
}
