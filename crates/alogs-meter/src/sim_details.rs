//! Holo-Battle Sim's Training Details screen, the last screen before a run ("Start Training"): the trial, its level
//! (which gives the difficulty), the Training Style picked and the team's five Aniimo in slots 01-05, each with its
//! CP. The read is kept in the Sim's state and sent with the run's Victory as `extra.setup.prep`, so the site can show
//! the fifth (swap-in) Aniimo, which the Victory screen doesn't, and the style picked at the start (a run can end with
//! another: that one is its alpha's, on the Victory screen).
//!
//! The portraits are named against the game's head art (party_icons.rs `portrait_read`, as on the Party screen); the
//! numbers by the game's own digits where the font is read, else by OCR. Places measured on a 2000x1125 picture of
//! the screen (mouse and keyboard layout).

use crate::edges::Edge::{Left, Right};
use crate::meter::Meter;
use crate::screens::{Heads, title_is};
use alogs_gamelog::difflib::ratio;
use alogs_pil::ops::{autocontrast, expand};
use alogs_pil::{Filter, Image, Mode};
use alogs_pyval::{Dict, Value, dict};
use alogs_reader::prep;
use indexmap::IndexMap;
use regex::Regex;
use std::sync::LazyLock;

type BoxF = (f64, f64, f64, f64);

/// The five slots.
pub const TD_SLOTS: usize = 5;
/// Slot 01's portrait centre (x a share of the 16:9 area's width, y of the height) and the step to the next slot.
pub const TD_SLOT_X: f64 = 0.7225;
pub const TD_SLOT_Y: f64 = 0.809;
pub const TD_SLOT_PITCH: f64 = 0.054;
/// The head art's whole square, its side a share of the 16:9 area's width.
pub const TD_SQUARE: f64 = 0.077;
/// What shows of the portrait inside its frame, clear of the frame's edge and the slot number (offsets from the
/// centre, shares of the width).
pub const TD_WINDOW: BoxF = (-0.016, -0.021, 0.019, 0.0095);
/// The CP under a portrait, right of its element marks (offsets from the centre, shares of the width).
pub const TD_CP: BoxF = (-0.004, 0.0165, 0.0185, 0.029);
/// The trial's name, its level's line ("Recommended: Lv. 73", then "CP 3600"; until Season 2 only "Lv. 73") and the
/// style's name (shares of the 16:9 area).
pub const TD_TRIAL: BoxF = (0.03, 0.77, 0.30, 0.84);
pub const TD_LEVEL: BoxF = (0.03, 0.85, 0.30, 0.89);
pub const TD_STYLE: BoxF = (0.70, 0.375, 0.97, 0.44);
/// At most a read this often while the screen is up.
pub const TD_EVERY_S: f64 = 1.0;
/// Reads this close together are the same visit of the screen: what one read missed, the one before keeps.
pub const TD_SAME_VISIT_S: f64 = 10.0;
/// A read older than this when a run is sent is not that run's.
pub const TD_KEEP_S: f64 = 7200.0;
/// A level and the difficulty it is (the game's rogue_difficulty_data, its English names): Challenge was 63 in
/// Season 1, 65 since.
pub const SIM_LEVELS: [(i64, &str); 6] = [(50, "Easy"), (55, "Normal"), (60, "Hard"), (63, "Challenge"), (65, "Challenge"), (73, "Trial")];

fn letters(s: &str) -> String {
    s.to_lowercase().chars().filter(|c| c.is_ascii_lowercase()).collect()
}

fn cap(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        Some(f) => f.to_uppercase().collect::<String>() + &c.as_str().to_lowercase(),
        None => String::new(),
    }
}

/// Is this screen read the Training Details screen? Its "Start Training" button, or its title.
pub fn training_details(h: &Heads) -> bool {
    let go = letters(h.get("td").map_or("", String::as_str));
    go.contains("starttrain") || title_is(h.get("h").map_or("", String::as_str), "trainingd")
}

/// The difficulty a trial's level is, None for a level that isn't one.
pub fn difficulty_of(level: i64) -> Option<&'static str> {
    SIM_LEVELS.iter().find(|l| l.0 == level).map(|l| l.1)
}

/// The trial's name as the Victory screen gives it: "Earth Training", or "Training of Earth" kinds.
pub fn parse_trial(text: &str) -> Option<String> {
    static OF: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)\b(training|trial|crucible)\s*of\s*([a-z]{3,12})\b").unwrap());
    static PLAIN: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)\b([a-z]{3,12})\s*(training|trial)\b").unwrap());
    if let Some(m) = OF.captures(text) {
        return Some(format!("{} of {}", cap(&m[1]), cap(&m[2])));
    }
    let m = PLAIN.captures(text)?;
    Some(format!("{} {}", cap(&m[1]), cap(&m[2])))
}

/// The trial's name as the game's own level list spells it (`Icons::sim_levels` names), when the screen's text holds
/// one: any name works ("Water Challenge" too), not only the shapes `parse_trial` knows. The longest name that fits wins.
pub fn trial_from_names<'a>(text: &str, names: impl IntoIterator<Item = &'a str>) -> Option<String> {
    let key = |s: &str| s.chars().filter(char::is_ascii_alphabetic).map(|c| c.to_ascii_lowercase()).collect::<String>();
    let seen = key(text);
    names
        .into_iter()
        .filter(|n| {
            let k = key(n);
            k.len() >= 3 && seen.contains(&k)
        })
        .max_by_key(|n| key(n).len())
        .map(str::to_string)
}

/// "Lv. 73" or "Recommended: Lv. 73 CP 3600" -> 73. A number without "Lv" counts only when it's all there is, so a CP
/// or a stray number beside the words is never the level.
pub fn parse_level(text: &str) -> Option<i64> {
    static LV: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)l\W?v\W*(\d{2,3})(?:\D|$)").unwrap());
    static BARE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^[^\da-zA-Z]*(\d{2,3})[^\da-zA-Z]*$").unwrap());
    let t = text.replace(['O', 'o'], "0");
    let n: i64 = LV.captures(text).or_else(|| LV.captures(&t)).or_else(|| BARE.captures(&t)).and_then(|m| m[1].parse().ok())?;
    (1..=100).contains(&n).then_some(n)
}

/// A CP as OCR read it: its digits, 2 to 5 of them.
pub fn parse_cp(text: &str) -> Option<i64> {
    let d: String = text.replace(['O', 'o'], "0").chars().filter(|c| !c.is_whitespace() && *c != ',' && *c != '.').collect();
    let m = Regex::new(r"\d{2,5}").unwrap().find_iter(&d).map(|m| m.as_str().to_string()).max_by_key(String::len)?;
    m.parse().ok().filter(|v| (10..100_000).contains(v))
}

/// The style's name: the game's own style it reads as (`styles`), else a plain word when the game's aren't known.
pub fn parse_style(text: &str, styles: &[String]) -> Option<String> {
    let t = letters(text);
    if t.len() < 3 {
        return None;
    }
    if styles.is_empty() {
        let w = text.split_whitespace().next()?;
        return Regex::new(r"^[A-Z][a-z]{2,15}$").unwrap().is_match(w).then(|| w.to_string());
    }
    let mut best: Option<(f64, &String)> = None;
    for s in styles {
        let r = ratio(&t, &letters(s));
        if best.is_none_or(|b| r > b.0) {
            best = Some((r, s));
        }
    }
    best.filter(|b| b.0 >= 0.8).map(|b| b.1.clone())
}

/// Each slot's (portrait window, the head art's square (x, y, side), CP box) in screen px. `ux`: the window's right edge.
pub fn slot_boxes(u: f64, ux: f64, h: f64) -> Vec<(BoxF, (f64, f64, f64), BoxF)> {
    (0..TD_SLOTS)
        .map(|i| {
            let (cx, cy) = (ux + u * (TD_SLOT_X + TD_SLOT_PITCH * i as f64), h * TD_SLOT_Y);
            let at = |b: BoxF| (cx + u * b.0, cy + u * b.1, cx + u * b.2, cy + u * b.3);
            let side = u * TD_SQUARE;
            (at(TD_WINDOW), (cx - side / 2.0, cy - side / 2.0, side), at(TD_CP))
        })
        .collect()
}

/// Dark text on the screen's light ground, as dark text on white for OCR.
fn prep_dark(im: &Image, b: BoxF, k: f64, size: f64) -> Image {
    let c = im.crop_i(b.0 as i64, b.1 as i64, b.2 as i64, b.3 as i64).convert(Mode::L);
    let c = c.resize(((c.width as f64 * size / k) as usize).max(1), ((c.height as f64 * size / k) as usize).max(1), Some(Filter::Lanczos));
    expand(&autocontrast(&c, (2.0, 2.0)), 20, &[255])
}

/// The screen's text, prepared for one OCR call: tdtrial, tdlv, tdstyle, tdcp0-4. The trial and its level are at the
/// window's left edge, the style and the team at its right one.
pub fn details_crops(im: &Image, u: f64, h: f64) -> IndexMap<String, Image> {
    let k = u / 2000.0;
    let (left, right) = (Left.x(im.width as f64, u), Right.x(im.width as f64, u));
    let b = |ux: f64, x: BoxF| (ux + u * x.0, h * x.1, ux + u * x.2, h * x.3);
    let mut crops = IndexMap::new();
    crops.insert("tdtrial".into(), prep_dark(im, b(left, TD_TRIAL), k, 1.0));
    crops.insert("tdlv".into(), prep_dark(im, b(left, TD_LEVEL), k, 2.0));
    crops.insert("tdstyle".into(), prep_dark(im, b(right, TD_STYLE), k, 1.0));
    for (i, (_, _, cp)) in slot_boxes(u, right, h).into_iter().enumerate() {
        crops.insert(format!("tdcp{i}"), prep::prep_text(im, cp, k, 190, 3.0, 24));
    }
    crops
}

fn opt_s(v: &Option<String>) -> Value {
    v.clone().map_or(Value::None, Value::Str)
}

fn opt_i(v: Option<i64>) -> Value {
    v.map_or(Value::None, Value::Int)
}

/// Does a Victory screen's team hold this Aniimo (its name read a letter off allowed)?
fn in_team(team: &[String], name: &str) -> bool {
    let n = letters(name);
    team.iter().any(|t| ratio(&letters(t), &n) >= 0.8)
}

fn same_difficulty(a: &str, b: &str) -> bool {
    let f = |s: &str| {
        let l = letters(s);
        if l == "common" { "normal".to_string() } else { l }
    };
    f(a) == f(b)
}

/// The Training Details read (`details`: trial, level, difficulty, style, party) into a Victory's `setup` as `prep`;
/// `trial` and `difficulty` are the Victory screen's. The one Aniimo of the five not in the Victory's team is marked
/// `swap`. Where the two screens disagree on the trial or the difficulty, the Victory's stand and `prep.mismatch`
/// names what disagreed (returned too). The style picked there stays in `prep`: a run can end with another one, so it
/// never stands in for the Victory screen's (its alpha's, `sim_pictures`).
pub fn merge_details(setup: &mut Dict, details: &Dict, trial: &Value, difficulty: &Value) -> Vec<String> {
    let mut prep = Dict::new();
    for k in ["trial", "level", "difficulty", "style"] {
        prep.insert(k.into(), details.at(k).clone());
    }
    let team: Vec<String> = setup.at("team").as_list().cloned().unwrap_or_default().iter()
        .filter_map(|m| m.get("name").as_str().map(str::to_string)).collect();
    let mut party: Vec<Value> = details.at("party").as_list().cloned().unwrap_or_default();
    let names: Vec<Option<String>> = party.iter().map(|p| p.get("name").as_str().map(str::to_string)).collect();
    if !team.is_empty() && names.iter().all(Option::is_some) {
        let out: Vec<usize> = names.iter().enumerate().filter(|(_, n)| !in_team(&team, n.as_deref().unwrap())).map(|(i, _)| i).collect();
        if let [one] = out[..] {
            let mut d = party[one].as_dict().cloned().unwrap_or_default();
            d.insert("swap".into(), Value::Bool(true));
            party[one] = Value::Dict(d);
        }
    }
    prep.insert("party".into(), Value::List(party));
    let mut mismatch = vec![];
    if let (Some(a), Some(b)) = (details.at("trial").as_str(), trial.as_str())
        && ratio(&letters(a), &letters(b)) < 0.8
    {
        mismatch.push("trial".to_string());
    }
    if let (Some(a), Some(b)) = (details.at("difficulty").as_str(), difficulty.as_str())
        && !same_difficulty(a, b)
    {
        mismatch.push("difficulty".to_string());
    }
    if !mismatch.is_empty() {
        prep.insert("mismatch".into(), Value::List(mismatch.iter().map(|m| Value::Str(m.clone())).collect()));
    }
    setup.insert("prep".into(), Value::Dict(prep));
    mismatch
}

impl Meter {
    /// The game's Training Style names (the icons' Sim pictures), [] without the game's icons.
    fn sim_style_names(&self) -> Vec<String> {
        let Some(ic) = &self.icons else { return vec![] };
        ic.sim.as_object().map_or(vec![], |o| o.values().filter_map(|v| v.get("name").and_then(|n| n.as_str()).map(str::to_string)).collect())
    }

    /// The Training Details screen read: the trial, the level and its difficulty, the style, and each slot's Aniimo
    /// and CP, kept in `sim.details` for the run's Victory. What this read missed, a read of the same visit keeps.
    pub fn sim_training_details(&mut self, im: &Image, now: f64, u: f64, h: f64) {
        if self.fight.is_some() || now - self.sim.details_tried < TD_EVERY_S {
            return;
        }
        self.sim.details_tried = now;
        self.load_icons();
        let t = self.ocr.read(&details_crops(im, u, h), &IndexMap::new(), &IndexMap::new());
        let get = |k: &str| t.get(k).map_or("", String::as_str);
        let slots = slot_boxes(u, Right.x(im.width as f64, u), h);
        // the numbers by the game's own digits where its font is read; OCR's where not, or where they don't read
        let cp_font: Vec<Option<i64>> = match self.name_reader() {
            Some(r) => slots.iter().map(|s| r.number(im, s.2, 0.05, false, true, false)).collect(),
            None => vec![None; TD_SLOTS],
        };
        // the level: only one the game's Sim has, and only from this page's own line. The page before the team shows
        // the same line where this one has the trial's name; its level is never taken (another difficulty may be picked
        // after the look), and being back there ends what was read of the level: a wrong level is worse than none
        let is_level = |l: &i64| difficulty_of(*l).is_some() || self.icons.as_ref().and_then(|ic| ic.sim_levels.as_object()).is_some_and(|m| m.values().any(|v| v.get(1).and_then(|n| n.as_i64()) == Some(*l)));
        let level = parse_level(get("tdlv")).filter(is_level);
        if parse_level(get("tdtrial")).is_some()
            && let Some(d) = &mut self.sim.details
        {
            d.insert("level".into(), Value::None);
            d.insert("difficulty".into(), Value::None);
        }
        let cp: Vec<Option<i64>> = (0..TD_SLOTS).map(|i| cp_font[i].filter(|v| (10..100_000).contains(v)).or_else(|| parse_cp(get(&format!("tdcp{i}"))))).collect();
        // the game's own trial names first (every trial, "Water Challenge" too); the known shapes when the list isn't there
        let trial = self
            .icons
            .as_ref()
            .and_then(|ic| ic.sim_levels.as_object().and_then(|m| trial_from_names(get("tdtrial"), m.values().filter_map(|v| v.get(0)?.as_str()))))
            .or_else(|| parse_trial(get("tdtrial")));
        let style = parse_style(get("tdstyle"), &self.sim_style_names());
        let ready = self.icons_state.as_deref() == Some("ready") && self.icons.as_ref().is_some_and(|i| !i.heads.is_empty());
        let mut names: Vec<Option<String>> = vec![None; TD_SLOTS];
        let mut got = vec![];
        let mut seen_slots = vec![];
        let mut seen_keys = vec![];
        if ready {
            for (i, (window, square, _)) in slots.iter().enumerate() {
                let r = self.portrait_read(im, *window, *square, "", (200 + i, "sim".into()));
                seen_slots.push(crate::aniimo_ids::slot_of(&r));
                seen_keys.push(r.as_ref().map_or(String::new(), |r| r.3.clone()));
                if crate::party_icons::tile_sure(&r) {
                    names[i] = r.as_ref().map(|r| r.0.clone());
                }
                got.push(r.map_or("None".into(), |r| format!("('{}', {:.2}, {:.2})", r.0, r.1, r.2)));
            }
        }
        // what this read missed, the last read of this visit keeps
        let last = self.sim.details.clone().filter(|d| now - d.at("seen").as_f64().unwrap_or(0.0) <= TD_SAME_VISIT_S);
        let keep = |key: &str, v: Value| if v.truthy() { v } else { last.as_ref().map_or(Value::None, |d| d.at(key).clone()) };
        let last_party: Vec<Value> = last.as_ref().and_then(|d| d.at("party").as_list().cloned()).unwrap_or_default();
        let party: Vec<Value> = (0..TD_SLOTS)
            .map(|i| {
                let old = last_party.get(i);
                let name = if names[i].is_some() { opt_s(&names[i]) } else { old.map_or(Value::None, |o| o.get("name").clone()) };
                let cp = if cp[i].is_some() { opt_i(cp[i]) } else { old.map_or(Value::None, |o| o.get("cp").clone()) };
                dict([("slot", Value::Int(i as i64 + 1)), ("name", name), ("cp", cp)])
            })
            .collect();
        let shown_level = keep("level", opt_i(level));
        let difficulty = shown_level.as_i64().and_then(difficulty_of).map_or(Value::None, |d| Value::Str(d.into()));
        let read = dict([
            ("trial", keep("trial", opt_s(&trial))),
            ("level", shown_level),
            ("difficulty", difficulty),
            ("style", keep("style", opt_s(&style))),
            ("party", Value::List(party)),
        ]);
        let any = ["trial", "level", "style"].iter().any(|k| read.get(k).truthy()) || read.get("party").as_list().is_some_and(|p| p.iter().any(|m| m.get("name").truthy()));
        if !any {
            if now - self.sim.details_said > 30.0 {
                self.sim.details_said = now;
                log::info!(target: "meter", "Holo-Battle Sim Training Details: nothing read (OCR {})", crate::sim::str_map_repr(&t));
            }
            return;
        }
        let changed = self.sim.details.as_ref().is_none_or(|d| {
            ["trial", "level", "difficulty", "style", "party"].iter().any(|k| d.at(k).repr() != read.get(k).repr())
        });
        let mut d = read.as_dict().cloned().unwrap_or_default();
        d.insert("seen".into(), Value::Float(now));
        if changed {
            log::info!(target: "meter", "Holo-Battle Sim Training Details: {} - level {} ({}){}, style {}, party {}{}",
                d.at("trial").py_str(), d.at("level").py_str(), d.at("difficulty").py_str(),
                if d.at("level").is_none() { format!(" (its line read as {:?})", get("tdlv")) } else { String::new() }, d.at("style").py_str(), d.at("party").repr(),
                if got.is_empty() { format!(" (portraits not read: the game's icons {})", self.icons_state.as_deref().unwrap_or("not loaded")) } else { format!(", portraits [{}]", got.join(", ")) });
            self.screen_settled("sim_details", now);
        }
        // Aniimo ID learning: this read's own portraits, trial and level (nothing kept from an earlier read) against
        // the game's cache (once per different read)
        if seen_slots.len() == TD_SLOTS
            && let (Some(trial), Some(level)) = (trial, level)
        {
            // the form each shows, looked at only when the team is another one than last time
            let form = |ic: &alogs_reader::icons::Icons, i: usize, name: &str| {
                let (window, square, _) = slots.get(i)?;
                ic.head_form(im, *window, *square, 40, "", name).filter(|f| f.1 >= crate::party_icons::FORM_AHEAD).map(|f| f.0)
            };
            self.learn_aniimo_ids(&trial, level, seen_slots, seen_keys, form);
        }
        self.sim.details = Some(d);
    }

    /// The run's Training Details read into its setup (`merge_details`) as the run is sent, then dropped: a read
    /// older than TD_KEEP_S is no run's.
    pub fn sim_details_into(&mut self, sim: &mut Dict) {
        let Some(d) = self.sim.details.take() else { return };
        let age = self.env.now() - d.at("seen").as_f64().unwrap_or(0.0);
        if age > TD_KEEP_S {
            log::info!(target: "meter", "Holo-Battle Sim: the Training Details read is {:.0} min old: not this run's", age / 60.0);
            return;
        }
        let mut setup = sim.at("setup").as_dict().cloned().unwrap_or_default();
        let mismatch = merge_details(&mut setup, &d, sim.at("trial"), sim.at("difficulty"));
        if !mismatch.is_empty() {
            log::info!(target: "meter", "Holo-Battle Sim: Training Details read {} - {}, the Victory screen {} - {}: the Victory's kept, the prep marked ({})",
                d.at("trial").py_str(), d.at("difficulty").py_str(), sim.at("trial").py_str(), sim.at("difficulty").py_str(), mismatch.join(", "));
        }
        log::info!(target: "meter", "Holo-Battle Sim prep: {}", setup.at("prep").repr());
        sim.insert("setup".into(), Value::Dict(setup));
    }
}
