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
//! Moving is copying (`copy`) and comparing. When the old folder stops answering at any point, it has failed. Only in the
//! same go are files taken out of the old folder (`remove_copied`): a character's, once each of them is in the new one
//! byte for byte, and after it is proven that the two are different places (`apart`): one folder can have many names.
//! Whatever can't be proven stays there. A later start only copies what came late (`bring_late`).

use crate::disk as fs;
use crate::from_site::the_win;
use crate::run::Run;
use crate::store::{Loaded, PICTURES, Page, Store, entries, is_file, line, page_of, run_of, run_of_stem};
use serde_json::{Value, json};
use std::collections::{HashMap, HashSet};
use std::io::{self, Write};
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

/// What the folder has and what waits for it, which counts first.
fn together(mut l: Loaded, late: Loaded) -> Loaded {
    l.runs.retain(|r| !late.gone.contains(&r.id) && !late.runs.iter().any(|n| n.id == r.id));
    l.runs.extend(late.runs.into_iter().filter(|r| !l.gone.contains(&r.id)));
    l.runs.sort_by(|a, b| a.at.total_cmp(&b.at));
    l.newer += late.newer;
    l.taken_over |= late.taken_over;
    l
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
        self.home.path(uid).is_some() && is_file(&self.taken_over.join(uid))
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

    /// Where a new line is written at once: never the player's folder. Back in aLogs' own one, what still waits goes there
    /// before anything newer does: a later state of a run mustn't be overtaken by an earlier one, nor its picture, which can
    /// wait on its own.
    pub fn first(&self) -> &Store {
        let pictures = || names(&self.waiting.dir().join(PICTURES)).is_ok_and(|p| !p.is_empty());
        if self.is_chosen() || self.waits() || pictures() { &self.waiting } else { &self.home }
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
        // (what waits first: carried in between it is in both then, the other way round in neither)
        let late = self.waiting.load(uid)?;
        Ok(together(if there { self.main().load(uid)? } else { Loaded::default() }, late))
    }

    /// A character's record and its pictures in one of the two folders, for who mustn't take "gone for a moment" for "there is
    /// none": the player's folder has to show its mark and not the file.
    pub(crate) fn read_surely(&self, store: &Store, uid: &str) -> io::Result<(Loaded, HashMap<String, u64>)> {
        let away = || io::Error::new(io::ErrorKind::NotFound, "the folder can't be reached");
        let must = self.is_chosen() && store == self.main();
        let lists = |dir: &Path, name: &str| -> io::Result<bool> { Ok(fs::read_dir(dir)?.map(|e| e.map(|e| e.file_name())).collect::<io::Result<Vec<_>>>()?.iter().any(|n| n == name)) };
        let l = match store.load_there(uid) {
            Err(e) if e.kind() == io::ErrorKind::NotFound => {
                if must && (!has_mark(store.dir())? || lists(store.dir(), &format!("{uid}.jsonl"))?) {
                    return Err(away());
                }
                Loaded::default()
            }
            l => l?,
        };
        let pictures = store.try_pictures(uid)?;
        if must && pictures.is_empty() && (!has_mark(store.dir())? || (lists(store.dir(), PICTURES)? && lists(&store.dir().join(PICTURES), uid)? && !store.try_pictures(uid)?.is_empty())) {
            return Err(away());
        }
        Ok((l, pictures))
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
        if !there || self.waiting.path(uid).is_some_and(|p| is_file(&p)) {
            self.waiting.delete(uid, ids)?;
        }
        Ok(())
    }

    /// Deletes everything a character has. The folder has to be there.
    pub fn delete_all(&self, uid: &str) -> io::Result<()> {
        self.main().delete_all(uid)?;
        if self.waiting.path(uid).is_some_and(|p| is_file(&p)) {
            self.waiting.delete_all(uid)?;
        }
        self.note_taken_over(uid)
    }

    /// The runs from before this time, by what the folder and what waits for it say together: (UID, id). An error, never fewer,
    /// when the folder drops out meanwhile.
    fn too_old(&self, before: f64) -> io::Result<Vec<(String, Vec<String>)>> {
        let mut uids = self.waiting.try_characters()?;
        uids.extend(if self.is_chosen() { self.main().characters_there()? } else { self.main().try_characters()? });
        uids.sort();
        uids.dedup();
        let of = |uid: String| -> io::Result<_> {
            let late = self.read_surely(&self.waiting, &uid)?.0;
            let runs = together(self.read_surely(self.main(), &uid)?.0, late).runs;
            Ok((uid, runs.into_iter().filter(|r| r.older_than(before)).map(|r| r.id).collect()))
        };
        uids.into_iter().map(of).collect()
    }

    /// How many runs `drop_older` would take out.
    pub fn older(&self, before: f64) -> io::Result<usize> {
        Ok(self.too_old(before)?.iter().map(|(_, ids)| ids.len()).sum())
    }

    /// Takes out every run from before this time. The folder has to be there. The answer: how many.
    pub fn drop_older(&self, before: f64) -> io::Result<usize> {
        let mut n = 0;
        for (uid, ids) in self.too_old(before)? {
            if ids.is_empty() {
                continue;
            }
            // (the pictures first: broken off in between, the next look finds the runs again and goes on. One may still wait
            // whose run has gone ahead)
            for store in [&self.waiting, self.main()] {
                store.delete_pictures(&uid, &ids)?;
            }
            // (what waits last: it says more about a run than the folder)
            for store in [self.main(), &self.waiting] {
                store.drop_runs(&uid, &ids)?;
            }
            n += ids.len();
        }
        Ok(n)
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

    /// A move can have emptied the folder since `carry` began: what was brought to it then goes on waiting, for the new one.
    fn still_there(&self) -> io::Result<()> {
        if self.there() { Ok(()) } else { Err(io::Error::new(io::ErrorKind::NotFound, "the folder isn't in use any more")) }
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
            let l = join(to, &uid, from, Join::Late, None)?;
            self.still_there()?;
            // a line written meanwhile stays: only the ones just carried go
            let _held = from.lock()?;
            let now = from.load(&uid)?;
            if now.lines == l.lines && now.gone == l.gone && now.taken_over == l.taken_over {
                gone(fs::remove_file(from.path(&uid).expect("a character's file")))?;
            }
        }
        for uid in pictures {
            for stem in from.stems(&uid).unwrap_or_default() {
                let (id, page) = (run_of_stem(&stem), page_of(&stem));
                if from.load(&uid)?.runs.iter().any(|r| r.id == id) {
                    continue; // (its run first)
                }
                // (read with the folder held: the app and the meter both carry, and the older one mustn't come last)
                let there = to.lock()?;
                let Some(path) = from.picture(&uid, id, page) else { continue };
                let jpeg = fs::read(&path)?;
                let l = to.load(&uid)?;
                if l.runs.iter().any(|r| r.id == id) {
                    to.write_picture(&uid, id, page, &jpeg)?;
                    self.still_there()?;
                } else if !l.gone.contains(id) {
                    continue; // (its run is in the folder used before: the only copy of it stays)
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

fn is_dir(p: &Path) -> bool {
    fs::metadata(p).is_ok_and(|m| m.is_dir())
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
    Ok(fs::exists(dir.join(MARK))? || !Store::at(dir.to_path_buf()).try_characters()?.is_empty())
}

/// The same of a folder that has just been made or has just answered: "not found" is a drive that is away for a moment then,
/// and an error. Taken for an empty folder, `undo_copy` would delete what it held before.
pub fn holds_records_now(dir: &Path) -> io::Result<bool> {
    Ok(has_mark(dir)? || !Store::at(dir.to_path_buf()).characters_there()?.is_empty())
}

/// Is there another folder with records inside this one, or can't that be said (also: folders more than three deep, where
/// nobody looks)? Who deletes this one takes it along.
pub fn holds_another(dir: &Path) -> bool {
    fn deeper(dir: &Path, levels: u8) -> io::Result<bool> {
        for e in entries(dir)? {
            let inner = e.path();
            if e.file_type()?.is_dir() && (levels == 0 || holds_records(&inner)? || deeper(&inner, levels - 1)?) {
                return Ok(true);
            }
        }
        Ok(false)
    }
    deeper(dir, 3).unwrap_or(true)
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
    /// How often an aLogs began to use it: more than before means that somebody did since, also when they have left again.
    uses: u64,
}

/// Does the folder's own listing show a mark? An error when the folder isn't found.
fn has_mark(dir: &Path) -> io::Result<bool> {
    for e in fs::read_dir(dir)? {
        if e?.file_name().to_str().is_some_and(|n| n.eq_ignore_ascii_case(MARK)) {
            return Ok(true);
        }
    }
    Ok(false)
}

/// None: the folder is there and has no mark.
fn mark(dir: &Path) -> io::Result<Option<Mark>> {
    let text = match fs::read(dir.join(MARK)) {
        // (a drive that was away for a moment says so too: taken for a folder without a mark, it would get a new one, and
        // who else uses it would be forgotten. So the folder itself has to answer that it has none)
        Err(e) if e.kind() == io::ErrorKind::NotFound => return if has_mark(dir)? { Err(e) } else { Ok(None) },
        text => text?,
    };
    let v: Value = serde_json::from_slice(&text).unwrap_or_default();
    let id = v["id"].as_str().unwrap_or("").to_string();
    if id.is_empty() {
        // (not whole: nobody knows any more who used the folder, so it is never taken for this aLogs' alone)
        return Ok(Some(Mark { id, used_by: vec!["unknown".into()], uses: u64::MAX }));
    }
    let used_by = v["used_by"].as_array().into_iter().flatten().filter_map(|u| u.as_str().map(str::to_string)).collect();
    Ok(Some(Mark { id, used_by, uses: v["uses"].as_u64().unwrap_or(0) }))
}

fn write_mark(dir: &Path, m: &Mark) -> io::Result<()> {
    let tmp = dir.join(format!("{MARK}.tmp"));
    let mut f = fs::File::create(&tmp)?;
    f.write_all(line(json!({"what": "Run History of aLogs. The folder is only used while this file is in it.", "id": m.id, "used_by": m.used_by, "uses": m.uses})).as_bytes())?;
    f.sync_all()?;
    drop(f);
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
        m.uses = m.uses.saturating_add(1);
    }
    write_mark(dir, &m)?;
    Ok(m.id)
}

/// Does another aLogs than `who` keep its runs in this folder too?
pub fn shared(dir: &Path, who: &str) -> io::Result<bool> {
    Ok(mark(dir)?.is_some_and(|m| m.used_by.iter().any(|u| u != who)))
}

/// How often an aLogs has begun to use this folder. An error when the folder isn't found.
pub fn uses(dir: &Path) -> io::Result<u64> {
    Ok(mark(dir)?.map_or(0, |m| m.uses))
}

/// The id a folder has in its mark. None: it has no mark, like aLogs' own folder and one that was moved out of, or it isn't
/// there.
pub fn id_of(dir: &Path) -> io::Result<Option<String>> {
    match mark(dir) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        m => Ok(m?.map(|m| m.id)),
    }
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
    another(a, b)?;
    another(b, a)
}

/// The same with a file in `here` alone: enough to read the other one, which may be full or write-protected.
pub fn another(here: &Path, other: &Path) -> io::Result<()> {
    let name = format!(".alogs-{}.tmp", new_id());
    fs::File::create_new(here.join(&name))?;
    // (opened, not only asked for: an answer about a network folder can be an old one)
    let seen = fs::File::open(other.join(&name));
    let listed = fs::read_dir(other);
    fs::remove_file(here.join(&name))?;
    match seen {
        Ok(_) => Err(io::Error::new(io::ErrorKind::AlreadyExists, SAME)),
        Err(e) if e.kind() == io::ErrorKind::NotFound => listed.map(drop), // (and the folder itself is there)
        Err(e) => Err(e),
    }
}
const SAME: &str = "both are the same folder";

/// Did `apart` or `another` find one folder under two names?
pub fn is_same(e: &io::Error) -> bool {
    e.kind() == io::ErrorKind::AlreadyExists && e.to_string() == SAME
}

/// The same as `overlap`, by the names alone: the disk isn't asked.
pub fn overlap_by_name(a: &Path, b: &Path) -> bool {
    let plain = |p: &Path| PathBuf::from(p.to_string_lossy().to_lowercase());
    let (a, b) = (plain(a), plain(b));
    a.starts_with(&b) || b.starts_with(&a)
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
    overlap_by_name(&real(a), &real(b))
}

#[derive(Clone, Copy, PartialEq)]
enum Join {
    /// Newer states of runs: they count, unless the run was deleted meanwhile.
    Late,
    /// From the folder in use to another one that may have a record too. What the player deleted or took out in the one
    /// in use goes there as well; all other runs of both stay, and of a run both have the state that says more.
    Move,
    /// The end of a move, right after the copy: the later state of a run counts, whatever it says.
    End,
    /// What came to the old folder after a move. The new one is in use since: what was deleted there stays deleted.
    /// With a time: only of runs that began before it and are over (another aLogs writes there too).
    After(Option<f64>),
}

/// Does a run count for a look that is for the time `until`?
fn in_time(r: &Run, until: Option<f64>) -> bool {
    until.is_none_or(|t| r.at <= t && r.ended.is_some())
}

/// How much is known of a run: of two states of it whose order nobody knows, the fuller one is taken for the later.
fn known(v: &Value) -> usize {
    match v {
        Value::Null => 0,
        Value::Array(l) => l.iter().map(known).sum(),
        Value::Object(o) => o.iter().filter(|(k, _)| !k.ends_with("left_out")).map(|(_, v)| known(v)).sum(),
        _ => 1,
    }
}

/// What the record saw itself says more than any older file, and that more than the site: far more than a line can have.
const RANK: usize = 1 << 30;

fn run_in(text: &str) -> Option<(Run, usize)> {
    let v: Value = serde_json::from_str(text).ok()?;
    let n = known(&v);
    run_of(&v).map(|r| {
        let rank = if r.from_site { 0 } else if r.earlier { 1 } else { 2 };
        (r, n + rank * RANK)
    })
}

/// The site's version of a win that the other record has of its own (they have different ids: one goes by its beginning).
fn has_its_own(have: &Loaded, r: &Run) -> bool {
    r.from_site && have.runs.iter().any(|own| the_win(own, r))
}

/// Of each run in a record how much is known, and whether its team mates are left out.
fn states(have: &Loaded) -> HashMap<String, (usize, bool)> {
    have.lines.iter().filter_map(|t| run_in(t)).map(|(r, n)| (r.id, (n, r.mates_left_out))).collect()
}

/// What of this line the other record (`have`, its `states`) still needs: the line to add there, or nothing. `outdated`:
/// the runs of which it has a state that this line's own record had before.
fn needed(text: &str, have: &Loaded, states: &HashMap<String, (usize, bool)>, outdated: &HashSet<String>, how: Join) -> Option<String> {
    if have.lines.iter().any(|l| l == text) {
        return None;
    }
    let same = || Some(text.to_string());
    let until = if let Join::After(t) = how { t } else { None };
    // (a newer aLogs' line: whose and from when it is can't be said)
    let Some((r, n)) = run_in(text) else { return if until.is_none() { same() } else { None } };
    if !in_time(&r, until) {
        return None;
    }
    let there = states.get(&r.id);
    if (how != Join::Move && have.gone.contains(&r.id)) || has_its_own(have, &r) {
        return None;
    }
    match (how, there) {
        // (two can wait for one folder: whoever carries last, the site's version never goes over the player's own)
        (Join::Late, Some((m, _))) if n / RANK < m / RANK => None,
        (Join::Late, _) | (_, None) => same(),
        _ if outdated.contains(&r.id) => same(),
        (Join::End, _) => None, // (written there since)
        (Join::Move, Some(_)) => {
            // what was taken out in the folder in use is so there too, whatever else is known there
            let was = have.runs.iter().find(|h| h.id == r.id)?;
            let mut keep = was.clone();
            if r.mates_left_out && !was.mates_left_out {
                keep = Run { mates_left_out: true, ..keep.without_mates() };
            }
            keep = r.left_out.iter().fold(keep, |k, part| k.without(part));
            let kept = line(json!({"op": "run", "run": keep})).trim_end().to_string();
            // (as much known in both: the folder in use has the player's latest word)
            if run_in(&kept).is_none_or(|(_, m)| n >= m) { same() } else { (keep != *was).then_some(kept) }
        }
        (Join::After(_), Some((m, true))) if !r.mates_left_out => {
            let v = json!({"op": "run", "run": r.without_mates()});
            let text = line(v).trim_end().to_string();
            run_in(&text).is_some_and(|(_, n)| n > *m).then_some(text)
        }
        (_, Some((m, _))) => (n > *m).then(|| text.to_string()),
    }
}

/// Adds the lines of `from` to a character's record in `to`, and says what they were. Nothing in `to` is lost by it;
/// the same lines a second time change nothing. `before`: lines `from` had at an earlier look.
fn join(to: &Store, uid: &str, store: &Store, how: Join, before: Option<&HashSet<String>>) -> io::Result<Loaded> {
    let _held = to.lock()?;
    // (read only now: two may be at it, and who waited must not add what is outdated since)
    // every line it had, also the outdated ones; before the rest, so that none of them is newer
    let lines = if how == Join::Late { vec![] } else { fs::read(store.path(uid).expect("a character's file"))? };
    let lines: HashSet<&[u8]> = lines.split(|b| *b == b'\n').collect();
    // (what waits can have been carried by somebody else; another folder's file has to be there)
    let from = if how == Join::Late { store.load(uid)? } else { store.load_there(uid)? };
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
    let outdated: HashSet<String> = {
        let was = |l: &String| lines.contains(l.as_bytes()) || before.is_some_and(|b| b.contains(l));
        have.lines.iter().filter(|l| was(l) && !from.lines.contains(l)).filter_map(|l| run_in(l)).map(|(r, _)| r.id).collect()
    };
    let mut text: String = from.lines.iter().filter_map(|l| needed(l, &have, &states, &outdated, how)).map(|l| l + "\n").collect();
    if from.taken_over && !have.taken_over && !matches!(how, Join::After(Some(_))) {
        text += &line(json!({"op": "taken_over"}));
    }
    if !text.is_empty() {
        to.append_held(uid, &text)?;
    }
    // the site's version of a win makes room for the player's own, and leaves it its pictures
    let site = |l: &Loaded| l.runs.iter().filter(|r| r.from_site && r.kind == crate::SIM).cloned().collect::<Vec<_>>();
    if !site(&have).is_empty() || !site(&from).is_empty() {
        let now = to.load(uid)?;
        let doubled: Vec<(String, String)> = site(&now).iter().filter_map(|s| Some((s.id.clone(), now.runs.iter().find(|own| the_win(own, s))?.id.clone()))).collect();
        if !doubled.is_empty() {
            let not = |text: &String| run_in(text).is_none_or(|(r, _)| !doubled.iter().any(|(site, _)| *site == r.id));
            to.rewrite_held(uid, |l| l.lines.retain(not), |_| None)?;
            doubled.iter().try_for_each(|(site, own)| hand_over(to, uid, site, own, to))?;
        }
        if how == Join::Late {
            for s in site(&from) {
                if let Some(own) = now.runs.iter().find(|own| the_win(own, &s)) {
                    hand_over(store, uid, &s.id, &own.id, to)?;
                }
            }
        }
    }
    // (in a move `bring_late` does so at its end)
    if how == Join::Late && !from.gone.is_subset(&have.gone) {
        to.rewrite_held(uid, |l| add_gone(l, &from, |_| true), |_| None)?;
        for id in &from.gone {
            for page in [Page::Result, Page::Battle] {
                if let Some(p) = to.picture(uid, id, page) {
                    fs::remove_file(p)?;
                }
            }
        }
    }
    if matches!(how, Join::Move | Join::End) {
        if from.runs.iter().any(|r| r.mates_left_out && states.get(&r.id).is_some_and(|s| !s.1)) {
            to.rewrite_held(uid, |_| {}, |_| None)?; // (their names leave the file)
        }
        for r in from.runs.iter().filter(|r| !r.left_out.is_empty()) {
            for (part, page) in [(crate::RESULT_PICTURE, Page::Result), (crate::BATTLE_PICTURE, Page::Battle)] {
                let gone = r.left_out.iter().any(|p| p == part) && store.picture(uid, &r.id, page).is_none();
                if let Some(p) = to.picture(uid, &r.id, page).filter(|_| gone) {
                    fs::remove_file(p)?;
                }
            }
        }
    }
    Ok(from)
}

fn add_gone(l: &mut Loaded, from: &Loaded, which: impl Fn(&str) -> bool) {
    l.gone.extend(from.gone.iter().filter(|g| which(g)).cloned());
    for (id, g) in from.gone_at.iter().filter(|(g, _)| which(g)) {
        l.gone_at.entry(id.clone()).or_insert_with(|| g.clone());
    }
}

/// The pictures of a run that goes become another run's, unless that one has them already (in `to`).
fn hand_over(store: &Store, uid: &str, goes: &str, stays: &str, to: &Store) -> io::Result<()> {
    for page in [Page::Result, Page::Battle] {
        let Some(p) = store.picture(uid, goes, page) else { continue };
        if to.picture(uid, stays, page).is_some() || store.picture(uid, stays, page).is_some() {
            gone(fs::remove_file(p))?;
        } else {
            fs::rename(&p, picture_in(store, uid, &page.stem(stays)))?;
        }
    }
    Ok(())
}

/// The new folder is used without the runs of the old one: what was deleted there doesn't come back in it either. Runs
/// that are in the new one stay.
pub fn bring_deleted(from: &Store, to: &Store) -> io::Result<()> {
    for uid in from.try_characters()? {
        let l = from.load_there(&uid)?;
        let _held = to.lock()?;
        let have: HashSet<String> = to.load(&uid)?.runs.into_iter().map(|r| r.id).collect();
        if l.gone.iter().any(|g| !have.contains(g)) {
            to.rewrite_held(&uid, |now| add_gone(now, &l, |g| !have.contains(g)), |_| None)?;
        }
    }
    Ok(())
}

/// Does `to` have everything of this character that `from` holds?
fn arrived(from: &Loaded, to: &Store, uid: &str, how: Join) -> io::Result<bool> {
    let have = to.load(uid)?;
    let states = states(&have);
    Ok(from.lines.iter().all(|l| needed(l, &have, &states, &HashSet::new(), how).is_none()))
}

/// Whose records were copied, with the lines each had then.
pub type Copied = HashMap<String, HashSet<String>>;

/// Copies every character's runs and pictures to another folder, comparing each with what arrived. `go` hears how far
/// it is (done, of) and says whether to go on. `from` is only read, and has to answer to the end: an error if it doesn't.
/// The answer is for `bring_late`.
pub fn copy(from: &Store, to: &Store, mut go: impl FnMut(usize, usize) -> bool) -> io::Result<Copied> {
    let uids = from.try_characters()?;
    let mut pictures: Vec<(String, Vec<String>)> = vec![];
    for u in &uids {
        pictures.push((u.clone(), from.stems(u)?));
    }
    let all = uids.len() + pictures.iter().map(|p| p.1.len()).sum::<usize>();
    let mut done = 0;
    let mut step = |n: &mut usize| {
        *n += 1;
        if go(*n, all) { Ok(()) } else { Err(io::Error::new(io::ErrorKind::Interrupted, "stopped")) }
    };
    let mut copied = Copied::new();
    for uid in &uids {
        let l = join(to, uid, from, Join::Move, None)?;
        if !arrived(&l, to, uid, Join::Move)? {
            return Err(io::Error::other("the copy isn't the same"));
        }
        copied.insert(uid.clone(), l.lines.into_iter().collect());
        step(&mut done)?;
    }
    for (uid, stems) in &pictures {
        let (theirs, have) = (from.load_there(uid), to.load(uid)?);
        for stem in stems {
            let left_out = theirs.as_ref().is_ok_and(|l| l.runs.iter().any(|r| r.id == run_of_stem(stem) && has_its_own(&have, r)));
            if !left_out {
                picture_over(from, to, uid, stem, false)?;
            }
            step(&mut done)?;
        }
    }
    // the pictures can take minutes, and runs go on meanwhile
    for (uid, lines) in late_lines(from, to, Some(&copied), None, true)?.1 {
        copied.entry(uid).or_default().extend(lines);
    }
    Ok(copied)
}

fn picture_in(store: &Store, uid: &str, stem: &str) -> PathBuf {
    store.dir().join(PICTURES).join(uid).join(format!("{stem}.jpg"))
}

/// One picture, read again from the other folder and compared. One that is there already stays, unless `newer` and the
/// other folder's was written after it: the meter has read the page again meanwhile.
fn picture_over(from: &Store, to: &Store, uid: &str, stem: &str, newer: bool) -> io::Result<()> {
    let (id, page) = (run_of_stem(stem), page_of(stem));
    if let Some(have) = to.picture(uid, id, page) {
        let written = |p: &Path| fs::metadata(p).and_then(|m| m.modified());
        let theirs = picture_in(from, uid, stem);
        if !newer || !matches!((written(&theirs), written(&have)), (Ok(a), Ok(b)) if a > b) || fs::read(&theirs)? == fs::read(&have)? {
            return Ok(());
        }
    }
    let jpeg = match fs::read(picture_in(from, uid, stem)) {
        // deleted meanwhile with its run, if the folder still answers and says so
        Err(e) if e.kind() == io::ErrorKind::NotFound && !from.load_there(uid)?.runs.iter().any(|r| r.id == id) => return Ok(()),
        read => read?,
    };
    to.write_picture(uid, id, page, &jpeg)?;
    let same = to.picture(uid, id, page).is_some_and(|p| fs::read(p).is_ok_and(|b| b == jpeg));
    if same { Ok(()) } else { Err(io::Error::other("the copy isn't the same")) }
}

/// Takes a copy that was stopped away again, from a folder that held no records before it. The original is whole.
pub fn undo_copy(to: &Store) {
    for uid in to.characters() {
        for stem in to.pictures(&uid).into_keys() {
            let _ = fs::remove_file(picture_in(to, &uid, &stem));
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

/// Copies what came to the old folder after the copy, and says how many runs that were. The new one is in use since: what
/// was deleted there stays deleted. In the move itself (`copied`) the later state of a run counts, every picture that is
/// missing there comes along, and what was deleted or taken out in the old folder meanwhile goes in the new one too.
/// Later those stay away that were taken out of their runs since.
pub fn bring_late(from: &Store, to: &Store, copied: Option<&Copied>) -> io::Result<usize> {
    late_lines(from, to, copied, None, copied.is_some()).map(|l| l.0)
}

/// `bring_late` at a later start, after a move that broke off before its end: what was deleted in the old folder while
/// it was copied goes in the new one too, as the move would have done it.
pub fn bring_late_and_deleted(from: &Store, to: &Store) -> io::Result<usize> {
    late_lines(from, to, None, None, true).map(|l| l.0)
}

/// `bring_late` for a folder that another aLogs goes on using: only runs that began before `until`, when this one left
/// it, and are over.
pub fn bring_late_until(from: &Store, to: &Store, until: f64) -> io::Result<usize> {
    late_lines(from, to, None, Some(until), false).map(|l| l.0)
}

/// `bring_late`, and the lines the old folder had. `deleted`: what was deleted there goes in the new one too.
fn late_lines(from: &Store, to: &Store, copied: Option<&Copied>, until: Option<f64>, deleted: bool) -> io::Result<(usize, Copied)> {
    let mut seen = Copied::new();
    let mut came = 0;
    let uids = from.try_characters()?;
    // a folder that went away reads as an empty one: so all that was there must be there still
    if copied.is_some_and(|c| c.keys().any(|u| !uids.contains(u))) {
        return Err(io::Error::new(io::ErrorKind::NotFound, "the folder went away meanwhile"));
    }
    for uid in uids {
        let had = to.load(&uid)?;
        let known: HashSet<&String> = had.runs.iter().map(|r| &r.id).collect();
        let pictures = || -> io::Result<()> {
            let l = from.load_there(&uid)?;
            for stem in from.stems(&uid)? {
                let id = run_of_stem(&stem).to_string();
                // (a run can have gone ahead of it, in a move that was broken off at its end)
                let part = if page_of(&stem) == Page::Battle { crate::BATTLE_PICTURE } else { crate::RESULT_PICTURE };
                let taken_out = had.runs.iter().any(|r| r.id == id && r.left_out.iter().any(|p| p == part));
                let comes = (copied.is_some() || !taken_out) && !had.gone.contains(&id);
                if comes && l.runs.iter().any(|r| r.id == id && in_time(r, until) && !has_its_own(&had, r)) {
                    picture_over(from, to, &uid, &stem, copied.is_some())?;
                }
            }
            Ok(())
        };
        // (before their runs: broken off in between, the next time takes those runs for old ones; and again for what
        // came in between)
        pictures()?;
        let late = join(to, &uid, from, if copied.is_some() { Join::End } else { Join::After(until) }, copied.and_then(|c| c.get(&uid)))?;
        pictures()?;
        let have = to.load(&uid)?;
        came += late.runs.iter().filter(|r| !known.contains(&r.id) && have.runs.iter().any(|h| h.id == r.id)).count();
        if deleted {
            let ids: Vec<String> = late.gone.iter().filter(|g| !have.gone.contains(*g)).cloned().collect();
            if !ids.is_empty() {
                to.delete(&uid, &ids)?;
                // (and when they were, which only the old folder knows: the site's version of a Sim win is told by that)
                let _held = to.lock()?;
                to.rewrite_held(&uid, |l| add_gone(l, &late, |id| ids.iter().any(|i| i == id)), |_| None)?;
            }
        }
        seen.insert(uid, late.lines.into_iter().collect());
    }
    Ok((came, seen))
}

/// Takes the files out of the old folder that the new one has byte for byte: of a character all or none, so that what
/// stays can still be used. True: no record is left there. Only for the move that has just copied them, never later:
/// a file can be there for a reason by then. An error when the two aren't proven to be different places. Whose files are gone
/// leaves `copied`: `bring_late` doesn't look for them any more then.
pub fn remove_copied(from: &Store, to: &Store, copied_of: &mut Copied) -> io::Result<bool> {
    apart(from.dir(), to.dir())?;
    let mut all = true;
    for uid in from.try_characters()? {
        let (old, new) = (from.dir().join(PICTURES).join(&uid), to.dir().join(PICTURES).join(&uid));
        if is_dir(&old) && is_dir(&new) {
            apart(&old, &new)?; // (a folder in it can lead elsewhere)
        }
        let _held = from.lock()?;
        let l = from.load_there(&uid)?;
        // (as the file has it: a run going on can have a newer line there by now, after this one)
        let have = fs::read(to.path(&uid).expect("a character's file"))?;
        let have: HashSet<&[u8]> = have.split(|b| *b == b'\n').collect();
        let stems = from.stems(&uid)?;
        let same = |stem: &String| -> io::Result<bool> {
            let there = picture_in(to, &uid, stem);
            Ok(fs::exists(&there)? && fs::read(picture_in(from, &uid, stem))? == fs::read(there)?)
        };
        let mut copied = l.torn == 0 && l.lines.iter().all(|t| have.contains(t.as_bytes()));
        for stem in &stems {
            copied = copied && same(stem)?;
        }
        if !copied {
            all = false;
            continue;
        }
        for stem in &stems {
            fs::remove_file(picture_in(from, &uid, stem))?;
        }
        fs::remove_file(from.path(&uid).expect("a character's file"))?;
        copied_of.remove(&uid);
        let _ = fs::remove_dir(old);
    }
    if all {
        // the mark first, and only then the last look: who brings a run just now either is seen here, or finds no mark
        // afterwards and keeps it (`carry`)
        let mark = mark(from.dir())?;
        if mark.is_some() {
            fs::remove_file(from.dir().join(MARK))?;
        }
        if !from.characters_there().is_ok_and(|c| c.is_empty()) {
            if let Some(m) = mark {
                write_mark(from.dir(), &m)?;
            }
            return Ok(false);
        }
        remove_empty(from.dir());
    }
    Ok(all)
}
