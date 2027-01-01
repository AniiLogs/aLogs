//! Interlink's Alpha Jartillary splits in two at 9 stars: the damage dealt is then more than the HP its bar loses.

use alogs_meter::env::Env;
use alogs_meter::fights::Fight;
use alogs_meter::meter::{Args, Meter};
use alogs_reader::boss::{self, Row};
use alogs_reader::ocr::NoOcr;
use std::path::PathBuf;

const RED: [u8; 3] = [250, 107, 105];
const EDGE: [u8; 3] = [48, 27, 24];
const T: f64 = 1_800_000_000.0;
const HP: i64 = 50_492_000;

fn env(name: &str) -> Env {
    let data = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&data);
    std::fs::create_dir_all(&data).unwrap();
    let mut env = Env::new(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("res"), data);
    env.write_files = false;
    env.fixed_now.set(Some(T));
    env
}

fn row(env: &Env, id: &str) -> Row {
    let rows = boss::load_catalog(&env.res, None).unwrap();
    rows.into_iter().find(|r| r["puppetId"] == id && r["table"] == "puppet_data").unwrap()
}

fn fight(env: &Env, id: &str, bossrush: bool) -> Fight {
    let r = row(env, id);
    let title = r["bossTitle_en"].clone();
    Fight::new(env, &title, 60, r, HP, bossrush, false, None, None)
}

/// One look with the bar at `fill` of its `seg` bars left.
fn look(f: &mut Fight, env: &Env, at: f64, seg: i64, fill: f64) {
    let grades = boss::load_grades(&env.res, None).unwrap();
    f.seg = Some(seg);
    f.seg_fill = fill;
    f.update(env, Some(fill), RED, EDGE, None, None, &grades, 180.0, Some(T + at), true);
}

/// The HP lost when `seg` bars are left and the top one is full.
fn lost(env: &Env, seg: i64) -> i64 {
    let cum = &boss::load_grades(&env.res, None).unwrap()[boss::GRADE_BASE];
    (cum[cum.len() - 1 - seg as usize] * HP as f64).round() as i64
}

fn extra(hp: i64) -> i64 {
    (hp as f64 * boss::TWIN_EXTRA).round() as i64
}

#[test]
fn the_twins_damage_counts_from_nine_stars_on() {
    let env = env("twin-counts");
    let mut f = fight(&env, "80000127", true);
    look(&mut f, &env, 1.0, 21, 1.0);
    look(&mut f, &env, 5.0, 14, 1.0);
    assert!(f.damage > 0);
    assert_eq!(f.team_damage(), f.damage, "one body before 9 stars");
    look(&mut f, &env, 20.0, 12, 1.0);
    assert_eq!(f.phases[0].twin_at, Some(f.damage), "9 stars: it splits");
    assert_eq!(f.team_damage(), f.damage);
    let at = f.damage;
    look(&mut f, &env, 60.0, 5, 1.0);
    assert_eq!(f.damage, lost(&env, 5), "the HP labels go by the HP lost");
    assert_eq!(f.team_damage(), f.damage + extra(f.damage - at));
    assert!((f.avg - f.team_damage() as f64 / f.elapsed).abs() < 1.0, "the DPS goes by the damage dealt");
    // down: its whole HP, and the twin's part of all of it
    f.mark_defeated(&env, "test");
    assert_eq!(f.damage, HP);
    assert_eq!(f.team_damage(), HP + extra(HP - at));
    assert_eq!(f.team_damage(), f.team_max());
}

#[test]
fn it_does_not_split_while_broken() {
    let env = env("twin-broken");
    let mut f = fight(&env, "80000127", true);
    look(&mut f, &env, 1.0, 21, 1.0);
    look(&mut f, &env, 5.0, 14, 1.0);
    f.brk.phase = "broken";
    look(&mut f, &env, 20.0, 11, 1.0);
    assert_eq!((f.phases[0].twin_at, f.team_damage()), (None, f.damage));
    f.brk.phase = "refill";
    look(&mut f, &env, 28.0, 10, 1.0);
    assert_eq!(f.phases[0].twin_at, Some(lost(&env, 10)), "once it is up again");
}

#[test]
fn a_fight_first_read_after_the_split_counts_it_from_nine_stars() {
    let env = env("twin-late");
    let mut f = fight(&env, "80000127", true);
    look(&mut f, &env, 1.0, 6, 1.0);
    let at = lost(&env, 12);
    assert_eq!(f.phases[0].twin_at, Some(at));
    assert_eq!(f.team_damage(), f.damage + extra(f.damage - at));
}

#[test]
fn a_corrected_level_scales_the_twins_part_too() {
    let env = env("twin-level");
    let mut f = fight(&env, "80000127", true);
    look(&mut f, &env, 1.0, 21, 1.0);
    look(&mut f, &env, 5.0, 14, 1.0);
    look(&mut f, &env, 20.0, 12, 1.0);
    look(&mut f, &env, 60.0, 5, 1.0);
    let (team, avg) = (f.team_damage(), f.avg);
    f.correct_level(65, &[HP * 2], None);
    assert!((f.team_damage() - team * 2).abs() <= 3, "{} {}", f.team_damage(), team);
    assert!((f.avg / avg - 2.0).abs() < 1e-6);
}

#[test]
fn other_bosses_and_the_world_count_the_hp_lost() {
    let env = env("twin-others");
    for (id, bossrush) in [("80000102", true), ("80000127", false)] {
        let mut f = fight(&env, id, bossrush);
        look(&mut f, &env, 1.0, 21, 1.0);
        look(&mut f, &env, 5.0, 14, 0.9);
        look(&mut f, &env, 60.0, 5, 0.5);
        assert!(f.damage > 0);
        assert_eq!((f.team_damage(), f.team_max()), (f.damage, f.max_hp), "{id}");
    }
}

#[test]
fn a_measured_hp_is_not_used_for_a_boss_with_a_twin() {
    let env = env("twin-hp");
    let cal = serde_json::json!({"80000127@60": {"measured": 84_757_221}, "80000102@60": {"measured": 12_345_678}});
    assert_eq!(boss::boss_max_hp(&row(&env, "80000127"), 60, Some(&cal)), Some(HP), "the game's own HP");
    assert_eq!(boss::boss_max_hp(&row(&env, "80000102"), 60, Some(&cal)), Some(12_345_678));
}

#[test]
fn the_run_that_is_sent_has_the_damage_dealt_and_the_real_hp() {
    let env = env("twin-run");
    let mut f = fight(&env, "80000127", true);
    look(&mut f, &env, 1.0, 21, 1.0);
    look(&mut f, &env, 5.0, 14, 1.0);
    look(&mut f, &env, 20.0, 12, 1.0);
    look(&mut f, &env, 60.0, 5, 1.0);
    let args = Args { cfg: alogs_protocol::settings::defaults(), duration: 180.0, level: None, boss_id: None, replay: false,
                      no_submit: true, no_debug_frames: true, no_overlay: false, no_auto_click: true, player_log: PathBuf::new() };
    let m = Meter::new(env, args, Box::new(NoOcr), None);
    let run = m.run_of(&f);
    assert_eq!((run.damage, run.max_hp), (f.team_damage(), HP));
    assert!(run.damage > f.damage);
}

/// One look with the counter read as `xn` (None: not read) and the bar on screen at `fill`.
fn counted(f: &mut Fight, env: &Env, at: f64, xn: Option<i64>, fill: f64) {
    let grades = boss::load_grades(&env.res, None).unwrap();
    f.update(env, Some(fill), RED, EDGE, xn, None, &grades, 180.0, Some(T + at), true);
}

#[test]
fn followed_from_the_middle_the_twin_counts_from_nine_stars() {
    // the bar on screen is a little down before its counter has been read three times
    for fill in [0.99, 0.97, 0.9] {
        let env = env("twin-middle");
        let mut f = fight(&env, "80000127", true);
        counted(&mut f, &env, 0.5, None, fill);
        assert_eq!(f.phases[0].twin_at, None, "{fill}: which bar it is isn't known yet");
        for i in 0..4 {
            counted(&mut f, &env, 1.0 + i as f64, Some(5), fill);
        }
        assert_eq!(f.seg, Some(5));
        assert_eq!(f.phases[0].twin_at, Some(lost(&env, 12)), "{fill}");
        assert_eq!(f.team_damage(), f.damage + extra(f.damage - lost(&env, 12)));
    }
}

#[test]
fn a_first_bar_partly_down_is_no_twin() {
    let env = env("twin-first-bar");
    let mut f = fight(&env, "80000127", true);
    counted(&mut f, &env, 0.5, None, 0.8);
    for i in 0..4 {
        counted(&mut f, &env, 1.0 + i as f64, Some(21), 0.8);
    }
    assert_eq!((f.seg, f.phases[0].twin_at), (Some(21), None));
    assert_eq!(f.team_damage(), f.damage);
}
