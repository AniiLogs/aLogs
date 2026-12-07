//! Signs an update file for the app's updater (tauri-plugin-updater) with the version its feed announces.
//! app/sign-update.mjs until Dec 2026.
//!
//! `tauri build` signs the installer with the app's plain version ("0.1.28"), but the feeds announce each build as
//! "0.1.28+rc.17" so builds of one version can be told apart, and the updater refuses an update whose signed version
//! differs from the announced one ("The update was signed for version 0.1.28 but the update endpoint announced
//! version 0.1.28+rc.17"). So each build's installer is signed again here, as minisign (what Tauri uses) with
//! "version:<version>+rc.<n>" in the signed trusted comment, using the same key (%USERPROFILE%\.tauri).
//!
//! The signing is the minisign crate's, the one Tauri's own signer uses; the check afterwards is minisign-verify's,
//! called the way the app's updater calls it (crates/alogs-app/src/update.rs). The Node script signed with plain
//! Ed25519, which gives the same bytes every time; this crate's signatures differ from run to run, as Tauri's own
//! do, and both kinds pass the same check.
//!
//!   cargo xtask sign-update <file> <version> [key file]     writes <file>.sig
//!   cargo xtask verify-update <file> [public key]           checks <file>.sig as the updater will; prints what was signed

use std::path::{Path, PathBuf};

use base64::Engine;

use crate::paths::Paths;
use crate::Result;

const B64: base64::engine::GeneralPurpose = base64::engine::general_purpose::STANDARD;

/// The key kept on this PC, never in the project: %USERPROFILE%\.tauri\alogs-updater.key, or the file
/// ALOGS_UPDATER_KEY names (a key kept elsewhere, or a throwaway one to rehearse a build with).
pub fn key_file() -> PathBuf {
    if let Some(file) = std::env::var_os("ALOGS_UPDATER_KEY").filter(|file| !file.is_empty()) {
        return PathBuf::from(file);
    }
    let home = std::env::var_os("USERPROFILE").or_else(|| std::env::var_os("HOME")).map(PathBuf::from).unwrap_or_default();
    home.join(".tauri").join("alogs-updater.key")
}

/// Base64 of a text (the form Tauri keeps keys and signatures in), decoded.
fn unwrap_text(what: &str, wrapped: &str) -> Result<String> {
    let bytes = B64.decode(wrapped.trim()).map_err(|e| format!("{what} isn't base64 ({e})"))?;
    String::from_utf8(bytes).map_err(|_| format!("{what} isn't text inside"))
}

/// The trusted comment a build's signature carries: when, which file, and the version the feed announces.
pub fn trusted_comment(seconds: u64, file: &Path, version: &str) -> String {
    format!("timestamp:{seconds}\tfile:{}\tversion:{version}", file.file_name().map(|n| n.to_string_lossy()).unwrap_or_default())
}

/// Writes `<file>.sig` (Tauri's format: base64 of the minisign signature) with `version` in its trusted comment.
/// The key file is Tauri's (base64 of an rsign secret key, encrypted with an empty password).
pub fn sign_update(file: &Path, version: &str, key_file: &Path, seconds: u64) -> Result<String> {
    let key_text = unwrap_text("the signing key", &crate::read(key_file)?)?;
    let key = minisign::SecretKeyBox::from_string(&key_text).and_then(|key| key.into_secret_key(Some(String::new())))
        .map_err(|e| format!("could not unlock the signing key {} (not a minisign key, or it has a password): {e}", key_file.display()))?;
    let trusted = trusted_comment(seconds, file, version);
    let data = std::fs::File::open(file).map_err(|e| format!("{}: {e}", file.display()))?;
    let signature = minisign::sign(None, &key, data, Some(&trusted), Some("signature from tauri secret key")).map_err(|e| format!("signing {}: {e}", file.display()))?;
    crate::write(&signature_file(file), &B64.encode(signature.to_string()))?;
    Ok(trusted)
}

pub fn signature_file(file: &Path) -> PathBuf {
    let mut name = file.as_os_str().to_os_string();
    name.push(".sig");
    PathBuf::from(name)
}

/// Checks `<file>.sig` against the app's public key (tauri.conf.json's updater pubkey), the way the updater will.
/// The signed trusted comment.
pub fn verify_update(file: &Path, pubkey: &str) -> Result<String> {
    let key = minisign_verify::PublicKey::decode(&unwrap_text("the public key", pubkey)?).map_err(|e| format!("the public key: {e}"))?;
    let sig_file = signature_file(file);
    let signature = minisign_verify::Signature::decode(&unwrap_text(&sig_file.display().to_string(), &crate::read(&sig_file)?)?).map_err(|e| format!("{}: {e}", sig_file.display()))?;
    let data = std::fs::read(file).map_err(|e| format!("{}: {e}", file.display()))?;
    key.verify(&data, &signature, true).map_err(|e| format!("{}: signature does not verify ({e})", sig_file.display()))?;
    Ok(signature.trusted_comment().to_string())
}

/// The app's updater public key (crates/alogs-app/tauri.conf.json).
pub fn pubkey(paths: &Paths) -> Result<String> {
    let conf: serde_json::Value = crate::read_json(&paths.conf())?;
    conf["plugins"]["updater"]["pubkey"].as_str().map(str::to_string).ok_or_else(|| format!("{}: no plugins.updater.pubkey", paths.conf().display()))
}

pub fn now() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

/// `cargo xtask sign-update <file> <version> [key file]`
pub fn run_sign(args: &[String]) -> Result<()> {
    let [file, version, rest @ ..] = args else { return Err("usage: cargo xtask sign-update <file> <version> [key file]".into()) };
    let key = rest.first().map_or_else(key_file, PathBuf::from);
    println!("signed: {}", sign_update(Path::new(file), version, &key, now())?.replace('\t', "  "));
    Ok(())
}

/// `cargo xtask verify-update <file> [public key]`
pub fn run_verify(paths: &Paths, args: &[String]) -> Result<()> {
    let [file, rest @ ..] = args else { return Err("usage: cargo xtask verify-update <file> [public key]".into()) };
    let pubkey = match rest.first() {
        Some(key) => key.clone(),
        None => pubkey(paths)?,
    };
    println!("update signature: {}", verify_update(Path::new(file), &pubkey)?.replace('\t', "  "));
    Ok(())
}

#[cfg(test)]
pub mod tests {
    use super::*;

    /// A throwaway key pair, made here: the key file as Tauri keeps it, and the public key as tauri.conf.json has it.
    pub fn test_key(dir: &Path) -> (PathBuf, String) {
        let pair = minisign::KeyPair::generate_encrypted_keypair(Some(String::new())).unwrap();
        let key_file = dir.join("test-updater.key");
        std::fs::write(&key_file, B64.encode(pair.sk.to_box(None).unwrap().to_string())).unwrap();
        (key_file, B64.encode(pair.pk.to_box().unwrap().to_string()))
    }

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("alogs-xtask-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// Signed here, checked the way the app's updater checks: the version the feed announces is in what was signed,
    /// and a changed file, another key's signature or a signature edited by hand don't pass.
    #[test]
    fn signs_for_the_announced_version_and_the_updater_check_passes() {
        let dir = scratch("sign");
        let (key, pubkey) = test_key(&dir);
        let installer = dir.join("aLogs_0.1.39_x64-setup.exe");
        std::fs::write(&installer, b"a made-up installer").unwrap();

        let trusted = sign_update(&installer, "0.1.39+rc.12", &key, 1_796_622_631).unwrap();
        assert_eq!(trusted, "timestamp:1796622631\tfile:aLogs_0.1.39_x64-setup.exe\tversion:0.1.39+rc.12");
        assert_eq!(verify_update(&installer, &pubkey).unwrap(), trusted);
        // the file, as Tauri's updater takes it: base64 of four lines
        let text = unwrap_text("sig", &std::fs::read_to_string(signature_file(&installer)).unwrap()).unwrap();
        let lines: Vec<&str> = text.split('\n').collect();
        assert_eq!(lines.len(), 5, "{text}");
        assert_eq!(lines[0], "untrusted comment: signature from tauri secret key");
        assert_eq!(lines[2], format!("trusted comment: {trusted}"));
        assert_eq!(lines[4], "");
        let signature = B64.decode(lines[1]).unwrap();
        assert_eq!((signature.len(), &signature[..2]), (74, &b"ED"[..]), "prehashed (\"ED\"), key id, signature");
        assert_eq!(B64.decode(lines[3]).unwrap().len(), 64);

        // a changed installer
        std::fs::write(&installer, b"a made-up installer, changed").unwrap();
        assert!(verify_update(&installer, &pubkey).unwrap_err().contains("does not verify"));
        std::fs::write(&installer, b"a made-up installer").unwrap();
        assert!(verify_update(&installer, &pubkey).is_ok());
        // the version in the signed comment changed by hand
        let edited = text.replace("version:0.1.39+rc.12", "version:0.1.39+rc.13");
        std::fs::write(signature_file(&installer), B64.encode(edited)).unwrap();
        assert!(verify_update(&installer, &pubkey).is_err());
        // another key's signature
        let other_dir = scratch("sign-other");
        let (other_key, _) = test_key(&other_dir);
        sign_update(&installer, "0.1.39+rc.12", &other_key, 1_796_622_631).unwrap();
        assert!(verify_update(&installer, &pubkey).is_err());
        // not a key
        std::fs::write(dir.join("not-a-key"), "bm90IGEga2V5").unwrap();
        assert!(sign_update(&installer, "0.1.39+rc.12", &dir.join("not-a-key"), 0).unwrap_err().contains("could not unlock the signing key"));
        let _ = std::fs::remove_dir_all(&dir);
        let _ = std::fs::remove_dir_all(&other_dir);
    }

    /// A key, its public key and a signed file left in %TEMP%\alogs-xtask-sign-by-hand, to try another signer or
    /// checker against them (how sign-update.mjs was compared with this before it left):
    /// `cargo test -p xtask sign::tests::files_by_hand -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn files_by_hand() {
        let dir = std::env::temp_dir().join("alogs-xtask-sign-by-hand");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let (key, pubkey) = test_key(&dir);
        std::fs::write(dir.join("pubkey.txt"), &pubkey).unwrap();
        for name in ["rust-signed.exe", "node-signed.exe"] {
            std::fs::write(dir.join(name), format!("a made-up installer, {name}")).unwrap();
        }
        sign_update(&dir.join("rust-signed.exe"), "0.1.39+rc.12", &key, now()).unwrap();
        println!("{}", dir.display());
    }
}
