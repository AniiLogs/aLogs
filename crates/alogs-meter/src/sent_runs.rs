//! The runs the site has taken, newest last, with the page each opens on (`logs/sent_runs.json`): so that aLogs can
//! link to a run without asking the site anything. The link is made from the id in the answer every send gets anyway.
//! It says only that a run was sent: the site may hold, hide or replace it later, which this list doesn't know.
//!
//! `{"v": 1, "runs": [{"kind", "clientRunId", "gameUid", "at": its playedAt (unix s), "link"}]}`
//! It holds game UIDs, so "Send logs" leaves it out (it sends named files only).

use crate::run_link::KINDS;
use crate::submit::write_json;
use alogs_pyval::{Dict, Value, dict};
use std::path::Path;

pub const FILE: &str = "sent_runs.json";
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

/// The site took `payload` and answered `reply`. The file is read anew each time: the app takes a forgotten account's
/// runs out of it. A run sent again (an update) keeps one entry.
pub fn taken(data: &Path, payload: &Value, reply: &Value) {
    let (kind, run) = (payload.get("kind").py_str(), payload.get("clientRunId").as_str().unwrap_or(""));
    if !KINDS.contains(&kind.as_str()) || run.is_empty() {
        return;
    }
    let file = data.join("logs").join(FILE);
    let kept = std::fs::read_to_string(&file).ok().and_then(|s| Value::json_loads(&s)).unwrap_or(Value::None);
    let mut runs = kept.get("runs").as_list().cloned().unwrap_or_default();
    let same = |r: &Value| ["kind", "clientRunId", "gameUid"].iter().all(|k| r.get(k).py_str() == payload.get(k).py_str());
    runs.retain(|r| !same(r));
    let mut entry: Dict = ["kind", "clientRunId", "gameUid"].iter().map(|k| (Value::Str((*k).into()), payload.get(k).clone())).collect();
    entry.insert("at".into(), payload.get("playedAt").clone());
    entry.insert("link".into(), reply.get("submissionId").as_str().and_then(|id| page(&kind, id)).map_or(Value::None, Value::Str));
    runs.push(Value::Dict(entry));
    if runs.len() > REMEMBERED {
        runs.drain(..runs.len() - REMEMBERED);
    }
    if let Err(e) = write_json(&file, &dict([("v", Value::Int(1)), ("runs", Value::List(runs))]), None) {
        log::warn!(target: "meter", "leaderboard: the list of sent runs is not saved: {e}");
    }
}
