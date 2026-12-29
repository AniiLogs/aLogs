//! The runs the site has taken, newest last, with the page each opens on (`logs/sent_runs.json`): so that aLogs can
//! link to a run without asking the site anything. The link is made from the id in the answer every send gets anyway.
//! It says only that a run was sent: the site may hold, hide or replace it later, which this list doesn't know.
//!
//! `{"v": 1, "runs": [{"kind", "clientRunId", "gameUid", "at": its playedAt (unix s), "link"}]}`
//! It holds game UIDs, so "Send logs" leaves it out (it sends named files only).

use crate::run_link::KINDS;
use alogs_pyval::{Dict, Value, dict};
use std::io::{ErrorKind, Write};
use std::path::Path;
use std::time::Duration;

pub const FILE: &str = "sent_runs.json";
/// A list that couldn't be understood, kept aside (the app removes it with an account it names).
pub const DAMAGED: &str = "sent_runs.bad.json";
/// Looks at a list another program holds, and the wait between them.
const LOOKS: usize = 5;
const WAIT: Duration = Duration::from_millis(200);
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
    let mut look = 1;
    let bytes = loop {
        match std::fs::read(file) {
            Ok(b) => break b,
            Err(e) if e.kind() == ErrorKind::NotFound => return Ok(vec![]),
            Err(e) if look == LOOKS => return Err(e),
            Err(_) => std::thread::sleep(WAIT),
        }
        look += 1;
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

/// The site took `payload` and answered `reply`. The file is read anew each time: the app takes a forgotten account's
/// runs out of it. A run sent again (an update) keeps one entry. It may wait for the disk, so it comes after
/// everything a send does for the player.
pub fn taken(data: &Path, payload: &Value, reply: &Value) {
    let (kind, run) = (payload.get("kind").py_str(), payload.get("clientRunId").as_str().unwrap_or(""));
    if !KINDS.contains(&kind.as_str()) || run.is_empty() {
        return;
    }
    let file = data.join("logs").join(FILE);
    let mut runs = match remembered(&file) {
        Ok(runs) => runs,
        Err(e) => {
            log::warn!(target: "meter", "leaderboard: the list of sent runs can't be read, so it stays as it is, without this run: {e}");
            return;
        }
    };
    let same = |r: &Value| ["kind", "clientRunId", "gameUid"].iter().all(|k| r.get(k).py_str() == payload.get(k).py_str());
    runs.retain(|r| !same(r));
    let mut entry: Dict = ["kind", "clientRunId", "gameUid"].iter().map(|k| (Value::Str((*k).into()), payload.get(k).clone())).collect();
    entry.insert("at".into(), payload.get("playedAt").clone());
    entry.insert("link".into(), reply.get("submissionId").as_str().and_then(|id| page(&kind, id)).map_or(Value::None, Value::Str));
    runs.push(Value::Dict(entry));
    if runs.len() > REMEMBERED {
        runs.drain(..runs.len() - REMEMBERED);
    }
    if let Err(e) = write(&file, &dict([("v", Value::Int(1)), ("runs", Value::List(runs))]).json_dumps()) {
        log::warn!(target: "meter", "leaderboard: the list of sent runs is not saved: {e}");
    }
}
