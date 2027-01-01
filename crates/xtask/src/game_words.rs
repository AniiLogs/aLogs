//! `cargo xtask game-words`: the game's words in each of its 13 languages, read from the game's own text tables,
//! into crates/alogs-meter/res/game_words.json (shipped with the meter). The meter reads the same words from the
//! player's installed game at run time (alogs-gamedata's gamewords.rs); this table is its fallback when the install's
//! text can't be read. Run it after a game update that changes the game's wording.
//!
//!   cargo xtask game-words                   from the installed game (Steam's Aniimo, found as the meter finds it)
//!   cargo xtask game-words --xdf <file>      from a copy of LuaScripts.xdf
//!   cargo xtask game-words --dump <folder>   from a dump's text folder (<lang>.json: text id -> text)
//!   ... --check                              only say what would change, write nothing

use crate::Result;
use crate::paths::Paths;
use alogs_gamedata::gamewords::{self as gw, GameText, LANGS};
use std::path::{Path, PathBuf};

/// Where one language's text comes from (an install's LuaScripts.xdf, or a dump).
type TextSource = dyn Fn(&str) -> std::result::Result<GameText, String>;

fn arg(args: &[String], name: &str) -> Option<String> {
    args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).cloned()
}

/// The bosses' English names and titles from the shipped boss list (what the boss bar's title is matched to).
fn boss_names(paths: &Paths) -> Result<Vec<String>> {
    let csv_path = paths.root.join("crates").join("alogs-meter").join("res").join("boss_catalog.csv");
    let mut rd = csv::Reader::from_path(&csv_path).map_err(|e| format!("{}: {e}", csv_path.display()))?;
    let headers = rd.headers().map_err(|e| e.to_string())?.clone();
    let col = |n: &str| headers.iter().position(|h| h == n);
    let (Some(title), Some(name)) = (col("bossTitle_en"), col("name_en")) else { return Err("boss_catalog.csv has no bossTitle_en/name_en".into()) };
    let mut out = Vec::new();
    for r in rd.records().flatten() {
        for i in [title, name] {
            if let Some(v) = r.get(i).map(str::trim).filter(|v| !v.is_empty())
                && !out.iter().any(|o| o == v)
            {
                out.push(v.to_string());
            }
        }
    }
    Ok(out)
}

pub fn run(paths: &Paths, args: &[String]) -> Result<()> {
    let check = args.iter().any(|a| a == "--check");
    let source: Box<TextSource> = if let Some(dir) = arg(args, "--dump") {
        let dir = PathBuf::from(dir);
        Box::new(move |code: &str| GameText::from_dump(&dir.join(format!("{code}.json"))))
    } else {
        let xdf = match arg(args, "--xdf") {
            Some(x) => PathBuf::from(x),
            None => {
                let pm = alogs_gamedata::gamedata::find_game_data(None).ok_or("the game isn't installed where Steam keeps it: give --xdf <LuaScripts.xdf>")?;
                gw::xdf_of(&pm).ok_or("no LuaScripts.xdf next to the game's data")?
            }
        };
        println!("reading the game's text from {}", xdf.display());
        Box::new(move |code: &str| GameText::from_xdf(&xdf, code))
    };
    let phrases = gw::phrases_with(&boss_names(paths)?);
    let en = source("en")?;
    let build = build_of(paths);
    let mut langs = serde_json::Map::new();
    let english: std::collections::HashSet<String> = en.iter().map(|(_, t)| gw::unmarked(t).trim().to_string()).collect();
    let missing: Vec<&String> = phrases.iter().take(gw::PHRASES.len()).filter(|p| !english.contains(p.as_str())).collect();
    for l in LANGS.iter().filter(|l| l.code != "en") {
        let target = source(l.code)?;
        let words = gw::build_words(&en, &target, &phrases, gw::FAMILIES);
        let wordings: usize = words.iter().map(|w| w.1.len()).sum();
        println!("{:<6} {:>4} phrases, {:>5} wordings ({} text ids)", l.code, words.len(), wordings, target.len());
        langs.insert(l.code.to_string(), gw::words_json(&words));
    }
    if !missing.is_empty() {
        println!("not in the game's English text (left out): {}", missing.iter().map(|s| format!("{s:?}")).collect::<Vec<_>>().join(", "));
    }
    let out_path = paths.root.join("crates").join("alogs-meter").join("res").join("game_words.json");
    let table = serde_json::json!({"build": build, "langs": langs});
    // one language per line: readable diffs after a game update
    let mut text = format!("{{\"build\": {},\n\"langs\": {{\n", serde_json::to_string(&table["build"]).unwrap());
    let n = langs.len();
    for (i, (code, words)) in langs.iter().enumerate() {
        text.push_str(&format!("{}: {}{}\n", serde_json::to_string(code).unwrap(), serde_json::to_string(words).unwrap(), if i + 1 < n { "," } else { "" }));
    }
    text.push_str("}}\n");
    let old = std::fs::read_to_string(&out_path).unwrap_or_default();
    if old == text {
        println!("{} is up to date", out_path.display());
        return Ok(());
    }
    if check {
        println!("{} would change", out_path.display());
        return Ok(());
    }
    std::fs::write(&out_path, text).map_err(|e| format!("{}: {e}", out_path.display()))?;
    println!("wrote {}", out_path.display());
    Ok(())
}

/// The game build the words are from: the installed game's (its version file), when known.
fn build_of(_paths: &Paths) -> serde_json::Value {
    let pm = alogs_gamedata::gamedata::find_game_data(None);
    let ver = pm.as_deref().and_then(|p| p.ancestors().nth(4)).map(|d| d.join("LuaCacheVer.txt"));
    match ver.as_deref().map(Path::to_path_buf).and_then(|p| std::fs::read_to_string(p).ok()) {
        Some(v) => serde_json::Value::String(v.trim().to_string()),
        None => serde_json::Value::Null,
    }
}
