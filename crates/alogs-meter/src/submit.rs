//! Sending the meter's records to the AniiLogs leaderboards, only when the player opts in. Port of the sender half of
//! aLogs B16 `bossbar/submit.py`: every record goes to logs/submit_queue/ first and a background thread sends it from
//! there, so nothing is lost while offline.
//!
//! Known difference: proof pictures are JPEG-encoded by `jpeg-encoder`, not libjpeg, so their bytes differ from the
//! Python meter's (the same pictures, sizes and qualities; the site decodes either).

use crate::run_link::RunLinks;
use crate::payloads::{safe, send_check, species_names, standing_key};
use alogs_pil::{Filter, Image, Mode};
use alogs_protocol::accounts::{self, Accounts, Standing};
use alogs_protocol::devflags::DevFlags;
use alogs_protocol::settings;
use alogs_pyval::{Dict, Value, dict};
use indexmap::IndexMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex};
use std::time::Duration;

pub const PROOF_SIZE: (usize, usize) = (1280, 720);
pub const FULL_WIDTH: usize = 1920;
pub const PARTY_MAX: usize = 1_500_000;
pub const SET_ASIDE_DAYS: f64 = 7.0;
pub const HOLD_MAX_S: f64 = 300.0;
pub const HOLD_LOOK_S: f64 = 2.0;
pub const FIGHT_STALE_S: f64 = 5.0;
/// One of your own lists (Battle Parties, Aniimo) the site doesn't take yet is offered again after this.
const LATER_S: f64 = 600.0;
/// How long closing waits for the list of sent runs (with the 40 s for a record, within the app's 45 s).
const LIST_S: Duration = Duration::from_secs(3);

fn now() -> f64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0.0, |d| d.as_secs_f64())
}

/// FNV-1a: a file name that stays the same for the same input, without saying what the input was.
fn fnv1a(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ u64::from(*b)).wrapping_mul(0x0100_0000_01b3))
}

/// The leaderboard account of one game account while it is signed in (an alb_ token).
#[derive(Clone, Debug, PartialEq)]
pub struct Account {
    pub api_url: String,
    pub token: String,
    pub screenshots: bool,
    pub link_character: bool,
    pub submit: bool,
    /// Copy a run's link to the clipboard once the site has it (run_link.rs).
    pub copy_link: bool,
}

/// The sign-in chosen for the game account `uid` (accounts.json), with the leaderboard settings; None when it has none.
/// Another game account's is never used for it.
fn account_from(cfg: &Value, accounts: &Accounts, uid: &str) -> Option<Account> {
    let c = cfg.get("leaderboard");
    let token = accounts.sign_in_of(uid)?.1.token.clone();
    let api = c.get("api_url").py_str();
    let api = if api.trim().is_empty() { settings::defaults().get("leaderboard").get("api_url").py_str() } else { api.trim().to_string() };
    let flag = |k: &str, d: bool| match c.as_dict().and_then(|x| x.get_str(k)) {
        Some(v) => v.truthy(),
        None => d,
    };
    Some(Account {
        api_url: api.trim_end_matches('/').to_string(),
        token,
        screenshots: flag("include_screenshots", true),
        link_character: flag("link_character", true),
        submit: c.get("submit").truthy(),
        copy_link: flag("copy_link", false),
    })
}

pub fn load_account(data: &Path, uid: &str) -> Option<Account> {
    account_from(&settings::load(data), &Accounts::load(data), uid)
}

pub fn load_config(data: &Path, uid: &str) -> Option<Account> {
    load_account(data, uid).filter(|a| a.submit)
}

fn a_uid(v: &Value) -> Option<String> {
    Some(v.py_str()).filter(|u| v.truthy() && !u.is_empty())
}

/// Whose record a queued item is: written on it, or (queued before aLogs wrote that) as its payload says. A sighting's
/// payload names another player, never the one who saw them.
pub fn item_uid(item: &Value) -> Option<String> {
    a_uid(item.get("uid")).or_else(|| a_uid(item.get("payload").get("gameUid")))
}

/// Records the site keeps one of for each player: two game accounts on one PC have the same run id for them, so their
/// queue files are told apart.
const ONE_EACH: [&str; 3] = ["eggheist_season", "interlink_week", "interlink_best"];

/// The queue file of a record.
pub fn queue_name(payload: &Value) -> String {
    let kind = payload.get("kind").py_str();
    let whose = match a_uid(payload.get("gameUid")) {
        Some(uid) if ONE_EACH.contains(&kind.as_str()) => format!("__{:016x}", fnv1a(uid.as_bytes())),
        _ => String::new(),
    };
    safe(&format!("{kind}__{}{whose}", payload.get("clientRunId").py_str())) + ".json"
}

/// Written whole, then renamed into place.
pub fn write_json(path: &Path, v: &Value, indent: Option<usize>) -> std::io::Result<()> {
    let text = match indent {
        Some(n) => v.json_dumps_indent(n),
        None => v.json_dumps(),
    };
    settings::write_whole(path, &text)
}

pub fn jpeg(im: &Image, quality: u8) -> Vec<u8> {
    let rgb = if im.mode == Mode::Rgb { im.clone() } else { im.convert(Mode::Rgb) };
    let mut out = Vec::new();
    let enc = jpeg_encoder::Encoder::new(&mut out, quality);
    let _ = enc.encode(&rgb.data, rgb.width as u16, rgb.height as u16, jpeg_encoder::ColorType::Rgb);
    out
}

fn open_rgb(path: &Path) -> Option<Image> {
    let im = Image::open_png(path).or_else(|| {
        let bytes = std::fs::read(path).ok()?;
        let mut d = jpeg_decoder::Decoder::new(std::io::Cursor::new(bytes));
        let px = d.decode().ok()?;
        let info = d.info()?;
        Some(Image::from_raw(Mode::Rgb, info.width as usize, info.height as usize, px))
    })?;
    Some(im.convert(Mode::Rgb))
}

/// `ImageOps.pad(im, size, LANCZOS, black)`: fitted inside `size`, centred on black.
pub fn pad(im: &Image, w: usize, h: usize) -> Image {
    let (ir, dr) = (im.width as f64 / im.height as f64, w as f64 / h as f64);
    if ir == dr {
        return im.resize(w, h, Some(Filter::Lanczos));
    }
    let mut out = Image::new(im.mode, w, h, &[0, 0, 0]);
    if ir > dr {
        let nh = (im.height as f64 / im.width as f64 * w as f64).round_ties_even() as usize;
        let img = if nh != h { im.resize(w, nh, Some(Filter::Lanczos)) } else { im.clone() };
        let y = ((h as f64 - nh as f64) * 0.5).round_ties_even() as i64;
        out.paste(&img, 0, y);
    } else {
        let nw = (im.width as f64 / im.height as f64 * h as f64).round_ties_even() as usize;
        let img = if nw != w { im.resize(nw, h, Some(Filter::Lanczos)) } else { im.clone() };
        let x = ((w as f64 - nw as f64) * 0.5).round_ties_even() as i64;
        out.paste(&img, x, 0);
    }
    out
}

fn evidence_bytes(path: &Path) -> Option<Vec<u8>> {
    let im = open_rgb(path)?;
    let im = if im.size() != PROOF_SIZE { pad(&im, PROOF_SIZE.0, PROOF_SIZE.1) } else { im };
    Some(jpeg(&im, 85))
}

fn crop_bytes(path: &Path, b: (f64, f64, f64, f64)) -> Option<Vec<u8>> {
    let im = open_rgb(path)?;
    let (w, h) = (im.width as f64, im.height as f64);
    let u = w.min(h * 16.0 / 9.0);
    let ux = (w - u) / 2.0;
    Some(jpeg(&im.crop_i((ux + u * b.0) as i64, (h * b.1) as i64, (ux + u * b.2) as i64, (h * b.3) as i64), 90))
}

fn full_bytes(path: &Path) -> Option<Vec<u8>> {
    let im = open_rgb(path)?;
    let im = if im.width > FULL_WIDTH {
        let nh = (im.height as f64 * FULL_WIDTH as f64 / im.width as f64).round_ties_even() as usize;
        im.resize(FULL_WIDTH, nh, Some(Filter::Lanczos))
    } else {
        im
    };
    Some(jpeg(&im, 88))
}

fn party_bytes(path: &Path) -> Option<Vec<u8>> {
    let im = open_rgb(path)?;
    let mut data = Vec::new();
    for (width, q) in [(2560usize, 85u8), (2560, 75), (1920, 80), (1600, 70)] {
        let small = if im.width > width {
            im.resize(width, (im.height as f64 * width as f64 / im.width as f64).round_ties_even() as usize, Some(Filter::Lanczos))
        } else {
            im.clone()
        };
        data = jpeg(&small, q);
        if data.len() <= PARTY_MAX {
            return Some(data);
        }
    }
    Some(data)
}

fn proof_boxes(kind: &str) -> IndexMap<&'static str, (f64, f64, f64, f64)> {
    let mut m = IndexMap::new();
    if kind == "interlink_run" {
        m.insert("evidence", (0.13, 0.06, 0.88, 0.67));
        // (the cards' top is at 0.304, 0.287 in the controller's layout; the "Last Strike" stamp on one stands up to 0.224, and
        // on the fourth to the right up to 0.891)
        m.insert("battle", (0.108, 0.22, 0.892, 0.755));
    }
    m
}

/// How a proof picture is made from its file (Proofs::prepare).
#[derive(Clone, Copy)]
pub enum Make {
    Evidence,
    Crop((f64, f64, f64, f64)),
    Full,
    Party,
}

impl Make {
    fn bytes(self, path: &Path) -> Option<Vec<u8>> {
        match self {
            Make::Evidence => evidence_bytes(path),
            Make::Crop(b) => crop_bytes(path, b),
            Make::Full => full_bytes(path),
            Make::Party => party_bytes(path),
        }
    }
}

/// Proof pictures' bytes kept in memory between tries of a record that didn't go through.
#[derive(Default)]
pub struct Proofs {
    kept: IndexMap<(String, PathBuf, u128, u64), Vec<u8>>,
    /// Encoded by prepare and not taken by get yet (counted as encoded, not as sent again).
    fresh: std::collections::HashSet<(String, PathBuf, u128, u64)>,
    size: usize,
    encoded: u64,
    reused: u64,
    ms: f64,
    told: f64,
}

impl Proofs {
    const MAX_N: usize = 48;
    const MAX_BYTES: usize = 24_000_000;

    fn key(how: &str, path: &Path) -> Option<(String, PathBuf, u128, u64)> {
        let m = std::fs::metadata(path).ok()?;
        let t = m.modified().ok()?.duration_since(std::time::UNIX_EPOCH).ok()?.as_nanos();
        Some((how.to_string(), std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf()), t, m.len()))
    }

    pub fn get(&mut self, how: &str, path: &Path, make: impl FnOnce() -> Option<Vec<u8>>) -> Option<Vec<u8>> {
        let Some(key) = Self::key(how, path) else { return make() };
        let data = match self.kept.shift_remove(&key) {
            Some(d) => {
                if !self.fresh.remove(&key) {
                    self.reused += 1;
                }
                d
            }
            None => {
                let t = std::time::Instant::now();
                let d = make()?;
                self.ms += t.elapsed().as_secs_f64() * 1000.0;
                self.encoded += 1;
                if Self::key(how, path).as_ref() != Some(&key) {
                    return Some(d);
                }
                self.size += d.len();
                d
            }
        };
        self.kept.insert(key, data.clone());
        while !self.kept.is_empty() && (self.kept.len() > Self::MAX_N || self.size > Self::MAX_BYTES) {
            let (_, v) = self.kept.shift_remove_index(0).unwrap();
            self.size -= v.len();
        }
        Some(data)
    }

    /// Encodes the pictures not kept yet side by side (up to 4 at once), so the get calls that follow find them. A
    /// Sim run's 17-21 Gizmo views took 3.3-4.0 s one after another on a 4K screen (25 Nov), with the player's inputs
    /// held until the run was sent.
    pub fn prepare(&mut self, jobs: Vec<(String, PathBuf, Make)>) {
        let todo: Vec<_> = jobs.into_iter().filter_map(|(how, path, make)| Self::key(&how, &path).filter(|k| !self.kept.contains_key(k)).map(|k| (k, path, make))).collect();
        if todo.len() < 2 {
            return;
        }
        let t = std::time::Instant::now();
        let threads = std::thread::available_parallelism().map_or(2, |n| n.get()).clamp(2, 4);
        let next = std::sync::atomic::AtomicUsize::new(0);
        let done: Mutex<Vec<(usize, Vec<u8>)>> = Mutex::new(Vec::new());
        std::thread::scope(|sc| {
            for _ in 0..threads.min(todo.len()) {
                sc.spawn(|| loop {
                    let i = next.fetch_add(1, Ordering::Relaxed);
                    let Some((_, path, make)) = todo.get(i) else { break };
                    if let Some(d) = make.bytes(path) {
                        done.lock().unwrap().push((i, d));
                    }
                });
            }
        });
        self.ms += t.elapsed().as_secs_f64() * 1000.0;
        for (i, d) in done.into_inner().unwrap() {
            let (key, path, _) = &todo[i];
            self.encoded += 1;
            if Self::key(&key.0, path).as_ref() == Some(key) {
                self.size += d.len();
                self.fresh.insert(key.clone());
                self.kept.insert(key.clone(), d);
            }
        }
        while !self.kept.is_empty() && (self.kept.len() > Self::MAX_N || self.size > Self::MAX_BYTES) {
            let (_, v) = self.kept.shift_remove_index(0).unwrap();
            self.size -= v.len();
        }
        let kept = &self.kept;
        self.fresh.retain(|k| kept.contains_key(k));
    }

    pub fn forget(&mut self, data_dir: &Path, item: &Value) {
        let mut rels: Vec<String> = ["evidence", "battle", "party"].iter().filter(|k| item.get(k).truthy()).map(|k| item.get(k).py_str()).collect();
        if let Some(g) = item.get("gizmos").as_list() {
            rels.extend(g.iter().map(Value::py_str));
        }
        rels.extend(fight_files(item));
        let paths: Vec<PathBuf> = rels.iter().map(|r| std::fs::canonicalize(data_dir.join(r)).unwrap_or_else(|_| data_dir.join(r))).collect();
        let drop: Vec<_> = self.kept.keys().filter(|k| paths.contains(&k.1)).cloned().collect();
        for k in drop {
            if let Some(v) = self.kept.shift_remove(&k) {
                self.size -= v.len();
            }
        }
    }

    pub fn tell(&mut self, now: f64) {
        if now - self.told < 60.0 || (self.encoded == 0 && self.reused == 0) {
            return;
        }
        log::info!(target: "meter", "proof-encode-once: {} proof pictures encoded ({:.0} ms), {} sent again as they were; {} kept ({} KB)",
            self.encoded, self.ms, self.reused, self.kept.len(), self.size / 1024);
        self.told = now;
        self.encoded = 0;
        self.reused = 0;
        self.ms = 0.0;
    }
}

/// The game server (region) you play on, from the game's own settings in the registry.
pub fn game_server() -> Option<String> {
    #[cfg(windows)]
    {
        use winreg::RegKey;
        use winreg::enums::HKEY_CURRENT_USER;
        let key = RegKey::predef(HKEY_CURRENT_USER).open_subkey(r"Software\Aniimo\Aniimo").ok()?;
        let mut values: IndexMap<String, String> = IndexMap::new();
        for (name, value) in key.enum_values().flatten() {
            let base = match name.rfind("_h") {
                Some(i) => name[..i].to_string(),
                None => name.clone(),
            };
            let text = match value.vtype {
                winreg::enums::RegType::REG_BINARY => {
                    let b: Vec<u8> = value.bytes.iter().copied().collect();
                    let end = b.iter().rposition(|&c| c != 0).map_or(0, |i| i + 1);
                    String::from_utf8_lossy(&b[..end]).into_owned()
                }
                winreg::enums::RegType::REG_DWORD => u32::from_le_bytes(value.bytes[..4].try_into().ok()?).to_string(),
                _ => value.to_string(),
            };
            values.insert(base, text);
        }
        let current = values.get("serverId").cloned();
        for (name, v) in &values {
            if let Some(acct) = name.strip_prefix("oversea_serverName_")
                && !v.is_empty()
                && current.as_ref().is_none_or(|c| values.get(&format!("oversea_serverId_{acct}")) == Some(c))
            {
                return Some(v.chars().take(40).collect());
            }
        }
        values.get("serverName").filter(|s| !s.is_empty()).map(|s| s.chars().take(40).collect())
    }
    #[cfg(not(windows))]
    {
        None
    }
}

fn boundary() -> String {
    uuid::Uuid::new_v4().simple().to_string()
}

/// multipart/form-data from text fields and (name, filename, type, bytes) files.
pub fn form(fields: &Dict, files: &[(&str, &str, &str, Vec<u8>)]) -> (Vec<u8>, String) {
    let b = boundary();
    let mut out = Vec::new();
    for (k, v) in fields.iter() {
        if v.is_none() {
            continue;
        }
        out.extend(format!("--{b}\r\nContent-Disposition: form-data; name=\"{}\"\r\n\r\n", k.py_str()).as_bytes());
        out.extend(v.py_str().as_bytes());
        out.extend(b"\r\n");
    }
    for (name, filename, ctype, data) in files {
        out.extend(format!("--{b}\r\nContent-Disposition: form-data; name=\"{name}\"; filename=\"{filename}\"\r\nContent-Type: {ctype}\r\n\r\n").as_bytes());
        out.extend(data);
        out.extend(b"\r\n");
    }
    out.extend(format!("--{b}--\r\n").as_bytes());
    (out, format!("multipart/form-data; boundary={b}"))
}

/// The record and its proof pictures, as one multipart body.
pub fn multipart(payload: &Value, files: &IndexMap<String, Vec<u8>>) -> (Vec<u8>, String) {
    let b = boundary();
    let mut out = Vec::new();
    out.extend(format!("--{b}\r\nContent-Disposition: form-data; name=\"submission\"\r\nContent-Type: application/json\r\n\r\n").as_bytes());
    out.extend(payload.json_dumps().as_bytes());
    out.extend(b"\r\n");
    for (field, data) in files {
        if data.is_empty() {
            continue;
        }
        // the fight's log (fight evidence: fightlog, or a Holo-Battle Sim run's fightlog1..) is the CSV
        // gzip-compressed; a run's clip is an MP4; every other
        // part is a JPEG
        let (filename, ctype) = if field == "clip" { ("clip.mp4".to_string(), "video/mp4") } else if field.starts_with("fightlog") { (format!("{field}.csv.gz"), "application/gzip") } else { (format!("{field}.jpg"), "image/jpeg") };
        out.extend(format!("--{b}\r\nContent-Disposition: form-data; name=\"{field}\"; filename=\"{filename}\"\r\nContent-Type: {ctype}\r\n\r\n").as_bytes());
        out.extend(data);
        out.extend(b"\r\n");
    }
    out.extend(format!("--{b}--\r\n").as_bytes());
    (out, format!("multipart/form-data; boundary={b}"))
}

/// The longest a clip's upload may take.
const CLIP_TIMEOUT_S: u64 = 180;

/// How a send went.
enum Sent {
    Ok(u16, Value),
    Http(u16, String),
    Io(String),
}

/// A queued record's fight evidence files (fight_shots.rs), relative to the data folder: its pictures ("fight":
/// [{n, file}]) and its compressed log ("fightlog"), or a Holo-Battle Sim run's logs ("fightlogs": [{n, file}]).
pub fn fight_files(item: &Value) -> Vec<String> {
    let files = |k: &str| -> Vec<String> {
        item.get(k).as_list().map(|l| l.iter().map(|e| e.get("file").py_str()).filter(|f| !f.is_empty() && f != "None").collect()).unwrap_or_default()
    };
    let mut out = files("fight");
    if item.get("fightlog").truthy() {
        out.push(item.get("fightlog").py_str());
    }
    out.extend(files("fightlogs"));
    out
}

/// The queue file of a Holo-Battle Sim run's fight evidence: apart from the run's own copy (which it must not
/// replace), and after it in the sender's order ('.' sorts before '_').
pub fn sim_fights_name(payload: &Value) -> String {
    safe(&format!("{}__{}__fights", payload.get("kind").py_str(), payload.get("clientRunId").py_str())) + ".json"
}

/// The background sender and the meter's calls into it.
pub struct Submitter {
    pub data: PathBuf,
    pub queue: PathBuf,
    pub client_version: String,
    /// The game account being played (`set_player`): `account` and `config` are its. What is sent goes by the game
    /// account each record is of (`account_of`), whoever plays when it goes.
    player: Mutex<Option<String>>,
    pub account: Mutex<Option<Account>>,
    pub config: Mutex<Option<Account>>,
    accounts: Mutex<Accounts>,
    stamps: Mutex<[Option<std::time::SystemTime>; 2]>,
    /// The settings as they were last read whole.
    whole: Mutex<Value>,
    /// The sign-in of the game account being played changed (signed in, out, or another one picked).
    account_changed: AtomicBool,
    /// Queue files whose game account has no sign-in here: they wait for one and hold nothing else up.
    held: Mutex<std::collections::HashSet<String>>,
    /// The game accounts whose own lists (Battle Parties, Aniimo) may go: `lists_go`.
    lists: Mutex<std::collections::HashSet<String>>,
    /// Your own lists the site doesn't take yet, and when each is offered again: they hold nothing else up either.
    later: Mutex<std::collections::HashMap<String, f64>>,
    linked: Mutex<Option<(String, String, bool)>>,
    pub dispute: Mutex<Option<Value>>,
    pub last_result: Mutex<Option<(f64, String)>>,
    /// (payload, reply) after a record reached the leaderboards (the meter's notice). With "Copy the link to my run" on,
    /// a run's clip comes too (reply "clip": true), and a reply says when the link was copied ("linkCopied": true).
    pub on_sent: Mutex<Option<Sender<(Value, Value)>>>,
    /// When the meter last said whether a fight is on (queue-wait-fight).
    pub fight_seen: Mutex<Option<(f64, bool)>>,
    proofs: Mutex<Proofs>,
    pub links: Mutex<RunLinks>,
    sent_runs: crate::sent_runs::SentRuns,
    wake_tx: Sender<()>,
    wake_rx: Mutex<Option<Receiver<()>>>,
    pub stop: AtomicBool,
    /// A round of sending is under way (finish waits for it).
    busy: AtomicBool,
    /// The last try to reach the leaderboards failed (the site down or unreachable: 5xx, 429, no connection); cleared
    /// by the next record that goes through. What waits stays queued and goes then.
    pub unreachable: AtomicBool,
    dev: Mutex<DevFlags>,
    /// aLogs runs in plug-in developer mode (`--dev-plugins`, ALOGS_DEV_PLUGINS): unsigned plug-ins may be running, so
    /// nothing is queued or sent to the leaderboards (owner, 10 Dec 2026). What was queued before waits for a normal start.
    pub dev_plugins: bool,
    /// The game is read for the player's own local record alone (Meter::keep_to_itself): nothing seen is queued or sent.
    silent: AtomicBool,
}

/// Whether aLogs started this meter in plug-in developer mode (`--dev-plugins`).
pub fn dev_plugins_from_env() -> bool {
    std::env::var("ALOGS_DEV_PLUGINS").is_ok_and(|v| v == "1")
}

fn read_json(path: &Path) -> Option<Value> {
    Value::json_loads(&std::fs::read_to_string(path).ok()?)
}

impl Submitter {
    pub fn new(data: PathBuf) -> Arc<Submitter> {
        let queue = data.join("logs").join("submit_queue");
        let _ = std::fs::create_dir_all(&queue);
        let (tx, rx) = std::sync::mpsc::channel();
        let s = Submitter {
            client_version: std::env::var("ALOGS_VERSION").ok().filter(|v| !v.is_empty()).unwrap_or_else(|| "meter-0.1".into()),
            player: Mutex::new(None),
            account: Mutex::new(None),
            config: Mutex::new(None),
            stamps: Mutex::new(Self::stamps_of(&data)),
            whole: Mutex::new(settings::load(&data)),
            accounts: Mutex::new(Accounts::load(&data)),
            account_changed: AtomicBool::new(false),
            held: Mutex::new(Default::default()),
            lists: Mutex::new(Default::default()),
            later: Mutex::new(Default::default()),
            linked: Mutex::new(None),
            dispute: Mutex::new(read_json(&data.join("character_dispute.json"))),
            last_result: Mutex::new(None),
            on_sent: Mutex::new(None),
            fight_seen: Mutex::new(None),
            proofs: Mutex::new(Proofs::default()),
            links: Mutex::new(RunLinks::new(&data)),
            sent_runs: crate::sent_runs::SentRuns::new(&data),
            wake_tx: tx,
            wake_rx: Mutex::new(Some(rx)),
            stop: AtomicBool::new(false),
            busy: AtomicBool::new(false),
            unreachable: AtomicBool::new(false),
            dev: Mutex::new(DevFlags::from_env()),
            dev_plugins: dev_plugins_from_env(),
            silent: AtomicBool::new(false),
            queue,
            data,
        };
        if s.dev_plugins {
            log::info!(target: "meter", "leaderboard submissions: held (aLogs runs in plug-in developer mode: no run is queued or sent)");
        }
        if settings::load(&s.data).get("leaderboard").get("submit").truthy() {
            let a = s.accounts.lock().unwrap();
            log::info!(target: "meter", "leaderboard submissions: on ({} sign-ins on this PC, for {} game accounts)", a.sign_ins.len(), a.characters.len());
        } else {
            log::info!(target: "meter", "leaderboard submissions: off (opt in from the app)");
        }
        s.retry_big_proofs();
        s.queue_past_breaks();
        Arc::new(s)
    }

    /// True when it changed.
    pub fn set_silent(&self, on: bool) -> bool {
        self.silent.swap(on, Ordering::SeqCst) != on
    }

    pub fn silent(&self) -> bool {
        self.silent.load(Ordering::SeqCst)
    }

    fn wake(&self) {
        let _ = self.wake_tx.send(());
    }

    /// Once per install (logs/past_breaks_sent marks it done): the break counts of the Interlink runs sent before aLogs
    /// sent them with the run, from the saved fight logs (logs/fights/*.json: the meter's total, and each boss's count
    /// when it kept one), queued for the site to add to those runs (submissions/breaks, 100 runs an item). The site
    /// only adds a count a run of this account doesn't have.
    fn queue_past_breaks(&self) {
        let done = self.data.join("logs").join("past_breaks_sent");
        if done.exists() {
            return;
        }
        let mut by_uid: IndexMap<Option<String>, Vec<Value>> = IndexMap::new();
        let mut files: Vec<PathBuf> = std::fs::read_dir(self.data.join("logs").join("fights"))
            .map(|rd| rd.flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "json")).collect())
            .unwrap_or_default();
        files.sort();
        for path in files {
            let Some(log) = read_json(&path) else { continue };
            if !log.get("sent").truthy() || !(log.get("cycle").truthy() || log.get("puppetId").truthy()) {
                continue;
            }
            let meter = log.get("meter");
            let csv = meter.get("csv").py_str();
            let Some(run_id) = csv.strip_suffix(".csv").filter(|s| !s.is_empty() && s.chars().all(|c| c.is_ascii_alphanumeric() || "_.:-".contains(c))) else { continue };
            let bosses: Vec<Value> = meter
                .get("bosses")
                .as_list()
                .cloned()
                .unwrap_or_default()
                .iter()
                .filter(|b| matches!(b.get("breaks"), Value::Int(_)))
                .map(|b| dict([("id", Value::Str(b.get("id").py_str())), ("breaks", b.get("breaks").clone())]))
                .collect();
            let total = meter.get("breaks").clone();
            if bosses.is_empty() && !matches!(total, Value::Int(_)) {
                continue;
            }
            let mut run = dict([("clientRunId", Value::Str(run_id.into()))]);
            if let Value::Dict(d) = &mut run {
                if matches!(total, Value::Int(_)) {
                    d.insert("breaks".into(), total);
                }
                if !bosses.is_empty() {
                    d.insert("bosses".into(), Value::List(bosses));
                }
            }
            by_uid.entry(a_uid(log.get("uid"))).or_default().push(run);
        }
        let runs: usize = by_uid.values().map(Vec::len).sum();
        let chunks = by_uid.iter().flat_map(|(uid, l)| l.chunks(100).map(move |c| (uid, c)));
        for (i, (uid, chunk)) in chunks.enumerate() {
            let item = dict([
                ("endpoint", Value::Str("submissions/breaks".into())),
                ("uid", uid.clone().map_or(Value::None, Value::Str)),
                ("payload", dict([("runs", Value::List(chunk.to_vec()))])),
                ("queued_at", Value::Float(now())),
            ]);
            let _ = write_json(&self.queue.join(format!("past_breaks__{i}.json")), &item, None);
        }
        let _ = std::fs::write(&done, b"");
        if runs > 0 {
            log::info!(target: "meter", "leaderboard: queued the break counts of {runs} past Interlink runs from their fight logs");
        }
    }

    /// Character links turned down for their proof's size (over the site's old 512 KB) go again, once.
    fn retry_big_proofs(&self) {
        let Ok(rd) = std::fs::read_dir(&self.queue) else { return };
        for e in rd.flatten() {
            let name = e.file_name().to_string_lossy().into_owned();
            if !(name.starts_with("character__") && name.ends_with(".json.rejected")) {
                continue;
            }
            let path = e.path();
            let item = read_json(&path);
            let proof = item.as_ref().filter(|i| i.get("proof").truthy()).map(|i| self.data.join(i.get("proof").py_str()));
            let size = proof.and_then(|p| std::fs::metadata(p).ok()).map_or(0, |m| m.len());
            let back = PathBuf::from(&path.to_string_lossy()[..path.to_string_lossy().len() - ".rejected".len()]);
            if !(512 * 1024 < size && size <= 1_900_000) || back.exists() {
                continue;
            }
            if std::fs::rename(&path, &back).is_ok() {
                log::info!(target: "meter", "leaderboard: {} sent again (its proof is {} KB, now allowed)", &name[..name.len() - 14], size / 1024);
            }
        }
    }

    fn stamps_of(data: &Path) -> [Option<std::time::SystemTime>; 2] {
        [settings::settings_file(data), accounts::file(data)].map(|p| std::fs::metadata(p).and_then(|m| m.modified()).ok())
    }

    /// The leaderboard settings and the sign-ins again when settings.json or accounts.json changed.
    pub fn refresh(&self) {
        let stamps = Self::stamps_of(&self.data);
        {
            let mut s = self.stamps.lock().unwrap();
            if stamps == *s {
                return;
            }
            *s = stamps;
        }
        match Accounts::read(&self.data) {
            Some(a) => *self.accounts.lock().unwrap() = a,
            None if !accounts::file(&self.data).exists() => *self.accounts.lock().unwrap() = Accounts::default(),
            // (caught unreadable: what was read before holds, and it is read again next time)
            None => self.stamps.lock().unwrap()[1] = None,
        }
        self.load_player();
    }

    /// `account` and `config` for the game account being played.
    fn load_player(&self) {
        let player = self.player.lock().unwrap().clone();
        let account = player.and_then(|uid| self.account_of(&uid));
        *self.config.lock().unwrap() = account.clone().filter(|a| a.submit);
        let mut old = self.account.lock().unwrap();
        if old.as_ref().map(|a| &a.token) != account.as_ref().map(|a| &a.token) {
            *self.linked.lock().unwrap() = None;
            self.account_changed.store(true, Ordering::SeqCst);
            self.wake();
        }
        *old = account;
    }

    /// The game account being played, from the game's log; None while it isn't known (then nothing new is sent).
    pub fn set_player(&self, uid: Option<&str>) {
        self.refresh();
        {
            let mut p = self.player.lock().unwrap();
            if p.as_deref() == uid {
                return;
            }
            *p = uid.map(String::from);
        }
        self.load_player();
    }

    /// The sign-in a game account's records go with: its own, or none.
    pub fn account_of(&self, uid: &str) -> Option<Account> {
        let settings = self.settings_now();
        account_from(&settings, &self.accounts.lock().unwrap(), uid)
    }

    /// The settings. Caught unreadable, what was read before holds (never the defaults: they say leaderboards off), and
    /// the next refresh reads them again.
    fn settings_now(&self) -> Value {
        if let Some(settings) = settings::load_whole(&self.data) {
            *self.whole.lock().unwrap() = settings.clone();
            return settings;
        }
        if !settings::settings_file(&self.data).exists() {
            return settings::defaults();
        }
        self.stamps.lock().unwrap()[0] = None;
        self.whole.lock().unwrap().clone()
    }

    /// Whether the sign-in of the game account being played changed since the last call.
    pub fn take_account_changed(&self) -> bool {
        self.account_changed.swap(false, Ordering::SeqCst)
    }

    /// How a game account stands, and whether anyone has signed in on this PC.
    pub fn standing(&self, uid: &str) -> (Standing, bool) {
        let a = self.accounts.lock().unwrap();
        (a.standing(uid), !a.sign_ins.is_empty())
    }

    /// Queue one record (the same kind + run id replaces an older queued copy); nothing while off. Gives the payload
    /// as queued (what the sender's on_sent hands back once this copy is sent).
    pub fn enqueue(&self, payload: &Value, evidence: Option<&str>, battle: Option<&str>, party: Option<&str>, gizmos: Option<&[String]>) -> Option<Value> {
        self.enqueue_with_fight(payload, evidence, battle, party, gizmos, &[], None)
    }

    /// enqueue, with an Interlink run's fight evidence: its pictures as (part number, file) and its compressed log.
    /// They go only with the result screen as "evidence" (the site takes them only so), and with no setting of their
    /// own: the meter attaches them only to an update of a run it can send its result screen with.
    #[allow(clippy::too_many_arguments)]
    pub fn enqueue_with_fight(&self, payload: &Value, evidence: Option<&str>, battle: Option<&str>, party: Option<&str>, gizmos: Option<&[String]>,
                              fight: &[(i64, String)], fightlog: Option<&str>) -> Option<Value> {
        self.enqueue_item(payload, evidence, battle, party, gizmos, fight, fightlog, &[], None)
    }

    /// A Holo-Battle Sim run's fight evidence, queued as an update of the run of its own (sim_fights_name), after its
    /// first copy: the result screen as "evidence" (the site takes the rest only so), its pictures as (part number,
    /// file) and its logs as (part number, file). Nothing while off, or without "Attach the screenshots as proof".
    pub fn enqueue_sim_fights(&self, payload: &Value, evidence: &str, fight: &[(i64, String)], fightlogs: &[(i64, String)]) -> Option<Value> {
        self.refresh();
        if !a_uid(payload.get("gameUid")).and_then(|u| self.account_of(&u)).is_some_and(|c| c.submit && c.screenshots) {
            return None;
        }
        self.enqueue_item(payload, Some(evidence), None, None, None, fight, None, fightlogs, Some(sim_fights_name(payload)))
    }

    /// One of a run's clips (clips.rs), in a request of its own after the run's first copy ('_' sorts after '.' in the
    /// sender's order), added to the stored run (submissions/clips): `n` of `of`, recorded at
    /// `at` (unix seconds), `t` seconds into its fight or match. `uid`: whose run it is.
    #[allow(clippy::too_many_arguments)]
    pub fn enqueue_clip(&self, uid: Option<&str>, kind: &str, run_id: &str, n: i64, of: i64, at: f64, t: f64, file: &str) {
        if self.dev_plugins || self.silent() {
            return;
        }
        let p = dict([("kind", Value::Str(kind.into())), ("clientRunId", Value::Str(run_id.into())), ("n", Value::Int(n)), ("of", Value::Int(of)),
                      ("at", Value::Float(at)), ("t", Value::Float(t))]);
        let item = dict([("endpoint", Value::Str("submissions/clips".into())), ("uid", uid.map_or(Value::None, |u| Value::Str(u.into()))), ("payload", p), ("clip", Value::Str(file.into())), ("queued_at", Value::Float(now()))]);
        let _ = write_json(&self.queue.join(safe(&format!("{kind}__{run_id}__clip{n}")) + ".json"), &item, Some(1));
        self.wake();
    }

    #[allow(clippy::too_many_arguments)]
    fn enqueue_item(&self, payload: &Value, evidence: Option<&str>, battle: Option<&str>, party: Option<&str>, gizmos: Option<&[String]>,
                    fight: &[(i64, String)], fightlog: Option<&str>, fightlogs: &[(i64, String)], name: Option<String>) -> Option<Value> {
        self.refresh();
        if self.dev_plugins || self.silent() {
            return None;
        }
        let Some(uid) = a_uid(payload.get("gameUid")) else {
            log::info!(target: "meter", "leaderboard: {} not queued: the game's log hasn't said which account is playing", payload.get("kind").py_str());
            return None;
        };
        let cfg = self.account_of(&uid).filter(|a| a.submit)?;
        let species = species_names(&self.data.join("icons").join("icons.json"));
        let mut p = send_check(payload, species.as_ref());
        if let Value::Dict(d) = &mut p {
            d.insert("clientVersion".into(), Value::Str(self.client_version.clone()));
            if d.get_str("server").is_none() {
                d.insert("server".into(), game_server().map_or(Value::None, Value::Str));
            }
        }
        let name = name.unwrap_or_else(|| queue_name(&p));
        let s = |o: Option<&str>| if cfg.screenshots { o.map_or(Value::None, |x| Value::Str(x.into())) } else { Value::None };
        let g = if cfg.screenshots {
            gizmos.filter(|g| !g.is_empty()).map_or(Value::None, |g| Value::List(g.iter().map(|x| Value::Str(x.clone())).collect()))
        } else {
            Value::None
        };
        let mut item = dict([
            ("endpoint", Value::Str("submissions".into())),
            ("uid", Value::Str(uid)),
            ("payload", p.clone()),
            ("evidence", s(evidence)),
            ("battle", s(battle)),
            ("party", s(party)),
            ("gizmos", g),
            ("queued_at", Value::Float(now())),
        ]);
        if let Value::Dict(d) = &mut item {
            if !fight.is_empty() {
                let l = fight.iter().map(|(n, f)| dict([("n", Value::Int(*n)), ("file", Value::Str(f.clone()))])).collect();
                d.insert("fight".into(), Value::List(l));
            }
            if let Some(g) = fightlog {
                d.insert("fightlog".into(), Value::Str(g.into()));
            }
            if !fightlogs.is_empty() {
                let l = fightlogs.iter().map(|(n, f)| dict([("n", Value::Int(*n)), ("file", Value::Str(f.clone()))])).collect();
                d.insert("fightlogs".into(), Value::List(l));
            }
        }
        let _ = write_json(&self.queue.join(&name), &item, Some(1));
        log::info!(target: "meter", "leaderboard: queued {} {}{}", p.get("kind").py_str(), p.get("clientRunId").py_str(),
            if fightlogs.is_empty() && !name.ends_with("__fights.json") { "" } else { " (its fights' evidence)" });
        self.wake();
        Some(p)
    }

    /// The copy of this record (same kind + run id) still in the queue: not sent yet, or being sent.
    pub fn queued_item(&self, payload: &Value) -> Option<Value> {
        read_json(&self.queue.join(queue_name(payload)))
    }

    /// Link your character (with the game menu as proof the site trusts it).
    /// The next link_character goes even if it matches the last one sent.
    pub fn forget_linked(&self) {
        *self.linked.lock().unwrap() = None;
    }

    pub fn link_character(&self, uid: &str, name: &str, proof: Option<&Path>) {
        if !self.silent() {
            self.link(uid, name, proof);
        }
    }

    /// The name saved for the account being played: nothing newly read, so it goes from a resting meter too.
    pub fn link_saved(&self, uid: &str, name: &str) {
        self.link(uid, name, None);
    }

    /// The name the player has just confirmed, with the proof from when it was read: goes in any case.
    pub fn link_confirmed(&self, uid: &str, name: &str, proof: Option<&Path>) {
        self.link(uid, name, proof);
    }

    fn link(&self, uid: &str, name: &str, proof: Option<&Path>) {
        self.refresh();
        if uid.is_empty() || !self.account_of(uid).is_some_and(|a| a.link_character) {
            return;
        }
        let mut linked = self.linked.lock().unwrap();
        let key = (uid.to_string(), name.to_string(), proof.is_some());
        if linked.as_ref() == Some(&key) {
            return;
        }
        if let Some(l) = linked.as_ref()
            && l.0 == uid
            && l.1 == name
            && l.2
            && proof.is_none()
        {
            return;
        }
        *linked = Some(key);
        let rel = proof.map(|p| p.strip_prefix(&self.data).map_or_else(|_| p.to_string_lossy().into_owned(), |r| r.to_string_lossy().into_owned()));
        let item = dict([
            ("endpoint", Value::Str("characters".into())),
            ("payload", dict([("gameUid", Value::Str(uid.into())), ("name", Value::Str(name.into()))])),
            ("proof", rel.map_or(Value::None, Value::Str)),
            ("queued_at", Value::Float(now())),
        ]);
        let _ = write_json(&self.queue.join(safe(&format!("character__{uid}")) + ".json"), &item, None);
        log::info!(target: "meter", "leaderboard: queued character link {name} (UID {uid}){}", if proof.is_some() { " with the game menu as proof" } else { "" });
        self.wake();
    }

    /// Your character's profile numbers (Collection Progress, or its level and EXP).
    pub fn character_stats(&self, uid: &str, stats: &Value) {
        self.refresh();
        if self.silent() || uid.is_empty() || !self.account_of(uid).is_some_and(|a| a.link_character) {
            return;
        }
        let has_level = stats.as_dict().is_some_and(|d| d.get_str("level").is_some());
        let name = if has_level { format!("level__{uid}") } else { format!("stats__{uid}") };
        let item = dict([
            ("endpoint", Value::Str("characters/stats".into())),
            ("payload", dict([("gameUid", Value::Str(uid.into())), ("stats", stats.clone())])),
            ("queued_at", Value::Float(now())),
        ]);
        let _ = write_json(&self.queue.join(safe(&name) + ".json"), &item, None);
        log::info!(target: "meter", "leaderboard: queued profile numbers for UID {uid}");
        self.wake();
    }

    /// Another player's name and UID as their Profile showed them (menu.rs profile_sighting), for the site to credit
    /// their seat in your runs (characters/sightings). Queued like a run, so it goes only while sending is on and
    /// you're signed in. Its file is named by a hash, never by the UID. `by`: your own UID, whose sighting it is.
    pub fn sighting(&self, by: &str, uid: &str, name: &str, seen_at: f64) {
        self.refresh();
        if self.dev_plugins || self.silent() || by.is_empty() || uid.is_empty() || name.is_empty() || !self.account_of(by).is_some_and(|a| a.link_character) {
            return;
        }
        let one = dict([("gameUid", Value::Str(uid.into())), ("name", Value::Str(name.into())), ("seenAt", Value::Int(seen_at as i64))]);
        let item = dict([
            ("endpoint", Value::Str("characters/sightings".into())),
            ("uid", Value::Str(by.into())),
            ("payload", dict([("sightings", Value::List(vec![one]))])),
            ("queued_at", Value::Float(now())),
        ]);
        let key = format!("{:016x}", fnv1a(format!("{by}\u{1f}{uid}\u{1f}{name}").as_bytes()));
        let _ = write_json(&self.queue.join(format!("sighting__{key}.json")), &item, None);
        log::info!(target: "meter", "leaderboard: queued a sighting from another player's Profile");
        self.wake();
    }

    /// Your own Holo-Battle Sim teams as species with their form, level by level (aniimo_ids.rs teams), for the site's Team
    /// Builder "Import from game" (characters/sim-teams; aLogs issue 427). Only those go, never the game's Aniimo ids.
    /// Queued like a sighting (sending on, signed in); a newer list replaces one still waiting.
    pub fn sim_teams(&self, uid: &str, teams: Value) {
        self.refresh();
        if self.dev_plugins || self.silent() || uid.is_empty() || !self.account_of(uid).is_some_and(|a| a.link_character) {
            return;
        }
        let item = dict([
            ("endpoint", Value::Str("characters/sim-teams".into())),
            ("payload", dict([("gameUid", Value::Str(uid.into())), ("teams", teams)])),
            ("queued_at", Value::Float(now())),
        ]);
        let key = format!("{:016x}", fnv1a(uid.as_bytes()));
        let _ = write_json(&self.queue.join(format!("simteams__{key}.json")), &item, None);
        log::info!(target: "meter", "leaderboard: queued your Holo-Battle Sim teams for the Team Builder");
        self.wake();
    }

    /// Do this character's teams go to the site (sending on, its account signed in and its character linked)?
    pub fn takes_teams(&self, uid: &str) -> bool {
        !self.dev_plugins && !self.silent() && !uid.is_empty() && self.account_of(uid).is_some_and(|a| a.submit && a.link_character)
    }

    /// Your own Battle Parties, each with its name and its four Aniimo as species with their form (battle_parties.rs), for
    /// the site's Team Builder import (characters/battle-parties; aLogs issue 546). As `sim_teams`: the same switch, the
    /// same account, a newer list replaces one still waiting. false: not taken.
    pub fn battle_parties(&self, uid: &str, parties: Value) -> bool {
        self.refresh();
        if !self.takes_teams(uid) {
            return false;
        }
        let item = dict([
            ("endpoint", Value::Str("characters/battle-parties".into())),
            ("payload", dict([("gameUid", Value::Str(uid.into())), ("parties", parties)])),
            ("queued_at", Value::Float(now())),
        ]);
        let key = format!("{:016x}", fnv1a(uid.as_bytes()));
        self.lists_go(uid);
        let kept = self.put_list(&format!("parties__{key}.json"), &item);
        log::info!(target: "meter", "leaderboard: queued your Battle Parties for the Team Builder");
        self.wake();
        kept
    }

    /// Your own Aniimo as read on the Aniimo page (aniimo_page.rs), for the same import (characters/aniimo): the whole list each
    /// time, like the Battle Parties. false: not taken.
    pub fn aniimo_builds(&self, uid: &str, aniimo: Value) -> bool {
        self.refresh();
        if !self.takes_teams(uid) {
            return false;
        }
        let item = dict([
            ("endpoint", Value::Str("characters/aniimo".into())),
            ("payload", dict([("gameUid", Value::Str(uid.into())), ("aniimo", aniimo)])),
            ("queued_at", Value::Float(now())),
        ]);
        let key = format!("{:016x}", fnv1a(uid.as_bytes()));
        self.lists_go(uid);
        let kept = self.put_list(&format!("aniimo__{key}.json"), &item);
        log::info!(target: "meter", "leaderboard: queued your Aniimo for the Team Builder");
        self.wake();
        kept
    }

    /// The newest list takes the place of the one before it, also of one the site turned down, and goes at once. As long as
    /// a file of it is here the page My Aniimo says that it isn't sent (my_aniimo.rs).
    /// Which of this game account's own lists never got to the site, [parties, Aniimo]: they still wait here, or it didn't take them.
    /// One that waits is taken out: going now, it would take the place of a newer one from another PC.
    pub fn lists_left(&self, uid: &str) -> [bool; 2] {
        let key = format!("{:016x}", fnv1a(uid.as_bytes()));
        ["parties__", "aniimo__"].map(|kind| {
            let path = self.queue.join(format!("{kind}{key}.json"));
            std::fs::remove_file(&path).is_ok() || path.with_extension("json.rejected").exists()
        })
    }

    /// From now on this game account's own lists may go: what the site has is put to them (from_site.rs).
    pub fn lists_go(&self, uid: &str) {
        if self.lists.lock().unwrap().insert(uid.to_string()) {
            self.wake();
        }
    }

    fn put_list(&self, file: &str, item: &Value) -> bool {
        let path = self.queue.join(file);
        let _ = std::fs::remove_file(path.with_extension("json.rejected"));
        self.later.lock().unwrap().remove(file);
        write_json(&path, item, None).is_ok()
    }

    /// Online / AFK / offline for your profile, sent straight away (not queued). (Also from a resting meter: it goes by
    /// the window that was known then, `window_for_presence`.)
    pub fn presence(self: &Arc<Self>, uid: &str, state: &str, wait: bool) {
        self.refresh();
        if self.dev_plugins {
            return;
        }
        let Some(acct) = self.account_of(uid).filter(|a| a.link_character) else { return };
        if uid.is_empty() {
            return;
        }
        let (uid, state, ver) = (uid.to_string(), state.to_string(), self.client_version.clone());
        let go = move || {
            let body = dict([("gameUid", Value::Str(uid)), ("state", Value::Str(state.clone()))]).json_dumps();
            let r = ureq::post(&format!("{}/leaderboard/characters/presence", acct.api_url))
                .set("authorization", &format!("Bearer {}", acct.token))
                .set("content-type", "application/json")
                .set("user-agent", &ver)
                .timeout(Duration::from_secs(10))
                .send_string(&body);
            if let Err(e) = r {
                log::debug!(target: "meter", "presence: {state} not sent: {e}");
            }
        };
        if wait {
            go();
        } else {
            std::thread::spawn(go);
        }
    }

    fn drop_proof(&self, item: &Value) {
        self.proofs.lock().unwrap().forget(&self.data, item);
        let keep = alogs_pyval::py_int(settings::load(&self.data).get("capture").get("keep_hours")).unwrap_or(0);
        if keep != 0 {
            return;
        }
        for k in ["evidence", "battle", "party", "clip"] {
            if item.get(k).truthy() {
                let _ = std::fs::remove_file(self.data.join(item.get(k).py_str()));
            }
        }
        for rel in item.get("gizmos").as_list().cloned().unwrap_or_default() {
            let _ = std::fs::remove_file(self.data.join(rel.py_str()));
        }
        for rel in fight_files(item) {
            let _ = std::fs::remove_file(self.data.join(rel));
        }
    }

    /// Records waiting to go (those of a game account without a sign-in here aren't on their way: not counted).
    pub fn pending(&self) -> usize {
        let _ = std::fs::create_dir_all(&self.queue);
        let (held, later) = (self.held.lock().unwrap(), self.later.lock().unwrap());
        std::fs::read_dir(&self.queue).map_or(0, |rd| {
            rd.flatten().filter(|e| { let n = e.file_name(); let n = n.to_string_lossy(); n.ends_with(".json") && !held.contains(&*n) && !later.contains_key(&*n) }).count()
        })
    }

    fn post(&self, acct: &Account, path: &str, body: Vec<u8>, ctype: &str) -> Sent {
        self.post_for(acct, path, body, ctype, 30)
    }

    fn post_for(&self, acct: &Account, path: &str, body: Vec<u8>, ctype: &str, seconds: u64) -> Sent {
        if self.dev_plugins {
            return Sent::Io("held: aLogs runs in plug-in developer mode".into());
        }
        let r = ureq::post(&format!("{}/leaderboard/{path}", acct.api_url))
            .set("authorization", &format!("Bearer {}", acct.token))
            .set("content-type", ctype)
            .set("user-agent", &self.client_version)
            .timeout(Duration::from_secs(seconds))
            .send_bytes(&body);
        match r {
            Ok(resp) => {
                let status = resp.status();
                let text = resp.into_string().unwrap_or_default();
                let v = if text.is_empty() { Value::Dict(Dict::new()) } else { Value::json_loads(&text).unwrap_or(Value::Dict(Dict::new())) };
                Sent::Ok(status, v)
            }
            Err(ureq::Error::Status(code, resp)) => Sent::Http(code, resp.into_string().unwrap_or_default().chars().take(300).collect()),
            Err(e) => Sent::Io(e.to_string()),
        }
    }

    /// `ask_link`: the answer is to have the run's link (run_link.rs).
    fn send(&self, acct: &Account, item: &Value, ask_link: bool) -> Sent {
        let query = if ask_link { "?link=1" } else { "" };
        let endpoint = item.get("endpoint").py_str();
        if (endpoint == "characters" || endpoint == "disputes") && item.get("proof").truthy() {
            let rel = item.get("proof").py_str();
            if let Ok(proof) = std::fs::read(self.data.join(&rel)) {
                let jpg = rel.to_lowercase().ends_with(".jpg");
                let fields = item.get("payload").as_dict().cloned().unwrap_or_default();
                let (body, ctype) = form(&fields, &[("proof", if jpg { "menu.jpg" } else { "menu.png" }, if jpg { "image/jpeg" } else { "image/png" }, proof)]);
                let path = if endpoint == "disputes" { "characters/disputes" } else { "characters" };
                return self.post(acct, path, body, &ctype);
            }
        }
        // a run's clip: a few megabytes, given the time a slow line needs
        if endpoint == "submissions/clips" {
            return match std::fs::read(self.data.join(item.get("clip").py_str())) {
                Ok(clip) => {
                    let (body, ctype) = multipart(item.get("payload"), &IndexMap::from([("clip".to_string(), clip)]));
                    self.post_for(acct, &format!("{endpoint}{query}"), body, &ctype, CLIP_TIMEOUT_S)
                }
                // (gone: nothing to send; the queue drops it)
                Err(_) => Sent::Http(400, "the clip's file is missing".into()),
            };
        }
        let mut payload = item.get("payload").clone();
        let kind = payload.get("kind").py_str();
        let boxes = proof_boxes(&kind);
        let mut files: IndexMap<String, Vec<u8>> = IndexMap::new();
        let mut proofs = self.proofs.lock().unwrap();
        if item.get("evidence").truthy() {
            let at = |k: &str| self.data.join(item.get(k).py_str());
            let mut jobs: Vec<(String, PathBuf, Make)> = vec![];
            for key in ["evidence", "battle"] {
                if item.get(key).truthy() {
                    jobs.push(match boxes.get(key) {
                        Some(b) => (format!("crop{b:?}"), at(key), Make::Crop(*b)),
                        None => ("evidence".into(), at(key), Make::Evidence),
                    });
                    jobs.push(("full".into(), at(key), Make::Full));
                }
            }
            if item.get("party").truthy() {
                jobs.push(("party".into(), at("party"), Make::Party));
            }
            for rel in item.get("gizmos").as_list().cloned().unwrap_or_default().iter().take(20) {
                jobs.push(("full".into(), self.data.join(rel.py_str()), Make::Full));
            }
            proofs.prepare(jobs);
        }
        for key in ["evidence", "battle"] {
            if !item.get(key).truthy() || (key == "battle" && !files.contains_key("evidence")) {
                continue;
            }
            let path = self.data.join(item.get(key).py_str());
            let main = match boxes.get(key) {
                Some(b) => proofs.get(&format!("crop{b:?}"), &path, || crop_bytes(&path, *b)),
                None => proofs.get("evidence", &path, || evidence_bytes(&path)),
            };
            let full = proofs.get("full", &path, || full_bytes(&path));
            if let (Some(m), Some(f)) = (main, full) {
                files.insert(key.into(), m);
                files.insert(format!("{key}_full"), f);
            }
        }
        if item.get("party").truthy() && files.contains_key("evidence") {
            let path = self.data.join(item.get("party").py_str());
            if let Some(b) = proofs.get("party", &path, || party_bytes(&path)) {
                files.insert("party".into(), b);
            }
        }
        if files.contains_key("evidence") {
            for (i, rel) in item.get("gizmos").as_list().cloned().unwrap_or_default().iter().take(20).enumerate() {
                let path = self.data.join(rel.py_str());
                if let Some(b) = proofs.get("full", &path, || full_bytes(&path)) {
                    files.insert(format!("gizmo{}", i + 1), b);
                }
            }
        }
        if files.contains_key("evidence") {
            // fight evidence (fight_shots.rs): its pictures are JPEGs already and its log is gzip, both sent as they are
            // (an Interlink fight's fight1..12 and fightlog; a Holo-Battle Sim run's fight1..40 and fightlog1..6)
            let most = if kind == "sim_run" { crate::fight_shots::SIM_MAX_SHOTS + crate::fight_shots::SIM_MAX_LEVEL_SHOTS } else { crate::fight_shots::PARTS } as i64;
            for e in item.get("fight").as_list().cloned().unwrap_or_default() {
                let n = e.get("n").as_i64().unwrap_or(0);
                let path = self.data.join(e.get("file").py_str());
                if (1..=most).contains(&n)
                    && let Some(b) = proofs.get("as is", &path, || std::fs::read(&path).ok())
                {
                    files.insert(format!("fight{n}"), b);
                }
            }
            if item.get("fightlog").truthy() {
                let path = self.data.join(item.get("fightlog").py_str());
                match proofs.get("as is", &path, || std::fs::read(&path).ok()) {
                    Some(b) => {
                        files.insert("fightlog".into(), b);
                    }
                    None => log::info!(target: "meter", "leaderboard: the fight's log is not sent: {} is missing", item.get("fightlog").py_str()),
                }
            }
            for e in item.get("fightlogs").as_list().cloned().unwrap_or_default() {
                let n = e.get("n").as_i64().unwrap_or(0);
                let path = self.data.join(e.get("file").py_str());
                if (1..=crate::fight_shots::SIM_MAX_LOGS as i64).contains(&n) {
                    match proofs.get("as is", &path, || std::fs::read(&path).ok()) {
                        Some(b) => {
                            files.insert(format!("fightlog{n}"), b);
                        }
                        None => log::info!(target: "meter", "leaderboard: a fight's log is not sent: {} is missing", e.get("file").py_str()),
                    }
                }
            }
        }
        drop(proofs);
        let (body, ctype) = if !files.is_empty() {
            if !boxes.is_empty()
                && let Value::Dict(d) = &mut payload
            {
                let mut extra = d.at("extra").as_dict().cloned().unwrap_or_default();
                let pb = Value::Dict(
                    boxes
                        .iter()
                        .filter(|(k, _)| files.contains_key(**k))
                        .map(|(k, b)| (Value::Str((*k).into()), Value::List(vec![Value::Float(b.0), Value::Float(b.1), Value::Float(b.2), Value::Float(b.3)])))
                        .collect(),
                );
                extra.insert("proofBoxes".into(), pb);
                d.insert("extra".into(), Value::Dict(extra));
            }
            multipart(&payload, &files)
        } else {
            (payload.json_dumps().into_bytes(), "application/json".to_string())
        };
        let ep = if ["characters", "characters/stats", "characters/sightings", "characters/sim-teams", "characters/battle-parties", "characters/aniimo", "disputes", "submissions/breaks"].contains(&endpoint.as_str()) { endpoint.as_str() } else { "submissions" };
        self.post(acct, &format!("{ep}{query}"), body, &ctype)
    }

    fn expire(&self) {
        let Ok(rd) = std::fs::read_dir(&self.queue) else { return };
        let now = std::time::SystemTime::now();
        for e in rd.flatten() {
            let name = e.file_name().to_string_lossy().into_owned();
            if !(name.ends_with(".rejected") || name.ends_with(".bad")) {
                continue;
            }
            if e.metadata().and_then(|m| m.modified()).is_ok_and(|t| now.duration_since(t).is_ok_and(|d| d.as_secs_f64() > SET_ASIDE_DAYS * 86400.0))
                && std::fs::remove_file(e.path()).is_ok()
            {
                log::info!(target: "meter", "leaderboard: removed {name} (set aside over {} days ago)", SET_ASIDE_DAYS as i64);
            }
        }
    }

    /// Whether the site counts this account's menu scores (GET /leaderboard/menu-scores); None when it couldn't be asked.
    fn menu_scores_count(&self, acct: &Account) -> Option<bool> {
        let url = format!("{}/leaderboard/menu-scores", acct.api_url);
        let r = ureq::get(&url).set("authorization", &format!("Bearer {}", acct.token)).set("user-agent", &self.client_version).timeout(Duration::from_secs(10)).call();
        match r {
            Ok(resp) => resp.into_string().ok().and_then(|t| Value::json_loads(&t)).map(|v| v.get("menuScores").truthy()),
            // a site without the question yet (404) counts nobody's
            Err(ureq::Error::Status(404, _)) => Some(false),
            Err(_) => None,
        }
    }

    /// The site's Interlink board already shows this player at this best or better (then it isn't sent).
    fn board_has(&self, acct: &Account, payload: &Value) -> bool {
        let (cycle, boss, uid) = (payload.get("cycle"), payload.get("boss").get("id"), payload.get("gameUid"));
        if !(cycle.truthy() && boss.truthy() && uid.truthy()) {
            return false;
        }
        let url = format!("{}/leaderboard/interlink?cycle={}&unlinked=1", acct.api_url, urlencode(&cycle.py_str()));
        let r = ureq::get(&url).set("authorization", &format!("Bearer {}", acct.token)).set("user-agent", &self.client_version).timeout(Duration::from_secs(10)).call();
        let board = match r.ok().and_then(|r| r.into_string().ok()).and_then(|t| Value::json_loads(&t)) {
            Some(b) => b,
            None => {
                log::info!(target: "meter", "leaderboard: board not read before a menu best; sending it");
                return false;
            }
        };
        let n = |v: &Value| v.as_i64().unwrap_or(0);
        let mine = (n(payload.get("stars")), n(payload.get("score")));
        for b in board.get("bosses").as_list().cloned().unwrap_or_default() {
            if b.get("id").py_str() != boss.py_str() {
                continue;
            }
            for e in b.get("entries").as_list().cloned().unwrap_or_default() {
                if e.get("uid").py_str() == uid.py_str() {
                    return (n(e.get("stars")), n(e.get("score"))) >= mine;
                }
            }
        }
        false
    }

    /// What a standing was last sent as is kept for each sign-in too: sent with another one, it goes again.
    fn standing_with(acct: &Account, payload: &Value) -> (String, Value) {
        let (key, value) = standing_key(payload);
        (format!("{key}|{:016x}", fnv1a(acct.token.as_bytes())), value)
    }

    fn standing_sent(&self, acct: &Account, payload: &Value) -> bool {
        let (key, value) = Self::standing_with(acct, payload);
        read_json(&self.data.join("logs").join("sent_standings.json")).is_some_and(|s| s.get(&key).py_eq(&value))
    }

    fn remember_standing(&self, acct: &Account, payload: &Value) {
        let (key, value) = Self::standing_with(acct, payload);
        let path = self.data.join("logs").join("sent_standings.json");
        let mut sent = match read_json(&path) {
            Some(Value::Dict(d)) => d,
            _ => Dict::new(),
        };
        sent.insert(Value::Str(key), value);
        let _ = std::fs::create_dir_all(path.parent().unwrap());
        let _ = std::fs::write(&path, Value::Dict(sent).json_dumps());
    }

    fn queued(&self) -> IndexMap<String, u128> {
        let mut out = IndexMap::new();
        if let Ok(rd) = std::fs::read_dir(&self.queue) {
            for e in rd.flatten() {
                let n = e.file_name().to_string_lossy().into_owned();
                if n.ends_with(".json")
                    && let Ok(t) = e.metadata().and_then(|m| m.modified())
                {
                    out.insert(n, t.duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_nanos()));
                }
            }
        }
        out
    }

    /// The sending thread: wakes on new records, else every minute (five while nothing waits).
    pub fn run(self: Arc<Self>) {
        let rx = self.wake_rx.lock().unwrap().take().expect("run once");
        let mut delay = 5.0;
        let mut held_since: Option<f64> = None;
        let mut tried: Option<IndexMap<String, u128>> = None;
        while !self.stop.load(Ordering::Relaxed) {
            let woke = match rx.recv_timeout(Duration::from_secs_f64(delay)) {
                Ok(()) => {
                    while rx.try_recv().is_ok() {}
                    true
                }
                Err(RecvTimeoutError::Timeout) => false,
                Err(RecvTimeoutError::Disconnected) => return,
            };
            if self.stop.load(Ordering::SeqCst) {
                break;
            }
            let _busy = Busy::on(&self.busy);
            // Dev switch queue-wait-fight: a retry waits while a fight is on (never a new record)
            let t = now();
            let wait_on = self.dev.lock().unwrap().on("queue-wait-fight");
            if !wait_on {
                held_since = None;
                tried = None;
            } else {
                let seen = *self.fight_seen.lock().unwrap();
                let fighting = seen.is_some_and(|s| s.1 && (0.0..FIGHT_STALE_S).contains(&(t - s.0)));
                let mut new = woke;
                if !woke && fighting && held_since.is_none_or(|h| (0.0..HOLD_MAX_S).contains(&(t - h))) {
                    let q = self.queued();
                    let tr = tried.clone().unwrap_or_default();
                    new = q.iter().any(|(n, at)| tr.get(n) != Some(at));
                    if !q.is_empty() && !new {
                        if held_since.is_none() {
                            held_since = Some(t);
                        }
                        delay = HOLD_LOOK_S;
                        continue;
                    }
                }
                if let Some(h) = held_since.take() {
                    let why = if new { "a new record came" } else if !fighting { "the fight was over" } else { "the longest it waits" };
                    log::info!(target: "meter", "queue-wait-fight: a retry waited {:.0} s for a fight ({why})", (t - h).max(0.0));
                }
            }
            self.refresh();
            self.expire();
            if self.dev_plugins {
                delay = 60.0;   // developer mode: the queue waits for a normal start
                continue;
            }
            let _ = std::fs::create_dir_all(&self.queue);
            let mut names: Vec<String> =
                std::fs::read_dir(&self.queue).map(|rd| rd.flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect()).unwrap_or_default();
            // an Egg Heist rank goes ahead of the rest: the player's controls wait for it, and the match update read
            // from the same screen carries pictures (seconds to upload). Your own lists go last: no run waits for them
            {
                let mut held = self.held.lock().unwrap();
                held.retain(|h| names.contains(h));
            }
            let turn = |n: &str| if n.starts_with("eggheist_season__") { 0 } else { 1 + i32::from(n.starts_with("parties__") || n.starts_with("aniimo__")) };
            names.sort_by(|a, b| (turn(a), a).cmp(&(turn(b), b)));
            for name in names {
                if !name.ends_with(".json") {
                    continue;
                }
                // the meter is closing (finish): the record being sent goes through, the rest wait in the queue
                if self.stop.load(Ordering::SeqCst) {
                    break;
                }
                if self.later.lock().unwrap().get(&name).is_some_and(|at| now() < *at) {
                    continue;
                }
                let path = self.queue.join(&name);
                let Ok(raw) = std::fs::read_to_string(&path) else { break };
                let item = match Value::json_loads(&raw) {
                    Some(v @ Value::Dict(_)) => v,
                    Some(_) => {
                        let _ = std::fs::rename(&path, path.with_extension("json.bad"));
                        continue;
                    }
                    None => {
                        log::warn!(target: "meter", "leaderboard: {name} is unreadable, set aside");
                        let _ = std::fs::rename(&path, path.with_extension("json.bad"));
                        continue;
                    }
                };
                // each record goes with the sign-in of the game account it is of, whoever plays now; without one it waits
                // here (nothing of it is ever sent with somebody else's)
                let ep = item.get("endpoint").py_str();
                let uid = item_uid(&item).or_else(|| self.accounts.lock().unwrap().only_character().map(String::from));
                let Some(uid) = uid else {
                    // queued by an older aLogs, which didn't say whose it was, on a PC several accounts play on
                    log::info!(target: "meter", "leaderboard: {name} dropped: it doesn't say which game account it is of");
                    let _ = std::fs::remove_file(&path);
                    self.drop_proof(&item);
                    continue;
                };
                let Some(acct) = self.account_of(&uid) else {
                    if self.held.lock().unwrap().insert(name.clone()) {
                        log::info!(target: "meter", "leaderboard: {name} waits: its game account isn't signed in on this PC");
                    }
                    continue;
                };
                self.held.lock().unwrap().remove(&name);
                if (name.starts_with("parties__") || name.starts_with("aniimo__")) && !self.lists.lock().unwrap().contains(&uid) {
                    continue;
                }
                let own = ["characters", "characters/stats", "disputes"].contains(&ep.as_str());
                if !acct.submit && !own {
                    continue;
                }
                let kind = item.get("payload").get("kind").py_str();
                if kind == "eggheist_season" && self.standing_sent(&acct, item.get("payload")) {
                    log::info!(target: "meter", "leaderboard: {name} not sent - the site already has this Egg Heist standing");
                    let _ = std::fs::remove_file(&path);
                    self.drop_proof(&item);
                    continue;
                }
                // a menu best goes only for an account whose menu scores the site counts (the owner picks them);
                // unknown (the site not reached): it waits for a later round
                if kind == "interlink_best" {
                    match self.menu_scores_count(&acct) {
                        Some(true) => {}
                        Some(false) => {
                            log::info!(target: "meter", "leaderboard: {name} not sent - menu scores don't count for this account");
                            let _ = std::fs::remove_file(&path);
                            self.drop_proof(&item);
                            continue;
                        }
                        None => continue,
                    }
                }
                if kind == "interlink_best" && self.board_has(&acct, item.get("payload")) {
                    log::info!(target: "meter", "leaderboard: {name} not sent - the board already has this score for this boss and week");
                    let _ = std::fs::remove_file(&path);
                    self.drop_proof(&item);
                    continue;
                }
                let clip = ep == "submissions/clips";
                let ask_link = acct.copy_link && (clip || ep == "submissions") && self.links.lock().unwrap().asks(item.get("payload"));
                match self.send(&acct, &item, ask_link) {
                    Sent::Ok(status, mut reply) => {
                        self.unreachable.store(false, Ordering::SeqCst);
                        let id = [reply.get("submissionId"), reply.get("gameUid"), reply.get("disputeId")].into_iter().find(|v| v.truthy()).map_or("None".into(), Value::py_str);
                        let other = self.player.lock().unwrap().as_deref().is_some_and(|p| p != uid);
                        log::info!(target: "meter", "leaderboard: sent {name} -> {status} {id}{}{}", if reply.get("updated").truthy() { " (updated)" } else { "" },
                            if other { " (of another game account than the one being played, with its own sign-in)" } else { "" });
                        if ep == "disputes" || (ep == "characters" && item.get("proof").truthy()) {
                            *self.dispute.lock().unwrap() = None;
                            let _ = std::fs::remove_file(self.data.join("character_dispute.json"));
                        }
                        // (shown on the app's Dashboard: in aLogs' language)
                        *self.last_result.lock().unwrap() = Some((now(), alogs_i18n::tf("meter.lb.last.sent", &[("name", &&name[..name.len() - 5])])));
                        if kind == "eggheist_season" {
                            self.remember_standing(&acct, item.get("payload"));
                        }
                        let answer = reply.clone();
                        // the run's link on the clipboard, here on the sender's thread: a busy clipboard never holds up
                        // the meter, and whatever comes of it the record is sent
                        if ask_link {
                            let p = item.get("payload");
                            let when = p.get(if clip { "at" } else { "playedAt" }).as_f64().or_else(|| item.get("queued_at").as_f64()).unwrap_or(0.0);
                            let copied = self.links.lock().unwrap().answered(p, when, reply.get("link"), alogs_i18n::language(), now());
                            if !reply.get("link").truthy() && crate::run_link::KINDS.contains(&kind.as_str()) {
                                log::info!(target: "meter", "leaderboard: no link to copy for {name}: {}", if reply.get("linkAfterClip").truthy() { "it comes with the run's first clip" } else { "the site gave none (the run isn't open to others)" });
                            }
                            if let Value::Dict(d) = &mut reply {
                                d.insert("linkCopied".into(), Value::Bool(copied));
                                if clip {
                                    d.insert("clip".into(), Value::Bool(true));
                                }
                            }
                        }
                        if (ep == "submissions" || (clip && ask_link))
                            && let Some(tx) = self.on_sent.lock().unwrap().as_ref()
                        {
                            let _ = tx.send((item.get("payload").clone(), reply));
                        }
                        if std::fs::read_to_string(&path).is_ok_and(|now_raw| now_raw == raw) {
                            let _ = std::fs::remove_file(&path);
                            self.drop_proof(&item);
                        } else {
                            self.wake();
                        }
                        // (written down by a thread of its own: the next record never waits for the disk)
                        if ep == "submissions" {
                            self.sent_runs.taken(item.get("payload"), &answer);
                        }
                    }
                    Sent::Http(code, msg) => {
                        if code == 409 && ep == "characters" && item.get("proof").truthy() && msg.replace(' ', "").contains("\"dispute\":true") {
                            let p = item.get("payload");
                            let d = dict([("gameUid", p.get("gameUid").clone()), ("name", p.get("name").clone()), ("proof", item.get("proof").clone())]);
                            let _ = std::fs::write(self.data.join("character_dispute.json"), d.json_dumps());
                            *self.dispute.lock().unwrap() = Some(d);
                        }
                        // past runs' break counts on a site that doesn't take them yet (404): kept for a later try,
                        // without holding up the rest of the queue
                        if ep == "submissions/breaks" && code == 404 {
                            log::info!(target: "meter", "leaderboard: {name} waits: the site doesn't take break counts yet");
                            continue;
                        }
                        // a clip the site doesn't take (an older site, a run it doesn't have): dropped quietly
                        if ep == "submissions/clips" && [400, 404, 409, 413, 422].contains(&code) {
                            log::warn!(target: "meter", "leaderboard: {name} not taken by the site ({code} {msg}), dropped");
                            let _ = std::fs::remove_file(&path);
                            self.drop_proof(&item);
                            continue;
                        }
                        // your own lists: set aside when one is turned down; by a site that doesn't take them yet, or can't now,
                        // offered again later
                        if ["characters/battle-parties", "characters/aniimo"].contains(&ep.as_str()) {
                            if [400, 409, 413, 422].contains(&code) {
                                log::warn!(target: "meter", "leaderboard: {name} not taken by the site ({code} {msg}), set aside");
                                let _ = std::fs::rename(&path, path.with_extension("json.rejected"));
                            } else if self.later.lock().unwrap().insert(name.clone(), now() + LATER_S).is_none() {
                                log::info!(target: "meter", "leaderboard: {name} waits: the site doesn't take it yet ({code})");
                            }
                            continue;
                        }
                        // an "I was in this run" note an older site doesn't know (or turns down), or break counts it
                        // turns down, or a sighting it doesn't take: dropped quietly
                        if (kind == "interlink_presence" || ep == "submissions/breaks" || ep == "characters/sightings" || ep == "characters/sim-teams") && [400, 404, 409, 413, 422].contains(&code) {
                            log::info!(target: "meter", "leaderboard: {name} not taken by the site ({code}), dropped");
                            let _ = std::fs::remove_file(&path);
                            continue;
                        }
                        if [400, 409, 413].contains(&code) {
                            log::warn!(target: "meter", "leaderboard: rejected {name}: {code} {msg}");
                            // (the Dashboard's line: the server's reason in aLogs' language, its English when it has no code)
                            let why = alogs_i18n::server_message(&msg).map_or_else(|| alogs_i18n::tf("meter.lb.why.status", &[("code", &code)]), |w| w.chars().take(160).collect());
                            *self.last_result.lock().unwrap() = Some((now(), alogs_i18n::tf("meter.lb.last.rejected", &[("why", &why)])));
                            let _ = std::fs::rename(&path, path.with_extension("json.rejected"));
                            self.drop_proof(&item);
                        } else {
                            if code >= 500 || code == 429 {
                                self.unreachable.store(true, Ordering::SeqCst);
                            }
                            log::warn!(target: "meter", "leaderboard: {name} not sent yet: {code} {msg}");
                            let line = if code == 429 {
                                alogs_i18n::t("meter.lb.last.daily_limit")
                            } else if let Some(why) = alogs_i18n::server_message(&msg) {
                                alogs_i18n::tf("meter.lb.last.waiting", &[("why", &why.chars().take(160).collect::<String>())])
                            } else {
                                alogs_i18n::tf("meter.lb.last.waiting", &[("why", &alogs_i18n::tf("meter.lb.why.status", &[("code", &code)]))])
                            };
                            *self.last_result.lock().unwrap() = Some((now(), line));
                            break;
                        }
                    }
                    Sent::Io(e) => {
                        self.unreachable.store(true, Ordering::SeqCst);
                        log::warn!(target: "meter", "leaderboard: {name} not sent yet: {e}");
                        break;
                    }
                }
            }
            self.proofs.lock().unwrap().tell(now());
            if wait_on {
                tried = Some(self.queued());
            }
            delay = if self.pending() > 0 { 60.0 } else { 300.0 };
        }
    }
}

/// Marks a round of sending as under way while it lives.
struct Busy<'a>(&'a AtomicBool);

impl<'a> Busy<'a> {
    fn on(flag: &'a AtomicBool) -> Busy<'a> {
        flag.store(true, Ordering::SeqCst);
        Busy(flag)
    }
}

impl Drop for Busy<'_> {
    fn drop(&mut self) {
        self.0.store(false, Ordering::SeqCst);
    }
}

impl Submitter {
    /// The meter is closing: no new record is started, and the one being sent (if any) is waited for, for at most
    /// `limit` (each request has its own time limit, 30 s). What hasn't gone stays in logs/submit_queue and goes the
    /// next time the meter runs. Then the list of sent runs gets up to LIST_S more. True when nothing was left half
    /// sent.
    pub fn finish(&self, limit: Duration) -> bool {
        self.stop.store(true, Ordering::SeqCst);
        let _ = self.wake_tx.send(());
        let until = std::time::Instant::now() + limit;
        while self.busy.load(Ordering::SeqCst) && std::time::Instant::now() < until {
            std::thread::sleep(Duration::from_millis(50));
        }
        let sent = !self.busy.load(Ordering::SeqCst);
        self.sent_runs.finish(LIST_S);
        sent
    }
}

fn urlencode(s: &str) -> String {
    s.bytes()
        .map(|b| if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") })
        .collect()
}

/// The meter closing (Submitter::finish): it waits for a record on its way, never longer than it was given, and what
/// waits in the queue stays there.
#[cfg(test)]
mod finish_tests {
    use super::*;

    fn fresh(name: &str) -> (PathBuf, Arc<Submitter>) {
        let dir = std::env::temp_dir().join(format!("alogs-finish-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let _ = std::fs::create_dir_all(&dir);
        let s = Submitter::new(dir.clone());
        (dir, s)
    }

    fn signed_in(dir: &Path) {
        std::fs::write(dir.join("settings.json"), r#"{"leaderboard": {"submit": true, "api_url": "https://example.invalid"}}"#).unwrap();
        Accounts::from_one_sign_in("alb_x", &["123456789".into()]).save(dir).unwrap();
    }

    /// `--dev-plugins`: no run (or clip) is queued, with sending on and signed in.
    #[test]
    fn developer_mode_queues_nothing() {
        let (dir, mut s) = fresh("devplugins");
        Arc::get_mut(&mut s).unwrap().dev_plugins = true;
        let acct = Account { api_url: "https://example.invalid".into(), token: "alb_x".into(), screenshots: true, link_character: true, submit: true, copy_link: false };
        signed_in(&dir);
        let run = dict([("kind", Value::Str("interlink_run".into())), ("gameUid", Value::Str("123456789".into())), ("clientRunId", Value::Str("r1".into()))]);
        assert!(s.enqueue(&run, None, None, None, None).is_none());
        s.enqueue_clip(Some("123456789"), "interlink_run", "r1", 1, 1, 0.0, 0.0, "clip.mp4");
        assert_eq!(std::fs::read_dir(&s.queue).unwrap().count(), 0, "nothing queued");
        assert!(matches!(s.post(&acct, "runs", Vec::new(), "application/json"), Sent::Io(why) if why.contains("developer mode")));
        let _ = std::fs::remove_dir_all(dir);
    }

    /// The Battle Parties: queued for their account while signed in, one file for each character, the newest list in it.
    #[test]
    fn battle_parties_are_queued_once_for_a_character() {
        let (dir, s) = fresh("battle-parties");
        let list = |n: &str| Value::List(vec![dict([("name", Value::Str(n.into())), ("aniimo", Value::List(vec![Value::None; 4]))])]);
        assert!(!s.battle_parties("123456789", list("One")), "not signed in: not taken");
        assert_eq!(std::fs::read_dir(&s.queue).unwrap().count(), 0);
        signed_in(&dir);
        assert!(s.battle_parties("123456789", list("One")) && s.battle_parties("123456789", list("Two")));
        let files: Vec<String> = std::fs::read_dir(&s.queue).unwrap().flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect();
        assert!(files.len() == 1 && files[0].starts_with("parties__") && !files[0].contains("123456789"), "{files:?}");
        let item = read_json(&s.queue.join(&files[0])).unwrap();
        assert_eq!((item.get("endpoint").py_str().as_str(), item_uid(&item).as_deref()), ("characters/battle-parties", Some("123456789")));
        assert_eq!(item.get("payload").get("parties").as_list().unwrap()[0].get("name").py_str(), "Two");
        let _ = std::fs::remove_dir_all(dir);
    }

    /// A sighting: queued for characters/sightings while signed in, its file named by a hash (never the UID or name).
    #[test]
    fn a_sighting_is_queued_under_a_hash() {
        let (dir, s) = fresh("sighting");
        s.sighting("123456789", "987654321098", "Wexley", 1_800_000_000.0);
        assert_eq!(std::fs::read_dir(&s.queue).unwrap().count(), 0, "not signed in: nothing");
        signed_in(&dir);
        s.sighting("123456789", "987654321098", "Wexley", 1_800_000_000.0);
        let files: Vec<String> = std::fs::read_dir(&s.queue).unwrap().flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect();
        assert_eq!(files.len(), 1);
        assert!(files[0].starts_with("sighting__") && !files[0].contains("987654321098") && !files[0].contains("Wexley"), "{files:?}");
        let item = read_json(&s.queue.join(&files[0])).unwrap();
        assert_eq!(item.get("endpoint").py_str(), "characters/sightings");
        assert_eq!(item_uid(&item).as_deref(), Some("123456789"), "it goes with the sign-in of the one who saw them");
        let one = item.get("payload").get("sightings").as_list().unwrap()[0].clone();
        assert_eq!((one.get("gameUid").py_str(), one.get("name").py_str(), one.get("seenAt").py_str()), ("987654321098".into(), "Wexley".into(), "1800000000".into()));
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn nothing_being_sent_is_done_at_once() {
        let (dir, s) = fresh("idle");
        let started = std::time::Instant::now();
        assert!(s.finish(Duration::from_secs(5)));
        assert!(started.elapsed() < Duration::from_secs(1));
        assert!(s.stop.load(Ordering::SeqCst), "no new round starts");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_send_under_way_is_waited_for_within_the_limit() {
        let (dir, s) = fresh("busy");
        s.busy.store(true, Ordering::SeqCst);
        let r = s.clone();
        let sender = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(300));
            r.busy.store(false, Ordering::SeqCst);
        });
        let started = std::time::Instant::now();
        assert!(s.finish(Duration::from_secs(5)), "waited for it");
        assert!(started.elapsed() >= Duration::from_millis(250));
        sender.join().unwrap();
        // one that never ends: given up at the limit
        s.busy.store(true, Ordering::SeqCst);
        let started = std::time::Instant::now();
        assert!(!s.finish(Duration::from_millis(200)));
        assert!(started.elapsed() < Duration::from_secs(2));
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_closing_sender_leaves_the_queue_alone() {
        let (dir, s) = fresh("queue");
        let item = s.queue.join("x__1.json");
        std::fs::write(&item, r#"{"endpoint": "runs", "payload": {}}"#).unwrap();
        s.finish(Duration::from_secs(1));
        let r = s.clone();
        std::thread::spawn(move || r.run()).join().unwrap();
        assert!(item.exists(), "still queued for the next start");
        let _ = std::fs::remove_dir_all(dir);
    }
}
