//! Records the game for a while into a folder, to build and test a reader without the game: for the NPC Pathfinder
//! Challenges, of which no picture existed. Not part of aLogs, and it sends nothing.
//!
//!     cargo run --release -p alogs-capture --example duel_recorder -- <folder> [--minutes 15] [--log <file>]...
//!
//! It only reads the pictures and the boss kill sound the running aLogs app shares; the game isn't touched. Started a
//! second time with the same folder it stops the first. It also ends by itself after `--minutes`, or with the game.
//! In `<folder>/<date time>/`:
//!   video.mp4      30 pictures a second, a 4K screen halved to 1920 (playable even if the PC is switched off midway)
//!   times.csv      each picture of the video: its number, its own time (unix seconds)
//!   still_*.png    the whole screen as it is, every 10 s
//!   events.csv     time, what: game in front or not, a menu's or other gap in the pictures, the boss kill sound
//!   log_*          what each `--log` file (the game's, the meter's) gained meanwhile
//! These are private: a folder that git would take in is refused.

use alogs_capture::clip::{Shape, record_long, shrink_of_window};
use alogs_capture::{SharedAudio, SharedCapture, win};
use alogs_pil::{Image, Mode};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

const VIDEO: Shape = Shape { fps: 30, bits: Some(14_000_000), pieces: true };
const STILL_EVERY: f64 = 10.0;
const WHOLE: (f64, f64, f64, f64) = (0.0, 0.0, 1.0, 1.0);

fn now() -> f64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs_f64()
}

fn file(path: PathBuf) -> std::io::BufWriter<std::fs::File> {
    std::io::BufWriter::new(std::fs::File::create(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display())))
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let after = |name: &str| args.iter().enumerate().filter(|(_, a)| *a == name).filter_map(|(i, _)| args.get(i + 1).cloned()).collect::<Vec<_>>();
    let Some(root) = args.first().filter(|a| !a.starts_with("--")).map(PathBuf::from) else {
        println!("which folder? duel_recorder <folder> [--minutes 15] [--log <file>]...");
        std::process::exit(2);
    };
    let minutes: f64 = after("--minutes").first().and_then(|m| m.parse().ok()).unwrap_or(15.0);
    std::fs::create_dir_all(&root).expect("the folder");
    let git = |args: &[&str]| std::process::Command::new("git").arg("-C").arg(&root).args(args).output().is_ok_and(|o| o.status.success());
    if git(&["rev-parse"]) && !git(&["check-ignore", "-q", "a.png"]) {
        println!("not into a repository that doesn't ignore the folder: recordings are private");
        std::process::exit(2);
    }
    // a second start ends the first: "running" is written every second while one records, "stop" asks it to end
    let (running, stop_file) = (root.join("running"), root.join("stop"));
    if std::fs::metadata(&running).and_then(|m| m.modified()).is_ok_and(|t| t.elapsed().is_ok_and(|d| d.as_secs() < 5)) {
        std::fs::write(&stop_file, "").expect("the stop file");
        println!("The recording is being stopped.");
        std::thread::sleep(Duration::from_secs(3));
        return;
    }
    let _ = std::fs::remove_file(&stop_file);
    win::real_pixels();
    let Some(hwnd) = win::find_window("Aniimo") else {
        println!("The game isn't running.");
        std::thread::sleep(Duration::from_secs(5));
        std::process::exit(1);
    };
    std::fs::write(&running, now().to_string()).expect("the running file");
    let dir = root.join(format!("{:.0}", now()));
    std::fs::create_dir_all(&dir).expect("the recording's folder");
    let logs: Vec<(PathBuf, u64)> = after("--log").into_iter().map(PathBuf::from).map(|p| (p.clone(), std::fs::metadata(&p).map_or(0, |m| m.len()))).collect();
    println!("Recording into {}\nStart this again to stop it. It stops by itself after {minutes:.0} minutes.", dir.display());

    let stop = Arc::new(AtomicBool::new(false));
    let video = {
        let (stop, dir) = (stop.clone(), dir.clone());
        std::thread::spawn(move || {
            let shrink = shrink_of_window(win::client_rect(hwnd));
            let mut cap = SharedCapture::new(5);
            let mut times = file(dir.join("times.csv"));
            let mut n = 0;
            let done = record_long(VIDEO, &dir.join("video.mp4"), minutes * 60.0, &stop, || cap.read_area(hwnd, WHOLE, shrink).map(|im| (cap.picture_time, im)), |t| {
                let _ = writeln!(times, "{n},{t:.3}");
                if n % 30 == 0 {
                    let _ = times.flush();
                }
                n += 1;
            });
            stop.store(true, Ordering::Relaxed);
            done
        })
    };
    watch(hwnd, &dir, &stop, &stop_file, &running);
    let done = video.join().unwrap_or(Err("the recorder stopped".into()));
    for (i, (path, from)) in logs.iter().enumerate() {
        gained(path, *from, &dir.join(format!("log_{i}_{}", path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default())));
    }
    stills_to_png(&dir);
    let _ = std::fs::remove_file(&running);
    let _ = std::fs::remove_file(&stop_file);
    match done {
        Ok((frames, seconds)) => println!("Done: {frames} pictures, {seconds:.1} s, in {}", dir.display()),
        Err(e) => println!("No video: {e}"),
    }
    std::thread::sleep(Duration::from_secs(4));
}

/// Until the end: a still now and then, and the events.
fn watch(hwnd: usize, dir: &Path, stop: &AtomicBool, stop_file: &Path, running: &Path) {
    let mut signs = Instant::now();
    let mut events = file(dir.join("events.csv"));
    let mut say = |t: f64, what: &str| {
        let _ = writeln!(events, "{t:.3},{what}");
        let _ = events.flush();
    };
    let mut cap = SharedCapture::new(6);
    let mut audio = SharedAudio::default();
    let (mut front, mut cue, mut listening) = (None, None, None);
    let mut next_still = Instant::now();
    say(now(), &format!("start, window {:?}", win::client_rect(hwnd)));
    while !stop.load(Ordering::Relaxed) {
        let t = now();
        if stop_file.exists() || !win::is_window(hwnd) {
            say(t, "stop");
            stop.store(true, Ordering::Relaxed);
            break;
        }
        if signs.elapsed().as_secs() >= 1 {
            signs = Instant::now();
            let _ = std::fs::write(running, now().to_string());
        }
        let f = win::is_foreground(hwnd);
        if front.replace(f) != Some(f) {
            say(t, if f { "the game is in front" } else { "the game isn't in front" });
        }
        audio.want(t, 3.0);
        if audio.state() != listening {
            listening = audio.state();
            say(t, &format!("sound: {listening:?} (1 listening)"));
        }
        let c = audio.cue();
        if c.map(|c| c.0) != cue {
            if let (Some((n, at, score)), true) = (c, cue.is_some()) {
                say(at, &format!("boss kill sound {n}, match {score:.2}"));
            }
            cue = Some(c.map_or(0, |c| c.0));
        }
        if Instant::now() >= next_still {
            match cap.read_area(hwnd, WHOLE, 1) {
                Some(im) => {
                    // as it is for now: making a PNG costs a second of processor time, which waits for the end
                    let name = format!("still_{:.3}_{}x{}.rgb", cap.picture_time, im.width, im.height);
                    let _ = std::fs::write(dir.join(name), &im.data);
                    next_still = Instant::now() + Duration::from_secs_f64(STILL_EVERY);
                }
                None => next_still = Instant::now() + Duration::from_secs(1),
            }
        }
        std::thread::sleep(Duration::from_millis(100));
    }
}

/// What `path` gained since it was `from` long (the whole of it if it was started anew).
fn gained(path: &Path, from: u64, to: &Path) {
    let Ok(mut f) = std::fs::File::open(path) else { return };
    let long = f.metadata().map_or(0, |m| m.len());
    let _ = f.seek(SeekFrom::Start(if long < from { 0 } else { from }));
    let mut b = Vec::new();
    if f.read_to_end(&mut b).is_ok() {
        let _ = std::fs::write(to, b);
    }
}

fn stills_to_png(dir: &Path) {
    let raw: Vec<PathBuf> = std::fs::read_dir(dir).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e == "rgb")).collect();
    println!("Turning {} stills into pictures...", raw.len());
    for p in raw {
        let stem = p.file_stem().unwrap().to_string_lossy().into_owned();
        let Some((w, h)) = stem.rsplit('_').next().and_then(|s| s.split_once('x')).and_then(|(w, h)| Some((w.parse().ok()?, h.parse().ok()?))) else { continue };
        let Ok(data) = std::fs::read(&p) else { continue };
        let mut im = Image::new(Mode::Rgb, w, h, &[0, 0, 0]);
        if im.data.len() == data.len() {
            im.data = data;
            if im.save_png(&dir.join(format!("{stem}.png"))).is_ok() {
                let _ = std::fs::remove_file(&p);
            }
        }
    }
}
