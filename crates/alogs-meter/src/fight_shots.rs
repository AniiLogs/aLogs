//! Fight evidence for an Interlink run the meter followed and submits: up to twelve pictures of the fight and the fight's
//! own log, sent to the leaderboards as an update of the run (never in its first request), for the site's staff to
//! judge. Nothing is judged here, and there is no switch: it goes whenever the run is submitted.
//!
//! The pictures are whole-window looks of the meter's own capture: no new capture request, no second reader. The
//! fight's expected length (its time limit: 180 s, 240 s with Overtime) is split into twelve equal parts, and each part
//! keeps one picture: the look right after the largest rise of the team's damage seen in that part so far. A rise
//! larger than its part's best asks for the next look to be a whole-window look (a band or top-part look otherwise),
//! at most one such forced look a second; the meter reads that look's top part as usual (it is cropped to it). Whole,
//! because damage numbers spawn on the boss and float up: a top-part strip cut them off at its bottom edge. The kept
//! pictures stay in memory as RGB (halved when the source is wider than 1920 px) and are written as JPEGs once the
//! fight is over, off the loop.
//!
//! A Holo-Battle Sim run gets the same for each of its boss fights, with a fight length of 36 s split into six parts
//! of 6 s (SIM_PARTS: Sim fights last 6-60 s, and six a fight keeps four fights' pictures within SIM_MAX_SHOTS). The
//! run collects them (sim_stages.rs keeps them with its stage record, per character, across pauses and restarts): up
//! to SIM_MAX_SHOTS pictures in all, in fight order, and up to SIM_MAX_LOGS fight logs. They go in an update of the
//! sim_run of their own, after its first copy (Meter::send_sim_fights). Each level without a boss fight adds one picture
//! of its own (Meter::stages_picture), at most SIM_MAX_LEVEL_SHOTS.

use alogs_pil::{Image, Mode};
use alogs_pyval::{Value, dict};
use std::path::{Path, PathBuf};

/// An Interlink fight's expected length is split into this many parts, one picture each at most.
pub const PARTS: usize = 12;
/// A Holo-Battle Sim fight's (SIM_LIMIT_S) is split into this many.
pub const SIM_PARTS: usize = 6;
/// At most one forced whole-window look this often.
pub const FORCE_GAP_S: f64 = 1.0;
/// A picture wider than this is halved.
pub const SHOT_WIDTH: usize = 1920;
pub const SHOT_QUALITY: u8 = 80;
/// The fight's log is sent gzip-compressed, and only when that is at most this many bytes.
pub const FIGHT_LOG_MAX: usize = 400_000;
/// The time limit when the meter knows none.
pub const DEFAULT_LIMIT_S: f64 = 180.0;

/// A Holo-Battle Sim fight's expected length, split into SIM_PARTS parts.
pub const SIM_LIMIT_S: f64 = 36.0;
/// A Holo-Battle Sim run sends at most this many pictures (all its fights together) and this many fight logs.
pub const SIM_MAX_SHOTS: usize = 24;
pub const SIM_MAX_LOGS: usize = 6;
/// And at most this many pictures of levels without a boss fight, one a level.
pub const SIM_MAX_LEVEL_SHOTS: usize = 16;

/// One kept picture: its part (1..PARTS, 1..SIM_PARTS in a Sim fight), its time into the fight and the picture.
pub struct Shot {
    pub n: usize,
    pub t: f64,
    pub im: Image,
}

/// The picker's state during one fight.
#[derive(Default)]
pub struct ShotPicker {
    /// Collecting for this fight (an Interlink fight or a Holo-Battle Sim one, live, with submissions on).
    pub on: bool,
    /// A Holo-Battle Sim fight: its length is SIM_LIMIT_S whatever its timer reads, in SIM_PARTS parts.
    pub sim: bool,
    /// The fight's expected length as known at its start (its time limit: 240 s with Overtime, else 180 s).
    pub limit_s: f64,
    /// The largest rise seen in each part so far.
    best: [i64; PARTS],
    last_damage: Option<i64>,
    /// The part the next whole-window look is a picture for.
    want: Option<usize>,
    last_forced: Option<f64>,
    /// At most one per part, in the order they were taken.
    pub kept: Vec<Shot>,
    /// How many looks were made whole-window looks for a picture.
    pub forced: u64,
    /// Time spent copying pictures, in ms (for the fight's log line).
    pub copy_ms: f64,
}

/// Which of `parts` parts of the fight `elapsed` falls in (0-based), for a fight `limit_s` long.
pub fn part_of(elapsed: f64, limit_s: f64, parts: usize) -> usize {
    let limit = if limit_s > 0.0 { limit_s } else { DEFAULT_LIMIT_S };
    ((elapsed.max(0.0) / (limit / parts as f64)).floor() as usize).min(parts - 1)
}

/// A whole look as RGB, halved when wider than SHOT_WIDTH (4K becomes 1920x1080, 1440p 1280x720; 1080p stays as it
/// is). The halving is a 2x2 average.
pub fn shot_copy(im: &Image) -> Image {
    top_copy(im, im.height)
}

/// The top `rows` of a look as RGB, halved like shot_copy.
pub fn top_copy(im: &Image, rows: usize) -> Image {
    let rgb;
    let im = if im.mode == Mode::Rgb {
        im
    } else {
        rgb = im.convert(Mode::Rgb);
        &rgb
    };
    let (w, rows) = (im.width, rows.min(im.height));
    if w <= SHOT_WIDTH {
        return Image::from_raw(Mode::Rgb, w, rows, im.data[..w * rows * 3].to_vec());
    }
    let (ow, oh) = (w / 2, rows / 2);
    let stride = w * 3;
    let mut out = vec![0u8; ow * oh * 3];
    for (y, o) in out.chunks_exact_mut(ow * 3).enumerate() {
        let r0 = &im.data[2 * y * stride..(2 * y + 1) * stride];
        let r1 = &im.data[(2 * y + 1) * stride..(2 * y + 2) * stride];
        for x in 0..ow {
            for c in 0..3 {
                let i = 6 * x + c;
                o[3 * x + c] = ((u16::from(r0[i]) + u16::from(r0[i + 3]) + u16::from(r1[i]) + u16::from(r1[i + 3]) + 2) >> 2) as u8;
            }
        }
    }
    Image::from_raw(Mode::Rgb, ow, oh, out)
}

impl ShotPicker {
    /// A new fight: collecting or not.
    pub fn start(&mut self, on: bool) {
        *self = ShotPicker { on, ..Default::default() };
    }

    /// The parts this fight is split into.
    pub fn parts(&self) -> usize {
        if self.sim { SIM_PARTS } else { PARTS }
    }

    /// Should this look (a band or top-part look otherwise) be a whole-window look for a picture?
    pub fn force_due(&self, now: f64) -> bool {
        self.on && self.want.is_some() && self.last_forced.is_none_or(|t| now - t >= FORCE_GAP_S)
    }

    /// This look was made a whole-window look for a picture.
    pub fn forced_at(&mut self, now: f64) {
        self.last_forced = Some(now);
        self.forced += 1;
    }

    /// Is a picture wanted from the next whole-window look?
    pub fn wants(&self) -> Option<usize> {
        if self.on { self.want } else { None }
    }

    /// A whole-window look, `t` seconds into the fight: kept when a picture is wanted, in place of its part's earlier
    /// one.
    pub fn look(&mut self, im: &Image, t: f64) -> bool {
        let Some(part) = self.wants() else { return false };
        if im.height == 0 || im.width == 0 {
            return false;
        }
        self.want = None;
        let t0 = std::time::Instant::now();
        let shot = Shot { n: part + 1, t: alogs_pil::resample::round_digits(t, 1), im: shot_copy(im) };
        self.copy_ms += t0.elapsed().as_secs_f64() * 1000.0;
        self.kept.retain(|s| s.n != shot.n);
        self.kept.push(shot);
        true
    }

    /// The team's damage after a look, `elapsed` seconds into a fight `limit_s` long: a rise larger than its part's
    /// best asks for a picture from the next whole-window look. `counts`: false on a look whose damage jumped for another
    /// reason (a two-boss fight's hand-over), which only moves the baseline.
    pub fn damage(&mut self, damage: i64, elapsed: f64, limit_s: f64, counts: bool) {
        if !self.on {
            return;
        }
        let rise = self.last_damage.map_or(0, |d| damage - d);
        self.last_damage = Some(damage);
        if !counts || rise <= 0 {
            return;
        }
        let part = part_of(elapsed, limit_s, self.parts());
        if rise > self.best[part] {
            self.best[part] = rise;
            self.want = Some(part);
        }
    }

    /// The fight is over: its kept pictures by part, and the picker off.
    pub fn finish(&mut self) -> Vec<Shot> {
        let mut kept = std::mem::take(&mut self.kept);
        kept.sort_by_key(|s| s.n);
        self.on = false;
        self.want = None;
        kept
    }
}

/// A fight's evidence once the fight is over: what its summary records (`fight_shots`, `fight_log`).
#[derive(Clone, Debug)]
pub struct FightEvidence {
    pub csv_name: String,
    /// [{"n", "t", "file"}] (paths relative to the data folder).
    pub shots: Value,
    /// {"file", "rows"}: the compressed log to send and the CSV's data rows.
    pub log: Value,
}

/// The picture of part `n` of a fight, relative to the data folder.
pub fn shot_rel(csv_name: &str, n: usize) -> String {
    format!("logs/screens/fight_{csv_name}_{n}.jpg")
}

/// The fight's compressed log (a temporary copy, removed once sent), relative to the data folder.
pub fn log_rel(csv_name: &str) -> String {
    format!("logs/screens/fightlog_{csv_name}.csv.gz")
}

/// A Holo-Battle Sim level's own picture, relative to the data folder: named by when the level was read.
pub fn level_rel(level: i64, at: f64) -> String {
    format!("logs/screens/fight_simlevel_{}_{level}.jpg", at as i64)
}

/// A picture written as a JPEG (quality SHOT_QUALITY), off the meter's loop.
pub fn write_picture(path: &Path, im: &Image) -> std::io::Result<()> {
    write_whole(path, &crate::submit::jpeg(im, SHOT_QUALITY))
}

/// What the summary records of a finished fight's kept pictures and log.
pub fn evidence_of(csv_name: &str, shots: &[Shot], rows: u64) -> FightEvidence {
    let list = shots
        .iter()
        .map(|s| dict([("n", Value::Int(s.n as i64)), ("t", Value::Float(s.t)), ("file", Value::Str(shot_rel(csv_name, s.n)))]))
        .collect();
    FightEvidence {
        csv_name: csv_name.to_string(),
        shots: Value::List(list),
        log: dict([("file", Value::Str(log_rel(csv_name))), ("rows", Value::Int(rows as i64))]),
    }
}

/// A file written whole under its name (a reader never sees half of it).
fn write_whole(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    if let Some(d) = path.parent() {
        std::fs::create_dir_all(d)?;
    }
    let tmp = path.with_extension("tmp");
    std::fs::write(&tmp, bytes)?;
    std::fs::rename(&tmp, path)
}

/// gzip of a file's bytes as they are; None (with the reason) when it is missing or comes out over `max` bytes.
pub fn gzip_file(path: &Path, max: usize) -> Result<Vec<u8>, String> {
    use std::io::Write;
    let raw = std::fs::read(path).map_err(|e| format!("{} is missing ({e})", path.file_name().map_or(String::new(), |n| n.to_string_lossy().into_owned())))?;
    let mut enc = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
    enc.write_all(&raw).map_err(|e| e.to_string())?;
    let gz = enc.finish().map_err(|e| e.to_string())?;
    if gz.len() > max {
        return Err(format!("{} bytes compressed, over {max}", gz.len()));
    }
    Ok(gz)
}

/// After the fight, off the meter's loop: each kept picture as a JPEG (quality SHOT_QUALITY) and the fight's CSV
/// gzip-compressed beside them (skipped, with one line, when missing or over FIGHT_LOG_MAX).
pub fn write_evidence(data: &Path, csv_name: &str, shots: Vec<Shot>, csv: PathBuf) {
    write_evidence_of(data, csv_name, shots, Some(csv));
}

/// write_evidence, with the log left out when `csv` is None (a Holo-Battle Sim run that has its SIM_MAX_LOGS).
pub fn write_evidence_of(data: &Path, csv_name: &str, shots: Vec<Shot>, csv: Option<PathBuf>) {
    let t0 = std::time::Instant::now();
    let mut bytes = 0;
    for s in &shots {
        let jpg = crate::submit::jpeg(&s.im, SHOT_QUALITY);
        bytes += jpg.len();
        if let Err(e) = write_whole(&data.join(shot_rel(csv_name, s.n)), &jpg) {
            log::info!(target: "meter", "fight evidence: picture {} not kept: {e}", s.n);
        }
    }
    let log = match csv.as_deref().map(|c| gzip_file(c, FIGHT_LOG_MAX)) {
        None => "no log (the run has its fight logs)".into(),
        Some(Ok(gz)) => match write_whole(&data.join(log_rel(csv_name)), &gz) {
            Ok(()) => format!("its log {} KB compressed", gz.len() / 1024),
            Err(e) => format!("its log not kept: {e}"),
        },
        Some(Err(why)) => {
            log::info!(target: "meter", "fight evidence: the fight's log is not sent: {why}");
            "no log".into()
        }
    };
    log::info!(target: "meter", "fight evidence: {} pictures ({} KB) and {log}, written in {:.0} ms", shots.len(), bytes / 1024, t0.elapsed().as_secs_f64() * 1000.0);
}

/// A Holo-Battle Sim fight's kept evidence, as its stage record keeps it: its pictures (time into the fight, file) in
/// part order and its compressed log (file, the CSV's data rows). Paths relative to the data folder.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SimFightEv {
    pub shots: Vec<(f64, String)>,
    pub log: Option<(String, i64)>,
}

impl SimFightEv {
    pub fn files(&self) -> impl Iterator<Item = &String> {
        self.shots.iter().map(|s| &s.1).chain(self.log.as_ref().map(|l| &l.0))
    }
}

/// What a Holo-Battle Sim run's fight evidence sends: its pictures as (fight, t, file) and its logs as (fight, file,
/// rows), in fight order; `fight` is the fight's 1-based number in the run (the order of the fights in extra.stages).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SimEvidence {
    pub shots: Vec<(usize, f64, String)>,
    pub logs: Vec<(usize, String, i64)>,
    /// The levels without a boss fight: (level, seconds into it, file), in level order.
    pub levels: Vec<(i64, f64, String)>,
}

impl SimEvidence {
    pub fn is_empty(&self) -> bool {
        self.shots.is_empty() && self.logs.is_empty() && self.levels.is_empty()
    }

    pub fn files(&self) -> Vec<String> {
        self.pictures().chain(self.logs.iter().map(|l| l.1.clone())).collect()
    }

    /// Every picture in part order (fight1..): the fights', then the levels'.
    pub fn pictures(&self) -> impl Iterator<Item = String> + '_ {
        self.shots.iter().map(|s| s.2.clone()).chain(self.levels.iter().map(|l| l.2.clone()))
    }

    /// The follow-up's `extra.fightShots` [{n, t, fight}], a level's own picture [{n, t, level}], and `extra.fightLogs`
    /// [{n, fight, rows}]: n is the part's number (fight1.., fightlog1..).
    pub fn extra(&self) -> (Value, Value) {
        let shots = self
            .shots
            .iter()
            .enumerate()
            .map(|(i, (fight, t, _))| dict([("n", Value::Int(i as i64 + 1)), ("t", Value::Float(*t)), ("fight", Value::Int(*fight as i64))]))
            .chain(self.levels.iter().enumerate().map(|(i, (level, t, _))| {
                dict([("n", Value::Int((self.shots.len() + i) as i64 + 1)), ("t", Value::Float(*t)), ("level", Value::Int(*level))])
            }))
            .collect();
        let logs = self
            .logs
            .iter()
            .enumerate()
            .map(|(i, (fight, _, rows))| dict([("n", Value::Int(i as i64 + 1)), ("fight", Value::Int(*fight as i64)), ("rows", Value::Int(*rows))]))
            .collect();
        (Value::List(shots), Value::List(logs))
    }
}

/// Fight evidence files that aren't going to be sent, removed (unless Keep screenshots is on).
pub fn drop_files(data: &Path, files: &[String]) {
    if files.is_empty() || alogs_pyval::py_int(alogs_protocol::settings::load(data).get("capture").get("keep_hours")).unwrap_or(0) != 0 {
        return;
    }
    for f in files {
        let _ = std::fs::remove_file(data.join(f));
    }
}
