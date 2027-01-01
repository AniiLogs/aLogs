//! Self-update. A minute after start and every 6 hours the app reads its update feed: GitHub's latest release
//! (releases/latest/download/latest.json) or the beta feed (the update-feed release's beta.json, which a release also
//! points at, so testers move on to it) when About › "Get beta updates" is on or this build is a beta itself (ahead
//! of the latest release). Checking always runs, so you're
//! always told about an update. With About › "Download updates automatically" on (the default) a newer build is
//! then downloaded in the background; off, it downloads when you choose to install it. The window shows the
//! download's progress.
//!
//! Nothing installs without a click: "Install now" closes aLogs (the meter saves first) and runs the installer with
//! only its progress bar (no pages, no questions), which opens aLogs again when done; "Next time aLogs opens"
//! installs it the same way at the next start, before anything else runs.
//!
//! Storage: the downloaded installer is one fixed file, %LOCALAPPDATA%\aLogs\update\aLogs-update.exe, with
//! update.json (its version and signature) next to it. A newer download overwrites it, and it's deleted once the
//! installed app is that version or newer, so updates can't pile up. Its signature is checked against the public key
//! in tauri.conf.json when it's downloaded and again right before it runs (the private key never leaves the PC that
//! publishes).
//!
//! Builds of one version are told apart by their RC number: each build carries it in build.json, and the feeds
//! give their version as "0.1.28+rc.9", so a beta updated in place (same version, newer RC) is still an update.
use serde_json::{json, Value};
use std::path::PathBuf;
use std::sync::Mutex;
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_updater::UpdaterExt;

const RELEASE_FEED: &str = "https://github.com/AniiLogs/aniilogs.github.io/releases/latest/download/latest.json";
const BETA_FEED: &str = "https://github.com/AniiLogs/aniilogs.github.io/releases/download/update-feed/beta.json";
const BUILD: &str = include_str!("../build.json");

/// The newer build the last check found (the download itself lives on disk, see update_dir).
#[derive(Default)]
pub struct Pending(Mutex<Option<tauri_plugin_updater::Update>>);

/// This build's RC number (0 for a build made without `cargo xtask build`).
pub fn build_rc() -> u64 {
    serde_json::from_str::<Value>(BUILD).ok().and_then(|v| v["rc"].as_u64()).unwrap_or(0)
}

/// This build's public beta number (B2: 2), 0 for a build from before betas were numbered.
pub fn build_beta() -> u64 {
    serde_json::from_str::<Value>(BUILD).ok().and_then(|v| v["beta"].as_u64()).unwrap_or(0)
}

/// What players call this build: "B2", "RC53" for one from before betas were numbered, nothing for a release build.
pub fn build_name() -> String {
    if serde_json::from_str::<Value>(BUILD).ok().and_then(|v| v["release"].as_bool()) == Some(true) {
        return String::new();
    }
    match (build_beta(), build_rc()) {
        (0, 0) => String::new(),
        (0, rc) => format!("RC{rc}"),
        (beta, _) => format!("B{beta}"),
    }
}

fn feed_rc(v: &semver::Version) -> u64 {
    v.build.as_str().strip_prefix("rc.").and_then(|n| n.parse().ok()).unwrap_or(0)
}

/// (major, minor, patch, rc) of a feed version ("0.1.28+rc.9").
fn rank(version: &str) -> Option<(u64, u64, u64, u64)> {
    let v = semver::Version::parse(version).ok()?;
    Some((v.major, v.minor, v.patch, feed_rc(&v)))
}

fn this_build(app: &AppHandle) -> (u64, u64, u64, u64) {
    let v = &app.package_info().version;
    (v.major, v.minor, v.patch, build_rc())
}

fn update_dir() -> PathBuf {
    let base = std::env::var("LOCALAPPDATA").unwrap_or_else(|_| ".".into());
    PathBuf::from(base).join(super::APP_DIR).join("update")
}

fn saved() -> Option<Value> {
    let info: Value = serde_json::from_str(&std::fs::read_to_string(update_dir().join("update.json")).ok()?).ok()?;
    update_dir().join("aLogs-update.exe").exists().then_some(info)
}

fn save_info(info: &Value) {
    let _ = std::fs::write(update_dir().join("update.json"), serde_json::to_string_pretty(info).unwrap_or_default());
}

fn auto_download() -> bool {
    super::read_settings().pointer("/app/auto_download").and_then(Value::as_bool).unwrap_or(true)
}

/// The installer on disk, checked against the public key in tauri.conf.json (minisign, like the updater itself).
fn verified(app: &AppHandle, info: &Value) -> Result<Vec<u8>, String> {
    use base64::Engine;
    let b64 = |s: &str| -> Result<String, String> {
        let bytes = base64::engine::general_purpose::STANDARD.decode(s).map_err(|e| e.to_string())?;
        String::from_utf8(bytes).map_err(|e| e.to_string())
    };
    let pubkey = app.config().plugins.0.get("updater").and_then(|u| u["pubkey"].as_str()).ok_or_else(|| alogs_i18n::t("updater.error.no_key"))?;
    let key = minisign_verify::PublicKey::decode(&b64(pubkey)?).map_err(|e| e.to_string())?;
    let sig = minisign_verify::Signature::decode(&b64(info["signature"].as_str().unwrap_or(""))?).map_err(|e| e.to_string())?;
    let data = std::fs::read(update_dir().join("aLogs-update.exe")).map_err(|e| e.to_string())?;
    key.verify(&data, &sig, true).map_err(|_| alogs_i18n::t("updater.error.signature"))?;
    Ok(data)
}

/// Which beta an update is (B3), None for a release: as the feed said when it was found, else as it was kept with the
/// download (aLogs started again and the feed isn't read yet), so a beta is never named like a release.
fn beta_of(version: &str, found: Option<u64>, disk: Option<&Value>) -> Option<u64> {
    let kept = disk.filter(|d| d["version"].as_str() == Some(version)).and_then(|d| d["beta"].as_u64());
    found.or(kept).filter(|&beta| beta > 0)
}

/// What the window shows about the update found, if any.
fn describe(app: &AppHandle) -> Option<Value> {
    // the feed also says which beta it is (B3), for the sidebar
    let found_beta = app.state::<Pending>().0.lock().unwrap().as_ref().and_then(|u| u.raw_json["beta"].as_u64());
    let found = app.state::<Pending>().0.lock().unwrap().as_ref().map(|u| u.version.clone());
    let disk = saved();
    let version = found.or_else(|| disk.as_ref().and_then(|d| d["version"].as_str().map(String::from)))?;
    let r = rank(&version)?;
    let on_disk = disk.as_ref().is_some_and(|d| d["version"].as_str() == Some(version.as_str()));
    Some(json!({
        "version": format!("{}.{}.{}", r.0, r.1, r.2), "beta": beta_of(&version, found_beta, disk.as_ref()), "downloaded": on_disk,
        "next_start": on_disk && disk.as_ref().is_some_and(|d| d["next_start"].as_bool() == Some(true)),
    }))
}

/// Downloads the update found into the one fixed file (replacing an older one), with progress for the window.
async fn download(app: &AppHandle) -> Result<(), String> {
    let pending = app.state::<Pending>().0.lock().unwrap().clone();
    let Some(update) = pending else {
        // nothing found this session (offline, or the first check hasn't run): a newer one already downloaded is fine
        let newer_on_disk = saved().and_then(|d| d["version"].as_str().and_then(rank)).is_some_and(|r| r > this_build(app));
        return if newer_on_disk { Ok(()) } else { Err(alogs_i18n::t("updater.error.none_found")) };
    };
    if saved().is_some_and(|d| d["version"].as_str() == Some(update.version.as_str())) {
        return Ok(());
    }
    let progress = app.clone();
    let mut waits = RETRY_WAITS_S.iter();
    let bytes = loop {
        let (mut done, mut shown) = (0u64, -1i64);
        let got = update
            .download(
                |chunk, total| {
                    done += chunk as u64;
                    let pct = total.map_or(-1, |t| (done * 100 / t.max(1)) as i64);
                    if pct != shown {
                        shown = pct;
                        let _ = progress.emit("update-progress", json!({ "done": done, "total": total, "percent": pct }));
                    }
                },
                || {},
            )
            .await;
        match (got, waits.next()) {
            (Ok(bytes), _) => break bytes,                    // the updater checked its signature here
            (Err(_), Some(wait)) => wait_s(*wait).await,
            (Err(e), None) => return Err(alogs_i18n::tf("updater.error.download_failed", &[("error", &e)])),
        }
    };
    std::fs::create_dir_all(update_dir()).map_err(|e| e.to_string())?;
    let part = update_dir().join("aLogs-update.exe.part");
    std::fs::write(&part, &bytes).map_err(|e| e.to_string())?;
    std::fs::rename(&part, update_dir().join("aLogs-update.exe")).map_err(|e| e.to_string())?;
    // the beta number (B4) goes with it: the updating window says which beta it's installing, not just "0.1.36"
    save_info(&json!({ "version": update.version, "signature": update.signature, "beta": update.raw_json["beta"],
                       "next_start": false }));
    Ok(())
}

/// Waits between tries of a feed or a download: a passing server error shouldn't fail the whole check.
const RETRY_WAITS_S: [u64; 2] = [3, 10];

async fn wait_s(seconds: u64) {
    let _ = tauri::async_runtime::spawn_blocking(move || std::thread::sleep(std::time::Duration::from_secs(seconds))).await;
}

/// Whether to read the beta feed. A release build whose release feed failed stays away from it: not knowing the
/// release is no reason to offer a player a beta they didn't ask for.
fn use_beta_feed(opted_in: bool, beta_build: bool, release_failed: bool, ahead: bool) -> bool {
    opted_in || if release_failed { beta_build } else { ahead }
}

async fn read_feed_retrying(app: &AppHandle, url: &str) -> Result<(Option<tauri_plugin_updater::Update>, Option<(u64, u64, u64, u64)>), String> {
    let mut result = read_feed(app, url).await;
    for wait in RETRY_WAITS_S {
        if result.is_ok() {
            break;
        }
        wait_s(wait).await;
        result = read_feed(app, url).await;
    }
    result
}

/// One feed: the build it offers if that's newer than this one (None when it isn't, or when the feed isn't published
/// yet), and the version the feed gives either way.
async fn read_feed(app: &AppHandle, url: &str) -> Result<(Option<tauri_plugin_updater::Update>, Option<(u64, u64, u64, u64)>), String> {
    // (the library's error is English: a sentence in aLogs' language, with it as the detail)
    let failed = |e: &dyn std::fmt::Display| alogs_i18n::tf("updater.error.check_failed", &[("error", e)]);
    let have = this_build(app);
    let offered = std::sync::Arc::new(Mutex::new(None));
    let seen = offered.clone();
    let updater = app
        .updater_builder()
        .endpoints(vec![url.parse().map_err(|e: url::ParseError| failed(&e))?])
        .map_err(|e| failed(&e))?
        .version_comparator(move |_, remote| {
            let r = rank(&remote.version.to_string());
            *seen.lock().unwrap() = r;
            r.is_some_and(|r| r > have)
        })
        .build()
        .map_err(|e| failed(&e))?;
    let found = match updater.check().await {
        Ok(found) => found,
        Err(tauri_plugin_updater::Error::ReleaseNotFound) => None,   // not published yet: nothing to update to
        Err(e) => return Err(failed(&e)),
    };
    let version = *offered.lock().unwrap();
    Ok((found, version))
}

/// Looks for a newer build, and downloads it when that's allowed. Returns what the window shows, or None when this
/// is the newest. Betas come with About › "Get beta updates", and also whenever this build is ahead of the latest
/// release (a beta installed by hand, or before any release has self-update): a beta tester keeps getting betas
/// until the release catches up, then follows releases.
pub async fn check(app: &AppHandle) -> Result<Option<Value>, String> {
    let opted_in = super::read_settings().pointer("/app/beta_updates").and_then(Value::as_bool).unwrap_or(false);
    // one feed failing doesn't stop the other: on 8 Nov GitHub answered 504 for a while and a failed release feed hid
    // the beta from testers
    let (from_release, release, release_failed) = match read_feed_retrying(app, RELEASE_FEED).await {
        Ok((found, version)) => (found, version, None),
        Err(e) => (None, None, Some(e)),
    };
    let ahead = release.map_or(true, |r| this_build(app) > r);
    let beta_build = build_beta() > 0 || build_rc() > 0;
    let found = if use_beta_feed(opted_in, beta_build, release_failed.is_some(), ahead) {
        match read_feed_retrying(app, BETA_FEED).await {
            Ok((from_beta, beta)) => {
                if beta.is_some() && beta >= release { from_beta } else { from_release.or(from_beta) }
            }
            Err(e) if from_release.is_none() => return Err(e),   // nothing to offer, and the player should know why
            Err(_) => from_release,
        }
    } else if let Some(e) = release_failed {
        return Err(e);
    } else {
        from_release
    };
    *app.state::<Pending>().0.lock().unwrap() = found.clone();
    if found.is_none() {
        return Ok(describe(app));                        // a download kept for "next time" still counts
    }
    if auto_download() {
        // a failed background download doesn't hide the update: it's still offered, and "Install now" tries again
        if let Err(e) = download(app).await {
            eprintln!("update download: {e}");
        }
    }
    let info = describe(app);
    let _ = app.emit("update-ready", info.clone());
    Ok(info)
}

/// Installs the downloaded update the way Discord does: aLogs closes into a small "Updating aLogs" window (a copy of
/// this program, outside the install folder so it can be replaced, named so the installer's "is aLogs running?"
/// check doesn't stop it), which runs the installer silently (/S, no Windows installer pages), as an update
/// (/UPDATE) that opens aLogs again when it's done (/R). The meter saves first. Without the copy, the installer's
/// own progress window as before (/P).
fn run_installer(app: &AppHandle) -> Result<(), String> {
    use std::os::windows::process::CommandExt;
    let info = saved().ok_or_else(|| alogs_i18n::t("updater.error.not_downloaded"))?;
    verified(app, &info)?;
    app.state::<super::Meter>().quitting.store(true, std::sync::atomic::Ordering::SeqCst);
    for (_, window) in app.webview_windows() {
        let _ = window.hide();
    }
    super::signal_meter_stop(true);
    let installer = update_dir().join("aLogs-update.exe");
    // "0.1.36 B8", not the feed's "0.1.36+rc.8 B8" (the window dropped the "+": "0.1.36rc.8 B8")
    let version = info["version"].as_str().unwrap_or("").split('+').next().unwrap_or("");
    let label = match info["beta"].as_u64() {
        Some(b) => format!("{version} B{b}"),
        None => version.to_string(),
    };
    let splash = splash_copy();
    let started = match &splash {
        Some(exe) => std::process::Command::new(exe)
            .arg("--update-splash").arg(&installer).arg(&label).args(std::env::current_exe().ok())
            .creation_flags(0x0000_0008)                 // DETACHED_PROCESS: it outlives aLogs
            .spawn(),
        None => std::process::Command::new(&installer)
            .args(["/P", "/UPDATE", "/R"])
            .creation_flags(0x0000_0008)
            .spawn(),
    };
    started.map_err(|e| alogs_i18n::tf("updater.error.start_failed", &[("error", &e)]))?;
    std::process::exit(0);
}

/// This program copied to %TEMP%\aLogs-updating\aLogs-updating.exe for the updating window (None if it can't be).
fn splash_copy() -> Option<PathBuf> {
    let dir = std::env::temp_dir().join("aLogs-updating");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).ok()?;
    let exe = dir.join("aLogs-updating.exe");
    std::fs::copy(std::env::current_exe().ok()?, &exe).ok()?;
    Some(exe)
}

/// The updating window (main.rs --update-splash <installer> <label> <installed aLogs>): shown at once, the installer runs silently
/// behind it, then it says "Starting aLogs…" while the installer opens the new aLogs, and closes. It stays up at least
/// 2.5 s so it never just flickers. If the installer fails, it says so and opens the installed aLogs as it was.
pub fn splash(context: tauri::Context<tauri::Wry>, args: Vec<String>) {
    let installer = args.first().cloned().unwrap_or_default();
    let label = args.get(1).cloned().unwrap_or_default();
    let installed = args.get(2).map(PathBuf::from);
    alogs_i18n::set_language(alogs_i18n::from_settings(&super::read_settings()));   // aLogs' language, for the title
    let result = tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![crate::languages::i18n_catalogue])   // the window's text (i18n.js)
        .setup(move |app| {
            let to: String = label.chars().filter(|c| c.is_ascii_alphanumeric() || *c == '.' || *c == ' ').collect();
            let url = format!("updating.html?to={}", to.replace(' ', "%20"));
            tauri::WebviewWindowBuilder::new(app, "updating", tauri::WebviewUrl::App(url.into()))
                .title(alogs_i18n::t("updater.updating.title"))
                // its own WebView2 folder: sharing aLogs' (still open, or closing) put this window inside the other
                // aLogs' browser, where it went white and Install did nothing
                .data_directory(std::env::temp_dir().join("aLogs-updating").join("webview"))
                .inner_size(340.0, 400.0)
                .resizable(false)
                .decorations(false)
                .transparent(false)
                .center()
                .always_on_top(true)
                .build()?;
            let handle = app.handle().clone();
            // Never left behind: this window is a whole copy of aLogs with its own WebView2 and an endless loader, and
            // it only closed once the installer returned; an installer that never did left it running for good,
            // unseen in the meter's numbers (14 Nov lag report). 5 minutes is far past any update (seconds).
            let watchdog = handle.clone();
            std::thread::spawn(move || {
                std::thread::sleep(std::time::Duration::from_secs(300));
                eprintln!("updating window: still open after 5 minutes, closing");
                watchdog.exit(0);
            });
            let installed = installed.clone();
            let installer = installer.clone();
            std::thread::spawn(move || {
                let started = std::time::Instant::now();
                std::thread::sleep(std::time::Duration::from_millis(400));     // the window draws first
                let _ = handle.emit("update-step", "installing");
                // aLogs, the meter and Sanctum Helper all closed first: a silent installer can't ask "file in use,
                // retry?" the way the installer window could, it would just fail (at most 20 s, then it tries anyway)
                if let Some(dir) = installed.as_ref().and_then(|e| e.parent()) {
                    let files = closed_before_update(dir);
                    let until = std::time::Instant::now() + std::time::Duration::from_secs(20);
                    // a running program's file can't be opened for writing (nothing is written: it's only opened)
                    while files.iter().any(|f| f.exists() && std::fs::OpenOptions::new().write(true).open(f).is_err())
                        && std::time::Instant::now() < until {
                        std::thread::sleep(std::time::Duration::from_millis(200));
                    }
                }
                let ok = std::process::Command::new(&installer)
                    .args(["/S", "/UPDATE", "/R"])
                    .status()
                    .is_ok_and(|s| s.success());
                let _ = handle.emit("update-step", if ok { "starting" } else { "failed" });
                let shown = started.elapsed().as_millis() as u64;
                let wait = if ok { 2500u64.saturating_sub(shown).max(1200) } else { 6000 };
                std::thread::sleep(std::time::Duration::from_millis(wait));
                if !ok {
                    if let Some(exe) = &installed {
                        let _ = std::process::Command::new(exe).spawn();       // aLogs as it was
                    }
                }
                handle.exit(0);
            });
            Ok(())
        })
        .run(context);
    if let Err(e) = result {
        eprintln!("updating window: {e}");
        let _ = std::process::Command::new(&args.first().cloned().unwrap_or_default()).args(["/P", "/UPDATE", "/R"]).spawn();
    }
}

/// At start, before the meter or the window: removes an update that's installed now, and installs one that was set
/// for "next time aLogs opens". Also clears the updater's own temporary copies.
pub fn at_start(app: &AppHandle) {
    std::thread::spawn(clean_installer_copies);
    let Some(info) = saved() else {
        let _ = std::fs::remove_dir_all(update_dir());   // half a download, or nothing
        return;
    };
    let newer = info["version"].as_str().and_then(rank).is_some_and(|r| r > this_build(app));
    if !newer {
        let _ = std::fs::remove_dir_all(update_dir());   // installed (or older): the copy isn't needed any more
    } else if info["next_start"].as_bool() == Some(true) {
        let mut once = info.clone();
        once["next_start"] = json!(false);               // tried once: if the installer fails, aLogs still opens next time
        save_info(&once);
        if let Err(e) = run_installer(app) {
            eprintln!("update at start: {e}");
        }
    }
}

/// Installer copies the updater plugin itself may leave in %TEMP% (aLogs-<version>-updater-*), and the updating
/// and installing windows' copies of aLogs (aLogs-updating, aLogs-installing): gone after 10 minutes.
fn clean_installer_copies() {
    let cutoff = std::time::SystemTime::now() - std::time::Duration::from_secs(600);
    let Ok(entries) = std::fs::read_dir(std::env::temp_dir()) else { return };
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        let old = entry.metadata().and_then(|m| m.modified()).map_or(false, |t| t < cutoff);
        if (name == "aLogs-updating" || name == "aLogs-installing" || name.starts_with("aLogs-") && name.contains("-updater-")) && entry.path().is_dir() && old {
            let _ = std::fs::remove_dir_all(entry.path());
        }
    }
}

/// The longest the timed check is put off for a fight: it then runs whatever the meter says.
const FIGHT_WAIT_MAX_S: u64 = 20 * 60;

/// The timed check (and the download it may start: the whole installer, fetched and
/// written to disk) waits while the meter says a fight is on, looking again every 5 s, for FIGHT_WAIT_MAX_S at most.
/// Only the timed check comes through here: Check for updates and the install buttons never wait. app.log says when a wait starts and how long it lasted.
///
/// Not covered: a fight that starts while a download is already under way.
fn wait_out_a_fight() {
    let mut wait = crate::FightWait::new();
    loop {
        let began = wait.waiting();
        let (hold, ended) = wait.ask(true, crate::fight_on(), crate::steady_secs(), FIGHT_WAIT_MAX_S);
        if let Some(secs) = ended {
            crate::app_log(&format!("update check put off {secs} s for a fight{}", if secs >= FIGHT_WAIT_MAX_S { " (the longest it waits)" } else { "" }));
        }
        if !hold {
            return;
        }
        if !began {
            crate::app_log("update check waiting: a fight is on");
        }
        std::thread::sleep(std::time::Duration::from_secs(5));
    }
}

/// Starts the checks: a minute after start (the meter and window come first), then every 30 minutes (was 6 hours:
/// aLogs left open all day didn't notice a beta published that afternoon).
pub fn start(app: &AppHandle) {
    let app = app.clone();
    std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_secs(60));
        loop {
            wait_out_a_fight();
            if let Err(e) = tauri::async_runtime::block_on(check(&app)) {
                eprintln!("update check: {e}");
            }
            std::thread::sleep(std::time::Duration::from_secs(30 * 60));
        }
    });
}

/// This build's RC number (log reports and test results: every build, counting up).
#[tauri::command]
pub fn build_number() -> u64 {
    build_rc()
}

/// This build's name for About ("0.1.28 · B2"), so everyone can tell exactly which build they're on.
#[tauri::command]
pub fn build_label() -> String {
    build_name()
}

#[tauri::command]
pub fn update_state(app: AppHandle) -> Option<Value> {
    describe(&app)
}

#[tauri::command]
pub async fn check_update(app: AppHandle) -> Result<Option<Value>, String> {
    check(&app).await
}

/// "Install now": downloads it if needed (with progress), then closes aLogs and installs; aLogs opens again after.
#[tauri::command]
pub async fn install_update(app: AppHandle) -> Result<(), String> {
    download(&app).await?;
    run_installer(&app)
}

/// "Next time aLogs opens": downloads it if needed, then leaves it to install at the next start.
#[tauri::command]
pub async fn install_update_later(app: AppHandle) -> Result<Option<Value>, String> {
    download(&app).await?;
    let mut info = saved().ok_or_else(|| alogs_i18n::t("updater.error.not_downloaded"))?;
    info["next_start"] = json!(true);
    save_info(&info);
    Ok(describe(&app))
}

/// The programs in the install folder `dir` that must be closed before a silent update replaces them: aLogs, the
/// meter (alogs-meter.exe; meter.exe in builds up to 0.1.37 B16) and Sanctum Helper.
fn closed_before_update(dir: &std::path::Path) -> [PathBuf; 4] {
    let resources = dir.join("resources");
    [
        dir.join("alogs-app.exe"),
        resources.join("meter").join("alogs-meter.exe"),
        resources.join("meter").join("meter.exe"),
        resources.join("sanctumhelper").join("SanctumHelper.exe"),
    ]
}

#[cfg(test)]
mod tests {
    use super::feed_rc;

    #[test]
    fn an_update_waits_for_the_running_meter() {
        let dir = std::path::Path::new(r"C:\Users\someone\AppData\Local\aLogs");
        let files = super::closed_before_update(dir);
        for f in [r"alogs-app.exe", r"resources\meter\alogs-meter.exe", r"resources\meter\meter.exe",
                  r"resources\sanctumhelper\SanctumHelper.exe"] {
            assert!(files.contains(&dir.join(f)), "{f} isn't waited for");
        }
    }

    fn newer(remote: &str, local: &str, local_rc: u64) -> bool {
        let (r, l) = (semver::Version::parse(remote).unwrap(), semver::Version::parse(local).unwrap());
        (r.major, r.minor, r.patch, feed_rc(&r)) > (l.major, l.minor, l.patch, local_rc)
    }

    #[test]
    fn builds_of_one_version_are_told_apart() {
        assert!(newer("0.1.28+rc.9", "0.1.28", 8));        // a beta updated in place: same version, newer build
        assert!(!newer("0.1.28+rc.8", "0.1.28", 8));       // the same build: nothing to do
        assert!(!newer("0.1.28+rc.7", "0.1.28", 8));       // an older build is never offered
        assert!(newer("0.1.29+rc.1", "0.1.28", 12));       // a new version wins whatever the build numbers
        assert!(!newer("0.1.27+rc.30", "0.1.28", 1));
        assert!(newer("0.1.28", "0.1.27", 5));             // a feed without a build number still works by version
    }

    #[test]
    fn a_beta_waiting_on_disk_still_says_which_it_is() {
        let kept = serde_json::json!({ "version": "0.1.47+rc.3", "beta": 3 });
        let of = |version, found| super::beta_of(version, found, Some(&kept));
        assert_eq!(of("0.1.47+rc.3", None), Some(3));       // aLogs opened again, the feed not read yet
        assert_eq!(of("0.1.47+rc.3", Some(3)), Some(3));
        assert_eq!(of("0.1.47+rc.4", None), None);          // another build found: the kept one's number isn't its
        let release = serde_json::json!({ "version": "0.1.47+rc.5", "beta": null });
        assert_eq!(super::beta_of("0.1.47+rc.5", None, Some(&release)), None);
        assert_eq!(super::beta_of("0.1.47+rc.5", None, None), None);
    }
}

#[cfg(test)]
mod signature_check {
    /// Run by hand before publishing: SIGCHECK_EXE=<installer> cargo test --release signature_check -- --ignored
    #[test]
    #[ignore]
    fn the_build_verifies_with_the_app_key() {
        use base64::Engine;
        let b64 = |s: &str| String::from_utf8(base64::engine::general_purpose::STANDARD.decode(s.trim()).unwrap()).unwrap();
        let conf: serde_json::Value = serde_json::from_str(include_str!("../tauri.conf.json")).unwrap();
        let key = minisign_verify::PublicKey::decode(&b64(conf["plugins"]["updater"]["pubkey"].as_str().unwrap())).unwrap();
        let exe = std::env::var("SIGCHECK_EXE").unwrap();
        let sig = minisign_verify::Signature::decode(&b64(&std::fs::read_to_string(format!("{exe}.sig")).unwrap())).unwrap();
        key.verify(&std::fs::read(&exe).unwrap(), &sig, true).expect("signature doesn't verify");
    }
}

#[cfg(test)]
mod beta_feed_tests {
    use super::use_beta_feed;

    #[test]
    fn a_failed_release_feed_only_sends_testers_to_the_beta_feed() {
        assert!(use_beta_feed(false, true, true, true));       // a beta build keeps getting betas
        assert!(use_beta_feed(true, false, true, true));       // so does a player who opted in
        assert!(!use_beta_feed(false, false, true, true));     // a release build isn't offered one by accident
    }

    #[test]
    fn a_working_release_feed_decides_as_before() {
        assert!(use_beta_feed(false, false, false, true));     // ahead of the release
        assert!(!use_beta_feed(false, true, false, false));    // the release caught up: follow releases
        assert!(use_beta_feed(true, false, false, false));     // opted in
    }
}

/// The installer and the install folder for the "Installing aLogs" window.
pub struct InstallJob {
    installer: String,
    dir: PathBuf,
}

/// The "Installing aLogs" window (main.rs --install-splash <installer> <install folder>): an installer run by hand
/// (installer-template.nsi .onInit) starts its own copy of aLogs with this instead of showing Windows' installer pages.
/// It offers the two choices (desktop shortcut, start with Windows) and Install; the installer then runs silently behind
/// it (/S) and opens aLogs when it's done (/R). If the silent install fails, the installer's own pages take over
/// (/CLASSIC), so a downgrade, a locked file or anything else still gets the full installer.
pub fn install_splash(context: tauri::Context<tauri::Wry>, args: Vec<String>) {
    let installer = args.first().cloned().unwrap_or_default();
    let dir = PathBuf::from(args.get(1).cloned().unwrap_or_default());
    let v = &context.package_info().version;
    let label = match build_name() {
        n if n.is_empty() => format!("{}.{}.{}", v.major, v.minor, v.patch),
        n => format!("{}.{}.{} {n}", v.major, v.minor, v.patch),
    };
    let fallback = installer.clone();
    // the language picked in the installer's own language box (installer-template.nsi passes it third), else aLogs'
    alogs_i18n::force_language(args.get(2).map(String::as_str));
    alogs_i18n::set_language(alogs_i18n::from_settings(&super::read_settings()));   // for the title
    let result = tauri::Builder::default()
        .manage(InstallJob { installer, dir })
        .invoke_handler(tauri::generate_handler![install_go, install_cancel, crate::languages::i18n_catalogue])
        .setup(move |app| {
            let url = format!("installing.html?to={}", label.replace(' ', "%20"));
            // (labelled "updating" like the updating window: capabilities/default.json allows that label)
            tauri::WebviewWindowBuilder::new(app, "updating", tauri::WebviewUrl::App(url.into()))
                .title(alogs_i18n::t("updater.installing.title"))
                // its own WebView2 folder: sharing aLogs' (still open, or closing) put this window inside the other
                // aLogs' browser, where it went white and Install did nothing
                .data_directory(std::env::temp_dir().join("aLogs-installing").join("webview"))
                .inner_size(340.0, 400.0)
                .resizable(false)
                .decorations(false)
                .transparent(false)
                .center()
                .build()?;
            Ok(())
        })
        .run(context);
    if let Err(e) = result {
        eprintln!("installing window: {e}");
        let _ = std::process::Command::new(&fallback).arg("/CLASSIC").spawn();
    }
}

/// Install pressed: runs the installer silently with the choices made, then "Starting aLogs…" and the window closes.
#[tauri::command]
pub fn install_go(app: AppHandle, desktop: bool, autostart: bool) {
    let job = app.state::<InstallJob>();
    let (installer, dir) = (job.installer.clone(), job.dir.clone());
    std::thread::spawn(move || {
        use std::os::windows::process::CommandExt;
        let started = std::time::Instant::now();
        let _ = app.emit("update-step", "installing");
        let run_key = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";
        // set before the installer opens aLogs, so aLogs starts with it on (Settings shows it switched on); not saved,
        // Windows isn't told either, so that the two agree
        // (this makes the settings file, and aLogs' first start would no longer take it for a new install: what it does
        // then is done here)
        if autostart && super::is_new_install(&super::data_dir()) {
            let _ = super::write_setting("/leaderboard/automation", json!(true));
        }
        if autostart && super::write_setting("/app/start_with_windows", json!(true)).is_ok() {
            let _ = std::process::Command::new("reg")
                .args(["add", run_key, "/v", super::APP_DIR, "/t", "REG_SZ", "/d"])
                .arg(format!("\"{}\" --minimized", dir.join("alogs-app.exe").display()))
                .arg("/f")
                .creation_flags(0x0800_0000)
                .status();
        }
        let mut cmd = std::process::Command::new(&installer);
        cmd.args(["/S", "/R"]);
        if !desktop {
            cmd.arg("/NS");
        }
        let ok = cmd.status().is_ok_and(|s| s.success()) && dir.join("alogs-app.exe").exists();
        let _ = app.emit("update-step", if ok { "starting" } else { "failed" });
        let shown = started.elapsed().as_millis() as u64;
        std::thread::sleep(std::time::Duration::from_millis(if ok { 2500u64.saturating_sub(shown).max(1200) } else { 3500 }));
        if !ok {
            if autostart {
                let _ = super::write_setting("/app/start_with_windows", json!(false));
                let _ = std::process::Command::new("reg").args(["delete", run_key, "/v", super::APP_DIR, "/f"])
                    .creation_flags(0x0800_0000).status();
            }
            let _ = std::process::Command::new(&installer).arg("/CLASSIC").spawn();   // the installer's own pages
        }
        app.exit(0);
    });
}

/// Cancel (or the window closed) before Install: nothing was installed.
#[tauri::command]
pub fn install_cancel(app: AppHandle) {
    app.exit(0);
}
