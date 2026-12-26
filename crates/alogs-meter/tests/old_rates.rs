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
    let takes = |id: &str, by: f64| boss::measured_fits(&row(id), by);
    assert!(takes("80000099", 2.3), "Irisal: still its old HP in the files");
    assert!(!takes("80000099", 3.5));
    for id in ["80000104", "80000108", "80000102", "80000120"] {
        assert!(takes(id, 0.97) && !takes(id, 2.3), "{id}");
    }
}

#[test]
fn should_they_have_the_files_hp_after_all_battle_data_corrects_it() {
    // (measured / predicted when the fight has the old HP: 2381 / 6500 and 2381 / 5000, a little less as for every boss)
    for (id, by) in [("80000104", 0.366), ("80000108", 0.476)] {
        for off in [0.92, 0.97, 1.0] {
            assert!(boss::measured_fits(&row(id), by * off), "{id} {off}");
        }
        assert!(!boss::measured_fits(&row(id), by * 0.8), "{id}: a misread");
    }
    assert!(!boss::measured_fits(&row("80000104"), 0.45), "a misread");
    assert!(!boss::measured_fits(&row("80000102"), 0.37), "another boss");
}

#[test]
fn a_value_measured_against_the_old_hp_is_not_used() {
    let cal = serde_json::json!({"80000108@60": {"predicted": 18_809_900, "measured": 21_000_000},
                                 "80000104@60": {"predicted": 52_201_500, "measured": 18_700_000}});
    assert_eq!(boss::boss_max_hp(&row("80000108"), 60, Some(&cal)), Some(39_500_000), "from before the correction");
    assert_eq!(boss::boss_max_hp(&row("80000104"), 60, Some(&cal)), Some(18_700_000), "from after it");
}
