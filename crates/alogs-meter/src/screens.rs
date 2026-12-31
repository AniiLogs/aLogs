//! Which game screen is up, and handing it to its reader. Port of `screen_crops`, `screen_spotted`, `party_up`,
//! `read_screen`, `check_battle_data`, `screen_read_due` and the screen box tables in aLogs B16 `bossbar/live.py`.
//!
//! Live, the reads are made on an OCR helper of their own (`screen_bg`, ocr_worker.rs) and handled on a later look;
//! replays and tests read in place. New player names are read in place too (the Python's `names_first` only reads
//! them first on its helper, to shorten the wait).

use crate::edges::Edge::{self, Left, Middle, Right};
use crate::meter::{Frames, Meter, Out};
use alogs_gamelog::difflib::ratio;
use alogs_pil::{Image, Mode};
use alogs_reader::prep;
use indexmap::IndexMap;

type BoxF = (f64, f64, f64, f64);

pub const INK_MIN: u64 = 40;
pub const FULL_READ_S: f64 = 5.0;
pub const FULL_HOLD_S: f64 = 3.0;
pub const PARTY_KEEP_S: f64 = 30.0;
/// In a quiet Sanctum run (pacing.rs run_quiet) only these boxes are read back to back: the end screen's title, the
/// one screen of a run that has to be seen at once (the inputs are held from its first sight).
pub const RUN_FAST_BOXES: [&str; 1] = ["eh"];
/// ...and the place's other boxes this often, as anywhere the meter is idle (pacing.rs screen_read_due).
pub const RUN_BOXES_S: f64 = 1.0;

/// (name, preparation: true = text, false = bright, the edge it hangs at (edges.rs), box as shares of a 16:9 picture).
pub const SCREEN_BOXES: [(&str, bool, Edge, BoxF); 19] = [
    ("h", true, Left, (0.065, 0.035, 0.17, 0.08)),
    ("cs", true, Middle, (0.35, 0.075, 0.65, 0.155)),
    ("ph", true, Middle, (0.39, 0.005, 0.60, 0.045)),
    ("bs", true, Right, (0.785, 0.03, 0.97, 0.09)),
    ("lbl", true, Middle, (0.2, 0.425, 0.83, 0.47)),
    ("cc", true, Middle, (0.38, 0.07, 0.62, 0.125)),
    ("me", true, Right, (0.657, 0.068, 0.86, 0.104)),
    ("uid", true, Right, (0.657, 0.104, 0.745, 0.134)),
    ("eh", false, Left, (0.03, 0.08, 0.52, 0.17)),
    ("pl", false, Middle, (0.455, 0.118, 0.545, 0.195)),
    ("pe", false, Middle, (0.44, 0.222, 0.56, 0.278)),
    ("pc", false, Left, (0.055, 0.485, 0.16, 0.555)),
    ("pb", false, Left, (0.05, 0.555, 0.17, 0.595)),
    ("ep", true, Middle, (0.72, 0.555, 0.83, 0.605)),
    ("et", true, Middle, (0.36, 0.885, 0.64, 0.955)),
    ("es", true, Middle, (0.465, 0.73, 0.55, 0.80)),
    ("sv", false, Middle, (0.36, 0.198, 0.65, 0.233)),
    // Holo-Battle Sim's Training Details: its "Start Training" button (white on dark)
    ("td", true, Right, (0.80, 0.893, 0.93, 0.94)),
    // another player's card (Say hello, or a click on a player): its bottom line "Class n | UID: …" (menu.rs CARD_UID)
    ("card", true, Right, crate::menu::CARD_UID),
];
pub const QUICK_BOXES: [&str; 4] = ["h", "cs", "lbl", "cc"];

/// The boxes that can't show where the game log has you.
pub fn place_skip(place: Option<&str>) -> &'static [&'static str] {
    match place {
        Some("interlink") => &["ph", "cc", "pl", "pe", "pc", "pb", "eh", "ep", "es", "et", "sv", "td", "card"],
        Some("holo-sim") => &["ph", "cs", "lbl", "bs", "cc", "pc", "pb", "eh", "ep", "es", "et", "card"],
        Some("egg heist") => &["ph", "cs", "lbl", "bs", "cc", "sv", "pc", "pb", "td", "card"],
        Some("world") => &["cs", "lbl", "sv"],
        _ => &[],
    }
}

pub type Heads = IndexMap<String, String>;

fn letters(s: &str) -> String {
    s.to_lowercase().chars().filter(|c| c.is_ascii_lowercase()).collect()
}

/// Whether a screen's title starts with this word, by its letters.
pub fn title_is(head: &str, word: &str) -> bool {
    letters(head).starts_with(word)
}

/// Whether the title is the Party screen's: "Party", or "Team" (its title since the 1.2 update, Season 2) with
/// Environment info beside it, as other screens are called Team too.
pub fn party_title(h: &Heads) -> bool {
    let head = g(h, "h");
    title_is(&head, "party") || (title_is(&head, "team") && environment_info(h))
}

/// Environment info, top right on the Party screen (read in the "bs" box; OCR drops letters of it).
fn environment_info(h: &Heads) -> bool {
    regex::Regex::new(r"en[a-z]{0,3}ron").unwrap().is_match(&g(h, "bs"))
}

fn g<'a>(h: &'a Heads, k: &str) -> String {
    h.get(k).map_or(String::new(), |s| s.to_lowercase())
}

/// The line under Egg Heist's rank screen ("Tap anywhere to continue").
pub fn rank_line(h: &Heads) -> bool {
    let line = g(h, "et");
    line.contains("continue") && (line.contains("tap") || line.contains("press"))
}

/// The EXP card's level line ("Level 64"). The game's "Level %d" is "Lv.%d" in Chinese, Japanese and Korean: with the
/// game in another language than English (a `gamewords::Canon` active) "Lv.64" counts too.
pub fn exp_level_line(pl: &str) -> bool {
    pl.to_lowercase().contains("level") || (alogs_gamedata::gamewords::active().is_some() && short_level(pl))
}

/// "Lv.64" at the start of a line, perhaps behind a stray mark.
pub fn short_level(line: &str) -> bool {
    static LV: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| regex::Regex::new(r"^\W*lv\W{0,2}\d{1,3}\b").unwrap());
    LV.is_match(line.to_lowercase().trim())
}

pub fn rank_screen(h: &Heads) -> bool {
    let ep = regex::Regex::new(r"^\s*\d{1,6}\s*/\s*\d{1,6}\s*$").unwrap();
    let es = regex::Regex::new(r"^\s*[xX×]\s*\d{1,6}\s*$").unwrap();
    rank_line(h) || ep.is_match(h.get("ep").map_or("", String::as_str)) || es.is_match(h.get("es").map_or("", String::as_str))
}

/// Which screen `read_screen` would act on, or None (the cue for whole frames).
pub fn screen_spotted(h: &Heads) -> Option<&'static str> {
    let head = g(h, "h");
    let hl = letters(&head);
    let pb = regex::Regex::new(r"view|close").unwrap();
    let tests: [(&str, bool); 16] = [
        ("result", g(h, "lbl").contains("score") && g(h, "lbl").contains("time")),
        ("Holo-Battle Sim result", g(h, "sv").contains("battle time")),
        ("Training Details", crate::sim_details::training_details(h)),
        ("challenge", letters(&g(h, "cs")).contains("challengestat")),
        ("battle prep", g(h, "bs").contains("score")),
        ("Catch Countdown", g(h, "cc").contains("catch")),
        ("Egg Heist rank", head.contains("rank info")),
        ("profile", title_is(&head, "profile")),
        ("Egg Heist", g(h, "eh").contains("adventure") || rank_screen(h)),
        ("party", party_title(h)),
        ("Holo-Battle", hl.starts_with("holobattlei")),
        ("menu", !g(h, "me").is_empty() && !g(h, "uid").is_empty()),
        ("Battle Data", hl.contains("battle") && hl.contains("dat")),
        ("EXP card", exp_level_line(&g(h, "pl"))),
        ("catch card", pb.is_match(&g(h, "pb")) && g(h, "pc").contains('/')),
        // another player's card: read from the game window alone (aLogs' own button can sit over its UID line)
        ("player card", h.get("card").is_some_and(|c| crate::menu::uid_after_label(c).is_some())),
    ];
    tests.iter().find(|t| t.1).map(|t| t.0)
}

/// The screens' extra state the Python keeps on the Meter.
#[derive(Default)]
pub struct ScreensState {
    pub full_read_at: f64,
    /// When a quiet Sanctum run's read last looked at more than the end screen's title (RUN_BOXES_S).
    pub run_boxes_at: f64,
    pub full_until: f64,
    pub party_title_at: f64,
    pub party_kept_said: f64,
    pub screen_read_sig: Option<Vec<u8>>,
    /// The frame the read now being handled was made from holds only the boxes (the rest black), and the same for
    /// the read on its way on the helper. The Python marked the picture itself; the look that handles a read is a
    /// later one than the look that started it, so that look's own mark (Meter::parts_frame) says nothing about it.
    pub read_parts: bool,
    pub submitted_parts: bool,
    /// The same for where that frame came from: a copy of the screen (true) or the game window alone. Asked of the
    /// capture when the read is handled, it told what the capture does now, a look or two after the frame: every
    /// read of a screen copy handled just after the switch to the game window counted as a game-window read.
    pub read_copy: bool,
    pub submitted_copy: bool,
}

impl Meter {
    /// Where the game log has you: interlink, holo-sim, egg heist, world, or None.
    pub fn place(&mut self, now: f64) -> Option<&'static str> {
        if self.args.replay || self.space.is_none() {
            return None;
        }
        if self.bossrush_space {
            return Some("interlink");
        }
        if self.holosim_space {
            return Some("holo-sim");
        }
        if self.sanctum_in_run(now) {
            return Some("egg heist");
        }
        Some("world")
    }

    /// The boxes to read, prepared for OCR (a text box with almost no ink left out).
    pub fn screen_crops(&mut self, im: &Image, quick: bool) -> IndexMap<String, Image> {
        let (w, h) = (im.width as f64, im.height as f64);
        let u = w.min(h * 16.0 / 9.0);
        let now = self.env.now();
        let mut skip: &[&str] = &[];
        // The read that looks at every box, every FULL_READ_S. (A quiet Sanctum run's look that copied only the top
        // part has no boxes under it: that read waits for the look that has them, pacing.rs full_frame_due.)
        let full = !quick && now - self.ss.full_read_at >= FULL_READ_S && (self.frame_full || !self.pacing.run_top);
        // A quiet Sanctum run, no screen up: back to back only the end screen's title, the place's other boxes every
        // RUN_BOXES_S. A run's reads looked at up to nine boxes 5 to 8 times a second (a lag report, 7 Dec).
        let mut only: Option<&[&str]> = None;
        if full {
            (self.ss.full_read_at, self.ss.run_boxes_at) = (now, now);
        } else if !quick {
            skip = place_skip(self.place(now));
            if self.pacing.run_quiet && now >= self.ss.full_until {
                if now - self.ss.run_boxes_at < RUN_BOXES_S {
                    only = Some(&RUN_FAST_BOXES);
                } else {
                    self.ss.run_boxes_at = now;
                }
            }
        }
        let mut quick_boxes: Vec<&str> = QUICK_BOXES.to_vec();
        if self.holosim_space {
            quick_boxes.push("sv");
        }
        let mut out = IndexMap::new();
        for (name, text, edge, (x0, y0, x1, y1)) in SCREEN_BOXES {
            if (quick && !quick_boxes.contains(&name)) || skip.contains(&name) || only.is_some_and(|o| !o.contains(&name)) {
                continue;
            }
            let ux = edge.x(w, u);
            let mut b = (ux + u * x0, h * y0, ux + u * x1, h * y1);
            // the player card: only out in the world, and only its light UID strip (the scenery around it unread)
            if name == "card" {
                let band = if self.place(now) == Some("world") { crate::menu::card_band(im, u, ux, h) } else { None };
                let Some((top, bottom)) = band else { continue };
                if !crate::menu::card_line_whole(im, u, ux, h, (top, bottom)) {
                    continue; // its end cut off or covered: not read, so a cut UID is never sent
                }
                // its end: before the copy icon in controller mode (menu.rs card_uid_end)
                b = (b.0, h * top, ux + u * crate::menu::card_uid_end(im, u, ux, h, (top, bottom)), h * bottom);
            }
            // the player card's UID line is grey on light (the other text boxes are white on dark)
            let crop = if name == "card" {
                prep::prep_grey_below(im, b, u / 2000.0, 3.0, 24, 175)
            } else if text {
                prep::prep_text(im, b, u / 2000.0, 190, 3.0, 24)
            } else {
                prep::prep_bright(im, b, u / 2000.0, 2.0)
            };
            if text && crop.convert(Mode::L).histogram(None)[..128].iter().sum::<u64>() < INK_MIN {
                continue;
            }
            out.insert(name.to_string(), crop);
        }
        out
    }

    /// Whether this read is of the Party screen (its title, or Environment info just after a title read).
    pub fn party_up(&mut self, h: &Heads, now: f64) -> bool {
        let head = h.get("h").cloned().unwrap_or_default();
        if self.fight.is_some() {
            self.ss.party_title_at = 0.0;
            return false;
        }
        if rank_screen(h) {
            return false;
        }
        if party_title(h) {
            self.ss.party_title_at = now;
            return true;
        }
        if regex::Regex::new(r"operation|heist").unwrap().is_match(&g(h, "ph")) {
            self.ss.party_title_at = now;
            return true;
        }
        if now - self.ss.party_title_at > PARTY_KEEP_S {
            return false;
        }
        let l = letters(&head);
        if !l.is_empty() && ratio(&l, "party") < 0.6 && ratio(&l, "team") < 0.6 {
            return false;
        }
        if !environment_info(h) {
            return false;
        }
        self.ss.party_title_at = now;
        if now - self.ss.party_kept_said > 15.0 {
            self.ss.party_kept_said = now;
            log::info!(target: "meter", "Party screen: still up by Environment info (title read {})", alogs_pyval::str_repr(&head));
        }
        true
    }

    /// The game's screens with text, read about once a second (back to back while a fight's bar is hidden).
    pub fn check_battle_data(&mut self, frames: &mut dyn Frames, out: &mut dyn Out, im: &Image, now: f64) {
        self.list_watch(frames, im, now);
        self.types_watch(frames, im, now);
        // (the automatic Battle Data session reads at once too, as in the Python: its second, agreeing read of Battle
        // Data came 1.5 s after the first, with the inputs held meanwhile)
        let quick = self.auto_active() || (self.fight.is_some() && now - self.bar_seen > 0.5);
        // live, the read is made on a helper of its own and handled on a later look, with the frame it was made from
        if let Some((text, (frame, at))) = self.screen_bg.as_ref().and_then(|w| w.take()) {
            self.ss.read_parts = self.ss.submitted_parts;
            self.ss.read_copy = self.ss.submitted_copy;
            // (in a Sanctum run the look that handles a read may have copied only the top part: what goes by a whole
            // frame, a test picture, goes by the read's own frame, which read_parts tells apart)
            let look_full = self.frame_full;
            self.frame_full |= self.pacing.run_top;
            self.read_screen(frames, out, &frame, at, &text);
            self.frame_full = look_full;
        }
        if self.screen_bg.as_ref().is_some_and(|w| w.busy()) || !(self.frame_full || self.pacing.run_top) || !self.screen_read_due(now, quick) {
            return;
        }
        // A Sanctum run's look (pacing.rs full_frame_due) whose frame is not the whole window, and a read is due on
        // it. A quiet run's read is made from what the look copied, the top part; but with a screen up (one was
        // spotted just now, in the read handled above), or in a run that isn't quiet, the read is of the whole
        // window, which is copied for it here and now: no read waits for the next look.
        let part = !self.frame_full || self.parts_frame;
        let whole;
        let im = if (self.pacing.run_top || self.pacing.run_quiet) && part && (!self.pacing.run_quiet || now < self.ss.full_until) {
            let Some(w) = self.grab_whole(frames) else { return };
            whole = w;
            &whole
        } else {
            im
        };
        // (the read's frame holds only part of the window: a screen spotted in it is read again from the whole one)
        let part = !self.frame_full || self.parts_frame;
        let sig = self.top_sig.clone().unwrap_or_else(|| crate::team::top_sig_direct(im, im.height as f64 * crate::meter::TOP_PART));
        self.rs.last_results = now;
        self.diag.load.reads += 1;
        self.ss.screen_read_sig = Some(sig);
        let crops = self.screen_crops(im, quick);
        // (this look's frame: the capture's source now is the one it came from)
        let copy = frames.screen_copy();
        if crops.is_empty() {
            self.ss.read_parts = part;
            self.ss.read_copy = copy;
            self.read_screen(frames, out, im, now, &IndexMap::new()); // nothing on screen to read
            return;
        }
        if let Some(w) = &self.screen_bg {
            self.ss.submitted_parts = part;
            self.ss.submitted_copy = copy;
            w.submit(crops, (im.clone(), now));
            return;
        }
        let heads = self.ocr.read(&crops, &IndexMap::new(), &IndexMap::new());
        self.ss.read_parts = part;
        self.ss.read_copy = copy;
        self.read_screen(frames, out, im, now, &heads);
    }

    /// Hand the screen that's up to its reader.
    pub fn read_screen(&mut self, frames: &mut dyn Frames, out: &mut dyn Out, im: &Image, now: f64, heads: &Heads) {
        let heads = &self.rank_only_after_match(heads, now);
        self.egg_rank_watch(frames, out, im, heads, now);
        self.egg_gone(frames, out, now);
        self.screens_gone(now);
        if now - self.egg.sent_at < 45.0 {
            self.keep_sample(im, "egg_after", Some(3.0), Some(15));
        }
        let party = self.party_up(heads, now);
        let spotted = screen_spotted(heads).or(if party { Some("party") } else { None });
        // (seen by its picture, in every language; only where no other screen is)
        let parties = spotted.is_none() && self.battle_parties_up(im);
        let page = spotted.is_none() && !parties && self.aniimo_page_up(im);
        let looks = spotted.is_none() && !parties && !page && self.types_page_up(im);
        let spotted = spotted.or(parties.then_some("Battle Parties")).or(page.then_some("Aniimo page")).or(looks.then_some("Aniilog"));
        if looks {
            self.types_seen(now);
        }
        if parties {
            self.list_seen(now);
        } else if page && self.hwnd.is_none_or(|w| frames.is_foreground(w)) {
            self.page.up_until = now + FULL_HOLD_S; // (nobody opens the list while the game isn't in front)
        }
        self.teams_known(now);
        self.battle_parties_send(parties || page, now);
        self.aniimo_page_send(parties || page, now);
        self.game_only_gone(self.ss.read_copy, spotted, now);
        if let Some(sp) = spotted.filter(|_| !self.args.replay) {
            self.ss.full_until = now + FULL_HOLD_S;
            let fg = self.hwnd.is_some_and(|w| frames.is_foreground(w));
            self.egg_screen_hold(spotted, heads, now, fg);
            if sp == "Holo-Battle Sim result" {
                self.sim_spot_control(now, fg); // before window capture is waited for or the frame is read again whole
            }
            if self.game_only(frames, sp, now) {
                self.rs.last_results = 0.0;
                return;
            }
            // a frame of only the boxes is read again whole at once; whole frames go on until FULL_HOLD_S after. (The
            // frame this read was made from, not this look's: tested by the look's own mark, a screen first seen in a
            // boxes-only frame had its first read, and its proof, made from that mostly black frame.)
            if self.ss.read_parts {
                if now - self.pacing.parts_said > 60.0 {
                    self.pacing.parts_said = now;
                    log::info!(target: "meter", "screen read: {sp} spotted, whole frames while it's up");
                }
                self.rs.last_results = 0.0;
                return;
            }
        }
        let (w, h) = (im.width as f64, im.height as f64);
        let u = w.min(h * 16.0 / 9.0);
        // each reader gets the edge its screen hangs at (edges.rs); the ones with parts at another edge too find that
        // edge themselves
        let (left, ux, right) = (Left.x(w, u), Middle.x(w, u), Right.x(w, u));
        if parties {
            self.test_frame(im, "battle_parties", now);
            self.battle_parties(im, now, u, left, h);
            return;
        }
        if looks {
            self.types_look(im, now);
            return;
        }
        if page {
            self.test_frame(im, "aniimo_page", now);
            self.aniimo_page(im, now);
            return;
        }
        self.menu_name(im, u, right, h, heads);
        self.profile_notes(heads, im, now, u, ux, h);
        if let Some(card) = heads.get("card").filter(|c| crate::menu::uid_after_label(c).is_some()) {
            let card = card.clone();
            self.test_frame(im, "player_card", now);
            self.player_card(im, now, u, right, h, &card);
        }
        let cc = g(heads, "cc");
        if cc.contains("catch") {
            if now - self.catch_seen > 30.0 {
                log::info!(target: "meter", "Catch Countdown on screen: {}", alogs_pyval::str_repr(heads.get("cc").map_or("", String::as_str)));
            }
            self.catch_seen = now;
        }
        let lbl = g(heads, "lbl");
        let is_result = lbl.contains("score") && lbl.contains("time");
        let head = heads.get("h").cloned().unwrap_or_default();
        let hl = letters(&head);
        let is_bd = hl.contains("battle") && hl.contains("dat") && !hl.contains("holo") && !hl.contains("buff");
        if self.auto_active() && !is_result && !is_bd && now - self.auto.hold_started > 4.0 {
            self.end_auto("screen changed");
        }
        if is_result {
            let fg = self.hwnd.is_some_and(|w| frames.is_foreground(w));
            if now - self.rs.result_seen >= 30.0 && !self.args.no_auto_click && !self.args.replay && fg {
                self.start_auto(now); // a new result screen: before anything slow
            }
            self.fight_end_handover(); // a hold from the fight's fade: the result screen's own carries on
            // the first click once the screen is wholly read (result_ready), else RESULT_PAUSE in; retries every second
            let ready = self.auto.clicks == 0 && self.rs.result_ready >= self.auto.hold_started;
            if self.auto_active() && (now - self.auto.last_click > 1.0 || ready) {
                if self.auto.clicks < 6 {
                    self.open_battle_data(out, im, u, ux, h, fg);
                } else {
                    self.end_auto("Battle Data did not open after 6 clicks");
                }
            }
            self.test_frame(im, "result", now);
            let names = Self::result_names(im, u, ux, h);
            let banner = heads.get("cs").cloned().unwrap_or_default();
            self.result_screen(frames, out, im, now, u, ux, h, &banner, Some(names));
            return;
        }
        if g(heads, "sv").contains("battle time") {
            self.test_frame(im, "sim_result", now);
            self.sim_result(frames, out, im, now, u, ux, h);
            return;
        }
        if crate::sim_details::training_details(heads) && self.fight.is_none() {
            self.test_frame(im, "sim_details", now);
            self.sim_training_details(im, now, u, h);
            return;
        }
        // (other screens have a "Challenge" in that place too: "Challenge Complete", whose numbers are no week's best)
        if letters(&g(heads, "cs")).contains("challengestat") {
            self.test_frame(im, "challenge", now);
            self.challenge_stats(frames, out, im, now, u, ux, h);
            return;
        }
        if g(heads, "bs").contains("score") {
            let pill = heads.get("bs").cloned().unwrap_or_default();
            self.test_frame(im, "prep", now);
            self.prep_screen(frames, out, im, now, u, ux, h, &pill);
            return;
        }
        if head.to_lowercase().contains("rank info") {
            self.test_frame(im, "egg_rank", now);
            self.egg_rank_info(frames, out, im, now, u, h);
            return;
        }
        if title_is(&head, "profile") {
            self.test_frame(im, "profile", now);
            self.profile_screen(im, now, u, left, h);
            return;
        }
        if party {
            self.test_frame(im, "party", now);
            self.party_layout(heads.get("ph").map_or("", String::as_str));
            if self.ps.egg_party {
                self.egg_party_seen(now);
            }
            self.party_circle(im, now, u, ux, h);
            // (the Python reads new names first on its helper, names_first: that only shortens the wait, the reads are the same)
            if now - self.ps.party_seen >= 2.0 {
                self.party_screen(im, now, u, ux, h);
            }
            return;
        }
        if hl.starts_with("holobattlei") {
            self.interlink_screen(im, now, u, ux, h);
            return;
        }
        if self.egg_screens(frames, out, im, now, u, ux, h, heads) {
            return;
        }
        if heads.get("me").is_some_and(|v| !v.is_empty()) && heads.get("uid").is_some_and(|v| !v.is_empty()) {
            self.test_frame(im, "menu", now);
        }
        if !is_bd {
            return;
        }
        self.test_frame(im, "battle_data", now);
        // Battle Data is open: the inputs stay held BATTLE_DATA_PAUSE more seconds while it's read again and again. The
        // Python's step, left out of the port: the hold then ran to the session's own limit (up to a minute) whenever
        // Battle Data never read complete or the run wasn't sent.
        if self.auto.auto_until != 0.0 && !self.auto.bd_hold {
            self.auto.bd_hold = true;
            self.auto.auto_until = self.auto.auto_until.min(now + crate::leaderboards::BATTLE_DATA_PAUSE);
            log::info!(target: "meter", "Battle Data is open: holding {} s while it is read", crate::leaderboards::BATTLE_DATA_PAUSE);
        }
        // (the cards, their layout and their name tabs are measured in there, only on a look that is read)
        self.battle_data(frames, out, im, now, u, ux, h, &head);
    }
}
