//! The game's own pictures by their names, as large as the game has them: what its lists of badges, avatars or clothes are
//! compared with. They are taken from its bundles when they are needed and kept only as long.

use crate::bundles;
use crate::icons_extract::whole;
use alogs_pil::Image;
use alogs_unity::{CLASS_SPRITE, Env};
use std::collections::{BTreeSet, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

/// The pictures with these names (in small letters, without ".png"). One that isn't there is left out.
pub fn named(player_log: Option<&Path>, names: &HashSet<String>) -> Result<HashMap<String, Image>, String> {
    let out = Mutex::new(HashMap::new());
    each(player_log, names, |name, image| { lock(&out).insert(name.to_string(), image); })?;
    Ok(out.into_inner().unwrap_or_default())
}

fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// So many are taken out at the same time.
const AT_ONCE: usize = 4;

/// The same for very many of them: each is handed over once and not kept. (On several threads, in no order.)
pub fn each(player_log: Option<&Path>, names: &HashSet<String>, take: impl Fn(&str, Image) + Sync) -> Result<(), String> {
    let (_, game) = bundles::game(player_log).ok_or("the game wasn't found")?;
    let files = holding(&game, names).ok_or("the game's list of its files can't be read")?;
    let (next, had) = (AtomicUsize::new(0), Mutex::new(HashSet::new()));
    let work = || while let Some(file) = files.get(next.fetch_add(1, Ordering::Relaxed)) {
        let Ok(env) = Env::load(&[file]) else { continue };
        for o in env.objects().filter(|o| env.class_id(*o) == CLASS_SPRITE) {
            let name = env.peek_name(o).unwrap_or_default().to_lowercase();
            if !names.contains(&name) || lock(&had).contains(&name) {
                continue;
            }
            let Ok(sprite) = env.read(o) else { continue };
            if let Ok(image) = env.sprite_from(o, &sprite)
                && lock(&had).insert(name.clone())
            {
                take(&name, whole(&sprite, image));
            }
        }
    };
    std::thread::scope(|s| (0..AT_ONCE.min(files.len())).for_each(|_| { s.spawn(work); }));
    Ok(())
}

/// A picture's name out of the game's tables: "$UI_Icon_Personal_Badge_101003.png".
pub fn name_of(icon: &str) -> String {
    icon.trim_start_matches('$').trim_end_matches(".png").to_lowercase()
}

/// The bundles these pictures lie in, by the game's newest list of its files: it was installed with some, others came with an
/// update.
fn holding(game: &Path, names: &HashSet<String>) -> Option<Vec<PathBuf>> {
    let (shipped, cache) = (bundles::shipped_dir(game), bundles::cache_dir(game));
    bundles::manifests(game).iter().filter_map(|m| files_of(&std::fs::read(m).ok()?, names)).next().map(|found| {
        found.into_iter().filter_map(|(name, hash)| {
            let here = [cache.join("CacheBundleFiles").join(&hash[..2]).join(&hash).join("cdata.uab"), shipped.join(format!("{}_{hash}.uab", name.trim_end_matches(".uab"))), shipped.join(&name), shipped.join(format!("{hash}.uab"))];
            here.into_iter().find(|f| f.is_file())
        }).collect()
    })
}

/// Reads a list of files from its start to its end.
struct Bytes<'a>(&'a [u8]);

impl<'a> Bytes<'a> {
    fn take(&mut self, n: usize) -> Option<&'a [u8]> {
        let (a, b) = self.0.split_at_checked(n)?;
        self.0 = b;
        Some(a)
    }

    fn short(&mut self) -> Option<usize> {
        Some(u16::from_le_bytes(self.take(2)?.try_into().ok()?).into())
    }

    fn number(&mut self) -> Option<usize> {
        i32::from_le_bytes(self.take(4)?.try_into().ok()?).try_into().ok()
    }

    fn text(&mut self) -> Option<&'a str> {
        let n = self.short()?;
        std::str::from_utf8(self.take(n)?).ok()
    }
}

/// The names and hashes of the bundles that hold these pictures. The list: its sign and how it was made, each file of the game
/// with the number of its bundle, and then the bundles.
fn files_of(list: &[u8], names: &HashSet<String>) -> Option<BTreeSet<(String, String)>> {
    const SIGN: usize = 0x594F_4F;
    let mut b = Bytes(list);
    if b.number()? != SIGN {
        return None;
    }
    b.text()?;
    b.take(7)?;
    (b.text()?, b.text()?);
    let mut wanted = HashSet::new();
    for _ in 0..b.number()? {
        let (path, bundle) = (b.text()?, b.number()?);
        let tags = b.short()?;
        b.take(4 * tags + 4)?;
        let file = path.rsplit('/').next()?;
        if let Some((stem, _)) = file.rsplit_once('.').filter(|(_, kind)| kind.eq_ignore_ascii_case("png"))
            && names.contains(&stem.to_lowercase())
        {
            wanted.insert(bundle);
        }
    }
    let mut found = BTreeSet::new();
    for i in 0..b.number()? {
        let n = usize::from(*b.take(1)?.first()?);
        let name = std::str::from_utf8(b.take(n)?).ok()?;
        let hash: String = b.take(16)?.iter().map(|v| format!("{v:02x}")).collect();
        b.take(8)?;
        let tags = b.short()?;
        b.take(4 * tags)?;
        if wanted.contains(&i) {
            found.insert((name.to_string(), hash));
        }
    }
    Some(found)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_games_list_says_which_bundle_a_picture_lies_in() {
        let text = |t: &str| [&(t.len() as u16).to_le_bytes()[..], t.as_bytes()].concat();
        let mut list = 0x594F4Fi32.to_le_bytes().to_vec();
        list.extend(text("2.0"));
        list.extend([0; 7]);
        list.extend([text("DefaultPackage"), text("123")].concat());
        let files = [("Assets/Res/UI/UI_PetHead_10051.png", 1, 0u16), ("Assets/Res/UI/UI_PetHead_10051.prefab", 0, 2), ("Assets/Res/UI/Other.png", 2, 0)];
        list.extend((files.len() as i32).to_le_bytes());
        for (path, bundle, tags) in files {
            list.extend([text(path), (bundle as i32).to_le_bytes().to_vec(), tags.to_le_bytes().to_vec(), vec![0; 4 * tags as usize + 4]].concat());
        }
        list.extend(3i32.to_le_bytes());
        for (i, name) in ["a.uab", "heads.uab", "c.uab"].iter().enumerate() {
            list.extend([vec![name.len() as u8], name.as_bytes().to_vec(), vec![i as u8; 16], vec![0; 8], 0u16.to_le_bytes().to_vec()].concat());
        }
        let names = HashSet::from(["ui_pethead_10051".to_string(), "not_there".into()]);
        assert_eq!(files_of(&list, &names), Some(BTreeSet::from([("heads.uab".to_string(), "01".repeat(16))])));
        assert_eq!(files_of(&list[..list.len() - 9], &names), None, "cut short");
        assert_eq!(files_of(b"something else", &names), None);
    }
}
