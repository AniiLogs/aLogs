//! Whether each language's notices fit their card (docs/languages.md): the card at 1080p leaves about 313 px for the
//! text, the head at 16 px and the detail at 14 px in Segoe UI SemiBold (with Windows' font for the language's script,
//! alogs_reader::text::use_script_of); a longer line is cut with "…". Prints every line that would be cut, per
//! language. By hand (needs Windows' fonts):
//! `cargo test -p alogs-meter --test notice_widths -- --ignored --nocapture`

use alogs_reader::text::{Font, use_script_of};

#[test]
#[ignore = "by hand: needs Windows' fonts; prints which notices are cut"]
fn notices_fit_their_card() {
    let dir = std::path::PathBuf::from(std::env::var("WINDIR").unwrap_or_else(|_| r"C:\Windows".into())).join("Fonts");
    let font = Font::load(&dir.join("seguisb.ttf")).or_else(|| Font::load(&dir.join("segoeui.ttf"))).expect("Segoe UI");
    let room = 313.0;
    let mut cut = 0;
    for (lang, _) in alogs_i18n::LANGUAGES {
        use_script_of(lang);
        let strings = alogs_i18n::strings(lang);
        for (key, text) in &strings {
            let Some(text) = text.as_str() else { continue };
            if !(key.starts_with("overlay.notice.") || key.starts_with("overlay.control.")) {
                continue;
            }
            // a placeholder at a typical length
            let shown = alogs_i18n::fill(text, &[("n", &12), ("note", &"no Gizmo screen read"), ("position", &3), ("total", &120),
                ("boss", &"Shadowmaw"), ("trial", &"Earth Training"), ("difficulty", &"Hard"), ("rank", &"Gold II"), ("plugins", &"DPS meter, Sanctum Helper")]);
            let px = if key.ends_with(".detail") { 14.0 } else { 16.0 };
            let w = font.length(&shown, px);
            if w > room {
                cut += 1;
                println!("{lang:6} {key}: {w:.0} px > {room} px: {shown}");
            }
        }
    }
    println!("{cut} lines would be cut with \"…\"");
}
