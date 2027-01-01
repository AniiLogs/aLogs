//! Holo-Battle Sim's Training Details screen: recognised by its button or title, its five portraits named from the
//! game's head art, the level giving the difficulty, and the read sent with the run's Victory as `setup.prep`, the
//! Aniimo the Victory's team doesn't hold marked as the swap. A made-up icon cache and screen, a stand-in OCR.

use alogs_meter::env::Env;
use alogs_meter::meter::{Args, Frames, Meter, Out};
use alogs_meter::payloads::sim_payload;
use alogs_meter::sim_details::{TD_SLOT_PITCH, TD_SLOT_X, TD_SLOT_Y, TD_SQUARE, difficulty_of, merge_details, parse_cp, parse_level, parse_style, parse_trial, training_details, trial_from_names};
use alogs_pil::{Filter, Image, Mode};
use alogs_pyval::{Dict, Value, dict};
use alogs_reader::icons::{CACHE_VERSION, Icons};
use alogs_reader::ocr::Reader;
use indexmap::IndexMap;
use std::path::PathBuf;

struct FakeOcr(IndexMap<String, String>);
impl Reader for FakeOcr {
    fn read(&self, images: &IndexMap<String, Image>, _: &IndexMap<String, usize>, _: &IndexMap<String, Image>) -> IndexMap<String, String> {
        images.keys().map(|k| (k.clone(), self.0.get(k).cloned().unwrap_or_default())).collect()
    }
    fn cached(&self, _: &IndexMap<String, Image>, _: &IndexMap<String, usize>) -> bool { true }
    fn language(&self) -> Option<String> { Some("en-US".into()) }
    fn started(&self) -> bool { true }
}

struct NoFrames;
impl Frames for NoFrames {
    fn grab(&mut self, _: usize, _: Option<f64>) -> Option<Image> { None }
    fn window(&mut self) -> Option<usize> { None }
}

#[derive(Default)]
struct Log(Vec<(String, Value)>);
impl Out for Log {
    fn out(&mut self, kind: &str, data: Value) { self.0.push((kind.to_string(), data)); }
}

/// The made-up Aniimo: (head key, name). The last is in the cache but not on the screen.
const ANIIMO: [(&str, &str); 6] = [("101", "Irisalis"), ("102", "Leafy"), ("103", "Somniwing"), ("104", "Turbo"), ("105", "Hexxin"), ("106", "Glacy")];

/// A head picture of blocks in colours of its own (96 px, opaque, as the game's heads are in the cache).
fn head_art(seed: u32) -> Image {
    let mut im = Image::new(Mode::Rgba, 96, 96, &[0, 0, 0, 255]);
    let mut x: u32 = seed.wrapping_mul(2_654_435_761).wrapping_add(12345);
    let mut cells = [[[0u8; 3]; 8]; 8];
    for row in cells.iter_mut() {
        for c in row.iter_mut() {
            for v in c.iter_mut() {
                x = x.wrapping_mul(1_103_515_245).wrapping_add(12345);
                *v = (x >> 16) as u8;
            }
        }
    }
    for y in 0..96 {
        for xx in 0..96 {
            let c = cells[y / 12][xx / 12];
            im.putpixel(xx, y, &[c[0], c[1], c[2], 255]);
        }
    }
    im
}

fn icons(dir: &std::path::Path) -> Icons {
    std::fs::create_dir_all(dir.join("heads")).unwrap();
    let mut heads = serde_json::Map::new();
    for (i, (key, name)) in ANIIMO.iter().enumerate() {
        head_art(i as u32 + 1).save_png(&dir.join("heads").join(format!("{key}.png"))).unwrap();
        heads.insert(key.to_string(), serde_json::Value::String(name.to_string()));
    }
    let meta = serde_json::json!({ "version": CACHE_VERSION, "heads": heads, "buffs": {},
        "sim": { "0": { "name": "Energy", "core": "Energizing Bracer" }, "2": { "name": "Defense", "core": "Reflective Barrier" } } });
    std::fs::write(dir.join("icons.json"), meta.to_string()).unwrap();
    Icons::open(dir).expect("the test's icon cache")
}

/// A 1600x900 Training Details screen: the first five made-up Aniimo's heads in slots 01-05 (the text is the stand-in
/// OCR's).
fn screen() -> Image {
    let (u, h) = (1600.0, 900.0);
    let mut im = Image::new(Mode::Rgb, 1600, 900, &[205, 200, 196]);
    let side = (u * TD_SQUARE).round_ties_even() as usize;
    for i in 0..5 {
        let (cx, cy) = (u * (TD_SLOT_X + TD_SLOT_PITCH * i as f64), h * TD_SLOT_Y);
        let art = head_art(i as u32 + 1).convert(Mode::Rgb).resize(side, side, Some(Filter::Bilinear));
        im.paste(&art, (cx - side as f64 / 2.0).round_ties_even() as i64, (cy - side as f64 / 2.0).round_ties_even() as i64);
    }
    im
}

fn ocr(pairs: &[(&str, &str)]) -> IndexMap<String, String> {
    pairs.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect()
}

fn meter(name: &str, text: IndexMap<String, String>) -> Meter {
    let data = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&data);
    std::fs::create_dir_all(&data).unwrap();
    let env = Env::new(data.join("res"), data.clone());
    env.fixed_now.set(Some(1_800_000_000.0));
    let args = Args { cfg: alogs_protocol::settings::defaults(), duration: 180.0, level: None, boss_id: None, replay: true,
                      no_submit: true, no_debug_frames: true, no_overlay: true, no_auto_click: true, player_log: PathBuf::new() };
    let mut m = Meter::new(env, args, Box::new(FakeOcr(text)), None);
    m.icons = Some(icons(&data.join("icons-cache")));
    m.icons_state = Some("ready".into());
    m.font_tried = true; // no game font: the numbers are the OCR's
    m
}

fn screen_text() -> IndexMap<String, String> {
    ocr(&[("tdtrial", "Earth Training"), ("tdlv", "Lv. 73"), ("tdstyle", "Energy"),
          ("tdcp0", "4234"), ("tdcp1", "3072"), ("tdcp2", "3171"), ("tdcp3", "3188"), ("tdcp4", "3352")])
}

fn heads(pairs: &[(&str, &str)]) -> IndexMap<String, String> {
    ocr(pairs)
}

fn names(party: &Value) -> Vec<String> {
    party.as_list().unwrap().iter().map(|p| p.get("name").py_str()).collect()
}

/// A Victory as sim_result leaves it: its trial and difficulty, and the team its cards named (four Aniimo).
fn victory(difficulty: &str, style: Option<&str>) -> Dict {
    let team = Value::List(["Irisalis", "Leafy", "Somniwing", "Hexxin"].iter().enumerate()
        .map(|(i, n)| dict([("name", Value::Str(n.to_string())), ("level", Value::Int(70)), ("mvp", Value::Bool(i == 0))])).collect());
    let mut setup = dict([("team", team)]);
    if let (Some(s), Value::Dict(d)) = (style, &mut setup) {
        d.insert("style".into(), Value::Str(s.into()));
    }
    dict([("time_s", Value::Int(325)), ("trial", Value::Str("Earth Training".into())), ("element", Value::Str("Earth".into())),
          ("difficulty", Value::Str(difficulty.into())), ("setup", setup)])
        .as_dict().cloned().unwrap()
}

#[test]
fn the_training_details_screen_is_recognised() {
    assert!(training_details(&heads(&[("td", "Start Training")])));
    assert!(training_details(&heads(&[("td", "O Start Training")])));
    assert!(training_details(&heads(&[("h", "Training De")])));
    assert!(!training_details(&heads(&[("h", "Party"), ("td", "")])));
    assert!(!training_details(&heads(&[("h", "Training"), ("td", "Reset")])));
    assert_eq!(alogs_meter::screens::screen_spotted(&heads(&[("td", "Start Training")])), Some("Training Details"));
}

#[test]
fn the_screen_s_text_reads() {
    assert_eq!(parse_trial("Earth Training"), Some("Earth Training".into()));
    assert_eq!(parse_trial("earth  training\n"), Some("Earth Training".into()));
    assert_eq!(parse_trial("Training of Flame"), Some("Training of Flame".into()));
    assert_eq!(parse_trial("Recommended"), None);
    // the game's own names: any trial, spelled as the game spells it, the longest name that fits
    let names = ["Water Challenge", "Earth Training", "Training of Flame", "Flame"];
    assert_eq!(trial_from_names("water  challenge\n", names), Some("Water Challenge".into()));
    assert_eq!(trial_from_names("Training of Flame", names), Some("Training of Flame".into()));
    assert_eq!(trial_from_names("Recommended", names), None);
    assert_eq!(parse_level("Lv. 73"), Some(73));
    assert_eq!(parse_level("Lv.6O"), Some(60));
    assert_eq!(parse_level("73"), Some(73));
    assert_eq!(parse_level("Lv."), None);
    // since Season 2 the line says more, and only what follows "Lv" is the level
    assert_eq!(parse_level("Recommended: Lv. 73 CP 3600"), Some(73));
    assert_eq!(parse_level("Recommended: Lv. 65 CP 3300 'O"), Some(65));
    assert_eq!(parse_level("Recommended: Lv. 6O CP 2900"), Some(60));
    assert_eq!(parse_level("Recommended: Lv."), None);
    assert_eq!(parse_level("Recommended: Lv. CP 3600"), None);
    assert_eq!(parse_level("CP 360"), None);
    assert_eq!(parse_level("Recommended Aniimo 10"), None);
    assert_eq!(parse_cp("4234"), Some(4234));
    assert_eq!(parse_cp(" 3 072"), Some(3072));
    assert_eq!(parse_cp(""), None);
    let styles = vec!["Energy".to_string(), "Defense".to_string()];
    assert_eq!(parse_style("Energy", &styles), Some("Energy".into()));
    assert_eq!(parse_style("Enerqy", &styles), Some("Energy".into()));
    assert_eq!(parse_style("A Training Style", &styles), None);
    assert_eq!(parse_style("Energy", &[]), Some("Energy".into()));
    assert_eq!(difficulty_of(50), Some("Easy"));
    assert_eq!(difficulty_of(55), Some("Normal"));
    assert_eq!(difficulty_of(60), Some("Hard"));
    assert_eq!(difficulty_of(63), Some("Challenge"));
    assert_eq!(difficulty_of(65), Some("Challenge"));
    assert_eq!(difficulty_of(73), Some("Trial"));
    assert_eq!(difficulty_of(70), None);
}

#[test]
fn the_five_slots_are_named_and_sent_with_the_run_the_swap_marked() {
    let mut m = meter("sim-details", screen_text());
    let now = 1_800_000_000.0;
    m.read_screen(&mut NoFrames, &mut Log::default(), &screen(), now, &heads(&[("td", "Start Training")]));
    let d = m.sim.details.clone().expect("the Training Details read");
    assert_eq!(d.at("trial").py_str(), "Earth Training");
    assert_eq!(d.at("level").as_i64(), Some(73));
    assert_eq!(d.at("difficulty").py_str(), "Trial");
    assert_eq!(d.at("style").py_str(), "Energy");
    assert_eq!(names(d.at("party")), ["Irisalis", "Leafy", "Somniwing", "Turbo", "Hexxin"]);
    let cps: Vec<i64> = d.at("party").as_list().unwrap().iter().map(|p| p.get("cp").as_i64().unwrap()).collect();
    assert_eq!(cps, [4234, 3072, 3171, 3188, 3352]);
    let slots: Vec<i64> = d.at("party").as_list().unwrap().iter().map(|p| p.get("slot").as_i64().unwrap()).collect();
    assert_eq!(slots, [1, 2, 3, 4, 5]);

    // the Victory: its alpha gave no style, and the one picked at the start never stands in (a run can end with another)
    let mut sim = victory("Trial", None);
    m.sim_details_into(&mut sim);
    assert!(m.sim.details.is_none(), "sent once, then dropped");
    let p = sim_payload(&Value::Dict(sim), &Value::Str("1".into()), None, &m.env.record_clock());
    let setup = p.get("extra").get("setup");
    assert!(!setup.get("style").truthy() && !setup.get("core").truthy());
    let prep = setup.get("prep");
    assert_eq!(prep.get("level").as_i64(), Some(73));
    assert_eq!(prep.get("difficulty").py_str(), "Trial");
    assert_eq!(prep.get("style").py_str(), "Energy");
    assert!(prep.get("mismatch").is_none());
    let party = prep.get("party").as_list().unwrap().clone();
    assert_eq!(party.len(), 5);
    let swaps: Vec<String> = party.iter().filter(|p| p.get("swap").truthy()).map(|p| p.get("name").py_str()).collect();
    assert_eq!(swaps, ["Turbo"], "the one Aniimo the Victory's team doesn't hold");
    assert_eq!(party[3].get("slot").as_i64(), Some(4));
    assert_eq!(party[3].get("cp").as_i64(), Some(3188));
    // the run's own difficulty and trial are the Victory's
    assert_eq!(p.get("difficulty").py_str(), "Trial");
    assert_eq!(p.get("trial").py_str(), "Earth Training");
}

#[test]
fn a_missed_field_keeps_the_last_read_of_the_visit_and_a_new_choice_replaces_it() {
    let now = 1_800_000_000.0;
    let mut m = meter("sim-details-again", screen_text());
    m.sim_training_details(&screen(), now, 1600.0, 900.0);
    assert_eq!(m.sim.details.as_ref().unwrap().at("style").py_str(), "Energy");
    // the next read misses the style and a CP: this visit's read keeps them
    m.ocr = Box::new(FakeOcr(ocr(&[("tdtrial", "Earth Training"), ("tdlv", "Lv. 73"), ("tdcp0", "4234")])));
    m.sim_training_details(&screen(), now + 1.5, 1600.0, 900.0);
    let d = m.sim.details.clone().unwrap();
    assert_eq!(d.at("style").py_str(), "Energy");
    assert_eq!(d.at("party").as_list().unwrap()[1].get("cp").as_i64(), Some(3072));
    // backed out and chose again: the new style replaces the old
    m.ocr = Box::new(FakeOcr(ocr(&[("tdtrial", "Earth Training"), ("tdlv", "Lv. 73"), ("tdstyle", "Defense")])));
    m.sim_training_details(&screen(), now + 3.0, 1600.0, 900.0);
    assert_eq!(m.sim.details.as_ref().unwrap().at("style").py_str(), "Defense");
    // a blank screen with nothing read keeps the read
    m.ocr = Box::new(FakeOcr(IndexMap::new()));
    m.sim_training_details(&Image::new(Mode::Rgb, 1600, 900, &[205, 200, 196]), now + 4.5, 1600.0, 900.0);
    assert_eq!(m.sim.details.as_ref().unwrap().at("style").py_str(), "Defense");
}

#[test]
fn a_disagreeing_difficulty_keeps_the_victory_s_and_marks_the_prep() {
    let details = dict([("trial", Value::Str("Earth Training".into())), ("level", Value::Int(73)), ("difficulty", Value::Str("Trial".into())),
        ("style", Value::Str("Energy".into())),
        ("party", Value::List(ANIIMO[..5].iter().enumerate().map(|(i, a)| dict([("slot", Value::Int(i as i64 + 1)), ("name", Value::Str(a.1.into())), ("cp", Value::None)])).collect()))])
        .as_dict().cloned().unwrap();
    let mut sim = victory("Hard", None);
    let mut setup = sim.at("setup").as_dict().cloned().unwrap();
    let mismatch = merge_details(&mut setup, &details, sim.at("trial"), sim.at("difficulty"));
    assert_eq!(mismatch, ["difficulty"]);
    assert_eq!(setup.at("prep").get("mismatch").repr(), "['difficulty']");
    assert!(!setup.at("style").truthy(), "no style taken from a read that may be another run's");
    sim.insert("setup".into(), Value::Dict(setup));
    assert_eq!(sim.at("difficulty").py_str(), "Hard");

    // a team with a card unread (two of the five missing): no swap is guessed
    let mut setup = dict([("team", Value::List(["Leafy", "Somniwing", "Hexxih"].iter().map(|n| dict([("name", Value::Str(n.to_string()))])).collect()))])
        .as_dict().cloned().unwrap();
    let mismatch = merge_details(&mut setup, &details, &Value::Str("Earth Training".into()), &Value::Str("Trial".into()));
    assert!(mismatch.is_empty());
    assert!(setup.at("prep").get("party").as_list().unwrap().iter().all(|p| !p.get("swap").truthy()));
    // the Victory's own style stands
    let mut setup = dict([("team", Value::List(vec![])), ("style", Value::Str("Surge".into()))]).as_dict().cloned().unwrap();
    merge_details(&mut setup, &details, &Value::Str("Earth Training".into()), &Value::Str("Trial".into()));
    assert_eq!(setup.at("style").py_str(), "Surge");
}

/// By hand, on a real Training Details screen (a PNG), the game's icon cache and font (<aLogs data>\icons and
/// \gamefont) and the OCR helper (ocr-helper.exe from an aLogs install):
/// `ALOGS_ICONS=... ALOGS_FONT=... ALOGS_OCR=... ALOGS_TD_SHOT=... cargo test -p alogs-meter --release --test sim_details -- --ignored --nocapture`
#[test]
#[ignore = "needs a real Training Details screen, the game's icons and font, and the OCR helper"]
fn a_real_training_details_screen() {
    let var = |k: &str| std::env::var(k).unwrap_or_else(|_| panic!("set {k}"));
    let ocr = alogs_reader::ocr::Ocr::new(std::path::Path::new(&var("ALOGS_OCR"))).expect("the OCR helper");
    let im = Image::open_png(std::path::Path::new(&var("ALOGS_TD_SHOT"))).expect("the picture");
    let data = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("sim-details-real");
    let _ = std::fs::remove_dir_all(&data);
    std::fs::create_dir_all(&data).unwrap();
    let env = Env::new(data.join("res"), data.clone());
    let args = Args { cfg: alogs_protocol::settings::defaults(), duration: 180.0, level: None, boss_id: None, replay: true,
                      no_submit: true, no_debug_frames: true, no_overlay: true, no_auto_click: true, player_log: PathBuf::new() };
    let mut m = Meter::new(env, args, Box::new(ocr), None);
    m.icons = Some(Icons::open(std::path::Path::new(&var("ALOGS_ICONS"))).expect("the icon cache"));
    m.icons_state = Some("ready".into());
    m.font_reader = alogs_reader::gamefont::GameFont::load(std::path::Path::new(&var("ALOGS_FONT")), None, alogs_reader::gamefont::FONT_NAME)
        .ok().map(alogs_reader::names::NameReader::new);
    m.font_tried = true;
    let (w, h) = (im.width as f64, im.height as f64);
    let u = w.min(h * 16.0 / 9.0);
    let crops = m.screen_crops(&im, false);
    let t = m.ocr.read(&crops, &IndexMap::new(), &IndexMap::new());
    println!("screen boxes: h {:?}, td {:?}", t.get("h"), t.get("td"));
    assert!(training_details(&t), "the screen is recognised");
    let t0 = std::time::Instant::now();
    m.sim_training_details(&im, 1_800_000_000.0, u, h);
    println!("read in {:.0} ms", t0.elapsed().as_secs_f64() * 1000.0);
    let d = m.sim.details.clone().expect("a read");
    println!("{}", Value::Dict(d.clone()).repr());
    assert!(d.at("level").as_i64().is_some() && d.at("style").truthy() && d.at("trial").truthy());
    assert!(d.at("party").as_list().unwrap().iter().all(|p| p.get("name").truthy() && p.get("cp").truthy()));
}

/// The Party screen's title is "Team" since the 1.2 update (Season 2); it counts only with Environment info beside
/// it, as other screens are called Team too. "Party" still counts on its own.
#[test]
fn the_party_screen_titled_team_is_spotted_with_environment_info() {
    use alogs_meter::screens::screen_spotted;
    assert_eq!(screen_spotted(&heads(&[("h", "Team"), ("bs", "Environment info")])), Some("party"));
    assert_eq!(screen_spotted(&heads(&[("h", "Team"), ("bs", "Envronment info")])), Some("party"));
    assert_eq!(screen_spotted(&heads(&[("h", "Team")])), None);
    assert_eq!(screen_spotted(&heads(&[("h", "Party")])), Some("party"));
}

/// Season 2's line is the level. The page before the team shows it too, where this screen has the trial's name: a level
/// from there is never the run's, and going back there forgets the one read (another difficulty may be picked next).
#[test]
fn the_level_of_season_2_reads_from_the_team_page_only() {
    let now = 1_800_000_000.0;
    let blank = Image::new(Mode::Rgb, 1600, 900, &[205, 200, 196]);
    let mut m = meter("sim-details-level", ocr(&[("tdtrial", "Earth Training"), ("tdlv", "Recommended: Lv. 65 CP 3300")]));
    m.sim_training_details(&screen(), now, 1600.0, 900.0);
    let d = m.sim.details.clone().unwrap();
    assert_eq!((d.at("level").as_i64(), d.at("difficulty").py_str().as_str()), (Some(65), "Challenge"));
    // a look that misses the line keeps the visit's level
    m.ocr = Box::new(FakeOcr(ocr(&[("tdtrial", "Earth Training")])));
    m.sim_training_details(&screen(), now + 1.5, 1600.0, 900.0);
    assert_eq!(m.sim.details.as_ref().unwrap().at("level").as_i64(), Some(65));
    // back on the page before, then to the team again with the line not read: 65 may not be what is picked now
    m.ocr = Box::new(FakeOcr(ocr(&[("tdtrial", "Recommended: Lv. 65 CP 3300")])));
    m.sim_training_details(&blank, now + 3.0, 1600.0, 900.0);
    m.ocr = Box::new(FakeOcr(ocr(&[("tdtrial", "Earth Training")])));
    m.sim_training_details(&screen(), now + 4.5, 1600.0, 900.0);
    let d = m.sim.details.clone().unwrap();
    assert!(d.at("level").is_none() && d.at("difficulty").is_none());

    let team = |lv: &str| ocr(&[("tdtrial", "Earth Training"), ("tdlv", lv)]);
    let mut m = meter("sim-details-level-before", ocr(&[("tdtrial", "Recommended: Lv. 73 CP 3600")]));
    m.sim_training_details(&blank, now, 1600.0, 900.0);
    assert!(m.sim.details.is_none(), "the page before is no read of its own");
    m.ocr = Box::new(FakeOcr(team("")));
    m.sim_training_details(&screen(), now + 2.0, 1600.0, 900.0);
    assert!(m.sim.details.as_ref().unwrap().at("level").is_none(), "the page before's level is not taken");
    // a misread number that is no Sim level
    m.ocr = Box::new(FakeOcr(team("Recommended: Lv. 78 CP 3600")));
    m.sim_training_details(&screen(), now + 120.0, 1600.0, 900.0);
    assert!(m.sim.details.as_ref().unwrap().at("level").is_none());
}

/// Season 2's line in each of the game's languages, turned into English as every read is: still the level.
#[test]
fn the_level_of_season_2_reads_in_every_language() {
    use alogs_gamedata::gamewords::{Canon, shipped_words};
    let recommended = [("zh_CN", "推荐: "), ("zh_TW", "推薦： "), ("ko_KR", "추천: "), ("ja_JP", "推奨： "), ("vi_VN", "Khuyên Dùng: "), ("ru_RU", "Рекомендуется: "),
                       ("de_DE", "Empfohlen: "), ("fr_FR", "Recommandé : "), ("es_ES", "Recomendado: "), ("pt_PT", "Recomendado: "), ("id_ID", "Rekomendasi: "), ("th_TH", "แนะนํา: ")];
    let mut bad = vec![];
    for (code, rec) in recommended {
        let w = shipped_words(&PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("res").join("game_words.json"), code).unwrap();
        let c = Canon::new(code, &w).unwrap();
        for lv in &w.iter().find(|p| p.0 == "Lv. {0}").unwrap().1 {
            let line = format!("{rec}{} CP 3600", lv.replace("{0}", "73"));
            let english = c.apply(&line);
            if parse_level(&english) != Some(73) {
                bad.push(format!("{code}: {line:?} -> {english:?}"));
            }
        }
    }
    assert!(bad.is_empty(), "{} misses:\n{}", bad.len(), bad.join("\n"));
}

/// Two forms of one Aniimo are told apart by their own portraits; a portrait whose form the game doesn't name gives none.
#[test]
fn a_portrait_s_form_is_read() {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("sim-head-forms");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("heads")).unwrap();
    for (i, key) in ["101", "102", "103"].iter().enumerate() {
        head_art(i as u32 + 1).save_png(&dir.join("heads").join(format!("{key}.png"))).unwrap();
    }
    let meta = serde_json::json!({ "version": CACHE_VERSION, "buffs": {}, "heads": { "101": "Turbo", "102": "Turbo", "103": "Turbo" },
        "head_forms": { "101": "Basic Form", "102": "Prismana Form" } });
    std::fs::write(dir.join("icons.json"), meta.to_string()).unwrap();
    let ic = Icons::open(&dir).unwrap();
    let im = screen();   // slots 01-03 show the three pictures
    let slots = alogs_meter::sim_details::slot_boxes(1600.0, 0.0, 900.0);
    let form = |i: usize| ic.head_form(&im, slots[i].0, slots[i].1, 40, "", "Turbo");
    for (i, want) in ["Basic Form", "Prismana Form"].iter().enumerate() {
        let (got, ahead) = form(i).unwrap();
        assert_eq!(got, *want);
        assert!(ahead >= alogs_meter::party_icons::FORM_AHEAD, "{ahead}");
    }
    assert_eq!(form(2), None);
}
