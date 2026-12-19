//! "Copy the link to my run" (Leaderboards › Sending, off by default): once the site has taken one of the player's runs
//! and its answer has the run's link, the link goes on the clipboard, ready to paste into Discord.
//!
//! The sender asks for the link (`?link=1`) only with the switch on, and only for a run whose link wasn't copied yet.
//! The site gives it only once the run opens for other people: never for a hidden or held run, and for a run that waits
//! for its first clip with that clip's answer. So nothing is copied for a send that failed or still waits.

use crate::submit::write_json;
use alogs_pyval::{Value, dict};
use std::collections::VecDeque;
use std::path::{Path, PathBuf};

/// The records that are runs, with a link of their own. The others (a menu best, the Egg Heist rank) have none.
pub const KINDS: &[&str] = &["interlink_run", "sim_run", "eggheist_match"];
/// How many runs are remembered, so an update of one doesn't copy its link again (kept over a restart).
pub const REMEMBERED: usize = 200;

pub type Clipboard = Box<dyn Fn(&str) -> Result<(), String> + Send>;

pub struct RunLinks {
    file: PathBuf,
    /// Runs done with: their link was copied, or a newer run's was before them.
    done: VecDeque<String>,
    /// When the run whose link was copied last was played.
    newest: f64,
    pub clipboard: Clipboard,
}

fn key(payload: &Value) -> Option<String> {
    let (kind, run) = (payload.get("kind").as_str()?, payload.get("clientRunId").as_str()?);
    (KINDS.contains(&kind) && !run.is_empty()).then(|| format!("{kind}__{run}"))
}

/// The link as it is copied: the site's, and for a short link the language aLogs shows (`?lang=`, as the website's own
/// link button adds it: the Discord card is then in that language). None: not a web link.
pub fn link_to_copy(link: &str, lang: &str) -> Option<String> {
    let fine = link.starts_with("https://") && link.len() <= 300 && link.chars().all(|c| c.is_ascii_graphic());
    if !fine {
        return None;
    }
    let short = link.contains("/lb/") && !link.contains('?');
    Some(if short && lang != "en" && !lang.is_empty() { format!("{link}?lang={lang}") } else { link.to_string() })
}

impl RunLinks {
    pub fn new(data: &Path) -> RunLinks {
        let file = data.join("logs").join("links_copied.json");
        let kept = std::fs::read_to_string(&file).ok().and_then(|s| Value::json_loads(&s)).unwrap_or(Value::None);
        let done = kept.get("runs").as_list().map(|l| l.iter().filter_map(|r| r.as_str().map(String::from)).collect()).unwrap_or_default();
        RunLinks { file, done, newest: kept.get("newest").as_f64().unwrap_or(0.0), clipboard: Box::new(alogs_capture::clipboard::set_text) }
    }

    /// Is this record (or clip) of a run whose link is still to be copied?
    pub fn asks(&self, payload: &Value) -> bool {
        key(payload).is_some_and(|k| !self.done.contains(&k))
    }

    /// The site answered for this run, played at `when`, with `link` (a run that isn't open to others has none): on the
    /// clipboard it goes, unless it was there before or a run played later had its link copied. True when it was copied
    /// now. A clipboard that can't be had leaves the run to its next answer (its clip's, an update's).
    pub fn answered(&mut self, payload: &Value, when: f64, link: &Value, lang: &str, now: f64) -> bool {
        let Some(k) = key(payload).filter(|k| !self.done.contains(k)) else { return false };
        let Some(link) = link.as_str().and_then(|l| link_to_copy(l, lang)) else { return false };
        // (a time still to come is a clock that was set back since: it must not hold up the runs played now)
        let older = when < self.newest && self.newest <= now + 60.0;
        if older {
            log::info!(target: "meter", "leaderboard: a run's link is not copied: a later run's is on the clipboard");
        } else if let Err(e) = (self.clipboard)(&link) {
            log::warn!(target: "meter", "leaderboard: a run's link is not copied: {e}");
            return false;
        } else {
            log::info!(target: "meter", "leaderboard: the run's link is on the clipboard");
            self.newest = when;
        }
        self.done.push_back(k);
        while self.done.len() > REMEMBERED {
            self.done.pop_front();
        }
        let runs = self.done.iter().map(|r| Value::Str(r.clone())).collect();
        let _ = write_json(&self.file, &dict([("newest", Value::Float(self.newest)), ("runs", Value::List(runs))]), None);
        !older
    }
}
