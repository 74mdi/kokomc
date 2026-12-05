//! Discord Rich Presence while an instance is playing, with no crate: the Discord IPC protocol is
//! one handshake frame and one SET_ACTIVITY frame over a local socket, so a client is ~100 lines
//! of std code instead of a dependency tree. Strictly best effort: Discord not running or an IPC
//! hiccup just means no status, never an error surfaced to the user.

use std::io::{Read, Write};
use std::sync::mpsc::{channel, Sender};

pub enum Cmd {
    /// An instance started playing.
    Start { app_id: String, instance: String },
    /// It stopped.
    Stop,
}

/// One Discord IPC connection: a framed JSON stream (u32 op, u32 length, little endian).
struct Ipc(Box<dyn ReadWrite>);

trait ReadWrite: Read + Write {}
impl<T: Read + Write> ReadWrite for T {}

/// Discord listens on discord-ipc-0..9 in the runtime dir (Unix) or as named pipes (Windows).
fn connect() -> Option<Ipc> {
    for n in 0..10 {
        #[cfg(unix)]
        {
            let base = std::env::var_os("XDG_RUNTIME_DIR")
                .or_else(|| std::env::var_os("TMPDIR"))
                .unwrap_or_else(|| "/tmp".into());
            let path = std::path::Path::new(&base).join(format!("discord-ipc-{n}"));
            if let Ok(s) = std::os::unix::net::UnixStream::connect(&path) {
                return Some(Ipc(Box::new(s)));
            }
        }
        #[cfg(windows)]
        {
            let path = format!(r"\\.\pipe\discord-ipc-{n}");
            if let Ok(f) = std::fs::OpenOptions::new()
                .read(true)
                .write(true)
                .open(&path)
            {
                return Some(Ipc(Box::new(f)));
            }
        }
    }
    None
}

fn frame(op: u32, payload: &serde_json::Value) -> Vec<u8> {
    let body = payload.to_string();
    let mut out = Vec::with_capacity(8 + body.len());
    out.extend_from_slice(&op.to_le_bytes());
    out.extend_from_slice(&(body.len() as u32).to_le_bytes());
    out.extend_from_slice(body.as_bytes());
    out
}

impl Ipc {
    fn send(&mut self, op: u32, payload: serde_json::Value) -> std::io::Result<()> {
        self.0.write_all(&frame(op, &payload))
    }

    /// A frame we never fully parse: presence needs no answers, so reads are only to keep the
    /// socket healthy. Blocking reads would stall the worker, so we never call this after the
    /// handshake.
    fn handshake(&mut self, app_id: &str) -> std::io::Result<()> {
        self.send(0, serde_json::json!({"v": 1, "client_id": app_id}))
    }

    fn set_activity(&mut self, app_id: &str, instance: &str) -> std::io::Result<()> {
        let start = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let _ = app_id;
        self.send(
            1,
            serde_json::json!({
                "cmd": "SET_ACTIVITY",
                "args": {
                    "pid": std::process::id(),
                    "activity": {
                        "details": format!("Playing {instance}"),
                        "state": "via kokomc",
                        "timestamps": { "start": start }
                    }
                },
                "nonce": "1"
            }),
        )
    }

    fn clear(&mut self) -> std::io::Result<()> {
        self.send(
            1,
            serde_json::json!({
                "cmd": "SET_ACTIVITY",
                "args": { "pid": std::process::id(), "activity": serde_json::Value::Null },
                "nonce": "2"
            }),
        )
    }
}

/// A worker thread owning the IPC connection. Dropping the sender clears the status and ends
/// the thread.
pub fn spawn() -> Sender<Cmd> {
    let (tx, rx) = channel::<Cmd>();
    std::thread::spawn(move || {
        let mut client: Option<Ipc> = None;
        while let Ok(cmd) = rx.recv() {
            match cmd {
                Cmd::Start { app_id, instance } => {
                    if app_id.trim().is_empty() {
                        continue;
                    }
                    if client.is_none() {
                        client = connect().and_then(|mut c| c.handshake(&app_id).ok().map(|_| c));
                    }
                    if let Some(c) = client.as_mut() {
                        if c.set_activity(&app_id, &instance).is_err() {
                            client = None; // reconnect next time
                        }
                    }
                }
                Cmd::Stop => {
                    if let Some(c) = client.as_mut() {
                        let _ = c.clear();
                    }
                }
            }
        }
        if let Some(mut c) = client {
            let _ = c.clear();
        }
    });
    tx
}

#[cfg(test)]
#[allow(clippy::expect_used)]
mod tests {
    #[test]
    fn frame_layout() {
        let f = super::frame(1, &serde_json::json!({"a": 1}));
        assert_eq!(u32::from_le_bytes([f[0], f[1], f[2], f[3]]), 1);
        let len = u32::from_le_bytes([f[4], f[5], f[6], f[7]]) as usize;
        assert_eq!(len, f.len() - 8);
        let body: serde_json::Value = serde_json::from_slice(&f[8..]).expect("json");
        assert_eq!(body["a"], 1);
    }
}
