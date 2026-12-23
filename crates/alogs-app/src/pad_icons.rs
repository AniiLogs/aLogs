//! The controller buttons' icons, for the hotkey under the button over the game and in General's controller picker.
//! They are Steam's own, read from the player's Steam folder (nothing of them is in this repository or downloaded).
//! Without Steam, or when one of a hotkey's buttons has none, the hotkey is shown by its buttons' names as before.

use crate::extra_pads;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::OnceLock;

/// Each button (gamepad.rs and extra_pads.rs bits) and its picture in Steam's sets (128 x 128 PNG), in the order a combination is read.
const FILES: [(u32, &str); 23] = [
    (0x100, "xbox_lb"), (0x200, "xbox_rb"), (0x1_0000, "xbox_lt"), (0x2_0000, "xbox_rt"), (0x400, "xbox_button_logo"),
    (0x20, "xbox_button_select"), (0x10, "xbox_button_start"), (0x40, "shared_lstick_click"), (0x80, "shared_rstick_click"),
    (0x1, "shared_dpad_up"), (0x2, "shared_dpad_down"), (0x4, "shared_dpad_left"), (0x8, "shared_dpad_right"),
    (0x1000, "shared_button_a"), (0x2000, "shared_button_b"), (0x4000, "shared_button_x"), (0x8000, "shared_button_y"),
    (extra_pads::M1, "shared_m1"), (extra_pads::M2, "shared_m2"), (extra_pads::M3, "shared_m3"), (extra_pads::M4, "shared_m4"),
    (extra_pads::LM, "shared_lm"), (extra_pads::RM, "shared_rm"),
];

/// A button's icon stands in a label as one letter, of those Unicode leaves to everybody's own use.
const FIRST: u32 = 0xE000;

/// Where Steam is installed, as it tells Windows.
fn steam() -> Option<PathBuf> {
    use windows_sys::Win32::System::Registry::{HKEY_CURRENT_USER, RRF_RT_REG_SZ, RegGetValueW};
    let wide = |s: &str| s.encode_utf16().chain([0]).collect::<Vec<u16>>();
    let (key, value) = (wide(r"Software\Valve\Steam"), wide("SteamPath"));
    let mut path = [0u16; 1024];
    let mut bytes = std::mem::size_of_val(&path) as u32;
    let went = unsafe { RegGetValueW(HKEY_CURRENT_USER, key.as_ptr(), value.as_ptr(), RRF_RT_REG_SZ, std::ptr::null_mut(), path.as_mut_ptr().cast(), &mut bytes) };
    let written = path.iter().position(|&c| c == 0).unwrap_or(0);
    (went == 0 && written > 0).then(|| PathBuf::from(String::from_utf16_lossy(&path[..written])))
}

/// One of Steam's sets, read once: "dark" (dark buttons, light letters) or "knockout" (the letters cut out, a mask).
fn set(name: &str) -> HashMap<u32, Vec<u8>> {
    let Some(home) = steam().map(|s| s.join(r"controller_base\images\api").join(name)) else { return HashMap::new() };
    FILES.iter().filter_map(|&(b, file)| Some((b, std::fs::read(home.join(format!("{file}_md.png"))).ok().filter(|p| p.len() < 256 * 1024)?))).collect()
}

fn dark() -> &'static HashMap<u32, Vec<u8>> {
    static DARK: OnceLock<HashMap<u32, Vec<u8>>> = OnceLock::new();
    DARK.get_or_init(|| set("dark"))
}

/// These buttons as a label of icons, one letter each: None when there isn't an icon for every one of them.
pub fn label(buttons: u32) -> Option<String> {
    label_from(buttons, |b| dark().contains_key(&b))
}

fn label_from(buttons: u32, has: impl Fn(u32) -> bool) -> Option<String> {
    let known = FILES.iter().fold(0, |all, f| all | f.0);
    if buttons == 0 || buttons & !known != 0 {
        return None;
    }
    FILES.iter().filter(|f| buttons & f.0 != 0).map(|f| has(f.0).then(|| char::from_u32(FIRST + f.0.trailing_zeros())).flatten()).collect()
}

/// The buttons of a label of icons, in its order: None for a label of words.
pub fn buttons(label: &str) -> Option<Vec<u32>> {
    let of = |c: char| (c as u32).checked_sub(FIRST).filter(|b| *b < 32).map(|b| 1u32 << b).filter(|b| FILES.iter().any(|f| f.0 == *b));
    label.chars().map(of).collect::<Option<Vec<u32>>>().filter(|b| !b.is_empty())
}

/// A button's picture (a PNG), dark with light letters.
pub fn picture(button: u32) -> Option<&'static [u8]> {
    dark().get(&button).map(Vec::as_slice)
}

/// For the settings page: each button's picture as a mask, so that it takes the theme's text colour ({"256": "data:..."}).
pub fn masks() -> serde_json::Value {
    use base64::Engine as _;
    set("knockout").into_iter().map(|(b, png)| (b.to_string(), format!("data:image/png;base64,{}", base64::engine::general_purpose::STANDARD.encode(png)).into())).collect::<serde_json::Map<_, _>>().into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_label_is_icons_only_when_every_button_has_one() {
        let two = label_from(0x400 | 0x200, |_| true).unwrap();
        assert_eq!(buttons(&two), Some(vec![0x200, 0x400]), "RB, then Xbox");
        assert_eq!(label_from(0x400 | 0x200, |b| b != 0x400), None, "one without: names");
        assert_eq!((label_from(0, |_| true), label_from(0x800, |_| true)), (None, None), "none, and one nobody knows");
        for (b, _) in FILES {
            assert_eq!(buttons(&label_from(b, |_| true).unwrap()), Some(vec![b]));
        }
    }

    #[test]
    fn a_label_of_words_has_no_icons() {
        for words in ["", "Ins", "Ctrl+K", "RB+Xbox", "\u{E009}+K", "\u{E00B}"] {
            assert_eq!(buttons(words), None, "{words}");
        }
    }

    /// Steam's sets on this PC: `cargo test --bin alogs-app pad_icons -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn steams_sets() {
        for name in ["dark", "knockout"] {
            println!("{name}: {} of {}", set(name).len(), FILES.len());
        }
    }
}
