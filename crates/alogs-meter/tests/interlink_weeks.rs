//! Season 2's Interlink weeks (5000 to 5005, `res/boss_rush_cycles.json`), every fight of every week as the meter
//! meets it: its title in each of the game's languages picks this week's boss, its fight has the week's own place
//! (left, middle, right), order and HP bars, a two-boss fight knows who comes next, and the lobby of one, which names
//! both bosses, is that fight's. Made-up reads from the shipped game data, a fake clock.

use alogs_gamedata::gamewords::{Canon, LANGS, Words, shipped_words};
use alogs_meter::env::Env;
use alogs_meter::meter::{Args, Meter, Out};
use alogs_meter::payloads::slot_of;
use alogs_pyval::Value;
use alogs_reader::boss::{self, GRADE_BASE};
use alogs_reader::ocr::NoOcr;
use alogs_reader::parse::parse_title;
use std::path::{Path, PathBuf};

struct Quiet;
impl Out for Quiet {
    fn out(&mut self, _: &str, _: Value) {}
}

fn res() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("res")
}

fn meter(name: &str) -> Meter {
    let data = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&data);
    std::fs::create_dir_all(&data).unwrap();
    let mut env = Env::new(res(), data);
    env.write_files = false;
    let args = Args { cfg: alogs_protocol::settings::defaults(), duration: 180.0, level: None, boss_id: None, replay: false,
                      no_submit: true, no_debug_frames: true, no_overlay: true, no_auto_click: true, player_log: PathBuf::new() };
    Meter::new(env, args, Box::new(NoOcr), None)
}

struct Fight {
    week: &'static str,
    /// An hour into the week.
    at: f64,
    slot: &'static str,
    first: &'static str,
    second: Option<&'static str>,
}

/// The weeks as the game's own tables have them (bossrush_cycle_data and bossrush_guanka_data, build 4238634).
fn fights() -> Vec<Fight> {
    type Week = (&'static str, f64, [(&'static str, Option<&'static str>); 3]);
    let weeks: [Week; 6] = [
        ("5000", 1_796_868_000.0, [("80000108", None), ("80000104", None), ("80000125", None)]),
        ("5001", 1_797_451_200.0, [("80000103", None), ("80000127", None), ("80000102", None)]),
        ("5002", 1_798_056_000.0, [("80000125", None), ("80000126", None), ("80000116", None)]),
        ("5003", 1_798_660_800.0, [("80000127", None), ("80000103", Some("80000114")), ("80000095", None)]),
        ("5004", 1_799_265_600.0, [("80000104", None), ("80000116", Some("80000110")), ("80000099", None)]),
        ("5005", 1_799_870_400.0, [("80000109", None), ("80000126", Some("80000125")), ("80000110", None)]),
    ];
    weeks
        .into_iter()
        .flat_map(|(week, start, bosses)| {
            ["left", "middle", "right"].into_iter().zip(bosses).map(move |(slot, (first, second))| Fight { week, at: start + 3600.0, slot, first, second })
        })
        .collect()
}

fn title(m: &Meter, id: &str) -> String {
    m.catalog.iter().find(|r| r["table"] == "puppet_data" && r["puppetId"] == id).unwrap_or_else(|| panic!("no boss {id}"))["bossTitle_en"].clone()
}

fn wordings<'a>(w: &'a Words, en: &str) -> &'a [String] {
    w.iter().find(|p| p.0 == en).map_or(&[], |p| p.1.as_slice())
}

#[test]
fn every_fight_is_the_week_s_own() {
    let mut m = meter("interlink-weeks-fights");
    for f in fights() {
        m.env.fixed_now.set(Some(f.at));
        assert_eq!(m.env.schedule.active_cycle_id(f.at).as_deref(), Some(f.week));
        for (n, id) in [(1, Some(f.first)), (2, f.second)] {
            let Some(id) = id else { continue };
            let what = format!("week {} {} {id}", f.week, f.slot);
            let name = title(&m, id);
            let (row, kinds) = boss::pick_boss(&m.catalog, &name, true, None, &m.env.schedule, f.at);
            let row = row.unwrap_or_else(|| panic!("{what}: {name} not picked"));
            assert_eq!((row["puppetId"].as_str(), kinds), (id, 1), "{what}: {name}");
            assert!(boss::boss_max_hp(&row, 60, None).is_some_and(|hp| hp > 1_000_000), "{what}: its HP");
            assert!(boss::boss_break_points(&m.env.res, &row, 60.0).is_some_and(|b| b > 0.0), "{what}: its BREAK gauge");
            // its place in the week, and the HP bars that go with it
            let (slot, order, other) = m.env.schedule.stage_of(Some(id), None, f.at);
            let want = f.second.map(|s| if n == 1 { (1, s.to_string()) } else { (2, f.first.to_string()) });
            assert_eq!((slot, order.zip(other)), (Some(f.slot), want), "{what}");
            let bars = m.env.schedule.grade_column(Some(id), f.at);
            assert_eq!(bars, match (f.second, n) { (None, _) => GRADE_BASE, (_, 1) => "bossHpLossPercent_2", _ => "bossHpLossPercent_3" }, "{what}");
            // what a run of it is sent with
            let sent = slot_of(&m.env.schedule, &Value::Str(f.week.into()), &Value::Str(id.into()));
            assert_eq!((sent.get("slot").as_str(), sent.get("split").as_i64()), (Some(f.slot), Some(1)), "{what}");
        }
        // the fight itself: who comes next
        let row = m.catalog.iter().find(|r| r["table"] == "puppet_data" && r["puppetId"] == f.first).unwrap().clone();
        let name = title(&m, f.first);
        m.start_fight(&mut Quiet, row, 60, &name, true, "test");
        let next = m.fight.as_ref().unwrap().partner.as_ref().map(|p| p["puppetId"].clone());
        assert_eq!(next.as_deref(), f.second, "week {} {}: who comes next", f.week, f.slot);
        m.fight = None;
    }
}

#[test]
fn every_boss_title_reads_in_every_language() {
    let m = meter("interlink-weeks-titles");
    let mut bad = vec![];
    for l in LANGS.iter().filter(|l| l.code != "en") {
        let w = shipped_words(&res().join("game_words.json"), l.code).unwrap();
        let c = Canon::new(l.code, &w).unwrap();
        let lv = wordings(&w, "Lv. {0}")[0].replace("{0}", "60");
        for f in fights() {
            for id in [Some(f.first), f.second].into_iter().flatten() {
                let names = wordings(&w, &title(&m, id));
                if names.is_empty() {
                    bad.push(format!("{} {id}: no wording", l.code));
                }
                for name in names {
                    let english = c.apply(&format!("{lv} {name}"));
                    let (level, read) = parse_title(Some(&english));
                    let got = boss::pick_boss(&m.catalog, &read, true, None, &m.env.schedule, f.at).0.map(|r| r["puppetId"].clone());
                    if level != Some(60) || got.as_deref() != Some(id) {
                        bad.push(format!("{} week {} {id}: {name:?} -> {english:?}: {level:?} {got:?}", l.code, f.week));
                    }
                }
            }
        }
    }
    assert!(bad.is_empty(), "{} misses:\n{}", bad.len(), bad.join("\n"));
}

/// The Party screen of a two-boss fight names both bosses in one line. Until aLogs 0.1.46 that matched neither, so a
/// lobby longer than the battle prep's three minutes lost the fight's start on its bar's first frame.
#[test]
fn a_two_boss_lobby_is_its_fight_s() {
    let m = meter("interlink-weeks-lobby");
    for f in fights() {
        m.env.fixed_now.set(Some(f.at));
        let first = title(&m, f.first);
        assert_eq!(m.cycle_boss(&first), first, "week {} {}: alone", f.week, f.slot);
        let Some(second) = f.second.map(|s| title(&m, s)) else { continue };
        for text in [format!("{first} {second}"), format!("{first} / {second}"), format!("{first}{second}").replacen('l', "I", 2)] {
            assert_eq!(m.cycle_boss(&text), first, "week {}: {text:?}", f.week);
        }
        // the second alone is still itself (Meter::stage_first makes it the fight's)
        assert_eq!(m.cycle_boss(&second), second, "week {}", f.week);
    }
    // what isn't a boss's name still matches nothing
    for text in ["", "chat", "66", "Egg Heist Team Mode Normal"] {
        assert_eq!(m.cycle_boss(text), "", "{text:?}");
    }
}

type Pictures = std::sync::Arc<std::sync::Mutex<indexmap::IndexMap<String, alogs_pil::Image>>>;

/// An OCR that answers what it is told and keeps the pictures it was given.
struct Told(Vec<(&'static str, String)>, Pictures);
impl alogs_reader::ocr::Reader for Told {
    fn read(&self, images: &indexmap::IndexMap<String, alogs_pil::Image>, _: &indexmap::IndexMap<String, usize>, _: &indexmap::IndexMap<String, alogs_pil::Image>) -> indexmap::IndexMap<String, String> {
        self.1.lock().unwrap().extend(images.clone());
        self.0.iter().filter(|a| images.contains_key(a.0)).map(|a| (a.0.to_string(), a.1.clone())).collect()
    }
    fn cached(&self, _: &indexmap::IndexMap<String, alogs_pil::Image>, _: &indexmap::IndexMap<String, usize>) -> bool { true }
    fn language(&self) -> Option<String> { Some("en-US".into()) }
    fn started(&self) -> bool { true }
}

struct NoFrames;
impl alogs_meter::meter::Frames for NoFrames {
    fn grab(&mut self, _: usize, _: Option<f64>) -> Option<alogs_pil::Image> { None }
    fn window(&mut self) -> Option<usize> { None }
}

/// The battle prep screen of Season 2: the label under the boss names its place ("Center", not "Middle") before the
/// boss and its element. With no readable name at the top left the place, or the label's own name, still says which
/// fight it is.
#[test]
fn the_battle_prep_s_label_names_the_fight() {
    let mut m = meter("interlink-weeks-prep");
    let blank = alogs_pil::Image::new(alogs_pil::Mode::Rgb, 1920, 1080, &[20, 20, 60]);
    for f in fights() {
        m.env.fixed_now.set(Some(f.at));
        let name = title(&m, f.first);
        let place = match f.slot { "left" => "Left", "right" => "Right", _ => "Centev" };
        for label in [format!("{place} / x"), format!("/ {name} / Light"), format!("{place} / {name} / Earth")] {
            m.prep_boss = None;
            m.egg.stats_seen = 0.0;
            m.ocr = Box::new(Told(vec![("n", "01'\"nr".into()), ("label", label.clone())], Pictures::default()));
            m.prep_screen(&mut NoFrames, &mut Quiet, &blank, f.at, 1920.0, 0.0, 1080.0, "Best score: 0 | 0");
            let got = m.prep_boss.as_ref().map(|p| p.1["puppetId"].as_str());
            assert_eq!(got, Some(f.first), "week {} {}: {label:?}", f.week, f.slot);
        }
    }
    assert_eq!(alogs_meter::party::prep_slot("alpha somebody / light"), None, "an element, not the right place");
}

/// Where that screen's two names are: white on a pale sky at the top left, whose own signs are no letters, and the slanted
/// label in the scene, higher up than before Season 2.
#[test]
fn the_battle_prep_s_names_are_where_season_2_has_them() {
    use alogs_pil::{Image, Mode};
    let kept = |sky: [u8; 3], white: Option<(i64, i64)>| -> Pictures {
        let mut m = meter(&format!("interlink-weeks-prep-place-{}-{white:?}", sky[0]).replace([' ', '(', ')', ','], ""));
        let mut im = Image::new(Mode::Rgb, 1920, 1080, &[20, 20, 60]);
        im.paste(&Image::new(Mode::Rgb, 1920, 160, &sky), 0, 0);
        im.paste(&Image::new(Mode::Rgb, 60, 60, &[150, 170, 220]), 200, 30); // (a sign in the sky)
        if let Some((x, y)) = white {
            im.paste(&Image::new(Mode::Rgb, 40, 12, &[255; 3]), x, y);
        }
        let kept = Pictures::default();
        m.ocr = Box::new(Told(vec![], kept.clone()));
        m.prep_screen(&mut NoFrames, &mut Quiet, &im, 1_798_059_600.0, 1920.0, 0.0, 1080.0, "Best score: 0 | 0");
        kept
    };
    let ink = |p: &Pictures, key: &str| p.lock().unwrap()[key].histogram(None)[..128].iter().sum::<u64>() as f64;
    let sky = kept([214, 218, 224], None);
    assert_eq!((ink(&sky, "n"), ink(&sky, "label")), (0.0, 0.0), "the sky is no text");
    assert!(ink(&kept([214, 218, 224], Some((160, 50))), "n") > 100.0, "the name is");
    // the label's place line and name, as shares of a 3840x2160 picture (24 Dec)
    for at in [(500, 745), (700, 730), (540, 790)] {
        assert!(ink(&kept([214, 218, 224], Some(at)), "label") > 100.0, "{at:?}");
    }
}

/// Run History judges a middle fight by its points only in the weeks it knows to have one boss there. This fails when
/// new weeks came with the game data: put those with one boss into `one_boss_in_the_middle` (first check that the
/// season still gives its points the same way).
#[test]
fn run_history_knows_which_middle_fights_have_one_boss() {
    let weeks: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(res().join("boss_rush_cycles.json")).unwrap()).unwrap();
    let weeks = weeks.as_array().unwrap();
    assert!(!weeks.is_empty());
    for w in weeks {
        let week = w["cycle"].as_str().unwrap();
        let one = w["bossIds2"][1].as_i64().is_none_or(|b| b == 0);
        assert_eq!(alogs_history::track::one_boss_in_the_middle(week.parse().unwrap()), one, "week {week}");
    }
}

/// The place says one fight and the name another: neither is taken.
#[test]
fn a_battle_prep_that_says_two_fights_says_none() {
    let mut m = meter("interlink-weeks-prep-two");
    let blank = alogs_pil::Image::new(alogs_pil::Mode::Rgb, 1920, 1080, &[20, 20, 60]);
    for week in fights().chunks(3) {
        for (place, of) in [("Left", 2), ("Right", 0), ("Center", 0), ("Left", 0), ("Center", 1), ("Right", 2)] {
            let f = &week[of];
            m.env.fixed_now.set(Some(f.at));
            (m.prep_boss, m.egg.stats_seen) = (None, 0.0);
            m.ocr = Box::new(Told(vec![("n", title(&m, f.first)), ("label", format!("{place} / x"))], Pictures::default()));
            m.prep_screen(&mut NoFrames, &mut Quiet, &blank, f.at, 1920.0, 0.0, 1080.0, "Best score: 0 | 0");
            let own = place == ["Left", "Center", "Right"][of];
            assert_eq!(m.prep_boss.as_ref().map(|p| p.1["puppetId"].as_str()), own.then_some(f.first), "week {} {place} with {}'s name", f.week, f.slot);
        }
    }
}

/// Full stars under the clock are no clear when the points say the boss was still up: the leader ended the run, and the
/// short line that says so wasn't read.
#[test]
fn a_run_ended_with_the_boss_up_is_no_clear() {
    let side = fights().into_iter().find(|f| f.week == "5002" && f.slot == "left").unwrap();
    for (score, want) in [("21,340", false), ("22,500", false), ("25,000", true), ("26,120", true)] {
        assert_eq!(result_of(side.at, side.first, "20", score)["cleared"].as_bool(), Some(want), "{score}");
    }
}

/// The leaderboards' part and Run History's know nothing of each other, so each has this rule: they say the same.
#[test]
fn both_rules_for_a_boss_still_up_say_the_same() {
    for cap in [20, 40] {
        for (stars, score) in (0..=cap).flat_map(|stars| (0..cap * 1300).step_by(125).flat_map(move |s| [(stars, s), (stars, s + 1)])) {
            let screen = alogs_history::track::Screen { stars: Some(stars), star_cap: Some(cap), score: Some(score), week: Some(5002), ..Default::default() };
            let history = alogs_history::track::down_by_points(&screen) == Some(false);
            assert_eq!(alogs_meter::results_parse::still_up(Some(stars), cap, Some(score)), history, "{stars} of {cap} stars, {score}");
        }
    }
    assert!(!alogs_meter::results_parse::still_up(None, 20, Some(21_000)) && !alogs_meter::results_parse::still_up(Some(20), 20, None));
}

/// A boss this week's list doesn't have: 20 stars can be half of them, in the center. Whether it was a clear isn't said then (the
/// website knows the boss's place); 40 are all of them anywhere.
#[test]
fn a_boss_without_a_place_in_the_week_is_no_sure_clear() {
    let week = fights().into_iter().find(|f| f.week == "5002").unwrap();
    let other = fights().into_iter().find(|f| f.week == "5000" && f.slot == "left").unwrap();
    assert!(!fights().iter().any(|f| f.week == "5002" && f.first == other.first));
    for (stars, score, want) in [("20", "25,000", None), ("12", "12,300", Some(false)), ("40", "50,000", Some(true))] {
        let got = result_of(week.at, other.first, stars, score);
        assert_eq!(got["cleared"].as_bool(), want, "{stars} stars: {got}");
        assert!(got["star_cap"].is_null(), "{stars} stars: {got}");
    }
}

/// What is kept of a run's result: this boss fought at this time, ended in 95 seconds with these stars and this score.
fn result_of(at: f64, boss: &str, stars: &str, score: &str) -> serde_json::Value {
    let mut m = meter(&format!("interlink-weeks-up-{boss}-{}", score.replace(',', "")));
    m.env.fixed_now.set(Some(at));
    let row = m.catalog.iter().find(|r| r["table"] == "puppet_data" && r["puppetId"] == boss).unwrap().clone();
    let name = title(&m, boss);
    m.start_fight(&mut Quiet, row, 60, &name, true, "test");
    (m.fight.as_mut().unwrap().damage, m.fight.as_mut().unwrap().elapsed) = (50_000_000, 95.0);
    m.env.fixed_now.set(Some(at + 95.0));
    m.end_fight(&mut Quiet, "test");
    let rating = [stars; 3].join(" ");
    let said = [("rating", rating.as_str()), ("score", score), ("time", "95s 95s 95s"), ("name0", "Quillon"), ("stat0", "Total Damage Dealt / 123456")];
    m.ocr = Box::new(Told(said.iter().map(|(k, v)| (*k, v.to_string())).collect(), Pictures::default()));
    let card = alogs_pil::Image::new(alogs_pil::Mode::Rgb, 1920, 1080, &[250, 250, 250]);
    for look in 0..4 {
        let now = at + 97.0 + look as f64;
        m.env.fixed_now.set(Some(now));
        m.result_screen(&mut NoFrames, &mut Quiet, &card, now, 1920.0, 0.0, 1080.0, "Challenge Complete", None);
    }
    let csv = m.last_fight.as_ref().unwrap().0.csv_name.clone();
    let kept = std::fs::read_to_string(m.env.data.join("logs/fights").join(format!("{csv}.json"))).unwrap();
    let kept: serde_json::Value = serde_json::from_str(&kept).unwrap();
    assert_eq!((kept["result"]["rating_stars"].as_i64(), kept["result"]["time_s"].as_i64()), (stars.parse().ok(), Some(95)), "{}", kept["result"]);
    kept["result"].clone()
}
