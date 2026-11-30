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

/// The made-up glyph: a bar, a crossbar and a corner square, in a unit square.
fn glyph(x: f64, y: f64) -> bool {
    ((0.25..0.4).contains(&x) && (0.1..0.9).contains(&y)) || ((0.1..0.9).contains(&x) && (0.45..0.6).contains(&y))
        || ((0.62..0.85).contains(&x) && (0.12..0.32).contains(&y))
}

fn icons(dir: &std::path::Path) -> Icons {
    std::fs::create_dir_all(dir.join("buffs")).unwrap();
    let mut art = Image::new(Mode::Rgba, 32, 32, &[255, 255, 255, 0]);
    for y in 0..32 {
        for x in 0..32 {
            if glyph((x as f64 + 0.5) / 32.0, (y as f64 + 0.5) / 32.0) {
                art.putpixel(x, y, &[255, 255, 255, 255]);
            }
        }
    }
    art.save_png(&dir.join("buffs").join("concert.png")).unwrap();
    let meta = serde_json::json!({ "version": CACHE_VERSION, "heads": {},
        "buffs": { "112": { "name": "Elemental Concerto", "kind": "offering", "icon": "concert" } } });
    std::fs::write(dir.join("icons.json"), meta.to_string()).unwrap();
    Icons::open(dir).expect("the test's icon cache")
}

/// A 1600x900 Party screen: a dark blue see-through panel, the offering's glyph in the circle on the raised
/// (controller) layout.
fn screen() -> Image {
    let (w, h) = (1600.0, 900.0);
    let mut im = Image::new(Mode::Rgb, 1600, 900, &[30, 60, 120]);
    let sy = (h * -0.0352f64).round_ties_even();
    let (x0, y0, x1, y1) = (w * OFFERING.0, h * OFFERING.1 + sy, w * OFFERING.2, h * OFFERING.3 + sy);
    let (bw, bh) = ((x1 - x0) * 0.88, (y1 - y0) * 0.88);
    let (gx, gy) = (x0 + (x1 - x0 - bw) / 2.0, y0 + (y1 - y0 - bh) / 2.0);
    for y in (y0 as usize)..(y1 as usize) {
        for x in (x0 as usize)..(x1 as usize) {
            let (u, v) = ((x as f64 + 0.5 - gx) / bw, (y as f64 + 0.5 - gy) / bh);
            if (0.0..1.0).contains(&u) && (0.0..1.0).contains(&v) && glyph(u, v) {
                im.putpixel(x, y, &[255, 255, 255]);
            }
        }
    }
    im
}

#[test]
fn the_leader_s_offering_is_read_on_the_controller_layout() {
    let data = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("offering-circle");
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
    let im = screen();
    let offering = |m: &Meter| m.party.as_ref().unwrap().get("buff_reads").get("offering").get("name").py_str();
    // the first look only takes the circle's picture; the next one, the same, reads it
    m.party_circle(&im, 100.0, 1600.0, 0.0, 900.0);
    m.party_circle(&im, 100.6, 1600.0, 0.0, 900.0);
    assert_eq!(offering(&m), "Elemental Concerto");
    // the circle covered for a moment (a menu over it): the sure read stays
    let blank = Image::new(Mode::Rgb, 1600, 900, &[30, 60, 120]);
    m.party_circle(&blank, 101.2, 1600.0, 0.0, 900.0);
    m.party_circle(&blank, 101.8, 1600.0, 0.0, 900.0);
    assert_eq!(offering(&m), "Elemental Concerto");
}
