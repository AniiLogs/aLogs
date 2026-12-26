//! The boss bar's ends on drawn bars (1920x1080, the game's proportions): the brackets are told from bright
//! backgrounds, hit flashes, the fill's bright edge, the xN counter and the game's badges; the right end is the left
//! one's mirror; a bracket under our own cover is neither seen nor missing; the lock icon doesn't halve the bar; and a
//! fight's ends are held once seen the same, replaced at most once.

use alogs_pil::{Filter, Image, Mode};
use alogs_reader::bar::{self, Bar, COVER, EndsHold, HOLD_LOOKS, HoldNews, Side, TRACK, WORLD_TRACK_RIGHT};

const W: usize = 1920;
const H: usize = 1080;
const YC: i64 = 97;
const T: i64 = 13;
const FILL: [u8; 3] = [250, 107, 105];
const TRACK_DARK: [u8; 3] = [48, 27, 24];
const RIM: [u8; 3] = [15, 15, 18];
const WHITE: [u8; 3] = [245, 245, 245];
const DARK_BG: [u8; 3] = [20, 22, 30];
const SKY: [u8; 3] = [148, 215, 235];

/// The open world's bar at 1080p (half its measured 4K place: brackets at x 613 and 1307), and Interlink's (582, 1338).
const WORLD: (i64, i64) = (613, 1307);
const RUSH: (i64, i64) = (582, 1338);

fn rect(im: &mut Image, x0: i64, y0: i64, x1: i64, y1: i64, c: [u8; 3]) {
    for y in y0.max(0)..y1.min(im.height as i64) {
        for x in x0.max(0)..x1.min(im.width as i64) {
            let at = (y as usize * im.width + x as usize) * 3;
            im.data[at..at + 3].copy_from_slice(&c);
        }
    }
}

/// The bracket's rows: from the bar's top past the break gauge below it, as in the game.
fn bracket_rows() -> (i64, i64) {
    (YC - T / 2, YC + (0.8 * T as f64).round() as i64 + 1)
}

/// A boss bar with its brackets (2 px wide; `l` and `r` their inner columns), `fill` of its track filled, on `bg`.
/// Interlink's has its xN box with "x1" at the right end.
fn frame(ends: (i64, i64), fill: f64, bg: [u8; 3]) -> Image {
    let (l, r) = ends;
    let world = ends == WORLD;
    let span = (r - l) as f64;
    let mut im = Image::new(Mode::Rgb, W, H, &bg);
    let (top, bot) = (YC - T / 2, YC + T / 2 + 1);
    rect(&mut im, l + 3, top - 2, r - 2, bot + 2, RIM);
    let tl = (l as f64 + TRACK.0 * span).round() as i64;
    let tr = (l as f64 + if world { WORLD_TRACK_RIGHT } else { TRACK.1 } * span).round() as i64;
    rect(&mut im, tl, top, tr, bot, TRACK_DARK);
    rect(&mut im, tl, top, tl + ((tr - tl) as f64 * fill) as i64, bot, FILL);
    if !world {
        // the counter "x1": an x and a 1 in white on the dark box
        let x0 = tr + 14;
        for k in 0..9 {
            rect(&mut im, x0 + k, top + 2 + k, x0 + k + 2, top + 3 + k, WHITE);
            rect(&mut im, x0 + 8 - k, top + 2 + k, x0 + 10 - k, top + 3 + k, WHITE);
        }
        rect(&mut im, x0 + 18, top + 1, x0 + 20, bot - 1, WHITE);
    }
    let (b0, b1) = bracket_rows();
    rect(&mut im, l - 1, b0, l + 1, b1, WHITE);
    rect(&mut im, r, b0, r + 2, b1, WHITE);
    im
}

/// The bar a fight would hold at these ends.
fn bar_at(ends: (i64, i64)) -> Bar {
    let (l, r) = (ends.0 as f64, ends.1 as f64);
    let span = r - l;
    let world = ends == WORLD;
    Bar { yc: YC, left_bracket: l, span, brackets_found: true, world, right_red: 0.0,
          track_left: (l + TRACK.0 * span).round() as i64, track_right: (l + if world { WORLD_TRACK_RIGHT } else { TRACK.1 } * span).round() as i64,
          thickness: T, frame: (W, H) }
}

fn ends_of(b: &Bar) -> (i64, i64) {
    (b.left_bracket.round() as i64, (b.left_bracket + b.span).round() as i64)
}

#[test]
fn true_brackets_are_found_on_both_bar_kinds() {
    for ends in [WORLD, RUSH] {
        let b = bar::find_bar(&frame(ends, 0.7, DARK_BG), false, 8).expect("a bar");
        assert_eq!(ends_of(&b), ends);
        assert!(b.brackets_found, "both brackets seen");
        assert_eq!((b.yc, b.thickness), (YC, T));
        assert_eq!(b.world, ends == WORLD);
        assert!(bar::verify_strict(&frame(ends, 0.7, DARK_BG), &b));
    }
}

/// A daytime sky behind the bar is bright on every column: once, every sky column passed as a bracket.
#[test]
fn a_bright_sky_is_no_bracket() {
    let im = frame(WORLD, 0.7, SKY);
    let b = bar::find_bar(&im, false, 8).expect("a bar");
    assert_eq!(ends_of(&b), WORLD, "the brackets, not the sky beside them");
    assert!(bar::verify_strict(&im, &b));
    // the same bar shifted into the sky does not verify
    let mut off = bar_at(WORLD);
    off.left_bracket -= 12.0;
    off.span += 24.0;
    assert_eq!(bar::bracket_sides(&im, &off), (Side::Fail, Side::Fail));
    assert!(!bar::verify_bar(&im, &off));
}

/// A hit's pale flash and the fill's bright edge stand near the right end; neither is it.
#[test]
fn a_hit_flash_and_the_fills_edge_are_not_the_right_end() {
    let mut im = frame(WORLD, 0.8, DARK_BG);
    let b = bar_at(WORLD);
    let edge = b.track_left + ((b.track_right - b.track_left) as f64 * 0.8) as i64;
    let (b0, b1) = bracket_rows();
    rect(&mut im, edge - 2, b0, edge, b1, WHITE); // the fill's bright cap, as tall as a bracket
    rect(&mut im, edge, YC - T / 2, edge + 60, YC + T / 2 + 1, [240, 240, 235]); // the pale flash block
    rect(&mut im, edge + 58, b0, edge + 60, b1, WHITE); // its bright right edge
    let found = bar::find_bar(&im, false, 8).expect("a bar");
    assert_eq!(ends_of(&found), WORLD);
    assert!(found.brackets_found);
}

/// Interlink's counter "x1" sits inside the bar near its right end: its "1" is no right bracket.
#[test]
fn the_counter_is_not_the_right_end() {
    let mut im = frame(RUSH, 0.5, DARK_BG);
    let (b0, b1) = bracket_rows();
    let one = RUSH.1 - 30; // a "1" drawn as tall as a bracket, 30 px in (60 px at 4K)
    rect(&mut im, one, b0, one + 2, b1, WHITE);
    let found = bar::find_bar(&im, false, 8).expect("a bar");
    assert_eq!(ends_of(&found), RUSH);
    assert!(!found.world);
}

/// The game's "250%" badge covers the right bracket: the right end is the left one's mirror, marked as not seen; the
/// locked bar's check fails on that side (the meter reads on at held ends, see the meter's tests).
#[test]
fn a_badge_over_the_right_bracket_leaves_the_mirror() {
    let mut im = frame(WORLD, 0.6, DARK_BG);
    rect(&mut im, WORLD.1 - 20, YC - T, WORLD.1 + 25, YC + T, [255, 170, 60]);
    let found = bar::find_bar(&im, false, 8).expect("a bar");
    assert_eq!(ends_of(&found), WORLD, "the mirror of the left bracket");
    assert!(!found.brackets_found, "the right bracket wasn't seen");
    assert!(!bar::centred(&found) || !found.brackets_found);
    assert_eq!(bar::bracket_sides(&im, &bar_at(WORLD)), (Side::Pass, Side::Fail));
    assert!(!bar::verify_bar(&im, &bar_at(WORLD)));
    // a held bar's sight needs both brackets: the badge frame is not one
    let mut hold = EndsHold::default();
    assert_eq!(hold.look(Some(&found), true), HoldNews::Nothing);
}

/// Our own label's cover (magenta) over the right bracket's lower rows: what shows still passes; all covered, the
/// side is unknown, not failed, and the bar still verifies on its other bracket (but is no sight of both).
#[test]
fn our_cover_is_neither_seen_nor_missing() {
    let b = bar_at(WORLD);
    let mut im = frame(WORLD, 0.7, DARK_BG);
    rect(&mut im, WORLD.1 - 200, YC + 3, WORLD.1 + 9, YC + 20, COVER);
    assert_eq!(bar::bracket_sides(&im, &b).1, Side::Pass, "the bracket's upper rows show");
    assert!(bar::verify_strict(&im, &b));
    rect(&mut im, WORLD.1 - 200, YC - 20, WORLD.1 + 9, YC + 20, COVER);
    assert_eq!(bar::bracket_sides(&im, &b), (Side::Pass, Side::Unknown));
    assert!(bar::verify_bar(&im, &b), "a covered bracket is no failed one");
    assert!(!bar::verify_strict(&im, &b));
}

/// The break state's lock icon covers the lower half of the bar's left end: the bar is still read its full
/// thickness, at its own row.
#[test]
fn the_lock_icon_does_not_halve_the_bar() {
    let mut im = frame(WORLD, 0.7, DARK_BG);
    let tl = bar_at(WORLD).track_left;
    rect(&mut im, tl - 2, YC, tl + 40, YC + T, [92, 92, 104]);
    let found = bar::find_bar(&im, false, 8).expect("a bar");
    assert_eq!((found.yc, found.thickness), (YC, T));
    assert_eq!(ends_of(&found), WORLD);
}

/// Both bar kinds are centred: the right bracket is taken only within MIRROR_PX of the left one's mirror.
#[test]
fn a_right_bracket_off_the_mirror_is_not_taken() {
    // a bar whose right bracket stands 6 px further out than the mirror (as no game bar does)
    let mut im = frame(WORLD, 0.7, DARK_BG);
    let (b0, b1) = bracket_rows();
    rect(&mut im, WORLD.1, b0, WORLD.1 + 2, b1, RIM);
    rect(&mut im, WORLD.1 + 6, b0, WORLD.1 + 8, b1, WHITE);
    let found = bar::find_bar(&im, false, 8).expect("a bar");
    assert_eq!(ends_of(&found), WORLD, "the mirror, not the line 6 px off it");
    assert!(!found.brackets_found);
}

/// The held ends: seen the same (both brackets, centred) on HOLD_LOOKS looks; replaced once, early, by a pair seen as
/// often on looks where the held one wasn't seen; never again.
#[test]
fn held_ends_are_replaced_once() {
    let truth = bar_at(WORLD);
    // a first find too short at the right end (and still centred: a pair the brackets "passed" for)
    let mut short = truth.clone();
    short.left_bracket += 10.0;
    short.span -= 20.0;
    let mut far = truth.clone();
    far.left_bracket -= 30.0;
    far.span += 60.0;
    let mut h = EndsHold::default();
    for i in 1..HOLD_LOOKS {
        assert_eq!(h.look(Some(&short), true), HoldNews::Nothing, "look {i}");
    }
    assert_eq!(h.look(Some(&short), true), HoldNews::Held);
    assert!(bar::same_ends(h.held.as_ref().unwrap(), &short));
    // the true ends, on looks where the short ones aren't seen: replaced after as many looks
    assert_eq!(h.look(Some(&truth), true), HoldNews::Nothing);
    assert_eq!(h.look(None, true), HoldNews::Nothing, "a look without a sight doesn't count either way");
    assert_eq!(h.look(Some(&truth), true), HoldNews::Nothing);
    assert_eq!(h.look(Some(&truth), true), HoldNews::Replaced);
    assert!(bar::same_ends(h.held.as_ref().unwrap(), &truth));
    assert!(h.replaced);
    // the held ends are seen again: counted
    let seen = h.seen;
    assert_eq!(h.look(Some(&truth), true), HoldNews::Nothing);
    assert_eq!(h.seen, seen + 1);
    // another pair, seen any number of times, replaces nothing now
    for _ in 0..10 {
        assert_eq!(h.look(Some(&far), true), HoldNews::Nothing);
    }
    assert!(bar::same_ends(h.held.as_ref().unwrap(), &truth));
}

/// A rival pair must be seen HOLD_LOOKS times in a row of looks that don't see the held ends; after the early part of
/// the fight it isn't counted at all; a pair whose right bracket wasn't seen, or that isn't centred, never counts.
#[test]
fn held_ends_stand_against_a_few_other_sights() {
    let truth = bar_at(WORLD);
    let mut off = truth.clone();
    off.left_bracket += 30.0;
    off.span -= 60.0;
    let mut h = EndsHold::default();
    for _ in 0..HOLD_LOOKS {
        h.look(Some(&truth), true);
    }
    assert!(h.held.is_some());
    for _ in 0..5 {
        h.look(Some(&off), true);
        h.look(Some(&off), true);
        h.look(Some(&truth), true); // the held ends seen in between: the count starts over
    }
    assert!(!h.replaced);
    for _ in 0..10 {
        assert_eq!(h.look(Some(&off), false), HoldNews::Nothing, "mid-fight");
    }
    assert!(bar::same_ends(h.held.as_ref().unwrap(), &truth));
    let mut h = EndsHold::default();
    let mirrored = Bar { brackets_found: false, ..truth.clone() };
    let mut skew = truth.clone();
    skew.span -= 20.0;
    for _ in 0..10 {
        h.look(Some(&mirrored), true);
        h.look(Some(&skew), true);
    }
    assert!(h.held.is_none(), "neither a mirrored end nor an uncentred pair holds");
}

/// Looked for again from a locked bar's track, in a picture of the top part only (no whole frame).
#[test]
fn ends_are_found_again_in_the_top_part() {
    let im = frame(RUSH, 0.4, SKY);
    let top = im.crop_i(0, 0, W as i64, 160);
    let near = bar_at(RUSH);
    let again = bar::find_at(&top, &near).expect("found at the locked place");
    assert_eq!(ends_of(&again), RUSH);
    assert_eq!(again.frame, (W, H), "the frame size is the locked bar's");
    assert!(again.brackets_found);
}

/// In an Interlink fight the track is always Interlink's, whatever the right end showed (the badge left a bar "world").
#[test]
fn the_interlink_track_whatever_the_right_end_showed() {
    let mut b = bar_at(RUSH);
    b.world = true;
    b.right_red = 0.3;
    b.track_right = (b.left_bracket + WORLD_TRACK_RIGHT * b.span).round() as i64;
    assert!(bar::as_bossrush_bar(&b).world, "outside a fight the right end's colour still decides");
    let r = bar::interlink_track(&b);
    assert!(!r.world);
    assert_eq!(r.track_right, bar_at(RUSH).track_right);
}

#[test]
fn a_bar_counts_only_at_the_boss_bar_s_place() {
    let bar = |y: f64, span: f64, frame: (usize, usize)| {
        let u = (frame.0 as f64).min(frame.1 as f64 * 16.0 / 9.0);
        let (yc, span) = ((u * 9.0 / 16.0 * y) as i64, u * span);
        Bar { yc, left_bracket: (frame.0 as f64 - span) / 2.0, span, brackets_found: true, world: true, right_red: 0.0,
              track_left: 0, track_right: 0, thickness: 14, frame }
    };
    for frame in [(1280, 720), (1920, 1080), (3840, 2160), (3440, 1440), (5120, 1440), (1920, 1200)] {
        let im = Image::new(Mode::Rgb, frame.0, frame.1, &DARK_BG);
        for (y, span) in [(0.09, 0.36), (0.09, 0.39), (0.087, 0.32), (0.092, 0.394)] {
            assert!(bar::in_place(&im, &bar(y, span, frame)), "a boss bar: {y} {span} {frame:?}");
        }
        // what the logs were full of: lines in menus, on the map and in the scenery
        for (y, span) in [(0.219, 0.21), (0.017, 0.56), (0.158, 0.28), (0.191, 0.65), (0.14, 0.4), (0.09, 0.71), (0.09, 0.21)] {
            assert!(!bar::in_place(&im, &bar(y, span, frame)), "not a boss bar: {y} {span} {frame:?}");
        }
    }
}

/// The game's picture in the middle of a bigger window, black around it (full screen at a resolution of another shape).
fn boxed(picture: &Image, w: usize, h: usize) -> Image {
    let mut im = Image::new(Mode::Rgb, w, h, &[0, 0, 0]);
    im.paste(picture, ((w - picture.width) / 2) as i64, ((h - picture.height) / 2) as i64);
    im
}

#[test]
fn the_bar_is_found_in_a_picture_with_black_bars() {
    // drawn as `frame` does, at the game's own height (0.090 of the 16:9 part), for a picture `pw` x `ph`
    let drawn = |pw: usize, ph: usize, ends: (i64, i64)| {
        let full = frame(ends, 0.7, DARK_BG);
        let mut im = Image::new(Mode::Rgb, W, W * ph / pw, &DARK_BG);
        let u = (W as f64).min(im.height as f64 * 16.0 / 9.0); // (the bar is sized by the 16:9 part)
        let k = u / W as f64;
        let strip = full.crop_i(0, YC - 30, W as i64, YC + 30).resize((W as f64 * k) as usize, (60.0 * k) as usize, Some(Filter::Lanczos));
        im.paste(&strip, ((W as f64 - u) / 2.0) as i64, ((u * 9.0 / 16.0 * 0.09) - 30.0 * k) as i64);
        im
    };
    // (the picture's shape, the monitor's shape)
    for (pw, ph, mw, mh) in [(16, 9, 16, 10), (16, 9, 3, 2), (16, 9, 4, 3), (16, 9, 5, 4), (4, 3, 16, 9), (4, 3, 16, 10), (4, 3, 5, 4),
                             (16, 9, 64, 27), (16, 9, 32, 9), (4, 3, 64, 27), (16, 10, 16, 10), (4, 3, 4, 3), (16, 9, 16, 9),
                             (256, 135, 16, 9), (256, 135, 16, 10), (256, 135, 64, 27)] {
        let wider = mw * ph > pw * mh;
        let (w, h) = if wider { (W * ph / pw * mw / mh / 2 * 2, W * ph / pw) } else { (W, W * mh / mw) };
        for ends in [WORLD, RUSH] {
            let at = format!("{pw}:{ph} on {mw}:{mh}, {ends:?}");
            let im = boxed(&drawn(pw, ph, ends), w, h);
            let b = bar::find_bar(&im, false, 8).unwrap_or_else(|| panic!("no bar: {at}: {}", bar::LAST_FAIL.lock().unwrap()));
            assert!(bar::in_place(&im, &b), "{at}: y {} span {} in {w}x{h}", b.yc, b.span);
            let off = ((w - W) / 2) as f64;
            let k = (ph as f64 * 16.0 / 9.0 / pw as f64).min(1.0); // (a picture wider than 16:9: drawn smaller)
            let left = off + (W as f64 * (1.0 - k)) / 2.0 + ends.0 as f64 * k;
            assert!((b.left_bracket - left).abs() <= 3.0 && (b.span - (ends.1 - ends.0) as f64 * k).abs() <= 5.0, "{at}: its length {} for {left}, {}", b.left_bracket, b.span);
            assert_eq!(b.world, ends == WORLD, "{at}");
        }
    }
}

#[test]
fn a_smaller_bar_counts_only_between_black_sides() {
    // an open-world bar of a 1440x1080 picture on a 1920x1080 monitor
    let b = Bar { yc: 73, left_bracket: 701.0, span: 518.0, brackets_found: true, world: true, right_red: 0.0,
                  track_left: 0, track_right: 0, thickness: 10, frame: (1920, 1080) };
    let picture = Image::new(Mode::Rgb, 1440, 1080, &[90, 120, 80]);
    assert!(bar::in_place(&boxed(&picture, 1920, 1080), &b));
    assert!(!bar::in_place(&Image::new(Mode::Rgb, 1920, 1080, &[90, 120, 80]), &b), "the game fills the window");
}
