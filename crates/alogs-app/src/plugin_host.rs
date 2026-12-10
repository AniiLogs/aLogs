//! Plug-ins of their own (GitHub issue 340; owner's decisions of 10 Dec 2026): installed, checked, updated and run by
//! aLogs. Sanctum Helper is the first.
//!
//! - **Approved list only.** aLogs runs a downloaded plug-in only if the owner's signed list (alogs_plugins::approved,
//!   fetched from alogs_plugins::LIST_URL, kept in `plugins\approved.json`) names it, and only the download whose
//!   sha256 it names. Each installed copy keeps the signed list that approved it; before aLogs runs it, that list's
//!   signature, the download's checksum and every unpacked file (size and CRC-32 against the download) are checked
//!   again. A plug-in the newest list no longer names isn't run.
//! - **Where they live:** `%LOCALAPPDATA%\aLogs\plugins\<id>\`: `current.json` (the version aLogs runs), and per version
//!   `<version>\` (unpacked), `<version>.zip` (the download) and `<version>.approved.json(.sig)`. No admin rights.
//! - **The installer's copy** (Sanctum Helper's in resources\sanctumhelper) runs until a newer approved one is
//!   downloaded.
//! - **Updating** (`plugin_update`): download, check, unpack, stop the plug-in, swap `current.json`, start it again. An
//!   update that needs a newer aLogs waits in `pending.json` and is swapped in at the next start of an aLogs new enough.
//! - **Developer mode** (`--dev-plugins`, that launch only): also unsigned plug-ins from
//!   `%LOCALAPPDATA%\aLogs\plugins-dev\<id>\`, never downloaded or updated; the meter is told (ALOGS_DEV_PLUGINS) and
//!   sends nothing to the leaderboards. The window shows a banner naming them.
//! - **Running one:** Sanctum Helper as before (sanctum.rs, which asks here for its exe); any other with an `exe` is
//!   started with the game while its switch (`/plugins/<id>/enabled`) is on, as `<exe> <args> --parent <aLogs pid>
//!   --data <folder>`, and stopped the way Sanctum Helper is (a `quit` command file, then ended). Its page and its
//!   settings tab are its own .html files, shown in a sandboxed frame; they talk to aLogs only through messages
//!   (docs/plugin-makers.md).

use alogs_plugins::{approved, package, Approved, ApprovedList, Manifest};
use serde_json::{json, Map, Value};
use std::collections::{BTreeSet, HashMap};
use std::fs;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{LazyLock, Mutex, OnceLock};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tauri::{AppHandle, Emitter, Manager};

const NO_WINDOW: u32 = 0x0800_0000;
/// How often the approved list is fetched again while aLogs runs.
const CHECK_EVERY: Duration = Duration::from_secs(6 * 3600);
/// The least time between two starts of one plug-in's program (one that keeps ending isn't started in a loop).
const RESTART_GAP_MS: u64 = 10_000;

static DEV_MODE: AtomicBool = AtomicBool::new(false);
static PUBKEY: OnceLock<String> = OnceLock::new();
static RESOURCES: OnceLock<PathBuf> = OnceLock::new();
static ALOGS_VERSION: OnceLock<String> = OnceLock::new();
static APP: OnceLock<AppHandle> = OnceLock::new();

/// Where a plug-in aLogs runs came from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    /// The copy aLogs' installer carried.
    Bundled,
    /// Downloaded from the approved list (and checked).
    Approved,
    /// Unsigned, from plugins-dev (developer mode only).
    Dev,
}

impl Source {
    fn name(self) -> &'static str {
        match self {
            Source::Bundled => "bundled",
            Source::Approved => "approved",
            Source::Dev => "dev",
        }
    }
}

#[derive(Clone, Debug)]
pub struct Resolved {
    pub manifest: Manifest,
    pub dir: PathBuf,
    pub source: Source,
}

impl Resolved {
    pub fn version(&self) -> &str {
        self.manifest.version.as_deref().unwrap_or("")
    }
    pub fn exe(&self) -> Option<PathBuf> {
        self.manifest.exe.as_ref().map(|e| self.dir.join(e)).filter(|p| p.is_file())
    }
}

#[derive(Default)]
struct Host {
    /// The newest approved list aLogs has seen (verified), and the last error fetching one.
    list: Option<ApprovedList>,
    list_error: Option<String>,
    /// What runs, per plug-in id, and what was refused and why.
    resolved: Vec<Resolved>,
    refused: Vec<(String, String)>,
    /// A plug-in being updated (its id -> the step), and the last update's error.
    busy: HashMap<String, &'static str>,
    errors: HashMap<String, String>,
    /// An update downloaded that waits for a newer aLogs: id -> (version, lowest aLogs).
    pending: HashMap<String, (String, String)>,
    /// Plug-ins of their own that aren't Sanctum Helper: their running programs, and when each was last started.
    procs: HashMap<String, Child>,
    started: HashMap<String, u64>,
}

static HOST: LazyLock<Mutex<Host>> = LazyLock::new(|| Mutex::new(Host::default()));

fn now_ms() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0)
}

/// %LOCALAPPDATA%\aLogs
fn app_root() -> PathBuf {
    #[cfg(test)]
    if let Some(root) = tests::ROOT.get() {
        return root.clone();
    }
    crate::data_dir().parent().map(Path::to_path_buf).unwrap_or_else(crate::data_dir)
}

pub fn plugins_dir() -> PathBuf {
    app_root().join("plugins")
}

pub fn dev_dir() -> PathBuf {
    app_root().join("plugins-dev")
}

/// A plug-in's own data folder (its settings.json, hosted\status.json, hosted\cmd-*.json): Sanctum Helper keeps its own.
pub fn data_of(id: &str) -> PathBuf {
    if id == "sanctum" { crate::sanctum::sh_dir() } else { app_root().join("plugin-data").join(id) }
}

/// `--dev-plugins` on aLogs' command line (main): for this launch only.
pub fn set_dev_mode(on: bool) {
    DEV_MODE.store(on, Ordering::SeqCst);
}

pub fn dev_mode() -> bool {
    DEV_MODE.load(Ordering::SeqCst)
}

/// The key the approved list is signed with: the updater's (tauri.conf.json). A debug build takes ALOGS_PLUGINS_PUBKEY
/// instead when it is set, to test with a throwaway key; a release build never does.
fn pubkey() -> String {
    #[cfg(debug_assertions)]
    if let Some(key) = std::env::var("ALOGS_PLUGINS_PUBKEY").ok().filter(|k| !k.is_empty()) {
        return key;
    }
    PUBKEY.get().cloned().unwrap_or_default()
}

/// Where the approved list is fetched from: alogs_plugins::LIST_URL, or ALOGS_PLUGINS_LIST (a URL or a file; its
/// signature is checked all the same).
fn list_source() -> String {
    #[cfg(test)]
    if let Some(list) = tests::LIST.lock().unwrap().clone() {
        return list;
    }
    std::env::var("ALOGS_PLUGINS_LIST").ok().filter(|s| !s.is_empty()).unwrap_or_else(|| alogs_plugins::LIST_URL.to_string())
}

/// A URL (http/https/file) or a local path, read whole, refused past `limit` bytes.
fn fetch(source: &str, limit: u64) -> Result<Vec<u8>, String> {
    let local = source.strip_prefix("file:///").map(|p| p.replace('/', "\\")).or_else(|| (!source.contains("://")).then(|| source.to_string()));
    let mut bytes = Vec::new();
    if let Some(path) = local {
        let file = fs::File::open(&path).map_err(|e| format!("{path}: {e}"))?;
        std::io::Read::read_to_end(&mut std::io::Read::take(file, limit + 1), &mut bytes).map_err(|e| e.to_string())?;
    } else {
        let response = ureq::get(source).set("user-agent", &format!("aLogs/{}", ALOGS_VERSION.get().map_or("?", String::as_str)))
            .timeout(Duration::from_secs(120)).call().map_err(|e| e.to_string())?;
        std::io::Read::read_to_end(&mut std::io::Read::take(response.into_reader(), limit + 1), &mut bytes).map_err(|e| e.to_string())?;
    }
    if bytes.len() as u64 > limit {
        return Err(alogs_i18n::t("plugins.error.too_big"));
    }
    Ok(bytes)
}

fn sig_path(list: &Path) -> PathBuf {
    let mut name = list.as_os_str().to_os_string();
    name.push(".sig");
    PathBuf::from(name)
}

fn write_atomic(path: &Path, bytes: &[u8]) -> Result<(), String> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    let tmp = path.with_extension("tmp");
    fs::write(&tmp, bytes).map_err(|e| format!("{}: {e}", tmp.display()))?;
    fs::rename(&tmp, path).map_err(|e| format!("{}: {e}", path.display()))
}

/// A signed list on disk (approved.json and its .sig beside it), verified.
fn read_list(path: &Path) -> Result<ApprovedList, String> {
    let bytes = fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let sig = fs::read_to_string(sig_path(path)).map_err(|e| format!("{}: {e}", sig_path(path).display()))?;
    approved::verify(&bytes, &sig, &pubkey())
}

/// Fetches the approved list, checks it, and keeps it when it is at least as new as the one aLogs has.
fn check_list() -> Result<ApprovedList, String> {
    let source = list_source();
    let bytes = fetch(&source, 1 << 20)?;
    let sig = String::from_utf8(fetch(&format!("{source}.sig"), 1 << 14)?).map_err(|_| "the signature isn't text".to_string())?;
    let list = approved::verify(&bytes, &sig, &pubkey())?;
    let cached = plugins_dir().join("approved.json");
    if let Ok(old) = read_list(&cached) {
        if list.issued < old.issued {
            return Err(alogs_i18n::t("plugins.error.older_list"));
        }
    }
    write_atomic(&cached, &bytes)?;
    write_atomic(&sig_path(&cached), sig.as_bytes())?;
    Ok(list)
}

fn alogs_version() -> &'static str {
    ALOGS_VERSION.get().map_or("0.0.0", String::as_str)
}

/// The copy aLogs' installer carried, if any (only Sanctum Helper has one): resources\sanctumhelper with its plugin.json
/// (the description built in when an older layout has none).
fn bundled(id: &str) -> Option<Resolved> {
    if id != "sanctum" {
        return None;
    }
    let dir = RESOURCES.get()?.join("resources").join("sanctumhelper");
    if !dir.join("SanctumHelper.exe").exists() {
        return None;
    }
    let manifest = fs::read_to_string(dir.join("plugin.json")).ok().and_then(|t| Manifest::parse(&t).ok())?;
    Some(Resolved { manifest, dir, source: Source::Bundled })
}

/// The downloaded copy `current.json` names, checked against the signed list that approved it.
fn installed(id: &str) -> Result<Option<Resolved>, String> {
    let home = plugins_dir().join(id);
    let Ok(text) = fs::read_to_string(home.join("current.json")) else { return Ok(None) };
    let version = serde_json::from_str::<Value>(&text).ok().and_then(|v| v["version"].as_str().map(str::to_string))
        .filter(|v| semver::Version::parse(v).is_ok()).ok_or_else(|| "current.json doesn't read".to_string())?;
    let list = read_list(&home.join(format!("{version}.approved.json")))?;
    let entry = list.get(id).filter(|e| e.version == version).ok_or_else(|| alogs_i18n::t("plugins.error.not_listed"))?;
    let zip = home.join(format!("{version}.zip"));
    if package::sha256_file(&zip)? != entry.sha256 {
        return Err(alogs_i18n::t("plugins.error.checksum"));
    }
    let dir = home.join(&version);
    package::check_unpacked(&zip, &dir)?;
    let manifest = package::manifest_in(&zip)?;
    manifest.check_outside()?;
    if manifest.id != id || manifest.version.as_deref() != Some(version.as_str()) {
        return Err(alogs_i18n::t("plugins.error.not_listed"));
    }
    if !alogs_plugins::alogs_at_least(alogs_version(), manifest.min_alogs.as_deref().unwrap_or("")) {
        return Err(alogs_i18n::tf("plugins.error.needs_alogs", &[("version", &manifest.min_alogs.clone().unwrap_or_default())]));
    }
    Ok(Some(Resolved { manifest, dir, source: Source::Approved }))
}

/// An unsigned plug-in in plugins-dev (developer mode).
fn dev_copy(id: &str) -> Option<Result<Resolved, String>> {
    let dir = dev_dir().join(id);
    let text = fs::read_to_string(dir.join("plugin.json")).ok()?;
    Some(Manifest::parse(&text).and_then(|m| {
        m.check_outside()?;
        if m.id != id {
            return Err(format!("its plugin.json says {:?}, its folder {id:?}", m.id));
        }
        Ok(Resolved { manifest: m, dir, source: Source::Dev })
    }))
}

fn subdirs(dir: &Path) -> Vec<String> {
    fs::read_dir(dir).into_iter().flatten().flatten().filter(|e| e.path().is_dir()).map(|e| e.file_name().to_string_lossy().into_owned()).collect()
}

/// Works out which copy of each plug-in runs (and which are refused), from what is on disk.
pub fn resolve() {
    let newest = HOST.lock().unwrap().list.clone();
    let mut ids: BTreeSet<String> = subdirs(&plugins_dir()).into_iter().collect();
    ids.insert("sanctum".into());
    if dev_mode() {
        ids.extend(subdirs(&dev_dir()));
    }
    let (mut resolved, mut refused) = (Vec::new(), Vec::new());
    for id in ids {
        if dev_mode() {
            match dev_copy(&id) {
                Some(Ok(r)) => {
                    resolved.push(r);
                    continue;
                }
                Some(Err(why)) => refused.push((id.clone(), why)),
                None => {}
            }
        }
        let built_in = bundled(&id);
        let downloaded = match installed(&id) {
            // the newest list no longer names it: never run again (the installer's copy is aLogs' own)
            Ok(Some(r)) if newest.as_ref().is_some_and(|l| l.get(&id).is_none()) => {
                refused.push((id.clone(), alogs_i18n::t("plugins.error.withdrawn")));
                drop(r);
                None
            }
            Ok(r) => r,
            Err(why) => {
                crate::app_log(&format!("plug-ins: {id}'s download isn't run ({why})"));
                refused.push((id.clone(), why));
                None
            }
        };
        let pick = match (downloaded, built_in) {
            (Some(d), Some(b)) => Some(if alogs_plugins::newer(d.version(), b.version()) { d } else { b }),
            (d, b) => d.or(b),
        };
        if let Some(r) = pick {
            resolved.push(r);
        }
    }
    let said: Vec<String> = resolved.iter().map(|r| format!("{} {} ({})", r.manifest.id, r.version(), r.source.name())).collect();
    crate::app_log(&format!("plug-ins: {}{}", if said.is_empty() { "none of their own".into() } else { said.join(", ") },
        if dev_mode() { " [developer mode]" } else { "" }));
    let mut host = HOST.lock().unwrap();
    host.resolved = resolved;
    host.refused = refused;
}

/// The copy of a plug-in aLogs runs now, if any.
pub fn current(id: &str) -> Option<Resolved> {
    HOST.lock().unwrap().resolved.iter().find(|r| r.manifest.id == id).cloned()
}

/// Plug-ins of their own besides Sanctum Helper (whose aLogs side is built in): for the plug-in list, the button over
/// the game and the sidebar.
pub fn others() -> Vec<Resolved> {
    HOST.lock().unwrap().resolved.iter().filter(|r| r.manifest.id != "sanctum").cloned().collect()
}

/// Swaps in an update downloaded earlier that waited for a newer aLogs, now that this one is new enough.
fn promote_pending() {
    for id in subdirs(&plugins_dir()) {
        let home = plugins_dir().join(&id);
        let Ok(text) = fs::read_to_string(home.join("pending.json")) else { continue };
        let Some(version) = serde_json::from_str::<Value>(&text).ok().and_then(|v| v["version"].as_str().map(str::to_string)) else { continue };
        let min = package::manifest_in(&home.join(format!("{version}.zip"))).ok().and_then(|m| m.min_alogs).unwrap_or_default();
        if alogs_plugins::alogs_at_least(alogs_version(), &min) {
            let _ = write_atomic(&home.join("current.json"), json!({ "version": version }).to_string().as_bytes());
            let _ = fs::remove_file(home.join("pending.json"));
            crate::app_log(&format!("plug-ins: {id} {version} swapped in (it waited for aLogs {min})"));
        } else {
            HOST.lock().unwrap().pending.insert(id, (version, min));
        }
    }
}

/// At aLogs' start: the key, the folders the window may show, what runs; then the approved list is fetched now and every
/// few hours in the background.
pub fn start(app: &AppHandle) {
    let _ = APP.set(app.clone());
    if let Some(key) = app.config().plugins.0.get("updater").and_then(|u| u["pubkey"].as_str()) {
        let _ = PUBKEY.set(key.to_string());
    }
    if let Ok(res) = app.path().resource_dir() {
        let _ = RESOURCES.set(res);
    }
    let _ = ALOGS_VERSION.set(app.package_info().version.to_string());
    let _ = fs::create_dir_all(plugins_dir());
    // a plug-in's page and settings tab are its own files, shown from its folder
    let scope = app.asset_protocol_scope();
    let _ = scope.allow_directory(plugins_dir(), true);
    if dev_mode() {
        let _ = fs::create_dir_all(dev_dir());
        let _ = scope.allow_directory(dev_dir(), true);
        crate::app_log(&format!("plug-ins: developer mode is on (--dev-plugins): unsigned plug-ins from {} load, and nothing is sent to the leaderboards", dev_dir().display()));
    }
    HOST.lock().unwrap().list = read_list(&plugins_dir().join("approved.json")).ok();
    promote_pending();
    resolve();
    let app = app.clone();
    std::thread::spawn(move || loop {
        refresh_list(&app);
        std::thread::sleep(CHECK_EVERY);
    });
}

/// Fetches the list again; what runs is worked out again and the window told.
fn refresh_list(app: &AppHandle) {
    match check_list() {
        Ok(list) => {
            let changed = HOST.lock().unwrap().list.as_ref() != Some(&list);
            {
                let mut host = HOST.lock().unwrap();
                host.list = Some(list.clone());
                host.list_error = None;
            }
            if changed {
                let said: Vec<String> = list.plugins.iter().map(|p| format!("{} {}", p.id, p.version)).collect();
                crate::app_log(&format!("plug-ins: approved list of {} ({})", list.issued, said.join(", ")));
                resolve();
            }
        }
        Err(why) => {
            crate::app_log(&format!("plug-ins: the approved list wasn't read ({why})"));
            HOST.lock().unwrap().list_error = Some(why);
        }
    }
    let _ = app.emit("plugins-changed", ());
}

/// A plug-in's download, from the approved list: checked against it, unpacked and kept with the list that approved it.
fn download(id: &str, entry: &Approved, list: &ApprovedList) -> Result<(), String> {
    let set = |step: &'static str| { HOST.lock().unwrap().busy.insert(id.to_string(), step); };
    let home = plugins_dir().join(id);
    fs::create_dir_all(&home).map_err(|e| e.to_string())?;
    set("downloading");
    let bytes = fetch(&entry.url, package::MAX_SIZE).map_err(|e| alogs_i18n::tf("plugins.error.download", &[("error", &e)]))?;
    set("checking");
    if bytes.len() as u64 != entry.size || package::sha256(&bytes) != entry.sha256 {
        crate::app_log(&format!("plug-ins: {id} {}: the download doesn't match the approved list (not installed)", entry.version));
        return Err(alogs_i18n::t("plugins.error.checksum"));
    }
    let zip = home.join(format!("{}.zip", entry.version));
    write_atomic(&zip, &bytes)?;
    let manifest = package::manifest_in(&zip)?;
    manifest.check_outside()?;
    if manifest.id != id || manifest.version.as_deref() != Some(entry.version.as_str()) {
        let _ = fs::remove_file(&zip);
        return Err(alogs_i18n::t("plugins.error.not_listed"));
    }
    let dir = home.join(&entry.version);
    let fresh = home.join(format!("{}.new", entry.version));
    package::unpack(&zip, &fresh)?;
    package::check_unpacked(&zip, &fresh)?;
    if dir.exists() {
        fs::remove_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    fs::rename(&fresh, &dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    // the signed list that approved it, kept with it: checked again each time it is about to run
    let cached = plugins_dir().join("approved.json");
    let (list_bytes, sig) = (fs::read(&cached).map_err(|e| e.to_string())?, fs::read(sig_path(&cached)).map_err(|e| e.to_string())?);
    if approved::verify(&list_bytes, &String::from_utf8_lossy(&sig), &pubkey()).ok().as_ref() != Some(list) {
        return Err(alogs_i18n::t("plugins.error.not_listed"));
    }
    let kept = home.join(format!("{}.approved.json", entry.version));
    write_atomic(&kept, &list_bytes)?;
    write_atomic(&sig_path(&kept), &sig)?;
    Ok(())
}

/// Stops a plug-in's program (to swap it); the next look (ensure) starts the new one.
fn stop(app: &AppHandle, id: &str) {
    if id == "sanctum" {
        crate::sanctum::stop_normal(app);
        return;
    }
    let child = HOST.lock().unwrap().procs.remove(id);
    if let Some(mut child) = child {
        stop_child(id, &mut child);
    }
}

/// The versions of a plug-in that aren't the one named: their folders, downloads and lists go.
fn tidy(id: &str, keep: &str) {
    let home = plugins_dir().join(id);
    for entry in fs::read_dir(&home).into_iter().flatten().flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        let version = name.trim_end_matches(".sig").trim_end_matches(".approved.json").trim_end_matches(".zip").trim_end_matches(".new");
        if semver::Version::parse(version).is_ok() && version != keep {
            let path = entry.path();
            let _ = if path.is_dir() { fs::remove_dir_all(&path) } else { fs::remove_file(&path) };
        }
    }
}

/// What a download from the approved list came to.
enum Got {
    /// Checked and unpacked: swap it in (the copy that ran before, if any).
    Ready(String, Option<Resolved>),
    /// Checked and unpacked, but it needs this newer aLogs: it waits in pending.json.
    Waits(String),
}

/// Downloads and checks a plug-in's version from the approved list (nothing is stopped or swapped yet).
fn fetch_checked(id: &str) -> Result<Got, String> {
    if HOST.lock().unwrap().busy.contains_key(id) {
        return Err(alogs_i18n::t("plugins.error.busy"));
    }
    let list = HOST.lock().unwrap().list.clone().ok_or_else(|| alogs_i18n::t("plugins.error.no_list"))?;
    let entry = list.get(id).cloned().ok_or_else(|| alogs_i18n::t("plugins.error.not_listed"))?;
    let now = current(id);
    if now.as_ref().is_some_and(|r| r.source == Source::Dev) {
        return Err(alogs_i18n::t("plugins.error.dev_copy"));
    }
    if now.as_ref().is_some_and(|r| !alogs_plugins::newer(&entry.version, r.version())) {
        return Err(alogs_i18n::t("plugins.error.up_to_date"));
    }
    HOST.lock().unwrap().errors.remove(id);
    let result = download(id, &entry, &list);
    HOST.lock().unwrap().busy.remove(id);
    if let Err(why) = result {
        HOST.lock().unwrap().errors.insert(id.to_string(), why.clone());
        crate::app_log(&format!("plug-ins: {id} {} not installed ({why})", entry.version));
        return Err(why);
    }
    if !alogs_plugins::alogs_at_least(alogs_version(), &entry.min_alogs) {
        write_atomic(&plugins_dir().join(id).join("pending.json"), json!({ "version": entry.version }).to_string().as_bytes())?;
        HOST.lock().unwrap().pending.insert(id.to_string(), (entry.version.clone(), entry.min_alogs.clone()));
        crate::app_log(&format!("plug-ins: {id} {} downloaded; it needs aLogs {} (swapped in once aLogs is updated)", entry.version, entry.min_alogs));
        return Ok(Got::Waits(entry.min_alogs));
    }
    Ok(Got::Ready(entry.version, now))
}

/// Makes a downloaded version the one that runs (its program stopped first), and drops the others.
fn swap(id: &str, version: &str, was: Option<Resolved>) -> Result<(), String> {
    let home = plugins_dir().join(id);
    write_atomic(&home.join("current.json"), json!({ "version": version }).to_string().as_bytes())?;
    let _ = fs::remove_file(home.join("pending.json"));
    HOST.lock().unwrap().pending.remove(id);
    resolve();
    tidy(id, version);
    crate::app_log(&format!("plug-ins: {id} {version} installed{}", was.map(|r| format!(" (was {} {})", r.version(), r.source.name())).unwrap_or_default()));
    Ok(())
}

/// Installs or updates a plug-in from the approved list: downloaded and checked, then the running copy is stopped, the
/// new one swapped in and started (with the game, as always). One that needs a newer aLogs waits for it:
/// `{needsAlogs}` says which (the window then offers aLogs' own update, which restarts aLogs).
fn update_blocking(app: &AppHandle, id: &str) -> Result<Value, String> {
    let got = fetch_checked(id);
    let _ = app.emit("plugins-changed", ());
    match got? {
        Got::Waits(min) => Ok(json!({ "needsAlogs": min })),
        Got::Ready(version, was) => {
            stop(app, id);
            swap(id, &version, was)?;
            crate::sanctum::ensure(app, &crate::read_settings());
            let _ = app.emit("plugins-changed", ());
            Ok(json!({ "installed": version }))
        }
    }
}

// ---------------------------------------------------------------- running plug-ins of their own (not Sanctum Helper)

fn is_on(m: &Manifest, settings: &Value) -> bool {
    settings.pointer(&m.switch()).and_then(Value::as_bool).unwrap_or(m.default && !m.opt_in)
}

fn write_command(id: &str, body: Map<String, Value>) -> Result<(), String> {
    let dir = data_of(id).join("hosted");
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let name = format!("cmd-{}-{}", now_ms(), std::process::id());
    let tmp = dir.join(format!("{name}.tmp"));
    fs::write(&tmp, Value::Object(body).to_string()).map_err(|e| e.to_string())?;
    fs::rename(&tmp, dir.join(format!("{name}.json"))).map_err(|e| e.to_string())
}

fn stop_child(id: &str, child: &mut Child) {
    let _ = write_command(id, Map::from_iter([("command".to_string(), json!("quit"))]));
    for _ in 0..30 {
        if let Ok(Some(_)) = child.try_wait() {
            return;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    let _ = Command::new("taskkill").args(["/PID", &child.id().to_string(), "/T", "/F"]).creation_flags(NO_WINDOW).status();
    let _ = child.wait();
}

/// Starts and stops the plug-ins of their own besides Sanctum Helper, as sanctum::ensure does it: with the game while
/// their switch is on (called from there, at each look for the game and each change of settings).
pub fn ensure(settings: &Value) {
    let phase = crate::game_gate::phase();
    let wanted: Vec<Resolved> = others();
    let mut to_stop = Vec::new();
    let mut to_start = Vec::new();
    {
        let mut host = HOST.lock().unwrap();
        // gone, or no longer to run
        let ids: Vec<String> = host.procs.keys().cloned().collect();
        for id in ids {
            let keep = wanted.iter().find(|r| r.manifest.id == id).is_some_and(|r| is_on(&r.manifest, settings) && phase.helpers());
            let ended = host.procs.get_mut(&id).is_some_and(|c| !matches!(c.try_wait(), Ok(None)));
            if ended {
                host.procs.remove(&id);
                crate::app_log(&format!("plug-ins: {id} ended by itself"));
            } else if !keep {
                if let Some(c) = host.procs.remove(&id) {
                    to_stop.push((id, c));
                }
            }
        }
        for r in &wanted {
            let id = &r.manifest.id;
            if host.procs.contains_key(id) || !is_on(&r.manifest, settings) || phase != crate::game_gate::Phase::Playing {
                continue;
            }
            if now_ms().saturating_sub(host.started.get(id).copied().unwrap_or(0)) < RESTART_GAP_MS {
                continue;
            }
            if let Some(exe) = r.exe() {
                host.started.insert(id.clone(), now_ms());
                to_start.push((r.clone(), exe));
            }
        }
    }
    for (id, mut child) in to_stop {
        stop_child(&id, &mut child);
        crate::app_log(&format!("plug-ins: {id} stopped"));
    }
    for (r, exe) in to_start {
        let id = r.manifest.id.clone();
        let data = data_of(&id);
        let _ = fs::create_dir_all(data.join("hosted"));
        let mut cmd = Command::new(&exe);
        cmd.args(&r.manifest.args).arg("--parent").arg(std::process::id().to_string()).arg("--data").arg(&data)
            .env("ALOGS_PLUGIN_DATA", &data).current_dir(&r.dir).creation_flags(NO_WINDOW);
        if dev_mode() {
            cmd.env("ALOGS_DEV_PLUGINS", "1");
        }
        match cmd.spawn() {
            Ok(child) => {
                crate::set_priority(Some(&child), settings);
                crate::app_log(&format!("plug-ins: {id} {} started ({})", r.version(), r.source.name()));
                HOST.lock().unwrap().procs.insert(id, child);
            }
            Err(e) => crate::app_log(&format!("plug-ins: {id} could not start ({e})")),
        }
    }
}

/// aLogs quits: every plug-in of its own is asked to quit (they also go when aLogs' process does).
pub fn quit_all() {
    let ids: Vec<String> = HOST.lock().unwrap().procs.keys().cloned().collect();
    for id in ids {
        let _ = write_command(&id, Map::from_iter([("command".to_string(), json!("quit"))]));
    }
}

// ---------------------------------------------------------------- the window's commands

fn icon_url(r: &Resolved) -> Option<String> {
    use base64::Engine as _;
    let file = r.dir.join(r.manifest.icon.as_ref()?);
    let bytes = fs::read(&file).ok().filter(|b| b.len() < 512 * 1024)?;
    let mime = if file.extension().is_some_and(|e| e.eq_ignore_ascii_case("svg")) { "image/svg+xml" } else { "image/png" };
    Some(format!("data:{mime};base64,{}", base64::engine::general_purpose::STANDARD.encode(bytes)))
}

/// Everything the window shows about plug-ins of their own: each one that runs (version, where it came from, a newer
/// approved one, an update under way or failed), the approved ones not installed, the refused ones, developer mode.
#[tauri::command]
pub fn plugin_hosting() -> Value {
    let host = HOST.lock().unwrap();
    let settings = crate::read_settings();
    let list = host.list.as_ref();
    let shown = |r: &Resolved| -> Value {
        let id = &r.manifest.id;
        let latest = list.and_then(|l| l.get(id));
        let update = r.source != Source::Dev && latest.is_some_and(|l| alogs_plugins::newer(&l.version, r.version()));
        let pending = host.pending.get(id);
        let file = |f: &Option<String>| f.as_ref().filter(|f| f.ends_with(".html")).map(|f| r.dir.join(f).to_string_lossy().into_owned());
        json!({
            "id": id, "name": r.manifest.name, "version": r.version(), "source": r.source.name(),
            "latest": latest.map(|l| l.version.clone()), "update": update,
            "needsAlogs": latest.filter(|l| update && !alogs_plugins::alogs_at_least(alogs_version(), &l.min_alogs)).map(|l| l.min_alogs.clone())
                .or_else(|| pending.map(|p| p.1.clone())),
            "waiting": pending.map(|p| p.0.clone()),
            "busy": host.busy.get(id), "error": host.errors.get(id),
            "page": r.manifest.page, "pageFile": if r.manifest.own_page() { file(&Some(r.manifest.page.clone())) } else { None },
            "settingsFile": file(&r.manifest.settings),
            "icon": icon_url(r), "about": r.manifest.about, "switch": r.manifest.switch(),
            "on": is_on(&r.manifest, &settings), "running": host.procs.contains_key(id),
            "builtInPage": !r.manifest.own_page(),
        })
    };
    let installed: Vec<Value> = host.resolved.iter().map(shown).collect();
    let available: Vec<Value> = list.map(|l| l.plugins.iter()
        .filter(|p| !host.resolved.iter().any(|r| r.manifest.id == p.id))
        .map(|p| json!({ "id": p.id, "name": p.name, "version": p.version, "busy": host.busy.get(&p.id), "error": host.errors.get(&p.id),
                         "needsAlogs": (!alogs_plugins::alogs_at_least(alogs_version(), &p.min_alogs)).then(|| p.min_alogs.clone()) }))
        .collect()).unwrap_or_default();
    json!({
        "dev": dev_mode(),
        "devFolder": dev_dir().to_string_lossy(),
        "devLoaded": host.resolved.iter().filter(|r| r.source == Source::Dev).map(|r| r.manifest.name.clone()).collect::<Vec<_>>(),
        "listIssued": list.map(|l| l.issued),
        "listError": host.list_error,
        "plugins": installed,
        "available": available,
        "refused": host.refused.iter().map(|(id, why)| json!({ "id": id, "why": why })).collect::<Vec<_>>(),
    })
}

/// Installs or updates a plug-in from the approved list (the sidebar's "Update available", General Settings › Plug-ins).
#[tauri::command]
pub async fn plugin_update(app: AppHandle, id: String) -> Result<Value, String> {
    let _ = app.emit("plugins-changed", ());
    tauri::async_runtime::spawn_blocking(move || update_blocking(&app, &id)).await.map_err(|e| e.to_string())?
}

/// Fetches the approved list now (General Settings › Plug-ins › Check now).
#[tauri::command]
pub async fn plugin_check(app: AppHandle) -> Value {
    let a = app.clone();
    let _ = tauri::async_runtime::spawn_blocking(move || refresh_list(&a)).await;
    plugin_hosting()
}

/// What a plug-in's page sees: its status (hosted\status.json, only while fresh) and its settings.
#[tauri::command]
pub fn plugin_state(id: String) -> Result<Value, String> {
    let r = current(&id).filter(|r| r.manifest.own_page() || r.manifest.settings.is_some()).ok_or_else(|| alogs_i18n::t("plugins.error.not_listed"))?;
    let read = |p: PathBuf| fs::read_to_string(p).ok().and_then(|t| serde_json::from_str::<Value>(&t).ok()).unwrap_or(Value::Null);
    let data = data_of(&id);
    let mut status = read(data.join("hosted").join("status.json"));
    if !status.get("time").and_then(Value::as_u64).is_some_and(|t| now_ms().saturating_sub(t) < 5000) {
        status = Value::Null;
    }
    Ok(json!({
        "id": id, "version": r.version(), "language": crate::read_settings().pointer("/app/language").cloned().unwrap_or(Value::Null),
        "running": HOST.lock().unwrap().procs.contains_key(&id), "status": status, "settings": read(data.join("settings.json")),
    }))
}

/// A command from a plug-in's page to its program (a hosted\cmd-*.json file it picks up), as Sanctum Helper's are.
#[tauri::command]
pub fn plugin_command(id: String, body: Value) -> Result<(), String> {
    if id == "sanctum" || current(&id).is_none() {
        return Err(alogs_i18n::t("plugins.error.not_listed"));
    }
    let Value::Object(mut body) = body else { return Err("a command is an object".into()) };
    if body.get("command").and_then(Value::as_str).is_none_or(|c| c == "quit" || c.len() > 64) {
        return Err("no command".into());
    }
    if Value::Object(body.clone()).to_string().len() > 64 * 1024 {
        return Err("too big".into());
    }
    body.insert("from".into(), json!("page"));
    write_command(&id, body)
}

/// Some of a plug-in's settings from its page (merged into its settings.json, which its program reads).
#[tauri::command]
pub fn plugin_save(id: String, changes: Value) -> Result<Value, String> {
    if id == "sanctum" || current(&id).is_none() {
        return Err(alogs_i18n::t("plugins.error.not_listed"));
    }
    let Value::Object(changes) = changes else { return Err("settings are an object".into()) };
    let path = data_of(&id).join("settings.json");
    let mut settings = fs::read_to_string(&path).ok().and_then(|t| serde_json::from_str::<Value>(&t).ok()).and_then(|v| v.as_object().cloned()).unwrap_or_default();
    settings.extend(changes);
    let text = serde_json::to_string_pretty(&Value::Object(settings.clone())).map_err(|e| e.to_string())?;
    if text.len() > 1 << 20 {
        return Err("too big".into());
    }
    write_atomic(&path, text.as_bytes())?;
    Ok(Value::Object(settings))
}

/// The plug-in descriptions of the ones of their own besides Sanctum Helper, as the plug-in list's entries.
pub fn list_entries() -> Vec<Value> {
    others().iter().map(|r| {
        let mut v = serde_json::to_value(&r.manifest).unwrap_or(Value::Null);
        v["switch"] = json!(r.manifest.switch());
        v["outside"] = json!(true);
        v["source"] = json!(r.source.name());
        v
    }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use base64::Engine as _;

    /// Sanctum Helper's plugin.json, as its repository has it.
    const SANCTUM_JSON: &str = r#"{"id": "sanctum", "name": "Sanctum Helper", "version": "1.0.0", "page": "sanctum", "needs": ["capture"],
        "notices": {"sanctum": null}, "min_alogs": "0.1.40", "updates": "approved", "exe": "SanctumHelper.exe", "args": ["--hosted"],
        "switch": "/sanctum/enabled", "default": true}"#;

    /// The plug-in folder and approved list of this test (never %LOCALAPPDATA%).
    pub(super) static ROOT: OnceLock<PathBuf> = OnceLock::new();
    pub(super) static LIST: Mutex<Option<String>> = Mutex::new(None);

    fn b64(s: String) -> String {
        base64::engine::general_purpose::STANDARD.encode(s)
    }

    /// A list signed by `key` (as plugin-approve signs: the comment starting alogs-plugins-list) at `dir`\approved.json.
    fn publish(dir: &Path, key: &minisign::SecretKey, list: &ApprovedList, comment: &str) -> String {
        let text = list.to_text();
        let sig = minisign::sign(None, key, std::io::Cursor::new(text.as_bytes()), Some(comment), Some("test")).unwrap();
        let file = dir.join("approved.json");
        fs::write(&file, &text).unwrap();
        fs::write(sig_path(&file), b64(sig.to_string())).unwrap();
        file.to_string_lossy().into_owned()
    }

    /// Sanctum Helper's folder at a version (a made-up program and art), and its zip.
    fn sanctum(dir: &Path, version: &str) -> (PathBuf, Approved) {
        let src = dir.join(format!("src-{version}"));
        fs::create_dir_all(src.join("Assets")).unwrap();
        fs::write(src.join("SanctumHelper.exe"), format!("MZ {version}")).unwrap();
        fs::write(src.join("Assets").join("layouts.json"), "{}").unwrap();
        fs::write(src.join("plugin.json"), SANCTUM_JSON.replace("\"version\": \"1.0.0\"", &format!("\"version\": \"{version}\""))).unwrap();
        let zip = dir.join(format!("sanctum-{version}.zip"));
        package::pack(&src, &zip).unwrap();
        let entry = Approved {
            id: "sanctum".into(), name: "Sanctum Helper".into(), version: version.into(), min_alogs: "0.1.40".into(),
            url: zip.to_string_lossy().into_owned(), sha256: package::sha256_file(&zip).unwrap(), size: fs::metadata(&zip).unwrap().len(),
        };
        (src, entry)
    }

    fn running(id: &str) -> Option<(String, Source)> {
        current(id).map(|r| (r.version().to_string(), r.source))
    }

    /// The whole path, as aLogs takes it, with a throwaway key: the installer's copy runs; a signed list offers a newer
    /// one ("Update available"); it is downloaded, checked and swapped in; a changed file, a changed download, an
    /// unsigned or older list and a plug-in taken off the list are refused; developer mode loads an unsigned one.
    #[test]
    fn installs_updates_and_refuses() {
        let dir = std::env::temp_dir().join(format!("alogs-plugin-host-e2e-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        ROOT.set(dir.join("aLogs")).unwrap();
        let pair = minisign::KeyPair::generate_unencrypted_keypair().unwrap();
        PUBKEY.set(b64(pair.pk.to_box().unwrap().to_string())).unwrap();
        let _ = ALOGS_VERSION.set("0.1.40".into());
        // the installer's copy: 1.0.0
        let (bundled_src, _) = sanctum(&dir, "1.0.0");
        let res = dir.join("install");
        let carried = res.join("resources").join("sanctumhelper");
        fs::create_dir_all(&carried).unwrap();
        for f in ["SanctumHelper.exe", "plugin.json"] {
            fs::copy(bundled_src.join(f), carried.join(f)).unwrap();
        }
        RESOURCES.set(res).unwrap();
        let web = dir.join("web");
        fs::create_dir_all(&web).unwrap();
        resolve();
        assert_eq!(running("sanctum"), Some(("1.0.0".into(), Source::Bundled)));

        // the list offers 1.0.1: "Update available"
        let (_, v101) = sanctum(&dir, "1.0.1");
        let list = ApprovedList { format: 1, issued: 100, plugins: vec![v101.clone()] };
        *LIST.lock().unwrap() = Some(publish(&web, &pair.sk, &list, "alogs-plugins-list\tissued:100"));
        HOST.lock().unwrap().list = Some(check_list().unwrap());
        let shown = plugin_hosting();
        let sh = shown["plugins"].as_array().unwrap().iter().find(|p| p["id"] == "sanctum").unwrap();
        assert_eq!((sh["version"].as_str(), sh["latest"].as_str(), sh["update"].as_bool(), sh["source"].as_str()),
            (Some("1.0.0"), Some("1.0.1"), Some(true), Some("bundled")));

        // the click: downloaded, checked, swapped in
        let Ok(Got::Ready(version, was)) = fetch_checked("sanctum") else { panic!("not downloaded") };
        swap("sanctum", &version, was).unwrap();
        assert_eq!(running("sanctum"), Some(("1.0.1".into(), Source::Approved)));
        let r = current("sanctum").unwrap();
        assert_eq!(fs::read_to_string(r.exe().unwrap()).unwrap(), "MZ 1.0.1");
        assert!(r.dir.starts_with(plugins_dir().join("sanctum")));
        assert_eq!(plugin_hosting()["plugins"][0]["update"], false);
        assert!(fetch_checked("sanctum").is_err(), "up to date");

        // a file changed after it was installed: refused, the installer's copy runs again
        fs::write(r.exe().unwrap(), "MZ 6.6.6").unwrap();
        resolve();
        assert_eq!(running("sanctum"), Some(("1.0.0".into(), Source::Bundled)));
        assert!(HOST.lock().unwrap().refused.iter().any(|(id, why)| id == "sanctum" && why.contains("changed")), "{:?}", HOST.lock().unwrap().refused);
        fs::write(r.exe().unwrap(), "MZ 1.0.1").unwrap();
        resolve();
        assert_eq!(running("sanctum"), Some(("1.0.1".into(), Source::Approved)), "the same bytes back: it runs");

        // a download that isn't what the list names: not installed, nothing changes
        let (_, mut v102) = sanctum(&dir, "1.0.2");
        let (_, other) = sanctum(&dir, "1.0.3");
        v102.url = other.url.clone();   // another build at the address the list names
        let list = ApprovedList { format: 1, issued: 200, plugins: vec![v102] };
        *LIST.lock().unwrap() = Some(publish(&web, &pair.sk, &list, "alogs-plugins-list\tissued:200"));
        HOST.lock().unwrap().list = Some(check_list().unwrap());
        let err = fetch_checked("sanctum").err().unwrap();
        assert_eq!(err, alogs_i18n::t("plugins.error.checksum"));
        assert_eq!(running("sanctum"), Some(("1.0.1".into(), Source::Approved)));
        assert!(!plugins_dir().join("sanctum").join("1.0.2.zip").exists());

        // a list signed by another key, one not signed as a list, an older one: refused, the one aLogs has stays
        let stranger = minisign::KeyPair::generate_unencrypted_keypair().unwrap();
        let list = ApprovedList { format: 1, issued: 300, plugins: vec![other.clone()] };
        *LIST.lock().unwrap() = Some(publish(&web, &stranger.sk, &list, "alogs-plugins-list\tissued:300"));
        assert!(check_list().unwrap_err().contains("isn't the owner's"));
        *LIST.lock().unwrap() = Some(publish(&web, &pair.sk, &list, "timestamp:1\tfile:aLogs.exe"));
        assert!(check_list().unwrap_err().contains("isn't an approved list's"));
        let old = ApprovedList { format: 1, issued: 150, plugins: vec![other.clone()] };
        *LIST.lock().unwrap() = Some(publish(&web, &pair.sk, &old, "alogs-plugins-list\tissued:150"));
        assert_eq!(check_list().unwrap_err(), alogs_i18n::t("plugins.error.older_list"));
        assert_eq!(read_list(&plugins_dir().join("approved.json")).unwrap().issued, 200);

        // taken off the list: the downloaded copy no longer runs (the installer's does)
        let list = ApprovedList { format: 1, issued: 400, plugins: vec![] };
        *LIST.lock().unwrap() = Some(publish(&web, &pair.sk, &list, "alogs-plugins-list\tissued:400"));
        HOST.lock().unwrap().list = Some(check_list().unwrap());
        resolve();
        assert_eq!(running("sanctum"), Some(("1.0.0".into(), Source::Bundled)));

        // developer mode: an unsigned plug-in from plugins-dev, named for the banner; gone again without it
        let demo = dev_dir().join("demo");
        fs::create_dir_all(&demo).unwrap();
        fs::write(demo.join("plugin.json"), r#"{"id": "demo", "name": "Demo", "version": "0.1.0", "page": "page.html",
            "settings": "settings.html", "updates": "approved", "default": true}"#).unwrap();
        resolve();
        assert_eq!(running("demo"), None, "never without --dev-plugins");
        set_dev_mode(true);
        resolve();
        assert_eq!(running("demo"), Some(("0.1.0".into(), Source::Dev)));
        let shown = plugin_hosting();
        assert_eq!((shown["dev"].as_bool(), shown["devLoaded"][0].as_str()), (Some(true), Some("Demo")));
        assert!(list_entries().iter().any(|p| p["id"] == "demo" && p["switch"] == "/plugins/demo/enabled"));
        assert!(fetch_checked("demo").is_err(), "never downloaded or updated");
        set_dev_mode(false);
        resolve();
        assert_eq!(running("demo"), None);
        let _ = fs::remove_dir_all(&dir);
    }


    #[test]
    fn fetch_reads_files_and_refuses_big_ones() {
        let dir = std::env::temp_dir().join(format!("alogs-plugin-host-{}", std::process::id()));
        let _ = fs::create_dir_all(&dir);
        let file = dir.join("a.txt");
        fs::write(&file, "hello").unwrap();
        assert_eq!(fetch(file.to_str().unwrap(), 10).unwrap(), b"hello");
        assert_eq!(fetch(&format!("file:///{}", file.to_string_lossy().replace('\\', "/")), 10).unwrap(), b"hello");
        assert!(fetch(file.to_str().unwrap(), 3).is_err());
        let _ = fs::remove_dir_all(&dir);
    }
}
