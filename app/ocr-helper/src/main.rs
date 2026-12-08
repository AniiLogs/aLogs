//! Windows' built-in OCR (Windows.Media.Ocr, en-US) for the boss meter, without PowerShell or image files, plus three
//! text models for player names: a Latin one (names read far better than Windows OCR does), a Korean one (Hangul,
//! which the English OCR can't see) and a Cyrillic one.
//!
//! With ALOGS_OCR_LANG=<tag> (the meter sets it to the game's language when that isn't English: ja-JP, zh-CN, de-DE...)
//! it reads in that language when Windows has its OCR, else as below.
//!
//! A PC without en-US OCR uses another English it has, else its user's own languages; with no OCR language at all
//! every Windows OCR line is empty, and the name models still read.
//!
//! Tests only: ALOGS_OCR_TEST_LANGS=<tag>,<tag>... (en-US, ko-KR...) makes it act as if only those OCR languages were
//! installed, on all three of windows_ocr()'s paths (the user's own languages too), and set but empty as if none were
//! (so is a list with no tag in it, such as ",": Python on Windows drops an empty variable from what a child gets): a
//! PC with English OCR can then run the no-English path (B16's Python test ocr_language.py did; no Rust test uses it
//! yet). A tag the PC doesn't have is still missing. Not set (as aLogs starts it), the helper picks exactly as without it.
//!
//! Prints `READY<TAB><language>` at start, the tag of the language Windows OCR reads in (en-US; ko-KR when it fell
//! back to a user's language that isn't English), or `READY<TAB>` with none: the meter warns, and the app offers to
//! install English OCR. Then it answers requests on stdin until it closes:
//!   request: b"OCR1", u32 LE image count, then per image u32 LE width, u32 LE height, width*height grey bytes
//!   answer:  one UTF-8 line per image, in order: the recognised lines joined with " / "
//!   request: b"OCR2", u32 LE image count, then per image u8 flags, u32 LE width, u32 LE height, grey bytes
//!   answer:  per image, the English OCR's line (empty with flag 2), then with flag 1 or 4 two tab-separated fields:
//!            the Korean model's read as JSON with flag 1 - [[x, [[character, probability], ...]], ...]: each letter's
//!            spot (its centre, in the image's px) and its likeliest characters, best first, which the meter checks
//!            against the game's own fonts - and the Latin model's text with flag 4; with flag 8 a third field, the
//!            Cyrillic model's read as JSON in the Korean one's form (the best Cyrillic and Latin character in each
//!            letter's list), checked the same way.
//!            An OCR2 request is read whole before it is answered: each model then reads its boxes on a thread of
//!            its own while Windows OCR reads on this one, so a look's name boxes take about the slowest model's
//!            time, not the sum (the answers are the same, in the same order). OCR1 is answered box by box.
//!
//! The models are PaddleOCR's (Apache-2.0, model/LICENSE-model.txt): korean_PP-OCRv5_mobile_rec and
//! eslav_PP-OCRv5_mobile_rec, converted to ONNX, and PP-OCRv6_small_rec, as PaddlePaddle publishes it in ONNX. Each
//! loads the first time a request asks for it. On 346 player names from real result, Battle Data
//! and Party screens the Latin one read 90% exactly, Windows OCR 42% (model/README.md). They run with tract, built
//! into this program: nothing to install or download on the player's PC.
#![windows_subsystem = "windows"]   // no console window

mod screen;

use std::io::{self, BufWriter, Read, Write};
use tract_onnx::prelude::*;
use windows::core::{Result, HSTRING};
use windows::Globalization::Language;
use windows::Graphics::Imaging::{BitmapAlphaMode, BitmapPixelFormat, SoftwareBitmap};
use windows::Media::Ocr::OcrEngine;
use windows::Storage::Streams::DataWriter;
use windows::System::UserProfile::GlobalizationPreferences;

const KOREAN_MODEL: &[u8] = include_bytes!("../model/korean_rec.onnx");
const KOREAN_DICT: &str = include_str!("../model/korean_dict.txt");
const LATIN_MODEL: &[u8] = include_bytes!("../model/latin_rec.onnx");
const LATIN_DICT: &str = include_str!("../model/latin_dict.txt");
const CYRILLIC_MODEL: &[u8] = include_bytes!("../model/cyrillic_rec.onnx");
const CYRILLIC_DICT: &str = include_str!("../model/cyrillic_dict.txt");
const THAI_MODEL: &[u8] = include_bytes!("../model/thai_rec.onnx");
const THAI_DICT: &str = include_str!("../model/thai_dict.txt");
/// Screen texts read by a model kept, the most recently read (a screen stays up for many reads; Battle Data repeats its
/// labels on every card).
const SCREEN_CACHE: usize = 512;
const MODEL_HEIGHT: usize = 48;
/// The input widths the models run at: a box is padded to the first one that fits (past the last, to steps of 32).
/// Each width is an optimised plan of its own (15-22 MB, ~150 ms to build), and the Korean model's crops vary with
/// the name's length: on the 419 labelled names they needed 10 widths of 96-384 px in steps of 32, now 4.
const WIDTHS: [usize; 10] = [128, 192, 256, 384, 512, 768, 1024, 1536, 2048, 3072];
const PLANS: usize = 4;               // plans kept per model, the most recently used (19 widths took 740 MB, now ~200)
const CANDIDATES: usize = 4;          // the likeliest characters sent per letter (plus the best Hangul and Latin ones)

fn read_u32(r: &mut impl Read) -> io::Result<u32> {
    let mut b = [0u8; 4];
    r.read_exact(&mut b)?;
    Ok(u32::from_le_bytes(b))
}

/// Windows OCR in English, the game's language: en-US, else another English the PC has, else one of the user's own
/// languages. None when the PC has none of them (TryCreate* fails: Windows gives null).
fn windows_ocr() -> Option<OcrEngine> {
    // ALOGS_OCR_TEST_LANGS (tests only, see the top): the OCR languages to act as if they were the only ones installed
    let only: Option<Vec<String>> = std::env::var("ALOGS_OCR_TEST_LANGS").ok()
        .map(|v| v.split(',').map(|t| t.trim().to_ascii_lowercase()).filter(|t| !t.is_empty()).collect());
    let allowed = |tag: &HSTRING| only.as_ref().map_or(true, |o| o.contains(&tag.to_string().to_ascii_lowercase()));
    let create = |tag: &HSTRING| allowed(tag).then(|| Language::CreateLanguage(tag)
        .and_then(|l| OcrEngine::TryCreateFromLanguage(&l)).ok()).flatten();
    // ALOGS_OCR_LANG: the game's language when it isn't English (the meter sets it: ja-JP, zh-CN, de-DE...): that
    // tag, else an installed OCR language of the same language (Chinese: of the same script, zh-Hans-CN for zh-CN);
    // without one, English as always
    let wanted = std::env::var("ALOGS_OCR_LANG").ok().map(|t| t.trim().to_ascii_lowercase()).filter(|t| !t.is_empty());
    let same = |have: &str, want: &str| {
        let (a, b): (Vec<&str>, Vec<&str>) = (have.split('-').collect(), want.split('-').collect());
        let trad = |p: &[&str]| p.iter().any(|x| matches!(*x, "hant" | "tw" | "hk" | "mo"));
        a[0] == b[0] && (a[0] != "zh" || trad(&a) == trad(&b))
    };
    wanted.as_ref().and_then(|w| create(&HSTRING::from(w.as_str())).or_else(|| OcrEngine::AvailableRecognizerLanguages().ok()?.into_iter()
            .filter_map(|l| l.LanguageTag().ok())
            .filter(|t| allowed(t))
            .find(|t| same(&t.to_string().to_ascii_lowercase(), w))
            .and_then(|t| create(&t))))
        .or_else(|| create(&HSTRING::from("en-US")))
        .or_else(|| OcrEngine::AvailableRecognizerLanguages().ok()?.into_iter()
            .filter_map(|l| l.LanguageTag().ok())
            .filter(|t| allowed(t))
            .find(|t| t.to_string().to_ascii_lowercase().starts_with("en-"))
            .and_then(|t| create(&t)))
        .or_else(|| match &only {
            None => OcrEngine::TryCreateFromUserProfileLanguages().ok(),
            // as TryCreateFromUserProfileLanguages picks: the first of the user's languages, in their order, that
            // has OCR, here among the test's alone
            Some(_) => GlobalizationPreferences::Languages().ok()?.into_iter().find_map(|t| create(&t)),
        })
}

/// The tag of the language `engine` reads in (en-US), empty with no engine: the first line's `READY<TAB><tag>`.
fn language_tag(engine: Option<&OcrEngine>) -> String {
    engine.and_then(|e| e.RecognizerLanguage().ok()).and_then(|l| l.LanguageTag().ok())
        .map(|t| t.to_string()).unwrap_or_default()
}

/// The text of one grey image, lines joined with " / "; empty when it can't be read.
fn recognise(engine: &OcrEngine, max_dim: u32, w: u32, h: u32, grey: &[u8]) -> String {
    if w == 0 || h == 0 || w > max_dim || h > max_dim { return String::new(); }
    let run = || -> Result<String> {
        // Gray8, as the PNG decoder hands the PowerShell helper the same picture
        let writer = DataWriter::new()?;
        writer.WriteBytes(grey)?;
        let bitmap = SoftwareBitmap::CreateCopyWithAlphaFromBuffer(
            &writer.DetachBuffer()?, BitmapPixelFormat::Gray8, w as i32, h as i32, BitmapAlphaMode::Ignore)?;
        let result = engine.RecognizeAsync(&bitmap)?.join()?;
        let mut lines = Vec::new();
        for line in result.Lines()? { lines.push(line.Text()?.to_string()); }
        Ok(lines.join(" / "))
    };
    run().unwrap_or_default().replace(['\t', '\r', '\n'], " ")
}

/// `recognise`, and how far across the image its words reach (left and right edge, px; None with no word).
fn recognise_span(engine: &OcrEngine, max_dim: u32, w: u32, h: u32, grey: &[u8]) -> (String, Option<(f32, f32)>) {
    if w == 0 || h == 0 || w > max_dim || h > max_dim { return (String::new(), None); }
    let run = || -> Result<(String, Option<(f32, f32)>)> {
        let writer = DataWriter::new()?;
        writer.WriteBytes(grey)?;
        let bitmap = SoftwareBitmap::CreateCopyWithAlphaFromBuffer(
            &writer.DetachBuffer()?, BitmapPixelFormat::Gray8, w as i32, h as i32, BitmapAlphaMode::Ignore)?;
        let result = engine.RecognizeAsync(&bitmap)?.join()?;
        let mut lines = Vec::new();
        let mut span: Option<(f32, f32)> = None;
        for line in result.Lines()? {
            lines.push(line.Text()?.to_string());
            for word in line.Words()? {
                let r = word.BoundingRect()?;
                span = Some(match span { Some((a, b)) => (a.min(r.X), b.max(r.X + r.Width)), None => (r.X, r.X + r.Width) });
            }
        }
        Ok((lines.join(" / "), span))
    };
    let (t, s) = run().unwrap_or_default();
    (t.replace(['\t', '\r', '\n'], " "), s)
}

fn is_hangul(c: char) -> bool {
    matches!(c, '\u{1100}'..='\u{11ff}' | '\u{3130}'..='\u{318f}' | '\u{ac00}'..='\u{d7a3}')
}

fn is_cyrillic(c: char) -> bool {
    matches!(c, '\u{0400}'..='\u{04ff}')
}

/// A box taller than the model's 48 px, shrunk to nw x 48 (row by row) as PIL's bilinear resize does it: each pixel
/// a weighted average of all those it covers. Prepared name boxes are about 3x too tall, and sampling only the 2x2
/// nearest pixels dropped detail: of the 419 labelled names, 357 read exactly through the meter that way, 365 shrunk
/// like this (366 with WIDTHS; grey crops to the Latin model 384 either way, 386 with WIDTHS), no kind of box worse.
fn shrink(w: usize, h: usize, grey: &[u8], nw: usize) -> Vec<f32> {
    let (across, down) = (weights(w, nw), weights(h, MODEL_HEIGHT));
    let mut rows = vec![0f32; h * nw];
    for y in 0..h {
        for (x, (lo, k)) in across.iter().enumerate() {
            rows[y * nw + x] = k.iter().enumerate().map(|(i, v)| v * grey[y * w + lo + i] as f32).sum();
        }
    }
    let mut out = vec![0f32; MODEL_HEIGHT * nw];
    for (y, (lo, k)) in down.iter().enumerate() {
        for x in 0..nw { out[y * nw + x] = k.iter().enumerate().map(|(i, v)| v * rows[(lo + i) * nw + x]).sum(); }
    }
    out
}

/// Scaling `from` px to `to`: per new pixel, the first old one it takes and their weights (a triangle as wide as
/// the shrink, as PIL's bilinear filter, summing to 1).
fn weights(from: usize, to: usize) -> Vec<(usize, Vec<f32>)> {
    let scale = from as f32 / to as f32;
    let support = scale.max(1.0);
    (0..to).map(|i| {
        let centre = (i as f32 + 0.5) * scale;
        let lo = ((centre - support + 0.5) as isize).max(0) as usize;
        let hi = ((centre + support + 0.5) as isize).min(from as isize) as usize;
        let mut k: Vec<f32> = (lo..hi).map(|x| (1.0 - ((x as f32 - centre + 0.5) / support).abs()).max(0.0)).collect();
        let sum: f32 = k.iter().sum();
        if sum > 0.0 { for v in &mut k { *v /= sum; } }
        (lo, k)
    }).collect()
}

/// A text-line model (CTC), loaded the first time it's needed. The image is scaled to the model's 48 px height and
/// padded to one of a few widths (WIDTHS), each an optimised plan; only the last few used are kept, so its memory
/// stays bounded however many sizes come in.
struct Recognizer {
    bytes: &'static [u8],
    model: Option<InferenceModel>,
    plans: Vec<(usize, TypedRunnableModel<TypedModel>)>,   // (width, plan), the most recently used last
    chars: Vec<String>,   // index 0 is CTC's blank, the last a space
    script: fn(char) -> bool,   // the model's own letters (Hangul, Cyrillic): their best one is always sent
}

/// A model as PaddlePaddle exports it, made readable by tract: its dynamic dimensions are named "DynamicDimension.0",
/// which tract can't parse as a symbol; "DynamicDimension_0" (the same length, so the protobuf around it stays
/// valid) it can. The shipped file stays as published (its SHA-256 is in model/README.md); the other models
/// (renamed when converted) have no such name and come back unchanged.
fn tract_ready(bytes: &[u8]) -> std::borrow::Cow<'_, [u8]> {
    const NAME: &[u8] = b"DynamicDimension.";
    if !bytes.windows(NAME.len()).any(|w| w == NAME) {
        return std::borrow::Cow::Borrowed(bytes);
    }
    let mut out = bytes.to_vec();
    let mut i = 0;
    while i + NAME.len() < out.len() {
        if &out[i..i + NAME.len()] == NAME && out[i + NAME.len()].is_ascii_digit() {
            out[i + NAME.len() - 1] = b'_';
            i += NAME.len();
        } else {
            i += 1;
        }
    }
    std::borrow::Cow::Owned(out)
}

/// One letter as read: its centre x in the image and [(character, probability)], best first.
type Letter = (f32, Vec<(String, f32)>);

impl Recognizer {
    fn new(bytes: &'static [u8], dict: &str, script: fn(char) -> bool) -> Recognizer {
        let mut chars = vec![String::new()];
        chars.extend(dict.lines().map(str::to_string));
        chars.push(" ".to_string());
        Recognizer { bytes, model: None, plans: Vec::new(), chars, script }
    }

    fn plan(&mut self, width: usize) -> TractResult<&TypedRunnableModel<TypedModel>> {
        if let Some(i) = self.plans.iter().position(|(w, _)| *w == width) {
            let used = self.plans.remove(i);
            self.plans.push(used);
        } else {
            if self.model.is_none() { self.model = Some(tract_onnx::onnx().model_for_read(&mut &tract_ready(self.bytes)[..])?); }
            let plan = self.model.clone().unwrap()
                .with_input_fact(0, f32::fact([1, 3, MODEL_HEIGHT, width]).into())?
                .into_optimized()?.into_runnable()?;
            if self.plans.len() >= PLANS { self.plans.remove(0); }    // the least recently used goes
            self.plans.push((width, plan));
        }
        Ok(&self.plans.last().unwrap().1)
    }

    /// Each letter the model finds, with `extra` likeliest characters beyond the best (0: the best alone).
    fn letters(&mut self, w: usize, h: usize, grey: &[u8], extra: usize) -> TractResult<Vec<Letter>> {
        if w == 0 || h == 0 { return Ok(Vec::new()); }
        let nw = ((w as f32 * MODEL_HEIGHT as f32 / h as f32).round() as usize).clamp(16, 3200);
        let room = nw + 32;                                         // a little room after the name
        let width = WIDTHS.iter().copied().find(|&x| x >= room).unwrap_or(room.div_ceil(32) * 32);
        // scaled to nw x 48 (shrunk smoothly when taller, else bilinear), grey in all three channels,
        // (v / 255 - 0.5) / 0.5; the padding stays 0
        let mut input = tract_ndarray::Array4::<f32>::zeros((1, 3, MODEL_HEIGHT, width));
        let (sx, sy) = (w as f32 / nw as f32, h as f32 / MODEL_HEIGHT as f32);
        let shrunk = (h > MODEL_HEIGHT).then(|| shrink(w, h, grey, nw));
        for y in 0..MODEL_HEIGHT {
            let fy = ((y as f32 + 0.5) * sy - 0.5).clamp(0.0, (h - 1) as f32);
            let (y0, ty) = (fy.floor() as usize, fy.fract());
            let y1 = (y0 + 1).min(h - 1);
            for x in 0..nw {
                let v = match &shrunk {
                    Some(small) => small[y * nw + x],
                    None => {
                        let fx = ((x as f32 + 0.5) * sx - 0.5).clamp(0.0, (w - 1) as f32);
                        let (x0, tx) = (fx.floor() as usize, fx.fract());
                        let x1 = (x0 + 1).min(w - 1);
                        let p = |xx: usize, yy: usize| grey[yy * w + xx] as f32;
                        (p(x0, y0) * (1.0 - tx) + p(x1, y0) * tx) * (1.0 - ty) + (p(x0, y1) * (1.0 - tx) + p(x1, y1) * tx) * ty
                    }
                };
                let n = (v / 255.0 - 0.5) / 0.5;
                for c in 0..3 { input[[0, c, y, x]] = n; }
            }
        }
        let out = self.plan(width)?.run(tvec!(Tensor::from(input).into()))?;
        let probs = out[0].to_array_view::<f32>()?;
        let (frames, classes) = (probs.shape()[1], probs.shape()[2].min(self.chars.len()));
        let step = width as f32 / frames as f32 * sx;            // one frame's width in the image's own px
        let mut letters = Vec::new();
        let mut prev = 0usize;
        for t in 0..frames {
            let row: Vec<f32> = (0..classes).map(|k| probs[[0, t, k]]).collect();
            let best = (0..classes).max_by(|&a, &b| row[a].total_cmp(&row[b])).unwrap_or(0);
            if best != 0 && best != prev {
                let pick: Vec<usize> = if extra == 0 { vec![best] } else {
                    let mut order: Vec<usize> = (1..classes).collect();
                    order.sort_by(|&a, &b| row[b].total_cmp(&row[a]));
                    let mut pick: Vec<usize> = order.iter().copied().take(extra).collect();
                    // the best of the model's own letters (Hangul, Cyrillic) and the best Latin letter or digit too:
                    // the game's font tells such twins apart (7 and ㄱ, P and Р)
                    let first = |f: &dyn Fn(char) -> bool| order.iter().copied().find(|&k| self.chars[k].chars().next().is_some_and(|c| f(c)));
                    for k in [first(&self.script), first(&|c: char| c.is_ascii_alphanumeric())].into_iter().flatten() {
                        if !pick.contains(&k) { pick.push(k); }
                    }
                    pick
                };
                let x = (t as f32 + 0.5) * step;
                letters.push((x, pick.into_iter().map(|k| (self.chars[k].clone(), row[k])).collect()));
            }
            prev = best;
        }
        Ok(letters)
    }

    /// The line as the model reads it (each letter's best character).
    fn text(&mut self, w: usize, h: usize, grey: &[u8]) -> String {
        self.letters(w, h, grey, 0).unwrap_or_default().into_iter()
            .filter_map(|(_, picks)| picks.into_iter().next().map(|(c, _)| c)).collect::<String>()
            .replace(['\t', '\r', '\n'], " ").trim().to_string()
    }
}

fn json_str(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn letters_json(letters: &[Letter]) -> String {
    let parts: Vec<String> = letters.iter().map(|(x, picks)| {
        let p: Vec<String> = picks.iter().map(|(c, v)| format!("[{},{:.4}]", json_str(c), v)).collect();
        format!("[{:.1},[{}]]", x, p.join(","))
    }).collect();
    format!("[{}]", parts.join(","))
}

/// One box of an OCR2 request.
struct NameBox {
    flags: u8,
    w: u32,
    h: u32,
    grey: Vec<u8>,
}

struct Models<'a> {
    korean: &'a mut Recognizer,
    latin: &'a mut Recognizer,
    cyrillic: &'a mut Recognizer,
}

/// Each model's answers for the boxes that ask for it (flag 1 Korean, 4 Latin, 8 Cyrillic), in the boxes' order;
/// None for a box that doesn't.
fn run(rec: &mut Recognizer, boxes: &[NameBox], flag: u8, read: fn(&mut Recognizer, &NameBox) -> String) -> Vec<Option<String>> {
    boxes.iter().map(|b| (b.flags & flag != 0).then(|| read(rec, b))).collect()
}

fn read_letters(rec: &mut Recognizer, b: &NameBox) -> String {
    letters_json(&rec.letters(b.w as usize, b.h as usize, &b.grey, CANDIDATES).unwrap_or_default())
}

fn read_text(rec: &mut Recognizer, b: &NameBox) -> String {
    rec.text(b.w as usize, b.h as usize, &b.grey)
}

/// The answer lines of an OCR2 request, in its order. The three models each run on a thread of their own while
/// Windows OCR reads on this one, so a look's name boxes take about as long as the slowest model's share instead of
/// all of them one after another; each model still reads its boxes in order, so every answer is as it was. The
/// threads run at the helper's own priority (the app's Priority setting sets the process's).
fn answer(boxes: &[NameBox], engine: Option<&OcrEngine>, max_dim: u32, m: Models) -> Vec<String> {
    let wants = |flag: u8| boxes.iter().any(|b| b.flags & flag != 0);
    let (k, l, c, windows) = std::thread::scope(|s| {
        let k = wants(1).then(|| s.spawn(|| run(m.korean, boxes, 1, read_letters)));
        let l = wants(4).then(|| s.spawn(|| run(m.latin, boxes, 4, read_text)));
        let c = wants(8).then(|| s.spawn(|| run(m.cyrillic, boxes, 8, read_letters)));
        // flag 2: no English OCR (the meter sends it the box itself, the models a copy of their own)
        let windows: Vec<String> = boxes
            .iter()
            .map(|b| match engine {
                Some(engine) if b.flags & 2 == 0 => recognise(engine, max_dim, b.w, b.h, &b.grey),
                _ => String::new(),
            })
            .collect();
        let done = |h: Option<std::thread::ScopedJoinHandle<Vec<Option<String>>>>| h.map(|h| h.join().unwrap_or_default()).unwrap_or_default();
        (done(k), done(l), done(c), windows)
    });
    let at = |v: &Vec<Option<String>>, i: usize| v.get(i).cloned().flatten().unwrap_or_default();
    boxes
        .iter()
        .enumerate()
        .map(|(i, b)| {
            let mut line = windows[i].clone();
            if b.flags & 13 != 0 {
                line = format!("{line}\t{}\t{}", at(&k, i), at(&l, i));
                if b.flags & 8 != 0 {
                    line = format!("{line}\t{}", at(&c, i));
                }
            }
            line
        })
        .collect()
}

fn is_thai(c: char) -> bool {
    matches!(c, '\u{0e00}'..='\u{0e7f}')
}

/// The model that reads the screens' text in the game's language (ALOGS_OCR_LANG) when Windows has no OCR installed
/// for it: Chinese and Japanese the PP-OCRv6 model (the "Latin" one: it reads both), Korean the Korean one, Russian the
/// Cyrillic one, Thai the Thai one. None when Windows reads the language (it's faster) or English OCR does (Latin
/// letters: German, French, Spanish, Portuguese, Vietnamese, Indonesian).
type ScreenModel = (&'static str, &'static [u8], &'static str, fn(char) -> bool);

fn screen_model(wanted: Option<&str>, engine_tag: &str) -> Option<ScreenModel> {
    let w = wanted?.to_ascii_lowercase();
    let have = engine_tag.to_ascii_lowercase();
    let lang = |t: &str| t.split('-').next().unwrap_or("").to_string();
    let trad = |t: &str| t.split('-').any(|x| matches!(x, "hant" | "tw" | "hk" | "mo"));
    if !have.is_empty() && lang(&have) == lang(&w) && (lang(&w) != "zh" || trad(&have) == trad(&w)) {
        return None;
    }
    match lang(&w).as_str() {
        "zh" | "ja" => Some(("PP-OCRv6", LATIN_MODEL, LATIN_DICT, |c: char| c.is_alphanumeric())),
        "ko" => Some(("Korean", KOREAN_MODEL, KOREAN_DICT, is_hangul)),
        "ru" => Some(("Cyrillic", CYRILLIC_MODEL, CYRILLIC_DICT, is_cyrillic)),
        "th" => Some(("Thai", THAI_MODEL, THAI_DICT, is_thai)),
        _ => None,
    }
}

/// Reads screen boxes (not names) with a line model in the game's language: a read Windows OCR gave as a number stays
/// (numbers stay on the fast reader); the rest is cut into lines (screen.rs), each line read by Windows OCR first when
/// that looks like a number, else by the model, the lines joined with " / " as Windows OCR joins them. Reads of a line
/// already seen come from a cache.
struct ScreenReader {
    rec: Recognizer,
    cache: std::collections::HashMap<u64, String>,
    order: std::collections::VecDeque<u64>,
}

impl ScreenReader {
    fn new(bytes: &'static [u8], dict: &str, script: fn(char) -> bool) -> ScreenReader {
        ScreenReader { rec: Recognizer::new(bytes, dict, script), cache: Default::default(), order: Default::default() }
    }

    fn line(&mut self, w: usize, h: usize, grey: &[u8]) -> String {
        let mut key: u64 = 0xcbf2_9ce4_8422_2325;
        for b in (w as u32).to_le_bytes().iter().chain(&(h as u32).to_le_bytes()).chain(grey) {
            key = (key ^ u64::from(*b)).wrapping_mul(0x0100_0000_01b3);
        }
        if let Some(t) = self.cache.get(&key) {
            return t.clone();
        }
        let t = self.rec.text(w, h, grey);
        if self.order.len() >= SCREEN_CACHE {
            if let Some(old) = self.order.pop_front() {
                self.cache.remove(&old);
            }
        }
        self.order.push_back(key);
        self.cache.insert(key, t.clone());
        t
    }

    /// The box's text, line by line: a line English OCR reads as a number across all of its ink (the HP, the xN
    /// counter, a timer, a Battle Data value) as English OCR read it, every other line by the model.
    fn read(&mut self, engine: Option<&OcrEngine>, max_dim: u32, w: u32, h: u32, grey: &[u8]) -> String {
        let (w, h) = (w as usize, h as usize);
        let light = screen::light_on_dark(grey);
        let mut parts = Vec::new();
        for p in screen::pieces(w, h, grey) {
            let (pw, ph, px) = screen::cut(w, grey, &p, light);
            if let Some(engine) = engine {
                // (English OCR leaves out the letters it can't read: "战斗时间 00:05:25" reads "00:05:25", its words
                // only over the number's part of the line)
                let (e, span) = recognise_span(engine, max_dim, pw as u32, ph as u32, &px);
                let (a, b) = screen::ink_span(pw, ph, &px);
                let across = span.is_some_and(|(l, r)| (r - l) >= 0.8 * (b.saturating_sub(a)) as f32);
                if screen::number_like(&e) && across {
                    parts.push(e);
                    continue;
                }
            }
            let t = self.line(pw, ph, &px);
            if !t.is_empty() {
                parts.push(t);
            }
        }
        parts.join(" / ")
    }
}

fn main() -> Result<()> {
    let engine = windows_ocr();
    // the game's language with no Windows OCR for it here: its screens read by aLogs' own model
    let wanted = std::env::var("ALOGS_OCR_LANG").ok().map(|t| t.trim().to_string()).filter(|t| !t.is_empty());
    let engine_tag = language_tag(engine.as_ref());
    let model = screen_model(wanted.as_deref(), &engine_tag);
    let model_name = model.map(|m| m.0);
    let mut screens = model.map(|(_, bytes, dict, script)| ScreenReader::new(bytes, dict, script));
    let max_dim = OcrEngine::MaxImageDimension().unwrap_or(0);
    let mut korean = Recognizer::new(KOREAN_MODEL, KOREAN_DICT, is_hangul);
    let mut latin = Recognizer::new(LATIN_MODEL, LATIN_DICT, |c| c.is_ascii_alphanumeric());
    let mut cyrillic = Recognizer::new(CYRILLIC_MODEL, CYRILLIC_DICT, is_cyrillic);
    let mut input = io::stdin().lock();
    let mut out = BufWriter::new(io::stdout().lock());
    // the language after a tab ("READY\t" with none): the meter warns when it isn't English (alogs-meter's ocrcheck.rs)
    // with a model reading the screens: "READY\t<the game's language>\tmodel:<model>+<Windows OCR's language>", so the
    // meter knows its screens are read in the game's language (alogs-reader's ocr.rs ready_language / ready_engine)
    let ready = match (&model_name, &wanted) {
        (Some(m), Some(w)) => format!("READY\t{w}\tmodel:{m}+{engine_tag}"),
        _ => format!("READY\t{engine_tag}"),
    };
    if writeln!(out, "{ready}").and_then(|_| out.flush()).is_err() { return Ok(()); }
    let mut grey = Vec::new();
    loop {
        // any read error (stdin closed, or a broken request) ends the helper
        let mut magic = [0u8; 4];
        if input.read_exact(&mut magic).is_err() { return Ok(()); }
        let flagged = match &magic { b"OCR1" => false, b"OCR2" => true, _ => return Ok(()) };
        let Ok(count) = read_u32(&mut input) else { return Ok(()) };
        if !flagged {
            // OCR1 (the boss bar's texts): Windows OCR, box by box, as it always was (with the game's language's model
            // for what isn't a number, when Windows has no OCR for that language: ScreenReader)
            for _ in 0..count {
                let (Ok(w), Ok(h)) = (read_u32(&mut input), read_u32(&mut input)) else { return Ok(()) };
                grey.resize(w as usize * h as usize, 0);
                if input.read_exact(&mut grey).is_err() { return Ok(()); }
                let line = match (screens.as_mut(), &engine) {
                    (Some(s), _) => s.read(engine.as_ref(), max_dim, w, h, &grey),
                    (None, Some(engine)) => recognise(engine, max_dim, w, h, &grey),
                    (None, None) => String::new(),
                };
                if writeln!(out, "{line}").is_err() { return Ok(()); }
            }
        } else {
            // OCR2 (a look's name boxes): the whole request first, then each model's boxes on a thread of its own
            let mut boxes = Vec::with_capacity(count as usize);
            for _ in 0..count {
                let mut flags = [0u8; 1];
                if input.read_exact(&mut flags).is_err() { return Ok(()); }
                let (Ok(w), Ok(h)) = (read_u32(&mut input), read_u32(&mut input)) else { return Ok(()) };
                let mut px = vec![0u8; w as usize * h as usize];
                if input.read_exact(&mut px).is_err() { return Ok(()); }
                boxes.push(NameBox { flags: flags[0], w, h, grey: px });
            }
            let models = Models { korean: &mut korean, latin: &mut latin, cyrillic: &mut cyrillic };
            let mut lines = answer(&boxes, engine.as_ref(), max_dim, models);
            // the screen boxes among them (no flag: not a name) read by the game's language's model, as OCR1's
            if let Some(s) = screens.as_mut() {
                for (b, line) in boxes.iter().zip(lines.iter_mut()).filter(|(b, _)| b.flags == 0) {
                    *line = s.read(engine.as_ref(), max_dim, b.w, b.h, &b.grey);
                }
                // Thai player names: no name model reads Thai, so the Thai model reads the name boxes the Latin model
                // reads (flag 4), and a read with Thai letters takes the Latin model's place in the answer
                if model_name == Some("Thai") {
                    for (b, line) in boxes.iter().zip(lines.iter_mut()).filter(|(b, _)| b.flags & 4 != 0) {
                        let t = s.line(b.w as usize, b.h as usize, &b.grey);
                        let mut fields: Vec<String> = line.split('\t').map(str::to_string).collect();
                        if t.chars().any(is_thai) && fields.len() >= 3 {
                            fields[2] = t;
                            *line = fields.join("\t");
                        }
                    }
                }
            }
            for line in lines {
                if writeln!(out, "{line}").is_err() { return Ok(()); }
            }
        }
        if out.flush().is_err() { return Ok(()); }
    }
}

#[cfg(test)]
mod model_tests {
    use super::*;

    /// Every shipped model loads in tract and has one output class per dictionary line, plus the blank and the space.
    #[test]
    fn models_load_and_match_their_dictionaries() {
        for (name, bytes, dict) in [("Thai", THAI_MODEL, THAI_DICT), ("Cyrillic", CYRILLIC_MODEL, CYRILLIC_DICT), ("Korean", KOREAN_MODEL, KOREAN_DICT), ("Latin", LATIN_MODEL, LATIN_DICT)] {
            let mut r = Recognizer::new(bytes, dict, |_| false);
            let classes = r.chars.len();
            let plan = r.plan(384).unwrap_or_else(|e| panic!("{name}: {e:#}"));
            let out = plan.run(tvec!(Tensor::from(tract_ndarray::Array4::<f32>::zeros((1, 3, MODEL_HEIGHT, 384))).into())).unwrap();
            assert_eq!(out[0].shape()[2], classes, "{name}");
        }
    }

    #[test]
    fn screen_models_follow_the_games_language() {
        assert_eq!(screen_model(Some("th-TH"), "en-US").map(|m| m.0), Some("Thai"));
        assert_eq!(screen_model(Some("ja-JP"), "en-US").map(|m| m.0), Some("PP-OCRv6"));
        assert_eq!(screen_model(Some("ja-JP"), "ja"), None);
        assert_eq!(screen_model(Some("zh-TW"), "zh-Hans-CN").map(|m| m.0), Some("PP-OCRv6"));
        assert_eq!(screen_model(Some("ko-KR"), "").map(|m| m.0), Some("Korean"));
        assert_eq!(screen_model(Some("ru-RU"), "en-US").map(|m| m.0), Some("Cyrillic"));
        assert_eq!(screen_model(Some("de-DE"), "en-US"), None);
        assert_eq!(screen_model(None, "en-US"), None);
    }
}
