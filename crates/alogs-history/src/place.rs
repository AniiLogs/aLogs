//! Where the records are: `history/` in aLogs' data folder, or a folder the player chose.
//!
//! A chosen folder can be gone (its drive unplugged), slow (a network drive) or full. So while one is chosen, every run
//! is written to `history-waiting/` in aLogs' data folder first, which is always there, and carried over from it
//! (`carry`) by somebody who may wait. What can't be carried stays there and is tried again: no run is lost.
//!
//! A chosen folder holds a mark (`MARK`). Without it the folder counts as gone, so another drive that got the same
//! letter is never taken for it.
//!
//! Moving is copying (`copy`), comparing as it goes, and only then taking the old files away (`remove_moved`), each of
//! them only if the other folder really has what is in it. Stopped anywhere, it can be begun again.

use crate::run::Run;
use crate::store::{Loaded, PICTURES, Page, Store, line, run_of};
use serde_json::{Value, json};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::mpsc::channel;
use std::time::Duration;

/// Beside `history/`: what is on its way to the chosen folder.
pub const WAITING: &str = "history-waiting";
/// The file that says a folder is one of these.
pub const MARK: &str = "alogs-run-history.json";
/// The folder made inside a chosen one that holds other things.
pub const INSIDE: &str = "aLogs Run History";

/// Asks something of a folder that may not answer, on a thread of its own: None when it took longer than `wait`.
pub fn within<T: Send + 'static>(wait: Duration, ask: impl FnOnce() -> T + Send + 'static) -> Option<T> {
    let (tx, rx) = channel();
    std::thread::spawn(move || {
        let _ = tx.send(ask());
    });
    rx.recv_timeout(wait).ok()
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Place {
    home: Store,
    waiting: Store,
    chosen: Option<Store>,
}

impl Place {
    /// `chosen`: the player's folder, None for aLogs' own.
    pub fn new(data: &Path, chosen: Option<&Path>) -> Place {
        let home = Store::new(data);
        let chosen = chosen.filter(|c| c.is_absolute() && *c != home.dir()).map(|c| Store::at(c.to_path_buf()));
        Place { home, waiting: Store::at(data.join(WAITING)), chosen }
    }

    /// The folder the records belong in.
    pub fn main(&self) -> &Store {
        self.chosen.as_ref().unwrap_or(&self.home)
    }

    pub fn is_chosen(&self) -> bool {
        self.chosen.is_some()
    }

    /// Where a new line is written at once: never the player's folder.
    pub fn first(&self) -> &Store {
        if self.is_chosen() { &self.waiting } else { &self.home }
    }

    pub fn waiting(&self) -> &Store {
        &self.waiting
    }

    /// Can the folder be reached, and is it the one it was? (On a network drive the answer can take long.)
    pub fn there(&self) -> bool {
        self.chosen.as_ref().is_none_or(|c| c.dir().join(MARK).is_file())
    }

    /// Everything known of a character: what the folder has, if it can be reached (`there`), and what waits for it.
    pub fn load(&self, uid: &str, there: bool) -> io::Result<Loaded> {
        let mut l = if there { self.main().load(uid)? } else { Loaded::default() };
        let late = self.waiting.load(uid)?;
        l.runs.retain(|r| !late.gone.contains(&r.id) && !late.runs.iter().any(|n| n.id == r.id));
        l.runs.extend(late.runs.into_iter().filter(|r| !l.gone.contains(&r.id) && l.cleared.is_none_or(|c| r.at > c)));
        l.runs.sort_by(|a, b| a.at.total_cmp(&b.at));
        l.newer += late.newer;
        l.taken_over |= late.taken_over;
        Ok(l)
    }

    pub fn characters(&self, there: bool) -> Vec<String> {
        let mut all = self.waiting.characters();
        if there {
            all.extend(self.main().characters());
        }
        all.sort();
        all.dedup();
        all
    }

    pub fn delete(&self, uid: &str, ids: &[String], there: bool) -> io::Result<()> {
        if there {
            self.main().delete(uid, ids)?;
        }
        // (noted there only when it has something of this character, or has to tell the folder later)
        if !there || self.waiting.path(uid).is_some_and(|p| p.is_file()) {
            self.waiting.delete(uid, ids)?;
        }
        Ok(())
    }

    /// Deletes everything a character has, until `now`. The folder has to be there.
    pub fn delete_all(&self, uid: &str, now: f64) -> io::Result<()> {
        self.main().delete_all(uid, now)?;
        if self.waiting.path(uid).is_some_and(|p| p.is_file()) {
            self.waiting.delete_all(uid, now)?;
        }
        Ok(())
    }

    /// Takes a part out of every run there is. The folder has to be there.
    pub fn drop_part(&self, part: &str) -> io::Result<()> {
        for store in [&self.waiting, self.main()] {
            for uid in store.characters() {
                store.drop_part(&uid, part)?;
            }
        }
        Ok(())
    }

    /// Does anything wait for the folder?
    pub fn waits(&self) -> bool {
        !self.waiting.characters().is_empty()
    }

    /// Carries what waits to the folder, and takes away only what has arrived. An error: it is gone, full or refuses;
    /// everything is as it was.
    pub fn carry(&self) -> io::Result<()> {
        let (from, to) = (&self.waiting, self.main());
        let uids = from.characters();
        let pictures: Vec<String> = names(&from.dir().join(PICTURES));
        if uids.is_empty() && pictures.is_empty() {
            return Ok(());
        }
        if !self.there() {
            return Err(io::Error::new(io::ErrorKind::NotFound, "the folder can't be reached"));
        }
        for uid in uids {
            let l = from.load(&uid)?;
            join(to, &uid, &l, Join::Late)?;
            // a line written meanwhile stays: only the ones just carried go
            let _held = from.lock()?;
            let now = from.load(&uid)?;
            if now.lines == l.lines && now.gone == l.gone && now.cleared == l.cleared && now.taken_over == l.taken_over {
                fs::remove_file(from.path(&uid).expect("a character's file"))?;
            }
        }
        for uid in pictures {
            for stem in from.pictures(&uid).into_keys() {
                let (id, page) = stem.strip_suffix(".battle").map_or((stem.as_str(), Page::Result), |id| (id, Page::Battle));
                let Some(path) = from.picture(&uid, id, page) else { continue };
                if from.load(&uid)?.runs.iter().any(|r| r.id == id) {
                    continue; // (its run first)
                }
                let jpeg = fs::read(&path)?;
                to.put_picture(&uid, id, page, &jpeg)?;
                let _held = from.lock()?;
                if fs::read(&path)? == jpeg {
                    fs::remove_file(&path)?;
                }
            }
            let _ = fs::remove_dir(from.dir().join(PICTURES).join(&uid));
        }
        Ok(())
    }
}

fn names(dir: &Path) -> Vec<String> {
    fs::read_dir(dir).into_iter().flatten().flatten().filter_map(|e| e.file_name().into_string().ok()).collect()
}

fn refused(why: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, why.to_string())
}

/// Does this folder hold records already?
pub fn holds_records(dir: &Path) -> bool {
    dir.join(MARK).is_file() || names(dir).iter().any(|n| n.strip_suffix(".jsonl").is_some_and(|u| u.len() >= 5 && u.chars().all(|c| c.is_ascii_digit())))
}

/// The folder to use for the one the player picked: itself when it is empty or holds records, else one inside it.
pub fn folder_for(picked: &Path) -> PathBuf {
    let own = |n: &String| n.starts_with('.') || n.eq_ignore_ascii_case("desktop.ini");
    if holds_records(picked) || (picked.parent().is_some() && names(picked).iter().all(own)) { picked.to_path_buf() } else { picked.join(INSIDE) }
}

/// Makes the folder ready and proves that it can be written to. What it holds already stays as it is.
pub fn prepare(dir: &Path) -> io::Result<()> {
    if !dir.is_absolute() {
        return Err(refused("not a whole path"));
    }
    fs::create_dir_all(dir)?;
    let tmp = dir.join(format!("{MARK}.tmp"));
    fs::write(&tmp, line(json!({"what": "Run History of aLogs. The folder is only used while this file is in it."})))?;
    fs::rename(&tmp, dir.join(MARK))
}

/// Is one of the two inside the other, or the same?
pub fn overlap(a: &Path, b: &Path) -> bool {
    // (a folder that isn't there yet: by the nearest one above it that is)
    fn real(p: &Path) -> PathBuf {
        match (fs::canonicalize(p), p.parent(), p.file_name()) {
            (Ok(r), ..) => r,
            (_, Some(up), Some(name)) => real(up).join(name),
            _ => p.to_path_buf(),
        }
    }
    let whole = |p: &Path| PathBuf::from(real(p).to_string_lossy().to_lowercase());
    let (a, b) = (whole(a), whole(b));
    a.starts_with(&b) || b.starts_with(&a)
}

#[derive(Clone, Copy, PartialEq)]
enum Join {
    /// Newer states of runs: they count, unless the run was deleted meanwhile.
    Late,
    /// Another folder's runs: all of them stay, and of a run both have the state that says more.
    Move,
}

/// How much is known of a run: of two states of it, the fuller one is the later.
fn known(v: &Value) -> usize {
    match v {
        Value::Null => 0,
        Value::Array(l) => l.iter().map(known).sum(),
        Value::Object(o) => o.values().map(known).sum(),
        _ => 1,
    }
}

fn run_in(text: &str) -> Option<(Run, usize)> {
    let v: Value = serde_json::from_str(text).ok()?;
    let n = known(&v);
    run_of(&v).map(|r| (r, n))
}

/// Adds the lines of `from` to a character's record in `to`. Nothing in `to` is lost by it; the same lines a second
/// time change nothing.
fn join(to: &Store, uid: &str, from: &Loaded, how: Join) -> io::Result<()> {
    let _held = to.lock()?;
    let mut have = to.load(uid)?;
    if how == Join::Move && from.runs.iter().any(|r| have.gone.contains(&r.id) || have.cleared.is_some_and(|c| r.at <= c)) {
        // deleted in that folder once, but these are here now: they mustn't vanish on the way
        let taken = |l: &mut Loaded| {
            l.cleared = None;
            l.gone.retain(|g| !from.runs.iter().any(|r| r.id == *g));
            l.taken_over = true;
        };
        to.rewrite_held(uid, taken, |_| None)?;
        have = to.load(uid)?;
    }
    let mine: std::collections::HashMap<String, usize> = have.lines.iter().filter_map(|t| run_in(t)).map(|(r, n)| (r.id, n)).collect();
    let mut text = String::new();
    for l in from.lines.iter().filter(|l| !have.lines.contains(l)) {
        let wanted = match run_in(l) {
            None => true, // (a newer aLogs' line)
            Some((r, _)) if how == Join::Late => !have.gone.contains(&r.id) && have.cleared.is_none_or(|c| r.at > c),
            Some((r, n)) => mine.get(&r.id).is_none_or(|m| n > *m),
        };
        if wanted {
            text += &format!("{l}\n");
        }
    }
    if from.taken_over && !have.taken_over {
        text += &line(json!({"op": "taken_over"}));
    }
    if !text.is_empty() {
        to.append_held(uid, &text)?;
    }
    if how == Join::Late && (!from.gone.is_subset(&have.gone) || from.cleared > have.cleared) {
        let more = |l: &mut Loaded| {
            l.gone.extend(from.gone.iter().cloned());
            l.cleared = if from.cleared > l.cleared { from.cleared } else { l.cleared };
        };
        to.rewrite_held(uid, more, |_| None)?;
        for id in &from.gone {
            for page in [Page::Result, Page::Battle] {
                if let Some(p) = to.picture(uid, id, page) {
                    fs::remove_file(p)?;
                }
            }
        }
    }
    Ok(())
}

/// Does `to` have everything of this character that `from` holds?
fn arrived(from: &Loaded, to: &Store, uid: &str) -> io::Result<bool> {
    let have = to.load(uid)?;
    let theirs: std::collections::HashMap<String, usize> = have.lines.iter().filter_map(|t| run_in(t)).map(|(r, n)| (r.id, n)).collect();
    Ok(from.lines.iter().all(|l| have.lines.contains(l) || run_in(l).is_some_and(|(r, n)| theirs.get(&r.id).is_some_and(|m| *m >= n))))
}

/// Copies every character's runs and pictures to another folder, comparing each with what arrived. `go` hears how far
/// it is (done, of) and says whether to go on. `from` is only read.
pub fn copy(from: &Store, to: &Store, mut go: impl FnMut(usize, usize) -> bool) -> io::Result<()> {
    let uids = from.characters();
    let pictures: Vec<(String, Vec<String>)> = uids.iter().map(|u| (u.clone(), from.pictures(u).into_keys().collect())).collect();
    let all = uids.len() + pictures.iter().map(|p| p.1.len()).sum::<usize>();
    let mut done = 0;
    let mut step = |n: &mut usize| {
        *n += 1;
        if go(*n, all) { Ok(()) } else { Err(io::Error::new(io::ErrorKind::Interrupted, "stopped")) }
    };
    for uid in &uids {
        let l = from.load(uid)?;
        join(to, uid, &l, Join::Move)?;
        if !arrived(&l, to, uid)? {
            return Err(io::Error::other("the copy isn't the same"));
        }
        step(&mut done)?;
    }
    for (uid, stems) in &pictures {
        for stem in stems {
            picture_over(from, to, uid, stem)?;
            step(&mut done)?;
        }
    }
    Ok(())
}

/// One picture, read again from the other folder and compared. One that is there already stays.
fn picture_over(from: &Store, to: &Store, uid: &str, stem: &str) -> io::Result<()> {
    let (id, page) = stem.strip_suffix(".battle").map_or((stem, Page::Result), |id| (id, Page::Battle));
    if to.picture(uid, id, page).is_some() {
        return Ok(());
    }
    let Some(path) = from.picture(uid, id, page) else { return Ok(()) }; // (deleted meanwhile)
    let jpeg = fs::read(path)?;
    to.write_picture(uid, id, page, &jpeg)?;
    let same = to.picture(uid, id, page).is_some_and(|p| fs::read(p).is_ok_and(|b| b == jpeg));
    if same { Ok(()) } else { Err(io::Error::other("the copy isn't the same")) }
}

/// Takes a copy that was stopped away again, from a folder that held no records before it. The original is whole.
pub fn undo_copy(to: &Store) {
    for uid in to.characters() {
        for stem in to.pictures(&uid).into_keys() {
            let _ = fs::remove_file(to.dir().join(PICTURES).join(&uid).join(format!("{stem}.jpg")));
        }
        let _ = fs::remove_dir(to.dir().join(PICTURES).join(&uid));
        let _ = fs::remove_file(to.path(&uid).expect("a character's file"));
    }
    remove_empty(to.dir());
}

/// The folder itself, unless something else is in it.
fn remove_empty(dir: &Path) {
    let _ = fs::remove_dir(dir.join(PICTURES));
    let _ = fs::remove_file(dir.join(MARK));
    let _ = fs::remove_file(dir.join(".lock"));
    let _ = fs::remove_dir(dir);
}

/// Takes the old folder's files away once the new one has them: what came after the copy is brought along first, and
/// nothing goes that isn't in the new folder. Files that aren't Run History's own are left alone.
pub fn remove_moved(from: &Store, to: &Store) -> io::Result<()> {
    if !from.dir().is_dir() {
        return Ok(());
    }
    copy(from, to, |_, _| true)?;
    for uid in from.characters() {
        {
            let _held = from.lock()?;
            let l = from.load(&uid)?;
            if !arrived(&l, to, &uid)? {
                return Err(io::Error::new(io::ErrorKind::WouldBlock, "a run came meanwhile"));
            }
            for stem in from.pictures(&uid).into_keys() {
                picture_over(from, to, &uid, &stem)?;
                fs::remove_file(from.dir().join(PICTURES).join(&uid).join(format!("{stem}.jpg")))?;
            }
            fs::remove_file(from.path(&uid).expect("a character's file"))?;
        }
        let _ = fs::remove_dir(from.dir().join(PICTURES).join(&uid));
    }
    remove_empty(from.dir());
    Ok(())
}
