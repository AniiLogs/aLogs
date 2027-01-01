//! Run History through the meter: made-up Interlink fights and Holo Battle Sim runs, and what the file on the disk
//! says of them afterwards. No sign-in and no submissions anywhere in here, unless a test says so.

use alogs_gamelog::Event;
use alogs_history::run::{Outcome, Run, Why};
use alogs_history::store::Page;
use alogs_history::{INTERLINK, Place, SIM, Store, import, place};
use alogs_meter::env::Env;
use alogs_meter::meter::{Args, Frames, Meter, Out};
use alogs_pil::{Image, Mode};
use alogs_pyval::{Value, dict};
use alogs_reader::boss::Row;
use alogs_reader::ocr::Reader;
use indexmap::IndexMap;
use std::path::{Path, PathBuf};

const T: f64 = 1_800_000_000.0;
const ANN: &str = "100000001";
const BEN: &str = "100000002";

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
struct Log;
impl Out for Log {
    fn out(&mut self, _: &str, _: Value) {}
}

fn folder(name: &str) -> PathBuf {
    let data = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("history-{name}"));
    let _ = std::fs::remove_dir_all(&data);
    std::fs::create_dir_all(&data).unwrap();
    data
}

/// A live meter on `data` (kept: a restart) at T + `at`, for Ann, with `history` in its settings; `title` is what
/// Holo Battle Sim's closing screen says.
fn meter_with(data: &Path, at: f64, history: Value, title: &str) -> Meter {
    let env = Env::new(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("res"), data.to_path_buf());
    env.fixed_now.set(Some(T + at));
    let mut cfg = alogs_protocol::settings::defaults();
    if let Value::Dict(d) = &mut cfg {
        d.insert("capture".into(), dict([("keep_hours", Value::Int(0))]));
        if history.truthy() {
            d.insert("history".into(), history);
        }
    }
    let args = Args { cfg, duration: 180.0, level: None, boss_id: None, replay: true,
                      no_submit: true, no_debug_frames: true, no_overlay: true, no_auto_click: true, player_log: PathBuf::new() };
    let ocr = [("w", "Battle time 00:05:25 Earth Training - Hard"), ("title", title)].into_iter().map(|(k, v)| (k.to_string(), v.to_string())).collect();
    let mut m = Meter::new(env, args, Box::new(FakeOcr(ocr)), None);
    m.args.replay = false; // (made as a replay so nothing live starts; nothing is recorded in replays)
    m.uid = Some(ANN.into());
    m.sim_spaces.insert("1-2-3".into());
    m
}

fn meter(data: &Path) -> Meter {
    meter_with(data, 0.0, Value::None, "Victory")
}

/// Time goes on until `t`, with a look every few seconds.
fn at(m: &mut Meter, t: f64) {
    let mut now = m.env.fixed_now.get().unwrap_or(T + t);
    while now < T + t {
        now = (now + 5.0).min(T + t);
        m.env.fixed_now.set(Some(now));
        m.history_tick();
    }
    m.env.fixed_now.set(Some(T + t));
    m.history_tick();
}

fn boss(pid: &str, title: &str) -> Row {
    [("puppetId", pid), ("table", "puppet_data"), ("bossTitle_en", title), ("fixed_hp_rate", "1")].into_iter().map(|(k, v)| (k.to_string(), v.to_string())).collect()
}

/// A fight begun at `t`; hit, seen from a full bar.
fn begin(m: &mut Meter, t: f64, bossrush: bool) {
    at(m, t);
    m.start_fight(&mut Log, boss("80000001", "Made-up Boss"), 60, "Made-up Boss", bossrush, "test");
    let f = m.fight.as_mut().unwrap();
    f.max_hp = 1_000_000;
    f.boss_hp = 1_000_000;
    f.started_at_top = true;
}

/// The bar went at `t` with `damage` done.
fn over(m: &mut Meter, t: f64, secs: f64, damage: i64, why: &str) {
    at(m, t);
    m.bar_seen = T + t;
    let f = m.fight.as_mut().unwrap();
    (f.elapsed, f.damage) = (secs, damage);
    m.end_fight(&mut Log, why);
}

/// Points that go with these stars: up to the last one each is a thousand.
fn points(stars: i64) -> i64 {
    if stars < 20 { stars * 1000 + 321 } else { 4321 }
}

/// The result screen of the last fight, as the meter's own reading notes it.
fn result(m: &mut Meter, t: f64, stars: i64, secs: i64, leader: bool) {
    at(m, t);
    let r = dict([
        ("rating_stars", Value::Int(stars)), ("star_cap", Value::Int(20)), ("score", Value::Int(points(stars))), ("time_s", Value::Int(secs)),
        ("cleared", Value::Bool(stars >= 20 && secs < 180)), ("ended_by_leader", Value::Bool(leader)), ("screenshot", Value::Str("logs/screens/r.jpg".into())),
        ("players", Value::List(vec![dict([("slot", Value::Int(0)), ("name", Value::Str("Quillon".into())), ("self", Value::Bool(true)), ("value", Value::Int(900))])])),
    ]);
    let f = m.last_fight.take().unwrap();
    m.fight_summary(&f.0, vec![("result", r)]);
    m.last_fight = Some(f);
}

/// Closes the meter (all is written then) and gives what the disk has.
fn closed(m: &mut Meter, uid: &str) -> Vec<Run> {
    if m.history.writes() {
        m.history.wait_for_the_disk(); // (a debug build packs a 4K picture for seconds)
    }
    m.history_close();
    Store::new(&m.env.data).load(uid).unwrap().runs
}

fn how(r: &Run) -> (Option<Outcome>, Option<Why>) {
    (r.result, r.why)
}

#[test]
fn interlink_fights_and_how_they_ended() {
    let cleared = (Some(Outcome::Cleared), None);
    let not = |w| (Some(Outcome::NotCleared), Some(w));
    for (name, stars, secs, leader, want) in [
        ("win", 20, 95, false, cleared),
        ("time", 9, 180, false, not(Why::Time)),
        ("early", 3, 60, false, not(Why::Early)),
        ("leader", 3, 60, true, not(Why::Leader)),
        ("full-stars-no-time", 20, 180, false, not(Why::Time)), // (much of the boss was left)
    ] {
        let mut m = meter(&folder(name));
        begin(&mut m, 0.0, true);
        over(&mut m, 96.0, 95.4, 700_000, "boss bar gone");
        result(&mut m, 99.0, stars, secs, leader);
        let runs = closed(&mut m, ANN);
        assert_eq!(runs.len(), 1, "{name}");
        let r = &runs[0];
        assert_eq!(how(r), want, "{name}");
        assert_eq!((r.kind.as_str(), r.boss.id.as_deref(), r.boss.name.as_deref(), r.boss_level), (INTERLINK, Some("80000001"), Some("Made-up Boss"), Some(60)));
        assert_eq!((r.time_s, r.score, r.damage, r.picture.as_deref()), (Some(secs as f64), Some(points(stars)), Some(700_000), Some("logs/screens/r.jpg")));
        assert!(r.party[0].me && !r.earlier && !r.start_not_seen, "{name}");
    }
}

#[test]
fn a_boss_only_looked_at_is_no_attempt() {
    let mut m = meter(&folder("looked"));
    begin(&mut m, 0.0, true);
    over(&mut m, 5.0, 5.0, 300, "boss bar gone"); // (the bar's reading plays a little)
    begin(&mut m, 20.0, true);
    over(&mut m, 110.0, 90.0, 1_000_000, "boss bar gone");
    result(&mut m, 112.0, 20, 90, false);
    assert_eq!(closed(&mut m, ANN).iter().map(how).collect::<Vec<_>>(), [(Some(Outcome::Cleared), None)]);
}

#[test]
fn a_disk_that_refuses_gets_its_lines_later() {
    let data = folder("refused");
    let mut m = meter(&data);
    std::fs::write(data.join(alogs_history::FOLDER), "in the way").unwrap();
    begin(&mut m, 0.0, true);
    over(&mut m, 90.0, 90.0, 1_000_000, "boss bar gone");
    result(&mut m, 92.0, 20, 90, false);
    std::fs::remove_file(data.join(alogs_history::FOLDER)).unwrap();
    m.history.wait_for_the_disk();
    assert_eq!(closed(&mut m, ANN).iter().map(how).collect::<Vec<_>>(), [(Some(Outcome::Cleared), None)]);
}

/// Switched off while a Sim run went on, with everything else off too: the meter rests, and what went on isn't known.
#[test]
fn a_run_begun_after_the_switch_was_off_says_nothing_of_the_one_before() {
    let mut m = meter(&folder("switched"));
    let set = |m: &mut Meter, on: bool| {
        if let Value::Dict(d) = &mut m.args.cfg {
            d.insert("history".into(), dict([("enabled", Value::Bool(on)), ("off", Value::List(vec![]))]));
        }
    };
    sim_enter(&mut m, 0.0);
    sim_level(&mut m, 10.0, 1);
    sim_level(&mut m, 60.0, 2);
    set(&mut m, false);
    at(&mut m, 80.0);
    set(&mut m, true);
    at(&mut m, 90.0);
    sim_enter(&mut m, 100.0);
    sim_level(&mut m, 110.0, 1);
    assert_eq!(closed(&mut m, ANN).iter().map(how).collect::<Vec<_>>(), [(Some(Outcome::Unknown), Some(Why::NotWatching)), (None, None)]);
}

/// "aLogs off" on the button over the game stops the record too, whatever its own switches say, and it alone doesn't
/// keep the game read; "aLogs on" brings it back as it was. The fight going on at that moment ends as unknown.
#[test]
fn alogs_off_on_the_button_stops_it_until_it_is_on_again() {
    let mut m = meter(&folder("paused"));
    let set = |m: &mut Meter, paused: bool| {
        if let Value::Dict(d) = &mut m.args.cfg {
            d.insert("history".into(), dict([("enabled", Value::Bool(true)), ("off", Value::List(vec![Value::Str("pathfinder".into())])), ("paused", Value::Bool(paused))]));
        }
    };
    set(&mut m, false);
    assert!(m.history_on());
    begin(&mut m, 0.0, true);
    at(&mut m, 20.0);
    set(&mut m, true);
    assert!(!m.history_on(), "the meter may rest");
    at(&mut m, 22.0);
    sim_enter(&mut m, 30.0);
    sim_level(&mut m, 40.0, 1);
    set(&mut m, false);
    assert!(m.history_on());
    at(&mut m, 50.0);
    sim_enter(&mut m, 60.0);
    sim_level(&mut m, 70.0, 2); // (on its first level it would still be the one that began while aLogs was off)
    assert_eq!(closed(&mut m, ANN).iter().map(how).collect::<Vec<_>>(), [(Some(Outcome::Unknown), Some(Why::NotWatching)), (None, None)]);
}

#[test]
fn a_fight_out_in_the_world_is_no_run() {
    let mut m = meter(&folder("world"));
    begin(&mut m, 0.0, false);
    over(&mut m, 30.0, 30.0, 500_000, "caught");
    assert!(closed(&mut m, ANN).is_empty());
}

#[test]
fn leaving_in_the_middle_by_the_games_log() {
    let mut m = meter(&folder("left"));
    let (tx, rx) = std::sync::mpsc::channel();
    m.events = Some(rx);
    begin(&mut m, 0.0, true);
    at(&mut m, 40.0);
    m.bar_seen = T + 39.0;
    let f = m.fight.as_mut().unwrap();
    (f.elapsed, f.damage) = (39.0, 200_000);
    tx.send(Event::Enter("home".into(), None)).unwrap();
    m.game_events(&mut Log);
    let runs = closed(&mut m, ANN);
    assert_eq!(runs.len(), 1);
    assert_eq!(how(&runs[0]), (Some(Outcome::NotCleared), Some(Why::Left)));
}

#[test]
fn alogs_closed_in_a_fight_and_no_result_screen_are_unknown() {
    let data = folder("closed");
    let mut m = meter(&data);
    begin(&mut m, 0.0, true);
    over(&mut m, 40.0, 40.0, 200_000, "meter closed");
    let runs = closed(&mut m, ANN);
    assert_eq!(runs.iter().map(how).collect::<Vec<_>>(), [(Some(Outcome::Unknown), Some(Why::NotWatching))]);

    // a crash: the fight was only begun when the meter ended, and the next start settles it
    let mut m = meter_with(&data, 500.0, Value::None, "Victory");
    begin(&mut m, 500.0, true);
    m.history.wait_for_the_disk();
    assert!(Store::new(&data).load(ANN).unwrap().runs[1].result.is_none());
    drop(m);
    let mut m = meter_with(&data, 900.0, Value::None, "Victory");
    at(&mut m, 900.0);
    assert_eq!(closed(&mut m, ANN).iter().map(|r| r.why).collect::<Vec<_>>(), [Some(Why::NotWatching); 2]);

    let mut m = meter_with(&data, 2000.0, Value::None, "Victory");
    begin(&mut m, 2000.0, true);
    over(&mut m, 2050.0, 50.0, 900_000, "boss bar gone");
    at(&mut m, 2050.0 + alogs_history::track::RESULT_WAIT_S + 2.0);
    assert_eq!(how(&closed(&mut m, ANN)[2]), (Some(Outcome::Unknown), Some(Why::NoResult)));
}

#[test]
fn each_account_has_its_own_and_nobody_has_none() {
    let mut m = meter(&folder("accounts"));
    let (tx, rx) = std::sync::mpsc::channel();
    m.events = Some(rx);
    begin(&mut m, 0.0, true);
    over(&mut m, 90.0, 90.0, 1_000_000, "boss bar gone");
    result(&mut m, 92.0, 20, 90, false);
    tx.send(Event::Uid(BEN.into())).unwrap();
    m.game_events(&mut Log);
    begin(&mut m, 300.0, true);
    over(&mut m, 360.0, 60.0, 400_000, "boss bar gone");
    result(&mut m, 362.0, 4, 60, false);
    // the game started again, nobody known yet: a run nobody can be given isn't kept
    tx.send(Event::NewSession).unwrap();
    m.game_events(&mut Log);
    begin(&mut m, 600.0, true);
    over(&mut m, 660.0, 60.0, 400_000, "boss bar gone");
    result(&mut m, 662.0, 4, 60, false);
    assert_eq!(closed(&mut m, ANN).iter().map(|r| r.result).collect::<Vec<_>>(), [Some(Outcome::Cleared)]);
    let s = Store::new(&m.env.data);
    assert_eq!(s.load(BEN).unwrap().runs.iter().map(|r| r.result).collect::<Vec<_>>(), [Some(Outcome::NotCleared)]);
    assert_eq!(s.characters(), [ANN, BEN]);
}

fn off(kinds: &[&str]) -> Value {
    dict([("enabled", Value::Bool(true)), ("off", Value::List(kinds.iter().map(|k| Value::Str((*k).into())).collect()))])
}

fn sim_screen(m: &mut Meter, t: f64) {
    at(m, t);
    m.sim_result(&mut NoFrames, &mut Log, &Image::new(Mode::Rgb, 1920, 1080, &[40, 40, 40]), T + t, 1920.0, 0.0, 1080.0);
}

#[test]
fn a_kind_switched_off_isnt_written() {
    for (name, history, kinds) in [
        ("off-interlink", off(&[INTERLINK]), vec![SIM]),
        ("off-sim", off(&[SIM]), vec![INTERLINK]),
        ("off-all", dict([("enabled", Value::Bool(false)), ("off", Value::List(vec![]))]), vec![]),
    ] {
        let data = folder(name);
        let mut m = meter_with(&data, 0.0, history, "Victory");
        assert_eq!(m.history_on(), !kinds.is_empty());
        begin(&mut m, 0.0, true);
        over(&mut m, 90.0, 90.0, 1_000_000, "boss bar gone");
        result(&mut m, 92.0, 20, 90, false);
        sim_screen(&mut m, 200.0);
        sim_screen(&mut m, 202.0);
        assert_eq!(closed(&mut m, ANN).iter().map(|r| r.kind.as_str()).collect::<Vec<_>>(), kinds, "{name}");
        assert_eq!(data.join(alogs_history::FOLDER).exists(), !kinds.is_empty(), "{name}");
    }
}

fn sim_level(m: &mut Meter, t: f64, n: i64) {
    for k in 0..2 {
        at(m, t + k as f64);
        m.stages_feed(Some(&format!("{n}/8")), T + t + k as f64);
    }
}

fn sim_enter(m: &mut Meter, t: f64) {
    at(m, t);
    let was = m.holosim_space;
    m.holosim_space = true;
    m.stages_enter("1-2-3", Some(0.5), was);
    m.space = Some("1-2-3".into());
}

#[test]
fn a_sim_run_won_is_one_attempt() {
    let mut m = meter(&folder("sim-won"));
    sim_enter(&mut m, 0.0);
    for n in 1..=8 {
        sim_level(&mut m, n as f64 * 40.0, n);
    }
    sim_screen(&mut m, 400.0);
    sim_screen(&mut m, 402.0);
    sim_screen(&mut m, 440.0);
    let runs = closed(&mut m, ANN);
    assert_eq!(runs.len(), 1, "{runs:?}");
    let r = &runs[0];
    assert_eq!((r.kind.as_str(), r.result, r.time_s, r.start_not_seen), (SIM, Some(Outcome::Cleared), Some(325.0), false));
    assert_eq!((r.boss.name.as_deref(), r.difficulty.as_deref()), (Some("Earth Training"), Some("Hard")));
}

#[test]
fn a_sim_run_given_up_and_one_settled() {
    let mut m = meter_with(&folder("sim-lost"), 0.0, Value::None, "Defeat");
    sim_enter(&mut m, 0.0);
    sim_level(&mut m, 10.0, 1);
    sim_level(&mut m, 60.0, 2);
    sim_enter(&mut m, 100.0);
    sim_level(&mut m, 110.0, 1);
    sim_level(&mut m, 160.0, 2);
    sim_level(&mut m, 200.0, 3);
    sim_screen(&mut m, 260.0);
    let runs = closed(&mut m, ANN);
    assert_eq!(runs.iter().map(how).collect::<Vec<_>>(), [(Some(Outcome::NotCleared), Some(Why::GivenUp)), (Some(Outcome::NotCleared), Some(Why::Settled))]);
}

/// A lost run's end screen as the game draws it: the panel's white stripe, the grey bar and the letters "MVP" on it.
fn lost_screen() -> Image {
    let mut im = Image::new(Mode::Rgb, 1920, 1080, &[40, 44, 70]);
    for (x0, y0, x1, y1, color) in [(225, 263, 267, 887, [250, 250, 252]), (267, 265, 800, 326, [144, 145, 161]), (653, 283, 690, 309, [250, 250, 245])] {
        for y in y0..y1 {
            for x in x0..x1 {
                im.data[(y * 1920 + x) * 3..][..3].copy_from_slice(&color);
            }
        }
    }
    im
}

#[test]
fn a_lost_sim_run_is_noted_when_its_title_isnt_read() {
    let mut m = meter_with(&folder("sim-lost-untitled"), 0.0, Value::None, "");
    sim_enter(&mut m, 0.0);
    sim_level(&mut m, 10.0, 1);
    sim_level(&mut m, 60.0, 2);
    at(&mut m, 260.0);
    for t in [260.0, 262.0] {
        m.sim_result(&mut NoFrames, &mut Log, &lost_screen(), T + t, 1920.0, 0.0, 1080.0);
    }
    let runs = closed(&mut m, ANN);
    assert_eq!(runs.iter().map(|r| (how(r), r.time_s)).collect::<Vec<_>>(), [((Some(Outcome::NotCleared), Some(Why::Settled)), Some(325.0))]);
}

#[test]
fn earlier_fights_are_taken_over_once() {
    let data = folder("earlier");
    std::fs::create_dir_all(data.join("logs/fights")).unwrap();
    std::fs::write(
        data.join("logs/fights/20270101_080000_MadeupBoss.json"),
        format!(r#"{{"boss": "Made-up Boss", "puppetId": "1", "uid": "{ANN}", "started": "2027-01-01 08:00:00", "bossrush": true, "meter": {{"seconds": 90.0}},
            "result": {{"rating_stars": 20, "star_cap": 20, "time_s": 90, "cleared": true, "players": []}}}}"#),
    )
    .unwrap();
    let mut m = meter(&data);
    at(&mut m, 0.0);
    let runs = closed(&mut m, ANN);
    assert_eq!(runs.iter().map(|r| (r.earlier, r.result)).collect::<Vec<_>>(), [(true, Some(Outcome::Cleared))]);
    Store::new(&data).delete(ANN, &[runs[0].id.clone()]).unwrap();
    let mut m = meter(&data);
    at(&mut m, 10.0);
    assert!(closed(&mut m, ANN).is_empty(), "a run the player deleted doesn't come back");

    // the takeover never came through, and the record saw that run itself: it isn't taken from the older files too
    let store = Store::new(&data);
    std::fs::remove_file(store.path(ANN).unwrap()).unwrap();
    std::fs::remove_dir_all(data.join("history-taken-over")).unwrap();
    let mut own = Run::new(runs[0].id.clone(), INTERLINK, runs[0].at);
    own.end(runs[0].at + 90.0, Outcome::NotCleared, Some(Why::Early));
    store.put(ANN, &own).unwrap();
    let mut m = meter(&data);
    at(&mut m, 20.0);
    assert_eq!(closed(&mut m, ANN), [own]);
}

/// What a look costs with nothing going on, and in a fight. Printed (`--nocapture`); the bound is far above it.
#[test]
fn a_look_costs_next_to_nothing() {
    let mut m = meter(&folder("cost"));
    begin(&mut m, 0.0, true);
    let n = 200_000;
    let t0 = std::time::Instant::now();
    for i in 0..n {
        m.env.fixed_now.set(Some(T + i as f64 / 30.0)); // 30 looks a second
        m.history_tick();
    }
    let each = t0.elapsed().as_secs_f64() / n as f64 * 1e9;
    println!("history_tick: {each:.0} ns a look");
    assert!(each < 50_000.0, "{each} ns");
}

/// Nobody signed in and no pictures kept: the meter keeps none in logs/, the run has its small one all the same.
#[test]
fn a_run_has_a_small_picture_of_its_result() {
    let data = folder("picture");
    let mut m = meter(&data);
    let frame = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../alogs-reader/tests/data/frames/bar05_3840x2160.png");
    let look = Image::open_png(&frame).unwrap().convert(Mode::Rgb);
    begin(&mut m, 0.0, true);
    over(&mut m, 96.0, 95.0, 700_000, "boss bar gone");
    let t0 = std::time::Instant::now();
    assert!(m.picture(&mut NoFrames, &look, "screens", "result_20270115_080000", true, true).is_none());
    assert!(t0.elapsed().as_millis() < 200, "nothing waits for it");
    assert!(m.rs.screen_check.is_none(), "and nothing of what is sent changes");
    m.picture(&mut NoFrames, &look, "screens", "egg_result_20270115_080000", true, true);
    result(&mut m, 99.0, 20, 95, false);
    sim_screen(&mut m, 200.0);
    sim_screen(&mut m, 202.0);
    let runs = closed(&mut m, ANN);
    let s = Store::new(&data);
    assert_eq!(runs.len(), 2);
    for r in &runs {
        let bytes = std::fs::read(s.picture(ANN, &r.id, Page::Result).unwrap_or_else(|| panic!("{} has one", r.kind))).unwrap();
        assert!(bytes.starts_with(&[0xff, 0xd8]) && bytes.len() < 200_000, "{} bytes", bytes.len());
        println!("{}: {} bytes", r.kind, bytes.len());
    }
    assert!(!data.join("logs/screens").exists());
}

fn picture_4k() -> Image {
    let frame = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../alogs-reader/tests/data/frames/bar05_3840x2160.png");
    Image::open_png(&frame).unwrap().convert(Mode::Rgb)
}

/// Interlink's second result page as the meter's own reading notes it: two players, Ann's character is Quillon.
fn battle_data(m: &mut Meter, t: f64) {
    at(m, t);
    m.picture(&mut NoFrames, &picture_4k(), "battle_data", "20270115_080200", true, true);
    let card = |name: &str, me: bool, n: i64| dict([
        ("name", Value::Str(name.into())), ("self", Value::Bool(me)), ("avg_dps", Value::Int(n)), ("break", Value::Int(n + 1)), ("taken", Value::Int(n + 2)), ("heal", Value::Int(0)),
    ]);
    let bd = dict([("players", Value::List(vec![card("Quillon", true, 5000), card("Mira", false, 4000)]))]);
    let f = m.last_fight.take().unwrap();
    m.fight_summary(&f.0, vec![("battle_data", bd)]);
    m.last_fight = Some(f);
}

/// The result screen with two players, and its picture.
fn result_of_two(m: &mut Meter, t: f64) {
    at(m, t);
    m.picture(&mut NoFrames, &picture_4k(), "screens", "result_20270115_080000", true, true);
    let player = |name: &str, me: bool| dict([("name", Value::Str(name.into())), ("self", Value::Bool(me)), ("value", Value::Int(900))]);
    let r = dict([
        ("rating_stars", Value::Int(20)), ("star_cap", Value::Int(20)), ("score", Value::Int(4321)), ("time_s", Value::Int(95)), ("cleared", Value::Bool(true)),
        ("players", Value::List(vec![player("Quillon", true), player("Mira", false)])),
    ]);
    let f = m.last_fight.take().unwrap();
    m.fight_summary(&f.0, vec![("result", r)]);
    m.last_fight = Some(f);
}

#[test]
fn both_result_pages_are_kept_and_a_late_one_is_added() {
    let data = folder("pages");
    let mut m = meter(&data);
    begin(&mut m, 0.0, true);
    over(&mut m, 96.0, 95.0, 700_000, "boss bar gone");
    result_of_two(&mut m, 99.0);
    m.history.wait_for_the_disk();
    let s = Store::new(&data);
    let first = s.load(ANN).unwrap().runs.remove(0);
    assert!(first.party.iter().all(|p| !p.has_battle_data()), "never opened: not seen, never a zero");
    assert_eq!((s.picture(ANN, &first.id, Page::Result).is_some(), s.picture(ANN, &first.id, Page::Battle)), (true, None));
    battle_data(&mut m, 120.0);
    let runs = closed(&mut m, ANN);
    let numbers: Vec<_> = runs[0].party.iter().map(|p| (p.dps, p.brk, p.taken, p.heal)).collect();
    assert_eq!(numbers, [(Some(5000), Some(5001), Some(5002), Some(0)), (Some(4000), Some(4001), Some(4002), Some(0))]);
    assert_eq!((runs.len(), runs[0].score, runs[0].party[0].value), (1, Some(4321), Some(900)), "the first page's stay");
    assert!(s.picture(ANN, &runs[0].id, Page::Battle).is_some());
}

#[test]
fn parts_switched_off_arent_written() {
    let data = folder("parts");
    let without = Value::List([alogs_history::RESULT_PICTURE, alogs_history::MATES].iter().map(|p| Value::Str((*p).into())).collect());
    let mut m = meter_with(&data, 0.0, dict([("enabled", Value::Bool(true)), ("off", Value::List(vec![])), ("without", without)]), "Victory");
    begin(&mut m, 0.0, true);
    over(&mut m, 96.0, 95.0, 700_000, "boss bar gone");
    result_of_two(&mut m, 99.0);
    battle_data(&mut m, 110.0);
    let runs = closed(&mut m, ANN);
    let s = Store::new(&data);
    assert_eq!((s.picture(ANN, &runs[0].id, Page::Result).is_some(), s.picture(ANN, &runs[0].id, Page::Battle).is_some()), (false, true));
    assert_eq!((runs[0].party.len(), runs[0].party[0].dps, runs[0].mates_left_out, runs[0].score), (1, Some(5000), true, Some(4321)));
    assert!(!std::fs::read_to_string(s.path(ANN).unwrap()).unwrap().contains("Mira"));
}

/// Whose card is whose is settled as for the leaderboards: by the seat when a name was misread, by the name when
/// somebody had left before Battle Data came up.
#[test]
fn battle_data_goes_to_the_right_players() {
    let card = |slot: i64, name: &str, n: i64| dict([("slot", Value::Int(slot)), ("name", Value::Str(name.into())), ("avg_dps", Value::Int(n))]);
    let page = |cards: Vec<Value>, name: &str| {
        let mut m = meter(&folder(name));
        begin(&mut m, 0.0, true);
        over(&mut m, 96.0, 95.0, 700_000, "boss bar gone");
        at(&mut m, 99.0);
        let player = |slot: i64, name: &str| dict([("slot", Value::Int(slot)), ("name", Value::Str(name.into())), ("value", Value::Int(900))]);
        let r = dict([("rating_stars", Value::Int(20)), ("star_cap", Value::Int(20)), ("time_s", Value::Int(95)), ("cleared", Value::Bool(true)),
            ("players", Value::List(vec![player(0, "Quillon"), player(1, "Mira"), player(2, "Oswin")]))]);
        let f = m.last_fight.take().unwrap();
        m.fight_summary(&f.0, vec![("result", r), ("battle_data", dict([("players", Value::List(cards))]))]);
        m.last_fight = Some(f);
        let run = closed(&mut m, ANN).remove(0);
        run.party.iter().map(|p| (p.name.clone().unwrap(), p.dps)).collect::<Vec<_>>()
    };
    let is = |l: Vec<(String, Option<i64>)>, want: [Option<i64>; 3]| assert_eq!(l, ["Quillon", "Mira", "Oswin"].map(String::from).into_iter().zip(want).collect::<Vec<_>>());
    is(page(vec![card(0, "Quillon", 1), card(1, "M1ra", 2), card(2, "Oswin", 3)], "seats"), [Some(1), Some(2), Some(3)]);
    is(page(vec![card(0, "Quillon", 1), card(1, "Oswin", 3)], "one-left"), [Some(1), None, Some(3)]);
    // somebody had left and a name was misread too: the place says nothing, and Mira's never get another's numbers
    is(page(vec![card(0, "Drevan", 1), card(1, "Oswin", 3)], "one-left-misread"), [None, None, Some(3)]);
}

fn until(what: &str, mut is: impl FnMut() -> bool) {
    let t0 = std::time::Instant::now();
    while !is() {
        assert!(t0.elapsed().as_secs() < 30, "{what}");
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
}

#[test]
fn a_folder_of_the_players_choice_that_is_gone_for_a_while() {
    let data = folder("chosen");
    let dir = data.join("anderer Ort").join("记录");
    place::prepare(&dir, "here").unwrap();
    let cfg = || dict([("enabled", Value::Bool(true)), ("off", Value::List(vec![])), ("dir", Value::Str(dir.to_string_lossy().into_owned()))]);
    let there = Store::at(dir.clone());
    let p = Place::new(&data, Some(&dir));
    let mut m = meter_with(&data, 0.0, cfg(), "Victory");
    begin(&mut m, 0.0, true);
    over(&mut m, 96.0, 95.0, 700_000, "boss bar gone");
    result_of_two(&mut m, 99.0);
    m.history.wait_for_the_disk();
    m.history_close();
    until("the run and its picture get there", || there.load(ANN).unwrap().runs.first().is_some_and(|r| r.score.is_some()) && there.pictures(ANN).len() == 1);
    assert!(!data.join("history").exists(), "nothing in aLogs' own folder");
    // the drive is unplugged: the next run is kept on this PC, and the meter isn't held up
    let away = data.join("away");
    // (the first meter's carrier ends a moment after it, and has a file open there until then)
    until("the drive is unplugged", || match std::fs::rename(&dir, &away) {
        Err(e) if e.kind() == std::io::ErrorKind::PermissionDenied => false,
        done => { done.unwrap(); true }
    });
    let mut m = meter_with(&data, 1000.0, cfg(), "Victory");
    begin(&mut m, 1000.0, true);
    over(&mut m, 1096.0, 95.0, 700_000, "boss bar gone");
    result_of_two(&mut m, 1099.0);
    m.history.wait_for_the_disk();
    m.history_close();
    assert!(!dir.exists());
    let kept = p.load(ANN, false).unwrap().runs;
    assert_eq!((kept.len(), kept[0].score, p.waiting().pictures(ANN).len()), (1, Some(4321), 1));
    // back: they join the rest with the next start, whether anything is played or not
    std::fs::rename(&away, &dir).unwrap();
    let mut m = meter_with(&data, 2000.0, cfg(), "Victory");
    at(&mut m, 2000.0);
    until("both are there", || there.load(ANN).unwrap().runs.len() == 2 && there.pictures(ANN).len() == 2 && p.waiting().characters().is_empty());
    m.history_close();
}

/// The folder changed while the meter runs: the next line goes to the new one.
#[test]
fn a_folder_chosen_in_the_middle_of_a_fight() {
    let data = folder("changed");
    let dir = data.join("new");
    let mut m = meter(&data);
    begin(&mut m, 0.0, true);
    m.history.wait_for_the_disk();
    let old = Store::new(&data);
    assert_eq!(old.load(ANN).unwrap().runs.len(), 1);
    place::prepare(&dir, "here").unwrap();
    let there = Store::at(dir.clone());
    let mut copied = place::copy(&old, &there, |_, _| true).unwrap();
    if let Value::Dict(d) = &mut m.args.cfg {
        d.insert("history".into(), dict([("enabled", Value::Bool(true)), ("dir", Value::Str(dir.to_string_lossy().into_owned()))]));
    }
    over(&mut m, 96.0, 95.0, 700_000, "boss bar gone");
    result_of_two(&mut m, 99.0);
    m.history.wait_for_the_disk();
    place::bring_late(&old, &there, Some(&copied)).unwrap();
    assert!(place::remove_copied(&old, &there, &mut copied).unwrap());
    m.history_close();
    until("one run, whole", || { let r = there.load(ANN).unwrap().runs; r.len() == 1 && r[0].score == Some(4321) });
    assert!(!data.join("history").exists());
}

/// What keeping a run costs beside today's work, on a 4K picture. By hand, with nothing else running:
/// `cargo test --release -p alogs-meter --test history what_a_run_costs -- --ignored --nocapture --test-threads=1`
#[test]
#[ignore = "a measurement"]
fn what_a_run_costs() {
    #[repr(C)]
    #[derive(Default)]
    struct Memory { cb: u32, faults: u32, sizes: [usize; 9] } // (sizes[0]: the peak, [1]: now)
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetCurrentProcess() -> isize;
        fn K32GetProcessMemoryInfo(p: isize, m: *mut Memory, cb: u32) -> i32;
    }
    let memory = || {
        let mut m = Memory::default();
        unsafe { K32GetProcessMemoryInfo(GetCurrentProcess(), &mut m, std::mem::size_of::<Memory>() as u32) };
        m.sizes.map(|b| b as f64 / 1048576.0)
    };
    let ms = |t: std::time::Instant| t.elapsed().as_secs_f64() * 1000.0;
    let look = picture_4k();
    println!("the picture: {}x{}, {:.0} MB in memory", look.width, look.height, look.data.len() as f64 / 1048576.0);
    let data = folder("run-cost");
    let t = std::time::Instant::now();
    alogs_meter::results::save_picture(&data, &look, "screens", "sent", 3840).unwrap();
    println!("today, each picture for the leaderboards packed on the meter's loop: {:.0} ms, {} KB", ms(t), std::fs::metadata(data.join("logs/screens/sent.jpg")).unwrap().len() / 1024);
    for (what, on, keep) in [("record off, leaderboards off", false, 0), ("record on, leaderboards off", true, 0), ("record off, pictures kept", false, 1), ("record on, pictures kept", true, 1)] {
        let data = folder("run-cost");
        let mut m = meter_with(&data, 0.0, dict([("enabled", Value::Bool(on))]), "Victory");
        if let Value::Dict(d) = &mut m.args.cfg {
            d.insert("capture".into(), dict([("keep_hours", Value::Int(keep))]));
        }
        begin(&mut m, 0.0, true);
        over(&mut m, 96.0, 95.0, 700_000, "boss bar gone");
        at(&mut m, 99.0);
        let before = memory()[1];
        let t = std::time::Instant::now();
        m.picture(&mut NoFrames, &look, "screens", "result_20270115_080000", true, true);
        let first = ms(t);
        let t = std::time::Instant::now();
        let card = |i: i64| dict([("slot", Value::Int(i)), ("name", Value::Str(format!("Player {i}"))), ("self", Value::Bool(i == 0)), ("value", Value::Int(900_000)), ("stat", Value::Str("Damage dealt".into())),
            ("avg_dps", Value::Int(9000)), ("break", Value::Int(3000)), ("taken", Value::Int(100_000)), ("heal", Value::Int(20_000))]);
        let players = || Value::List((0..4).map(card).collect());
        let r = dict([("rating_stars", Value::Int(20)), ("star_cap", Value::Int(20)), ("score", Value::Int(4321)), ("time_s", Value::Int(95)), ("cleared", Value::Bool(true)), ("players", players())]);
        let f = m.last_fight.take().unwrap();
        m.fight_summary(&f.0, vec![("result", r)]);
        m.last_fight = Some(f);
        let summary = ms(t);
        let held = memory()[1] - before;
        let t = std::time::Instant::now();
        m.picture(&mut NoFrames, &look, "battle_data", "20270115_080200", true, true);
        let second = ms(t);
        let f = m.last_fight.take().unwrap();
        m.fight_summary(&f.0, vec![("battle_data", dict([("players", players())]))]);
        m.last_fight = Some(f);
        let t = std::time::Instant::now();
        if on {
            m.history.wait_for_the_disk();
        }
        let (rest, u) = (ms(t), Store::new(&data).usage());
        println!("{what}: on the loop {first:.0} + {second:.0} ms for the two pictures (with pictures kept, 250 of each is the wait until the screen is still, as always), summary {summary:.1} ms; then in the background {rest:.0} ms; memory +{held:.0} MB while it works; on the disk {} KB of pictures, {} bytes of text", (u.result_pictures + u.battle_pictures) / 1024, u.all - u.result_pictures - u.battle_pictures);
        m.history_close();
    }
    let t = std::time::Instant::now();
    let mut m = meter(&folder("run-cost"));
    begin(&mut m, 0.0, true);
    for i in 0..1_000_000 {
        m.env.fixed_now.set(Some(T + i as f64 / 30.0));
        m.history_tick();
    }
    println!("each look at the game, record on: {:.0} ns; peak of all this {:.0} MB", ms(t), memory()[0]);
}

/// What the tab writes into settings.json, read the way the meter reads it: it knows only the keys of its defaults.
#[test]
fn the_meters_own_settings_reader_knows_all_of_it() {
    let data = folder("settings");
    let write = |own: &str| std::fs::write(data.join("settings.json"), format!(r#"{{"history": {own}}}"#)).unwrap();
    write(r#"{"enabled": true, "off": ["pathfinder"], "without": ["mates"], "dir": "D:\\runs", "dir_id": "abc", "paused": false}"#);
    let cfg = alogs_protocol::settings::load(&data);
    assert_eq!(alogs_meter::history::folder(&cfg), Some((PathBuf::from("D:\\runs"), "abc".into())));
    let c = alogs_meter::history::choice(&cfg);
    assert!(c.on && c.records(INTERLINK) && !c.records("pathfinder") && !c.keeps(alogs_history::MATES) && c.keeps(alogs_history::RESULT_PICTURE));
    write(r#"{"paused": true}"#);
    assert!(!alogs_meter::history::choice(&alogs_protocol::settings::load(&data)).records_any(), "aLogs is off");
    write("{}");
    let cfg = alogs_protocol::settings::load(&data);
    assert!(alogs_meter::history::folder(&cfg).is_none() && alogs_meter::history::choice(&cfg).records(INTERLINK));
}

/// The record can't be read: something else has its name.
fn blocked(data: &Path) -> PathBuf {
    let file = data.join(alogs_history::FOLDER).join(format!("{ANN}.jsonl"));
    std::fs::create_dir_all(&file).unwrap();
    file
}

/// The disk doesn't answer when the first event comes: the meter's loop goes on at once.
#[test]
fn nothing_waits_for_a_disk_that_doesnt_answer() {
    let look = Image::new(Mode::Rgb, 1920, 1080, &[40, 40, 40]);
    let mut took = vec![];
    // (what the meter itself does at a fight's start and end takes up to 0.7 s on a busy PC with a slow disk, also with
    // Run History off, and now and then longer: so it gets three tries. To wait for this file would take 2 s at the least,
    // every time: that is when the writer first tries again)
    while !took.iter().any(|ms| *ms < 1500) {
        assert!(took.len() < 3, "{took:?} ms");
        let data = folder(&format!("no-wait-{}", took.len()));
        let file = blocked(&data);
        let mut m = meter(&data);
        let t0 = std::time::Instant::now();
        begin(&mut m, 0.0, true);
        over(&mut m, 90.0, 90.0, 1_000_000, "boss bar gone");
        m.picture(&mut NoFrames, &look, "screens", "result_20270115_080000", true, true);
        took.push(t0.elapsed().as_millis());
        std::fs::remove_dir(file).unwrap();
        assert_eq!(closed(&mut m, ANN).len(), 1);
    }
}

/// A Sim run is open in the file and its next level is seen before the file could be read: one run all the same.
#[test]
fn a_sim_run_goes_on_though_its_file_came_late() {
    let data = folder("late-file");
    let mut m = meter(&data);
    sim_enter(&mut m, 0.0);
    sim_level(&mut m, 10.0, 1);
    sim_level(&mut m, 60.0, 2);
    assert_eq!(closed(&mut m, ANN).len(), 1);
    let away = data.join("away");
    std::fs::rename(Store::new(&data).path(ANN).unwrap(), &away).unwrap();
    let file = blocked(&data);
    let mut m = meter_with(&data, 300.0, Value::None, "Victory");
    sim_enter(&mut m, 300.0);
    sim_level(&mut m, 310.0, 3);
    std::fs::remove_dir(&file).unwrap();
    std::fs::rename(&away, &file).unwrap();
    m.history.wait_for_the_disk();
    sim_level(&mut m, 360.0, 4);
    let runs = closed(&mut m, ANN);
    assert_eq!(runs.iter().map(|r| (r.level.unwrap().n, r.start_not_seen, r.result)).collect::<Vec<_>>(), [(4, false, None)]);
}

/// The same with the player's folder gone for minutes: the run that is open there is asked for until it is back.
#[test]
fn a_sim_run_goes_on_though_its_folder_came_back_late() {
    let data = folder("late-folder");
    let dir = data.join("stick");
    place::prepare(&dir, "here").unwrap();
    let cfg = || dict([("enabled", Value::Bool(true)), ("off", Value::List(vec![])), ("dir", Value::Str(dir.to_string_lossy().into_owned()))]);
    let there = Store::at(dir.clone());
    let mut m = meter_with(&data, 0.0, cfg(), "Victory");
    sim_enter(&mut m, 0.0);
    sim_level(&mut m, 10.0, 1);
    sim_level(&mut m, 60.0, 2);
    m.history_close();
    let p = Place::new(&data, Some(&dir));
    until("it is there, and nothing waits", || there.load(ANN).unwrap().runs.len() == 1 && !p.waits());
    let away = data.join("away");
    until("unplugged", || std::fs::rename(&dir, &away).is_ok());
    let mut m = meter_with(&data, 300.0, cfg(), "Victory");
    sim_enter(&mut m, 300.0);
    sim_level(&mut m, 310.0, 3);
    m.history.wait_for_the_disk();
    assert_eq!(p.waiting().load(ANN).unwrap().runs.len(), 1, "written meanwhile, and nobody waits");
    std::fs::rename(&away, &dir).unwrap();
    let mut t = 312.0;
    until("one run", || {
        t += 1.0;
        at(&mut m, t);
        m.history.wait_for_the_disk();
        let runs = p.load(ANN, true).unwrap().runs;
        runs.len() == 1 && runs[0].level.unwrap().n == 3 && !runs[0].start_not_seen && runs[0].result.is_none()
    });
    m.history_close();
}

/// 11/16 read as 1/16 within ten minutes of Training Details, which was this very run's: no new run begins.
#[test]
fn training_details_of_the_run_itself_dont_split_it() {
    let feed = |m: &mut Meter, t: f64, n: i64| {
        for k in 0..2 {
            at(m, t + k as f64);
            m.stages_feed(Some(&format!("{n}/16")), T + t + k as f64);
        }
    };
    let details = |t: f64| dict([("trial", Value::Str("Earth Training".into())), ("difficulty", Value::Str("Hard".into())), ("seen", Value::Float(T + t))]).as_dict().cloned();
    let begun = |name: &str| {
        let mut m = meter(&folder(name));
        m.sim.details = details(1.0);
        sim_enter(&mut m, 5.0);
        (1..=11).for_each(|n| feed(&mut m, n as f64 * 30.0, n));
        m
    };
    let mut m = begun("own-details");
    feed(&mut m, 360.0, 1);
    feed(&mut m, 370.0, 12);
    let runs = closed(&mut m, ANN);
    assert_eq!(runs.iter().map(|r| (r.level.unwrap().n, r.boss.name.as_deref(), r.result)).collect::<Vec<_>>(), [(12, Some("Earth Training"), None)]);
    // opened again since: that is another run, at once
    let mut m = begun("new-details");
    m.sim.details = details(350.0);
    feed(&mut m, 360.0, 1);
    assert_eq!(closed(&mut m, ANN).len(), 2);
}

/// The kind was switched off with no meter running: the open run ends as the next one starts.
#[test]
fn a_sim_run_ends_though_its_kind_was_switched_off_without_a_meter() {
    let data = folder("sim-off-meanwhile");
    let mut m = meter(&data);
    sim_enter(&mut m, 0.0);
    sim_level(&mut m, 10.0, 1);
    assert_eq!(closed(&mut m, ANN).iter().map(how).collect::<Vec<_>>(), [(None, None)]);
    let mut m = meter_with(&data, 300.0, off(&[SIM]), "Victory");
    at(&mut m, 300.0);
    m.history.wait_for_the_disk();
    at(&mut m, 302.0);
    assert_eq!(closed(&mut m, ANN).iter().map(how).collect::<Vec<_>>(), [(Some(Outcome::Unknown), Some(Why::NotWatching))]);
}

/// Switched off while it went on (its kind or all of it): the run is over for the record, not "not finished".
#[test]
fn a_sim_run_ends_as_its_kind_is_switched_off() {
    for (name, to) in [("sim-off", off(&[SIM])), ("sim-all-off", dict([("enabled", Value::Bool(false))]))] {
        let mut m = meter(&folder(name));
        sim_enter(&mut m, 0.0);
        sim_level(&mut m, 10.0, 1);
        if let Value::Dict(d) = &mut m.args.cfg {
            d.insert("history".into(), to);
        }
        at(&mut m, 80.0);
        assert_eq!(closed(&mut m, ANN).iter().map(how).collect::<Vec<_>>(), [(Some(Outcome::Unknown), Some(Why::NotWatching))], "{name}");
    }
}

/// The game said that the leader ended the fight, and nobody read the result screen: with full stars it is a clear.
#[test]
fn a_fight_the_leader_ended_isnt_said_to_be_left() {
    let mut m = meter(&folder("leader-left"));
    let (tx, rx) = std::sync::mpsc::channel();
    m.events = Some(rx);
    begin(&mut m, 0.0, true);
    over(&mut m, 100.0, 100.0, 700_000, "boss bar gone");
    m.rs.leader_ended = Some(m.last_fight.as_ref().unwrap().0.csv_name.clone());
    at(&mut m, 108.0);
    tx.send(Event::Enter("home".into(), None)).unwrap();
    m.game_events(&mut Log);
    assert_eq!(closed(&mut m, ANN).iter().map(how).collect::<Vec<_>>(), [(Some(Outcome::Unknown), Some(Why::NoResult))]);
}

/// The boss with a twin: the damage dealt to the twin isn't in the boss's bar. What the bar said stays.
#[test]
fn a_boss_with_a_twin_keeps_the_health_its_bar_showed() {
    let s = serde_json::json!({ "boss": "Made-up Twin", "puppetId": "80000127", "level": 60, "meter": { "damage": 1_030_000, "max_hp": 1_000_000 } });
    let mut run = Run { left: Some(0.4), ..Run::new("i1".into(), INTERLINK, 1.0) };
    alogs_history::import::facts(&s, &mut run);
    assert_eq!((run.left, run.damage), (Some(0.4), Some(1_030_000)));
    let mut earlier = Run::new("i2".into(), INTERLINK, 1.0);
    alogs_history::import::facts(&s, &mut earlier);
    assert_eq!(earlier.left, None, "not known, never 0%");
    let mut other = Run::new("i3".into(), INTERLINK, 1.0);
    alogs_history::import::facts(&serde_json::json!({ "boss": "B", "puppetId": "1", "meter": { "damage": 600, "max_hp": 1000 } }), &mut other);
    assert_eq!(other.left, Some(0.4));
}

/// Deleted runs stay deleted in another folder too, and nothing is there twice.
#[test]
fn earlier_runs_arent_taken_over_again_into_another_folder() {
    let data = folder("earlier-folder");
    std::fs::create_dir_all(data.join("logs")).unwrap();
    std::fs::write(data.join("logs/sim_runs.csv"), format!("time,uid,trial,difficulty,seconds,picture\n2027-01-01 08:00:00,{ANN},Made-up Training,Hard,300,\n")).unwrap();
    let mut m = meter(&data);
    at(&mut m, 0.0);
    assert_eq!(closed(&mut m, ANN).len(), 1);
    let dir = data.join("another");
    let id = place::prepare(&dir, "here").unwrap();
    let cfg = dict([("enabled", Value::Bool(true)), ("dir", Value::Str(dir.to_string_lossy().into_owned())), ("dir_id", Value::Str(id))]);
    let mut m = meter_with(&data, 10.0, cfg, "Victory");
    at(&mut m, 10.0);
    m.history.wait_for_the_disk();
    m.history_close();
    assert!(Place::new(&data, Some(&dir)).load(ANN, true).unwrap().runs.is_empty());
}

/// Files of two characters and somebody else's fight, as an aLogs without a record left them.
fn older_files(data: &Path) {
    std::fs::create_dir_all(data.join("logs/fights")).unwrap();
    let fight = |stamp: &str, started: &str, uid: &str, bossrush: bool| {
        let text = format!(r#"{{"boss": "Made-up Boss", "puppetId": "1", "uid": "{uid}", "started": "{started}", "bossrush": {bossrush}, "meter": {{"seconds": 90.0}},
            "result": {{"rating_stars": 20, "star_cap": 20, "time_s": 90, "cleared": true, "players": []}}}}"#);
        std::fs::write(data.join(format!("logs/fights/{stamp}_MadeupBoss.json")), text).unwrap();
    };
    fight("20260101_080000", "2026-01-01 08:00:00", ANN, true);
    fight("20260102_080000", "2026-01-02 08:00:00", ANN, true);
    fight("20260103_080000", "2026-01-03 08:00:00", "900000009", true);
    fight("20260104_080000", "2026-01-04 08:00:00", "900000008", false);
    std::fs::write(data.join("logs/fights/20260105_080000_Torn.json"), "{").unwrap();
    std::fs::write(data.join("logs/sim_runs.csv"), format!("time,uid,trial,difficulty,seconds,picture\n2026-01-01 09:00:00,{ANN},Made-up Training,Hard,300,\n")).unwrap();
}

fn have(data: &Path, uid: &str) -> Vec<String> {
    let mut ids: Vec<String> = Store::new(data).load(uid).unwrap().runs.into_iter().map(|r| r.id).collect();
    ids.sort();
    ids
}

/// The meter's program as aLogs starts it for this (`history.rs` of alogs-app).
fn earlier_runs_program(data: &Path) -> std::process::Child {
    std::process::Command::new(env!("CARGO_BIN_EXE_alogs-meter")).arg("--earlier-runs").env("ALOGS_DATA", data).spawn().unwrap()
}

#[test]
fn earlier_runs_come_without_the_game() {
    let data = folder("without-the-game");
    older_files(&data);
    let go = || earlier_runs_program(&data).wait().unwrap().code();
    assert_eq!(go(), Some(2), "the settings can't be read: nothing");
    let set = |text: &str| std::fs::write(data.join("settings.json"), text).unwrap();
    for off in [r#"{"history": {"enabled": false}}"#, r#"{"history": {"paused": true}}"#, r#"{"history": {"off": ["interlink", "holo_sim"]}}"#] {
        set(off);
        assert_eq!((go(), Store::new(&data).characters().len()), (Some(1), 0), "{off}");
    }
    set(r#"{"history": {"enabled": true}}"#);
    let place = Place::new(&data, None);
    assert_eq!(import::still_to_take_over(&data, &place), [ANN, "900000009"]);
    assert_eq!(go(), Some(0));
    assert_eq!((have(&data, ANN), have(&data, "900000009")), (vec!["i20260101_080000".into(), "i20260102_080000".into(), "s20260101090000".into()], vec!["i20260103_080000".to_string()]));
    assert!(!data.join("logs/meter.log").exists() && !data.join("status.json").exists(), "it does nothing else");
    // again: nothing doubled, and nothing deleted comes back
    Store::new(&data).delete(ANN, &["i20260101_080000".into()]).unwrap();
    let file = std::fs::read(Store::new(&data).path(ANN).unwrap()).unwrap();
    assert!(import::still_to_take_over(&data, &place).is_empty());
    assert_eq!(go(), Some(0));
    assert_eq!(std::fs::read(Store::new(&data).path(ANN).unwrap()).unwrap(), file);
    // files of a character that comes later (its record was off then) are found, the ones looked at before aren't read
    std::fs::write(data.join("logs/fights/20260103_080000_MadeupBoss.json"), std::fs::read_to_string(data.join("logs/fights/20260103_080000_MadeupBoss.json")).unwrap().replace("900000009", "900000007")).unwrap();
    assert_eq!(import::still_to_take_over(&data, &place), ["900000007"]);
}

/// The game was there already as aLogs started: its meter does the same at the same moment.
#[test]
fn earlier_runs_come_once_with_a_meter_at_work() {
    for round in 0..6 {
        let data = folder(&format!("both-at-once-{round}"));
        older_files(&data);
        std::fs::write(data.join("settings.json"), r#"{"history": {"enabled": true}}"#).unwrap();
        let (mut one, mut two) = (earlier_runs_program(&data), earlier_runs_program(&data));
        std::thread::sleep(std::time::Duration::from_millis(round * 15));
        let mut m = meter(&data);
        begin(&mut m, 0.0, true);
        assert_eq!((one.wait().unwrap().code(), two.wait().unwrap().code()), (Some(0), Some(0)));
        let runs = closed(&mut m, ANN);
        assert_eq!(runs.len(), 4, "three from before and the one going on");
        assert_eq!(runs.iter().filter(|r| r.earlier).count(), 3);
        assert_eq!(have(&data, "900000009").len(), 1);
    }
}

/// The runs of the player's account on the site can be there first (the folder was away as the older files' turn came).
#[test]
fn earlier_runs_arent_doubled_by_the_ones_from_the_site() {
    let (data, before) = (folder("after-the-site"), folder("after-the-site-before"));
    for d in [&data, &before] {
        older_files(d);
        std::fs::write(d.join("settings.json"), r#"{"history": {"enabled": true}}"#).unwrap();
    }
    assert_eq!(earlier_runs_program(&before).wait().unwrap().code(), Some(0));
    let place = Place::new(&data, None);
    let of_the_files = Store::new(&before).load(ANN).unwrap().runs;
    let sim = of_the_files.iter().find(|r| r.kind == SIM).unwrap();
    let from_site = |id: &str, r: &Run| Run { id: id.into(), from_site: true, damage: Some(7), ..r.clone() };
    // the Sim win under the id of a second one in its second, and another win of that very second
    let mut other = from_site(&format!("{}_1", sim.id), sim);
    other.time_s = Some(250.0);
    let fight = of_the_files.iter().find(|r| r.id == "i20260101_080000").unwrap();
    let theirs = from_site(&fight.id, fight).without(alogs_history::RESULT_PICTURE);
    place.first().put_all(ANN, &[theirs, from_site(&format!("{}_2", sim.id), sim), other]).unwrap();
    assert_eq!(earlier_runs_program(&data).wait().unwrap().code(), Some(0));
    let runs = Store::new(&data).load(ANN).unwrap().runs;
    assert_eq!((runs.len(), runs.iter().filter(|r| r.from_site).count()), (4, 1), "this PC's own files say more, but there is none of the other win");
    let now = runs.iter().find(|r| r.id == fight.id).unwrap();
    assert!(now.damage == fight.damage && now.left_out == [alogs_history::RESULT_PICTURE], "what the player took out stays out");
    assert!(runs.iter().any(|r| r.id == format!("{}_2", sim.id) && !r.from_site), "with its pictures' name");
}

/// The player's folder is away: nobody knows whether it was done there, so it is asked again.
#[test]
fn earlier_runs_wait_for_a_folder_that_is_away() {
    let data = folder("earlier-away");
    older_files(&data);
    let (dir, away) = (folder("earlier-away-chosen"), folder("earlier-away-gone"));
    let id = place::prepare(&dir, "here").unwrap();
    std::fs::write(data.join("settings.json"), serde_json::json!({ "history": { "dir": dir, "dir_id": id } }).to_string()).unwrap();
    std::fs::remove_dir_all(&away).unwrap();
    std::fs::rename(&dir, &away).unwrap();
    let go = || earlier_runs_program(&data).wait().unwrap().code();
    let place = Place::new(&data, Some(&dir)).marked(Some(&id));
    assert_eq!((go(), import::still_to_take_over(&data, &place).len(), place.waits()), (Some(1), 2, false));
    std::fs::rename(&away, &dir).unwrap();
    assert_eq!((go(), import::still_to_take_over(&data, &place).len()), (Some(0), 0));
    place.carry().unwrap();
    assert_eq!(Store::at(dir).load(ANN).unwrap().runs.len(), 3);
}

/// Older files have the word None where aLogs didn't know whose run it was: nobody of that name gets a record.
#[test]
fn a_run_of_nobody_known_makes_no_character() {
    let data = folder("nobody");
    older_files(&data);
    let logs = data.join("logs");
    std::fs::write(logs.join("fights/20260105_080000_Made_Up.json"), r#"{"uid": "None", "bossrush": true, "boss": "Made-up", "started": "2026-01-05 08:00:00"}"#).unwrap();
    let mut csv = std::fs::read_to_string(logs.join("sim_runs.csv")).unwrap();
    csv += "2026-01-05 09:00:00,None,Made-up Training,Hard,100.0,\n";
    std::fs::write(logs.join("sim_runs.csv"), csv).unwrap();
    std::fs::write(data.join("settings.json"), r#"{"history": {"enabled": true}}"#).unwrap();
    let place = Place::new(&data, None);
    assert_eq!(import::still_to_take_over(&data, &place), [ANN, "900000009"]);
    assert_eq!(earlier_runs_program(&data).wait().unwrap().code(), Some(0));
    // and one an older version made isn't offered
    std::fs::copy(data.join("history").join(format!("{ANN}.jsonl")), data.join("history/None.jsonl")).unwrap();
    assert_eq!(place.characters(true), [ANN, "900000009"]);
}
