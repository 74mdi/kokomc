//! Server list ping (Minecraft status protocol).

use serde::Deserialize;
use std::time::{Duration, Instant};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Status {
    pub motd: String,
    pub version: String,
    pub protocol: i64,
    pub online: u32,
    pub max: u32,
    pub sample: Vec<String>,
    pub modded: bool,
    pub ping_ms: u64,
}

#[derive(Debug, thiserror::Error)]
pub enum PingError {
    #[error("could not connect: {0}")]
    Connect(String),
    #[error("timed out")]
    Timeout,
    #[error("bad reply: {0}")]
    Bad(String),
}

fn put_varint(buf: &mut Vec<u8>, mut v: u32) {
    loop {
        let mut b = (v & 0x7f) as u8;
        v >>= 7;
        if v != 0 {
            b |= 0x80;
        }
        buf.push(b);
        if v == 0 {
            break;
        }
    }
}

async fn read_varint<R: tokio::io::AsyncRead + Unpin>(r: &mut R) -> Result<u32, PingError> {
    let mut v: u32 = 0;
    for i in 0..5 {
        let b = r
            .read_u8()
            .await
            .map_err(|e| PingError::Bad(e.to_string()))?;
        v |= ((b & 0x7f) as u32) << (7 * i);
        if b & 0x80 == 0 {
            return Ok(v);
        }
    }
    Err(PingError::Bad("varint too long".into()))
}

fn packet(id: u8, body: &[u8]) -> Vec<u8> {
    let mut inner = vec![id];
    inner.extend_from_slice(body);
    let mut out = Vec::new();
    put_varint(&mut out, inner.len() as u32);
    out.extend(inner);
    out
}

#[derive(Debug, Deserialize)]
struct Raw {
    #[serde(default)]
    version: RawVersion,
    #[serde(default)]
    players: RawPlayers,
    #[serde(default)]
    description: serde_json::Value,
    #[serde(default, rename = "forgeData")]
    forge_data: Option<serde_json::Value>,
    #[serde(default)]
    modinfo: Option<serde_json::Value>,
}
#[derive(Debug, Default, Deserialize)]
struct RawVersion {
    #[serde(default)]
    name: String,
    #[serde(default)]
    protocol: i64,
}
#[derive(Debug, Default, Deserialize)]
struct RawPlayers {
    #[serde(default)]
    max: u32,
    #[serde(default)]
    online: u32,
    #[serde(default)]
    sample: Vec<RawSample>,
}
#[derive(Debug, Deserialize)]
struct RawSample {
    name: String,
}

/// Flatten a chat component (string, or object with `text` and `extra`) to plain text.
pub fn chat_text(v: &serde_json::Value) -> String {
    match v {
        serde_json::Value::String(s) => strip_codes(s),
        serde_json::Value::Object(o) => {
            let mut out = o
                .get("text")
                .and_then(|t| t.as_str())
                .map(strip_codes)
                .unwrap_or_default();
            if let Some(serde_json::Value::Array(extra)) = o.get("extra") {
                for e in extra {
                    out.push_str(&chat_text(e));
                }
            }
            out
        }
        serde_json::Value::Array(a) => a.iter().map(chat_text).collect(),
        _ => String::new(),
    }
}

/// Remove legacy `§x` colour and format codes.
fn strip_codes(s: &str) -> String {
    let mut out = String::new();
    let mut it = s.chars();
    while let Some(c) = it.next() {
        if c == '§' {
            it.next();
        } else {
            out.push(c);
        }
    }
    out
}

pub fn parse_status(json: &str, ping_ms: u64) -> Result<Status, PingError> {
    let r: Raw = serde_json::from_str(json).map_err(|e| PingError::Bad(e.to_string()))?;
    Ok(Status {
        motd: chat_text(&r.description).trim().to_string(),
        version: r.version.name,
        protocol: r.version.protocol,
        online: r.players.online,
        max: r.players.max,
        sample: r.players.sample.into_iter().map(|s| s.name).collect(),
        modded: r.forge_data.is_some() || r.modinfo.is_some(),
        ping_ms,
    })
}

/// Split `host`, `host:port`. The port defaults to 25565.
pub fn split_address(addr: &str) -> (String, u16) {
    match addr.rsplit_once(':') {
        Some((h, p)) if p.parse::<u16>().is_ok() && !h.contains(':') => {
            (h.to_string(), p.parse().unwrap_or(25565))
        }
        _ => (addr.to_string(), 25565),
    }
}

pub async fn ping(addr: &str, timeout: Duration) -> Result<Status, PingError> {
    tokio::time::timeout(timeout, ping_inner(addr))
        .await
        .map_err(|_| PingError::Timeout)?
}

async fn ping_inner(addr: &str) -> Result<Status, PingError> {
    let (host, port) = split_address(addr);
    let mut s = TcpStream::connect((host.as_str(), port))
        .await
        .map_err(|e| PingError::Connect(e.to_string()))?;
    let mut hs = Vec::new();
    put_varint(&mut hs, 767);
    put_varint(&mut hs, host.len() as u32);
    hs.extend_from_slice(host.as_bytes());
    hs.extend_from_slice(&port.to_be_bytes());
    put_varint(&mut hs, 1);
    let started = Instant::now();
    s.write_all(&packet(0, &hs))
        .await
        .map_err(|e| PingError::Bad(e.to_string()))?;
    s.write_all(&packet(0, &[]))
        .await
        .map_err(|e| PingError::Bad(e.to_string()))?;
    let len = read_varint(&mut s).await?;
    if len == 0 || len > 1 << 20 {
        return Err(PingError::Bad("bad packet size".into()));
    }
    let mut body = vec![0u8; len as usize];
    s.read_exact(&mut body)
        .await
        .map_err(|e| PingError::Bad(e.to_string()))?;
    let ms = started.elapsed().as_millis() as u64;
    let mut cur = std::io::Cursor::new(body);
    let id = read_varint(&mut cur).await?;
    if id != 0 {
        return Err(PingError::Bad(format!("unexpected packet {id}")));
    }
    let n = read_varint(&mut cur).await? as usize;
    let pos = cur.position() as usize;
    let body = cur.into_inner();
    let json = body
        .get(pos..pos + n)
        .ok_or_else(|| PingError::Bad("short json".into()))?;
    parse_status(&String::from_utf8_lossy(json), ms)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::net::TcpListener;

    #[test]
    fn parses_motd_forms_and_modded_flag() {
        let s = parse_status(r#"{"version":{"name":"1.21.4","protocol":769},"players":{"max":20,"online":3,"sample":[{"name":"a","id":"x"}]},"description":{"text":"Hello ","extra":[{"text":"§aworld"}]}}"#, 7).unwrap();
        assert_eq!(
            (s.motd.as_str(), s.online, s.max, s.modded),
            ("Hello world", 3, 20, false)
        );
        assert_eq!(s.sample, vec!["a"]);
        let m = parse_status(r#"{"version":{"name":"x","protocol":1},"players":{"max":1,"online":0},"description":"§6Plain","forgeData":{}}"#, 1).unwrap();
        assert!(m.modded);
        assert_eq!(m.motd, "Plain");
    }

    #[test]
    fn addresses() {
        assert_eq!(
            split_address("mc.example.org"),
            ("mc.example.org".into(), 25565)
        );
        assert_eq!(
            split_address("mc.example.org:25570"),
            ("mc.example.org".into(), 25570)
        );
    }

    #[tokio::test]
    async fn pings_a_local_fake_server() {
        let l = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = l.local_addr().unwrap().port();
        tokio::spawn(async move {
            let (mut s, _) = l.accept().await.unwrap();
            let mut buf = vec![0u8; 256];
            let _ = s.read(&mut buf).await;
            let json = r#"{"version":{"name":"Test","protocol":5},"players":{"max":10,"online":2},"description":"hi"}"#;
            let mut body = vec![0u8];
            put_varint(&mut body, json.len() as u32);
            body.extend_from_slice(json.as_bytes());
            let mut out = Vec::new();
            put_varint(&mut out, body.len() as u32);
            out.extend(body);
            s.write_all(&out).await.unwrap();
        });
        let st = ping(&format!("127.0.0.1:{port}"), Duration::from_secs(5))
            .await
            .unwrap();
        assert_eq!(
            (st.motd.as_str(), st.version.as_str(), st.online),
            ("hi", "Test", 2)
        );
    }

    #[tokio::test]
    async fn refused_connection_is_an_error() {
        // Linux and macOS refuse at once. Windows retries a closed port for about two seconds,
        // so there it may report a timeout instead. Either way it is an error, never a success.
        assert!(matches!(
            ping("127.0.0.1:1", Duration::from_secs(2)).await,
            Err(PingError::Connect(_) | PingError::Timeout)
        ));
    }
}
