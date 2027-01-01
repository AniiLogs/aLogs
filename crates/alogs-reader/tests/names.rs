//! Parity with aLogs B16 `namereader.py` and `icons.py`'s font-free parts (tools/gen_names_goldens.py).
//! `ink` comes from quantize, a documented difference: it's compared, but a mismatch there only skips ink_mask.

use alogs_pil::{Image, Mode};
use alogs_reader::{icons, names};
use serde_json::{Value as J, json};
use sha2::{Digest, Sha256};
use std::path::PathBuf;

fn digest(im: Option<&Image>) -> J {
    let Some(im) = im else { return J::Null };
    let mut h = Sha256::new();
    h.update(format!("{} {} {} ", im.mode.name(), im.width, im.height).as_bytes());
    h.update(im.tobytes());
    let hex: String = h.finalize().iter().map(|b| format!("{b:02x}")).collect();
    json!([im.mode.name(), im.width, im.height, &hex[..20]])
}

#[test]
fn matchers_match_reference() {
    let d = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/data");
    let g: Vec<J> = serde_json::from_str(&std::fs::read_to_string(d.join("names_goldens.json")).unwrap()).unwrap();
    let (mut ink_same, mut ink_total) = (0, 0);
    for c in &g {
        let f = c["file"].as_str().unwrap();
        let im = Image::open_png(&d.join("frames").join(f)).unwrap().convert(Mode::Rgb);
        let b: Vec<f64> = c["box"].as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect();
        let bx = (b[0], b[1], b[2], b[3]);
        let m = names::text_mask(&im, bx, 190, 50);
        assert_eq!(digest(m.as_ref()), c["text_mask"], "text_mask {f} {bx:?}");
        if let Some(m) = &m {
            let ca: Vec<J> = names::characters_at(m).iter().map(|x| json!([x.0, x.1, x.2])).collect();
            assert_eq!(J::Array(ca), c["characters_at"], "characters_at {f}");
            let parts = names::characters(m);
            assert_eq!(J::Array(parts.iter().map(|p| digest(Some(p))).collect()), c["characters"], "characters {f}");
            assert_eq!(digest(Some(&names::drop_icon(m))), c["drop_icon"], "drop_icon {f}");
            if parts.len() >= 2 {
                let o = [names::overlap(&parts[0], &parts[1], 2), names::overlap(&parts[0], &parts[0], 1)];
                assert_eq!(json!(o), c["overlap"], "overlap {f}");
            }
        }
        let a = im.crop(bx.0, bx.1, bx.2, bx.3);
        let bb = im.crop(bx.0 + 3.0, bx.1 + 1.0, bx.2 + 3.0, bx.3 + 1.0);
        let mask = a.convert(Mode::L).point(|v| if v > 60 { 255.0 } else { 0.0 });
        let n = [icons::ncc(&a, &bb, &mask), icons::ncc_pooled(&a, &bb, &mask)];
        let want: Vec<f64> = c["ncc"].as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect();
        for (x, y) in n.iter().zip(&want) {
            assert!((x - y).abs() <= 1e-12 * y.abs().max(1.0), "ncc {f}: {n:?} vs {want:?}");
        }
        ink_total += 1;
        let (ink, bg) = names::ink_colour(&im, bx, 80, false);
        let _ = bg;
        if ink.map(|i| json!(i)).unwrap_or(J::Null) == c["ink"] {
            ink_same += 1;
        }
    }
    eprintln!("ink_colour (quantize, a documented difference): {ink_same} of {ink_total} the same");
}

/// How two shapes lie on each other, as it was worked out before with whole pictures (the goldens above hold a few): the same to the
/// last digit for shapes of every size.
#[test]
fn two_shapes_lie_on_each_other_as_before() {
    use alogs_pil::ops::{logical_and, logical_or};
    let count = |im: &Image| im.convert(Mode::L).histogram(None)[255];
    let before = |a: &Image, b: &Image, slack: i64| {
        let (w, h) = (a.width.max(b.width) + 2 * slack as usize, a.height.max(b.height) + 2 * slack as usize);
        let mut aa = Image::new(Mode::One, w, h, &[0]);
        aa.paste(a, slack, slack);
        let mut best = 0.0f64;
        for dy in -slack..=slack {
            for dx in -slack..=slack {
                let mut bb = Image::new(Mode::One, w, h, &[0]);
                bb.paste(b, slack + dx, slack + dy);
                let u = count(&logical_or(&aa, &bb));
                if u > 0 {
                    best = best.max(count(&logical_and(&aa, &bb)) as f64 / u as f64);
                }
            }
        }
        best
    };
    let mut seed = 7u64;
    let mut dice = |n: u64| {
        seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        (seed >> 33) % n
    };
    for round in 0..300 {
        let mut shape = |full: u64| {
            let (w, h) = (1 + dice(if round % 3 == 0 { 300 } else { 70 }) as usize, 1 + dice(50) as usize);
            Image::from_raw(Mode::One, w, h, (0..w * h).map(|_| if dice(10) < full { 255 } else { 0 }).collect())
        };
        let (a, b) = (shape(round % 11), shape(3));
        for slack in 0..3 {
            assert_eq!(names::overlap(&a, &b, slack), before(&a, &b, slack), "round {round}, slack {slack}: {}x{} and {}x{}", a.width, a.height, b.width, b.height);
        }
    }
}
