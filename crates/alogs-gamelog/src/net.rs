//! The game's servers, as its Player.log names them (General Settings › Network).
//!
//! The game connects to two kinds of server, and logs each connection (game build 3989635, 4 Dec 2026):
//! - the message server, over TCP, once per session (and a few short tries at sign-in, to pick the nearest region):
//!   `client 0x.. connect to worldx-us-prod-ms-gate-close.kingsgroupgames.com 10000`, then
//!   `TcpClient(0x..) tryConnect endpoint=<ip>:10000 family=IPv4`;
//! - the server of the area you are in (shared world line, your own world, a dungeon), new at each area, over KCP
//!   (UDP): `client 0x.. connect to worldx-us-prod-line-2002-gate.kingsgroupgames.com 21000`, then
//!   `KcpClient(0x..) onResolve ok, address=<ip> port=21000 ..` and, once the server answers,
//!   `KcpClient(0x..) syncf success, address=<ip> ..`. The time between those two is one handshake with that server.
//!
//! The game never logs its own ping (its signal bars come from a number kept in its memory), so aLogs measures the
//! message server itself, and shows each area server's handshake time from the log.

use regex::Regex;
use std::collections::{HashMap, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;
use std::time::{Duration, Instant};

static RX_CONNECT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"client 0x[0-9a-fA-F]+ connect to (\S+) (\d{1,5})\]").unwrap());
static RX_TCP: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"TcpClient\(0x[0-9a-fA-F]+\) tryConnect endpoint=\[?([0-9a-fA-F.:]+?)\]?:(\d{1,5}) ").unwrap());
static RX_KCP: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"KcpClient\((0x[0-9a-fA-F]+)\) (onResolve ok|syncf success), address=([0-9a-fA-F.:]+) port=(\d{1,5})").unwrap()
});
static RX_TIME: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\[\d{4}-\d\d-\d\d (\d\d):(\d\d):(\d\d(?:\.\d+)?)\]").unwrap());
static RX_REGION: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?:^|[-.])([a-z]{2,4})-prod[-.]").unwrap());
// Americas/Apac `worldx-us-prod-line-2002-gate.<domain>`; Europe names its servers the other way round
// (`eu-prod-ms.worldx-gate.<domain>` for the message server), so the kind is looked for anywhere in the name.
static RX_KIND: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?:^|[-.])(line|singleworld|dungeon)-(\d+)\b").unwrap());

/// What an area's server is for, from its name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AreaKind {
    /// `-line-N-gate`: the shared world, line N.
    SharedWorld,
    /// `-singleworld-N-gate`: a world of your own.
    OwnWorld,
    /// `-dungeon-N-gate`: instanced content.
    Dungeon,
    /// A server name the game didn't use before 4 Dec 2026.
    Other,
}

impl AreaKind {
    pub fn key(self) -> &'static str {
        match self {
            AreaKind::SharedWorld => "line",
            AreaKind::OwnWorld => "singleworld",
            AreaKind::Dungeon => "dungeon",
            AreaKind::Other => "other",
        }
    }
}

/// A server the game connected to.
#[derive(Clone, Debug, PartialEq)]
pub struct Server {
    /// The name the game connected to (an address when it used one).
    pub host: String,
    pub ip: String,
    pub port: u16,
    /// When, as the log's clock says it (`HH:MM:SS`).
    pub at: String,
}

impl Server {
    /// The region in the server's name, upper case ("US" for `worldx-us-prod-..`, "EU" for `eu-prod-ms..`), if it has one.
    pub fn region(&self) -> Option<String> {
        RX_REGION.captures(&self.host).map(|c| c[1].to_uppercase())
    }
}

/// The server of one area you entered.
#[derive(Clone, Debug, PartialEq)]
pub struct Area {
    pub server: Server,
    pub kind: AreaKind,
    /// The line, world or dungeon number in the server's name.
    pub number: Option<u32>,
    /// How long the game's handshake with it took (ms), when the log has both ends.
    pub handshake_ms: Option<f64>,
    /// KCP (UDP) as usual; false when the game fell back to TCP.
    pub udp: bool,
}

/// Follows the log line by line; `message` and `areas` hold what it has seen so far.
#[derive(Default)]
pub struct NetLog {
    /// Names the game connected to, waiting for the line that gives their address.
    pending: VecDeque<(String, u16)>,
    /// KCP connections waiting for their handshake: client → (area index, seconds of the day).
    handshakes: HashMap<String, (usize, f64)>,
    partial: Vec<u8>,
    /// The last message server the game connected to.
    pub message: Option<Server>,
    /// The areas' servers, oldest first, the last AREAS_KEPT.
    pub areas: Vec<Area>,
}

/// How many area servers are kept.
pub const AREAS_KEPT: usize = 8;

fn seconds_of_day(line: &str) -> Option<(f64, String)> {
    let c = RX_TIME.captures(line)?;
    let (h, m, s): (f64, f64, f64) = (c[1].parse().ok()?, c[2].parse().ok()?, c[3].parse().ok()?);
    Some((h * 3600.0 + m * 60.0 + s, format!("{}:{}:{:02}", &c[1], &c[2], s as u32)))
}

impl NetLog {
    pub fn new() -> NetLog {
        NetLog::default()
    }

    /// The area you are in now (the last one entered).
    pub fn area(&self) -> Option<&Area> {
        self.areas.last()
    }

    /// Whether the area you are in is instanced content: served by a dungeon server (`-dungeon-N-gate`), as an Egg Heist
    /// match (its island and its Sanctum), Interlink and the Holo-Battle Sim are; the open world's are `line` and
    /// `singleworld`. Every area of a match comes from the one connect, so you stay in it until the game connects to
    /// another area's server. None until the log has named one. (aLogs' plug-in auto updates wait while it's true.)
    pub fn in_instance(&self) -> Option<bool> {
        self.area().map(|a| a.kind == AreaKind::Dungeon)
    }

    /// Feeds a chunk of the log; a line cut at the chunk's end waits for the next chunk.
    pub fn feed(&mut self, chunk: &[u8]) {
        self.partial.extend_from_slice(chunk);
        let Some(end) = self.partial.iter().rposition(|&b| b == b'\n') else { return };
        let whole: Vec<u8> = self.partial.drain(..=end).collect();
        for line in whole.split(|&b| b == b'\n') {
            // only the few lines that matter are decoded
            if line.windows(7).any(|w| w == b"connect" || w == b"Client(") {
                self.feed_line(&String::from_utf8_lossy(line));
            }
        }
    }

    /// The name waiting for this port: the one equal to the address first, else the oldest.
    fn take_pending(&mut self, ip: &str, port: u16) -> String {
        let at = self.pending.iter().position(|(h, p)| *p == port && h == ip).or_else(|| self.pending.iter().position(|(_, p)| *p == port));
        at.and_then(|i| self.pending.remove(i)).map(|(h, _)| h).unwrap_or_else(|| ip.to_string())
    }

    fn push_area(&mut self, server: Server, udp: bool) -> usize {
        let (kind, number) = match RX_KIND.captures(&server.host) {
            Some(c) => (
                match &c[1] {
                    "line" => AreaKind::SharedWorld,
                    "singleworld" => AreaKind::OwnWorld,
                    _ => AreaKind::Dungeon,
                },
                c[2].parse().ok(),
            ),
            None => (AreaKind::Other, None),
        };
        self.areas.push(Area { server, kind, number, handshake_ms: None, udp });
        if self.areas.len() > AREAS_KEPT {
            self.areas.remove(0);
            for (index, _) in self.handshakes.values_mut() {
                *index = index.wrapping_sub(1);
            }
        }
        self.areas.len() - 1
    }

    pub fn feed_line(&mut self, line: &str) {
        if let Some(c) = RX_CONNECT.captures(line) {
            if let Ok(port) = c[2].parse() {
                self.pending.push_back((c[1].to_string(), port));
                if self.pending.len() > 16 {
                    self.pending.pop_front();
                }
            }
            return;
        }
        let (secs, at) = seconds_of_day(line).unwrap_or((f64::NAN, String::new()));
        if let Some(c) = RX_TCP.captures(line) {
            let Ok(port) = c[2].parse() else { return };
            let ip = c[1].to_string();
            let host = self.take_pending(&ip, port);
            let server = Server { host, ip, port, at };
            if RX_KIND.is_match(&server.host) {
                self.push_area(server, false); // an area's server over TCP: no handshake line for it
            } else {
                self.message = Some(server);
            }
            return;
        }
        if let Some(c) = RX_KCP.captures(line) {
            let Ok(port) = c[4].parse() else { return };
            let client = c[1].to_string();
            if &c[2] == "onResolve ok" {
                let ip = c[3].to_string();
                let host = self.take_pending(&ip, port);
                let index = self.push_area(Server { host, ip, port, at }, true);
                self.handshakes.insert(client, (index, secs));
            } else if let Some((index, start)) = self.handshakes.remove(&client) {
                let mut ms = (secs - start) * 1000.0;
                if ms < 0.0 {
                    ms += 86_400_000.0; // over midnight
                }
                if let Some(area) = self.areas.get_mut(index).filter(|_| ms.is_finite() && ms < 60_000.0) {
                    area.handshake_ms = Some((ms * 10.0).round() / 10.0);
                }
            }
        }
    }
}

/// Follows one Player.log: reads only what it gained since the last look, and starts over when the game begins a
/// new log (the file got shorter) or the path changed.
pub struct Follower {
    path: PathBuf,
    pos: u64,
    pub log: NetLog,
}

impl Follower {
    pub fn new(path: PathBuf) -> Follower {
        Follower { path, pos: 0, log: NetLog::new() }
    }

    /// Reads what's new; false when the log can't be read.
    pub fn refresh(&mut self, path: &Path) -> bool {
        use std::io::{Read, Seek, SeekFrom};
        let Ok(len) = std::fs::metadata(path).map(|m| m.len()) else { return false };
        if self.path != path || len < self.pos {
            *self = Follower::new(path.to_path_buf());
        }
        if len > self.pos {
            let Ok(mut file) = std::fs::File::open(path) else { return false };
            if file.seek(SeekFrom::Start(self.pos)).is_err() {
                return false;
            }
            let mut buf = vec![0; 8 << 20];
            loop {
                match file.read(&mut buf) {
                    Ok(0) => break,
                    Ok(n) => {
                        self.log.feed(&buf[..n]);
                        self.pos += n as u64;
                    }
                    Err(_) => return false,
                }
            }
        }
        true
    }
}

/// How long a ping may take before it counts as no answer.
pub const PING_TIMEOUT: Duration = Duration::from_secs(2);

/// Why a ping got no number.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PingError {
    BadAddress,
    NoAnswer,
    Refused,
}

impl PingError {
    /// For the app (General Settings › Network), which says it in its language (`network.ping.failed.<code>`).
    pub fn code(self) -> &'static str {
        match self {
            PingError::BadAddress => "bad_address",
            PingError::NoAnswer => "no_answer",
            PingError::Refused => "refused",
        }
    }
}

/// One ping to a server: the time a TCP connect to it takes (ms, to 0.1), closed at once. The way the game's own
/// network check measures (`NetworkDiagHelper.testTcpConnect` in its scripts).
pub fn ping(server: &Server) -> Result<f64, PingError> {
    use std::net::{SocketAddr, TcpStream};
    let addr: SocketAddr = format!("{}:{}", server.ip, server.port)
        .parse()
        .or_else(|_| format!("[{}]:{}", server.ip, server.port).parse())
        .map_err(|_| PingError::BadAddress)?;
    let start = Instant::now();
    match TcpStream::connect_timeout(&addr, PING_TIMEOUT) {
        Ok(stream) => {
            let ms = start.elapsed().as_secs_f64() * 1000.0;
            drop(stream);
            Ok((ms * 10.0).round() / 10.0)
        }
        Err(e) if e.kind() == std::io::ErrorKind::TimedOut => Err(PingError::NoAnswer),
        Err(_) => Err(PingError::Refused),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // shaped like the game's lines (4 Dec 2026), with documentation addresses
    fn line(time: &str, text: &str) -> String {
        format!("[43.3883][Log]|[2026-12-04.{t}][info][2026-12-04 {time}]\t[info]\t[PHONESTCORE_HOOK]\t[{text}]\t[Client.hpp:27(x)]\n", t = &time[..8])
    }

    fn sample() -> String {
        [
            line("21:29:07.056400", "client 0x1a3 connect to eu-prod-ms.worldx-gate.example.com 10000"),
            line("21:29:07.056450", "client 0x1a4 connect to 203.0.113.5 10000"),
            line("21:29:07.056500", "TcpClient(0x1b1) tryConnect endpoint=203.0.113.5:10000 family=IPv4"),
            line("21:29:07.056600", "TcpClient(0x1b2) tryConnect endpoint=198.51.100.9:10000 family=IPv4"),
            line("21:29:17.764365", "client 0x1c0 connect to worldx-us-prod-ms-gate-close.example.com 10000"),
            line("21:29:17.764400", "TcpClient(0x1c1) onResolve ok, endpointCount=2, firstEndpoint=203.0.113.7:10000, family=IPv4"),
            line("21:29:17.764500", "TcpClient(0x1c1) tryConnect endpoint=203.0.113.7:10000 family=IPv4"),
            line("21:29:17.900000", "client 0x1d0 connect to worldx-us-prod-line-2002-gate.example.com 21000"),
            line("21:29:17.903900", "KcpClient(0x1d1) onResolve ok, address=198.51.100.20 port=21000 family=IPv4"),
            line("21:29:17.970700", "KcpClient(0x1d1) syncf success, address=198.51.100.20 port=21000 family=IPv4"),
            line("22:22:39.773700", "client 0x1e0 connect to worldx-us-prod-singleworld-1002-gate.example.com 21000"),
            line("22:22:39.809900", "KcpClient(0x1e1) onResolve ok, address=198.51.100.30 port=21000 family=IPv4"),
        ]
        .concat()
    }

    #[test]
    fn the_message_server_is_the_last_tcp_connection() {
        let mut log = NetLog::new();
        log.feed(sample().as_bytes());
        let m = log.message.clone().expect("message server");
        assert_eq!((m.host.as_str(), m.ip.as_str(), m.port), ("worldx-us-prod-ms-gate-close.example.com", "203.0.113.7", 10000));
        assert_eq!(m.at, "21:29:17");
        assert_eq!(m.region().as_deref(), Some("US"));
        let probe = Server { host: "eu-prod-ms.worldx-gate.example.com".into(), ip: String::new(), port: 0, at: String::new() };
        assert_eq!(probe.region().as_deref(), Some("EU"));
        let bare = Server { host: "203.0.113.5".into(), ip: String::new(), port: 0, at: String::new() };
        assert_eq!(bare.region(), None);
    }

    #[test]
    fn each_area_keeps_its_own_server_and_handshake() {
        let mut log = NetLog::new();
        log.feed(sample().as_bytes());
        assert_eq!(log.areas.len(), 2);
        let line = &log.areas[0];
        assert_eq!((line.kind, line.number, line.server.ip.as_str()), (AreaKind::SharedWorld, Some(2002), "198.51.100.20"));
        assert_eq!(line.handshake_ms, Some(66.8));
        let own = log.area().unwrap();
        assert_eq!((own.kind, own.number, own.server.ip.as_str(), own.handshake_ms), (AreaKind::OwnWorld, Some(1002), "198.51.100.30", None));
        // the handshake ends in a later chunk
        log.feed(line_end().as_bytes());
        assert_eq!(log.area().unwrap().handshake_ms, Some(65.9));
    }

    fn line_end() -> String {
        line("22:22:39.875800", "KcpClient(0x1e1) syncf success, address=198.51.100.30 port=21000 family=IPv4")
    }

    #[test]
    fn a_line_cut_between_chunks_is_read_whole() {
        let text = sample();
        let mut log = NetLog::new();
        for chunk in text.as_bytes().chunks(37) {
            log.feed(chunk);
        }
        assert_eq!(log.areas.len(), 2);
        assert_eq!(log.areas[0].handshake_ms, Some(66.8));
        assert_eq!(log.message.as_ref().unwrap().ip, "203.0.113.7");
    }

    #[test]
    fn a_handshake_over_midnight_and_a_dungeon() {
        let mut log = NetLog::new();
        log.feed(line("23:59:59.990000", "client 0x2 connect to worldx-us-prod-dungeon-3000-gate.example.com 21000").as_bytes());
        log.feed(line("23:59:59.990000", "KcpClient(0x3) onResolve ok, address=198.51.100.40 port=21000 family=IPv4").as_bytes());
        log.feed(line("00:00:00.040000", "KcpClient(0x3) syncf success, address=198.51.100.40 port=21000 family=IPv4").as_bytes());
        let a = log.area().unwrap();
        assert_eq!((a.kind, a.number, a.handshake_ms), (AreaKind::Dungeon, Some(3000), Some(50.0)));
    }

    #[test]
    fn only_the_last_areas_are_kept_and_handshakes_still_land() {
        let mut log = NetLog::new();
        for n in 0..AREAS_KEPT + 3 {
            log.feed(line("10:00:00.000000", &format!("client 0x9 connect to worldx-us-prod-line-{n}-gate.example.com 21000")).as_bytes());
            log.feed(line("10:00:00.000000", &format!("KcpClient(0x{n}a) onResolve ok, address=198.51.100.{n} port=21000 family=IPv4")).as_bytes());
        }
        log.feed(line("10:00:00.020000", &format!("KcpClient(0x{}a) syncf success, address=198.51.100.1 port=21000 family=IPv4", AREAS_KEPT + 2)).as_bytes());
        assert_eq!(log.areas.len(), AREAS_KEPT);
        assert_eq!(log.area().unwrap().number, Some(AREAS_KEPT as u32 + 2));
        assert_eq!(log.area().unwrap().handshake_ms, Some(20.0));
    }

    #[test]
    fn an_area_server_over_tcp_is_an_area_not_the_message_server() {
        let mut log = NetLog::new();
        log.feed(line("10:00:00.000000", "client 0x1 connect to worldx-us-prod-ms-gate-close.example.com 10000").as_bytes());
        log.feed(line("10:00:00.000000", "TcpClient(0x2) tryConnect endpoint=203.0.113.7:10000 family=IPv4").as_bytes());
        log.feed(line("10:00:01.000000", "client 0x3 connect to worldx-us-prod-line-7-gate.example.com 21000").as_bytes());
        log.feed(line("10:00:01.000000", "TcpClient(0x4) tryConnect endpoint=198.51.100.7:21000 family=IPv4").as_bytes());
        assert_eq!(log.message.as_ref().unwrap().ip, "203.0.113.7");
        let a = log.area().unwrap();
        assert_eq!((a.kind, a.udp, a.server.port), (AreaKind::SharedWorld, false, 21000));
    }

    /// By hand, on a real log: `ALOGS_PLAYER_LOG=<path> cargo test -p alogs-gamelog net::tests::real_log -- --ignored --show-output`.
    /// Prints counts and times only, never names or addresses.
    #[test]
    #[ignore]
    fn real_log() {
        let path = std::env::var("ALOGS_PLAYER_LOG").expect("ALOGS_PLAYER_LOG");
        let mut log = NetLog::new();
        log.feed(&std::fs::read(path).expect("read the log"));
        println!("message server found: {}", log.message.is_some());
        for a in &log.areas {
            println!("{} udp={} handshake={:?} ms at {}", a.kind.key(), a.udp, a.handshake_ms, a.server.at);
        }
    }

    /// An area's server: the connect, then its KCP address (made-up names and documentation addresses).
    fn area(time: &str, client: u32, kind: &str) -> String {
        [
            line(time, &format!("client 0x{client:x} connect to worldx-us-prod-{kind}-gate.example.com 21000")),
            line(time, &format!("KcpClient(0x{:x}) onResolve ok, address=198.51.100.{} port=21000 family=IPv4", client + 1, client % 200)),
        ]
        .concat()
    }

    fn scene(time: &str, id: &str) -> String {
        line(time, &format!("createVoxelScene new>>>id:{id}"))
    }

    /// Plug-in auto updates wait while you're in a run: each kind is on a dungeon server until the game connects to the
    /// open world again.
    #[test]
    fn a_run_is_an_area_on_a_dungeon_server() {
        let mut log = NetLog::new();
        assert_eq!(log.in_instance(), None, "nothing in the log yet: the other checks decide");
        log.feed(area("10:00:00.000000", 0x10, "line-2002").as_bytes());
        assert_eq!(log.in_instance(), Some(false), "the shared world");
        // an Egg Heist match: its island, then its Sanctum (no new connect inside the match)
        log.feed([area("10:01:00.000000", 0x20, "dungeon-3000"), scene("10:01:01.000000", "axMatchIsland")].concat().as_bytes());
        assert_eq!(log.in_instance(), Some(true), "an Egg Heist match");
        log.feed(scene("10:05:00.000000", "axMatchSanctum").as_bytes());
        assert_eq!(log.in_instance(), Some(true), "its Sanctum run");
        log.feed(area("10:12:00.000000", 0x30, "singleworld-1002").as_bytes());
        assert_eq!(log.in_instance(), Some(false), "back in your own world");
        // an Interlink fight
        log.feed([area("10:20:00.000000", 0x40, "dungeon-3001"), scene("10:20:01.000000", "axInterlink")].concat().as_bytes());
        assert_eq!(log.in_instance(), Some(true), "Interlink");
        log.feed(area("10:30:00.000000", 0x50, "line-7").as_bytes());
        assert_eq!(log.in_instance(), Some(false));
        // the Holo-Battle Sim
        log.feed([area("10:40:00.000000", 0x60, "dungeon-3002"), scene("10:40:01.000000", "axHoloSim")].concat().as_bytes());
        assert_eq!(log.in_instance(), Some(true), "the Holo-Battle Sim");
        // the message server (TCP) changes nothing
        log.feed(line("10:41:00.000000", "TcpClient(0x70) tryConnect endpoint=203.0.113.7:10000 family=IPv4").as_bytes());
        assert_eq!(log.in_instance(), Some(true));
        // Europe names its servers the other way round
        let mut eu = NetLog::new();
        eu.feed(area("11:00:00.000000", 0x80, "dungeon-12").replace("worldx-us-prod-dungeon-12-gate", "eu-prod-dungeon-12.worldx-gate").as_bytes());
        assert_eq!(eu.in_instance(), Some(true));
    }
}
