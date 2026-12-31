//! Your character's name from the menu (two reads alike with your UID under it) and Link character.

use alogs_meter::env::Env;
use alogs_meter::meter::{Args, Frames, Meter, Out};
use alogs_pil::{Image, Mode};
use alogs_pyval::Value;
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

fn meter(name: &str) -> Meter {
    let data = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&data);
    std::fs::create_dir_all(&data).unwrap();
    let env = Env::new(data.join("res"), data);
    env.fixed_now.set(Some(1_800_000_000.0));
    let args = Args { cfg: alogs_protocol::settings::defaults(), duration: 180.0, level: None, boss_id: None, replay: true,
                      no_submit: true, no_debug_frames: true, no_overlay: true, no_auto_click: true, player_log: PathBuf::new() };
    let mut m = Meter::new(env, args, Box::new(FakeOcr(IndexMap::new())), None);
    m.set_uid("123456789");
    m
}

#[test]
fn the_menu_proves_your_name() {
    let mut m = meter("menu-name");
    m.game_menu("Kyhra", "UID: 12345678", None, 0.0, 0.0, 0.0, "menu", true);
    m.game_menu("Kyhra", "UID: 12345678", None, 0.0, 0.0, 0.0, "menu", true);
    assert_eq!(m.character_name, None, "another UID proves nothing");
    m.game_menu("Kyhra", "UID: 12345678 9", None, 0.0, 0.0, 0.0, "menu", true);
    assert_eq!(m.character_name, None, "one read isn't enough");
    m.game_menu("Kyhra", "UID: 123456789", None, 0.0, 0.0, 0.0, "menu", true);
    assert_eq!(m.character_name.as_deref(), Some("Kyhra"));
    assert!(alogs_meter::team::character_verified(&m.env.data, Some("123456789")));
    // a proven name isn't replaced by another read
    m.game_menu("Kyhro", "UID: 123456789", None, 0.0, 0.0, 0.0, "menu", true);
    m.game_menu("Kyhro", "UID: 123456789", None, 0.0, 0.0, 0.0, "menu", true);
    assert_eq!(m.character_name.as_deref(), Some("Kyhra"));
    // and comes back for the UID next time
    let mut again = Meter::new(Env::new(m.env.res.clone(), m.env.data.clone()), Args { cfg: alogs_protocol::settings::defaults(), duration: 180.0,
        level: None, boss_id: None, replay: true, no_submit: true, no_debug_frames: true, no_overlay: true, no_auto_click: true,
        player_log: PathBuf::new() }, Box::new(FakeOcr(IndexMap::new())), None);
    again.set_uid("123456789");
    assert_eq!(again.character_name.as_deref(), Some("Kyhra"));
}

#[test]
fn link_character_reads_then_waits_for_the_player() {
    let mut m = meter("menu-link");
    let t = 1_800_000_000.0;
    let file = m.env.data.join("character_link.json");
    std::fs::write(&file, format!(r#"{{"request": {t}}}"#)).unwrap();
    m.link_poll(t);
    assert_eq!(m.menu.link.as_ref().unwrap().state, "waiting");
    for _ in 0..3 { m.game_menu("Mira", "UID 123456789", None, 0.0, 0.0, 0.0, "profile", true); }
    assert_eq!(m.menu.link.as_ref().unwrap().state, "found");
    assert_eq!(m.character_name, None, "not before the player confirms");
    std::fs::write(&file, format!(r#"{{"request": {t}, "confirm": {{"uid": "123456789", "name": "Mira"}}}}"#)).unwrap();
    m.link_poll(t + 5.0);
    assert_eq!(m.menu.link.as_ref().unwrap().state, "done");
    assert_eq!(m.character_name.as_deref(), Some("Mira"));
    std::fs::remove_file(&file).unwrap();
    m.link_poll(t + 6.0);
    assert!(m.menu.link.is_none());
}

/// 11 Dec: a meter started before login had no UID for two hours, and Link character waited out its two minutes on an
/// open Profile without a line in the log. A request now takes the UID from the game log's end, the app is told the
/// Profile is being read, and the link goes through.
#[test]
fn link_character_without_a_uid_takes_it_from_the_game_log() {
    let mut m = meter("menu-link-no-uid");
    m.uid = None;
    let log = m.env.data.join("Player.log");
    std::fs::write(&log, "[0x21 connect to http://assets.example.com:80/us/prod/pet_jewelry/123456789?x-oss-date=1\n").unwrap();
    m.args.player_log = log;
    let t = 1_800_000_000.0;
    std::fs::write(m.env.data.join("character_link.json"), format!(r#"{{"request": {t}}}"#)).unwrap();
    m.link_poll(t);
    assert_eq!(m.uid.as_deref(), Some("123456789"));
    let link = m.menu.link.as_ref().unwrap();
    assert_eq!((link.state, link.seen), ("waiting", false));
    m.game_menu("Mira", "UID 123456789", None, 0.0, 0.0, 0.0, "profile", true);
    assert!(m.menu.link.as_ref().unwrap().seen, "the app says the Profile is being read");
    for _ in 0..2 { m.game_menu("Mira", "UID 123456789", None, 0.0, 0.0, 0.0, "profile", true); }
    assert_eq!(m.menu.link.as_ref().unwrap().state, "found");
}

/// A Profile up while the UID is still unknown is seen (and logged), and the UID is looked for again.
#[test]
fn link_character_profile_seen_before_the_uid_comes() {
    let mut m = meter("menu-link-late-uid");
    m.uid = None;
    let log = m.env.data.join("Player.log");
    std::fs::write(&log, "before login\n").unwrap();
    m.args.player_log = log.clone();
    let t = 1_800_000_000.0;
    std::fs::write(m.env.data.join("character_link.json"), format!(r#"{{"request": {t}}}"#)).unwrap();
    m.link_poll(t);
    assert_eq!(m.uid, None);
    std::fs::write(&log, "[0x22 connect to http://assets.example.com:443/us/prod/ClientInfo/123456789_client_info_bin?x=1\n").unwrap();
    m.game_menu("Mira", "UID 123456789", None, 0.0, 0.0, 0.0, "profile", true);
    assert!(m.menu.link.as_ref().unwrap().seen);
    assert_eq!(m.uid.as_deref(), Some("123456789"), "taken from the game log while the Profile waits");
    for _ in 0..3 { m.game_menu("Mira", "UID 123456789", None, 0.0, 0.0, 0.0, "profile", true); }
    assert_eq!(m.menu.link.as_ref().unwrap().state, "found");
}

/// A request older than LINK_SECONDS when the meter first sees it (left from before a restart) is a timeout at once,
/// not an ask; a new click is a fresh wait.
#[test]
fn an_old_link_request_is_not_waited_for() {
    let mut m = meter("menu-link-old");
    let t = 1_800_000_000.0;
    let file = m.env.data.join("character_link.json");
    std::fs::write(&file, format!(r#"{{"request": {}}}"#, t - 300.0)).unwrap();
    m.link_poll(t);
    assert_eq!(m.menu.link.as_ref().unwrap().state, "timeout");
    m.game_menu("Mira", "UID 123456789", None, 0.0, 0.0, 0.0, "profile", true);
    assert!(!m.menu.link.as_ref().unwrap().seen);
    std::fs::write(&file, format!(r#"{{"request": {t}}}"#)).unwrap();
    m.link_poll(t + 1.0);
    assert_eq!(m.menu.link.as_ref().unwrap().state, "waiting");
}

#[test]
fn the_exp_card_is_noted_once_it_goes() {
    let mut m = meter("menu-exp");
    m.ocr = Box::new(FakeOcr([("n".to_string(), "Level: 64".to_string())].into_iter().collect()));
    let im = Image::new(Mode::Rgb, 1920, 1080, &[40, 40, 40]);
    let t = 1_800_000_000.0;
    let heads = |pe: &str| -> IndexMap<String, String> { [("pl", "Level 64"), ("pe", pe)].iter().map(|(k, v)| (k.to_string(), v.to_string())).collect() };
    // the card counts up while it slides in: short reads, never too high
    for (i, pe) in ["985/80000", "5085/80000", "5O85/80000"].iter().enumerate() {
        m.profile_notes(&heads(pe), &im, t + i as f64 * 0.5, 1920.0, 0.0, 1080.0);
    }
    let path = m.env.data.join("logs/profile_events.csv");
    assert!(!path.exists(), "not while the card is up");
    m.profile_notes(&IndexMap::new(), &im, t + 4.0, 1920.0, 0.0, 1080.0);
    let csv = std::fs::read_to_string(&path).unwrap();
    assert!(csv.contains(",123456789,exp,64,5085,80000,"), "{csv}");
    // the same numbers again later: behind what's noted, not noted again
    m.profile_notes(&heads("5085/80000"), &im, t + 10.0, 1920.0, 0.0, 1080.0);
    m.profile_notes(&IndexMap::new(), &im, t + 13.0, 1920.0, 0.0, 1080.0);
    assert_eq!(std::fs::read_to_string(&path).unwrap().lines().count(), 2);
}

/// The game writes the card's "Level 64" as it writes a boss's "Lv.64" in Chinese, Japanese and Korean, and that is the
/// English the readers get there.
#[test]
fn the_exp_card_is_known_when_the_game_writes_lv() {
    use alogs_meter::screens::short_level;
    for line in ["Lv.64", "Lv. 64", "lv 64", "LV64", "· Lv.64", "Lv. 7"] {
        assert!(short_level(line), "{line:?}");
    }
    for line in ["", "Lv", "Lv.", "Level", "64", "Wlvw64", "Solve 64", "wvwd"] {
        assert!(!short_level(line), "{line:?}");
    }
    // the whole way in every language: its own wording, turned into English as each read is, gives the level and the EXP
    let mut m = meter("menu-exp-lv");
    let im = Image::new(Mode::Rgb, 1920, 1080, &[40, 40, 40]);
    let words = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("res").join("game_words.json");
    let (mut t, mut exp, mut bad) = (1_800_000_000.0, 5000, vec![]);
    for l in alogs_gamedata::gamewords::LANGS.iter().filter(|l| l.code != "en" && l.ocr.is_some()) {
        let w = alogs_gamedata::gamewords::shipped_words(&words, l.code).unwrap();
        let c = alogs_gamedata::gamewords::Canon::new(l.code, &w).unwrap();
        for wording in &w.iter().find(|p| p.0 == "Level %d").unwrap().1 {
            let shown = wording.replace("%d", "64");
            let line = c.apply(&shown);
            if !(line.to_lowercase().contains("level") || short_level(&line)) {
                bad.push(format!("{}: {shown:?} -> {line:?}", l.code));
                continue;
            }
            m.ocr = Box::new(FakeOcr([("n".to_string(), c.apply(&format!("Level: {shown}")))].into_iter().collect()));
            (t, exp) = (t + 100.0, exp + 10);
            // (no language is active in this test, where "Lv." alone doesn't count: the line as the English game writes it)
            let heads: IndexMap<String, String> = [("pl", "Level 64".to_string()), ("pe", format!("{exp}/80000"))].into_iter().map(|(k, v)| (k.to_string(), v)).collect();
            for i in 0..3 {
                m.profile_notes(&heads, &im, t + f64::from(i) * 0.5, 1920.0, 0.0, 1080.0);
            }
            m.profile_notes(&IndexMap::new(), &im, t + 4.0, 1920.0, 0.0, 1080.0);
            let csv = std::fs::read_to_string(m.env.data.join("logs/profile_events.csv")).unwrap_or_default();
            if !csv.contains(&format!(",exp,64,{exp},80000,")) {
                bad.push(format!("{}: {shown:?}: the level isn't read from {:?}", l.code, c.apply(&format!("Level: {shown}"))));
            }
        }
    }
    assert!(bad.is_empty(), "{} misses:\n{}", bad.len(), bad.join("\n"));
}

#[test]
fn another_players_profile_is_a_sighting_after_two_reads() {
    use alogs_meter::menu::uid_after_label;
    // the UID after its label, wherever the bottom line puts it; not without the label or with too few digits
    assert_eq!(uid_after_label("Class 7 | UID: 987654321098").as_deref(), Some("987654321098"));
    assert_eq!(uid_after_label("UID 9876O4321098").as_deref(), Some("987604321098"));
    assert_eq!(uid_after_label("Class 7 | 987654321098"), None);
    assert_eq!(uid_after_label("UID: 123"), None);
    let mut m = meter("menu-sighting");
    let seen = |m: &Meter| m.menu.sighted.keys().cloned().collect::<Vec<_>>();
    m.profile_sighting("Wexley", "Class 3 | UID: 987654321098", true);
    assert!(seen(&m).is_empty(), "one read isn't enough");
    m.profile_sighting("Wexley", "Class 3 | UID: 987654321098", true);
    assert_eq!(seen(&m), vec![("987654321098".to_string(), "Wexley".to_string())]);
    assert_eq!(m.character_name, None, "never taken as your own name");
    // your own Profile, a name read unsure, or one without a letter first: nothing
    let mut m = meter("menu-sighting-not");
    for _ in 0..2 { m.profile_sighting("Kyhra", "UID: 123456789", true); }
    for _ in 0..2 { m.profile_sighting("Wexley", "UID: 987654321098", false); }
    for _ in 0..2 { m.profile_sighting("·Wex", "UID: 987654321098", true); }
    assert!(seen(&m).is_empty());
    // two reads that disagree: nothing until two agree
    m.profile_sighting("Wexley", "UID: 987654321098", true);
    m.profile_sighting("Wexley", "UID: 987654321099", true);
    assert!(seen(&m).is_empty());
}

/// A real player card picture (a screenshot of the game with another player's card up, any resolution) read end to end
/// with the real OCR helper: its UID strip is found, its UID line read, and after two reads the pair is a sighting.
/// `ALOGS_CARD_SHOT=<png> cargo test -p alogs-meter --test menu a_real_player_card -- --ignored --nocapture`
/// (prints only whether each step worked and the UID's length, never the name or UID).
#[test]
#[ignore]
fn a_real_player_card_is_read() {
    let Some(shot) = std::env::var_os("ALOGS_CARD_SHOT") else { return };
    let exe = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../app/ocr-helper/target/release/ocr-helper.exe");
    let im = alogs_pil::Image::open_png(std::path::Path::new(&shot)).expect("a PNG");
    let (w, h) = (im.width as f64, im.height as f64);
    let u = w.min(h * 16.0 / 9.0);
    let ux = alogs_meter::edges::Edge::Right.x(w, u);
    let band = alogs_meter::menu::card_band(&im, u, ux, h);
    println!("UID strip: {band:?}");
    let (top, bottom) = band.expect("the card's UID strip");
    let whole = alogs_meter::menu::card_line_whole(&im, u, ux, h, (top, bottom));
    println!("UID line whole (not cut at the right): {whole}");
    if !whole {
        println!("its end is cut off or covered: aLogs leaves it unread");
        return;
    }
    let (x0, _, _, _) = alogs_meter::menu::CARD_UID;
    let x1 = alogs_meter::menu::card_uid_end(&im, u, ux, h, (top, bottom));
    println!("line ends at {x1} (controller mode: {})", x1 < alogs_meter::menu::CARD_UID.2);
    let crop = alogs_reader::prep::prep_grey_below(&im, (ux + u * x0, h * top, ux + u * x1, h * bottom), u / 2000.0, 3.0, 24, 175);
    let ocr = alogs_reader::ocr::Ocr::new(&exe).expect("the OCR helper");
    let mut crops = IndexMap::new();
    crops.insert("card".to_string(), crop);
    if let Some(dir) = std::env::var_os("ALOGS_CARD_DEBUG") { let _ = crops["card"].save_png(&std::path::Path::new(&dir).join("card_uid_crop.png")); }
    let line = ocr.read(&crops, &IndexMap::new(), &IndexMap::new()).get("card").cloned().unwrap_or_default();
    if std::env::var_os("ALOGS_CARD_DEBUG").is_some() { println!("line chars: {}, has UID label: {}, shape: {:?}", line.chars().count(), line.to_uppercase().contains("UID"), line.chars().map(|c| if c.is_ascii_digit() { '#' } else { c }).collect::<String>()); }
    let uid = alogs_meter::menu::uid_after_label(&line);
    println!("UID line read: {} digits", uid.as_ref().map_or(0, String::len));
    let data = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("menu-real-card");
    let _ = std::fs::remove_dir_all(&data);
    std::fs::create_dir_all(&data).unwrap();
    let env = Env::new(data.join("res"), data);
    env.fixed_now.set(Some(1_800_000_000.0));
    let args = Args { cfg: alogs_protocol::settings::defaults(), duration: 180.0, level: None, boss_id: None, replay: true,
                      no_submit: true, no_debug_frames: true, no_overlay: true, no_auto_click: true, player_log: PathBuf::new() };
    let mut m = Meter::new(env, args, Box::new(alogs_reader::ocr::Ocr::new(&exe).unwrap()), None);
    m.set_uid("999999999999999"); // (not a part of any UID read: a UID that contains your own is skipped as yours)
    for t in [0.0, 1.5] {
        m.player_card(&im, 1_800_000_000.0 + t, u, ux, h, &line);
    }
    let sighted: Vec<_> = m.menu.sighted.keys().cloned().collect();
    println!("sightings: {}; name length {:?}", sighted.len(), sighted.first().map(|p| p.1.chars().count()));
    assert_eq!(sighted.len(), 1, "one sighting from the card");
    assert_eq!(uid.as_deref(), Some(sighted[0].0.as_str()));
}

/// A drawn player card's UID strip (3840x2160, measured on the owner's 4K screen): found, its end chosen by the mode
/// (controller: before the copy icon), and its line counted whole only when it ends clear of the box's edge and no part
/// of it is covered by aLogs' own windows (the meter paints those in the cover colour).
#[test]
fn the_player_cards_uid_strip_and_a_cut_line() {
    use alogs_meter::menu::{CARD_UID, CARD_UID_END_CONTROLLER, card_band, card_line_whole, card_uid_end};
    let (w, h) = (3840usize, 2160usize);
    let (u, ux, hf) = (w as f64, 0.0, h as f64);
    let strip = (0.914, 0.955);
    let fill = |im: &mut alogs_pil::Image, x0: f64, x1: f64, y0: f64, y1: f64, rgb: [u8; 3], every: usize| {
        for y in (y0 * hf) as usize..(y1 * hf) as usize {
            for x in (x0 * u) as usize..(x1 * u) as usize {
                if x % every < 4 || every == 1 {
                    im.data[(y * w + x) * 3..][..3].copy_from_slice(&rgb);
                }
            }
        }
    };
    let card = |uid_end: f64, icon: Option<(f64, f64)>| {
        let mut im = alogs_pil::Image::new(alogs_pil::Mode::Rgb, w, h, &[60, 90, 70]); // scenery
        fill(&mut im, CARD_UID.0 - 0.01, 0.99, strip.0, strip.1, [210, 213, 222], 1);
        let (ty0, ty1) = ((strip.0 * 2.0 + strip.1) / 3.0, (strip.0 + strip.1 * 2.0) / 3.0);
        fill(&mut im, CARD_UID.0 + 0.01, uid_end, ty0, ty1, [131, 132, 148], 9); // the line's grey letters
        if let Some((a, b)) = icon {
            fill(&mut im, a, b, ty0, ty1, [90, 92, 100], 1); // the copy icon
        }
        im
    };
    // keyboard and mouse: the UID runs to 0.9686, the copy icon from 0.9722
    let im = card(0.9686, Some((0.9722, 0.983)));
    let band = card_band(&im, u, ux, hf).expect("the strip");
    assert_eq!(card_uid_end(&im, u, ux, hf, band), CARD_UID.2);
    assert!(card_line_whole(&im, u, ux, hf, band), "a whole UID, keyboard");
    // controller mode: the UID ends at 0.9477, the copy icon from 0.9529 (owner's 4K frame, 17 Dec)
    let im = card(0.9477, Some((0.9529, 0.962)));
    let band = card_band(&im, u, ux, hf).expect("the strip");
    assert_eq!(card_uid_end(&im, u, ux, hf, band), CARD_UID_END_CONTROLLER, "the box stops before the copy icon");
    assert!(card_line_whole(&im, u, ux, hf, band), "a whole UID, controller");
    // aLogs' button over the UID's end (painted in the cover colour by the meter): not whole, never read
    let mut im = card(0.9686, None);
    fill(&mut im, 0.9648, 0.9896, 0.90, 0.99, alogs_reader::bar::COVER, 1);
    let band = card_band(&im, u, ux, hf).expect("the strip");
    assert!(!card_line_whole(&im, u, ux, hf, band), "covered by aLogs' own button");
    // a line running to the box's edge is cut off: not whole
    let im = card(CARD_UID.2 + 0.01, None);
    let band = card_band(&im, u, ux, hf).expect("the strip");
    assert!(!card_line_whole(&im, u, ux, hf, band));
    // no card: scenery alone has no strip
    let im = alogs_pil::Image::new(alogs_pil::Mode::Rgb, w, h, &[60, 90, 70]);
    assert!(card_band(&im, u, ux, hf).is_none());
}

/// A name change card: the new name next to your UID is asked about, never taken on its own.
#[test]
fn a_new_name_is_asked_about() {
    let mut m = meter("menu-rename");
    let read = |m: &mut Meter, name: &str, n: usize| (0..n).for_each(|_| m.game_menu(name, "UID: 123456789", None, 0.0, 0.0, 0.0, "menu", true));
    let answer = |m: &Meter, name: &str, yes: bool| std::fs::write(m.env.data.join("character_rename.json"),
        format!(r#"{{"uid": "123456789", "name": "{name}", "yes": {yes}}}"#)).unwrap();
    read(&mut m, "Kyhra", 2);
    read(&mut m, "Kyhro", 1);
    assert!(m.rename_asked().is_none(), "one misread asks nothing");
    read(&mut m, "Kyhro", 2);
    assert_eq!(m.rename_asked().unwrap().old, "Kyhra");
    // no: the old name stays, and it isn't asked again
    answer(&m, "Kyhro", false);
    m.rename_poll();
    read(&mut m, "Kyhro", 3);
    m.rename_poll();
    assert!(m.rename_asked().is_none());
    assert_eq!(m.character_name.as_deref(), Some("Kyhra"));
    // yes, for another name: it is the one name of this UID now; another account's stays
    alogs_meter::team::remember_character(&m.env.data, Some("222222222"), Some("Kyhra"), true);
    read(&mut m, "Mossy", 3);
    m.rename_poll();
    assert_eq!(m.character_name.as_deref(), Some("Kyhra"), "the answer to another name says nothing");
    answer(&m, "Mossy", true);
    m.rename_poll();
    assert_eq!(m.character_name.as_deref(), Some("Mossy"));
    let known = alogs_meter::team::known_characters(&m.env.data);
    assert_eq!((known["123456789"].as_str(), known["222222222"].as_str()), ("Mossy", "Kyhra"));
    // asked for one account, it is gone when another plays
    read(&mut m, "Third", 3);
    m.set_uid("222222222");
    assert!(m.rename_asked().is_none());
}

/// A result screen's name fills an empty one, but takes another's place only once a second run shows it too.
#[test]
fn one_misread_never_replaces_a_name() {
    let mut m = meter("menu-guess");
    let t = 1_800_000_000.0;
    assert!(m.guessed_name("Kyhra", t));
    m.character_name = Some("Kyhra".into());
    assert!(!m.guessed_name("Kyhro", t) && !m.guessed_name("Kyhro", t + 5.0), "the same screen again says nothing new");
    assert!(m.guessed_name("Kyhro", t + 300.0));
    // the look-alike name, read again next to the UID, ends the question about it
    alogs_meter::team::remember_character(&m.env.data, Some("123456789"), Some("Kyhra"), true);
    for name in ["Kyhro", "Kyhro", "Kyhro"] { m.game_menu(name, "UID: 123456789", None, 0.0, 0.0, 0.0, "menu", true); }
    assert!(m.rename_asked().is_some());
    m.game_menu("Kyhra", "UID: 123456789", None, 0.0, 0.0, 0.0, "menu", true);
    assert!(m.rename_asked().is_none());
}

/// Style Points of five digits are drawn smaller than the other numbers (the game fits them into their place): read
/// against the font at that size too, never without a digit (26 Dec 2026: the last one was lost).
#[test]
fn a_number_drawn_smaller_is_read_whole() {
    use alogs_meter::menu::{PROFILE_STATS, digits_in, stat_by_font, stat_by_ocr};
    use alogs_reader::{gamefont, names as nr};
    let font = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../alogs-reader/tests/data/font");
    let r = nr::NameReader::new(gamefont::GameFont::open(&font, gamefont::FONT_NAME).unwrap());
    let (u, h) = (3840.0, 2160.0);
    let b = PROFILE_STATS[2].1;
    let bx = (u * b.0, h * b.1, u * b.2, h * b.3);
    // (the game's font can't be in the repository: Arial's digits stand in for its)
    let Some(arial) = alogs_reader::text::Font::load(&PathBuf::from(std::env::var_os("WINDIR").unwrap()).join("Fonts/arial.ttf")) else {
        println!("skipped: no Arial here");
        return;
    };
    let mut glyphs = std::collections::HashMap::new();
    for px in 30..=45i64 {
        for c in '0'..='9' {
            let mut g = Image::new(Mode::L, 60, 80, &[0]);
            arial.draw(&mut g, 10.0, 10.0, &c.to_string(), px as f32, 255);
            let g = g.point(|v| if v > 127 { 255.0 } else { 0.0 });
            let (x0, y0, x1, y1) = g.getbbox().unwrap();
            let g = g.crop_i(x0 as i64, y0 as i64, x1 as i64, y1 as i64);
            r.set_glyph(c, px, &g);
            glyphs.insert((c, px), g);
        }
    }
    let mut told = 0;
    for px in [43i64, 40, 37, 34, 32] {
        for n in [6115, 12040, 12240, 12245] {
            let mut im = Image::new(Mode::Rgb, 700, 1300, &[140, 126, 142]);
            let mut right = (u * 0.1458) as usize;
            for c in n.to_string().chars().rev() {
                let g = &glyphs[&(c, px)];
                right -= g.width;
                let top = (h * 0.5695) as usize + 14 - g.height;
                for i in (0..g.data.len()).filter(|&i| g.data[i] != 0) {
                    im.data[((top + i / g.width) * 700 + right + i % g.width) * 3..][..3].fill(255);
                }
                right -= 3;
            }
            let (ink, bg) = nr::ink_colour(&im, bx, 80, false);
            let mask = nr::ink_mask(&im, bx, ink.unwrap(), bg).unwrap();
            let got = stat_by_font(&r, &im, bx, u, &mask);
            assert!(got.is_none_or(|v| v == n), "{n} at {px}: {got:?}");
            told += usize::from(got.is_some());
        }
    }
    assert!(told >= 16, "{told} of 20");
    // digits as wide as the game's: apart from each other, and the last two touching
    let shapes = |lefts: &[i64]| {
        let mut m = Image::new(Mode::L, 160, 30, &[0]);
        lefts.iter().for_each(|&x| m.paste(&Image::new(Mode::L, 20, 30, &[255]), x, 0));
        digits_in(&m)
    };
    assert_eq!((shapes(&[0, 24, 48, 72, 96]), shapes(&[0, 24, 48, 72, 92])), (5, 5));
    assert_eq!(stat_by_ocr("Count: / 12240", 5), Some(12240));
    assert_eq!(stat_by_ocr("Count: 1224O", 5), Some(12240));
    assert_eq!(stat_by_ocr("Count: 12 24S", 5), Some(12245));
    assert_eq!(stat_by_ocr("Count: 1224", 5), None, "a digit is missing");
    assert_eq!(stat_by_ocr("Count: 1224x", 5), None);
    assert_eq!(stat_by_ocr("Count:", 0), None);
}
