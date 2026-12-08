//! Desktop notifications through the tools each OS already has. No dependency, no daemon.
//! Off unless the user turns `notifications` on in settings.

use std::process::{Command, Stdio};

/// The command that shows a notification on this OS: (program, args).
pub fn command_for(os: &str, title: &str, body: &str) -> Option<(String, Vec<String>)> {
    match os {
        "linux" => Some((
            "notify-send".into(),
            vec![
                "--app-name=kokomc".into(),
                "--".into(),
                title.into(),
                body.into(),
            ],
        )),
        "macos" => {
            let esc = |s: &str| s.replace('\\', "\\\\").replace('"', "\\\"");
            Some((
                "osascript".into(),
                vec![
                    "-e".into(),
                    format!(
                        "display notification \"{}\" with title \"{}\"",
                        esc(body),
                        esc(title)
                    ),
                ],
            ))
        }
        "windows" => {
            // A balloon tip: works on every supported Windows without extra modules.
            let q = |s: &str| s.replace('\'', "''");
            let script = format!(
                "Add-Type -AssemblyName System.Windows.Forms; $n = New-Object System.Windows.Forms.NotifyIcon; \
                 $n.Icon = [System.Drawing.SystemIcons]::Information; $n.Visible = $true; \
                 $n.ShowBalloonTip(5000, '{}', '{}', 'Info'); Start-Sleep -Seconds 6; $n.Dispose()",
                q(title),
                q(body)
            );
            Some((
                "powershell".into(),
                vec!["-NoProfile".into(), "-Command".into(), script],
            ))
        }
        _ => None,
    }
}

/// Fire and forget. Returns whether a notifier program could be started.
pub fn send(title: &str, body: &str) -> bool {
    let Some((prog, args)) = command_for(std::env::consts::OS, title, body) else {
        return false;
    };
    crate::platform::with_no_window(Command::new(prog))
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .is_ok()
}

/// What to say when a game ends. None when a quiet exit needs no notice.
pub fn game_ended(name: &str, exit_code: Option<i32>) -> Option<(String, String)> {
    match exit_code {
        Some(0) => None,
        Some(c) => Some((
            format!("{name} crashed"),
            format!("The game stopped with code {c}. The Logs tab in kokomc has the details."),
        )),
        None => Some((
            format!("{name} stopped"),
            "The game was ended before it exited by itself.".to_string(),
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quotes_in_text_cannot_break_out() {
        let (_, a) = command_for("macos", "T\"x", "b\\\"c").unwrap();
        assert!(a[1].contains("with title \"T\\\"x\""));
        let (_, w) = command_for("windows", "it's", "a'b").unwrap();
        assert!(w[2].contains("'it''s'") && w[2].contains("'a''b'"));
        let (p, l) = command_for("linux", "-x", "--y").unwrap();
        assert_eq!(p, "notify-send");
        assert!(
            l.contains(&"--".to_string()),
            "text after -- is never an option"
        );
        assert!(command_for("plan9", "a", "b").is_none());
    }

    #[test]
    fn only_bad_exits_notify() {
        assert!(game_ended("x", Some(0)).is_none());
        assert!(game_ended("x", Some(1)).unwrap().0.contains("crashed"));
        assert!(game_ended("x", None).is_some());
    }
}
