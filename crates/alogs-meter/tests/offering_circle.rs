//! The leader's Special Offering read off the Party screen's circle on the controller layout: the panel sits higher
//! and its spot left of the circle holds the LS prompt (dark), which once kept the circle from ever being read. A
//! made-up icon and screen.

use alogs_meter::env::Env;
use alogs_meter::meter::{Args, Meter};
use alogs_meter::party_icons::OFFERING;
use alogs_pil::{Image, Mode};
use alogs_pyval::Value;
use alogs_reader::icons::{CACHE_VERSION, Icons};
use alogs_reader::ocr::Reader;
use indexmap::IndexMap;
use std::path::PathBuf;

struct NoOcr;
impl Reader for NoOcr {
    fn read(&self, images: &IndexMap<String, Image>, _: &IndexMap<String, usize>, _: &IndexMap<String, Image>) -> IndexMap<String, String> {
        images.keys().map(|k| (k.clone(), String::new())).collect()
    }
    fn cached(&self, _: &IndexMap<String, Image>, _: &IndexMap<String, usize>) -> bool { true }
    fn language(&self) -> Option<String> { Some("en-US".into()) }
    fn started(&self) -> bool { true }
}

type Glyph = fn(f64, f64) -> bool;

/// The made-up glyph: a bar, a crossbar and a corner square, in a unit square.
fn glyph(x: f64, y: f64) -> bool {
    ((0.25..0.4).contains(&x) && (0.1..0.9).contains(&y)) || ((0.1..0.9).contains(&x) && (0.45..0.6).contains(&y))
        || ((0.62..0.85).contains(&x) && (0.12..0.32).contains(&y))
}

/// Another offering's glyph: two posts under a lintel.
fn gate(x: f64, y: f64) -> bool {
    (((0.15..0.3).contains(&x) || (0.7..0.85).contains(&x)) && (0.1..0.9).contains(&y)) || ((0.15..0.85).contains(&x) && (0.1..0.25).contains(&y))
}

fn icons(dir: &std::path::Path) -> Icons {
    std::fs::create_dir_all(dir.join("buffs")).unwrap();
    for (name, g) in [("concert", glyph as Glyph), ("gate", gate)] {
        let mut art = Image::new(Mode::Rgba, 32, 32, &[255, 255, 255, 0]);
        for y in 0..32 {
            for x in 0..32 {
                if g((x as f64 + 0.5) / 32.0, (y as f64 + 0.5) / 32.0) {
                    art.putpixel(x, y, &[255, 255, 255, 255]);
                }
            }
        }
        art.save_png(&dir.join("buffs").join(format!("{name}.png"))).unwrap();
    }
    let meta = serde_json::json!({ "version": CACHE_VERSION, "heads": {},
        "buffs": { "112": { "name": "Elemental Concerto", "kind": "offering", "icon": "concert" },
                   "113": { "name": "Open Gate", "kind": "offering", "icon": "gate" } } });
    std::fs::write(dir.join("icons.json"), meta.to_string()).unwrap();
    Icons::open(dir).expect("the test's icon cache")
}

/// A 1600x900 Party screen: a dark blue see-through panel, an offering's glyph in the circle on the raised
/// (controller) layout. `look` > 0 shows what moves behind the panel: its tint shifts and a figure's shape (warm,
/// dim) walks across the circle's empty lower part, a different place each look.
fn screen_of(g: Glyph, look: usize) -> Image {
    let (w, h) = (1600.0, 900.0);
    let mut im = Image::new(Mode::Rgb, 1600, 900, &[30, 60, 120]);
    let sy = (h * -0.0352f64).round_ties_even();
    let (x0, y0, x1, y1) = (w * OFFERING.0, h * OFFERING.1 + sy, w * OFFERING.2, h * OFFERING.3 + sy);
    let (bw, bh) = ((x1 - x0) * 0.88, (y1 - y0) * 0.88);
    let (gx, gy) = (x0 + (x1 - x0 - bw) / 2.0, y0 + (y1 - y0 - bh) / 2.0);
    let k = look as f64;
    let tint = [30 + (look * 13 % 40) as u8, 60 + (look * 7 % 25) as u8, 120 + (look * 11 % 30) as u8];
    let walker = 0.45 + 0.1 * (look % 4) as f64;
    for y in (y0 as usize)..(y1 as usize) {
        for x in (x0 as usize)..(x1 as usize) {
            let (u, v) = ((x as f64 + 0.5 - gx) / bw, (y as f64 + 0.5 - gy) / bh);
            if (0.0..1.0).contains(&u) && (0.0..1.0).contains(&v) && g(u, v) {
                im.putpixel(x, y, &[255, 255, 255]);
            } else if look > 0 && (walker..walker + 0.22).contains(&u) && (0.66 + 0.02 * (k % 3.0)..0.97).contains(&v) {
                im.putpixel(x, y, &[170, 110, 60]);
            } else if look > 0 {
                im.putpixel(x, y, &tint);
            }
        }
    }
    im
}

fn screen() -> Image {
    screen_of(glyph, 0)
}

fn meter(name: &str) -> Meter {
    let data = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&data);
    std::fs::create_dir_all(&data).unwrap();
    let env = Env::new(data.join("res"), data.clone());
    env.fixed_now.set(Some(1_800_000_000.0));
    let args = Args { cfg: alogs_protocol::settings::defaults(), duration: 180.0, level: None, boss_id: None, replay: true,
                      no_submit: true, no_debug_frames: true, no_overlay: true, no_auto_click: true, player_log: PathBuf::new() };
    let mut m = Meter::new(env, args, Box::new(NoOcr), None);
    m.icons = Some(icons(&data.join("icons-cache")));
    m.icons_state = Some("ready".into());
    m.party = Some(alogs_pyval::dict([("members", Value::List(vec![]))]));
    m
}

fn offering(m: &Meter) -> String {
    let o = m.party.as_ref().unwrap().get("buff_reads").get("offering");
    if o.truthy() { o.get("name").py_str() } else { String::new() }
}

#[test]
fn the_leader_s_offering_is_read_on_the_controller_layout() {
    let mut m = meter("offering-circle");
    let im = screen();
    // the first read waits; the next one, agreeing, is taken
    m.party_circle(&im, 100.0, 1600.0, 0.0, 900.0);
    m.party_circle(&im, 100.6, 1600.0, 0.0, 900.0);
    assert_eq!(offering(&m), "Elemental Concerto");
    // the circle covered for a moment (a menu over it): the sure read stays
    let blank = Image::new(Mode::Rgb, 1600, 900, &[30, 60, 120]);
    m.party_circle(&blank, 101.2, 1600.0, 0.0, 900.0);
    m.party_circle(&blank, 101.8, 1600.0, 0.0, 900.0);
    assert_eq!(offering(&m), "Elemental Concerto");
}

#[test]
fn the_offering_is_read_while_the_characters_behind_the_panel_move() {
    let mut m = meter("offering-circle-moving");
    // no two looks show the same picture, but each reads the same offering
    m.party_circle(&screen_of(glyph, 1), 100.0, 1600.0, 0.0, 900.0);
    assert_eq!(offering(&m), "", "one read is not sure yet");
    m.party_circle(&screen_of(glyph, 2), 100.6, 1600.0, 0.0, 900.0);
    assert_eq!(offering(&m), "Elemental Concerto");
}

#[test]
fn a_seat_change_drops_the_offering_and_the_same_circle_is_read_again() {
    let mut m = meter("offering-circle-lobby");
    let im = screen();
    m.party_circle(&im, 100.0, 1600.0, 0.0, 900.0);
    m.party_circle(&im, 100.6, 1600.0, 0.0, 900.0);
    assert_eq!(offering(&m), "Elemental Concerto");
    // a sure read in hand: the same circle is not read again
    m.party_circle(&im, 101.2, 1600.0, 0.0, 900.0);
    assert_eq!(offering(&m), "Elemental Concerto");
    // another lobby (party.rs builds a new party without buffs, buff_reads or the waiting read); the circle looks
    // just like the one read last, and is read again at once
    m.party = Some(alogs_pyval::dict([("members", Value::List(vec![]))]));
    m.party_circle(&im, 101.8, 1600.0, 0.0, 900.0);
    assert_eq!(offering(&m), "");
    m.party_circle(&im, 102.4, 1600.0, 0.0, 900.0);
    assert_eq!(offering(&m), "Elemental Concerto");
}

#[test]
fn reads_of_different_offerings_settle_only_once_two_agree() {
    let mut m = meter("offering-circle-disagree");
    let looks: [(Glyph, f64); 3] = [(glyph, 100.0), (gate, 100.6), (glyph, 101.2)];
    for (i, (g, at)) in looks.into_iter().enumerate() {
        m.party_circle(&screen_of(g, i + 1), at, 1600.0, 0.0, 900.0);
        assert_eq!(offering(&m), "", "look {i}: no two reads in a row agreed");
    }
    m.party_circle(&screen_of(glyph, 4), 101.8, 1600.0, 0.0, 900.0);
    assert_eq!(offering(&m), "Elemental Concerto");
    // the leader picks another: one read of it is not enough, two are
    m.party_circle(&screen_of(gate, 5), 105.0, 1600.0, 0.0, 900.0);
    assert_eq!(offering(&m), "Elemental Concerto");
    m.party_circle(&screen_of(gate, 6), 105.6, 1600.0, 0.0, 900.0);
    assert_eq!(offering(&m), "Open Gate");
}

#[test]
fn a_blank_look_between_two_reads_keeps_the_row() {
    let mut m = meter("offering-circle-blank");
    let blank = Image::new(Mode::Rgb, 1600, 900, &[30, 60, 120]);
    m.party_circle(&screen_of(glyph, 1), 100.0, 1600.0, 0.0, 900.0);
    m.party_circle(&blank, 100.6, 1600.0, 0.0, 900.0);
    assert_eq!(offering(&m), "");
    m.party_circle(&screen_of(glyph, 2), 101.2, 1600.0, 0.0, 900.0);
    assert_eq!(offering(&m), "Elemental Concerto");
    m.party_circle(&blank, 105.0, 1600.0, 0.0, 900.0);
    assert_eq!(offering(&m), "Elemental Concerto", "a look that reads nothing keeps the sure read");
}