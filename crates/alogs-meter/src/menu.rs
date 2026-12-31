//! Your character's name: the game menu (your name with your UID under it), the Profile screen (and its Collection
//! Progress), and Link character (the app's button). Port of those parts of aLogs B16 `bossbar/live.py` and
//! `leaderboards.py` (proof_crop, prove_name, link_poll, link_read).

use crate::meter::Meter;
use crate::screens::Heads;
use crate::team::{character_verified, known_characters, remember};
use alogs_pil::ops::{expand, invert};
use alogs_pil::{Filter, Image, Mode};
use alogs_pyval::{Dict, Value};
use alogs_reader::{cyrillic, hangul, names as nr, prep};
use indexmap::IndexMap;
use regex::Regex;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

pub const LINK_FILE: &str = "character_link.json";
/// The player's answer to "did you change your name?": {uid, name, yes}. A no stays, so it isn't asked again.
pub const RENAME_FILE: &str = "character_rename.json";
pub const LINK_SECONDS: f64 = 120.0;
pub const LINK_READS: usize = 3;
pub const PROOF_BYTES: usize = 1_800_000;
/// Collection Progress on the Profile screen: the value right of each label. (Build 4238634 of 24 Dec 2026 moved it up by
/// 0.007 of the height and put a third row under these two.)
pub const PROFILE_STATS: [(&str, (f64, f64, f64, f64)); 4] = [
    ("aniimoPoint", (0.112, 0.505, 0.150, 0.538)),
    ("sparklingAniimo", (0.234, 0.505, 0.259, 0.538)),
    ("stylePoints", (0.112, 0.553, 0.150, 0.586)),
    ("prismanaAniimo", (0.234, 0.553, 0.259, 0.586)),
];

/// Their text size in 4K pixels, the full one first: the game draws a number too wide for its place (five digits) smaller,
/// down to 40/56 of it.
const STAT_SIZES: [f64; 6] = [nr::STATS_PX_4K, 41.0, 38.5, 36.0, 33.5, 31.1];

/// One of them against the game's font, at any of its sizes. None unless every size that reads it says the same.
pub fn stat_by_font(r: &nr::NameReader, im: &Image, b: (f64, f64, f64, f64), u: f64, mask: &Image) -> Option<i64> {
    let mut reads = STAT_SIZES.iter().filter_map(|&px| r.read(im, b, u, 7, px, Some(mask.clone()), "0123456789"));
    let first = reads.next()?;
    reads.all(|v| v == first).then(|| first.parse().ok())?
}

/// How many digits a number's ink is, those that touch on a small screen counted too (a digit is about two thirds as wide
/// as it is tall).
pub fn digits_in(mask: &Image) -> usize {
    nr::characters(mask).iter().map(|c| ((c.width as f64 / (0.72 * mask.height as f64)).round() as usize).max(1)).sum()
}

/// One of them from the OCR's text after "Count:". Its look-alike letters are digits here ("1224O" is 12240, never 1224),
/// and it needs as many digits as there are on the screen.
pub fn stat_by_ocr(text: &str, digits_seen: usize) -> Option<i64> {
    static COUNT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)count:?").unwrap());
    let digits: String = COUNT
        .replace_all(text, "")
        .chars()
        .filter(|c| !c.is_whitespace() && !"/,.".contains(*c))
        .map(|c| match c {
            'O' | 'o' | 'Q' | 'D' => '0',
            'I' | 'l' | '|' => '1',
            'Z' | 'z' => '2',
            'S' | 's' => '5',
            'B' => '8',
            c => c,
        })
        .collect();
    (digits.len() == digits_seen && digits.bytes().all(|c| c.is_ascii_digit())).then(|| digits.parse().ok())?
}

/// The game shows another name next to your UID than your proven one: a name change card, or a misread. Only the player
/// knows, so aLogs asks; the old name stays until then.
#[derive(Clone, Debug)]
pub struct Rename {
    pub uid: String,
    pub name: String,
    pub old: String,
    pub reads: usize,
    pub proof: Option<PathBuf>,
}

/// Link character in progress.
#[derive(Clone, Debug)]
pub struct Link {
    pub request: f64,
    pub state: &'static str,
    pub reads: Vec<String>,
    pub name: Option<String>,
    pub uid: Option<String>,
    pub proof: Option<PathBuf>,
    /// The Profile screen was seen while waiting (the app then says "reading" instead of "open your Profile").
    pub seen: bool,
    /// When a Profile screen that could not be read for the link was last logged.
    pub said: f64,
}

#[derive(Default)]
pub struct MenuState {
    pub proven: Option<(String, String)>,
    candidate: Option<(String, String)>,
    pub link: Option<Link>,
    pub rename: Option<Rename>,
    stats_candidate: Option<(String, String)>,
    stats_sent: Option<(String, String)>,
    /// Your avatar frame and shown badges.
    pub marks: crate::profile_marks::State,
    profile_read: f64,
    miss_logged: f64,
    other_logged: f64,
    /// The EXP card's reads while it's up: (time, level, exp, needed).
    exp_card: Vec<(f64, i64, i64, i64)>,
    exp_last: Option<std::collections::HashMap<String, (i64, i64)>>,
    profile_seen: IndexMap<String, f64>,
    level_sent: Option<String>,
    /// Another player's Profile: the last read (UID, name), kept when the next read agrees.
    sighting_candidate: Option<(String, String)>,
    /// Other players' (UID, name) sent as sightings, and when: sent again after SIGHTING_AGAIN_S.
    pub sighted: IndexMap<(String, String), f64>,
    /// When a player card's name was last read (at most once a second while one is up).
    card_read: f64,
}

/// A sighting already sent goes again after this long (the site counts it for runs within 7 days of when it was seen).
pub const SIGHTING_AGAIN_S: f64 = 12.0 * 3600.0;

/// A player card (UI_Pb_InfoPlayer_Card, the panel at the right edge): its "Class n | UID: …" line at the bottom and the
/// player's name near the top, as fractions of the 16:9 picture, measured on the owner's 4K screen (17 Dec 2026). The
/// card sits at the same height with keyboard and mouse and in controller mode; across, controller mode adds a key
/// prompt at the line's end, which moves the UID left (it ends at 0.948, then the copy icon from 0.953) where with
/// keyboard and mouse it ends at about 0.969 (the copy icon from 0.972). The UID is right-aligned: its end is fixed,
/// its start depends on its length.
/// The UID line is one of the screen boxes ("card", screens.rs): bluish-grey text on the card's light bottom.
pub const CARD_UID: (f64, f64, f64, f64) = (0.758, 0.905, 0.970, 0.975);
/// Where the UID line's box ends in controller mode: after the UID, before the copy icon.
pub const CARD_UID_END_CONTROLLER: f64 = 0.950;
/// The gap between the UID and the copy icon in controller mode; with keyboard and mouse the UID's last digits are there.
pub const CARD_CONTROLLER_GAP: (f64, f64) = (0.9485, 0.952);
/// The player's name (both modes).
pub const CARD_NAME: (f64, f64, f64, f64) = (0.803, 0.236, 0.935, 0.279);

/// The card's UID strip: the light grey band (about 200-225, under the card's white) its "Class n | UID: …" line sits
/// on, found inside CARD_UID as (top, bottom) fractions of the height. None when there is no such band (no card up):
/// rows count as band when most of their pixels are that light grey (the line's own grey letters are the rest).
pub fn card_band(im: &Image, u: f64, ux: f64, h: f64) -> Option<(f64, f64)> {
    let (x0, y0, x1, y1) = CARD_UID;
    let (px0, px1) = ((ux + u * x0) as usize, ((ux + u * x1) as usize).min(im.width));
    let (py0, py1) = ((h * y0) as usize, ((h * y1) as usize).min(im.height));
    if px1 <= px0 + 8 || py1 <= py0 + 4 {
        return None;
    }
    let rgb = im.crop_i(px0 as i64, py0 as i64, px1 as i64, py1 as i64).convert(Mode::Rgb);
    // each row's share of that light grey: about 1 on the strip, 0.4-0.6 through the letters (measured, 17 Dec)
    let share: Vec<f64> = (0..rgb.height)
        .map(|y| {
            let light = (0..rgb.width)
                .filter(|&x| {
                    let p = &rgb.data[(y * rgb.width + x) * 3..][..3];
                    let (hi, lo) = (*p.iter().max().unwrap(), *p.iter().min().unwrap());
                    lo >= 185 && hi <= 235 && hi - lo <= 25
                })
                .count();
            light as f64 / rgb.width as f64
        })
        .collect();
    // the longest run of rows at least a third light, a short gap inside it allowed
    let gap = ((0.004 * h) as usize).max(2);
    let (mut best, mut start, mut last) = (None::<(usize, usize)>, None::<usize>, 0usize);
    for (y, &s) in share.iter().enumerate() {
        if s >= 0.35 {
            if start.is_none() || y > last + gap {
                start = Some(y);
            }
            last = y;
            let st = start.unwrap();
            if best.is_none_or(|(a, b)| y - st > b - a) {
                best = Some((st, y));
            }
        }
    }
    // the strip is about 0.04 of the height tall and mostly clean light rows: a bright sky or wall isn't it
    let (a, b) = best?;
    let clean = share[a..=b].iter().filter(|&&s| s >= 0.9).count();
    ((b - a) as f64 >= 0.025 * h && clean * 2 >= b - a + 1).then(|| ((py0 + a) as f64 / h, (py0 + b + 1) as f64 / h))
}

/// The UID line inside the strip ends clear of the box's right edge: its last grey letter at least 0.0012 of the width
/// in from it. A UID runs to the right (its end is fixed in the game's layout, about 0.969), so letters at the edge mean
/// the end is cut off or something covers it, and a cut UID would credit a stranger. UIDs aren't all one length, so
/// this is how a whole one is told from a cut one.
pub fn card_line_whole(im: &Image, u: f64, ux: f64, h: f64, band: (f64, f64)) -> bool {
    let x1 = card_uid_end(im, u, ux, h, band);
    let (x0, _, _, _) = CARD_UID;
    let (px0, px1) = ((ux + u * x0) as usize, ((ux + u * x1) as usize).min(im.width));
    let (py0, py1) = ((h * band.0) as usize, ((h * band.1) as usize).min(im.height));
    if px1 <= px0 + 8 || py1 <= py0 {
        return false;
    }
    // aLogs' own windows (the game button, Sanctum Helper's map) are painted over in the cover colour wherever they
    // are on the picture: any of it on the line (or just past its end) means part of the UID is hidden
    let reach = ((ux + u * (x1 + 0.004)) as usize).min(im.width);
    let wide = im.crop_i(px0 as i64, py0 as i64, reach as i64, py1 as i64).convert(Mode::Rgb);
    if wide.data.chunks(3).any(|p| p == alogs_reader::bar::COVER) {
        return false;
    }
    let rgb = im.crop_i(px0 as i64, py0 as i64, px1 as i64, py1 as i64).convert(Mode::Rgb);
    let ink = |x: usize| {
        (0..rgb.height).any(|y| {
            let p = &rgb.data[(y * rgb.width + x) * 3..][..3];
            let (hi, lo) = (*p.iter().max().unwrap(), *p.iter().min().unwrap());
            hi < 175 && hi - lo < 45
        })
    };
    let Some(last) = (0..rgb.width).rev().find(|&x| ink(x)) else { return false };
    let margin = ((0.0012 * u) as usize).max(2);
    last + margin < rgb.width
}

/// Where the UID line's box ends (a fraction across): before the copy icon in controller mode (no letters in the gap
/// after the UID there), else CARD_UID's end. The UID is right-aligned, so with keyboard and mouse its last digits always
/// fill that gap.
pub fn card_uid_end(im: &Image, u: f64, ux: f64, h: f64, band: (f64, f64)) -> f64 {
    let (g0, g1) = CARD_CONTROLLER_GAP;
    let (px0, px1) = ((ux + u * g0) as usize, ((ux + u * g1) as usize).min(im.width));
    let (py0, py1) = ((h * band.0) as usize, ((h * band.1) as usize).min(im.height));
    if px1 <= px0 || py1 <= py0 {
        return CARD_UID.2;
    }
    let gap = im.crop_i(px0 as i64, py0 as i64, px1 as i64, py1 as i64).convert(Mode::Rgb);
    let letters = gap.data.chunks(3).any(|p| {
        let (hi, lo) = (*p.iter().max().unwrap(), *p.iter().min().unwrap());
        hi < 175 && hi - lo < 45
    });
    if letters { CARD_UID.2 } else { CARD_UID_END_CONTROLLER }
}

/// The UID after the "UID" label of a Profile's bottom line ("Class 7 | UID: 302000123456"; the OCR has read its U as "IJ"
/// on a player card, 17 Dec 2026): None without the label, or
/// when it isn't 6-20 digits. O read for 0 counts as 0.
pub fn uid_after_label(text: &str) -> Option<String> {
    static UID: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)(?:U|IJ|LJ)[I1l]D[^0-9O]{0,4}([0-9O][0-9O ]{4,24})").unwrap());
    let digits: String = UID.captures(text)?.get(1)?.as_str().replace(['O', 'o'], "0").chars().filter(char::is_ascii_digit).collect();
    (6..=20).contains(&digits.len()).then_some(digits)
}

/// A profile note: ('exp', level, exp, needed) or ('catch', name, level).
#[derive(Clone, Debug, PartialEq)]
pub struct ProfileEvent {
    pub kind: &'static str,
    pub a: String,
    pub b: i64,
    pub c: Option<i64>,
}

fn digits_of(uid_text: &str) -> String {
    uid_text.replace('O', "0").chars().filter(char::is_ascii_digit).collect()
}

pub(crate) fn png_bytes(im: &Image) -> Option<Vec<u8>> {
    let rgb = im.convert(Mode::Rgb);
    let mut out = vec![];
    {
        let mut enc = png::Encoder::new(&mut out, rgb.width as u32, rgb.height as u32);
        enc.set_color(png::ColorType::Rgb);
        enc.set_depth(png::BitDepth::Eight);
        enc.set_compression(png::Compression::Best);
        enc.write_header().ok()?.write_image_data(&rgb.data).ok()?;
    }
    Some(out)
}

/// A character proof as `base`.png, or a JPEG (shrunk as needed) when the PNG is over the site's limit.
pub fn save_proof(pic: &Image, base: &Path) -> Option<PathBuf> {
    let with = |ext: &str| PathBuf::from(format!("{}{ext}", base.to_string_lossy()));
    for ext in [".png", ".jpg"] {
        let _ = std::fs::remove_file(with(ext));
    }
    let png = png_bytes(pic)?;
    if png.len() <= PROOF_BYTES {
        std::fs::write(with(".png"), png).ok()?;
        return Some(with(".png"));
    }
    let mut pic = pic.clone();
    let mut quality = 90u8;
    let buf = loop {
        let buf = crate::submit::jpeg(&pic, quality);
        if buf.len() <= PROOF_BYTES || pic.height < 400 {
            break buf;
        }
        if quality > 75 {
            quality -= 5;
        } else {
            pic = pic.resize(pic.width * 4 / 5, pic.height * 4 / 5, Some(Filter::Lanczos));
        }
    };
    std::fs::write(with(".jpg"), buf).ok()?;
    Some(with(".jpg"))
}

impl Meter {
    /// The menu's name for game_menu: read by the name models when your UID is under it, else the screen read's.
    pub fn menu_name(&mut self, im: &Image, u: f64, ux: f64, h: f64, heads: &Heads) {
        let uid_text = heads.get("uid").cloned().unwrap_or_default();
        let ok = self.uid.as_ref().is_some_and(|u| digits_of(&uid_text).contains(u.as_str()));
        if !ok {
            let me = heads.get("me").cloned().unwrap_or_default();
            self.game_menu(&me, &uid_text, Some(im), u, ux, h, "menu", true);
            return;
        }
        // (the Python reads new names first on its helper, names_first: that only shortens the wait, the reads are the same)
        let b = (ux + u * 0.657, h * 0.068, ux + u * 0.86, h * 0.104);
        let mut crops = IndexMap::new();
        crops.insert("me".to_string(), prep::prep_text(im, b, u / 2000.0, 190, 3.0, 24));
        let mut grey = IndexMap::new();
        grey.insert("me".to_string(), prep::grey_crop(im, b, 48));
        let mut sizes = IndexMap::new();
        sizes.insert("me".to_string(), 24usize);
        let mut name = self.ocr.read(&crops, &sizes, &grey).get("me").cloned().unwrap_or_default().trim_matches(|c| " /|.".contains(c)).to_string();
        // the name's look-alikes (0 / O / o, 1 / l / I) settled by their own ink against the game's font
        if let Some(r) = self.name_reader() {
            let (settled, _) = r.settle_look_alikes_in_line(im, b, &name);
            if settled != name {
                log::info!(target: "meter", "game menu: a look-alike in the name (0 / O / o, 1 / l / I) settled by its ink against the game's font");
                name = settled;
            }
        }
        self.game_menu(&name, &uid_text, Some(im), u, ux, h, "menu", true);
    }

    /// The menu or Profile shows your name with your UID: when that UID is the game log's, the name is yours.
    #[allow(clippy::too_many_arguments)]
    pub fn game_menu(&mut self, name: &str, uid_text: &str, im: Option<&Image>, u: f64, ux: f64, h: f64, place: &str, sure: bool) {
        static WS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\s+").unwrap());
        let digits = digits_of(uid_text);
        let mut name = WS.replace_all(name.trim_matches(|c| c == ' ' || c == '/' || c == '|' || c == '.'), " ").into_owned();
        let mut sure = sure;
        let uid_seen = self.uid.as_ref().is_some_and(|u| digits.contains(u.as_str()));
        if place == "menu" && uid_seen && name.chars().count() <= 2 && !hangul::has_hangul(&name) && !cyrillic::has_cyrillic(&name) && u != 0.0
            && let Some(im) = im
        {
            let (n, s) = self.short_name(im, u, ux, h);
            name = n.unwrap_or_default();
            sure = s;
        }
        let n = name.chars().count();
        if place == "profile" {
            self.link_profile_seen(uid_seen, digits.len(), n);
        }
        if !uid_seen || !(1..=40).contains(&n) || (n == 1 && !name.chars().all(char::is_alphanumeric)) {
            let now = self.env.now();
            if uid_seen && now - self.menu.miss_logged > 60.0 {
                self.menu.miss_logged = now;
                log::info!(target: "meter", "game {place}: UID {} on screen but its name was not read (OCR {})", self.uid.clone().unwrap_or_default(), alogs_pyval::str_repr(&name));
            }
            return;
        }
        if !name.chars().next().is_some_and(char::is_alphanumeric) {
            sure = false;
        }
        if place == "profile" && self.menu.link.as_ref().is_some_and(|l| l.state == "waiting") {
            self.link_read(&name, im, u, ux, h);
            return;
        }
        if !sure {
            return;
        }
        let uid = self.uid.clone().unwrap();
        let known = if character_verified(&self.env.data, Some(&uid)) { known_characters(&self.env.data).get(&uid).cloned() } else { None };
        if let Some(k) = known
            && k != name
        {
            self.rename_read(&uid, &name, &k, im, u, ux, h, place);
            let now = self.env.now();
            if now - self.menu.other_logged > 60.0 {
                self.menu.other_logged = now;
                log::info!(target: "meter", "game {place}: read {} with UID {uid}, but your proven name is {} - left as it is until the player says it changed",
                    alogs_pyval::str_repr(&name), alogs_pyval::str_repr(&k));
            }
            return;
        }
        // the known name again: the other one was a misread
        self.menu.rename = None;
        let pair = (uid.clone(), name.clone());
        if self.menu.proven.as_ref() == Some(&pair) {
            return;
        }
        let seen = self.menu.candidate.replace(pair.clone());
        if seen.as_ref() != Some(&pair) {
            return;
        }
        let linking = self.submitter.as_ref().is_some_and(|s| {
            s.refresh();
            s.account.lock().unwrap().as_ref().is_some_and(|a| a.link_character)
        });
        let proof = if linking { im.and_then(|im| self.proof_crop(im, u, ux, h, place, "")) } else { None };
        self.prove_name(&name, place, proof, false);
    }

    /// (name, sure) for a name of one or two characters: the game's font first, else OCR after a drawn label.
    pub fn short_name(&mut self, im: &Image, u: f64, ux: f64, h: f64) -> (Option<String>, bool) {
        let b = (ux + u * 0.657, h * 0.068, ux + u * 0.86, h * 0.104);
        let k = u / 2000.0;
        if let Some(name) = self.name_reader().and_then(|r| r.read(im, b, u, 3, nr::NAME_PX_4K, None, nr::CHARS)) {
            return (Some(name), true);
        }
        let mut crops = IndexMap::new();
        crops.insert("a".to_string(), prep::prep_labelled(im, b, k, "Player name:", 3.0));
        crops.insert("b".to_string(), prep::prep_labelled(im, b, k, "Player name:", 4.0));
        let r = self.ocr.read(&crops, &IndexMap::new(), &IndexMap::new());
        let a = prep::after_label(r.get("a").map(String::as_str), "Player name:");
        let bb = prep::after_label(r.get("b").map(String::as_str), "Player name:");
        let mut name = if !a.is_empty() && (a == bb || bb.is_empty()) {
            Some(a)
        } else if !bb.is_empty() && a.is_empty() {
            Some(bb)
        } else if a.is_empty() {
            None
        } else {
            Some(a)
        };
        if let Some(n) = &name
            && n.chars().count() == 1
            && "0Oo".contains(n.as_str())
            && let Some(aspect) = prep::ink_aspect(im, b, 200)
        {
            name = Some(if aspect < 0.78 { "0".into() } else if n == "o" { "o".into() } else { "O".into() });
        }
        (name, false)
    }

    /// The Profile screen: your name on your name card and your UID at the bottom left.
    pub fn profile_screen(&mut self, im: &Image, now: f64, u: f64, ux: f64, h: f64) {
        if now - self.menu.profile_read < 2.0 {
            return;
        }
        self.menu.profile_read = now;
        let name_box = (ux + u * 0.092, h * 0.139, ux + u * 0.272, h * 0.185);
        let uid_box = (ux + u * 0.03, h * 0.905, ux + u * 0.17, h * 0.945);
        let (name, sure, uid_text) = self.name_and_uid(im, name_box, Some(uid_box), u, "profile");
        self.game_menu(&name, &uid_text, Some(im), u, ux, h, "profile", sure);
        if self.uid.as_ref().is_some_and(|u| digits_of(&uid_text).contains(u.as_str())) {
            self.profile_stats(im, u, ux, h);
        } else {
            self.profile_sighting(&name, &uid_text, sure);
        }
    }

    /// Another player's card, the panel at the right edge when you Say hello (or click a player): its bottom line
    /// "Class n | UID: …" was read in the screen boxes ("card"). Its name, near the top, is read like a Profile's and
    /// the pair goes the same way as a Profile's (profile_sighting: two agreeing reads, never your own UID).
    /// Boxes from the game's layout (UI_Pb_InfoPlayer_Card: a 1250-unit panel 45 units from the right edge; units are
    /// the screen height / 2700).
    pub fn player_card(&mut self, im: &Image, now: f64, u: f64, ux: f64, h: f64, uid_text: &str) {
        if now - self.menu.card_read < 1.0 || uid_after_label(uid_text).is_none() {
            return;
        }
        self.menu.card_read = now;

        let (b0, b1, b2, b3) = CARD_NAME;
        let name_box = (ux + u * b0, h * b1, ux + u * b2, h * b3);
        let (name, sure, _) = self.name_and_uid(im, name_box, None, u, "player card");
        self.profile_sighting(&name, uid_text, sure);
    }

    /// A name in the game's name lettering (Profile, player card), and the UID line under `uid_box` when given:
    /// (name, sure, the UID line's text).
    fn name_and_uid(&mut self, im: &Image, name_box: (f64, f64, f64, f64), uid_box: Option<(f64, f64, f64, f64)>, u: f64, what: &str) -> (String, bool, String) {
        let (ink, bg) = nr::ink_colour(im, name_box, 80, false);
        let mask = ink.and_then(|ink| nr::ink_mask(im, name_box, ink, bg)).map(|m| nr::drop_icon(&m));
        let mut reads = IndexMap::new();
        if let Some(uid_box) = uid_box {
            reads.insert("u".to_string(), prep::prep_text(im, uid_box, u / 2000.0, 190, 3.0, 24));
        }
        if let Some(m) = &mask {
            let k = 2.0 * 2000.0 / u;
            let text = invert(&m.convert(Mode::L)).resize(((m.width as f64 * k) as usize).max(1), ((m.height as f64 * k) as usize).max(1), Some(Filter::Lanczos));
            reads.insert("n".to_string(), expand(&text, 40, &[255]));
        }
        let mut sizes = IndexMap::new();
        sizes.insert("n".to_string(), 40usize);
        let r = self.ocr.read(&reads, &sizes, &IndexMap::new());
        static WS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\s+").unwrap());
        let mut name = WS.replace_all(r.get("n").map_or("", String::as_str), " ").trim_matches(|c| c == ' ' || c == '/' || c == '|' || c == '.').to_string();
        let mut sure = name.chars().count() > 3 || hangul::has_hangul(&name) || cyrillic::has_cyrillic(&name);
        if let Some(m) = &mask
            && name.chars().count() <= 3
            && !hangul::has_hangul(&name)
            && !cyrillic::has_cyrillic(&name)
            && let Some(matched) = self.name_reader().and_then(|rd| rd.read(im, name_box, u, 3, nr::PROFILE_PX_4K, Some(m.clone()), nr::CHARS))
        {
            name = matched;
            sure = true;
        }
        // the name's look-alikes (0 / O / o, 1 / l / I) settled by their own ink against the game's font (the
        // card's lettering found by its colour; a name the font reader matched has none left to settle)
        if let Some(m) = &mask
            && let Some(r) = self.name_reader()
        {
            let (settled, _) = r.settle_mask_in_line(m, &name);
            if settled != name {
                log::info!(target: "meter", "{what}: a look-alike in the name (0 / O / o, 1 / l / I) settled by its ink against the game's font");
                name = settled;
            }
        }
        if name.is_empty()
            && let Some(m) = &mask
        {
            log::info!(target: "meter", "{what}: name not read ({}x{} px of text)", m.width, m.height);
        }
        (name, sure, r.get("u").cloned().unwrap_or_default())
    }

    /// Another player's Profile (player card > Profile): its name and UID, kept when two reads in a row agree and sent
    /// to the site as a sighting (aLogs issue 407), which credits that player's seat in runs you sent with them. Only
    /// the name and UID: never their Collection Progress. Not logged by name or UID.
    pub fn profile_sighting(&mut self, name: &str, uid_text: &str, sure: bool) {
        static WS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\s+").unwrap());
        let Some(own) = self.uid.clone() else { return };
        let Some(uid) = uid_after_label(uid_text) else { return };
        let name = WS.replace_all(name.trim_matches(|c| c == ' ' || c == '/' || c == '|' || c == '.'), " ").into_owned();
        let n = name.chars().count();
        if uid == own || uid.contains(own.as_str()) || own.contains(uid.as_str()) || !sure || !(1..=40).contains(&n)
            || !name.chars().next().is_some_and(char::is_alphanumeric)
        {
            return;
        }
        let pair = (uid, name);
        if self.menu.sighting_candidate.replace(pair.clone()).as_ref() != Some(&pair) {
            return;
        }
        let now = self.env.now();
        if self.menu.sighted.get(&pair).is_some_and(|t| now - t < SIGHTING_AGAIN_S) {
            return;
        }
        self.menu.sighted.insert(pair.clone(), now);
        log::info!(target: "meter", "another player's Profile or card read (name and UID sent as a sighting)");
        if let Some(s) = &self.submitter {
            s.sighting(&own, &pair.0, &pair.1, now);
        }
    }

    /// Your own Profile's Collection Progress, and with it your avatar frame and shown badges: each kept when two
    /// reads in a row agree, all sent when one of them changed.
    pub fn profile_stats(&mut self, im: &Image, u: f64, ux: f64, h: f64) {
        let marks = self.profile_marks(im, u, ux);
        let marks = self.menu.marks.agreed(&self.uid.clone().unwrap_or_default(), marks);
        let mut stats: IndexMap<&str, i64> = IndexMap::new();
        let mut unsure = IndexMap::new();
        let mut seen = IndexMap::new();
        for (key, b) in PROFILE_STATS {
            let bx = (ux + u * b.0, h * b.1, ux + u * b.2, h * b.3);
            let (ink, bg) = nr::ink_colour(im, bx, 80, false);
            let mask = ink.and_then(|ink| nr::ink_mask(im, bx, ink, bg));
            match mask.as_ref().and_then(|m| stat_by_font(self.name_reader()?, im, bx, u, m)) {
                Some(n) => {
                    stats.insert(key, n);
                }
                None => {
                    seen.insert(key, mask.map_or(0, |m| digits_in(&m)));
                    unsure.insert(key.to_string(), prep::prep_labelled_dark(im, bx, u / 2000.0, "Count:", 3.0));
                }
            }
        }
        if !unsure.is_empty() {
            let texts = self.ocr.read(&unsure, &IndexMap::new(), &IndexMap::new());
            for (key, n) in seen {
                let Some(v) = texts.get(key).and_then(|t| stat_by_ocr(t, n)) else { return };
                stats.insert(key, v);
            }
        }
        let mut d = Dict::new();
        for (key, _) in PROFILE_STATS {
            d.insert(key.into(), stats.get(key).map_or(Value::None, |v| Value::Int(*v)));
        }
        if let Some(g) = nr::gender_mark(im, (ux + u * 0.092, h * 0.139, ux + u * 0.272, h * 0.185), 60) {
            d.insert("gender".into(), Value::Str(g.into()));
        }
        if let Some(s) = crate::submit::game_server() {
            d.insert("server".into(), Value::Str(s));
        }
        let uid = self.uid.clone().unwrap_or_default();
        let key = (uid.clone(), Value::Dict(d.clone()).repr());
        let seen = self.menu.stats_candidate.replace(key.clone());
        if seen.as_ref() != Some(&key) || self.menu.stats_sent.as_ref() == Some(&key) && !self.menu.marks.news(&marks) {
            return;
        }
        self.menu.stats_sent = Some(key);
        self.menu.marks.sent(&marks);
        for (k, v) in marks {
            d.insert(k.into(), v);
        }
        log::info!(target: "meter", "profile: collection {} (UID {uid})", Value::Dict(d.clone()).repr());
        if let Some(s) = &self.submitter {
            s.character_stats(&uid, &Value::Dict(d));
        }
    }

    /// The proof the site keeps, in logs/characters: the top of the menu, or the Profile screen's left column.
    pub fn proof_crop(&self, im: &Image, u: f64, ux: f64, h: f64, place: &str, suffix: &str) -> Option<PathBuf> {
        if u == 0.0 || self.kept_to_itself() {
            return None;
        }
        let d = self.env.data.join("logs").join("characters");
        std::fs::create_dir_all(&d).ok()?;
        let b = if place == "menu" { (0.6, 0.045, 0.8, 0.14) } else { (0.015, 0.06, 0.28, 0.95) };
        let pic = im.crop_i((ux + u * b.0) as i64, (h * b.1) as i64, (ux + u * b.2) as i64, (h * b.3) as i64).convert(Mode::Rgb);
        save_proof(&pic, &d.join(format!("{}{suffix}", self.uid.clone().unwrap_or_else(|| "None".into()))))
    }

    /// `force`: the player has just said so. That goes out in any case: it was read before anything was kept to itself.
    pub fn prove_name(&mut self, name: &str, place: &str, proof: Option<PathBuf>, force: bool) {
        let uid = self.uid.clone().unwrap_or_default();
        self.menu.proven = Some((uid.clone(), name.to_string()));
        log::info!(target: "meter", "game {place}: {name} with UID {uid} - this is your character");
        self.character_name = Some(name.to_string());
        remember(&self.env.data, Some(&uid), Some(name), true, self.kept_to_itself() && !force);
        if force {
            self.name_confirmed(name);
        }
        if let Some(s) = &self.submitter {
            if force {
                s.forget_linked();
                s.link_confirmed(&uid, name, proof.as_deref());
            } else {
                s.link_character(&uid, name, proof.as_deref());
            }
        }
    }

    /// Another name than the proven one, next to your UID. Read alike LINK_READS times it is asked about, unless the
    /// player said no to it before.
    #[allow(clippy::too_many_arguments)]
    fn rename_read(&mut self, uid: &str, name: &str, old: &str, im: Option<&Image>, u: f64, ux: f64, h: f64, place: &str) {
        if self.kept_to_itself() {
            return;
        }
        let same = self.menu.rename.as_ref().is_some_and(|r| r.uid == uid && r.name == name);
        if !same {
            self.menu.rename = Some(Rename { uid: uid.into(), name: name.into(), old: old.into(), reads: 0, proof: None });
        }
        let r = self.menu.rename.as_mut().unwrap();
        r.reads += 1;
        if r.reads == LINK_READS {
            let proof = im.and_then(|im| self.proof_crop(im, u, ux, h, place, "-rename"));
            self.menu.rename.as_mut().unwrap().proof = proof;
        }
    }

    /// The name to ask the player about, if any.
    pub fn rename_asked(&self) -> Option<&Rename> {
        self.menu.rename.as_ref().filter(|r| r.reads >= LINK_READS && self.uid.as_deref() == Some(r.uid.as_str()))
    }

    /// The player's answer: yes makes it the game account's one name (its sign-in, runs and history stay), no keeps
    /// the old one.
    pub fn rename_poll(&mut self) {
        let Some(r) = self.rename_asked().cloned() else { return };
        let path = self.env.data.join(RENAME_FILE);
        let Some(answer) = std::fs::read_to_string(&path).ok().and_then(|s| Value::json_loads(&s)) else { return };
        if answer.get("uid").as_str() != Some(r.uid.as_str()) || answer.get("name").as_str() != Some(r.name.as_str()) {
            return;
        }
        self.menu.rename = None;
        if answer.get("yes").truthy() {
            let _ = std::fs::remove_file(&path);
            log::info!(target: "meter", "the player says the character's name changed");
            self.prove_name(&r.name, "menu", r.proof, true);
        }
    }

    /// Link character: the app's request in character_link.json, then the player's confirmation.
    pub fn link_poll(&mut self, now: f64) {
        let req = std::fs::read_to_string(self.env.data.join(LINK_FILE)).ok().and_then(|s| Value::json_loads(&s)).and_then(|v| v.as_dict().cloned());
        let request = req.as_ref().and_then(|r| match r.at("request") {
            Value::Int(i) => Some(*i as f64),
            Value::Float(f) => Some(*f),
            _ => None,
        });
        let Some(request) = request else {
            if self.menu.link.as_ref().is_some_and(|l| l.state == "waiting" || l.state == "found") {
                log::info!(target: "meter", "link character: cancelled");
            }
            self.menu.link = None;
            return;
        };
        if self.menu.link.as_ref().is_none_or(|l| l.request != request) {
            let mut link = Link { request, state: "waiting", reads: vec![], name: None, uid: self.uid.clone(), proof: None, seen: false, said: 0.0 };
            let age = now - request;
            if age > LINK_SECONDS {
                // a request left from before the meter started (or stopped): not asked again only to time out at once
                link.state = "timeout";
                log::info!(target: "meter", "link character: the request from {age:.0} s ago is too old to wait for (Link character again in the app)");
            } else {
                if self.uid.is_none() {
                    self.uid_from_game_log("link character");
                }
                link.uid = self.uid.clone();
                // a Profile screen already up is read on the next screen read, not up to 2 s later
                self.menu.profile_read = 0.0;
                log::info!(target: "meter", "link character: asked - waiting for the Profile screen{}",
                    if self.uid.is_some() { "" } else { " (your UID is not known yet: the game log has not given it)" });
            }
            self.menu.link = Some(link);
        }
        let link = self.menu.link.as_mut().unwrap();
        if link.state == "waiting" && now - request > LINK_SECONDS {
            link.state = "timeout";
            log::info!(target: "meter", "link character: the Profile screen did not show up in time");
        }
        let confirm = req.as_ref().unwrap().at("confirm").clone();
        if link.state == "found"
            && confirm.as_dict().is_some()
            && confirm.get("uid").as_str() == link.uid.as_deref()
            && confirm.get("name").as_str() == link.name.as_deref()
            && link.uid == self.uid
        {
            link.state = "done";
            let (name, proof) = (link.name.clone().unwrap(), link.proof.clone());
            log::info!(target: "meter", "link character: {name} confirmed by the player");
            self.prove_name(&name, "profile", proof, true);
        }
    }

    /// Your UID from the game log's end, when none came from it live (a meter started before login whose live reads
    /// missed it: 11 Dec, two hours without one). Read only on a link request and while one waits on the Profile.
    pub fn uid_from_game_log(&mut self, why: &str) {
        match alogs_gamelog::last_uid(&self.args.player_log) {
            Some(u) => {
                log::info!(target: "meter", "{why}: your UID taken from the game log now (the meter had none)");
                self.set_uid(&u);
            }
            None => log::info!(target: "meter", "{why}: the game log has no UID yet (not logged in?)"),
        }
    }

    /// A Profile screen read while Link character waits: the app shows "reading", and a Profile that can't be read
    /// for the link says why in the log (11 Dec: two minutes of an open Profile without a line).
    fn link_profile_seen(&mut self, uid_seen: bool, digits: usize, name_len: usize) {
        let now = self.env.now();
        let no_uid = self.uid.is_none();
        let Some(link) = self.menu.link.as_mut().filter(|l| l.state == "waiting") else { return };
        if !link.seen {
            link.seen = true;
            log::info!(target: "meter", "link character: the Profile screen is up - reading it");
        }
        if uid_seen || now - link.said < 20.0 {
            return;
        }
        link.said = now;
        if no_uid {
            log::info!(target: "meter", "link character: the Profile screen is up, but your UID is not known (the game log has not given it)");
            self.uid_from_game_log("link character");
            if let Some(l) = self.menu.link.as_mut() {
                l.uid = self.uid.clone();
            }
        } else {
            log::info!(target: "meter", "link character: the Profile screen is up, but its UID was not read as yours ({digits} digits read, name {name_len} characters)");
        }
    }

    /// One Profile screen read while Link character waits: found once LINK_READS reads in a row agree.
    fn link_read(&mut self, name: &str, im: Option<&Image>, u: f64, ux: f64, h: f64) {
        if self.kept_to_itself() {
            return; // (as while the meter rests: the request times out. One found before can still be confirmed)
        }
        let Some(link) = self.menu.link.as_mut() else { return };
        link.reads.push(name.to_string());
        if link.reads.len() > LINK_READS {
            link.reads.remove(0);
        }
        if link.reads.len() == LINK_READS && link.reads.iter().all(|r| r == name) {
            let proof = im.and_then(|im| self.proof_crop(im, u, ux, h, "profile", "-link"));
            let link = self.menu.link.as_mut().unwrap();
            link.state = "found";
            link.name = Some(name.to_string());
            link.uid = self.uid.clone();
            link.proof = proof;
            log::info!(target: "meter", "link character: read {} with UID {} - waiting for the player to confirm", alogs_pyval::str_repr(name), self.uid.clone().unwrap_or_default());
        }
    }
}

impl MenuState {
    /// What was sent, or would have been, counts as not sent: it goes with the next look at it.
    pub fn send_again(&mut self) {
        (self.proven, self.stats_sent, self.level_sent) = (None, None, None);
        self.sighted.clear();
        self.marks.send_again();
    }
}

impl Meter {
    /// Overworld notifications for the profile, kept in logs/profile_events.csv: the EXP card (level and EXP) and the
    /// catch card (what you caught).
    pub fn profile_notes(&mut self, heads: &Heads, im: &Image, now: f64, u: f64, ux: f64, h: f64) {
        static PE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(\d[\d,]*)\s*/\s*(\d[\d,]*)").unwrap());
        static LEVEL: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(\d{1,3})\s*$").unwrap());
        static CATCH: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\s*([A-Za-z][A-Za-z '-]{1,30}?)\s*/\s*L[vVyY]\.?\s*(\d{1,3})").unwrap());
        static VIEW: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)view|close").unwrap());
        let g = |k: &str| heads.get(k).cloned().unwrap_or_default();
        let mut events = vec![];
        if crate::screens::exp_level_line(&g("pl")) {
            let pe = g("pe");
            let m = PE.captures(&pe).map(|c| (c[1].replace(',', "").parse::<i64>().unwrap_or(0), c[2].replace(',', "").parse::<i64>().unwrap_or(0)));
            let mut crops = IndexMap::new();
            crops.insert("n".to_string(), prep::prep_labelled(im, (ux + u * 0.47, h * 0.148, ux + u * 0.53, h * 0.192), u / 2000.0, "Level:", 2.0));
            let n = self.ocr.read(&crops, &IndexMap::new(), &IndexMap::new()).get("n").cloned().unwrap_or_default();
            if let (Some(lv), Some((cur, need))) = (LEVEL.captures(&n).and_then(|c| c[1].parse::<i64>().ok()), m)
                && cur <= need
            {
                self.menu.exp_card.push((now, lv, cur, need));
                let n = self.menu.exp_card.len();
                if n > 60 {
                    self.menu.exp_card.drain(..n - 60);
                }
            }
        }
        if let Some(ev) = self.exp_settled(now) {
            events.push(ev);
        }
        let pc = g("pc");
        if let Some(c) = CATCH.captures(&pc)
            && VIEW.is_match(&g("pb"))
        {
            events.push(ProfileEvent { kind: "catch", a: c[1].trim().to_string(), b: c[2].parse().unwrap_or(0), c: None });
        }
        for ev in events {
            let key = format!("{}|{}|{}|{:?}", ev.kind, ev.a, ev.b, ev.c);
            if now - self.menu.profile_seen.get(&key).copied().unwrap_or(-1e9) >= 60.0 {
                self.profile_note(&ev);
            }
            self.menu.profile_seen.insert(key, now);
            if ev.kind == "exp"
                && self.submitter.is_some()
                && let Some(uid) = self.uid.clone()
            {
                let sent = format!("{uid}|{}|{}|{:?}", ev.a, ev.b, ev.c);
                if self.menu.level_sent.as_ref() != Some(&sent) {
                    self.menu.level_sent = Some(sent);
                    let mut d = Dict::new();
                    d.insert("level".into(), Value::Int(ev.a.parse().unwrap_or(0)));
                    d.insert("exp".into(), Value::Int(ev.b));
                    d.insert("expNeeded".into(), ev.c.map_or(Value::None, Value::Int));
                    if let Some(server) = crate::submit::game_server() {
                        d.insert("server".into(), Value::Str(server));
                    }
                    self.submitter.as_ref().unwrap().character_stats(&uid, &Value::Dict(d));
                }
            }
        }
        self.menu.profile_seen.retain(|_, t| now - *t < 120.0);
    }

    /// The EXP card's level and EXP once it's gone (no read for 2 s): its highest read at the level most reads agree
    /// on, kept only when it's not behind the last noted value for this character.
    pub fn exp_settled(&mut self, now: f64) -> Option<ProfileEvent> {
        let card = &self.menu.exp_card;
        if card.is_empty() || now - card.last().unwrap().0 < 2.0 {
            return None;
        }
        let card = std::mem::take(&mut self.menu.exp_card);
        let mut counts: IndexMap<i64, i64> = IndexMap::new();
        for r in &card {
            *counts.entry(r.1).or_insert(0) += 1;
        }
        let (level, votes) = counts.iter().fold((0, 0), |b, (l, n)| if *n > b.1 { (*l, *n) } else { b });
        let best = card.iter().filter(|r| r.1 == level).fold(None::<&(f64, i64, i64, i64)>, |b, r| if b.is_none_or(|b| r.2 > b.2) { Some(r) } else { b }).unwrap();
        let (cur, need) = (best.2, best.3);
        let uid = self.uid.clone().unwrap_or_default();
        if self.menu.exp_last.is_none() {
            let mut known = std::collections::HashMap::new();
            if let Ok(text) = std::fs::read_to_string(self.env.data.join("logs").join("profile_events.csv")) {
                let mut rd = csv::ReaderBuilder::new().has_headers(false).flexible(true).from_reader(text.as_bytes());
                for r in rd.records().flatten() {
                    let num = |i: usize| r.get(i).filter(|v| !v.is_empty() && v.chars().all(|c| c.is_ascii_digit())).and_then(|v| v.parse::<i64>().ok());
                    if r.len() > 5
                        && r.get(2) == Some("exp")
                        && let (Some(a), Some(b)) = (num(3), num(4))
                    {
                        let e = known.entry(r.get(1).unwrap_or("").to_string()).or_insert((0, 0));
                        *e = (*e).max((a, b));
                    }
                }
            }
            self.menu.exp_last = Some(known);
        }
        let known = self.menu.exp_last.as_mut().unwrap();
        if let Some(last) = known.get(&uid)
            && (level < last.0 || (level > last.0 && votes < 2) || (level == last.0 && cur <= last.1))
        {
            return None;
        }
        known.insert(uid, (level, cur));
        Some(ProfileEvent { kind: "exp", a: level.to_string(), b: cur, c: Some(need) })
    }

    fn profile_note(&self, ev: &ProfileEvent) {
        let th = |n: i64| {
            let s = n.to_string();
            let mut o = String::new();
            for (i, ch) in s.chars().enumerate() {
                if i > 0 && (s.len() - i) % 3 == 0 {
                    o.push(',');
                }
                o.push(ch);
            }
            o
        };
        if ev.kind == "exp" {
            log::info!(target: "meter", "profile: exp - level {}, EXP {} / {}", ev.a, th(ev.b), th(ev.c.unwrap_or(0)));
        } else {
            log::info!(target: "meter", "profile: {} - {} Lv {}", ev.kind, ev.a, ev.b);
        }
        let path = self.env.data.join("logs").join("profile_events.csv");
        let new = !path.exists();
        let _ = std::fs::create_dir_all(self.env.data.join("logs"));
        if let Ok(f) = std::fs::OpenOptions::new().create(true).append(true).open(&path) {
            let mut w = csv::WriterBuilder::new().terminator(csv::Terminator::CRLF).from_writer(f);
            if new {
                let _ = w.write_record(["when", "uid", "kind", "name_or_level", "level_or_exp", "exp_needed", "exp_gained"]);
            }
            let _ = w.write_record([crate::results::local(self.env.now(), "%Y-%m-%d %H:%M:%S"), self.uid.clone().unwrap_or_default(), ev.kind.to_string(),
                ev.a.clone(), ev.b.to_string(), ev.c.map_or(String::new(), |c| c.to_string()), String::new()]);
        }
    }
}
