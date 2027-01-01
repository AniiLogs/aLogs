//! The game's screens in each of its languages: texts built from the game's own wordings (res/game_words.json, the
//! game's text tables, `cargo xtask game-words`), made to look like OCR reads them (Chinese and Japanese with spaces
//! between the letters and full-width digits, Latin without accents, Vietnamese also as English OCR reads it), then
//! put back into English (`gamewords::Canon`) and handed to the meter's own readers, which must find what they find
//! in English. No screenshot of the game in another language was at hand: docs/game-languages-test.md lists the ones
//! that would test the reading itself.

use alogs_gamedata::gamewords::{Canon, LANGS, Words, lang, shipped_words};
use alogs_meter::results_parse as rp;
use alogs_meter::screens::{Heads, screen_spotted};
use unicode_normalization::UnicodeNormalization;

fn table() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("res").join("game_words.json")
}

/// Every language but English, with its words and its Canon.
fn languages() -> Vec<(&'static str, Words, Canon)> {
    LANGS
        .iter()
        .filter(|l| l.code != "en")
        .map(|l| {
            let w = shipped_words(&table(), l.code).unwrap_or_else(|| panic!("no words for {} in game_words.json", l.code));
            let c = Canon::new(l.code, &w).unwrap();
            (l.code, w, c)
        })
        .collect()
}

fn wordings<'a>(w: &'a Words, en: &str) -> &'a [String] {
    w.iter().find(|p| p.0 == en).map_or(&[], |p| p.1.as_slice())
}

/// The first wording (the most used text id's), with a template's placeholder filled in.
fn first(w: &Words, en: &str, value: &str) -> String {
    let v = wordings(w, en).first().unwrap_or_else(|| panic!("no wording of {en:?}"));
    v.replace("{0}", value).replace("%s", value).replace("%d", value)
}

/// As Windows OCR might give it: Chinese/Japanese letters spaced and digits full-width; Latin letters without
/// accents (Vietnamese and Indonesian are read by English OCR); the rest as it is.
fn ocr_like(code: &str, s: &str) -> Vec<String> {
    let mut out = vec![s.to_string()];
    match lang(code).unwrap().script {
        alogs_gamedata::gamewords::Script::Cjk => {
            // every Chinese/Japanese letter a word of its own, a run of digits and Latin letters one word
            let mut spaced = String::new();
            let mut last_ascii = false;
            for ch in s.chars().filter(|c| !c.is_whitespace()) {
                let ascii = ch.is_ascii_alphanumeric();
                if !spaced.is_empty() && !(ascii && last_ascii) {
                    spaced.push(' ');
                }
                spaced.push(ch);
                last_ascii = ascii;
            }
            out.push(spaced);
            out.push(s.chars().map(|c| if c.is_ascii_digit() { char::from_u32(c as u32 - 0x30 + 0xff10).unwrap() } else { c }).collect());
        }
        alogs_gamedata::gamewords::Script::Latin => {
            out.push(s.nfd().filter(|c| !unicode_normalization::char::is_combining_mark(*c)).collect::<String>().replace(['đ', 'Đ'], "d"));
        }
        _ => {}
    }
    out
}

fn heads(pairs: &[(&str, String)]) -> Heads {
    pairs.iter().map(|(k, v)| (k.to_string(), v.clone())).collect()
}

#[test]
fn every_language_has_the_screen_words() {
    for (code, w, c) in languages() {
        assert!(c.len() > 150, "{code}: only {} wordings", c.len());
        for en in ["Battle Data", "Rank Info", "Party", "Profile", "Total Damage Dealt", "Average DPS", "Battle time {0}", "Lv. {0}", "Victory Conditions"] {
            assert!(!wordings(&w, en).is_empty(), "{code}: no wording of {en:?}");
        }
    }
}

#[test]
fn screens_are_spotted_in_every_language() {
    let cases: [(&str, &[&str], &str); 13] = [
        ("h", &["Battle Data"], "Battle Data"),
        ("h", &["Rank Info"], "Egg Heist rank"),
        ("h", &["Profile"], "profile"),
        ("h", &["Party"], "party"),
        ("h", &["Holo-Battle Interlink"], "Holo-Battle"),
        ("h", &["Training Details"], "Training Details"),
        ("td", &["Start Training"], "Training Details"),
        ("lbl", &["Challenge Score", "Challenge Completion Time"], "result"),
        ("cs", &["Challenge Stats"], "challenge"),
        ("cc", &["Catch Countdown"], "Catch Countdown"),
        ("eh", &["Adventure Successful"], "Egg Heist"),
        ("eh", &["Adventure Failed"], "Egg Heist"),
        ("et", &["Tap anywhere to continue"], "Egg Heist"),
    ];
    let mut bad = vec![];
    for (code, w, c) in languages() {
        for (bx, phrases, want) in cases {
            // every wording of the phrase (several text ids can carry one English phrase, each translated alone)
            let lists: Vec<&[String]> = phrases.iter().map(|p| wordings(&w, p)).collect();
            if lists.iter().any(|l| l.is_empty()) {
                bad.push(format!("{code}: no wording of {phrases:?}"));
                continue;
            }
            for v in lists[0] {
                let text = std::iter::once(v.clone()).chain(lists[1..].iter().map(|l| l[0].clone())).collect::<Vec<_>>().join(" ");
                for read in ocr_like(code, &text) {
                    let english = c.apply(&read);
                    let got = screen_spotted(&heads(&[(bx, english.clone())]));
                    if got != Some(want) {
                        bad.push(format!("{code} {bx} {read:?} -> {english:?}: {got:?}, not {want}"));
                    }
                }
            }
        }
        // the Sim's Victory line, with its time
        for read in ocr_like(code, &first(&w, "Battle time {0}", "00:05:25")) {
            let english = c.apply(&read);
            if screen_spotted(&heads(&[("sv", english.clone())])) != Some("Holo-Battle Sim result") {
                bad.push(format!("{code} sv {read:?} -> {english:?}"));
            }
        }
    }
    assert!(bad.is_empty(), "{} misses:\n{}", bad.len(), bad.join("\n"));
}

#[test]
fn result_labels_and_battle_data_read_in_every_language() {
    let mut bad = vec![];
    for (code, w, c) in languages() {
        for stat in rp::RESULT_STATS {
            for v in wordings(&w, stat) {
                for read in ocr_like(code, v) {
                    let got = rp::result_stat(&c.apply(&read));
                    if got != stat {
                        bad.push(format!("{code} {stat}: {read:?} -> {got:?}"));
                    }
                }
            }
        }
        for read in ocr_like(code, &first(&w, rp::LAST_STRIKE, "")) {
            if !rp::no_value_stat(&c.apply(&read)) {
                bad.push(format!("{code} last strike: {read:?} -> {:?}", c.apply(&read)));
            }
        }
        // Battle Data: two cards, labels then values, as the English one reads (results_goldens.json)
        let labels = [first(&w, "Average DPS", ""), first(&w, "BREAK Value", ""), first(&w, "Damage Taken", ""), first(&w, "Heal Amount", "")];
        let grouped = |n: &str| match lang(code).unwrap().code {
            "de_DE" | "vi_VN" | "id_ID" | "pt_PT" => n.replace(',', "."),
            "fr_FR" | "ru_RU" | "es_ES" => n.replace(',', "\u{a0}"),
            _ => n.to_string(),
        };
        let text = format!(
            "{} / {} / {} / {} / {} / {} / {} / {} / {}",
            labels.join(" / "),
            grouped("1,359,195"),
            grouped("67,800"),
            "90",
            "1",
            labels.join(" / "),
            grouped("2,000"),
            "3",
            "4"
        );
        for read in ocr_like(code, &format!("{text} / 5")) {
            let cards = rp::parse_battle_data(Some(&c.apply(&read)));
            let dps: Vec<Option<i64>> = cards.iter().map(|x| x.get("avg_dps").as_i64()).collect();
            if cards.len() != 2 || dps[0] != Some(1_359_195) || cards[0].get("break").as_i64() != Some(67_800) || dps[1] != Some(2_000) {
                bad.push(format!("{code} Battle Data {read:?} -> {:?}: {cards:?}", c.apply(&read)));
            }
        }
    }
    assert!(bad.is_empty(), "{} misses:\n{}", bad.len(), bad.join("\n"));
}

#[test]
fn boss_titles_and_sim_lines_read_in_every_language() {
    let mut bad = vec![];
    for (code, w, c) in languages() {
        // the boss bar's title: its level as the language writes it, then the boss's name
        for lv in wordings(&w, "Lv. {0}") {
            let title = format!("{} {}", lv.replace("{0}", "60"), first(&w, "Young Omega Sherro", ""));
            for read in ocr_like(code, &title) {
                let (level, name) = alogs_reader::parse::parse_title(Some(&c.apply(&read)));
                if level != Some(60) || name != "Young Omega Sherro" {
                    bad.push(format!("{code} title {read:?} -> {:?}: {level:?} {name:?}", c.apply(&read)));
                }
            }
        }
        // the Sim's Victory line: time and stage
        let line = format!("{} {}", first(&w, "Battle time {0}", "00:08:22"), first(&w, "Earth Training - Hard", ""));
        for read in ocr_like(code, &line) {
            let sim = rp::parse_sim(Some(&c.apply(&read))).unwrap_or(alogs_pyval::Value::None);
            if sim.get("time_s").as_i64() != Some(502) || sim.get("trial").as_str() != Some("Earth Training") || sim.get("difficulty").as_str() != Some("Hard") {
                bad.push(format!("{code} sim {read:?} -> {:?}: {sim:?}", c.apply(&read)));
            }
        }
    }
    assert!(bad.is_empty(), "{} misses:\n{}", bad.len(), bad.join("\n"));
}

#[test]
fn egg_heist_words_read_in_every_language() {
    let mut bad = vec![];
    for (code, w, c) in languages() {
        for (rank, tier) in [("Rookie Egg Hunter", 1), ("Expert Egg Raider", 5), ("Egg Emperor", 7)] {
            for v in wordings(&w, rank) {
                let t = c.apply(v);
                if alogs_meter::eggheist::tier_of(Some(&t)) != Some(tier) {
                    bad.push(format!("{code} rank {v:?} -> {t:?}: {:?}", alogs_meter::eggheist::tier_of(Some(&t))));
                }
            }
        }
        for d in ["Chaos", "Nightmare", "Hard"] {
            let v = first(&w, d, "");
            let t = c.apply(&v);
            if !t.to_lowercase().contains(&d.to_lowercase()) {
                bad.push(format!("{code} difficulty {v:?} -> {t:?}"));
            }
        }
        // Sanctum Helper's HUD title: "Victory Conditions" counts, Egg Heist's "Escape Condition" doesn't
        for read in ocr_like(code, &first(&w, "Victory Conditions", "")) {
            if !c.apply(&read).to_lowercase().contains("victory") {
                bad.push(format!("{code} victory conditions {read:?} -> {:?}", c.apply(&read)));
            }
        }
        for read in ocr_like(code, &first(&w, "Escape Condition", "")) {
            if c.apply(&read).to_lowercase().contains("victory") {
                bad.push(format!("{code} escape condition {read:?} -> {:?}", c.apply(&read)));
            }
        }
        // the Sim's Victory prompt
        let p = c.apply(&first(&w, "Press anywhere to close", "")).to_lowercase();
        if alogs_meter::sim_tour::victory_mode(&p) != Some("mouse mode") {
            bad.push(format!("{code} prompt -> {p:?}"));
        }
    }
    assert!(bad.is_empty(), "{} misses:\n{}", bad.len(), bad.join("\n"));
}

#[test]
fn numbers_are_read_as_the_readers_take_them() {
    let c = |code: &str| Canon::new(code, &shipped_words(&table(), code).unwrap()).unwrap();
    assert_eq!(c("de_DE").apply("1.359.195"), "1359195");
    assert_eq!(c("fr_FR").apply("1\u{a0}359\u{a0}195"), "1359195");
    assert_eq!(c("fr_FR").apply("12 643/12 694"), "12643/12694"); // the HP number
    assert_eq!(c("ru_RU").apply("2 000 / 3"), "2000 / 3");
    assert_eq!(c("ja_JP").apply("１,３５９,１９５"), "1,359,195");
    // times and levels stay as they are
    assert_eq!(c("de_DE").apply("00:05:25"), "00:05:25");
}

#[test]
fn english_text_is_never_changed() {
    // a Canon is only ever made for another language; with the game in English the readers get the text as read
    assert!(Canon::new("en", &vec![("Party".into(), vec!["Party".into()])]).is_none());
    assert_eq!(alogs_gamedata::gamewords::to_english("Lv.60 Young Omega Sherro"), "Lv.60 Young Omega Sherro");
}

#[test]
fn a_misread_letter_is_forgiven_in_long_words() {
    // one letter of a long wording read wrong (the letter in its middle replaced): still the phrase
    let mut bad = vec![];
    for (code, w, c) in languages() {
        for en in ["Tap anywhere to continue", "Total Damage Dealt", "Most Support Provided", "Adventure Successful", "Challenge Completion Time"] {
            let v = first(&w, en, "");
            let cs: Vec<char> = v.chars().collect();
            let letters = cs.iter().filter(|c| c.is_alphanumeric()).count();
            let long = match lang(code).unwrap().script {
                alogs_gamedata::gamewords::Script::Cjk | alogs_gamedata::gamewords::Script::Hangul => letters >= 4,
                _ => letters >= 8,
            };
            if !long {
                continue;
            }
            let mid = cs.len() / 2;
            let i = (mid..cs.len()).chain(0..mid).find(|&i| cs[i].is_alphanumeric()).unwrap();
            let misread: String = cs.iter().enumerate().map(|(j, ch)| if j == i { 'x' } else { *ch }).collect();
            let got = c.apply(&misread);
            if !got.contains(en) {
                bad.push(format!("{code} {en}: {misread:?} -> {got:?}"));
            }
        }
    }
    assert!(bad.is_empty(), "{} misses:\n{}", bad.len(), bad.join("\n"));
}

#[test]
fn names_and_numbers_are_left_alone() {
    // what isn't one of the game's words stays as read (player names, UIDs, counters)
    let reads = ["xXShadowXx", "Kirito", "Marlène", "1P Mario", "UID 123456789", "x21 / x21 / x21", "60 60 60", "Lv.60", "3/4", "00:05:25", "CP 1990"];
    let mut bad = vec![];
    for (code, _, c) in languages() {
        for r in reads {
            let got = c.apply(r);
            if got != r {
                bad.push(format!("{code} {r:?} -> {got:?}"));
            }
        }
    }
    assert!(bad.is_empty(), "{} changed:\n{}", bad.len(), bad.join("\n"));
}

#[test]
fn putting_back_is_quick() {
    // a screen read is about 18 boxes; every box goes through the Canon, so it must stay well under a millisecond each
    let (code, w, c) = languages().into_iter().find(|l| l.0 == "ja_JP").unwrap();
    let text = format!("{} / {} / 1,359,195 / {}", first(&w, "Average DPS", ""), first(&w, "BREAK Value", ""), first(&w, "Young Omega Sherro", ""));
    let t = std::time::Instant::now();
    for _ in 0..200 {
        std::hint::black_box(c.apply(&text));
    }
    let each = t.elapsed().as_secs_f64() / 200.0;
    eprintln!("{code}: {:.3} ms a box", each * 1000.0);
    assert!(each < 0.02, "{code}: {each} s a box");
}

/// Every highlight's title in every language with letters misread, lost or doubled as OCR does: it's read as itself or
/// left as read, and "Most Hits Taken" and "Least Hits Taken" don't become each other.
#[test]
fn a_misread_highlight_isn_t_its_opposite() {
    let mut rng: u64 = 0x9e37_79b9_7f4a_7c15;
    let mut below = |n: usize| {
        rng ^= rng << 13;
        rng ^= rng >> 7;
        rng ^= rng << 17;
        (rng >> 33) as usize % n
    };
    let mut sets: Vec<(&str, Vec<(String, &str)>, Option<Canon>)> = vec![("en", rp::RESULT_STATS.iter().map(|s| (s.to_string(), *s)).collect(), None)];
    for (code, w, c) in languages() {
        sets.push((code, rp::RESULT_STATS.iter().flat_map(|s| wordings(&w, s).iter().map(|v| (v.clone(), *s))).collect(), Some(c)));
    }
    let hits = ["Most Hits Taken", "Least Hits Taken"];
    let mut bad = vec![];
    for (code, titles, canon) in &sets {
        let letters: Vec<char> = titles.iter().flat_map(|t| t.0.chars()).filter(|c| c.is_alphabetic()).collect();
        let (mut right, mut unread, mut wrong, mut opposite) = (0, 0, 0, 0);
        for _ in 0..300 {
            let (title, want) = &titles[below(titles.len())];
            let mut s: Vec<char> = title.chars().collect();
            for _ in 0..1 + below(1 + s.len() / 8) {
                let i = below(s.len());
                match below(4) {
                    0 if s.len() > 2 => drop(s.remove(i)),
                    1 => s.insert(i, letters[below(letters.len())]),
                    _ => s[i] = letters[below(letters.len())],
                }
            }
            let read: String = s.into_iter().collect();
            if titles.iter().any(|t| t.1 != *want && read.contains(&t.0)) {
                continue;   // another title whole, letter by letter: nothing could tell
            }
            let got = rp::result_stat(&canon.as_ref().map_or(read.clone(), |c| c.apply(&read)));
            if got == *want {
                right += 1;
            } else if !rp::RESULT_STATS.contains(&got.as_str()) {
                unread += 1;
            } else {
                wrong += 1;
                opposite += usize::from(hits.contains(&got.as_str()) && hits.contains(want));
            }
        }
        eprintln!("{code}: right {right}, left as read {unread}, wrong {wrong}, the opposite {opposite}");
        if wrong > 6 || opposite > 0 || right < 180 {
            bad.push(format!("{code}: right {right}, left as read {unread}, wrong {wrong}, the opposite {opposite}"));
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// One wrong letter leaves a title clear, even where "most" and "least" are two letters apart.
#[test]
fn one_wrong_letter_leaves_the_highlight_clear() {
    for (code, _, c) in languages() {
        let reads: &[&str] = match code {
            "pt_PT" => &["Malor número de golpes sofridos", "Major número de golpes sofridos"],
            "es_ES" => &["Mavor cantidad de golpes recibidos"],
            _ => continue,
        };
        for read in reads {
            assert_eq!(rp::result_stat(&c.apply(read)), "Most Hits Taken", "{code}: {read}");
        }
    }
}

/// The last letter misread is like any other one: the phrase isn't cut a letter short of its word's end.
#[test]
fn a_misread_last_letter_is_forgiven_too() {
    let mut bad = vec![];
    for (code, w, c) in languages() {
        for en in ["Tap anywhere to continue", "Total Damage Dealt", "Most Support Provided", "Adventure Successful", "Challenge Completion Time", "The team leader has ended the challenge."] {
            let mut cs: Vec<char> = first(&w, en, "").chars().collect();
            let last = cs.iter().rposition(|c| c.is_alphanumeric()).unwrap();
            let letters = cs.iter().filter(|c| c.is_alphanumeric()).count();
            let short = matches!(lang(code).unwrap().script, alogs_gamedata::gamewords::Script::Cjk | alogs_gamedata::gamewords::Script::Hangul) && letters < 4;
            if short {
                continue;
            }
            cs[last] = 'x';
            let misread: String = cs.into_iter().collect();
            for read in [misread.clone(), format!("{misread} 12"), format!("Kirito {misread} / 12")] {
                let got = c.apply(&read);
                if !got.contains(en) {
                    bad.push(format!("{code} {en}: {read:?} -> {got:?}"));
                }
            }
        }
    }
    assert!(bad.is_empty(), "{} misses:\n{}", bad.len(), bad.join("\n"));
}

/// A Sim stage, an Egg Heist mode or an Interlink place with one letter misread is itself or left as read, never
/// another one ("Earth Training - Hard" and "Water Training - Hard" are one letter apart in Chinese, Japanese and
/// Korean: a run went to another element's board).
#[test]
fn a_misread_stage_mode_or_place_is_no_other_one() {
    let family = |en: &str| alogs_gamedata::gamewords::FAMILIES.iter().position(|f| regex::Regex::new(f).unwrap().is_match(en)).map(|i| i + 1)
        .or_else(|| ["Left", "Center", "Right", "Holo-Battle Interlink - Left", "Holo-Battle Interlink - Center", "Holo-Battle Interlink - Right"].contains(&en).then_some(0));
    let mut bad = vec![];
    for (code, w, c) in languages() {
        // (these two are no stages of the Sim, only names built like one)
        let all: Vec<(&str, &str, usize)> = w.iter().filter(|(en, _)| !["Elite Training", "Flying Training"].contains(&en.as_str()))
            .filter_map(|(en, v)| family(en).map(|f| (en.as_str(), f, v))).flat_map(|(en, f, v)| v.iter().map(move |v| (en, v.as_str(), f))).collect();
        assert!(all.len() > 60, "{code}: {} wordings", all.len());
        let (mut right, mut unread, mut wrong) = (0, 0, 0);
        for (en, wording, f) in &all {
            let cs: Vec<char> = wording.chars().collect();
            for i in (0..cs.len()).filter(|&i| cs[i].is_alphanumeric()) {
                for by in ['x', '口'] {
                    let read: String = cs.iter().enumerate().map(|(j, ch)| if j == i { by } else { *ch }).collect();
                    let got = c.apply(&read);
                    // (one wording can stand for two stages, "Grass Training" and "Trial of Grass" in Chinese)
                    let same = |o: &str| o == *en || *f == 0 && en.ends_with(o) || all.iter().any(|a| a.0 == o && all.iter().any(|b| b.0 == *en && b.1 == a.1));
                    // what stands there whole now: the longest phrase of its family in the text
                    let told = all.iter().filter(|a| a.2 == *f && got.contains(a.0)).max_by_key(|a| a.0.len()).map(|a| a.0);
                    match told {
                        Some(o) if same(o) => right += 1,
                        // ("Training of Fire" of "Training of Fire - Hard": the difficulty is missing, so no stage is told)
                        Some(o) if all.iter().any(|a| same(a.0) && a.0.starts_with(o) || a.0 == o && wording.starts_with(a.1)) => unread += 1,
                        Some(o) => {
                            wrong += 1;
                            if wrong <= 3 {
                                bad.push(format!("{code} {en}: {read:?} -> {got:?} ({o})"));
                            }
                        }
                        None => unread += 1,
                    }
                }
            }
        }
        eprintln!("{code}: right {right}, left as read {unread}, wrong {wrong}");
        if right < unread {
            bad.push(format!("{code}: more left as read ({unread}) than read ({right})"));
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// A number shown three times over is that number, also where a language groups its thousands with a space.
#[test]
fn a_number_shown_several_times_is_one_number() {
    for (code, _, c) in languages() {
        for (read, want) in [("120 120 120", 120), ("120 120", 120), ("95 95 95", 95), ("120 128 120", 120), ("7 7 7", 7), ("1234 1234 1234", 1234), ("20 20 20", 20)] {
            assert_eq!(rp::first_num(Some(&c.apply(read))), Some(want), "{code}: {read}");
        }
    }
}
