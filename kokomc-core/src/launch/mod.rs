//! Launching the game: command line, natives, process, crash hints.

pub mod command;
pub mod crash;
pub mod natives;
pub mod process;

pub use command::{Account, LaunchCommand, LaunchSpec};
pub use crash::{analyze, CrashHint, CrashKind};
pub use process::{spawn, Event, GameProcess, Stream};

#[derive(Debug, thiserror::Error)]
pub enum LaunchError {
    #[error("version has no main class")]
    NoMainClass,
    #[error("io: {0}")]
    Io(#[from] std::io::Error),
    #[error("zip: {0}")]
    Zip(String),
}
