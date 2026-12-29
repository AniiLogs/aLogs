//! Whose game account is being played, and what happens when that changes. Several people can share a PC: the UID comes
//! only from this game session's log, and everything the meter holds for one account (its name, reads waiting for a
//! second look, a run still to be sent) is settled under that account before the next one's begins.

use crate::meter::{Meter, Out};
use crate::team::known_characters;
use alogs_protocol::accounts::Standing;
use alogs_pyval::Value;

/// How long an account plays without a sign-in before the notice over the game says so (aLogs gives a first account
/// its sign-in within a few seconds).
pub const NOTICE_AFTER_S: f64 = 10.0;

/// The account being played: since when, and what was said about it.
#[derive(Default)]
pub struct AccountState {
    since: f64,
    /// The accounts the "not signed in" notice went up for (once each while the meter runs).
    told: Vec<String>,
    /// The names asked about over the game (once each).
    asked: Vec<String>,
    /// A result screen's name for an account whose own isn't proven, unlike the one kept: (UID, name, when).
    pub(crate) guess: Option<(String, String, f64)>,
}

struct Quiet;
impl Out for Quiet {
    fn out(&mut self, _: &str, _: Value) {}
}

impl Meter {
    /// The player's UID, as this game session's log gave it: also brings back the name saved for it.
    pub fn set_uid(&mut self, uid: &str) {
        self.play_as(&mut Quiet, uid);
    }

    /// `set_uid`, what it ends shown on the overlay.
    pub fn play_as(&mut self, out: &mut dyn Out, uid: &str) {
        if uid.is_empty() || (self.uid.as_deref() == Some(uid) && self.character_name.is_some()) {
            return;
        }
        let changed = self.uid.as_deref() != Some(uid);
        if changed {
            if self.uid.is_some() {
                self.leave_account(out, "another game account logged in");
            }
            self.account.since = self.env.now();
        }
        self.uid = Some(uid.to_string());
        if let Some(s) = &self.submitter {
            s.set_player(Some(uid));
            s.take_account_changed();
        }
        self.character_name = known_characters(&self.env.data).get(uid).cloned().or(if changed { None } else { self.character_name.clone() });
        if let Some(n) = &self.character_name {
            log::info!(target: "meter", "character for uid {uid}: {n} (saved)");
            if let Some(s) = &self.submitter {
                s.link_character(uid, n, None);
            }
        }
    }

    /// The game was started again: who plays isn't known until its log says so.
    pub fn new_session(&mut self, out: &mut dyn Out) {
        if self.uid.is_some() {
            self.leave_account(out, "the game was started again");
        }
        if let Some(s) = &self.submitter {
            s.set_player(None);
        }
    }

    /// The account played until now is done: its run goes out under its own UID, and nothing read of it is left for the
    /// next account. (What is queued already, or being sent, names its account and goes with that one's sign-in.)
    fn leave_account(&mut self, out: &mut dyn Out, why: &str) {
        log::info!(target: "meter", "game account: {why}; what was read of the last one is settled");
        // a screen being read is the last account's
        if let Some(w) = &self.screen_bg {
            w.forget();
        }
        if let Some(w) = &self.ocr_bg {
            w.forget();
        }
        self.end_auto("another game account");
        self.egg_hold_end("another game account");
        self.end_fight(out, "scene changed (game log)");
        self.fight_end_off("another game account");
        self.sim_send(out, None);
        self.send_waiting_run();
        self.seat_note_check(f64::INFINITY);
        self.egg_update(None);
        self.egg = Default::default();
        self.egg_match_over();
        self.menu = Default::default();
        self.rs = Default::default();
        self.seat_note.pending = None;
        self.seat_note.instance = None;
        self.sim.prep = None;
        self.sim.details = None;
        self.sim.species_team = None;
        self.sim.last = None;
        self.sim.ids_tried = None;
        let (runs, results) = (self.ps.runs, self.ps.results);
        self.ps = Default::default();
        (self.ps.runs, self.ps.results) = (runs, results);
        self.party = None;
        self.party_picture = None;
        self.prep_boss = None;
        self.awaiting = None;
        self.after_fight = None;
        self.last_fight = None;
        self.send_waiting = None;
        self.send_waiting_copy = None;
        if let (Some(s), Some((uid, state, _))) = (&self.submitter, self.presence_sent.take())
            && state != "offline"
        {
            s.presence(&uid, "offline", false);
        }
        self.history_stop();
        self.uid = None;
        self.character_name = None;
    }

    /// `on`: the DPS meter and the leaderboards are both off, and the game is read for the player's own local record
    /// alone. Nothing it shows may reach the site then, as while the meter rests. Once one of them is on again, what was
    /// seen meanwhile counts as not sent.
    pub fn keep_to_itself(&mut self, on: bool) {
        let Some(s) = self.submitter.clone().filter(|s| s.set_silent(on)) else { return };
        if on {
            // (a run waiting to be sent, and one whose updates still go, wait on, as while the meter rests)
            self.rs.held = (self.rs.pending_run.take(), self.rs.followup.take());
            return;
        }
        let (run, updates) = std::mem::take(&mut self.rs.held);
        self.rs.pending_run = self.rs.pending_run.take().or(run);
        self.rs.followup = self.rs.followup.take().or(updates);
        self.menu.send_again();
        (self.sim.teams_sent, self.sim.ids_tried) = (None, None);
        self.rs.last_scores.clear();
        self.egg.last.clear();
        self.presence_sent = None;
        if let (Some(uid), Some(name)) = (&self.uid, &self.character_name) {
            s.link_character(uid, name, None); // (as when the account signed in)
        }
    }

    pub fn kept_to_itself(&self) -> bool {
        self.submitter.as_ref().is_some_and(|s| s.silent())
    }

    /// A name from a result screen, for an account whose own isn't proven: the first one is kept, and another takes its
    /// place only once a second run shows it too (one misread never does).
    pub fn guessed_name(&mut self, name: &str, now: f64) -> bool {
        if self.character_name.is_none() {
            return true;
        }
        let uid = self.uid.clone().unwrap_or_default();
        match &self.account.guess {
            Some((u, n, at)) if *u == uid && n == name => now - at > 60.0,
            _ => {
                self.account.guess = Some((uid, name.to_string(), now));
                false
            }
        }
    }

    /// Once a second: a sign-in that came (or was picked) while its account plays links the character at once, and an
    /// account nobody has signed in for is said once over the game, on a PC where someone else is signed in.
    pub fn account_tick(&mut self, out: &mut dyn Out, now: f64) {
        let Some(s) = self.submitter.clone() else { return };
        s.refresh();
        let changed = s.take_account_changed();
        let Some(uid) = self.uid.clone() else { return };
        if changed {
            // the menu's proof goes again with the new sign-in, and the site hears you're online
            self.menu.proven = None;
            self.presence_sent = None;
            if let Some(n) = &self.character_name {
                s.link_character(&uid, n, None);
            }
        }
        if let Some(name) = self.rename_asked().map(|r| r.name.clone())
            && !self.account.asked.contains(&name)
        {
            self.account.asked.push(name.clone());
            out.out("toast", Value::List(vec![Value::Str(alogs_i18n::t("overlay.notice.account.renamed.head")),
                Value::Str(alogs_i18n::t("overlay.notice.account.renamed.detail")), Value::Str("#e0b050".into())]));
        }
        let (standing, others) = s.standing(&uid);
        if standing != Standing::NotChosen || !others || now - self.account.since < NOTICE_AFTER_S || self.account.told.contains(&uid)
            || !self.args.cfg.get("leaderboard").get("submit").truthy()
        {
            return;
        }
        self.account.told.push(uid);
        log::info!(target: "meter", "game account: no sign-in chosen for the one being played: nothing is sent for it");
        out.out("toast", Value::List(vec![Value::Str(alogs_i18n::t("overlay.notice.account.not_signed_in.head")),
            Value::Str(alogs_i18n::t("overlay.notice.account.not_signed_in.detail")), Value::Str("#e0b050".into())]));
    }
}
