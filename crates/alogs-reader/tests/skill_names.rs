//! The skills on the Aniimo page are told by the names under their signs (aniimo_page.rs `titled`): some Aniimo have two skills
//! with one picture. Made-up names, the synthetic font, a label drawn as the game draws it.

use alogs_pil::{Image, Mode};
use alogs_reader::aniimo_page::{Held, NAME_AHEAD, NAME_FITS, Page, Skills, element, grade, second_tab, titled};
use alogs_reader::gamefont::{FONT_NAME, GameFont};
use alogs_reader::icons::{CACHE_VERSION, Icons, KitSkill};
use alogs_reader::icons_extract::{ELEMENT_PREFIX, ELEMENTS};
use alogs_reader::names::NameReader;
use std::collections::HashMap;
use std::path::PathBuf;

/// The sign of the skill on E, and where it lies in the pictures here.
const AT: (f64, f64) = (3532.0, 1151.5);
const HERE: (f64, f64) = (300.0, 200.0);

fn kit(all: &[(&str, &str, &str, &str)]) -> Vec<KitSkill> {
    all.iter().map(|k| KitSkill { icon: k.0.into(), kind: k.1.into(), id: k.2.into(), name: k.3.into(), element: String::new() }).collect()
}

fn reader() -> NameReader {
    NameReader::new(GameFont::open(&PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/data/font"), FONT_NAME).expect("the synthetic font"))
}

/// The panel with a sign's label under it: the lines one under the other, and `k` pixels to one of a 4K screen.
fn panel(r: &NameReader, lines: &[&str], px: f64, k: f64) -> (Image, Page) {
    let (w, h) = ((600.0 * k) as usize, (560.0 * k) as usize);
    let mut im = Image::new(Mode::Rgb, w, h, &[250, 249, 245]);
    // (the game makes a name that is too wide for its label smaller)
    let widest = lines.iter().map(|t| r.font.field(t, px).0.width as f64).fold(0.0, f64::max);
    let px = px * (214.0 / widest).min(1.0);
    // ("..." at the end: cut off, with three dots at half the letters' height)
    let drawn: Vec<Image> = lines
        .iter()
        .map(|t| {
            let text = r.font.field(t.trim_end_matches("..."), px * k).0;
            let (_, top, _, low) = text.getbbox().unwrap();
            let text = text.crop_i(0, top as i64, text.width as i64, low as i64);
            if !t.ends_with("...") {
                return text;
            }
            let (dot, step) = ((4.0 * k).round().max(2.0) as usize, (9.0 * k).round() as usize);
            let mut out = Image::new(Mode::L, text.width + step * 4, text.height, &[0]);
            out.paste(&text, 0, 0);
            for i in 0..3 {
                out.paste(&Image::new(Mode::L, dot, dot, &[255]), (text.width + step / 2 + i * step) as i64, (text.height / 2) as i64);
            }
            out
        })
        .collect();
    let high = drawn.iter().map(|d| d.height as f64 + 6.0 * k).sum::<f64>() + 22.0 * k;
    let (x0, y0) = (HERE.0 - 129.0, HERE.1 + 95.0);
    let mut fill = |b: (f64, f64, f64, f64), c: [u8; 3]| {
        for y in (b.1 * k) as usize..((b.3 * k) as usize).min(h) {
            for x in (b.0 * k) as usize..((b.2 * k) as usize).min(w) {
                im.data[(y * w + x) * 3..(y * w + x) * 3 + 3].copy_from_slice(&c);
            }
        }
    };
    fill((x0, y0, x0 + 258.0, y0 + high / k + 4.0), [205, 207, 214]);
    fill((x0 + 3.0, y0 + 2.0, x0 + 255.0, y0 + high / k), [233, 234, 240]);
    let mut y = ((y0 + 11.0) * k) as usize;
    for d in &drawn {
        let x = (HERE.0 * k) as usize - d.width / 2;
        for (i, v) in d.data.iter().enumerate().filter(|(_, v)| **v > 0) {
            let at = ((y + i / d.width) * w + x + i % d.width) * 3;
            for (c, ink) in [64.0, 64.0, 80.0].iter().enumerate() {
                let share = f64::from(*v) / 255.0;
                im.data[at + c] = (f64::from(im.data[at + c]) * (1.0 - share) + ink * share) as u8;
            }
        }
        y += d.height + (6.0 * k) as usize;
    }
    (im, Page { k, left: 0.0, middle: 0.0, right: (HERE.0 - AT.0) * k, top: (HERE.1 - AT.1) * k })
}

#[test]
fn a_skill_is_told_by_the_name_under_its_sign() {
    let r = reader();
    let kit = kit(&[("one", "skill", "80", "a"), ("one", "skill", "81", "b"), ("two", "core", "90", "c"), ("two", "core", "90", "d"), ("three", "skill", "82", "e")]);
    let names: HashMap<String, String> = [("a", "Quiet Lantern"), ("b", "Marble Whistle"), ("c", "Tin Crown"), ("d", "Tin Crown"), ("e", "Song of the Long River")].map(|(k, v)| (k.to_string(), v.to_string())).into();
    let can: Vec<&KitSkill> = kit.iter().collect();
    for k in [1.0, 0.667, 0.5] {
        let sure = |lines: &[&str], px: f64, names: &HashMap<String, String>| {
            let (im, p) = panel(&r, lines, px, k);
            titled(&im, &p, AT, &can, names, &r).filter(|t| t.0 >= NAME_FITS && t.1 >= NAME_AHEAD).map(|t| t.2.id.clone())
        };
        for (line, id) in [("Quiet Lantern", "80"), ("Marble Whistle", "81"), ("Tin Crown", "90")] {
            assert_eq!(sure(&[line], 34.0, &names).as_deref(), Some(id), "{line} at {k}");
        }
        // (two lines of small letters may stay unclear: then its picture is asked, and never another name)
        let two = sure(&["Song of the", "Long River"], 21.0, &names);
        assert!(two.as_deref() == Some("82") || k < 0.6 && two.is_none(), "in two lines at {k}: {two:?}");
        assert_eq!(sure(&["Silver Teapot"], 34.0, &names), None, "none of its skills");
        // cut off: the beginning of one of them, and never one that would have fitted
        assert_eq!(sure(&["Song of the Lo..."], 30.0, &names).as_deref(), Some("82"), "cut off at {k}");
        assert_eq!(sure(&["Silver Te..."], 34.0, &names), None, "the beginning of none of them");
        // a name the game's text doesn't have: none of them is told by its name then
        let mut less = names.clone();
        less.remove("e");
        assert_eq!(sure(&["Quiet Lantern"], 34.0, &less), None);
    }
    let blank = Image::new(Mode::Rgb, 600, 560, &[250, 249, 245]);
    assert!(titled(&blank, &Page { k: 1.0, left: 0.0, middle: 0.0, right: HERE.0 - AT.0, top: HERE.1 - AT.1 }, AT, &can, &names, &r).is_none(), "no label");
}

#[test]
fn nothing_is_left_to_read_when_each_part_was_told() {
    let kit = kit(&[("bounce", "skill", "80", "a"), ("twin", "skill", "82", "c"), ("twin", "skill", "83", "d"), ("wave", "core", "90", "e"), ("wave", "core", "90", "f"), ("storm", "ultimate", "91", "g"), ("t", "trait", "1", "h")]);
    let of = |q: Option<&str>, e: Option<&str>| Skills { skills: [q, e].map(|s| s.map(str::to_string)), core_up: Some(false), no_item: true, ..Skills::default() };
    assert!(of(Some("wave"), Some("bounce")).told(&kit, true));
    assert!(!of(Some("wave"), None).told(&kit, false), "one wasn't told");
    assert!(!of(Some("wave"), Some("twin")).told(&kit, true), "two have this picture, and its name can tell which");
    assert!(of(Some("wave"), Some("twin")).told(&kit, false), "in a language whose names can't be read looking again tells no more");
    assert!(Skills { ids: [None, Some("83".into())], ..of(Some("wave"), Some("twin")) }.told(&kit, true), "its name told which");
    assert!(!Skills { core_up: None, ..of(Some("wave"), Some("bounce")) }.told(&kit, true), "enhanced or not?");
    assert!(Skills { core_up: None, ..of(Some("bounce"), Some("bounce")) }.told(&kit, true), "no Core skill among them");
    assert!(!Skills { no_item: false, ..of(Some("wave"), Some("bounce")) }.told(&kit, true), "its held item?");
    assert!(Skills { no_item: false, item: Some(Held { icon: "i".into(), quality: 5, level: 1 }), ..of(Some("wave"), Some("bounce")) }.told(&kit, true));
}

/// The ribbon's own colours are the game's; it lies on a ground that is another one with every scene behind it.
#[test]
fn the_grade_by_its_ribbon() {
    let page = |ground: [u8; 3], ribbon: Option<[u8; 3]>, word: f64, k: f64| {
        let mut im = Image::new(Mode::Rgb, (3840.0 * k) as usize, (1000.0 * k) as usize, &ground);
        let w = im.width;
        let mut fill = |b: (f64, f64, f64, f64), c: [u8; 3]| {
            for y in (b.1 * k) as usize..(b.3 * k) as usize {
                for x in (b.0 * k) as usize..(b.2 * k) as usize {
                    im.data[(y * w + x) * 3..(y * w + x) * 3 + 3].copy_from_slice(&c);
                }
            }
        };
        if let Some(c) = ribbon {
            fill((2940.0, 617.0, 3288.0, 693.0), c);
            fill((2940.0, 639.0, 2940.0 + word, 680.0), [61, 88, 150]);
        }
        grade(&im, &Page { k, left: 0.0, middle: 0.0, right: 0.0, top: 0.0 })
    };
    // (the three other ribbons are half see-through in the game's files: full, over white and as the real "Good" one looks)
    let over = |c: [u8; 3], o: [u8; 3]| std::array::from_fn(|i| ((u32::from(c[i]) + u32::from(o[i])) / 2) as u8);
    for k in [1.0, 0.667, 0.5] {
        for ground in [[226, 226, 228], [200, 205, 190], [214, 200, 222]] {
            for word in [110.0, 190.0, 340.0] {
                for (is, c) in [(1, [43, 179, 49]), (2, [83, 177, 255]), (3, [159, 83, 255])] {
                    for shown in [c, over(c, [255, 255, 255]), over(c, [219, 205, 255])] {
                        assert_eq!(page(ground, Some(shown), word, k), Some(is), "{shown:?} on {ground:?} at {k}");
                    }
                }
                assert_eq!(page(ground, Some([151, 191, 255]), word, k), Some(2), "as it was seen");
                assert_eq!(page(ground, Some([255, 238, 148]), word, k), Some(4));
            }
            assert_eq!(page(ground, None, 0.0, k), None, "no ribbon on {ground:?}");
        }
        assert_eq!(page([150, 190, 250], None, 0.0, k), None, "a scene as blue as the ribbon");
    }
}

// ---- The element's sign under a skill's

/// A made-up sign, 64 x 64: a shape on nothing, or (an element's) in white on a disc of this colour. `turn`: which shape.
fn sign(colour: [u8; 3], disc: bool, turn: usize) -> Image {
    let mut im = Image::new(Mode::Rgba, 64, 64, &[0, 0, 0, 0]);
    let a = turn as f64 * 0.7;
    for y in 0..64 {
        for x in 0..64 {
            let (dx, dy) = (x as f64 - 31.5, y as f64 - 31.5);
            let (u, v) = (dx * a.cos() + dy * a.sin(), dy * a.cos() - dx * a.sin());
            let shape = if disc { u.abs() < 3.0 + (turn % 4) as f64 * 2.0 && v.abs() < 15.0 && v > -12.0 + (turn % 3) as f64 * 5.0 } else { u.abs() < 9.0 && v.abs() < 17.0 || u > 0.0 && u < 20.0 && v.abs() < 4.0 };
            let c = match (disc, shape) {
                (true, true) => Some([255, 255, 255]),
                (true, false) if dx.hypot(dy) <= 22.0 => Some(colour),
                // (half of it in the colour, half white, as the game's)
                (false, true) => Some(if v > 0.0 { colour } else { [255, 255, 255] }),
                _ => None,
            };
            if let Some(c) = c {
                im.data[(y * 64 + x) * 4..(y * 64 + x) * 4 + 4].copy_from_slice(&[c[0], c[1], c[2], 255]);
            }
        }
    }
    im
}

/// The second tab without a name on it, in a language the font can't write: which two skills, and the element under each.
fn tab(ic: &Icons, two: [(&str, &str); 2], k: f64, beside: bool) -> (Image, Page) {
    let (w, h) = (3840, 2160);
    let mut im = Image::new(Mode::Rgb, w, h, &[250, 249, 245]);
    for (i, at) in [(3033.5, 1151.5), (3532.0, 1151.5)].into_iter().enumerate() {
        for y in (at.1 - 86.0) as usize..(at.1 + 86.0) as usize {
            for x in (at.0 - 86.0) as usize..(at.0 + 86.0) as usize {
                if (x as f64 - at.0).hypot(y as f64 - at.1) <= 86.0 {
                    im.data[(y * w + x) * 3..(y * w + x) * 3 + 3].copy_from_slice(&[99, 99, 113]);
                }
            }
        }
        let mut put = |name: &str, mid: (f64, f64), side: usize| {
            let art = ic.kit_picture(name).unwrap().resize(side, side, Some(alogs_pil::Filter::Bilinear));
            let (x0, y0) = ((mid.0 - side as f64 / 2.0).round() as usize, (mid.1 - side as f64 / 2.0).round() as usize);
            for (n, p) in art.data.chunks(4).enumerate() {
                let at = ((y0 + n / side) * w + x0 + n % side) * 3;
                for c in 0..3 {
                    im.data[at + c] = ((u32::from(p[c]) * u32::from(p[3]) + u32::from(im.data[at + c]) * (255 - u32::from(p[3]))) / 255) as u8;
                }
            }
        };
        put(two[i].0, at, 164);
        put(&format!("{ELEMENT_PREFIX}{}", two[i].1), if beside { (at.0 - 22.0, at.1 + 75.0) } else { (at.0 + 1.5, at.1 + 75.5) }, 61);
        if beside {
            put(&format!("{ELEMENT_PREFIX}holy"), (at.0 + 24.0, at.1 + 75.0), 61);
        }
    }
    let im = if k == 1.0 { im } else { im.resize((w as f64 * k) as usize, (h as f64 * k) as usize, Some(alogs_pil::Filter::Box)) };
    (im, Page { k, left: 0.0, middle: 0.0, right: 0.0, top: 0.0 })
}

#[test]
fn of_skills_that_look_alike_the_element_under_it_tells_which() {
    let dir = std::env::temp_dir().join(format!("alogs-element-signs-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("kit")).unwrap();
    let colours = [[69, 194, 214], [48, 143, 243], [224, 196, 20], [228, 92, 92], [78, 177, 123], [190, 166, 120], [88, 199, 177], [146, 82, 205], [248, 170, 62]];
    for (i, e) in ELEMENTS.iter().enumerate() {
        sign(colours[i], true, i).save_png(&dir.join("kit").join(format!("{ELEMENT_PREFIX}{e}.png"))).unwrap();
    }
    for (name, colour, turn) in [("cyan", [115, 230, 245], 0), ("blue", [105, 185, 250], 0), ("twin", [240, 120, 90], 2)] {
        sign(colour, false, turn).save_png(&dir.join("kit").join(format!("{name}.png"))).unwrap();
    }
    let row = |icon: &str, id: &str, element: &str| serde_json::json!([icon, "skill", id, id, element]);
    let kit = [row("cyan", "80", "ice"), row("blue", "81", "water"), row("twin", "82", "fire"), row("twin", "83", "grass"), row("twin", "84", "grass")];
    std::fs::write(dir.join("icons.json"), serde_json::json!({ "version": CACHE_VERSION, "heads": {}, "buffs": {}, "skills": [], "sim": {}, "kits": { "Made-up · Basic Form": kit } }).to_string()).unwrap();
    let ic = Icons::open(&dir).expect("the made-up cache");
    let (r, kit) = (reader(), &ic.kits["Made-up · Basic Form"]);
    let said = |two: [(&str, &str); 2], k: f64, beside: bool| {
        let (im, p) = tab(&ic, two, k, beside);
        let s = second_tab(&im, &p, &r, &ic, kit, "ja");
        (s.skills.map(|s| s.unwrap_or_default()), s.ids.map(|s| s.unwrap_or_default()))
    };
    for k in [1.0, 0.667, 0.5] {
        for (i, e) in ELEMENTS.iter().enumerate() {
            for beside in [false, true] {
                let (im, p) = tab(&ic, [("cyan", e), ("blue", ELEMENTS[(i + 4) % 9])], k, beside);
                assert_eq!(element(&im, &p, (3033.5, 1151.5), &ic), Some(*e), "{e} at {k}, {beside}");
            }
        }
        for beside in [false, true] {
            assert_eq!(said([("cyan", "ice"), ("blue", "water")], k, beside), (["cyan".into(), "blue".into()], ["80".into(), "81".into()]), "one shape in two colours at {k}");
            assert_eq!(said([("twin", "fire"), ("cyan", "ice")], k, beside), (["twin".into(), "cyan".into()], ["82".into(), "80".into()]), "the same picture at {k}");
        }
        // two with this picture and this element: the picture is known, which of them it is isn't
        assert_eq!(said([("twin", "grass"), ("cyan", "ice")], k, false), (["twin".into(), "cyan".into()], [String::new(), "80".into()]));
        // an element none of them has: something is misread, and nothing is said
        assert_eq!(said([("twin", "dark"), ("cyan", "fire")], k, false), ([String::new(), String::new()], [String::new(), String::new()]));
    }
    std::fs::remove_dir_all(&dir).unwrap();
}
