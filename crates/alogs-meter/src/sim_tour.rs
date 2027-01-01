//! Holo-Battle Sim's end with aLogs in control (Leaderboards › Automation): the exit gate watched for your own press,
//! control taken (inputs held, the controller kept away), and the Gizmo screen toured after a win: All clicked, the
//! list captured as it scrolls, read after control is given back. Port of those parts of aLogs B16
//! `bossbar/leaderboards.py` and `live.py` (the GIZMO_* spots).

use crate::edges::Edge::{Left, Middle, Right};
use crate::meter::{Meter, Out};
use crate::results::local;
use crate::results_parse::{SIM_GIZMO_X, SIM_LOW};
use alogs_capture::win;
use alogs_pil::ops::{Stat, difference};
use alogs_pil::{Filter, Image, Mode};
use alogs_pyval::{Value, dict};
use alogs_reader::prep;
use indexmap::IndexMap;
use std::path::PathBuf;

pub const SIM_GATE_GONE: f64 = 3.0;
pub const SIM_PRESS_EARLY: f64 = 1.0;
/// The Victory screen's own prompt is waited for this long (s) before the gizmo row is clicked anyway.
pub const SIM_PROMPT_WAIT: f64 = 1.0;
pub const SIM_VICTORY_WAIT: f64 = 8.0;
/// Control taken at the first sight of the Victory screen's Battle time line is given back when no Victory is read
/// from the screen within this long (the read waits up to 1.5 s for the screen's right side).
pub const SIM_SPOT_WAIT: f64 = 4.0;
pub const GIZMO_LIST_BOX: (f64, f64, f64, f64) = (0.215, 0.09, 0.97, 0.96);
pub const GIZMO_TITLE: (f64, f64, f64, f64) = (0.06, 0.03, 0.14, 0.085);
/// Where "All" is clicked. The filter column sits 0.02 of the height lower with a controller than with a mouse (a
/// d-pad picture stands above it): All's middle is at 0.161 with a mouse and 0.181 with a controller, measured on 4K
/// pictures of both (17 Nov), its rows 0.078 apart. 0.17 is inside the row in both.
pub const GIZMO_ALL: (f64, f64) = (0.09, 0.17);
/// Where All's count is read ("All 24"): tall enough for the row in either place.
pub const GIZMO_ALL_COUNT: (f64, f64, f64, f64) = (0.065, 0.14, 0.135, 0.205);
/// The text sizes All's count is read at, one a look in turn.
pub const GIZMO_ALL_SIZES: [f64; 3] = [1.5, 2.0, 3.0];
pub const GIZMO_LIST: (f64, f64, f64, f64) = (0.305, 0.09, 0.60, 0.96);
pub const GIZMO_BACK: (f64, f64) = (0.05, 0.056);
pub const SIM_PROOF_MAX: usize = 20;

/// aLogs has the Sim's end.
pub struct SimCtl {
    pub until: f64,
    pub why: String,
    pub held: bool,
    pub space: Option<String>,
    pub rewasd: bool,
    pub stage: Option<&'static str>,
    pub done: Option<f64>,
}

#[derive(Default)]
pub struct GateState {
    space: Option<String>,
    pub last: bool,
    first_up: Option<f64>,
    up_at: f64,
    used: f64,
    look: f64,
    /// The newest looks at the gate's button: (time, up).
    looks: Vec<(f64, bool)>,
    /// The game's alert after a press at the gate.
    alert: GateAlert,
}

/// After a press at the gate the game can ask first ("Redeem Alert: You haven't exchanged your items ...", when the
/// chests weren't opened with energy): Confirm goes on to the Victory screen, Back returns to the gate. Until 18 Dec
/// 2026 the inputs stayed held over it for SIM_VICTORY_WAIT, so it couldn't be answered.
#[derive(Default, Debug, PartialEq)]
pub struct GateAlert {
    /// When it was last on screen; None: not asked, or settled.
    seen: Option<f64>,
    gone: u8,
    back: u8,
    /// Control was taken again when it went.
    taken: bool,
}

/// What a look does about the alert.
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum AlertStep {
    Nothing,
    /// It is up: the player answers it, so the inputs go back.
    GiveBack,
    /// It is gone and the gate's button isn't there: confirmed, the Victory screen comes.
    Take,
    /// The gate's button is back: not confirmed.
    WentBack,
}

impl GateAlert {
    /// One look: is the alert up, is the gate's button up?
    pub fn step(&mut self, now: f64, alert: bool, button: bool) -> AlertStep {
        if alert {
            *self = GateAlert { seen: Some(now), ..Default::default() };
            return AlertStep::GiveBack;
        }
        let Some(seen) = self.seen else { return AlertStep::Nothing };
        if button {
            (self.back, self.gone) = (self.back + 1, 0);
        } else {
            (self.gone, self.back) = (self.gone.saturating_add(1), 0);
        }
        if self.back >= 2 {
            *self = GateAlert::default();
            return AlertStep::WentBack;
        }
        if self.gone >= 2 && !self.taken {
            self.taken = true;
            return AlertStep::Take;
        }
        if now - seen > SIM_VICTORY_WAIT {
            *self = GateAlert::default();
        }
        AlertStep::Nothing
    }
}

/// The game's question box is up: a light band across the middle with two dark buttons under it (whatever the language).
pub fn sim_alert_up(im: &Image) -> bool {
    let (w, h) = (im.width as f64, im.height as f64);
    let u = w.min(h * 16.0 / 9.0);
    let ux = (w - u) / 2.0;
    // the share of a box (parts of the 16:9 area) whose pixels pass
    let share = |b: (f64, f64, f64, f64), pass: fn(i32, i32) -> bool| {
        let c = im.crop_i((ux + u * b.0) as i64, (h * b.1) as i64, (ux + u * b.2) as i64, (h * b.3) as i64).convert(Mode::Rgb).resize(60, 20, Some(Filter::Box));
        let n = c.data.chunks_exact(3).filter(|p| {
            let (lo, hi) = (p[0].min(p[1]).min(p[2]) as i32, p[0].max(p[1]).max(p[2]) as i32);
            pass(lo, hi)
        }).count();
        n as f64 / (c.data.len() / 3) as f64
    };
    let light = |lo: i32, hi: i32| lo >= 195 && hi - lo <= 30;
    let dark = |lo: i32, hi: i32| hi <= 110 && lo >= 35 && hi - lo <= 45;
    share((0.35, 0.375, 0.65, 0.41), light) >= 0.9          // the band above its title
        && share((0.35, 0.53, 0.65, 0.56), light) >= 0.9    // ... and below its text
        && share((0.30, 0.30, 0.70, 0.35), light) <= 0.2    // not a light screen
        && share((0.35, 0.588, 0.38, 0.627), dark) >= 0.8   // Back, left of its word
        && share((0.555, 0.588, 0.575, 0.627), dark) >= 0.8 // Confirm, left of its word
}


/// Looks at the gate's button kept, for telling which button a press was for.
pub const GATE_LOOKS: usize = 40;

/// Was a press at `at` for the exit gate? Only when the gate's button was on screen right then: the last look before the
/// press saw it, or (a look lags the press) the first look within SIM_PRESS_EARLY after it still does. Since Season 2 a
/// reward chest stands right under the gate, with a button of its own in the same place: a press for the chest a moment
/// after walking past the gate's button took control for 8 s (12 Dec 2026).
pub fn gate_press_counts(looks: &[(f64, bool)], at: f64) -> bool {
    let before = looks.iter().rev().find(|(t, _)| *t <= at);
    let after = looks.iter().find(|(t, _)| *t > at && *t <= at + SIM_PRESS_EARLY);
    before.is_some_and(|b| b.1) || after.is_some_and(|a| a.1)
}

#[derive(Default)]
pub struct Tour {
    stage: &'static str,
    next: f64,
    tries: i64,
    read: IndexMap<String, Vec<String>>,
    scrolls: i64,
    /// When the last scroll was sent.
    scrolled: f64,
    shots: Vec<String>,
    want: Option<i64>,
    prompt_from: Option<f64>,
    title: String,
    waited: i64,
    backs: i64,
    all_clicked: bool,
    all_reads: Vec<i64>,
    all_looks: i64,
    all_n: Option<i64>,
    sig: Option<Image>,
    moved: Option<f64>,
    sigs: Vec<Image>,
    stuck: i64,
    /// Scrolls sent again because the list hadn't moved though more gizmos were still to come (views_needed).
    retries: i64,
    views: Vec<Image>,
    view_k: f64,
    /// Looks in a row, since the Gizmo screen was seen, whose title didn't read as it (title_look).
    misses: i64,
    /// Every such look in the tour, for the log.
    missed: i64,
}

/// The kind of the "Reading your gizmos" notice in the overlay's queue: dropped from it when the tour ends.
pub const GIZMO_TOUR_NOTICE: &str = "gizmo_tour";
/// Looks in a row without the Gizmo screen's title, once it was seen, before the tour ends with "left the Gizmo
/// screen". One look alone is not enough: a title misread once, or one odd frame as the capture changes source, ended
/// tours with 0 of 23 and 0 of 24 gizmos read (11 and 13 Dec 2026, a second after the screen opened).
pub const GIZMO_TITLE_MISSES: i64 = 3;
/// The wait before the next look after one without the title: GIZMO_TITLE_MISSES of them take about half a second.
pub const GIZMO_TITLE_RELOOK: f64 = 0.15;

/// What one look at the Gizmo screen's title, once the screen was seen, means for the tour.
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum TitleLook {
    /// The title is there: go on (the count of misses starts again).
    Seen,
    /// Not there, but not for long enough yet: look again, doing nothing else with this frame.
    Missed,
    /// Not there for GIZMO_TITLE_MISSES looks in a row: the screen is left.
    Left,
}

/// Does this text hold the filter column's "All" with its count ("All 34")?
pub fn all_shown(text: &str) -> bool {
    static ALL: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| regex::Regex::new(r"(?i)\ball\W*\d{1,3}\b").unwrap());
    ALL.is_match(text)
}

/// One look at the title: `misses` is the count of looks in a row without it, kept by the caller.
pub fn title_look(misses: &mut i64, on_page: bool) -> TitleLook {
    if on_page {
        *misses = 0;
        return TitleLook::Seen;
    }
    *misses += 1;
    if *misses >= GIZMO_TITLE_MISSES { TitleLook::Left } else { TitleLook::Missed }
}

/// The Gizmo list shows this many whole rows at once, and a scroll (3 notches) moves it on about this many.
pub const GIZMO_ROWS_SHOWN: i64 = 6;
pub const GIZMO_ROWS_A_SCROLL: i64 = 3;

/// How many views of the Gizmo list it takes to have seen `gizmos` rows: the first shows GIZMO_ROWS_SHOWN, each
/// scroll GIZMO_ROWS_A_SCROLL more. A list that hasn't moved with fewer views than this is not at its end: the scroll
/// didn't take (17 Nov: a run went out with 7 of its 11 gizmos, the tour having stopped at the first view).
pub fn views_needed(gizmos: i64) -> usize {
    let more = (gizmos - GIZMO_ROWS_SHOWN).max(0);
    1 + ((more + GIZMO_ROWS_A_SCROLL - 1) / GIZMO_ROWS_A_SCROLL) as usize
}

/// A list that looks the same counts as at its end only this long after the scroll: the game can start moving it later
/// than the first look (18 Dec 2026: a look 0.1 s after the last scroll ended the tour, its last two gizmos unread).
pub const GIZMO_SCROLL_WAIT: f64 = 0.5;

/// Is a list that hasn't moved `since` seconds after the last scroll to be looked at again before that counts?
pub fn scroll_may_come(same: bool, since: f64) -> bool {
    same && since < GIZMO_SCROLL_WAIT
}

/// The middle of the Gizmo list, where the wheel is turned, as a share of the 16:9 area: on the list's rows, clear of
/// the filter column left of it (which ends at 0.15 of the width; GIZMO_LIST_BOX starts at 0.215).
pub const GIZMO_SCROLL: (f64, f64) = ((GIZMO_LIST.0 + GIZMO_LIST.2) / 2.0, (GIZMO_LIST.1 + GIZMO_LIST.3) / 2.0);

fn list_spot(at: &dyn Fn(f64, f64) -> (i32, i32)) -> (i32, i32) {
    at(GIZMO_SCROLL.0, GIZMO_SCROLL.1)
}

/// What the Victory screen's own prompt (bottom middle, as read and normalised) says the game is played with: it
/// reads "Click anywhere to close" with a mouse and "Confirm" beside a button picture with a controller. None when it
/// is neither: the prompt isn't up yet, or wasn't read.
pub fn victory_mode(prompt: &str) -> Option<&'static str> {
    if prompt.contains("anywhere") || prompt.contains("close") {
        Some("mouse mode")
    } else if prompt.contains("confirm") {
        Some("controller mode")
    } else {
        None
    }
}

/// The mouse moved onto a spot for real, then one click there.
fn click_fresh(spot: (i32, i32), told: &alogs_capture::inactive::Inactive) {
    win::wiggle_at(spot.0, spot.1);
    win::click_at(spot.0, spot.1, true);
    told.again(); // (in case our click made the game believe it is active)
}

/// The Gizmo list's text, small (64 x 72): two views with the same signature show the same rows at the same place.
pub fn gizmo_list_sig(im: &Image) -> Image {
    let (w, h) = (im.width as f64, im.height as f64);
    let u = w.min(h * 16.0 / 9.0);
    let ux = (w - u) / 2.0;
    let b = GIZMO_LIST_BOX;
    let c = im.crop_i((ux + u * b.0) as i64, (h * b.1) as i64, (ux + u * b.2) as i64, (h * b.3) as i64).convert(Mode::L);
    c.point(|v| if v < 130 { 255.0 } else { 0.0 }).resize(64, 72, Some(Filter::Box))
}

/// How far apart two Gizmo list signatures are (mean pixel difference): 0 the same view, 9.9+ a scroll apart.
pub fn gizmo_list_diff(a: &Image, b: &Image) -> f64 {
    Stat::new(&difference(a, b), None).mean()[0]
}

pub fn gizmo_list_same(a: Option<&Image>, b: Option<&Image>) -> bool {
    matches!((a, b), (Some(a), Some(b)) if gizmo_list_diff(a, b) < 1.5)
}

/// Is the exit gate's button there: its dark blue-grey pill, not the gate's floating label?
pub fn sim_gate_pill(im: &Image, b: (f64, f64, f64, f64), u: f64) -> bool {
    let band = im.crop_i(b.0 as i64, b.1 as i64, b.2 as i64, b.3 as i64).convert(Mode::Rgb);
    let w = 400usize;
    let h = ((band.height as f64 * w as f64 / band.width.max(1) as f64).round_ties_even() as usize).max(1);
    let band = band.resize(w, h, Some(Filter::Box));
    let scale = w as f64 / (b.2 - b.0);
    let need = 0.04 * u * scale;
    let (mut rows, mut gap, mut best) = (0usize, 0usize, 0usize);
    for y in 0..h {
        let mut n = 0usize;
        for x in 0..w {
            let i = (y * w + x) * 3;
            let (r, g, bb) = (band.data[i] as i32, band.data[i + 1] as i32, band.data[i + 2] as i32);
            if (55..=100).contains(&r) && (55..=100).contains(&g) && bb <= 125 && bb - r >= 8 && bb - g >= 8 {
                n += 1;
            }
        }
        if n as f64 >= need {
            rows += 1;
            gap = 0;
        } else {
            gap += 1;
            if gap as f64 > 0.008 * u * scale {
                rows = 0;
            }
        }
        best = best.max(rows);
    }
    best as f64 >= 0.012 * u * scale
}

/// The picks a series' rows stand for: an upgraded Core ("...: Final") counts 3, one with α 2.
pub fn sim_count(rows: &[String]) -> i64 {
    rows.iter().map(|n| if n.ends_with(": Final") { 3 } else if n.ends_with(" α") { 2 } else { 1 }).sum()
}

/// One view's names added to the list read so far. The overlap is the longest end of `rows` the view starts with;
/// failing that (one name not read in a view: a row cut at the list's edge, or one the OCR missed), the end of `rows`
/// the view lines up with when at most STITCH_SKIPS names are missing on either side, at least two agreeing and two
/// more for each name missing: the view's
/// names after it are new, and one it has that `rows` lacks inside the overlap goes in its place. Only when neither
/// fits is the whole view added (22 Nov: the views were added whole when one name was missing, and a run went out with
/// 38 picks of 32, its first rows twice or three times).
pub fn sim_stitch(rows: &[String], view: &[String]) -> Vec<String> {
    let base = |n: &String| -> String { n.split(':').next().unwrap_or("").trim_end_matches(" α").to_string() };
    let same = |a: &[String], b: &[String]| a.len() == b.len() && a.iter().zip(b).all(|(x, y)| base(x) == base(y));
    for k in (2..=rows.len().min(view.len())).rev() {
        if same(&rows[rows.len() - k..], &view[..k]) {
            return rows.iter().chain(&view[k..]).cloned().collect();
        }
    }
    // (matches, skips, start in rows, the overlap as merged, where the view's new names start)
    let mut best: Option<(usize, usize, usize, Vec<String>, usize)> = None;
    for start in rows.len().saturating_sub(view.len() + STITCH_SKIPS)..rows.len() {
        let t = &rows[start..];
        let (mut i, mut j, mut skips, mut matches, mut merged) = (0, 0, 0, 0, vec![]);
        let ok = loop {
            if i == t.len() {
                break true;
            }
            if j == view.len() {
                // the view ends inside the overlap: the rest of rows stays as it is
                if t.len() - i > STITCH_SKIPS {
                    break false;
                }
                merged.extend(t[i..].iter().cloned());
                break true;
            }
            if base(&t[i]) == base(&view[j]) {
                merged.push(t[i].clone());
                (i, j, matches) = (i + 1, j + 1, matches + 1);
            } else if skips < STITCH_SKIPS && i + 1 < t.len() && base(&t[i + 1]) == base(&view[j]) {
                merged.push(t[i].clone()); // not read in this view
                (i, skips) = (i + 1, skips + 1);
            } else if skips < STITCH_SKIPS && j + 1 < view.len() && base(&t[i]) == base(&view[j + 1]) {
                if j > 0 {
                    merged.push(view[j].clone()); // not read in the views before; the view's first: a cut row
                }
                (j, skips) = (j + 1, skips + 1);
            } else if t.len() - i + skips <= STITCH_SKIPS {
                // the last names read so far are not in this view (cut at the list's edge): they stay, the view follows
                merged.extend(t[i..].iter().cloned());
                break true;
            } else {
                break false;
            }
        };
        // (each name missing wants two more agreeing: a short view can't line up anywhere by skipping)
        if ok && matches >= 2 && matches > 2 * skips && best.as_ref().is_none_or(|b| (matches, std::cmp::Reverse(skips)) > (b.0, std::cmp::Reverse(b.1))) {
            best = Some((matches, skips, start, merged, j));
        }
    }
    if let Some((_, _, start, merged, j)) = best {
        return rows[..start].iter().chain(&merged).chain(&view[j..]).cloned().collect();
    }
    if !rows.is_empty() && !view.is_empty() && same(&rows[rows.len() - 1..], &view[..1]) {
        return rows.iter().chain(&view[1..]).cloned().collect();
    }
    rows.iter().chain(view).cloned().collect()
}

/// A series' rows read as more picks than its badge (`count`) says, or, its badge unread, while the whole list read
/// more than All says (`all_over`): a misread (rows taken twice), so the series goes out unread, never as "n of N"
/// with n over N.
pub fn series_overread(rows: &[String], count: Option<i64>, all_over: bool) -> bool {
    count.map_or(all_over, |n| sim_count(rows) > n)
}

/// How many names sim_stitch lets be missing, on either side together, where a view overlaps the list read so far.
pub const STITCH_SKIPS: usize = 2;

fn norm(x: &str) -> String {
    x.to_lowercase().chars().filter(char::is_ascii_lowercase).collect()
}

/// The gizmo names in one view of the list, matched to the game data's names (`names`: name -> series id).
pub fn sim_names(text: &str, names: &[(String, String)], sid: Option<&str>) -> Vec<String> {
    sim_names_layered(text, names, &[], sid)
}

/// `sim_names`, also knowing the names the game gives a Core taken again (`layers`: (shown name, the Core's name,
/// level)): one read as such goes out as the Core's name with its level's mark, " α" for 2 and ": Final" for 3, as
/// "Resonance Knuckles Plus" and "Resonance Knuckles Max" (Season 2) do, which read as the plain Core before.
pub fn sim_names_layered(text: &str, names: &[(String, String)], layers: &[(String, String, i64)], sid: Option<&str>) -> Vec<String> {
    let in_sid = |n: &str| names.iter().any(|(x, s)| x == n && sid.is_none_or(|w| w == s));
    let level: std::collections::HashMap<&String, (&String, i64)> = layers.iter().filter(|l| in_sid(&l.1)).map(|(n, b, l)| (n, (b, *l))).collect();
    let names: Vec<&String> = names.iter().filter(|(_, s)| sid.is_none_or(|x| x == s)).map(|(n, _)| n).chain(level.keys().copied()).collect();
    let tags = regex::Regex::new(r"\b(Normal|Uncommon|Core)\b").unwrap();
    let fin = regex::Regex::new(r"(?i):?\s*final\s*$").unwrap();
    let alpha_re = regex::Regex::new(r"\s(?:α|a)\s*$").unwrap();
    // (the OCR can split a long upgraded Core's row at its " - ": "Reflective Barrier - / Final" is one row. Only a
    // Core is taken up to 3 times, so a lone "Final" joins the line before only when that line is a Core with a
    // level-3 name in the game data)
    let core_with_final = |p: &str| {
        let p = norm(p);
        layers.iter().any(|(_, base, l)| *l >= 3 && in_sid(base) && alogs_gamelog::difflib::ratio(&p, &norm(base)) >= 0.85)
    };
    let mut lines: Vec<String> = vec![];
    for line in text.split(" / ") {
        let line = tags.replace_all(line, "").trim().to_string();
        match lines.last_mut() {
            Some(prev) if norm(&line) == "final" && core_with_final(prev) => *prev = format!("{prev} Final"),
            _ => lines.push(line),
        }
    }
    let mut out = vec![];
    for line in lines {
        let final_ = norm(&line).ends_with("final");
        let mut head = if final_ { fin.replace(&line, "").into_owned() } else { line.split(':').next().unwrap_or("").to_string() };
        if norm(&head).chars().count() < 4 || names.is_empty() {
            continue;
        }
        let alpha = !final_ && alpha_re.is_match(&head);
        if alpha {
            head = alpha_re.replace(&head, "").into_owned();
        }
        let h = norm(&head);
        // (a tie goes to a plain name: "Energizing Bracer α" compares as "Energizing Bracer", its " α" read apart)
        let (score, _, name) = names.iter().map(|n| (alogs_gamelog::difflib::ratio(&h, &norm(n)), !level.contains_key(n), (*n).clone()))
            .fold((-1.0, false, String::new()), |b, c| if (c.0, c.1, &c.2) > (b.0, b.1, &b.2) { c } else { b });
        if score < 0.85 {
            continue;
        }
        if let Some((base, l)) = level.get(&name) {
            out.push(if *l >= 3 { format!("{base}: Final") } else { format!("{base} α") });
            continue;
        }
        out.push(if final_ && !norm(&name).ends_with("final") { format!("{name}: Final") } else if alpha { format!("{name} α") } else { name });
    }
    out
}

/// Scale of the prepared Gizmo list (text size as `prep` uses it).
const GIZMO_PREP_SIZE: f64 = 2.0;
/// A list pixel is text when it is near white (its darkest channel GIZMO_TEXT_MIN or more, its channels within
/// GIZMO_TEXT_GREY of each other) and GIZMO_TEXT_OVER brighter than its surroundings (a blur of GIZMO_TEXT_AROUND px).
const GIZMO_TEXT_MIN: i32 = 225;
const GIZMO_TEXT_GREY: i32 = 40;
const GIZMO_TEXT_OVER: i32 = 18;
const GIZMO_TEXT_AROUND: f64 = 12.0;

/// The Gizmo list as black text on white for the OCR. The names are white on a see-through card over the Victory
/// screen, which shows through from dark to near white (Season 2, 11 Dec: a light backdrop behind the rows):
/// text is what is near white and brighter than what is around it, so it reads on either.
pub fn prep_gizmo_list(view: &Image, k: f64) -> Image {
    prep_gizmo_text(view, k, GIZMO_PREP_SIZE)
}

/// `prep_gizmo_list` at another text size.
pub fn prep_gizmo_text(view: &Image, k: f64, size: f64) -> Image {
    let c = view.convert(Mode::Rgb);
    let s = size / k;
    let c = c.resize(((c.width as f64 * s) as usize).max(1), ((c.height as f64 * s) as usize).max(1), Some(Filter::Bicubic));
    let (w, h) = (c.width, c.height);
    let low: Vec<u8> = c.data.chunks_exact(3).map(|p| p[0].min(p[1]).min(p[2])).collect();
    let around = alogs_pil::ops::gaussian_blur(&Image::from_raw(Mode::L, w, h, low.clone()), GIZMO_TEXT_AROUND);
    let out: Vec<u8> = c.data.chunks_exact(3).enumerate().map(|(i, p)| {
        let (lo, hi) = (low[i] as i32, p[0].max(p[1]).max(p[2]) as i32);
        let text = lo >= GIZMO_TEXT_MIN && hi - lo <= GIZMO_TEXT_GREY && lo - around.data[i] as i32 >= GIZMO_TEXT_OVER;
        if text { 0 } else { 255 }
    }).collect();
    alogs_pil::ops::expand(&Image::from_raw(Mode::L, w, h, out), 24, &[255])
}

/// The text rows of a prepared list (black on white), top to bottom, each a picture of its own with a white edge.
pub fn text_rows(prepared: &Image) -> Vec<Image> {
    let (w, h) = (prepared.width, prepared.height);
    let ink: Vec<bool> = prepared.data.chunks_exact(w).map(|r| r.iter().filter(|p| **p < 128).count() >= 2).collect();
    let mut rows: Vec<(usize, usize)> = vec![];
    for y in (0..h).filter(|y| ink[*y]) {
        match rows.last_mut() {
            Some((_, end)) if y - *end <= ROW_GAP => *end = y,
            _ => rows.push((y, y)),
        }
    }
    rows.into_iter()
        .filter(|(a, b)| b - a >= ROW_LEAST)
        .map(|(a, b)| alogs_pil::ops::expand(&prepared.crop_i(0, a as i64, w as i64, b as i64 + 1), 24, &[255]))
        .collect()
}
/// Rows of a prepared list: ink lines at most this far apart are one row, and a row is at least this high (px at
/// GIZMO_PREP_SIZE; a name is about 40, the next one over 100 below).
const ROW_GAP: usize = 8;
const ROW_LEAST: usize = 12;

/// The gizmo names one view of the list (the GIZMO_LIST crop, `k` its scale) reads as.
pub fn sim_view_names(view: &Image, k: f64, names: &[(String, String)], layers: &[(String, String, i64)], ocr: &dyn alogs_reader::ocr::Reader) -> Vec<String> {
    let mut c = IndexMap::new();
    c.insert("n".to_string(), prep_gizmo_list(view, k));
    let mut text = ocr.read(&c, &IndexMap::new(), &IndexMap::new()).get("n").cloned().unwrap_or_default();
    // A long upgraded Core's "- Final" can come as a line of its own after rows below it (18 Dec 2026: 32 picks of 34),
    // and then nothing in the text says which Core it is: the view is read again a row at a time
    if text.split(" / ").any(|l| norm(l) == "final") {
        let rows: IndexMap<String, Image> = text_rows(&c["n"]).into_iter().enumerate().map(|(i, r)| (format!("{i:02}"), r)).collect();
        let read = ocr.read(&rows, &IndexMap::new(), &IndexMap::new());
        text = rows.keys().filter_map(|k| read.get(k)).filter(|t| !t.is_empty()).cloned().collect::<Vec<_>>().join(" / ");
    }
    log::debug!(target: "meter", "Holo-Battle Sim Gizmo view read: {text}"); // (what a gizmo missing from the run was read as)
    sim_names_layered(&text, names, layers, None)
}

impl Meter {
    fn gizmo_names(&self) -> Vec<(String, String)> {
        self.icons.as_ref().and_then(|i| i.sim_gizmos.as_object()).map(|o| o.iter().map(|(n, v)| (n.clone(), v.get(0).map_or(String::new(), |s| s.as_str().map_or_else(|| s.to_string(), String::from)))).collect()).unwrap_or_default()
    }

    /// (the name the game shows a Core taken again by, the Core's name, its level)
    fn gizmo_layers(&self) -> Vec<(String, String, i64)> {
        self.icons.as_ref().and_then(|i| i.sim_gizmo_layers.as_object()).map(|o| o.iter().filter_map(|(n, v)| Some((n.clone(), v.get(0)?.as_str()?.to_string(), v.get(1)?.as_i64()?))).collect()).unwrap_or_default()
    }

    fn sim_rarity(&self, name: &str) -> Value {
        let g = self.icons.as_ref().map(|i| &i.sim_gizmos);
        let get = |n: &str| g.and_then(|g| g.get(n)).and_then(|v| v.get(1)).and_then(|r| r.as_str()).map(|s| Value::Str(s.into()));
        get(name).or_else(|| get(name.split(':').next().unwrap_or("").trim().trim_end_matches(" α"))).unwrap_or(Value::None)
    }

    /// aLogs takes control for the Sim's end: inputs held (and the controller kept away) as set, for at most the
    /// automation's seconds. Kept when it's already on.
    pub fn sim_control(&mut self, now: f64, why: &str) {
        if self.sim.ctl.is_some() {
            return;
        }
        crate::overlay::control_mode("sim");
        let r = self.args.cfg.get("results").clone();
        let seconds = crate::leaderboards::hold_limit(&self.args.cfg);
        let held = r.get("hold_inputs").truthy();
        let mut rewasd = false;
        if held {
            self.hold.start(seconds);
            self.hold.freeze_moves(seconds);
            rewasd = alogs_capture::rewasd::hold(alogs_capture::rewasd::config(&self.env.data).as_ref(), true);
            if !rewasd
                && let Some(h) = self.hwnd
                && !self.args.replay
            {
                self.told_inactive.take(h, seconds);
            }
        }
        log::info!(target: "meter", "Holo-Battle Sim: aLogs has control ({why}), for at most {seconds} s");
        self.sim.ctl = Some(SimCtl { until: now + seconds, why: why.to_string(), held, space: self.space.clone(), rewasd, stage: None, done: None });
    }

    /// Control given back.
    pub fn sim_release(&mut self, why: &str) {
        let Some(ctl) = self.sim.ctl.take() else { return };
        self.hold.stop();
        self.told_inactive.stop();
        if ctl.rewasd {
            alogs_capture::rewasd::hold(alogs_capture::rewasd::config(&self.env.data).as_ref(), false);
        }
        log::info!(target: "meter", "Holo-Battle Sim: control given back ({why})");
    }

    /// Every frame while aLogs has the Sim's end: control comes back the moment it isn't going as planned.
    pub fn sim_check(&mut self, now: f64) {
        let Some(ctl) = &self.sim.ctl else { return };
        if self.sim.tour.is_some() {
            return;
        }
        if now > ctl.until {
            self.sim_release("time limit");
        } else if ctl.held && !self.hold.active() && now - ctl.until < -1.0 {
            self.sim_release("you took control back (Ctrl+F12)");
        } else if ctl.stage == Some("gate") && ctl.done.is_some_and(|d| now - d > SIM_VICTORY_WAIT) {
            self.sim_release(&format!("no Victory screen {SIM_VICTORY_WAIT} s after your press at the gate"));
        } else if ctl.stage == Some("spot") && ctl.done.is_some_and(|d| now - d > SIM_SPOT_WAIT) {
            self.sim_release(&format!("the Victory screen was not read {SIM_SPOT_WAIT} s after its Battle time line was seen"));
        }
    }

    /// The Victory screen's "Battle time" line is on screen: aLogs takes control at once, before anything else on the
    /// screen is read. That line is what every Victory screen has, whatever the team; the title, the team's cards, the
    /// coins and the gizmo row are read after, with the inputs already held. Taken only once the screen was wholly
    /// read, control came 0.2 to 0.35 s later, and up to 1.5 s more while the screen's right side slides in: time in
    /// which a press skips the screen. Only for a new Victory screen (right after a Sim room's fight, none handled in
    /// the last 30 s: one left up is read again every 30 s) and where the Gizmo tour would start. Given back by
    /// `sim_check` when no Victory is read from it within SIM_SPOT_WAIT, or at once when the screen isn't a win.
    pub fn sim_spot_control(&mut self, now: f64, foreground: bool) {
        if self.sim.ctl.is_some() || self.sim.tour.is_some() || self.args.replay || !foreground || !self.holosim_space {
            return;
        }
        let after_fight = self.fight.is_some() || (self.fight_ended_at != 0.0 && now - self.fight_ended_at < crate::pacing::SIM_VICTORY_SOON_S);
        if !after_fight || now - self.sim.seen < 30.0 {
            return;
        }
        let known = self.icons.as_ref().is_some_and(|i| i.sim_gizmos.as_object().is_some_and(|o| !o.is_empty()));
        if !known || !alogs_protocol::settings::automation(&self.args.cfg, Some("sim_gizmos")) {
            return;
        }
        self.sim_control(now, "the Victory screen's Battle time line");
        if let Some(c) = self.sim.ctl.as_mut() {
            c.stage = Some("spot");
            c.done = Some(now);
        }
    }

    /// Ctrl+Shift+F11 on a Victory screen: read it again as a new win and tour the Gizmo screen, nothing sent.
    pub fn sim_test_key(&mut self) {
        let down = alogs_capture::input::key_down(0x7A) && alogs_capture::input::key_down(0x11) && alogs_capture::input::key_down(0x10);
        let was = std::mem::replace(&mut self.sim.test_down, down);
        if !down || was || self.sim.tour.is_some() || self.sim.ctl.is_some() {
            return;
        }
        self.sim.test = true;
        self.sim.seen = 0.0;
        self.sim.last = None;
        self.sim.first = None;
        self.sim.test_pending_end = true;
        log::info!(target: "meter", "Holo-Battle Sim test (Ctrl+Shift+F11): reading the Victory screen again and touring the Gizmo screen; nothing is sent");
    }

    /// The exit gate's "End Holo-Battle Sim" button on the last level: aLogs presses nothing, it watches for your own
    /// press of it (Y or F) and takes control from that press, so the Victory screen can't be skipped.
    pub fn sim_gate(&mut self, im: &Image, now: f64, foreground: bool) {
        if !self.holosim_space || self.args.replay || self.hwnd.is_none() || !foreground || !alogs_protocol::settings::automation(&self.args.cfg, Some("sim_gate")) || self.sim.tour.is_some() {
            return;
        }
        if self.sim.gate.space != self.space {
            self.sim.gate = GateState { space: self.space.clone(), ..Default::default() };
        }
        if self.sim.gate.last {
            self.sim.press.start();
        }
        let g = &self.sim.gate;
        if let Some((_, at)) = self.sim.press.last()
            && let Some(first) = g.first_up
            && at >= first - SIM_PRESS_EARLY
            && at > g.used
            && now - g.up_at <= SIM_GATE_GONE
            && self.sim.ctl.is_none()
            && gate_press_counts(&g.looks, at)
        {
            self.sim.gate.used = at;
            self.sim.press.stop();
            self.sim_control(now, "your press at the exit gate");
            if let Some(c) = self.sim.ctl.as_mut() {
                c.stage = Some("gate");
                c.done = Some(at);
            }
            self.sim.gate.first_up = None;
            self.sim.gate.up_at = 0.0;
            log::info!(target: "meter", "Holo-Battle Sim: waiting for the Victory screen");
            return;
        }
        if now - self.sim.gate.look < 0.15 {
            return;
        }
        self.sim.gate.look = now;
        let (w, h) = (im.width as f64, im.height as f64);
        let u = w.min(h * 16.0 / 9.0);
        // the level counter hangs at the window's left edge, the gate's button at its right one
        let (left, right) = (Left.x(w, u), Right.x(w, u));
        let k = u / 2000.0;
        if !self.sim.gate.last {
            let mut c = IndexMap::new();
            c.insert("l".to_string(), prep::prep_bright(im, (left + u * 0.02, h * 0.015, left + u * 0.20, h * 0.08), k, 2.0));
            let t = self.ocr.read(&c, &IndexMap::new(), &IndexMap::new()).get("l").cloned().unwrap_or_default();
            if self.stages.due(now) {
                self.stages_feed(Some(&t), now); // the run's level record takes this read in place of its own
            }
            let m = regex::Regex::new(r"(\d{1,2})\s*/\s*(\d{1,2})").unwrap().captures(&t).map(|m| (m[1].to_string(), m[2].to_string()));
            self.sim.gate.last = m.is_some_and(|(a, b)| a == b && a.parse::<i64>().unwrap_or(0) > 1);
            if !self.sim.gate.last {
                return;
            }
            log::info!(target: "meter", "Holo-Battle Sim: last level ({}): the exit gate is watched", alogs_pyval::str_repr(&t));
        }
        // only after a press at the gate: the game's question, if it asks one
        let asked = self.sim.gate.used > 0.0 && self.sim.ctl.as_ref().is_none_or(|c| c.stage == Some("gate"));
        let alert = asked && sim_alert_up(im);
        if self.sim.ctl.is_some() && !alert && !self.sim.gate.alert.taken {
            return;
        }
        let b = (right + u * 0.50, h * 0.40, right + u * 0.90, h * 0.66);
        let up = sim_gate_pill(im, b, u) && {
            let mut c = IndexMap::new();
            c.insert("b".to_string(), prep::prep_bright(im, b, k, 2.0));
            norm(&self.ocr.read(&c, &IndexMap::new(), &IndexMap::new()).get("b").cloned().unwrap_or_default()).contains("endholo")
        };
        match if asked { self.sim.gate.alert.step(now, alert, up) } else { AlertStep::Nothing } {
            AlertStep::GiveBack => {
                self.sim_release("the game asks something before it leaves: yours to answer");
                return;
            }
            AlertStep::Take => {
                self.sim_control(now, "the game's question at the gate is answered");
                if let Some(c) = self.sim.ctl.as_mut() {
                    c.stage = Some("gate");
                    c.done = Some(now);
                }
                return;
            }
            AlertStep::WentBack => self.sim_release("you went back to the gate"),
            AlertStep::Nothing => {}
        }
        if self.sim.ctl.is_some() {
            return;
        }
        let gt = &mut self.sim.gate;
        gt.looks.push((now, up));
        if gt.looks.len() > GATE_LOOKS {
            gt.looks.remove(0);
        }
        if up {
            if gt.first_up.is_none() {
                gt.first_up = Some(now);
                log::info!(target: "meter", "Holo-Battle Sim: the exit gate button is up; watching for your Y or F");
            }
            gt.up_at = now;
        } else if gt.first_up.is_some() && now - gt.up_at > SIM_GATE_GONE {
            gt.first_up = None;
            gt.up_at = 0.0;
        }
    }

    /// After a win, open the Gizmo screen and read every gizmo picked: only with the automation on, the game in front
    /// and the game's gizmo names known. False when it doesn't start.
    pub fn sim_tour_start(&mut self, out: &mut dyn Out, now: f64) -> bool {
        let fg = self.hwnd.is_some_and(win::is_foreground);
        let known = self.icons.as_ref().is_some_and(|i| i.sim_gizmos.as_object().is_some_and(|o| !o.is_empty()));
        if !alogs_protocol::settings::automation(&self.args.cfg, Some("sim_gizmos")) || self.args.replay || !fg || !known {
            return false;
        }
        let gizmos = self.sim.pending.as_ref().map(|p| p.0.get("setup").get("gizmos").as_list().cloned().unwrap_or_default()).unwrap_or_default();
        self.sim_control(now, "the Victory screen");
        let test = self.sim.test;
        let head = if test { alogs_i18n::t("overlay.control.sim.head_test") } else { alogs_i18n::t("overlay.control.sim.head") };
        out.out("toast", dict([("head", Value::Str(head)),
            ("detail", Value::Str(alogs_i18n::t("overlay.control.sim.gizmos.detail"))), ("accent", Value::Str("#9be27a".into())),
            ("screen", Value::None), ("kind", Value::Str(GIZMO_TOUR_NOTICE.into()))]));
        let want = (!gizmos.is_empty() && gizmos.iter().all(|g| !g.get("count").is_none())).then(|| gizmos.iter().map(|g| g.get("count").as_i64().unwrap_or(0)).sum());
        log::info!(target: "meter", "Holo-Battle Sim: opening the Gizmo screen for {} gizmos", want.map_or("all its".to_string(), |w: i64| w.to_string()));
        self.sim.tour = Some(Tour { stage: "open", next: now + 0.3, want, ..Default::default() });
        true
    }

    fn sim_tour_names(&mut self, tour: &mut Tour) {
        let names = self.gizmo_names();
        let layers = self.gizmo_layers();
        let mut rows: Vec<String> = vec![];
        for view in &tour.views {
            rows = sim_stitch(&rows, &sim_view_names(view, tour.view_k, &names, &layers, self.ocr.as_ref()));
        }
        for n in &rows {
            let key = n.split(':').next().unwrap_or("").trim_end_matches(" α").trim();
            if let Some((_, sid)) = names.iter().find(|(name, _)| name == key) {
                tour.read.entry(sid.clone()).or_default().push(n.clone());
            }
        }
        if let Some(all) = tour.all_n
            && sim_count(&rows) != all
        {
            log::info!(target: "meter", "Holo-Battle Sim Gizmo screen: {} picks read in {} views, but All says {all}", sim_count(&rows), tour.views.len());
        }
    }

    fn sim_tour_end(&mut self, out: &mut dyn Out, why: &str) {
        let Some(mut tour) = self.sim.tour.take() else { return };
        // the tour's notice, if still waiting behind another, is not shown once the tour is over (13 Dec 2026: it came up
        // 0.6 s after control was given back)
        out.out("toast_drop", Value::Str(GIZMO_TOUR_NOTICE.into()));
        // control goes back before anything slow, however the tour ended: the views' names, and the team cards still
        // to be named from their art (sim_cards_finish, in sim_send), are read after
        self.sim_release(if tour.views.is_empty() { why } else { "the Gizmo screen is captured" });
        if !tour.views.is_empty() {
            self.sim_tour_names(&mut tour);
        }
        self.sim.seen = self.env.now();
        let mut got = 0;
        if let Some((sim, shot)) = self.sim.pending.take() {
            let mut sim = sim.as_dict().cloned().unwrap_or_default();
            let mut setup = sim.at("setup").as_dict().cloned().unwrap_or_default();
            let known: Vec<Value> = setup.at("gizmos").as_list().cloned().unwrap_or_default();
            if !tour.read.is_empty() && (known.is_empty() || !known.iter().all(|g| g.get("sid").truthy())) {
                let counts: Vec<Value> = known.iter().map(|g| g.get("count").clone()).collect();
                let mut sids: Vec<&String> = tour.read.keys().collect();
                sids.sort_by_key(|s| s.parse::<i64>().unwrap_or(0));
                let n = sids.len();
                let series = |s: &str| self.icons.as_ref().and_then(|i| i.sim.get(s)).and_then(|v| v.get("name")).and_then(|v| v.as_str()).map_or(Value::None, |x| Value::Str(x.into()));
                setup.insert("gizmos".into(), Value::List(sids.iter().enumerate().map(|(i, s)| dict([("series", series(s)), ("sid", Value::Str((*s).clone())),
                    ("count", if counts.len() == n { counts[i].clone() } else { Value::None })])).collect()));
            }
            let total: i64 = tour.read.values().map(|r| sim_count(r)).sum();
            let all_over = tour.all_n.is_some_and(|a| total > a);
            let gizmos: Vec<Value> = setup.at("gizmos").as_list().cloned().unwrap_or_default().into_iter().map(|g| {
                let mut d = g.as_dict().cloned().unwrap_or_default();
                let rows = tour.read.get(&d.at("sid").py_str());
                // more picks read than the series' badge says (or, its badge unread, than All says in all): misread,
                // rows taken twice, so the series is unread
                let over = rows.filter(|r| series_overread(r, d.at("count").as_i64(), all_over));
                if let Some(r) = over {
                    log::info!(target: "meter", "Holo-Battle Sim Gizmo screen: {} picks read for series {}, more than {}: left unread", sim_count(r), d.at("sid").py_str(),
                        d.at("count").as_i64().map_or_else(|| format!("All's {}", tour.all_n.unwrap_or(0)), |n| n.to_string()));
                }
                if let Some(rows) = rows.filter(|_| over.is_none()) {
                    d.insert("picked".into(), Value::List(rows.iter().map(|n| dict([("name", Value::Str(n.clone())), ("rarity", self.sim_rarity(n))])).collect()));
                    d.insert("complete".into(), Value::Bool(Value::Int(sim_count(rows)).py_eq(d.at("count"))));
                    got += sim_count(rows);
                }
                Value::Dict(d)
            }).collect();
            let cores: Vec<Value> = gizmos.iter().flat_map(|g| g.get("picked").as_list().cloned().unwrap_or_default()).filter(|p| p.get("rarity").as_str() == Some("Core")).map(|p| p.get("name").clone()).collect();
            if !gizmos.is_empty() {
                setup.insert("gizmos".into(), Value::List(gizmos));
            }
            if !cores.is_empty() {
                setup.insert("cores".into(), Value::List(cores));
            }
            sim.insert("setup".into(), Value::Dict(setup));
            sim.insert("gizmo_shots".into(), Value::List(tour.shots.iter().map(|s| Value::Str(s.clone())).collect()));
            self.sim.pending = Some((Value::Dict(sim), shot));
        }
        // without All's count, `want` is what the Victory screen's series badges add up to, and from Season 2's eighth
        // series the row shows six and a "+4" for the rest: more read than that is no misread
        if tour.all_n.is_none() && tour.want.is_some_and(|w| got > w) {
            log::info!(target: "meter", "Holo-Battle Sim Gizmo screen: {got} picks read, more than the Victory screen's badges' {} (a series behind its \"+\")", tour.want.unwrap_or(0));
            tour.want = None;
        }
        let of = tour.want.map_or(String::new(), |w| format!(" of {w}"));
        let read: Vec<String> = tour.read.iter().map(|(s, r)| format!("{s}: {}", Value::List(r.iter().map(|x| Value::Str(x.clone())).collect()).repr())).collect();
        let misses = if tour.missed > 0 { format!(" ({} looks without its title)", tour.missed) } else { String::new() };
        log::info!(target: "meter", "Holo-Battle Sim Gizmo screen: {why}; read {got}{of} gizmos{misses}: {}", read.join("; "));
        let note = match tour.want {
            Some(w) if got != w => format!("{got} of {w} gizmos"),
            _ => format!("{got} gizmos"),
        };
        self.sim_send(out, Some(&note));
        self.sim_release("the Gizmo screen is read");
    }

    fn sim_tour_shot(&mut self, frames: &mut dyn crate::meter::Frames, im: &Image, what: &str) -> Option<String> {
        let n = self.sim.tour.as_ref()?.shots.len();
        if n >= SIM_PROOF_MAX {
            return None;
        }
        let name = format!("sim_gizmo_{}_{n:02}_{}", local(self.env.now(), "%Y%m%d_%H%M%S"), what.chars().filter(char::is_ascii_alphanumeric).collect::<String>());
        self.picture(frames, im, "screens", &name, true, false).map(|p: PathBuf| p.to_string_lossy().into_owned())
    }

    /// One step of the Gizmo tour on each new frame while it runs. True while the tour has the screen.
    pub fn sim_tour_step(&mut self, frames: &mut dyn crate::meter::Frames, out: &mut dyn Out, im: &Image, now: f64) -> bool {
        if self.sim.tour.is_none() {
            return false;
        }
        let ctl_ok = self.sim.ctl.as_ref().map(|c| (now <= c.until, c.held, c.space.clone()));
        let Some((in_time, held, space)) = ctl_ok else {
            self.sim_tour_end(out, "time limit");
            return false;
        };
        if !in_time {
            self.sim_tour_end(out, "time limit");
            return false;
        }
        if held && !self.hold.active() {
            self.sim_tour_end(out, "you took control back (Ctrl+F12)");
            return false;
        }
        if !self.hwnd.is_some_and(win::is_foreground) {
            self.sim_tour_end(out, "game is not the active window");
            return false;
        }
        if space.is_some() && self.space != space {
            self.sim_tour_end(out, "the game left the Victory screen");
            return false;
        }
        if now < self.sim.tour.as_ref().unwrap().next {
            return true;
        }
        let (w, h) = (im.width as f64, im.height as f64);
        let u = w.min(h * 16.0 / 9.0);
        // the Victory screen and the list are in the window's middle, the title, Back and All hang at its left edge
        let (left, ux) = (Left.x(w, u), Middle.x(w, u));
        let k = u / 2000.0;
        let (ox, oy) = (f64::from(self.origin.0), f64::from(self.origin.1));
        let at = |x: f64, y: f64| ((ox + ux + u * x) as i32, (oy + h * y) as i32);
        let at_left = |(x, y): (f64, f64)| ((ox + left + u * x) as i32, (oy + h * y) as i32);
        let read1 = |m: &Self, key: &str, img: Image| -> String {
            let mut c = IndexMap::new();
            c.insert(key.to_string(), img);
            m.ocr.read(&c, &IndexMap::new(), &IndexMap::new()).get(key).cloned().unwrap_or_default()
        };
        let stage = self.sim.tour.as_ref().unwrap().stage;
        if stage == "open" {
            let spot = at(SIM_GIZMO_X, 0.545 + if self.sim.low { SIM_LOW } else { 0.0 });
            let prompt = norm(&read1(self, "p", prep::prep_bright(im, (ux + u * 0.38, h * 0.93, ux + u * 0.62, h * 0.98), k, 2.0)));
            let tour = self.sim.tour.as_mut().unwrap();
            // The gizmo row is clicked as soon as the screen's own prompt is up, in whichever mode the game is: it is
            // not made to change to mouse mode first. (17 Nov: a game told it is inactive doesn't change mode for a
            // mouse movement, so a run on a controller waited for mouse mode and went out with 0 of its 12 gizmos; the
            // same click made on that Victory screen in controller mode opened the Gizmo screen.) A prompt not read
            // within SIM_PROMPT_WAIT: clicked anyway, the tries below ending it if the Gizmo screen never opens.
            let mode = victory_mode(&prompt);
            if mode.is_none() && tour.tries == 0 {
                let from = *tour.prompt_from.get_or_insert(now);
                if now - from <= SIM_PROMPT_WAIT {
                    tour.next = now + 0.1;
                    return true;
                }
            }
            tour.tries += 1;
            if tour.tries > 3 {
                let t = tour.title.clone();
                self.sim_tour_end(out, &format!("the Gizmo screen did not open (title read {})", alogs_pyval::str_repr(&t)));
                return false;
            }
            log::info!(target: "meter", "Holo-Battle Sim: clicking the gizmo row at ({}, {}) (try {}, {})", spot.0, spot.1, tour.tries,
                mode.map_or_else(|| format!("prompt read {}", alogs_pyval::str_repr(&prompt)), String::from));
            click_fresh(spot, &self.told_inactive);
            tour.stage = "wait";
            tour.next = now + 0.3;
            tour.waited = 0;
            return true;
        }
        let g = GIZMO_TITLE;
        // white text on the see-through backdrop, read as the list's names are (18 Dec 2026: read as dark grey text, it
        // was empty or "Gi" wherever the backdrop was light, and the tour ended with most of the gizmos unread)
        let title = read1(self, "t", prep_gizmo_text(&im.crop_i((left + u * g.0) as i64, (h * g.1) as i64, (left + u * g.2) as i64, (h * g.3) as i64), k, GIZMO_PREP_SIZE));
        // a title that doesn't read never ends the scroll by itself: "All" and its count, beside the list, say it is up too
        let on_page = norm(&title).contains("gizmo") || {
            let c = GIZMO_ALL_COUNT;
            let crop = im.crop_i((left + u * c.0) as i64, (h * c.1) as i64, (left + u * c.2) as i64, (h * c.3) as i64);
            let sizes: IndexMap<String, Image> = GIZMO_ALL_SIZES.iter().map(|s| (format!("a{s}"), prep_gizmo_text(&crop, k, *s))).collect();
            self.ocr.read(&sizes, &IndexMap::new(), &IndexMap::new()).values().any(|t| all_shown(t))
        };
        let tour = self.sim.tour.as_mut().unwrap();
        if stage == "wait" {
            tour.title = title;
            if on_page {
                tour.stage = "all";
                tour.next = now;
            } else {
                tour.waited += 1;
                tour.stage = if tour.waited >= 10 { "open" } else { "wait" };
                tour.next = now + 0.15;
            }
            return true;
        }
        if stage == "back" {
            if !on_page {
                self.sim_tour_end(out, "done");
                return true;
            }
            tour.backs += 1;
            if tour.backs > 4 {
                self.sim_tour_end(out, "the Gizmo screen did not close");
                return false;
            }
            if tour.backs % 2 == 1 {
                // a key press is the one input of ours not tried on a game told it is inactive: told active for it
                self.told_inactive.lend();
                win::press_key(win::VK_ESCAPE);
                self.told_inactive.back();
            } else {
                click_fresh(at_left(GIZMO_BACK), &self.told_inactive);
            }
            tour.next = now + 0.4;
            return true;
        }
        let was = tour.misses;
        match title_look(&mut tour.misses, on_page) {
            TitleLook::Seen => {
                if was > 0 {
                    log::info!(target: "meter", "Holo-Battle Sim Gizmo screen: its title is back after {was} look{} without it", if was == 1 { "" } else { "s" });
                }
            }
            TitleLook::Missed => {
                tour.missed += 1;
                tour.title = title;
                tour.next = now + GIZMO_TITLE_RELOOK;
                return true;
            }
            TitleLook::Left => {
                tour.missed += 1;
                let (n, t) = (tour.misses, tour.title.clone());
                let last = alogs_pyval::str_repr(&title);
                self.sim_tour_end(out, &format!("left the Gizmo screen ({n} looks in a row without its title, read {} then {last})", alogs_pyval::str_repr(&t)));
                return false;
            }
        }
        if stage == "all" {
            if !tour.all_clicked {
                // All clicked, and the pointer taken off it onto the list at once: the wheel turns what the pointer is
                // over, and left on All it turned the filter column (the owner, 17 Nov). It rests on the list while
                // All's count is read, so the game has long seen it there when the first scroll comes.
                let a = at_left(GIZMO_ALL);
                let l = list_spot(&at);
                click_fresh(a, &self.told_inactive);
                win::wiggle_at(l.0, l.1);
                self.told_inactive.again();
                tour.all_clicked = true;
                tour.next = now + 0.3;
                return true;
            }
            let c = GIZMO_ALL_COUNT;
            // white "All" and its count on the filter column, whose backdrop is light or dark: read as the list is,
            // at a text size of its own each look (11 Dec: one size read "All 25" on every view of a run and nothing
            // on another's, the next size the other way round)
            let size = GIZMO_ALL_SIZES[self.sim.tour.as_ref().map_or(0, |t| t.all_looks as usize) % GIZMO_ALL_SIZES.len()];
            let t = read1(self, "a", prep_gizmo_text(&im.crop_i((left + u * c.0) as i64, (h * c.1) as i64, (left + u * c.2) as i64, (h * c.3) as i64), k, size));
            let tour = self.sim.tour.as_mut().unwrap();
            if t.to_lowercase().contains("all")
                && let Some(m) = regex::Regex::new(r"(\d{1,3})").unwrap().captures(&t)
            {
                tour.all_reads.push(m[1].parse().unwrap_or(0));
            }
            let agreed = tour.all_reads.iter().copied().find(|n| tour.all_reads.iter().filter(|x| *x == n).count() >= 2);
            if agreed.is_none() && tour.all_reads.len() < 4 && tour.all_looks < 6 {
                tour.all_looks += 1;
                tour.next = now + 0.1;
                return true;
            }
            if let Some(a) = agreed {
                tour.all_n = Some(a);
                tour.want = Some(a);
            }
            tour.stage = "read";
            tour.next = now;
            return true;
        }
        // 'read': capture the list as it scrolls; the names are read after control is given back
        let (x0, y0, x1, y1) = GIZMO_LIST;
        let sig = gizmo_list_sig(im);
        if !gizmo_list_same(Some(&sig), tour.sig.as_ref()) && now - tour.moved.unwrap_or(now) < 0.6 {
            tour.moved.get_or_insert(now);
            tour.sig = Some(sig);
            tour.next = now + 0.05;
            return true;
        }
        tour.moved = None;
        tour.sig = Some(sig.clone());
        let same = tour.sigs.iter().any(|old| gizmo_list_diff(&sig, old) < 3.5);
        if scroll_may_come(same, now - tour.scrolled) {
            tour.next = now + 0.1;
            return true;
        }
        tour.stuck = if same { tour.stuck + 1 } else { 0 };
        if !same {
            tour.sigs.push(sig);
            tour.views.push(im.crop_i((ux + u * x0) as i64, (h * y0) as i64, (ux + u * x1) as i64, (h * y1) as i64));
            tour.view_k = k;
            let what = format!("all_{:02}", tour.scrolls);
            if let Some(shot) = self.sim_tour_shot(frames, im, &what) {
                self.sim.tour.as_mut().unwrap().shots.push(shot);
            }
        }
        let tour = self.sim.tour.as_mut().unwrap();
        // a list that hasn't moved is at its end, unless gizmos are still to come: then the scroll didn't take, and it
        // is sent again (twice at most) rather than the run going out with part of its gizmos
        let short = tour.want.is_some_and(|n| tour.views.len() < views_needed(n));
        if tour.stuck != 0 && short && tour.retries < 2 {
            tour.retries += 1;
            tour.stuck = 0;
            log::info!(target: "meter", "Holo-Battle Sim: the Gizmo list didn't move after scroll {} with {} of {} views: scrolling again (try {})",
                tour.scrolls, tour.views.len(), views_needed(tour.want.unwrap_or(0)), tour.retries + 1);
        }
        if tour.stuck == 0 && tour.scrolls < 25 {
            tour.scrolls += 1;
            tour.scrolled = now;
            tour.next = now + 0.1;
            let p = list_spot(&at);
            let from = win::pointer();
            win::scroll_at(p.0, p.1, -3, true);
            self.told_inactive.again();
            let after = win::pointer();
            log::info!(target: "meter", "Holo-Battle Sim: scrolled the Gizmo list at ({}, {}) (scroll {}, {} views kept; the pointer came from ({}, {}) and is at ({}, {}))",
                p.0, p.1, tour.scrolls, tour.views.len(), from.0, from.1, after.0, after.1);
            return true;
        }
        log::info!(target: "meter", "Holo-Battle Sim: the Gizmo list {} after scroll {}: {} views kept{}", if tour.stuck != 0 { "didn't move" } else { "is at its scroll limit" },
            tour.scrolls, tour.views.len(), if short { ", fewer than its gizmos need" } else { "" });
        click_fresh(at_left(GIZMO_BACK), &self.told_inactive);
        tour.stage = "back";
        tour.backs = 0;
        tour.next = now + 0.4;
        true
    }
}
