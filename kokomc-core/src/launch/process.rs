//! Running the game and streaming its output.

use super::command::LaunchCommand;
use std::collections::HashMap;
use std::process::Stdio;
use std::time::Duration;
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::Command;
use tokio::sync::mpsc;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stream {
    Stdout,
    Stderr,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Event {
    Line { stream: Stream, text: String },
    Exited { code: Option<i32> },
}

#[derive(Debug)]
pub struct GameProcess {
    pub pid: Option<u32>,
    stop: mpsc::Sender<Duration>,
}

impl GameProcess {
    /// Ask the game to stop (SIGTERM on unix), then kill it if it is still there after `grace`.
    pub async fn stop(&self, grace: Duration) {
        let _ = self.stop.send(grace).await;
    }
}

/// Start the game. Output lines and the exit arrive on `events`.
pub fn spawn(
    cmd: &LaunchCommand,
    env: &HashMap<String, String>,
    events: mpsc::UnboundedSender<Event>,
) -> std::io::Result<GameProcess> {
    let mut c = crate::platform::with_no_window_tokio(Command::new(&cmd.program));
    c.args(&cmd.args)
        .current_dir(&cmd.cwd)
        .envs(env)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(false);
    #[cfg(windows)]
    {
        // No console window behind the game.
        c.creation_flags(0x0800_0000);
    }
    let mut child = c.spawn()?;
    let pid = child.id();
    let (stop_tx, mut stop_rx) = mpsc::channel::<Duration>(1);

    let mut readers = Vec::new();
    if let Some(out) = child.stdout.take() {
        readers.push(tokio::spawn(pump(out, Stream::Stdout, events.clone())));
    }
    if let Some(err) = child.stderr.take() {
        readers.push(tokio::spawn(pump(err, Stream::Stderr, events.clone())));
    }

    tokio::spawn(async move {
        let status = tokio::select! {
            s = child.wait() => s.ok(),
            // A closed channel (the handle was dropped) is not a stop request: the game keeps running.
            Some(grace) = stop_rx.recv() => {
                terminate(pid, &mut child).await;
                match tokio::time::timeout(grace, child.wait()).await {
                    Ok(s) => s.ok(),
                    Err(_) => {
                        let _ = child.kill().await;
                        child.wait().await.ok()
                    }
                }
            }
        };
        // A grandchild can keep the pipes open after the game exits, so do not wait for them
        // forever. One timeout around all of them, not one each: two pipes each waiting two
        // seconds held the exit back four, and the window sat on "running" after the game was
        // gone.
        let _ = tokio::time::timeout(Duration::from_secs(2), async {
            for r in readers {
                let _ = r.await;
            }
        })
        .await;
        let _ = events.send(Event::Exited {
            code: status.and_then(|s| s.code()),
        });
    });
    Ok(GameProcess { pid, stop: stop_tx })
}

async fn pump<R: tokio::io::AsyncRead + Unpin>(
    r: R,
    stream: Stream,
    tx: mpsc::UnboundedSender<Event>,
) {
    let mut lines = BufReader::new(r).lines();
    while let Ok(Some(text)) = lines.next_line().await {
        if tx.send(Event::Line { stream, text }).is_err() {
            break;
        }
    }
}

#[cfg(unix)]
async fn terminate(pid: Option<u32>, child: &mut tokio::process::Child) {
    // No unsafe code here, so SIGTERM goes through kill(1).
    if let Some(pid) = pid {
        let ok = crate::platform::with_no_window_tokio(Command::new("kill"))
            .arg("-TERM")
            .arg(pid.to_string())
            .status()
            .await
            .map(|s| s.success())
            .unwrap_or(false);
        if ok {
            return;
        }
    }
    let _ = child.start_kill();
}

#[cfg(not(unix))]
async fn terminate(_pid: Option<u32>, child: &mut tokio::process::Child) {
    let _ = child.start_kill();
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;

    fn sh(script: &str) -> LaunchCommand {
        LaunchCommand {
            program: "sh".into(),
            args: vec!["-c".into(), script.into()],
            cwd: std::env::temp_dir(),
        }
    }

    async fn collect(mut rx: mpsc::UnboundedReceiver<Event>) -> Vec<Event> {
        let mut v = Vec::new();
        while let Some(e) = rx.recv().await {
            let done = matches!(e, Event::Exited { .. });
            v.push(e);
            if done {
                break;
            }
        }
        v
    }

    #[tokio::test]
    async fn streams_both_outputs_and_the_exit_code() {
        let (tx, rx) = mpsc::unbounded_channel();
        let mut env = HashMap::new();
        env.insert("KOKO_T".to_string(), "yes".to_string());
        spawn(&sh("echo out-$KOKO_T; echo err >&2; exit 3"), &env, tx).unwrap();
        let ev = collect(rx).await;
        assert!(
            ev.contains(&Event::Line {
                stream: Stream::Stdout,
                text: "out-yes".into()
            }),
            "events: {ev:?}"
        );
        assert!(
            ev.contains(&Event::Line {
                stream: Stream::Stderr,
                text: "err".into()
            }),
            "events: {ev:?}"
        );
        assert_eq!(ev.last(), Some(&Event::Exited { code: Some(3) }));
    }

    #[tokio::test]
    async fn dropping_the_handle_does_not_kill_the_process() {
        let (tx, rx) = mpsc::unbounded_channel();
        // The handle is dropped at once. Before the fix this sent SIGTERM straight away.
        drop(spawn(&sh("sleep 0.3; echo alive; exit 5"), &HashMap::new(), tx).unwrap());
        let ev = collect(rx).await;
        assert!(ev.contains(&Event::Line {
            stream: Stream::Stdout,
            text: "alive".into()
        }));
        assert_eq!(ev.last(), Some(&Event::Exited { code: Some(5) }));
    }

    #[tokio::test]
    async fn stop_terminates_a_running_process() {
        let (tx, rx) = mpsc::unbounded_channel();
        let p = spawn(&sh("sleep 30"), &HashMap::new(), tx).unwrap();
        tokio::time::sleep(Duration::from_millis(200)).await;
        p.stop(Duration::from_secs(5)).await;
        let ev = tokio::time::timeout(Duration::from_secs(10), collect(rx))
            .await
            .unwrap();
        assert!(matches!(ev.last(), Some(Event::Exited { .. })));
    }

    #[tokio::test]
    async fn a_grandchild_holding_the_pipes_does_not_hold_up_the_exit() {
        // The shell exits at once but leaves a background child holding stdout. The exit has to
        // arrive anyway, or the window would sit on "running" after the game is gone.
        let (tx, rx) = mpsc::unbounded_channel();
        let started = std::time::Instant::now();
        spawn(&sh("sleep 5 & exit 0"), &HashMap::new(), tx).unwrap();
        let ev = tokio::time::timeout(Duration::from_secs(10), collect(rx))
            .await
            .unwrap();
        assert_eq!(ev.last(), Some(&Event::Exited { code: Some(0) }));
        assert!(
            started.elapsed() < Duration::from_secs(3),
            "the exit waited for the grandchild: {:?}",
            started.elapsed()
        );
    }

    #[tokio::test]
    async fn stop_kills_a_process_that_ignores_sigterm() {
        let (tx, rx) = mpsc::unbounded_channel();
        let p = spawn(
            &sh("trap '' TERM; while true; do sleep 1; done"),
            &HashMap::new(),
            tx,
        )
        .unwrap();
        tokio::time::sleep(Duration::from_millis(300)).await;
        p.stop(Duration::from_millis(500)).await;
        let ev = tokio::time::timeout(Duration::from_secs(10), collect(rx))
            .await
            .unwrap();
        assert!(matches!(ev.last(), Some(Event::Exited { .. })));
    }
}
