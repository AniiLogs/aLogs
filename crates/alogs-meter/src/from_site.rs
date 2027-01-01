//! The player's own Battle Parties and Aniimo as the site has them, put to what this PC knows. The site keeps both lists of a
//! character whole: one that is sent takes the place of the one before. On a PC that never read them, or where another one read
//! more since, the first list sent would throw the other PC's away. So the app asks the site when somebody starts to play
//! (alogs-app: my_aniimo.rs) and leaves the answer in `<data>\\from-site\\<uid>.json`; the meter puts it to its own, and sends
//! neither list before.

use crate::aniimo_page::{self as page, Build};
use crate::battle_parties::{self as bp, Party, Run};
use crate::meter::Meter;
use serde_json::Value as J;
use std::path::{Path, PathBuf};

pub const FOLDER: &str = "from-site";
/// An answer from before the meter started counts when it is at most this old: the app asks as soon as it sees who plays.
const BEFORE_S: f64 = 120.0;
/// Without an answer for so long the lists go anyway. (Without the site they can't go either, and the app asks it again sooner
/// than they are tried again.)
const WAIT_S: f64 = 600.0;

pub fn path(data: &Path, uid: &str) -> PathBuf {
    data.join(FOLDER).join(format!("{uid}.json"))
}

/// The site's list of parties and this PC's as one. What was read later counts where both have a party (`newer`: the site's).
pub fn parties(here: &mut Vec<Run>, site: Vec<Run>, newer: bool) {
    let (older, later) = if newer { (std::mem::take(here), site) } else { (site, std::mem::take(here)) };
    *here = older;
    for run in later {
        bp::merge(here, run);
    }
}

/// The same for the Aniimo, each by when it was read.
pub fn aniimo(here: &mut Vec<Build>, site: Vec<Build>, used: &dyn Fn(&Build) -> bool) {
    let mut all = std::mem::take(here);
    all.extend(site);
    all.sort_by_key(|b| b.at);
    for b in &all {
        page::put_in(here, b, used);
    }
}

impl Meter {
    /// Is the site's answer still waited for, before anything of the two lists is sent?
    pub(crate) fn site_waits(&self, now: f64) -> bool {
        self.page.site_since.is_some_and(|since| now - since < WAIT_S)
    }

    /// Once a second: has the app left the site's lists of who plays?
    pub fn from_site(&mut self, now: f64) {
        if self.args.replay {
            return;
        }
        let Some(uid) = self.uid.clone().filter(|_| self.parties.loaded && self.page.loaded) else { return };
        let path = path(&self.env.data, &uid);
        let Ok(text) = std::fs::read_to_string(&path) else { return };
        let _ = std::fs::remove_file(&path);
        let v = serde_json::from_str::<J>(&text).unwrap_or(J::Null);
        // (one that was left here some day is put to the lists too, but the one of now is waited for on)
        let asked = v["asked"].as_f64().unwrap_or(0.0);
        if self.page.site_since.is_none_or(|since| asked >= since - BEFORE_S) {
            self.page.site_since = None;
        }
        self.put_from_site(&v, &uid, now);
    }

    fn put_from_site(&mut self, v: &J, uid: &str, now: f64) {
        let (mut runs, builds) = (bp::runs_of(&v["parties"]), page::builds_of(&v["aniimo"]));
        if runs.is_empty() && builds.is_empty() {
            return;
        }
        // (the site doesn't keep what a card says its four have together: it is their sum where all are known)
        for p in runs.iter_mut().flatten() {
            let each = p.cp.as_ref().filter(|cp| cp.iter().zip(&p.places).all(|(c, q)| c.is_some() || *q == bp::Place::Empty));
            p.total = p.total.or_else(|| each.map(|cp| cp.iter().flatten().sum()));
        }
        let (of_site, theirs_all) = (bp::list(&runs), builds.iter().map(Build::json).collect::<Vec<_>>());
        // (as both are on the site: without what each card says together)
        let bare = |l: &[Party]| l.iter().map(|p| Party { total: None, ..p.clone() }).collect::<Vec<_>>();
        let theirs = bare(&of_site);
        let like = |a: &[J], b: &[J]| a.len() == b.len() && a.iter().all(|x| b.contains(x));
        let (had, had_all) = (bp::list(&self.parties.runs), self.builds_to_send());
        // (the same list: this PC's own says more, where something may be missing in it and what each card says)
        if bare(&had) != theirs {
            let file = std::fs::metadata(bp::store_path(&self.env.data, uid)).and_then(|m| m.modified()).ok();
            let here = file.and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map_or(0.0, |d| d.as_secs_f64());
            let newer = self.parties.changed_at.is_none() && v["parties"]["sent"].as_f64().is_some_and(|t| t > here);
            parties(&mut self.parties.runs, runs, newer);
            self.parties.changed_at = Some(now);
        }
        let runs = &self.parties.runs;
        aniimo(&mut self.page.builds, builds, &|b| bp::has(runs, &b.aniimo, b.cp));
        // what the site has just like that needn't go there again
        let (list, all) = (bp::list(&self.parties.runs), self.builds_to_send());
        if !like(&all, &had_all) || !like(&all, &theirs_all) {
            self.page.changed_at = Some(now);
        }
        if bare(&list) == theirs {
            self.parties.sent = Some(list.clone());
        }
        if like(&all, &theirs_all) {
            self.page.sent = Some(all.clone());
        }
        log::info!(target: "meter", "From the site: the player's own lists ({} Battle Parties, {} Aniimo); known here now {} and {}, before {} and {}",
            of_site.len(), theirs_all.len(), list.len(), all.len(), had.len(), had_all.len());
    }
}
