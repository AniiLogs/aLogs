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
//!
//! Since 21 Dec 2026 the list may also approve whole GitHub organisations (`orgs`): a plug-in the list doesn't name is
//! installable when its release is the own release of a repository such an org owns, by the same rules (`approved_by`).

use crate::approved::{Approved, ApprovedList};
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

    /// Whether its download is `repo`'s own asset `<id>-<version>.zip` of its tag (`v<version>` or `<version>`).
    pub fn from_repo(&self, repo: &str, id: &str) -> bool {
        let want = format!("https://github.com/{repo}/releases/download/{}/{id}-{}.zip", self.tag, self.version);
        let tag_fine = self.tag.strip_prefix('v').unwrap_or(&self.tag) == self.version;
        tag_fine && same_repo(&self.repo, repo) && self.url.eq_ignore_ascii_case(&want)
    }

    /// A plug-in in a release of an org repository (`/repos/<repo>/releases/latest`): the one asset named
    /// `<id>-<version>.zip` for the release's tag, with a usable id, read as `from_github` reads a listed plug-in's.
    /// None when the release carries no plug-in (an app's installer, say) or more than one.
    pub fn plugin_in(repo: &str, release: &serde_json::Value) -> Option<(String, Release)> {
        let tag = release["tag_name"].as_str()?;
        let suffix = format!("-{}.zip", tag.strip_prefix('v').unwrap_or(tag));
        let mut ids = release["assets"].as_array().into_iter().flatten().filter_map(|a| a["name"].as_str()?.strip_suffix(suffix.as_str()))
            .filter(|id| !id.is_empty() && id.len() <= 32 && id.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-'));
        let id = ids.next()?.to_string();
        if ids.next().is_some() {
            return None;
        }
        Release::from_github(repo, &id, release).ok().map(|r| (id, r))
    }
}

/// Whether the signed `list` lets aLogs install or run `release` of plug-in `id`, the one check for both:
/// - never a withdrawn version (`ApprovedList::blocks`);
/// - an id the list names comes only from its own entry (`allowed`: its repository, or the version it pins), so no
///   org repository can take over a listed plug-in;
/// - any other id only from a repository an approved org owns (`ApprovedList::orgs`), as that repository's own asset.
pub fn approved_by(list: &ApprovedList, id: &str, release: &Release) -> Result<(), crate::installed::Refusal> {
    use crate::installed::Refusal;
    if list.blocks(id, &release.version) {
        return Err(Refusal::Blocked);
    }
    match list.get(id) {
        Some(entry) => allowed(id, entry, release),
        None if list.org_of(&release.repo).is_some() && release.from_repo(&release.repo, id) => Ok(()),
        None => Err(Refusal::NotListed),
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

    fn org_list() -> ApprovedList {
        ApprovedList { format: 1, issued: 1, plugins: vec![entry()], orgs: vec!["AniiLogs".into()], ..Default::default() }
    }

    fn idyll(repo: &str, version: &str) -> serde_json::Value {
        github(&format!("v{version}"), &format!("idyll-{version}.zip"),
            &format!("https://github.com/{repo}/releases/download/v{version}/idyll-{version}.zip"), Some(&format!("sha256:{}", "cc".repeat(32))))
    }

    #[test]
    fn a_plug_in_of_an_approved_org() {
        let list = org_list();
        let (id, r) = Release::plugin_in("AniiLogs/IdyllHelper", &idyll("AniiLogs/IdyllHelper", "0.5.0")).unwrap();
        assert_eq!((id.as_str(), r.version.as_str()), ("idyll", "0.5.0"));
        assert_eq!(approved_by(&list, "idyll", &r), Ok(()));
        // no org line: not approved
        let mut none = org_list();
        none.orgs.clear();
        assert_eq!(approved_by(&none, "idyll", &r), Err(crate::installed::Refusal::NotListed));
        // a release that carries no plug-in, or two
        let app = github("v0.1.43", "aLogs_0.1.43_x64-setup.exe", "https://github.com/AniiLogs/aLogs/releases/download/v0.1.43/aLogs_0.1.43_x64-setup.exe", Some(&format!("sha256:{}", "dd".repeat(32))));
        assert!(Release::plugin_in("AniiLogs/aLogs", &app).is_none());
        let mut two = idyll("AniiLogs/IdyllHelper", "0.5.0");
        let mut other = two["assets"][0].clone();
        other["name"] = "other-0.5.0.zip".into();
        two["assets"].as_array_mut().unwrap().push(other);
        assert!(Release::plugin_in("AniiLogs/IdyllHelper", &two).is_none());
    }

    /// Rule 1: an id the list names only ever comes from its own repository, whatever an org repository publishes.
    #[test]
    fn an_org_repository_cant_take_a_listed_id() {
        let list = org_list();
        let fake = github("v9.0.0", "sanctum-9.0.0.zip", "https://github.com/AniiLogs/SomethingElse/releases/download/v9.0.0/sanctum-9.0.0.zip",
            Some(&format!("sha256:{}", "ee".repeat(32))));
        let (id, r) = Release::plugin_in("AniiLogs/SomethingElse", &fake).unwrap();
        assert_eq!(id, "sanctum");
        assert_eq!(approved_by(&list, "sanctum", &r), Err(crate::installed::Refusal::NotListed));
        // its own repository's release still installs
        let own = Release::from_github("AniiLogs/SanctumHelper", "sanctum", &github("v1.0.2", "sanctum-1.0.2.zip",
            "https://github.com/AniiLogs/SanctumHelper/releases/download/v1.0.2/sanctum-1.0.2.zip", Some(&format!("sha256:{}", "bb".repeat(32))))).unwrap();
        assert_eq!(approved_by(&list, "sanctum", &own), Ok(()));
    }

    /// Rule 2: only repositories the approved org owns; forks, moved repositories and look-alike owners don't count.
    #[test]
    fn only_the_orgs_own_repositories() {
        let list = org_list();
        for repo in ["someone/IdyllHelper", "AniiLogs-x/IdyllHelper", "xAniiLogs/IdyllHelper"] {
            let (_, r) = Release::plugin_in(repo, &idyll(repo, "0.5.0")).unwrap();
            assert_eq!(approved_by(&list, "idyll", &r), Err(crate::installed::Refusal::NotListed), "{repo}");
        }
        // case doesn't matter to GitHub, so not here either
        let (_, r) = Release::plugin_in("aniilogs/IdyllHelper", &idyll("aniilogs/IdyllHelper", "0.5.0")).unwrap();
        assert_eq!(approved_by(&list, "idyll", &r), Ok(()));
        // a record that says the org's repository but downloads from elsewhere (a moved repository's address)
        let (_, mut r) = Release::plugin_in("AniiLogs/IdyllHelper", &idyll("AniiLogs/IdyllHelper", "0.5.0")).unwrap();
        r.url = "https://github.com/someone/IdyllHelper/releases/download/v0.5.0/idyll-0.5.0.zip".into();
        assert_eq!(approved_by(&list, "idyll", &r), Err(crate::installed::Refusal::NotListed));
        // and a release asset of another repository isn't read as this one's
        assert!(Release::plugin_in("AniiLogs/IdyllHelper", &idyll("someone/IdyllHelper", "0.5.0")).is_none());
    }

    /// Rule 3: withdrawn versions stay withdrawn for an org's plug-in.
    #[test]
    fn an_orgs_plug_in_can_be_blocked() {
        let mut list = org_list();
        let (_, r) = Release::plugin_in("AniiLogs/IdyllHelper", &idyll("AniiLogs/IdyllHelper", "0.5.0")).unwrap();
        list.blocked.insert("idyll".into(), vec!["0.5.0".into()]);
        assert_eq!(approved_by(&list, "idyll", &r), Err(crate::installed::Refusal::Blocked));
        list.blocked.insert("idyll".into(), vec!["*".into()]);
        assert_eq!(approved_by(&list, "idyll", &r), Err(crate::installed::Refusal::Blocked));
        // a listed plug-in's own blocked versions still count through approved_by
        let mut listed = org_list();
        listed.plugins[0].blocked_versions = vec!["1.0.2".into()];
        let own = Release::from_github("AniiLogs/SanctumHelper", "sanctum", &github("v1.0.2", "sanctum-1.0.2.zip",
            "https://github.com/AniiLogs/SanctumHelper/releases/download/v1.0.2/sanctum-1.0.2.zip", Some(&format!("sha256:{}", "bb".repeat(32))))).unwrap();
        assert_eq!(approved_by(&listed, "sanctum", &own), Err(crate::installed::Refusal::Blocked));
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
