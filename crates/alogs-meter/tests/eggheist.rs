//! eggheist.rs against the Python (tools/gen_egg_goldens.py).

use alogs_meter::eggheist as e;
use alogs_pil::{Image, Mode};
use alogs_pyval::Value;
use serde_json::{Value as J, json};

fn j(v: &Value) -> J {
    serde_json::from_str(&v.json_dumps()).unwrap()
}

#[test]
fn eggheist_matches_python() {
    let g: J = serde_json::from_str(include_str!("data/egg_goldens.json")).unwrap();
    let s = |v: &J| v.as_str().map(String::from);
    let i = |v: &J| v.as_i64();
    let lad: Vec<J> = e::LADDER.iter().map(|r| json!([r.0, r.1, r.2, r.3])).collect();
    assert_eq!(J::Array(lad), g["ladder"]);
    for c in g["tier_of"].as_array().unwrap() {
        assert_eq!(json!(e::tier_of(c[0].as_str())), c[1], "tier_of {}", c[0]);
    }
    for c in g["standing"].as_array().unwrap() {
        let got = e::standing(c[0].as_str(), i(&c[1]), i(&c[2])).map_or(J::Null, |v| j(&v));
        assert_eq!(got, c[3], "standing {c:?}");
    }
    for c in g["gain_possible"].as_array().unwrap() {
        assert_eq!(json!(e::gain_possible(i(&c[0]), i(&c[1]))), c[2], "gain_possible {c:?}");
    }
    for c in g["parse_points"].as_array().unwrap() {
        let (a, b) = e::parse_points(c[0].as_str());
        assert_eq!(json!([a, b]), c[1], "parse_points {}", c[0]);
    }
    for c in g["parse_gain"].as_array().unwrap() {
        assert_eq!(json!(e::parse_gain(c[0].as_str())), c[1], "parse_gain {}", c[0]);
    }
    for c in g["parse_season"].as_array().unwrap() {
        assert_eq!(json!(e::parse_season(c[0].as_str(), &s(&c[1]).unwrap())), c[2], "parse_season {c:?}");
    }
    for c in g["current_season"].as_array().unwrap() {
        assert_eq!(json!(e::current_season(c[0].as_str().unwrap())), c[1], "current_season {}", c[0]);
    }
    assert_eq!((e::current_season("2027-03-03").as_deref(), e::current_season("2027-03-04")), (Some("S2"), None), "no guess after the last known day");
}

/// The mode's name alone is no rank: Pro Egg Snatcher's title has it too in some languages, and was a Master with its own
/// word unread.
#[test]
fn egg_heist_alone_is_no_rank() {
    for title in ["Egg Heist", "Egg Heist 고수", "Ke Egg Heist Chuyen Nghlep", "Expcrto en Egg Heist", "Egg Heist - Normal"] {
        assert_eq!(e::tier_of(Some(title)), None, "{title}");
    }
    for title in ["Egg Heist Master", "Egg Heist Mastor II", "Egg Heist-Meister", "Master Egg Heist"] {
        assert_eq!(e::tier_of(Some(title)), Some(6), "{title}");
    }
}

/// Every rank's own points stand beside its title, another rank's don't.
#[test]
fn the_points_say_whether_the_title_can_be_right() {
    for (i, (tier, _, name, from)) in e::LADDER.iter().enumerate() {
        let Some((_, _, _, end)) = e::LADDER.get(i + 1) else { continue };
        for points in [*from, (*from + *end) / 2, *end - 1] {
            assert!(e::points_fit(*tier, Some(points), Some(*end)), "{name}: {points}/{end}");
            for other in (1..=7).filter(|o| (o - tier).abs() > 1) {
                assert!(other == e::TOP_TIER || !e::points_fit(other, Some(points), Some(*end)), "{name}: {points}/{end} at {other}");
            }
        }
    }
    // a wrong title, a wrong number; an egg lost at the start of a rank; the ladder isn't the one here, nothing to compare
    assert!(!e::points_fit(6, Some(1277), Some(2370)) && !e::points_fit(3, Some(7277), Some(2370)));
    assert!(e::points_fit(4, Some(2300), Some(2970)) && e::points_fit(3, Some(1277), Some(2371)) && e::points_fit(3, None, Some(2370)) && e::points_fit(7, Some(20000), None));
}

/// The end screen's title says how the match ended, also with a few letters misread; anything else says nothing.
#[test]
fn the_title_says_how_a_match_ended() {
    for title in ["Adventure Successful", "Adventure Succesful", "ADVENTURE SUCCESSFUL", "Adventure Suocesstul"] {
        assert_eq!(e::outcome_of(title), Some("success"), "{title}");
    }
    for title in ["Adventure Failed", "Adventure Faled", "Adventure Fa1led", "Adventure Unsuccessful"] {
        assert_eq!(e::outcome_of(title), Some("failed"), "{title}");
    }
    for title in ["Adventure", "", "Adventure S", "Adventure Log"] {
        assert_eq!(e::outcome_of(title), None, "{title}");
    }
}

/// An end screen with letters of this color at its title's place, as much of it as the game's letters cover.
fn end_screen(letters: [u8; 3]) -> Image {
    let mut im = Image::new(Mode::Rgb, 1920, 1080, &[30, 34, 48]);
    let bar = Image::new(Mode::Rgb, 20, 60, &letters);
    for i in 0..6 {
        im.paste(&bar, 80 + i * 60, 110);
    }
    im
}

/// The title's color says how a match ended where one of the game's messages covers its words.
#[test]
fn the_title_s_color_says_how_a_match_ended() {
    let of = |c: [u8; 3]| e::outcome_by_color(&end_screen(c), 1920.0, 0.0, 1080.0);
    assert_eq!(of([252, 240, 110]), Some("success"));
    assert_eq!(of([222, 230, 228]), Some("failed"));
    assert_eq!(of([120, 116, 70]), None, "fading in");
    assert_eq!(of([200, 60, 60]), None);
    assert_eq!(e::outcome_by_color(&Image::new(Mode::Rgb, 1920, 1080, &[240, 240, 240]), 1920.0, 0.0, 1080.0), None, "a white screen");
    for (label, want) in [("Chaos", Some("Chaos")), ("Chaas", Some("Chaos")), ("Difficulty: Nightmare", Some("Nightmare")), ("Beginner", Some("Beginner")), ("Team", None), ("", None)] {
        assert_eq!(e::difficulty_of(label), want, "{label}");
    }
}

/// The same over real end screens: EGG_SCREENS = a folder with won/ and lost/ in it. Prints counts only.
#[test]
#[ignore = "needs real end screens"]
fn real_end_screens() {
    let Ok(root) = std::env::var("EGG_SCREENS") else { return };
    for (folder, want) in [("eggwon", "success"), ("eggnone", "success"), ("egglost", "failed")] {
        let (mut right, mut none, mut wrong) = (0, 0, 0);
        for f in std::fs::read_dir(std::path::Path::new(&root).join(folder)).unwrap().flatten() {
            let im = Image::open_png(&f.path()).unwrap();
            let u = (im.width as f64).min(im.height as f64 * 16.0 / 9.0);
            match e::outcome_by_color(&im, u, 0.0, im.height as f64) {
                Some(o) if o == want => right += 1,
                Some(_) => wrong += 1,
                None => none += 1,
            }
        }
        eprintln!("{folder}: right {right}, not told {none}, wrong {wrong}");
        assert_eq!((none, wrong), (0, 0));
    }
}
