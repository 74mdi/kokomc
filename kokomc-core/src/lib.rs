#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used, clippy::panic))]
//! kokomc core: launcher logic with no UI.

pub mod accounts;
pub mod auth;
pub mod crashes;
pub mod download;
pub mod forge;
pub mod install;
pub mod instance;
pub mod java;
pub mod java_manager;
pub mod launch;
pub mod launcher;
pub mod layout;
pub mod log4shell;
pub mod meta;
pub mod settings;
pub mod shortcut;
pub mod tune;
pub mod util;
pub mod wrappers;

pub use instance::{Instance, InstanceConfig, Loader, LoaderKind};
pub use layout::Layout;

#[derive(Debug, thiserror::Error)]
pub enum CoreError {
    #[error("io: {0}")]
    Io(#[from] std::io::Error),
    #[error("config: {0}")]
    Config(String),
    #[error("{0}")]
    Invalid(String),
    #[error("not found: {0}")]
    NotFound(String),
}
