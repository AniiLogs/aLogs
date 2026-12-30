//! Pictures of bosses for lists of runs: the site's public files, the same ones its own pages show. Each is fetched
//! once, when it is first shown, and kept in aLogs' data folder from then on (`boss-pictures`); without one the list
//! shows a letter. No game art comes with aLogs. A request names a file and nothing else: no account, no character, no
//! run, and nobody else is asked.
//!
//! After a game update: a new Interlink boss gets its line in `BOSSES` (the site's profile-faces.js has its form, and
//! /api/aniimo/icons that form's file), a new Sim season its trainings in `TRAININGS` and its end in
//! `TRAININGS_UNTIL` (/api/sim-art/index/trial-art.json). Until then it is a letter, never a wrong picture.

use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::Duration;

const API: &str = "https://aniilogs.app/api";
/// The pictures are 50 to 140 KB.
const MOST: u64 = 1 << 20;

/// Interlink bosses (puppet id) and the file of the Aniimo each of them is. Two are Prismana forms, so a boss's name
/// alone doesn't say it.
const BOSSES: &[(&[&str], &str)] = &[
    (&["80000095"], "10163__UI_Icon_PlayerHead_10163__Sprite_-8821664556969391082"),
    (&["80000096"], "10285__UI_Icon_PlayerHead_10285__Sprite_8720802952331691122"),
    (&["80000097"], "10187__UI_Icon_PlayerHead_10187__Sprite_9034380388569150006"),
    (&["80000098"], "10053__UI_Icon_PlayerHead_10053__Sprite_566702980618900472"),
    (&["80000099"], "10212__UI_Icon_PlayerHead_10212__Sprite_4700195279104039036"),
    (&["80000101"], "10454__UI_Icon_PlayerHead_10454__Sprite_-6740535715635399073"),
    (&["80000102"], "10174__UI_Icon_PlayerHead_10174__Sprite_2535768818749406564"),
    (&["80000103"], "10143__UI_Icon_PlayerHead_10143__Sprite_-421956253778974388"),
    (&["80000104", "80000120"], "10222__UI_Icon_PlayerHead_10222__Sprite_4729120435725286988"),
    (&["80000105", "80000109"], "10194__UI_Icon_PlayerHead_10194__Sprite_-9052377668149470351"),
    (&["80000106", "80000124"], "10503__UI_Icon_PlayerHead_10503__Sprite_-6125707628831260615"),
    (&["80000108"], "10027__UI_Icon_PlayerHead_10027__Sprite_5566735297375523109"),
    (&["80000111"], "1028301__UI_Icon_PlayerHead_1028301__Sprite_-598612148806628097"),
    (&["80000112", "80000113", "80000122"], "UI_PetHead_10583__Sprite_-1279523304127843950"),
    (&["80000114"], "UI_PetHead_10693__Sprite_8015990420090483776"),
    (&["80000123"], "UI_PetHead_1069301__Sprite_6570524668060350339"),
    (&["80000115", "80000121"], "UI_PetHead_10403__Sprite_3990579764078339343"),
    (&["80000116"], "UI_PetHead_10594__Sprite_-4087021802769939511"),
    (&["80000117"], "UI_PetHead_1059403__Sprite_-8960918089418056724"),
    (&["80000125"], "UI_PetHead_10674__Sprite_-2372679888920395612"),
    (&["80000126"], "UI_PetHead_10683__Sprite_7619210782697867091"),
    (&["80000127", "80000128"], "UI_PetHead_10664__Sprite_1951422921005097831"),
];
/// Omega Infergon isn't an Aniimo of the Aniilog: it is the boss Fire Training ends with.
const OMEGAS: &[(&str, &str)] = &[("80000107", "boss-2"), ("80000110", "boss-2"), ("80000100", "boss-5"), ("80000119", "boss-5")];
/// A Sim training by its element: the poster of its last boss at Easy and Normal, and from Hard on.
const TRAININGS: &[(&str, &str, &str)] = &[
    ("Grass", "boss-6", "boss-5"), ("Water", "boss-3", "boss-4"), ("Fire", "boss-1", "boss-2"), ("Earth", "boss-8", "boss-7"),
    ("Lightning", "boss-10", "boss-9"), ("Dark", "boss-11", "boss-12"), ("Ice", "boss-14", "boss-13"),
];
/// The end of the last Sim season known here (2027-01-20 23:59:59 UTC): a later one may end with other bosses.
const TRAININGS_UNTIL: f64 = 1_800_489_599.0;

/// The picture of an Interlink boss, by its puppet id. A picture's name is what `kept` and `get` take.
pub fn of_boss(id: &str) -> Option<&'static str> {
    BOSSES.iter().find(|(ids, _)| ids.contains(&id)).map(|(_, file)| *file).or_else(|| OMEGAS.iter().find(|(i, _)| *i == id).map(|(_, p)| *p))
}

/// The picture of a Sim training ("Fire Training", "Training of Fire") played at `at` (unix seconds).
pub fn of_training(name: &str, difficulty: &str, at: f64) -> Option<&'static str> {
    let (_, easy, hard) = TRAININGS.iter().find(|(element, ..)| name.split(' ').any(|w| w == *element))?;
    match difficulty {
        _ if at > TRAININGS_UNTIL => None,
        "Easy" | "Normal" | "Common" => Some(easy),
        "Hard" | "Challenge" | "Trial" => Some(hard),
        _ => None,
    }
}

/// Where a picture is on the site and the name of its file here. None: not one of ours (the name comes from a page).
fn known(name: &str) -> Option<(String, String)> {
    if BOSSES.iter().any(|(_, file)| *file == name) {
        // (release 3535596 of the site's content, as for the formulas' pictures: it stays put)
        return Some((format!("{API}/content/releases/3535596/assets/icons/{name}.png"), format!("{name}.png")));
    }
    let poster = OMEGAS.iter().map(|(_, p)| p).chain(TRAININGS.iter().flat_map(|(_, easy, hard)| [easy, hard])).any(|p| *p == name);
    poster.then(|| (format!("{API}/sim-art/boss/{name}.webp"), format!("{name}.webp")))
}

pub fn folder(data: &Path) -> PathBuf {
    data.join("boss-pictures")
}

/// The picture, when it was fetched before.
pub fn kept(data: &Path, name: &str) -> Option<PathBuf> {
    let begins_right = |p: &PathBuf| {
        let mut b = vec![];
        std::fs::File::open(p).and_then(|f| f.take(32).read_to_end(&mut b)).is_ok() && is_picture(&b)
    };
    known(name).map(|(_, file)| folder(data).join(file)).filter(begins_right)
}

/// The picture, fetched now if it wasn't yet. Ok(None): the site has none. Err: it can't be reached or kept now.
pub fn get(data: &Path, name: &str) -> Result<Option<PathBuf>, String> {
    get_with(data, name, download)
}

fn get_with(data: &Path, name: &str, load: impl FnOnce(&str) -> Result<Option<Vec<u8>>, String>) -> Result<Option<PathBuf>, String> {
    static ONE: Mutex<()> = Mutex::new(());
    let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(p) = kept(data, name) {
        return Ok(Some(p));
    }
    let Some((address, file)) = known(name) else { return Ok(None) };
    let Some(bytes) = load(&address)?.filter(|b| is_picture(b)) else { return Ok(None) };
    let path = folder(data).join(file);
    std::fs::create_dir_all(folder(data)).map_err(|e| e.to_string())?;
    // (written whole and on the disk, then renamed: half a picture never stays)
    let tmp = path.with_extension("tmp");
    let whole = |mut f: std::fs::File| f.write_all(&bytes).and_then(|()| f.sync_all());
    std::fs::File::create(&tmp).and_then(whole).and_then(|()| std::fs::rename(&tmp, &path)).map_err(|e| e.to_string())?;
    Ok(Some(path))
}

fn download(address: &str) -> Result<Option<Vec<u8>>, String> {
    match ureq::get(address).set("user-agent", "aLogs").timeout(Duration::from_secs(15)).call() {
        Ok(answer) => {
            let mut bytes = vec![];
            answer.into_reader().take(MOST + 1).read_to_end(&mut bytes).map_err(|e| e.to_string())?;
            Ok((bytes.len() as u64 <= MOST).then_some(bytes))
        }
        Err(ureq::Error::Status(404, _)) => Ok(None),
        Err(e) => Err(e.to_string()),
    }
}

/// PNG or WebP, and not a sign-in page of some hotel's network.
fn is_picture(b: &[u8]) -> bool {
    b.starts_with(b"\x89PNG\r\n\x1a\n") || (b.len() > 16 && b.starts_with(b"RIFF") && &b[8..12] == b"WEBP")
}

#[cfg(test)]
mod tests {
    use super::*;

    const PNG: &[u8] = b"\x89PNG\r\n\x1a\n and the rest";

    #[test]
    fn a_boss_or_training_has_its_picture_or_none() {
        assert_eq!(of_boss("80000120"), of_boss("80000104"));
        assert_eq!(of_boss("80000107"), Some("boss-2"));
        assert_eq!(of_boss("1"), None);
        assert_eq!(of_training("Fire Training", "Trial", 1_798_000_000.0), Some("boss-2"));
        assert_eq!(of_training("Training of Water", "Normal", 1_790_000_000.0), Some("boss-3"));
        assert_eq!(of_training("Fire Training", "", 1_798_000_000.0), None);
        assert_eq!(of_training("Wind Training", "Hard", 1_798_000_000.0), None);
        assert_eq!(of_training("Fire Training", "Hard", 1_800_500_000.0), None, "a season nobody knew of when this was written");
        for name in BOSSES.iter().map(|(_, f)| *f).chain(TRAININGS.iter().flat_map(|(_, a, b)| [*a, *b])) {
            assert!(known(name).is_some());
        }
        assert_eq!(known("../settings"), None);
    }

    #[test]
    fn fetched_once_and_then_kept() {
        let data = std::env::temp_dir().join(format!("alogs-boss-pictures-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&data);
        assert_eq!(kept(&data, "boss-2"), None);
        assert!(get_with(&data, "boss-2", |_| Err("no internet".into())).is_err());
        assert_eq!(get_with(&data, "boss-2", |_| Ok(Some(b"<html>sign in</html>".to_vec()))), Ok(None));
        assert_eq!(kept(&data, "boss-2"), None, "nothing stays of what is no picture");
        let got = get_with(&data, "boss-2", |address| {
            assert_eq!(address, "https://aniilogs.app/api/sim-art/boss/boss-2.webp");
            Ok(Some(PNG.to_vec()))
        });
        assert_eq!(got, Ok(kept(&data, "boss-2")));
        assert!(got.unwrap().is_some());
        assert!(get_with(&data, "boss-2", |_| panic!("asked again")).unwrap().is_some());
        // a power cut left it empty, or full of zeros: fetched again
        for broken in [&b""[..], &[0; 64]] {
            std::fs::write(folder(&data).join("boss-2.webp"), broken).unwrap();
            assert_eq!(kept(&data, "boss-2"), None);
            assert!(get_with(&data, "boss-2", |_| Ok(Some(PNG.to_vec()))).unwrap().is_some());
        }
        assert_eq!(get_with(&data, "../x", |_| panic!("not one of ours")), Ok(None));
        let _ = std::fs::remove_dir_all(&data);
    }

    /// By hand, with internet: every picture named here is on the site.
    #[test]
    #[ignore]
    fn the_site_has_them_all() {
        for name in BOSSES.iter().map(|(_, f)| *f).chain(TRAININGS.iter().flat_map(|(_, a, b)| [*a, *b])) {
            assert!(is_picture(&download(&known(name).unwrap().0).unwrap().expect(name)), "{name}");
        }
    }
}
