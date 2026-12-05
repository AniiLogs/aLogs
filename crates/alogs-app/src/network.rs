//! General Settings › Network: a ping to the game's servers.
//!
//! The game never writes its own ping anywhere (its signal bars use a number it keeps in memory; checked on 4 Dec
//! 2026 in its scripts and in every file it wrote while playing). So aLogs measures it itself, without touching the
//! game: it times a TCP connect to the game's message server, the way the game's own network check does
//! (`NetworkDiagHelper.testTcpConnect` in its scripts), and closes it at once. The area servers (shared world, own
//! world, dungeons) answer neither TCP nor ping, and every area can have its own; for those, the page shows how long
//! the game's own handshake with each took, from Player.log (alogs_gamelog::net).
//!
//! The page asks every few seconds while the Network tab is open; nothing runs otherwise, or while the game isn't.

use crate::{game_gate, photos, read_settings};
use alogs_gamelog::net::{Area, NetLog, Server};
use serde_json::{json, Value};
use std::io::{Read, Seek, SeekFrom};
use std::net::{SocketAddr, TcpStream};
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::{Duration, Instant};

/// How long a ping may take before it counts as no answer.
const TIMEOUT: Duration = Duration::from_secs(2);
/// The most read from the log in one go (it only grows a little between looks).
const CHUNK: usize = 8 << 20;

struct Follow {
    path: PathBuf,
    pos: u64,
    log: NetLog,
}

static FOLLOW: Mutex<Option<Follow>> = Mutex::new(None);

fn player_log() -> Option<PathBuf> {
    photos::player_log_dirs(&read_settings()).into_iter().map(|d| d.join("Player.log")).find(|p| p.is_file())
}

/// Reads what the log gained since the last look (all of it the first time, or when the game started a new one).
fn refresh() -> Option<(Option<Server>, Vec<Area>)> {
    let path = player_log()?;
    let mut guard = FOLLOW.lock().unwrap_or_else(|e| e.into_inner());
    let len = std::fs::metadata(&path).ok()?.len();
    let fresh = match guard.as_ref() {
        Some(f) => f.path != path || len < f.pos,
        None => true,
    };
    if fresh {
        *guard = Some(Follow { path: path.clone(), pos: 0, log: NetLog::new() });
    }
    let follow = guard.as_mut()?;
    if len > follow.pos {
        let mut file = std::fs::File::open(&path).ok()?;
        file.seek(SeekFrom::Start(follow.pos)).ok()?;
        let mut buf = vec![0; CHUNK];
        loop {
            let n = file.read(&mut buf).ok()?;
            if n == 0 {
                break;
            }
            follow.log.feed(&buf[..n]);
            follow.pos += n as u64;
        }
    }
    Some((follow.log.message.clone(), follow.log.areas.clone()))
}

fn server_json(s: &Server) -> Value {
    json!({"host": s.host, "ip": s.ip, "port": s.port, "at": s.at})
}

/// One ping: the time a TCP connect to the server takes (ms), or why it failed.
fn ping(server: &Server) -> Result<f64, String> {
    let addr: SocketAddr = format!("{}:{}", server.ip, server.port)
        .parse()
        .or_else(|_| format!("[{}]:{}", server.ip, server.port).parse())
        .map_err(|_| "the log's address can't be read".to_string())?;
    let start = Instant::now();
    match TcpStream::connect_timeout(&addr, TIMEOUT) {
        Ok(stream) => {
            let ms = start.elapsed().as_secs_f64() * 1000.0;
            drop(stream);
            Ok((ms * 10.0).round() / 10.0)
        }
        Err(e) if e.kind() == std::io::ErrorKind::TimedOut => Err("no answer within 2 s".into()),
        Err(_) => Err("the server refused the connection".into()),
    }
}

/// The Network tab's look: the game's servers from its log, and one ping to the message server while the game runs.
#[tauri::command]
pub async fn network_state() -> Value {
    tauri::async_runtime::spawn_blocking(|| {
        let playing = game_gate::phase() != game_gate::Phase::Resting;
        let Some((message, areas)) = refresh() else {
            return json!({"playing": playing, "log": false});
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
            "ping_error": result.as_ref().and_then(|r| r.as_ref().err()),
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
