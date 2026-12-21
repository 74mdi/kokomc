//! `launch` subcommand, split out of main.rs.

use crate::cli::*;

/// The launch error a person gets when nothing is signed in. The window says this in its own
/// words (gui::window_launch_note) and reads the sentence from here, so the two cannot drift.
pub const NO_ACCOUNT_NOTE: &str = "no account yet. Sign in with `kokomc login`, or play without one: `kokomc account add-offline NAME`";

/// The parenthetical the command line adds to a failed command when a proxy is set, because from
/// there a wrong or dead proxy looks exactly like no internet. The window reads the same sentence.
pub fn proxy_hint(proxy: &str) -> String {
    format!("(a proxy is set: {proxy}; check it or clear it)")
}

pub(crate) async fn launch(
    layout: &Layout,
    settings: &Settings,
    name: &str,
    server: Option<String>,
    world: Option<String>,
    print_command: bool,
    json: bool,
) -> R<()> {
    let mut inst = find(layout, name)?;
    // Quick-join: --server may be a name or position from this instance's server list.
    let server = match server {
        Some(w) if !w.contains(['.', ':']) || w.parse::<usize>().is_ok() => {
            let l = kokomc_core::serverlist::list(&inst).unwrap_or_default();
            let hit = match w.parse::<usize>() {
                Ok(n) if n >= 1 => l.get(n - 1),
                _ => l.iter().find(|e| e.name == w),
            };
            Some(hit.map_or(w, |e| e.ip.clone()))
        }
        other => other,
    };
    if inst.is_bedrock() {
        let b = match kokomc_core::bedrock::detect(&layout.root) {
            Some(b) => b,
            None => {
                println!(
                    "mcpelauncher not set up yet; downloading the official build v{} (one time)",
                    kokomc_core::bedrock::MCPE_VERSION
                );
                let dl = downloader(settings)?;
                let b = kokomc_core::bedrock::install(&layout.root, &dl, None).await?;
                println!("ready: {}", b.label());
                b
            }
        };
        let (cmd, build) = kokomc_core::bedrock::launch_command(&b, &layout.root, &inst)?;
        if print_command {
            let args: Vec<String> = cmd
                .get_args()
                .map(|a| a.to_string_lossy().into_owned())
                .collect();
            let env: std::collections::BTreeMap<String, String> = cmd
                .get_envs()
                .filter_map(|(k, v)| {
                    Some((
                        k.to_string_lossy().into_owned(),
                        v?.to_string_lossy().into_owned(),
                    ))
                })
                .collect();
            let line = format!("{} {}", cmd.get_program().to_string_lossy(), args.join(" "));
            if json {
                println!(
                    "{}",
                    serde_json::to_string_pretty(
                        &serde_json::json!({"command": line, "program": cmd.get_program().to_string_lossy(), "args": args, "env": env, "game_build": build.id, "game_options": inst.config.bedrock_game_options})
                    )?
                );
            } else {
                println!("{line}");
                for (k, v) in &env {
                    println!("env {k}={v}");
                }
            }
            return Ok(());
        }
        println!(
            "starting {} with game build {} ({})",
            b.label(),
            build.id,
            build.label
        );
        if let Err(e) = kokomc_core::bedrock::write_game_options(&inst) {
            eprintln!("note: could not write the game options: {e}");
        }
        let started = kokomc_core::instance::now();
        let mut child = kokomc_core::bedrock::spawn_logged(cmd, &inst)?;
        println!("log: {}", inst.game_dir().join("logs/latest.log").display());
        child.wait()?;
        let _ = inst.record_played(started, kokomc_core::instance::now());
        return Ok(());
    }
    let dl = downloader(settings)?;
    let accounts = Accounts::load(&layout.accounts_file())?;
    let rec = match accounts.active_account() {
        Some(r) => r.clone(),
        None if print_command => AccountRecord {
            name: "Player".into(),
            uuid: "00000000-0000-0000-0000-000000000000".into(),
            kind: kokomc_core::accounts::AccountKind::Offline,
        },
        None => return Err(NO_ACCOUNT_NOTE.into()),
    };
    let account = if rec.kind == kokomc_core::accounts::AccountKind::Offline || print_command {
        // No sign-in, no token, no network: the offline uuid the game itself would use.
        eprintln!(
            "offline profile {}: online-mode servers and Realms need a Microsoft account",
            rec.name
        );
        Account {
            name: rec.name.clone(),
            uuid: rec.uuid.clone(),
            access_token: "0".to_string(),
            xuid: String::new(),
            client_id: String::new(),
        }
    } else {
        let store = Keychain;
        let refresh = tokio::task::block_in_place(|| accounts.refresh_token(&rec.uuid, &store))?
            .ok_or("the saved sign-in is gone from the keychain, run `kokomc login` again")?;
        let auth = Auth::new(&settings.client_id(), dl.clone())?;
        let tokens = auth.refresh(&refresh).await?;
        if tokens.refresh_token != refresh {
            tokio::task::block_in_place(|| {
                store.set(
                    &format!("refresh-token:{}", rec.uuid),
                    &tokens.refresh_token,
                )
            })?;
        }
        let session = auth.minecraft_session(&tokens.access_token).await?;
        Account {
            name: session.name,
            uuid: session.uuid,
            access_token: session.access_token.clone(),
            xuid: session.xuid,
            client_id: settings.client_id(),
        }
    };
    let access_token = account.access_token.clone();
    let installer = Installer::new(layout.clone(), dl);
    let last = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let l2 = last.clone();
    let cb: kokomc_core::download::OnProgress = Arc::new(move |p| {
        // Piped (GUI) gets every file, a terminal gets every 100.
        use std::io::IsTerminal;
        let step = if std::io::stderr().is_terminal() {
            p.files_done / 100
        } else {
            p.files_done
        };
        if l2.swap(step, std::sync::atomic::Ordering::Relaxed) != step {
            // The first line lands before any file is in flight, so name one only when there
            // is one. The name sits behind " | " so a reader (the GUI row) can put the counts
            // and the file in different columns instead of running one long line off the edge.
            eprintln!("{}", download_line(&p));
        }
    });
    // Ctrl+C (the GUI's stop button) must also end the download phase, not
    // only the running game. Files already fetched stay cached for a retry.
    let ready = tokio::select! {
        r = launcher::prepare(layout, &installer, &inst, account, server, world, Some(cb)) => r?,
        _ = tokio::signal::ctrl_c() => {
            eprintln!("stopped before the game started; downloaded files are kept");
            return Ok(());
        }
    };
    eprintln!(
        "Java {} at {}",
        ready.java.version,
        ready.java.path.display()
    );
    for n in &ready.notes {
        eprintln!("note: {n}");
    }
    eprintln!("{}", ready.command.display_redacted(&access_token));
    if print_command {
        let cfg = &inst.config;
        let preset = launcher::PRESETS
            .iter()
            .find(|p| {
                p.flags.iter().map(|s| s.to_string()).collect::<Vec<_>>() == cfg.jvm_args
                    && !cfg.jvm_args.is_empty()
            })
            .map_or("custom", |p| p.name);
        let warnings = launcher::preset_warnings(
            preset,
            Some(ready.java.major),
            cfg.max_mem_mb,
            kokomc_core::tune::total_ram_mb(),
        );
        let line = ready.command.display_redacted(&access_token);
        if json {
            println!(
                "{}",
                serde_json::to_string_pretty(&serde_json::json!({
                    "command": line,
                    "program": ready.command.program,
                    "args": ready.command.args.iter().map(|a| if a == &access_token { "<token>".to_string() } else { a.clone() }).collect::<Vec<_>>(),
                    "cwd": ready.command.cwd,
                    "env": ready.env,
                    "java": ready.java.path,
                    "warnings": warnings,
                }))?
            );
        } else {
            println!("{line}");
            for (k, v) in &ready.env {
                println!("env {k}={v}");
            }
            for w in warnings {
                println!("warning: {w}");
            }
        }
        return Ok(());
    }
    let started = kokomc_core::instance::now();
    // Before the game runs a second: a launcher closed or killed while the game runs must still
    // leave the instance saying it was played.
    let _ = inst.record_started(started);
    let (tx, mut rx) = mpsc::unbounded_channel();
    let proc = kokomc_core::launch::spawn(&ready.command, &ready.env, tx)?;
    let mut log = String::new();
    let mut exit_code: Option<i32> = None;
    let mut stopping = false;
    loop {
        tokio::select! {
            e = rx.recv() => match e {
                Some(Event::Line { text, .. }) => { println!("{text}"); log.push_str(&text); log.push('\n'); }
                Some(Event::Exited { code }) => { eprintln!("game exited with {code:?}"); exit_code = code; break; }
                None => break,
            },
            _ = tokio::signal::ctrl_c() => { eprintln!("stopping the game"); stopping = true; proc.stop(std::time::Duration::from_secs(10)).await; }
            // A plain `kill`, and the timeout a script uses, send SIGTERM: that has to end the
            // game and record the time it ran, not leave the instance saying it was never played.
            _ = term_signal() => { eprintln!("stopping the game"); stopping = true; proc.stop(std::time::Duration::from_secs(10)).await; }
        }
    }
    inst.record_played(started, kokomc_core::instance::now())?;
    for h in kokomc_core::launch::analyze(&log) {
        eprintln!("\n{}\n  {}", h.title, h.advice);
    }
    // A crashed game must fail the command too: the GUI reads this exit
    // status to show the crash dialog instead of reporting "finished". A
    // signal death (OOM killer, kill -9) reports no code and is also a
    // crash, unless the user asked to stop the game themselves.
    match exit_code {
        Some(0) => Ok(()),
        None if stopping => Ok(()),
        Some(c) => {
            Err(kokomc_core::CoreError::Invalid(format!("the game exited with code {c}")).into())
        }
        None => Err(
            kokomc_core::CoreError::Invalid("the game was killed by a signal".to_string()).into(),
        ),
    }
}

/// The line a download prints: how many files, how many bytes, and the file that just landed.
///
/// The total is only shown when every file in the batch came with a size. A pack that leaves a
/// size out makes the sum a lower bound, and a line reading "53 MB of 51.7 MB" is the sort of
/// number that makes a person stop trusting the rest of the row.
fn download_line(p: &kokomc_core::download::Progress) -> String {
    let name = if p.current.is_empty() {
        String::new()
    } else {
        format!(" | {}", p.current)
    };
    if p.bytes_total > 0 && p.bytes_total_known {
        format!(
            "downloaded {}/{} files, {} of {}{}",
            p.files_done,
            p.files_total,
            kokomc_core::util::mb(p.bytes_done),
            kokomc_core::util::mb(p.bytes_total),
            name
        )
    } else if p.bytes_done > 0 {
        format!(
            "downloaded {}/{} files, {} so far{}",
            p.files_done,
            p.files_total,
            kokomc_core::util::mb(p.bytes_done),
            name
        )
    } else {
        format!(
            "downloaded {}/{} files{}",
            p.files_done, p.files_total, name
        )
    }
}

/// Resolves when the process is asked to stop with SIGTERM. Never on Windows, which has no such
/// signal; the arm that waits on it there simply never fires.
async fn term_signal() {
    #[cfg(unix)]
    {
        if let Ok(mut s) = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
        {
            s.recv().await;
            return;
        }
    }
    std::future::pending::<()>().await
}

#[cfg(test)]
mod tests {
    use super::download_line;
    use kokomc_core::download::Progress;

    fn p(done: usize, total: usize, bytes: u64, sum: u64, known: bool) -> Progress {
        Progress {
            files_done: done,
            files_total: total,
            bytes_done: bytes,
            bytes_total: sum,
            bytes_total_known: known,
            current: "mods/sodium.jar".into(),
        }
    }

    // A total the bytes then run past is what "53 MB of 51.7 MB" was: the pack left one file's
    // size out, so the sum was a lower bound. The line says the bytes so far instead.
    #[test]
    fn a_total_is_only_shown_when_every_size_is_known() {
        let line = download_line(&p(476, 484, 53_000_000, 51_700_000, true));
        assert!(line.contains(" of "), "{line}");
        let line = download_line(&p(476, 484, 53_000_000, 51_700_000, false));
        assert!(!line.contains(" of "), "{line}");
        assert!(line.contains("so far"), "{line}");
        assert!(line.ends_with("| mods/sodium.jar"), "{line}");
        let line = download_line(&Progress {
            files_done: 0,
            files_total: 484,
            bytes_done: 0,
            bytes_total: 0,
            bytes_total_known: true,
            current: String::new(),
        });
        assert_eq!(line, "downloaded 0/484 files");
    }
}
