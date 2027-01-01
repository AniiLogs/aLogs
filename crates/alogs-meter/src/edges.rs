//! Where a part of the game's interface is in windows of other shapes than 16:9.
//!
//! aLogs' places are shares of a 16:9 picture. The game sizes its interface by the window's height and hangs each part
//! of it at an edge of the window: the screens' titles at the left, your team and the row of icons at the right, the
//! boss bar and the pop-ups in the middle. So in a wider window (21:9) there are three such pictures side by side, one
//! at each edge, and a place is looked for on the one its part hangs at. In a 16:9 or narrower window they are the
//! same picture.
//!
//! In full screen at a 16:9 resolution on a wider monitor the game's picture lies in the window's middle, black at both
//! sides, and its parts hang at the picture's edges: `look` sees that, and `Edge::x` goes by it.
//!
//! Which edge: from the game's own layouts (24 Dec 2026), checked on pictures of 3440x1440 windows. A new place needs its
//! edge too: one that is right at 16:9 can be 440 px off at 3440x1440.

use alogs_pil::Image;
use alogs_reader::bar::black_share;
use std::cell::Cell;

/// A window's black sides: its width, one side's, and whether the look before saw them too.
#[derive(Clone, Copy, Default)]
struct Sides {
    window: f64,
    side: f64,
    twice: bool,
}

thread_local! {
    // (the meter reads every screen on one thread)
    static SIDES: Cell<Sides> = const { Cell::new(Sides { window: 0.0, side: 0.0, twice: false }) };
}

/// This much of a side has to be black: a night scene in a window the game fills has something lighter there.
const BLACK: f64 = 0.875;

/// A look at a window `h` high (`im`: all of it or its top part): are its sides black? Two looks in a row have to say so;
/// one that sees something there ends it. An all-black picture (a loading screen's start) says nothing.
pub fn look(im: &Image, h: f64) {
    let (w, u) = (im.width as f64, h * 16.0 / 9.0);
    if w <= u + 2.0 {
        return SIDES.set(Sides::default());
    }
    // (4096x2160 is the other size wider than 4:3 the game can have there)
    let side = [16.0 / 9.0, 4096.0 / 2160.0].into_iter().map(|a| (w - h * a) / 2.0).find(|&s| s >= 1.0 && black_share(im, s, 0.0) >= BLACK);
    let was = SIDES.get();
    let Some(side) = side else { return SIDES.set(Sides::default()) };
    let dark = |x: f64, y: f64| alogs_reader::bar::px(im, x as i64, y as i64).iter().all(|&c| c <= 12);
    let inside = (0..12).flat_map(|c| (0..4).map(move |r| (c, r)));
    if inside.clone().filter(|&(c, r)| dark((w - u) / 2.0 + u * (0.04 + 0.08 * f64::from(c)), im.height as f64 * (0.05 + 0.25 * f64::from(r)))).count() >= 44 {
        return;
    }
    SIDES.set(Sides { window: w, side, twice: was.window == w && was.side == side });
}

/// How wide the black at each side of a window `w` wide is.
fn side(w: f64) -> f64 {
    let s = SIDES.get();
    if s.twice && s.window == w { s.side } else { 0.0 }
}

/// The edge of the window a part of the game's interface hangs at.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Edge {
    Left,
    Middle,
    Right,
}

impl Edge {
    /// Where this edge's 16:9 picture, `u` wide, begins in a window `w` wide (0 where the window is no wider; `look`: its picture's edge
    /// where the sides are black).
    pub fn x(self, w: f64, u: f64) -> f64 {
        match self {
            Edge::Left => side(w).min((w - u) / 2.0),
            Edge::Middle => (w - u) / 2.0,
            Edge::Right => w - u - side(w).min((w - u) / 2.0),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alogs_pil::Mode;

    /// A `w` x `h` window with a `pw` wide picture in its middle, black at both sides.
    fn window(w: usize, h: usize, pw: usize, colour: [u8; 3]) -> Image {
        let mut im = Image::new(Mode::Rgb, w, h, &[0, 0, 0]);
        im.paste(&Image::new(Mode::Rgb, pw, h, &colour), ((w - pw) / 2) as i64, 0);
        im
    }

    fn places(w: f64, u: f64) -> [f64; 3] {
        [Edge::Left.x(w, u), Edge::Middle.x(w, u), Edge::Right.x(w, u)]
    }

    #[test]
    fn the_edges_are_the_pictures_between_black_sides() {
        const GAME: [u8; 3] = [90, 120, 80];
        let own = [0.0, 440.0, 880.0];
        let boxed = window(3440, 1440, 2560, GAME);
        look(&boxed, 1440.0);
        assert_eq!(places(3440.0, 2560.0), own, "one look isn't enough");
        look(&boxed, 1440.0);
        assert_eq!(places(3440.0, 2560.0), [440.0; 3]);
        look(&boxed.crop_i(0, 0, 3440, 604), 1440.0); // (a look at the top part)
        look(&window(3440, 1440, 2560, [0; 3]), 1440.0); // (all black: nothing new)
        assert_eq!(places(3440.0, 2560.0), [440.0; 3]);
        assert_eq!(places(2560.0, 1920.0), [0.0, 320.0, 640.0], "another window");
        look(&window(3440, 1440, 3440, GAME), 1440.0);
        assert_eq!(places(3440.0, 2560.0), own, "the game fills it again");
        // 32:9 with a 16:9 picture, 21:9 with a 4096x2160 one
        for (w, h, pw, left) in [(5120, 1440, 2560, 1280.0), (3440, 1440, 2731, 354.5)] {
            let u = 2560.0;
            for _ in 0..2 {
                look(&window(w, h, pw, GAME), h as f64);
            }
            let p = places(w as f64, u);
            assert!((p[0] - left).abs() < 1.0 && (p[2] + u - (w as f64 - left)).abs() < 1.0, "{w}x{h}: {p:?}");
        }
        // a window no wider than 16:9
        look(&window(1920, 1080, 1440, GAME), 1080.0);
        look(&window(1920, 1080, 1440, GAME), 1080.0);
        assert_eq!(places(1920.0, 1920.0), [0.0; 3]);
    }
}
