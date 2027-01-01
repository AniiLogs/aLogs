//! "Sign in with Discord" for the app: Discord's page opens in a window of aLogs' own (the player asked not to be sent
//! to their browser; it shares the site view's storage, so Discord can remember them). When they approve, the API sends
//! that window back to this app on 127.0.0.1 with a one-time code. This module only listens for that one visit; the
//! page trades the code for a desktop token, together with a secret only it holds (PKCE), so the code is useless to
//! anyone else. The window only shows AniiLogs' API and Discord; any other link opens in the browser.

use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant};
use tauri::webview::{NewWindowResponse, WebviewWindowBuilder};
use tauri::{AppHandle, Manager, Url, WebviewUrl, WindowEvent};

static LISTENER: Mutex<Option<TcpListener>> = Mutex::new(None);
/// Set by "Cancel sign-in": the wait stops (it held the sign-in button for up to 5 minutes after a closed tab).
static CANCELLED: AtomicBool = AtomicBool::new(false);
/// Which sign-in this is (one per auth_listen_start). Each attempt has a window of its own, and only its own window's
/// closing cancels it: a window from the attempt before, still closing when Sign in was clicked again, used to be
/// reused (it never showed) and then cancelled the new attempt as it went.
static ATTEMPT: AtomicU64 = AtomicU64::new(0);
const WAIT: Duration = Duration::from_secs(5 * 60);

/// Starts listening on a free local port (only reachable from this PC); returns the port for the sign-in link.
#[tauri::command]
pub fn auth_listen_start() -> Result<u16, String> {
    ATTEMPT.fetch_add(1, Ordering::SeqCst);
    CANCELLED.store(false, Ordering::SeqCst);
    let listener = TcpListener::bind("127.0.0.1:0").map_err(|e| e.to_string())?;
    listener.set_nonblocking(true).map_err(|e| e.to_string())?;
    let port = listener.local_addr().map_err(|e| e.to_string())?.port();
    *LISTENER.lock().unwrap_or_else(|e| e.into_inner()) = Some(listener);
    Ok(port)
}

const WINDOW: &str = "signin";      // + "-<attempt>"

fn close_signin_windows(app: &AppHandle, keep: Option<&str>) {
    for (label, window) in app.webview_windows() {
        if label.starts_with(WINDOW) && Some(label.as_str()) != keep {
            let _ = window.close();
        }
    }
}

/// Opens the sign-in window at `url` (the API's Discord start page), or brings it forward when it's already open.
/// Closing it cancels the sign-in. Async: a window made on the main thread deadlocks on Windows (see site.rs).
#[tauri::command]
pub async fn auth_window_open(app: AppHandle, url: String) -> Result<(), String> {
    let url: Url = url.parse().map_err(|e: url::ParseError| e.to_string())?;
    // sign-in starts on the API's own address only: Discord returns to it (the site's hosts are not sign-in pages)
    if !crate::site::stays_inside(&url) || matches!(url.host_str(), Some("aniilogs.github.io" | "aniilogs.app")) {
        return Err(alogs_i18n::t("signin.not_ours"));
    }
    let attempt = ATTEMPT.load(Ordering::SeqCst);
    let label = format!("{WINDOW}-{attempt}");
    if let Some(window) = app.get_webview_window(&label) {
        let _ = window.navigate(url);
        let _ = window.set_focus();
        return Ok(());
    }
    close_signin_windows(&app, None);                   // an earlier attempt's window, if it's still closing
    let mut builder = WebviewWindowBuilder::new(&app, &label, WebviewUrl::External(url))
        .title(alogs_i18n::t("signin.window.title"))
        .inner_size(520.0, 780.0)
        .min_inner_size(400.0, 500.0)
        .center()
        // someone is signed in on this PC already: a window that remembers nobody, so Discord asks who this is instead
        // of signing the last person in again
        .incognito(crate::accounts::has_sign_in())
        // Discord and AniiLogs' API stay here; the way back to aLogs (127.0.0.1) is caught by the listener below
        .on_navigation(|url| {
            let back = url.scheme() == "http" && url.host_str() == Some("127.0.0.1");
            if back || crate::site::stays_inside(url) {
                true
            } else {
                crate::site::open_outside(url);
                false
            }
        })
        .on_new_window(|url, _features| {
            crate::site::open_outside(&url);
            NewWindowResponse::Deny
        });
    if let Some(main) = app.get_webview_window("main") {
        builder = builder.parent(&main).map_err(|e| e.to_string())?;
    }
    let window = builder.build().map_err(|e| e.to_string())?;
    window.on_window_event(move |event| {
        // closed before signing in: stop waiting, unless a newer attempt has started since
        if matches!(event, WindowEvent::Destroyed) && ATTEMPT.load(Ordering::SeqCst) == attempt {
            CANCELLED.store(true, Ordering::SeqCst);
        }
    });
    Ok(())
}

/// Closes the sign-in window (done, failed or cancelled).
#[tauri::command]
pub fn auth_window_close(app: AppHandle) {
    close_signin_windows(&app, None);
}

/// Stops a sign-in that's waiting for the browser.
#[tauri::command]
pub fn auth_listen_cancel() {
    CANCELLED.store(true, Ordering::SeqCst);
}

/// Waits (up to 5 minutes) for the browser to come back, answers it with a "you can go back to aLogs" page, and
/// returns the one-time code. Async, so the window stays responsive while the player is in their browser.
#[tauri::command]
pub async fn auth_listen_wait() -> Result<String, String> {
    let listener = LISTENER.lock().unwrap_or_else(|e| e.into_inner()).take().ok_or_else(|| alogs_i18n::t("signin.not_started"))?;
    let started = Instant::now();
    while started.elapsed() < WAIT {
        if CANCELLED.load(Ordering::SeqCst) {
            return Err("Sign-in cancelled.".into());   // (stays English: the page knows it by these words and says nothing)
        }
        let (mut stream, _) = match listener.accept() {
            Ok(connection) => connection,
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                std::thread::sleep(Duration::from_millis(150));
                continue;
            }
            Err(e) => return Err(e.to_string()),
        };
        let _ = stream.set_nonblocking(false);
        let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
        let mut line = String::new();
        let _ = BufReader::new(&stream).read_line(&mut line);
        // "GET /callback?code=...&error=... HTTP/1.1"; anything else (a favicon request) is turned away
        let target = line.split_whitespace().nth(1).unwrap_or("");
        let Some(query) = target.strip_prefix("/callback?") else {
            let _ = stream.write_all(b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
            continue;
        };
        let param = |name: &str| {
            query.split('&').find_map(|pair| pair.strip_prefix(&format!("{name}=")).map(|v| v.to_string()))
        };
        let (code, error) = (param("code"), param("error"));
        let ok = code.as_deref().map_or(false, |c| c.len() >= 32 && c.chars().all(|ch| ch.is_ascii_alphanumeric() || ch == '-' || ch == '_'));
        let message = if ok { alogs_i18n::t("signin.page.done") } else { alogs_i18n::t("signin.page.cancelled") };
        let message = message.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;");
        let page = format!(
            "<!doctype html><meta charset=\"utf-8\"><title>aLogs</title><body style=\"font:16px system-ui;background:#0b1215;color:#f4f4e9;display:grid;place-items:center;height:90vh\"><p>{message}</p></body>"
        );
        let _ = stream.write_all(format!(
            "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n{page}",
            page.len()
        ).as_bytes());
        return match (ok, error) {
            (true, _) => Ok(code.unwrap_or_default()),
            (false, Some(_)) => Err(alogs_i18n::t("signin.cancelled_on_discord")),
            _ => Err(alogs_i18n::t("signin.no_code")),
        };
    }
    Err(alogs_i18n::t("signin.timed_out"))
}

#[cfg(test)]
mod tests {
    use std::io::{Read, Write};
    fn get(port: u16, path: &str) -> String {
        let mut s = std::net::TcpStream::connect(("127.0.0.1", port)).unwrap();
        s.write_all(format!("GET {path} HTTP/1.1\r\nHost: x\r\n\r\n").as_bytes()).unwrap();
        let mut out = String::new();
        let _ = s.read_to_string(&mut out);
        out
    }

    // the browser coming back: a favicon request is turned away, the callback hands over the code. One visit after the
    // other, as a browser makes them: the wait ends with the callback and closes the listener, so a favicon request
    // sent alongside it from a thread of its own sometimes came after that and was refused (twice on CI, 22 Nov).
    #[test]
    fn browser_comes_back() {
        let port = super::auth_listen_start().unwrap();
        let browser = std::thread::spawn(move || {
            let fav = get(port, "/favicon.ico");
            let cb = get(port, "/callback?code=abcdefghijklmnopqrstuvwxyz0123456789-_AB");
            (fav, cb)
        });
        let code = tauri::async_runtime::block_on(super::auth_listen_wait()).unwrap();
        assert_eq!(code, "abcdefghijklmnopqrstuvwxyz0123456789-_AB");
        let (fav, cb) = browser.join().unwrap();
        assert!(fav.starts_with("HTTP/1.1 404"), "{fav}");
        assert!(cb.contains("signed in"), "{cb}");
        // a cancelled sign-in
        let port = super::auth_listen_start().unwrap();
        std::thread::spawn(move || {
            std::thread::sleep(std::time::Duration::from_millis(200));
            let mut s = std::net::TcpStream::connect(("127.0.0.1", port)).unwrap();
            s.write_all(b"GET /callback?error=cancelled HTTP/1.1\r\n\r\n").unwrap();
        });
        assert!(tauri::async_runtime::block_on(super::auth_listen_wait()).unwrap_err().contains("cancelled"));
    }
}
