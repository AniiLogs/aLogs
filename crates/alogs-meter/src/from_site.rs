//! The player's own Battle Parties and Aniimo as the site has them, put to what this PC knows. The site keeps both lists of a
//! character whole: one that is sent takes the place of the one before. On a PC that never read them, or where another one read
//! more since, the first list sent would throw the other PC's away. So the app asks the site when somebody starts to play
//! (alogs-app: my_aniimo.rs) and leaves the answer in `<data>\\from-site\\<uid>.json`; the meter puts it to its own, and sends
//! neither list before.

use crate::aniimo_page::{self as page, Build};
use crate::battle_parties::{self as bp, Party, Place, Run};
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
    here.clone_from(&older);
    for run in later.iter().cloned() {
        bp::merge(here, run);
    }
    // One of which so much was changed that its Aniimo don't tell it any more stands there twice now, as it was and as it is. It is
    // told by its name here, which the player gave it or the game: no name stands there more often than in one of the two lists.
    let (was, now): (Vec<&Party>, Vec<&Party>) = (older.iter().flatten().collect(), later.iter().flatten().collect());
    let count = |list: &[&Party], name: &str| list.iter().filter(|p| p.name == name).count();
    let old = |p: &Party| was.contains(&p) && !now.contains(&p);
    for l in &now {
        while here.iter().flatten().filter(|p| p.name == l.name).count() > count(&was, &l.name).max(count(&now, &l.name)) {
            let at = |outdated: bool| here.iter().enumerate().find_map(|(r, run)| run.iter().position(|p| p.name == l.name && old(p) == outdated).map(|i| (r, i)));
            let (Some(before), Some(after)) = (at(true), at(false)) else { break };
            if here[after.0].len() >= here[before.0].len() {
                cut(here, before);
            } else {
                // (in the longer piece its place in the list is known)
                here[before.0][before.1] = here[after.0][after.1].clone();
                cut(here, after);
            }
        }
    }
}

/// Takes a party out. What stood before and after it isn't one right behind the other by that.
fn cut(runs: &mut Vec<Run>, (r, i): (usize, usize)) {
    let after = runs[r].split_off(i + 1);
    runs[r].pop();
    if !after.is_empty() {
        runs.insert(r + 1, after);
    }
    if runs[r].is_empty() {
        runs.remove(r);
    }
}

/// The CP of one of a party's four.
fn cp_of(p: &Party, i: usize) -> Option<i64> {
    p.cp.as_ref().and_then(|cp| cp.get(i).copied().flatten())
}

/// Is this the list that this PC sent, as the site has it? It gives back no Aniimo that it doesn't know yet (the day of a game
/// update), and the basic form where none was told.
fn own_copy(here: &[Party], site: &[Party]) -> bool {
    let place = |a: &Party, b: &Party, i: usize| match (&a.places[i], &b.places[i]) {
        (_, Place::Unknown) => true,
        (Place::Known(p), Place::Known(q)) => bp::can_be(p, q) && cp_of(a, i) == cp_of(b, i),
        (p, q) => p == q,
    };
    here.len() == site.len() && here.iter().zip(site).all(|(a, b)| a.name == b.name && a.places.len() == b.places.len() && (0..a.places.len()).all(|i| place(a, b, i)))
}

/// The places that the site doesn't tell, as this PC knows them: in the party of that name whose others are the same.
fn told_here(site: &mut [Run], here: &[Run]) {
    let fits = |p: &Party, q: &Party| p.name == q.name && p.places.len() == q.places.len() && p.places.iter().any(|a| matches!(a, Place::Known(_)))
        && p.places.iter().zip(&q.places).all(|(a, b)| a == b || *a == Place::Unknown);
    for p in site.iter_mut().flatten().filter(|p| p.places.contains(&Place::Unknown)) {
        let Some(q) = here.iter().flatten().find(|q| fits(p, q)) else { continue };
        let cp: Vec<Option<i64>> = (0..p.places.len()).map(|i| if p.places[i] == Place::Unknown { cp_of(q, i) } else { cp_of(p, i) }).collect();
        p.places.clone_from(&q.places);
        p.cp = cp.iter().any(Option::is_some).then_some(cp);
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
        // (nobody was signed in for them until now: from here on what the site has is waited for)
        let signed_in = self.reads_teams();
        if signed_in && !self.page.signed_in && !self.page.site_said {
            self.page.site_since = Some(now);
        }
        self.page.signed_in = signed_in;
        let path = path(&self.env.data, &uid);
        if let Ok(text) = std::fs::read_to_string(&path) {
            let _ = std::fs::remove_file(&path);
            let v = serde_json::from_str::<J>(&text).unwrap_or(J::Null);
            // (one that was left here some day is put to the lists too, but the one of now is waited for on)
            let asked = v["asked"].as_f64().unwrap_or(0.0);
            if v["meter"] == std::process::id() || self.page.site_since.is_none_or(|since| asked >= since - BEFORE_S) {
                (self.page.site_since, self.page.site_said) = (None, true);
            }
            // (what still waits to be sent from another day is in this PC's lists too, and goes with them)
            let left = self.submitter.as_ref().map_or([false; 2], |s| s.lists_left(&uid));
            self.put_from_site(&v, &uid, left, now);
        }
        if !self.site_waits(now) && let Some(s) = &self.submitter {
            s.lists_go(&uid);
        }
    }

    fn put_from_site(&mut self, v: &J, uid: &str, left: [bool; 2], now: f64) {
        let (mut runs, builds) = (bp::runs_of(&v["parties"]), page::builds_of(&v["aniimo"]));
        told_here(&mut runs, &self.parties.runs);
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
        let file = bp::store_path(&self.env.data, uid);
        let all_sent = self.parties.changed_at.is_none() && !left[0] && std::fs::read_to_string(&file).ok().and_then(|t| serde_json::from_str::<J>(&t).ok()).is_some_and(|f| f["sent"].is_number());
        if all_sent && own_copy(&had, &of_site) {
            // (this PC's own says more: what each card says, where something may be missing in it, and what the site doesn't know)
            self.parties.sent = Some(had.clone());
        } else if of_site.is_empty() {
            self.parties.changed_at = (!had.is_empty()).then_some(now).or(self.parties.changed_at);
        } else if bare(&had) != theirs {
            // (where all of this PC's was sent, another list on the site came after it; else the times say it)
            let here = std::fs::metadata(&file).and_then(|m| m.modified()).ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map_or(0.0, |d| d.as_secs_f64());
            let newer = all_sent || self.parties.changed_at.is_none() && v["parties"]["sent"].as_f64().is_some_and(|t| t > here);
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
