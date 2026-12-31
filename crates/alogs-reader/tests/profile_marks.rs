//! The Profile's badges and avatar frame. Here with made-up pictures (none of the game's are in the repository): kin
//! that differ by their rim alone, empty places, an avatar with and without a frame. With the installed game's own
//! pictures it is run by hand: see `pictures_from_the_game`.

use alogs_pil::draw::{ellipse, polygon, rectangle};
use alogs_pil::ops::gaussian_blur;
use alogs_pil::{Filter, Image, Mode};
use alogs_reader::profile_marks::{AVATAR, BADGE_SIZE, BADGES, FRAME_SIZE, Marks, NO_FRAME, UNITS, at_rest};
use std::path::{Path, PathBuf};

const RIMS: [[u8; 4]; 4] = [[178, 104, 62, 255], [168, 176, 190, 255], [226, 184, 74, 255], [176, 120, 226, 255]];

/// Badge `kind`, its rim in one of four metals.
fn badge(kind: usize, rim: usize) -> Image {
    let mut im = Image::new(Mode::Rgba, 256, 256, &[0, 0, 0, 0]);
    ellipse(&mut im, (28.0, 28.0, 228.0, 228.0), Some(&RIMS[rim]), None, 0);
    ellipse(&mut im, (50.0, 50.0, 206.0, 206.0), Some(&[(40 + 60 * kind) as u8, 60, (200 - 50 * kind) as u8, 255]), None, 0);
    match kind {
        0 => polygon(&mut im, &[(128.0, 60.0), (190.0, 180.0), (66.0, 180.0)], &[250, 240, 200, 255]),
        1 => rectangle(&mut im, (90.0, 90.0, 166.0, 166.0), &[120, 230, 240, 255]),
        _ => polygon(&mut im, &[(70.0, 80.0), (186.0, 80.0), (128.0, 200.0)], &[240, 90, 120, 255]),
    }
    im
}

fn ring(colour: [u8; 4], star: bool) -> Image {
    let mut im = Image::new(Mode::Rgba, 256, 256, &[0, 0, 0, 0]);
    ellipse(&mut im, (18.0, 18.0, 238.0, 238.0), Some(&colour), None, 0);
    ellipse(&mut im, (42.0, 42.0, 214.0, 214.0), Some(&[0, 0, 0, 0]), None, 0);
    if star {
        polygon(&mut im, &[(200.0, 190.0), (252.0, 200.0), (210.0, 246.0)], &[255, 240, 120, 255]);
    }
    im
}

struct Game {
    dir: PathBuf,
    badges: Vec<(i64, Image)>,
    frames: Vec<(i64, Image)>,
}

impl Drop for Game {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

/// A cache as the extraction writes it.
fn game(name: &str, badges_missing: &[i64]) -> Game {
    let dir = std::env::temp_dir().join(format!("alogs-marks-{name}-{}", std::process::id()));
    let badges: Vec<(i64, Image)> = (0..3).flat_map(|k| (0..4).map(move |r| ((1010 + k * 10 + r + 1) as i64, badge(k, r)))).collect();
    let frames = vec![(2, ring([80, 140, 240, 255], false)), (3, ring([240, 140, 60, 255], true)), (-4, ring([60, 160, 70, 255], false))];
    for (sub, n, all) in [("badges", BADGE_SIZE, &badges), ("frames", FRAME_SIZE, &frames)] {
        std::fs::create_dir_all(dir.join(sub)).unwrap();
        for (id, im) in all {
            im.resize(n, n, Some(Filter::Box)).save_png(&dir.join(sub).join(format!("{id}.png"))).unwrap();
        }
    }
    let ids = |v: &[(i64, Image)]| v.iter().map(|x| x.0).filter(|i| !badges_missing.contains(i)).collect::<Vec<_>>();
    let meta = serde_json::json!({ "profile": { "badges": ids(&badges), "badges_missing": badges_missing, "frames": ids(&frames), "frames_missing": [], "titles": [[1, 0, 7]] } });
    std::fs::write(dir.join("icons.json"), meta.to_string()).unwrap();
    Game { dir, badges, frames }
}

fn put(im: &mut Image, art: &Image, k: f64, ux: f64, at: (f64, f64), units: f64) {
    let n = (units * k).round() as usize;
    im.alpha_composite(&art.resize(n, n, Some(Filter::Bicubic)), (ux + at.0 * k - n as f64 / 2.0).round() as i64, (at.1 * k - n as f64 / 2.0).round() as i64);
}

fn screen(g: &Game, h: f64, ux: f64, badges: [i64; 4], frame: i64) -> Image {
    let k = h * 16.0 / 9.0 / UNITS;
    let mut im = Image::new(Mode::Rgba, (ux + 1300.0 * k) as usize, (1500.0 * k) as usize, &[150, 120, 160, 255]);
    let b = |x0: f64, y0: f64, x1: f64, y1: f64| (ux + x0 * k, y0 * k, ux + x1 * k, y1 * k);
    rectangle(&mut im, b(160.0, 290.0, 1290.0, 576.0), &[239, 238, 237, 255]);
    let disc = |r: f64, at: (f64, f64)| b(at.0 - r, at.1 - r, at.0 + r, at.1 + r);
    ellipse(&mut im, disc(138.0, AVATAR), Some(&[239, 238, 237, 255]), None, 0);
    ellipse(&mut im, disc(116.0, AVATAR), Some(&[70, 60, 110, 255]), None, 0);
    ellipse(&mut im, disc(60.0, AVATAR), Some(&[240, 200, 170, 255]), None, 0);
    if let Some((_, f)) = g.frames.iter().find(|f| f.0 == frame) {
        put(&mut im, f, k, ux, AVATAR, 275.5);
    }
    rectangle(&mut im, b(170.0, 840.0, 1290.0, 1200.0), &[176, 162, 176, 255]);
    for (id, at) in badges.into_iter().zip(BADGES) {
        ellipse(&mut im, disc(104.0, at), Some(&[139, 126, 139, 255]), None, 0);
        if let Some((_, b)) = g.badges.iter().find(|b| b.0 == id) {
            put(&mut im, b, k, ux, at, 170.0);
        }
    }
    gaussian_blur(&im.convert(Mode::Rgb), 0.4 * h / 1080.0)
}

#[test]
fn badges_and_frames_are_told_apart() {
    let g = game("all", &[]);
    let m = Marks::open(&g.dir).unwrap();
    assert_eq!(m.counts(), (12, 3, 1));
    for h in [1080.0, 1440.0, 2160.0] {
        let u = h * 16.0 / 9.0;
        for ux in [0.0, 80.0] {
            for ids in [[1011, 1012, 1013, 1014], [1021, 0, 1023, 1024], [1034, 1033, 0, 1031], [0; 4]] {
                assert_eq!(m.badges(&screen(&g, h, ux, ids, 2), u, ux), Some(ids), "{h} {ux}");
            }
            for f in [2, 3, NO_FRAME] {
                assert_eq!(m.frame(&screen(&g, h, ux, [0; 4], f), u, ux), Some(f), "{h} {ux}");
            }
            let k = u / UNITS;
            let moved = screen(&g, h, ux, [0; 4], NO_FRAME).crop(0.0, 19.0 * k, ux + 1300.0 * k, 1500.0 * k);
            assert_eq!(m.frame(&moved, u, ux), None, "a screen out of place says nothing");
        }
    }
}

/// A moving frame is told while light and petals pass over it, and left out when too much of it is covered; the same
/// marks on a still frame never make it another one.
#[test]
fn a_moving_frame_is_told_or_left_out() {
    let mut g = game("moving", &[]);
    let m = Marks::open(&g.dir).unwrap();
    let still = g.frames.clone();
    // a wedge of the ring covered: a fifth of it, and nearly half
    let covered = |im: &Image, part: f64| {
        let mut im = im.clone();
        for y in 0..256usize {
            for x in 0..256usize {
                let turn = ((y as f64 - 127.5).atan2(x as f64 - 127.5) / std::f64::consts::TAU + 0.5) % 1.0;
                if turn < part && im.data[(y * 256 + x) * 4 + 3] > 0 {
                    im.data[(y * 256 + x) * 4..][..4].copy_from_slice(&[250, 230, 180, 255]);
                }
            }
        }
        im
    };
    for (part, told) in [(0.0, true), (0.2, true), (0.45, false)] {
        g.frames = still.iter().map(|(id, im)| (*id, covered(im, part))).collect();
        let (h, u) = (1440.0, 2560.0);
        assert_eq!(m.frame(&screen(&g, h, 0.0, [0; 4], -4), u, 0.0), told.then_some(4), "{part} covered");
        for f in [2, 3] {
            let got = m.frame(&screen(&g, h, 0.0, [0; 4], f), u, 0.0);
            assert!(!told || got.is_none_or(|x| x == f), "{part} of {f} covered: {got:?}");
        }
    }
}

/// The parts of a moving frame in one picture, each at its place; none of it when a part is missing.
#[test]
fn a_moving_frame_is_put_together() {
    let red = Image::new(Mode::Rgba, 10, 10, &[200, 0, 0, 255]);
    let blue = Image::new(Mode::Rgba, 10, 10, &[0, 0, 200, 255]);
    let parts = [("a", [256.0, 256.0, 512.0, 512.0]), ("b", [100.0, 200.0, 40.0, 20.0])];
    let whole = at_rest(&parts, |n| Some(if n == "a" { &red } else { &blue })).unwrap();
    let at = |x: usize, y: usize| whole.data[(y * 512 + x) * 4..][..3].to_vec();
    assert_eq!((at(100, 200), at(79, 200), at(100, 211)), (vec![0, 0, 200], vec![200, 0, 0], vec![200, 0, 0]));
    assert!(at_rest(&parts, |n| (n == "a").then_some(&red)).is_none());
}

/// A badge aLogs has no picture of is left out, never named as one of its kin; so is a screen without the places.
#[test]
fn an_unknown_badge_is_left_out() {
    let g = game("missing", &[1012]);
    let m = Marks::open(&g.dir).unwrap();
    let (h, u) = (1440.0, 2560.0);
    assert_eq!(m.badges(&screen(&g, h, 0.0, [1012, 0, 0, 0], 2), u, 0.0), None);
    assert_eq!(m.badges(&screen(&g, h, 0.0, [1023, 0, 0, 0], 2), u, 0.0), Some([1023, 0, 0, 0]));
    let mut bare = Image::new(Mode::Rgb, 700, 800, &[150, 120, 160]);
    assert_eq!((m.badges(&bare, u, 0.0), m.frame(&bare, u, 0.0)), (None, None));
    rectangle(&mut bare, (0.0, 0.0, 700.0, 800.0), &[240, 240, 240]);
    assert_eq!(m.badges(&bare, u, 0.0), None);
}

/// Pictures made of the installed game's own badges and frames, by hand (they never go into the repository):
/// ALOGS_PROFILE_PICTURES=<folder of n_height_way_frame_b-b-b-b.png> and
/// ALOGS_PROFILE_CACHE=<folder for the cache; read from the game when empty>. Nothing may be wrong.
#[test]
#[ignore = "needs the game and a folder of pictures"]
fn pictures_from_the_game() {
    let (Some(pictures), Some(cache)) = (std::env::var_os("ALOGS_PROFILE_PICTURES"), std::env::var_os("ALOGS_PROFILE_CACHE")) else { return };
    let cache = Path::new(&cache);
    let t = std::time::Instant::now();
    alogs_reader::icons::Icons::load(cache, None).map(|_| ()).unwrap();
    let load = t.elapsed();
    let t = std::time::Instant::now();
    let m = Marks::open(cache).unwrap();
    println!("cache {load:?}, marks {:?}, {:?} badges, frames, titles", t.elapsed(), m.counts());
    let mut tally: std::collections::BTreeMap<(String, String, &str), [usize; 3]> = Default::default();
    let (mut spent, mut looks, mut wrong) = (0.0, 0, vec![]);
    for e in std::fs::read_dir(pictures).unwrap().flatten() {
        let name = e.path().file_stem().unwrap().to_string_lossy().into_owned();
        let p: Vec<&str> = name.split('_').collect();
        let u = p[1].parse::<f64>().unwrap() * 16.0 / 9.0;
        let im = Image::open_png(&e.path()).unwrap().convert(Mode::Rgb);
        let t = std::time::Instant::now();
        let f = m.frame(&im, u, 0.0);
        let got: Vec<Option<i64>> = BADGES.iter().map(|&at| m.badge(&im, u, 0.0, at)).collect();
        spent += t.elapsed().as_secs_f64();
        looks += 1;
        let frame: i64 = p[3].parse().unwrap();
        let mut count = |what, want: i64, got: Option<i64>| {
            let c = tally.entry((p[1].into(), p[2].into(), what)).or_default();
            match got {
                None => { c[1] += 1; println!("left out: {name}: {what} {want}"); }
                Some(g) if g == want => c[0] += 1,
                Some(g) => { c[2] += 1; wrong.push(format!("{name}: {what} {want} read as {g}")); }
            }
        };
        count("frame", frame, f);
        for (w, g) in p[4].split('-').zip(got) {
            let w: i64 = w.parse().unwrap();
            count(if w == 0 { "empty" } else { "badge" }, w, g);
        }
        // a screen out of place (another layout, a page sliding in): left out or right, never wrong
        for (dx, dy) in [(0.0, 19.0), (0.0, -19.0), (12.0, 0.0), (-9.0, 9.0), (30.0, 0.0)] {
            let k = u / UNITS;
            let moved = im.crop(dx * k, dy * k, im.width as f64 + dx * k, im.height as f64 + dy * k);
            let f = m.frame(&moved, u, 0.0);
            if f.is_some_and(|g| g != frame) {
                wrong.push(format!("{name} moved {dx} {dy}: frame {frame} read as {f:?}"));
            }
            for (w, &at) in p[4].split('-').zip(&BADGES) {
                let g = m.badge(&moved, u, 0.0, at);
                if g.is_some_and(|g| g.to_string() != w) {
                    wrong.push(format!("{name} moved {dx} {dy}: badge {w} read as {g:?}"));
                }
            }
        }
    }
    for (k, v) in tally {
        println!("{:>5} {:6} {:6} right {:4} left out {:3} wrong {}", k.0, k.1, k.2, v[0], v[1], v[2]);
    }
    println!("{:.1} ms a look", spent / f64::from(looks) * 1000.0);
    assert!(wrong.is_empty(), "{wrong:#?}");
}
