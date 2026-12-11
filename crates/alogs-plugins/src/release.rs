//! One release of an approved plug-in: what aLogs installs (owner, 11 Dec 2026: "if it's an approved plug-in, it should
//! go through automatically, including updates"). The signed list approves a plug-in and names its GitHub repository;
//! each release published there is installable when
//! - it is that repository's own release (its asset's address is `https://github.com/<repo>/releases/download/...`),
//! - its asset is named `<id>-<version>.zip` for the release's tag (`v<version>`), and is no draft or pre-release,
//! - GitHub's own sha256 digest of the asset is known (computed by GitHub when the file is uploaded, so the plug-in's
//!   own workflow can't make it say something else; aLogs checks the download against it),
//! - the owner hasn't blocked that version (`blocked_versions`), and the plug-in is still on the list.
//! The zip's own plugin.json must then name the same id and version (installed.rs).
//!
//! A list without `repo` (or an older aLogs) uses the version the list pins (`Release::pinned`).

use crate::approved::Approved;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Release {
    /// "AniiLogs/SanctumHelper"; empty for a pinned version of a list without a repository.
    pub repo: String,
    pub tag: String,
    pub version: String,
    pub url: String,
    pub size: u64,
    /// 64 lower-case hex digits: GitHub's digest of the asset (or the list's, for a pinned version).
    pub sha256: String,
}

fn same_repo(a: &str, b: &str) -> bool {
    a.eq_ignore_ascii_case(b)
}

impl Release {
    /// The plug-in's release from GitHub's answer for a release (`/repos/<repo>/releases/latest`), or why it isn't one.
    pub fn from_github(repo: &str, id: &str, release: &serde_json::Value) -> Result<Release, String> {
        if release["draft"] == true || release["prerelease"] == true {
            return Err("a draft or pre-release".into());
        }
        let tag = release["tag_name"].as_str().ok_or("no tag")?.to_string();
        let version = tag.strip_prefix('v').unwrap_or(&tag).to_string();
        semver::Version::parse(&version).map_err(|e| format!("tag {tag:?} isn't v<version> ({e})"))?;
        let name = format!("{id}-{version}.zip");
        let asset = release["assets"].as_array().into_iter().flatten().find(|a| a["name"] == name.as_str())
            .ok_or_else(|| format!("release {tag} has no asset named {name}"))?;
        let url = asset["browser_download_url"].as_str().ok_or("no download address")?.to_string();
        let digest = asset["digest"].as_str().and_then(|d| d.strip_prefix("sha256:")).map(str::to_ascii_lowercase)
            .filter(|d| d.len() == 64 && d.chars().all(|c| c.is_ascii_hexdigit()))
            .ok_or_else(|| format!("{name} has no sha256 digest from GitHub"))?;
        let size = asset["size"].as_u64().ok_or("no size")?;
        let r = Release { repo: repo.to_string(), tag, version, url, size, sha256: digest };
        if !r.from_repo(repo, id) {
            return Err(format!("{} isn't {repo}'s own release asset", r.url));
        }
        Ok(r)
    }

    /// The version the list pins, as a release.
    pub fn pinned(entry: &Approved) -> Release {
        Release {
            repo: entry.repo.clone().unwrap_or_default(), tag: format!("v{}", entry.version), version: entry.version.clone(),
            url: entry.url.clone(), size: entry.size, sha256: entry.sha256.clone(),
        }
    }

    /// Whether its download is `repo`'s own asset `<id>-<version>.zip` of its tag.
    pub fn from_repo(&self, repo: &str, id: &str) -> bool {
        let want = format!("https://github.com/{repo}/releases/download/{}/{id}-{}.zip", self.tag, self.version);
        same_repo(&self.repo, repo) && self.url.eq_ignore_ascii_case(&want)
    }
}

/// Whether the signed list's `entry` lets aLogs install or run `release` of plug-in `id`: not a blocked version, and
/// either the version the list pins (same sha256) or a release of the plug-in's approved repository.
pub fn allowed(id: &str, entry: &Approved, release: &Release) -> Result<(), crate::installed::Refusal> {
    use crate::installed::Refusal;
    if entry.blocked_versions.iter().any(|v| *v == release.version) {
        return Err(Refusal::Blocked);
    }
    if release.version == entry.version && release.sha256 == entry.sha256 {
        return Ok(());
    }
    match &entry.repo {
        Some(repo) if release.from_repo(repo, id) => Ok(()),
        _ => Err(Refusal::NotListed),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn github(tag: &str, asset: &str, url: &str, digest: Option<&str>) -> serde_json::Value {
        let mut a = serde_json::json!({ "name": asset, "browser_download_url": url, "size": 10 });
        if let Some(d) = digest {
            a["digest"] = d.into();
        }
        serde_json::json!({ "tag_name": tag, "draft": false, "prerelease": false, "assets": [a] })
    }

    fn entry() -> Approved {
        Approved { id: "sanctum".into(), name: "Sanctum Helper".into(), version: "1.0.1".into(), min_alogs: "0.1.40".into(),
            url: "https://github.com/AniiLogs/SanctumHelper/releases/download/v1.0.1/sanctum-1.0.1.zip".into(), sha256: "aa".repeat(32),
            size: 10, repo: Some("AniiLogs/SanctumHelper".into()), blocked_versions: vec![] }
    }

    #[test]
    fn a_release_of_the_approved_repository() {
        let ok = github("v1.0.2", "sanctum-1.0.2.zip", "https://github.com/AniiLogs/SanctumHelper/releases/download/v1.0.2/sanctum-1.0.2.zip", Some(&format!("sha256:{}", "BB".repeat(32))));
        let r = Release::from_github("AniiLogs/SanctumHelper", "sanctum", &ok).unwrap();
        assert_eq!((r.version.as_str(), r.sha256.as_str()), ("1.0.2", "bb".repeat(32).as_str()));
        assert_eq!(allowed("sanctum", &entry(), &r), Ok(()));
        // the pinned version is allowed by its sha256 even without a repository
        let mut no_repo = entry();
        no_repo.repo = None;
        assert_eq!(allowed("sanctum", &no_repo, &Release::pinned(&no_repo)), Ok(()));
        assert!(allowed("sanctum", &no_repo, &r).is_err(), "an unpinned release needs the repository");
        // blocked
        let mut blocked = entry();
        blocked.blocked_versions = vec!["1.0.2".into()];
        assert_eq!(allowed("sanctum", &blocked, &r), Err(crate::installed::Refusal::Blocked));
    }

    #[test]
    fn what_isnt_a_release_alogs_takes() {
        let repo = "AniiLogs/SanctumHelper";
        let url = "https://github.com/AniiLogs/SanctumHelper/releases/download/v1.0.2/sanctum-1.0.2.zip";
        let digest = format!("sha256:{}", "bb".repeat(32));
        assert!(Release::from_github(repo, "sanctum", &github("v1.0.2", "sanctum-1.0.2.zip", url, None)).unwrap_err().contains("no sha256 digest"));
        assert!(Release::from_github(repo, "sanctum", &github("v1.0.2", "other-1.0.2.zip", url, Some(&digest))).is_err(), "another plug-in's asset");
        assert!(Release::from_github(repo, "sanctum", &github("latest", "sanctum-latest.zip", url, Some(&digest))).is_err(), "no version tag");
        let elsewhere = "https://github.com/someone/fork/releases/download/v1.0.2/sanctum-1.0.2.zip";
        assert!(Release::from_github(repo, "sanctum", &github("v1.0.2", "sanctum-1.0.2.zip", elsewhere, Some(&digest))).unwrap_err().contains("isn't"));
        let mut pre = github("v1.0.2", "sanctum-1.0.2.zip", url, Some(&digest));
        pre["prerelease"] = true.into();
        assert!(Release::from_github(repo, "sanctum", &pre).is_err());
        // a release of another repository, though the list names this one
        let mut r = Release::from_github(repo, "sanctum", &github("v1.0.2", "sanctum-1.0.2.zip", url, Some(&digest))).unwrap();
        r.repo = "someone/fork".into();
        r.url = elsewhere.into();
        assert!(allowed("sanctum", &entry(), &r).is_err());
    }
}
