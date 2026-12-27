//! The AniiLogs website inside the app: a second webview laid over the content area of the main window (the app's own
//! page leaves that area empty). It is the live site in its app view (`?embed=app`), so it always looks and behaves
//! exactly like aniilogs.app (the site moved there from aniilogs.github.io on 23 Nov) with nothing to update here: the
//! tabs over its pages are the site's own bar (`&bar=site`, the site's public/app-bar.css). Discord sign-in happens
//! inside it; links that leave AniiLogs open in the default browser.

use std::os::windows::process::CommandExt;
use std::process::Command;
use tauri::webview::{NewWindowResponse, PageLoadEvent, WebviewBuilder};
use tauri::{AppHandle, LogicalPosition, LogicalSize, Manager, Url, WebviewUrl};

pub(crate) const LABEL: &str = "site";
const SITE: &str = "https://aniilogs.app";
const NO_WINDOW: u32 = 0x0800_0000;
/// What the app told the site last (language, theme, whose session, which character): while that is the same, showing the
/// site again keeps the page as the user left it (scroll, filters); with another, the page that is open loads again.
static TOLD: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());
/// The page the view was sent to, until it starts to load: till then the view's own address is still the one before.
static GOING: std::sync::Mutex<Option<Url>> = std::sync::Mutex::new(None);
/// What the app puts into the site's address.
const OURS: [&str; 7] = ["embed", "bar", "lang", "theme", "alogs_account", "alogs_shared", "uid"];
/// One call at a time: opening the page and the frame's first resize both ask for the view at once, and two
/// creations would race ("a webview with label `site` already exists").
static BUSY: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// Before any of the site's own scripts: another account than the last time (site_view's alogs_account) ends the site's
/// session kept in this view, so nobody sees the site signed in as the last person. The one being played signs in again
/// by its handoff. The first time (no mark yet) only a PC that several people play on is cleared.
const KEEP_SESSION: &str = r#"(() => {
  try {
    if (location.origin !== "https://aniilogs.app") return;
    const asked = new URLSearchParams(location.search);
    const account = asked.get("alogs_account");
    if (!account) return;
    const last = localStorage.getItem("alogs:account");
    if (last === account) return;
    if (last !== null || asked.get("alogs_shared") === "1") localStorage.removeItem("aniilogs:auth:session:v1");
    localStorage.setItem("alogs:account", account);
  } catch { /* no storage: nothing kept either */ }
})();"#;

/// Pages the site view may show itself: the site, its API (sign-in round trip, and placement links on its own domain,
/// aniilogs.app, which forward to the boards) and Discord's sign-in pages.
pub(crate) fn stays_inside(url: &Url) -> bool {
    match url.host_str() {
        Some(host) => url.scheme() == "https"
            && (host == "aniilogs.github.io" || host == "aniilogs-api.pages.dev" || host == "aniilogs.app" || host == "discord.com" || host.ends_with(".discord.com")),
        None => url.scheme() == "about",
    }
}

pub(crate) fn open_outside(url: &Url) {
    if url.scheme() == "https" || url.scheme() == "http" {
        let _ = Command::new("rundll32").args(["url.dll,FileProtocolHandler", url.as_str()]).creation_flags(NO_WINDOW).spawn();
    }
}

/// The page to load again when something the app tells the site has changed: the one that is open (its address without
/// the app's own part), or Home when that isn't a page of the site (Discord's sign-in, say).
fn again(open: &Url) -> String {
    if !matches!(open.host_str(), Some("aniilogs.app")) {
        return "/".into();
    }
    let mut page = open.clone();
    let kept: Vec<(String, String)> = open.query_pairs().filter(|(name, _)| !OURS.contains(&name.as_ref())).map(|(name, value)| (name.into_owned(), value.into_owned())).collect();
    page.set_query(None);
    if !kept.is_empty() {
        page.query_pairs_mut().extend_pairs(kept);
    }
    if page.fragment().is_some_and(|f| f.contains("aniilogs_auth=")) {
        page.set_fragment(None);     // a used sign-in handoff
    }
    page[url::Position::BeforePath..].to_owned()
}

fn going() -> std::sync::MutexGuard<'static, Option<Url>> {
    GOING.lock().unwrap_or_else(|e| e.into_inner())
}

/// The one-time sign-in in an address the view is still on its way to: nobody has used it, so it goes along when the view
/// is sent elsewhere meanwhile (for the same account only).
fn unused_sign_in(going: &Url, account: &str) -> Option<String> {
    let same = going.query_pairs().any(|(name, value)| name == "alogs_account" && value == account);
    going.fragment().filter(|_| same)?.strip_prefix("aniilogs_auth=").map(str::to_owned)
}

/// Whether two addresses differ at most in what follows the #: going from one to the other loads nothing.
fn same_page(a: &Url, b: &Url) -> bool {
    a[..url::Position::AfterQuery] == b[..url::Position::AfterQuery]
}

/// For the page that is open already, a sign-in that comes later (its first try failed): the site looks for it while it
/// loads, so the page has to load again.
fn load_here(url: &Url) -> String {
    let to = serde_json::Value::from(url.as_str());
    format!("((to) => {{ const here = location.href.split('#')[0] === to.split('#')[0]; location.replace(to); if (here) location.reload(); }})({to})")
}

/// Show the site in the given part of the window (logical pixels, from the page), or hide it when `open` is false: at
/// `path` (e.g. "/?view=profile"), or without one at the page that is open, at first Home. `theme` is the app's theme,
/// passed on so the site matches the app; `uid` is the character the game is logged into, so the map and checklists
/// show that character's progress.
/// Async on purpose: a synchronous command runs on the main thread, and creating a webview there deadlocks on Windows
/// (the view stayed blank at about:blank, ignored hide/resize, and covered the page so nothing could be clicked).
#[tauri::command]
pub async fn site_view(app: AppHandle, open: bool, path: Option<String>, theme: Option<String>, uid: Option<String>, auth: Option<String>, account: Option<String>, x: f64, y: f64, w: f64, h: f64) -> Result<(), String> {
    let _one_at_a_time = BUSY.lock().unwrap_or_else(|e| e.into_inner());
    let existing = app.get_webview(LABEL);
    if !open {
        if let Some(view) = existing {
            view.hide().map_err(|e| e.to_string())?;
        }
        return Ok(());
    }
    let asked = path.is_some();
    let on_its_way = going().clone();
    let path = path.unwrap_or_else(|| on_its_way.clone().or_else(|| existing.as_ref().and_then(|view| view.url().ok())).map_or_else(|| "/".into(), |url| again(&url)));
    if !path.starts_with('/') {
        return Err(alogs_i18n::t("site.error.not_ours"));
    }
    let mut url: Url = format!("{SITE}{path}").parse().map_err(|e: url::ParseError| e.to_string())?;
    url.query_pairs_mut().append_pair("embed", "app").append_pair("bar", "site");
    // the app's language (docs/languages.md): the site shows itself in it too
    let lang = alogs_i18n::language();
    url.query_pairs_mut().append_pair("lang", lang);
    let theme = theme.filter(|t| t.chars().all(|c| c.is_ascii_alphanumeric()) && !t.is_empty());
    if let Some(theme) = &theme {
        url.query_pairs_mut().append_pair("theme", theme);
    }
    // whose session the view may keep (KEEP_SESSION, below)
    let (key, shared) = crate::accounts::site_key();
    url.query_pairs_mut().append_pair("alogs_account", &key).append_pair("alogs_shared", if shared { "1" } else { "0" });
    let uid = uid.filter(|u| !u.is_empty() && u.len() <= 24 && u.chars().all(|c| c.is_ascii_digit()));
    if let Some(uid) = &uid {
        url.query_pairs_mut().append_pair("uid", uid);
    }
    // signed in with Discord in the app: the page signs itself in from this one-time handoff in its #fragment
    // (only for the account it was asked for: another may have logged in to the game since)
    let auth = auth.filter(|_| account.is_some_and(|a| key == format!("s{a}"))).filter(|a| a.len() >= 32 && a.len() <= 256 && a.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_'));
    let new_sign_in = auth.is_some();
    let auth = auth.or_else(|| on_its_way.as_ref().and_then(|page| unused_sign_in(page, &key)));
    if let Some(auth) = &auth {
        url.set_fragment(Some(&format!("aniilogs_auth={auth}")));
    }
    let told = format!("{lang}#{}#{key}#{}", theme.as_deref().unwrap_or(""), uid.as_deref().unwrap_or(""));
    let scale = crate::scale::now();     // the page measures itself before its zoom
    let (position, size) = (LogicalPosition::new(x * scale, y * scale), LogicalSize::new((w * scale).max(1.0), (h * scale).max(1.0)));
    if let Some(view) = existing {
        view.set_position(position).map_err(|e| e.to_string())?;
        view.set_size(size).map_err(|e| e.to_string())?;
        let mut last = TOLD.lock().unwrap_or_else(|e| e.into_inner());
        if asked || new_sign_in || *last != told {
            let here = view.url().is_ok_and(|open| same_page(&open, &url));
            *going() = (auth.is_some() || !here).then(|| url.clone());
            if here && auth.is_some() {
                view.eval(load_here(&url)).map_err(|e| e.to_string())?;
            } else {
                view.navigate(url).map_err(|e| e.to_string())?;
            }
            *last = told;
        }
        view.show().map_err(|e| e.to_string())?;
        return Ok(());
    }
    let window = app.get_window("main").ok_or_else(|| alogs_i18n::t("site.error.no_window"))?;
    *going() = Some(url.clone());
    let builder = WebviewBuilder::new(LABEL, WebviewUrl::External(url))
        .initialization_script(KEEP_SESSION)
        .on_page_load(|_, page| {
            if page.event() == PageLoadEvent::Started {
                *going() = None;
            }
        })
        .on_navigation(|url| {
            if stays_inside(url) {
                true
            } else {
                open_outside(url);
                false
            }
        })
        .on_new_window(|url, _features| {
            open_outside(&url);
            NewWindowResponse::Deny
        });
    let view = window.add_child(builder, position, size).map_err(|e| e.to_string())?;
    let _ = view.set_zoom(scale);
    *TOLD.lock().unwrap_or_else(|e| e.into_inner()) = told;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{again, load_here, same_page, unused_sign_in};

    #[test]
    fn the_open_page_loads_again_without_the_apps_own_part() {
        let page = |address: &str| again(&address.parse().unwrap());
        assert_eq!(page("https://aniilogs.app/?embed=app&bar=site&lang=en&theme=pawney&alogs_account=none&alogs_shared=0"), "/", "Home");
        assert_eq!(page("https://aniilogs.app/explorer/?aniimo=1005100&tab=skills&embed=app&uid=123&theme=night"), "/explorer/?aniimo=1005100&tab=skills", "an Aniimo's page, on its tab");
        assert_eq!(page("https://aniilogs.app/leaderboard/"), "/leaderboard/", "reached by a link: the app's part isn't there any more");
        assert_eq!(page("https://aniilogs.app/guides/?page=damage%20formula#crit"), "/guides/?page=damage+formula#crit", "its place on the page too");
        assert_eq!(page("https://aniilogs.app/?view=profile#aniilogs_auth=abc"), "/?view=profile", "never a used sign-in");
        assert_eq!(page("https://discord.com/oauth2/authorize?client_id=1"), "/", "Discord's sign-in: back to the site");
        assert_eq!(page("about:blank"), "/");
        assert_eq!(page("https://aniilogs.app/?view=profile&embed=app&bar=site&alogs_account=s1#aniilogs_auth=abc"), "/?view=profile", "still on its way there");
    }

    #[test]
    fn a_sign_in_the_site_has_not_seen_yet_goes_along_for_the_same_account_only() {
        let going = "https://aniilogs.app/?embed=app&alogs_account=s1&alogs_shared=0#aniilogs_auth=abc-DEF_1".parse().unwrap();
        assert_eq!(unused_sign_in(&going, "s1").as_deref(), Some("abc-DEF_1"));
        assert_eq!(unused_sign_in(&going, "s2"), None, "another account plays by now");
        assert_eq!(unused_sign_in(&"https://aniilogs.app/guides/?alogs_account=s1#crit".parse().unwrap(), "s1"), None, "only a place on the page");
        assert_eq!(unused_sign_in(&"https://aniilogs.app/?alogs_account=s1".parse().unwrap(), "s1"), None);
    }

    #[test]
    fn only_another_place_on_the_page_loads_nothing() {
        let same = |a: &str, b: &str| same_page(&a.parse().unwrap(), &b.parse().unwrap());
        assert!(same("https://aniilogs.app/?embed=app", "https://aniilogs.app/?embed=app#aniilogs_auth=abc"));
        assert!(!same("https://aniilogs.app/?embed=app&theme=night", "https://aniilogs.app/?embed=app&theme=pawney"));
        assert!(!same("about:blank", "https://aniilogs.app/"));
        let script = load_here(&"https://aniilogs.app/?embed=app#aniilogs_auth=a\"b".parse().unwrap());
        assert!(script.ends_with(r##"("https://aniilogs.app/?embed=app#aniilogs_auth=a%22b")"##), "the address stays one text in the script: {script}");
    }
}
