//! The game's list of Battle Parties: seen open by its picture, its whole cards found wherever the list was scrolled to,
//! the parties put together over several looks. A made-up icon cache and list, a stand-in OCR.

use alogs_meter::battle_parties::{self as bp, ART, CARD_H, CARD_PITCH, PORTRAIT_X, PORTRAIT_Y, Party, Place, cards, list_open, merge};
use alogs_meter::env::Env;
use alogs_meter::meter::{Args, Frames, Meter, Out};
use alogs_pil::{Filter, Image, Mode};
use alogs_pyval::Value;
use alogs_reader::icons::{CACHE_VERSION, Icons};
use alogs_reader::ocr::Reader;
use indexmap::IndexMap;
use std::path::{Path, PathBuf};

const NOW: f64 = 1_800_000_000.0;
const GROUND: [u8; 3] = [242, 245, 255];

struct FakeOcr(Vec<&'static str>);
impl Reader for FakeOcr {
    fn read(&self, images: &IndexMap<String, Image>, _: &IndexMap<String, usize>, _: &IndexMap<String, Image>) -> IndexMap<String, String> {
        images.keys().map(|k| (k.clone(), k.strip_prefix("party").and_then(|i| self.0.get(i.parse::<usize>().ok()?)).map_or(String::new(), |s| s.to_string()))).collect()
    }
    fn cached(&self, _: &IndexMap<String, Image>, _: &IndexMap<String, usize>) -> bool { true }
    fn language(&self) -> Option<String> { Some("en-US".into()) }
    fn started(&self) -> bool { true }
}

struct NoFrames;
impl Frames for NoFrames {
    fn grab(&mut self, _: usize, _: Option<f64>) -> Option<Image> { None }
    fn window(&mut self) -> Option<usize> { None }
}
struct Quiet;
impl Out for Quiet {
    fn out(&mut self, _: &str, _: Value) {}
}

const ANIIMO: [&str; 6] = ["Irisalis", "Leafy", "Somniwing", "Turbo", "Hexxin", "Glacy"];

/// A made-up head: a smooth pattern of its own, solid all over.
fn head_art(n: usize) -> Image {
    let mut im = Image::new(Mode::Rgba, 96, 96, &[0, 0, 0, 255]);
    for y in 0..96 {
        for x in 0..96 {
            let v = |c: usize| (128.0 + 100.0 * ((x as f64 / (9.0 + n as f64) + c as f64).sin() * (y as f64 / (6.0 + ((n * 5 + c) % 7) as f64) + n as f64).cos())) as u8;
            im.putpixel(x, y, &[v(0), v(1), v(2), 255]);
        }
    }
    im
}

fn icons(dir: &Path) -> Icons {
    std::fs::create_dir_all(dir.join("heads")).unwrap();
    let mut heads = serde_json::Map::new();
    let mut forms = serde_json::Map::new();
    for (i, name) in ANIIMO.iter().enumerate() {
        let key = format!("10{i}");
        head_art(i + 1).save_png(&dir.join("heads").join(format!("{key}.png"))).unwrap();
        heads.insert(key.clone(), (*name).into());
        forms.insert(key, "Basic Form".into());
    }
    std::fs::write(dir.join("icons.json"), serde_json::json!({ "version": CACHE_VERSION, "heads": heads, "head_forms": forms, "buffs": {} }).to_string()).unwrap();
    Icons::open(dir).expect("the test's icon cache")
}

fn fill(im: &mut Image, (x0, y0, x1, y1): (f64, f64, f64, f64), c: [u8; 3]) {
    let (w, h) = ((x1.round() - x0.round()).max(0.0) as usize, (y1.round() - y0.round()).max(0.0) as usize);
    if w > 0 && h > 0 {
        im.paste(&Image::new(Mode::Rgb, w, h, &c), x0.round() as i64, y0.round() as i64);
    }
}

/// A screen with the list open: `teams` from the list's top, scrolled down by `scroll` px of a 4K screen; the second is
/// the chosen one. None: an empty place.
fn screen((w, h): (usize, usize), teams: &[[Option<usize>; 4]], scroll: f64) -> Image {
    let k = (w as f64).min(h as f64 * 16.0 / 9.0) / 3840.0;
    let mut im = Image::new(Mode::Rgb, w, h, &[120, 105, 118]);
    let at = |b: (f64, f64, f64, f64)| (b.0 * k, b.1 * k, b.2 * k, b.3 * k);
    fill(&mut im, at((143.0, 405.0, 916.0, 1768.0)), GROUND);
    for (n, team) in teams.iter().enumerate() {
        let top = 438.0 + CARD_PITCH * n as f64 - scroll;
        fill(&mut im, at((168.0, top, 890.0, top + CARD_H)), if n == 1 { [233, 238, 250] } else { [219, 224, 234] });
        // its name: a bar at a place of its own
        let x = 290.0 + 24.0 * n as f64;
        fill(&mut im, at((x, top + 24.0, x + 12.0, top + 64.0)), [60, 62, 90]);
        for (x, who) in PORTRAIT_X.iter().zip(team) {
            let Some(who) = who else { continue };
            let side = (ART.0 * k).round() as usize;
            let art = head_art(*who + 1).convert(Mode::Rgb).resize(side, side, Some(Filter::Bilinear));
            // what the game shows of a head: its hexagon (here a box of its size)
            let (hw, hh) = ((65.0 * k) as i64, (70.0 * k) as i64);
            let m = side as i64 / 2;
            let (cx, cy) = (x * k, (top + CARD_H * PORTRAIT_Y + ART.1) * k);
            im.paste(&art.crop_i(m - hw, m - hh, m + hw, m + hh), cx.round() as i64 - hw, cy.round() as i64 - hh);
        }
    }
    // the list's edges cut the cards; the page's title and the party's button above
    fill(&mut im, at((143.0, 0.0, 916.0, 405.0)), [90, 95, 140]);
    fill(&mut im, at((143.0, 405.0, 916.0, 436.0)), GROUND);
    fill(&mut im, at((143.0, 1746.0, 916.0, 1768.0)), GROUND);
    fill(&mut im, at((143.0, 1768.0, 916.0, 2160.0)), [130, 110, 100]);
    // its round corners, as measured on the game's: at the left where it's looked at down to 425 px, at the right to 433
    fill(&mut im, at((143.0, 405.0, 165.0, 425.0)), [90, 95, 140]);
    fill(&mut im, at((890.0, 405.0, 916.0, 433.0)), [189, 187, 203]);
    im
}

fn meter(name: &str, names: Vec<&'static str>) -> Meter {
    let data = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&data);
    std::fs::create_dir_all(&data).unwrap();
    let env = Env::new(data.join("res"), data.clone());
    env.fixed_now.set(Some(NOW));
    let args = Args { cfg: alogs_protocol::settings::defaults(), duration: 180.0, level: None, boss_id: None, replay: true,
                      no_submit: true, no_debug_frames: true, no_overlay: true, no_auto_click: true, player_log: PathBuf::new() };
    let mut m = Meter::new(env, args, Box::new(FakeOcr(names)), None);
    m.icons = Some(icons(&data.join("icons-cache")));
    m.icons_state = Some("ready".into());
    m.font_tried = true;
    m.uid = Some("100200300".into());
    m
}

/// The open list at each of these places, 0.1 s apart from `now` on; the time after the last.
fn scroll(m: &mut Meter, size: (usize, usize), teams: &[[Option<usize>; 4]], tops: &[f64], now: f64) -> f64 {
    for (i, top) in tops.iter().enumerate() {
        let (im, t) = (screen(size, teams, *top), now + 0.1 * i as f64);
        if i == 0 {
            m.read_screen(&mut NoFrames, &mut Quiet, &im, t, &IndexMap::new());
        }
        m.frame_full = true;
        m.list_watch(&mut NoFrames, &im, t);
    }
    now + 0.1 * tops.len() as f64
}

/// The list closed: what came by is read on the looks after it.
fn close(m: &mut Meter, now: f64) {
    let other = Image::new(Mode::Rgb, 1920, 1080, &[120, 105, 118]);
    for i in 0..40 {
        m.frame_full = true;
        m.list_watch(&mut NoFrames, &other, now + 0.1 * f64::from(i));
    }
    assert!(!m.cards_waiting());
}

fn party(name: &str, who: [&str; 4]) -> Party {
    Party { name: name.into(), places: who.map(|w| match w { "" => Place::Empty, "?" => Place::Unknown, w => Place::Known(format!("{w} · Basic Form")) }).to_vec(), ..Party::default() }
}

/// The same with the CP its card says.
fn at_cp(name: &str, who: [&str; 4], total: i64) -> Party {
    Party { total: Some(total), ..party(name, who) }
}

fn names(runs: &[bp::Run]) -> Vec<Vec<&str>> {
    runs.iter().map(|r| r.iter().map(|p| p.name.as_str()).collect()).collect()
}

const TEAMS: [[Option<usize>; 4]; 5] = [[Some(0), Some(1), Some(2), Some(3)], [Some(1), Some(4), Some(5), Some(0)], [Some(5), Some(3), Some(1), Some(2)],
    [Some(2), Some(0), Some(4), Some(1)], [Some(4), Some(5), Some(3), Some(0)]];
const SIZES: [(usize, usize); 4] = [(3840, 2160), (2560, 1440), (1920, 1080), (1280, 720)];

#[test]
fn whole_cards_are_found_wherever_the_list_was_scrolled_to() {
    for (w, h) in SIZES {
        let (u, k) = (w as f64, w as f64 / 3840.0);
        for scroll in [0.0, 20.0, 90.0, 175.0, 260.0, 340.0, 440.0] {
            let im = screen((w, h), &TEAMS, scroll);
            assert!(list_open(&im, u, 0.0, h as f64), "{w}x{h} at {scroll}");
            let want: Vec<f64> = (0..5).map(|n| 438.0 + CARD_PITCH * n as f64 - scroll).filter(|t| *t >= 434.0 && t + CARD_H <= 1748.0).collect();
            let got = cards(&im, u, 0.0, h as f64).unwrap();
            assert_eq!(got.len(), want.len(), "{w}x{h} at {scroll}: {got:?}");
            assert!(got.iter().zip(&want).all(|(g, t)| (g.0 / k - t).abs() < 4.0), "{w}x{h} at {scroll}: {got:?}, {want:?}");
            assert!(!bp::past_top(&im, &got, u, 0.0, h as f64), "{w}x{h} at {scroll}");
        }
        // pulled down past its top: nothing but the list's ground above the first card
        for (pulled, past) in [(0.0, false), (20.0, false), (60.0, false), (130.0, true), (210.0, true)] {
            let im = screen((w, h), &TEAMS, -pulled);
            let got = cards(&im, u, 0.0, h as f64).unwrap();
            assert!((got[0].0 / k - 438.0 - pulled).abs() < 4.0, "{w}x{h} pulled by {pulled}: {got:?}");
            assert!(list_open(&im, u, 0.0, h as f64), "{w}x{h} pulled by {pulled}");
            assert_eq!(bp::past_top(&im, &got, u, 0.0, h as f64), past, "{w}x{h} pulled by {pulled}");
        }
    }
}

/// What the walk through the parties may click and what it never may: a party, the one that is open (blue), the one in use (with
/// a blue word below it), an empty one, and the last card, which sells another party.
#[test]
fn the_party_in_use_an_empty_one_and_the_card_that_sells_another_are_told_apart() {
    const GREY: [u8; 3] = [219, 224, 235];
    for (w, h) in [(3840, 2160), (2560, 1440), (1920, 1080), (1280, 720), (3440, 1440)] {
        let u = (w as f64).min(h as f64 * 16.0 / 9.0);
        let k = u / 3840.0;
        let page = |draw: &dyn Fn(&mut dyn FnMut((f64, f64, f64, f64), [u8; 3]))| {
            let mut im = Image::new(Mode::Rgb, w, h, &[120, 105, 118]);
            let mut put = |b: (f64, f64, f64, f64), c: [u8; 3]| fill(&mut im, (b.0 * k, b.1 * k, b.2 * k, b.3 * k), c);
            put((143.0, 405.0, 916.0, 1768.0), GROUND);
            draw(&mut put);
            im
        };
        let party = |put: &mut dyn FnMut((f64, f64, f64, f64), [u8; 3]), top: f64, c: [u8; 3], line: [u8; 3]| {
            put((168.0, top, 890.0, top + CARD_H), c);
            put((230.0, top + 84.0, 790.0, top + 88.0), line);
        };
        let empty = |put: &mut dyn FnMut((f64, f64, f64, f64), [u8; 3]), top: f64| {
            put((168.0, top, 890.0, top + CARD_H), GREY);
            let (x, y) = (527.0, top + CARD_H / 2.0);
            put((x - 48.0, y - 8.0, x + 48.0, y + 8.0), [180, 190, 210]);
            put((x - 8.0, y - 48.0, x + 8.0, y + 48.0), [180, 190, 210]);
        };
        // (its word below it: some upright strokes)
        let foot = |put: &mut dyn FnMut((f64, f64, f64, f64), [u8; 3]), top: f64| {
            put((168.0, top + CARD_H, 890.0, top + CARD_H + 52.0), [225, 238, 251]);
            (0..8).for_each(|i| put((450.0 + 20.0 * f64::from(i), top + CARD_H + 14.0, 456.0 + 20.0 * f64::from(i), top + CARD_H + 42.0), [70, 140, 215]));
        };
        // top, open, in use, a party
        type Told = (f64, bool, bool, Option<bool>);
        let told = |im: &Image| -> Vec<Told> {
            let all = cards(im, u, 0.0, h as f64).expect("cards one pitch apart");
            all.into_iter().map(|c| ((c.0 / k).round(), bp::is_open(im, c, u, 0.0), bp::in_use(im, c, u, 0.0), bp::has_party(im, c, u, 0.0))).collect()
        };
        let near = |seen: &[Told], want: &[(f64, bool, bool, bool)]| {
            assert!(seen.len() == want.len() && seen.iter().zip(want).all(|(s, w)| (s.0 - w.0).abs() <= 3.0 && (s.1, s.2, s.3) == (w.1, w.2, Some(w.3))), "{w}x{h}: {seen:?} {want:?}");
        };
        let first = page(&|put| {
            party(put, 441.0, [178, 212, 246], [164, 198, 231]);
            foot(put, 441.0);
            party(put, 441.0 + CARD_PITCH + 52.5, GREY, [173, 177, 191]);
            empty(put, 441.0 + 2.0 * CARD_PITCH + 52.5);
        });
        near(&told(&first), &[(441.0, true, true, true), (844.0, false, false, true), (1194.0, false, false, false)]);
        // (of the one in use only its last part is still in sight above the next one, or the blue word below it)
        for gone in [250.0, 290.0, 310.0, 330.0, 345.0, 360.0] {
            let under = page(&|put| {
                party(put, 441.0 - gone, [178, 212, 246], [164, 198, 231]);
                foot(put, 441.0 - gone);
                party(put, 441.0 - gone + CARD_PITCH + 52.5, GREY, [173, 177, 191]);
                put((143.0, 380.0, 916.0, 404.0), [120, 105, 118]);
                put((143.0, 0.0, 916.0, 404.0), [120, 105, 118]);
            });
            let all = cards(&under, u, 0.0, h as f64).unwrap();
            assert!(!bp::past_top(&under, &all, u, 0.0, h as f64), "{w}x{h}, scrolled by {gone}");
        }
        // an empty one is open, another one in use
        let other = page(&|put| {
            party(put, 500.0, GREY, [173, 177, 191]);
            foot(put, 500.0);
            put((168.0, 500.0 + CARD_PITCH + 52.5, 890.0, 500.0 + CARD_PITCH + 52.5 + CARD_H), [178, 212, 246]);
            let y = 500.0 + CARD_PITCH + 52.5 + CARD_H / 2.0;
            put((479.0, y - 8.0, 575.0, y + 8.0), [140, 172, 210]);
            put((519.0, y - 48.0, 535.0, y + 48.0), [140, 172, 210]);
        });
        near(&told(&other), &[(500.0, false, true, true), (903.0, true, false, false)]);
        // at the list's end: the last one is as light as the ground, within a thin line
        let last = page(&|put| {
            empty(put, 1422.0 - 2.0 * CARD_PITCH);
            empty(put, 1422.0 - CARD_PITCH);
            put((168.0, 1422.0, 890.0, 1422.0 + CARD_H), [219, 224, 235]);
            put((171.0, 1425.0, 887.0, 1419.0 + CARD_H), GROUND);
        });
        near(&told(&last), &[(721.0, false, false, false), (1072.0, false, false, false)]);
    }
}

#[test]
fn other_screens_are_not_the_list() {
    let open = |im: &Image| list_open(im, im.width as f64, 0.0, im.height as f64);
    for c in [[0, 0, 0], [255, 255, 255], [242, 245, 255], [219, 224, 234], [120, 105, 118]] {
        assert!(!open(&Image::new(Mode::Rgb, 1920, 1080, &c)), "{c:?}");
    }
    // a card of another height isn't read, cards at another step aren't the list
    let mut im = screen((1920, 1080), &TEAMS, 0.0);
    fill(&mut im, (72.0, 290.0, 457.0, 300.0), GROUND);
    let odd = cards(&im, 1920.0, 0.0, 1080.0);
    assert_eq!(odd.map(|c| c.len()), Some(2), "the cut card isn't one");
    let mut im = Image::new(Mode::Rgb, 1920, 1080, &GROUND);
    for n in 0..3 {
        fill(&mut im, (84.0, 220.0 + 200.0 * n as f64, 445.0, 220.0 + 200.0 * n as f64 + 161.5), [219, 224, 234]);
    }
    assert_eq!(cards(&im, 1920.0, 0.0, 1080.0), None, "whole cards, but not one pitch apart");
}

#[test]
fn the_parties_are_read_once_the_list_stands_still_and_more_as_it_goes_on() {
    for (w, h) in SIZES {
        let mut m = meter(&format!("battle-parties-{h}"), vec!["Alpha", "Beta", "Gamma", "Delta", "Beta"]);
        let who = |t: usize| TEAMS[t].map(|i| ANIIMO[i.unwrap()]);
        let want = |n: &[&str]| n.iter().enumerate().map(|(i, n)| party(n, who(i))).collect::<Vec<_>>();
        let t = scroll(&mut m, (w, h), &TEAMS, &[0.0; 4], NOW);
        assert!(m.parties.runs.is_empty(), "a moment first: it may be scrolled on at once");
        let t = scroll(&mut m, (w, h), &TEAMS, &[0.0; 8], t);
        assert_eq!(m.parties.runs, vec![want(&["Alpha", "Beta", "Gamma"])], "{w}x{h}");
        // two further down: the third is known already, the last two are new (one of them is called as another is)
        scroll(&mut m, (w, h), &TEAMS, &[700.0; 12], t);
        assert_eq!(m.parties.runs, vec![want(&["Alpha", "Beta", "Gamma", "Delta", "Beta"])], "{w}x{h}");
    }
}

/// Scrolled from one end to the other within a second and closed at once: every card that came by is read afterwards.
#[test]
fn nothing_is_missed_while_the_list_is_scrolled() {
    let names12 = vec!["P1", "P2", "P3", "P4", "P5", "P6", "P7", "P8", "P9", "P10", "P11", "P12"];
    // (the seventh and the tenth have the same four)
    let teams: Vec<[Option<usize>; 4]> = (0..12).map(|n| if n == 9 { 6 } else { n }).map(|n| [Some(n % 6), Some((n + 1 + n / 6) % 6), Some((n + 3) % 6), Some((n + 5 - n / 6) % 6)]).collect();
    let end = CARD_PITCH * 9.0 + 20.0;
    for (size, off) in SIZES.into_iter().zip([0.0, 0.3, 0.6, 0.9]) {
        let mut m = meter(&format!("battle-parties-fast-{}", size.1), names12.clone());
        // (over 6000 px of a 4K screen a second)
        let tops: Vec<f64> = (0..).map(|i| f64::from(i) * 611.0 + off).take_while(|t| *t < end).chain([end, end]).collect();
        let t = scroll(&mut m, size, &teams, &tops, NOW);
        assert!(m.parties.runs.is_empty(), "nothing is read while it moves");
        m.battle_parties_send(false, t);
        assert!(!bp::store_path(&m.env.data, "100200300").exists(), "and nothing kept before it is read");
        close(&mut m, t);
        assert_eq!(names(&m.parties.runs), std::slice::from_ref(&names12), "{size:?}");
        assert_eq!(m.parties.runs[0][9].places, m.parties.runs[0][6].places);
        m.battle_parties_send(false, t + 5.0);
        assert_eq!(bp::load(&bp::store_path(&m.env.data, "100200300")), m.parties.runs);
    }
    // so fast that no card is on two looks: what lies between isn't known, and isn't made up
    let mut m = meter("battle-parties-jump", vec!["P1", "P2", "P3", "P9", "P10", "P11"]);
    let t = scroll(&mut m, SIZES[2], &teams, &[0.0, CARD_PITCH * 8.0], NOW);
    close(&mut m, t);
    assert_eq!(names(&m.parties.runs), [["P1", "P2", "P3"], ["P9", "P10", "P11"]]);
}

#[test]
fn an_empty_place_stays_empty_once_it_was_seen_long_enough() {
    let mut m = meter("battle-parties-empty", vec!["Alpha", "Beta", "Gamma"]);
    let teams = [[Some(0), Some(1), None, Some(3)], TEAMS[1], [None; 4]];
    let size = (1920, 1080);
    let t = scroll(&mut m, size, &teams, &[0.0; 4], NOW);
    close(&mut m, t);
    assert_eq!(names(&m.parties.runs), [["Beta"]]);
    let t = scroll(&mut m, size, &teams, &[0.0; 14], NOW + 10.0);
    assert_eq!(names(&m.parties.runs), [["Alpha", "Beta", "Gamma"]]);
    let sent = bp::payload(&bp::list(&m.parties.runs)).json_dumps();
    assert_eq!(bp::list(&m.parties.runs).len(), 2, "a party without an Aniimo isn't sent: {sent}");
    assert!(sent.contains("\"\""), "{sent}");
    // kept on this PC once the list is closed, and read back
    close(&mut m, t);
    m.battle_parties_send(false, t + 5.0);
    let kept = bp::store_path(&m.env.data, "100200300");
    assert_eq!(bp::load(&kept), m.parties.runs);
    // deleted there ("Forget" in aLogs): the meter forgets it too, and starts with what it sees next
    std::fs::remove_file(&kept).unwrap();
    m.ocr = Box::new(FakeOcr(vec!["Other", "Beta", "Gamma"]));
    let t = scroll(&mut m, size, &TEAMS[..1], &[0.0], NOW + 30.0);
    close(&mut m, t);
    assert_eq!(names(&m.parties.runs), [["Other"]]);
}

#[test]
fn not_in_a_fight_and_not_for_an_unknown_account() {
    let mut m = meter("battle-parties-who", vec!["Alpha", "Beta", "Gamma"]);
    m.uid = None;
    m.read_screen(&mut NoFrames, &mut Quiet, &screen((1280, 720), &TEAMS, 0.0), NOW, &IndexMap::new());
    assert!(m.parties.runs.is_empty());
}

#[test]
fn looks_are_put_together_by_their_aniimo_and_order() {
    let (a, b, c, d) = (party("A", ["Leafy", "Turbo", "Glacy", "Hexxin"]), party("B", ["Turbo", "Leafy", "", ""]), party("C", ["Glacy", "", "", ""]), party("D", ["Hexxin", "Leafy", "", ""]));
    let mut runs = vec![];
    merge(&mut runs, vec![a.clone(), b.clone()]);
    // scrolled too fast: what lies between isn't known, until a look shows it
    merge(&mut runs, vec![d.clone()]);
    assert_eq!(names(&runs), [vec!["A", "B"], vec!["D"]]);
    merge(&mut runs, vec![b.clone(), c.clone(), d.clone()]);
    assert_eq!(names(&runs), [["A", "B", "C", "D"]]);
    // changed in the game, one renamed: the later look counts
    let (b2, c2) = (party("B", ["Glacy", "Leafy", "", ""]), party("New", ["Glacy", "", "", ""]));
    merge(&mut runs, vec![b2.clone(), c2.clone(), d.clone()]);
    assert_eq!(runs, vec![vec![a.clone(), b2.clone(), c2.clone(), d.clone()]]);
    // two parties of one name: told apart by their neighbours
    let mut runs = vec![];
    let (x, y) = (party("Same", ["Leafy", "", "", ""]), party("Same", ["Turbo", "", "", ""]));
    merge(&mut runs, vec![x.clone(), a.clone(), y.clone()]);
    merge(&mut runs, vec![a.clone(), party("Same", ["Glacy", "", "", ""])]);
    assert_eq!(runs, vec![vec![x, a, party("Same", ["Glacy", "", "", ""])]]);
    // never more than the game has: what this look showed stays
    let many = |from: usize, who: &'static str| (from..from + 10).map(|i| at_cp(&format!("Battle Party {i}"), [who, "", "", ""], i as i64 + 1)).collect::<Vec<_>>();
    let mut runs = vec![];
    merge(&mut runs, many(0, "Leafy"));
    merge(&mut runs, many(20, "Turbo"));
    assert_eq!((runs.len(), bp::list(&runs)[0].name.as_str()), (1, "Battle Party 20"));
}

/// The names are the player's: they can be changed, swapped and given twice at any time.
#[test]
fn a_renamed_party_is_still_the_same_one() {
    let three = || vec![at_cp("Fire", ["Leafy", "Turbo", "Glacy", "Hexxin"], 9000), at_cp("Water", ["Turbo", "Leafy", "Glacy", "Hexxin"], 8000), at_cp("Earth", ["Glacy", "Turbo", "Leafy", "Hexxin"], 7000)];
    let named = |n: [&str; 3]| three().into_iter().zip(n).map(|(p, n)| Party { name: n.into(), ..p }).collect::<Vec<_>>();
    for new in [["One", "Two", "Three"], ["Water", "Fire", "Earth"], ["Earth", "Fire", "Water"], ["Same", "Same", "Same"]] {
        let mut runs = vec![three()];
        merge(&mut runs, named(new));
        assert_eq!(runs, vec![named(new)]);
        // one alone could also be another party with the same four: that is known with a neighbour
        let mut runs = vec![three()];
        merge(&mut runs, named(new)[1..2].to_vec());
        merge(&mut runs, named(new)[1..].to_vec());
        assert_eq!(names(&runs), [["Fire", new[1], new[2]]]);
    }
    // the same four in two parties of the list: the neighbours say which one a look shows
    let list = [at_cp("Grass", ["Leafy", "Turbo", "Glacy", "Hexxin"], 9000), at_cp("Wind", ["Turbo", "Leafy", "Glacy", "Hexxin"], 8000), at_cp("Ice", ["Glacy", "Turbo", "Leafy", "Hexxin"], 7000),
        at_cp("Earth", ["Hexxin", "Turbo", "Leafy", "Glacy"], 6000), at_cp("Solo", ["Leafy", "Turbo", "Glacy", "Hexxin"], 9000), at_cp("Last", ["Glacy", "Hexxin", "Leafy", "Turbo"], 5000)];
    let mut runs = vec![list[..3].to_vec()];
    merge(&mut runs, list[3..].to_vec());
    assert_eq!(names(&runs), [vec!["Grass", "Wind", "Ice"], vec!["Earth", "Solo", "Last"]]);
    merge(&mut runs, list[1..4].to_vec());
    assert_eq!(runs, vec![list.to_vec()]);
    merge(&mut runs, list[4..5].to_vec());
    merge(&mut runs, list[3..].to_vec());
    assert_eq!(runs, vec![list.to_vec()]);
}

/// A place a look can't tell is only known from before while the party's CP says that nothing changed in it.
#[test]
fn a_place_not_told_is_kept_only_while_nothing_changed() {
    let whole = at_cp("B", ["Glacy", "Leafy", "Turbo", "Hexxin"], 8000);
    let after = |total: Option<i64>| {
        let mut runs = vec![vec![whole.clone()]];
        merge(&mut runs, vec![Party { total, ..party("B", ["Glacy", "?", "Turbo", "Hexxin"]) }]);
        assert_eq!(runs.iter().map(Vec::len).sum::<usize>(), 1, "{runs:?}");
        runs[0][0].places[1].clone()
    };
    assert_eq!(after(Some(8000)), Place::Known("Leafy · Basic Form".into()));
    assert_eq!((after(Some(8100)), after(None)), (Place::Unknown, Place::Unknown));
}

#[test]
fn each_ones_cp_goes_to_the_party_whose_card_says_their_sum() {
    let who = ["Leafy", "Turbo", "Glacy", "Hexxin"];
    let four = |cp: [i64; 4]| who.iter().zip(cp).map(|(w, c)| (Place::Known(format!("{w} · Basic Form")), Some(c))).collect::<Vec<_>>();
    let mut runs = vec![vec![at_cp("Fire", who, 9000), at_cp("Copy", who, 5000)], vec![at_cp("Other", ["Turbo", "Leafy", "Glacy", "Hexxin"], 9000)]];
    // (called as the other one by now: the sum says which it is)
    assert!(bp::team_open(&mut runs, &four([2000, 1000, 1500, 500]), "Fire"));
    assert_eq!((runs[0][0].cp.clone(), runs[0][1].cp.clone(), runs[1][0].cp.clone()), (None, Some(vec![Some(2000), Some(1000), Some(1500), Some(500)]), None));
    assert!(!bp::team_open(&mut runs, &four([2000, 1000, 1500, 500]), "Fire"), "nothing new");
    assert!(bp::has(&runs, "Turbo · Basic Form", 1000) && !bp::has(&runs, "Turbo · Basic Form", 2000) && !bp::has(&runs, "Leafy · Basic Form", 1000));
    // trained since the list was open: only where its Aniimo and its name leave no other
    assert!(!bp::team_open(&mut runs, &four([2100, 1000, 1500, 500]), ""));
    assert!(bp::team_open(&mut runs, &four([2100, 1000, 1500, 500]), "Copy"));
    assert_eq!((runs[0][1].total, runs[0][0].total, runs[0][0].cp.clone()), (Some(5100), Some(9000), None));
    // one of the four not clear: nothing
    let mut unsure = four([4000, 3000, 1500, 500]);
    unsure[1].0 = Place::Unknown;
    assert!(!bp::team_open(&mut runs, &unsure, "Fire"));
    // a place whose CP wasn't read isn't an empty one where the card shows somebody, known or not
    for there in [Place::Unknown, Place::Known("Turbo · Basic Form".into())] {
        let mut one = vec![vec![at_cp("Fire", who, 9000)]];
        one[0][0].places[1] = there;
        let mut three = four([4000, 3000, 1500, 500]);
        three[1] = (Place::Empty, None);
        assert!(!bp::team_open(&mut one, &three, "Fire"));
        one[0][0].places[1] = Place::Empty;
        assert!(bp::team_open(&mut one, &three, "Fire"));
    }
    // a card whose portrait didn't tell the form: the page does
    runs[0][0].places[1] = Place::Known("Turbo".into());
    assert!(bp::team_open(&mut runs, &four([4000, 3000, 1500, 500]), "Fire"));
    assert_eq!(runs[0][0].places[1], Place::Known("Turbo · Basic Form".into()));
    // the list read again: each one's CP stays while the card says the same
    merge(&mut runs, vec![at_cp("Renamed", who, 9000), at_cp("Copy", who, 5100)]);
    assert!(runs[0][0].name == "Renamed" && runs[0].iter().all(|p| p.cp.is_some()), "{runs:?}");
    merge(&mut runs, vec![at_cp("Renamed", who, 9050)]);
    assert!(runs[0][0].total == Some(9050) && runs[0][0].cp.is_none(), "{:?}", runs[0][0]);
    let sent = bp::payload(&bp::list(&runs)).json_dumps();
    assert!(sent.contains("[2100, 1000, 1500, 500]"), "{sent}");
}

/// A party whose four were clicked before the list was read: their builds give each one's CP, where only one choice of them
/// makes the card's sum.
#[test]
fn builds_clicked_before_the_list_was_read_find_their_party() {
    let who = ["Tempestra", "Tromber", "Dewple", "Tempelody"];
    let named = |n: &str| format!("{n} · Basic Form");
    let all: Vec<(String, i64)> = [("Tempestra", 4110), ("Tromber", 3290), ("Dewple", 2380), ("Tempelody", 2520), ("Hexxin", 3000)].map(|(n, cp)| (named(n), cp)).to_vec();
    let clicked = |more: &[(&str, i64)]| all.iter().cloned().chain(more.iter().map(|(n, cp)| (named(n), *cp))).collect::<Vec<_>>();
    let add = |runs: &mut Vec<bp::Run>, builds: &[(String, i64)]| bp::add_cps(runs, &builds.iter().map(|(n, cp)| (n.as_str(), *cp)).collect::<Vec<_>>());
    let water = || vec![vec![at_cp("Water", who, 12300)]];
    let mut runs = water();
    // (one card's portrait didn't tell the form)
    runs[0][0].places[2] = Place::Known("Dewple".into());
    assert!(add(&mut runs, &clicked(&[])) && !add(&mut runs, &clicked(&[])), "new once");
    assert_eq!((runs[0][0].cp.clone(), &runs[0][0].places), (Some(vec![Some(4110), Some(3290), Some(2380), Some(2520)]), &party("Water", who).places));
    // another copy of one of them changes nothing, one that makes the same sum in another way leaves it open
    let mut runs = water();
    assert!(add(&mut runs, &clicked(&[("Dewple", 2399)])));
    let mut runs = water();
    assert!(!add(&mut runs, &clicked(&[("Dewple", 2480), ("Tempelody", 2420)])) && runs == water(), "{runs:?}");
    // not their sum, one of the four not clicked, not told or no sum on the card: nothing
    for p in [at_cp("Water", who, 12301), at_cp("Water", ["Tempestra", "Tromber", "Dewple", "Glacy"], 12300), at_cp("Water", ["Tempestra", "Tromber", "Dewple", "?"], 12300), party("Water", who)] {
        let mut runs = vec![vec![p.clone()]];
        assert!(!add(&mut runs, &clicked(&[])) && runs[0][0] == p, "{p:?}");
    }
    // an empty place adds nothing
    let mut runs = vec![vec![at_cp("Two", ["Tempestra", "", "Dewple", ""], 6490)]];
    assert!(add(&mut runs, &clicked(&[])));
    assert_eq!(runs[0][0].cp, Some(vec![Some(4110), None, Some(2380), None]));
}

/// Cards without any Aniimo at the list's end: seen again and again, they never push out what is known.
#[test]
fn empty_parties_alone_change_nothing() {
    let known: bp::Run = (0..13).map(|i| at_cp(&format!("P{i}"), ["Glacy", "Leafy", "Turbo", "Hexxin"], 8000 + i)).collect();
    let mut runs = vec![known.clone()];
    let empty = |i: usize| party(&format!("Battle Party {i}"), [""; 4]);
    for _ in 0..5 {
        merge(&mut runs, vec![empty(14), empty(15), empty(16)]);
    }
    assert_eq!(runs, vec![known.clone()]);
    merge(&mut runs, vec![known[12].clone(), empty(14), empty(15)]);
    assert_eq!((runs.len(), runs[0].len()), (1, 15), "after one that is known they have their place");
}

/// The small pictures that tell a portrait read before from another: every head of the game against every other.
/// `ALOGS_ICONS=<aLogs data>\icons cargo test -p alogs-meter --release --test battle_parties -- --ignored --nocapture`
#[test]
#[ignore = "needs the game's icons"]
fn no_two_heads_look_the_same_when_small() {
    let ic = Icons::open(Path::new(&std::env::var("ALOGS_ICONS").expect("set ALOGS_ICONS"))).unwrap();
    let small: Vec<(String, Image)> = ic.heads.iter().map(|(k, (name, art))| {
        let mut im = Image::new(Mode::Rgb, 209, 209, &[240, 210, 235]);
        let art = art.resize(209, 209, Some(Filter::Bilinear));
        im.paste_mask(&art.convert(Mode::Rgb), 0, 0, Some(&art.split()[3]));
        (format!("{name} · {}", ic.head_forms.get(k).map_or("?", String::as_str)), bp::face(&im, (60.0, 55.0, 148.0, 147.0)))
    }).collect();
    let same: Vec<_> = (0..small.len()).flat_map(|i| (0..i).map(move |j| (i, j))).filter(|&(i, j)| small[i].0 != small[j].0 && bp::same_face(&small[i].1, &small[j].1))
        .map(|(i, j)| (small[i].0.clone(), small[j].0.clone())).collect();
    println!("{} heads, taken for each other: {same:?}", small.len());
    assert!(same.is_empty());
}

/// By hand, on a real screen with the list open (PNGs in a folder; private, never in the repository):
/// `ALOGS_ICONS=... ALOGS_FONT=... ALOGS_OCR=...ocr-helper.exe ALOGS_LIST_SHOTS=<folder> cargo test -p alogs-meter --release --test battle_parties -- --ignored --nocapture`
#[test]
#[ignore = "needs real screens, the game's icons and font, and the OCR helper"]
fn real_screens_with_the_list() {
    use alogs_reader::gamefont::{FONT_NAME, GameFont, KOREAN_FONT};
    let var = |k: &str| PathBuf::from(std::env::var(k).unwrap_or_else(|_| panic!("set {k}")));
    let mut ocr = alogs_reader::ocr::Ocr::new(&var("ALOGS_OCR")).expect("the OCR helper");
    let font = |n: &str| GameFont::load(&var("ALOGS_FONT"), None, n).ok();
    ocr.korean = Some(alogs_reader::hangul::KoreanNames::new(font(FONT_NAME), font(KOREAN_FONT)));
    ocr.cyrillic = font(FONT_NAME).and_then(alogs_reader::cyrillic::CyrillicNames::new);
    let mut m = meter("battle-parties-real", vec![]);
    m.ocr = Box::new(ocr);
    m.icons = Icons::open(&var("ALOGS_ICONS"));
    let mut shots: Vec<PathBuf> = std::fs::read_dir(var("ALOGS_LIST_SHOTS")).unwrap().flatten().map(|e| e.path()).collect();
    shots.sort();
    for (i, p) in shots.iter().enumerate() {
        let im = Image::open_png(p).unwrap().convert(Mode::Rgb);
        let (w, h) = (im.width as f64, im.height as f64);
        let u = w.min(h * 16.0 / 9.0);
        let t = std::time::Instant::now();
        let open = (0..1000).filter(|_| list_open(std::hint::black_box(&im), u, 0.0, h)).count() == 1000;
        let test = t.elapsed().as_secs_f64() * 1e3; // us each
        (m.parties, m.parties.runs) = (Default::default(), vec![]);
        let mut took = vec![];
        for look in 0..14 {
            let (t, now) = (std::time::Instant::now(), NOW + 10.0 * i as f64 + 0.1 * f64::from(look));
            m.battle_parties(&im, now, u, 0.0, h);
            let looked = t.elapsed().as_secs_f64() * 1e3;
            m.list_read(now);
            took.push((looked.round(), (t.elapsed().as_secs_f64() * 1e3 - looked).round()));
        }
        println!("{} open {open} (test {test:.1} us), looks {took:?} ms, {}", p.file_name().unwrap().to_string_lossy(), bp::payload(&bp::list(&m.parties.runs)).json_dumps());
    }
}
