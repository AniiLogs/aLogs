//! Run History is the player's own (docs/run-history.md): what sends never reads it, it knows nothing of sending, and
//! "Send logs" doesn't take it along. Held on the source itself: the only places that name it are the hooks below.

use std::path::{Path, PathBuf};

fn crates() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn files_of(dir: &Path, kinds: &[&str], out: &mut Vec<PathBuf>) {
    for e in std::fs::read_dir(dir).unwrap().flatten() {
        let p = e.path();
        if p.is_dir() {
            files_of(&p, kinds, out);
        } else if p.extension().and_then(|x| x.to_str()).is_some_and(|x| kinds.contains(&x)) {
            out.push(p);
        }
    }
}

/// The record's own code outside its crate: the meter's side, and the app's page of it.
const OWN: &[&str] = &["alogs-meter/src/history.rs", "alogs-app/src/history.rs", "alogs-app/src/history_model.rs", "alogs-app/src/history_site.rs", "alogs-app/ui/history.js"];

/// Every line outside the record's own code that may name it. They only tell it something (nothing comes back but
/// "is it on"). A new line here is a new way to the record: it must not be in code that sends.
const HOOKS: &[(&str, &str)] = &[
    ("alogs-meter/src/lib.rs", "pub mod history;"),
    ("alogs-meter/src/meter.rs", "/// Run History: the player's own local record (history.rs)."),
    ("alogs-meter/src/meter.rs", "pub history: crate::history::History,"),
    ("alogs-meter/src/meter.rs", "history: Default::default(),"),
    ("alogs-meter/src/meter.rs", "self.history_fight_started();"),
    ("alogs-meter/src/meter.rs", "self.history_fight_ended(&f, ending);"),
    ("alogs-meter/src/meter.rs", "self.history_area();"),
    ("alogs-meter/src/meter.rs", "self.history_tick();"),
    ("alogs-meter/src/meter.rs", "let alone = self.read_alone(mode == \"rest\", self.history_on(), told.is_some()); // (Run History needs the game read too: nothing of that goes to the site)"),
    ("alogs-meter/src/account.rs", "self.history_stop();"),
    ("alogs-meter/src/bin/alogs-meter.rs", "m.history_close();"),
    ("alogs-meter/src/bin/alogs-meter.rs", "std::process::exit(alogs_meter::history::earlier_runs(&settings::data_dir(true, std::path::Path::new(\"\"))));"),
    ("alogs-meter/src/bin/alogs-meter.rs", "duration: arg(&argv, \"--duration\").and_then(|v| v.parse().ok()).unwrap_or(alogs_meter::history::DURATION_S),"),
    ("alogs-meter/src/bin/alogs-meter.rs", "d.pop(\"history\");"),
    ("alogs-meter/src/bin/alogs-meter.rs", "let cfg = read(r#\"{\"leaderboard\": {\"submit\": true, \"token\": \"abc\"}, \"history\": {\"enabled\": true, \"dir\": \"D:\\\\Jane Doe\\\\runs\", \"dir_id\": \"1\"}, \"game\": {\"x\": 1}}\"#);"),
    ("alogs-meter/src/results.rs", "let own = self.history_wants(folder, name);"),
    ("alogs-meter/src/results.rs", "self.history_look(im, folder, name); // (nothing else wants it: the look as it is, no wait)"),
    ("alogs-meter/src/results.rs", "self.history_look(&im, folder, name);"),
    ("alogs-meter/src/results.rs", "self.history_summary(f, &s);"),
    ("alogs-meter/src/sim.rs", "self.history_sim_over(&sim, false);"),
    ("alogs-meter/src/sim.rs", "self.history_sim_over(&sim, true);"),
    ("alogs-meter/src/sim.rs", "self.history_sim_more(&sim, shot_rel.as_deref());"),
    ("alogs-meter/src/sim_stages.rs", "self.history_sim_level();"),
    ("alogs-protocol/src/settings.rs", "\"history\": {\"enabled\": true, \"off\": [], \"without\": [], \"dir\": \"\", \"dir_id\": \"\", \"paused\": false, \"site_asked\": false},"),
    ("alogs-app/src/main.rs", "mod history;"),
    ("alogs-app/src/main.rs", "history::history_view, history::history_stamp, history::history_space, history::history_switch, history::history_delete, history::history_delete_all, history::history_delete_part, history::history_older, history::history_keep_days, history::history_export, history::history_open_folder, history::history_copy,"),
    ("alogs-app/src/main.rs", "history::history_open_site, history::history_pick_folder, history::history_move, history::history_moving, history::history_move_stop, history::history_boss_picture,"),
    ("alogs-app/src/main.rs", "history::site::history_site_look, history::site::history_site_get, history::site::history_site_at, history::site::history_site_stop, history::site::history_site_asked,"),
    ("alogs-app/src/main.rs", "history::keep_own(&mut settings, &old);"),
    ("alogs-app/src/main.rs", "history::start(app.handle().clone());"),
    ("alogs-app/src/main.rs", "if let Some(own) = settings.get_mut(\"history\").and_then(Value::as_object_mut) {"),
    ("alogs-app/src/overlay_button.rs", "crate::history::alogs_off(!any && !any_plugin_on(&crate::read_settings())); // (last: the player's own record has no switch the button knows)"),
    ("alogs-app/src/overlay_button.rs", "crate::history::button_looked(&settings, any || ours.is_empty() || any_plugin_on(&settings), by_button);"),
    ("alogs-app/ui/index.html", "<script src=\"history.js\" defer></script>"),
    ("alogs-app/ui/index.html", "<button type=\"button\" data-page=\"history\" data-i18n=\"nav.history\">Run History</button>"),
    ("alogs-app/ui/index.html", "<!-- Run History: the player's own local record (history.js, history.rs; docs/run-history.md) -->"),
    ("alogs-app/ui/index.html", "<section class=\"page\" data-page-body=\"history\"><div class=\"rh\" data-history></div></section>"),
];

/// The boss pictures of the list are the site's public files. What fetches them gets a file's name from the record and
/// nothing else, only ever asks for files, and knows neither the record nor whose it is.
#[test]
fn a_boss_picture_is_asked_for_by_its_name_only() {
    let text = std::fs::read_to_string(crates().join("alogs-app/src/boss_pictures.rs")).unwrap();
    let code: String = text.split("#[cfg(test)]\nmod ").next().unwrap().lines().map(|l| if l.trim_start().starts_with("//") { "\n" } else { l }).collect::<Vec<_>>().join("\n");
    assert_eq!((code.matches("ureq::").count(), code.matches("ureq::get(address)").count(), code.matches("ureq::Error").count()), (2, 1, 1));
    for word in ["alogs_history", "uid", "token", "account", "read_settings", "post(", "query(", "send_", "log::", "app_log"] {
        assert!(!code.contains(word), "boss_pictures.rs: {word}");
    }
    let page = std::fs::read_to_string(crates().join("alogs-app/src/history.rs")).unwrap();
    let asked: Vec<&str> = page.lines().filter(|l| l.contains("boss_pictures::get")).map(str::trim).collect();
    assert_eq!(asked, ["boss_pictures::get(&crate::data_dir(), &name)"]);
}

/// The runs of the player's own account come the other way, and only that way. What asks the site for them knows nothing
/// of the record: it only ever gets, and holds a UID, the answer's own words and the sign-in. What the record gives it is
/// all in the lines below: whose runs, and which picture of one the site named itself.
#[test]
fn the_players_own_runs_only_come_in() {
    let code = |file: &str| {
        let text = std::fs::read_to_string(crates().join(file)).unwrap().replace("\r\n", "\n");
        text.split("#[cfg(test)]\nmod ").next().unwrap().lines().map(|l| if l.trim_start().starts_with("//") { "" } else { l }).collect::<Vec<_>>().join("\n")
    };
    let asks = code("alogs-app/src/site_runs.rs");
    let lines = |code: &str, word: &str| code.lines().filter(|l| l.contains(word)).map(|l| l.trim().to_string()).collect::<Vec<_>>();
    assert_eq!(lines(&asks, "ureq::"), [
        "agent: ureq::Agent,",
        "let agent = ureq::AgentBuilder::new().timeout_connect(Duration::from_secs(10)).max_idle_connections_per_host(4).redirect_auth_headers(ureq::RedirectAuthHeaders::Never).build();",
        "Err(ureq::Error::Status(code, _)) => Err(match code {",
    ]);
    assert_eq!(lines(&asks, "agent."), ["let mut request = self.agent.get(&format!(\"{}/leaderboard/{path}\", self.url)).set(\"authorization\", &format!(\"Bearer {}\", self.token)).set(\"user-agent\", concat!(\"aLogs/\", env!(\"CARGO_PKG_VERSION\"))).timeout(most);"]);
    assert_eq!(lines(&asks, "ask_site"), [
        "fn ask_site(&self, path: &str, query: &[(&str, &str)], go: &dyn Fn() -> bool) -> Result<Vec<u8>, Fault>;",
        "fn ask_site(&self, path: &str, query: &[(&str, &str)], go: &dyn Fn() -> bool) -> Result<Vec<u8>, Fault> {",
        "let page: Value = serde_json::from_slice(&site.ask_site(\"characters/runs\", &query, go)?).map_err(|_| Fault::Away)?;",
        "site.ask_site(&format!(\"submissions/{id}/evidence\"), if battle { &[(\"shot\", \"battle\")] } else { &[] }, go)",
    ]);
    for word in ["alogs_history", "history", "send(", "send_", ".post", ".put(", ".patch", ".delete(", ".request(", "log::", "app_log", "println"] {
        assert!(!asks.contains(word), "site_runs.rs: {word}");
    }
    assert!(!code("alogs-app/src/small_picture.rs").contains("ureq"));
    let mut used = vec![];
    for own in OWN.iter().filter(|f| f.ends_with(".rs")) {
        assert!(!code(own).contains("ask_site"), "{own}: only site_runs.rs asks the site anything");
        used.extend(lines(&code(own), "site_runs").into_iter().map(|l| (*own, l)));
    }
    let own = "alogs-app/src/history_site.rs";
    let want = [
        "use crate::site_runs::{self, Fault, Site};",
        "match self.asked(|| site_runs::all(&*site, uid, self.go)) {",
        "if site_runs::note(self.data, uid, runs).is_ok() || !(self.go)() {",
        "let small = match self.asked(|| site_runs::picture(site, &p.site_id, p.page == Page::Battle, self.go)) {",
        "let who = if !site_runs::signed_in(data).is_empty() { \"ok\" } else if accounts.sign_ins.is_empty() { \"signed_out\" } else if accounts.characters.is_empty() { \"no_character\" } else { \"not_chosen\" };",
        "let site = |uid: &str| settings_now().ok().and_then(|s| site_runs::of(uid, &crate::data_dir(), &s)).map(|a| Box::new(a) as Box<dyn Site>);",
        "act(&World { data: &data, settings: &settings_now, site: &site, who: site_runs::signed_in(&data), as_of, go, waits, not_to_be_had: &NOT_TO_BE_HAD })",
    ];
    assert_eq!(used, want.map(|l| (own, l.to_string())));
    // it asks through these alone, never the site itself: none of these is a request
    let gets: Vec<String> = code(own).lines().filter(|l| l.contains(".get(") || l.contains("::get") || l.contains("Api")).map(|l| l.trim().to_string()).collect();
    assert_eq!(gets, [
        "let Some((uid, p)) = pictures.get(next.fetch_add(1, Ordering::SeqCst)) else { return };",
        "let Some(site) = sites.get(uid) else { continue };",
    ]);
}

/// The patch notes as `cargo xtask notes` writes them: only text, which may tell of the record.
const NOTES: &str = "alogs-app/ui/patch-notes.js";

fn names_it(line: &str) -> bool {
    let l = line.to_lowercase();
    ["alogs_history", "alogs-history", "history::", "history_", "_history", ".history", "\"history", "/history", "history/", "mod history", "history:", "run history", "history.js", "data-history", "=\"history", "history,", "history }", "history.", "history as", "'history", "`history", "rh-"].iter().any(|w| l.contains(w))
}

#[test]
fn only_the_hooks_name_the_record() {
    let mut files = vec![];
    for c in std::fs::read_dir(crates()).unwrap().flatten() {
        if c.file_name() != "alogs-history" && c.path().join("src").is_dir() {
            files_of(&c.path().join("src"), &["rs"], &mut files);
        }
    }
    files_of(&crates().join("alogs-app/ui"), &["js", "html"], &mut files); // (the pages send too: reports, photos)
    for sends in ["submit.rs", "plugin_host.rs", "photos.rs", "app.js"] {
        assert!(files.iter().any(|f| f.ends_with(sends)), "{sends} is looked through");
    }
    let mut met = vec![false; HOOKS.len()];
    for f in files {
        let rel = f.strip_prefix(crates()).unwrap().to_string_lossy().replace('\\', "/");
        if OWN.contains(&rel.as_str()) {
            continue;
        }
        if rel == NOTES {
            let text = std::fs::read_to_string(&f).unwrap();
            assert!(["invoke(", "fetch(", "XMLHttpRequest", "import("].iter().all(|w| !text.contains(w)), "{NOTES} is only text");
            continue;
        }
        for (n, line) in std::fs::read_to_string(&f).unwrap().lines().enumerate().filter(|(_, l)| names_it(l)) {
            let Some(i) = HOOKS.iter().position(|(file, text)| *file == rel && *text == line.trim()) else {
                panic!("{rel}:{}: names Run History, which only its hooks may: {}", n + 1, line.trim());
            };
            met[i] = true;
        }
    }
    for (i, (file, text)) in HOOKS.iter().enumerate() {
        assert!(met[i], "{file} has no {text:?} any more: take it off this list");
    }
}

/// Which card is whose, worked out once for the leaderboards and the record: two functions of what was read, that send
/// nothing. The only thing the record takes from there.
const WHOSE_CARD: &str = "use crate::payloads::{cards_of, lineup_names}; // (which card is whose: only that)";

/// The one address the tab knows: the site's, to open a run in the player's browser on their click.
const SITE: &str = "const SITE: &str = \"https://aniilogs.app/\"; // (the only address the record knows)";

/// The record's own code names nothing that sends, signs in or goes over the network.
#[test]
fn the_record_knows_nothing_of_sending() {
    let mut files: Vec<PathBuf> = OWN.iter().map(|f| crates().join(f)).collect();
    files_of(&crates().join("alogs-history/src"), &["rs"], &mut files);
    for f in files {
        let text = std::fs::read_to_string(&f).unwrap();
        for (n, line) in text.split("#[cfg(test)]\nmod ").next().unwrap().lines().enumerate() {
            if f.ends_with("alogs-meter/src/history.rs") && line == WHOSE_CARD || f.ends_with("alogs-app/src/history.rs") && line == SITE {
                continue;
            }
            let code = line.split("//").next().unwrap().to_lowercase();
            for word in ["submit", "leaderboard", "payload", "token", "enqueue", "http", "upload", "seat_note", "run_link", "pending_run", "fetch(", "beacon", "websocket", "emit(", "postmessage", "invoke:"] {
                assert!(!code.contains(word), "{}:{}: {word}", f.display(), n + 1);
            }
        }
    }
    // the page asks the app for nothing but its own commands
    let page = std::fs::read_to_string(crates().join("alogs-app/ui/history.js")).unwrap();
    for (i, w) in page.match_indices("invoke(") {
        let asked = &page[i + w.len()..];
        assert!(asked.starts_with("\"history_") || asked.starts_with("command, args)"), "the page asks for {:?}", asked.lines().next());
    }
    for (i, _) in page.match_indices("remove(\"").chain(page.match_indices("remove('")) {
        assert!(page[i + 8..].starts_with("history_"), "the page asks for {:?}", page[i..].lines().next());
    }
    let deps = std::fs::read_to_string(crates().join("alogs-history/Cargo.toml")).unwrap();
    let mut names: Vec<&str> = deps.split("[dependencies]").nth(1).unwrap().lines().filter_map(|l| l.split_once('=')).map(|(k, _)| k.trim().trim_end_matches(".workspace")).collect();
    names.sort();
    assert_eq!(names, ["csv", "log", "serde", "serde_json"], "no way out of this PC among what it's built with");
}
