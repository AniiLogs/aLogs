//! What is new in the player's Home Index ticks itself: while they are in their Homeland, aLogs looks for the game's own notice "Home
//! Index Unlocked", reads which thing it is, and puts it on the checklist.

use crate::home_index;
use crate::journal::letters;
use crate::lists::List;
use crate::meter::{Frames, HOMELAND_SCENE, Meter, Out};
use alogs_capture::win;
use alogs_gamedata::gamewords::{GameText, xdf_of};
use alogs_gamedata::whole::Whole;
use alogs_gamelog::scene_of;
use alogs_pil::Image;
use alogs_pyval::Value;
use alogs_reader::journal::{Sheet, plain};
use alogs_reader::names::NameReader;
use alogs_reader::unlocks::{self as notice, Names, Near};
use alogs_reader::{bundles, game_art};
use std::collections::{BTreeMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, Sender, SyncSender, TryRecvError, TrySendError};

/// The game's number of the notice's title.
const TITLE: u32 = 1_238_886_427;
/// A look so often, and while something is there so often: a notice stays for about five seconds.
const EVERY_S: f64 = 0.8;
const AGAIN_S: f64 = 0.35;
/// What the reading needs is given up so long after the player left their Homeland; and read again so long after that failed.
const KEPT_S: f64 = 60.0;
const FAILED_S: f64 = 600.0;
/// A thing is the player's once so many pictures have said so.
const LOOKS: usize = 2;
/// What isn't clear is said in the log only so often in one stay.
const SAID: usize = 20;

#[derive(Default)]
pub struct State {
    reader: Option<Reader>,
    after: f64,
    next: f64,
    /// When the player was last in their Homeland.
    here: f64,
    /// In so many pictures each of these was read.
    seen: BTreeMap<i64, usize>,
    unclear: usize,
}

/// Reads on a thread of its own, one picture after the other.
struct Reader {
    lang: String,
    ready: bool,
    to: SyncSender<Image>,
    from: Receiver<Told>,
}

enum Told {
    Ready(usize),
    Failed(String),
    Read(Vec<Read>),
}

/// What one notice says: the thing, or how near the nearest came.
enum Read {
    Piece { id: i64, part: usize, name: String },
    Unclear { fits: f64, differs: f64, among: usize },
}

struct Piece {
    id: i64,
    part: usize,
    name: String,
    picture: String,
}

struct Tools {
    pieces: Vec<Piece>,
    names: Names,
    titles: Vec<Image>,
    letters: NameReader,
    player_log: PathBuf,
}

impl Tools {
    fn load(pm: &Path, lang: &str, fonts: &Path, player_log: &Path) -> Result<Tools, String> {
        let data = Whole::open(pm).map_err(|e| e.to_string())?;
        let text = GameText::from_xdf(&xdf_of(pm).ok_or("the game's words aren't there")?, lang)?;
        let index = home_index::index_of(&|name| data.table(name), &|id| text.get(id).map(str::to_string))?;
        let title = text.get(TITLE).map(plain).filter(|t| !t.is_empty()).ok_or("the notice's title isn't there")?;
        // (a whole set is no piece: the game doesn't announce it like this)
        let pieces: Vec<Piece> = index.parts.into_iter().enumerate().flat_map(|(part, tabs)| tabs.into_iter().flat_map(|t| t.groups).filter(|g| !g.sets).flat_map(|g| g.pieces).map(move |p| (part, p)))
            .map(|(part, p)| Piece { id: p.id, part, name: p.name, picture: p.picture }).collect();
        let letters = letters(fonts, player_log, pieces.iter().map(|p| p.name.as_str()))?;
        Ok(Tools { names: Names::of(pieces.iter().map(|p| p.name.as_str()), &letters), titles: notice::titles(&title, &letters), pieces, letters, player_log: player_log.into() })
    }

    fn read(&self, part: &Image) -> Vec<Read> {
        notice::notices(part, &self.titles).iter().map(|n| {
            let near = self.names.near(&n.name, &self.letters);
            let pictures: HashSet<String> = near.iter().map(|c| self.pieces[c.which].picture.clone()).filter(|p| !p.is_empty()).collect();
            let art = if pictures.is_empty() { Default::default() } else { game_art::named(Some(&self.player_log), &pictures).unwrap_or_default() };
            let all: Vec<(Near, f64)> = near.iter().filter_map(|c| Some((*c, notice::differs(part, n, art.get(&self.pieces[c.which].picture)?)?))).collect();
            // (with a picture missing, one that is much like it could stand for it)
            match self.names.settled(&n.name, &all, &self.letters).filter(|_| all.len() == near.len()) {
                Some(i) => Read::Piece { id: self.pieces[i].id, part: self.pieces[i].part, name: self.pieces[i].name.clone() },
                None => Read::Unclear { fits: near.first().map_or(0.0, |c| c.fits), differs: all.iter().map(|a| a.1).fold(f64::INFINITY, f64::min), among: near.len() },
            }
        }).collect()
    }
}

/// Until nobody asks any more.
fn read_on(load: impl FnOnce() -> Result<Tools, String>, parts: &Receiver<Image>, told: &Sender<Told>) {
    let tools = match load() {
        Ok(t) => t,
        Err(e) => {
            let _ = told.send(Told::Failed(e));
            return;
        }
    };
    if told.send(Told::Ready(tools.names.len())).is_err() {
        return;
    }
    while let Ok(part) = parts.recv() {
        if told.send(Told::Read(tools.read(&part))).is_err() {
            return;
        }
    }
}

impl Meter {
    /// Between everything else, in the player's Homeland: is the notice there?
    pub fn unlocks_look(&mut self, frames: &mut dyn Frames, out: &mut dyn Out, now: f64) {
        if self.args.replay {
            return;
        }
        let home = self.fight.is_none() && scene_of(self.space.as_deref()) == Some(HOMELAND_SCENE) && self.reads_lists();
        if home {
            self.unlocks.here = now;
        } else if self.unlocks.reader.is_some() && now - self.unlocks.here > KEPT_S {
            self.unlocks = State { after: self.unlocks.after, ..State::default() };
        }
        self.unlocks_told(out, now);
        if !home || now < self.unlocks.next {
            return;
        }
        self.unlocks.next = now + EVERY_S;
        let Some(hwnd) = self.hwnd.filter(|h| win::is_foreground(*h)) else { return };
        let lang = self.game_lang.code_or_english();
        if self.unlocks.reader.as_ref().is_none_or(|r| r.lang != lang) {
            self.unlocks_reader(now);
            return;
        }
        let Some(sheet) = Sheet::of(self.frame_size).first().copied().filter(|_| self.unlocks.reader.as_ref().is_some_and(|r| r.ready)) else { return };
        let Some(mut im) = frames.grab_parts(hwnd, &[notice::needs(self.frame_size, &sheet)]).filter(|im| im.size() == self.frame_size) else { return };
        if frames.screen_copy() {
            self.mask_own(frames, &mut im); // (our own notices can be in a picture of the screen)
        }
        let part = notice::part(&im, &sheet);
        if notice::could_be(&part) {
            // (while one is being read, this one isn't needed)
            let sent = self.unlocks.reader.as_ref().map(|r| r.to.try_send(part));
            if !matches!(sent, Some(Err(TrySendError::Disconnected(_)))) {
                self.unlocks.next = now + AGAIN_S;
            }
        } else {
            self.unlocks.seen.clear();
        }
    }

    /// What it needs is taken from the game's files, on the thread that reads.
    fn unlocks_reader(&mut self, now: f64) {
        self.unlocks.reader = None;
        if now < self.unlocks.after {
            return;
        }
        let (lang, log, fonts) = (self.game_lang.code_or_english().to_string(), self.args.player_log.clone(), self.env.data.join("gamefont"));
        let (to, parts) = std::sync::mpsc::sync_channel(1);
        let (told, from) = std::sync::mpsc::channel();
        let its = lang.clone();
        let run = move || {
            alogs_capture::input::background_thread();
            read_on(|| bundles::game(Some(&log)).ok_or_else(|| "not found".to_string()).and_then(|(pm, _)| Tools::load(&pm, &its, &fonts, &log)), &parts, &told);
        };
        if std::thread::Builder::new().name("unlocks".into()).spawn(run).is_ok() {
            self.unlocks.reader = Some(Reader { lang, ready: false, to, from });
        }
    }

    /// What was read since the last look.
    fn unlocks_told(&mut self, out: &mut dyn Out, now: f64) {
        loop {
            let Some(reader) = &mut self.unlocks.reader else { return };
            match reader.from.try_recv() {
                Ok(Told::Ready(n)) => {
                    reader.ready = true;
                    log::info!(target: "meter", "Home Index notices: {n} names known");
                }
                Ok(Told::Failed(e)) => {
                    log::info!(target: "meter", "Home Index notices: the game's data can't be read ({e})");
                    (self.unlocks.reader, self.unlocks.after) = (None, now + FAILED_S);
                }
                Ok(Told::Read(read)) => read.into_iter().for_each(|r| self.unlocks_one(out, r, now)),
                Err(TryRecvError::Empty) => return,
                Err(TryRecvError::Disconnected) => {
                    (self.unlocks.reader, self.unlocks.after) = (None, now + FAILED_S);
                }
            }
        }
    }

    fn unlocks_one(&mut self, out: &mut dyn Out, read: Read, now: f64) {
        match read {
            Read::Piece { id, part, name } => {
                let looks = self.unlocks.seen.entry(id).or_default();
                *looks += 1;
                if *looks != LOOKS {
                    return;
                }
                let new = self.lists_add(List::Home, home_index::NAMES[part], &format!("home:{id}"), now);
                log::info!(target: "meter", "Home Index notice: {id} ({}){}", home_index::NAMES[part], if new { "" } else { ", known already" });
                if new {
                    out.out("toast", Value::List(vec![Value::Str(name), Value::Str(alogs_i18n::t("overlay.list.new.detail")), Value::Str("#9be27a".into())]));
                }
            }
            Read::Unclear { fits, differs, among } if self.unlocks.unclear < SAID => {
                self.unlocks.unclear += 1;
                log::info!(target: "meter", "Home Index notice: not clear which thing it is ({among} names near, the best fits {fits:.2}, the nearest picture differs by {differs:.0})");
            }
            Read::Unclear { .. } => {}
        }
    }
}
