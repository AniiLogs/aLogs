//! The skills on the Aniimo page are told by the names under their signs (aniimo_page.rs `titled`): some Aniimo have two skills
//! with one picture. Made-up names, the synthetic font, a label drawn as the game draws it.

use alogs_pil::{Image, Mode};
use alogs_reader::aniimo_page::{Held, NAME_AHEAD, NAME_FITS, Page, Skills, grade, perfect, titled};
use alogs_reader::gamefont::{FONT_NAME, GameFont};
use alogs_reader::icons::KitSkill;
use alogs_reader::names::NameReader;
use std::collections::HashMap;
use std::path::PathBuf;

const AT: (f64, f64) = (300.0, 200.0);

fn kit(all: &[(&str, &str, &str, &str)]) -> Vec<KitSkill> {
    all.iter().map(|k| KitSkill { icon: k.0.into(), kind: k.1.into(), id: k.2.into(), name: k.3.into() }).collect()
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
    let drawn: Vec<Image> = lines.iter().map(|t| r.font.field(t, px * k).0).collect();
    let high = drawn.iter().map(|d| d.height as f64 + 6.0 * k).sum::<f64>() + 22.0 * k;
    let (x0, y0) = (AT.0 - 129.0, AT.1 + 95.0);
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
        let x = (AT.0 * k) as usize - d.width / 2;
        for (i, v) in d.data.iter().enumerate().filter(|(_, v)| **v > 0) {
            let at = ((y + i / d.width) * w + x + i % d.width) * 3;
            for (c, ink) in [64.0, 64.0, 80.0].iter().enumerate() {
                let share = f64::from(*v) / 255.0;
                im.data[at + c] = (f64::from(im.data[at + c]) * (1.0 - share) + ink * share) as u8;
            }
        }
        y += d.height + (6.0 * k) as usize;
    }
    (im, Page { k, left: 0.0, middle: 0.0, right: 0.0, top: 0.0 })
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
        let two = sure(&["Song of the", "Long River"], 30.0, &names);
        assert!(two.as_deref() == Some("82") || k < 0.6 && two.is_none(), "in two lines at {k}: {two:?}");
        assert_eq!(sure(&["Silver Teapot"], 34.0, &names), None, "none of its skills");
        // a name the game's text doesn't have: none of them is told by its name then
        let mut less = names.clone();
        less.remove("e");
        assert_eq!(sure(&["Quiet Lantern"], 34.0, &less), None);
    }
    let blank = Image::new(Mode::Rgb, 600, 560, &[250, 249, 245]);
    assert!(titled(&blank, &Page { k: 1.0, left: 0.0, middle: 0.0, right: 0.0, top: 0.0 }, AT, &can, &names, &r).is_none(), "no label");
}

#[test]
fn nothing_is_left_to_read_when_each_part_was_told() {
    let kit = kit(&[("bounce", "skill", "80", "a"), ("twin", "skill", "82", "c"), ("twin", "skill", "83", "d"), ("wave", "core", "90", "e"), ("wave", "core", "90", "f"), ("storm", "ultimate", "91", "g"), ("t", "trait", "1", "h")]);
    let of = |q: Option<&str>, e: Option<&str>| Skills { skills: [q, e].map(|s| s.map(str::to_string)), core_up: Some(false), no_item: true, ..Skills::default() };
    assert!(of(Some("wave"), Some("bounce")).told(&kit));
    assert!(!of(Some("wave"), None).told(&kit), "one wasn't told");
    assert!(!of(Some("wave"), Some("twin")).told(&kit), "two have this picture");
    assert!(Skills { ids: [None, Some("83".into())], ..of(Some("wave"), Some("twin")) }.told(&kit), "its name told which");
    assert!(!Skills { core_up: None, ..of(Some("wave"), Some("bounce")) }.told(&kit), "enhanced or not?");
    assert!(Skills { core_up: None, ..of(Some("bounce"), Some("bounce")) }.told(&kit), "no Core skill among them");
    assert!(!Skills { no_item: false, ..of(Some("wave"), Some("bounce")) }.told(&kit), "its held item?");
    assert!(Skills { no_item: false, item: Some(Held { icon: "i".into(), quality: 5, level: 1 }), ..of(Some("wave"), Some("bounce")) }.told(&kit));
}

#[test]
fn the_grade_by_its_ribbon() {
    assert_eq!((perfect([252, 236, 158]), grade([252, 236, 158])), (Some(true), Some(4)));
    assert_eq!((perfect([151, 191, 255]), grade([151, 191, 255])), (Some(false), Some(2)), "Good");
    assert_eq!((perfect([190, 150, 250]), grade([190, 150, 250])), (Some(false), None), "a colour not seen yet: not a Perfect one, and that is all");
    assert_eq!((perfect([236, 214, 150]), grade([236, 214, 150])), (None, None), "nearly the Perfect one's");
}
