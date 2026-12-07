//! Where the commands find everything (app/paths.mjs until Dec 2026): the Rust workspace at the top of the
//! repository (crates/, target/), and the bookkeeping that stays in app/ (CHANGELOG.md, betas.json). Every path is
//! absolute, so a command works from any folder.

use std::path::{Path, PathBuf};

use crate::Result;

/// A checkout of the repository.
pub struct Paths {
    /// the repository, with the workspace's Cargo.toml
    pub root: PathBuf,
}

impl Paths {
    /// The checkout this xtask belongs to: two folders up from its own (crates/xtask), as cargo says when it runs
    /// it, else as it was when it was built.
    pub fn here() -> Paths {
        let own = std::env::var_os("CARGO_MANIFEST_DIR").map_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")), PathBuf::from);
        Paths::at(own.join("..").join(".."))
    }

    pub fn at(root: impl AsRef<Path>) -> Paths {
        let root = root.as_ref();
        Paths { root: root.canonicalize().map_or_else(|_| root.to_path_buf(), strip_verbatim) }
    }

    /// app/: CHANGELOG.md, betas.json, the OCR helper
    pub fn app_dir(&self) -> PathBuf {
        self.root.join("app")
    }
    /// The Tauri app.
    pub fn krate(&self) -> PathBuf {
        self.root.join("crates").join("alogs-app")
    }
    pub fn conf(&self) -> PathBuf {
        self.krate().join("tauri.conf.json")
    }
    /// This build's version, RC and beta (the app's update.rs reads it).
    pub fn build_json(&self) -> PathBuf {
        self.krate().join("build.json")
    }
    /// The workspace's release build.
    pub fn release(&self) -> PathBuf {
        self.root.join("target").join("release")
    }
    pub fn bundle(&self) -> PathBuf {
        self.release().join("bundle")
    }
    /// Where the installers land.
    pub fn nsis(&self) -> PathBuf {
        self.bundle().join("nsis")
    }
    pub fn exe(&self) -> PathBuf {
        self.release().join("alogs-app.exe")
    }
    /// The map of the program's functions, written by crates/alogs-app/build.rs.
    pub fn map(&self) -> PathBuf {
        self.release().join("alogs-app.map")
    }

    /// The app's version (crates/alogs-app/tauri.conf.json).
    pub fn version(&self) -> Result<String> {
        let conf: serde_json::Value = crate::read_json(&self.conf())?;
        conf["version"].as_str().map(str::to_string).ok_or_else(|| format!("{}: no version", self.conf().display()))
    }

    /// Where a version's RC numbers are counted (the number of its last build), so they keep counting up.
    pub fn counter(&self, version: &str) -> PathBuf {
        self.bundle().join(format!("rc-{version}.txt"))
    }
    /// The B16 app's counter, from when betas were built in app/src-tauri: the Rust build carries on from its number.
    /// That app left the repository on 17 Nov 2026; a checkout from before keeps the folder (git-ignored), a fresh one
    /// has none.
    fn old_counter(&self, version: &str) -> PathBuf {
        self.app_dir().join("src-tauri").join("target").join("release").join("bundle").join(format!("rc-{version}.txt"))
    }

    /// The last RC number built of a version on this PC, by either build: the next one is one past it.
    pub fn last_rc(&self, version: &str) -> u64 {
        let read = |file: PathBuf| std::fs::read_to_string(file).ok().and_then(|text| crate::js::trim(&text).parse::<u64>().ok()).unwrap_or(0);
        read(self.counter(version)).max(read(self.old_counter(version)))
    }
}

/// `C:\...` for Windows' `\\?\C:\...` (what canonicalize gives): the form the Node scripts printed and other programs take.
fn strip_verbatim(path: PathBuf) -> PathBuf {
    match path.to_str().and_then(|s| s.strip_prefix(r"\\?\")) {
        Some(plain) if !plain.starts_with("UNC") => PathBuf::from(plain),
        _ => path,
    }
}

#[cfg(test)]
mod tests {
    use super::Paths;

    #[test]
    fn this_checkout() {
        let here = Paths::here();
        assert!(here.root.join("Cargo.toml").is_file(), "{:?}", here.root);
        assert!(here.conf().is_file() && here.app_dir().join("CHANGELOG.md").is_file());
        assert!(!here.root.to_string_lossy().starts_with(r"\\?\"), "{:?}", here.root);
        let version = here.version().unwrap();
        assert_eq!(version.split('.').count(), 3, "{version}");
        assert!(here.counter(&version).ends_with(format!("target/release/bundle/rc-{version}.txt")));
    }

    /// The counters: the higher of the Rust build's and the B16 app's, 0 for none or one that isn't a number.
    #[test]
    fn last_rc_is_the_higher_counter() {
        let dir = std::env::temp_dir().join(format!("alogs-xtask-paths-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let at = Paths::at(&dir);
        assert_eq!(at.last_rc("0.1.37"), 0);
        let (new, old) = (at.counter("0.1.37"), at.old_counter("0.1.37"));
        for file in [&new, &old] {
            std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        }
        std::fs::write(&new, "24").unwrap();
        assert_eq!(at.last_rc("0.1.37"), 24);
        std::fs::write(&old, "31\n").unwrap();
        assert_eq!(at.last_rc("0.1.37"), 31);
        std::fs::write(&old, "not a number").unwrap();
        assert_eq!(at.last_rc("0.1.37"), 24);
        assert_eq!(at.last_rc("0.1.38"), 0);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
