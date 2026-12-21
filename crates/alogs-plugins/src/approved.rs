//! The approved list: one JSON file naming each plug-in the owner approved, signed with his key (the updater's
//! minisign key, kept on his PC in %USERPROFILE%\.tauri; never in CI or a repository). Its public key is compiled
//! into aLogs (tauri.conf.json's updater pubkey). aLogs installs nothing that isn't on it and nothing whose download
//! doesn't match its checksum.
//!
//! `approved.json`, and beside it `approved.json.sig` (base64 of the minisign signature, the form Tauri keeps its own
//! in), whose signed comment starts with [`COMMENT`]:
//!
//! ```json
//! {
//!   "format": 1,
//!   "issued": 1765400000,                  // unix seconds: aLogs never takes a list older than the one it has
//!   "plugins": [
//!     {"id": "sanctum", "name": "Sanctum Helper", "version": "1.0.0", "min_alogs": "0.1.40",
//!      "url": "https://.../sanctum-1.0.0.zip", "sha256": "<64 hex>", "size": 15900000}
//!   ],
//!   "orgs": ["AniiLogs"],                  // optional: every repository of these GitHub orgs is approved (release.rs)
//!   "blocked": {"some-id": ["1.0.3"]}       // optional: withdrawn versions of plug-ins without an entry ("*": all)
//! }
//! ```
//!
//! `cargo xtask plugin-approve` writes and signs it.

use base64::Engine;
use serde::{Deserialize, Serialize};

/// The start of the signed comment of every approved list's signature: a signature of anything else the key signs (an
/// installer) is never taken for one.
pub const COMMENT: &str = "alogs-plugins-list";

/// The list format aLogs reads.
pub const FORMAT: u32 = 1;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Approved {
    pub id: String,
    pub name: String,
    /// The version the list pins, with its download (`url`, `sha256`, `size`): the latest one approved by hand. Builds
    /// before 0.1.40 B12 install only this one; newer ones take the plug-in's latest release from `repo`.
    pub version: String,
    #[serde(default)]
    pub min_alogs: String,
    pub url: String,
    pub sha256: String,
    pub size: u64,
    /// The plug-in's GitHub repository ("AniiLogs/SanctumHelper"). Owner, 11 Dec 2026: approval is per plug-in, so
    /// every release published there reaches players (crate::release), checked against GitHub's own asset digest.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub repo: Option<String>,
    /// Versions the owner withdrew: never installed or run, whatever the repository publishes.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub blocked_versions: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ApprovedList {
    pub format: u32,
    pub issued: u64,
    pub plugins: Vec<Approved>,
    /// GitHub organisations whose repositories are approved as a whole (owner, 21 Dec 2026: "AniiLogs"): a release of
    /// any repository the org owns that carries `<id>-<version>.zip` installs like a listed plug-in's (crate::release::
    /// approved_by), with no entry per plug-in. An id in `plugins` never comes from anywhere but its own entry. Builds
    /// before this field ignore it and keep to `plugins`, so `format` stays 1.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub orgs: Vec<String>,
    /// Withdrawn versions of plug-ins that have no entry of their own (an org's), per id; `"*"` withdraws every version
    /// of it. A listed plug-in's are in its entry's `blocked_versions` (both count).
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub blocked: std::collections::BTreeMap<String, Vec<String>>,
}

/// A repository named "owner/name" as GitHub allows it, split; None for anything else (a path, a URL, a third part).
pub fn split_repo(repo: &str) -> Option<(&str, &str)> {
    let (owner, name) = repo.split_once('/')?;
    let fine = |s: &str| !s.is_empty() && s.len() <= 100 && !s.starts_with('.') && s.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'));
    (fine(owner) && fine(name)).then_some((owner, name))
}

impl ApprovedList {
    pub fn get(&self, id: &str) -> Option<&Approved> {
        self.plugins.iter().find(|p| p.id == id)
    }

    /// The approved org that owns `repo` ("AniiLogs/IdyllHelper" -> "AniiLogs"): its owner, compared exactly but for
    /// case (GitHub's names ignore case). A fork or a repository moved to anyone else has another owner: never.
    pub fn org_of(&self, repo: &str) -> Option<&str> {
        let (owner, _) = split_repo(repo)?;
        self.orgs.iter().find(|o| o.eq_ignore_ascii_case(owner)).map(String::as_str)
    }

    /// Whether the owner withdrew this version of plug-in `id` (its entry's `blocked_versions`, or `blocked`).
    pub fn blocks(&self, id: &str, version: &str) -> bool {
        self.get(id).is_some_and(|e| e.blocked_versions.iter().any(|v| v == version))
            || self.blocked.get(id).is_some_and(|vs| vs.iter().any(|v| v == version || v == "*"))
    }

    /// The list as it is written and signed (pretty, one plug-in after another; the bytes are what's signed).
    pub fn to_text(&self) -> String {
        serde_json::to_string_pretty(self).expect("the list writes") + "\n"
    }
}

fn unwrap_b64(what: &str, wrapped: &str) -> Result<String, String> {
    let bytes = base64::engine::general_purpose::STANDARD.decode(wrapped.trim()).map_err(|e| format!("{what} isn't base64 ({e})"))?;
    String::from_utf8(bytes).map_err(|_| format!("{what} isn't text inside"))
}

/// The list, if `signature` (approved.json.sig's text) is the owner's over exactly these bytes. `pubkey` is the key
/// as tauri.conf.json keeps it (base64 of minisign's public key file).
pub fn verify(list: &[u8], signature: &str, pubkey: &str) -> Result<ApprovedList, String> {
    let key = minisign_verify::PublicKey::decode(&unwrap_b64("the public key", pubkey)?).map_err(|e| format!("the public key: {e}"))?;
    let sig = minisign_verify::Signature::decode(&unwrap_b64("the signature", signature)?).map_err(|e| format!("the signature: {e}"))?;
    key.verify(list, &sig, false).map_err(|_| "the approved list's signature isn't the owner's".to_string())?;
    if !sig.trusted_comment().starts_with(COMMENT) {
        return Err("that signature isn't an approved list's".into());
    }
    let parsed: ApprovedList = serde_json::from_slice(list).map_err(|e| format!("the approved list: {e}"))?;
    if parsed.format != FORMAT {
        return Err(format!("the approved list's format {} isn't one this aLogs reads", parsed.format));
    }
    for p in &parsed.plugins {
        if p.sha256.len() != 64 || !p.sha256.chars().all(|c| c.is_ascii_hexdigit()) {
            return Err(format!("{}: its sha256 isn't 64 hex digits", p.id));
        }
    }
    for org in &parsed.orgs {
        if split_repo(&format!("{org}/x")).is_none() {
            return Err(format!("org {org:?} isn't a GitHub account name"));
        }
    }
    Ok(parsed)
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// A throwaway key, as Tauri keeps keys (base64 of minisign's files), and a signer like plugin-approve's.
    pub(crate) fn test_key() -> (minisign::SecretKey, String) {
        let pair = minisign::KeyPair::generate_unencrypted_keypair().unwrap();
        let public = base64::engine::general_purpose::STANDARD.encode(pair.pk.to_box().unwrap().to_string());
        (pair.sk, public)
    }

    pub(crate) fn sign(sk: &minisign::SecretKey, bytes: &[u8], comment: &str) -> String {
        let sig = minisign::sign(None, sk, std::io::Cursor::new(bytes), Some(comment), Some("test")).unwrap();
        base64::engine::general_purpose::STANDARD.encode(sig.to_string())
    }

    fn list() -> ApprovedList {
        ApprovedList { format: 1, issued: 1_765_400_000, plugins: vec![Approved {
            id: "sanctum".into(), name: "Sanctum Helper".into(), version: "1.0.0".into(), min_alogs: "0.1.40".into(),
            url: "https://example.invalid/sanctum-1.0.0.zip".into(), sha256: "ab".repeat(32), size: 10, repo: None, blocked_versions: vec![],
        }], ..Default::default() }
    }

    #[test]
    fn an_org_line() {
        let mut l = list();
        assert_eq!(l.org_of("AniiLogs/IdyllHelper"), None, "no org line: nothing by org");
        l.orgs = vec!["AniiLogs".into()];
        assert_eq!(l.org_of("AniiLogs/IdyllHelper"), Some("AniiLogs"));
        assert_eq!(l.org_of("aniilogs/IdyllHelper"), Some("AniiLogs"), "GitHub's names ignore case");
        for not in ["someone/IdyllHelper", "AniiLogs-fork/IdyllHelper", "xAniiLogs/IdyllHelper", "AniiLogs", "AniiLogs/", "AniiLogs/a/b",
            "AniiLogs/../evil", "https://github.com/AniiLogs/IdyllHelper", ""] {
            assert_eq!(l.org_of(not), None, "{not}");
        }
        // an older aLogs reads a list with org lines as before (the field is ignored), and this one reads one without
        let text = l.to_text();
        assert!(text.contains("\"orgs\""));
        #[derive(Deserialize)]
        struct Old { format: u32, plugins: Vec<Approved> }
        let old: Old = serde_json::from_str(&text).unwrap();
        assert_eq!((old.format, old.plugins.len()), (1, 1));
        assert!(!list().to_text().contains("orgs"), "no empty org line written");
        // withdrawn versions of plug-ins without an entry
        l.blocked.insert("idyll".into(), vec!["0.5.1".into()]);
        assert!(l.blocks("idyll", "0.5.1") && !l.blocks("idyll", "0.5.2"));
        l.blocked.insert("idyll".into(), vec!["*".into()]);
        assert!(l.blocks("idyll", "0.5.2"), "every version");
    }

    #[test]
    fn a_bad_org_line_is_refused() {
        let (sk, public) = test_key();
        let mut l = list();
        l.orgs = vec!["Anii/Logs".into()];
        let text = l.to_text();
        assert!(verify(text.as_bytes(), &sign(&sk, text.as_bytes(), COMMENT), &public).unwrap_err().contains("org"));
    }

    #[test]
    fn a_signed_list_reads() {
        let (sk, public) = test_key();
        let text = list().to_text();
        let sig = sign(&sk, text.as_bytes(), &format!("{COMMENT}\tissued:1765400000"));
        assert_eq!(verify(text.as_bytes(), &sig, &public).unwrap(), list());
        // one byte changed: refused
        let changed = text.replace("1.0.0", "1.0.1");
        assert!(verify(changed.as_bytes(), &sig, &public).is_err());
        // another key's signature: refused
        let (other, _) = test_key();
        assert!(verify(text.as_bytes(), &sign(&other, text.as_bytes(), COMMENT), &public).is_err());
        // the owner's key over the same bytes, but not signed as a list (an installer's comment): refused
        assert!(verify(text.as_bytes(), &sign(&sk, text.as_bytes(), "timestamp:1\tfile:aLogs.exe"), &public).unwrap_err().contains("isn't an approved list's"));
    }

    #[test]
    fn a_list_that_isnt_signed_is_refused() {
        // a key that doesn't match: base64 of a minisign public key file and of a made-up signature
        let b64 = |s: &str| base64::engine::general_purpose::STANDARD.encode(s);
        let key = b64("untrusted comment: minisign public key\nRWTHzCX0X5Eud0cJ0CNHhdN4P1LD3e3hJ47rkr/k15WYvO9U9t3Xt8Zz\n");
        let list = br#"{"format": 1, "issued": 1, "plugins": []}"#;
        assert!(verify(list, &b64("nothing"), &key).is_err());
        assert!(verify(list, "%%%", &key).is_err());
    }
}
