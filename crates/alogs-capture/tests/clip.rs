//! The clip recorder (clip.rs) on made-up pictures: Windows' own H.264, no game and no shared capture.
#![cfg(windows)]

use alogs_capture::clip::{self, FPS};
use alogs_pil::{Image, Mode};
use std::sync::atomic::AtomicBool;

/// A picture with a moving pattern, so the encoder has work.
fn picture(w: usize, h: usize, k: usize) -> Image {
    let data = (0..w * h * 3).map(|i| ((i / 3 % w * 3 + i / 3 / w * 5 + k * 17) ^ (i % 3 * 60)) as u8).collect();
    Image::from_raw(Mode::Rgb, w, h, data)
}

#[test]
fn a_clip_is_an_mp4_of_the_pictures_it_was_given() {
    let dir = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("clip");
    let _ = std::fs::remove_dir_all(&dir);
    let path = dir.join("logs/screens/clip_1.mp4");
    let mut k = 0;
    let pictures: Vec<Image> = (0..8).map(|k| picture(961, 541, k)).collect();
    let t0 = std::time::Instant::now();
    let got = clip::record(&path, 1.6, &AtomicBool::new(false), || {
        k += 1;
        // no picture at first, then one a look, and one of another size
        (k > 2).then(|| (100.0 + k as f64 / f64::from(FPS), if k == 6 { picture(400, 300, k) } else { pictures[k % 8].clone() }))
    })
    .unwrap();
    eprintln!("{got:?}, {} KB, {:?}", std::fs::metadata(&path).unwrap().len() / 1024, t0.elapsed());
    // (a slow PC makes fewer of them in the same time)
    assert!((4..=(FPS * 17 / 10)).contains(&got.frames), "{got:?}");
    assert!((0.3..1.7).contains(&got.seconds));
    let mp4 = std::fs::read(&path).unwrap();
    assert_eq!(&mp4[4..8], b"ftyp");
    assert!(mp4.windows(4).any(|w| w == b"avc1"));
    assert_eq!(std::fs::read_dir(path.parent().unwrap()).unwrap().count(), 1, "no half clip left behind");
}

#[test]
fn no_picture_no_clip_and_stop_ends_it() {
    let path = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("clip-none/clip.mp4");
    assert!(clip::record(&path, 0.3, &AtomicBool::new(false), || None).is_err());
    assert!(!path.exists());
    let t0 = std::time::Instant::now();
    assert!(clip::record(&path, 30.0, &AtomicBool::new(true), || None).is_err());
    assert!(t0.elapsed().as_secs() < 2);
}

#[test]
fn every_screen_comes_out_at_least_1080p_class_and_at_most_2560_wide() {
    assert_eq!([(1920, 1080), (2560, 1440), (3840, 2160), (1280, 720), (3440, 1440)].map(|(w, h)| w / clip::shrink_for(w, h) as usize), [1920, 2560, 1920, 1280, 1720]);
    // 10 s fit the site's 10 MB a clip
    assert_eq!(clip::bitrate(1920, 1080), 6_220_800);
    assert_eq!([clip::bitrate(2560, 1440), clip::bitrate(1280, 720)], [8_000_000, 3_000_000]);
}

/// What recording costs (by hand: cargo test --release -p alogs-capture --test clip -- --ignored --nocapture).
#[test]
#[ignore]
fn cost_of_ten_seconds() {
    let path = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("clip-cost/clip.mp4");
    let pictures: Vec<Image> = (0..20).map(|k| picture(960, 540, k)).collect();
    let mut k = 0;
    let got = clip::record(&path, 10.0, &AtomicBool::new(false), || {
        k += 1;
        Some((k as f64 / f64::from(FPS), pictures[k % 20].clone()))
    })
    .unwrap();
    eprintln!("{got:?}, {} KB", std::fs::metadata(&path).unwrap().len() / 1024);
}
