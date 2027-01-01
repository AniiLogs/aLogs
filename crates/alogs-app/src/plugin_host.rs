//! Plug-ins of their own (GitHub issue 340; owner's decisions of 10 Dec 2026): installed, checked, updated and run by
//! aLogs. Sanctum Helper is the first.
//!
//! - **Approved list only.** aLogs runs a downloaded plug-in only if the owner's signed list (alogs_plugins::approved,
//!   fetched from alogs_plugins::LIST_URL, kept in `plugins\approved.json`) names it, and only the download whose
//!   sha256 it names. Each installed copy keeps the signed list that approved it; before aLogs runs it, that list's
//!   signature, the download's checksum and every unpacked file (size and CRC-32 against the download) are checked
//!   again. A plug-in the newest list no longer names isn't run.
//! - **Where they live, every one of them** (owner, 10 Dec 2026: one place, one way): `%LOCALAPPDATA%\aLogs\plugins\<id>\`
//!   (alogs_plugins::installed): `current.json` (the version aLogs runs), and per version `<version>\` (unpacked),
//!   `<version>.zip` (its release asset) and `<version>.approved.json(.sig)`. No admin rights.
//! - **Default plug-ins** (Sanctum Helper): the installer carries their approved release zips, not the plug-ins
//!   (resources\plugins, with the signed list that approved them); at aLogs' start each is installed here when newer
//!   than what is (`seed_from_installer`), and from then on it is updated like any other.
//! - **Loaded or not** (General Settings › Plug-ins, developer mode only: `/plugins/<id>/loaded`): one not loaded
//!   doesn't run and shows nowhere but that tab.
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

use alogs_plugins::installed::{self, Refusal};
use alogs_plugins::release::Release;
use alogs_plugins::{approved, package, Approved, ApprovedList, Manifest, Runs};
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
/// How often the approved list and each approved plug-in's latest release are checked while aLogs runs (owner, 11 Dec
/// 2026: 15 minutes), minimized or in the tray too; also at start, when the Plug-ins tab or a plug-in's page opens, and
/// on Check now.
const CHECK_EVERY: Duration = Duration::from_secs(15 * 60);
/// A check asked for by opening a page is skipped when the last one is this recent (Check now never is).
const CHECK_GAP_MS: u64 = 60_000;
static LAST_CHECK: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
/// The least time between two starts of one plug-in's program (one that keeps ending isn't started in a loop).
const RESTART_GAP_MS: u64 = 10_000;
/// How often aLogs looks whether a plug-in with "Auto update" ticked has an update it may install now (one settings
/// read; the status files only when one has). Minimized or in the tray too.
const AUTO_EVERY: Duration = Duration::from_secs(10);

static DEV_MODE: AtomicBool = AtomicBool::new(false);
/// start() has worked out what runs (until then, as in tests, every plug-in counts as there).
static STARTED: AtomicBool = AtomicBool::new(false);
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
    /// Plug-ins found but not loaded (General Settings › Plug-ins), and their ids as of the last resolve.
    unloaded: Vec<Resolved>,
    off: Vec<String>,
    /// Each listed plug-in's offered release (its repository's latest that passes, or the list's pinned version).
    releases: HashMap<String, Release>,
    /// Plug-ins the list approves by an org line (no entry of their own): their name, repository and lowest aLogs, as
    /// their repository says, for the window (refresh_releases).
    by_org: HashMap<String, Approved>,
    /// Auto update (General Settings › Plug-ins): the version each plug-in waits to install until the player is between
    /// runs, the one it installed by itself since aLogs started, and the one that failed (not tried again until the
    /// next check of the list).
    auto_waiting: HashMap<String, String>,
    auto_done: HashMap<String, String>,
    auto_failed: HashMap<String, String>,
}

static HOST: LazyLock<Mutex<Host>> = LazyLock::new(|| Mutex::new(Host::default()));

pub fn now_ms() -> u64 {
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
    if id == "sanctum" { crate::sanctum::sh_dir() } else { plugin_data_root().join(id) }
}

/// The folder holding every plug-in's data folder but Sanctum Helper's (for Send logs).
pub fn plugin_data_root() -> PathBuf {
    app_root().join("plugin-data")
}

/// Diagnostic mode for plug-ins (General Settings › Performance › Diagnostics, `app.diagnostic_mode`, off unless the
/// player turns it on): only then do AniiLogs plug-ins' logs and proof go with Report a problem, and only then are they
/// asked to keep proof (their `hosted\diagnostics.json`, `{"on": true}`, written at their start and on a change).
pub fn diagnostic_mode(settings: &Value) -> bool {
    settings.pointer("/app/diagnostic_mode").and_then(Value::as_bool).unwrap_or(false)
}

/// Tells every plug-in whether diagnostic mode is on, when the player changed it.
pub fn share_diagnostics(settings: &Value) {
    let dirs = fs::read_dir(plugin_data_root()).map(|d| d.flatten().map(|e| e.path()).filter(|p| p.is_dir()).collect::<Vec<_>>()).unwrap_or_default();
    for dir in dirs.iter().chain([&crate::sanctum::sh_dir()]) {   // Sanctum Helper keeps its own folder
        tell_diagnostics(dir, settings);
    }
}

/// Tells one plug-in, by its data folder (hosted\diagnostics.json, written whole). What it is started with is the same:
/// ALOGS_DIAGNOSTICS, 1 or 0.
pub fn tell_diagnostics(data: &Path, settings: &Value) -> &'static str {
    let on = diagnostic_mode(settings);
    let hosted = data.join("hosted");
    let tmp = hosted.join("diagnostics.json.tmp");
    let _ = fs::create_dir_all(&hosted)
        .and_then(|()| fs::write(&tmp, json!({ "on": on }).to_string()))
        .and_then(|()| fs::rename(&tmp, hosted.join("diagnostics.json")));
    if on { "1" } else { "0" }
}

/// A file for a report: its name there, and where it is.
pub type ReportFile = (String, PathBuf);
/// The proof files a report takes from each plug-in, the newest.
const PROOF: usize = 10;

/// What our own plug-ins add to a report with diagnostic mode on, Sanctum Helper's among them (nothing with it off):
/// their logs, settings and state, and apart from those the proof they kept, so that every log goes in before any
/// picture.
pub fn report_files(settings: &Value) -> (Vec<ReportFile>, Vec<ReportFile>) {
    if !diagnostic_mode(settings) {
        return Default::default();
    }
    let mut ids: Vec<String> = fs::read_dir(plugin_data_root())
        .map(|d| d.flatten().filter(|e| e.path().is_dir()).filter_map(|e| e.file_name().into_string().ok()).collect())
        .unwrap_or_default();
    ids.retain(|id| from_our_org(id));
    ids.sort();
    let mut folders = vec![("sanctum".to_string(), crate::sanctum::sh_dir())];
    folders.extend(ids.into_iter().map(|id| (format!("plugins/{id}"), plugin_data_root().join(id))));
    files_of(&folders)
}

fn files_of(folders: &[ReportFile]) -> (Vec<ReportFile>, Vec<ReportFile>) {
    let plain = |dir: &Path| -> Vec<(SystemTime, String, PathBuf)> {
        let mut all: Vec<_> = fs::read_dir(dir)
            .map(|d| d.flatten().filter_map(|e| {
                let about = e.metadata().ok().filter(|m| m.is_file())?;
                Some((about.modified().unwrap_or(UNIX_EPOCH), e.file_name().into_string().ok()?, e.path()))
            }).collect())
            .unwrap_or_default();
        all.sort();
        all
    };
    let (mut texts, mut proof) = (vec![], vec![]);
    for (name, dir) in folders {
        // log.txt and the one before it, or a log by another name (outings.log)
        let mut top: Vec<_> = plain(dir).into_iter().map(|(_, file, path)| (file, path))
            .filter(|(file, _)| ["log.txt", "log.txt.1", "settings.json"].contains(&file.as_str()) || file.ends_with(".log")).collect();
        top.sort();
        texts.extend(top.into_iter().map(|(file, path)| (format!("{name}/{file}"), path)));
        texts.extend(["status.json", "info.json"].into_iter().map(|file| (format!("{name}/{file}"), dir.join("hosted").join(file))).filter(|(_, path)| path.is_file()));
        proof.extend(plain(&dir.join("report")).into_iter().rev().take(PROOF).map(|(_, file, path)| (format!("{name}/report/{file}"), path)));
    }
    (texts, proof)
}

/// Whether plug-in `id` comes from one of the approved list's orgs (AniiLogs): its listed or offered repository is
/// owned by one. With diagnostic mode on, Send logs carries these plug-ins' files; one made by anyone else may run its
/// own reporting.
pub fn from_our_org(id: &str) -> bool {
    let host = HOST.lock().unwrap();
    let Some(list) = host.list.as_ref() else { return false };
    let listed = list.get(id).and_then(|e| e.repo.clone());
    let offered = host.releases.get(id).map(|r| r.repo.clone());
    [listed, offered].into_iter().flatten().any(|repo| list.org_of(&repo).is_some())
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
    PUBKEY.get().cloned().unwrap_or_else(|| installed::OWNER_KEY.to_string())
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

pub fn write_atomic(path: &Path, bytes: &[u8]) -> Result<(), String> {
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

/// A refusal of alogs_plugins::installed, in aLogs' language.
fn refusal(r: Refusal) -> String {
    match r {
        Refusal::NotListed => alogs_i18n::t("plugins.error.not_listed"),
        Refusal::Blocked => alogs_i18n::t("plugins.error.blocked"),
        Refusal::Checksum => alogs_i18n::t("plugins.error.checksum"),
        Refusal::Other(s) => s,
    }
}

/// The approved release zips the installer carries (resources\plugins: each `<id>-<version>.zip` with the signed list
/// that approved them), installed into the plug-ins folder at aLogs' start when newer than what is there (or nothing
/// is): from then on each is a plug-in like any other, updated the same way. A zip the list doesn't name, or that
/// isn't what it names, is left out (app.log says so).
fn seed_from_installer() {
    let Some(dir) = RESOURCES.get().map(|r| r.join("resources").join("plugins")) else { return };
    let list_file = dir.join("approved.json");
    let (Ok(bytes), Ok(sig)) = (fs::read(&list_file), fs::read_to_string(sig_path(&list_file))) else { return };
    let list = match approved::verify(&bytes, &sig, &pubkey()) {
        Ok(list) => list,
        Err(why) => return crate::app_log(&format!("plug-ins: the installer's approved list isn't taken ({why})")),
    };
    for entry in &list.plugins {
        // the release the installer carries: its record (`<id>.release.json`, since 0.1.40 B12), else the version the
        // list pins
        let release = fs::read_to_string(dir.join(format!("{}.release.json", entry.id))).ok()
            .and_then(|t| serde_json::from_str::<Release>(&t).ok()).unwrap_or_else(|| Release::pinned(entry));
        let Ok(zip) = fs::read(dir.join(format!("{}-{}.zip", entry.id, release.version))) else { continue };
        let home = plugins_dir().join(&entry.id);
        let have = installed::current_version(&home);
        if have.as_deref().is_some_and(|v| !alogs_plugins::newer(&release.version, v)) {
            continue;   // what is installed is as new (an update, or this same release from an earlier start)
        }
        match installed::install(&home, &entry.id, &release, &zip, &bytes, &sig, &pubkey())
            .and_then(|()| installed::set_current(&home, &release.version, true))
        {
            Ok(()) => {
                tidy(&entry.id, &release.version);
                crate::app_log(&format!("plug-ins: {} {} installed from the installer's release{}", entry.id, release.version,
                    have.map(|v| format!(" (was {v})")).unwrap_or_default()));
            }
            Err(why) => crate::app_log(&format!("plug-ins: the installer's {} {} isn't installed ({why})", entry.id, release.version)),
        }
    }
}

/// The copy `current.json` names in the plug-ins folder, checked against the signed list that approved it.
fn installed(id: &str) -> Result<Option<Resolved>, String> {
    let Some((manifest, dir, from_installer)) = installed::check(&plugins_dir().join(id), id, &pubkey()).map_err(refusal)? else { return Ok(None) };
    if !alogs_plugins::alogs_at_least(alogs_version(), manifest.min_alogs.as_deref().unwrap_or("")) {
        return Err(alogs_i18n::tf("plugins.error.needs_alogs", &[("version", &manifest.min_alogs.clone().unwrap_or_default())]));
    }
    Ok(Some(Resolved { manifest, dir, source: if from_installer { Source::Bundled } else { Source::Approved } }))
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

/// Whether aLogs loads a plug-in at all (its switch in General Settings › Plug-ins › Your plug-ins, for everyone since
/// 0.1.42: `/plugins/<id>/loaded`, on unless turned off). One that isn't loaded doesn't run and has no sidebar entry, page, settings tab, button-over-the-game
/// place or notices. Its own switch (`/sanctum/enabled`, `/plugins/<id>/enabled`) is the other, everyday one.
pub fn loaded(id: &str, settings: &Value) -> bool {
    settings.pointer(&format!("/plugins/{id}/loaded")).and_then(Value::as_bool) != Some(false)
}

/// Whether the newest list still approves an installed plug-in: it names it (as before org lines), or its kept release
/// record is the own release of a repository of an org the list approves (the org line taken away: withdrawn).
fn still_approved(list: &ApprovedList, id: &str, version: &str) -> bool {
    list.get(id).is_some()
        || installed::kept_release(&plugins_dir().join(id), version).is_some_and(|r| alogs_plugins::release::approved_by(list, id, &r).is_ok())
}

/// Works out which copy of each plug-in runs (and which are refused or not loaded), from what is on disk.
pub fn resolve() {
    let newest = HOST.lock().unwrap().list.clone();
    let settings = crate::read_settings();
    let mut ids: BTreeSet<String> = subdirs(&plugins_dir()).into_iter().collect();
    if dev_mode() {
        ids.extend(subdirs(&dev_dir()));
    }
    let (mut resolved, mut refused, mut unloaded) = (Vec::new(), Vec::new(), Vec::new());
    for id in ids {
        let mut pick = None;
        if dev_mode() {
            match dev_copy(&id) {
                Some(Ok(r)) => pick = Some(r),
                Some(Err(why)) => refused.push((id.clone(), why)),
                None => {}
            }
        }
        if pick.is_none() {
            pick = match installed(&id) {
                // the owner withdrew this version since it was installed: not run (its next release is offered)
                Ok(Some(r)) if newest.as_ref().is_some_and(|l| l.blocks(&id, r.version())) => {
                    refused.push((id.clone(), alogs_i18n::t("plugins.error.blocked")));
                    None
                }
                // the newest list no longer names it, nor approves it by its repository's org: never run again
                Ok(Some(r)) if newest.as_ref().is_some_and(|l| !still_approved(l, &id, r.version())) => {
                    refused.push((id.clone(), alogs_i18n::t("plugins.error.withdrawn")));
                    None
                }
                Ok(r) => r,
                Err(why) => {
                    crate::app_log(&format!("plug-ins: {id} isn't run ({why})"));
                    refused.push((id.clone(), why));
                    None
                }
            };
        }
        match pick {
            Some(r) if !loaded(&id, &settings) => unloaded.push(r),
            Some(r) => resolved.push(r),
            None => {}
        }
    }
    let said: Vec<String> = resolved.iter().map(|r| format!("{} {} ({})", r.manifest.id, r.version(), r.source.name())).collect();
    let off: Vec<String> = unloaded.iter().map(|r| r.manifest.id.clone()).collect();
    crate::app_log(&format!("plug-ins: {}{}{}", if said.is_empty() { "none".into() } else { said.join(", ") },
        if off.is_empty() { String::new() } else { format!("; not loaded: {}", off.join(", ")) },
        if dev_mode() { " [developer mode]" } else { "" }));
    let mut host = HOST.lock().unwrap();
    host.off = off;
    host.resolved = resolved;
    host.refused = refused;
    host.unloaded = unloaded;
}

/// Whether aLogs has plug-in `id` and loads it (plugins.rs: the plug-in list, the button over the game, the sidebar).
pub fn present(id: &str) -> bool {
    !STARTED.load(Ordering::SeqCst) || current(id).is_some()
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

/// The plug-ins running now that sync with the player's checklist on the site (checklist.rs).
pub fn with_checklist() -> Vec<String> {
    let host = HOST.lock().unwrap();
    host.resolved.iter().filter(|r| r.manifest.checklist && host.procs.contains_key(&r.manifest.id)).map(|r| r.manifest.id.clone()).collect()
}

/// Swaps in an update downloaded earlier that waited for a newer aLogs, now that this one is new enough.
fn promote_pending() {
    for id in subdirs(&plugins_dir()) {
        let home = plugins_dir().join(&id);
        let Ok(text) = fs::read_to_string(home.join("pending.json")) else { continue };
        let Some(version) = serde_json::from_str::<Value>(&text).ok().and_then(|v| v["version"].as_str().map(str::to_string)) else { continue };
        let min = package::manifest_in(&home.join(format!("{version}.zip"))).ok().and_then(|m| m.min_alogs).unwrap_or_default();
        if alogs_plugins::alogs_at_least(alogs_version(), &min) {
            let _ = installed::set_current(&home, &version, false);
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
    seed_from_installer();
    promote_pending();
    // versions an update left because a program still ran from their folder go now (nothing of ours runs yet)
    for id in subdirs(&plugins_dir()) {
        let home = plugins_dir().join(&id);
        let Some(now) = installed::current_version(&home) else { continue };
        let waiting = HOST.lock().unwrap().pending.get(&id).map(|(v, _)| v.clone());
        let mut keep = vec![now.as_str()];
        keep.extend(waiting.as_deref());
        for kept in tidy_in(&home, &keep) {
            crate::app_log(&format!("plug-ins: {id} {kept} still in use (its folder is kept)"));
        }
    }
    resolve();
    STARTED.store(true, Ordering::SeqCst);
    crate::overlay_button::settle_paused();
    let app = app.clone();
    let auto_app = app.clone();
    std::thread::spawn(move || loop {
        refresh_list(&app, true);
        std::thread::sleep(CHECK_EVERY);
    });
    std::thread::spawn(move || loop {
        std::thread::sleep(AUTO_EVERY);
        auto_tick(&auto_app);
    });
}

/// Fetches the list again (and each approved plug-in's latest release); what runs is worked out again and the window
/// told. Not `forced` (a page opened): skipped when the last check is under CHECK_GAP_MS old.
fn refresh_list(app: &AppHandle, forced: bool) {
    let last = LAST_CHECK.load(Ordering::SeqCst);
    if !forced && now_ms().saturating_sub(last) < CHECK_GAP_MS {
        return;
    }
    LAST_CHECK.store(now_ms(), Ordering::SeqCst);
    // an auto update that failed is tried again after each check
    HOST.lock().unwrap().auto_failed.clear();
    match check_list() {
        Ok(list) => {
            let changed = HOST.lock().unwrap().list.as_ref() != Some(&list);
            {
                let mut host = HOST.lock().unwrap();
                host.list = Some(list.clone());
                host.list_error = None;
            }
            if changed {
                let said: Vec<String> = list.plugins.iter().map(|p| format!("{} ({})", p.id, p.repo.as_deref().unwrap_or(&p.version))).collect();
                crate::app_log(&format!("plug-ins: approved list of {} ({})", list.issued, said.join(", ")));
                resolve();
            }
            refresh_releases(&list);
        }
        Err(why) => {
            crate::app_log(&format!("plug-ins: the approved list wasn't read ({why})"));
            HOST.lock().unwrap().list_error = Some(why);
        }
    }
    let _ = app.emit("plugins-changed", ());
}

/// When GitHub said to wait, from its answer: Retry-After (seconds), else x-ratelimit-reset (unix seconds) when
/// x-ratelimit-remaining is 0. Unix milliseconds to wait until.
fn github_wait(status: u16, retry_after: Option<&str>, remaining: Option<&str>, reset: Option<&str>, now: u64) -> Option<u64> {
    if let Some(s) = retry_after.and_then(|s| s.trim().parse::<u64>().ok()) {
        return Some(now + s * 1000);
    }
    if remaining.is_some_and(|r| r.trim() == "0") || status == 429 {
        let reset = reset.and_then(|r| r.trim().parse::<u64>().ok()).map(|s| s * 1000);
        return Some(reset.filter(|r| *r > now).unwrap_or(now + 60_000));
    }
    None
}

/// A repository's latest GitHub release (the unauthenticated API: 60 requests an hour per address). Kept with its ETag
/// in plugins\github-cache.json and asked again with If-None-Match, so an unchanged release costs GitHub a 304 (which
/// doesn't count against the limit); asked at every check (CHECK_EVERY, page opens). When GitHub says to wait
/// (Retry-After, or the limit used up) nothing is asked until then. Offline, limited or waiting: the copy kept last time.
fn github_latest(repo: &str) -> Result<Value, String> {
    github_json(repo, &format!("https://api.github.com/repos/{repo}/releases/latest"))
}

/// A repository with no release (GitHub's 404) isn't asked about again for this long: an org's other repositories (the
/// site, aLogs itself) would otherwise cost a request each at every check.
const GITHUB_NONE_MS: u64 = 60 * 60 * 1000;

/// GitHub's answer at `url` (the unauthenticated API), kept in plugins\github-cache.json under `key` with its ETag;
/// github_latest says how. ("release" in the cache is the answer, whatever it is: an org's repositories too.)
fn github_json(key: &str, url: &str) -> Result<Value, String> {
    let cache_file = plugins_dir().join("github-cache.json");
    let mut cache: Map<String, Value> = fs::read_to_string(&cache_file).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
    let kept = cache.get(key).cloned();
    if kept.as_ref().and_then(|k| k["wait_until"].as_u64()).is_some_and(|w| now_ms() < w) {
        return kept.map(|k| k["release"].clone()).filter(|r| !r.is_null()).ok_or_else(|| "GitHub asked to wait".into());
    }
    if kept.as_ref().and_then(|k| k["none_until"].as_u64()).is_some_and(|w| now_ms() < w) {
        return Err("none (GitHub said so within the hour)".into());
    }
    let repo = key;
    let mut request = ureq::get(url).set("accept", "application/vnd.github+json").set("x-github-api-version", "2022-11-28")
        .set("user-agent", &format!("aLogs/{}", alogs_version())).timeout(Duration::from_secs(20));
    if let Some(etag) = kept.as_ref().and_then(|k| k["etag"].as_str()) {
        request = request.set("if-none-match", etag);
    }
    match request.call() {
        Ok(response) if response.status() == 304 => kept.map(|k| k["release"].clone()).ok_or_else(|| "304 with nothing kept".into()),
        Ok(response) => {
            let etag = response.header("etag").map(str::to_string);
            let release: Value = serde_json::from_reader(std::io::Read::take(response.into_reader(), 1 << 22)).map_err(|e| e.to_string())?;
            cache.insert(repo.to_string(), json!({ "etag": etag, "release": release }));
            let _ = write_atomic(&cache_file, Value::Object(cache).to_string().as_bytes());
            Ok(release)
        }
        Err(e) => {
            // GitHub says to wait: nothing is asked of it until then
            if let ureq::Error::Status(status, response) = &e {
                if let Some(until) = github_wait(*status, response.header("retry-after"), response.header("x-ratelimit-remaining"),
                    response.header("x-ratelimit-reset"), now_ms())
                {
                    let mut entry = kept.clone().unwrap_or_else(|| json!({ "release": null }));
                    entry["wait_until"] = json!(until);
                    cache.insert(repo.to_string(), entry);
                    let _ = write_atomic(&cache_file, Value::Object(cache).to_string().as_bytes());
                    crate::app_log(&format!("plug-ins: GitHub asks aLogs to wait {} s before asking about {repo} again", until.saturating_sub(now_ms()) / 1000));
                } else if *status == 404 && kept.as_ref().is_none_or(|k| k["release"].is_null()) {
                    // no release there (yet): not asked again within the hour
                    cache.insert(repo.to_string(), json!({ "release": null, "none_until": now_ms() + GITHUB_NONE_MS }));
                    let _ = write_atomic(&cache_file, Value::Object(cache).to_string().as_bytes());
                    return Err("none".into());
                }
            }
            match kept.map(|k| k["release"].clone()).filter(|r| !r.is_null()) {
                Some(release) => {
                    crate::app_log(&format!("plug-ins: {repo}'s releases weren't read ({e}); the copy kept last time is used"));
                    Ok(release)
                }
                None => Err(e.to_string()),
            }
        }
    }
}

/// The release of a plug-in on the list that aLogs offers (owner, 11 Dec 2026: approval is per plug-in): the latest
/// release of its approved repository when GitHub's answer passes (crate alogs_plugins::release), else the version the
/// list pins; never a blocked version. Whichever is newer of the two that pass.
fn offered(list: &ApprovedList, entry: &Approved) -> Option<Release> {
    let pinned = Release::pinned(entry);
    let mut best = alogs_plugins::release::approved_by(list, &entry.id, &pinned).ok().map(|()| pinned);
    if let Some(repo) = &entry.repo {
        match github_latest(repo).and_then(|r| Release::from_github(repo, &entry.id, &r)) {
            Ok(latest) => match alogs_plugins::release::approved_by(list, &entry.id, &latest) {
                Ok(()) if best.as_ref().is_none_or(|b| alogs_plugins::newer(&latest.version, &b.version)) => best = Some(latest),
                Ok(()) => {}
                Err(why) => crate::app_log(&format!("plug-ins: {} {} isn't offered ({why})", entry.id, latest.version)),
            },
            Err(why) => crate::app_log(&format!("plug-ins: {}'s latest release isn't taken ({why})", entry.id)),
        }
    }
    best
}

/// The most repositories of one org whose releases are asked about at a check (GitHub allows 60 requests an hour without
/// signing in; an unchanged answer costs none).
const ORG_REPOS_MAX: usize = 50;

/// The plug-ins an approved org's repositories publish (owner, 21 Dec 2026: every plug-in under AniiLogs is approved),
/// from each org's repository list (`repos`: org -> GitHub's /orgs/<org>/repos answer) and each repository's latest
/// release (`latest`). A repository counts when GitHub says the org owns it (its owner and full name, compared but for
/// case; never a fork or a moved repository elsewhere), it is public, enabled and no template (the plug-in template's
/// "example" isn't a plug-in), and no listed plug-in's repository (those come from their entry). Its latest release
/// counts when it carries one plug-in (`<id>-<version>.zip`, read as a listed plug-in's) the signed list approves by the
/// org line: never an id the list names, never a withdrawn version. An id two repositories publish is offered by neither.
fn org_offers(list: &ApprovedList, repos: &[(String, Value)], latest: &mut dyn FnMut(&str) -> Option<Value>) -> Vec<(String, Release)> {
    let listed_repo = |full: &str| list.plugins.iter().any(|p| p.repo.as_deref().is_some_and(|r| r.eq_ignore_ascii_case(full)));
    let mut found: Vec<(String, Release)> = Vec::new();
    for (org, answer) in repos {
        let mut asked = 0;
        for r in answer.as_array().into_iter().flatten() {
            let (Some(full), Some(owner)) = (r["full_name"].as_str(), r["owner"]["login"].as_str()) else { continue };
            let owned = owner.eq_ignore_ascii_case(org) && list.org_of(full).is_some_and(|o| o.eq_ignore_ascii_case(org))
                && approved::split_repo(full).is_some_and(|(o, _)| o.eq_ignore_ascii_case(owner));
            if !owned || r["private"] == true || r["disabled"] == true || r["is_template"] == true || listed_repo(full) {
                continue;
            }
            if asked == ORG_REPOS_MAX {
                crate::app_log(&format!("plug-ins: {org} has more than {ORG_REPOS_MAX} repositories; the rest aren't looked at"));
                break;
            }
            asked += 1;
            let Some(release) = latest(full) else { continue };
            let Some((id, rel)) = Release::plugin_in(full, &release) else { continue };
            if list.get(&id).is_some() {
                crate::app_log(&format!("plug-ins: {full} publishes {id}, which the list approves from its own repository only (not taken)"));
                continue;
            }
            match alogs_plugins::release::approved_by(list, &id, &rel) {
                Ok(()) => found.push((id, rel)),
                Err(why) => crate::app_log(&format!("plug-ins: {full}'s {id} {} isn't offered ({why})", rel.version)),
            }
        }
    }
    let twice: BTreeSet<String> = found.iter().filter(|(id, _)| found.iter().filter(|(o, _)| o == id).count() > 1).map(|(id, _)| id.clone()).collect();
    for id in &twice {
        let from: Vec<&str> = found.iter().filter(|(o, _)| o == id).map(|(_, r)| r.repo.as_str()).collect();
        crate::app_log(&format!("plug-ins: {id} is published by {} (none is offered)", from.join(" and ")));
    }
    found.retain(|(id, _)| !twice.contains(id));
    found
}

/// What an org's plug-in is called and the aLogs it needs: its plugin.json at the release's tag (GitHub's raw files,
/// kept in github-cache.json per tag), else the repository's name. Shown before it is installed; once downloaded, the
/// zip's own plugin.json is checked as for every plug-in.
fn describe(id: &str, release: &Release) -> Approved {
    let key = format!("plugin.json:{}@{}", release.repo, release.tag);
    let cache_file = plugins_dir().join("github-cache.json");
    let mut cache: Map<String, Value> = fs::read_to_string(&cache_file).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
    let manifest = match cache.get(&key).map(|k| k["release"].clone()) {
        Some(m) => m,
        None => {
            let url = format!("https://raw.githubusercontent.com/{}/{}/plugin.json", release.repo, release.tag);
            let got = fetch(&url, 64 * 1024).ok().and_then(|b| serde_json::from_slice::<Value>(&b).ok()).unwrap_or(Value::Null);
            cache.insert(key, json!({ "release": got }));
            let _ = write_atomic(&cache_file, Value::Object(cache).to_string().as_bytes());
            got
        }
    };
    let repo_name = approved::split_repo(&release.repo).map_or(id, |(_, name)| name);
    let name = manifest["name"].as_str().map(str::trim).filter(|n| !n.is_empty() && n.chars().count() <= 40).unwrap_or(repo_name);
    let min_alogs = manifest["min_alogs"].as_str().filter(|v| semver::Version::parse(v).is_ok()).unwrap_or("");
    Approved {
        id: id.to_string(), name: name.to_string(), version: release.version.clone(), min_alogs: min_alogs.to_string(),
        url: release.url.clone(), sha256: release.sha256.clone(), size: release.size, repo: Some(release.repo.clone()), blocked_versions: vec![],
    }
}

/// Works out each approved plug-in's offered release (the window's "Update available", Install): the listed ones', then
/// those of the approved orgs' repositories.
fn refresh_releases(list: &ApprovedList) {
    let mut offered: HashMap<String, Release> = list.plugins.iter().filter_map(|e| offered(list, e).map(|r| (e.id.clone(), r))).collect();
    let repos: Vec<(String, Value)> = list.orgs.iter().filter_map(|org| {
        match github_json(&format!("org:{org}"), &format!("https://api.github.com/orgs/{org}/repos?per_page=100&type=public")) {
            Ok(answer) => Some((org.clone(), answer)),
            Err(why) => {
                crate::app_log(&format!("plug-ins: {org}'s repositories weren't read ({why})"));
                None
            }
        }
    }).collect();
    let mut by_org = HashMap::new();
    for (id, release) in org_offers(list, &repos, &mut |repo| github_latest(repo).ok()) {
        by_org.insert(id.clone(), describe(&id, &release));
        offered.insert(id, release);
    }
    let said: Vec<String> = offered.iter().map(|(id, r)| format!("{id} {}{}", r.version,
        if by_org.contains_key(id) { format!(" ({}, by its org)", r.repo) } else { String::new() })).collect();
    crate::app_log(&format!("plug-ins: offered {}", if said.is_empty() { "nothing".into() } else { said.join(", ") }));
    let mut host = HOST.lock().unwrap();
    host.releases = offered;
    host.by_org = by_org;
}

/// A plug-in's entry: the list's own, or (shown only, never what approves it) what an approved org's repository says of
/// it. The approval itself is always alogs_plugins::release::approved_by with the signed list.
fn entry_of(host: &Host, id: &str) -> Option<Approved> {
    host.list.as_ref().and_then(|l| l.get(id)).or_else(|| host.by_org.get(id)).cloned()
}

/// A plug-in's GitHub repository (its Git Source link, its patch notes): its offered release's, else its approved entry's.
fn repo_of(host: &Host, id: &str) -> Option<String> {
    host.releases.get(id).map(|r| r.repo.clone()).or_else(|| entry_of(host, id).and_then(|e| e.repo))
}

/// A plug-in's release, downloaded: checked against it and the signed list, unpacked and kept with both.
fn download(id: &str, release: &Release) -> Result<(), String> {
    let set = |step: &'static str| { HOST.lock().unwrap().busy.insert(id.to_string(), step); };
    set("downloading");
    let bytes = fetch(&release.url, package::MAX_SIZE).map_err(|e| alogs_i18n::tf("plugins.error.download", &[("error", &e)]))?;
    set("checking");
    // the signed list that approved it, kept with it: checked again each time it is about to run
    let cached = plugins_dir().join("approved.json");
    let (list_bytes, sig) = (fs::read(&cached).map_err(|e| e.to_string())?, fs::read_to_string(sig_path(&cached)).map_err(|e| e.to_string())?);
    installed::install(&plugins_dir().join(id), id, release, &bytes, &list_bytes, &sig, &pubkey()).map_err(|r| {
        if r == Refusal::Checksum {
            crate::app_log(&format!("plug-ins: {id} {}: the download isn't what its release names (not installed)", release.version));
        }
        refusal(r)
    })
}

/// Plug-ins being swapped: nothing starts them meanwhile (a start would run the old version again).
static SWAPPING: Mutex<Vec<String>> = Mutex::new(Vec::new());

/// Whether a plug-in is being swapped (sanctum::ensure and ensure start nothing of it until it's done).
pub fn swapping(id: &str) -> bool {
    SWAPPING.lock().unwrap().iter().any(|s| s == id)
}

/// How long a swap waits for the elevated session's Sanctum Helper to end (asked to quit; the broker ends it 3 s after
/// it's no longer wanted, and says so in its state file every half second).
const ELEVATED_STOP_WAIT: Duration = Duration::from_secs(15);

/// Stops every running copy of a plug-in (to swap it); the next look (ensure) starts the new one. Sanctum Helper may
/// also run elevated, started by the elevated session's broker (the game runs as administrator): it is asked to quit
/// and no longer asked of the broker, which ends it if it doesn't. Before 11 Dec only a copy aLogs started itself was
/// stopped, so an elevated one kept running from the old version's folder.
fn stop(app: &AppHandle, id: &str) {
    if id == "sanctum" {
        crate::sanctum::stop_normal(app);
        if crate::elevated_session::sanctum_wanted() || crate::elevated_session::sanctum_running() {
            crate::sanctum::quit_hosted();
            crate::elevated_session::want_sanctum(None);
            let since = std::time::Instant::now();
            while crate::elevated_session::sanctum_running() && since.elapsed() < ELEVATED_STOP_WAIT {
                std::thread::sleep(Duration::from_millis(250));
            }
            crate::app_log(&if crate::elevated_session::sanctum_running() {
                format!("plug-ins: sanctum: the elevated session's copy still runs after {} s (its folder is kept)", ELEVATED_STOP_WAIT.as_secs())
            } else {
                "plug-ins: sanctum: the elevated session's copy stopped (for the swap)".to_string()
            });
        }
        return;
    }
    let child = HOST.lock().unwrap().procs.remove(id);
    if let Some(mut child) = child {
        stop_child(id, &mut child);
    }
}

/// The versions of a plug-in that aren't the one named: their folders, downloads and lists go.
fn tidy(id: &str, keep: &str) {
    for kept in tidy_in(&plugins_dir().join(id), &[keep]) {
        crate::app_log(&format!("plug-ins: {id} {kept} kept for now (a program still runs from its folder; removed at a later start)"));
    }
}

/// `tidy` in a plug-in's folder; the versions kept because a program still runs from their folder. Removing one in
/// use took the files the running copy still loads (an elevated Sanctum Helper that an update couldn't stop lost its
/// map pictures, 11 Dec: Windows keeps only the running program's own file); it goes at a later tidy instead.
fn tidy_in(home: &Path, keep: &[&str]) -> Vec<String> {
    let mut kept = Vec::new();
    for entry in fs::read_dir(home).into_iter().flatten().flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        let version = name.trim_end_matches(".sig").trim_end_matches(".approved.json").trim_end_matches(".release.json")
            .trim_end_matches(".zip").trim_end_matches(".new");
        if semver::Version::parse(version).is_err() || keep.contains(&version) {
            continue;
        }
        let path = entry.path();
        if !path.is_dir() {
            let _ = fs::remove_file(&path);
        } else if runs_from(&path) {
            kept.push(version.to_string());
        } else {
            let _ = fs::remove_dir_all(&path);
        }
    }
    kept
}

/// Whether a running program's file is in this folder (or below it), whoever started it: one running as administrator
/// is seen too (its path needs only limited query rights).
fn runs_from(dir: &Path) -> bool {
    use windows_sys::Win32::Foundation::{CloseHandle, INVALID_HANDLE_VALUE};
    use windows_sys::Win32::System::Diagnostics::ToolHelp::{CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W, TH32CS_SNAPPROCESS};
    use windows_sys::Win32::System::Threading::{OpenProcess, QueryFullProcessImageNameW, PROCESS_QUERY_LIMITED_INFORMATION};
    let folder = |p: &Path| {
        let p = fs::canonicalize(p).unwrap_or_else(|_| p.to_path_buf()).to_string_lossy().to_lowercase();
        p.trim_start_matches(r"\\?\").trim_end_matches('\\').to_string()
    };
    let dir = folder(dir);
    let snap = unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) };
    if snap == INVALID_HANDLE_VALUE {
        return true;   // not known: kept, to be safe
    }
    let mut found = false;
    let mut entry = PROCESSENTRY32W { dwSize: std::mem::size_of::<PROCESSENTRY32W>() as u32, ..Default::default() };
    let mut more = unsafe { Process32FirstW(snap, &mut entry) } != 0;
    while more && !found {
        let h = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, entry.th32ProcessID) };
        if !h.is_null() {
            let mut buf = [0u16; 1024];
            let mut len = buf.len() as u32;
            if unsafe { QueryFullProcessImageNameW(h, 0, buf.as_mut_ptr(), &mut len) } != 0 {
                // both sides in their long, final form: a folder named in its short 8.3 form (a temp folder under
                // C:\Users\RUNNER~1, say) names the same place differently
                let exe = PathBuf::from(String::from_utf16_lossy(&buf[..len as usize]));
                let inside = |exe: &str| exe.strip_prefix(&dir).is_some_and(|rest| rest.starts_with('\\'));
                found = inside(&exe.to_string_lossy().to_lowercase()) || inside(&folder(&exe));
            }
            unsafe { CloseHandle(h) };
        }
        more = unsafe { Process32NextW(snap, &mut entry) } != 0;
    }
    unsafe { CloseHandle(snap) };
    found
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
    let entry = {
        let host = HOST.lock().unwrap();
        host.list.as_ref().ok_or_else(|| alogs_i18n::t("plugins.error.no_list"))?;
        entry_of(&host, id).ok_or_else(|| alogs_i18n::t("plugins.error.not_listed"))?
    };
    let release = HOST.lock().unwrap().releases.get(id).cloned().ok_or_else(|| alogs_i18n::t("plugins.error.not_listed"))?;
    let now = current(id);
    if now.as_ref().is_some_and(|r| r.source == Source::Dev) {
        return Err(alogs_i18n::t("plugins.error.dev_copy"));
    }
    if now.as_ref().is_some_and(|r| !alogs_plugins::newer(&release.version, r.version())) {
        return Err(alogs_i18n::t("plugins.error.up_to_date"));
    }
    HOST.lock().unwrap().errors.remove(id);
    let result = download(id, &release);
    HOST.lock().unwrap().busy.remove(id);
    if let Err(why) = result {
        HOST.lock().unwrap().errors.insert(id.to_string(), why.clone());
        crate::app_log(&format!("plug-ins: {id} {} not installed ({why})", release.version));
        return Err(why);
    }
    // the plug-in's lowest aLogs: the list's, or its own plugin.json's if higher
    let own_min = package::manifest_in(&plugins_dir().join(id).join(format!("{}.zip", release.version))).ok().and_then(|m| m.min_alogs).unwrap_or_default();
    let min = if alogs_plugins::newer(&own_min, &entry.min_alogs) { own_min } else { entry.min_alogs.clone() };
    if !alogs_plugins::alogs_at_least(alogs_version(), &min) {
        write_atomic(&plugins_dir().join(id).join("pending.json"), json!({ "version": release.version }).to_string().as_bytes())?;
        HOST.lock().unwrap().pending.insert(id.to_string(), (release.version.clone(), min.clone()));
        crate::app_log(&format!("plug-ins: {id} {} downloaded; it needs aLogs {min} (swapped in once aLogs is updated)", release.version));
        return Ok(Got::Waits(min));
    }
    Ok(Got::Ready(release.version, now))
}

/// Makes a downloaded version the one that runs (its program stopped first), and drops the others.
fn swap(id: &str, version: &str, was: Option<Resolved>) -> Result<(), String> {
    let home = plugins_dir().join(id);
    installed::set_current(&home, version, false).map_err(refusal)?;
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
            SWAPPING.lock().unwrap().push(id.to_string());
            stop(app, id);
            let swapped = swap(id, &version, was);
            SWAPPING.lock().unwrap().retain(|s| s != id);
            swapped?;
            crate::sanctum::ensure(app, &crate::read_settings());
            let _ = app.emit("plugins-changed", ());
            Ok(json!({ "installed": version }))
        }
    }
}

// ---------------------------------------------------------------- auto update (owner, 14 Dec 2026)

/// General Settings › Plug-ins › "Auto update" on a plug-in's row (`/plugins/<id>/auto_update`, off unless ticked).
pub fn auto_update_on(id: &str, settings: &Value) -> bool {
    settings.pointer(&format!("/plugins/{id}/auto_update")).and_then(Value::as_bool) == Some(true)
}

/// The version a plug-in that runs would update to by itself now: "Auto update" ticked, an approved release newer than
/// what runs, one this aLogs is new enough for, nothing under way or waiting for a newer aLogs, and not the version that
/// failed since the last check. Never a developer copy.
fn auto_candidate(host: &Host, r: &Resolved, settings: &Value) -> Option<String> {
    let id = &r.manifest.id;
    if r.source == Source::Dev || !auto_update_on(id, settings) || host.busy.contains_key(id) || host.pending.contains_key(id) {
        return None;
    }
    let offered = host.releases.get(id)?.version.clone();
    let entry = entry_of(host, id)?;
    (alogs_plugins::newer(&offered, r.version())
        && alogs_plugins::alogs_at_least(alogs_version(), &entry.min_alogs)
        && host.auto_failed.get(id) != Some(&offered))
        .then_some(offered)
}

/// Is the player in a run (a plug-in isn't restarted then): the meter's status.json says so (`in_run`: a fight, an
/// Interlink or Sim scene, an Egg Heist match, a result being read; or a fight as `fight_in` reads it), or Sanctum
/// Helper's says a Sanctum run is on (`inRun`). Only fresh files count (the meter's within 10 s, Sanctum Helper's within
/// 5 s): with the game closed neither writes, and the update goes ahead. Or the game's Player.log says the area you're
/// in is on a dungeon server (`log`, network::log_in_run: an Egg Heist match and its Sanctum, Interlink, the Sim), which
/// works with the meter off too; None (the game closed, no log, no area named yet) leaves it to the other two. Any of the
/// three saying so is enough.
pub(crate) fn in_run(meter: &Value, sanctum: &Value, log: Option<bool>, now_ms: u64) -> bool {
    let now_s = now_ms as f64 / 1000.0;
    let meter_fresh = meter.get("time").and_then(Value::as_f64).is_some_and(|t| (now_s - t).abs() < 10.0);
    let sanctum_fresh = sanctum.get("time").and_then(Value::as_f64).is_some_and(|t| (now_ms as f64 - t).abs() < 5000.0);
    log == Some(true)
        || (meter_fresh && meter.get("in_run").and_then(Value::as_bool) == Some(true))
        || crate::fight_in(meter, now_s)
        || (sanctum_fresh && sanctum.get("inRun").and_then(Value::as_bool) == Some(true))
}

fn run_on() -> bool {
    in_run(&crate::read_json(&crate::data_dir().join("status.json")),
        &crate::read_json(&crate::sanctum::sh_dir().join("hosted").join("status.json")), crate::network::log_in_run(), now_ms())
}

/// Every AUTO_EVERY: each plug-in with "Auto update" ticked and an approved update does what its Update button does
/// (download, check against the signed list, install, restart the plug-in; never aLogs), once the player is between
/// runs or the game is closed. Then a notice on the game ("Sanctum Helper updated to 1.0.13") and in the window. One
/// that fails keeps the version it had and says why on its row.
fn auto_tick(app: &AppHandle) {
    let settings = crate::read_settings();
    let due: Vec<(String, String, String)> = {
        let host = HOST.lock().unwrap();
        host.resolved.iter().filter_map(|r| auto_candidate(&host, r, &settings).map(|v| (r.manifest.id.clone(), r.manifest.name.clone(), v))).collect()
    };
    if due.is_empty() {
        let mut host = HOST.lock().unwrap();
        if !host.auto_waiting.is_empty() {
            host.auto_waiting.clear();
            drop(host);
            let _ = app.emit("plugins-changed", ());
        }
        return;
    }
    if run_on() {
        let mut said = false;
        for (id, _, version) in &due {
            if HOST.lock().unwrap().auto_waiting.insert(id.clone(), version.clone()).as_ref() != Some(version) {
                crate::app_log(&format!("plug-ins: {id} {version}: auto update waits until the run is over"));
                said = true;
            }
        }
        if said {
            let _ = app.emit("plugins-changed", ());
        }
        return;
    }
    for (id, name, version) in due {
        let was = current(&id).map(|r| r.version().to_string()).unwrap_or_default();
        HOST.lock().unwrap().auto_waiting.remove(&id);
        crate::app_log(&format!("plug-ins: {id} {version}: auto update (between runs)"));
        match update_blocking(app, &id) {
            Ok(done) if done["installed"].is_string() => {
                HOST.lock().unwrap().auto_done.insert(id.clone(), version.clone());
                let head = alogs_i18n::tf("plugins.auto.done", &[("name", &name), ("version", &version)]);
                crate::overlay_button::game_notice(&head, "", "#5cd18b", "plugin-update");
                let _ = app.emit("plugin-auto-updated", json!({ "id": id, "name": name, "version": version }));
            }
            Ok(done) => crate::app_log(&format!("plug-ins: {id} {version}: downloaded, it waits for aLogs {}", done["needsAlogs"].as_str().unwrap_or("?"))),
            Err(why) => {
                crate::app_log(&format!("plug-ins: {id} {version}: auto update failed, {was} kept ({why})"));
                let mut host = HOST.lock().unwrap();
                host.auto_failed.insert(id.clone(), version.clone());
                host.errors.insert(id.clone(), alogs_i18n::tf("plugins.auto.failed", &[("version", &version), ("kept", &was), ("error", &why)]));
            }
        }
        let _ = app.emit("plugins-changed", ());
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

/// How long a "page" plug-in's program keeps running after the player left its page (a quick look elsewhere doesn't
/// restart it).
pub const PAGE_GRACE_MS: u64 = 60_000;

/// Whether the player is on a plug-in's page in aLogs: open now, left under PAGE_GRACE_MS ago, or neither.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PageUse {
    Open,
    JustLeft,
    Away,
}

/// The page the player has open in aLogs (the window's sidebar, `plugin_viewing`), and the one they left last and when.
#[derive(Default)]
struct Viewing {
    open: Option<String>,
    left: Option<(String, u64)>,
}
static VIEWING: LazyLock<Mutex<Viewing>> = LazyLock::new(|| Mutex::new(Viewing::default()));

fn page_use(id: &str) -> PageUse {
    let v = VIEWING.lock().unwrap();
    if v.open.as_deref() == Some(id) {
        PageUse::Open
    } else if v.left.as_ref().is_some_and(|(left, at)| left == id && now_ms().saturating_sub(*at) < PAGE_GRACE_MS) {
        PageUse::JustLeft
    } else {
        PageUse::Away
    }
}

/// The window says which page is open (`id`: a plug-in's, or null for any other page): a "page" plug-in starts or
/// stops by it at once.
#[tauri::command]
pub fn plugin_viewing(app: AppHandle, id: Option<String>) {
    {
        let mut v = VIEWING.lock().unwrap();
        if v.open == id {
            return;
        }
        if let Some(was) = v.open.take() {
            v.left = Some((was, now_ms()));
        }
        v.open = id;
    }
    crate::sanctum::ensure(&app, &crate::read_settings());
}

/// Whether a plug-in's program should run (`starting`: to start it now; else to keep it running), its switch being on:
/// "game" starts while the game's window is there and keeps through the minute's grace after it goes; "page" starts
/// when its page is opened and keeps for PAGE_GRACE_MS after the player leaves it; "always" runs whenever aLogs does.
pub fn should_run(runs: Runs, phase: crate::game_gate::Phase, page: PageUse, starting: bool) -> bool {
    match runs {
        Runs::Always => true,
        Runs::Game if starting => phase == crate::game_gate::Phase::Playing,
        Runs::Game => phase.helpers(),
        Runs::Page if starting => page == PageUse::Open,
        Runs::Page => page != PageUse::Away,
    }
}

/// Starts and stops the plug-ins of their own besides Sanctum Helper, while their switch is on, when their plugin.json
/// `runs` says (should_run): with the game, while their page is open, or the whole time aLogs runs. Called from
/// sanctum::ensure, at each look for the game, each change of settings and each change of page.
pub fn ensure(settings: &Value) {
    // a plug-in loaded or unloaded (General Settings › Plug-ins): worked out again (one turned off stops below), and the
    // window told, so its sidebar entry, page and tab come or go without a restart
    let off_now: Vec<String> = {
        let host = HOST.lock().unwrap();
        let mut ids: Vec<String> = host.resolved.iter().chain(&host.unloaded).map(|r| r.manifest.id.clone()).collect();
        ids.sort();
        ids.into_iter().filter(|id| !loaded(id, settings)).collect()
    };
    if off_now != HOST.lock().unwrap().off {
        resolve();
        if let Some(app) = APP.get() {
            let _ = app.emit("plugins-changed", ());
        }
    }
    let phase = crate::game_gate::phase();
    let wanted: Vec<Resolved> = others();
    let mut to_stop = Vec::new();
    let mut to_start = Vec::new();
    {
        let mut host = HOST.lock().unwrap();
        // gone, or no longer to run
        let ids: Vec<String> = host.procs.keys().cloned().collect();
        for id in ids {
            let keep = wanted.iter().find(|r| r.manifest.id == id).is_some_and(|r| is_on(&r.manifest, settings) && should_run(r.manifest.runs, phase, page_use(&id), false));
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
            if host.procs.contains_key(id) || swapping(id) || !is_on(&r.manifest, settings) || !should_run(r.manifest.runs, phase, page_use(id), true) {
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
            .env("ALOGS_PLUGIN_DATA", &data).current_dir(&r.dir).creation_flags(NO_WINDOW)
            .env("ALOGS_DIAGNOSTICS", tell_diagnostics(&data, settings));   // and live, as the player changes it: its hosted\diagnostics.json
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
    crate::overlay_button::settle_full_pages();
    let host = HOST.lock().unwrap();
    let settings = crate::read_settings();
    let list = host.list.as_ref();
    let shown = |r: &Resolved| -> Value {
        let id = &r.manifest.id;
        let entry = entry_of(&host, id);
        // the offered release: the repository's latest that passes, or the version the list pins (refresh_releases)
        let latest = host.releases.get(id).map(|rel| rel.version.clone());
        let update = r.source != Source::Dev && latest.as_deref().is_some_and(|v| alogs_plugins::newer(v, r.version()));
        let pending = host.pending.get(id);
        let file = |f: &Option<String>| f.as_ref().filter(|f| f.ends_with(".html")).map(|f| r.dir.join(f).to_string_lossy().into_owned());
        json!({
            "id": id, "name": r.manifest.name, "version": r.version(), "source": r.source.name(),
            "latest": latest, "update": update,
            "needsAlogs": entry.as_ref().filter(|e| update && !alogs_plugins::alogs_at_least(alogs_version(), &e.min_alogs)).map(|e| e.min_alogs.clone())
                .or_else(|| pending.map(|p| p.1.clone())),
            "waiting": pending.map(|p| p.0.clone()),
            "busy": host.busy.get(id), "error": host.errors.get(id),
            // Auto update: ticked or not (never for a developer copy), the version waiting for the run to end, the one
            // installed by itself since aLogs started
            "auto": (r.source != Source::Dev).then(|| auto_update_on(id, &settings)),
            "autoWaiting": host.auto_waiting.get(id), "autoDone": host.auto_done.get(id),
            "page": r.manifest.page, "pageFile": if r.manifest.own_page() { file(&Some(r.manifest.page.clone())) } else { None },
            "settingsFile": file(&r.manifest.settings),
            "icon": icon_url(r), "about": r.manifest.about, "features": r.manifest.shown_features(), "switch": r.manifest.switch(),
            "on": is_on(&r.manifest, &settings), "running": host.procs.contains_key(id),
            "builtInPage": !r.manifest.own_page(),
            "sidebar": r.manifest.in_sidebar(), "fullPage": r.manifest.full_page,
            "repo": repo_of(&host, id),
        })
    };
    let running: Vec<Value> = host.resolved.iter().map(shown).collect();
    // found but not loaded: no badge anywhere but the Plug-ins tab, which says when a newer approved one exists
    let unloaded: Vec<Value> = host.unloaded.iter().map(|r| json!({ "id": r.manifest.id, "name": r.manifest.name, "version": r.version(),
        "repo": repo_of(&host, &r.manifest.id), "about": r.manifest.about, "features": r.manifest.shown_features(),
        "source": r.source.name(), "latest": host.releases.get(&r.manifest.id).map(|rel| rel.version.clone())
            .filter(|v| r.source != Source::Dev && alogs_plugins::newer(v, r.version())) })).collect();
    // the listed ones, then those approved by their repository's org
    let mut by_org: Vec<&Approved> = host.by_org.values().collect();
    by_org.sort_by(|a, b| a.id.cmp(&b.id));
    let available: Vec<Value> = list.map(|l| l.plugins.iter().chain(by_org)
        .filter(|p| !host.resolved.iter().chain(&host.unloaded).any(|r| r.manifest.id == p.id))
        .filter_map(|p| host.releases.get(&p.id).map(|rel| (p, rel)))
        .map(|(p, rel)| json!({ "id": p.id, "name": p.name, "repo": p.repo, "version": rel.version, "busy": host.busy.get(&p.id), "error": host.errors.get(&p.id),
                         "needsAlogs": (!alogs_plugins::alogs_at_least(alogs_version(), &p.min_alogs)).then(|| p.min_alogs.clone()) }))
        .collect()).unwrap_or_default();
    json!({
        "dev": dev_mode(),
        "devFolder": dev_dir().to_string_lossy(),
        "devLoaded": host.resolved.iter().filter(|r| r.source == Source::Dev).map(|r| r.manifest.name.clone()).collect::<Vec<_>>(),
        "listIssued": list.map(|l| l.issued),
        "listError": host.list_error,
        "plugins": running,
        "unloaded": unloaded,
        "pluginsFolder": plugins_dir().to_string_lossy(),
        "available": available,
        "refused": host.refused.iter().map(|(id, why)| json!({ "id": id, "why": why })).collect::<Vec<_>>(),
    })
}

/// The largest CHANGELOG.md aLogs reads.
const NOTES_MAX: u64 = 256 * 1024;

/// Where a plug-in's patch notes are read: CHANGELOG.md on its repository's main branch, so an update's notes show
/// before it is installed. raw.githubusercontent.com has no part in the API's 60 requests an hour.
fn notes_url(repo: &str) -> Option<String> {
    let (owner, name) = approved::split_repo(repo)?;
    Some(format!("https://raw.githubusercontent.com/{owner}/{name}/HEAD/CHANGELOG.md"))
}

/// A plug-in's patch notes (General Settings › Plug-ins › Patch notes): its CHANGELOG.md as text, which the window
/// parses and shows as plain text. A developer copy shows its own file; any other its repository's, or the file that
/// came with the installed copy when that can't be read. "" when there is none; an error when it couldn't be asked.
#[tauri::command]
pub async fn plugin_notes(id: String) -> Result<String, String> {
    let (repo, dir, dev) = {
        let host = HOST.lock().unwrap();
        let copy = host.resolved.iter().chain(&host.unloaded).find(|r| r.manifest.id == id);
        let repo = repo_of(&host, &id);
        (repo, copy.map(|r| r.dir.clone()), copy.is_some_and(|r| r.source == Source::Dev))
    };
    tauri::async_runtime::spawn_blocking(move || {
        let own = dir.and_then(|d| fetch(&d.join("CHANGELOG.md").to_string_lossy(), NOTES_MAX).ok());
        let text = |b: Vec<u8>| String::from_utf8_lossy(&b).into_owned();
        if dev {
            return Ok(own.map(text).unwrap_or_default());
        }
        let Some(url) = repo.as_deref().and_then(notes_url) else { return Ok(own.map(text).unwrap_or_default()) };
        let answer = ureq::get(&url).set("user-agent", &format!("aLogs/{}", alogs_version())).timeout(Duration::from_secs(15)).call();
        let theirs = match answer {
            Ok(response) => {
                let mut bytes = Vec::new();
                std::io::Read::read_to_end(&mut std::io::Read::take(response.into_reader(), NOTES_MAX), &mut bytes).map(|_| bytes).map_err(|e| e.to_string())
            }
            Err(ureq::Error::Status(404, _)) => return Ok(own.map(text).unwrap_or_default()),   // it has no CHANGELOG.md
            Err(e) => Err(e.to_string()),
        };
        match (theirs, own) {
            (Ok(bytes), _) | (Err(_), Some(bytes)) => Ok(text(bytes)),
            (Err(why), None) => {
                crate::app_log(&format!("plug-ins: {id}'s patch notes weren't read ({why})"));
                Err(why)
            }
        }
    }).await.map_err(|e| e.to_string())?
}

/// General Settings › Plug-ins › Open plug-ins folder (developer mode): %LOCALAPPDATA%\aLogs\plugins in Explorer.
#[tauri::command]
pub fn plugin_open_folder() -> Result<(), String> {
    let _ = fs::create_dir_all(plugins_dir());
    Command::new("explorer").arg(plugins_dir()).spawn().map(|_| ()).map_err(|e| e.to_string())
}

/// Installs or updates a plug-in from the approved list (the sidebar's "Update available", General Settings › Plug-ins).
#[tauri::command]
pub async fn plugin_update(app: AppHandle, id: String) -> Result<Value, String> {
    let _ = app.emit("plugins-changed", ());
    tauri::async_runtime::spawn_blocking(move || update_blocking(&app, &id)).await.map_err(|e| e.to_string())?
}

/// Fetches the approved list and the approved plug-ins' latest releases now: General Settings › Plug-ins › Check now
/// (`forced`), or the Plug-ins tab or a plug-in's page opening (skipped when the last check is under a minute old).
#[tauri::command]
pub async fn plugin_check(app: AppHandle, forced: Option<bool>) -> Value {
    let a = app.clone();
    let forced = forced.unwrap_or(true);
    let _ = tauri::async_runtime::spawn_blocking(move || refresh_list(&a, forced)).await;
    plugin_hosting()
}

/// Whether what a plug-in with the whole page opens is running, for its light in the sidebar. Its program says in
/// hosted\app.json which app that is ({"pid": 1234, "exe": "C:\\...\\app.exe"}, pid 0: none), and Windows whether that one
/// still runs: right too when the program has stopped (a minute after its page is left) and the app hasn't, and after a
/// restart of aLogs. A plug-in without the file: its program itself.
fn app_running(app: Option<&Value>, program: bool) -> bool {
    let Some(app) = app else { return program };
    let pid = app["pid"].as_u64().and_then(|p| u32::try_from(p).ok()).filter(|p| *p != 0);
    match (pid.and_then(image_of), app["exe"].as_str()) {
        (Some(runs), Some(exe)) => same_file(&runs, exe),
        _ => false,
    }
}

/// Whether two paths are one file: Windows names a running program by its real folder, also when it was started through a
/// link to that folder (programs moved to another drive).
fn same_file(a: &str, b: &str) -> bool {
    a.eq_ignore_ascii_case(b) || matches!((fs::canonicalize(a), fs::canonicalize(b)), (Ok(a), Ok(b)) if a == b)
}

/// The file a running program was started from; `None` once it has ended.
fn image_of(pid: u32) -> Option<String> {
    use windows_sys::Win32::Foundation::CloseHandle;
    use windows_sys::Win32::System::Threading::{GetExitCodeProcess, OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION};
    unsafe {
        let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if h.is_null() {
            return None;
        }
        let (mut code, mut buf) = (0u32, vec![0u16; 32 * 1024]);
        let mut n = buf.len() as u32;
        let ok = GetExitCodeProcess(h, &mut code) != 0 && code == 259 // STILL_ACTIVE
            && QueryFullProcessImageNameW(h, PROCESS_NAME_WIN32, buf.as_mut_ptr(), &mut n) != 0;
        CloseHandle(h);
        ok.then(|| String::from_utf16_lossy(&buf[..n as usize]))
    }
}

/// The lights in the sidebar: {id: running} of the plug-ins with the whole page. The window asks every second while it
/// can be seen.
#[tauri::command]
pub fn plugin_lights() -> Value {
    let lit = |r: &Resolved| {
        let id = &r.manifest.id;
        let app = fs::read_to_string(data_of(id).join("hosted").join("app.json")).ok().and_then(|t| serde_json::from_str::<Value>(&t).ok());
        let program = HOST.lock().unwrap().procs.contains_key(id);
        (id.clone(), json!(app_running(app.as_ref(), program)))
    };
    Value::Object(others().iter().filter(|r| r.manifest.full_page).map(lit).collect())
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
        v["sidebar"] = json!(r.manifest.in_sidebar());
        v
    }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use base64::Engine as _;

    /// Diagnostic mode for plug-ins: off without a word from the player, each plug-in is told, and a report takes each
    /// one's logs, settings and state first, then the newest of what it kept, and nothing else of its folder.
    #[test]
    fn a_report_takes_our_plug_ins_files_only_with_diagnostic_mode_on() {
        let (off, on) = (json!({}), json!({ "app": { "diagnostic_mode": true } }));
        assert!(!diagnostic_mode(&off) && !diagnostic_mode(&json!({ "app": { "diagnostic_mode": false } })) && diagnostic_mode(&on));
        assert!(report_files(&off).0.is_empty() && report_files(&off).1.is_empty(), "off: nothing of any plug-in");

        let home = std::env::temp_dir().join(format!("alogs-plugin-report-{}", std::process::id()));
        let _ = fs::remove_dir_all(&home);
        let (sanctum, outings) = (home.join("sanctum"), home.join("outings"));
        for (settings, said, file) in [(&off, "0", r#"{"on":false}"#), (&on, "1", r#"{"on":true}"#)] {
            assert_eq!(tell_diagnostics(&sanctum, settings), said);
            assert_eq!(fs::read_to_string(sanctum.join("hosted").join("diagnostics.json")).unwrap(), file);
        }
        fs::create_dir_all(sanctum.join("report")).unwrap();
        fs::create_dir_all(outings.join("hosted")).unwrap();
        for file in ["log.txt", "log.txt.1", "settings.json", "rocks.txt", "hosted/status.json", "hosted/info.json"] {
            fs::write(sanctum.join(file), "x").unwrap();
        }
        for file in ["outings.log", "digits.json", "hosted/status.json"] {
            fs::write(outings.join(file), "x").unwrap();
        }
        let long_ago = SystemTime::now() - Duration::from_secs(1000);
        for n in 0..12u64 {   // (the newest has the lowest number: it goes by the time, not by the name)
            let path = sanctum.join("report").join(format!("{n:02}.jpg"));
            fs::write(&path, "x").unwrap();
            fs::File::options().write(true).open(&path).unwrap().set_modified(long_ago - Duration::from_secs(n)).unwrap();
        }
        let (logs, proof) = files_of(&[("sanctum".into(), sanctum), ("plugins/aniimo-outings".into(), outings)]);
        let names = |files: &[ReportFile]| files.iter().map(|(name, _)| name.clone()).collect::<Vec<_>>();
        assert_eq!(names(&logs), ["sanctum/log.txt", "sanctum/log.txt.1", "sanctum/settings.json", "sanctum/status.json", "sanctum/info.json",
            "plugins/aniimo-outings/outings.log", "plugins/aniimo-outings/status.json"]);
        assert_eq!(names(&proof), (0..10).map(|n| format!("sanctum/report/{n:02}.jpg")).collect::<Vec<_>>());
        assert!(logs.iter().chain(&proof).all(|(_, path)| path.is_file()));
        fs::remove_dir_all(&home).unwrap();
    }

    /// The light: the app the plug-in names, only while exactly that one runs.
    #[test]
    fn the_light_follows_the_app_it_names() {
        let exe = std::env::current_exe().unwrap();
        let app = |pid: u32, exe: &str| json!({ "pid": pid, "exe": exe });
        let (me, path) = (std::process::id(), exe.to_string_lossy().into_owned());
        assert!(app_running(Some(&app(me, &path.to_uppercase())), false));
        assert!(!app_running(Some(&app(me, "C:\\other\\app.exe")), true), "the number belongs to another program now");
        let link = std::env::temp_dir().join(format!("alogs-light-{me}"));
        let made = Command::new("cmd.exe").args(["/c", "mklink", "/J"]).arg(&link).arg(exe.parent().unwrap()).creation_flags(NO_WINDOW).output().unwrap();
        let through = app_running(Some(&app(me, &link.join(exe.file_name().unwrap()).to_string_lossy())), false);
        let _ = fs::remove_dir(&link);   // the link alone
        assert!(made.status.success() && through, "started through a link to its folder");
        assert!(!app_running(Some(&app(0, "")), true), "none open, though its program runs");
        assert!(!app_running(Some(&json!("odd")), true));
        assert!(app_running(None, true) && !app_running(None, false), "it names none: its program");
        let mut child = Command::new("cmd.exe").args(["/c", "exit"]).creation_flags(NO_WINDOW).spawn().unwrap();
        child.wait().unwrap();   // the handle is still held, so the number is still its own
        assert_eq!(image_of(child.id()), None, "ended");
    }

    /// "game": started while the game's window is there, kept through the grace; "always": whenever aLogs runs.
    #[test]
    fn a_plug_in_runs_when_it_chose() {
        use crate::game_gate::Phase::{Grace, Playing, Resting};
        for (runs, phase, starting, want) in [
            (Runs::Game, Playing, true, true), (Runs::Game, Grace, true, false), (Runs::Game, Resting, true, false),
            (Runs::Game, Playing, false, true), (Runs::Game, Grace, false, true), (Runs::Game, Resting, false, false),
            (Runs::Always, Playing, true, true), (Runs::Always, Grace, true, true), (Runs::Always, Resting, true, true),
            (Runs::Always, Resting, false, true),
        ] {
            assert_eq!(should_run(runs, phase, PageUse::Away, starting), want, "{runs:?} {phase:?} starting {starting}");
        }
        // "page": started only on its page, kept a minute after leaving it, whatever the game does
        for (page, starting, want) in [
            (PageUse::Open, true, true), (PageUse::JustLeft, true, false), (PageUse::Away, true, false),
            (PageUse::Open, false, true), (PageUse::JustLeft, false, true), (PageUse::Away, false, false),
        ] {
            for phase in [Playing, Grace, Resting] {
                assert_eq!(should_run(Runs::Page, phase, page, starting), want, "{page:?} {phase:?} starting {starting}");
            }
        }
    }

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
            url: zip.to_string_lossy().into_owned(), sha256: package::sha256_file(&zip).unwrap(), size: fs::metadata(&zip).unwrap().len(), repo: None, blocked_versions: vec![],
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
        // the installer carries Sanctum Helper 1.0.0's and Aniimo Outings 0.1.0's release zips (two default plug-ins)
        // and the list that approved them, not the plug-ins
        let (_, v100) = sanctum(&dir, "1.0.0");
        let outings_src = dir.join("src-outings");
        fs::create_dir_all(outings_src.join("page")).unwrap();
        fs::write(outings_src.join("aniimo-outings.exe"), "MZ outings").unwrap();
        fs::write(outings_src.join("page").join("index.html"), "<p>outings</p>").unwrap();
        fs::write(outings_src.join("plugin.json"), r#"{"id": "aniimo-outings", "name": "Aniimo Outings", "version": "0.1.0", "page": "page/index.html",
            "needs": ["capture"], "min_alogs": "0.1.40", "updates": "approved", "exe": "aniimo-outings.exe", "default": true, "opt_in": false}"#).unwrap();
        let outings_zip = dir.join("aniimo-outings-0.1.0.zip");
        package::pack(&outings_src, &outings_zip).unwrap();
        let outings = Approved {
            id: "aniimo-outings".into(), name: "Aniimo Outings".into(), version: "0.1.0".into(), min_alogs: "0.1.40".into(),
            url: outings_zip.to_string_lossy().into_owned(), sha256: package::sha256_file(&outings_zip).unwrap(),
            size: fs::metadata(&outings_zip).unwrap().len(), repo: None, blocked_versions: vec![],
        };
        let res = dir.join("install");
        let carried = res.join("resources").join("plugins");
        fs::create_dir_all(&carried).unwrap();
        fs::copy(&v100.url, carried.join("sanctum-1.0.0.zip")).unwrap();
        fs::copy(&outings_zip, carried.join("aniimo-outings-0.1.0.zip")).unwrap();
        publish(&carried, &pair.sk, &ApprovedList { format: 1, issued: 50, plugins: vec![outings, v100.clone()], ..Default::default() }, "alogs-plugins-list\tissued:50");
        RESOURCES.set(res).unwrap();
        let web = dir.join("web");
        fs::create_dir_all(&web).unwrap();
        resolve();
        assert_eq!(running("sanctum"), None, "nothing runs from the installer's folder");
        // aLogs' start: installed into the plug-ins folder, then like any plug-in
        seed_from_installer();
        resolve();
        assert_eq!(running("sanctum"), Some(("1.0.0".into(), Source::Bundled)));
        assert!(current("sanctum").unwrap().dir.starts_with(plugins_dir().join("sanctum")));
        // a second default plug-in: installed the same way, and on while its switch is unset (off once a player says so)
        assert_eq!(running("aniimo-outings"), Some(("0.1.0".into(), Source::Bundled)));
        let m = &current("aniimo-outings").unwrap().manifest;
        assert!(is_on(m, &json!({})), "on out of the box");
        assert!(!is_on(m, &json!({ "plugins": { "aniimo-outings": { "enabled": false } } })), "a player's off stays off");
        // and no sidebar entry (owner, 13 Dec 2026): its switch and page are in General Settings › Plug-ins
        assert!(!m.in_sidebar() && current("sanctum").unwrap().manifest.in_sidebar());
        let shown = plugin_hosting();
        let sidebar = |id: &str| shown["plugins"].as_array().unwrap().iter().find(|p| p["id"] == id).unwrap()["sidebar"].clone();
        assert_eq!((sidebar("aniimo-outings"), sidebar("sanctum")), (json!(false), json!(true)));
        assert_eq!(list_entries().iter().find(|p| p["id"] == "aniimo-outings").unwrap()["sidebar"], json!(false));
        seed_from_installer();
        assert_eq!(installed::current_version(&plugins_dir().join("sanctum")).as_deref(), Some("1.0.0"), "the same release again: nothing to do");

        // the list offers 1.0.1: "Update available"
        let (_, v101) = sanctum(&dir, "1.0.1");
        let list = ApprovedList { format: 1, issued: 100, plugins: vec![v101.clone()], ..Default::default() };
        *LIST.lock().unwrap() = Some(publish(&web, &pair.sk, &list, "alogs-plugins-list\tissued:100"));
        let listed = check_list().unwrap();
        HOST.lock().unwrap().list = Some(listed.clone());
        refresh_releases(&listed);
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

        // a file changed after it was installed: refused, nothing of it runs (no second copy to fall back on)
        fs::write(r.exe().unwrap(), "MZ 6.6.6").unwrap();
        resolve();
        assert_eq!(running("sanctum"), None);
        seed_from_installer();
        assert_eq!(installed::current_version(&plugins_dir().join("sanctum")).as_deref(), Some("1.0.1"), "an older installer release never replaces an update");
        assert!(HOST.lock().unwrap().refused.iter().any(|(id, why)| id == "sanctum" && why.contains("changed")), "{:?}", HOST.lock().unwrap().refused);
        fs::write(r.exe().unwrap(), "MZ 1.0.1").unwrap();
        resolve();
        assert_eq!(running("sanctum"), Some(("1.0.1".into(), Source::Approved)), "the same bytes back: it runs");

        // a download that isn't what the list names: not installed, nothing changes
        let (_, mut v102) = sanctum(&dir, "1.0.2");
        let (_, other) = sanctum(&dir, "1.0.3");
        v102.url = other.url.clone();   // another build at the address the list names
        let list = ApprovedList { format: 1, issued: 200, plugins: vec![v102], ..Default::default() };
        *LIST.lock().unwrap() = Some(publish(&web, &pair.sk, &list, "alogs-plugins-list\tissued:200"));
        let listed = check_list().unwrap();
        HOST.lock().unwrap().list = Some(listed.clone());
        refresh_releases(&listed);
        let err = fetch_checked("sanctum").err().unwrap();
        assert_eq!(err, alogs_i18n::t("plugins.error.checksum"));
        assert_eq!(running("sanctum"), Some(("1.0.1".into(), Source::Approved)));
        assert!(!plugins_dir().join("sanctum").join("1.0.2.zip").exists());

        // a list signed by another key, one not signed as a list, an older one: refused, the one aLogs has stays
        let stranger = minisign::KeyPair::generate_unencrypted_keypair().unwrap();
        let list = ApprovedList { format: 1, issued: 300, plugins: vec![other.clone()], ..Default::default() };
        *LIST.lock().unwrap() = Some(publish(&web, &stranger.sk, &list, "alogs-plugins-list\tissued:300"));
        assert!(check_list().unwrap_err().contains("isn't the owner's"));
        *LIST.lock().unwrap() = Some(publish(&web, &pair.sk, &list, "timestamp:1\tfile:aLogs.exe"));
        assert!(check_list().unwrap_err().contains("isn't an approved list's"));
        let old = ApprovedList { format: 1, issued: 150, plugins: vec![other.clone()], ..Default::default() };
        *LIST.lock().unwrap() = Some(publish(&web, &pair.sk, &old, "alogs-plugins-list\tissued:150"));
        assert_eq!(check_list().unwrap_err(), alogs_i18n::t("plugins.error.older_list"));
        assert_eq!(read_list(&plugins_dir().join("approved.json")).unwrap().issued, 200);

        // the owner blocks the version that runs (1.0.1): it stops, and nothing older is offered in its place
        let mut blocked = v101.clone();
        blocked.blocked_versions = vec!["1.0.1".into()];
        let list = ApprovedList { format: 1, issued: 300, plugins: vec![blocked], ..Default::default() };
        *LIST.lock().unwrap() = Some(publish(&web, &pair.sk, &list, "alogs-plugins-list\tissued:300"));
        let listed = check_list().unwrap();
        HOST.lock().unwrap().list = Some(listed.clone());
        refresh_releases(&listed);
        resolve();
        assert_eq!(running("sanctum"), None);
        assert!(HOST.lock().unwrap().refused.iter().any(|(id, why)| id == "sanctum" && *why == alogs_i18n::t("plugins.error.blocked")));
        assert!(HOST.lock().unwrap().releases.get("sanctum").is_none(), "a blocked pinned version is never offered");

        // taken off the list: it no longer runs
        let list = ApprovedList { format: 1, issued: 400, plugins: vec![], ..Default::default() };
        *LIST.lock().unwrap() = Some(publish(&web, &pair.sk, &list, "alogs-plugins-list\tissued:400"));
        let listed = check_list().unwrap();
        HOST.lock().unwrap().list = Some(listed.clone());
        refresh_releases(&listed);
        resolve();
        assert_eq!(running("sanctum"), None);

        // developer mode: an unsigned plug-in from plugins-dev, named for the banner; gone again without it
        let demo = dev_dir().join("demo");
        fs::create_dir_all(&demo).unwrap();
        fs::write(demo.join("plugin.json"), r#"{"id": "demo", "name": "Demo", "version": "0.1.0", "page": "page.html",
            "settings": "settings.html", "updates": "approved", "runs": "page", "default": true, "full_page": true}"#).unwrap();
        resolve();
        assert_eq!(running("demo"), None, "never without --dev-plugins");
        set_dev_mode(true);
        resolve();
        assert_eq!(running("demo"), Some(("0.1.0".into(), Source::Dev)));
        let shown = plugin_hosting();
        assert_eq!((shown["dev"].as_bool(), shown["devLoaded"][0].as_str()), (Some(true), Some("Demo")));
        assert!(list_entries().iter().any(|p| p["id"] == "demo" && p["switch"] == "/plugins/demo/enabled" && p["full_page"] == true));
        assert_eq!(shown["plugins"].as_array().unwrap().iter().find(|p| p["id"] == "demo").unwrap()["fullPage"], json!(true));
        // the whole right side: no switch in the sidebar, and the button over the game leaves it alone
        let p = crate::plugins::list().into_iter().find(|p| p.id == "demo").unwrap();
        assert!(!p.sidebar && !crate::plugins::controlled(&p, &json!({ "button": { "controls": { "demo": true } } })));
        // a switch it had before was off: off for good, where the player finds it; one the button had turned off is on again
        // (only worked out here: writing would go to the settings of whoever runs the tests)
        let was = |resume: Value| crate::overlay_button::settle_full(&p, &json!({ "plugins": { "demo": { "enabled": false } } }), resume.as_object());
        let (on, unloaded) = (("/plugins/demo/enabled".to_string(), true), ("/plugins/demo/loaded".to_string(), false));
        assert_eq!(was(json!(null)), vec![unloaded.clone(), on.clone()]);
        assert_eq!(was(json!({ "demo": false })), vec![unloaded, on.clone()]);
        assert_eq!(was(json!({ "demo": true })), vec![on]);
        assert!(crate::overlay_button::settle_full(&p, &json!({}), None).is_empty(), "on: nothing to write");
        assert!(fetch_checked("demo").is_err(), "never downloaded or updated");
        set_dev_mode(false);
        resolve();
        assert_eq!(running("demo"), None);
        // not loaded (General Settings › Plug-ins): its own choice, on unless turned off
        assert!(loaded("demo", &json!({})));
        assert!(loaded("demo", &json!({ "plugins": { "demo": { "enabled": false } } })), "its everyday switch is another one");
        assert!(!loaded("demo", &json!({ "plugins": { "demo": { "loaded": false } } })));
        let _ = fs::remove_dir_all(&dir);
    }

    /// Not a test: the program tidy_keeps_a_folder_in_use runs from a version's folder (a copy of this test program).
    #[test]
    #[ignore]
    fn a_program_that_waits() {
        std::thread::sleep(Duration::from_secs(60));
    }

    /// An old version's folder that a program still runs from (an elevated Sanctum Helper aLogs couldn't stop) is kept,
    /// files and all; the other old versions and their downloads go, and the kept one goes once nothing runs from it.
    #[test]
    fn tidy_keeps_a_folder_in_use() {
        let home = std::env::temp_dir().join(format!("alogs-plugin-tidy-{}", std::process::id()));
        let _ = fs::remove_dir_all(&home);
        for v in ["1.0.2", "1.0.3", "1.0.4"] {
            fs::create_dir_all(home.join(v).join("maps")).unwrap();
            fs::write(home.join(v).join("maps").join("map.png"), "png").unwrap();
            fs::write(home.join(format!("{v}.zip")), "zip").unwrap();
        }
        // 1.0.3's program runs: a copy of this test program, running only a_program_that_waits (it needs nothing
        // beside it, so it starts anywhere; a copy of Windows' ping may not)
        let exe = home.join("1.0.3").join("plugin.exe");
        fs::copy(std::env::current_exe().unwrap(), &exe).unwrap();
        let mut running = Command::new(&exe).args(["--ignored", "--exact", "plugin_host::tests::a_program_that_waits"])
            .stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).spawn().unwrap();
        std::thread::sleep(Duration::from_millis(300));
        assert!(matches!(running.try_wait(), Ok(None)), "the copy runs");

        assert_eq!(tidy_in(&home, &["1.0.4"]), vec!["1.0.3".to_string()]);
        assert!(home.join("1.0.3").join("maps").join("map.png").exists(), "the running copy keeps its files");
        assert!(!home.join("1.0.2").exists() && !home.join("1.0.2.zip").exists() && !home.join("1.0.3.zip").exists());
        assert!(home.join("1.0.4").join("maps").join("map.png").exists() && home.join("1.0.4.zip").exists());

        let _ = running.kill();
        let _ = running.wait();
        std::thread::sleep(Duration::from_millis(200));
        assert!(tidy_in(&home, &["1.0.4"]).is_empty());
        assert!(!home.join("1.0.3").exists(), "gone at the next tidy");
        assert!(home.join("1.0.4").exists());
        let _ = fs::remove_dir_all(&home);
    }

    /// The owner's key compiled into the plug-in checks (and the meter's broker) is the updater's in tauri.conf.json.
    #[test]
    fn the_owner_key_is_the_updaters() {
        let conf: Value = serde_json::from_str(include_str!("../tauri.conf.json")).unwrap();
        assert_eq!(conf["plugins"]["updater"]["pubkey"].as_str(), Some(installed::OWNER_KEY));
    }

    /// An org's repositories, as GitHub lists them: which ones' plug-ins are offered (owner, 21 Dec 2026).
    #[test]
    fn an_orgs_plug_ins_are_found_by_the_rules() {
        let repo = |full: &str, owner: &str| json!({ "full_name": full, "owner": { "login": owner }, "private": false, "disabled": false, "is_template": false });
        let mut template = repo("AniiLogs/aLogs-plugin-template", "AniiLogs");
        template["is_template"] = json!(true);
        let mut private = repo("AniiLogs/Secret", "AniiLogs");
        private["private"] = json!(true);
        let answer = json!([
            repo("AniiLogs/IdyllHelper", "AniiLogs"),
            repo("AniiLogs/aLogs", "AniiLogs"),               // its release is aLogs' installer: no plug-in
            template,                                          // the template's "example" isn't a plug-in
            private,
            repo("AniiLogs/SanctumHelper", "AniiLogs"),       // a listed plug-in's repository: from its entry only
            repo("AniiLogs/Thief", "AniiLogs"),               // publishes "sanctum", a listed id
            repo("someone/Fork", "someone"),                   // not the org's (GitHub wouldn't list it, but still)
            repo("AniiLogs/Moved", "someone"),                 // the owner GitHub gives isn't the org
            repo("AniiLogs/Twin1", "AniiLogs"), repo("AniiLogs/Twin2", "AniiLogs"),   // both publish "twin"
            repo("AniiLogs/Old", "AniiLogs"),                 // its version is withdrawn
        ]);
        let release = |full: &str, id: &str, version: &str| json!({ "tag_name": format!("v{version}"), "draft": false, "prerelease": false,
            "assets": [{ "name": format!("{id}-{version}.zip"), "size": 10, "digest": format!("sha256:{}", "ab".repeat(32)),
                "browser_download_url": format!("https://github.com/{full}/releases/download/v{version}/{id}-{version}.zip") }] });
        let asked = std::cell::RefCell::new(Vec::new());
        let mut latest = |full: &str| -> Option<Value> {
            asked.borrow_mut().push(full.to_string());
            match full {
                "AniiLogs/IdyllHelper" => Some(release(full, "idyll", "0.5.0")),
                "AniiLogs/aLogs" => Some(json!({ "tag_name": "v0.1.43", "assets": [{ "name": "aLogs_0.1.43_x64-setup.exe" }] })),
                "AniiLogs/aLogs-plugin-template" => Some(release(full, "example", "0.1.0")),
                "AniiLogs/Secret" => Some(release(full, "secret", "1.0.0")),
                "AniiLogs/SanctumHelper" | "AniiLogs/Thief" => Some(release(full, "sanctum", "9.0.0")),
                "someone/Fork" => Some(release(full, "fork", "1.0.0")),
                "AniiLogs/Moved" => Some(release(full, "moved", "1.0.0")),
                "AniiLogs/Twin1" | "AniiLogs/Twin2" => Some(release(full, "twin", "1.0.0")),
                "AniiLogs/Old" => Some(release(full, "old", "1.0.0")),
                _ => None,
            }
        };
        let sanctum = Approved { id: "sanctum".into(), name: "Sanctum Helper".into(), version: "1.0.0".into(), min_alogs: String::new(),
            url: String::new(), sha256: "cd".repeat(32), size: 1, repo: Some("AniiLogs/SanctumHelper".into()), blocked_versions: vec![] };
        let mut list = ApprovedList { format: 1, issued: 1, plugins: vec![sanctum], orgs: vec!["AniiLogs".into()], ..Default::default() };
        list.blocked.insert("old".into(), vec!["1.0.0".into()]);
        let found = org_offers(&list, &[("AniiLogs".into(), answer.clone())], &mut latest);
        let ids: Vec<(&str, &str)> = found.iter().map(|(id, r)| (id.as_str(), r.repo.as_str())).collect();
        assert_eq!(ids, vec![("idyll", "AniiLogs/IdyllHelper")]);
        for skipped in ["AniiLogs/aLogs-plugin-template", "AniiLogs/Secret", "AniiLogs/SanctumHelper", "someone/Fork", "AniiLogs/Moved"] {
            assert!(!asked.borrow().iter().any(|a| a == skipped), "{skipped} isn't even asked about");
        }
        // without the org line nothing is found; an org line for another org doesn't take AniiLogs' repositories
        list.orgs = vec!["Someone".into()];
        assert!(org_offers(&list, &[("AniiLogs".into(), answer)], &mut latest).is_empty());
    }

    #[test]
    fn github_says_when_to_wait() {
        let now = 1_000_000;
        assert_eq!(github_wait(403, Some("120"), None, None, now), Some(now + 120_000), "Retry-After first");
        assert_eq!(github_wait(403, None, Some("0"), Some("1100"), now), Some(1_100_000), "until the limit resets");
        assert_eq!(github_wait(429, None, None, None, now), Some(now + 60_000), "a minute when it gives no time");
        assert_eq!(github_wait(403, None, Some("0"), Some("10"), now), Some(now + 60_000), "a reset already past");
        assert_eq!(github_wait(404, None, Some("57"), Some("1100"), now), None, "not a limit");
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
        assert_eq!(notes_url("AniiLogs/SanctumHelper").unwrap(), "https://raw.githubusercontent.com/AniiLogs/SanctumHelper/HEAD/CHANGELOG.md");
        assert!(notes_url("no-repository").is_none());
        let _ = fs::remove_dir_all(&dir);
    }

    /// Auto update (owner, 14 Dec 2026): only with the box ticked, only to an approved release newer than what runs, never
    /// a developer copy, nothing while an update is under way, not again the version that failed, not one this aLogs is
    /// too old for.
    #[test]
    fn auto_update_takes_only_what_the_button_would() {
        let _ = ALOGS_VERSION.set("0.1.40".into());
        let manifest: Manifest = serde_json::from_str(SANCTUM_JSON).unwrap();
        let runs = |source| Resolved { manifest: manifest.clone(), dir: PathBuf::new(), source };
        let entry = |version: &str, min: &str| Approved {
            id: "sanctum".into(), name: "Sanctum Helper".into(), version: version.into(), min_alogs: min.into(),
            url: String::new(), sha256: String::new(), size: 0, repo: None, blocked_versions: vec![],
        };
        let host_with = |e: Approved| {
            let mut host = Host::default();
            host.releases.insert("sanctum".into(), Release::pinned(&e));
            host.list = Some(ApprovedList { format: 1, issued: 1, plugins: vec![e], ..Default::default() });
            host
        };
        let on = json!({ "plugins": { "sanctum": { "auto_update": true } } });
        let host = host_with(entry("1.0.1", "0.1.40"));
        assert_eq!(auto_candidate(&host, &runs(Source::Approved), &on).as_deref(), Some("1.0.1"));
        assert_eq!(auto_candidate(&host, &runs(Source::Approved), &json!({})), None, "off unless ticked");
        assert_eq!(auto_candidate(&host, &runs(Source::Approved), &json!({ "plugins": { "sanctum": { "auto_update": false } } })), None);
        assert_eq!(auto_candidate(&host, &runs(Source::Dev), &on), None, "a developer copy is never updated");
        assert_eq!(auto_candidate(&host_with(entry("1.0.0", "0.1.40")), &runs(Source::Approved), &on), None, "nothing newer");
        assert_eq!(auto_candidate(&host_with(entry("1.0.1", "9.0.0")), &runs(Source::Approved), &on), None, "needs a newer aLogs");
        let mut busy = host_with(entry("1.0.1", "0.1.40"));
        busy.busy.insert("sanctum".into(), "downloading");
        assert_eq!(auto_candidate(&busy, &runs(Source::Approved), &on), None, "an update under way");
        let mut failed = host_with(entry("1.0.1", "0.1.40"));
        failed.auto_failed.insert("sanctum".into(), "1.0.1".into());
        assert_eq!(auto_candidate(&failed, &runs(Source::Approved), &on), None, "not again until the next check");
        failed.auto_failed.insert("sanctum".into(), "1.0.0".into());
        assert_eq!(auto_candidate(&failed, &runs(Source::Approved), &on).as_deref(), Some("1.0.1"), "a newer one than the failed one");
    }

    /// In a run, by the meter's status.json (`in_run`, or a fight) or Sanctum Helper's (`inRun`): only fresh files count,
    /// so with the game closed (neither writes) the update goes ahead.
    #[test]
    fn auto_update_waits_for_the_run_to_end() {
        const NOW: u64 = 1_800_000_000_000;
        let s = NOW as f64 / 1000.0;
        let none = Value::Null;
        assert!(!in_run(&none, &none, None, NOW), "the game closed: no status at all");
        assert!(in_run(&json!({ "time": s - 1.0, "in_run": true }), &none, None, NOW), "an Interlink fight, an Egg Heist match");
        assert!(!in_run(&json!({ "time": s - 1.0, "in_run": false }), &none, None, NOW), "between runs");
        assert!(!in_run(&json!({ "time": s - 60.0, "in_run": true }), &none, None, NOW), "a meter that stopped in a run");
        assert!(in_run(&json!({ "time": s - 1.0, "fight": { "boss": "x" } }), &none, None, NOW), "an older meter: a fight");
        assert!(in_run(&none, &json!({ "time": NOW as f64 - 1000.0, "inRun": true }), None, NOW), "a Sanctum run");
        assert!(!in_run(&none, &json!({ "time": NOW as f64 - 1000.0, "inRun": false }), None, NOW));
        assert!(!in_run(&none, &json!({ "time": NOW as f64 - 60_000.0, "inRun": true }), None, NOW), "Sanctum Helper gone");
        // the game's log (network::log_in_run): enough on its own, with the meter and Sanctum Helper silent
        assert!(in_run(&none, &none, Some(true), NOW), "on a dungeon server, the meter off");
        assert!(!in_run(&none, &none, Some(false), NOW), "in the open world");
        assert!(in_run(&json!({ "time": s - 1.0, "in_run": true }), &none, Some(false), NOW), "any of the three is enough");
        assert!(in_run(&none, &json!({ "time": NOW as f64 - 1000.0, "inRun": true }), None, NOW), "no log: the others decide");
    }
}
