//! Only while the Display Case's list is being tested, to be taken out again: with Diagnostic mode on (General Settings › Performance ›
//! Diagnostics), what the last run through it saw stays on this PC, so that Send logs can carry it: its pages, what was told of them and
//! what was done. The game's menu, which has the player's name and UID on it, is never kept, nor is anything of the world.

use crate::lists::Act;
use crate::submit::jpeg;
use alogs_pil::{Filter, Image};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Sender, channel};

/// In the meter's logs; the app's report takes it from there.
const FOLDER: &str = "egg_case";
/// So many pictures at most, and no higher than this: the report has to have room for the logs too.
const MOST: usize = 30;
const HIGH: usize = 1080;
const QUALITY: u8 = 80;
/// A page is kept once; one of which something couldn't be told, so often, and so long apart when nothing was done about it.
const UNCLEAR: usize = 3;
const WAIT_S: f64 = 1.0;

/// What a look told.
pub struct Told {
    pub said: String,
    /// Something of it couldn't be told.
    pub unclear: bool,
    /// Which parts of the window may be kept: left, upper, right, lower edge, in px of it. None: no picture at all.
    pub parts: Vec<(f64, f64, f64, f64)>,
}

pub struct Kept {
    folder: PathBuf,
    began: f64,
    text: String,
    /// What was told last, since when, and when a picture was kept last.
    said: String,
    since: f64,
    at: f64,
    times: BTreeMap<String, usize>,
    pictures: usize,
    jobs: Sender<(Image, PathBuf)>,
}

impl Kept {
    /// What the run before left goes in any case.
    pub fn of(logs: &Path, diagnostic: bool, window: (usize, usize), now: f64) -> Option<Kept> {
        let folder = logs.join(FOLDER);
        let _ = std::fs::remove_dir_all(&folder);
        if !diagnostic || std::fs::create_dir_all(&folder).is_err() {
            return None;
        }
        let (jobs, todo) = channel::<(Image, PathBuf)>();
        std::thread::spawn(move || {
            for (im, path) in todo {
                let im = if im.height > HIGH { im.resize(im.width * HIGH / im.height, HIGH, Some(Filter::Box)) } else { im };
                let _ = std::fs::write(path, jpeg(&im, QUALITY));
            }
        });
        let text = format!("window {} x {}\n", window.0, window.1);
        Some(Kept { folder, began: now, text, said: String::new(), since: now, at: now, times: BTreeMap::new(), pictures: 0, jobs })
    }

    pub fn look(&mut self, im: &Image, told: Told, act: &Act, now: f64) {
        let (new, done) = (told.said != self.said, *act != Act::Wait);
        if new {
            (self.said, self.since) = (told.said.clone(), now);
        }
        let times = self.times.entry(told.said.clone()).or_default();
        let worth = done || told.unclear && now - self.since.max(self.at) >= WAIT_S;
        let keep = worth && !told.parts.is_empty() && *times < if told.unclear { UNCLEAR } else { 1 } && self.pictures < MOST;
        if !(new || done || keep) {
            return;
        }
        self.text += &format!("{:.2} {}", now - self.began, told.said);
        if done {
            self.text += &format!(" -> {act:.0?}");
        }
        if keep {
            (*times, self.pictures, self.at) = (*times + 1, self.pictures + 1, now);
            let mut only = Image::new(im.mode, im.width, im.height, &[0, 0, 0, 255][..im.bands()]);
            for (x0, y0, x1, y1) in told.parts {
                let (x0, y0) = (x0.max(0.0) as i64, y0.max(0.0) as i64);
                only.paste(&im.crop_i(x0, y0, x1.min(im.width as f64) as i64, y1.min(im.height as f64) as i64), x0, y0);
            }
            self.text += &format!(" (picture {:02})", self.pictures);
            let _ = self.jobs.send((only, self.folder.join(format!("{:02}.jpg", self.pictures))));
        }
        self.text.push('\n');
        let _ = std::fs::write(self.folder.join("steps.txt"), &self.text);
    }
}

impl Drop for Kept {
    fn drop(&mut self) {
        log::info!(target: "meter", "Display Case: {} pictures of it kept for a report (Diagnostic mode)", self.pictures);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alogs_pil::Mode;

    #[test]
    fn only_the_case_is_kept_and_only_with_diagnostic_mode_on() {
        let logs = std::env::temp_dir().join(format!("alogs-egg-case-{}", std::process::id()));
        let files = || {
            let mut all: Vec<String> = std::fs::read_dir(logs.join(FOLDER)).into_iter().flatten().flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect();
            all.sort();
            all
        };
        let im = Image::new(Mode::Rgb, 400, 200, &[200, 200, 200]);
        let told = |said: &str, unclear: bool, parts: &[(f64, f64, f64, f64)]| Told { said: said.into(), unclear, parts: parts.to_vec() };
        let (all, left) = ([(0.0, 0.0, 400.0, 200.0)], [(0.0, 0.0, 100.0, 200.0)]);
        let mut kept = Kept::of(&logs, true, im.size(), 10.0).expect("it is on");
        kept.look(&im, told("the game's menu", false, &[]), &Act::Click((1.0, 1.0)), 10.1);
        // nothing is done about it yet
        kept.look(&im, told("case S1", false, &all), &Act::Wait, 10.2);
        for i in 0..5 {
            kept.look(&im, told("case S1", false, &all), &Act::Click((1.0, 1.0)), 11.0 + f64::from(i));
        }
        // what can't be told: after a while, and a few times
        for i in 0..50 {
            kept.look(&im, told("nothing of it", true, &left), &Act::Wait, 20.0 + 0.2 * f64::from(i));
        }
        let text = std::fs::read_to_string(logs.join(FOLDER).join("steps.txt")).unwrap();
        assert_eq!(text.matches("picture").count(), 4, "{text}");
        assert!(text.contains("0.10 the game's menu -> Click") && !text.contains("menu -> Click((1, 1)) (picture"), "{text}");
        drop(kept);
        let until = std::time::Instant::now();
        while files().len() < 5 && until.elapsed().as_secs() < 5 {
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        assert_eq!(files(), ["01.jpg", "02.jpg", "03.jpg", "04.jpg", "steps.txt"]);
        std::thread::sleep(std::time::Duration::from_millis(50));
        let mut d = jpeg_decoder::Decoder::new(std::fs::File::open(logs.join(FOLDER).join("02.jpg")).unwrap());
        let px = d.decode().unwrap();
        assert!(px[(100 * 400 + 50) * 3] > 190 && px[(100 * 400 + 300) * 3] < 10, "the rest of it is black");
        // the next run with it off leaves nothing behind
        assert!(Kept::of(&logs, false, im.size(), 30.0).is_none() && files().is_empty());
        let _ = std::fs::remove_dir_all(&logs);
    }
}
