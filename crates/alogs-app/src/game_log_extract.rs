//! For a "Send logs" report: the lines of the game's own log (Player.log, and Player-prev.log from the game's last
//! start) about areas and scenes loading, and nothing else of it. They tell what the game wrote while a player went
//! into a Sanctum (whether it named the scene, and in what words), which Sanctum Helper needs to learn from players'
//! PCs whose logs read differently (a Europe player's never named the Sanctum, 8 Dec 2026).
//!
//! Kept: area loads and their ends (`createVoxelScene`, `clearSpace`), connects to the game's servers (the host name
//! only: a web address loses its path and query, which hold signed download links), scene and level lines (`Level_`,
//! `scene=`, `Config=`, `XGIProbe`, `[ABDIAG]`), `fb_` and `GrabEggs` lines, and the "Couldn't create a Convex Mesh"
//! lines the game writes right after an area loads (props near the player). Call-stack lines are left out. The report's
//! scrubber then cleans these lines like every other file (user folder, PC name, tokens); the game UID stays, as in the
//! rest of the report. The newest lines up to `CAP` bytes are kept.

use std::collections::VecDeque;
use std::io::{BufRead, BufReader, Read, Seek, SeekFrom};
use std::path::Path;
use std::sync::LazyLock;

/// At most this much text of matching lines (the newest).
pub const CAP: usize = 2 << 20;
/// Of a long log, only its last part is read (it can be hundreds of MB).
const READ_LAST: u64 = 64 << 20;
const LONGEST_LINE: usize = 600;

const WANTED: [&str; 11] = [
    "createVoxelScene",
    "clearSpace",
    "connect to ",
    "Level_",
    "Config=",
    "XGIProbe",
    "ABDIAG",
    "fb_",
    "GrabEgg",
    "Couldn't create a Convex Mesh",
    "Random_Map",
];

// A web address after "connect to": its host is kept, its path and query (signed links) are not.
static URL: LazyLock<regex::Regex> = LazyLock::new(|| regex::Regex::new(r"(https?://[^/\s\]?]+)[^\s\]]*").unwrap());
// A call-stack line (`UnityEngine.Rendering.XGIProbeVolumeScene:Initialize()`): no news of its own.
static STACK: LazyLock<regex::Regex> = LazyLock::new(|| regex::Regex::new(r"^\s*[A-Za-z_][\w.`<>\[\],]*:[\w`<>.]+\s*\(").unwrap());
// The light-probe loader's scene id (a Unity asset id, the same on every PC): split in two so the report's mask for
// sign-in tokens (32 letters and digits in a row) leaves it readable.
static SCENE_ID: LazyLock<regex::Regex> = LazyLock::new(|| regex::Regex::new(r"(?i)(scene=')([0-9a-f]{16})([0-9a-f]{16,})'").unwrap());

/// The line as it goes into the report, or None when it isn't one of the wanted kinds.
pub fn keep(line: &str) -> Option<String> {
    if !WANTED.iter().any(|w| line.contains(w)) && !line.to_ascii_lowercase().contains("scene=") {
        return None;
    }
    if STACK.is_match(line) {
        return None;
    }
    let mut out = line.trim_end_matches(['\r', '\n']).to_string();
    if out.contains("connect to ") {
        out = URL.replace_all(&out, "$1/…").into_owned();
    }
    out = SCENE_ID.replace_all(&out, "$1$2.$3'").into_owned();
    if out.len() > LONGEST_LINE {
        let mut cut = LONGEST_LINE;
        while !out.is_char_boundary(cut) {
            cut -= 1;
        }
        out.truncate(cut);
        out.push('…');
    }
    Some(out)
}

/// The wanted lines of one log, oldest first, appended to `lines` (which keeps the newest `CAP` bytes).
fn read_one(path: &Path, lines: &mut VecDeque<String>, size: &mut usize) -> Option<(u64, usize)> {
    let mut f = std::fs::File::open(path).ok()?;
    let len = f.metadata().ok()?.len();
    let start = len.saturating_sub(READ_LAST);
    f.seek(SeekFrom::Start(start)).ok()?;
    let mut r = BufReader::new(f.take(len - start));
    let mut buf = Vec::new();
    let mut first = start > 0; // began mid-line: that part line is skipped
    let mut kept = 0;
    loop {
        buf.clear();
        match r.read_until(b'\n', &mut buf) {
            Ok(0) | Err(_) => break,
            Ok(_) => {}
        }
        if std::mem::take(&mut first) {
            continue;
        }
        let text = String::from_utf8_lossy(&buf);
        if let Some(l) = keep(&text) {
            *size += l.len() + 1;
            lines.push_back(l);
            kept += 1;
            while *size > CAP {
                let Some(old) = lines.pop_front() else { break };
                *size -= old.len() + 1;
            }
        }
    }
    Some((len - start, kept))
}

/// The extract from the game's logs in `dir` (Player-prev.log, then Player.log), or None when neither is there.
pub fn extract(dir: &Path) -> Option<String> {
    let mut lines = VecDeque::new();
    let mut size = 0usize;
    let mut heads = Vec::new();
    for name in ["Player-prev.log", "Player.log"] {
        let before = lines.len();
        if let Some((read, kept)) = read_one(&dir.join(name), &mut lines, &mut size) {
            heads.push(format!("{name}: {:.1} MB read, {kept} lines kept", read as f64 / 1048576.0));
            // a marker where this log's lines begin (if any of the older log's survived the cap)
            if before > 0 && kept > 0 {
                let at = lines.len() - kept.min(lines.len());
                lines.insert(at, format!("== {name}"));
                size += name.len() + 4;
            }
        }
    }
    if heads.is_empty() {
        return None;
    }
    let mut out = format!(
        "The game's log, area and scene lines only (newest {} MB at most)\n{}\n\n",
        CAP >> 20,
        heads.join("\n")
    );
    for l in lines {
        out.push_str(&l);
        out.push('\n');
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_area_lines_and_drops_the_rest() {
        let voxel = "[47.37][Log]|[2026-12-06.13:57:42][info]\t[PHONESTCORE_HOOK]\t[createVoxelScene new>>>id:awgGs5EXVIbBBL4A 0x1ed82846520\tref:1]";
        assert_eq!(keep(voxel).as_deref(), Some(voxel));
        assert!(keep("[1.0][Log]|[info] something about the UI").is_none());
        assert!(keep("UnityEngine.Rendering.XGIProbeVolumeScene:Initialize()").is_none());
        assert!(keep("FunPlus.WorldX.Utils.GameLog:SimpleLog(LogType, IntPtr, Int32)").is_none());
        assert!(keep("[ABDIAG] cached scene paths name='mres_level_runtime_exunity_0.uab' count=25").is_some());
        assert!(keep("Couldn't create a Convex Mesh from source mesh \"SM_Rock_Beachrock_001\" within the maximum").is_some());
    }

    #[test]
    fn web_addresses_keep_only_their_host() {
        let line = "[648.4][Log]|[info]\t[0x1ed82a25a80 connect to http://assets.example.com:443/us/prod/ClientInfo/123_client_info_bin?x-oss-credential=SECRET%2Fx&sig=abc]";
        let out = keep(line).unwrap();
        assert!(out.contains("connect to http://assets.example.com:443/…]"), "{out}");
        assert!(!out.contains("SECRET") && !out.contains("ClientInfo"), "{out}");
        let host = "[45.9][Log]|[info]\t[client 0x1ec84ae97c0 connect to worldx-eu-prod-dungeon-3000-gate.example.com 21000]";
        assert_eq!(keep(host).as_deref(), Some(host));
    }

    #[test]
    fn probe_scene_id_survives_the_token_mask() {
        let line = "[50.09][Error]|[XGIProbe.Load] failed. Scene='2c6bcdd2c419d764b9753316b2b86bab', Config='Level_BW_Ark_BakingConfig'";
        let out = keep(line).unwrap();
        assert!(out.contains("Scene='2c6bcdd2c419d764.b9753316b2b86bab'"), "{out}");
    }

    #[test]
    fn newest_lines_within_the_cap() {
        let dir = std::env::temp_dir().join(format!("alogs-gamelog-extract-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let mut big = String::new();
        let mut n = 0;
        while big.len() < 3 * CAP {
            big.push_str(&format!("[{n}][Log]|[info]\t[clearSpace is_destroy:true id:x{n} actor count:0]\n"));
            big.push_str("noise that is not kept\n");
            n += 1;
        }
        std::fs::write(dir.join("Player.log"), &big).unwrap();
        std::fs::write(dir.join("Player-prev.log"), "[1][Log]|[info]\t[createVoxelScene new>>>id:old]\n").unwrap();
        let out = extract(&dir).unwrap();
        std::fs::remove_dir_all(&dir).ok();
        assert!(out.len() <= CAP + 1000, "{}", out.len());
        assert!(out.contains(&format!("id:x{} ", n - 1)), "the newest line is kept");
        assert!(!out.contains("id:x0 "), "the oldest went");
        assert!(!out.contains("noise"));
        assert!(!out.contains("id:old"), "the older log's lines went first");
    }

    /// By hand, on this PC's own game logs: how big the extract is and which kinds of lines it holds (counts only).
    /// `ALOGS_PLAYER_LOG_DIR=<folder of Player.log> cargo test -p alogs-app game_log_extract -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn shape_of_a_real_extract() {
        let Some(dir) = std::env::var_os("ALOGS_PLAYER_LOG_DIR") else { return };
        let out = extract(std::path::Path::new(&dir)).expect("no Player.log there");
        println!("{} bytes, {} lines", out.len(), out.lines().count());
        for w in WANTED {
            println!("{w}: {}", out.lines().filter(|l| l.contains(w)).count());
        }
        assert!(out.len() <= CAP + 1000);
        assert!(!out.contains("x-oss-credential"), "signed links stay out");
    }
}
