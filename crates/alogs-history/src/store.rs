//! The file: `<aLogs' data folder>/history/<UID>.jsonl`, one per character.
//!
//! Every line is whole by itself: the state of one run (`run`; the last line about a run counts), a run deleted
//! (`gone`), or the takeover of earlier runs done (`taken_over`). A line
//! goes to the disk with one write and is flushed, so a crash or a power cut can only cost the line being written: a
//! torn line is skipped when the file is read, and the next one starts on a line of its own. Deleting rewrites the
//! file (a new one, then a rename), so what was deleted is gone from the disk. The meter and the app both write, each
//! write under the folder's lock.
//!
//! A run can have small pictures, `history/pictures/<UID>/<run>.jpg` of its result and `<run>.battle.jpg` of its Battle
//! Data page; they go with their run.

use crate::disk::{self as fs, File, OpenOptions};
use crate::run::Run;
use crate::track::by_todays_rules;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::{HashMap, HashSet};
use std::io::{self, BufRead, BufReader, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

/// The format's version. A line of a newer one is kept as it is and not shown.
pub const VERSION: u64 = 1;
/// A file with this many lines that no longer count, and more of them than of others, is rewritten without them.
const COMPACT_AT: usize = 300;
/// The folder of the small pictures, one folder in it per character.
pub const PICTURES: &str = "pictures";

/// Which picture of a run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    Result,
    /// Interlink's second result page.
    Battle,
}

impl Page {
    /// The file's name without `.jpg`.
    pub fn stem(self, id: &str) -> String {
        match self {
            Page::Result => id.to_string(),
            Page::Battle => format!("{id}.battle"),
        }
    }
}

/// The page a picture's name without `.jpg` says it is of.
pub(crate) fn page_of(stem: &str) -> Page {
    if stem.ends_with(".battle") { Page::Battle } else { Page::Result }
}

/// What the records take on the disk, in bytes.
#[derive(Debug, Default, PartialEq, Serialize)]
pub struct Usage {
    pub runs: usize,
    pub all: u64,
    /// Each kind with its pictures.
    pub kinds: HashMap<String, u64>,
    pub result_pictures: u64,
    pub battle_pictures: u64,
    pub mates: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Store {
    dir: PathBuf,
    /// Do pictures go whose run isn't in here? (Not in the waiting folder: there a run goes ahead of its pictures.)
    sweeps: bool,
}

/// When a deleted run was, so that it is known again however long ago that is and wherever the PC went: nothing else of it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Gone {
    pub at: f64,
    #[serde(default)]
    pub ended: Option<f64>,
    #[serde(default)]
    pub time_s: Option<f64>,
    #[serde(default)]
    pub earlier: bool,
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
    /// Every line that still counts, as it stands in the file: the runs in the order they came, then a newer aLogs'.
    pub(crate) lines: Vec<String>,
    /// How many don't.
    waste: usize,
    /// The deletions that still apply.
    pub(crate) gone: HashSet<String>,
    /// When they were, as far as that was written down.
    pub(crate) gone_at: HashMap<String, Gone>,
}

impl Store {
    /// The record in aLogs' data folder. Nothing is made on the disk until something is written.
    pub fn new(data: &Path) -> Store {
        Store::at(data.join(crate::FOLDER))
    }

    /// The record in this very folder.
    pub fn at(dir: PathBuf) -> Store {
        Store { dir, sweeps: true }
    }

    /// The folder where runs wait for the player's own one (place.rs).
    pub(crate) fn waiting(dir: PathBuf) -> Store {
        Store { dir, sweeps: false }
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }

    /// A character's file. None for a UID that isn't digits (older files have the word None where it wasn't known).
    pub fn path(&self, uid: &str) -> Option<PathBuf> {
        let plain = !uid.is_empty() && uid.len() <= 40 && uid.chars().all(|c| c.is_ascii_digit());
        plain.then(|| self.dir.join(format!("{uid}.jsonl")))
    }

    /// The characters with a file. A file of the same kind that isn't Run History's is never one.
    pub fn characters(&self) -> Vec<String> {
        self.files().unwrap_or_default().into_iter().filter(|u| self.path(u).is_some_and(|p| ours(&p).unwrap_or(true))).collect()
    }

    /// The same for who must not take "can't be read" for "there is none".
    pub fn try_characters(&self) -> io::Result<Vec<String>> {
        self.ours_of(self.files()?)
    }

    /// The same of a folder that has to be there: a drive that is away for a moment is never an empty one.
    pub(crate) fn characters_there(&self) -> io::Result<Vec<String>> {
        self.ours_of(self.files_of(fs::read_dir(&self.dir)?.collect::<io::Result<_>>()?)?)
    }

    fn ours_of(&self, files: Vec<String>) -> io::Result<Vec<String>> {
        let mut out = vec![];
        for u in files {
            if ours(&self.file(&u)?)? {
                out.push(u);
            }
        }
        Ok(out)
    }

    fn files(&self) -> io::Result<Vec<String>> {
        self.files_of(entries(&self.dir)?)
    }

    fn files_of(&self, entries: Vec<fs::DirEntry>) -> io::Result<Vec<String>> {
        let mut out = vec![];
        for e in entries {
            if let Some(u) = e.file_name().to_str().and_then(|n| n.strip_suffix(".jsonl"))
                && self.path(u).is_some()
                && e.file_type()?.is_file()
            {
                out.push(u.to_string());
            }
        }
        out.sort();
        Ok(out)
    }

    fn file(&self, uid: &str) -> io::Result<PathBuf> {
        self.path(uid).ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "not a character's UID"))
    }

    /// Held until it is dropped.
    pub(crate) fn lock(&self) -> io::Result<File> {
        fs::create_dir_all(&self.dir)?;
        let f = OpenOptions::new().create(true).truncate(false).write(true).open(self.dir.join(".lock"))?;
        f.lock()?;
        Ok(f)
    }

    /// A missing file is an empty record; one that can't be read is an error (never taken for empty).
    pub fn load(&self, uid: &str) -> io::Result<Loaded> {
        match self.load_there(uid) {
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(Loaded::default()),
            l => l,
        }
    }

    /// The same for a file that has to be there: a folder that went away is never an empty record.
    pub(crate) fn load_there(&self, uid: &str) -> io::Result<Loaded> {
        let mut bytes = Vec::new();
        File::open(self.file(uid)?)?.read_to_end(&mut bytes)?;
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
    fn picture_path(&self, uid: &str, id: &str, page: Page) -> Option<PathBuf> {
        self.path(uid).filter(|_| is_run(id)).map(|_| self.dir.join(PICTURES).join(uid).join(format!("{}.jpg", page.stem(id))))
    }

    /// A run's small picture, None without one.
    pub fn picture(&self, uid: &str, id: &str, page: Page) -> Option<PathBuf> {
        self.picture_path(uid, id, page).filter(|p| is_file(p))
    }

    /// Keeps it (a JPEG) with its run, in place of an earlier one. A run that isn't in the record gets none:
    /// false.
    pub fn put_picture(&self, uid: &str, id: &str, page: Page, jpeg: &[u8]) -> io::Result<bool> {
        self.picture_path(uid, id, page).ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "not a run's id"))?;
        let _held = self.lock()?;
        if !self.load(uid)?.runs.iter().any(|r| r.id == id) {
            return Ok(false);
        }
        self.write_picture(uid, id, page, jpeg).map(|()| true)
    }

    /// The same without asking for its run (it may have gone ahead to the folder this one waits for).
    pub fn write_picture(&self, uid: &str, id: &str, page: Page, jpeg: &[u8]) -> io::Result<()> {
        let path = self.picture_path(uid, id, page).ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "not a run's id"))?;
        let tmp = path.with_extension("tmp");
        let new = || fs::create_dir_all(path.parent().expect("a folder")).and_then(|()| File::create(&tmp));
        // (the empty folder can be taken away at this very moment, by who carried its last picture)
        let mut f = new().or_else(|e| if matches!(e.kind(), io::ErrorKind::NotFound | io::ErrorKind::PermissionDenied) { new() } else { Err(e) })?;
        f.write_all(jpeg)?;
        f.sync_all()?;
        drop(f);
        fs::rename(&tmp, &path)
    }

    /// The folder of a character's small pictures.
    pub fn pictures_dir(&self, uid: &str) -> Option<PathBuf> {
        self.path(uid).map(|_| self.dir.join(PICTURES).join(uid))
    }

    /// The small pictures (`Page::stem`), with their size in bytes: the folder is read once for all of them.
    pub fn pictures(&self, uid: &str) -> HashMap<String, u64> {
        self.try_pictures(uid).unwrap_or_default()
    }

    pub(crate) fn try_pictures(&self, uid: &str) -> io::Result<HashMap<String, u64>> {
        let Some(dir) = self.pictures_dir(uid) else { return Ok(HashMap::new()) };
        let named = |e: &fs::DirEntry| {
            let stem = e.file_name().to_str()?.strip_suffix(".jpg")?.to_string();
            self.picture_path(uid, run_of_stem(&stem), Page::Result)?;
            Some(stem)
        };
        Ok(entries(&dir)?.iter().filter_map(|e| Some((named(e)?, e.metadata().ok()?.len()))).collect())
    }

    /// Their names in a fixed order: whatever breaks something off meets the same picture every time.
    pub(crate) fn stems(&self, uid: &str) -> io::Result<Vec<String>> {
        let mut all: Vec<String> = self.try_pictures(uid)?.into_keys().collect();
        all.sort();
        Ok(all)
    }

    /// How much room all of it takes, and what of.
    pub fn usage(&self) -> Usage {
        let mut u = Usage::default();
        for uid in self.characters() {
            let pictures = self.pictures(&uid);
            for (stem, size) in &pictures {
                match page_of(stem) {
                    Page::Result => u.result_pictures += size,
                    Page::Battle => u.battle_pictures += size,
                }
            }
            let file = self.path(&uid).and_then(|p| fs::metadata(p).ok()).map_or(0, |m| m.len());
            u.all += file + pictures.values().sum::<u64>();
            let Ok(l) = self.load(&uid) else { continue };
            u.runs += l.runs.len();
            for r in &l.runs {
                let size = |v: &Value| v.to_string().len() as u64;
                u.mates += r.party.iter().chain(&r.cards).filter(|m| !m.me).map(|m| size(&json!(m)) + 1).sum::<u64>();
                let shots: u64 = [Page::Result, Page::Battle].iter().filter_map(|p| pictures.get(&p.stem(&r.id))).sum();
                *u.kinds.entry(r.kind.clone()).or_default() += size(&json!(r)) + shots;
            }
        }
        u
    }

    /// Takes a part (`PARTS`) out of every run that has it, for good. The runs stay.
    pub fn drop_part(&self, uid: &str, part: &str) -> io::Result<()> {
        let page = match part {
            crate::RESULT_PICTURE => Page::Result,
            crate::BATTLE_PICTURE => Page::Battle,
            crate::MATES => return self.rewrite_each(uid, |_| {}, |r| r.party.iter().chain(&r.cards).any(|m| !m.me).then(|| r.clone().without_mates())),
            _ => return Err(io::Error::new(io::ErrorKind::InvalidInput, "not a part")),
        };
        let stems: Vec<String> = self.pictures(uid).into_keys().filter(|s| page_of(s) == page).collect();
        // (noted, so that an older copy of the record doesn't bring them back: also with a run whose picture is only there.
        // One that is still going on gets its picture yet)
        let note = |r: &Run| (r.ended.is_some() || stems.contains(&page.stem(&r.id))) && !r.left_out.iter().any(|p| p == part);
        if self.load(uid)?.runs.iter().any(note) {
            self.rewrite_each(uid, |_| {}, |r| note(r).then(|| r.clone().without(part)))?;
        }
        let _held = self.lock()?;
        for stem in stems {
            match fs::remove_file(self.dir.join(PICTURES).join(uid).join(format!("{stem}.jpg"))) {
                Err(e) if e.kind() != io::ErrorKind::NotFound => return Err(e), // (swept or carried meanwhile: gone too)
                _ => {}
            }
        }
        Ok(())
    }

    /// Pictures whose run is no longer in the record go.
    fn sweep(&self, uid: &str) -> io::Result<()> {
        if !self.sweeps {
            return Ok(());
        }
        let l = self.load_there(uid)?; // (just written: not there means that the folder went away)
        if l.newer > 0 {
            return Ok(()); // (one may be of a run only a newer aLogs can read)
        }
        let ids: HashSet<&str> = l.runs.iter().map(|r| r.id.as_str()).collect();
        for e in fs::read_dir(self.dir.join(PICTURES).join(uid)).into_iter().flatten().flatten() {
            if e.file_name().to_str().and_then(picture_of).is_some_and(|id| !ids.contains(id)) {
                fs::remove_file(e.path())?;
            }
        }
        Ok(())
    }

    fn append(&self, uid: &str, text: &str) -> io::Result<()> {
        if text.is_empty() {
            return Ok(());
        }
        let _held = self.lock()?;
        self.append_held(uid, text)
    }

    /// (with the lock held)
    pub(crate) fn append_held(&self, uid: &str, text: &str) -> io::Result<()> {
        let mut f = OpenOptions::new().create(true).truncate(false).read(true).write(true).open(self.file(uid)?)?;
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

    pub(crate) fn delete_pictures(&self, uid: &str, ids: &[String]) -> io::Result<()> {
        for p in ids.iter().flat_map(|id| [Page::Result, Page::Battle].map(|page| self.picture(uid, id, page))).flatten() {
            fs::remove_file(p)?;
        }
        Ok(())
    }

    /// Takes out the runs from before this time, with their pictures. The answer: their ids. It isn't noted that they were
    /// here: the player chose how long runs are kept, and deleted none of them.
    pub fn drop_older(&self, uid: &str, before: f64) -> io::Result<Vec<String>> {
        let ids = self.older(uid, before)?;
        if !ids.is_empty() {
            // (first the pictures: broken off in between, the next look finds the runs again and finishes it)
            self.delete_pictures(uid, &ids)?;
            let old = |text: &String| serde_json::from_str::<Value>(text).ok().and_then(|v| run_of(&v)).is_some_and(|r| ids.contains(&r.id) && r.older_than(before));
            self.rewrite(uid, |l| l.lines.retain(|t| !old(t)))?;
            self.delete_pictures(uid, &ids)?; // (one can have come in between)
        }
        Ok(ids)
    }

    pub(crate) fn older(&self, uid: &str, before: f64) -> io::Result<Vec<String>> {
        Ok(self.load(uid)?.runs.into_iter().filter(|r| r.older_than(before)).map(|r| r.id).collect())
    }

    /// Deletes every run there is: by their ids, never by the time, since the PC's clock can be wrong.
    pub fn delete_all(&self, uid: &str) -> io::Result<()> {
        let mut ids = vec![];
        self.rewrite(uid, |l| {
            ids = l.runs.iter().map(|r| r.id.clone()).collect();
            l.gone.extend(ids.iter().cloned());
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
        self.rewrite_each(uid, change, |_| None)
    }

    /// `each`: a run's new state, None to leave its line as it is.
    fn rewrite_each(&self, uid: &str, change: impl FnOnce(&mut Loaded), each: impl Fn(&Run) -> Option<Run>) -> io::Result<()> {
        let _held = self.lock()?;
        self.rewrite_held(uid, change, each)?;
        self.sweep(uid)
    }

    /// Is there no such file, or did the folder drop out for a moment? One that answers shows its lock file. (With the
    /// lock held.)
    fn has_none(&self, path: &Path) -> io::Result<bool> {
        let names: Vec<_> = fs::read_dir(&self.dir)?.map(|e| e.map(|e| e.file_name())).collect::<io::Result<_>>()?;
        Ok(names.iter().any(|n| n == ".lock") && !names.iter().any(|n| Some(n.as_os_str()) == path.file_name()))
    }

    /// (with the lock held)
    pub(crate) fn rewrite_held(&self, uid: &str, change: impl FnOnce(&mut Loaded), each: impl Fn(&Run) -> Option<Run>) -> io::Result<()> {
        let path = self.file(uid)?;
        if fs::metadata(&path).is_ok_and(|m| m.len() > 0) && !ours(&path)? {
            // (it can have been taken for one while it couldn't be read)
            return Err(io::Error::new(io::ErrorKind::InvalidInput, "not a file of Run History"));
        }
        let mut l = match self.load_there(uid) {
            Err(e) if e.kind() == io::ErrorKind::NotFound && self.has_none(&path)? => Loaded::default(),
            l => l?,
        };
        change(&mut l);
        let mut out = String::new();
        for text in &l.lines {
            match serde_json::from_str::<Value>(text).ok().and_then(|v| run_of(&v)) {
                Some(r) if l.gone.contains(&r.id) => continue,
                Some(r) => match each(&r) {
                    Some(new) => out += &line(json!({"op": "run", "run": new})),
                    None => out += &format!("{text}\n"),
                },
                None => out += &format!("{text}\n"), // (a newer aLogs' line)
            }
        }
        let mut gone: Vec<&String> = l.gone.iter().collect();
        gone.sort();
        for id in gone {
            let was = l.runs.iter().find(|r| r.id == *id).map(|r| Gone { at: r.at, ended: r.ended, time_s: r.time_s, earlier: r.earlier });
            let mut v = was.as_ref().or(l.gone_at.get(id)).map_or(json!({}), |g| json!(g));
            (v["op"], v["id"]) = (json!("gone"), json!(id));
            out += &line(v);
        }
        if l.taken_over {
            out += &line(json!({"op": "taken_over"}));
        }
        let tmp = path.with_extension("tmp");
        let mut f = File::create(&tmp)?;
        f.write_all(out.as_bytes())?;
        f.sync_all()?;
        drop(f);
        fs::rename(&tmp, &path)
    }
}

pub(crate) fn is_file(p: &Path) -> bool {
    fs::metadata(p).is_ok_and(|m| m.is_file())
}

/// What is in a folder. One that isn't there has nothing; one that can't be read is an error.
pub(crate) fn entries(dir: &Path) -> io::Result<Vec<fs::DirEntry>> {
    match fs::read_dir(dir) {
        Ok(all) => all.collect(),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(vec![]),
        Err(e) => Err(e),
    }
}

/// Is this file one of Run History's: does a line near its start say so?
fn ours(path: &Path) -> io::Result<bool> {
    for text in BufReader::new(File::open(path)?.take(1 << 18)).split(b'\n') {
        let v: Value = serde_json::from_slice(&text?).unwrap_or_default();
        if v["v"].as_u64().is_some_and(|v| v > 0) && v["op"].is_string() {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Is this a run's id: a small letter, then digits and `_`? Only those have pictures, so that no other file in the
/// folder is ever taken for one.
fn is_run(id: &str) -> bool {
    let rest = id.strip_prefix(|c: char| c.is_ascii_lowercase()).unwrap_or("");
    id.len() <= 80 && rest.contains(|c: char| c.is_ascii_digit()) && rest.chars().all(|c| c.is_ascii_digit() || c == '_')
}

/// The run a file in the pictures' folder is of, also a half-written one. None: it is somebody else's.
fn picture_of(file: &str) -> Option<&str> {
    [".battle.jpg", ".battle.tmp", ".jpg", ".tmp"].iter().find_map(|e| file.strip_suffix(e)).filter(|id| is_run(id))
}

/// The run a picture's name without `.jpg` is of.
pub(crate) fn run_of_stem(stem: &str) -> &str {
    stem.strip_suffix(".battle").unwrap_or(stem)
}

pub(crate) fn line(mut v: Value) -> String {
    let m = v.as_object_mut().expect("an object");
    m.insert("v".into(), json!(VERSION));
    format!("{v}\n")
}

pub(crate) fn run_of(v: &Value) -> Option<Run> {
    if v.get("v")?.as_u64()? != VERSION || v.get("op")?.as_str()? != "run" {
        return None;
    }
    serde_json::from_value(v.get("run")?.clone()).ok().map(by_todays_rules)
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
                    if let Ok(g) = serde_json::from_value(v.clone()) {
                        l.gone_at.insert(id.to_string(), g);
                    }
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
        if l.gone.contains(&id) {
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

#[cfg(test)]
mod tests {
    use super::*;

    /// The folder drops out right after a record was written: its pictures aren't somebody's without a run.
    #[test]
    fn no_picture_is_swept_when_the_record_isnt_there() {
        let dir = std::env::temp_dir().join(format!("alogs-history-sweep-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let s = Store::at(dir.clone());
        s.put("100200300", &Run::new("i1".into(), crate::INTERLINK, 1.0)).unwrap();
        s.put_picture("100200300", "i1", Page::Result, b"x").unwrap();
        fs::rename(s.path("100200300").unwrap(), dir.join("away")).unwrap();
        assert!(s.sweep("100200300").is_err());
        assert_eq!(s.pictures("100200300").len(), 1);
        fs::remove_dir_all(&dir).unwrap();
    }

    /// A file that "isn't there" is only taken for none when the folder answers and doesn't list it: it is written anew then.
    #[test]
    fn a_folder_that_drops_out_has_no_empty_records() {
        let dir = std::env::temp_dir().join(format!("alogs-history-none-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let s = Store::at(dir.clone());
        let path = s.path("100200300").unwrap();
        let held = s.lock().unwrap();
        assert!(s.has_none(&path).unwrap());
        fs::write(&path, "").unwrap();
        assert!(!s.has_none(&path).unwrap(), "it is there: only opening it failed");
        drop(held);
        fs::remove_file(&path).unwrap();
        fs::remove_file(dir.join(".lock")).unwrap();
        fs::write(dir.join("something else"), "").unwrap();
        assert!(!s.has_none(&path).unwrap(), "not the folder that was locked");
        fs::remove_dir_all(&dir).unwrap();
        assert!(s.has_none(&path).is_err());
    }
}
