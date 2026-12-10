//! "Let aLogs reach the game": the elevated session's broker. When the game runs as administrator, Windows (UIPI)
//! keeps a normal aLogs from sending it keys and clicks and from hearing its keyboard: Sanctum Helper's hold key and
//! controller button and the meter's automation then do nothing. The app (which itself never runs elevated) asks
//! Windows once for administrator rights and starts this broker with them: `alogs-meter.exe --elevated-broker
//! --app-pid <pid> --data <folder> [--localappdata <folder>]`. The broker starts the meter and Sanctum Helper, which
//! are then elevated too (a child keeps its parent's rights), and stops them, as the app asks; it never starts anything
//! else.
//!
//! How the two sides talk, across the integrity boundary (an elevated process may open a normal one's objects; a
//! normal one may not write to an elevated one's):
//! - the app writes `<data>/elevated/request.json` (what should run, `Request`), the broker reads it every half second;
//! - the broker writes `<data>/elevated/state.json` (what runs, its pids); files in the data folder take the folder's
//!   permissions, so the app reads, writes and deletes what the elevated side wrote, as before;
//! - everything else stays as it was and works because the normal app creates it and the elevated side opens it: the
//!   meter's stop event, the shared capture and audio, the app's process (ALOGS_PARENT, `--parent`), the settings,
//!   status and notices files, Sanctum Helper's command files.
//!
//! The broker ends when the app asks (`end`: the game closed, or runs normally again), or when the app's process is
//! gone, stopping what it started: nothing stays elevated after the game session. A request can't name a program or
//! arguments of its own: the broker runs only its own exe (the meter) and Sanctum Helper from aLogs' plug-ins folder,
//! checked against the owner's signed list first, with arguments it builds itself and environment variables from a
//! fixed list.

use std::path::{Path, PathBuf};
use std::process::{Child, Command};
use std::time::{Duration, Instant};

/// The environment variables the app may hand the meter (ensure_meter's), and nothing else.
pub const METER_ENV: [&str; 6] = ["ALOGS_DATA", "ALOGS_STOP_EVENT", "ALOGS_PARENT", "ALOGS_VERSION", "ALOGS_DEV_ON", "ALOGS_DEV_PLUGINS"];
/// How long a meter told to stop may take to finish (its last record's send), as the app gives a normal one.
pub const METER_FINISH: Duration = Duration::from_secs(45);
/// How long Sanctum Helper may take to quit after the app's quit command.
pub const SANCTUM_FINISH: Duration = Duration::from_secs(3);
/// Sanctum Helper's exit code when a standalone copy runs: wait before trying again.
pub const SANCTUM_STANDALONE: i32 = 3;

/// What the app wants to run, as its request file says.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Request {
    /// When the app wrote it (ms since 1970).
    pub time: u64,
    pub end: bool,
    /// The meter's environment (only METER_ENV names), None: no meter.
    pub meter: Option<Vec<(String, String)>>,
    /// The meter's `--res` (a workspace build only: a folder with the meter's data files).
    pub meter_res: Option<PathBuf>,
    /// Sanctum Helper: (its `--assets` folder, `--dev`), None: not running.
    pub sanctum: Option<(Option<PathBuf>, bool)>,
}

/// The request file's JSON for the app's `app_pid`, checked: unknown environment names dropped, ALOGS_PARENT must be
/// the app's, a folder must exist. None when it isn't a request.
pub fn parse_request(j: &serde_json::Value, app_pid: u32) -> Option<Request> {
    let o = j.as_object()?;
    let dir = |v: Option<&serde_json::Value>| v.and_then(|v| v.as_str()).map(PathBuf::from).filter(|p| p.is_dir());
    let meter = o.get("meter").and_then(|m| m.as_object()).map(|m| {
        m.get("env").and_then(|e| e.as_object()).map_or_else(Vec::new, |e| {
            e.iter()
                .filter(|(k, _)| METER_ENV.contains(&k.as_str()))
                .filter_map(|(k, v)| v.as_str().map(|v| (k.clone(), v.to_string())))
                .filter(|(k, v)| k != "ALOGS_PARENT" || v.parse::<u32>().ok() == Some(app_pid))
                .collect()
        })
    });
    let meter_res = o.get("meter").and_then(|m| dir(m.get("res"))).filter(|p| p.join("boss_catalog.csv").is_file());
    let sanctum = o.get("sanctum").and_then(|s| s.as_object()).map(|s| (dir(s.get("assets")), s.get("dev").and_then(|d| d.as_bool()).unwrap_or(false)));
    Some(Request {
        time: o.get("time").and_then(|t| t.as_u64()).unwrap_or(0),
        end: o.get("end").and_then(|e| e.as_bool()).unwrap_or(false),
        meter,
        meter_res,
        sanctum,
    })
}

/// Why the broker should end now, if it should: the app's process gone, or the app asked.
pub fn end_reason(app_alive: bool, request: Option<&Request>) -> Option<&'static str> {
    if !app_alive {
        Some("the app is gone")
    } else if request.is_some_and(|r| r.end) {
        Some("the app asked (the game closed, or runs normally now)")
    } else {
        None
    }
}

/// Sanctum Helper as aLogs runs it: the copy in aLogs' plug-ins folder (`<localappdata>\aLogs\plugins\sanctum`, where
/// every plug-in lives since 10 Dec 2026), checked against the owner's signed approved list right before it is started
/// as administrator (alogs_plugins::installed: the list's signature with the key compiled in, the release zip's sha256,
/// every unpacked file). Never an unsigned or changed one. Err: why not.
pub fn sanctum_exe(localappdata: &Path) -> Result<PathBuf, String> {
    use alogs_plugins::installed;
    match installed::check(&installed::home(localappdata, "sanctum"), "sanctum", installed::OWNER_KEY) {
        Ok(Some((manifest, dir, _))) => manifest.exe.map(|e| dir.join(e)).filter(|p| p.is_file()).ok_or_else(|| "its exe is missing".to_string()),
        Ok(None) => Err("it isn't installed in the plug-ins folder".into()),
        Err(why) => Err(why.to_string()),
    }
}

fn now_ms() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64)
}

/// One program the broker runs.
#[derive(Default)]
struct Run {
    child: Option<Child>,
    /// Since when it has been unwanted while still running (it is finishing).
    stopping: Option<Instant>,
    /// No start before this (it just ended, or a standalone Sanctum Helper runs).
    next_start: Option<Instant>,
}

impl Run {
    fn running(&mut self) -> bool {
        match self.child.as_mut().map(|c| c.try_wait()) {
            Some(Ok(None)) => true,
            Some(_) => {
                self.child = None;
                self.stopping = None;
                false
            }
            None => false,
        }
    }

    fn pid(&self) -> Option<u32> {
        self.child.as_ref().map(Child::id)
    }

    /// Unwanted: given `finish` to end by itself (the app told it), then ended.
    fn wind_down(&mut self, finish: Duration, what: &str, log: &dyn Fn(&str)) {
        if !self.running() {
            return;
        }
        let since = *self.stopping.get_or_insert_with(Instant::now);
        if since.elapsed() >= finish
            && let Some(mut c) = self.child.take()
        {
            let _ = c.kill();
            let _ = c.wait();
            self.stopping = None;
            log(&format!("elevated: {what} still running {} s after it was told to stop: ended", finish.as_secs()));
        }
    }
}

/// The broker's loop (`--elevated-broker`); its exit code.
pub fn run_broker(app_pid: u32, data: &Path, localappdata: Option<&str>) -> i32 {
    let dir = data.join("elevated");
    let _ = std::fs::create_dir_all(&dir);
    let _ = std::fs::create_dir_all(data.join("logs"));
    let log_path = data.join("logs").join("meter.log");
    let log = |line: &str| {
        use std::io::Write;
        if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(&log_path) {
            let _ = writeln!(f, "{} INFO {line}", chrono::Local::now().format("%Y-%m-%d %H:%M:%S"));
        }
    };
    let me = std::env::current_exe().unwrap_or_default();
    log(&format!("elevated: broker started for app process {app_pid} (the meter and Sanctum Helper run with administrator rights from now on, for this game session)"));
    let (mut meter, mut sanctum) = (Run::default(), Run::default());
    let mut ending: Option<(Instant, &'static str)> = None;
    loop {
        let request = std::fs::read_to_string(dir.join("request.json"))
            .ok()
            .and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok())
            .and_then(|j| parse_request(&j, app_pid));
        if ending.is_none()
            && let Some(why) = end_reason(alogs_capture::win::process_alive(app_pid), request.as_ref())
        {
            log(&format!("elevated: ending ({why}): the meter and Sanctum Helper stop, and start normally again"));
            ending = Some((Instant::now(), why));
        }
        let want = if ending.is_some() { Request::default() } else { request.clone().unwrap_or_default() };
        // the meter
        match &want.meter {
            Some(env) if !meter.running() && meter.next_start.is_none_or(|t| Instant::now() >= t) => {
                let mut cmd = Command::new(&me);
                cmd.envs(env.iter().map(|(k, v)| (k.as_str(), v.as_str())));
                if let Some(res) = &want.meter_res {
                    cmd.arg("--res").arg(res);
                }
                if let Some(l) = localappdata {
                    cmd.env("LOCALAPPDATA", l);
                }
                no_window(&mut cmd);
                match cmd.spawn() {
                    Ok(c) => {
                        log(&format!("elevated: meter started (process {})", c.id()));
                        meter.child = Some(c);
                    }
                    Err(e) => log(&format!("elevated: meter could not start ({e})")),
                }
                meter.next_start = Some(Instant::now() + Duration::from_secs(5));
            }
            Some(_) => {
                meter.stopping = None;
            }
            None => meter.wind_down(METER_FINISH, "meter", &log),
        }
        // Sanctum Helper: one that ended says why first (a standalone copy runs: exit code 3, 15 s before the next try)
        if let Some(c) = sanctum.child.as_mut()
            && let Ok(Some(status)) = c.try_wait()
        {
            if status.code() == Some(SANCTUM_STANDALONE) {
                sanctum.next_start = Some(Instant::now() + Duration::from_secs(15));
                log("elevated: Sanctum Helper: another copy of it is running on its own; trying again in 15 s");
            } else if sanctum.stopping.is_none() {
                log(&format!("elevated: Sanctum Helper ended (exit code {:?})", status.code()));
            }
            sanctum.child = None;
            sanctum.stopping = None;
        }
        match &want.sanctum {
            Some((assets, dev)) if !sanctum.running() && sanctum.next_start.is_none_or(|t| Instant::now() >= t) => {
                let lad = localappdata.map(PathBuf::from).or_else(|| std::env::var_os("LOCALAPPDATA").map(PathBuf::from)).unwrap_or_default();
                match sanctum_exe(&lad) {
                    Ok(exe) => {
                        let mut cmd = Command::new(&exe);
                        cmd.args(["--hosted", "--parent", &app_pid.to_string()]);
                        if let Some(a) = assets {
                            cmd.arg("--assets").arg(a);
                        }
                        if *dev {
                            cmd.arg("--dev");
                        }
                        if let Some(d) = exe.parent() {
                            cmd.current_dir(d);
                        }
                        if let Some(l) = localappdata {
                            cmd.env("LOCALAPPDATA", l);
                        }
                        no_window(&mut cmd);
                        match cmd.spawn() {
                            Ok(c) => {
                                log(&format!("elevated: Sanctum Helper started (process {})", c.id()));
                                sanctum.child = Some(c);
                            }
                            Err(e) => log(&format!("elevated: Sanctum Helper could not start ({e})")),
                        }
                    }
                    Err(why) => {
                        log(&format!("elevated: Sanctum Helper not started ({why})"));
                        sanctum.next_start = Some(Instant::now() + Duration::from_secs(15));
                    }
                }
                sanctum.next_start = Some(Instant::now() + Duration::from_secs(5));
            }
            Some(_) => {
                sanctum.stopping = None;
            }
            None => sanctum.wind_down(SANCTUM_FINISH, "Sanctum Helper", &log),
        }
        let (m, s) = (meter.running(), sanctum.running());
        let state = serde_json::json!({
            "time": now_ms(),
            "pid": std::process::id(),
            "ending": ending.is_some(),
            "meter": {"running": m, "pid": meter.pid()},
            "sanctum": {"running": s, "pid": sanctum.pid()},
        });
        let tmp = dir.join("state.json.tmp");
        if std::fs::write(&tmp, state.to_string()).is_ok() {
            let _ = std::fs::rename(&tmp, dir.join("state.json"));
        }
        if let Some((since, _)) = ending
            && ((!m && !s) || since.elapsed() >= METER_FINISH + Duration::from_secs(5))
        {
            for r in [&mut meter, &mut sanctum] {
                if let Some(mut c) = r.child.take() {
                    let _ = c.kill();
                    let _ = c.wait();
                }
            }
            let _ = std::fs::remove_file(dir.join("state.json"));
            log("elevated: broker ended; nothing of aLogs runs with administrator rights now");
            return 0;
        }
        std::thread::sleep(Duration::from_millis(500));
    }
}

fn no_window(cmd: &mut Command) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000);
    }
    #[cfg(not(windows))]
    let _ = cmd;
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_request_names_no_program_and_only_known_variables() {
        let r = parse_request(
            &json!({"time": 5, "meter": {"env": {"ALOGS_DATA": "x", "ALOGS_PARENT": "42", "PATH": "evil", "COMSPEC": "evil"},
                "res": "C:/no/such/folder"}, "sanctum": {"assets": "C:/no/such", "dev": true}, "exe": "evil.exe"}),
            42,
        )
        .unwrap();
        assert_eq!(r.meter, Some(vec![("ALOGS_DATA".into(), "x".into()), ("ALOGS_PARENT".into(), "42".into())]));
        assert_eq!(r.meter_res, None);
        assert_eq!(r.sanctum, Some((None, true)));
        assert!(!r.end);
        // another process as the parent: dropped
        let r = parse_request(&json!({"meter": {"env": {"ALOGS_PARENT": "7"}}}), 42).unwrap();
        assert_eq!(r.meter, Some(vec![]));
        assert_eq!(parse_request(&json!([1, 2]), 42), None);
    }

    #[test]
    fn it_ends_with_the_app_or_when_asked() {
        let asked = Request { end: true, ..Default::default() };
        assert_eq!(end_reason(true, None), None);
        assert_eq!(end_reason(true, Some(&Request::default())), None);
        assert!(end_reason(true, Some(&asked)).is_some());
        assert!(end_reason(false, None).is_some());
    }
}
