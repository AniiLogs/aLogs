//! Runs the player's own account on the site has, brought into the record: what the site's answer says of a run, which
//! run here it is, and what is missing here. Plain data in both directions: who asks the site isn't known here, and
//! nothing here goes there.
//!
//! Which run is which goes by its id, or by the very second and the clear time. Never by what is merely near: there are
//! days with a run every few minutes. Nothing a run here says is ever changed; what an earlier one lacks can be added.

use crate::import::{facts, fight_id, screen_of};
use crate::store::{Gone, Page};
use crate::track::by_screen;
use crate::{BATTLE_PICTURE, Choice, INTERLINK, MATES, Outcome, Place, RESULT_PICTURE, Run, SIM, Why};
use serde_json::{Value, json};
use std::collections::{HashMap, HashSet};
use std::io;

/// Two clear times this near are the same one (the site has hundredths).
const SAME_TIME_S: f64 = 0.02;
/// A Holo Battle Sim win is sent at the latest this long after its screen.
const SENT_WITHIN_S: f64 = 180.0;
/// How much longer than its clear time a Sim run may have taken from its first level to its sending.
const BETWEEN_LEVELS_S: f64 = 600.0;
/// An Interlink fight whose bar was lost and found isn't older than this when it is.
const A_FIGHT_S: f64 = 240.0;

/// A run as the site has it.
#[derive(Clone, Debug, PartialEq)]
pub struct Theirs {
    /// The site's own id of it.
    pub site_id: String,
    pub run: Run,
    /// Which of its pictures the site has.
    pub pictures: Vec<Page>,
}

/// The PC's local time, both ways: as digits (`20261027185320`), as ids have it.
pub struct Clock<'a> {
    pub digits: &'a dyn Fn(f64) -> String,
    pub unix: &'a dyn Fn(&str) -> Option<f64>,
}

fn text(v: &Value) -> Option<String> {
    v.as_str().map(str::trim).filter(|s| !s.is_empty()).map(str::to_string)
}

/// One run of the site's answer. None: not a kind the record has, or without what tells which run it is.
/// How it ended is worked out by the record's own rules, from a summary in the shape the meter writes.
pub fn read(v: &Value, clock: &Clock) -> Option<Theirs> {
    let (site_id, theirs) = (text(&v["id"])?, text(&v["clientRunId"])?);
    let sim = match v["kind"].as_str()? {
        "interlink_run" => false,
        "sim_run" => true,
        _ => return None,
    };
    let sent = v["at"].as_f64().filter(|t| *t > 0.0);
    let (id, at) = if sim {
        // (`sim-<uid>-<unix>`: the second the older files have it under)
        let at = theirs.rsplit('-').next().and_then(|t| t.parse::<u32>().ok()).map(f64::from).or(sent)?;
        (format!("s{}", (clock.digits)(at)), at)
    } else {
        let id = fight_id(&theirs);
        // (longer than an id can be here: made up)
        if !id.contains(|c: char| c.is_ascii_digit()) || id.len() > 80 {
            return None;
        }
        (id, sent?)
    };
    let list = |v: &Value| v.as_array().cloned().unwrap_or_default();
    let (players, lineup) = (list(&v["players"]), list(&v["lineup"]));
    let read = |k: &str| !v[k].is_null();
    // (nothing of a result screen: then none was read)
    let result = if ["cleared", "score", "stars", "timeS"].iter().any(|k| read(k)) || !players.is_empty() {
        json!({ "cleared": v["cleared"], "time_s": v["timeS"], "rating_stars": v["stars"], "star_cap": v["starCap"], "score": v["score"], "ended_by_leader": v["endedByLeader"],
            "players": players.iter().map(|p| json!({ "name": p["name"], "self": p["self"], "ai": p["ai"], "stat": p["stat"], "value": p["value"] })).collect::<Vec<_>>() })
    } else {
        Value::Null
    };
    let cards: Vec<Value> = players
        .iter()
        .enumerate()
        .filter(|(_, p)| ["avgDps", "breakValue", "damageTaken", "heal"].iter().any(|k| p[k].is_number()))
        .map(|(n, p)| json!({ "player": n, "name": p["name"], "self": p["self"], "ai": p["ai"], "avg_dps": p["avgDps"], "break": p["breakValue"], "taken": p["damageTaken"], "heal": p["heal"] }))
        .collect();
    let boss = |b: &Value| json!({ "id": b["id"], "name": b["name"] });
    let second = &v["second"];
    let bosses = if text(&second["id"]).or(text(&second["name"])).is_some() { vec![boss(&v["boss"]), boss(second)] } else { vec![] };
    // the party goes by the players' seats, so two of one name (bots) can be told apart too
    let seat = |n: usize, p: &Value| players.get(n).filter(|q| lineup.len() == players.len() && q["name"] == p["name"]).map(|_| n);
    // (an Interlink team begins with the player's own lead there; here it holds the others, and the lead is in the party)
    let team: Vec<Value> = list(&v["team"]).into_iter().skip(usize::from(!sim)).collect();
    let summary = json!({
        "boss": v["boss"]["name"], "puppetId": v["boss"]["id"], "level": v["boss"]["level"], "cycle": v["week"], "result": result, "battle_data": { "players": cards },
        "party": lineup.iter().enumerate().map(|(n, p)| json!({ "player": seat(n, p), "name": p["name"], "self": p["self"], "ai": p["ai"], "aniimo": p["aniimo"], "cp": p["cp"] })).collect::<Vec<_>>(),
        "meter": { "bosses": bosses, "time_limit_s": v["timeLimitS"] }, "team": team,
    });
    let mut run = Run::new(id, if sim { SIM } else { INTERLINK }, at);
    (run.earlier, run.from_site) = (true, true);
    facts(&summary, &mut run);
    if sim {
        run.boss.name = text(&v["trial"]);
        run.difficulty = text(&v["difficulty"]);
        run.start_not_seen = true;
        // (only wins are sent)
        run.end(at, Outcome::Cleared, None);
    } else {
        run.damage = v["damage"].as_f64().filter(|d| *d > 0.0).map(|d| d as i64);
        run.team_dps = v["teamDps"].as_f64().filter(|d| *d > 0.0).map(|d| d.round() as i64).or_else(|| run.damage.zip(run.time_s.filter(|t| *t > 1.0)).map(|(d, t)| (d as f64 / t).round() as i64));
        run.start_not_seen = v["fromStart"].as_bool() == Some(false);
        let (how, why) = screen_of(&summary, 180.0).map_or((Outcome::Unknown, Some(Why::NoResult)), |s| by_screen(&s, None));
        if (how, why) == (Outcome::Cleared, None) {
            run.left = Some(0.0);
        }
        run.end(at + run.time_s.unwrap_or(0.0), how, why);
    }
    let pictures = list(&v["pictures"]);
    let has = |k: &str| pictures.iter().any(|p| p.as_str() == Some(k));
    let pictures = [("result", Page::Result), ("battle", Page::Battle)].into_iter().filter(|(k, p)| has(k) && !(sim && *p == Page::Battle)).map(|(_, p)| p).collect();
    Some(Theirs { site_id, run, pictures })
}

/// What the record has of a character: its runs, their pictures (`Page::stem`) and the runs that were deleted.
pub struct Here {
    pub runs: Vec<Run>,
    pub gone: HashSet<String>,
    /// When the deleted ones were, where that was written down.
    pub gone_at: HashMap<String, Gone>,
    pub pictures: HashSet<String>,
    /// Since when the record sees runs itself (unix s). A deleted one of which only the id is left: from before, that is
    /// when it ended (the older files' Sim wins), from then on when it began.
    pub since: f64,
}

impl Here {
    /// The folder has to be there: without it nobody can say what is missing.
    pub fn read(place: &Place, uid: &str, since: f64) -> io::Result<Here> {
        let mut here = Here { runs: vec![], gone: HashSet::new(), gone_at: HashMap::new(), pictures: HashSet::new(), since };
        // (what waits first: carried to the folder in between it is seen twice, the other way round not at all)
        for store in [place.waiting(), place.main()] {
            let (l, pictures) = place.read_surely(store, uid)?;
            let more: Vec<Run> = l.runs.into_iter().filter(|r| !here.runs.iter().any(|h| h.id == r.id)).collect();
            here.runs.extend(more);
            here.gone.extend(l.gone);
            here.gone_at.extend(l.gone_at);
            here.pictures.extend(pictures.into_keys());
        }
        here.runs.retain(|r| !here.gone.contains(&r.id));
        here.runs.sort_by(|a, b| a.at.total_cmp(&b.at));
        // (the note can be younger than the record: the folder was away then, or came from another aLogs)
        here.since = here.runs.iter().filter(|r| !r.earlier).map(|r| r.at).fold(since, f64::min);
        Ok(here)
    }
}

/// The same Holo Battle Sim win, both by when it was over: the same second and the same clear time.
pub fn same_sim(a: &Run, b: &Run) -> bool {
    // (one id is one second of the PC's clock, also in the hour that comes twice in autumn)
    let second = (a.at - b.at).abs() <= 1.0 || a.id == b.id;
    a.kind == SIM && b.kind == SIM && second && a.time_s.zip(b.time_s).is_none_or(|(a, b)| near(a, b))
}

/// An older file's win, read when the PC was in another time zone: whole quarter hours off, with the same clear time.
fn same_elsewhere(a: &Run, b: &Run) -> bool {
    let apart = (a.at - b.at).abs();
    let quarters = apart % 900.0;
    a.kind == SIM && b.kind == SIM && apart <= 26.0 * 3600.0 && quarters.min(900.0 - quarters) <= 1.0 && a.time_s.zip(b.time_s).is_some_and(|(a, b)| near(a, b))
}

/// Is this the player's own record of a Sim win the site has? One of an older file has the time it was over, one the
/// record saw itself ends a little before it is sent.
pub fn the_win(own: &Run, site: &Run) -> bool {
    if own.kind != SIM || site.kind != SIM || own.from_site {
        return false;
    }
    if own.earlier {
        return same_sim(own, site) || same_elsewhere(own, site);
    }
    let same_time = own.time_s.zip(site.time_s).is_some_and(|(a, b)| near(a, b));
    own.result == Some(Outcome::Cleared) && same_time && (-5.0..SENT_WITHIN_S).contains(&after(own, site))
}

/// How long after the own win's end the site's was sent.
fn after(own: &Run, site: &Run) -> f64 {
    site.at - own.ended.unwrap_or(f64::MIN)
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() <= SAME_TIME_S + 1e-6
}

/// The run here with what it lacks and the site has. None: nothing. Only for runs of older files, which no meter goes on
/// writing, and only what is empty: their old aLogs didn't write it down, or read points that can't be.
pub fn filled(here: &Run, theirs: &Run, mates: bool) -> Option<Run> {
    if !here.earlier {
        return None;
    }
    let mut run = here.clone();
    if run.kind == SIM && run.team.is_empty() {
        run.team = theirs.team.clone();
    }
    run.star_cap = run.star_cap.or(theirs.star_cap);
    if run.partner.is_none() {
        run.partner = theirs.partner.clone();
    }
    if run.score.is_none() && run.stars == theirs.stars {
        run.score = theirs.score;
    }
    if run.party.is_empty() && run.cards.is_empty() && !run.mates_left_out {
        (run.party, run.cards) = (theirs.party.clone(), theirs.cards.clone());
        if !mates {
            run = run.without_mates();
        }
    }
    (run != *here).then_some(run)
}

#[derive(Debug, PartialEq)]
enum Which<'a> {
    Here(&'a Run),
    /// The player deleted it.
    Deleted,
    Missing,
}

fn which<'a>(theirs: &Run, here: &'a Here, clock: &Clock) -> Which<'a> {
    if here.gone.contains(&theirs.id) {
        return Which::Deleted;
    }
    // what was written down of the deleted ones, and the times in the others' ids
    let noted = here.gone_at.iter().map(|(id, g)| {
        let mut r = Run::new(id.clone(), if id.starts_with('s') { SIM } else { INTERLINK }, g.at);
        (r.earlier, r.time_s) = (g.earlier, g.time_s);
        (r.result, r.ended) = (Some(Outcome::Cleared), g.ended);
        r
    });
    let gone = |kind: char| here.gone.iter().filter(|g| !here.gone_at.contains_key(*g)).filter_map(move |g| (clock.unix)(&g.strip_prefix(kind)?.chars().filter(char::is_ascii_digit).take(14).collect::<String>()));
    let own = |kind: char| gone(kind).filter(|t| *t >= here.since);
    if theirs.kind == INTERLINK {
        if let Some(r) = here.runs.iter().find(|r| r.id == theirs.id) {
            return Which::Here(r);
        }
        // its bar was lost and found: what was sent has the id of the attempt's last fight, begun in the middle
        let within = |r: &&Run| r.kind == INTERLINK && !r.earlier && r.at <= theirs.at && r.ended.is_some_and(|e| theirs.at <= e);
        if let Some(r) = here.runs.iter().find(within) {
            return Which::Here(r);
        }
        if noted.into_iter().any(|r| within(&&r)) {
            return Which::Deleted;
        }
        let of_a_deleted_one = theirs.start_not_seen && own('i').any(|t| (0.0..=A_FIGHT_S).contains(&(theirs.at - t)));
        return if of_a_deleted_one { Which::Deleted } else { Which::Missing };
    }
    if let Some(r) = here.runs.iter().find(|r| r.earlier && same_sim(r, theirs)) {
        return Which::Here(r);
    }
    if let Some(r) = here.runs.iter().filter(|r| the_win(r, theirs)).min_by(|a, b| after(a, theirs).abs().total_cmp(&after(b, theirs).abs())) {
        return Which::Here(r);
    }
    // (a run of the player's own that began while the win was going on can only be that win)
    let time = theirs.time_s.unwrap_or(0.0);
    let deleted = noted.into_iter().any(|r| the_win(&r, theirs))
        || gone('s').any(|t| (theirs.at - t).abs() <= 1.0)
        || own('s').any(|t| (-5.0..=time + BETWEEN_LEVELS_S).contains(&(theirs.at - t)));
    if deleted { Which::Deleted } else { Which::Missing }
}

/// A picture that is missing here: the site's id of the run, the record's, and which of the two.
#[derive(Clone, Debug, PartialEq)]
pub struct Picture {
    pub site_id: String,
    pub id: String,
    pub page: Page,
}

/// What the site has and the record doesn't.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Missing {
    /// How many runs the site has, of the kinds the player keeps.
    pub all: usize,
    pub runs: Vec<Run>,
    /// Runs that are here, with what they lacked. They come along, and are no reason to ask.
    pub filled: Vec<Run>,
    /// Newest first.
    pub pictures: Vec<Picture>,
}

impl Missing {
    pub fn is_empty(&self) -> bool {
        self.runs.is_empty() && self.pictures.is_empty()
    }
}

pub fn missing(theirs: &[Theirs], here: &Here, choice: &Choice, clock: &Clock) -> Missing {
    missing_of(theirs, here, choice, clock, &|_| true)
}

/// Of the runs that are wanted alone. Which run is which is still told among all of them, so that a choice never takes one
/// for its neighbour or makes it a second time.
pub fn missing_of(theirs: &[Theirs], here: &Here, choice: &Choice, clock: &Clock, want: &dyn Fn(&Run) -> bool) -> Missing {
    let mut unwanted: HashSet<String> = HashSet::new();
    let mut out = Missing::default();
    let mut pictures: Vec<(f64, Picture)> = vec![];
    let mut wanted: HashSet<String> = HashSet::new();
    let mut taken: HashSet<String> = here.runs.iter().map(|r| r.id.clone()).chain(here.gone.iter().cloned()).collect();
    let part = |p: Page| if p == Page::Result { RESULT_PICTURE } else { BATTLE_PICTURE };
    for t in theirs.iter().filter(|t| choice.records(&t.run.kind)) {
        out.all += 1;
        let wants = want(&t.run);
        let (id, left_out) = match which(&t.run, here, clock) {
            Which::Deleted => continue,
            Which::Here(r) => {
                out.filled.extend(filled(r, &t.run, choice.keeps(MATES)).filter(|f| wants && !out.filled.iter().any(|o| o.id == f.id)));
                (r.id.clone(), r.left_out.clone())
            }
            Which::Missing => {
                // (the same run twice in the answer: once)
                if let Some(r) = out.runs.iter().find(|r| if t.run.kind == SIM { same_sim(r, &t.run) } else { r.id == t.run.id }) {
                    if wants {
                        unwanted.remove(&r.id);
                    }
                    (r.id.clone(), vec![])
                } else {
                    let mut run = t.run.clone();
                    // two Sim wins of one second: an id is never given twice
                    let mut n = 1;
                    while !taken.insert(run.id.clone()) {
                        run.id = format!("{}_{n}", t.run.id);
                        n += 1;
                    }
                    let id = run.id.clone();
                    if !wants {
                        unwanted.insert(id.clone());
                    }
                    out.runs.push(if choice.keeps(MATES) { run } else { run.without_mates() });
                    (id, vec![])
                }
            }
        };
        for page in t.pictures.iter().copied().filter(|p| wants && choice.keeps(part(*p)) && !left_out.iter().any(|l| l == part(*p))) {
            let stem = page.stem(&id);
            if !here.pictures.contains(&stem) && wanted.insert(stem) {
                pictures.push((t.run.at, Picture { site_id: t.site_id.clone(), id: id.clone(), page }));
            }
        }
    }
    out.runs.retain(|r| !unwanted.contains(&r.id));
    pictures.sort_by(|a, b| b.0.total_cmp(&a.0));
    out.pictures = pictures.into_iter().map(|(_, p)| p).collect();
    out
}
