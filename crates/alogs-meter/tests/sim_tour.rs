//! The Gizmo tour's text helpers against the Python (tools/gen_simtour_goldens.py).

use alogs_meter::sim_tour::{prep_gizmo_list, sim_count, sim_names, sim_names_layered, sim_stitch};
use alogs_pil::{Image, Mode};
use serde_json::Value as J;

fn strs(v: &J) -> Vec<String> {
    v.as_array().unwrap().iter().map(|x| x.as_str().unwrap().to_string()).collect()
}

#[test]
fn tour_helpers_match_python() {
    let g: J = serde_json::from_str(include_str!("data/simtour_goldens.json")).unwrap();
    let gizmos: Vec<(String, String)> = g["gizmos"].as_object().unwrap().iter().map(|(n, v)| (n.clone(), v[0].as_str().unwrap().to_string())).collect();
    for c in g["names"].as_array().unwrap() {
        assert_eq!(sim_names(c[0].as_str().unwrap(), &gizmos, c[1].as_str()), strs(&c[2]), "sim_names {c}");
    }
    for c in g["stitch"].as_array().unwrap() {
        let (rows, view) = (strs(&c[0]), strs(&c[1]));
        assert_eq!(sim_stitch(&rows, &view), strs(&c[2]), "sim_stitch {c}");
        assert_eq!(sim_count(&rows), c[3].as_i64().unwrap(), "sim_count {c}");
    }
}

/// A view with one name not read (a row cut at the list's edge read as something else, or one the OCR missed) lines up
/// with the list so far instead of being added whole (22 Nov: 38 picks of 32, rows taken twice or three times).
#[test]
fn a_view_missing_one_name_still_lines_up() {
    let v = |s: &str| -> Vec<String> { s.split(',').filter(|x| !x.is_empty()).map(String::from).collect() };
    let list = v("Energizing Bracer α,Reflective Barrier α,Flamewreath Armor,Lossless Power Supply,Blessing of Protection,Flawless Defense,Resolute Defense,Charging Shield");
    let cases = [
        // a name the view missed inside the overlap: kept once
        ("Energizing Bracer α,Reflective Barrier α,Flamewreath Armor,Lossless Power Supply,Blessing of Protection",
         "Reflective Barrier α,Lossless Power Supply,Blessing of Protection,Flawless Defense"),
        // a name the views before missed: it goes in its place
        ("Energizing Bracer α,Reflective Barrier α,Flamewreath Armor,Blessing of Protection",
         "Reflective Barrier α,Flamewreath Armor,Lossless Power Supply,Blessing of Protection,Flawless Defense"),
        // the cut first row read as another name
        ("Energizing Bracer α,Reflective Barrier α,Flamewreath Armor,Lossless Power Supply,Blessing of Protection",
         "Charging Shield,Flamewreath Armor,Lossless Power Supply,Blessing of Protection,Flawless Defense"),
        // the list's last name read so far not in the view (cut at its bottom before, at its top now)
        ("Energizing Bracer α,Reflective Barrier α,Flamewreath Armor,Lossless Power Supply,Blessing of Protection,Flawless Defense",
         "Flamewreath Armor,Lossless Power Supply,Blessing of Protection,Resolute Defense,Charging Shield"),
    ];
    for (rows, view) in cases {
        let got = sim_stitch(&v(rows), &v(view));
        assert_eq!(got, list[..got.len()].to_vec(), "{rows} + {view}");
        assert!(got.len() >= 6, "{got:?}");
    }
    // the plain cases as before: an exact overlap, a view that adds nothing, nothing in common
    assert_eq!(sim_stitch(&list[..5], &list[3..8]), list);
    assert_eq!(sim_stitch(&list, &list[4..8]), list);
    assert_eq!(sim_stitch(&v("A,B"), &v("C,D")), v("A,B,C,D"));
    assert_eq!(sim_stitch(&v("A,B"), &v("B,C")), v("A,B,C"));
    // a real repeat (two of the same gizmo) at the seam is kept
    assert_eq!(sim_stitch(&v("A,B,C"), &v("B,C,C,D")), v("A,B,C,C,D"));
}

/// More picks read for a series than its badge says is a misread: the series is left unread. Equal or fewer is a read.
#[test]
fn a_series_read_over_its_badge_is_unread() {
    use alogs_meter::sim_tour::series_overread;
    let r = |s: &str| -> Vec<String> { s.split(',').map(String::from).collect() };
    let defense = r("Reflective Barrier α,Reflective Barrier α,Flawless Defense,Flawless Defense,Resolute Defense,Charging Shield,Refined Steel");
    assert_eq!(sim_count(&defense), 9);
    assert!(series_overread(&defense, Some(6), false));
    assert!(!series_overread(&r("Reflective Barrier α,Flawless Defense,Resolute Defense,Charging Shield"), Some(6), false));
    assert!(!series_overread(&r("Reflective Barrier α,Flawless Defense"), Some(6), true), "short of its badge: read, whatever All says");
    assert!(series_overread(&defense, None, true) && !series_overread(&defense, None, false));
}

/// The Victory screen's prompt in either mode lets the tour click at once; anything else is waited for a moment.
#[test]
fn the_victory_screens_prompt_in_either_mode() {
    use alogs_meter::sim_tour::victory_mode;
    for (prompt, mode) in [
        ("click anywhere to close", Some("mouse mode")),
        ("clickanywheretoclose", Some("mouse mode")),
        ("anywhere to", Some("mouse mode")),
        ("confirm", Some("controller mode")),
        ("a confirm", Some("controller mode")),
        ("", None),
        ("victory", None),
    ] {
        assert_eq!(victory_mode(prompt), mode, "{prompt:?}");
    }
}

/// "All" is clicked, and its count read, where the row is with a mouse and where it is with a controller (the filter
/// column sits lower then): its middle at 0.161 and 0.181 of the height, the rows 0.078 apart, the text 0.035 tall.
#[test]
fn all_is_reached_in_both_layouts_of_the_filter_column() {
    use alogs_meter::sim_tour::{GIZMO_ALL, GIZMO_ALL_COUNT};
    for middle in [0.161, 0.181] {
        assert!((GIZMO_ALL.1 - middle).abs() < 0.078 / 2.0 - 0.015, "the click at {} is well inside the row at {middle}", GIZMO_ALL.1);
        assert!(GIZMO_ALL_COUNT.1 < middle - 0.0175 && GIZMO_ALL_COUNT.3 > middle + 0.0175, "the count's box holds the text at {middle}");
        // ...and none of the next row's ("Energy 5", 0.078 lower)
        assert!(GIZMO_ALL_COUNT.3 < middle + 0.078 - 0.0175, "the count's box stops above the next row from {middle}");
    }
}

/// How many views of the Gizmo list a run's gizmos need: fewer kept when the list stops moving means a scroll didn't
/// take (a run went out with 7 of its 11 gizmos from the first view alone).
#[test]
fn the_views_a_gizmo_list_needs() {
    use alogs_meter::sim_tour::views_needed;
    for (gizmos, views) in [(0, 1), (1, 1), (6, 1), (7, 2), (9, 2), (10, 3), (11, 3), (12, 3), (13, 4), (30, 9)] {
        assert_eq!(views_needed(gizmos), views, "{gizmos} gizmos");
    }
}

/// A Core taken again shows the name of its level, from the game's rogue_buff_extend: mostly "<name> α" and
/// "<name> - Final", but Season 2's Resonance Knuckles is "Resonance Knuckles Plus" and "Resonance Knuckles Max",
/// which read as the plain Core (one pick of two or three). A plain Core still reads plain.
#[test]
fn a_cores_level_names_count_as_its_level() {
    let s = |x: &str| x.to_string();
    let names = vec![(s("Resonance Knuckles"), s("7")), (s("Resonance Enhancement"), s("7")), (s("Energizing Bracer"), s("0")), (s("Focused Strike"), s("0"))];
    let layers = vec![
        (s("Resonance Knuckles Plus"), s("Resonance Knuckles"), 2),
        (s("Resonance Knuckles Max"), s("Resonance Knuckles"), 3),
        (s("Energizing Bracer α"), s("Energizing Bracer"), 2),
        (s("Energizing Bracer - Final"), s("Energizing Bracer"), 3),
    ];
    let read = |t: &str| sim_names_layered(t, &names, &layers, None);
    assert_eq!(read("Resonance Knuckles Plus / Core / Focused Strike / Normal"), ["Resonance Knuckles α", "Focused Strike"]);
    assert_eq!(read("Resonance Knuckles Max / Core"), ["Resonance Knuckles: Final"]);
    assert_eq!(read("Resonance Knuckles / Core / Resonance Enhancement / Normal"), ["Resonance Knuckles", "Resonance Enhancement"]);
    assert_eq!(read("Energizing Bracer / Core"), ["Energizing Bracer"]);
    assert_eq!(read("Energizing Bracer α / Core"), ["Energizing Bracer α"]);
    assert_eq!(read("Energizing Bracer - Final / Core"), ["Energizing Bracer: Final"]);
    // the OCR splits a long one at its " - " (a Season 2 run: "Reflective Barrier - / Final", read as 1 pick of 3)
    assert_eq!(read("Energizing Bracer - / Final / Focused Strike"), ["Energizing Bracer: Final", "Focused Strike"]);
    assert_eq!(read("Energizing Bracer - / Final Core / Focused Strike"), ["Energizing Bracer: Final", "Focused Strike"]);
    assert_eq!(read("Energizing Bracer / - Final / Focused Strike"), ["Energizing Bracer: Final", "Focused Strike"]);
    // only a Core is taken 3 times: a stray "Final" after another gizmo joins nothing
    assert_eq!(read("Focused Strike / Final"), ["Focused Strike"]);
    assert_eq!(sim_count(&read("Resonance Knuckles Plus / Resonance Knuckles Max / Focused Strike")), 6);
    // only the Cores of the series asked for
    assert!(sim_names_layered("Resonance Knuckles Plus", &names, &layers, Some("0")).is_empty());
}

/// The Gizmo list's names are white on a see-through card, over a backdrop from dark to near white (Season 2: a light
/// one behind the rows, where only the first row was read): white text comes out black on either, and the light
/// backdrop, the grey rarity pill and the yellow numbers stay white.
#[test]
fn white_names_are_text_on_a_light_or_dark_backdrop() {
    let (w, h) = (400usize, 120usize);
    let mut im = Image::new(Mode::Rgb, w, h, &[0, 0, 0]);
    for y in 0..h {
        for x in 0..w {
            // left half dark lavender, right half light grey-lavender; a pill at the right; a yellow block at the bottom
            let mut c = if x < w / 2 { [110, 105, 140] } else { [205, 205, 220] };
            if (300..380).contains(&x) && (20..50).contains(&y) {
                c = [196, 197, 215];
            }
            if (20..60).contains(&x) && (90..110).contains(&y) {
                c = [250, 230, 90];
            }
            // "letters": thin white bars on both halves
            if (25..35).contains(&y) && (x % 12 < 3) && (x < 150 || (220..290).contains(&x)) {
                c = [254, 255, 255];
            }
            im.putpixel(x, y, &c);
        }
    }
    let p = prep_gizmo_list(&im, 2.0);
    let at = |x: usize, y: usize| p.getpixel(x + 24, y + 24)[0];
    assert_eq!(at(25, 28), 0, "white text on the dark side");
    assert_eq!(at(229, 28), 0, "white text on the light side");
    assert_eq!(at(100, 70), 255, "dark backdrop");
    assert_eq!(at(250, 70), 255, "light backdrop");
    assert_eq!(at(340, 40), 255, "rarity pill");
    assert_eq!(at(40, 100), 255, "yellow number");
}

#[test]
fn the_gizmo_tour_ends_only_after_several_looks_in_a_row_without_the_title() {
    use alogs_meter::sim_tour::{title_look, TitleLook, GIZMO_TITLE_MISSES, GIZMO_TITLE_RELOOK};
    // 13 Dec 2026: one look whose title didn't read as "Gizmo" (the capture changing source right then) ended a tour a
    // second after the screen opened, with 0 of 23 gizmos read
    let mut misses = 0;
    assert_eq!(title_look(&mut misses, true), TitleLook::Seen);
    assert_eq!(title_look(&mut misses, false), TitleLook::Missed);
    assert_eq!(title_look(&mut misses, false), TitleLook::Missed);
    // seen again: the count starts over
    assert_eq!(title_look(&mut misses, true), TitleLook::Seen);
    assert_eq!(misses, 0);
    let looks: Vec<TitleLook> = (0..GIZMO_TITLE_MISSES).map(|_| title_look(&mut misses, false)).collect();
    assert!(looks[..looks.len() - 1].iter().all(|l| *l == TitleLook::Missed));
    assert_eq!(*looks.last().unwrap(), TitleLook::Left);
    // the screen really left is still noticed within about half a second
    assert!(GIZMO_TITLE_MISSES >= 3 && (GIZMO_TITLE_MISSES - 1) as f64 * GIZMO_TITLE_RELOOK <= 0.5);
}

/// A "- Final" the OCR read away from its Core: the view is read again row by row, so it goes to the Core on its row.
#[test]
fn a_final_read_away_from_its_core_is_read_by_rows() {
    use alogs_meter::sim_tour::{sim_view_names, text_rows};
    use alogs_pil::{Image, Mode};
    use indexmap::IndexMap;
    struct Rows;
    impl alogs_reader::ocr::Reader for Rows {
        fn read(&self, c: &IndexMap<String, Image>, _: &IndexMap<String, usize>, _: &IndexMap<String, Image>) -> IndexMap<String, String> {
            let by_row = ["Reflective Barrier", "Energizing Bracer / - Final", "Focused Strike"];
            c.keys().map(|k| (k.clone(), if k == "n" { "Reflective Barrier / Energizing Bracer / Focused Strike / - Final".into() } else { by_row[k.parse::<usize>().unwrap()].into() })).collect()
        }
        fn cached(&self, _: &IndexMap<String, Image>, _: &IndexMap<String, usize>) -> bool {
            false
        }
        fn language(&self) -> Option<String> {
            None
        }
        fn started(&self) -> bool {
            true
        }
    }
    // three rows of white text on black, 60 apart
    let (w, h) = (200usize, 200usize);
    let mut px = vec![0u8; w * h * 3];
    for top in [10, 70, 130] {
        for y in top..top + 20 {
            for x in (20..180).filter(|x| x % 6 < 3) {
                px[(y * w + x) * 3..(y * w + x) * 3 + 3].fill(255);
            }
        }
    }
    let view = Image::from_raw(Mode::Rgb, w, h, px);
    assert_eq!(text_rows(&alogs_meter::sim_tour::prep_gizmo_list(&view, 2.0)).len(), 3);
    let s = |x: &str| x.to_string();
    let names = [(s("Energizing Bracer"), s("0")), (s("Reflective Barrier"), s("2")), (s("Focused Strike"), s("0"))];
    let layers = [(s("Energizing Bracer - Final"), s("Energizing Bracer"), 3), (s("Reflective Barrier - Final"), s("Reflective Barrier"), 3)];
    assert_eq!(sim_view_names(&view, 2.0, &names, &layers, &Rows), ["Reflective Barrier", "Energizing Bracer: Final", "Focused Strike"]);
}

/// The Gizmo screen is up when "All" and its count read, whatever its title reads as.
#[test]
fn all_and_its_count_say_the_gizmo_screen_is_up() {
    use alogs_meter::sim_tour::all_shown;
    for t in ["All 34", ".All / 34", "all 7"] {
        assert!(all_shown(t), "{t}");
    }
    for t in ["", "All", "34", "Ball 3", "Victory"] {
        assert!(!all_shown(t), "{t}");
    }
}

/// A list not yet moving just after a scroll is looked at again, not taken as at its end; a moved one counts at once.
#[test]
fn a_list_still_to_move_is_not_at_its_end() {
    use alogs_meter::sim_tour::scroll_may_come;
    assert!(scroll_may_come(true, 0.1));
    assert!(!scroll_may_come(true, 0.6));
    assert!(!scroll_may_come(false, 0.1));
}

/// By hand, on real Gizmo screens (16:9 PNGs in a folder) and the OCR helper: what the title reads as on each.
/// `ALOGS_OCR=... ALOGS_GIZMO_SHOTS=<folder> cargo test -p alogs-meter --release --test sim_tour -- --ignored --nocapture`
#[test]
#[ignore = "needs real Gizmo screens and the OCR helper"]
fn real_gizmo_screens_title() {
    use alogs_reader::ocr::Reader;
    let var = |k: &str| std::env::var(k).unwrap_or_else(|_| panic!("set {k}"));
    let ocr = alogs_reader::ocr::Ocr::new(std::path::Path::new(&var("ALOGS_OCR"))).expect("the OCR helper");
    let mut files: Vec<_> = std::fs::read_dir(var("ALOGS_GIZMO_SHOTS")).unwrap().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e == "png")).collect();
    files.sort();
    for f in files {
        let im = alogs_pil::Image::open_png(&f).unwrap();
        let (w, h) = (im.width as f64, im.height as f64);
        let k = w / 2000.0;
        let g = alogs_meter::sim_tour::GIZMO_TITLE;
        let b = (w * g.0, h * g.1, w * g.2, h * g.3);
        let mut c = indexmap::IndexMap::new();
        let crop = im.crop_i(b.0 as i64, b.1 as i64, b.2 as i64, b.3 as i64);
        c.insert("t".to_string(), alogs_meter::sim_tour::prep_gizmo_text(&crop, k, 2.0));
        let t = ocr.read(&c, &indexmap::IndexMap::new(), &indexmap::IndexMap::new());
        println!("{} {t:?}", f.file_name().unwrap().to_string_lossy());
        assert!(t["t"].to_lowercase().contains("gizmo"), "{}", f.display());
    }
}
