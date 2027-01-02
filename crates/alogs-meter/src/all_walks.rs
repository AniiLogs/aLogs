//! Everything aLogs can go through by itself in the game, with one button: the Battle Parties, the Aniilogs, the Journey Journal and
//! the lists for the checklist, one after the other. Each is asked for as its own button does it and goes its own way; here is only
//! which one comes next and what became of each.

use crate::lists::List;
use crate::meter::{HOMELAND_SCENE, Meter, Out};
use alogs_capture::win;
use alogs_gamelog::scene_of;
use alogs_pyval::Value;
use serde_json::{Value as J, json};

/// The app's request (`request`, `uid`), and how it stands: `state`, `n` of `of`, which one is on (`now`), which were left out and why.
const REQUEST_FILE: &str = "all_walks.json";
const STATE_FILE: &str = "all_walks_state.json";
/// A request is taken up within so long, or it is from before the meter started.
const COME_S: f64 = 180.0;
/// Between two of them the pages that are still open are closed, one after the other: Esc, each so long after the one before. (What is
/// open all the same the next one closes itself, as it does when it is gone through alone. That takes it several seconds.)
const CLOSES_S: f64 = 0.45;
/// Nothing was heard of one that isn't asked for any more.
const SILENT_S: f64 = 15.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum One {
    Parties,
    Aniilogs,
    Journal,
    List(List),
}

impl One {
    /// As the app's page calls it.
    fn name(self) -> &'static str {
        match self {
            One::Parties => "parties",
            One::Aniilogs => "aniilog",
            One::Journal => "journal",
            One::List(l) => l.name(),
        }
    }

    /// The file its own button asks with.
    fn file(self) -> &'static str {
        match self {
            One::Parties => "party_walk.json",
            One::Aniilogs => "aniilog_walk.json",
            One::Journal => "journal_walk.json",
            One::List(_) => "list_walk.json",
        }
    }

    /// So many pages are open when it is done; and do they lie over the game's menu? The others lie over the world.
    fn leaves(self) -> (usize, bool) {
        match self {
            One::Parties | One::List(List::Home | List::Badges) => (1, false),
            One::Aniilogs | One::Journal => (2, false),
            One::List(List::Wardrobe) => (1, true),
            One::List(List::Profile) => (2, true),
            One::List(List::Case) => (3, true),
        }
    }

    /// Does it begin in the game's menu? The others have a key of their own, which the game hears in the world.
    fn from_menu(self) -> bool {
        matches!(self, One::List(List::Profile | List::Case | List::Wardrobe))
    }

    fn said(self) -> String {
        alogs_i18n::t(&match self {
            One::Parties => "mine.parties".to_string(),
            One::Aniilogs => "mine.tab.aniilog".into(),
            One::Journal => "mine.tab.journal".into(),
            One::List(l) => format!("mine.list.{}", l.name()),
        })
    }
}

/// Which ones, in which order. The game opens its Home Index only in the player's Homeland: first where they are there, else last, so
/// that everything else is done before they are asked to go there.
fn order(parties: bool, aniilogs: bool, journal: bool, lists: bool, at_home: bool) -> Vec<One> {
    let home = || lists.then_some(One::List(List::Home));
    let rest = [(parties, One::Parties), (aniilogs, One::Aniilogs), (journal, One::Journal), (lists, One::List(List::Badges)), (lists, One::List(List::Profile)),
        (lists, One::List(List::Case)), (lists, One::List(List::Wardrobe))];
    home().filter(|_| at_home).into_iter().chain(rest.into_iter().filter(|o| o.0).map(|o| o.1)).chain(home().filter(|_| !at_home)).collect()
}

/// So often Esc leads from the end of one to where the next one begins. (In the world it opens the game's menu, and there it closes it.)
fn escapes(done: One, next: One) -> usize {
    let (pages, menu) = done.leaves();
    pages + usize::from(menu != next.from_menu())
}

/// Does this end of one of them end all of it? The player took the mouse back, or the game is gone, or nobody let go of the mouse.
/// Anything else leaves only that one out.
fn ends_all(one: One, why: &str) -> bool {
    matches!(why, "moved" | "away" | "fight" | "cancelled" | "no_game") || why == "not_there" && one != One::List(List::Home)
}

#[derive(Default)]
pub struct State {
    asked: f64,
    run: Option<Running>,
}

struct Running {
    all: Vec<One>,
    at: usize,
    left: Vec<(One, &'static str)>,
    /// How the one that was on has ended; and since when that one is on.
    ended: Option<&'static str>,
    since: f64,
    /// So often Esc is still to be pressed, and when it was pressed last.
    closing: Option<(usize, f64)>,
}

impl State {
    pub fn asked(&self) -> bool {
        self.run.is_some()
    }

    /// The next one can begin.
    pub fn due(&self) -> bool {
        self.run.as_ref().is_some_and(|r| r.ended.is_some())
    }

    /// The pages of the one before are still being closed: the next one gets ready, and waits for that.
    pub fn closing(&self) -> bool {
        self.run.as_ref().is_some_and(|r| r.closing.is_some())
    }
}

impl Meter {
    /// Each of them says when it ends, and how.
    pub fn one_ended(&mut self, why: &'static str) {
        if let Some(r) = &mut self.all.run {
            r.ended = Some(why);
        }
    }

    /// What its notice is headed: with its number, when all are gone through.
    pub fn one_of(&self, head: String) -> String {
        self.all.run.as_ref().map_or(head.clone(), |r| format!("{}/{}  {head}", r.at + 1, r.all.len()))
    }

    /// Once a second, and as soon as one has ended.
    pub fn all_tick(&mut self, out: &mut dyn Out, now: f64) {
        if self.args.replay {
            return;
        }
        let path = self.env.data.join(REQUEST_FILE);
        let asked = std::fs::read_to_string(&path).ok().and_then(|t| serde_json::from_str::<J>(&t).ok());
        let Some((request, uid)) = asked.as_ref().and_then(|a| Some((a["request"].as_f64()?, a["uid"].as_str()?))) else {
            if self.all.run.is_some() {
                self.all_end(out, "cancelled", now);
            }
            return;
        };
        if request != self.all.asked {
            self.all.asked = request;
            if !(-5.0..COME_S).contains(&(now - request)) {
                let _ = std::fs::remove_file(&path);
                return;
            }
            let on = |key: &str| !matches!(self.args.cfg.get(key), Value::Bool(false));
            let at_home = scene_of(self.space.as_deref()) == Some(HOMELAND_SCENE);
            let all = order(on("team_import"), on("aniilog_ticks"), on("journal_ticks"), on("list_ticks"), at_home);
            let why = if self.hwnd.is_none() { Some("no_game") } else if self.uid.as_deref() != Some(uid) || all.is_empty() { Some("off") } else { None };
            log::info!(target: "meter", "Everything: asked for, {} to go through{}", all.len(), if why.is_some() { ", not begun" } else { "" });
            self.all.run = Some(Running { all, at: 0, left: vec![], ended: None, since: now, closing: None });
            match why {
                Some(why) => self.all_end(out, why, now),
                None => self.all_ask(out, now),
            }
            return;
        }
        let Some(run) = &mut self.all.run else { return };
        let one = run.all[run.at];
        let silent = now - run.since > SILENT_S && !self.env.data.join(one.file()).exists();
        let Some(why) = run.ended.take().or(silent.then_some("stuck")) else { return };
        if why != "done" {
            run.left.push((one, why));
        }
        if ends_all(one, why) {
            self.all_end(out, why, now);
            return;
        }
        run.at += 1;
        if let Some(next) = run.all.get(run.at) {
            run.closing = (why == "done").then(|| (escapes(one, *next), 0.0));
            self.all_ask(out, now);
        } else {
            self.all_end(out, "done", now);
        }
    }

    /// On every look: what the one before left open is closed.
    pub fn all_close(&mut self, now: f64) {
        let front = self.hwnd.is_some_and(win::is_foreground);
        let Some(run) = &mut self.all.run else { return };
        let Some((n, at)) = run.closing else { return };
        if !front {
            run.closing = None;
        } else if now - at >= CLOSES_S {
            run.closing = n.checked_sub(1).map(|left| (left, now));
            if n > 0 {
                win::press_key(win::VK_ESCAPE);
            }
        }
    }

    /// The one whose turn it is gets its request, and takes it up at once.
    fn all_ask(&mut self, out: &mut dyn Out, now: f64) {
        let Some(run) = &mut self.all.run else { return };
        let one = run.all[run.at];
        (run.ended, run.since) = (None, now);
        let request = json!({ "request": now, "uid": self.uid, "update": true, "list": if let One::List(l) = one { Some(l.name()) } else { None } });
        if let Err(e) = alogs_protocol::settings::write_whole(&self.env.data.join(one.file()), &request.to_string()) {
            log::info!(target: "meter", "Everything: {} can't be asked for ({e})", one.name());
            self.one_ended("stuck");
            return;
        }
        self.all_say("running", None, now);
        match one {
            One::Parties => self.tour_tick(out, now),
            One::Aniilogs => self.types_tick(out, now),
            One::Journal => self.journal_tick(out, now),
            One::List(_) => self.lists_tick(out, now),
        }
    }

    /// How it stands, for the app's page.
    fn all_say(&mut self, state: &str, why: Option<&str>, now: f64) {
        let Some(run) = &self.all.run else { return };
        let left: Vec<[&str; 2]> = run.left.iter().map(|(o, why)| [o.name(), why]).collect();
        let said = json!({ "uid": self.uid, "state": state, "why": why, "n": run.at + 1, "of": run.all.len(), "now": run.all.get(run.at).map(|o| o.name()), "left": left, "at": now as i64 });
        if let Err(e) = alogs_protocol::settings::write_whole(&self.env.data.join(STATE_FILE), &said.to_string()) {
            log::info!(target: "meter", "Everything: how it stands wasn't written ({e})");
        }
    }

    pub fn all_end(&mut self, out: &mut dyn Out, why: &'static str, now: f64) {
        let done = why == "done";
        self.all_say(if done { "done" } else { "stopped" }, (!done).then_some(why), now);
        let _ = std::fs::remove_file(self.env.data.join(REQUEST_FILE));
        let Some(run) = self.all.run.take() else { return };
        // (the one that is still on ends with it)
        if let Some(one) = run.all.get(run.at) {
            let _ = std::fs::remove_file(self.env.data.join(one.file()));
        }
        let left: Vec<String> = run.left.iter().map(|(o, why)| format!("{} ({why})", o.name())).collect();
        log::info!(target: "meter", "Everything: {why} after {} of {}{}", if done { run.all.len() } else { run.at }, run.all.len(), if left.is_empty() { String::new() } else { format!(", without {}", left.join(", ")) });
        // (a stop was said by the one it stopped)
        if done {
            let names: Vec<String> = run.left.iter().map(|l| l.0.said()).collect();
            let detail = if names.is_empty() { alogs_i18n::t("overlay.all.done.detail") } else { alogs_i18n::tf("mine.all.left", &[("names", &names.join(", "))]) };
            out.out("toast", Value::List(vec![Value::Str(alogs_i18n::t("mine.all.done")), Value::Str(detail), Value::Str(if names.is_empty() { "#9be27a" } else { "#f0c674" }.into())]));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_home_index_comes_first_in_the_homeland_and_else_last() {
        let names = |all: Vec<One>| all.into_iter().map(One::name).collect::<Vec<_>>().join(" ");
        assert_eq!(names(order(true, true, true, true, true)), "home parties aniilog journal badges profile case wardrobe");
        assert_eq!(names(order(true, true, true, true, false)), "parties aniilog journal badges profile case wardrobe home");
        // (what is switched off is left out)
        assert_eq!(names(order(false, true, false, false, true)), "aniilog");
        assert_eq!(names(order(true, false, true, true, false)), "parties journal badges profile case wardrobe home");
        assert!(order(false, false, false, false, true).is_empty());
    }

    /// As it was in the game: from the Journal two pages back into the world, where the key for the badges is heard, and from there by
    /// one page and the menu to the profile, whose pages lie over the menu.
    #[test]
    fn what_is_open_is_closed_up_to_where_the_next_one_begins() {
        let all = order(true, true, true, true, true);
        let escapes: Vec<usize> = all.windows(2).map(|w| escapes(w[0], w[1])).collect();
        assert_eq!(escapes, [1, 1, 2, 2, 2, 2, 3]);
        // (the Home Index last: out of Appearance, and the menu is closed too)
        assert_eq!(super::escapes(One::List(List::Wardrobe), One::List(List::Home)), 2);
    }

    #[test]
    fn only_the_player_ends_all_of_it() {
        for why in ["moved", "away", "fight", "cancelled", "no_game"] {
            assert!(ends_all(One::Journal, why) && ends_all(One::List(List::Home), why), "{why}");
        }
        for why in ["lost", "stuck", "time", "data", "window", "off"] {
            assert!(!ends_all(One::Parties, why), "{why}");
        }
        // nobody let go of the mouse; but the Home Index only waits for the player to come home
        assert!(ends_all(One::List(List::Badges), "not_there") && !ends_all(One::List(List::Home), "not_there"));
    }
}
