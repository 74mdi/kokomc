//! Discord Rich Presence while an instance is playing. Strictly best
//! effort: Discord not running, a missing application id or an IPC
//! hiccup just means no status, never an error surfaced to the user.

use std::sync::mpsc::{channel, Sender};

use discord_rich_presence::{activity, DiscordIpc, DiscordIpcClient};

pub enum Cmd {
    /// An instance started playing.
    Start { app_id: String, instance: String },
    /// It stopped.
    Stop,
}

/// A worker thread owning the IPC connection. Dropping the sender clears
/// the status and ends the thread.
pub fn spawn() -> Sender<Cmd> {
    let (tx, rx) = channel::<Cmd>();
    std::thread::spawn(move || {
        let mut client: Option<DiscordIpcClient> = None;
        while let Ok(cmd) = rx.recv() {
            match cmd {
                Cmd::Start { app_id, instance } => {
                    if app_id.trim().is_empty() {
                        continue;
                    }
                    if client.is_none() {
                        if let Ok(mut c) = DiscordIpcClient::new(&app_id) {
                            if c.connect().is_ok() {
                                client = Some(c);
                            }
                        }
                    }
                    let ok = client.is_some();
                    if ok {
                        let details = format!("Playing {instance}");
                        let payload = activity::Activity::new()
                            .details(&details)
                            .state("via kokomc")
                            .timestamps(
                                activity::Timestamps::new().start(
                                    std::time::SystemTime::now()
                                        .duration_since(std::time::UNIX_EPOCH)
                                        .map(|d| d.as_secs() as i64)
                                        .unwrap_or(0),
                                ),
                            );
                        if let Some(c) = client.as_mut() {
                            if c.set_activity(payload).is_err() {
                                client = None; // reconnect next time
                            }
                        }
                    }
                }
                Cmd::Stop => {
                    if let Some(c) = client.as_mut() {
                        let _ = c.clear_activity();
                    }
                }
            }
        }
        if let Some(mut c) = client {
            let _ = c.clear_activity();
            let _ = c.close();
        }
    });
    tx
}
