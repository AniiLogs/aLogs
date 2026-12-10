//! Plug-ins of their own (GitHub issue 340): packing one, and the owner's approval of one.
//!
//!   cargo xtask plugin-pack <folder> [<out.zip>]
//!       a plug-in's folder (plugin.json at its top) as the zip aLogs downloads; checks its plugin.json first
//!   cargo xtask plugin-pack sanctum [<out.zip>]
//!       Sanctum Helper as aLogs builds it: target/release/SanctumHelper.exe, its Assets and crates/alogs-sanctum/plugin.json
//!   cargo xtask plugin-approve <id> <version> <file-or-url> [--url <download url>] [--list <approved.json>]
//!       hashes the download, puts it on the approved list (in place of that plug-in's last version) and signs the list
//!       with the owner's key (the updater's, %USERPROFILE%\.tauri\alogs-updater.key, or the file ALOGS_UPDATER_KEY
//!       names). Nothing is uploaded: it says which files go where.
//!
//! The list is kept on this PC, in builds/plugins/ at the top of the main checkout (git-ignored), with each download
//! approved from a file beside it. The private key never leaves this PC: approving happens here, never in CI.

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
    let [what, rest @ ..] = args else { return Err("usage: cargo xtask plugin-pack <folder>|sanctum [<out.zip>]".into()) };
    let folder = if what == "sanctum" { sanctum_folder(paths)? } else { PathBuf::from(what) };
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

/// Sanctum Helper laid out as its download: the release build, its Assets (as `cargo xtask resources` finds them) and
/// its plugin.json, in target/plugin-sanctum.
fn sanctum_folder(paths: &Paths) -> Result<PathBuf> {
    let exe = paths.release().join("SanctumHelper.exe");
    if !exe.exists() {
        return Err(format!("{} is missing: build it with cargo build --release -p alogs-sanctum", exe.display()));
    }
    let assets = crate::resources::sanctum_assets(paths)?;
    let dir = paths.root.join("target").join("plugin-sanctum");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    crate::resources::copy(&exe, &dir.join("SanctumHelper.exe"))?;
    crate::resources::copy(&assets, &dir.join("Assets"))?;
    crate::resources::copy(&paths.root.join("crates").join("alogs-sanctum").join("plugin.json"), &dir.join("plugin.json"))?;
    Ok(dir)
}

pub fn run_approve(paths: &Paths, args: &[String]) -> Result<()> {
    let usage = "usage: cargo xtask plugin-approve <id> <version> <file-or-url> [--url <download url>] [--list <approved.json>]";
    let mut plain = Vec::new();
    let (mut url, mut list) = (None, None);
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--url" => url = Some(it.next().ok_or(usage)?.clone()),
            "--list" => list = Some(PathBuf::from(it.next().ok_or(usage)?)),
            other if other.starts_with("--") => return Err(format!("{other}: {usage}")),
            _ => plain.push(a.clone()),
        }
    }
    let [id, version, source] = plain.as_slice() else { return Err(usage.into()) };
    let list_file = list.unwrap_or_else(|| list_dir(paths).join("approved.json"));
    let key = crate::sign::key_file();
    let pubkey = std::env::var("ALOGS_UPDATER_PUBKEY").ok().filter(|k| !k.is_empty()).map_or_else(|| crate::sign::pubkey(paths), Ok)?;
    let done = approve(id, version, source, url.as_deref(), &list_file, &key, &pubkey, crate::sign::now())?;
    println!("{done}");
    Ok(())
}

/// Puts `id` `version` on the list at `list_file` and signs it. `source`: a file, or a URL to download (which is
/// then also where aLogs downloads it from). Returns what to upload where.
#[allow(clippy::too_many_arguments)]
pub fn approve(id: &str, version: &str, source: &str, url: Option<&str>, list_file: &Path, key: &Path, pubkey: &str, now: u64) -> Result<String> {
    let dir = list_file.parent().map(Path::to_path_buf).unwrap_or_default();
    std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let name = format!("{id}-{version}.zip");
    let (file, url) = if source.starts_with("https://") || source.starts_with("http://") {
        let file = dir.join(&name);
        download(source, &file)?;
        (file, url.unwrap_or(source).to_string())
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
        ApprovedList { format: approved::FORMAT, issued: 0, plugins: Vec::new() }
    };
    let entry = Approved {
        id: id.into(), name: manifest.name.clone(), version: version.into(), min_alogs: manifest.min_alogs.clone().unwrap_or_default(),
        url: url.clone(), sha256: package::sha256_file(&file)?, size,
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
    Ok(format!(
        "approved: {id} {version}{} (sha256 {}, {:.1} MB, aLogs {} or newer)\n\
         signed: {} and {}\n\
         to publish (ask the owner first): upload {} to {url}, then both list files beside {}",
        before.map(|b| format!(" (was {b})")).unwrap_or_default(), entry.sha256, size as f64 / 1e6,
        if entry.min_alogs.is_empty() { "any" } else { &entry.min_alogs },
        list_file.display(), sig_file.display(), file.display(), alogs_plugins::LIST_URL,
    ))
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
    let response = ureq::get(url).call().map_err(|e| format!("{url}: {e}"))?;
    let mut bytes = Vec::new();
    std::io::Read::read_to_end(&mut std::io::Read::take(response.into_reader(), package::MAX_SIZE + 1), &mut bytes).map_err(|e| format!("{url}: {e}"))?;
    std::fs::write(to, &bytes).map_err(|e| format!("{}: {e}", to.display()))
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

        // what it says about itself must match; an older version isn't approved over a newer one
        assert!(approve("demo", "2.0.0", v2.to_str().unwrap(), None, &list, &key, &pubkey, 200).unwrap_err().contains("not demo 2.0.0"));
        assert!(approve("demo", "1.0.0", v1.to_str().unwrap(), None, &list, &key, &pubkey, 200).unwrap_err().contains("newer than"));
        // a list changed by hand is never signed over
        std::fs::write(&list, std::fs::read_to_string(&list).unwrap().replace("1.1.0", "9.9.9")).unwrap();
        assert!(approve("demo", "1.1.0", v2.to_str().unwrap(), None, &list, &key, &pubkey, 300).unwrap_err().contains("not signing on top of it"));
        // another key than the app's
        let other = dir.join("other");
        std::fs::create_dir_all(&other).unwrap();
        let (other_key, _) = crate::sign::tests::test_key(&other);
        assert!(approve("demo", "1.0.0", v1.to_str().unwrap(), None, &dir.join("fresh").join("approved.json"), &other_key, &pubkey, 1).unwrap_err().contains("owner's key"));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
