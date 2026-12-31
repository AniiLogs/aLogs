//! Egg Heist season rank: the rank ladder and reading the game's "Rank Info" screen. Port of aLogs B16
//! `bossbar/eggheist.py`. What gets recorded is what the screen shows (rank name, Rank Points and, at Egg Emperor,
//! stars); the ladder only fills in the sub-tier the title doesn't spell out.

use alogs_pil::{Image, Mode};
use alogs_pyval::{Value, dict};
use regex::Regex;
use std::sync::LazyLock;

/// (big rank name, sub-tier labels from lowest to highest, eggs per sub-tier, points per egg)
pub const RANKS: [(&str, &[&str], i64, i64); 7] = [
    ("Rookie Egg Hunter", &["III", "II", "I"], 3, 30),
    ("Rising Egg Scout", &["III", "II", "I"], 3, 60),
    ("Pro Egg Snatcher", &["IV", "III", "II", "I"], 4, 90),
    ("Elite Egg Seeker", &["IV", "III", "II", "I"], 5, 120),
    ("Expert Egg Raider", &["V", "IV", "III", "II", "I"], 6, 150),
    ("Egg Heist Master", &["V", "IV", "III", "II", "I"], 6, 180),
    ("Egg Emperor", &[""], 0, 180),
];
pub const TOP_TIER: i64 = RANKS.len() as i64;

/// [(tier 1-7, sub-tier index 1.., full name, points where it starts)] in order.
pub fn ladder() -> Vec<(i64, i64, String, i64)> {
    let mut tiers = vec![];
    for (bi, (name, labels, eggs, pt)) in RANKS.iter().enumerate() {
        for (si, label) in labels.iter().enumerate() {
            tiers.push((bi as i64 + 1, si as i64 + 1, format!("{name} {label}").trim().to_string(), *eggs, *pt));
        }
    }
    let mut out = vec![];
    let mut acc = 0;
    for (i, (tier, sub, name, eggs, _)) in tiers.iter().enumerate() {
        out.push((*tier, *sub, name.clone(), acc));
        if i + 1 < tiers.len() {
            acc += 0.max(eggs - if i == 0 { 0 } else { 1 }) * tiers[i].4 + tiers[i + 1].4;
        }
    }
    out
}

pub static LADDER: LazyLock<Vec<(i64, i64, String, i64)>> = LazyLock::new(ladder);

fn letters(s: &str) -> String {
    s.to_lowercase().chars().filter(char::is_ascii_lowercase).collect()
}

/// Letters to change, drop or add to make `a` of `b`.
fn slips(a: &str, b: &str) -> usize {
    let b: Vec<char> = b.chars().collect();
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, x) in a.chars().enumerate() {
        let mut before = i;
        row[0] = i + 1;
        for (j, y) in b.iter().enumerate() {
            let c = (before + usize::from(x != *y)).min(row[j] + 1).min(row[j + 1] + 1);
            before = row[j + 1];
            row[j + 1] = c;
        }
    }
    row[b.len()]
}

/// Big rank (1-7) from the screen title, tolerant of small OCR slips. "Egg Heist" alone is no rank: in Korean, Spanish and
/// Vietnamese the mode's name is part of Pro Egg Snatcher's too, and with the rest of that title unread it was all that
/// was left. The Master's own word has to be there as well, two letters misread at most.
pub fn tier_of(title: Option<&str>) -> Option<i64> {
    let title = title.unwrap_or("");
    let t = letters(title);
    for (i, r) in RANKS.iter().enumerate() {
        if t.contains(&letters(r.0)) {
            return Some(i as i64 + 1);
        }
    }
    let low = title.to_lowercase();
    let mut best: Option<(usize, i64)> = None;
    for (i, r) in RANKS.iter().enumerate() {
        let hits = r.0.to_lowercase().split_whitespace().filter(|w| low.contains(w)).count();
        if r.0 == "Egg Heist Master" && !low.split(|c: char| !c.is_alphanumeric()).any(|w| slips(w, "master") <= 2 || w.contains("master")) {
            continue;
        }
        if hits >= 2 && best.is_none_or(|b| hits > b.0) {
            best = Some((hits, i as i64 + 1));
        }
    }
    best.map(|b| b.1)
}

/// How a match ended, by its end screen's title ("Adventure Successful", "Adventure Failed"), a few letters misread at most.
/// None: the title doesn't say.
pub fn outcome_of(title: &str) -> Option<&'static str> {
    let low = title.to_lowercase();
    if low.contains("fail") || low.contains("unsuccess") {
        return Some("failed");
    }
    if low.contains("success") {
        return Some("success");
    }
    let near = |word: &str, most: usize| low.split(|c: char| !c.is_alphanumeric()).any(|w| slips(w, word) <= most);
    match (near("failed", 2), near("successful", 3)) {
        (true, false) => Some("failed"),
        (false, true) => Some("success"),
        _ => None,
    }
}

/// The front of the end screen's title (from the window's left edge). The game's small messages ("A player has left the voice
/// channel.") can lie over the word that says how the match ended, never over this part.
const END_TITLE: (f64, f64, f64, f64) = (0.03, 0.08, 0.26, 0.17);

/// How a match ended by the color of its end screen's title, the same in every language: a won one's letters are yellow, a lost
/// one's light grey. On 82 screens the won ones had 24 to 25 % yellow there and no grey, the lost ones 21 to 22 % grey and no
/// yellow. None: neither for sure, as while the screen fades in.
pub fn outcome_by_color(im: &Image, u: f64, ux: f64, h: f64) -> Option<&'static str> {
    let (x0, y0, x1, y1) = END_TITLE;
    let part = im.crop(ux + u * x0, h * y0, ux + u * x1, h * y1).convert(Mode::Rgb).data;
    let (mut yellow, mut grey) = (0, 0);
    for p in part.chunks_exact(3) {
        let warm = (f64::from(p[0]) + f64::from(p[1])) / 2.0 - f64::from(p[2]);
        if p[0] >= 200 && p[1] >= 180 && warm >= 60.0 {
            yellow += 1;
        } else if p.iter().all(|&v| v >= 190) && warm.abs() <= 25.0 {
            grey += 1;
        }
    }
    let share = |n: i32| f64::from(n) / (part.len() / 3).max(1) as f64;
    let letters = |s: f64| (0.08..=0.4).contains(&s);
    match (share(yellow), share(grey)) {
        (y, g) if letters(y) && g <= 0.02 => Some("success"),
        (y, g) if letters(g) && y <= 0.02 => Some("failed"),
        _ => None,
    }
}

/// The difficulty in the end screen's label, a letter misread at most. None: no difficulty of the game.
pub fn difficulty_of(label: &str) -> Option<&'static str> {
    const NAMES: [&str; 7] = ["Chaos", "Nightmare", "Hard", "Normal", "Easy", "Beginner", "Expert"];
    let low = label.to_lowercase();
    let near = |n: &str| low.split(|c: char| !c.is_alphanumeric()).any(|w| w.chars().count() >= 4 && slips(w, n) <= 1);
    NAMES.into_iter().find(|n| low.contains(&n.to_lowercase())).or_else(|| NAMES.into_iter().find(|n| near(&n.to_lowercase())))
}

/// Can these points stand beside this rank's title? Every big rank has its own: up to where the next one starts, and
/// from its start less one egg's (it starts with its first egg, which losses can take). They speak only while the bar's
/// end ("1277/2370") is a start this ladder knows: else it isn't the game's ladder any more, or the end was misread.
pub fn points_fit(tier: i64, points: Option<i64>, bar_end: Option<i64>) -> bool {
    let start = |t: i64| LADDER.iter().find(|r| r.0 == t).map(|r| r.3);
    let (Some(p), Some(end), Some(from), Some(to)) = (points, bar_end, start(tier), start(tier + 1)) else { return true };
    let known = LADDER.iter().any(|r| r.3 == end);
    !known || (from - RANKS[tier as usize - 1].3 <= p && p < to && from < end && end <= to)
}

fn opt(v: Option<i64>) -> Value {
    v.map_or(Value::None, Value::Int)
}

/// The standing to record: {tier, subtier, name, points, stars}; sub-tier from points when known.
pub fn standing(title: Option<&str>, points: Option<i64>, stars: Option<i64>) -> Option<Value> {
    let tier = tier_of(title)?;
    if tier == TOP_TIER {
        return Some(dict([("tier", Value::Int(tier)), ("subtier", Value::Int(1)), ("name", Value::Str(RANKS[6].0.into())), ("points", opt(points)), ("stars", opt(stars))]));
    }
    let rows: Vec<_> = LADDER.iter().filter(|r| r.0 == tier).collect();
    let mut row = rows[0];
    if let Some(p) = points {
        row = rows.iter().rev().find(|r| r.3 <= p).copied().unwrap_or(rows[0]);
    }
    let name = if points.is_some() { row.2.clone() } else { RANKS[tier as usize - 1].0.to_string() };
    Some(dict([("tier", Value::Int(tier)), ("subtier", Value::Int(row.1)), ("name", Value::Str(name)), ("points", opt(points)), ("stars", Value::None)]))
}

/// egg_rank_base_data.pointLimit by tier: what one match can add.
pub fn point_limit(tier: i64) -> Option<i64> {
    match tier {
        1 => Some(90),
        2 => Some(180),
        3 => Some(270),
        4..=7 => Some(360),
        _ => None,
    }
}

/// Could a match have added this? Yes when either is unknown, and for a loss.
pub fn gain_possible(gain: Option<i64>, tier: Option<i64>) -> bool {
    match (gain, tier.and_then(point_limit)) {
        (Some(g), Some(l)) => g <= l,
        _ => true,
    }
}

fn num(s: &str) -> Option<i64> {
    s.replace(',', "").parse().ok()
}

/// 'Rank Points 1277/2370' -> (1277, 2370).
pub fn parse_points(text: Option<&str>) -> (Option<i64>, Option<i64>) {
    static RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(\d[\d,]*)\s*/\s*(\d[\d,]*)").unwrap());
    let t = text.unwrap_or("").replace('O', "0").replace('o', "0");
    match RE.captures(&t) {
        Some(c) => (num(&c[1]), num(&c[2])),
        None => (None, None),
    }
}

/// Season start dates (as YYYY-MM-DD) -> the game's season badge.
/// From the game's season_stage_timeline_data (S2-1 starts 2026-12-10 02:00 UTC; S1-1 2026-09-15 20:00 UTC).
pub const KNOWN_SEASONS: [(&str, &str); 2] = [("2026-09-15", "S1"), ("2026-12-10", "S2")];
/// The last day of the last season known here (S2-2 ends 2027-03-03 23:59:59 UTC): what runs after it isn't guessed.
const KNOWN_UNTIL: &str = "2027-03-03";

/// The season running on `today` (YYYY-MM-DD in UTC, the same on every server), from the known dates.
pub fn current_season(today: &str) -> Option<String> {
    if today > KNOWN_UNTIL {
        return None;
    }
    KNOWN_SEASONS.iter().filter(|(start, _)| *start <= today).max().map(|(_, n)| n.to_string())
}

/// '+18' -> 18, a loss, '-18', -> -18.
pub fn parse_gain(text: Option<&str>) -> Option<i64> {
    static RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"([+\-\x{2212}\x{2013}])\s*(\d{1,4})").unwrap());
    let t = text.unwrap_or("").replace('O', "0");
    let c = RE.captures(&t)?;
    let n: i64 = c[2].parse().ok()?;
    Some(if &c[1] == "+" { n } else { -n })
}

/// 'S1' from the season badge, else from the date range under the season title.
pub fn parse_season(badge: Option<&str>, header: &str) -> Option<String> {
    static BADGE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\b[S5$]\s*(\d{1,2})\b").unwrap());
    static DATE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(\d{2})/(\d{2})/(\d{4})\s*-").unwrap());
    if let Some(c) = BADGE.captures(badge.unwrap_or("")) {
        return Some(format!("S{}", c[1].parse::<i64>().ok()?));
    }
    let h = header.replace('O', "0");
    let c = DATE.captures(&h)?;
    let start = format!("{}-{}-{}", &c[3], &c[1], &c[2]);
    Some(KNOWN_SEASONS.iter().find(|(s, _)| *s == start).map_or_else(|| format!("season-{start}"), |(_, n)| n.to_string()))
}
