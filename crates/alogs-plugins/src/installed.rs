//! A plug-in in aLogs' plug-ins folder (%LOCALAPPDATA%\aLogs\plugins\<id>\), the one place every plug-in lives
//! (owner, 10 Dec 2026): unpacked from its approved release zip, whether that zip came with the installer or was
//! downloaded as an update. Used by aLogs (plugin_host.rs) and by the meter's elevated broker, which checks a copy
//! the same way before it starts it as administrator.
//!
//! In <home> = plugins\<id>\: `current.json` ({"version", "from": "installer" | "update"}) names the copy that runs;
//! each version keeps `<version>` (unpacked), `<version>.zip` (the release asset) and `<version>.approved.json(.sig)`
//! (the signed list that approved it) and `<version>.release.json` (the release: its repository, tag, address, size and
//! GitHub's sha256; crate::release).

use crate::approved;
use crate::release::Release;
use crate::manifest::Manifest;
use crate::package;
use std::path::{Path, PathBuf};

/// The owner's key the approved list is signed with: aLogs' updater key (tauri.conf.json's plugins.updater.pubkey; a
/// test in alogs-app holds the two equal). Compiled into everything that checks a plug-in.
pub const OWNER_KEY: &str = "dW50cnVzdGVkIGNvbW1lbnQ6IG1pbmlzaWduIHB1YmxpYyBrZXk6IDUyNjE3OEE2MTVDNDREQUQKUldTdFRjUVZwbmhoVXZvd2V0cXA2ekgzbnZiSkZNVW1hR2lKMktLN3F4d3FZWFpuWG9YUDJJWlAK";

/// Why an installed copy, or a download, isn't taken.
#[derive(Debug, PartialEq)]
pub enum Refusal {
    /// The signed list doesn't name this plug-in, or not this release (or the list isn't the owner's).
    NotListed,
    /// The owner withdrew this version (the signed list's `blocked_versions`).
    Blocked,
    /// The download, or a file unpacked from it, isn't what the release names.
    Checksum,
    /// Something else, said in English for the logs.
    Other(String),
}

impl std::fmt::Display for Refusal {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            Refusal::NotListed => write!(f, "it isn't on the approved list"),
            Refusal::Blocked => write!(f, "AniiLogs withdrew this version"),
            Refusal::Checksum => write!(f, "it isn't what its release names"),
            Refusal::Other(s) => write!(f, "{s}"),
        }
    }
}

fn other(e: impl std::fmt::Display) -> Refusal {
    Refusal::Other(e.to_string())
}

/// plugins\<id>\ under a %LOCALAPPDATA%.
pub fn home(localappdata: &Path, id: &str) -> PathBuf {
    localappdata.join("aLogs").join("plugins").join(id)
}

fn sig_path(file: &Path) -> PathBuf {
    let mut name = file.as_os_str().to_os_string();
    name.push(".sig");
    PathBuf::from(name)
}

/// The installed copy current.json names, checked: the kept list's signature (`pubkey`), that it approves this plug-in
/// and this release (crate::release::allowed: the approved repository's own release, or the version it pins; not a
/// blocked version), this zip's sha256 against the release's (`<version>.release.json`, GitHub's digest), every
/// unpacked file against the zip, and the plug-in's own description. None: none installed. The second value: it came
/// with the installer.
pub fn check(home: &Path, id: &str, pubkey: &str) -> Result<Option<(Manifest, PathBuf, bool)>, Refusal> {
    let Ok(text) = std::fs::read_to_string(home.join("current.json")) else { return Ok(None) };
    let current: serde_json::Value = serde_json::from_str(&text).map_err(|_| other("current.json doesn't read"))?;
    let version = current["version"].as_str().filter(|v| semver::Version::parse(v).is_ok()).ok_or_else(|| other("current.json names no version"))?.to_string();
    let kept = home.join(format!("{version}.approved.json"));
    let bytes = std::fs::read(&kept).map_err(|_| Refusal::NotListed)?;
    let sig = std::fs::read_to_string(sig_path(&kept)).map_err(|_| Refusal::NotListed)?;
    let list = approved::verify(&bytes, &sig, pubkey).map_err(|_| Refusal::NotListed)?;
    let entry = list.get(id).ok_or(Refusal::NotListed)?;
    // installed before 0.1.40 B12: the version the list pinned, no release record
    let release = match std::fs::read_to_string(home.join(format!("{version}.release.json"))) {
        Ok(t) => serde_json::from_str::<Release>(&t).map_err(|_| other("its release record doesn't read"))?,
        Err(_) => Release::pinned(entry),
    };
    if release.version != version {
        return Err(Refusal::NotListed);
    }
    crate::release::allowed(id, entry, &release)?;
    let zip = home.join(format!("{version}.zip"));
    if package::sha256_file(&zip).map_err(other)? != release.sha256 {
        return Err(Refusal::Checksum);
    }
    let dir = home.join(&version);
    package::check_unpacked(&zip, &dir).map_err(other)?;
    let manifest = package::manifest_in(&zip).map_err(other)?;
    manifest.check_outside().map_err(other)?;
    if manifest.id != id || manifest.version.as_deref() != Some(version.as_str()) {
        return Err(Refusal::NotListed);
    }
    Ok(Some((manifest, dir, current["from"] == "installer")))
}

/// Installs `release`'s zip (`zip`, its bytes) as a version in `home`, if the signed list (`list`, `sig`) is the
/// owner's and lets aLogs install that release of this plug-in, and the bytes are what the release names (size and
/// sha256): kept with the list and the release record, unpacked and checked. current.json isn't touched (set_current
/// makes it the one that runs).
pub fn install(home: &Path, id: &str, release: &Release, zip: &[u8], list: &[u8], sig: &str, pubkey: &str) -> Result<(), Refusal> {
    let listed = approved::verify(list, sig, pubkey).map_err(|_| Refusal::NotListed)?;
    let entry = listed.get(id).ok_or(Refusal::NotListed)?;
    crate::release::allowed(id, entry, release)?;
    if zip.len() as u64 != release.size || package::sha256(zip) != release.sha256 {
        return Err(Refusal::Checksum);
    }
    std::fs::create_dir_all(home).map_err(other)?;
    let file = home.join(format!("{}.zip", release.version));
    write(&file, zip)?;
    let manifest = package::manifest_in(&file).map_err(other)?;
    manifest.check_outside().map_err(other)?;
    if manifest.id != id || manifest.version.as_deref() != Some(release.version.as_str()) {
        let _ = std::fs::remove_file(&file);
        return Err(Refusal::Other(format!("its plugin.json says {} {}, the release {id} {}", manifest.id, manifest.version.unwrap_or_default(), release.version)));
    }
    let dir = home.join(&release.version);
    let fresh = home.join(format!("{}.new", release.version));
    package::unpack(&file, &fresh).map_err(other)?;
    package::check_unpacked(&file, &fresh).map_err(other)?;
    if dir.exists() {
        std::fs::remove_dir_all(&dir).map_err(other)?;
    }
    std::fs::rename(&fresh, &dir).map_err(other)?;
    let kept = home.join(format!("{}.approved.json", release.version));
    write(&kept, list)?;
    write(&sig_path(&kept), sig.as_bytes())?;
    write(&home.join(format!("{}.release.json", release.version)), serde_json::to_string_pretty(release).map_err(other)?.as_bytes())
}

/// Makes `version` the copy that runs.
pub fn set_current(home: &Path, version: &str, from_installer: bool) -> Result<(), Refusal> {
    let text = serde_json::json!({ "version": version, "from": if from_installer { "installer" } else { "update" } }).to_string();
    write(&home.join("current.json"), text.as_bytes())
}

/// The version current.json names, unchecked (to decide whether the installer's is newer).
pub fn current_version(home: &Path) -> Option<String> {
    let text = std::fs::read_to_string(home.join("current.json")).ok()?;
    serde_json::from_str::<serde_json::Value>(&text).ok()?["version"].as_str().map(str::to_string)
}

fn write(path: &Path, bytes: &[u8]) -> Result<(), Refusal> {
    let tmp = path.with_extension("tmp");
    std::fs::write(&tmp, bytes).map_err(other)?;
    std::fs::rename(&tmp, path).map_err(other)
}
