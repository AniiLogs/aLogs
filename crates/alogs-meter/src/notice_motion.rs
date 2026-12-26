//! How a notice over the game stands and moves (General Settings › Notifications): its place on the game's screen, how
//! it comes in and goes, and how long it is up. Only numbers here: overlay.rs draws what this says, and the preview on
//! the settings page (app.js, noticePlay) follows the same rule.

use alogs_pyval::Value;

/// Between a card and the game's edge, px at 1080p.
pub const MARGIN: f64 = 18.0;
/// The seconds the animation takes each way, and the seconds a card stands between the two: least, most, default.
pub const MOVES: (f64, f64, f64) = (0.1, 1.5, 0.3);
pub const STAYS: (f64, f64, f64) = (1.0, 15.0, 3.5);
/// A held card is kept this long before it would go, and one sent off to disappear at once is put this long past its end:
/// that way takes no time, and the clock is not exact to the last digit.
const HELD: f64 = 0.01;

/// The game's place on screen: left, top, width, height.
pub type Screen = (i32, i32, i32, i32);

/// The way a card comes in from, or goes to.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Way {
    Fade,
    Pop,
    /// The edge nearest to its place (Stand::edge).
    Edge,
    Left,
    Right,
    Top,
    Bottom,
}

impl Way {
    /// As settings.json says it; a word it doesn't know is a fade.
    fn read(v: &Value) -> Way {
        match v.as_str() {
            Some("pop") => Way::Pop,
            Some("edge") => Way::Edge,
            Some("left") => Way::Left,
            Some("right") => Way::Right,
            Some("top") => Way::Top,
            Some("bottom") => Way::Bottom,
            _ => Way::Fade,
        }
    }
}

/// A number within its bounds; the default for none, or for something that is no number.
fn seconds(v: &Value, (least, most, default): (f64, f64, f64)) -> f64 {
    match v {
        Value::Int(_) | Value::Float(_) => v.as_f64().filter(|n| n.is_finite()).map_or(default, |n| n.clamp(least, most)),
        _ => default,
    }
}

/// Where a card stands once it has come in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stand {
    /// Its top left, its size, and the game's screen it is on.
    pub at: (f64, f64),
    pub size: (f64, f64),
    pub screen: Screen,
    /// The edge of the screen nearest to its place: the side for a card at a side, the top for the one in the middle of it;
    /// for a dragged card whichever of the four it is.
    pub edge: Way,
    /// MARGIN at this screen's scale.
    pub margin: f64,
}

impl Stand {
    /// The place picked in the settings (`notifications.place`); `custom`: where the player dragged it, in heights of the
    /// screen from its top left. Never dragged, or a place it doesn't know: top right, under the game's buttons.
    pub fn new(place: &str, custom: Option<(f64, f64)>, screen: Screen, size: (f64, f64), scale: f64) -> Stand {
        let (ox, oy, sw, sh) = (f64::from(screen.0), f64::from(screen.1), f64::from(screen.2), f64::from(screen.3));
        let (w, h) = size;
        let margin = (MARGIN * scale).round_ties_even();
        let (x, y, edge) = match (place, custom) {
            ("custom", Some(spot)) => {
                let x = (ox + spot.0 * sh).max(ox).min(ox + sw - w);
                let y = (oy + spot.1 * sh).max(oy).min(oy + sh - h);
                // (as near to a side as to the top or the foot: the side)
                let edges = [(x - ox, Way::Left), (ox + sw - w - x, Way::Right), (y - oy, Way::Top), (oy + sh - h - y, Way::Bottom)];
                (x, y, edges.into_iter().reduce(|a, b| if b.0 < a.0 { b } else { a }).map_or(Way::Right, |e| e.1))
            }
            ("top-center", _) => (ox + (sw - w) / 2.0, oy + (150.0 * scale).round_ties_even(), Way::Top),
            ("right", _) => (ox + sw - w - margin, oy + sh * 0.42, Way::Right),
            ("left", _) => (ox + margin, oy + sh * 0.42, Way::Left),
            _ => (ox + sw - w - margin, oy + ((MARGIN + 64.0 + 10.0) * scale).round_ties_even(), Way::Right),
        };
        Stand { at: (x, y), size, screen, edge, margin }
    }
}

/// How the notices come in and go, and how long that takes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Motion {
    pub comes: Way,
    pub goes: Way,
    /// Seconds the animation takes, each way.
    pub moves: f64,
    /// Seconds a card stands between coming in and going.
    pub stays: f64,
}

impl Motion {
    /// From the settings' `notifications`.
    pub fn read(notifications: &Value) -> Motion {
        let n = |k: &str| notifications.get(k);
        Motion { comes: Way::read(n("comes")), goes: Way::read(n("goes")), moves: seconds(n("moves"), MOVES), stays: seconds(n("stays"), STAYS) }
    }

    /// The seconds after a card came at which it starts to go. (A pop takes no time.)
    pub fn goes_at(&self) -> f64 {
        self.stays + if self.comes == Way::Pop { 0.0 } else { self.moves }
    }

    /// The seconds a card is up, all in all.
    pub fn up(&self) -> f64 {
        self.goes_at() + if self.goes == Way::Pop { 0.0 } else { self.moves }
    }

    /// The seconds a card is held at while aLogs has the controls: just before it would go.
    pub fn held_at(&self) -> f64 {
        self.goes_at() - HELD
    }

    /// A card told to go now, `el` seconds after it came: the seconds after it came at which it goes on from here. One that
    /// stands starts to go; one still coming in turns back the way it came, at the strength it has; one already going just
    /// goes on.
    pub fn sent_off(&mut self, el: f64) -> f64 {
        let back = match (self.comes, self.goes) {
            (_, Way::Pop) => HELD,
            (Way::Pop, _) => 0.0,
            _ => (self.moves - el).max(0.0),
        };
        if back > 0.0 && self.goes != Way::Pop {
            self.goes = self.comes;
        }
        el.max(self.goes_at() + back)
    }

    /// A card `el` seconds after it came: its top left, and its strength (0 to 1).
    ///
    /// A slide covers the way until the card is just outside the screen on that side, but at most its own width and the
    /// margin, sideways and up and down alike: far enough to leave from a usual place, and never across the whole screen.
    pub fn look(&self, el: f64, stand: &Stand) -> (f64, f64, f64) {
        let (way, part) = if el < self.goes_at() {
            (self.comes, if self.comes == Way::Pop { 1.0 } else { el / self.moves })
        } else {
            (self.goes, if self.goes == Way::Pop { 0.0 } else { (self.up() - el) / self.moves })
        };
        let strength = 1.0 - (1.0 - part.clamp(0.0, 1.0)).powi(3);
        let ((x, y), (w, h)) = (stand.at, stand.size);
        let (ox, oy, sw, sh) = (f64::from(stand.screen.0), f64::from(stand.screen.1), f64::from(stand.screen.2), f64::from(stand.screen.3));
        let off = |to_outside: f64| (1.0 - strength) * to_outside.min(w + stand.margin).max(0.0);
        let way = if way == Way::Edge { stand.edge } else { way };
        let (x, y) = match way {
            Way::Left => (x - off(x - ox + w), y),
            Way::Right => (x + off(ox + sw - x), y),
            Way::Top => (x, y - off(y - oy + h)),
            Way::Bottom => (x, y + off(oy + sh - y)),
            Way::Fade | Way::Pop | Way::Edge => (x, y),
        };
        (x, y, strength)
    }
}

/// The part (x0, y0, x1, y1) of a `size` picture at `spot` that is on the game's screen; None: nothing of it. The rest
/// is never drawn: another monitor may be beside the game's.
pub fn on_screen(spot: (i32, i32), size: (usize, usize), screen: Screen) -> Option<(i64, i64, i64, i64)> {
    let (x, y, w, h) = (i64::from(spot.0), i64::from(spot.1), size.0 as i64, size.1 as i64);
    let (ox, oy, sw, sh) = (i64::from(screen.0), i64::from(screen.1), i64::from(screen.2), i64::from(screen.3));
    let (x0, y0, x1, y1) = ((ox - x).max(0), (oy - y).max(0), (ox + sw - x).min(w), (oy + sh - y).min(h));
    (x0 < x1 && y0 < y1).then_some((x0, y0, x1, y1))
}

#[cfg(test)]
mod tests {
    use super::*;

    const WAYS: [Way; 7] = [Way::Fade, Way::Pop, Way::Edge, Way::Left, Way::Right, Way::Top, Way::Bottom];
    const PLACES: [&str; 5] = ["top-right", "top-center", "right", "left", "custom"];
    /// 1080p, 4K beside another screen, 21:9, and a small window.
    const SCREENS: [Screen; 4] = [(0, 0, 1920, 1080), (-3840, 120, 3840, 2160), (0, 0, 3440, 1440), (300, 200, 1280, 720)];

    fn stand(place: &str, screen: Screen) -> Stand {
        let s = f64::from(screen.2).min(f64::from(screen.3) * 16.0 / 9.0) / 1920.0;
        Stand::new(place, Some((0.5, 0.3)), screen, ((360.0 * s).round_ties_even(), (64.0 * s).round_ties_even()), s)
    }

    fn motion(comes: Way, goes: Way) -> Motion {
        Motion { comes, goes, moves: 0.3, stays: 3.5 }
    }

    fn read(json: &str) -> Motion {
        Motion::read(&Value::json_loads(json).unwrap())
    }

    /// Every way in and out, at every place, on every screen.
    fn each(mut f: impl FnMut(Motion, Stand)) {
        for screen in SCREENS {
            for place in PLACES {
                for comes in WAYS {
                    for goes in WAYS {
                        f(motion(comes, goes), stand(place, screen));
                    }
                }
            }
        }
    }

    #[test]
    fn the_settings_are_read_and_kept_within_bounds() {
        let usual = Motion { comes: Way::Fade, goes: Way::Fade, moves: 0.3, stays: 3.5 };
        assert_eq!(read("{}"), usual);
        assert_eq!(Motion::read(&Value::None), usual, "no notifications at all");
        assert_eq!(read(r#"{"comes": "spin", "goes": 3, "moves": "0.5", "stays": true}"#), usual, "unknown words, and what is no number");
        assert_eq!(Motion::read(&alogs_pyval::dict([("moves", Value::Float(f64::NAN)), ("stays", Value::Float(f64::INFINITY))])), usual);
        assert_eq!(read(r#"{"comes": "left", "goes": "bottom", "moves": 1, "stays": 6.5}"#), Motion { comes: Way::Left, goes: Way::Bottom, moves: 1.0, stays: 6.5 });
        let words = ["fade", "pop", "edge", "left", "right", "top", "bottom"];
        for (word, way) in words.into_iter().zip(WAYS) {
            let m = read(&format!(r#"{{"comes": "{word}", "goes": "{word}"}}"#));
            assert_eq!((m.comes, m.goes), (way, way), "{word}");
        }
        let (low, high) = (read(r#"{"moves": 0, "stays": -4}"#), read(r#"{"moves": 60, "stays": 9999}"#));
        assert_eq!((low.moves, low.stays), (0.1, 1.0));
        assert_eq!((high.moves, high.stays), (1.5, 15.0));
    }

    /// At its place and at full strength from the end of its coming to the start of its going; nothing left at the end.
    #[test]
    fn a_card_stands_at_its_place_and_is_gone_at_the_end() {
        each(|m, s| {
            let what = format!("{m:?} {s:?}");
            for el in [m.goes_at() - m.stays, 2.0, m.held_at(), m.goes_at() - 1e-6] {
                assert_eq!(m.look(el, &s), (s.at.0, s.at.1, 1.0), "standing at {el}: {what}");
            }
            assert_eq!(m.look(m.up(), &s).2, 0.0, "the end: {what}");
            assert_eq!(m.look(m.up() + 5.0, &s).2, 0.0, "long after: {what}");
            assert_eq!(m.look(0.0, &s).2, if m.comes == Way::Pop { 1.0 } else { 0.0 }, "the start: {what}");
            if m.goes != Way::Pop {
                assert_eq!(m.look(m.goes_at(), &s), (s.at.0, s.at.1, 1.0), "it goes from its place: {what}");
            }
        });
    }

    #[test]
    fn a_pop_takes_no_time() {
        let up = |comes, goes| motion(comes, goes).up();
        assert_eq!(up(Way::Pop, Way::Pop), 3.5);
        assert!((up(Way::Pop, Way::Left) - 3.8).abs() < 1e-9 && (up(Way::Top, Way::Pop) - 3.8).abs() < 1e-9);
        assert!((up(Way::Fade, Way::Fade) - 4.1).abs() < 1e-9);
        let (m, s) = (motion(Way::Pop, Way::Pop), stand("right", SCREENS[0]));
        assert_eq!(m.look(0.0, &s), (s.at.0, s.at.1, 1.0), "there at once");
        assert_eq!(m.look(m.up(), &s), (s.at.0, s.at.1, 0.0), "gone at once");
        assert!(m.held_at() < m.up(), "a held one is not over");
    }

    /// The button's notice when the next press sends it off early: no jump, neither in its strength nor in its place,
    /// whatever ways are picked.
    #[test]
    fn a_card_sent_off_early_turns_back_without_a_jump() {
        each(|m, s| {
            let what = format!("{m:?} {s:?}");
            for el in [0.0, 0.05, 0.1, 0.2, 0.299, 0.3, 1.0, 3.4] {
                let mut sent = m;
                let to = sent.sent_off(el);
                let (was, is) = (m.look(el, &s), sent.look(to, &s));
                if m.goes == Way::Pop {
                    assert!(to > m.up() && is.2 == 0.0, "gone at once, at {el}: {what}");
                    continue;
                }
                assert!(to >= m.goes_at() && (is.2 - was.2).abs() < 1e-6, "at {el}: {was:?}, then {is:?}, {what}");
                assert!((is.0 - was.0).abs() < 0.01 && (is.1 - was.1).abs() < 0.01, "at {el}: {was:?}, then {is:?}, {what}");
            }
            let (going, mut sent) = (m.goes_at() + 0.2, m);
            assert!(m.goes == Way::Pop || (sent.sent_off(going) == going && sent == m), "already going: {what}");
        });
    }

    /// Only towards its side, never further than its own width and the margin or than just outside, stronger all the way
    /// in and weaker all the way out.
    #[test]
    fn a_slide_keeps_to_its_side_and_its_length() {
        each(|m, s| {
            let what = format!("{m:?} {s:?}");
            let most = s.size.0 + s.margin + 1e-6;
            let (left, top) = (f64::from(s.screen.0), f64::from(s.screen.1));
            let (right, bottom) = (left + f64::from(s.screen.2), top + f64::from(s.screen.3));
            let mut before = 0.0;
            for i in 0..=30 {
                for (way, el) in [(m.comes, 0.3 * f64::from(i) / 30.0 - 1e-6), (m.goes, m.goes_at() + 0.3 * f64::from(i) / 30.0)] {
                    let (x, y, _) = m.look(el, &s);
                    let (dx, dy) = (x - s.at.0, y - s.at.1);
                    let side = if way == Way::Edge { s.edge } else { way };
                    let ok = match side {
                        Way::Left => dy == 0.0 && (-most..=0.0).contains(&dx) && x >= left - s.size.0 - 1e-6,
                        Way::Right => dy == 0.0 && (0.0..=most).contains(&dx) && x <= right + 1e-6,
                        Way::Top => dx == 0.0 && (-most..=0.0).contains(&dy) && y >= top - s.size.1 - 1e-6,
                        Way::Bottom => dx == 0.0 && (0.0..=most).contains(&dy) && y <= bottom + 1e-6,
                        _ => dx == 0.0 && dy == 0.0,
                    };
                    assert!(ok, "{way:?} at {el}: ({dx}, {dy}), {what}");
                }
                let strength = m.look(0.3 * f64::from(i) / 30.0, &s).2;
                assert!(strength >= before, "{what}");
                before = strength;
            }
            for i in 0..=30 {
                let strength = m.look(m.goes_at() + 0.3 * f64::from(i) / 30.0, &s).2;
                assert!(strength <= before, "{what}");
                before = strength;
            }
        });
    }

    /// "Slides in from the edge" and "Drops down from the top" as they were until 0.1.48 (`share`: how much of its way
    /// in is done).
    fn as_it_was(drop: bool, share: f64, s: &Stand) -> (f64, f64, f64) {
        let e = 1.0 - (1.0 - share).powi(3);
        let ((mut x, mut y), (w, h)) = (s.at, s.size);
        let (ox, oy, sw) = (f64::from(s.screen.0), f64::from(s.screen.1), f64::from(s.screen.2));
        match s.edge {
            _ if drop => y -= (1.0 - e) * (y - oy + h),
            Way::Right => x += (1.0 - e) * (ox + sw - x),
            Way::Left => x -= (1.0 - e) * (x - ox + w),
            _ => y -= (1.0 - e) * (y - oy + h),
        }
        (x, y, e)
    }

    #[test]
    fn the_old_slide_and_drop_look_as_they_did() {
        for screen in SCREENS {
            for (place, drop, way) in [("top-right", false, Way::Edge), ("right", false, Way::Edge), ("left", false, Way::Edge), ("top-center", false, Way::Edge),
                ("top-right", true, Way::Top), ("top-center", true, Way::Top)] {
                let (m, s) = (motion(way, way), stand(place, screen));
                for i in 0..=30 {
                    let share = f64::from(i) / 30.0;
                    let was = as_it_was(drop, share, &s);
                    for el in [0.3 * share, m.up() - 0.3 * share] {
                        let is = m.look(el, &s);
                        assert!((is.0 - was.0).abs() < 1.0 && (is.1 - was.1).abs() < 1.0 && (is.2 - was.2).abs() < 0.001, "{place} {way:?} at {el}: {is:?}, it was {was:?}");
                    }
                }
            }
        }
    }

    #[test]
    fn the_named_places_and_the_dragged_one() {
        let at = |place, custom| {
            let s = Stand::new(place, custom, (0, 0, 1920, 1080), (360.0, 64.0), 1.0);
            (s.at.0, s.at.1, s.edge)
        };
        let top_right = (1542.0, 92.0, Way::Right);
        assert_eq!(at("top-right", Some((0.1, 0.1))), top_right);
        assert_eq!(at("nowhere", None), top_right);
        assert_eq!(at("custom", None), top_right, "never dragged");
        assert_eq!(at("top-center", None), (780.0, 150.0, Way::Top));
        assert_eq!(at("right", None), (1542.0, 1080.0 * 0.42, Way::Right));
        assert_eq!(at("left", None), (18.0, 1080.0 * 0.42, Way::Left));
        // where it was dragged to, the nearest of the four edges
        assert_eq!(at("custom", Some((0.5, 0.5))), (540.0, 540.0, Way::Bottom));
        assert_eq!(at("custom", Some((0.05, 0.4))), (54.0, 432.0, Way::Left));
        assert_eq!(at("custom", Some((1.4, 0.4))), (1512.0, 432.0, Way::Right));
        assert_eq!(at("custom", Some((0.7, 0.02))).2, Way::Top);
        assert_eq!(at("custom", Some((0.7, 0.9))).2, Way::Bottom);
        assert_eq!(at("custom", Some((9.0, -9.0))), (1560.0, 0.0, Way::Right), "kept on the screen");
    }

    /// The part of a card past the game's edge is cut off, whatever is beside it.
    #[test]
    fn nothing_is_drawn_outside_the_game() {
        let (screen, size) = ((100, 50, 1920, 1080), (360, 64));
        assert_eq!(on_screen((500, 500), size, screen), Some((0, 0, 360, 64)), "whole");
        assert_eq!(on_screen((1660, 500), size, screen), Some((0, 0, 360, 64)), "whole, right at the edge");
        assert_eq!(on_screen((1920, 500), size, screen), Some((0, 0, 100, 64)), "over the right edge");
        assert_eq!(on_screen((40, 500), size, screen), Some((60, 0, 360, 64)), "over the left edge");
        assert_eq!(on_screen((500, 20), size, screen), Some((0, 30, 360, 64)), "over the top");
        assert_eq!(on_screen((500, 1100), size, screen), Some((0, 0, 360, 30)), "over the bottom");
        for outside in [(2020, 500), (-260, 500), (500, -14), (500, 1130)] {
            assert_eq!(on_screen(outside, size, screen), None, "{outside:?}");
        }
        each(|m, s| {
            let size = (s.size.0 as usize, s.size.1 as usize);
            let spot = |el: f64| { let (x, y, _) = m.look(el, &s); (x.round_ties_even() as i32, y.round_ties_even() as i32) };
            assert_eq!(on_screen(spot(m.held_at()), size, s.screen), Some((0, 0, size.0 as i64, size.1 as i64)), "a standing card is never cut: {s:?}");
        });
    }
}
