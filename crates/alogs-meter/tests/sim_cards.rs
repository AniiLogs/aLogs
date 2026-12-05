//! The Sim's team cards: the Aniimo a card's own line names (`sim_card_names`), which is checked against that one
//! Aniimo's art before aLogs takes control; the search over every Aniimo's art is left for the cards without one.

use alogs_meter::results_parse::{SIM_CARD_MARGIN, SIM_CARD_SCORE, sim_card_boxes, sim_card_names};
use alogs_meter::sim::SIM_CARD_NAMED;
use indexmap::IndexMap;

fn names() -> Vec<String> {
    ["Hexxin", "Irisalis", "Leafy", "Somniwing", "Turbo"].map(String::from).to_vec()
}

#[test]
fn a_cards_line_names_its_aniimo() {
    let t: IndexMap<String, String> = [
        ("c0w", "Lv.70 Irisalis"),  // read cleanly
        ("c0b", ""),
        ("c1w", "x"),               // only the second read has the line
        ("c1b", "Lv 60 Leafy"),
        ("c2w", "Lv.70 Hexxln"),    // a letter misread: still Hexxin
        ("c3w", "Lv.60 Mr Fluff"),  // a nickname: no Aniimo of the game's
        ("c4w", "Lv.0 Turbo"),      // not a level
    ]
    .into_iter()
    .map(|(k, v)| (k.to_string(), v.to_string()))
    .collect();
    let got = sim_card_names(&t, &names());
    assert_eq!(got, vec![Some("Irisalis".to_string()), Some("Leafy".to_string()), Some("Hexxin".to_string()), None, None]);
    // nothing read at all: no card is named
    assert_eq!(sim_card_names(&IndexMap::new(), &names()), vec![None; 5]);
}

/// By hand, on a real Victory screen (a 16:9 PNG) and the game's icon cache (<aLogs data>\icons):
/// `ALOGS_ICONS=... ALOGS_SIM_SHOT=... cargo test -p alogs-meter --release --test sim_cards -- --ignored --nocapture`
/// Every card the full search is sure of must get the same score from its own Aniimo's art alone, above
/// SIM_CARD_NAMED; the times of both ways are printed.
#[test]
#[ignore = "needs a real Victory screen and the game's icons"]
fn the_named_art_on_a_real_victory_screen() {
    let (Ok(icons), Ok(shot)) = (std::env::var("ALOGS_ICONS"), std::env::var("ALOGS_SIM_SHOT")) else { panic!("set ALOGS_ICONS and ALOGS_SIM_SHOT") };
    let ic = alogs_reader::icons::Icons::open(std::path::Path::new(&icons)).expect("the icon cache");
    let im = alogs_pil::Image::open_png(std::path::Path::new(&shot)).expect("the picture");
    let (w, h) = (im.width as f64, im.height as f64);
    let u = w.min(h * 16.0 / 9.0);
    let ux = (w - u) / 2.0;
    let boxes = sim_card_boxes(u, ux, h);
    // every art made ready ahead (sim_cards_warm does this a few a look), then the search over all of them
    {
        let ready = alogs_reader::icons::Icons::open(std::path::Path::new(&icons)).expect("the icon cache");
        let t0 = std::time::Instant::now();
        let mut budget = usize::MAX;
        let left: usize = boxes.iter().map(|(window, art)| ready.warm_cards(*window, *art, 36, &mut budget)).sum();
        let made = t0.elapsed();
        assert_eq!(left, 0);
        let t1 = std::time::Instant::now();
        let all: Vec<_> = boxes.iter().map(|(window, art)| ready.card(&im, *window, *art, 36)).collect();
        println!("made ready: {} arts in {:.0} ms; then every Aniimo's art for the five cards {:.0} ms", usize::MAX - budget, made.as_secs_f64() * 1000.0, t1.elapsed().as_secs_f64() * 1000.0);
        let cold: Vec<_> = boxes.iter().map(|(window, art)| ic.card(&im, *window, *art, 36)).collect();
        assert_eq!(all, cold, "made ready or not, the same matches");
    }
    for round in ["first", "again"] {
        let t0 = std::time::Instant::now();
        let all: Vec<_> = boxes.iter().map(|(window, art)| ic.card(&im, *window, *art, 36)).collect();
        let searched = t0.elapsed();
        let t1 = std::time::Instant::now();
        let named: Vec<_> = boxes.iter().zip(&all).map(|((window, art), r)| r.as_ref().and_then(|r| ic.card_of(&im, *window, *art, 36, &r.0))).collect();
        println!("{round}: every Aniimo's art {:.0} ms, the named Aniimo's art {:.1} ms, {} card arts", searched.as_secs_f64() * 1000.0, t1.elapsed().as_secs_f64() * 1000.0, ic.cards.len());
        for (i, (r, n)) in all.iter().zip(&named).enumerate() {
            let Some(r) = r else { continue };
            println!("  card {i}: score {:.2}, margin {:.2}, by its name's art {:.2}", r.1, r.2, n.unwrap_or(-1.0));
            if r.1 >= SIM_CARD_SCORE && r.2 >= SIM_CARD_MARGIN {
                let n = n.expect("the winner has art");
                assert!((n - r.1).abs() < 1e-9, "card {i}: {n} by name, {} searched", r.1);
                assert!(n >= SIM_CARD_NAMED, "card {i}: {n} is under SIM_CARD_NAMED");
            }
        }
    }
}

/// Each Aniimo named from its card's art gets that art's key as its form; a name the cards don't have gets none.
#[test]
fn the_team_gets_each_cards_form() {
    use alogs_pyval::Value;
    let m = |n: &str| alogs_pyval::dict([("name", Value::Str(n.into())), ("level", Value::Int(70))]);
    let team = Value::List(vec![m("Jabster"), m("Glacy"), m("Glacy"), m("Leafy")]);
    let species = [Some(("Jabster".to_string(), "1040303".to_string())), None, Some(("Glacy".to_string(), "10405".to_string())),
        Some(("Glacy".to_string(), "1040501".to_string()))];
    let got = alogs_meter::sim::with_forms(team, &species);
    let forms: Vec<String> = got.as_list().unwrap().iter().map(|m| m.get("form").py_str()).collect();
    assert_eq!(forms, ["1040303", "10405", "1040501", "None"]);
}

/// By hand, on a real Victory screen whose MVP card another Aniimo's art fits about as well as its own (5 Dec:
/// Hummin 0.78, Jabster 0.72): among the run's party (ALOGS_SIM_PARTY, its Training Details screen, comma-separated)
/// the MVP card is named, with its form (ALOGS_SIM_MVP: "Jabster 1040303").
/// `ALOGS_ICONS=... ALOGS_SIM_SHOT=... ALOGS_SIM_PARTY=... ALOGS_SIM_MVP=... cargo test -p alogs-meter --release --test sim_cards -- --ignored --nocapture`
#[test]
#[ignore = "needs a real Victory screen and the game's icons"]
fn the_mvp_card_among_the_party() {
    let var = |k: &str| std::env::var(k).unwrap_or_else(|_| panic!("set {k}"));
    let ic = alogs_reader::icons::Icons::open(std::path::Path::new(&var("ALOGS_ICONS"))).expect("the icon cache");
    let im = alogs_pil::Image::open_png(std::path::Path::new(&var("ALOGS_SIM_SHOT"))).expect("the picture");
    let (w, h) = (im.width as f64, im.height as f64);
    let u = w.min(h * 16.0 / 9.0);
    let boxes = sim_card_boxes(u, (w - u) / 2.0, h);
    let party: Vec<String> = var("ALOGS_SIM_PARTY").split(',').map(|x| x.trim().to_string()).collect();
    for (i, (window, art)) in boxes.iter().enumerate() {
        let any = ic.card(&im, *window, *art, 36).map(|r| format!("{} {:.2} by {:.2}", r.0, r.1, r.2));
        println!("card {i}: among the party {:?}; every Aniimo {:?}", alogs_meter::sim::party_card(&ic, &im, *window, *art, &party), any);
    }
    let (name, key, _, _) = alogs_meter::sim::party_card(&ic, &im, boxes[0].0, boxes[0].1, &party).expect("the MVP card is named");
    assert_eq!(format!("{name} {key}"), var("ALOGS_SIM_MVP"));
}
