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
