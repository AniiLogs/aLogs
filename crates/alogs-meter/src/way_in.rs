//! The way to where a walk through the game's pages begins: into the world, where the game hears its shortcuts, or to its menu. It goes
//! by what stands on the screen: as soon as the world is back, its key is pressed, and where the game didn't hear it the world still
//! stands there. What isn't known is left to the walk, which has a way of its own out of it.

use crate::aniimo_page::page_of;
use alogs_capture::win;
use alogs_pil::Image;
use alogs_reader::aniilog_pages::{self as pages, Kind};
use std::collections::VecDeque;

/// What a picture of the game shows, as far as the way goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sight {
    /// One of the pages the walk goes through.
    Page,
    /// The world, with the game's own signs over it.
    World,
    /// The game's menu (Esc).
    Menu,
    /// Nothing but black: a page is loading.
    Dark,
    /// Another page, or one that is just coming or going.
    Other,
}

/// What this one shows, and whether that is one of the walk's own pages.
pub fn sight(im: &Image, page: bool) -> Sight {
    let Some(p) = page_of(im).filter(|_| !page) else { return if page { Sight::Page } else { Sight::Other } };
    if pages::world(im, &p) {
        Sight::World
    } else if pages::kind(im, &p) == Some(Kind::Menu) {
        Sight::Menu
    } else if light(im) < DARK {
        Sight::Dark
    } else {
        Sight::Other
    }
}

/// Where a walk begins.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum To {
    /// On a page with a key of its own. (`true`: it finds its way from the game's menu too.)
    Key(u16, bool),
    Menu,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Do {
    Wait,
    Key(u16),
    Escape,
    /// The walk goes on from here.
    Begin,
}

impl Do {
    /// What is to be pressed.
    pub fn key(self) -> Option<u16> {
        match self {
            Do::Key(key) => Some(key),
            Do::Escape => Some(win::VK_ESCAPE),
            Do::Wait | Do::Begin => None,
        }
    }
}

/// What was told by one picture counts once a second one says the same.
const LOOKS: usize = 2;
/// The pages that are still open are closed one after the other, so long apart. What comes after the last one is waited for this long.
const CLOSES_S: f64 = 0.45;
const SHOWS_S: f64 = 1.3;
/// Where still nothing is known then, a page didn't hear the one before: so many more. But once it went black the page is gone, and what
/// is under it only takes longer to come up (the menu's buttons come about a second after that): another Esc would close just that. The
/// same after one in the world, once that is out of sight.
const MORE: usize = 2;
const HEARD_S: f64 = 4.0;
/// So soon after an Esc the menu in sight can be the one that Esc is just closing. (From the world it takes longer to come up.)
const LEAVES_S: f64 = 0.5;
/// A key is pressed again when nothing came of it for so long and in so many pictures: a game that stands still shows none. Each time
/// it gets longer.
const AGAIN_S: f64 = 0.8;
const AGAIN_LOOKS: usize = 12;
const TRIES: usize = 3;
/// Something that isn't known is up: at the beginning it isn't waited for, after a key a page may be on its way.
const UNKNOWN_S: f64 = 0.4;
const COMES_S: f64 = 3.0;
const FADES_S: f64 = 1.0;
/// Then the walk has to find its way alone. (Longer for a page that loads.)
const LIMIT_S: f64 = 12.0;
const LOADS_S: f64 = 30.0;
/// The log gets this much of it.
const TOLD_MAX: usize = 400;

pub struct WayIn {
    to: To,
    /// So many pages of the walk before are open still. None: no walk went before.
    pages: Option<usize>,
    began: f64,
    /// What is in sight, since when, and in how many pictures.
    sight: Option<(Sight, f64, usize)>,
    /// When a key was pressed last, whether it was the walk's own, and how often each was.
    pressed: Option<(f64, bool)>,
    keys: usize,
    escapes: usize,
    more: usize,
    /// The last Esc was heard, as what came then says: when that was seen last.
    heard: Option<f64>,
    /// The menu was closed: what comes then is the world, also where its sign can't be made out.
    under_menu: bool,
    /// What came into sight and when, for the log.
    pub told: String,
}

impl WayIn {
    pub fn new(to: To, pages: Option<usize>, now: f64) -> WayIn {
        WayIn { to, pages, began: now, sight: None, pressed: None, keys: 0, escapes: 0, more: 0, heard: None, under_menu: false, told: String::new() }
    }

    pub fn look(&mut self, sight: Sight, now: f64) -> Do {
        // (right after another walk, and before its own key, no page is one of this walk's, however much it looks like it)
        let own = self.pressed.is_some_and(|p| p.1);
        let sight = if sight == Sight::Page && self.pages.is_some() && !own { Sight::Other } else { sight };
        let (since, looks) = match self.sight {
            Some((was, since, n)) if was == sight => (since, n + 1),
            _ => (now, 1),
        };
        self.sight = Some((sight, since, looks));
        if looks == 1 && self.told.len() < TOLD_MAX {
            self.told += &format!(" {:.2} {sight:?}", now - self.began);
        }
        if sight == Sight::Dark {
            self.heard = Some(now);
        }
        let after = self.pressed.map_or(f64::INFINITY, |p| now - p.0);
        if now - self.began > if sight == Sight::Dark { LOADS_S } else { LIMIT_S } {
            return Do::Begin;
        }
        let open = self.pages.unwrap_or(0);
        if looks < LOOKS && !(open > 0 && self.pressed.is_none()) {
            return Do::Wait;
        }
        // (the world and the menu say by themselves that the pages over them are closed)
        let again = |n: usize| n == 0 || looks >= AGAIN_LOOKS && after >= AGAIN_S * n as f64;
        match (sight, self.to) {
            (Sight::Menu, _) if after < LEAVES_S => Do::Wait,
            (Sight::Menu, To::Menu | To::Key(_, true)) => Do::Begin,
            (Sight::World, To::Key(key, _)) => {
                self.pages = self.pages.map(|_| 0);
                if self.keys >= TRIES { Do::Begin } else if again(self.keys) { self.key(key, now) } else { Do::Wait }
            }
            (Sight::World, To::Menu) | (Sight::Menu, To::Key(..)) => {
                self.pages = self.pages.map(|_| 0);
                self.under_menu = sight == Sight::Menu;
                if self.escapes >= TRIES {
                    Do::Begin
                } else if again(self.escapes) {
                    self.escapes += 1;
                    let act = self.escape(now);
                    self.heard = (sight == Sight::World).then_some(now);
                    act
                } else {
                    Do::Wait
                }
            }
            (Sight::Dark, _) => Do::Wait,
            (Sight::Other, _) if open > 0 => {
                if after < CLOSES_S {
                    return Do::Wait;
                }
                self.pages = Some(open - 1);
                self.escape(now)
            }
            (Sight::Page, _) => Do::Begin,
            (Sight::Other, _) => {
                let waits = match self.pressed {
                    Some((_, true)) => after < COMES_S || now - since < FADES_S,
                    Some(_) => after < SHOWS_S || self.heard.is_some_and(|h| now - h < HEARD_S),
                    None => now - since < UNKNOWN_S,
                };
                if waits {
                    Do::Wait
                } else if own {
                    Do::Begin
                } else if let To::Key(key, _) = self.to
                    && self.under_menu
                    && self.keys < TRIES
                {
                    self.key(key, now)
                } else if self.pages.is_some() && self.more < MORE {
                    self.more += 1;
                    self.escape(now)
                } else {
                    Do::Begin
                }
            }
        }
    }

    fn key(&mut self, key: u16, now: f64) -> Do {
        (self.keys, self.pressed) = (self.keys + 1, Some((now, true)));
        (self.sight, self.heard) = (None, None);
        Do::Key(key)
    }

    fn escape(&mut self, now: f64) -> Do {
        self.pressed = Some((now, false));
        (self.sight, self.heard) = (None, None);
        Do::Escape
    }
}

/// How light a picture is, by points all over it.
pub fn light(im: &Image) -> f64 {
    let (n, m) = (48, 27);
    let bands = im.mode.bands();
    let sum: u64 = (0..n * m).map(|i| {
        let (x, y) = ((2 * (i % n) + 1) * im.width / (2 * n), (2 * (i / n) + 1) * im.height / (2 * m));
        let at = (y * im.width + x) * bands;
        im.data.get(at..at + 3).map_or(0, |p| p.iter().map(|&v| u64::from(v)).sum())
    }).sum();
    sum as f64 / (3 * n * m) as f64
}

/// So light at most is a picture that is black but for aLogs' own notices.
pub const DARK: f64 = 7.0;

/// A page that comes up from black is seen before it hears a click: the black lies over it until it is gone.
#[derive(Default)]
pub struct Veil {
    dark: Option<f64>,
    /// The first light picture after it, and what was seen lately.
    since: Option<f64>,
    seen: VecDeque<(f64, f64)>,
}

/// It is gone once the picture was as light as now, but for such a share, so long ago already; and in any case after so long.
const STEADY_S: f64 = 0.1;
const AS_LIGHT: f64 = 0.012;
const LIFTS_S: f64 = 1.5;
/// The game takes half a second to lift it. What moves on the page itself changes the light after that, but by no more than such a
/// share: where it still changes more, the game has stood still meanwhile, and the black is on its way out.
const LASTS_S: f64 = 0.5;
const MOVES: f64 = 0.06;

impl Veil {
    /// Does it still lie over what this picture shows?
    pub fn lies(&mut self, light: f64, now: f64) -> bool {
        if light < DARK {
            (self.dark, self.since) = (Some(now), None);
            self.seen.clear();
            return false; // (there is nothing under it that could be clicked)
        }
        let Some(dark) = self.dark else { return false };
        let since = *self.since.get_or_insert(now);
        self.seen.push_back((now, light));
        while self.seen.get(1).is_some_and(|s| now - s.0 >= STEADY_S) {
            self.seen.pop_front();
        }
        let share = if now - since >= LASTS_S { MOVES } else { AS_LIGHT };
        let steady = self.seen.front().is_some_and(|(at, then)| now - at >= STEADY_S && (light - then).abs() <= light * share);
        if steady || now - dark > LIFTS_S {
            self.dark = None;
            self.seen.clear();
        }
        self.dark.is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alogs_pil::Mode;

    const KEY: u16 = 0x50;

    struct Dice(u64);

    impl Dice {
        fn below(&mut self, n: u64) -> u64 {
            self.0 = self.0.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
            (self.0 >> 33) % n
        }
        fn between(&mut self, a: f64, b: f64) -> f64 {
            a + (b - a) * self.below(1000) as f64 / 1000.0
        }
    }

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    enum At {
        World,
        Menu,
        /// A page of the walk before, so many under it, and then the menu or the world.
        Before(usize, bool),
        Page,
    }

    /// A game that hears no key while something is on its way. Its world may have no sign that can be made out, and a page of the walk
    /// before may look like one of this one's. After a whole page comes black, and then what is under it: the menu hears a key already
    /// while it comes up, and is in sight for a moment still after the one that closes it.
    struct Game {
        at: At,
        to: Option<(At, f64)>,
        up: f64,
        slow: f64,
        deaf: u64,
        sign: bool,
        alike: bool,
        keys: usize,
        opened_menu: usize,
    }

    impl Game {
        fn sight(&mut self, now: f64) -> Sight {
            if let Some((to, _)) = self.to.take_if(|t| now >= t.1) {
                self.at = to;
            }
            match (self.to, self.at) {
                (Some((At::Page, when)), _) if when - now > 0.3 * self.slow => Sight::Dark,
                (Some((At::World | At::Menu, when)), At::Before(..)) if when - now < 0.25 * self.slow => Sight::Dark,
                (Some((_, when)), At::Menu) if when - now > 0.15 * self.slow => Sight::Menu,
                (Some(_), _) => Sight::Other,
                (_, At::Menu) if now < self.up => Sight::Other,
                (_, At::World) => if self.sign { Sight::World } else { Sight::Other },
                (_, At::Menu) => Sight::Menu,
                (_, At::Before(..)) => if self.alike { Sight::Page } else { Sight::Other },
                (_, At::Page) => Sight::Page,
            }
        }

        fn press(&mut self, d: Do, now: f64, dice: &mut Dice) {
            if d == Do::Escape {
                assert!(self.at != At::Page && !matches!(self.to, Some((At::Page, _))), "Esc on the walk's own page");
            } else {
                self.keys += 1;
                assert_eq!(d, Do::Key(KEY));
                assert!(!matches!(self.to, Some((At::Page, _))), "the key again although it was heard");
            }
            if self.to.is_some() || dice.below(100) < self.deaf {
                return;
            }
            let to = match (d, self.at) {
                (Do::Escape, At::World) => { self.opened_menu += 1; At::Menu }
                (Do::Escape, At::Menu) => At::World,
                (Do::Escape, At::Before(0, menu)) => if menu { At::Menu } else { At::World },
                (Do::Escape, At::Before(n, menu)) => At::Before(n - 1, menu),
                (Do::Key(_), At::World) => At::Page,
                _ => return,
            };
            let takes = match (self.at, to) {
                (_, At::Page) => dice.between(0.9, 2.2),
                (At::Before(0, _), _) => dice.between(0.3, 0.6),
                _ => dice.between(0.15, 0.4),
            };
            self.to = Some((to, now + takes * self.slow));
            self.up = now + (takes + dice.between(0.3, 1.1)) * self.slow;
        }
    }

    fn goes(seed: u64, to: To, game: &mut Game, pages: Option<usize>) -> f64 {
        goes_by(seed, to, game, pages).0
    }

    fn goes_by(seed: u64, to: To, game: &mut Game, pages: Option<usize>) -> (f64, WayIn) {
        let mut dice = Dice(seed + 77);
        let (mut way, mut now) = (WayIn::new(to, pages, 0.0), 0.0);
        loop {
            now += dice.between(0.01, 0.03) * game.slow;
            assert!(now < 60.0, "it never begins: {:?}", game.at);
            match way.look(game.sight(now), now) {
                Do::Wait => {}
                Do::Begin => return (now, way),
                d => game.press(d, now, &mut dice),
            }
        }
    }

    fn game(at: At, slow: f64) -> Game {
        Game { at, to: None, up: 0.0, slow, deaf: 0, sign: true, alike: false, keys: 0, opened_menu: 0 }
    }

    /// From one walk to the next: what is open is closed, and the next page opens with the first key; the menu only where it's wanted.
    #[test]
    fn from_one_walk_to_the_next() {
        let (mut longest, all) = (0.0f64, 3000);
        for seed in 0..all {
            let mut dice = Dice(seed);
            let (menu, over, n) = (dice.below(2) == 0, dice.below(2) == 0, dice.below(3) as usize);
            let to = if menu { To::Menu } else { To::Key(KEY, dice.below(2) == 0) };
            let mut g = game(At::Before(n, over), 1.0);
            g.alike = dice.below(4) == 0;
            let (took, way) = goes_by(seed, to, &mut g, Some(n + 1));
            assert!(g.at == if menu { At::Menu } else { At::Page } || over && to == To::Key(KEY, true) && g.at == At::Menu, "{seed}: {:?}", g.at);
            assert!(g.keys <= 1 && g.opened_menu <= usize::from(menu && !over), "{seed}: {} keys, the menu opened {} times;{}", g.keys, g.opened_menu, way.told);
            longest = longest.max(took - 0.45 * n as f64);
        }
        assert!(longest < 4.5, "{longest}");
    }

    /// As it was in a real run: the menu came up a good while after the page over it went black, and an Esc more, just before its buttons
    /// were there, closed it again under the first click.
    #[test]
    fn the_menu_under_a_page_is_waited_for() {
        let mut way = WayIn::new(To::Menu, Some(2), 0.0);
        let (mut keys, mut began) = (vec![], None);
        for i in 0..250 {
            let now = f64::from(i) * 0.02;
            let sight = match now {
                t if t < 0.6 => Sight::Other,
                t if t < 1.0 => Sight::Dark,
                t if t < 1.9 => Sight::Other,
                _ => Sight::Menu,
            };
            match way.look(sight, now) {
                Do::Begin => {
                    began = Some(now);
                    break;
                }
                d => keys.extend(d.key().map(|_| now)),
            }
        }
        assert!(keys.len() == 2 && keys[1] < 0.6, "{keys:?}");
        assert!(began.is_some_and(|b| (1.9..2.0).contains(&b)), "{began:?}; {}", way.told);
        // (and the one that is closing isn't taken for one that came)
        let mut way = WayIn::new(To::Menu, Some(0), 0.0);
        let press = (0..200).map(|i| f64::from(i) * 0.02).find(|t| way.look(Sight::Other, *t) == Do::Escape).unwrap();
        assert!((1..15).all(|i| way.look(Sight::Menu, press + 0.02 * f64::from(i)) == Do::Wait));
        assert!((15..20).all(|i| way.look(Sight::Other, press + 0.02 * f64::from(i)) == Do::Wait));
        assert!(way.look(Sight::World, press + 0.5) == Do::Wait && way.look(Sight::World, press + 0.52) == Do::Escape);
    }

    /// Slow PCs, keys that aren't heard, and a wrong number of open pages: no harm is done, and unless the PC is very slow it gets there all
    /// the same. (Otherwise the walk finds the rest of the way itself.)
    #[test]
    fn what_goes_wrong_does_no_harm() {
        let (mut there, mut all) = (0, 0);
        for seed in 0..8000 {
            let mut dice = Dice(seed + 9000);
            let (menu, over, n) = (dice.below(2) == 0, dice.below(2) == 0, dice.below(3) as usize);
            let to = if menu { To::Menu } else { To::Key(KEY, dice.below(2) == 0) };
            let mut g = game(At::Before(n, over), dice.between(1.0, 4.0));
            (g.deaf, g.sign, g.alike) = (dice.below(20), dice.below(10) > 0, dice.below(4) == 0);
            goes(seed, to, &mut g, Some((n + dice.below(3) as usize).min(3)));
            if g.slow < 2.0 && g.sign {
                all += 1;
                there += usize::from(matches!((menu, g.at), (true, At::Menu) | (false, At::Page | At::Menu)));
            }
        }
        println!("{there} of {all}");
        assert!(there * 20 > all * 17, "{there} of {all}");
    }

    /// Asked for alone: out of the menu by Esc where the walk can't begin there, and what isn't known is the walk's matter at once.
    #[test]
    fn a_walk_by_itself() {
        for seed in 0..300 {
            let mut g = game(At::Menu, 1.0);
            let took = goes(seed, To::Key(KEY, false), &mut g, None);
            assert!(g.at == At::Page && g.keys == 1 && took < 4.0, "{seed}: {took}");
            let mut g = game(At::World, 1.0);
            assert!(goes(seed, To::Menu, &mut g, None) < 1.8 && g.at == At::Menu && g.opened_menu == 1);
            let mut g = game(At::Page, 1.0);
            assert!(goes(seed, To::Key(KEY, true), &mut g, None) < 0.2 && g.keys == 0);
            let mut g = game(At::Before(1, false), 1.0);
            assert!(goes(seed, To::Key(KEY, true), &mut g, None) < 0.6 && g.at == At::Before(1, false));
        }
    }

    #[test]
    fn the_black_lies_over_a_page_until_it_is_gone() {
        let mut v = Veil::default();
        // (nothing was black: nothing lies over it, however much it changes)
        assert!(!v.lies(80.0, 0.0) && !v.lies(160.0, 0.02));
        assert!(!v.lies(1.2, 1.0));
        // (as measured: half there after a quarter of a second, and the last of it comes slowly)
        let light = |t: f64| 134.5 * (1.0 - (1.0 - (t / 0.5).min(1.0)).powi(2));
        let lifts = (1..200).map(|i| f64::from(i) * 0.012).find(|t| !v.lies(light(*t).max(7.5), 1.0 + t)).unwrap();
        assert!((0.49..0.56).contains(&lifts), "{lifts}");
        assert!(!v.lies(90.0, 2.0));
        // (a page on which something moves all the time isn't waited for any longer)
        v.lies(1.2, 4.0);
        let lifts = (1..200).map(|i| f64::from(i) * 0.012).find(|t| !v.lies(light(*t).max(7.5) * (1.0 + 0.03 * (t * 21.0).sin()), 4.0 + t)).unwrap();
        assert!((0.49..0.56).contains(&lifts), "{lifts}");
        // (the game stands still for a while in the middle of it)
        v.lies(1.2, 6.0);
        let lifts = (1..200).map(|i| f64::from(i) * 0.012).filter(|t| !(0.15..0.45).contains(t)).find(|t| !v.lies(light(if *t < 0.3 { *t } else { *t - 0.3 }).max(7.5), 6.0 + t)).unwrap();
        assert!((0.7..0.9).contains(&lifts), "{lifts}");
        // (something that never rests isn't waited for forever)
        v.lies(1.0, 3.0);
        let lifts = (1..400).map(|i| f64::from(i) * 0.012).find(|t| !v.lies(100.0 + 20.0 * (t * 9.0).sin(), 3.0 + t)).unwrap();
        assert!(lifts < 1.6, "{lifts}");
    }

    #[test]
    fn the_sign_of_the_world_is_a_white_disc_with_a_hole() {
        let draw = |sky: [u8; 3], white: u8, hole: bool| {
            let mut im = Image::new(Mode::Rgb, 1920, 1080, &sky);
            for (y, x) in (28..70).flat_map(|y| (1830..1876).map(move |x| (y, x))) {
                let d = |cx: f64, cy: f64| ((f64::from(x) - cx).powi(2) + (f64::from(y) - cy).powi(2)).sqrt();
                if d(1852.5, 48.0) < 20.0 && !(hole && d(1857.5, 48.5) < 10.0) {
                    im.data[(y as usize * 1920 + x as usize) * 3..][..3].fill(white);
                }
            }
            im
        };
        assert_eq!(sight(&draw([140, 140, 175], 250, true), false), Sight::World);
        assert_eq!(sight(&draw([60, 50, 70], 235, true), false), Sight::World);
        // (still coming; no hole; a sky as white as the sign; and one of the walk's own pages is that first)
        assert_eq!(sight(&draw([130, 130, 165], 170, true), false), Sight::Other);
        assert_eq!(sight(&draw([140, 140, 175], 250, false), false), Sight::Other);
        assert_eq!(sight(&draw([250, 250, 252], 250, true), false), Sight::Other);
        assert_eq!(sight(&draw([140, 140, 175], 250, true), true), Sight::Page);
        assert_eq!(sight(&Image::new(Mode::Rgb, 1920, 1080, &[1, 1, 2]), false), Sight::Dark);
    }
}
