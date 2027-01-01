//! The game's own pictures by their names, as large as the game has them: what its lists of badges, avatars or clothes are
//! compared with. They are taken from its bundles when they are needed and kept only as long.

use crate::bundles;
use crate::icons_extract::whole;
use alogs_pil::Image;
use alogs_unity::{CLASS_SPRITE, Env};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

/// The pictures with these names (in small letters, without ".png"), out of the bundles whose names begin so. One that isn't
/// there is left out. The game's updates lie beside what it was installed with: the newest counts.
pub fn named(player_log: Option<&Path>, bundles_from: &[&str], names: &HashSet<String>) -> Result<HashMap<String, Image>, String> {
    let (_, game) = bundles::game(player_log).ok_or("the game wasn't found")?;
    let ours = |name: &str| bundles_from.iter().any(|from| name.starts_with(from));
    let shipped = bundles::shipped(&game).into_iter().filter(|p| p.file_name().is_some_and(|n| ours(&n.to_string_lossy())));
    let newer = bundles::cached_by_name(&game).into_iter().filter(|(name, _)| ours(name)).map(|(_, path)| path);
    let files: Vec<PathBuf> = shipped.chain(newer).collect();
    let mut out: HashMap<String, (Image, Option<SystemTime>)> = HashMap::new();
    for file in &files {
        let Ok(env) = Env::load(&[file]) else { continue };
        let stamp = std::fs::metadata(file).and_then(|m| m.modified()).ok();
        for o in env.objects().filter(|o| env.class_id(*o) == CLASS_SPRITE) {
            let name = env.peek_name(o).unwrap_or_default().to_lowercase();
            if !names.contains(&name) || out.get(&name).is_some_and(|a| a.1 >= stamp) {
                continue;
            }
            let Ok(sprite) = env.read(o) else { continue };
            if let Ok(image) = env.sprite_from(o, &sprite) {
                out.insert(name, (whole(&sprite, image), stamp));
            }
        }
    }
    Ok(out.into_iter().map(|(name, a)| (name, a.0)).collect())
}

/// A picture's name out of the game's tables: "$UI_Icon_Personal_Badge_101003.png".
pub fn name_of(icon: &str) -> String {
    icon.trim_start_matches('$').trim_end_matches(".png").to_lowercase()
}
