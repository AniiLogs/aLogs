//! The runs the site has taken, newest last, with the page each opens on (`logs/sent_runs.json`): so that aLogs can
//! link to a run without asking the site anything. The link is made from the id in the answer every send gets anyway.
//! It says only that a run was sent: the site may hold, hide or replace it later, which this list doesn't know.
//!
//! `{"v": 1, "runs": [{"kind", "clientRunId", "gameUid", "at": its playedAt (unix s), "link"}]}`
//! It holds game UIDs, so "Send logs" leaves it out (it sends named files only).

use crate::run_link::KINDS;
use alogs_pyval::{Dict, Value, dict};
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

pub const FILE: &str = "sent_runs.json";
/// A list that couldn't be understood, kept aside (the app removes it with an account it names).
pub const DAMAGED: &str = "sent_runs.bad.json";
/// The wait before the next try at a list that can't be had now: the first, doubled each time up to the longest.
const WAIT: Duration = Duration::from_millis(200);
const LONGEST_WAIT: Duration = Duration::from_secs(10);
/// How many runs are remembered.
pub const REMEMBERED: usize = 2000;
const BOARDS: &str = "https://aniilogs.app/leaderboard/";

/// The page the run with this id on the site opens on, as the site's own links name it.
fn page(kind: &str, id: &str) -> Option<String> {
    let mode = match kind {
        "interlink_run" => "interlink",
        "sim_run" => "sim",
        "eggheist_match" => "eggheist",
        _ => return None,
    };
    let fine = !id.is_empty() && id.len() <= 100 && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
    fine.then(|| format!("{BOARDS}?mode={mode}&run={id}"))
}

/// The remembered runs: none only when there is no list yet. A damaged list is put aside first. Err: the list is there
/// and can't be had now, so nothing may be written over it.
fn remembered(file: &Path) -> std::io::Result<Vec<Value>> {
    let bytes = match std::fs::read(file) {
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(vec![]),
        read => read?,
    };
    let kept = String::from_utf8(bytes).ok().and_then(|s| Value::json_loads(&s));
    if let Some(runs) = kept.as_ref().and_then(|k| k.get("runs").as_list()) {
        return Ok(runs.clone());
    }
    std::fs::rename(file, file.with_file_name(DAMAGED))?;
    log::warn!(target: "meter", "leaderboard: the list of sent runs was damaged: kept aside as {DAMAGED}, a new one begins");
    Ok(vec![])
}

/// Whole and on the disk before it takes the list's place, by a name of its own: the app writes the list too.
fn write(file: &Path, text: &str) -> std::io::Result<()> {
    let tmp = file.with_file_name("sent_runs.meter.tmp");
    let mut f = std::fs::File::create(&tmp)?;
    f.write_all(text.as_bytes())?;
    f.sync_all()?;
    drop(f);
    std::fs::rename(&tmp, file)
}

/// What the list keeps of a run the site took (None: not a run).
fn entry(payload: &Value, reply: &Value) -> Option<Value> {
    let (kind, run) = (payload.get("kind").py_str(), payload.get("clientRunId").as_str().unwrap_or(""));
    if !KINDS.contains(&kind.as_str()) || run.is_empty() {
        return None;
    }
    let mut entry: Dict = ["kind", "clientRunId", "gameUid"].iter().map(|k| (Value::Str((*k).into()), payload.get(k).clone())).collect();
    entry.insert("at".into(), payload.get("playedAt").clone());
    entry.insert("link".into(), reply.get("submissionId").as_str().and_then(|id| page(&kind, id)).map_or(Value::None, Value::Str));
    Some(Value::Dict(entry))
}

/// Puts `new` into the list, all or (Err) none. The file is read anew each time, and nobody else changes it meanwhile
/// (its lock): the app takes a forgotten account's runs out of it. A run sent again (an update) keeps one entry.
fn put(data: &Path, new: &[Value]) -> std::io::Result<()> {
    let file = data.join("logs").join(FILE);
    let _mine = alogs_protocol::settings::lock_beside(&file)?;
    let mut runs = remembered(&file)?;
    for entry in new {
        runs.retain(|r| !["kind", "clientRunId", "gameUid"].iter().all(|k| r.get(k).py_str() == entry.get(k).py_str()));
        runs.push(entry.clone());
    }
    if runs.len() > REMEMBERED {
        runs.drain(..runs.len() - REMEMBERED);
    }
    write(&file, &dict([("v", Value::Int(1)), ("runs", Value::List(runs))]).json_dumps())
}

#[derive(Default)]
struct Waiting {
    runs: Vec<Value>,
    /// A thread is writing them down (it ends when none is left).
    writing: bool,
    closing: bool,
}

/// Writes the list on a thread of its own, so that a slow disk or a list another program holds never holds up the
/// sender. A run stays here until it is in the list.
pub struct SentRuns {
    data: PathBuf,
    state: Arc<(Mutex<Waiting>, Condvar)>,
}

impl SentRuns {
    pub fn new(data: &Path) -> SentRuns {
        SentRuns { data: data.to_path_buf(), state: Default::default() }
    }

    /// The site took `payload` and answered `reply`.
    pub fn taken(&self, payload: &Value, reply: &Value) {
        let Some(entry) = entry(payload, reply) else { return };
        let mut w = self.state.0.lock().unwrap();
        w.runs.push(entry);
        if !w.writing {
            let (data, state) = (self.data.clone(), self.state.clone());
            // (no thread to be had: the next run sent tries again, with this one)
            w.writing = std::thread::Builder::new().name("sent-runs".into()).spawn(move || write_down(&data, &state)).is_ok();
        }
    }

    /// The meter is closing: waits until every run is in the list, for at most `limit`.
    pub fn finish(&self, limit: Duration) -> bool {
        let (lock, changed) = &*self.state;
        let mut w = lock.lock().unwrap();
        w.closing = true;
        changed.notify_all();
        let (w, _) = changed.wait_timeout_while(w, limit, |w| w.writing).unwrap();
        if !w.runs.is_empty() {
            log::warn!(target: "meter", "leaderboard: closing with {} sent runs not in the list of sent runs", w.runs.len());
        }
        w.runs.is_empty()
    }
}

fn write_down(data: &Path, (lock, changed): &(Mutex<Waiting>, Condvar)) {
    let (mut pause, mut said) = (WAIT, false);
    let mut w = lock.lock().unwrap();
    while !w.runs.is_empty() {
        let new = w.runs.clone();
        drop(w);
        let done = put(data, &new);
        w = lock.lock().unwrap();
        match done {
            Ok(()) => {
                w.runs.drain(..new.len());
                pause = WAIT;
            }
            Err(e) => {
                if !std::mem::replace(&mut said, true) {
                    log::warn!(target: "meter", "leaderboard: the list of sent runs can't be written now, tried again: {e}");
                }
                // (closing cuts a long wait short, and then it is tried at the shortest)
                let until = Instant::now() + pause;
                while let Some(left) = until.checked_duration_since(Instant::now()).filter(|_| !w.closing || pause == WAIT) {
                    w = changed.wait_timeout(w, left).unwrap().0;
                }
                pause = if w.closing { WAIT } else { (pause * 2).min(LONGEST_WAIT) };
            }
        }
    }
    w.writing = false;
    changed.notify_all();
}
