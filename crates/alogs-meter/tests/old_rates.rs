//! Interlink's Alpha Blazen and Alpha Rookey: the game's files still have their HP of Seasons 1 to 3.

use alogs_reader::boss::{self, Row};
use std::path::PathBuf;

fn row(id: &str) -> Row {
    let rows = boss::load_catalog(&PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("res"), None).unwrap();
    rows.into_iter().find(|r| r["puppetId"] == id && r["table"] == "puppet_data").unwrap()
}

#[test]
fn their_hp_is_the_one_their_fights_have() {
    // the files' 19,121,811 x 6500 / 2381 and 18,809,900 x 5000 / 2381
    for (id, hp) in [("80000104", 52_201_500), ("80000108", 39_500_000)] {
        assert_eq!(boss::boss_max_hp(&row(id), 60, None), Some(hp), "{id}");
    }
}

#[test]
fn a_new_value_in_the_files_is_taken_as_it_is() {
    let mut r = row("80000108");
    r.insert("fixed_hp_rate".into(), r#"{"1": 3, "2": 4000}"#.into());
    assert_eq!(boss::boss_max_hp(&r, 60, None), Some(31_600_000));
}

#[test]
fn a_measured_hp_still_comes_first() {
    // Blazen comes back as a side boss: should it have less HP there, Battle Data corrects it
    let cal = serde_json::json!({"80000104@60": {"measured": 40_155_000}});
    assert_eq!(boss::boss_max_hp(&row("80000104"), 60, Some(&cal)), Some(40_155_000));
}

#[test]
fn other_bosses_keep_the_files_hp() {
    // Blazen of the two-boss fight, Panpanta
    for (id, hp) in [("80000120", 8_863_800), ("80000102", 40_815_000)] {
        assert_eq!(boss::boss_max_hp(&row(id), 60, None), Some(hp), "{id}");
    }
}

#[test]
fn a_boss_with_old_hp_never_measured_may_turn_out_to_have_much_more() {
    let takes = |id: &str, by: f64| boss::measured_range(&row(id)).contains(&by);
    assert!(takes("80000099", 2.3), "Irisal: still its old HP in the files");
    assert!(!takes("80000099", 3.5));
    for id in ["80000104", "80000108", "80000102", "80000120"] {
        assert!(takes(id, 0.97) && !takes(id, 2.3), "{id}");
    }
}
