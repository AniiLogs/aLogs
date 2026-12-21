//! Plug-ins of their own (GitHub issue 340): packing one, and the owner's approval of one.
//!
//!   cargo xtask plugin-pack <folder> [<out.zip>]
//!       a plug-in's folder (plugin.json at its top) as the zip aLogs downloads; checks its plugin.json first
//!   cargo xtask plugin-approve <id> <version> <release-url | download-url | file> [--url <download url>] [--list <approved.json>]
//!       downloads the plug-in's release asset (a GitHub release page names it: <id>-<version>.zip), hashes it, puts it
//!       on the approved list (in place of that plug-in's last version) with the asset's address, and signs the list
//!       with the owner's key (the updater's, %USERPROFILE%\.tauri\alogs-updater.key, or the file ALOGS_UPDATER_KEY
//!       names). Nothing is uploaded: it says which files go where (the list, to R2).
//!   cargo xtask plugin-approve --org <GitHub org> [--remove] [--list <approved.json>]
//!       approves every repository of an org as a whole (owner, 21 Dec 2026: AniiLogs), or no longer, and signs the list
//!   cargo xtask plugin-block <id> <version | *> [--undo] [--list <approved.json>]
//!       withdraws a version (or, for a plug-in approved by its org, every version: *), or gives it back
//!
//! The standard (owner, 10 Dec 2026): a plug-in lives in its own repository and ships as a GitHub release there, its
//! zip a release asset; the owner approves a release here. The list is kept on this PC, in builds/plugins/ at the top
//! of the main checkout (git-ignored), with a copy of each download approved. The private key never leaves this PC.
//!
//! `bundle_approved` lays out the newest approved copy of each default plug-in for the installer (Sanctum Helper and
//! Aniimo Outings: `cargo xtask resources`).

use std::path::{Path, PathBuf};
use std::process::Command;

use alogs_plugins::approved::{self, Approved, ApprovedList, COMMENT};
use alogs_plugins::package;
use base64::Engine;

use crate::paths::Paths;
use crate::Result;

const B64: base64::engine::GeneralPurpose = base64::engine::general_purpose::STANDARD;

/// builds/plugins at the top of the main checkout (from a git worktree too, so every session keeps one list).
fn list_dir(paths: &Paths) -> PathBuf {
    let common = Command::new("git").args(["rev-parse", "--path-format=absolute", "--git-common-dir"]).current_dir(&paths.root).output().ok()
        .filter(|o| o.status.success()).map(|o| PathBuf::from(String::from_utf8_lossy(&o.stdout).trim()));
    let top = common.and_then(|c| c.parent().map(Path::to_path_buf)).unwrap_or_else(|| paths.root.clone());
    top.join("builds").join("plugins")
}

pub fn run_pack(paths: &Paths, args: &[String]) -> Result<()> {
    let [what, rest @ ..] = args else { return Err("usage: cargo xtask plugin-pack <folder> [<out.zip>]".into()) };
    let folder = PathBuf::from(what);
    let manifest = alogs_plugins::Manifest::parse(&crate::read(&folder.join("plugin.json"))?)?;
    let version = manifest.version.clone().unwrap_or_default();
    let out = rest.first().map(PathBuf::from).unwrap_or_else(|| list_dir(paths).join(format!("{}-{version}.zip", manifest.id)));
    if let Some(parent) = out.parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
    }
    package::pack(&folder, &out)?;
    let size = std::fs::metadata(&out).map(|m| m.len()).unwrap_or(0);
    println!("{} {version}: {} ({:.1} MB, sha256 {})", manifest.id, out.display(), size as f64 / 1e6, package::sha256_file(&out)?);
    Ok(())
}

pub fn run_approve(paths: &Paths, args: &[String]) -> Result<()> {
    let usage = "usage: cargo xtask plugin-approve <id> <version> <file-or-url> [--url <download url>] [--list <approved.json>] [--pinned]\n   \
                 or: cargo xtask plugin-approve --org <GitHub org> [--remove] [--list <approved.json>]";
    let mut plain = Vec::new();
    let (mut url, mut list, mut pinned, mut org, mut remove) = (None, None, false, None, false);
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--url" => url = Some(it.next().ok_or(usage)?.clone()),
            "--list" => list = Some(PathBuf::from(it.next().ok_or(usage)?)),
            // only this version: no repository, so its later releases need approving one by one
            "--pinned" => pinned = true,
            // every repository of a GitHub org (owner, 21 Dec 2026: AniiLogs), or (--remove) no longer
            "--org" => org = Some(it.next().ok_or(usage)?.clone()),
            "--remove" => remove = true,
            other if other.starts_with("--") => return Err(format!("{other}: {usage}")),
            _ => plain.push(a.clone()),
        }
    }
    let list_file = list.unwrap_or_else(|| list_dir(paths).join("approved.json"));
    let key = crate::sign::key_file();
    let pubkey = std::env::var("ALOGS_UPDATER_PUBKEY").ok().filter(|k| !k.is_empty()).map_or_else(|| crate::sign::pubkey(paths), Ok)?;
    if let Some(org) = org {
        if !plain.is_empty() || url.is_some() || pinned {
            return Err(usage.into());
        }
        println!("{}", org_line(&org, remove, &list_file, &key, &pubkey, crate::sign::now())?);
        return Ok(());
    }
    if remove {
        return Err(format!("--remove goes with --org: {usage}"));
    }
    let [id, version, source] = plain.as_slice() else { return Err(usage.into()) };
    let done = approve_with(id, version, source, url.as_deref(), &list_file, &key, &pubkey, crate::sign::now(), pinned)?;
    println!("{done}");
    Ok(())
}

/// Puts `id` `version` on the list at `list_file` and signs it. `source`: a file, or a URL to download (which is
/// then also where aLogs downloads it from). Returns what to upload where.
/// (The tests' shorthand: plugin-approve itself calls approve_with.)
#[cfg(test)]
#[allow(clippy::too_many_arguments)]
pub fn approve(id: &str, version: &str, source: &str, url: Option<&str>, list_file: &Path, key: &Path, pubkey: &str, now: u64) -> Result<String> {
    approve_with(id, version, source, url, list_file, key, pubkey, now, false)
}

/// approve, and with `pinned` no repository on the entry (an earlier one dropped too): only this version, approved by
/// hand, installs; later releases wait for the next plugin-approve. For a plug-in from outside AniiLogs.
#[allow(clippy::too_many_arguments)]
pub fn approve_with(id: &str, version: &str, source: &str, url: Option<&str>, list_file: &Path, key: &Path, pubkey: &str, now: u64, pinned: bool) -> Result<String> {
    let dir = list_file.parent().map(Path::to_path_buf).unwrap_or_default();
    std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let name = format!("{id}-{version}.zip");
    let mut from_repo = None;   // (owner/repo, GitHub's sha256) for a GitHub release page
    let (file, url) = if source.starts_with("https://") || source.starts_with("http://") {
        let (asset, github) = release_asset(source, &name)?;
        let file = dir.join(&name);
        download(&asset, &file)?;
        if let Some((repo, digest)) = github {
            if package::sha256_file(&file)? != digest {
                return Err(format!("{asset}: the download isn't what GitHub's digest says ({digest})"));
            }
            from_repo = Some(repo);
        }
        (file, url.unwrap_or(&asset).to_string())
    } else {
        let given = PathBuf::from(source);
        let file = dir.join(&name);
        if std::fs::canonicalize(&given).ok() != std::fs::canonicalize(&file).ok() {
            std::fs::copy(&given, &file).map_err(|e| format!("{}: {e}", given.display()))?;
        }
        (file, url.map_or_else(|| format!("{}/{id}/{name}", alogs_plugins::DOWNLOAD_BASE), str::to_string))
    };
    // what it says about itself must be what is approved
    let manifest = package::manifest_in(&file)?;
    manifest.check_outside()?;
    if manifest.id != id || manifest.version.as_deref() != Some(version) {
        return Err(format!("the download is {} {} (its plugin.json), not {id} {version}", manifest.id, manifest.version.unwrap_or_default()));
    }
    let size = std::fs::metadata(&file).map_err(|e| e.to_string())?.len();
    if size > package::MAX_SIZE {
        return Err(format!("{:.0} MB is more than aLogs downloads ({} MB)", size as f64 / 1e6, package::MAX_SIZE / 1024 / 1024));
    }
    // the list so far, only if it is the owner's (never sign on top of a list nobody checked)
    let sig_file = signature_file(list_file);
    let mut list = if list_file.exists() {
        let text = std::fs::read(list_file).map_err(|e| format!("{}: {e}", list_file.display()))?;
        let sig = crate::read(&sig_file)?;
        approved::verify(&text, &sig, pubkey).map_err(|e| format!("{}: {e}; not signing on top of it", list_file.display()))?
    } else {
        ApprovedList { format: approved::FORMAT, ..Default::default() }
    };
    // approval is per plug-in (owner, 11 Dec 2026): its repository (from the release page, or kept from the list) lets
    // every later release reach players; versions the owner blocked stay blocked
    let earlier = list.get(id);
    let entry = Approved {
        id: id.into(), name: manifest.name.clone(), version: version.into(), min_alogs: manifest.min_alogs.clone().unwrap_or_default(),
        url: url.clone(), sha256: package::sha256_file(&file)?, size,
        repo: if pinned { None } else { from_repo.or_else(|| earlier.and_then(|e| e.repo.clone())) },
        blocked_versions: earlier.map(|e| e.blocked_versions.iter().filter(|v| *v != version).cloned().collect()).unwrap_or_default(),
    };
    let before = list.get(id).map(|p| p.version.clone());
    if before.as_deref().is_some_and(|b| alogs_plugins::newer(b, version)) {
        return Err(format!("{id} {} is on the list already, newer than {version}", before.unwrap_or_default()));
    }
    list.plugins.retain(|p| p.id != id);
    list.plugins.push(entry.clone());
    list.plugins.sort_by(|a, b| a.id.cmp(&b.id));
    list.issued = now.max(list.issued + 1);   // aLogs never takes a list older than the one it has
    let text = list.to_text();
    let signature = sign(text.as_bytes(), &format!("{COMMENT}\tissued:{}", list.issued), key)?;
    approved::verify(text.as_bytes(), &signature, pubkey).map_err(|e| format!("the new signature doesn't check against the app's public key ({e}): is {} the owner's key?", key.display()))?;
    crate::write(list_file, &text)?;
    crate::write(&sig_file, &signature)?;
    let publish = if url.starts_with("https://github.com/") {
        format!("the download is its release asset ({url}); upload both list files to R2 (plugins/approved.json and \
                 plugins/approved.json.sig), served at {}", alogs_plugins::LIST_URL)
    } else {
        format!("upload {} to {url}, then both list files beside {}", file.display(), alogs_plugins::LIST_URL)
    };
    Ok(format!(
        "approved: {id} {version}{} (sha256 {}, {:.1} MB, aLogs {} or newer)\n\
         {}\n\
         signed: {} and {}\n\
         to publish (ask the owner first): {publish}",
        before.map(|b| format!(" (was {b})")).unwrap_or_default(), entry.sha256, size as f64 / 1e6,
        if entry.min_alogs.is_empty() { "any" } else { &entry.min_alogs },
        match &entry.repo {
            Some(repo) => format!("updates: every release published in {repo} installs, with nothing to approve again"),
            None => "updates: only this version installs; approve each later one by hand (pinned)".to_string(),
        },
        list_file.display(), sig_file.display(),
    ))
}

/// `cargo xtask plugin-approve --org <org> [--remove]`: approves every repository of a GitHub organisation (each plug-in
/// it publishes as a release asset `<id>-<version>.zip` installs, with no entry of its own; an id on the list still
/// comes only from its own entry), or takes that approval back, and signs the list again. Uploads nothing.
pub fn org_line(org: &str, remove: bool, list_file: &Path, key: &Path, pubkey: &str, now: u64) -> Result<String> {
    if approved::split_repo(&format!("{org}/x")).is_none() {
        return Err(format!("{org:?} isn't a GitHub account name"));
    }
    let sig_file = signature_file(list_file);
    let mut list = if list_file.exists() {
        let text = std::fs::read(list_file).map_err(|e| format!("{}: {e}", list_file.display()))?;
        approved::verify(&text, &crate::read(&sig_file)?, pubkey).map_err(|e| format!("{}: {e}; not signing on top of it", list_file.display()))?
    } else {
        ApprovedList { format: approved::FORMAT, ..Default::default() }
    };
    let had = list.orgs.iter().any(|o| o.eq_ignore_ascii_case(org));
    if had != remove {
        return Ok(format!("{org} is {} on {} already: nothing signed", if remove { "not" } else { "approved" }, list_file.display()));
    }
    list.orgs.retain(|o| !o.eq_ignore_ascii_case(org));
    if !remove {
        list.orgs.push(org.to_string());
        list.orgs.sort_by_key(|o| o.to_ascii_lowercase());
    }
    list.issued = now.max(list.issued + 1);
    let text = list.to_text();
    let signature = sign(text.as_bytes(), &format!("{COMMENT}\tissued:{}", list.issued), key)?;
    approved::verify(text.as_bytes(), &signature, pubkey).map_err(|e| format!("the new signature doesn't check against the app's public key ({e}): is {} the owner's key?", key.display()))?;
    crate::write(list_file, &text)?;
    crate::write(&sig_file, &signature)?;
    Ok(format!(
        "{}\n\
         signed: {} and {}\n\
         to publish (ask the owner first): upload both list files to R2 (plugins/approved.json and plugins/approved.json.sig), \
         served at {}. aLogs before the org lines (0.1.43 and older) ignores the line and keeps to the plug-ins listed.",
        if remove {
            format!("{org}: no longer approved as a whole; its plug-ins without an entry of their own stop running at the next check")
        } else {
            format!("{org}: every repository it owns is approved; a plug-in it publishes as a release asset <id>-<version>.zip \
                     installs and updates with nothing to approve (ids on the list still come only from their own repository)")
        },
        list_file.display(), sig_file.display(), alogs_plugins::LIST_URL,
    ))
}

/// `cargo xtask plugin-block <id> <version> [--undo] [--list <approved.json>]`: withdraws a version of an approved
/// plug-in (aLogs never installs or runs it, whatever its repository publishes; one that runs it stops) or gives it
/// back, and signs the list again. Uploads nothing.
pub fn run_block(paths: &Paths, args: &[String]) -> Result<()> {
    let usage = "usage: cargo xtask plugin-block <id> <version | * for a plug-in approved by its org> [--undo] [--list <approved.json>]";
    let mut plain = Vec::new();
    let (mut undo, mut list) = (false, None);
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--undo" => undo = true,
            "--list" => list = Some(PathBuf::from(it.next().ok_or(usage)?)),
            other if other.starts_with("--") => return Err(format!("{other}: {usage}")),
            _ => plain.push(a.clone()),
        }
    }
    let [id, version] = plain.as_slice() else { return Err(usage.into()) };
    let list_file = list.unwrap_or_else(|| list_dir(paths).join("approved.json"));
    let pubkey = std::env::var("ALOGS_UPDATER_PUBKEY").ok().filter(|k| !k.is_empty()).map_or_else(|| crate::sign::pubkey(paths), Ok)?;
    println!("{}", block(id, version, undo, &list_file, &crate::sign::key_file(), &pubkey, crate::sign::now())?);
    Ok(())
}

pub fn block(id: &str, version: &str, undo: bool, list_file: &Path, key: &Path, pubkey: &str, now: u64) -> Result<String> {
    let sig_file = signature_file(list_file);
    let text = std::fs::read(list_file).map_err(|e| format!("{}: {e}", list_file.display()))?;
    let mut list = approved::verify(&text, &crate::read(&sig_file)?, pubkey).map_err(|e| format!("{}: {e}; not signing on top of it", list_file.display()))?;
    // a listed plug-in: its entry's blocked_versions; one approved by its org (no entry): the list's `blocked`, where
    // "*" withdraws every version of it
    let listed = list.get(id).is_some();
    if !(version == "*" && !listed) {
        semver::Version::parse(version).map_err(|e| format!("{version}: {e}"))?;
    }
    let versions = match list.plugins.iter_mut().find(|p| p.id == id) {
        Some(entry) => &mut entry.blocked_versions,
        None if !list.orgs.is_empty() => list.blocked.entry(id.to_string()).or_default(),
        None => return Err(format!("{id} isn't on the list")),
    };
    versions.retain(|v| v != version);
    if !undo {
        versions.push(version.to_string());
        versions.sort();
    }
    list.blocked.retain(|_, v| !v.is_empty());
    list.issued = now.max(list.issued + 1);
    let text = list.to_text();
    let signature = sign(text.as_bytes(), &format!("{COMMENT}\tissued:{}", list.issued), key)?;
    approved::verify(text.as_bytes(), &signature, pubkey).map_err(|e| format!("the new signature doesn't check against the app's public key ({e})"))?;
    crate::write(list_file, &text)?;
    crate::write(&sig_file, &signature)?;
    Ok(format!("{id} {version} {}; signed {} and its .sig: upload both to R2 (plugins/approved.json, .sig first)",
        if undo { "is allowed again" } else { "is blocked" }, list_file.display()))
}

fn signature_file(list: &Path) -> PathBuf {
    let mut name = list.as_os_str().to_os_string();
    name.push(".sig");
    PathBuf::from(name)
}

/// base64 of a minisign signature over `bytes` with `comment` signed in, by the key file (Tauri's form, empty password).
fn sign(bytes: &[u8], comment: &str, key_file: &Path) -> Result<String> {
    let wrapped = crate::read(key_file)?;
    let key_text = String::from_utf8(B64.decode(wrapped.trim()).map_err(|e| format!("the signing key isn't base64 ({e})"))?).map_err(|_| "the signing key isn't text inside".to_string())?;
    let key = minisign::SecretKeyBox::from_string(&key_text).and_then(|k| k.into_secret_key(Some(String::new())))
        .map_err(|e| format!("could not unlock the signing key {} ({e})", key_file.display()))?;
    let sig = minisign::sign(None, &key, std::io::Cursor::new(bytes), Some(comment), Some("aLogs approved plug-ins")).map_err(|e| e.to_string())?;
    Ok(B64.encode(sig.to_string()))
}

fn download(url: &str, to: &Path) -> Result<()> {
    let bytes = fetch(url, package::MAX_SIZE)?;
    std::fs::write(to, &bytes).map_err(|e| format!("{}: {e}", to.display()))
}

/// A URL (http/https, redirects followed: GitHub's assets) or a local file, read whole, refused past `limit` bytes.
fn fetch(source: &str, limit: u64) -> Result<Vec<u8>> {
    let mut bytes = Vec::new();
    if source.starts_with("https://") || source.starts_with("http://") {
        let response = ureq::get(source).set("user-agent", "aLogs-xtask").call().map_err(|e| format!("{source}: {e}"))?;
        std::io::Read::read_to_end(&mut std::io::Read::take(response.into_reader(), limit + 1), &mut bytes).map_err(|e| format!("{source}: {e}"))?;
    } else {
        let file = std::fs::File::open(source).map_err(|e| format!("{source}: {e}"))?;
        std::io::Read::read_to_end(&mut std::io::Read::take(file, limit + 1), &mut bytes).map_err(|e| format!("{source}: {e}"))?;
    }
    if bytes.len() as u64 > limit {
        return Err(format!("{source}: more than {limit} bytes"));
    }
    Ok(bytes)
}

/// A GitHub release page (https://github.com/<owner>/<repo>/releases/tag/<tag>) -> the address of its asset `name`
/// (what aLogs downloads), the repository ("owner/repo") and GitHub's sha256 digest of the asset; any other URL is
/// taken as the download itself.
fn release_asset(url: &str, name: &str) -> Result<(String, Option<(String, String)>)> {
    let Some(rest) = url.strip_prefix("https://github.com/") else { return Ok((url.to_string(), None)) };
    let parts: Vec<&str> = rest.trim_end_matches('/').splitn(5, '/').collect();
    let [owner, repo, "releases", "tag", tag] = parts.as_slice() else { return Ok((url.to_string(), None)) };
    let api = format!("https://api.github.com/repos/{owner}/{repo}/releases/tags/{tag}");
    let release: serde_json::Value = serde_json::from_slice(&fetch(&api, 1 << 22)?).map_err(|e| format!("{api}: {e}"))?;
    let asset = release["assets"].as_array().into_iter().flatten().find(|a| a["name"] == name)
        .ok_or_else(|| format!("{url} has no asset named {name}"))?;
    let address = asset["browser_download_url"].as_str().ok_or_else(|| format!("{name}: no download address"))?.to_string();
    let digest = asset["digest"].as_str().and_then(|d| d.strip_prefix("sha256:")).map(str::to_ascii_lowercase)
        .ok_or_else(|| format!("{name}: GitHub gives no sha256 digest for it"))?;
    Ok((address, Some((format!("{owner}/{repo}"), digest))))
}

/// Where `cargo xtask resources` reads the approved list: ALOGS_PLUGINS_LIST (a URL or a file, for tests) or aLogs' own.
pub fn list_source() -> String {
    std::env::var("ALOGS_PLUGINS_LIST").ok().filter(|s| !s.is_empty()).unwrap_or_else(|| alogs_plugins::LIST_URL.to_string())
}

/// The key the list is checked with: ALOGS_UPDATER_PUBKEY (tests), else the app's (tauri.conf.json).
pub fn list_pubkey(paths: &Paths) -> Result<String> {
    std::env::var("ALOGS_UPDATER_PUBKEY").ok().filter(|k| !k.is_empty()).map_or_else(|| crate::sign::pubkey(paths), Ok)
}

/// The newest approved release of each default plug-in in `ids` (installed and on out of the box: Sanctum Helper,
/// Aniimo Outings), put in `dest` (resources/plugins) for the installer: the signed list read once from `source` and
/// checked with `pubkey`; each release zip (kept in target/plugin-cache, fetched again only when missing or changed)
/// checked against the list's size and sha256 and its plugin.json against the entry, which must be on by default; the
/// zips and the one list (with its .sig) go into `dest`. Gives ((id, version) each, list issued).
pub fn bundle_approved(paths: &Paths, ids: &[&str], dest: &Path, source: &str, pubkey: &str) -> Result<(Vec<(String, String)>, u64)> {
    let list_bytes = fetch(source, 1 << 20)?;
    let sig = String::from_utf8(fetch(&format!("{source}.sig"), 1 << 14)?).map_err(|_| format!("{source}.sig isn't text"))?;
    let list = approved::verify(&list_bytes, &sig, pubkey).map_err(|e| format!("{source}: {e}"))?;
    let mut bundled = Vec::new();
    for id in ids {
        bundled.push((id.to_string(), bundle_one(paths, &list, id, dest, source)?));
    }
    // the installer carries the release zips, their records and the signed list that approved them (aLogs installs
    // each into its plug-ins folder at its start, plugin_host.rs seed_from_installer), never an unpacked copy
    std::fs::write(dest.join("approved.json"), &list_bytes).map_err(|e| format!("{}: {e}", dest.display()))?;
    std::fs::write(dest.join("approved.json.sig"), sig.as_bytes()).map_err(|e| format!("{}: {e}", dest.display()))?;
    Ok((bundled, list.issued))
}

/// One default plug-in of bundle_approved: its release zip and record in `dest`; gives its version.
fn bundle_one(paths: &Paths, list: &ApprovedList, id: &str, dest: &Path, source: &str) -> Result<String> {
    use alogs_plugins::release::{allowed, Release};
    let entry = list.get(id).ok_or_else(|| format!("{id} isn't on the approved list ({source}): approve it first (cargo xtask plugin-approve)"))?;
    // the release aLogs would offer (plugin_host.rs offered): the approved repository's latest that passes, else the
    // version the list pins; never a blocked one
    let pinned = Release::pinned(entry);
    let mut release = allowed(id, entry, &pinned).ok().map(|()| pinned);
    if let Some(repo) = &entry.repo {
        let api = format!("https://api.github.com/repos/{repo}/releases/latest");
        let latest = fetch(&api, 1 << 22).and_then(|b| serde_json::from_slice::<serde_json::Value>(&b).map_err(|e| format!("{api}: {e}")))
            .and_then(|r| Release::from_github(repo, id, &r));
        match latest {
            Ok(l) if allowed(id, entry, &l).is_ok() && release.as_ref().is_none_or(|r| alogs_plugins::newer(&l.version, &r.version)) => release = Some(l),
            Ok(_) => {}
            Err(why) => println!("{id}: {repo}'s latest release isn't taken ({why}); the list's version is bundled"),
        }
    }
    let release = release.ok_or_else(|| format!("{id}: no release of it may be installed (every one is blocked)"))?;
    let cache = paths.root.join("target").join("plugin-cache");
    std::fs::create_dir_all(&cache).map_err(|e| format!("{}: {e}", cache.display()))?;
    let zip = cache.join(format!("{id}-{}.zip", release.version));
    let fits = |file: &Path| std::fs::metadata(file).is_ok_and(|m| m.len() == release.size) && package::sha256_file(file).ok().as_deref() == Some(release.sha256.as_str());
    if !fits(&zip) {
        download(&release.url, &zip)?;
        if !fits(&zip) {
            let _ = std::fs::remove_file(&zip);
            return Err(format!("{}: the download doesn't match the approved list's size and sha256", release.url));
        }
    }
    let manifest = package::manifest_in(&zip)?;
    manifest.check_outside()?;
    if manifest.id != id || manifest.version.as_deref() != Some(release.version.as_str()) {
        return Err(format!("{}: its plugin.json says {} {}, the release {id} {}", release.url, manifest.id, manifest.version.unwrap_or_default(), release.version));
    }
    // on out of the box (its switch unset): a player who turned it off keeps it off
    if !manifest.default || manifest.opt_in {
        return Err(format!("{}: a default plug-in is on out of the box (its plugin.json needs \"default\": true and no \"opt_in\")", release.url));
    }
    std::fs::create_dir_all(dest).map_err(|e| format!("{}: {e}", dest.display()))?;
    crate::resources::copy(&zip, &dest.join(format!("{id}-{}.zip", release.version)))?;
    crate::write(&dest.join(format!("{id}.release.json")), &serde_json::to_string_pretty(&release).map_err(|e| e.to_string())?)?;
    Ok(release.version)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plugin_zip(dir: &Path, version: &str) -> PathBuf {
        let src = dir.join(format!("src-{version}"));
        std::fs::create_dir_all(&src).unwrap();
        std::fs::write(src.join("plugin.json"), format!(r#"{{"id": "demo", "name": "Demo", "version": "{version}", "page": "page.html",
            "needs": [], "min_alogs": "0.1.40", "updates": "approved", "exe": "demo.exe"}}"#)).unwrap();
        std::fs::write(src.join("demo.exe"), format!("MZ {version}")).unwrap();
        std::fs::write(src.join("page.html"), "<p>demo</p>").unwrap();
        let zip = dir.join(format!("built-{version}.zip"));
        package::pack(&src, &zip).unwrap();
        zip
    }

    /// --pinned (a plug-in from outside AniiLogs): no repository on the entry, and the summary says only this version
    /// installs.
    #[test]
    fn pinned_approval_keeps_no_repository() {
        let dir = std::env::temp_dir().join(format!("alogs-xtask-pinned-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let (key, pubkey) = crate::sign::tests::test_key(&dir);
        let list = dir.join("list").join("approved.json");
        let v1 = plugin_zip(&dir, "1.0.0");
        let said = approve_with("demo", "1.0.0", v1.to_str().unwrap(), None, &list, &key, &pubkey, 100, true).unwrap();
        assert!(said.contains("only this version installs"), "{said}");
        let read = approved::verify(&std::fs::read(&list).unwrap(), &std::fs::read_to_string(signature_file(&list)).unwrap(), &pubkey).unwrap();
        assert_eq!(read.get("demo").unwrap().repo, None);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// --org: the org line goes on and off the signed list, which stays the owner's; an org's plug-in (no entry) can be
    /// blocked by version or wholly ("*").
    #[test]
    fn an_org_line_on_and_off() {
        let dir = std::env::temp_dir().join(format!("alogs-xtask-org-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let (key, pubkey) = crate::sign::tests::test_key(&dir);
        let list = dir.join("list").join("approved.json");
        let read = || approved::verify(&std::fs::read(&list).unwrap(), &std::fs::read_to_string(signature_file(&list)).unwrap(), &pubkey).unwrap();
        // on a list with a plug-in already: kept, the line added
        let v1 = plugin_zip(&dir, "1.0.0");
        approve("demo", "1.0.0", v1.to_str().unwrap(), None, &list, &key, &pubkey, 100).unwrap();
        assert!(block("idyll", "0.5.0", false, &list, &key, &pubkey, 105).unwrap_err().contains("isn't on the list"), "no org line yet");
        let said = org_line("AniiLogs", false, &list, &key, &pubkey, 110).unwrap();
        assert!(said.contains("every repository it owns is approved") && said.contains("ask the owner first"), "{said}");
        let l = read();
        assert_eq!((l.orgs.clone(), l.issued, l.plugins.len()), (vec!["AniiLogs".to_string()], 110, 1));
        assert!(org_line("aniilogs", false, &list, &key, &pubkey, 120).unwrap().contains("nothing signed"), "already there, whatever the case");
        assert!(org_line("Anii/Logs", false, &list, &key, &pubkey, 120).is_err());
        // an org's plug-in blocked, wholly, and given back
        block("idyll", "0.5.0", false, &list, &key, &pubkey, 130).unwrap();
        assert!(read().blocks("idyll", "0.5.0"));
        block("idyll", "*", false, &list, &key, &pubkey, 140).unwrap();
        assert!(read().blocks("idyll", "9.9.9"));
        block("idyll", "*", true, &list, &key, &pubkey, 150).unwrap();
        block("idyll", "0.5.0", true, &list, &key, &pubkey, 160).unwrap();
        assert!(read().blocked.is_empty());
        assert!(block("demo", "*", false, &list, &key, &pubkey, 165).is_err(), "a listed plug-in is withdrawn by taking it off, not *");
        // off again
        org_line("AniiLogs", true, &list, &key, &pubkey, 170).unwrap();
        let l = read();
        assert!(l.orgs.is_empty() && l.issued == 170 && !std::fs::read_to_string(&list).unwrap().contains("orgs"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn approves_signs_and_replaces_a_version() {
        let dir = std::env::temp_dir().join(format!("alogs-xtask-approve-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let (key, pubkey) = crate::sign::tests::test_key(&dir);
        let list = dir.join("list").join("approved.json");

        let v1 = plugin_zip(&dir, "1.0.0");
        let said = approve("demo", "1.0.0", v1.to_str().unwrap(), None, &list, &key, &pubkey, 100).unwrap();
        assert!(said.contains("approved: demo 1.0.0"), "{said}");
        let read = approved::verify(&std::fs::read(&list).unwrap(), &std::fs::read_to_string(signature_file(&list)).unwrap(), &pubkey).unwrap();
        assert_eq!(read.issued, 100);
        let entry = read.get("demo").unwrap();
        assert_eq!((entry.version.as_str(), entry.min_alogs.as_str()), ("1.0.0", "0.1.40"));
        assert_eq!(entry.sha256, package::sha256_file(&v1).unwrap());
        assert_eq!(entry.url, format!("{}/demo/demo-1.0.0.zip", alogs_plugins::DOWNLOAD_BASE));
        assert!(list.with_file_name("demo-1.0.0.zip").exists(), "the download kept beside the list, to upload");

        // the next version replaces it, and the list is newer even when the clock isn't
        let v2 = plugin_zip(&dir, "1.1.0");
        approve("demo", "1.1.0", v2.to_str().unwrap(), Some("https://example.invalid/demo.zip"), &list, &key, &pubkey, 50).unwrap();
        let read = approved::verify(&std::fs::read(&list).unwrap(), &std::fs::read_to_string(signature_file(&list)).unwrap(), &pubkey).unwrap();
        assert_eq!((read.plugins.len(), read.issued, read.get("demo").unwrap().version.as_str()), (1, 101, "1.1.0"));
        assert_eq!(read.get("demo").unwrap().url, "https://example.invalid/demo.zip");

        // a version blocked, then given back; blocks are kept when the next version is approved
        block("demo", "1.2.0", false, &list, &key, &pubkey, 60).unwrap();
        let read = approved::verify(&std::fs::read(&list).unwrap(), &std::fs::read_to_string(signature_file(&list)).unwrap(), &pubkey).unwrap();
        assert_eq!((read.issued, read.get("demo").unwrap().blocked_versions.clone()), (102, vec!["1.2.0".to_string()]));
        let v3 = plugin_zip(&dir, "1.1.1");
        approve("demo", "1.1.1", v3.to_str().unwrap(), Some("https://example.invalid/demo3.zip"), &list, &key, &pubkey, 70).unwrap();
        let read = approved::verify(&std::fs::read(&list).unwrap(), &std::fs::read_to_string(signature_file(&list)).unwrap(), &pubkey).unwrap();
        assert_eq!(read.get("demo").unwrap().blocked_versions, vec!["1.2.0".to_string()]);
        block("demo", "1.2.0", true, &list, &key, &pubkey, 80).unwrap();
        let read = approved::verify(&std::fs::read(&list).unwrap(), &std::fs::read_to_string(signature_file(&list)).unwrap(), &pubkey).unwrap();
        assert!(read.get("demo").unwrap().blocked_versions.is_empty());
        assert!(block("other", "1.0.0", false, &list, &key, &pubkey, 90).unwrap_err().contains("isn't on the list"));

        // what it says about itself must match; an older version isn't approved over a newer one
        assert!(approve("demo", "2.0.0", v2.to_str().unwrap(), None, &list, &key, &pubkey, 200).unwrap_err().contains("not demo 2.0.0"));
        assert!(approve("demo", "1.0.0", v1.to_str().unwrap(), None, &list, &key, &pubkey, 200).unwrap_err().contains("newer than"));
        // a list changed by hand is never signed over
        std::fs::write(&list, std::fs::read_to_string(&list).unwrap().replace("1.1.1", "9.9.9")).unwrap();
        assert!(approve("demo", "1.1.0", v2.to_str().unwrap(), None, &list, &key, &pubkey, 300).unwrap_err().contains("not signing on top of it"));
        // another key than the app's
        let other = dir.join("other");
        std::fs::create_dir_all(&other).unwrap();
        let (other_key, _) = crate::sign::tests::test_key(&other);
        assert!(approve("demo", "1.0.0", v1.to_str().unwrap(), None, &dir.join("fresh").join("approved.json"), &other_key, &pubkey, 1).unwrap_err().contains("owner's key"));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
