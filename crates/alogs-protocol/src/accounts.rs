//! Whose sign-in goes with which game account (accounts.json, next to settings.json).
//!
//! Several people can share one PC, and one person can have several game accounts. So a sign-in with Discord (a desktop
//! token) belongs to the game accounts (UIDs) it was chosen for, never to the PC: whatever is sent for a UID goes with
//! that UID's sign-in or not at all. Nobody else's sign-in ever stands in for a missing one.
//!
//! The app writes the file; the meter only reads it. It holds the sign-ins as settings.json did before (0.1.44 and
//! earlier kept one there): readable by this Windows user only, and left out of every report and log.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

pub const FILE: &str = "accounts.json";

pub fn file(data: &Path) -> PathBuf {
    data.join(FILE)
}

/// One Discord sign-in kept on this PC.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SignIn {
    pub token: String,
    /// The Discord name, for the app's list (empty until the site has said it).
    #[serde(default)]
    pub name: String,
}

/// What was chosen for one game account.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Character {
    /// Its sign-in; None with `off`: the player chose that nothing is sent for it.
    #[serde(default)]
    pub sign_in: Option<String>,
    #[serde(default)]
    pub off: bool,
}

/// How a game account stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Standing {
    SignedIn,
    /// The player chose to use it without a sign-in.
    Off,
    /// Nobody has said yet (or it was signed out): nothing is sent for it.
    NotChosen,
}

impl Standing {
    pub fn id(self) -> &'static str {
        match self {
            Standing::SignedIn => "signed_in",
            Standing::Off => "off",
            Standing::NotChosen => "not_chosen",
        }
    }
}

fn yes() -> bool {
    true
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Accounts {
    #[serde(default)]
    pub sign_ins: BTreeMap<String, SignIn>,
    /// UID -> what was chosen for it.
    #[serde(default)]
    pub characters: BTreeMap<String, Character>,
    /// A sign-in made before any game account was known on this PC: the first one played gets it (`played`).
    #[serde(default)]
    pub spare: Option<String>,
    /// The game account played last: only what the app's pages show while the game is closed, never who is sent for.
    #[serde(default)]
    pub last: Option<String>,
    /// Auto switch: the app's pages follow the game account that logs in. Off: they stay with `picked`. Records don't
    /// follow either: each goes with its own game account's sign-in.
    #[serde(default = "yes")]
    pub auto: bool,
    /// The sign-in picked by hand for the app's pages. With auto switch on, only until a game account logs in.
    #[serde(default)]
    pub picked: Option<String>,
}

impl Default for Accounts {
    fn default() -> Self {
        Accounts { sign_ins: BTreeMap::new(), characters: BTreeMap::new(), spare: None, last: None, auto: true, picked: None }
    }
}

fn is_token(t: &str) -> bool {
    t.starts_with("alb_")
}

impl Accounts {
    /// The file as it is; None when there is none, or it can't be read.
    pub fn read(data: &Path) -> Option<Accounts> {
        serde_json::from_str(&std::fs::read_to_string(file(data)).ok()?).ok()
    }

    pub fn load(data: &Path) -> Accounts {
        Accounts::read(data).unwrap_or_default()
    }

    pub fn save(&self, data: &Path) -> std::io::Result<()> {
        crate::settings::write_whole(&file(data), &serde_json::to_string_pretty(self).map_err(std::io::Error::other)?)
    }

    /// The first start after 0.1.44: the PC's one sign-in, and the game accounts aLogs has seen here. With one, the
    /// sign-in is that one's. With several, nobody can say from here whose it is (it was used for all of them), so it
    /// is kept in the list and the player picks it for each. With none, it waits for the first one played.
    pub fn from_one_sign_in(token: &str, known_uids: &[String]) -> Accounts {
        let mut a = Accounts::default();
        let token = token.trim();
        if !is_token(token) {
            return a;
        }
        let id = a.add(token, "");
        match known_uids {
            [] => a.spare = Some(id),
            [one] => {
                a.characters.insert(one.clone(), Character { sign_in: Some(id), off: false });
                a.last = Some(one.clone());
            }
            _ => {}
        }
        a
    }

    fn add(&mut self, token: &str, name: &str) -> String {
        if let Some((id, s)) = self.sign_ins.iter_mut().find(|(_, s)| s.token == token) {
            if !name.is_empty() {
                s.name = name.to_string();
            }
            return id.clone();
        }
        let id = (1..).map(|n: u64| n.to_string()).find(|id| !self.sign_ins.contains_key(id)).unwrap();
        self.sign_ins.insert(id.clone(), SignIn { token: token.to_string(), name: name.to_string() });
        id
    }

    /// A new sign-in, made for `uid` (the game account being played), or with none known: kept for the first one played
    /// on a PC that has none yet, else only in the list.
    pub fn signed_in(&mut self, token: &str, name: &str, uid: Option<&str>) -> Option<String> {
        if !is_token(token) {
            return None;
        }
        let id = self.add(token, name);
        match uid {
            Some(u) => self.choose(u, &id),
            None => self.spare = Some(id.clone()),
        }
        self.tidy();
        Some(id)
    }

    /// The player picked a sign-in already on this PC for a game account.
    pub fn choose(&mut self, uid: &str, id: &str) {
        if self.sign_ins.contains_key(id) && !uid.is_empty() {
            self.characters.insert(uid.to_string(), Character { sign_in: Some(id.to_string()), off: false });
            if self.spare.as_deref() == Some(id) {
                self.spare = None;
            }
        }
    }

    /// The player chose that nothing is sent for this game account.
    pub fn turn_off(&mut self, uid: &str) {
        self.characters.insert(uid.to_string(), Character { sign_in: None, off: true });
    }

    /// Signs one Discord account out of this PC: its game accounts then have none.
    pub fn sign_out(&mut self, id: &str) {
        self.sign_ins.remove(id);
        self.tidy();
    }

    /// Forgets a game account on this PC. Its sign-in goes too when no other game account uses it (its token, to be
    /// ended on the site).
    pub fn forget(&mut self, uid: &str) -> Option<String> {
        let id = self.characters.remove(uid)?.sign_in;
        if self.last.as_deref() == Some(uid) {
            self.last = None;
        }
        let id = id.filter(|id| self.spare.as_ref() != Some(id) && !self.characters.values().any(|c| c.sign_in.as_ref() == Some(id)))?;
        let token = self.sign_ins.remove(&id).map(|s| s.token);
        self.tidy();
        token
    }

    /// Nothing names a sign-in that is gone.
    fn tidy(&mut self) {
        let ids = &self.sign_ins;
        self.characters.retain(|_, c| c.off || c.sign_in.as_ref().is_some_and(|id| ids.contains_key(id)));
        if self.spare.as_ref().is_some_and(|id| !ids.contains_key(id)) {
            self.spare = None;
        }
        if self.picked.as_ref().is_some_and(|id| !ids.contains_key(id)) {
            self.picked = None;
        }
    }

    /// The switcher: the app's pages show this sign-in. No game account's own choice changes.
    pub fn switch_to(&mut self, id: &str) {
        if self.sign_ins.contains_key(id) {
            self.picked = Some(id.to_string());
        }
    }

    /// Auto switch on or off. Off keeps the pages with the sign-in shown now.
    pub fn set_auto(&mut self, on: bool, playing: Option<&str>) {
        self.auto = on;
        self.picked = if on { None } else { self.shown(playing).map(|(id, _)| id.to_string()) };
    }

    /// A game account logged in (once for each time): a sign-in picked by hand gives way to its own. With auto switch
    /// off the pages stay where they are. True when something changed.
    pub fn logged_in(&mut self, uid: &str) -> bool {
        let before = self.picked.clone();
        if self.auto {
            self.picked = None;
        } else if self.picked.is_none() {
            self.picked = self.shown(Some(uid)).map(|(id, _)| id.to_string());
        }
        self.picked != before
    }

    /// The game says this account is being played. `known_uids`: the game accounts aLogs has seen on this PC. A sign-in
    /// made before any was known becomes its, but only on a PC that has seen no other: otherwise it could be anyone's.
    /// True when something changed (to be saved).
    pub fn played(&mut self, uid: &str, known_uids: &[String]) -> bool {
        let before = self.clone();
        self.last = Some(uid.to_string());
        let others = known_uids.iter().any(|k| k != uid) || self.characters.keys().any(|k| k != uid);
        if !others
            && !self.characters.contains_key(uid)
            && let Some(id) = self.spare.take()
        {
            self.choose(uid, &id);
        }
        *self != before
    }

    pub fn standing(&self, uid: &str) -> Standing {
        match self.characters.get(uid) {
            Some(c) if c.off => Standing::Off,
            Some(c) if c.sign_in.as_ref().is_some_and(|id| self.sign_ins.contains_key(id)) => Standing::SignedIn,
            _ => Standing::NotChosen,
        }
    }

    /// The sign-in chosen for this game account. Never another's.
    pub fn sign_in_of(&self, uid: &str) -> Option<(&str, &SignIn)> {
        let id = self.characters.get(uid).filter(|c| !c.off)?.sign_in.as_ref()?;
        self.sign_ins.get_key_value(id).map(|(k, s)| (k.as_str(), s)).filter(|(_, s)| is_token(&s.token))
    }

    /// Whose account the app's pages show: the one picked by hand, else the one being played, else (the game closed) the one played last, else a
    /// sign-in that waits for its first game account.
    pub fn shown(&self, playing: Option<&str>) -> Option<(&str, &SignIn)> {
        if let Some(picked) = self.picked.as_ref().and_then(|id| self.sign_ins.get_key_value(id)) {
            return Some((picked.0.as_str(), picked.1));
        }
        if let Some(uid) = playing.or(self.last.as_deref()) {
            return self.sign_in_of(uid);
        }
        let id = self.spare.as_ref()?;
        self.sign_ins.get_key_value(id).map(|(k, s)| (k.as_str(), s))
    }

    /// For a record queued before aLogs wrote down whose it was, and that doesn't say: the only game account's, on a PC
    /// with only one.
    pub fn only_character(&self) -> Option<&str> {
        let mut uids = self.characters.keys();
        match (uids.next(), uids.next()) {
            (Some(one), None) => Some(one),
            _ => None,
        }
    }
}

/// The game accounts aLogs has seen on this PC (characters.json: the names read for them).
pub fn known_uids(data: &Path) -> Vec<String> {
    std::fs::read_to_string(data.join("characters.json"))
        .ok()
        .and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok())
        .and_then(|v| v.as_object().map(|o| o.keys().cloned().collect()))
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn uids(l: &[&str]) -> Vec<String> {
        l.iter().map(|s| s.to_string()).collect()
    }

    /// An install from before with one game account keeps its sign-in and needs no setup.
    #[test]
    fn one_known_account_keeps_the_sign_in() {
        let a = Accounts::from_one_sign_in("alb_a", &uids(&["111111"]));
        assert_eq!(a.sign_in_of("111111").unwrap().1.token, "alb_a");
        assert_eq!(a.shown(None).unwrap().1.token, "alb_a");
        assert_eq!(a.standing("222222"), Standing::NotChosen);
        assert!(a.sign_in_of("222222").is_none());
    }

    /// With several, the sign-in is kept but used for none of them until the player says whose it is.
    #[test]
    fn several_known_accounts_are_asked_about() {
        let mut a = Accounts::from_one_sign_in("alb_a", &uids(&["111111", "222222"]));
        assert_eq!(a.sign_ins.len(), 1);
        for u in ["111111", "222222"] {
            assert_eq!(a.standing(u), Standing::NotChosen);
            a.played(u, &uids(&["111111", "222222"]));
            assert!(a.sign_in_of(u).is_none() && a.shown(Some(u)).is_none());
        }
        a.choose("111111", "1");
        assert_eq!(a.sign_in_of("111111").unwrap().1.token, "alb_a");
        assert!(a.sign_in_of("222222").is_none());
    }

    /// None known: the sign-in waits for the first one played, and only on a PC that has seen no other.
    #[test]
    fn a_sign_in_before_the_first_game() {
        let mut a = Accounts::from_one_sign_in("alb_a", &[]);
        assert!(a.characters.is_empty() && a.shown(None).is_some());
        assert!(a.shown(Some("111111")).is_none(), "not anyone's before it is given to them");
        assert!(a.played("111111", &uids(&["111111"])));
        assert_eq!(a.sign_in_of("111111").unwrap().1.token, "alb_a");
        assert!(!a.played("111111", &uids(&["111111"])), "nothing new: nothing to save");
        assert!(a.played("222222", &uids(&["111111", "222222"])));
        assert!(a.sign_in_of("222222").is_none());
        // signed in with the game closed on a PC two people play on: in the list, nobody's yet
        let mut b = Accounts::default();
        b.signed_in("alb_b", "Sam", None);
        b.played("222222", &uids(&["111111", "222222"]));
        assert!(b.sign_in_of("222222").is_none());
        assert_eq!(b.sign_ins.len(), 1);
    }

    /// One Discord account with several game accounts, next to someone else's.
    #[test]
    fn one_sign_in_for_several_accounts() {
        let mut a = Accounts::default();
        let mine = a.signed_in("alb_a", "Ann", Some("111111")).unwrap();
        a.choose("222222", &mine);
        let theirs = a.signed_in("alb_b", "Ben", Some("333333")).unwrap();
        assert_ne!(mine, theirs);
        for (u, t) in [("111111", "alb_a"), ("222222", "alb_a"), ("333333", "alb_b")] {
            assert_eq!(a.sign_in_of(u).unwrap().1.token, t);
        }
        // forgetting one keeps the sign-in the other still uses; the last one takes it along
        assert_eq!(a.forget("222222"), None);
        assert_eq!(a.forget("111111").as_deref(), Some("alb_a"));
        assert_eq!(a.sign_ins.len(), 1);
        // signing out ends it for all of its game accounts and nobody else's
        a.choose("444444", &theirs);
        a.sign_out(&theirs);
        assert_eq!((a.standing("333333"), a.standing("444444")), (Standing::NotChosen, Standing::NotChosen));
    }

    #[test]
    fn off_is_remembered_and_signing_in_ends_it() {
        let mut a = Accounts::default();
        a.signed_in("alb_a", "Ann", Some("111111"));
        a.turn_off("222222");
        a.played("222222", &uids(&["111111", "222222"]));
        assert_eq!(a.standing("222222"), Standing::Off);
        assert!(a.shown(Some("222222")).is_none());
        a.signed_in("alb_b", "Ben", Some("222222"));
        assert_eq!(a.sign_in_of("222222").unwrap().1.token, "alb_b");
        assert_eq!(a.sign_in_of("111111").unwrap().1.token, "alb_a");
    }

    /// The switcher changes what the pages show, never whose sign-in a game account's records go with.
    #[test]
    fn switching_by_hand_and_by_itself() {
        let mut a = Accounts::default();
        let ann = a.signed_in("alb_a", "Ann", Some("111111")).unwrap();
        let ben = a.signed_in("alb_b", "Ben", Some("222222")).unwrap();
        let shown = |a: &Accounts, uid| a.shown(uid).map(|(id, _)| id.to_string());
        let own = |a: &Accounts| {
            assert_eq!(a.sign_in_of("111111").unwrap().1.token, "alb_a");
            assert_eq!(a.sign_in_of("222222").unwrap().1.token, "alb_b");
            assert!(a.sign_in_of("333333").is_none());
        };
        assert!(a.auto);
        a.switch_to(&ben);
        assert_eq!(shown(&a, Some("111111")), Some(ben.clone()));
        own(&a);
        assert!(a.logged_in("111111"), "auto: the next log-in ends the pick");
        assert_eq!(shown(&a, Some("111111")), Some(ann.clone()));
        a.set_auto(false, Some("111111"));
        a.logged_in("222222");
        assert_eq!(shown(&a, Some("222222")), Some(ann.clone()), "off: the pages stay");
        assert_eq!(shown(&a, Some("333333")), Some(ann.clone()));
        own(&a);
        a.sign_out(&ann);
        assert_eq!(a.picked, None);
        a.set_auto(true, Some("222222"));
        assert_eq!(shown(&a, Some("222222")), Some(ben));
        assert_eq!(shown(&a, Some("333333")), None);
        // a file from before the switcher: on
        assert!(serde_json::from_str::<Accounts>("{}").unwrap().auto);
    }

    #[test]
    fn not_a_token_is_no_sign_in() {
        assert_eq!(Accounts::from_one_sign_in("", &[]), Accounts::default());
        assert!(Accounts::default().signed_in("nope", "", Some("1")).is_none());
    }

    #[test]
    fn saved_and_read_back() {
        let d = std::env::temp_dir().join(format!("alogs-accounts-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        assert!(Accounts::read(&d).is_none());
        let mut a = Accounts::default();
        a.signed_in("alb_a", "Ann", Some("111111"));
        a.turn_off("222222");
        a.save(&d).unwrap();
        assert_eq!(Accounts::read(&d), Some(a));
        std::fs::write(d.join("characters.json"), r#"{"111111": {"name": "x", "verified": true}, "222222": "y"}"#).unwrap();
        assert_eq!(known_uids(&d).len(), 2);
        let _ = std::fs::remove_dir_all(&d);
    }
}
