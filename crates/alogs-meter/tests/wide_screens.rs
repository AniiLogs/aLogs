//! Game windows wider than 16:9 (2560x1080, 3440x1440). The game sizes its interface by the window's height and hangs
//! each part of it at an edge of the window, so aLogs has to look for each place from that same edge. The screens here
//! are drawn that way (made-up text), read by the meter's own readers, and compared with the same screen at 16:9: every
//! picture handed to the OCR has to be the same one, pixel by pixel.

use alogs_meter::env::Env;
use alogs_meter::meter::{Args, Frames, Meter, Out, TOP_PART};
use alogs_meter::party_icons::{HUD_EVERY_S, HUD_SIDE, HUD_TEAM};
use alogs_meter::screens::SCREEN_BOXES;
use alogs_meter::skill_uses::SkillUses;
use alogs_pil::{Filter, Image, Mode};
use alogs_pyval::{Value, dict};
use alogs_reader::icons::{CACHE_VERSION, Icons};
use alogs_reader::ocr::Reader;
use indexmap::IndexMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

type BoxF = (f64, f64, f64, f64);
const T: f64 = 1_800_000_000.0;
/// A 16:9 window and a 21:9 one of the same height: the interface is drawn at the same size in both.
const USUAL: (usize, usize) = (1920, 1080);
const WIDE: (usize, usize) = (2560, 1080);

/// The edge of the window a part of the interface hangs at.
#[derive(Clone, Copy, Debug, PartialEq)]
enum At {
    Left,
    Middle,
    Right,
}
use At::{Left, Middle, Right};

/// Where the game draws a place that hangs at this edge: `x` as on a 16:9 picture (0 to 1), in pixels of a `w` x `h` window.
fn drawn_at(at: At, x: f64, (w, h): (usize, usize)) -> f64 {
    let (w, u) = (w as f64, (w as f64).min(h as f64 * 16.0 / 9.0));
    match at {
        Left => u * x,
        Middle => w / 2.0 + u * (x - 0.5),
        Right => w - u * (1.0 - x),
    }
}

/// What a part of a drawn screen looks like.
#[derive(Clone, Copy)]
enum Look {
    /// Light letters on a dark ground, no two places alike.
    Text,
    /// One colour.
    Plain([u8; 3]),
}
use Look::{Plain, Text};

/// A window with these parts of the interface on it, each where the game would draw it, the rest black.
fn screen(size: (usize, usize), parts: &[(At, BoxF, Look)]) -> Image {
    let (w, h) = size;
    let u = (w as f64).min(h as f64 * 16.0 / 9.0);
    let mut im = Image::new(Mode::Rgb, w, h, &[0, 0, 0]);
    let (cw, ch) = ((u * 0.0045) as usize, (h as f64 * 0.011) as usize);
    for &(at, (x0, y0, x1, y1), look) in parts {
        let left = drawn_at(at, 0.0, size).round() as i64;
        let (px0, px1) = ((left + (u * x0) as i64).max(0) as usize, ((left + (u * x1).ceil() as i64) as usize).min(w));
        for y in (h as f64 * y0) as usize..((h as f64 * y1).ceil() as usize).min(h) {
            for x in px0..px1 {
                let rgb = match look {
                    Plain(c) => c,
                    Text => {
                        // (a letter or none in each cell, by the cell's place on the 16:9 picture)
                        let (cx, cy) = ((x as i64 - left) as usize / cw, y / ch);
                        let n = (cx as u32).wrapping_mul(2_654_435_761) ^ (cy as u32).wrapping_mul(40_503).rotate_left(13);
                        if (n ^ (n >> 15)).wrapping_mul(2_246_822_519) >> 30 == 0 { [242, 242, 242] } else { [38, 42, 50] }
                    }
                };
                im.data[(y * w + x) * 3..][..3].copy_from_slice(&rgb);
            }
        }
    }
    im
}

/// What the OCR was given: each picture's name and the picture itself.
type Given = Arc<Mutex<Vec<(String, Image)>>>;

/// An OCR that keeps what it is given and answers with set texts.
struct Keeps(IndexMap<String, String>, Given);
impl Reader for Keeps {
    fn read(&self, images: &IndexMap<String, Image>, _: &IndexMap<String, usize>, _: &IndexMap<String, Image>) -> IndexMap<String, String> {
        self.1.lock().unwrap().extend(images.iter().map(|(k, im)| (k.clone(), im.clone())));
        images.keys().map(|k| (k.clone(), self.0.get(k).cloned().unwrap_or_default())).collect()
    }
    fn cached(&self, _: &IndexMap<String, Image>, _: &IndexMap<String, usize>) -> bool { true }
    fn language(&self) -> Option<String> { Some("en-US".into()) }
    fn started(&self) -> bool { true }
}

struct NoFrames;
impl Frames for NoFrames {
    fn grab(&mut self, _: usize, _: Option<f64>) -> Option<Image> { None }
    fn window(&mut self) -> Option<usize> { None }
}

struct Quiet;
impl Out for Quiet {
    fn out(&mut self, _: &str, _: Value) {}
}

fn texts(pairs: &[(&str, &str)]) -> IndexMap<String, String> {
    pairs.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect()
}

const UID: &str = "302000123456";

/// A meter of a replay (nothing is sent, clicked or held), without the game's font: numbers go to the OCR too.
fn meter(name: &str, answers: &[(&str, &str)]) -> (Meter, Given) {
    let data = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&data);
    std::fs::create_dir_all(&data).unwrap();
    let env = Env::new(data.join("res"), data);
    env.fixed_now.set(Some(T));
    let args = Args { cfg: alogs_protocol::settings::defaults(), duration: 180.0, level: None, boss_id: None, replay: true,
                      no_submit: true, no_debug_frames: true, no_overlay: true, no_auto_click: true, player_log: PathBuf::new() };
    let given = Given::default();
    let mut m = Meter::new(env, args, Box::new(Keeps(texts(answers), given.clone())), None);
    m.uid = Some(UID.into());
    m.font_tried = true;
    m.hold = alogs_capture::input::InputBlock::dry();
    (m, given)
}

/// The game's own art, made up: head pictures of coloured blocks, one a name.
const HEADS: [(&str, &str); 6] = [("101", "Irisalis"), ("102", "Leafy"), ("103", "Somniwing"), ("104", "Turbo"), ("105", "Hexxin"), ("106", "Glacy")];

fn head_art(seed: u32) -> Image {
    let mut im = Image::new(Mode::Rgba, 96, 96, &[0, 0, 0, 255]);
    let mut n: u32 = seed.wrapping_mul(2_654_435_761).wrapping_add(12345);
    let mut cells = [[[0u8; 3]; 8]; 8];
    for v in cells.iter_mut().flatten().flatten() {
        n = n.wrapping_mul(1_103_515_245).wrapping_add(12345);
        *v = (n >> 16) as u8;
    }
    for y in 0..96 {
        for x in 0..96 {
            let c = cells[y / 12][x / 12];
            im.putpixel(x, y, &[c[0], c[1], c[2], 255]);
        }
    }
    im
}

fn with_icons(m: &mut Meter) {
    let dir = m.env.data.join("icons-cache");
    std::fs::create_dir_all(dir.join("heads")).unwrap();
    let mut heads = serde_json::Map::new();
    for (i, (key, name)) in HEADS.iter().enumerate() {
        head_art(i as u32 + 1).save_png(&dir.join("heads").join(format!("{key}.png"))).unwrap();
        heads.insert(key.to_string(), serde_json::Value::String(name.to_string()));
    }
    let meta = serde_json::json!({ "version": CACHE_VERSION, "heads": heads, "buffs": {}, "sim": {} });
    std::fs::write(dir.join("icons.json"), meta.to_string()).unwrap();
    m.icons = Some(Icons::open(&dir).expect("the test's icon cache"));
    m.icons_state = Some("ready".into());
}

/// A head picture (`i` of HEADS) with its middle at this place.
fn paste_head(im: &mut Image, i: usize, at: At, x: f64, y: f64, side: f64) {
    let size = im.size();
    let side = side.round_ties_even() as usize;
    let art = head_art(i as u32 + 1).convert(Mode::Rgb).resize(side, side, Some(Filter::Bilinear));
    let (cx, cy) = (drawn_at(at, x, size), size.1 as f64 * y);
    im.paste(&art, (cx - side as f64 / 2.0).round_ties_even() as i64, (cy - side as f64 / 2.0).round_ties_even() as i64);
}

/// `f` of each item, each on a thread of its own (drawing and preparing the pictures takes most of the time).
fn at_once<T: Send, R: Send>(items: Vec<T>, f: impl Fn(T) -> R + Sync) -> Vec<R> {
    std::thread::scope(|sc| {
        let f = &f;
        let runs: Vec<_> = items.into_iter().map(|i| sc.spawn(move || f(i))).collect();
        runs.into_iter().map(|r| r.join().unwrap()).collect()
    })
}

/// Every picture's name where the two reads differ ("name: 120x40 / 118x40" by size, "name: other pixels").
fn differences(a: &[(String, Image)], b: &[(String, Image)]) -> Vec<String> {
    let mut out = vec![];
    if a.len() != b.len() {
        let names = |v: &[(String, Image)]| v.iter().map(|p| p.0.as_str()).collect::<Vec<_>>().join(" ");
        out.push(format!("other pictures: {} / {}", names(a), names(b)));
    }
    for ((k, x), (l, y)) in a.iter().zip(b) {
        if k != l || x.size() != y.size() {
            out.push(format!("{k}: {:?} / {l}: {:?}", x.size(), y.size()));
        } else if x.data != y.data {
            out.push(format!("{k}: other pixels"));
        }
    }
    out
}

/// One of the game's screens: what the screen read saw of it, what the OCR answers, its parts, and the meter it needs.
struct Shown {
    name: &'static str,
    heads: &'static [(&'static str, &'static str)],
    answers: &'static [(&'static str, &'static str)],
    parts: &'static [(At, BoxF, Look)],
    ready: fn(&mut Meter),
    /// Reads of it, this far apart (s).
    reads: usize,
    /// Pictures the OCR has to be given of it.
    given: &'static [&'static str],
}

fn as_it_is(_: &mut Meter) {}

/// Just after a match: its rank screen counts.
fn after_a_match(m: &mut Meter) {
    m.egg.end_seen = T - 5.0;
}

/// A live meter with this one automation on. (No game window, and the OCR never answers with a button's name: nothing on
/// this PC is held or clicked.)
fn live_with(m: &mut Meter, automation: &str) {
    m.args.replay = false;
    if let Value::Dict(c) = &mut m.args.cfg {
        c.insert("leaderboard".into(), dict([("submit", Value::Bool(true)), ("automation", Value::Bool(true))]));
        c.insert("results".into(), dict([("hold_inputs", Value::Bool(false)), (automation, Value::Bool(true))]));
    }
}

fn presses_next(m: &mut Meter) {
    live_with(m, "egg_auto_next");
}

const YELLOW: Look = Plain([235, 200, 60]);

/// Each edge from the game's own layouts, the Team screen, the Profile and Egg Heist's end screen checked on pictures of
/// 3440x1440 windows.
const SCREENS: [Shown; 14] = [
    Shown { name: "menu", heads: &[("me", "Someone"), ("uid", "UID: 302000123456")], answers: &[("me", "Someone")],
            parts: &[(Right, (0.60, 0.04, 1.0, 0.16), Text)], ready: as_it_is, reads: 1, given: &["me"] },
    Shown { name: "player card", heads: &[("card", "Class 7 | UID: 302000999999")], answers: &[],
            parts: &[(Right, (0.74, 0.20, 1.0, 0.32), Text)], ready: as_it_is, reads: 1, given: &["n"] },
    Shown { name: "profile", heads: &[("h", "Profile")], answers: &[("n", "Someone"), ("u", "Class 7 | UID: 302000123456")],
            parts: &[(Left, (0.0, 0.10, 0.30, 1.0), Text)], ready: as_it_is, reads: 1, given: &["u", "n"] },
    Shown { name: "battle prep", heads: &[("bs", "Best score: 24459 | 15")], answers: &[],
            parts: &[(Left, (0.0, 0.0, 0.32, 0.10), Text), (Right, (0.49, 0.50, 1.0, 0.74), Text), (Right, (0.5125, 0.62, 0.5285, 0.64), YELLOW)],
            ready: as_it_is, reads: 1, given: &["n", "label", "n0", "n1", "n2", "n3"] },
    Shown { name: "Egg Heist rank info", heads: &[("h", "Rank Info")], answers: &[],
            parts: &[(Left, (0.05, 0.15, 0.40, 0.90), Text), (Right, (0.64, 0.0, 1.0, 0.16), Text)],
            ready: as_it_is, reads: 1, given: &["title", "points", "stars", "badge", "season"] },
    Shown { name: "Egg Heist end screen", heads: &[("eh", "Adventure Successful")],
            answers: &[("difficulty", "Hard"), ("mode", "Mode: Egg Heist"), ("time", "11:50"), ("loot", "40,939"), ("defeats", "Defeats: 12"), ("chests", "2/3")],
            parts: &[(Left, (0.0, 0.15, 0.40, 0.90), Text), (Right, (0.80, 0.80, 1.0, 1.0), Text)],
            ready: presses_next, reads: 2, given: &["difficulty", "mode", "time", "goal", "chests", "loot", "defeats", "controller", "keyboard"] },
    Shown { name: "Training Details", heads: &[("td", "Start Training")], answers: &[],
            parts: &[(Left, (0.0, 0.70, 0.32, 1.0), Text), (Right, (0.66, 0.30, 1.0, 1.0), Text)],
            ready: with_icons, reads: 1, given: &["tdtrial", "tdlv", "tdstyle", "tdcp0", "tdcp4"] },
    // these hang in the middle, where they were looked for already
    Shown { name: "party", heads: &[("h", "Party")], answers: &[("n0", "1P Someone"), ("a0", "Irisalis / Lv.60 CP:3578")],
            parts: &[(Middle, (0.05, 0.0, 0.99, 0.75), Text)], ready: as_it_is, reads: 1, given: &["n0", "n3", "a0", "a3", "boss"] },
    Shown { name: "Egg Heist party", heads: &[("h", "Party"), ("ph", "Operation: Egg Heist")], answers: &[("n0", "1P Someone"), ("a0", "Irisalis / Lv.60 CP:3578")],
            parts: &[(Middle, (0.05, 0.0, 0.99, 0.75), Text)], ready: as_it_is, reads: 1, given: &["n0", "n2", "a0", "a2"] },
    Shown { name: "interlink", heads: &[("h", "Holo-Battle Interlink")], answers: &[],
            parts: &[(Middle, (0.15, 0.35, 0.82, 0.60), Text)], ready: as_it_is, reads: 1, given: &["b0", "b1", "b2"] },
    Shown { name: "challenge stats", heads: &[("cs", "Challenge Stats")], answers: &[],
            parts: &[(Middle, (0.28, 0.30, 0.65, 0.44), Text)], ready: as_it_is, reads: 1, given: &["score", "stars"] },
    Shown { name: "result", heads: &[("lbl", "Score Time"), ("cs", "Challenge Complete")], answers: &[],
            parts: &[(Middle, (0.0, 0.0, 1.0, 1.0), Text)], ready: as_it_is, reads: 1, given: &["rating", "score", "time", "name0", "stat3"] },
    Shown { name: "EXP card", heads: &[("pl", "Level 64"), ("pe", "1,234 / 5,678")], answers: &[],
            parts: &[(Middle, (0.43, 0.10, 0.57, 0.30), Text)], ready: as_it_is, reads: 1, given: &["n"] },
    Shown { name: "Egg Heist rank screen", heads: &[("et", "Tap anywhere to continue")], answers: &[],
            parts: &[(Middle, (0.36, 0.18, 0.93, 0.96), Text)], ready: after_a_match, reads: 1, given: &["high", "low"] },
];

fn given_of(s: &Shown, size: (usize, usize)) -> Vec<(String, Image)> {
    let (mut m, given) = meter(&format!("wide-{}-{}x{}", s.name.replace(' ', "-"), size.0, size.1), s.answers);
    (s.ready)(&mut m);
    let im = screen(size, s.parts);
    for i in 0..s.reads {
        m.read_screen(&mut NoFrames, &mut Quiet, &im, T + 0.5 * i as f64, &texts(s.heads));
    }
    std::mem::take(&mut *given.lock().unwrap())
}

#[test]
fn a_wide_window_s_screens_are_read_as_at_16_9() {
    let wrong: Vec<String> = at_once(SCREENS.iter().collect(), |s| {
        let (a, b) = (given_of(s, USUAL), given_of(s, WIDE));
        for k in s.given {
            assert!(a.iter().any(|p| p.0 == *k), "{}: no picture {k} at 16:9 ({:?})", s.name, a.iter().map(|p| &p.0).collect::<Vec<_>>());
        }
        let d = differences(&a, &b);
        if d.is_empty() { None } else { Some(format!("{}: {}", s.name, d.join(", "))) }
    }).into_iter().flatten().collect();
    assert!(wrong.is_empty(), "read somewhere else:\n{}", wrong.join("\n"));
}

/// The screen read's boxes, each with the edge the game hangs it at. By name: a new box needs its edge here too.
const BOX_EDGES: [(&str, At); 19] = [
    ("h", Left), ("cs", Middle), ("ph", Middle), ("bs", Right), ("lbl", Middle), ("cc", Middle), ("me", Right), ("uid", Right), ("eh", Left),
    ("pl", Middle), ("pe", Middle), ("pc", Left), ("pb", Left), ("ep", Middle), ("et", Middle), ("es", Middle), ("sv", Middle), ("td", Right),
    ("card", Right),
];

fn edge_of(name: &str) -> At {
    BOX_EDGES.iter().find(|b| b.0 == name).unwrap_or_else(|| panic!("{name}: which edge does it hang at?")).1
}

#[test]
fn a_wide_window_s_boxes_hold_the_same_picture() {
    at_once(vec![Left, Middle, Right], |edge| {
        // everything this edge has, a little past its boxes (the card's own strip is below)
        let parts: Vec<(At, BoxF, Look)> = SCREEN_BOXES.iter().filter(|b| b.0 != "card" && edge_of(b.0) == edge)
            .map(|b| (edge, (b.3.0 - 0.01, b.3.1 - 0.01, b.3.2 + 0.01, b.3.3 + 0.01), Text)).collect();
        let crops = |size: (usize, usize)| -> Vec<(String, Image)> {
            let (mut m, _) = meter(&format!("wide-boxes-{edge:?}-{}x{}", size.0, size.1), &[]);
            m.screen_crops(&screen(size, &parts), false).into_iter().filter(|c| edge_of(&c.0) == edge).collect()
        };
        let (a, b) = (crops(USUAL), crops(WIDE));
        assert_eq!(a.len(), parts.len(), "every box has its picture: {:?}", a.iter().map(|c| &c.0).collect::<Vec<_>>());
        assert_eq!(differences(&a, &b), Vec::<String>::new(), "{edge:?}");
    });
}

/// Another player's card: its strip is found by its colour, and its box ends where the UID does.
#[test]
fn a_wide_window_s_player_card_is_found() {
    let grey = Plain([131, 132, 148]);
    let mut parts = vec![(Right, (0.745, 0.914, 0.99, 0.955), Plain([210, 213, 222]))];
    parts.extend((0..20).map(|i| (Right, (0.80 + 0.0085 * i as f64, 0.928, 0.804 + 0.0085 * i as f64, 0.941), grey)));
    let card = |size: (usize, usize)| -> Vec<(String, Image)> {
        let (mut m, _) = meter(&format!("wide-card-{}x{}", size.0, size.1), &[]);
        (m.args.replay, m.space) = (false, Some("made-up".into())); // out in the world, by the game's log
        m.screen_crops(&screen(size, &parts), false).into_iter().filter(|c| c.0 == "card").collect()
    };
    let (a, b) = (card(USUAL), card(WIDE));
    assert_eq!(a.len(), 1, "found at 16:9");
    assert_eq!(differences(&a, &b), Vec::<String>::new());
}

/// At 16:9 and narrower nothing moves: all three edges begin at 0, so every box is its share of the window as always.
#[test]
fn a_usual_window_has_one_edge() {
    use alogs_meter::edges::Edge;
    for (w, h) in [(1280.0, 720.0), (1920.0, 1080.0), (2560.0, 1440.0), (3840.0, 2160.0), (1280.0, 800.0), (1920.0, 1200.0), (2560.0, 1600.0), (1600.0, 1200.0)] {
        let u = f64::min(w, h * 16.0 / 9.0);
        assert_eq!((u, [Edge::Left, Edge::Middle, Edge::Right].map(|e| e.x(w, u))), (w, [0.0; 3]), "{w}x{h}");
    }
}

/// Where things were seen on pictures of 3440x1440 windows (by eye, to a few px).
#[test]
fn the_places_seen_at_3440x1440() {
    use alogs_meter::menu::PROFILE_STATS;
    let size = (3440usize, 1440usize);
    let u = 2560.0;
    // text: inside the box that is read
    let title = |name: &str| SCREEN_BOXES.iter().find(|b| b.0 == name).map(|b| (b.2.x(3440.0, u) + u * b.3.0, b.2.x(3440.0, u) + u * b.3.2)).unwrap();
    for (what, (x0, x1), (seen0, seen1)) in [("the Team screen's title", title("h"), (185.0, 293.0)), ("Egg Heist's end title", title("eh"), (81.0, 1075.0)),
        ("a Profile's first number", (u * PROFILE_STATS[0].1.0, u * PROFILE_STATS[0].1.2), (324.0, 334.0)),
        ("a Profile's second number", (u * PROFILE_STATS[1].1.0, u * PROFILE_STATS[1].1.2), (646.0, 656.0))]
    {
        assert!(x0 < seen0 && seen1 < x1, "{what}: read from {x0} to {x1}, seen from {seen0} to {seen1}");
    }
    // the skill circles' middles
    let parts = SkillUses::parts(size, TOP_PART);
    for (i, (x, y)) in [(1, (3311.0, 468.0)), (3, (3311.0, 758.0)), (4, (3265.0, 1228.0))] {
        let p = parts[i];
        let (cx, cy) = ((p.0 + p.2) / 2.0 * 3440.0, (p.1 + p.3) / 2.0 * 1440.0);
        assert!((cx - x).abs() < 5.0 && (cy - y).abs() < 5.0, "circle {i}: looked for at {cx}, {cy}, seen at {x}, {y}");
    }
    assert!((drawn_at(Right, HUD_TEAM.0, size) - 3238.0).abs() < 5.0, "the team's portraits");
}

#[test]
fn a_wide_window_s_skill_circles_are_as_at_16_9() {
    for (usual, wide) in [(USUAL, WIDE), ((2560, 1440), (3440, 1440))] {
        let px = |size: (usize, usize)| -> Vec<(f64, f64, f64, f64)> {
            let u = usual.0 as f64;
            let from_right = |x: f64| u - (1.0 - x) * size.0 as f64; // (on the 16:9 picture at the right edge)
            SkillUses::parts(size, TOP_PART)[1..].iter().map(|p| (from_right(p.0), p.1, from_right(p.2), p.3)).collect()
        };
        for (a, b) in px(usual).iter().zip(px(wide)) {
            assert!((a.0 - b.0).abs() < 1e-6 && (a.2 - b.2).abs() < 1e-6 && (a.1, a.3) == (b.1, b.3), "{a:?} / {b:?}");
        }
    }
}

/// A slot of your own team left blank on the Party screen is filled from the portraits at the fight's right side.
#[test]
fn a_wide_window_s_team_portraits_are_named() {
    for size in [USUAL, WIDE] {
        let (mut m, _) = meter(&format!("wide-team-{}x{}", size.0, size.1), &[]);
        with_icons(&mut m);
        m.party = Some(dict([("members", Value::List(vec![dict([("slot", Value::Int(0)), ("name", Value::Str("Someone".into())), ("self", Value::Bool(true)), ("aniimo", Value::Str("Glacy".into()))])])),
            ("teams", Value::List(vec![Value::None; 4]))]));
        let mut im = screen(size, &[]);
        let u = f64::min(size.0 as f64, size.1 as f64 * 16.0 / 9.0);
        for (i, y) in HUD_TEAM.1.into_iter().enumerate() {
            paste_head(&mut im, i, Right, HUD_TEAM.0, y, HUD_SIDE * u);
        }
        for look in 0..2 {
            m.fight_team(&im, T + HUD_EVERY_S * f64::from(look), u, size.1 as f64);
        }
        let team: Vec<String> = m.party.as_ref().unwrap().get("teams").as_list().unwrap()[0].as_list().map(|t| t.iter().map(Value::py_str).collect()).unwrap_or_default();
        assert_eq!(team, ["Irisalis", "Leafy", "Somniwing"], "{}x{}", size.0, size.1);
    }
}

/// The Sim's level counter (top left) and the exit gate's button (right): the counter names the last level, then the
/// button is looked for in the same look.
#[test]
fn a_wide_window_s_sim_gate_is_watched() {
    let parts = [(Left, (0.0, 0.0, 0.25, 0.10), Text), (Right, (0.45, 0.35, 0.95, 0.70), Text), (Right, (0.58, 0.50, 0.82, 0.57), Plain([70, 75, 95]))];
    let look = |size: (usize, usize)| -> Vec<(String, Image)> {
        let (mut m, given) = meter(&format!("wide-gate-{}x{}", size.0, size.1), &[("l", "16/16")]);
        live_with(&mut m, "sim_gate");
        (m.holosim_space, m.hwnd) = (true, Some(1));
        let im = screen(size, &parts);
        m.sim_gate(&im, T, true);
        assert!(m.sim.ctl.is_none(), "watched, nothing taken");
        let mut out = std::mem::take(&mut *given.lock().unwrap());
        out.push(("the level record's counter".into(), m.stage_counter_crop(&im).expect("the counter's box")));
        out
    };
    let (a, b) = (look(USUAL), look(WIDE));
    assert_eq!(a.iter().map(|p| p.0.as_str()).collect::<Vec<_>>(), ["l", "b", "the level record's counter"], "both looked at");
    assert_eq!(differences(&a, &b), Vec::<String>::new());
}

/// A look that copies only the boxes copies them where they are.
#[test]
fn a_wide_window_s_picture_parts_hold_every_box() {
    for size in [(1920usize, 1080usize), (1920, 1200), (2560, 1080), (3440, 1440)] {
        let (mut m, _) = meter(&format!("wide-parts-{}x{}", size.0, size.1), &[]);
        m.frame_size = size;
        let parts = m.screen_parts(T).unwrap();
        let (w, h) = (size.0 as f64, size.1 as f64);
        for (name, _, _, (x0, y0, x1, y1)) in SCREEN_BOXES {
            let at = edge_of(name);
            let (a, b) = (drawn_at(at, x0, size) / w, drawn_at(at, x1, size) / w);
            assert!(parts.iter().any(|p| p.0 <= a && p.1 <= y0 && b <= p.2 && y1 <= p.3), "{name} at {w}x{h}");
        }
    }
}
