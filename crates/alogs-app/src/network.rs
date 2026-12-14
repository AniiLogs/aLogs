//! General Settings › Network: a ping to the game's servers.
//!
//! The game never writes its own ping anywhere (its signal bars use a number it keeps in memory; checked on 4 Dec
//! 2026 in its scripts and in every file it wrote while playing). So aLogs measures it itself, without touching the
//! game: it times a TCP connect to the game's message server (alogs_gamelog::net::ping). The area servers (shared
//! world, own world, dungeons) answer neither TCP nor ping, and every area can have its own; for those, the page
//! shows how long the game's own handshake with each took, from Player.log (alogs_gamelog::net).
//!
//! The page asks every few seconds while the Network tab is open; nothing runs otherwise, or while the game isn't, but
//! the plug-in auto update's look (log_in_run, only while a ticked plug-in has an update waiting) reads the same log.
//! The ping on the game (Network › "Show my ping on the game") is the meter's (alogs-meter overlay.rs).

use crate::{game_gate, photos, read_settings};
use alogs_gamelog::net::{Follower, Server, ping};
use serde_json::{json, Value};
use std::path::PathBuf;
use std::sync::Mutex;

static FOLLOW: Mutex<Option<Follower>> = Mutex::new(None);

fn player_log() -> Option<PathBuf> {
    photos::player_log_dirs(&read_settings()).into_iter().map(|d| d.join("Player.log")).find(|p| p.is_file())
}

/// Is the player in a run, by the game's Player.log (plug-in auto updates, plugin_host::run_on): the area they're in is
/// served by a dungeon server (an Egg Heist match and its Sanctum, Interlink, the Holo-Battle Sim; NetLog::in_instance).
/// The same follower as the Network tab's, so the log is read once and then only what it gained (a few connect lines
/// are decoded). None, and the other checks decide, when the game isn't running (a log left by an earlier session says
/// nothing about now), the log can't be read, or it hasn't named an area yet.
pub fn log_in_run() -> Option<bool> {
    if game_gate::phase() == game_gate::Phase::Resting {
        return None;
    }
    let path = player_log()?;
    let mut guard = FOLLOW.lock().unwrap_or_else(|e| e.into_inner());
    let follow = guard.get_or_insert_with(|| Follower::new(path.clone()));
    if !follow.refresh(&path) {
        return None;
    }
    follow.log.in_instance()
}

fn server_json(s: &Server) -> Value {
    json!({"host": s.host, "ip": s.ip, "port": s.port, "at": s.at, "region": s.region()})
}

/// The Network tab's look: the game's servers from its log, and one ping to the message server while the game runs.
#[tauri::command]
pub async fn network_state() -> Value {
    tauri::async_runtime::spawn_blocking(|| {
        let playing = game_gate::phase() != game_gate::Phase::Resting;
        let Some(path) = player_log() else { return json!({"playing": playing, "log": false}) };
        let (message, areas) = {
            let mut guard = FOLLOW.lock().unwrap_or_else(|e| e.into_inner());
            let follow = guard.get_or_insert_with(|| Follower::new(path.clone()));
            if !follow.refresh(&path) {
                return json!({"playing": playing, "log": false});
            }
            (follow.log.message.clone(), follow.log.areas.clone())
        };
        let result = match (&message, playing) {
            (Some(server), true) => Some(ping(server)),
            _ => None,
        };
        json!({
            "playing": playing,
            "log": true,
            "message": message.as_ref().map(server_json),
            "ping_ms": result.as_ref().and_then(|r| r.as_ref().ok()),
            "ping_error": result.as_ref().and_then(|r| r.as_ref().err()).map(|e| e.code()),
            "areas": areas.iter().rev().map(|a| json!({
                "server": server_json(&a.server),
                "kind": a.kind.key(),
                "number": a.number,
                "handshake_ms": a.handshake_ms,
                "udp": a.udp,
            })).collect::<Vec<_>>(),
        })
    })
    .await
    .unwrap_or_else(|_| json!({"playing": false, "log": false}))
}
