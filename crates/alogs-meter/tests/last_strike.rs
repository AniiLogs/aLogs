//! Battle Data's "Last Strike" stamp, which says who landed the last hit: found by its look on the card that has it, in
//! both layouts and at every size, and sent as `lastStrike` with that one player. Drawn cards, made-up names.

use alogs_gamelog::FixedClock;
use alogs_meter::env::Env;
use alogs_meter::fights::Fight;
use alogs_meter::meter::{Args, Frames, Meter, Out};
use alogs_meter::payloads::run_payload;
use alogs_meter::results::BD_LAYOUTS;
use alogs_meter::results_parse::{Votes, last_strike, vote_last_strike};
use alogs_pil::draw::{polygon, rectangle};
use alogs_pil::{Filter, Image, Mode};
use alogs_pyval::{Value, dict};
use alogs_reader::boss::Schedule;
use alogs_reader::ocr::Reader;
use indexmap::IndexMap;
use std::path::PathBuf;

const T: f64 = 1_800_000_000.0;
const W: f64 = 1920.0;
const H: f64 = 1080.0;
/// The award's tab in the colours the game has for it: damage, BREAK, healing, damage taken, support.
const TABS: [[u8; 3]; 5] = [[255, 214, 152], [184, 242, 254], [203, 255, 131], [198, 205, 233], [255, 250, 150]];

/// Something more on card i.
#[derive(Clone, Copy)]
enum On {
    /// The stamp, this much of it (1: all there).
    Stamp(usize, f64),
    /// A plain red field with white bars where the stamp would be.
    Red(usize),
    /// White letters there and no glow.
    Letters(usize),
    /// A dark line of text over the card's top, as the game's notices lie over it.
    Notice(usize),
}
use On::{Letters, Notice, Red, Stamp};

/// Where (x, y) of card i of n is: 4800ths of the width from its centre, 2700ths of the height up from its middle.
fn px(i: usize, n: usize, dy: f64, x: f64, y: f64) -> (f64, f64) {
    (W * (0.5 + (i as f64 - (n as f64 - 1.0) / 2.0) * 0.1943 + x / 4800.0), H * (0.5358 + dy - y / 2700.0))
}

/// Battle Data with n cards, card i with the award colour `tabs[i]`.
fn screen(n: usize, dy: f64, tabs: &[usize], on: &[On]) -> Image {
    let mut im = Image::new(Mode::Rgb, W as usize, H as usize, &[60, 50, 62]);
    for i in 0..n {
        let bar = |im: &mut Image, (x0, y0, x1, y1): (f64, f64, f64, f64), c: &[u8]| {
            let ((ax, ay), (bx, by)) = (px(i, n, dy, x0, y1), px(i, n, dy, x1, y0));
            rectangle(im, (ax, ay, bx, by), c);
        };
        let c = W * (0.5 + (i as f64 - (n as f64 - 1.0) / 2.0) * 0.1943);
        let tab = TABS[tabs[i % tabs.len()]];
        rectangle(&mut im, (c - W * 0.1663 / 2.0, H * (0.3043 + dy), c + W * 0.1663 / 2.0, H * (0.7468 + dy)), &[225, 228, 238]);
        bar(&mut im, (-399.0, 440.0, 399.0, 625.0), &tab.map(|v| (v as f64 * 0.85) as u8));
        bar(&mut im, (-320.0, 468.0, 320.0, 592.0), &tab);
        // (the award's own words)
        for k in 0..8 {
            bar(&mut im, (-200.0 + 50.0 * k as f64, 500.0, -175.0 + 50.0 * k as f64, 545.0), &[150, 85, 50]);
        }
    }
    let (sin, cos) = 10f64.to_radians().sin_cos();
    for &o in on {
        let (Stamp(i, _) | Red(i) | Letters(i) | Notice(i)) = o;
        let (x0, y0) = px(i, n, dy, -430.0, 800.0);
        let (x1, y1) = px(i, n, dy, 600.0, 420.0);
        for y in y0 as usize..y1 as usize {
            for x in x0 as usize..(x1 as usize).min(W as usize) {
                let (ux, uy) = ((x as f64 - px(i, n, dy, 0.0, 0.0).0) * 2.5, (px(i, n, dy, 0.0, 0.0).1 - y as f64) * 2.5);
                let p = im.px_mut(x, y);
                // how far from the glow's middle, 1 at its edge
                let (gx, gy) = ((ux - 179.0) / 480.0, (uy - 642.0) / 190.0);
                let a = (1.0 - gx.hypot(gy)).max(0.0) * 0.5;
                match o {
                    Stamp(_, all) => {
                        for (v, add) in p.iter_mut().zip([255.0, -35.0, -255.0]) {
                            *v = (*v as f64 + a * all * add).clamp(0.0, 255.0) as u8;
                        }
                    }
                    Red(_) if a > 0.0 => p.copy_from_slice(&[215, 40, 30]),
                    Notice(_) if (560.0..680.0).contains(&uy) => p.iter_mut().for_each(|v| *v /= 3),
                    _ => {}
                }
            }
        }
        // the letters: upright strokes on a line that leans down to the right
        if let Stamp(..) | Letters(_) | Red(_) = o {
            let all = if let Stamp(_, all) = o { all } else { 1.0 };
            for k in 0..14 {
                let (a, b) = (-490.0 + 35.0 * k as f64, -476.0 + 35.0 * k as f64);
                let at = |x: f64, y: f64| px(i, n, dy, 414.0 + x * cos + y * sin, 505.0 - x * sin + y * cos);
                if all >= 1.0 {
                    polygon(&mut im, &[at(a, 74.0), at(a, 143.0), at(b, 143.0), at(b, 74.0)], &[255, 246, 205]);
                }
            }
        }
    }
    im
}

fn stamps(im: &Image, n: usize) -> Vec<(bool, bool)> {
    let h = im.height as f64;
    let u = (im.width as f64).min(h * 16.0 / 9.0);
    let ux = (im.width as f64 - u) / 2.0;
    let dy = Meter::bd_cards_in_place(im, u, ux, h, n).expect("cards at rest");
    Meter::bd_stamps(im, u, ux, h, n, dy)
}

/// Two looks at one picture: the cards settled on.
fn owners(im: &Image, n: usize) -> Vec<usize> {
    let (mut v, s) = (Votes::new(), stamps(im, n));
    vote_last_strike(&mut v, &s);
    assert!(last_strike(&v, n).is_empty(), "one look is not enough");
    vote_last_strike(&mut v, &s);
    last_strike(&v, n)
}

/// The one card settled on.
fn owner(im: &Image, n: usize) -> Option<usize> {
    let all = owners(im, n);
    assert!(all.len() <= 1, "{all:?}");
    all.first().copied()
}

#[test]
fn the_stamp_is_found_on_each_card_in_both_layouts() {
    for dy in BD_LAYOUTS {
        for n in 1..=4 {
            for i in 0..n {
                // with every award's colour under it
                for t in 0..TABS.len() {
                    assert_eq!(owner(&screen(n, dy, &[t, (t + 1) % 5], &[Stamp(i, 1.0)]), n), Some(i), "card {i} of {n}, colour {t}, layout {dy}");
                }
            }
        }
    }
}

#[test]
fn the_stamp_is_found_at_every_size_and_in_a_wide_window() {
    for dy in BD_LAYOUTS {
        let im = screen(4, dy, &[0, 1, 2, 3], &[Stamp(3, 1.0)]);
        for h in [720, 1440, 2160] {
            assert_eq!(owner(&im.resize(h * 16 / 9, h, Some(Filter::Lanczos)), 4), Some(3), "{h}p");
        }
        let mut wide = Image::new(Mode::Rgb, 2560, 1080, &[60, 50, 62]);
        wide.paste(&im, 320, 0);
        assert_eq!(owner(&wide, 4), Some(3), "21:9");
    }
}

#[test]
fn nothing_else_is_taken_for_the_stamp() {
    for dy in BD_LAYOUTS {
        for t in 0..TABS.len() {
            let look = |on: &[On]| owner(&screen(4, dy, &[t], on), 4);
            assert_eq!(look(&[]), None, "none, colour {t}");
            assert_eq!(look(&[Red(1)]), None, "something red, colour {t}");
            assert_eq!(look(&[Letters(1)]), None, "letters without the glow, colour {t}");
            assert_eq!(look(&[Notice(1), Notice(2)]), None, "a notice over the cards, colour {t}");
            assert_eq!(look(&[Stamp(1, 0.3)]), None, "only fading in, colour {t}");
            // (a run with two bosses: two players can have it)
            assert_eq!(owners(&screen(4, dy, &[t], &[Stamp(0, 1.0), Stamp(2, 1.0)]), 4), [0, 2], "two stamps, colour {t}");
            // (and beside the real one they change nothing)
            assert_eq!(look(&[Stamp(3, 1.0), Red(1)]), Some(3), "beside something red, colour {t}");
        }
    }
}

#[test]
fn each_card_counts_for_itself_and_two_have_it_at_most() {
    let look = |lit: &[usize], n: usize| (0..n).map(|i| (lit.contains(&i), lit.contains(&i))).collect::<Vec<_>>();
    let settled = |looks: &[Vec<(bool, bool)>]| {
        let mut v = Votes::new();
        looks.iter().for_each(|l| vote_last_strike(&mut v, l));
        last_strike(&v, 4)
    };
    let none: [usize; 0] = [];
    assert_eq!(settled(&[look(&[], 4), look(&[2], 4), look(&[2], 4), look(&[], 4)]), [2], "a look without it says nothing");
    assert_eq!(settled(&[look(&[2], 4), look(&[2], 4), look(&[1], 4)]), [2], "one look at another card isn't enough");
    assert_eq!(settled(&[look(&[2], 4), look(&[1, 2], 4), look(&[1, 2], 4)]), [1, 2], "two bosses, the second stamp a little later");
    assert_eq!(settled(&[look(&[0, 1, 2], 4), look(&[0, 1, 2], 4)]), none, "never three");
    assert_eq!(settled(&[look(&[2], 3), look(&[2], 3)]), none, "seen on three cards, and there are four");
    assert_eq!(settled(&[vec![(false, false), (true, false)], vec![(false, false), (true, false)]]), none, "the glow alone");
}

struct Blank;
impl Reader for Blank {
    fn read(&self, images: &IndexMap<String, Image>, _: &IndexMap<String, usize>, _: &IndexMap<String, Image>) -> IndexMap<String, String> {
        images.keys().map(|k| (k.clone(), if k == "d" { "Average DPS / 11 / BREAK Value / 12 / Damage Taken / 13 / Heal Amount / 14 / Average DPS / 21 / BREAK Value / 22 / Damage Taken / 23 / Heal Amount / 24".into() } else { String::new() })).collect()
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

/// The run's file after these looks at the page, half a second apart.
fn after(name: &str, looks: &[Image]) -> Value {
    let data = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&data);
    std::fs::create_dir_all(data.join("logs").join("fights")).unwrap();
    let args = Args { cfg: alogs_protocol::settings::defaults(), duration: 180.0, level: None, boss_id: None, replay: true,
                      no_submit: true, no_debug_frames: true, no_overlay: true, no_auto_click: true, player_log: PathBuf::new() };
    let mut m = Meter::new(Env::new(data.join("res"), data), args, Box::new(Blank), None);
    m.font_tried = true;
    let mut row = alogs_reader::boss::Row::new();
    row.insert("puppetId".into(), "2101".into());
    m.env.fixed_now.set(Some(T));
    let mut f = Fight::new(&m.env, "Made-up Boss", 50, row, 100_000, true, false, None, None);
    f.csv_name = "fight_a".into();
    m.last_fight = Some((f, T));
    for (k, im) in looks.iter().enumerate() {
        let now = T + 1.0 + 0.5 * k as f64;
        m.env.fixed_now.set(Some(now));
        m.battle_data(&mut NoFrames, &mut Quiet, im, now, W, 0.0, H, "Battle Data");
    }
    Value::json_loads(&std::fs::read_to_string(m.run_path("fight_a")).unwrap()).unwrap()
}

#[test]
fn the_card_read_on_the_page_keeps_it_in_the_runs_file() {
    let (bare, stamped) = (screen(2, 0.0, &[0, 1], &[]), screen(2, 0.0, &[0, 1], &[Stamp(1, 1.0)]));
    let marks = |s: &Value| s.get("battle_data").get("players").as_list().unwrap().iter().map(|c| c.get("last_strike").repr()).collect::<Vec<_>>();
    let s = after("strike-page", &[bare.clone(), stamped.clone(), stamped.clone()]);
    assert_eq!(marks(&s), ["None", "True"], "{}", s.json_dumps());
    assert_eq!(s.get("battle_data").get("players").as_list().unwrap()[1].get("avg_dps").as_i64(), Some(21));
    assert_eq!(marks(&after("strike-once", &[bare.clone(), stamped])), ["None", "None"], "one look");
    let both = screen(2, 0.0, &[0, 1], &[Stamp(0, 1.0), Stamp(1, 1.0)]);
    assert_eq!(marks(&after("strike-both", &[bare.clone(), both.clone(), both])), ["True", "True"], "two bosses");
    let none = after("strike-none", &[bare.clone(), bare.clone(), bare]);
    assert!(!none.json_dumps().contains("last_strike"), "no field without a stamp");
}

/// The players sent for a run with these result-screen names and these cards (name, has the stamp).
fn sent(players: &[&str], cards: &[(&str, bool)]) -> Vec<Value> {
    let result: Vec<Value> = players.iter().enumerate().map(|(i, n)| dict([("slot", Value::Int(i as i64)), ("name", (*n).into()), ("stat", "Dealt the Last Strike".into())])).collect();
    let cards: Vec<Value> = cards
        .iter()
        .enumerate()
        .map(|(i, (n, strike))| {
            let mut c = dict([("slot", Value::Int(i as i64)), ("name", (*n).into()), ("avg_dps", Value::Int(100 + i as i64))]);
            if let (true, Value::Dict(d)) = (*strike, &mut c) {
                d.insert("last_strike".into(), Value::Bool(true));
            }
            c
        })
        .collect();
    let run = dict([("puppetId", "2101".into()), ("result", dict([("players", Value::List(result))])), ("battle_data", dict([("players", Value::List(cards))]))]);
    let sched = Schedule::new(PathBuf::from("none.json"));
    run_payload(&run, &"1".into(), &sched, &FixedClock(T)).get("players").as_list().cloned().unwrap()
}

#[test]
fn it_is_sent_with_its_player_only() {
    let has = |p: &[Value]| p.iter().map(|p| p.as_dict().unwrap().get_str("lastStrike").map(Value::repr)).collect::<Vec<_>>();
    let yes = Some("True".to_string());
    let p = sent(&["Ann", "Bea", "Cid"], &[("Ann", false), ("Bea", true), ("Cid", false)]);
    assert_eq!(has(&p), [None, yes.clone(), None]);
    // the award of the same name is another thing and stays as it is
    assert!(p.iter().all(|p| p.get("stat").py_str() == "Dealt the Last Strike"));
    assert_eq!(has(&sent(&["Ann", "Bea"], &[("Ann", false), ("Bea", false)])), [None, None]);
    // Bea left early: two cards for three players, each its own player's by name
    let p = sent(&["Ann", "Bea", "Cid"], &[("Ann", false), ("Cid", true)]);
    assert_eq!(has(&p), [None, None, yes]);
    assert_eq!(p[2].get("avgDps").as_i64(), Some(101), "as its numbers are");
    // a card whose name fits nobody: whose it is isn't certain
    assert_eq!(has(&sent(&["Ann", "Bea", "Cid"], &[("Ann", false), ("Zed", true)])), [None, None, None]);
    assert_eq!(has(&sent(&["Ann", "Bea", "Bea"], &[("Ann", false), ("Bea", true)])), [None, None, None], "two of one name");
    assert_eq!(has(&sent(&["Ann", "", "Cid"], &[("Ann", false), ("", true)])), [None, None, None], "no name");
}
