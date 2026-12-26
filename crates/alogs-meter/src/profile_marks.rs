//! What your own Profile screen shows besides its numbers: your title, your avatar's frame and the four badges you
//! picked, as the game's ids, for your AniiLogs profile. Read only while that screen is open, from the picture alone.
//! Each is left out unless it is sure, and only ids are logged and sent: a title can carry a friend's name.

use crate::meter::Meter;
use alogs_gamedata::gamewords::{GameText, xdf_of};
use alogs_gamedata::titles::{Titles, width};
use alogs_pil::ops::expand;
use alogs_pil::{Filter, Image, Mode};
use alogs_pyval::Value;
use alogs_reader::ocr::{AS_SHOWN, Reader};
use alogs_reader::prep::with_label;
use alogs_reader::profile_marks::{Marks, UNITS};
use indexmap::IndexMap;
use std::sync::mpsc::Receiver;

/// The title's line under the name, on the card's light part, in units (UI_Pb_InfoPlayer_Main, "Designation"): the text
/// starts at 440 and may run to the card's end.
pub const TITLE: (f64, f64, f64, f64) = (434.0, 489.0, 1186.0, 558.0);
/// Its part no name above or signature below reaches into: blank when no title is worn.
const TITLE_MIDDLE: (f64, f64, f64, f64) = (442.0, 503.0, 1186.0, 540.0);

/// The title's lettering, in units.
const TITLE_SIZE: f64 = 60.0;

/// The game's pictures and titles for this screen, read in the background the first time it is open.
pub struct Tools {
    marks: Marks,
    titles: Titles,
}

impl Tools {
    pub fn new(marks: Marks, titles: Titles) -> Tools {
        Tools { marks, titles }
    }
}

#[derive(Default)]
pub struct State {
    pub tools: Option<Tools>,
    /// The language they were asked for in (asked once for each).
    asked: Option<String>,
    job: Option<Receiver<Option<Tools>>>,
    /// The look before, what two looks in a row agreed on, and what was last sent, for this UID.
    uid: String,
    before: IndexMap<&'static str, Value>,
    sent: IndexMap<&'static str, Value>,
}

impl State {
    /// A look's readings: those the look before had too.
    pub fn agreed(&mut self, uid: &str, now: IndexMap<&'static str, Value>) -> IndexMap<&'static str, Value> {
        if self.uid != uid {
            *self = State { tools: self.tools.take(), asked: self.asked.take(), job: self.job.take(), uid: uid.to_string(), ..State::default() };
        }
        let same = now.iter().filter(|(k, v)| self.before.get(*k).is_some_and(|b| b.py_eq(v))).map(|(k, v)| (*k, v.clone())).collect();
        self.before = now;
        same
    }

    /// Is any of them other than what was sent?
    pub fn news(&self, marks: &IndexMap<&'static str, Value>) -> bool {
        marks.iter().any(|(k, v)| !self.sent.get(k).is_some_and(|s| s.py_eq(v)))
    }

    pub fn sent(&mut self, marks: &IndexMap<&'static str, Value>) {
        self.sent.extend(marks.iter().map(|(k, v)| (*k, v.clone())));
    }
}

fn cut(im: &Image, u: f64, ux: f64, b: (f64, f64, f64, f64)) -> Option<Image> {
    let k = u / UNITS;
    let (x0, y0, x1, y1) = (ux + b.0 * k, b.1 * k, ux + b.2 * k, b.3 * k);
    (x0 >= 0.0 && x1 <= im.width as f64 && y1 <= im.height as f64 && y1 - y0 >= 8.0).then(|| im.crop(x0, y0, x1, y1).convert(Mode::L))
}

/// The narrowest gap between two words, in units (letters stand 7 to 13 apart, words about 26).
const WORD_GAP: f64 = 19.0;

/// The title's line as black on white, how long its text is in heights of its size, and how many words it seems to have.
pub struct Line {
    pub picture: Image,
    pub long: f64,
    pub words: usize,
}

/// The title's line: Some(None) when it is plainly blank, None when it is neither that nor a text seen whole (a long one
/// can run past the card's end).
pub fn title_line(im: &Image, u: f64, ux: f64) -> Option<Option<Line>> {
    let middle = cut(im, u, ux, TITLE_MIDDLE)?;
    let mut all = middle.data.clone();
    all.sort_unstable();
    // the card is nearly white (about 238), the text dark (about 63)
    if all[all.len() / 2] < 200 {
        return None;
    }
    if all[0] > 185 {
        return Some(None);
    }
    let units = (TITLE_MIDDLE.2 - TITLE_MIDDLE.0) / middle.width as f64;
    let inked = |x: usize| (0..middle.height).any(|y| middle.data[y * middle.width + x] < 140);
    let (first, last) = ((0..middle.width).find(|&x| inked(x))?, (0..middle.width).rfind(|&x| inked(x))?);
    // (room for a space at the end: the next word would begin past the card)
    if first as f64 * units > 30.0 || (middle.width - 1 - last) as f64 * units < 2.0 * WORD_GAP {
        return None;
    }
    let (mut words, mut at) = (1, first);
    for x in (first..=last).filter(|&x| inked(x)) {
        words += usize::from((x - at) as f64 * units > WORD_GAP);
        at = x;
    }
    let line = cut(im, u, ux, TITLE)?;
    let k = 3.0 * 2000.0 / u;
    let line = line.resize(((line.width as f64 * k) as usize).max(1), ((line.height as f64 * k) as usize).max(1), Some(Filter::Lanczos));
    let line = line.point(|v| ((f64::from(v) - 75.0) * 255.0 / 145.0).clamp(0.0, 255.0));
    Some(Some(Line { picture: expand(&line, 30, &[255]), long: (last - first) as f64 * units / TITLE_SIZE, words }))
}

/// The title a line shows, when it is sure: read as it is, then after a word in front of it (Windows OCR passes over
/// some short words that stand alone). A reading shorter than the line has lost a word, and the rest may be another title.
pub fn title(ocr: &dyn Reader, titles: &Titles, line: &Line) -> Option<Vec<i64>> {
    let key = format!("{AS_SHOWN}title");
    let read = |picture: Image| ocr.read(&[(key.clone(), picture)].into_iter().collect(), &IndexMap::new(), &IndexMap::new()).get(&key).cloned().unwrap_or_default();
    let of = |text: &str| {
        // (Chinese, Japanese and Thai are written without spaces, and OCR leaves out the one between the halves)
        let spaced = !["zh_CN", "zh_TW", "ja_JP", "th_TH"].contains(&titles.language.as_str());
        let lost = line.long > width(text) * 1.3 + 0.4 || spaced && line.words > text.split_whitespace().filter(|w| *w != "/").count();
        if lost { None } else { titles.read(text) }
    };
    of(&read(line.picture.clone())).or_else(|| of(read(with_label(&line.picture, "Title:")).split_once(':')?.1))
}

impl Meter {
    /// The pictures and titles, once they are read; asks for them the first time (and when the game's language changed).
    fn profile_tools(&mut self) {
        if let Some(got) = self.menu.marks.job.as_ref().and_then(|j| j.try_recv().ok()) {
            self.menu.marks.job = None;
            if let Some(t) = &got {
                let (badges, frames, _) = t.marks.counts();
                log::info!(target: "meter", "profile: {badges} badges, {frames} avatar frames and {} title texts from the game ({})", t.titles.len(), t.titles.language);
            } else {
                log::info!(target: "meter", "profile: the game's badges, frames and titles are not readable");
            }
            self.menu.marks.tools = got;
        }
        self.load_icons(); // (once; the cache holds the badges and frames too)
        let code = if self.game_lang.code.is_empty() { "en".to_string() } else { self.game_lang.code.clone() };
        if self.icons_state.as_deref() != Some("ready") || self.menu.marks.job.is_some() || self.menu.marks.asked.as_ref() == Some(&code) {
            return;
        }
        self.menu.marks.asked = Some(code.clone());
        let (dir, player_log) = (self.env.data.join("icons"), self.args.player_log.clone());
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let read = || {
                let marks = Marks::open(&dir)?;
                let xdf = xdf_of(&alogs_gamedata::gamedata::find_game_data(Some(&player_log))?)?;
                let titles = Titles::new(&marks.titles, &GameText::from_xdf(&xdf, &code).ok()?, &code);
                Some(Tools { marks, titles })
            };
            let _ = tx.send(read());
        });
        self.menu.marks.job = Some(rx);
    }

    /// One look at your own Profile: `titles`, `headFrame` and `shownBadges`, each only when it is sure.
    pub fn profile_marks(&mut self, im: &Image, u: f64, ux: f64) -> IndexMap<&'static str, Value> {
        self.profile_tools();
        let mut out = IndexMap::new();
        let Some(t) = &self.menu.marks.tools else { return out };
        let ids = |v: &[i64]| Value::List(v.iter().map(|&i| Value::Int(i)).collect());
        match title_line(im, u, ux) {
            Some(None) => {
                out.insert("titles", ids(&[]));
            }
            Some(Some(line)) => {
                if let Some(v) = title(self.ocr.as_ref(), &t.titles, &line) {
                    out.insert("titles", ids(&v));
                }
            }
            None => {}
        }
        if let Some(f) = t.marks.frame(im, u, ux) {
            out.insert("headFrame", Value::Int(f));
        }
        if let Some(b) = t.marks.badges(im, u, ux) {
            out.insert("shownBadges", ids(&b));
        }
        out
    }
}
