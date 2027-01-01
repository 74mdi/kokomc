//! `kokomc`: command line and window.

// On Windows a release build is a GUI-subsystem program: launching it never
// opens a console window (the user reported a terminal behind the app on
// Windows). Debug builds keep the console so logs stay visible while
// developing.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]
// The instance JSON gained two pack fields and the serde_json object literal needs more headroom.
#![recursion_limit = "256"]

mod cli;
mod cmds;
mod gui;
mod launchcmd;
mod markdown;
mod modscmd;
mod presence;

#[tokio::main]
async fn main() {
    // A GUI-subsystem binary has no console. When it is run from a terminal
    // with arguments (CLI mode), borrow that terminal so output stays
    // readable; with no arguments (GUI launch) nothing opens.
    #[cfg(windows)]
    attach_parent_console_for_cli();
    // `kokomc ... | head` closes stdout early; leave quietly instead of printing a panic.
    let default_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let msg = info.to_string();
        if msg.contains("Broken pipe") {
            std::process::exit(0);
        }
        // A GUI panic has no console to print to, so it must land in a file
        // the user can find and send back.
        let dir = std::env::var("KOKOMC_DATA_DIR")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|_| kokomc_core::platform::data_dir())
            .join("logs");
        let _ = std::fs::create_dir_all(&dir);
        let when = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        if let Ok(mut f) = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(dir.join("panics.log"))
        {
            use std::io::Write;
            let _ = writeln!(f, "[{when}] {msg}");
        }
        default_hook(info);
    }));
    if std::env::args().nth(1).as_deref() == Some("--credits") {
        println!("{CREDITS}");
        return;
    }
    // Parsed through cli::command() so the usage lines name the program, not the file it was run
    // from: a released asset has a version in its name.
    let matches = cli::command().get_matches();
    let cli =
        <Cli as clap::FromArgMatches>::from_arg_matches(&matches).unwrap_or_else(|e| e.exit());
    if let Err(e) = run(cli).await {
        // One place decides what a person reads. A core error has a sentence of its own;
        // anything else falls back to its Display text, which is what the log wants.
        let line = match e.downcast_ref::<kokomc_core::CoreError>() {
            Some(core) => core.message(),
            None => e.to_string(),
        };
        eprintln!("error: {line}");
        std::process::exit(1);
    }
}

#[cfg(windows)]
use cli::attach_parent_console_for_cli;
use cli::{run, Cli, CREDITS};
