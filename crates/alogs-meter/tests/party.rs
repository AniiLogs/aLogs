//! The Party screen and the party's voting with a stand-in OCR: names voted over reads, AI only on two reads alike,
//! a missed player kept for one read.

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

fn meter(name: &str, ocr: &[(&str, &str)]) -> Meter {
    let data = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&data);
    std::fs::create_dir_all(&data).unwrap();
    let env = Env::new(data.join("res"), data);
    env.fixed_now.set(Some(1_800_000_000.0));
    let args = Args { cfg: alogs_protocol::settings::defaults(), duration: 180.0, level: None, boss_id: None, replay: true,
                      no_submit: true, no_debug_frames: true, no_overlay: true, no_auto_click: true, player_log: PathBuf::new() };
    let ocr: IndexMap<String, String> = ocr.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect();
    Meter::new(env, args, Box::new(FakeOcr(ocr)), None)
}

fn member(slot: i64, name: &str, ai: bool) -> alogs_pyval::Dict {
    alogs_pyval::dict([("slot", Value::Int(slot)), ("name", Value::Str(name.into())), ("ai", Value::Bool(ai)), ("self", Value::Bool(false))])
        .as_dict().cloned().unwrap()
}

fn names(m: &Meter) -> Vec<String> {
    m.party.as_ref().unwrap().get("members").as_list().unwrap().iter()
        .map(|p| format!("{}{}", p.get("name").py_str(), if p.get("ai").truthy() { " (AI)" } else { "" })).collect()
}

#[test]
fn the_party_is_voted_over_reads() {
    let mut m = meter("party-votes", &[]);
    let t = 1_800_000_000.0;
    m.set_party(vec![member(0, "Kyhra", false), member(1, "Tammy", true)], t);
    assert_eq!(names(&m), ["Kyhra", "Tammy (AI)"], "a bot's name with a bot's card");
    m.set_party(vec![member(0, "Kyhra", false), member(1, "Tammy", true)], t + 2.0);
    assert_eq!(names(&m), ["Kyhra", "Tammy (AI)"]);
    m.set_party(vec![member(0, "Kyhro", false), member(1, "Tammy", true)], t + 4.0);
    assert_eq!(names(&m), ["Kyhra", "Tammy (AI)"], "a misread is outvoted");
    m.set_party(vec![member(0, "Kyhra", false)], t + 6.0);
    assert_eq!(names(&m), ["Kyhra", "Tammy (AI)"], "a player one read missed is kept");
    m.set_party(vec![member(0, "Kyhra", false)], t + 8.0);
    assert_eq!(names(&m), ["Kyhra"], "two reads missing them: gone");
}

/// A member with a sign of its own (one look of the Party screen: bot_sign), voted over the screen's looks.
fn signed(slot: i64, name: &str, sign: Option<bool>, flag: bool) -> alogs_pyval::Dict {
    let mut m = member(slot, name, flag);
    m.insert("ai_sign".into(), sign.map_or(Value::None, Value::Bool));
    m
}

/// A bot is a bot's name with no CP on its card. A name that isn't a bot's is a player whatever the looks say, and a
/// card with a CP outvotes the looks without one only by having more of them.
#[test]
fn a_bot_is_a_bot_name_without_cp_voted_over_looks() {
    let mut m = meter("party-bot-votes", &[]);
    let t = 1_800_000_000.0;
    // a player's slot that a look flagged (the old white-mark reading): never a bot
    m.set_party(vec![member(0, "Kyhra", false), member(1, "Zarvok", true)], t);
    m.set_party(vec![member(0, "Kyhra", false), member(1, "Zarvok", true)], t + 2.0);
    assert_eq!(names(&m), ["Kyhra", "Zarvok"]);
    // a bot's name: two looks without CP, then one with a CP read: still a bot (2 to 1)
    m.set_party(vec![signed(2, "Leonard", Some(true), true)], t + 4.0);
    m.set_party(vec![signed(2, "Leonard", Some(true), true)], t + 6.0);
    m.set_party(vec![signed(2, "Leonard", Some(false), false)], t + 8.0);
    assert!(names(&m).contains(&"Leonard (AI)".to_string()), "{:?}", names(&m));
    // two more with a CP: a real player who happens to be called that
    m.set_party(vec![signed(2, "Leonard", Some(false), false)], t + 10.0);
    m.set_party(vec![signed(2, "Leonard", Some(false), false)], t + 12.0);
    assert!(names(&m).contains(&"Leonard".to_string()), "{:?}", names(&m));
    // looks that couldn't tell (a card that didn't read) only break a tie, with their own guess
    let mut m = meter("party-bot-tie", &[]);
    m.set_party(vec![signed(3, "Flora", None, true)], t);
    assert!(names(&m).contains(&"Flora (AI)".to_string()));
    m.set_party(vec![signed(3, "Flora", Some(false), false)], t + 2.0);
    m.set_party(vec![signed(3, "Flora", None, true)], t + 4.0);
    assert!(names(&m).contains(&"Flora".to_string()), "a CP read beats looks that couldn't tell: {:?}", names(&m));
}

/// Result-screen and Battle Data slots follow their Party entry: a bot's name is a bot only when the Party entry is
/// one; a name that isn't a bot's is never one.
#[test]
fn result_slots_follow_the_party_entry() {
    use alogs_meter::results_parse::settle_bots;
    let bots: Vec<String> = ["Flora", "Mario", "Leonard", "Tammy"].iter().map(|s| s.to_string()).collect();
    let entry = |slot: i64, name: &str, ai: bool| Value::Dict(member(slot, name, ai));
    let party = vec![entry(0, "Kyhra", false), entry(1, "Mario", true), entry(2, "Tammy", false), entry(3, "Zarvok", true)];
    let row = |slot: i64, name: &str, ai: bool| member(slot, name, ai);
    let mut players = vec![row(0, "Kyhra", false), row(1, "Mario", false), row(2, "Tammy", true), row(3, "Zarvok", true)];
    settle_bots(&mut players, Some(&party), &bots);
    let ai: Vec<bool> = players.iter().map(|p| p.at("ai").truthy()).collect();
    assert_eq!(ai, [false, true, false, false]);
    // no Party read: a bot's name is a bot, any other name a player
    let mut players = vec![row(0, "Flora", false), row(1, "Zarvok", true), row(2, "Leonard", true)];
    settle_bots(&mut players, None, &bots);
    assert_eq!(players.iter().map(|p| p.at("ai").truthy()).collect::<Vec<_>>(), [true, false, true]);
}

#[test]
fn a_bot_sign_needs_a_bot_name_and_no_cp() {
    use alogs_meter::results_parse::{bot_sign, is_bot_name};
    let bots: Vec<String> = ["Mario", "Flora", "Leonard", "Tammy"].iter().map(|s| s.to_string()).collect();
    assert!(is_bot_name(&bots, "flora") && is_bot_name(&bots, " Leonard ") && !is_bot_name(&bots, "Florance") && !is_bot_name(&bots, ""));
    assert_eq!(bot_sign(&bots, "Mario", true, None), Some(true));
    assert_eq!(bot_sign(&bots, "Mario", true, Some(3010)), Some(false), "a CP: a player");
    assert_eq!(bot_sign(&bots, "Mario", false, None), None, "the card didn't read");
    assert_eq!(bot_sign(&bots, "Zarvok", true, None), Some(false), "not a bot's name");
    assert_eq!(bot_sign(&bots, "Zarvok", false, None), Some(false));
}

/// The game shows the four in the language it runs in, with the headset sign behind the name.
#[test]
fn the_bots_are_known_in_every_language() {
    use alogs_meter::results_parse::{BOTS, bot_called, bot_sign, bots_in, settle_bots};
    for called in BOTS.iter().flat_map(|b| b.iter()) {
        assert_eq!(bot_called(called), Some(*called));
        assert_eq!((bot_sign(&[], called, true, None), bot_sign(&[], called, true, Some(3010))), (Some(true), Some(false)), "{called}");
    }
    for (read, called) in [("フルーラ闪", "フルーラ"), ("♡レナード日", "レナード"), ("タイ三", "タイミ"), ("タイ三汉", "タイミ"), ("夕イミ", "タイミ"), ("マリオー", "マリオ"), ("Tammy³", "Tammy"), ("leonardº", "Leonard"), ("ФЛОРА", "Флора")] {
        assert_eq!(bot_called(read), Some(called), "{read}");
    }
    for other in ["Marion", "Mario21", "Leonardo", "マリオネット", "マリオさん", "レナ", "플로라진", "タイ", "", "シンディ日"] {
        assert_eq!(bot_called(other), None, "{other}");
    }
    // the result screen's own reading of a bot's name becomes the game's too
    let mut players = vec![member(1, "フルーラ闪", false), member(2, "シンディ日", false)];
    settle_bots(&mut players, Some(&[Value::Dict(member(1, "フルーラ", true)), Value::Dict(member(2, "シンディ日", false))]), &[]);
    assert_eq!(players.iter().map(|p| (p.at("name").py_str(), p.at("ai").truthy())).collect::<Vec<_>>(), [("フルーラ".to_string(), true), ("シンディ日".to_string(), false)]);
    // the Party screen wasn't read: only what the game calls them in its own language, letter for letter
    let english: Vec<String> = ["flora", "mario", "leonard", "tammy"].map(String::from).to_vec();
    for (lang, name, ai) in [("ja_JP", "マリオ", true), ("ja_JP", "マリオ君", false), ("ja_JP", "Mario", false), ("en", "マリオ", false), ("en", "Mario", true), ("de_DE", "Tammy", true),
                             ("ru_RU", "Марио", true), ("ru_RU", "Mario", false), ("zh_TW", "倫納德", true), ("zh_CN", "倫納德", false)] {
        let mut one = vec![member(1, name, false)];
        settle_bots(&mut one, None, &bots_in(lang, &english));
        assert_eq!((one[0].at("ai").truthy(), one[0].at("name").py_str()), (ai, name.to_string()), "{lang} {name}");
    }
    // that seat was read without its name, but with a CP: a player
    let mut seat = member(1, "", false);
    seat.insert("cp".into(), Value::Int(3010));
    let mut one = vec![member(1, "Mario", false)];
    settle_bots(&mut one, Some(&[Value::Dict(seat)]), &english);
    assert!(!one[0].at("ai").truthy());
}

#[test]
fn a_scrap_of_a_bots_name_counts_beside_two_that_are_sure() {
    use alogs_meter::results_parse::bots_in_scraps;
    let look_at = |names: [&str; 3], cp: Option<i64>, before: bool| {
        let mut all: Vec<alogs_pyval::Dict> = names.iter().enumerate().map(|(i, n)| signed(i as i64 + 1, n, Some(alogs_meter::results_parse::bot_called(n).is_some()), false)).collect();
        for m in &mut all {
            m.insert("bare".into(), Value::Bool(cp.is_none()));
        }
        all[0].insert("cp".into(), cp.map_or(Value::None, Value::Int));
        bots_in_scraps(&mut all, &|slot, name| before && (slot, name) == (1, names[0]));
        assert!(all.iter().all(|m| m.get_str("bare").is_none()));
        (all[0].at("name").py_str(), all[0].at("ai_sign").truthy())
    };
    let look = |names: [&str; 3], cp: Option<i64>| look_at(names, cp, true);
    for scrap in ["タイ", "タ", "夕自", "夕往", "タE"] {
        assert_eq!(look([scrap, "マリオ", "フルーラ"], None), ("タイミ".to_string(), true), "{scrap}");
        assert_eq!(look([scrap, "マリオ", "Briar"], None), (scrap.to_string(), false), "only one is sure");
        assert_eq!(look([scrap, "マリオ", "フルーラ"], Some(3000)), (scrap.to_string(), false), "a CP: a player");
        assert_eq!(look([scrap, "タイミ", "フルーラ"], None), (scrap.to_string(), false), "that one is there already");
        assert_eq!(look_at([scrap, "マリオ", "フルーラ"], None, false), (scrap.to_string(), false), "one look alone can miss a CP");
    }
    // somebody's own name, however short
    for name in ["Briar", "マオ", "レオ", "タオ", "フウ"] {
        assert_eq!(look([name, "マリオ", "フルーラ"], None), (name.to_string(), false));
    }
    assert_eq!(look(["タ", "Mario", "Flora"], None), ("タ".to_string(), false), "the game isn't in Japanese");
}

#[test]
fn the_bots_names_come_from_the_game_data() {
    use alogs_meter::results_parse::load_bot_names;
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("bot-names");
    let _ = std::fs::create_dir_all(&dir);
    let _ = std::fs::remove_file(dir.join("game_cycles.json"));
    assert_eq!(load_bot_names(&dir), ["flora", "mario", "leonard", "tammy"], "none in the data: the four");
    std::fs::write(dir.join("game_cycles.json"), r#"{"stamp": "v4:1:2", "cycles": [], "bot_names": ["Quill", "Brannoc"]}"#).unwrap();
    assert_eq!(load_bot_names(&dir), ["quill", "brannoc"]);
}

#[test]
fn the_party_screen_reads_players_and_ai() {
    let mut m = meter("party-screen", &[("n0", "1P Kyhra"), ("n1", "2P @ Mira Vosk O"), ("n2", "3P Flora"),
                                        ("a0", "Irisalis / Lv.60 CP:3578"), ("a1", "Spark / Lv.52 CP 2901"), ("a2", "Mossy / Lv.40")]);
    m.character_name = Some("Kyhra".into());
    let im = Image::new(Mode::Rgb, 1920, 1080, &[40, 40, 40]);
    let t = 1_800_000_000.0;
    m.party_screen(&im, t, 1920.0, 0.0, 1080.0);
    m.party_screen(&im, t + 2.0, 1920.0, 0.0, 1080.0);
    assert_eq!(names(&m), ["Kyhra", "MiraVosk", "Flora (AI)"]);
    let p = m.party.as_ref().unwrap().get("members").as_list().unwrap().clone();
    assert!(p[0].get("self").truthy());
    assert_eq!(p[0].get("cp").as_i64(), Some(3578));
    assert_eq!(p[1].get("aniimo_level").as_i64(), Some(52));
    assert_eq!(p[1].get("nickname").py_str(), "Spark");
}

#[test]
fn a_portrait_counts_only_clearly_ahead() {
    use alogs_meter::party_icons::tile_sure;
    let m = |s: f64, a: f64| Some(("Leafy".to_string(), s, a, String::new()));
    assert!(tile_sure(&m(0.55, 0.15)) && tile_sure(&m(0.68, 0.10)));
    assert!(!tile_sure(&m(0.60, 0.12)) && !tile_sure(&m(0.9, 0.09)) && !tile_sure(&None));
}

fn lobby(names: &[&str]) -> Vec<alogs_pyval::Dict> {
    names.iter().enumerate().map(|(i, n)| member(i as i64, n, false)).collect()
}

/// A party's votes are one lobby's: the next lobby, seven minutes on with the same four seats and two new players,
/// reads as its own players at once, on its first look already, whichever sign of the new lobby the meter saw.
#[test]
fn the_next_lobby_is_voted_afresh() {
    let first = ["Kyhra", "Zarvok", "MinMax", "Ashgrove"];
    let second = ["Kyhra", "Pellinore", "MinMax", "Quillon"];
    let t = 1_800_000_000.0;
    // (game log scene, a run between, minutes between the lobbies)
    for (i, (spaces, run, gap)) in [((Some("lobbyA"), Some("lobbyB")), true, 7.0), ((Some("lobbyA"), Some("lobbyB")), false, 0.5),
                                    ((None, None), true, 0.5), ((None, None), false, 7.0)].into_iter().enumerate() {
        let mut m = meter(&format!("party-lobbies-{i}"), &[]);
        m.space = spaces.0.map(String::from);
        for k in 0..60 {
            m.set_party(lobby(&first), t + 2.0 * k as f64);
        }
        assert_eq!(names(&m), first);
        if run {
            m.ps.runs += 1; // a fight started (or a result was recorded)
        }
        m.space = spaces.1.map(String::from);
        let t2 = t + 120.0 + gap * 60.0;
        m.set_party(lobby(&second), t2);
        assert_eq!(names(&m), second, "case {i}: one look of the new lobby");
        for k in 1..6 {
            m.set_party(lobby(&second), t2 + 2.0 * k as f64);
        }
        assert_eq!(names(&m), second, "case {i}: a handful of looks");
        // a look of the new lobby that misses a seat doesn't bring the old lobby's player back
        let mut m = meter(&format!("party-lobbies-kept-{i}"), &[]);
        m.space = spaces.0.map(String::from);
        m.set_party(lobby(&first), t);
        if run {
            m.ps.runs += 1;
        }
        m.space = spaces.1.map(String::from);
        let t2 = t + gap * 60.0;
        m.set_party(lobby(&second[..3]), t2);
        assert_eq!(names(&m), second[..3], "case {i}: no seat kept from the lobby before");
    }
    // within one lobby (same scene, no run, a minute away) the seats' votes carry on as before
    let mut m = meter("party-lobbies-same", &[]);
    m.space = Some("lobbyA".into());
    for k in 0..5 {
        m.set_party(lobby(&first), t + 2.0 * k as f64);
    }
    m.set_party(lobby(&["Kyhra", "Zarv0k", "MinMax", "Ashgrove"]), t + 70.0);
    assert_eq!(names(&m), first, "a misread is outvoted");
}

/// Within one lobby a player can leave and another take the seat: two looks in a row with a new name there, and the
/// new name leads. One odd look between doesn't unseat a settled name, and a misread (a name alike) never counts.
#[test]
fn a_new_player_takes_a_seat_after_two_looks() {
    let t = 1_800_000_000.0;
    let mut m = meter("party-seat-change", &[]);
    for k in 0..10 {
        m.set_party(lobby(&["Kyhra", "Zarvok"]), t + 2.0 * k as f64);
    }
    m.set_party(lobby(&["Kyhra", "Pellinore"]), t + 30.0);
    assert_eq!(names(&m), ["Kyhra", "Zarvok"], "one look: still the settled name");
    m.set_party(lobby(&["Kyhra", "Pellinore"]), t + 32.0);
    assert_eq!(names(&m), ["Kyhra", "Pellinore"], "two looks in a row: the new player");
    m.set_party(lobby(&["Kyhra", "Zarvok"]), t + 34.0);
    assert_eq!(names(&m), ["Kyhra", "Pellinore"], "one look of the old name doesn't bring it back");
    // one odd look (a banner over the name) between settled looks
    let mut m = meter("party-seat-odd", &[]);
    for k in 0..10 {
        m.set_party(lobby(&["Kyhra", "Zarvok"]), t + 2.0 * k as f64);
    }
    for (k, n) in ["Wwmmqq", "Zarvok", "Pellinore", "Zarv0k", "Wwmmqq", "Pellinore"].iter().enumerate() {
        m.set_party(lobby(&["Kyhra", n]), t + 30.0 + 2.0 * k as f64);
        assert_eq!(names(&m), ["Kyhra", "Zarvok"], "look {k} ({n}): odd looks not in a row, or not alike each other");
    }
}

/// A result column read alike again and again keeps its own name over a wholly different Party name, and says so
/// (the lineup yields to it at send); a first look, before any repeat, still takes the Party screen's name.
#[test]
fn a_settled_result_name_is_marked() {
    use alogs_meter::results_parse::party_slots;
    use alogs_meter::team::Teammates;
    use std::collections::BTreeSet;
    let team = Teammates::load(PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("settled-teammates.json"));
    let party: Vec<Value> = lobby(&["Kyhra", "Zarvok", "MinMax"]).into_iter().map(Value::Dict).collect();
    let read = || vec![member(0, "Kyhra", false), member(1, "Pellinore", false), member(2, "MinMax", false)];
    let mut players = read();
    let settled = party_slots(&team, &mut players, Some(&party), &BTreeSet::new(), None, &[0, 1, 2].into());
    assert_eq!(players[1].at("name").py_str(), "Pellinore");
    assert_eq!(settled, [1].into());
    let mut players = read();
    let settled = party_slots(&team, &mut players, Some(&party), &BTreeSet::new(), None, &BTreeSet::new());
    assert_eq!(players[1].at("name").py_str(), "Zarvok", "a first look: the Party screen's name, a first guess");
    assert!(settled.is_empty());
    // an alike misread of the Party name is not a settled other name
    let mut players = vec![member(0, "Kyhra", false), member(1, "Zarv0kk", false)];
    assert!(party_slots(&team, &mut players, Some(&party), &BTreeSet::new(), None, &[0, 1].into()).is_empty());
}

/// A name of one or two characters ("7", "ab", "42") is all the pill holds beside a clean badge: kept. A crumb beside
/// a real name is still dropped, and a crumb with no badge, or beside a misread one, is still nothing.
#[test]
fn a_short_name_beside_a_clean_badge_is_kept() {
    use alogs_meter::team::party_pill;
    let p = |s: &str, i: i64| party_pill(s, i);
    assert_eq!(p("1P 7", 0), Some((0, "7".into())), "a one-character name");
    assert_eq!(p("2P ab", 1), Some((1, "ab".into())), "two lowercase letters");
    assert_eq!(p("3P 42", 2), Some((2, "42".into())), "two digits");
    assert_eq!(p("4P q", 3), Some((3, "q".into())));
    assert_eq!(p("2P7", 1), Some((1, "7".into())), "glued to its badge");
    assert_eq!(p("3P Mira Vosk x", 2), Some((2, "MiraVosk".into())), "a crumb beside a real name is dropped");
    assert_eq!(p("2P @ Flora O", 0), Some((1, "Flora".into())));
    assert_eq!(p("x", 0), None, "no badge, only a crumb");
    assert_eq!(p("@ iA", 0), None);
    assert_eq!(p("lP x", 0), None, "a misread badge doesn't vouch for a crumb");
    assert_eq!(p(".4pR", 0), None);
    assert_eq!(p("2P @ O", 1), None, "two crumbs: no name");
    assert_eq!(p("2P @", 1), None, "a sign alone is no name");
    assert_eq!(p("2P", 1), None, "the badge alone");
}

/// The Party screen with a one-character player: the seat is kept, and the run's lineup carries it.
#[test]
fn a_one_character_player_keeps_their_seat_in_the_lineup() {
    let mut m = meter("party-short-name", &[("n0", "1P Zarvok"), ("n1", "2P 7"), ("n2", "3P ab"),
                                            ("a0", "Irisalis / Lv.60 CP:3578"), ("a1", "Spark / Lv.52 CP 2901"), ("a2", "Mossy / Lv.40 CP 1200")]);
    m.character_name = Some("7".into());
    let im = Image::new(Mode::Rgb, 1920, 1080, &[40, 40, 40]);
    let t = 1_800_000_000.0;
    m.party_screen(&im, t, 1920.0, 0.0, 1080.0);
    m.party_screen(&im, t + 2.0, 1920.0, 0.0, 1080.0);
    assert_eq!(names(&m), ["Zarvok", "7", "ab"]);
    let party = m.party.as_ref().unwrap().get("members").as_list().unwrap().clone();
    assert!(party[1].get("self").truthy(), "your own seat, by your name");
    assert_eq!(party[1].get("cp").as_i64(), Some(2901));
    let summary = alogs_pyval::dict([("party", Value::List(party)), ("result", alogs_pyval::dict([("players", Value::List(vec![]))]))]);
    let lineup = alogs_meter::payloads::lineup(&summary);
    let seats: Vec<(i64, String)> = lineup.get("lineup").as_list().unwrap().iter().map(|e| (e.get("slot").as_i64().unwrap(), e.get("name").py_str())).collect();
    assert_eq!(seats, [(0, "Zarvok".to_string()), (1, "7".to_string()), (2, "ab".to_string())]);
}

/// A picture with the given Interlink pills painted yellow (as your own pill is drawn).
fn party_picture(yellow_pills: &[usize]) -> Image {
    let mut im = Image::new(Mode::Rgb, 1920, 1080, &[40, 40, 40]);
    for &i in yellow_pills {
        let b = alogs_meter::party::PARTY_SLOTS[i];
        let paint = Image::new(Mode::Rgb, ((b.2 - b.0) * 1920.0) as usize, ((b.3 - b.1) * 1080.0) as usize, &[235, 190, 40]);
        im.paste(&paint, (b.0 * 1920.0) as i64 + 1, (b.1 * 1080.0) as i64 + 1);
    }
    im
}

fn members(m: &Meter) -> Vec<Value> {
    m.party.as_ref().unwrap().get("members").as_list().unwrap().clone()
}

/// The pill boxes are the seats 1P-4P in order (on screen, left to right, they stand 3P 1P 2P 4P), so a pill whose
/// badge didn't read takes its seat from its place.
#[test]
fn the_pill_boxes_are_the_seats_in_order() {
    let mut by_x: Vec<usize> = (0..4).collect();
    by_x.sort_by(|&a, &b| alogs_meter::party::PARTY_SLOTS[a].0.total_cmp(&alogs_meter::party::PARTY_SLOTS[b].0));
    assert_eq!(by_x, [2, 0, 1, 3], "3P 1P 2P 4P left to right");
    assert_eq!(alogs_meter::team::party_pill("Zarvok", 2), Some((2, "Zarvok".into())), "no badge: its place");
}

/// A seat whose card was read but whose name wasn't is kept, without a name, with its card's numbers; a seat with
/// nothing read is not. Its lineup entry has the seat and the card, no name.
#[test]
fn a_seat_whose_card_was_read_is_kept_without_a_name() {
    let mut m = meter("party-nameless", &[("n0", "1P Zarvok"), ("n1", ""), ("n2", "3P @"), ("n3", ""),
                                          ("a0", "Irisalis / Lv.60 CP:3578"), ("a1", "Spark / Lv.52 CP 2901"), ("a2", "Mossy / Lv.40"), ("a3", "")]);
    let t = 1_800_000_000.0;
    m.party_screen(&party_picture(&[]), t, 1920.0, 0.0, 1080.0);
    let p = members(&m);
    let seats: Vec<(i64, String)> = p.iter().map(|e| (e.get("slot").as_i64().unwrap(), e.get("name").py_str())).collect();
    assert_eq!(seats, [(0, "Zarvok".to_string()), (1, String::new()), (2, String::new())], "seat 4 read nothing: not kept");
    assert_eq!(p[1].get("cp").as_i64(), Some(2901));
    assert_eq!(p[1].get("nickname").py_str(), "Spark");
    assert_eq!(p[2].get("aniimo_level").as_i64(), Some(40));
    assert!(!p[1].get("ai").truthy() && !p[1].get("self").truthy() && !p[2].get("ai").truthy());
    let summary = alogs_pyval::dict([("party", Value::List(p)), ("result", alogs_pyval::dict([("players", Value::List(vec![]))]))]);
    let lineup = alogs_meter::payloads::lineup(&summary).get("lineup").as_list().unwrap().clone();
    assert_eq!(lineup.len(), 3);
    assert!(lineup[1].as_dict().unwrap().get_str("name").is_none(), "no name sent: {}", lineup[1].json_dumps());
    assert_eq!((lineup[1].get("slot").as_i64(), lineup[1].get("cp").as_i64()), (Some(1), Some(2901)));
}

/// A seat read with its name on some looks and without on others keeps its name: a blank look casts no vote.
#[test]
fn a_blank_look_casts_no_vote() {
    let t = 1_800_000_000.0;
    let mut m = meter("party-blank-votes", &[]);
    let named = |n: &str| vec![member(0, "Zarvok", false), member(1, n, false)];
    m.set_party(named("Pellinore"), t);
    for k in 1..4 {
        m.set_party(named(""), t + 2.0 * k as f64);
    }
    assert_eq!(names(&m), ["Zarvok", "Pellinore"]);
    let mut m = meter("party-blank-only", &[]);
    m.set_party(named(""), t);
    m.set_party(named(""), t + 2.0);
    assert_eq!(names(&m), ["Zarvok", ""]);
}

/// Interlink: your own pill (the one drawn yellow) whose name can't be read takes your character's name, but only when
/// exactly one pill is yellow.
#[test]
fn your_yellow_pill_takes_your_name() {
    let ocr = [("n0", "1P Zarvok"), ("n1", "2P"), ("a0", "Irisalis / Lv.60 CP:3578"), ("a1", "Spark / Lv.52 CP 2901")];
    let t = 1_800_000_000.0;
    let mut m = meter("party-own-yellow", &ocr);
    m.character_name = Some("Quillon".into());
    m.party_screen(&party_picture(&[1]), t, 1920.0, 0.0, 1080.0);
    let p = members(&m);
    assert_eq!(p[1].get("name").py_str(), "Quillon");
    assert!(p[1].get("self").truthy());
    // two pills yellow: no telling which is yours; the seat is kept without a name
    let mut m = meter("party-two-yellow", &ocr);
    m.character_name = Some("Quillon".into());
    m.party_screen(&party_picture(&[0, 1]), t, 1920.0, 0.0, 1080.0);
    let p = members(&m);
    assert_eq!(p[1].get("name").py_str(), "");
    assert!(!p[1].get("self").truthy());
}

/// A name of two signs beside a clean badge is kept; a single sign is how the pill's icons read, so it isn't.
#[test]
fn a_name_of_signs_beside_a_clean_badge() {
    use alogs_meter::team::party_pill;
    assert_eq!(party_pill("2P !?", 1), Some((1, "!?".into())));
    assert_eq!(party_pill("2P ~_~", 1), Some((1, "~_~".into())));
    assert_eq!(party_pill("2P @", 1), None);
    assert_eq!(party_pill("lP !?", 0), None, "beside a misread badge");
}

/// A Party read goes with the first result after it only: a run whose lobby the meter never saw goes without a party
/// (and so without its picture and Overtime), not with the lobby's before.
#[test]
fn a_party_read_goes_with_its_own_run_only() {
    let t = 1_800_000_000.0;
    let mut m = meter("party-own-run", &[]);
    m.set_party(vec![member(0, "Zarvok", false), member(1, "Pellinore", false)], t);
    if let Some(Value::Dict(p)) = &mut m.party {
        p.insert("buffs".into(), Value::json_loads(r#"[{"name": "Overtime"}]"#).unwrap());
    }
    assert_eq!(m.party_for_result(t + 200.0, true).map(|p| p.len()), Some(2), "its run's result screen, first read");
    assert_eq!(m.overtime_limit(t + 200.0), Some(240));
    m.ps.results += 1; // that result recorded
    assert!(m.party_for_result(t + 201.0, false).is_some(), "its later reads and its Battle Data");
    assert!(m.party_for_result(t + 400.0, true).is_none(), "the next run's result: another lobby's");
    assert_eq!(m.overtime_limit(t + 400.0), Some(240), "(the next fight's start still counts it: only its shot parts)");
    m.ps.results += 1; // the next run's result recorded
    assert!(m.party_for_result(t + 401.0, false).is_none());
    assert!(m.party_for_result(t + 401.0, true).is_none());
    assert_eq!(m.overtime_limit(t + 401.0), None);
}

/// Someone left before the end: fewer columns than the Party screen had players, so a seat's name isn't a column's.
#[test]
fn an_unread_column_is_not_named_by_its_seat_when_someone_left() {
    use alogs_meter::results_parse::party_slots;
    use alogs_meter::team::Teammates;
    use std::collections::BTreeSet;
    let team = Teammates::load(PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("left-teammates.json"));
    let member = |slot: i64, name: &str| alogs_pyval::dict([("slot", Value::Int(slot)), ("name", Value::Str(name.into())), ("self", Value::Bool(slot == 0)), ("ai", Value::Bool(false))]);
    let party = vec![member(0, "Zubamade"), member(1, "Pandamade"), member(2, "Maxwell"), member(3, "Arashi")];
    let run = |names: [&str; 3]| -> Vec<String> {
        let mut players: Vec<alogs_pyval::Dict> = names.iter().enumerate()
            .map(|(i, n)| alogs_pyval::dict([("slot", Value::Int(i as i64)), ("name", Value::Str(n.to_string()))]).as_dict().unwrap().clone()).collect();
        party_slots(&team, &mut players, Some(&party), &BTreeSet::new(), Some("Zubamade"), &BTreeSet::new());
        players.iter().map(|p| p.at("name").py_str()).collect()
    };
    assert_eq!(run(["Zubamade", "Maxwell", "Arashi"]), ["Zubamade", "Maxwell", "Arashi"]);
    assert_eq!(run(["Zubamade", "", ""]), ["Zubamade", "", ""]);
}

/// The result screen can have the players in another order than the Party screen: once a read name shows that, a
/// column without a read never takes its seat's name: the only player left, or none.
#[test]
fn an_unread_column_is_not_named_by_its_seat_when_the_order_differs() {
    use alogs_meter::results_parse::party_slots;
    use alogs_meter::team::Teammates;
    use std::collections::BTreeSet;
    let team = Teammates::load(PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("order-teammates.json"));
    let member = |slot: i64, name: &str, me: bool| alogs_pyval::dict([("slot", Value::Int(slot)), ("name", Value::Str(name.into())), ("self", Value::Bool(me)), ("ai", Value::Bool(false))]);
    let party = vec![member(0, "Pandamade", false), member(1, "Zubamade", true), member(2, "Maxmade", false), member(3, "Arashmade", false)];
    let run = |names: [&str; 4]| -> Vec<String> {
        let mut players: Vec<alogs_pyval::Dict> = names.iter().enumerate()
            .map(|(i, n)| alogs_pyval::dict([("slot", Value::Int(i as i64)), ("name", Value::Str(n.to_string()))]).as_dict().unwrap().clone()).collect();
        party_slots(&team, &mut players, Some(&party), &BTreeSet::new(), Some("Zubamade"), &BTreeSet::new());
        players.iter().map(|p| p.at("name").py_str()).collect()
    };
    let all = ["Maxmade", "Pandamade", "Zubamade", "Arashmade"];
    assert_eq!(run(all), all);
    assert_eq!(run(["", "Pandamade", "Zubamade", "Arashmade"]), all, "the only player left");
    assert_eq!(run(["", "", "Zubamade", "Arashmade"]), ["", "", "Zubamade", "Arashmade"], "two left: unnamed");
    assert_eq!(run(["Pandamade", "", "Maxmade", ""]), ["Pandamade", "Zubamade", "Maxmade", "Arashmade"], "the same order: by seat as before");
}

/// While the players press Ready an effect garbles the names, and as the screen fades a card reads nothing (seen on
/// 24 Dec: your own name read twice alike as another, then a look without its card, and the run went without your
/// lead). The same CP in the same seat is the same player, and a look that reads nothing of a card takes nothing from it.
#[test]
fn a_garbled_name_or_a_blank_card_takes_nothing_from_a_seat() {
    let t = 1_800_000_000.0;
    let mut m = meter("party-garbled", &[]);
    let looks = |m: &mut Meter, from: usize, reads: &[(&str, &str)]| {
        for (k, (name, card)) in reads.iter().enumerate() {
            m.ocr = Box::new(FakeOcr([("n0", "1P Zarvok"), ("a0", "Mossy / Lv.70 CP:4073"), ("n1", *name), ("a1", *card)].iter().map(|(k, v)| (k.to_string(), v.to_string())).collect()));
            m.party_screen(&party_picture(&[]), t + 3.0 * (from + k) as f64, 1920.0, 0.0, 1080.0);
        }
    };
    let seat = |m: &Meter| -> (String, String, Option<i64>, Option<i64>) {
        let p = &members(m)[1];
        (p.get("name").py_str(), p.get("nickname").py_str(), p.get("cp").as_i64(), p.get("aniimo_level").as_i64())
    };
    let card = "Irisalis / Lv.70 CP:4234";
    let whole = ("Pellinore".to_string(), "Irisalis".to_string(), Some(4234), Some(70));
    looks(&mut m, 0, &[("2P Pellinore", card), ("2P Pellinore", card), ("2P Pellinore", card)]);
    looks(&mut m, 3, &[("SVMMEXN", card), ("SVMMEXN", card)]);
    assert_eq!(seat(&m), whole, "a name garbled twice alike, over the same card");
    looks(&mut m, 5, &[("pick buff", "")]);
    assert_eq!(seat(&m), whole, "one look without the card");
    assert!(members(&m).iter().all(|p| p.as_dict().unwrap().get_str("cp_read").is_none()));
    // someone else does take the seat: their name twice, with no card to read, and nothing of the last player's card stays
    looks(&mut m, 6, &[("2P Pellinore", card), ("2P Quillon", ""), ("2P Quillon", "")]);
    let (name, lead, cp, _) = seat(&m);
    assert_eq!((name.as_str(), cp), ("Quillon", None), "{lead}");
    assert!(lead.is_empty() || lead == "None", "{lead}");
    // ...or with a card of their own, at once
    looks(&mut m, 9, &[("2P Wexley", "Turbo / Lv.68 CP:3900"), ("2P Wexley", "Turbo / Lv.68 CP:3900")]);
    assert_eq!(seat(&m), ("Wexley".to_string(), "Turbo".to_string(), Some(3900), Some(68)));
}
