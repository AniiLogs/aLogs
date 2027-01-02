//! Reading the game's screen: the boss bar, its fill and break gauge, the texts around it and the xN counter.
//! Ports of aLogs B16 `bossbar/reader.py` and `xn_digits.py` (OCR itself is in `ocr`).

pub mod aniilog_pages;
pub mod aniimo_page;
pub mod badge_notice;
pub mod badges;
pub mod bar;
pub mod boss;
pub mod bundles;
pub mod cooldown;
pub mod cyrillic;
pub mod display_case;
pub mod gallery;
pub mod game_art;
pub mod gamefont;
pub mod hangul;
pub mod home_index;
pub mod icons;
pub mod icons_extract;
pub mod journal;
pub mod names;
pub mod ocr;
pub mod parse;
pub mod prep;
pub mod profile_edit;
pub mod profile_marks;
pub mod sparkling_list;
pub mod text;
pub mod unlocks;
pub mod wardrobe;
pub mod xn;
