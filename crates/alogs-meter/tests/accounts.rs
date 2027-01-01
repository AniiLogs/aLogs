//! Several people on one PC (account.rs, alogs_protocol::accounts): every record goes with the sign-in of the game
//! account it is of, whatever is logged in to the game when it goes, and never with anybody else's.

use alogs_meter::env::Env;
use alogs_meter::meter::{Args, Meter, Out};
use alogs_meter::submit::{Submitter, queue_name};
use alogs_protocol::accounts::{Accounts, Standing};
use alogs_pyval::{Value, dict};
use alogs_reader::ocr::NoOcr;
use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::Duration;

const ANN: &str = "100000001";
const BEN: &str = "100000002";

#[derive(Default)]
struct Said(Vec<(String, Value)>);
impl Out for Said {
    fn out(&mut self, kind: &str, v: Value) {
        self.0.push((kind.into(), v));
    }
}

/// What the site was sent: (sign-in, body), in order. With `gate`, each request is answered only once let through.
type Got = Arc<Mutex<Vec<(String, String)>>>;
fn site(gate: Option<Receiver<()>>) -> (String, Got) {
    let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}", l.local_addr().unwrap());
    let got = Got::default();
    let g = got.clone();
    std::thread::spawn(move || {
        for c in l.incoming() {
            let mut c = c.unwrap();
            let mut r = BufReader::new(c.try_clone().unwrap());
            let (mut who, mut len) = (String::new(), 0usize);
            loop {
                let mut h = String::new();
                r.read_line(&mut h).unwrap();
                if h == "\r\n" || h.is_empty() {
                    break;
                }
                let low = h.to_lowercase();
                if let Some(v) = low.strip_prefix("content-length:") {
                    len = v.trim().parse().unwrap();
                }
                if low.starts_with("authorization:") {
                    who = h.trim().rsplit(' ').next().unwrap().to_string();
                }
            }
            let mut body = vec![0; len];
            r.read_exact(&mut body).unwrap();
            g.lock().unwrap().push((who, String::from_utf8_lossy(&body).into_owned()));
            if let Some(gate) = &gate {
                let _ = gate.recv_timeout(Duration::from_secs(10));
            }
            let reply = r#"{"submissionId": "s1"}"#;
            let _ = write!(c, "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{reply}", reply.len());
        }
    });
    (url, got)
}

fn folder(name: &str, url: &str, accounts: &Accounts) -> PathBuf {
    let data = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&data);
    std::fs::create_dir_all(data.join("logs").join("fights")).unwrap();
    std::fs::write(data.join("logs").join("past_breaks_sent"), b"").unwrap();
    std::fs::write(data.join("settings.json"), format!(r#"{{"leaderboard": {{"submit": true, "api_url": "{url}"}}}}"#)).unwrap();
    std::fs::write(data.join("characters.json"), format!(r#"{{"{ANN}": {{"name": "Ann", "verified": true}}, "{BEN}": {{"name": "Ben", "verified": true}}}}"#)).unwrap();
    accounts.save(&data).unwrap();
    data
}

fn both() -> Accounts {
    let mut a = Accounts::default();
    a.signed_in("alb_ann", "Ann", Some(ANN)).unwrap();
    a.signed_in("alb_ben", "Ben", Some(BEN)).unwrap();
    a
}

fn run(uid: &str, id: &str) -> Value {
    dict([("kind", Value::Str("interlink_run".into())), ("clientRunId", Value::Str(id.into())), ("gameUid", Value::Str(uid.into())),
          ("players", Value::List(vec![])), ("server", Value::Str("x".into()))])
}

fn rank(uid: &str, points: i64) -> Value {
    dict([("kind", Value::Str("eggheist_season".into())), ("clientRunId", Value::Str("eggheist-S2".into())), ("cycle", Value::Str("S2".into())),
          ("gameUid", Value::Str(uid.into())), ("score", Value::Int(points)), ("server", Value::Str("x".into()))])
}

fn sender(s: &Arc<Submitter>) {
    let r = s.clone();
    std::thread::spawn(move || r.run());
}

fn until(what: &str, cond: impl Fn() -> bool) {
    for _ in 0..200 {
        if cond() {
            return;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    panic!("never: {what}");
}

/// Who sent the record with this text in it.
fn who_sent(got: &Got, text: &str) -> Vec<String> {
    got.lock().unwrap().iter().filter(|(_, b)| b.contains(text)).map(|(w, _)| w.clone()).collect()
}

fn meter(data: &Path) -> Meter {
    let env = Env::new(data.join("res"), data.to_path_buf());
    env.fixed_now.set(Some(1_800_000_000.0));
    let args = Args { cfg: alogs_protocol::settings::load(data), duration: 180.0, level: None, boss_id: None, replay: false,
                      no_submit: false, no_debug_frames: true, no_overlay: true, no_auto_click: true, player_log: PathBuf::new() };
    let mut m = Meter::new(env, args, Box::new(NoOcr), None);
    m.hold = alogs_capture::input::InputBlock::dry();
    m.submitter = Some(Submitter::new(data.to_path_buf()));
    m
}

fn a_run_of_anns(m: &Meter) -> PathBuf {
    let path = m.run_path("20270115_080000_MadeupBoss");
    std::fs::write(&path, format!(r#"{{"boss": "Made-up Boss", "puppetId": "2101", "level": 50, "uid": "{ANN}", "cycle": "c1", "started": "2027-01-15 08:00:00",
        "bossrush": true, "interlink_scene": true, "meter": {{"csv": "20270115_080000_MadeupBoss.csv", "damage": 1000, "seconds": 90.0, "dps": 11}},
        "result": {{"rating_stars": 3, "score": 1000, "time_s": 90, "cleared": true, "screenshot": null,
                    "players": [{{"slot": 0, "name": "Ann", "self": true, "stat": "DMG Dealt", "value": 1000}}]}}}}"#)).unwrap();
    path
}

/// The game's log says another account logged in, with neither the game nor aLogs started again: the run waiting to be
/// sent goes as the first account's, its name and sign-in go, and coming back brings them back with no setup.
#[test]
fn a_switch_in_the_middle_of_a_session_and_back() {
    let (url, got) = site(None);
    let data = folder("acc-switch", &url, &both());
    let mut m = meter(&data);
    let (tx, rx): (Sender<alogs_gamelog::Event>, _) = channel();
    m.events = Some(rx);
    let mut out = Said::default();
    let token = |m: &Meter| m.submitter.as_ref().unwrap().account.lock().unwrap().as_ref().map(|a| a.token.clone());

    tx.send(alogs_gamelog::Event::Uid(ANN.into())).unwrap();
    m.game_events(&mut out);
    assert_eq!((m.uid.as_deref(), m.character_name.as_deref(), token(&m).as_deref()), (Some(ANN), Some("Ann"), Some("alb_ann")));

    // a run of Ann's, its result read, waiting for its Battle Data
    let path = a_run_of_anns(&m);
    m.rs.pending_run = Some((path, 1_800_000_000.0));
    m.party = Some(Value::List(vec![]));
    m.egg.sent_at = 1.0;

    tx.send(alogs_gamelog::Event::Uid(BEN.into())).unwrap();
    m.game_events(&mut out);
    assert_eq!((m.uid.as_deref(), m.character_name.as_deref(), token(&m).as_deref()), (Some(BEN), Some("Ben"), Some("alb_ben")));
    assert!(m.rs.pending_run.is_none() && m.party.is_none() && m.egg.sent_at == 0.0, "nothing read of Ann's is left for Ben");

    let s = m.submitter.clone().unwrap();
    s.enqueue(&run(BEN, "ben-run"), None, None, None, None).unwrap();
    sender(&s);
    until("both sent", || !who_sent(&got, "ben-run").is_empty() && !who_sent(&got, "20270115_080000_MadeupBoss").is_empty());
    assert_eq!(who_sent(&got, "20270115_080000_MadeupBoss"), ["alb_ann"], "Ann's run, sent while Ben plays, is Ann's");
    assert_eq!(who_sent(&got, "ben-run"), ["alb_ben"]);

    // the game started again: nobody until its log says who
    tx.send(alogs_gamelog::Event::NewSession).unwrap();
    m.game_events(&mut out);
    assert_eq!((m.uid.as_deref(), m.character_name.as_deref(), token(&m)), (None, None, None), "never the last one's");

    tx.send(alogs_gamelog::Event::Uid(ANN.into())).unwrap();
    m.game_events(&mut out);
    assert_eq!((m.character_name.as_deref(), token(&m).as_deref()), (Some("Ann"), Some("alb_ann")), "back without any setup");
    s.stop.store(true, Ordering::SeqCst);
}

/// The Battle Parties and Aniimo read of one account are kept and sent as its own when another one logs in, and that one
/// starts from what is known of itself.
#[test]
fn a_switch_after_the_aniimo_page_was_read() {
    use alogs_meter::{aniimo_page as ap, battle_parties as bp};
    let (url, got) = site(None);
    let data = folder("acc-teams", &url, &both());
    let build = |n: &str, cp: i64| ap::Build { aniimo: format!("{n} · Basic Form"), at: 1, party: true, level: 70, cp, ..ap::Build::default() };
    let party = |n: &str| bp::Party { name: "One".into(), places: vec![bp::Place::Known(format!("{n} · Basic Form")); 4], total: Some(4), cp: None };
    ap::save(&ap::store_path(&data, BEN), &[build("Benling", 2000).json()], None).unwrap();
    bp::save(&bp::store_path(&data, BEN), &[vec![party("Benling")]], None).unwrap();
    let mut m = meter(&data);
    let mut out = Said::default();
    m.play_as(&mut out, ANN);
    m.teams_known(1.0);
    m.page.builds.push(build("Annling", 3000));
    m.parties.runs.push(vec![party("Annling")]);
    (m.page.changed_at, m.parties.changed_at) = (Some(1.0), Some(1.0));
    m.play_as(&mut out, BEN);
    m.teams_known(2.0);
    assert_eq!(m.page.builds.iter().map(|b| b.cp).collect::<Vec<_>>(), [2000], "Ben's own alone");
    assert_eq!(m.parties.runs, [vec![party("Benling")]]);
    assert_eq!((ap::load(&ap::store_path(&data, ANN)).len(), bp::load(&bp::store_path(&data, ANN)).len()), (1, 1), "put away as Ann's");
    let s = m.submitter.clone().unwrap();
    sender(&s);
    until("both lists sent", || who_sent(&got, "Annling").len() == 2);
    assert_eq!(who_sent(&got, "Annling"), ["alb_ann", "alb_ann"]);
    s.stop.store(true, Ordering::SeqCst);
}

/// A record on its way when the account changes arrives as its own account's, and so does what queued behind it.
#[test]
fn a_switch_with_a_record_on_its_way() {
    let (go, gate) = channel();
    let (url, got) = site(Some(gate));
    let data = folder("acc-flight", &url, &both());
    let s = Submitter::new(data);
    s.set_player(Some(ANN));
    s.enqueue(&run(ANN, "ann-1"), None, None, None, None).unwrap();
    s.enqueue(&run(ANN, "ann-2"), None, None, None, None).unwrap();
    sender(&s);
    until("the first is on its way", || !got.lock().unwrap().is_empty());
    s.set_player(Some(BEN));
    s.enqueue(&run(BEN, "ben-1"), None, None, None, None).unwrap();
    for _ in 0..6 {
        let _ = go.send(());
    }
    until("all sent", || s.pending() == 0);
    assert_eq!((who_sent(&got, "ann-1"), who_sent(&got, "ann-2"), who_sent(&got, "ben-1")),
               (vec!["alb_ann".into()], vec!["alb_ann".into()], vec!["alb_ben".into()]));
    s.stop.store(true, Ordering::SeqCst);
}

/// A game account nobody has signed in for: nothing is sent or queued for it, the other's sign-in never stands in, it is
/// said once over the game, and once its sign-in is chosen it works from then on.
#[test]
fn a_game_account_without_a_sign_in() {
    let (url, got) = site(None);
    let mut a = Accounts::default();
    a.signed_in("alb_ann", "Ann", Some(ANN)).unwrap();
    let data = folder("acc-unlinked", &url, &a);
    // (one of Ben's left in the queue, and Ann's behind it)
    std::fs::create_dir_all(data.join("logs/submit_queue")).unwrap();
    std::fs::write(data.join("logs/submit_queue/a_ben.json"), dict([("endpoint", Value::Str("submissions".into())), ("payload", run(BEN, "ben-old"))]).json_dumps()).unwrap();
    let mut m = meter(&data);
    m.set_uid(BEN);
    let s = m.submitter.clone().unwrap();
    assert_eq!(s.standing(BEN), (Standing::NotChosen, true));
    assert!(s.enqueue(&run(BEN, "ben-new"), None, None, None, None).is_none());
    s.link_character(BEN, "Ben", None);
    s.enqueue(&run(ANN, "ann-1"), None, None, None, None).unwrap();
    sender(&s);
    until("Ann's sent", || !who_sent(&got, "ann-1").is_empty());
    until("only Ben's waits", || s.pending() == 0);
    assert_eq!(got.lock().unwrap().iter().filter(|(_, b)| b.contains(BEN)).count(), 0, "nothing of Ben's went");

    let mut out = Said::default();
    let toasts = |o: &Said| o.0.iter().filter(|(k, _)| k == "toast").count();
    m.account_tick(&mut out, 1_800_000_001.0);
    assert_eq!(toasts(&out), 0, "not before aLogs has had time to give a first account its sign-in");
    m.account_tick(&mut out, 1_800_000_011.0);
    m.account_tick(&mut out, 1_800_000_012.0);
    assert_eq!(toasts(&out), 1);

    let mut a = Accounts::load(&data);
    a.signed_in("alb_ben", "Ben", Some(BEN)).unwrap();
    std::thread::sleep(Duration::from_millis(20));
    a.save(&data).unwrap();
    m.account_tick(&mut out, 1_800_000_013.0);
    assert_eq!(s.account.lock().unwrap().as_ref().map(|a| a.token.clone()).as_deref(), Some("alb_ben"));
    until("Ben's goes, as Ben's", || !who_sent(&got, "ben-old").is_empty());
    assert_eq!(who_sent(&got, "ben-old"), ["alb_ben"]);
    s.stop.store(true, Ordering::SeqCst);
}

/// One person with two game accounts under one Discord: both go with it, and their season ranks don't replace each
/// other in the queue.
#[test]
fn one_sign_in_for_two_game_accounts() {
    let (url, got) = site(None);
    let mut a = Accounts::default();
    let id = a.signed_in("alb_ann", "Ann", Some(ANN)).unwrap();
    a.choose(BEN, &id);
    let s = Submitter::new(folder("acc-two", &url, &a));
    assert_ne!(queue_name(&rank(ANN, 10)), queue_name(&rank(BEN, 20)));
    s.set_player(Some(ANN));
    s.enqueue(&rank(ANN, 10), None, None, None, None).unwrap();
    s.set_player(Some(BEN));
    s.enqueue(&rank(BEN, 20), None, None, None, None).unwrap();
    sender(&s);
    until("both", || got.lock().unwrap().len() >= 2);
    assert_eq!((who_sent(&got, ANN), who_sent(&got, BEN)), (vec!["alb_ann".into()], vec!["alb_ann".into()]));
    s.stop.store(true, Ordering::SeqCst);
}

/// The DPS meter is off.
struct MeterOff;
impl alogs_meter::meter::Frames for MeterOff {
    fn grab(&mut self, _: usize, _: Option<f64>) -> Option<alogs_pil::Image> { None }
    fn window(&mut self) -> Option<usize> { None }
    fn switched_off(&mut self) -> Option<bool> { Some(true) }
}

/// With the DPS meter and the leaderboards both off the game is read for the player's own record alone: nothing of
/// what is seen goes to the site, signed in or not. It goes as usual once one of them is on again.
#[test]
fn awake_for_the_own_record_alone_nothing_goes_out() {
    let (url, got) = site(None);
    let data = folder("acc-alone", &url, &both());
    let set = |submit: bool| std::fs::write(data.join("settings.json"), format!(r#"{{"leaderboard": {{"submit": {submit}, "api_url": "{url}"}}}}"#)).unwrap();
    set(false);
    let mut m = meter(&data);
    let s = m.submitter.clone().unwrap();
    sender(&s);
    let mut out = Said::default();
    m.keep_to_itself(true); // (as the meter starts)
    m.set_uid(ANN);
    m.step(&mut MeterOff, &mut out);
    assert!(m.kept_to_itself() && !m.capture_off, "awake, for the record alone");
    let look = alogs_pil::Image::new(alogs_pil::Mode::Rgb, 1920, 1080, &[40, 40, 40]);
    assert!(m.proof_crop(&look, 1920.0, 0.0, 1080.0, "menu", "").is_none());
    let queued = || std::fs::read_dir(data.join("logs/submit_queue")).unwrap().count();
    // (the saved name of the account that plays goes, as from a resting meter)
    until("the saved name", || !who_sent(&got, "\"Ann\"").is_empty() && s.pending() == 0 && queued() == 0);
    let before = (0, 1);
    assert_eq!(got.lock().unwrap().len(), 1);
    let all = |m: &mut Meter, s: &Submitter| {
        m.hwnd = Some(7); // (the game was started, and its window found)
        m.prove_name("Annika", "menu", None, false);
        s.character_stats(ANN, &dict([("level", Value::Int(30))]));
        s.sighting(ANN, "987654321098", "Wexley", 1_800_000_000.0);
        s.sim_teams(ANN, Value::List(vec![]));
        s.battle_parties(ANN, Value::List(vec![]));
        s.enqueue(&run(ANN, "alone"), None, None, None, None);
        s.enqueue_clip(Some(ANN), "interlink_run", "alone", 1, 1, 1.0, 1.0, "x.mp4");
        let open = m.window_for_presence().is_some();
        m.presence_tick(1_800_000_000.0, open, open);
    };
    all(&mut m, &s);
    std::thread::sleep(Duration::from_millis(600));
    assert_eq!((queued(), got.lock().unwrap().len()), before);
    assert!(!data.join("logs/characters").exists());
    m.egg.last.insert("egg_rank".into(), "seen".into());
    m.rs.last_scores.insert("Made-up Boss".into(), (Some(1), Some(2)));
    // the leaderboards are on again: what was seen meanwhile counts as not sent
    set(true);
    m.args.cfg = alogs_protocol::settings::load(&data);
    m.step(&mut MeterOff, &mut out);
    assert!(!m.kept_to_itself() && m.menu.proven.is_none() && m.presence_sent.is_none());
    assert!(m.egg.last.is_empty() && m.rs.last_scores.is_empty());
    until("the name goes", || !who_sent(&got, "Annika").is_empty());
    all(&mut m, &s);
    until("and the rest", || ["Wexley", "\"state\"", "\"teams\"", "\"level\""].iter().all(|t| !who_sent(&got, t).is_empty()));
    s.stop.store(true, std::sync::atomic::Ordering::SeqCst);
}

/// What a meter that rests has always sent goes on: online while the window it knew is there, "offline" at the end, and
/// the saved name when its account's sign-in comes. Never a name just read.
#[test]
fn what_a_resting_meter_sends_still_goes() {
    let (url, got) = site(None);
    let data = folder("acc-rests", &url, &both());
    let mut m = meter(&data);
    let s = m.submitter.clone().unwrap();
    sender(&s);
    m.set_uid(ANN);
    m.hwnd = Some(7);
    let tick = |m: &mut Meter, t: f64| {
        let there = m.window_for_presence() == Some(7);
        m.presence_tick(t, there, there);
    };
    tick(&mut m, 1_800_000_000.0);
    until("online", || who_sent(&got, "\"state\"").len() == 1 && who_sent(&got, "\"Ann\"").len() == 1);
    m.keep_to_itself(true);
    m.hwnd = Some(8); // (the game was started again: that is newly seen)
    tick(&mut m, 1_800_000_060.0);
    tick(&mut m, 1_800_000_130.0);
    until("online still", || who_sent(&got, "\"state\"").len() == 2);
    m.character_name = Some("Newly Read".into());
    s.link_character(ANN, "Newly Read", None);
    let mut a = both();
    a.signed_in("alb_ann2", "Ann", Some(ANN)).unwrap();
    std::thread::sleep(Duration::from_millis(20));
    a.save(&data).unwrap();
    m.account_tick(&mut Said::default(), 1_800_000_131.0);
    s.forget_linked();
    tick(&mut m, 1_800_000_132.0); // (under the new sign-in)
    m.play_as(&mut Said::default(), BEN); // (the game's log says so)
    until("offline, and the saved names", || !who_sent(&got, "offline").is_empty() && !who_sent(&got, "\"Ben\"").is_empty());
    assert!(who_sent(&got, "Newly Read").is_empty());
    s.stop.store(true, Ordering::SeqCst);
}

/// Says in turn what it can tell of the DPS meter's switch.
struct Told(Vec<Option<bool>>);
impl alogs_meter::meter::Frames for Told {
    fn grab(&mut self, _: usize, _: Option<f64>) -> Option<alogs_pil::Image> { None }
    fn window(&mut self) -> Option<usize> { None }
    fn switched_off(&mut self) -> Option<bool> { if self.0.is_empty() { None } else { self.0.remove(0) } }
}

/// aLogs' capture stands still for some seconds: whether the DPS meter is off can't be told then, and that never means
/// that it is on.
#[test]
fn a_switch_that_cant_be_read_never_ends_the_silence() {
    let (url, got) = site(None);
    let data = folder("acc-stall", &url, &both());
    let set = |m: &mut Meter, submit: bool| {
        std::fs::write(data.join("settings.json"), format!(r#"{{"leaderboard": {{"submit": {submit}, "api_url": "{url}"}}}}"#)).unwrap();
        m.args.cfg = alogs_protocol::settings::load(&data);
    };
    let mut m = meter(&data);
    let mut out = Said::default();
    set(&mut m, false);
    let s = m.submitter.clone().unwrap();
    sender(&s);
    m.keep_to_itself(true); // (as the meter starts)
    m.set_uid(ANN);
    let mut looks = Told(vec![None, None, Some(true), None, None, Some(true)]);
    for look in 0..6 {
        m.step(&mut looks, &mut out);
        assert!(m.kept_to_itself(), "look {look}");
        if look == 2 {
            m.prove_name("Annika", "menu", None, false);
        }
    }
    assert!(!m.capture_off, "and the record goes on");
    std::thread::sleep(Duration::from_millis(400));
    assert!(who_sent(&got, "Annika").is_empty() && alogs_meter::team::character_kept(&data, ANN));
    // (once it is on, a look that can't tell changes nothing either)
    let mut looks = Told(vec![Some(false), None]);
    for _ in 0..2 {
        m.step(&mut looks, &mut out);
        assert!(!m.kept_to_itself());
    }
    until("the name", || !who_sent(&got, "Annika").is_empty());
    // the leaderboards' own switch counts without that look
    m.step(&mut MeterOff, &mut out);
    assert!(m.kept_to_itself());
    set(&mut m, true);
    m.step(&mut Told(vec![]), &mut out);
    assert!(!m.kept_to_itself());
    s.stop.store(true, Ordering::SeqCst);
}

/// The player has said yes to a name that was read before both went off: that goes out, with its picture.
#[test]
fn a_name_the_player_confirms_goes_out_while_all_else_stays() {
    for rename in [true, false] {
        let (url, got) = site(None);
        let data = folder(if rename { "acc-yes-rename" } else { "acc-yes-link" }, &url, &both());
        let mut m = meter(&data);
        let s = m.submitter.clone().unwrap();
        sender(&s);
        m.set_uid(ANN);
        until("the saved name", || !who_sent(&got, "\"Ann\"").is_empty());
        let t = 1_800_000_000.0;
        let (link, yes) = (data.join("character_link.json"), data.join("character_rename.json"));
        if !rename {
            std::fs::write(&link, format!(r#"{{"request": {t}}}"#)).unwrap();
            m.link_poll(t);
        }
        let look = alogs_pil::Image::new(alogs_pil::Mode::Rgb, 1920, 1080, &[40, 40, 40]);
        for _ in 0..3 {
            m.game_menu("Mossy", &format!("UID: {ANN}"), Some(&look), 1920.0, 0.0, 1080.0, if rename { "menu" } else { "profile" }, true);
        }
        m.keep_to_itself(true);
        if rename {
            std::fs::write(&yes, format!(r#"{{"uid": "{ANN}", "name": "Mossy", "yes": true}}"#)).unwrap();
            m.rename_poll();
        } else {
            std::fs::write(&link, format!(r#"{{"request": {t}, "confirm": {{"uid": "{ANN}", "name": "Mossy"}}}}"#)).unwrap();
            m.link_poll(t + 5.0);
        }
        until("the new name", || !who_sent(&got, "Mossy").is_empty());
        assert!(got.lock().unwrap().iter().any(|(_, b)| b.contains("Mossy") && b.contains("image/")), "with its picture");
        assert!(m.kept_to_itself() && !alogs_meter::team::character_kept(&data, ANN));
        // (it is the account's saved name from now on)
        s.forget_linked();
        let n = who_sent(&got, "Mossy").len();
        let mut a = both();
        a.signed_in("alb_ann2", "Ann", Some(ANN)).unwrap();
        std::thread::sleep(Duration::from_millis(20));
        a.save(&data).unwrap();
        m.account_tick(&mut Said::default(), t + 6.0);
        until("the same again for a new sign-in", || who_sent(&got, "Mossy").len() > n);
        s.stop.store(true, Ordering::SeqCst);
    }
}

/// The settings can't be read for a moment: what is known counts on, and they are read again at the next look.
#[test]
fn settings_that_cant_be_read_change_nothing() {
    let (url, _) = site(None);
    let data = folder("acc-unread", &url, &both());
    let file = data.join("settings.json");
    let write = |text: &str| { std::thread::sleep(Duration::from_millis(20)); std::fs::write(&file, text).unwrap() };
    let dir = data.join("chosen");
    let good = |n: i64| format!(r#"{{"leaderboard": {{"submit": false, "api_url": "{url}"}}, "history": {{"enabled": true, "dir": {:?}, "dir_id": "a{n}"}}}}"#, dir.to_str().unwrap());
    write("{\"history\": {\"di");
    let mut m = meter(&data);
    m.keep_to_itself(true);
    m.set_uid(ANN);
    let mut out = Said::default();
    let look = |m: &mut Meter, out: &mut Said, t: f64| { m.env.fixed_now.set(Some(1_800_000_000.0 + t)); m.step(&mut Told(vec![Some(false)]), out) };
    // broken from the start: nothing is known of a folder, so nothing is written, and nothing goes out
    look(&mut m, &mut out, 2.0);
    m.history.wait_for_the_disk();
    assert!(m.settings_unread() && m.kept_to_itself());
    assert!(!data.join("history").exists() && !data.join("history-taken-over").exists());
    write(&format!("\u{feff}{}", good(1))); // (with the mark some editors put first)
    look(&mut m, &mut out, 4.0);
    assert!(!m.settings_unread() && !m.kept_to_itself());
    let known = m.args.cfg.get("history").get("dir").as_str().unwrap().to_string();
    assert_eq!(Some(known.as_str()), dir.to_str());
    write("");
    look(&mut m, &mut out, 6.0);
    assert_eq!(m.args.cfg.get("history").get("dir").as_str(), Some(known.as_str()));
    assert!(!m.settings_unread());
    write(&good(2));
    look(&mut m, &mut out, 8.0);
    assert_eq!(m.args.cfg.get("history").get("dir_id").as_str(), Some("a2"), "read once it can be");
    m.history_close();
}

/// The sender too: settings another program holds never read as "leaderboards off", and they are read again as soon as they
/// can be, although the file hasn't changed since.
#[test]
fn the_leaderboards_stay_on_while_the_settings_cant_be_read() {
    use std::os::windows::fs::OpenOptionsExt;
    let (url, _) = site(None);
    let data = folder("acc-held", &url, &both());
    let file = data.join("settings.json");
    let on = |s: &Submitter| s.account_of(ANN).is_some_and(|a| a.submit);
    let s = Submitter::new(data.clone());
    s.set_player(Some(ANN));
    assert!(on(&s) && s.config.lock().unwrap().is_some());
    std::thread::sleep(Duration::from_millis(20));
    std::fs::write(&file, format!(r#"{{"leaderboard": {{"submit": false, "api_url": "{url}"}}}}"#)).unwrap();
    let held = std::fs::OpenOptions::new().read(true).share_mode(0).open(&file).unwrap();
    s.refresh();
    assert!(on(&s) && s.config.lock().unwrap().is_some(), "what was read before holds");
    drop(held);
    s.refresh();
    assert!(!on(&s) && s.config.lock().unwrap().is_none(), "read again: they are off");
    // a file that is gone is a first start, and one that is broken says nothing
    std::fs::write(&file, "{\"leaderboard\": {\"sub").unwrap();
    s.refresh();
    assert!(!on(&s));
    std::fs::remove_file(&file).unwrap();
    assert!(!on(&s));
}

/// With the record switched off as well, or the game started again, what was read for it alone still doesn't go: only once
/// the DPS meter or the leaderboards are on again.
#[test]
fn what_was_read_alone_stays_here_until_a_plug_in_is_on() {
    let (url, got) = site(None);
    let data = folder("acc-then-off", &url, &both());
    let set = |m: &mut Meter, submit: bool, own: bool| {
        std::fs::write(data.join("settings.json"), format!(r#"{{"leaderboard": {{"submit": {submit}, "api_url": "{url}"}}, "history": {{"enabled": {own}}}}}"#)).unwrap();
        m.args.cfg = alogs_protocol::settings::load(&data);
    };
    let mut m = meter(&data);
    let mut out = Said::default();
    set(&mut m, false, true);
    let s = m.submitter.clone().unwrap();
    sender(&s);
    m.keep_to_itself(true); // (as the meter starts)
    m.set_uid(ANN);
    m.step(&mut MeterOff, &mut out);
    m.prove_name("Annika", "menu", None, false);
    // the game is started again, then the meter too
    m.new_session(&mut out);
    m.play_as(&mut out, ANN);
    assert_eq!(m.character_name.as_deref(), Some("Annika"), "known here");
    set(&mut m, false, false);
    m.step(&mut MeterOff, &mut out);
    assert!(m.kept_to_itself() && m.capture_off, "at rest, and still silent");
    m.close_held();
    std::thread::sleep(Duration::from_millis(400));
    assert!(who_sent(&got, "Annika").is_empty());
    // the meter is started again, all of it off
    let mut m = meter(&data);
    let s2 = m.submitter.clone().unwrap();
    sender(&s2);
    set(&mut m, false, false);
    m.keep_to_itself(true);
    m.set_uid(ANN);
    m.step(&mut MeterOff, &mut out);
    assert!(m.kept_to_itself() && alogs_meter::team::character_kept(&data, ANN));
    std::thread::sleep(Duration::from_millis(400));
    assert!(who_sent(&got, "Annika").is_empty());
    set(&mut m, true, false);
    m.step(&mut MeterOff, &mut out);
    assert!(!m.kept_to_itself());
    until("the name", || !who_sent(&got, "Annika").is_empty());
    assert!(!alogs_meter::team::character_kept(&data, ANN));
    s2.stop.store(true, Ordering::SeqCst);
    // a meter that only rests says nothing less than it always did
    set(&mut m, false, false);
    m.step(&mut MeterOff, &mut out);
    assert!(!m.kept_to_itself());
    s.stop.store(true, Ordering::SeqCst);
}

/// A run waits as the leaderboards go off. Then the game is started again and somebody else plays: it still goes once
/// they are on again, or as the meter closes, and as its own player's.
#[test]
fn a_run_put_away_outlives_its_game_session() {
    for closing in [false, true] {
        let (url, got) = site(None);
        let data = folder(if closing { "acc-away-closing" } else { "acc-away" }, &url, &both());
        let mut m = meter(&data);
        let mut out = Said::default();
        m.set_uid(ANN);
        let path = a_run_of_anns(&m);
        // (without the UID in it, as older ones are: then it is the one it was put away with)
        std::fs::write(&path, std::fs::read_to_string(&path).unwrap().replace(&format!(r#""uid": "{ANN}", "#), "")).unwrap();
        m.rs.pending_run = Some((path, 1_800_000_000.0));
        let note = dict([("kind", Value::Str("interlink_presence".into())), ("clientRunId", Value::Str("anns-note".into())), ("gameUid", Value::Str(ANN.into()))]);
        m.seat_note.pending = Some((1_799_999_000.0, m.ps.results, note, "20270115_070000_MadeupBoss".into()));
        m.keep_to_itself(true);
        m.seat_note_check(f64::INFINITY);
        m.new_session(&mut out);
        m.play_as(&mut out, BEN);
        m.ps.results += 1; // (another fight's)
        let bens = data.join("bens");
        m.rs.pending_run = Some((bens.clone(), 1_900_000_000.0)); // (read while nothing goes)
        let s = m.submitter.clone().unwrap();
        sender(&s);
        if closing {
            m.send_waiting_run();
            m.close_held();
            assert!(m.kept_to_itself());
        } else {
            m.keep_to_itself(false);
            assert_eq!((m.uid.as_deref(), m.rs.pending_run.as_ref().map(|r| &r.0)), (Some(BEN), Some(&bens)));
            m.seat_note_check(1_800_000_000.0);
            until("the note", || !who_sent(&got, "anns-note").is_empty());
        }
        until("the run", || !who_sent(&got, "20270115_080000_MadeupBoss").is_empty());
        assert_eq!(who_sent(&got, "20270115_080000_MadeupBoss"), ["alb_ann"]);
        s.stop.store(true, Ordering::SeqCst);
    }
}

/// The same player finishes another run before they are on again: the older one goes, and the newer waits on. A seat
/// note that is due goes first, not while nothing may.
#[test]
fn a_run_put_away_makes_room_for_a_newer_one() {
    let (url, got) = site(None);
    let data = folder("acc-newer", &url, &both());
    let mut m = meter(&data);
    m.set_uid(ANN);
    let s = m.submitter.clone().unwrap();
    sender(&s);
    m.rs.pending_run = Some((a_run_of_anns(&m), 1_800_000_000.0));
    m.keep_to_itself(true);
    // (seen while nothing goes: not to be lost to a check that can't send it)
    m.seat_note.pending = Some((1_799_999_000.0, m.ps.results, Value::None, "x".into()));
    m.seat_note_check(f64::INFINITY);
    assert!(m.seat_note.pending.is_some());
    let newer = data.join("newer");
    m.rs.pending_run = Some((newer.clone(), 1_900_000_000.0));
    m.keep_to_itself(false);
    assert_eq!(m.rs.pending_run.as_ref().map(|r| &r.0), Some(&newer));
    until("the older one", || !who_sent(&got, "20270115_080000_MadeupBoss").is_empty());
    // and with none of its own, somebody else's doesn't wait among theirs
    m.keep_to_itself(true);
    m.play_as(&mut Said::default(), BEN);
    m.keep_to_itself(false);
    assert!(m.rs.pending_run.is_none());
    s.stop.store(true, Ordering::SeqCst);
}

/// The leaderboards are turned off while a run waits for its Battle Data: it waits on, and goes once they are on again.
#[test]
fn a_run_waiting_to_be_sent_waits_on() {
    let (url, _) = site(None);
    let data = folder("acc-waiting", &url, &both());
    let mut m = meter(&data);
    m.set_uid(ANN);
    let (run, sent) = (Some((data.join("a"), 1_799_999_999.0)), Some((data.join("b"), 1_799_999_999.0)));
    (m.rs.pending_run, m.rs.followup) = (run.clone(), sent.clone());
    m.keep_to_itself(true);
    m.check_pending_run(1_800_000_000.0);
    m.check_followup(1_800_000_000.0);
    assert!(m.rs.pending_run.is_none() && m.rs.followup.is_none());
    m.keep_to_itself(false);
    assert_eq!((m.rs.pending_run.clone(), m.rs.followup.clone()), (run, sent));
}
