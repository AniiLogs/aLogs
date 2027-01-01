//! The sender against a local stand-in for the leaderboard API: a queued record goes up as multipart with its proof
//! pictures and leaves the queue; a 400 sets it aside as .rejected; a 500 keeps it for later.

use alogs_meter::submit::Submitter;
use alogs_pil::{Image, Mode};
use alogs_pyval::{Value, dict};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpListener;
use std::sync::{Arc, Mutex};
use std::time::Duration;

fn server(statuses: Vec<u16>) -> (String, Arc<Mutex<Vec<(String, Vec<u8>)>>>) {
    let l = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = format!("http://{}", l.local_addr().unwrap());
    let seen = Arc::new(Mutex::new(Vec::new()));
    let s2 = seen.clone();
    std::thread::spawn(move || {
        for (i, conn) in l.incoming().enumerate() {
            let mut c = conn.unwrap();
            let mut r = BufReader::new(c.try_clone().unwrap());
            let mut line = String::new();
            r.read_line(&mut line).unwrap();
            let mut len = 0;
            loop {
                let mut h = String::new();
                r.read_line(&mut h).unwrap();
                if h == "\r\n" || h.is_empty() {
                    break;
                }
                if let Some(v) = h.to_lowercase().strip_prefix("content-length:") {
                    len = v.trim().parse().unwrap();
                }
            }
            let mut body = vec![0; len];
            r.read_exact(&mut body).unwrap();
            s2.lock().unwrap().push((line.trim().to_string(), body));
            let st = *statuses.get(i).unwrap_or(&200);
            let reply = if st == 200 { r#"{"submissionId": "s1"}"# } else { r#"{"error": "no"}"# };
            let _ = write!(c, "HTTP/1.1 {st} X\r\nContent-Length: {}\r\nContent-Type: application/json\r\nConnection: close\r\n\r\n{reply}", reply.len());
        }
    });
    (addr, seen)
}

fn setup(api: &str, test: &str) -> std::path::PathBuf {
    // (named by the test too: two tests starting together read the same clock)
    let d = std::env::temp_dir().join(format!("alogs-submit-{test}-{}", uuid_like()));
    std::fs::create_dir_all(&d).unwrap();
    std::fs::write(d.join("settings.json"), format!(r#"{{"leaderboard": {{"submit": true, "token": "alb_test", "api_url": "{api}"}}}}"#)).unwrap();
    alogs_protocol::accounts::Accounts::from_one_sign_in("alb_test", &["1".into()]).save(&d).unwrap();
    let shot = Image::new(Mode::Rgb, 64, 36, &[10, 20, 30]);
    let mut png = Vec::new();
    {
        let mut e = png::Encoder::new(&mut png, 64, 36);
        e.set_color(png::ColorType::Rgb);
        e.write_header().unwrap().write_image_data(&shot.data).unwrap();
    }
    std::fs::write(d.join("shot.png"), png).unwrap();
    d
}

fn uuid_like() -> String {
    format!("{}", std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos())
}

fn payload() -> Value {
    dict([("kind", Value::Str("interlink_run".into())), ("clientRunId", Value::Str("run1".into())), ("players", Value::List(vec![])), ("gameUid", Value::Str("1".into())), ("server", Value::Str("x".into()))])
}

/// Waits until it is so, 30 s at most: the sender first looks by itself after 5 s, and a busy disk needs its time too.
fn wait_for(cond: impl Fn() -> bool) {
    for _ in 0..600 {
        if cond() {
            return;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
}

/// An update with the fight's evidence: its pictures as fight<n> (JPEG, as they are) and its log as fightlog
/// (application/gzip), only beside the result screen; once sent, their files are gone with the other proof.
#[test]
fn fight_evidence_goes_with_the_result_screen() {
    let (api, seen) = server(vec![200, 200]);
    let d = setup(&api, "fight");
    std::fs::create_dir_all(d.join("logs/screens")).unwrap();
    let jpg = |n: u8| {
        let mut out = Vec::new();
        jpeg_encoder::Encoder::new(&mut out, 80).encode(&[n; 16 * 8 * 3], 16, 8, jpeg_encoder::ColorType::Rgb).unwrap();
        out
    };
    std::fs::write(d.join("logs/screens/fight_x_1.jpg"), jpg(1)).unwrap();
    std::fs::write(d.join("logs/screens/fight_x_4.jpg"), jpg(4)).unwrap();
    std::fs::write(d.join("logs/screens/fightlog_x.csv.gz"), b"\x1f\x8bmade-up").unwrap();
    let s = Submitter::new(d.clone());
    let runner = s.clone();
    std::thread::spawn(move || runner.run());
    let fight = vec![(1, "logs/screens/fight_x_1.jpg".to_string()), (4, "logs/screens/fight_x_4.jpg".to_string())];
    // without the result screen nothing of it goes (the site takes it only beside one)
    s.enqueue_with_fight(&payload(), None, None, None, None, &fight, Some("logs/screens/fightlog_x.csv.gz"));
    wait_for(|| seen.lock().unwrap().len() >= 1 && s.pending() == 0);
    {
        let got = seen.lock().unwrap();
        let body = String::from_utf8_lossy(&got[0].1);
        assert!(!body.contains("fight1") && !body.contains("fightlog"), "no evidence part without the result screen");
    }
    for f in ["logs/screens/fight_x_1.jpg", "logs/screens/fight_x_4.jpg"] {
        std::fs::write(d.join(f), jpg(f.as_bytes()[21])).unwrap();
    }
    std::fs::write(d.join("logs/screens/fightlog_x.csv.gz"), b"\x1f\x8bmade-up").unwrap();
    s.enqueue_with_fight(&payload(), Some("shot.png"), None, None, None, &fight, Some("logs/screens/fightlog_x.csv.gz"));
    let q = std::fs::read_to_string(d.join("logs/submit_queue/interlink_run__run1.json")).unwrap();
    assert!(q.contains("\"fight\"") && q.contains("fight_x_4.jpg") && q.contains("\"fightlog\""), "{q}");
    wait_for(|| seen.lock().unwrap().len() >= 2 && s.pending() == 0);
    {
        let got = seen.lock().unwrap();
        let body = &got[1].1;
        let text = String::from_utf8_lossy(body);
        assert!(text.contains("name=\"evidence\"") && text.contains("name=\"fight1\"; filename=\"fight1.jpg\"\r\nContent-Type: image/jpeg"), "{}", &text[..300.min(text.len())]);
        assert!(text.contains("name=\"fight4\"") && !text.contains("name=\"fight2\""));
        assert!(text.contains("name=\"fightlog\"; filename=\"fightlog.csv.gz\"\r\nContent-Type: application/gzip\r\n\r\n\u{1f}\u{fffd}made-up"));
        let want = jpg(b'4');
        assert!(body.windows(want.len()).any(|w| w == want.as_slice()), "the picture goes as it is");
    }
    let files = ["logs/screens/fight_x_1.jpg", "logs/screens/fight_x_4.jpg", "logs/screens/fightlog_x.csv.gz"];
    wait_for(|| files.iter().all(|f| !d.join(f).exists())); // (its record goes first, then they)
    for f in files {
        assert!(!d.join(f).exists(), "{f} removed once sent");
    }
    s.stop.store(true, std::sync::atomic::Ordering::Relaxed);
}

/// A Holo-Battle Sim run's fights' evidence: queued apart from the run's own copy (which it doesn't replace) and sent
/// after it, its pictures as fight1..N (JPEG) and its logs as fightlog1..M (application/gzip), beside the result
/// screen; once sent, their files are gone with the other proof.
#[test]
fn sim_fights_go_after_the_run_as_parts_of_their_own() {
    let (api, seen) = server(vec![200, 200]);
    let d = setup(&api, "simfights");
    std::fs::create_dir_all(d.join("logs/screens")).unwrap();
    let jpg = |n: u8| {
        let mut out = Vec::new();
        jpeg_encoder::Encoder::new(&mut out, 80).encode(&[n; 16 * 8 * 3], 16, 8, jpeg_encoder::ColorType::Rgb).unwrap();
        out
    };
    let pics: Vec<(i64, String)> = (1..=40).map(|n| (n, format!("logs/screens/fight_s{}_{}.jpg", (n + 1) / 2, 2 - n % 2))).collect();
    for (n, f) in &pics {
        std::fs::write(d.join(f), jpg(*n as u8)).unwrap();
    }
    let logs: Vec<(i64, String)> = (1..=2).map(|n| (n, format!("logs/screens/fightlog_s{n}.csv.gz"))).collect();
    for (n, f) in &logs {
        std::fs::write(d.join(f), [b"\x1f\x8bmade-up ".as_slice(), n.to_string().as_bytes()].concat()).unwrap();
    }
    std::fs::copy(d.join("shot.png"), d.join("logs/screens/simfights_shot.png")).unwrap();
    let run = dict([("kind", Value::Str("sim_run".into())), ("clientRunId", Value::Str("sim-1-5".into())), ("gameUid", Value::Str("1".into())), ("server", Value::Str("x".into()))]);
    let s = Submitter::new(d.clone());
    s.enqueue(&run, Some("shot.png"), None, None, None);
    let mut upd = run.clone();
    if let Value::Dict(m) = &mut upd {
        m.insert("extra".into(), Value::json_loads(r#"{"fightShots": [{"n": 1, "t": 3.1, "fight": 1}], "fightLogs": [{"n": 1, "fight": 1, "rows": 11}]}"#).unwrap());
    }
    s.enqueue_sim_fights(&upd, "logs/screens/simfights_shot.png", &pics, &logs);
    assert!(d.join("logs/submit_queue/sim_run__sim-1-5.json").exists(), "the run's own copy stays queued");
    assert!(d.join("logs/submit_queue/sim_run__sim-1-5__fights.json").exists());
    let runner = s.clone();
    std::thread::spawn(move || runner.run());
    wait_for(|| seen.lock().unwrap().len() >= 2 && s.pending() == 0);
    {
        let got = seen.lock().unwrap();
        let first = String::from_utf8_lossy(&got[0].1);
        assert!(!first.contains("name=\"fight1\"") && !first.contains("fightShots"), "the run's copy first, without them");
        let body = &got[1].1;
        let text = String::from_utf8_lossy(body);
        assert!(text.contains("\"fightShots\": [{\"n\": 1, \"t\": 3.1, \"fight\": 1}]") && text.contains("\"fightLogs\""));
        assert!(text.contains("name=\"evidence\""));
        for n in 1..=40 {
            assert!(text.contains(&format!("name=\"fight{n}\"; filename=\"fight{n}.jpg\"\r\nContent-Type: image/jpeg")), "fight{n}");
        }
        assert!(!text.contains("name=\"fight41\"") && !text.contains("name=\"fightlog\";"));
        for n in 1..=2 {
            assert!(text.contains(&format!("name=\"fightlog{n}\"; filename=\"fightlog{n}.csv.gz\"\r\nContent-Type: application/gzip\r\n\r\n\u{1f}\u{fffd}made-up {n}")), "fightlog{n}");
        }
        let want = jpg(7);
        assert!(body.windows(want.len()).any(|w| w == want.as_slice()), "the pictures go as they are");
    }
    wait_for(|| pics.iter().chain(&logs).all(|(_, f)| !d.join(f).exists()) && !d.join("logs/screens/simfights_shot.png").exists());
    for f in pics.iter().chain(&logs).map(|p| &p.1).chain([&"logs/screens/simfights_shot.png".to_string()]) {
        assert!(!d.join(f).exists(), "{f} removed once sent");
    }
    s.stop.store(true, std::sync::atomic::Ordering::Relaxed);
}

#[test]
fn sends_and_sets_aside() {
    let (api, seen) = server(vec![200, 400, 500]);
    let d = setup(&api, "aside");
    let s = Submitter::new(d.clone());
    let runner = s.clone();
    std::thread::spawn(move || runner.run());
    s.enqueue(&payload(), Some("shot.png"), None, None, None);
    wait_for(|| s.pending() == 0);
    assert_eq!(s.pending(), 0, "sent and removed");
    {
        let got = seen.lock().unwrap();
        assert!(got[0].0.starts_with("POST /leaderboard/submissions"), "{}", got[0].0);
        let body = String::from_utf8_lossy(&got[0].1);
        assert!(body.contains("name=\"submission\"") && body.contains("\"clientRunId\": \"run1\"") && body.contains("name=\"evidence\""), "multipart body");
        assert!(body.contains("\"proofBoxes\""), "proof boxes go with an interlink run");
    }
    // a 400: set aside
    let p2 = dict([("kind", Value::Str("sim_run".into())), ("clientRunId", Value::Str("bad".into())), ("gameUid", Value::Str("1".into())), ("server", Value::Str("x".into()))]);
    s.enqueue(&p2, None, None, None, None);
    wait_for(|| d.join("logs/submit_queue/sim_run__bad.json.rejected").exists());
    assert!(d.join("logs/submit_queue/sim_run__bad.json.rejected").exists());
    // a 500: kept for later
    let p3 = dict([("kind", Value::Str("sim_run".into())), ("clientRunId", Value::Str("later".into())), ("gameUid", Value::Str("1".into())), ("server", Value::Str("x".into()))]);
    s.enqueue(&p3, None, None, None, None);
    wait_for(|| seen.lock().unwrap().len() >= 3);
    std::thread::sleep(Duration::from_millis(200));
    assert!(d.join("logs/submit_queue/sim_run__later.json").exists(), "kept after a 500");
    assert!(s.unreachable.load(std::sync::atomic::Ordering::SeqCst), "a 500: the site counts as unreachable");
    s.stop.store(true, std::sync::atomic::Ordering::Relaxed);
}

/// Your own lists: one the site doesn't take yet (404) stays and nothing waits for it, a newer one goes at once; one the site
/// turns down is set aside until the next one takes its place.
#[test]
fn a_list_the_site_does_not_take_waits_apart() {
    let (api, seen) = server(vec![404, 200, 400, 200]);
    let d = setup(&api, "lists");
    let s = Submitter::new(d.clone());
    let runner = s.clone();
    std::thread::spawn(move || runner.run());
    let send = |name: &str| s.battle_parties("1", Value::List(vec![dict([("name", Value::Str(name.into())), ("aniimo", Value::List(vec![Value::None; 4]))])]));
    let left = || std::fs::read_dir(d.join("logs/submit_queue")).unwrap().flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect::<Vec<_>>();
    let asked = |n: usize| wait_for(|| seen.lock().unwrap().len() >= n && s.pending() == 0);
    assert!(send("One"));
    asked(1);
    assert!(left().len() == 1 && left()[0].ends_with(".json") && s.pending() == 0, "kept, and nothing waits for it: {:?}", left());
    assert!(send("Two"));
    asked(2);
    assert!(left().is_empty(), "{:?}", left());
    assert!(send("Three"));
    asked(3);
    assert!(left().len() == 1 && left()[0].ends_with(".rejected"), "{:?}", left());
    assert!(send("Four"));
    asked(4);
    assert!(left().is_empty(), "{:?}", left());
    let got = seen.lock().unwrap();
    assert!(got.iter().all(|g| g.0.starts_with("POST /leaderboard/characters/battle-parties")));
    assert!(["One", "Two", "Three", "Four"].iter().zip(got.iter()).all(|(n, g)| String::from_utf8_lossy(&g.1).contains(n)));
    s.stop.store(true, std::sync::atomic::Ordering::Relaxed);
}

/// A list from another day still waits to be sent: by now another PC may have sent more. It goes only once it is known what the
/// site has, and is taken out where this PC's list is put to that.
#[test]
fn a_list_from_another_day_waits_until_it_is_known_what_the_site_has() {
    let (api, seen) = server(vec![200, 200]);
    let d = setup(&api, "lists-left");
    let list = || Value::List(vec![dict([("aniimo", Value::Str("Turbo · Basic Form".into()))])]);
    {
        let s = Submitter::new(d.clone());
        assert!(s.aniimo_builds("1", list()) && s.battle_parties("1", list()));
    }
    let left = || std::fs::read_dir(d.join("logs/submit_queue")).unwrap().flatten().count();
    let s = Submitter::new(d.clone());
    s.enqueue(&dict([("kind", Value::Str("sim_run".into())), ("clientRunId", Value::Str("run".into())), ("gameUid", Value::Str("1".into())), ("server", Value::Str("x".into()))]), None, None, None, None);
    let runner = s.clone();
    std::thread::spawn(move || runner.run());
    wait_for(|| !seen.lock().unwrap().is_empty());
    std::thread::sleep(std::time::Duration::from_millis(300));
    assert_eq!((seen.lock().unwrap().len(), left()), (1, 2), "the run alone");
    assert_eq!((s.lists_left("2"), s.lists_left("1"), s.lists_left("1")), ([false, false], [true, true], [false, false]));
    assert_eq!(left(), 0);
    assert!(s.battle_parties("1", list()));
    wait_for(|| seen.lock().unwrap().len() >= 2);
    s.stop.store(true, std::sync::atomic::Ordering::Relaxed);
}

/// Nor does a run wait for one the site can't take now: the lists go after it, and one that fails holds nothing up. With sending
/// off none is taken at all.
#[test]
fn a_list_the_site_fails_on_holds_nothing_up() {
    let (api, seen) = server(vec![200, 503, 200]);
    let d = setup(&api, "lists-fail");
    let s = Submitter::new(d.clone());
    let list = || Value::List(vec![dict([("aniimo", Value::Str("Turbo · Basic Form".into()))])]);
    assert!(s.aniimo_builds("1", list()) && s.battle_parties("1", list()));
    s.enqueue(&dict([("kind", Value::Str("sim_run".into())), ("clientRunId", Value::Str("run".into())), ("gameUid", Value::Str("1".into())), ("server", Value::Str("x".into()))]), None, None, None, None);
    let runner = s.clone();
    std::thread::spawn(move || runner.run());
    wait_for(|| seen.lock().unwrap().len() >= 3 && s.pending() == 0);
    let asked: Vec<String> = seen.lock().unwrap().iter().map(|g| g.0.split_whitespace().nth(1).unwrap_or("").to_string()).collect();
    assert_eq!(asked, ["/leaderboard/submissions", "/leaderboard/characters/aniimo", "/leaderboard/characters/battle-parties"]);
    let left: Vec<String> = std::fs::read_dir(d.join("logs/submit_queue")).unwrap().flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect();
    assert!(left.len() == 1 && left[0].starts_with("aniimo__") && left[0].ends_with(".json") && s.pending() == 0, "kept, and nothing waits for it: {left:?}");
    assert!(!s.unreachable.load(std::sync::atomic::Ordering::SeqCst), "the site is there");
    s.stop.store(true, std::sync::atomic::Ordering::Relaxed);
    let file = alogs_protocol::settings::settings_file(&d);
    let mut cfg: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&file).unwrap()).unwrap();
    cfg["leaderboard"]["submit"] = serde_json::json!(false);
    std::fs::write(&file, cfg.to_string()).unwrap();
    assert!(!s.takes_teams("1") && !s.aniimo_builds("1", list()));
}

/// A rejection (400) is the site answering: it doesn't count as the site being down; the next record through clears
/// a 503's mark.
#[test]
fn site_down_mark_comes_and_goes() {
    let (api, seen) = server(vec![400, 503, 200]);
    let d = setup(&api, "down");
    let s = Submitter::new(d.clone());
    let runner = s.clone();
    std::thread::spawn(move || runner.run());
    let p = |id: &str| dict([("kind", Value::Str("sim_run".into())), ("clientRunId", Value::Str(id.into())), ("gameUid", Value::Str("1".into())), ("server", Value::Str("x".into()))]);
    s.enqueue(&p("a"), None, None, None, None);
    wait_for(|| seen.lock().unwrap().len() >= 1);
    std::thread::sleep(Duration::from_millis(200));
    assert!(!s.unreachable.load(std::sync::atomic::Ordering::SeqCst), "a 400 is an answer");
    s.enqueue(&p("b"), None, None, None, None);
    wait_for(|| s.unreachable.load(std::sync::atomic::Ordering::SeqCst));
    assert!(s.unreachable.load(std::sync::atomic::Ordering::SeqCst), "a 503: down");
    s.enqueue(&p("c"), None, None, None, None);
    wait_for(|| !s.unreachable.load(std::sync::atomic::Ordering::SeqCst));
    assert!(!s.unreachable.load(std::sync::atomic::Ordering::SeqCst), "a record went through: back");
    s.stop.store(true, std::sync::atomic::Ordering::Relaxed);
}

/// A Sim run's pictures, made side by side before the send: every one of them still goes up.
#[test]
fn pictures_made_side_by_side_all_go() {
    let (api, seen) = server(vec![200]);
    let d = setup(&api, "side");
    for i in 1..=5 {
        std::fs::copy(d.join("shot.png"), d.join(format!("g{i}.png"))).unwrap();
    }
    let s = Submitter::new(d.clone());
    let runner = s.clone();
    std::thread::spawn(move || runner.run());
    let p = dict([("kind", Value::Str("sim_run".into())), ("clientRunId", Value::Str("pics".into())), ("gameUid", Value::Str("1".into())), ("server", Value::Str("x".into()))]);
    let g: Vec<String> = (1..=5).map(|i| format!("g{i}.png")).collect();
    s.enqueue(&p, Some("shot.png"), None, Some("shot.png"), Some(&g));
    wait_for(|| s.pending() == 0);
    let got = seen.lock().unwrap();
    let body = String::from_utf8_lossy(&got[0].1);
    for name in ["evidence", "evidence_full", "party", "gizmo1", "gizmo5"] {
        assert!(body.contains(&format!("name=\"{name}\"")), "{name} goes");
    }
    s.stop.store(true, std::sync::atomic::Ordering::Relaxed);
}

/// Once per install, the break counts of past Interlink runs (the saved fight logs' total, and each boss's count when
/// kept) go to submissions/breaks; a fight never sent, or one with no count, is left out; a second start sends none.
#[test]
fn past_runs_break_counts_go_once() {
    let (api, seen) = server(vec![200]);
    let d = setup(&api, "breaks");
    let fights = d.join("logs/fights");
    std::fs::create_dir_all(&fights).unwrap();
    let log = |name: &str, sent: bool, meter: &str| {
        std::fs::write(fights.join(format!("{name}.json")), format!(r#"{{"sent": {sent}, "cycle": "4002", "puppetId": "80000111", "meter": {meter}}}"#)).unwrap();
    };
    log("20261105_212534_OmegaJeburst", true, r#"{"csv": "20261105_212534_OmegaJeburst.csv", "breaks": 7, "bosses": []}"#);
    log("20261128_101010_AlphaGlameep", true, r#"{"csv": "20261128_101010_AlphaGlameep.csv", "breaks": 5, "bosses": [{"id": 80000120, "breaks": 2}, {"id": 80000121, "breaks": null}]}"#);
    log("20261128_111111_AlphaGlameep", false, r#"{"csv": "20261128_111111_AlphaGlameep.csv", "breaks": 3}"#);
    log("20261128_121212_AlphaGlameep", true, r#"{"csv": "20261128_121212_AlphaGlameep.csv"}"#);
    let s = Submitter::new(d.clone());
    assert!(d.join("logs/past_breaks_sent").exists());
    let runner = s.clone();
    std::thread::spawn(move || runner.run());
    wait_for(|| seen.lock().unwrap().len() >= 1 && s.pending() == 0);
    let got = seen.lock().unwrap().clone();
    assert_eq!(got.len(), 1);
    assert!(got[0].0.starts_with("POST /leaderboard/submissions/breaks "), "{}", got[0].0);
    let body = Value::json_loads(&String::from_utf8_lossy(&got[0].1)).unwrap();
    assert_eq!(
        body.json_dumps(),
        r#"{"runs": [{"clientRunId": "20261105_212534_OmegaJeburst", "breaks": 7}, {"clientRunId": "20261128_101010_AlphaGlameep", "breaks": 5, "bosses": [{"id": "80000120", "breaks": 2}]}]}"#
    );
    // the next start: nothing queued again
    let _again = Submitter::new(d.clone());
    assert_eq!(std::fs::read_dir(d.join("logs/submit_queue")).unwrap().flatten().filter(|e| e.file_name().to_string_lossy().starts_with("past_breaks")).count(), 0);
}
