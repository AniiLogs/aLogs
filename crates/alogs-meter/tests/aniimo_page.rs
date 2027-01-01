//! The Aniimo page: what is read goes to the right entry, and nothing that isn't certain is kept. (What the pictures say is
//! tested in the reader, alogs-reader/src/aniimo_page.rs.)

use alogs_meter::aniimo_page::{BUILDS_MAX, Build, load, of_parties, put, save, store_path, tidy};
use alogs_reader::aniimo_page::{Held, Skills};

fn turbo(level: i64, cp: i64, potential: [i64; 6]) -> Build {
    Build { aniimo: "Turbo · Basic Form".into(), at: 100, party: false, level, cp, gender: Some('m'), star: Some((5, 5)), perfect: Some(true), grade: None, personality: Some("ESFP".into()),
            potential: Some(potential), stats: Some([11088, 694, 294, 380, 394, 290]), second: None }
}

fn skills(e: &str, item_level: i64) -> Skills {
    Skills { skills: [Some("ui_skillicon_wind_march".into()), Some(e.into())], ultimate: Some("ui_skillicon_wind_4".into()), core_up: Some(true),
             item: Some(Held { icon: "ui_item_553031".into(), quality: 5, level: item_level }), no_item: false, ..Skills::default() }
}

const NOBODY: &dyn Fn(&Build) -> bool = &|_| false;

#[test]
fn a_reading_completes_the_one_before() {
    let mut all = vec![];
    let full = turbo(70, 3280, [5, 18, 5, 17, 9, 5]);
    let part = Build { potential: None, personality: None, perfect: None, ..full.clone() };
    assert!(put(&mut all, &part, NOBODY));
    assert!(put(&mut all, &Build { at: 200, party: true, ..full.clone() }, NOBODY));
    assert_eq!(all, [Build { at: 200, party: true, ..full.clone() }]);
    // seen again, less of it told this time: nothing new, nothing lost
    assert!(!put(&mut all, &Build { at: 300, ..part }, NOBODY));
    assert_eq!(all, [Build { at: 300, party: true, ..full }]);
}

/// The site's copy of a look, or one that an older aLogs sent, can know less of it than this PC does: nothing is taken away. A
/// later look that tells less is a new one: its skill may be the other one with that picture.
#[test]
fn a_copy_of_the_same_look_takes_nothing_away() {
    let second = |ids: [Option<&str>; 2]| Some(Skills { ids: ids.map(|i| i.map(str::to_string)), talent: ids[0].map(|_| "ui_feature_made_up".to_string()), ..skills("ui_skillicon_wind_twin", 15) });
    let here = Build { perfect: Some(false), grade: Some(2), second: second([Some("10"), Some("21")]), ..turbo(70, 3280, [5, 18, 5, 17, 9, 5]) };
    let mut all = vec![here.clone()];
    assert!(!put(&mut all, &Build { grade: None, second: second([None, None]), ..here.clone() }, NOBODY), "nothing new");
    assert_eq!(all, [here.clone()]);
    assert!(put(&mut all, &Build { at: here.at + 50, second: second([None, None]), ..here.clone() }, NOBODY));
    assert_eq!((&all[0].second, all[0].grade), (&second([None, None]), Some(2)));
}

#[test]
fn the_second_tab_goes_to_its_own_build_and_the_last_look_counts() {
    let first = turbo(70, 3280, [5, 18, 5, 17, 9, 5]);
    // (a place of the open party: who, level and CP are all that's known with it)
    let second = |at: i64, s: Skills| Build { aniimo: first.aniimo.clone(), at, party: true, level: 70, cp: 3280, second: Some(s), ..Build::default() };
    for swap in [false, true] {
        let mut all = vec![turbo(1, 188, [1; 6])];
        let mut two = [first.clone(), second(200, skills("ui_skillicon_wind_windslash", 15))];
        two[usize::from(swap)].at = 300;
        if swap {
            two.reverse();
        }
        for b in &two {
            assert!(put(&mut all, b, &|b| b.cp == 188), "{swap}");
        }
        assert_eq!(all[1..], [Build { at: if swap { 100 } else { 200 }, party: true, second: Some(skills("ui_skillicon_wind_windslash", 15)), ..first.clone() }], "{swap}");
        // another skill since, which isn't told: the old one isn't kept for it
        let now = Skills { skills: [Some("ui_skillicon_wind_march".into()), None], ..skills("", 15) };
        assert!(put(&mut all, &second(400, now.clone()), &|b| b.cp == 188));
        assert_eq!((all.len(), &all[1].second), (2, &Some(now)));
        assert_eq!(all[1].potential, first.potential, "the first tab's stay");
    }
    // two of the same level and CP: no telling whose skills they are
    let twin = Build { potential: Some([18, 5, 5, 17, 9, 5]), ..first.clone() };
    let mut all = vec![first.clone(), twin.clone()];
    assert!(!put(&mut all, &second(500, skills("ui_skillicon_wind_windslash", 15)), NOBODY));
    assert_eq!(all, [first.clone(), twin.clone()]);
    // (seen on its own first tab just before: it is)
    assert!(put(&mut all, &Build { second: Some(skills("ui_skillicon_wind_windslash", 15)), ..twin.clone() }, NOBODY));
    assert!(all.iter().all(|b| b.second.is_some() == (b.potential == twin.potential)));
}

#[test]
fn trained_since_takes_the_place_of_the_old_one() {
    let mut all = vec![];
    put(&mut all, &turbo(60, 2500, [5, 10, 5, 10, 9, 5]), NOBODY);
    put(&mut all, &turbo(70, 3280, [5, 18, 5, 17, 9, 5]), NOBODY);
    assert_eq!(all.iter().map(|b| b.cp).collect::<Vec<_>>(), [3280]);
    // another held item: another CP, the same Aniimo
    put(&mut all, &turbo(70, 3350, [5, 18, 5, 17, 9, 5]), NOBODY);
    assert_eq!(all.iter().map(|b| b.cp).collect::<Vec<_>>(), [3350]);
}

/// One of a party that was trained, and seen since only in storage: the party keeps what it had until its card says the new CP
/// together; then it is the new one's, and the old one goes.
#[test]
fn one_trained_since_moves_on_with_its_party() {
    use alogs_meter::battle_parties::{Party, Place, add_cps, has};
    let (before, now) = (Build { party: true, ..turbo(60, 2500, [5, 10, 5, 10, 9, 5]) }, Build { at: 200, ..turbo(70, 3280, [5, 18, 5, 17, 9, 5]) });
    let other = Build { aniimo: "Leafy · Basic Form".into(), at: 200, ..turbo(70, 3072, [1; 6]) };
    let party = |total: i64, cp: Option<Vec<Option<i64>>>| Party { name: "Wind".into(), places: vec![Place::Known(now.aniimo.clone()), Place::Empty, Place::Empty, Place::Empty], total: Some(total), cp };
    let mut runs = vec![vec![party(2500, Some(vec![Some(2500), None, None, None]))]];
    let mut all = vec![];
    for b in [&before, &now, &other] {
        put(&mut all, b, &|b| has(&runs, &b.aniimo, b.cp));
    }
    assert_eq!(all.len(), 3);
    assert!(!tidy(&mut all, &|b| has(&runs, &b.aniimo, b.cp)), "the party still has it");
    runs = vec![vec![party(3280, None)]];
    assert_eq!(of_parties(&all), [("Turbo · Basic Form", 2500), ("Turbo · Basic Form", 3280)], "one seen in storage alone isn't a party's");
    assert!(add_cps(&mut runs, &of_parties(&all)));
    assert_eq!(runs[0][0].cp, Some(vec![Some(3280), None, None, None]));
    assert!(tidy(&mut all, &|b| has(&runs, &b.aniimo, b.cp)));
    assert_eq!(all, [now, other]);
}

#[test]
fn the_games_preview_of_the_highest_level_is_never_kept_for_the_real_one() {
    let (real, preview) = (turbo(70, 3280, [5, 18, 5, 17, 9, 5]), turbo(70, 3280, [20; 6]));
    for looks in [[&real, &preview], [&preview, &real]] {
        let mut all = Vec::new();
        for (i, look) in looks.into_iter().enumerate() {
            // (a party has it: what stands at its place is this one)
            put(&mut all, &Build { at: i as i64, ..look.clone() }, &|_| true);
        }
        assert_eq!(all.iter().map(|b| b.potential).collect::<Vec<_>>(), [real.potential]);
    }
}

#[test]
fn several_of_a_kind_stay_apart() {
    let mut all = vec![];
    let main = turbo(70, 3280, [5, 18, 5, 17, 9, 5]);
    // what can't be the same one before: other letters, the other gender, a potential that was higher
    let others = [Build { personality: Some("INTJ".into()), ..turbo(1, 188, [1; 6]) }, Build { gender: Some('f'), ..turbo(1, 190, [1; 6]) }, turbo(50, 2000, [9, 1, 1, 1, 1, 1])];
    for b in others.iter().chain([&main]) {
        put(&mut all, b, NOBODY);
    }
    assert_eq!(all.len(), 4);
    // one that could be: kept while a party still has it
    let copy = turbo(60, 2600, [5, 10, 5, 10, 9, 5]);
    let mut kept = vec![copy.clone()];
    put(&mut kept, &main, &|b| b.cp == 2600);
    assert_eq!(kept.len(), 2);
    put(&mut kept, &main, NOBODY);
    assert_eq!(kept.len(), 1);
    // the same CP and level by chance, but another one
    let twin = Build { potential: Some([18, 5, 5, 17, 9, 5]), ..main.clone() };
    let mut all = vec![main.clone()];
    assert!(put(&mut all, &twin, NOBODY));
    assert_eq!(all, [main, twin]);
}

/// A player built the same Aniimo twice, with almost the same CP, and uses the one or the other: neither takes the other's place,
/// whichever is looked at last and whether or not a party has it.
#[test]
fn two_built_the_same_way_both_stay() {
    let with = |b: Build, core_up| Build { second: Some(Skills { core_up, ..skills("ui_skillicon_wind_windslash", 15) }), ..b };
    let cps = |all: &[Build]| { let mut v: Vec<i64> = all.iter().map(|b| b.cp).collect(); v.sort_unstable(); v };
    let pairs = [
        // the same letters, and nothing of the second is lower than the first's: it could be that one, trained
        (turbo(70, 3272, [6, 20, 4, 20, 9, 3]), turbo(70, 3301, [7, 20, 8, 20, 9, 5])),
        (turbo(70, 3272, [6, 20, 4, 20, 9, 3]), turbo(70, 3301, [6, 20, 8, 20, 9, 5])),
        // nothing left to train on either; one of them has its Core skill enhanced
        (turbo(70, 3500, [20; 6]), turbo(70, 3541, [20; 6])),
    ];
    for (i, (one, other)) in pairs.iter().enumerate() {
        for (a, b) in [(one, other), (other, one)] {
            let core = |x: &Build| Some(x.cp == other.cp);
            let mut all = vec![];
            for (n, look) in [a.clone(), b.clone(), with(a.clone(), core(a)), with(b.clone(), core(b)), a.clone(), b.clone()].into_iter().enumerate() {
                put(&mut all, &Build { at: n as i64, ..look }, NOBODY);
                assert!(n == 0 || cps(&all) == cps(&[one.clone(), other.clone()]), "{i}, look {n}: {:?}", cps(&all));
            }
            assert!(!tidy(&mut all, NOBODY) && all.len() == 2, "{i}");
            assert!(all.iter().all(|x| x.second.as_ref().unwrap().core_up == core(x)), "{i}: each with its own skills");
        }
    }
    // the very same one with another held item: nothing else is different, also its Core skill
    for (potential, core) in [([20; 6], Some(true)), ([5, 18, 5, 17, 9, 5], Some(false))] {
        let mut all = vec![];
        put(&mut all, &with(turbo(70, 3500, potential), core), NOBODY);
        put(&mut all, &with(turbo(70, 3530, potential), core), NOBODY);
        assert_eq!(cps(&all), [3530], "{potential:?}");
    }
    // enhanced ones never go back
    let mut all = vec![];
    put(&mut all, &with(turbo(70, 3541, [5, 18, 5, 17, 9, 5]), Some(true)), NOBODY);
    put(&mut all, &with(turbo(70, 3500, [5, 18, 5, 17, 9, 5]), Some(false)), NOBODY);
    assert_eq!(cps(&all), [3500, 3541]);
}

#[test]
fn the_one_that_was_swapped_for_another_of_its_kind_is_in_no_party_any_more() {
    use alogs_meter::battle_parties::{Party, Place, only_others};
    let party = |cp: Option<Vec<Option<i64>>>| Party { name: "Wind".into(), places: vec![Place::Known("Turbo · Basic Form".into()), Place::Unknown, Place::Empty, Place::Empty], total: None, cp };
    let now = |cp: i64, parties: Vec<Party>| only_others(&[parties], "Turbo · Basic Form", cp);
    let has = |cp: i64| party(Some(vec![Some(cp), None, None, None]));
    assert!(now(3272, vec![has(3301)]) && !now(3301, vec![has(3301)]));
    assert!(!now(3272, vec![has(3301), has(3272)]), "another party has it");
    assert!(!now(3272, vec![has(3301), party(None)]) && !now(3272, vec![party(None)]), "no telling");
    assert!(!only_others(&[vec![has(3301)]], "Leafy · Basic Form", 3272) && !now(3272, vec![]), "none of its kind there");
}

#[test]
fn kept_on_this_pc_and_never_more_than_the_site_takes() {
    let mut all = vec![];
    for i in 0..BUILDS_MAX as i64 + 5 {
        put(&mut all, &Build { aniimo: format!("Aniimo {i} · Basic Form"), at: i, ..turbo(70, 1000 + i, [1; 6]) }, &|b| b.cp == 1002);
    }
    assert_eq!(all.len(), BUILDS_MAX);
    assert!(all.iter().any(|b| b.cp == 1002) && !all.iter().any(|b| b.cp == 1003), "one of a party goes last");
    let mut all = vec![Build { at: 1, ..turbo(60, 1701, [9; 6]) }, Build { at: 2, ..turbo(60, 1700, [8; 6]) }];
    for i in 0..BUILDS_MAX as i64 {
        put(&mut all, &Build { aniimo: format!("Aniimo {i} · Basic Form"), at: 10 + i, ..turbo(1, 188, [1; 6]) }, &|_| false);
    }
    assert!(all.len() == BUILDS_MAX && all[0].cp == 1701 && all[1].at == 11, "one nobody built up goes before one that is, however long ago that was seen");
    let dir = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("aniimo-builds");
    let path = store_path(&dir, "100200300");
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, "not a list").unwrap();
    assert!(load(&path).is_empty());
    let plain = Build { gender: None, star: None, perfect: None, personality: None, potential: None, stats: None, ..turbo(1, 188, [1; 6]) };
    let half = Skills { skills: [None, Some("ui_skillicon_wind_windslash".into())], ..Skills::default() };
    let two = [Build { second: Some(skills("ui_skillicon_wind_windslash", 15)), ..turbo(70, 3280, [5, 18, 5, 17, 9, 5]) }, Build { cp: 189, second: Some(half), ..plain.clone() }, plain];
    save(&path, &two.iter().map(Build::json).collect::<Vec<_>>(), Some(5.0)).unwrap();
    assert_eq!(load(&path), two);
    let text = std::fs::read_to_string(&path).unwrap();
    let told = ["personality", "\"item\"", "\"skills\"", "null"].map(|k| text.matches(k).count());
    assert_eq!(told, [1, 1, 2, 1], "what wasn't told isn't there: {text}");
}

struct NoFrames;
impl alogs_meter::meter::Frames for NoFrames {
    fn grab(&mut self, _: usize, _: Option<f64>) -> Option<alogs_pil::Image> { None }
    fn window(&mut self) -> Option<usize> { None }
}
struct Quiet;
impl alogs_meter::meter::Out for Quiet {
    fn out(&mut self, _: &str, _: alogs_pyval::Value) {}
}

/// "Forget" pressed in aLogs after the last look: what the meter still has of it never comes back.
#[test]
fn forgotten_stays_forgotten() {
    let data = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("aniimo-forget");
    let _ = std::fs::remove_dir_all(&data);
    let env = alogs_meter::env::Env::new(data.join("res"), data.clone());
    let args = alogs_meter::meter::Args { cfg: alogs_protocol::settings::defaults(), duration: 180.0, level: None, boss_id: None, replay: true, no_submit: true,
                                          no_debug_frames: true, no_overlay: true, no_auto_click: true, player_log: std::path::PathBuf::new() };
    let mut m = alogs_meter::meter::Meter::new(env, args, Box::new(alogs_reader::ocr::NoOcr), None);
    m.uid = Some("100200300".into());
    let (builds, parties) = (store_path(&data, "100200300"), alogs_meter::battle_parties::store_path(&data, "100200300"));
    save(&builds, &[turbo(70, 3280, [5; 6]).json()], None).unwrap();
    let four = ["Turbo", "Leafy", "Glacy", "Hexxin"].map(|n| alogs_meter::battle_parties::Place::Known(format!("{n} · Basic Form"))).to_vec();
    let party = alogs_meter::battle_parties::Party { name: "Fire".into(), places: four, total: Some(9000), cp: None };
    alogs_meter::battle_parties::save(&parties, &[vec![party]], None).unwrap();
    m.teams_known(100.0);
    assert_eq!((m.page.builds.len(), m.parties.runs.len()), (1, 1));
    std::fs::remove_file(&builds).unwrap();
    std::fs::remove_file(&parties).unwrap();
    (m.page.changed_at, m.parties.changed_at) = (Some(100.0), Some(100.0));
    for now in [200.0, 300.0] {
        m.battle_parties_send(false, now);
        m.aniimo_page_send(false, now);
        assert!(m.page.builds.is_empty() && m.parties.runs.is_empty() && !builds.exists() && !parties.exists());
    }
}

/// By hand: the player's own way through the Aniimo page, a folder of PNGs in order, each looked at a few times (private, never in the
/// repository). `ALOGS_ICONS=... ALOGS_FONT=... [ALOGS_OCR=...ocr-helper.exe] ALOGS_PAGES=<folder> [ALOGS_HEIGHT=1080] cargo test -p
/// alogs-meter --release --test aniimo_page -- --ignored --nocapture` (without the OCR helper the parties have no names)
#[test]
#[ignore = "needs real pages, and the game's icons and font"]
fn real_pages() {
    use alogs_meter::{env::Env, meter::{Args, Meter}};
    use alogs_pil::{Filter, Image, Mode};
    use alogs_reader::gamefont::{FONT_NAME, GameFont};
    use std::path::PathBuf;
    let var = |k: &str| PathBuf::from(std::env::var(k).unwrap_or_else(|_| panic!("set {k}")));
    let height: usize = std::env::var("ALOGS_HEIGHT").ok().and_then(|h| h.parse().ok()).unwrap_or(2160);
    let data = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("aniimo-page-real-{height}"));
    let _ = std::fs::remove_dir_all(&data);
    std::fs::create_dir_all(&data).unwrap();
    let env = Env::new(data.join("res"), data.clone());
    let args = Args { cfg: alogs_protocol::settings::defaults(), duration: 180.0, level: None, boss_id: None, replay: true,
                      no_submit: true, no_debug_frames: true, no_overlay: true, no_auto_click: true, player_log: PathBuf::new() };
    let mut m = match std::env::var("ALOGS_OCR") {
        Ok(helper) => Meter::new(env, args, Box::new(alogs_reader::ocr::Ocr::new(std::path::Path::new(&helper)).expect("the OCR helper")), None),
        Err(_) => Meter::new(env, args, Box::new(alogs_reader::ocr::NoOcr), None),
    };
    m.icons = alogs_reader::icons::Icons::open(&var("ALOGS_ICONS"));
    m.icons_state = Some("ready".into());
    m.font_reader = GameFont::load(&var("ALOGS_FONT"), None, FONT_NAME).ok().map(alogs_reader::names::NameReader::new);
    m.font_tried = true;
    m.uid = Some("100200300".into());
    let mut shots: Vec<PathBuf> = std::fs::read_dir(var("ALOGS_PAGES")).unwrap().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e == "png")).collect();
    shots.sort();
    let (mut now, mut before) = (1_800_000_000.0, (0, 0));
    for p in &shots {
        let mut im = Image::open_png(p).unwrap().convert(Mode::Rgb);
        if height != im.height {
            im = im.resize(im.width * height / im.height, height, Some(Filter::Lanczos));
        }
        let mut took = vec![];
        for _ in 0..6 {
            now += 1.1;
            m.env.fixed_now.set(Some(now));
            let t = std::time::Instant::now();
            m.frame_full = true;
            m.list_watch(&mut NoFrames, &im, now);
            m.read_screen(&mut NoFrames, &mut Quiet, &im, now, &indexmap::IndexMap::new());
            took.push((t.elapsed().as_secs_f64() * 1e3).round());
        }
        println!("{} list {} page {}", p.file_name().unwrap().to_string_lossy(), m.battle_parties_up(&im), m.aniimo_page_up(&im));
        let known = (m.page.builds.len(), m.parties.runs.iter().map(Vec::len).sum::<usize>());
        if known != before {
            println!("{} {took:?} ms: {} builds, {} parties", p.file_name().unwrap().to_string_lossy(), known.0, known.1);
            before = known;
        }
    }
    m.aniimo_page_send(false, now + 9.0);
    m.battle_parties_send(false, now + 9.0);
    for f in ["aniimo-builds", "battle-parties"] {
        println!("{}", std::fs::read_to_string(data.join(f).join("100200300.json")).unwrap_or_default().split_whitespace().collect::<Vec<_>>().join(" "));
    }
}
