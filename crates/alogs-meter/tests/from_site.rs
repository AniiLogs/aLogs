//! The player's own lists on two PCs: nothing either of them read gets lost, and none is sent before the site's are known.
//! Every name, CP and UID here is made up.

use alogs_meter::aniimo_page::{self as page, Build};
use alogs_meter::battle_parties::{self as bp, Party, Place, Run};
use alogs_meter::from_site::{self, FOLDER};
use alogs_meter::{env::Env, meter::{Args, Meter}};
use serde_json::{Value as J, json};
use std::path::{Path, PathBuf};

const UID: &str = "100200300";

fn party(name: &str, four: [(&str, i64); 4]) -> Party {
    let places = four.map(|(n, _)| if n.is_empty() { Place::Empty } else { Place::Known(format!("{n} · Basic Form")) }).to_vec();
    Party { name: name.into(), places, total: Some(four.iter().map(|f| f.1).sum()), cp: Some(four.map(|(n, cp)| (!n.is_empty()).then_some(cp)).to_vec()) }
}

fn build(name: &str, at: i64, cp: i64, potential: i64) -> Build {
    Build { aniimo: format!("{name} · Basic Form"), at, party: true, level: 70, cp, star: Some((5, 5)), personality: Some("ESFP".into()), potential: Some([potential; 6]), stats: Some([cp; 6]), ..Build::default() }
}

/// What the app leaves: as the site gives it back, without what each card says together.
fn answer(asked: f64, sent: f64, parties: &[Party], builds: &[Build]) -> J {
    let list: Vec<J> = parties.iter().map(|p| {
        let places: Vec<J> = p.places.iter().map(|q| match q { Place::Known(n) => json!(n), Place::Empty => json!(""), Place::Unknown => J::Null }).collect();
        json!({ "name": p.name, "aniimo": places, "cp": p.cp })
    }).collect();
    json!({ "version": 1, "asked": asked, "parties": { "sent": sent, "runs": [list] }, "aniimo": { "sent": sent, "aniimo": builds.iter().map(Build::json).collect::<Vec<_>>() } })
}

fn leave(data: &Path, v: &J) {
    std::fs::create_dir_all(data.join(FOLDER)).unwrap();
    std::fs::write(from_site::path(data, UID), v.to_string()).unwrap();
}

fn meter(name: &str) -> (Meter, PathBuf) {
    let data = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("from-site-{name}"));
    let _ = std::fs::remove_dir_all(&data);
    let args = Args { cfg: alogs_protocol::settings::defaults(), duration: 180.0, level: None, boss_id: None, replay: false, no_submit: true, no_debug_frames: true, no_overlay: true,
                      no_auto_click: true, player_log: PathBuf::new() };
    let mut m = Meter::new(Env::new(data.join("res"), data.clone()), args, Box::new(alogs_reader::ocr::NoOcr), None);
    m.uid = Some(UID.into());
    (m, data)
}

fn cps(m: &Meter) -> Vec<i64> {
    let mut all: Vec<i64> = m.page.builds.iter().map(|b| b.cp).collect();
    all.sort_unstable();
    all
}

#[test]
fn a_new_pc_goes_on_with_what_the_site_has() {
    let (mut m, data) = meter("new");
    let now = 1_800_000_000.0;
    let fire = party("Fire", [("Turbo", 3000), ("Leafy", 2000), ("", 0), ("", 0)]);
    let (turbo, leafy) = (build("Turbo", 100, 3000, 9), build("Leafy", 100, 2000, 9));
    m.teams_known(now);
    // something is read here before the site answered: kept on this PC, and not told as sent
    m.page.builds.push(build("Glacy", 1_800_000_001, 2500, 5));
    m.page.changed_at = Some(now + 1.0);
    m.aniimo_page_send(false, now + 2.0);
    let file = |p: PathBuf| serde_json::from_str::<J>(&std::fs::read_to_string(p).unwrap()).unwrap();
    assert_eq!(file(page::store_path(&data, UID))["sent"], J::Null);
    leave(&data, &answer(now + 3.0, 50.0, &[fire.clone()], &[turbo, leafy]));
    m.from_site(now + 4.0);
    assert!(!from_site::path(&data, UID).exists(), "taken once");
    assert_eq!(cps(&m), [2000, 2500, 3000]);
    assert_eq!(m.parties.runs, vec![vec![fire.clone()]], "its CP together is the sum of its four");
    (m.battle_parties_send(false, now + 5.0), m.aniimo_page_send(false, now + 5.0));
    assert_eq!((file(bp::store_path(&data, UID))["runs"][0][0]["name"].clone(), file(page::store_path(&data, UID))["aniimo"].as_array().unwrap().len()), (json!("Fire"), 3));
}

#[test]
fn what_was_read_later_counts_whichever_pc_it_was() {
    let (old, new) = (party("Fire", [("Turbo", 3000), ("Leafy", 2000), ("", 0), ("", 0)]), party("Fire", [("Turbo", 3000), ("Glacy", 2500), ("", 0), ("", 0)]));
    let other = party("Water", [("Hexxin", 1000), ("Leafy", 2000), ("", 0), ("", 0)]);
    for newer in [true, false] {
        let (here, site) = if newer { (&old, &new) } else { (&new, &old) };
        let mut runs: Vec<Run> = vec![vec![here.clone(), other.clone()]];
        from_site::parties(&mut runs, vec![vec![site.clone(), other.clone()]], newer);
        assert_eq!(runs, [[new.clone(), other.clone()]], "{newer}");
    }
    // one trained on the other PC since takes the place of the old one; one trained here stays
    let used = |_: &Build| false;
    let (before, after) = (build("Turbo", 100, 2500, 5), Build { potential: Some([5, 9, 5, 9, 5, 5]), ..build("Turbo", 200, 3000, 5) });
    for (here, site) in [(&before, &after), (&after, &before)] {
        let mut all = vec![here.clone()];
        from_site::aniimo(&mut all, vec![site.clone()], &used);
        assert_eq!(all, [after.clone()]);
    }
    // another one of its kind, read on the other PC: both stay
    let another = build("Turbo", 200, 2530, 6);
    for (here, site) in [(&before, &another), (&another, &before)] {
        let mut all = vec![here.clone()];
        from_site::aniimo(&mut all, vec![site.clone()], &used);
        assert_eq!(all, [before.clone(), another.clone()]);
    }
    // the same one: what was told later counts, what only the other PC read stays
    let (stats, mut skills) = (build("Turbo", 300, 3000, 9), build("Turbo", 200, 3000, 9));
    skills.second = Some(alogs_reader::aniimo_page::Skills { ultimate: Some("ui_skillicon_made_up".into()), ..Default::default() });
    let mut all = vec![stats.clone()];
    from_site::aniimo(&mut all, vec![skills.clone()], &used);
    assert_eq!(all, [Build { second: skills.second, ..stats }]);
}

#[test]
fn the_same_list_needs_nothing_and_an_old_answer_is_not_the_one_waited_for() {
    let (mut m, data) = meter("same");
    let now = 1_800_000_000.0;
    let (fire, water) = (party("Fire", [("Turbo", 3000), ("Leafy", 2000), ("", 0), ("", 0)]), party("Water", [("Hexxin", 1000), ("Leafy", 2000), ("", 0), ("", 0)]));
    let builds = [build("Turbo", 100, 3000, 9), build("Leafy", 100, 2000, 9), build("Hexxin", 100, 1000, 9)];
    // (two pieces of the list: what lies between them isn't known, and the site doesn't say so)
    bp::save(&bp::store_path(&data, UID), &[vec![fire.clone()], vec![water.clone()]], Some(50.0)).unwrap();
    page::save(&page::store_path(&data, UID), &builds.iter().map(Build::json).collect::<Vec<_>>(), Some(50.0)).unwrap();
    m.teams_known(now);
    leave(&data, &answer(now - 5000.0, 60.0, &[fire.clone(), water.clone()], &builds));
    m.from_site(now + 1.0);
    assert_eq!((m.parties.changed_at, m.page.changed_at, m.parties.runs.len()), (None, None, 2));
    // that one was from another day: the site could have more by now, so nothing goes yet
    m.page.changed_at = Some(now + 2.0);
    m.aniimo_page_send(false, now + 3.0);
    let sent = || serde_json::from_str::<J>(&std::fs::read_to_string(page::store_path(&data, UID)).unwrap()).unwrap()["sent"].clone();
    assert_eq!(sent(), J::Null);
    // the one of now says the same: it counts as sent without being sent
    leave(&data, &answer(now + 4.0, 60.0, &[fire, water], &builds));
    m.from_site(now + 5.0);
    m.page.changed_at = Some(now + 6.0);
    m.aniimo_page_send(false, now + 7.0);
    assert_eq!(sent(), json!((now + 7.0) as i64));
    // nothing there, and nonsense: nothing is lost, and what this PC has goes there
    let (mut m, data) = meter("nothing");
    m.teams_known(now);
    m.page.builds.push(builds[0].clone());
    for text in [json!({ "version": 1, "asked": now + 1.0 }).to_string(), "not a list".into()] {
        std::fs::create_dir_all(data.join(FOLDER)).unwrap();
        std::fs::write(from_site::path(&data, UID), text).unwrap();
        m.from_site(now + 2.0);
        assert_eq!((m.page.builds.len(), m.page.changed_at, m.parties.changed_at), (1, Some(now + 2.0), None));
    }
}

/// So much was changed in a party that only its name tells it, and it has no neighbour that is known.
#[test]
fn a_party_changed_on_another_pc_does_not_stand_there_twice() {
    let (old, new) = (party("Fire", [("Turbo", 3000), ("Leafy", 2000), ("", 0), ("", 0)]), party("Fire", [("Turbo", 3000), ("Glacy", 2500), ("", 0), ("", 0)]));
    let (water, ice) = (party("Water", [("Hexxin", 1000), ("Leafy", 2000), ("", 0), ("", 0)]), party("Ice", [("Puffby", 900), ("", 0), ("", 0), ("", 0)]));
    // alone on both, whichever is later
    for newer in [true, false] {
        let (here, site) = if newer { (&old, &new) } else { (&new, &old) };
        let mut runs: Vec<Run> = vec![vec![here.clone()]];
        from_site::parties(&mut runs, vec![vec![site.clone()]], newer);
        assert_eq!(runs, [[new.clone()]], "{newer}");
    }
    // a piece of the list here, the whole one there: its place in the list stays
    let mut runs: Vec<Run> = vec![vec![old.clone()], vec![ice.clone()]];
    from_site::parties(&mut runs, vec![vec![water.clone(), new.clone(), ice.clone()]], true);
    assert_eq!(runs, [[water.clone(), new.clone(), ice.clone()]]);
    let mut runs: Vec<Run> = vec![vec![new.clone()]];
    from_site::parties(&mut runs, vec![vec![water.clone(), old.clone(), ice.clone()]], false);
    assert_eq!(runs, [[water.clone(), new.clone(), ice.clone()]]);
    // two that the player gave the same name are two
    let twin = Party { name: "Fire".into(), ..ice.clone() };
    let mut runs: Vec<Run> = vec![vec![old.clone(), twin.clone()]];
    from_site::parties(&mut runs, vec![vec![old.clone(), twin.clone()]], true);
    assert_eq!(runs, [[old.clone(), twin.clone()]]);
}

/// The site gives the list back poorer than it got it: it doesn't know an Aniimo of today's game update, and where no form was
/// told it has the basic one.
#[test]
fn this_pcs_own_list_back_from_the_site_takes_nothing_away() {
    let now = 1_800_000_000.0;
    let mut fire = party("Fire", [("Turbo", 3000), ("Novel", 2000), ("", 0), ("", 0)]);
    fire.places[0] = Place::Known("Turbo".into());
    let poorer = Party { places: vec![Place::Known("Turbo · Basic Form".into()), Place::Unknown, Place::Empty, Place::Empty], cp: Some(vec![Some(3000), None, None, None]), total: None, ..fire.clone() };
    let (mut m, data) = meter("own");
    bp::save(&bp::store_path(&data, UID), &[vec![fire.clone()]], Some(50.0)).unwrap();
    m.teams_known(now);
    // (the site's clock is ahead: its list looks later)
    leave(&data, &answer(now + 1.0, 4e9, &[poorer.clone()], &[]));
    m.from_site(now + 2.0);
    assert_eq!((&m.parties.runs, m.parties.changed_at), (&vec![vec![fire.clone()]], None), "nothing changed, nothing to send");
    // another PC changed something else in it since: what the site doesn't know stays as this one read it
    let water = party("Water", [("Hexxin", 1000), ("Leafy", 2000), ("", 0), ("", 0)]);
    fire.places[0] = Place::Known("Turbo · Basic Form".into());
    bp::save(&bp::store_path(&data, UID), &[vec![fire.clone()]], Some(50.0)).unwrap();
    let args = Args { cfg: alogs_protocol::settings::defaults(), duration: 180.0, level: None, boss_id: None, replay: false, no_submit: true, no_debug_frames: true, no_overlay: true, no_auto_click: true, player_log: PathBuf::new() };
    let mut m = Meter::new(Env::new(data.join("res"), data.clone()), args, Box::new(alogs_reader::ocr::NoOcr), None);
    m.uid = Some(UID.into());
    m.teams_known(now);
    leave(&data, &answer(now + 1.0, 60.0, &[poorer, water.clone()], &[]));
    m.from_site(now + 2.0);
    assert_eq!(m.parties.runs, vec![vec![fire, water]]);
}
