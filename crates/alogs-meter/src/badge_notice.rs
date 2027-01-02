//! A new badge ticks itself: wherever the player is, aLogs looks for the game's own notice "Badge Obtained", knows the badge and its
//! level by the picture on it, and puts both on the checklist.

use crate::badges;
use crate::lists::List;
use crate::meter::{Frames, Meter, Out};
use alogs_capture::win;
use alogs_pil::Image;
use alogs_pyval::Value;
use alogs_reader::badge_notice::{self as notice, Pictures, Seen};
use alogs_reader::bundles;
use alogs_reader::journal::Sheet;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, Sender, SyncSender, TryRecvError, TrySendError};

/// The notice stays for eight seconds: a look so often, and while something like it is there so often.
const EVERY_S: f64 = 2.0;
const AGAIN_S: f64 = 0.35;
/// Nothing is read for it in the first seconds after the player came into the world: the PC has enough to do then.
const SETTLED_S: f64 = 20.0;
const FAILED_S: f64 = 600.0;
/// A badge is the player's once so many pictures, one after the other, have said so.
const LOOKS: usize = 2;
/// What isn't clear is said in the log only so often.
const SAID: usize = 20;

#[derive(Default)]
pub struct State {
    reader: Option<Reader>,
    after: f64,
    next: f64,
    /// Since when the player is in the world.
    here: Option<f64>,
    /// The badge that was seen last, and in so many pictures one after the other.
    seen: Option<(i64, usize)>,
    unclear: usize,
}

/// Compares on a thread of its own, one picture after the other.
struct Reader {
    lang: String,
    ready: bool,
    to: SyncSender<Image>,
    from: Receiver<Told>,
}

enum Told {
    Ready(usize),
    Failed(String),
    Nothing,
    Unclear(f64),
    Badge(Noticed),
}

/// One level of a badge, as its notice can say: its name, its path and the ticks it stands for.
#[derive(Clone, Debug, PartialEq)]
pub struct Noticed {
    pub id: i64,
    /// Bronze, silver, gold, all colours.
    pub metal: usize,
    pub name: String,
    pub path: usize,
    pub ticks: Vec<String>,
}

/// Until nobody asks any more.
fn read_on(load: impl FnOnce() -> Result<(Vec<Noticed>, Pictures), String>, parts: &Receiver<Image>, told: &Sender<Told>) {
    let (all, pictures) = match load() {
        Ok(l) => l,
        Err(e) => {
            let _ = told.send(Told::Failed(e));
            return;
        }
    };
    if told.send(Told::Ready(pictures.len())).is_err() {
        return;
    }
    while let Ok(part) = parts.recv() {
        let says = match pictures.seen(&part) {
            None => Told::Nothing,
            Some(Seen::Unclear(by)) => Told::Unclear(by),
            Some(Seen::Badge(id)) => all.iter().find(|n| n.id == id).cloned().map_or(Told::Nothing, Told::Badge),
        };
        if told.send(says).is_err() {
            return;
        }
    }
}

fn load(player_log: &Path, lang: &str) -> Result<(Vec<Noticed>, Pictures), String> {
    let (pm, _) = bundles::game(Some(player_log)).ok_or("not found")?;
    badges::noticed(&pm, lang, player_log)
}

impl Meter {
    /// Between everything else, wherever the player is: is the notice there?
    pub fn badge_look(&mut self, frames: &mut dyn Frames, out: &mut dyn Out, now: f64) {
        if self.args.replay {
            return;
        }
        self.badge_told(out, now);
        if self.space.is_none() || self.fight.is_some() || !self.reads_lists() {
            self.badge_notice.here = None;
            return;
        }
        let here = *self.badge_notice.here.get_or_insert(now);
        if now < self.badge_notice.next || self.badge_notice.reader.is_none() && now - here < SETTLED_S {
            return;
        }
        self.badge_notice.next = now + EVERY_S;
        let Some(hwnd) = self.hwnd.filter(|h| win::is_foreground(*h)) else { return };
        let lang = self.game_lang.code_or_english();
        if self.badge_notice.reader.as_ref().is_none_or(|r| r.lang != lang) {
            self.badge_reader(now);
            return;
        }
        let Some(sheet) = Sheet::of(self.frame_size).first().copied().filter(|_| self.badge_notice.reader.as_ref().is_some_and(|r| r.ready)) else { return };
        let Some(im) = frames.grab_parts(hwnd, &[notice::needs(self.frame_size, &sheet)]).filter(|im| im.size() == self.frame_size) else { return };
        if let Some(r) = &self.badge_notice.reader
            && let Err(TrySendError::Disconnected(_)) = r.to.try_send(notice::part(&im, &sheet))
        {
            (self.badge_notice.reader, self.badge_notice.after) = (None, now + FAILED_S);
        }
    }

    /// The badges' names and pictures are taken from the game's files, on the thread that compares them.
    fn badge_reader(&mut self, now: f64) {
        self.badge_notice.reader = None;
        if now < self.badge_notice.after {
            return;
        }
        let (lang, log): (String, PathBuf) = (self.game_lang.code_or_english().into(), self.args.player_log.clone());
        let (to, parts) = std::sync::mpsc::sync_channel(1);
        let (told, from) = std::sync::mpsc::channel();
        let its = lang.clone();
        let run = move || {
            alogs_capture::input::background_thread();
            read_on(|| load(&log, &its), &parts, &told);
        };
        if std::thread::Builder::new().name("badge-notice".into()).spawn(run).is_ok() {
            self.badge_notice.reader = Some(Reader { lang, ready: false, to, from });
        }
    }

    /// What was seen since the last look.
    fn badge_told(&mut self, out: &mut dyn Out, now: f64) {
        loop {
            let state = &mut self.badge_notice;
            let Some(reader) = &mut state.reader else { return };
            match reader.from.try_recv() {
                Ok(Told::Ready(n)) => {
                    reader.ready = true;
                    log::info!(target: "meter", "Badge notices: {n} pictures known");
                }
                Ok(Told::Failed(e)) => {
                    log::info!(target: "meter", "Badge notices: the game's data can't be read ({e})");
                    (state.reader, state.after) = (None, now + FAILED_S);
                }
                Ok(Told::Nothing) => state.seen = None,
                Ok(Told::Unclear(by)) => {
                    (state.seen, state.next) = (None, now + AGAIN_S);
                    state.unclear += 1;
                    if state.unclear <= SAID {
                        log::info!(target: "meter", "Badge notice: not clear whether it is one, or which (the nearest picture differs by {by:.0})");
                    }
                }
                Ok(Told::Badge(b)) => {
                    let looks = state.seen.filter(|s| s.0 == b.id).map_or(1, |s| s.1 + 1);
                    (state.seen, state.next) = (Some((b.id, looks)), now + AGAIN_S);
                    if looks == LOOKS {
                        self.badge_is_new(out, &b, now);
                    }
                }
                Err(TryRecvError::Empty) => return,
                Err(TryRecvError::Disconnected) => (state.reader, state.after) = (None, now + FAILED_S),
            }
        }
    }

    fn badge_is_new(&mut self, out: &mut dyn Out, b: &Noticed, now: f64) {
        let part = badges::NAMES[b.path];
        let new = b.ticks.iter().filter(|t| self.lists_add(List::Badges, part, t, now)).count();
        log::info!(target: "meter", "Badge notice: {} ({part}), {new} new of {} ticks", b.id, b.ticks.len());
        if new > 0 {
            out.out("toast", Value::List(vec![Value::Str(b.name.clone()), Value::Str(alogs_i18n::t("overlay.list.new.detail")), Value::Str("#9be27a".into())]));
        }
    }
}
