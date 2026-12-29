//! The file: `<aLogs' data folder>/history/<UID>.jsonl`, one per character.
//!
//! Every line is whole by itself: the state of one run (`run`; the last line about a run counts), a run deleted
//! (`gone`), everything until a moment deleted (`cleared`), or the takeover of earlier runs done (`taken_over`). A line
//! goes to the disk with one write and is flushed, so a crash or a power cut can only cost the line being written: a
//! torn line is skipped when the file is read, and the next one starts on a line of its own. Deleting rewrites the
//! file (a new one, then a rename), so what was deleted is gone from the disk. The meter and the app both write, each
//! write under the folder's lock.
//!
//! A run can have a small picture of its result, `history/pictures/<UID>/<run>.jpg`; it goes with its run.

use crate::run::Run;
use serde_json::{Value, json};
use std::collections::{HashMap, HashSet};
use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

/// The format's version. A line of a newer one is kept as it is and not shown.
pub const VERSION: u64 = 1;
/// A file with this many lines that no longer count, and more of them than of others, is rewritten without them.
const COMPACT_AT: usize = 300;
/// The folder of the small pictures, one folder in it per character.
const PICTURES: &str = "pictures";

#[derive(Clone, Debug)]
pub struct Store {
    dir: PathBuf,
}

/// A file as read.
#[derive(Debug, Default)]
pub struct Loaded {
    /// By when they began.
    pub runs: Vec<Run>,
    pub taken_over: bool,
    /// Lines that can't be read (torn by a crash).
    pub torn: usize,
    /// Lines of a newer aLogs.
    pub newer: usize,
    /// Every line that still counts, as it stands in the file.
    lines: Vec<String>,
    /// How many don't.
    waste: usize,
    /// The deletions that still apply.
    gone: HashSet<String>,
    cleared: Option<f64>,
}

impl Store {
    /// The record in aLogs' data folder. Nothing is made on the disk until something is written.
    pub fn new(data: &Path) -> Store {
        Store { dir: data.join(crate::FOLDER) }
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }

    /// A character's file. None for a UID that isn't plain letters and digits.
    pub fn path(&self, uid: &str) -> Option<PathBuf> {
        let plain = !uid.is_empty() && uid.len() <= 40 && uid.chars().all(|c| c.is_ascii_alphanumeric());
        plain.then(|| self.dir.join(format!("{uid}.jsonl")))
    }

    /// The characters with a file.
    pub fn characters(&self) -> Vec<String> {
        let mut out: Vec<String> = fs::read_dir(&self.dir)
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|e| e.file_name().to_str()?.strip_suffix(".jsonl").map(str::to_string))
            .filter(|u| self.path(u).is_some())
            .collect();
        out.sort();
        out
    }

    fn file(&self, uid: &str) -> io::Result<PathBuf> {
        self.path(uid).ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "not a character's UID"))
    }

    /// Held until it is dropped.
    fn lock(&self) -> io::Result<File> {
        fs::create_dir_all(&self.dir)?;
        let f = OpenOptions::new().create(true).truncate(false).write(true).open(self.dir.join(".lock"))?;
        f.lock()?;
        Ok(f)
    }

    /// A missing file is an empty record; one that can't be read is an error (never taken for empty).
    pub fn load(&self, uid: &str) -> io::Result<Loaded> {
        let mut bytes = Vec::new();
        match File::open(self.file(uid)?) {
            Ok(mut f) => f.read_to_end(&mut bytes)?,
            Err(e) if e.kind() == io::ErrorKind::NotFound => 0,
            Err(e) => return Err(e),
        };
        Ok(parse(&bytes))
    }

    /// The state of one run: a new one, or what is known of it now.
    pub fn put(&self, uid: &str, run: &Run) -> io::Result<()> {
        self.put_all(uid, std::slice::from_ref(run))
    }

    pub fn put_all(&self, uid: &str, runs: &[Run]) -> io::Result<()> {
        let mut text = String::new();
        for r in runs {
            text += &line(json!({"op": "run", "run": r}));
        }
        self.append(uid, &text)
    }

    /// The runs of older files, and in the same write that it is done.
    pub fn take_over(&self, uid: &str, runs: &[Run], now: f64) -> io::Result<()> {
        let mut text = String::new();
        for r in runs {
            text += &line(json!({"op": "run", "run": r}));
        }
        text += &line(json!({"op": "taken_over", "at": now, "runs": runs.len()}));
        self.append(uid, &text)
    }

    /// Where a run's small picture is, or would be.
    fn picture_path(&self, uid: &str, id: &str) -> Option<PathBuf> {
        let plain = !id.is_empty() && id.len() <= 80 && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-');
        self.path(uid).filter(|_| plain).map(|_| self.dir.join(PICTURES).join(uid).join(format!("{id}.jpg")))
    }

    /// A run's small picture of its result, None without one.
    pub fn picture(&self, uid: &str, id: &str) -> Option<PathBuf> {
        self.picture_path(uid, id).filter(|p| p.is_file())
    }

    /// Keeps it (a JPEG) with its run, in place of an earlier one. A run that isn't in the record gets none.
    pub fn put_picture(&self, uid: &str, id: &str, jpeg: &[u8]) -> io::Result<()> {
        let path = self.picture_path(uid, id).ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "not a run's id"))?;
        let _held = self.lock()?;
        if !self.load(uid)?.runs.iter().any(|r| r.id == id) {
            return Ok(());
        }
        fs::create_dir_all(path.parent().expect("a folder"))?;
        let tmp = path.with_extension("tmp");
        fs::write(&tmp, jpeg)?;
        fs::rename(&tmp, &path)
    }

    /// The folder of a character's small pictures.
    pub fn pictures_dir(&self, uid: &str) -> Option<PathBuf> {
        self.path(uid).map(|_| self.dir.join(PICTURES).join(uid))
    }

    /// The runs that have a small picture, with its size in bytes: the folder is read once for all of them.
    pub fn pictures(&self, uid: &str) -> HashMap<String, u64> {
        let files = self.pictures_dir(uid).and_then(|d| fs::read_dir(d).ok()).into_iter().flatten().flatten();
        files.filter_map(|e| Some((e.file_name().to_str()?.strip_suffix(".jpg")?.to_string(), e.metadata().ok()?.len()))).collect()
    }

    /// How much room a character's record takes, in bytes: its runs, and their pictures.
    pub fn space(&self, uid: &str) -> (u64, u64) {
        let Some(file) = self.path(uid) else { return (0, 0) };
        (fs::metadata(file).map_or(0, |m| m.len()), self.pictures(uid).values().sum())
    }

    /// Pictures whose run is no longer in the record go.
    fn sweep(&self, uid: &str) -> io::Result<()> {
        let l = self.load(uid)?;
        if l.newer > 0 {
            return Ok(()); // (one may be of a run only a newer aLogs can read)
        }
        let ids: HashSet<&str> = l.runs.iter().map(|r| r.id.as_str()).collect();
        for e in fs::read_dir(self.dir.join(PICTURES).join(uid)).into_iter().flatten().flatten() {
            if !e.path().file_stem().and_then(|s| s.to_str()).is_some_and(|s| ids.contains(s)) {
                fs::remove_file(e.path())?;
            }
        }
        Ok(())
    }

    fn append(&self, uid: &str, text: &str) -> io::Result<()> {
        if text.is_empty() {
            return Ok(());
        }
        let path = self.file(uid)?;
        let _held = self.lock()?;
        let mut f = OpenOptions::new().create(true).truncate(false).read(true).write(true).open(path)?;
        let len = f.seek(SeekFrom::End(0))?;
        let mut last = [b'\n'];
        if len > 0 {
            f.seek(SeekFrom::End(-1))?;
            f.read_exact(&mut last)?;
        }
        // the last line was cut off: ours starts on a line of its own
        let text = if last[0] == b'\n' { text.to_string() } else { format!("\n{text}") };
        f.write_all(text.as_bytes())?;
        f.sync_all()
    }

    /// Deletes runs for good. The meter may still know one of them: what it writes about it later doesn't count.
    pub fn delete(&self, uid: &str, ids: &[String]) -> io::Result<()> {
        self.rewrite(uid, |l| l.gone.extend(ids.iter().cloned()))?;
        self.delete_pictures(uid, ids)
    }

    fn delete_pictures(&self, uid: &str, ids: &[String]) -> io::Result<()> {
        for p in ids.iter().filter_map(|id| self.picture(uid, id)) {
            fs::remove_file(p)?;
        }
        Ok(())
    }

    /// Deletes every run that began until now.
    pub fn delete_all(&self, uid: &str, now: f64) -> io::Result<()> {
        let mut ids = vec![];
        self.rewrite(uid, |l| {
            ids = l.runs.iter().filter(|r| r.at <= now).map(|r| r.id.clone()).collect();
            l.cleared = Some(l.cleared.map_or(now, |c| c.max(now)));
            // earlier runs aren't taken over again after that
            l.taken_over = true;
        })?;
        // (by name too: with a newer aLogs' lines in the file no other picture is looked at)
        self.delete_pictures(uid, &ids)
    }

    /// Lines that no longer count leave the file once there are many of them.
    pub fn tidy(&self, uid: &str) -> io::Result<()> {
        let l = self.load(uid)?;
        if l.waste < COMPACT_AT || l.waste < l.lines.len() {
            return Ok(());
        }
        self.rewrite(uid, |_| {})
    }

    fn rewrite(&self, uid: &str, change: impl FnOnce(&mut Loaded)) -> io::Result<()> {
        let path = self.file(uid)?;
        let _held = self.lock()?;
        let mut l = self.load(uid)?;
        change(&mut l);
        let mut out = String::new();
        for text in &l.lines {
            let counts = match serde_json::from_str::<Value>(text).ok().and_then(|v| run_of(&v)) {
                Some(r) => !l.gone.contains(&r.id) && l.cleared.is_none_or(|c| r.at > c),
                None => true, // (a newer aLogs' line)
            };
            if counts {
                out += text;
                out.push('\n');
            }
        }
        let mut gone: Vec<&String> = l.gone.iter().collect();
        gone.sort();
        for id in gone {
            out += &line(json!({"op": "gone", "id": id}));
        }
        if let Some(c) = l.cleared {
            out += &line(json!({"op": "cleared", "until": c}));
        }
        if l.taken_over {
            out += &line(json!({"op": "taken_over"}));
        }
        let tmp = path.with_extension("tmp");
        let mut f = File::create(&tmp)?;
        f.write_all(out.as_bytes())?;
        f.sync_all()?;
        drop(f);
        fs::rename(&tmp, &path)?;
        self.sweep(uid)
    }
}

fn line(mut v: Value) -> String {
    let m = v.as_object_mut().expect("an object");
    m.insert("v".into(), json!(VERSION));
    format!("{v}\n")
}

fn run_of(v: &Value) -> Option<Run> {
    if v.get("v")?.as_u64()? != VERSION || v.get("op")?.as_str()? != "run" {
        return None;
    }
    serde_json::from_value(v.get("run")?.clone()).ok()
}

fn parse(bytes: &[u8]) -> Loaded {
    let mut l = Loaded::default();
    // each run's newest state, in the order the runs came
    let mut order: Vec<String> = vec![];
    let mut newest: HashMap<String, (Run, String)> = HashMap::new();
    let mut later: Vec<String> = vec![];
    for raw in bytes.split(|b| *b == b'\n') {
        let text = String::from_utf8_lossy(raw);
        let text = text.trim_matches(|c: char| c == '\0' || c.is_whitespace());
        if text.is_empty() {
            continue;
        }
        let Some(v) = serde_json::from_str::<Value>(text).ok().filter(Value::is_object) else {
            l.torn += 1;
            l.waste += 1;
            continue;
        };
        let version = v.get("v").and_then(Value::as_u64).unwrap_or(0);
        if version > VERSION {
            l.newer += 1;
            later.push(text.to_string());
            continue;
        }
        match v.get("op").and_then(Value::as_str).unwrap_or("") {
            "run" => match run_of(&v) {
                Some(r) => {
                    if newest.contains_key(&r.id) {
                        l.waste += 1;
                    } else {
                        order.push(r.id.clone());
                    }
                    newest.insert(r.id.clone(), (r, text.to_string()));
                }
                None => {
                    l.torn += 1;
                    l.waste += 1;
                }
            },
            "gone" => {
                if let Some(id) = v.get("id").and_then(Value::as_str) {
                    l.gone.insert(id.to_string());
                }
            }
            "cleared" => {
                if let Some(t) = v.get("until").and_then(Value::as_f64) {
                    l.cleared = Some(l.cleared.map_or(t, |c| c.max(t)));
                }
            }
            "taken_over" => l.taken_over = true,
            _ => {
                l.torn += 1;
                l.waste += 1;
            }
        }
    }
    for id in order {
        let Some((run, text)) = newest.remove(&id) else { continue };
        if l.gone.contains(&id) || l.cleared.is_some_and(|c| run.at <= c) {
            l.waste += 1;
            continue;
        }
        l.runs.push(run);
        l.lines.push(text);
    }
    l.lines.extend(later);
    l.runs.sort_by(|a, b| a.at.total_cmp(&b.at));
    l
}
