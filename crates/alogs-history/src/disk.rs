//! The file calls of `store` and `place`. In every build that players get this is `std::fs` and nothing else.
//!
//! With the feature `faults`, which only tests switch on, each call first asks whoever watches its folder (`watch`). A
//! test can so make a drive full, take it away or close aLogs right before any single file operation.

#[cfg(not(feature = "faults"))]
pub(crate) use std::fs::*;

#[cfg(feature = "faults")]
pub use watched::*;

#[cfg(feature = "faults")]
mod watched {
    use std::fs;
    use std::io::{self, Read, Seek, SeekFrom, Write};
    use std::path::{Path, PathBuf};
    use std::sync::{Arc, Mutex};

    pub use std::fs::{remove_dir_all, DirEntry, Metadata, ReadDir};

    /// A file operation that is about to happen: its name and its path. `locked` and `unlock` tell of a lock held.
    pub type Hook = Arc<dyn Fn(&'static str, &Path) -> io::Result<()> + Send + Sync>;
    static HOOKS: Mutex<Vec<(PathBuf, Hook)>> = Mutex::new(Vec::new());

    /// Asks `hook` before each operation at this path or below it, whatever letter case it is written in.
    pub fn watch(root: &Path, hook: Hook) {
        HOOKS.lock().unwrap_or_else(|e| e.into_inner()).push((plain(root), hook));
    }

    pub fn unwatch(root: &Path) {
        HOOKS.lock().unwrap_or_else(|e| e.into_inner()).retain(|(r, _)| *r != plain(root));
    }

    fn plain(p: &Path) -> PathBuf {
        PathBuf::from(p.to_string_lossy().to_lowercase()).components().collect()
    }

    fn hook(path: &Path) -> Option<Hook> {
        let path = plain(path);
        HOOKS.lock().unwrap_or_else(|e| e.into_inner()).iter().find(|(r, _)| path.starts_with(r)).map(|(_, h)| h.clone())
    }

    fn ask(what: &'static str, path: &Path) -> io::Result<()> {
        hook(path).map_or(Ok(()), |h| h(what, path))
    }

    pub fn read(p: impl AsRef<Path>) -> io::Result<Vec<u8>> {
        ask("read", p.as_ref())?;
        fs::read(p)
    }

    pub fn write(p: impl AsRef<Path>, bytes: impl AsRef<[u8]>) -> io::Result<()> {
        ask("write", p.as_ref())?;
        fs::write(p, bytes)
    }

    pub fn metadata(p: impl AsRef<Path>) -> io::Result<Metadata> {
        ask("look", p.as_ref())?;
        fs::metadata(p)
    }

    pub fn exists(p: impl AsRef<Path>) -> io::Result<bool> {
        match ask("look", p.as_ref()) {
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(false), // (as the real one says it)
            asked => asked.and_then(|_| fs::exists(p)),
        }
    }

    pub fn canonicalize(p: impl AsRef<Path>) -> io::Result<PathBuf> {
        ask("look", p.as_ref())?;
        fs::canonicalize(p)
    }

    pub fn read_dir(p: impl AsRef<Path>) -> io::Result<ReadDir> {
        ask("list", p.as_ref())?;
        fs::read_dir(p)
    }

    pub fn create_dir_all(p: impl AsRef<Path>) -> io::Result<()> {
        ask("make folder", p.as_ref())?;
        fs::create_dir_all(p)
    }

    pub fn remove_file(p: impl AsRef<Path>) -> io::Result<()> {
        ask("remove", p.as_ref())?;
        fs::remove_file(p)
    }

    pub fn remove_dir(p: impl AsRef<Path>) -> io::Result<()> {
        ask("remove folder", p.as_ref())?;
        fs::remove_dir(p)
    }

    pub fn rename(from: impl AsRef<Path>, to: impl AsRef<Path>) -> io::Result<()> {
        ask("rename", to.as_ref())?;
        fs::rename(from, to)
    }

    pub struct File {
        file: fs::File,
        path: PathBuf,
        locked: std::cell::Cell<bool>,
    }

    impl File {
        fn at(path: &Path, file: io::Result<fs::File>) -> io::Result<File> {
            Ok(File { file: file?, path: path.to_path_buf(), locked: false.into() })
        }

        pub fn open(p: impl AsRef<Path>) -> io::Result<File> {
            ask("read", p.as_ref())?;
            File::at(p.as_ref(), fs::File::open(&p))
        }

        pub fn create(p: impl AsRef<Path>) -> io::Result<File> {
            ask("create", p.as_ref())?;
            File::at(p.as_ref(), fs::File::create(&p))
        }

        pub fn create_new(p: impl AsRef<Path>) -> io::Result<File> {
            ask("create", p.as_ref())?;
            File::at(p.as_ref(), fs::File::create_new(&p))
        }

        pub fn lock(&self) -> io::Result<()> {
            ask("lock", &self.path)?;
            self.file.lock()?;
            self.locked.set(true);
            ask("locked", &self.path)
        }

        /// (a watched folder is a test's: its files needn't outlive a power cut, and the test has thousands of them)
        pub fn sync_all(&self) -> io::Result<()> {
            match hook(&self.path) {
                Some(h) => h("sync", &self.path),
                None => self.file.sync_all(),
            }
        }
    }

    impl Drop for File {
        fn drop(&mut self) {
            if self.locked.get() {
                let _ = ask("unlock", &self.path);
            }
        }
    }

    impl Read for File {
        fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
            self.file.read(buf)
        }
    }

    impl Seek for File {
        fn seek(&mut self, to: SeekFrom) -> io::Result<u64> {
            self.file.seek(to)
        }
    }

    impl Write for File {
        fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
            self.write_all(buf).map(|_| buf.len())
        }

        /// What breaks it off leaves half of it there, as a full drive or a power cut does.
        fn write_all(&mut self, buf: &[u8]) -> io::Result<()> {
            let (first, rest) = buf.split_at(if hook(&self.path).is_some() { buf.len() / 2 } else { 0 });
            self.file.write_all(first)?;
            ask("write", &self.path)?;
            self.file.write_all(rest)
        }

        fn flush(&mut self) -> io::Result<()> {
            self.file.flush()
        }
    }

    pub struct OpenOptions(fs::OpenOptions);

    impl OpenOptions {
        #[allow(clippy::new_without_default)]
        pub fn new() -> OpenOptions {
            OpenOptions(fs::OpenOptions::new())
        }

        pub fn create(&mut self, on: bool) -> &mut Self {
            self.0.create(on);
            self
        }

        pub fn truncate(&mut self, on: bool) -> &mut Self {
            self.0.truncate(on);
            self
        }

        pub fn read(&mut self, on: bool) -> &mut Self {
            self.0.read(on);
            self
        }

        pub fn write(&mut self, on: bool) -> &mut Self {
            self.0.write(on);
            self
        }

        pub fn open(&self, p: impl AsRef<Path>) -> io::Result<File> {
            ask("create", p.as_ref())?;
            File::at(p.as_ref(), self.0.open(&p))
        }
    }
}
