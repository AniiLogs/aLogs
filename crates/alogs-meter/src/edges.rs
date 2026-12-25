//! Where a part of the game's interface is in windows of other shapes than 16:9.
//!
//! aLogs' places are shares of a 16:9 picture. The game sizes its interface by the window's height and hangs each part
//! of it at an edge of the window: the screens' titles at the left, your team and the row of icons at the right, the
//! boss bar and the pop-ups in the middle. So in a wider window (21:9) there are three such pictures side by side, one
//! at each edge, and a place is looked for on the one its part hangs at. In a 16:9 or narrower window they are the
//! same picture.
//!
//! Which edge: from the game's own layouts (24 Dec 2026), checked on pictures of 3440x1440 windows. A new place needs its
//! edge too: one that is right at 16:9 can be 440 px off at 3440x1440.

/// The edge of the window a part of the game's interface hangs at.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Edge {
    Left,
    Middle,
    Right,
}

impl Edge {
    /// Where this edge's 16:9 picture, `u` wide, begins in a window `w` wide (0 where the window is no wider).
    pub fn x(self, w: f64, u: f64) -> f64 {
        match self {
            Edge::Left => 0.0,
            Edge::Middle => (w - u) / 2.0,
            Edge::Right => w - u,
        }
    }
}
