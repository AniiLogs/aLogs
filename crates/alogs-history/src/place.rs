//! Where the records are: `history/` in aLogs' data folder, or a folder the player chose.
//!
//! A chosen folder can be gone (its drive unplugged), slow (a network drive) or full. So while one is chosen, every run
//! is written to `history-waiting/` in aLogs' data folder first, which is always there, and carried over from it
//! (`carry`) by somebody who may wait. What can't be carried stays there and is tried again: no run is lost.
//!
//! A chosen folder holds a mark (`MARK`) with an id of its own. Without it, or with another one, the folder counts as
//! gone, so another drive that got the same letter is never taken for it. The mark also lists which aLogs use the
//! folder: from one that others use too, runs are only copied.
//!
//! Moving is copying (`copy`), comparing as it goes, and only then taking the old files away (`remove_moved`), each of
//! them only if the other folder really has what is in it, and only after it is proven that the two are different places
//! (`apart`): one folder can have many names. Stopped anywhere, it can be begun again.

use crate::run::Run;
use crate::store::{Loaded, PICTURES, Page, Store, entries, line, page_of, run_of, run_of_stem};
use serde_json::{Value, json};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::mpsc::channel;
use std::time::Duration;

/// Beside `history/`: what is on its way to the chosen folder.
pub const WAITING: &str = "history-waiting";
/// Beside it: an empty file for each character whose earlier runs were taken over once, whichever folder was in use.
const TAKEN_OVER: &str = "history-taken-over";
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
    /// The id the chosen folder's mark has to have. None: any.
    id: Option<String>,
    taken_over: PathBuf,
}

impl Place {
    /// `chosen`: the player's folder, None for aLogs' own.
    pub fn new(data: &Path, chosen: Option<&Path>) -> Place {
        let home = Store::new(data);
        let chosen = chosen.filter(|c| c.is_absolute() && *c != home.dir()).map(|c| Store::at(c.to_path_buf()));
        Place { home, waiting: Store::waiting(data.join(WAITING)), chosen, id: None, taken_over: data.join(TAKEN_OVER) }
    }

    /// The chosen folder counts only with this id in its mark (`prepare`).
    pub fn marked(self, id: Option<&str>) -> Place {
        Place { id: id.filter(|i| !i.is_empty()).map(str::to_string), ..self }
    }

    /// Were this character's earlier runs taken over already?
    pub fn taken_over(&self, uid: &str) -> bool {
        self.home.path(uid).is_some() && self.taken_over.join(uid).is_file()
    }

    pub fn note_taken_over(&self, uid: &str) -> io::Result<()> {
        if self.home.path(uid).is_none() || self.taken_over(uid) {
            return Ok(());
        }
        fs::create_dir_all(&self.taken_over)?;
        fs::write(self.taken_over.join(uid), "")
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
        self.chosen.as_ref().is_none_or(|c| mark(c.dir()).ok().flatten().is_some_and(|m| self.id.as_ref().is_none_or(|id| *id == m.id)))
    }

    /// Everything known of a character: what the folder has, if it can be reached (`there`), and what waits for it.
    pub fn load(&self, uid: &str, there: bool) -> io::Result<Loaded> {
        let mut l = if there { self.main().load(uid)? } else { Loaded::default() };
        let late = self.waiting.load(uid)?;
        l.runs.retain(|r| !late.gone.contains(&r.id) && !late.runs.iter().any(|n| n.id == r.id));
        l.runs.extend(late.runs.into_iter().filter(|r| !l.gone.contains(&r.id)));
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

    /// Deletes everything a character has. The folder has to be there.
    pub fn delete_all(&self, uid: &str) -> io::Result<()> {
        self.main().delete_all(uid)?;
        if self.waiting.path(uid).is_some_and(|p| p.is_file()) {
            self.waiting.delete_all(uid)?;
        }
        self.note_taken_over(uid)
    }

    /// Takes a part out of every run there is. The folder has to be there.
    pub fn drop_part(&self, part: &str) -> io::Result<()> {
        // (a picture may wait whose run has gone ahead)
        for uid in names(&self.waiting.dir().join(PICTURES))?.into_iter().filter(|u| self.waiting.path(u).is_some()) {
            self.waiting.drop_part(&uid, part)?;
        }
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
        let pictures: Vec<String> = names(&from.dir().join(PICTURES))?;
        if uids.is_empty() && pictures.is_empty() {
            return Ok(());
        }
        if !self.there() {
            return Err(io::Error::new(io::ErrorKind::NotFound, "the folder can't be reached"));
        }
        for uid in uids {
            let l = join(to, &uid, from, Join::Late)?;
            // a line written meanwhile stays: only the ones just carried go
            let _held = from.lock()?;
            let now = from.load(&uid)?;
            if now.lines == l.lines && now.gone == l.gone && now.taken_over == l.taken_over {
                gone(fs::remove_file(from.path(&uid).expect("a character's file")))?;
            }
        }
        for uid in pictures {
            for stem in from.pictures(&uid).into_keys() {
                let (id, page) = (run_of_stem(&stem), page_of(&stem));
                if from.load(&uid)?.runs.iter().any(|r| r.id == id) {
                    continue; // (its run first)
                }
                // (read with the folder held: the app and the meter both carry, and the older one mustn't come last)
                let there = to.lock()?;
                let Some(path) = from.picture(&uid, id, page) else { continue };
                let jpeg = fs::read(&path)?;
                if to.load(&uid)?.runs.iter().any(|r| r.id == id) {
                    to.write_picture(&uid, id, page, &jpeg)?;
                }
                let _held = from.lock()?;
                if fs::read(&path)? == jpeg {
                    fs::remove_file(&path)?;
                }
                drop(there);
            }
            let _ = fs::remove_dir(from.dir().join(PICTURES).join(&uid));
        }
        Ok(())
    }
}

fn names(dir: &Path) -> io::Result<Vec<String>> {
    Ok(entries(dir)?.into_iter().filter_map(|e| e.file_name().into_string().ok()).collect())
}

/// Somebody else took it away first: just as good.
fn gone(removed: io::Result<()>) -> io::Result<()> {
    removed.or_else(|e| if e.kind() == io::ErrorKind::NotFound { Ok(()) } else { Err(e) })
}

fn refused(why: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, why.to_string())
}

/// Does this folder hold records already? An error when that can't be said: nobody may take it for an empty one then.
pub fn holds_records(dir: &Path) -> io::Result<bool> {
    Ok(dir.join(MARK).try_exists()? || !Store::at(dir.to_path_buf()).try_characters()?.is_empty())
}

/// The folder to use for the one the player picked: itself when it is empty or holds records, else one inside it.
pub fn folder_for(picked: &Path) -> io::Result<PathBuf> {
    let own = |n: &String| n.starts_with('.') || n.eq_ignore_ascii_case("desktop.ini");
    Ok(if holds_records(picked)? || (picked.parent().is_some() && names(picked)?.iter().all(own)) { picked.to_path_buf() } else { picked.join(INSIDE) })
}

/// What a folder's mark says.
#[derive(Default)]
struct Mark {
    /// The folder's own.
    id: String,
    /// The ids of the aLogs (one per PC and Windows user) that keep their runs there.
    used_by: Vec<String>,
}

fn mark(dir: &Path) -> io::Result<Option<Mark>> {
    let text = match fs::read(dir.join(MARK)) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
        text => text?,
    };
    let v: Value = serde_json::from_slice(&text).unwrap_or_default();
    let used_by = v["used_by"].as_array().into_iter().flatten().filter_map(|u| u.as_str().map(str::to_string)).collect();
    Ok(Some(Mark { id: v["id"].as_str().unwrap_or("").into(), used_by }))
}

fn write_mark(dir: &Path, m: &Mark) -> io::Result<()> {
    let tmp = dir.join(format!("{MARK}.tmp"));
    fs::write(&tmp, line(json!({"what": "Run History of aLogs. The folder is only used while this file is in it.", "id": m.id, "used_by": m.used_by})))?;
    fs::rename(&tmp, dir.join(MARK))
}

/// An id nobody else has.
pub fn new_id() -> String {
    use std::hash::{BuildHasher, RandomState}; // (seeded by the system)
    let now = std::time::SystemTime::now();
    format!("{:016x}{:016x}", RandomState::new().hash_one(now), RandomState::new().hash_one(now))
}

/// Makes the folder ready for the aLogs `who` and proves that it can be written to. What it holds already stays as it
/// is, also its id, which is the answer.
pub fn prepare(dir: &Path, who: &str) -> io::Result<String> {
    if !dir.is_absolute() {
        return Err(refused("not a whole path"));
    }
    fs::create_dir_all(dir)?;
    let mut m = mark(dir)?.unwrap_or_default();
    if m.id.is_empty() {
        m.id = new_id();
    }
    if !m.used_by.iter().any(|u| u == who) {
        m.used_by.push(who.into());
    }
    write_mark(dir, &m)?;
    Ok(m.id)
}

/// Does another aLogs than `who` keep its runs in this folder too?
pub fn shared(dir: &Path, who: &str) -> io::Result<bool> {
    Ok(mark(dir)?.is_some_and(|m| m.used_by.iter().any(|u| u != who)))
}

/// The id a folder has in its mark. None: it has no mark, like aLogs' own folder and one that was moved out of.
pub fn id_of(dir: &Path) -> io::Result<Option<String>> {
    Ok(mark(dir)?.map(|m| m.id))
}

/// `who` doesn't use the folder any more. What is in it stays.
pub fn leave(dir: &Path, who: &str) -> io::Result<()> {
    let Some(mut m) = mark(dir)? else { return Ok(()) };
    m.used_by.retain(|u| u != who);
    write_mark(dir, &m)
}

/// Proves that two folders are different places. Their names can't: a network drive's letter, its server's name and its
/// address all lead to one folder. So a file is made in each, and must not be in the other. An error when they are the
/// same (`is_same`), or when that can't be found out.
pub fn apart(a: &Path, b: &Path) -> io::Result<()> {
    for (here, other) in [(a, b), (b, a)] {
        let name = format!(".alogs-{}.tmp", new_id());
        fs::File::create_new(here.join(&name))?;
        // (opened, not only asked for: an answer about a network folder can be an old one)
        let seen = fs::File::open(other.join(&name));
        let listed = fs::read_dir(other);
        fs::remove_file(here.join(&name))?;
        match seen {
            Ok(_) => return Err(io::Error::new(io::ErrorKind::AlreadyExists, SAME)),
            Err(e) if e.kind() == io::ErrorKind::NotFound => listed.map(drop)?, // (and the folder itself is there)
            Err(e) => return Err(e),
        }
    }
    Ok(())
}
const SAME: &str = "both are the same folder";

/// Did `apart` find one folder under two names?
pub fn is_same(e: &io::Error) -> bool {
    e.kind() == io::ErrorKind::AlreadyExists && e.to_string() == SAME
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
    /// What is left in the old folder after a move. The new one has it all and is in use since: what was deleted there
    /// stays deleted, and only what came to the old one late goes along.
    Tidy,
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

/// Of each run in a record how much is known, and whether its team mates are left out.
fn states(have: &Loaded) -> HashMap<String, (usize, bool)> {
    have.lines.iter().filter_map(|t| run_in(t)).map(|(r, n)| (r.id, (n, r.mates_left_out))).collect()
}

/// What of this line the other record (`have`, its `states`) still needs: the line to add there, or nothing.
fn needed(text: &str, have: &Loaded, states: &HashMap<String, (usize, bool)>, how: Join) -> Option<String> {
    if have.lines.iter().any(|l| l == text) {
        return None;
    }
    let same = || Some(text.to_string());
    let Some((r, n)) = run_in(text) else { return same() }; // (a newer aLogs' line)
    let there = states.get(&r.id);
    if how != Join::Move && have.gone.contains(&r.id) {
        return None;
    }
    match (how, there) {
        (Join::Late, _) | (_, None) => same(),
        (Join::Tidy, Some((m, true))) if !r.mates_left_out => {
            let v = json!({"op": "run", "run": r.without_mates()});
            let text = line(v).trim_end().to_string();
            run_in(&text).is_some_and(|(_, n)| n > *m).then_some(text)
        }
        (_, Some((m, _))) => (n > *m).then(|| text.to_string()),
    }
}

/// Adds the lines of `from` to a character's record in `to`, and says what they were. Nothing in `to` is lost by it;
/// the same lines a second time change nothing.
fn join(to: &Store, uid: &str, from: &Store, how: Join) -> io::Result<Loaded> {
    let _held = to.lock()?;
    // (read only now: two may be at it, and who waited must not add what is outdated since)
    let from = from.load(uid)?;
    let mut have = to.load(uid)?;
    if how == Join::Move && from.runs.iter().any(|r| have.gone.contains(&r.id)) {
        // deleted in that folder once, but these are here now: they mustn't vanish on the way
        let taken = |l: &mut Loaded| {
            l.gone.retain(|g| !from.runs.iter().any(|r| r.id == *g));
            l.taken_over = true;
        };
        to.rewrite_held(uid, taken, |_| None)?;
        have = to.load(uid)?;
    }
    let states = states(&have);
    let mut text: String = from.lines.iter().filter_map(|l| needed(l, &have, &states, how)).map(|l| l + "\n").collect();
    if from.taken_over && !have.taken_over {
        text += &line(json!({"op": "taken_over"}));
    }
    if !text.is_empty() {
        to.append_held(uid, &text)?;
    }
    if how == Join::Move && !from.gone.is_subset(&have.gone) {
        // (what was deleted there stays so: a late word about it can still come. What this folder has, it keeps.)
        let gone = from.gone.iter().filter(|g| !have.runs.iter().any(|r| r.id == **g)).cloned();
        to.rewrite_held(uid, |l| l.gone.extend(gone), |_| None)?;
    }
    if how == Join::Late && !from.gone.is_subset(&have.gone) {
        to.rewrite_held(uid, |l| l.gone.extend(from.gone.iter().cloned()), |_| None)?;
        for id in &from.gone {
            for page in [Page::Result, Page::Battle] {
                if let Some(p) = to.picture(uid, id, page) {
                    fs::remove_file(p)?;
                }
            }
        }
    }
    Ok(from)
}

/// Does `to` have everything of this character that `from` holds?
fn arrived(from: &Loaded, to: &Store, uid: &str, how: Join) -> io::Result<bool> {
    let have = to.load(uid)?;
    let states = states(&have);
    Ok(from.lines.iter().all(|l| needed(l, &have, &states, how).is_none()))
}

/// Copies every character's runs and pictures to another folder, comparing each with what arrived. `go` hears how far
/// it is (done, of) and says whether to go on. `from` is only read.
pub fn copy(from: &Store, to: &Store, mut go: impl FnMut(usize, usize) -> bool) -> io::Result<()> {
    let uids = from.try_characters()?;
    let mut pictures: Vec<(String, Vec<String>)> = vec![];
    for u in &uids {
        pictures.push((u.clone(), from.try_pictures(u)?.into_keys().collect()));
    }
    let all = uids.len() + pictures.iter().map(|p| p.1.len()).sum::<usize>();
    let mut done = 0;
    let mut step = |n: &mut usize| {
        *n += 1;
        if go(*n, all) { Ok(()) } else { Err(io::Error::new(io::ErrorKind::Interrupted, "stopped")) }
    };
    for uid in &uids {
        let l = join(to, uid, from, Join::Move)?;
        if !arrived(&l, to, uid, Join::Move)? {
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
    let (id, page) = (run_of_stem(stem), page_of(stem));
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
/// nothing goes that isn't in the new folder, or was deleted there since. Files that aren't Run History's own are left
/// alone. `since`: when the copy began, by the old folder's own `clock`. A folder on a drive that isn't there now is an error: not yet. So is
/// one that isn't proven to be another place than the new one: nothing is touched then.
pub fn remove_moved(from: &Store, to: &Store, since: f64) -> io::Result<()> {
    if !from.dir().try_exists()? {
        let drive = from.dir().parent().is_some_and(Path::is_dir);
        return if drive { Ok(()) } else { Err(io::Error::new(io::ErrorKind::NotFound, "the old folder can't be reached")) };
    }
    apart(from.dir(), to.dir())?;
    for uid in from.try_characters()? {
        let (old, new) = (from.dir().join(PICTURES).join(&uid), to.dir().join(PICTURES).join(&uid));
        if old.is_dir() && new.is_dir() {
            apart(&old, &new)?; // (a folder in it can lead elsewhere)
        }
        // (what came with the copy: only of these runs can a picture have been taken out since)
        let copied: HashSet<String> = to.load(&uid)?.runs.into_iter().map(|r| r.id).collect();
        join(to, &uid, from, Join::Tidy)?;
        {
            let _held = from.lock()?;
            let l = from.load(&uid)?;
            if !arrived(&l, to, &uid, Join::Tidy)? {
                return Err(io::Error::new(io::ErrorKind::WouldBlock, "a run came meanwhile"));
            }
            let have = to.load(&uid)?;
            for stem in from.try_pictures(&uid)?.into_keys() {
                let id = run_of_stem(&stem);
                let path = from.dir().join(PICTURES).join(&uid).join(format!("{stem}.jpg"));
                // (its run was deleted since, or it was copied then and taken out of the run since)
                let deleted = have.gone.contains(id);
                let taken_out = copied.contains(id) && have.runs.iter().any(|r| r.id == id) && changed(&path)? < since - 5.0;
                if !deleted && !taken_out {
                    picture_over(from, to, &uid, &stem)?;
                }
                fs::remove_file(path)?;
            }
            fs::remove_file(from.path(&uid).expect("a character's file"))?;
        }
        let _ = fs::remove_dir(from.dir().join(PICTURES).join(&uid));
    }
    remove_empty(from.dir());
    Ok(())
}

/// What time it is where the folder is, as its files get it (unix s): a server's clock can be another than the PC's.
pub fn clock(dir: &Path) -> io::Result<f64> {
    let path = dir.join(format!("{}.tmp", new_id()));
    fs::write(&path, "")?;
    let now = changed(&path);
    fs::remove_file(path)?;
    now
}

/// When a file was last written (unix s).
fn changed(path: &Path) -> io::Result<f64> {
    Ok(fs::metadata(path)?.modified()?.duration_since(std::time::UNIX_EPOCH).map_or(0.0, |d| d.as_secs_f64()))
}
