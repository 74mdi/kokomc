#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used, clippy::panic))]
//! kokomc core: launcher logic with no UI.

pub mod accounts;
pub mod auth;
pub mod backup;
pub mod bedrock;
pub mod bedrock_content;
pub mod bedrock_official;
pub mod bedrock_options;
pub mod bedrock_packs;
pub mod bedrock_pads;
pub mod bedrock_worlds;
pub mod bisect;
pub mod clean;
pub mod crashes;
pub mod curseforge;
pub mod doctor;
pub mod download;
pub mod export;
pub mod forge;
pub mod ftb;
pub mod geyser;
pub mod install;
pub mod instance;
pub mod java;
pub mod java_manager;
pub mod lastlaunch;
pub mod launch;
pub mod launcher;
pub mod layout;
pub mod liteloader;
pub mod loadouts;
pub mod localserver;
pub mod lockfile;
pub mod log4shell;
pub mod logs;
pub mod meta;
pub mod modpack;
pub mod modrinth;
pub mod mods;
pub mod modupdate;
pub mod mrpack;
pub mod nbt;
pub mod notify;
pub mod optimize;
pub mod optsync;
pub mod platform;
pub mod prism;
pub mod serverlist;
pub mod servers;
pub mod service;
pub mod settings;
pub mod setup;
pub mod share;
pub mod shortcut;
pub mod skins;
pub mod tune;
pub mod update;
pub mod uri;
pub mod util;
pub mod worlds;
pub mod wrappers;

pub use instance::{Instance, InstanceConfig, Loader, LoaderKind};
pub use layout::Layout;

impl From<download::DownloadError> for CoreError {
    fn from(e: download::DownloadError) -> CoreError {
        CoreError::Invalid(e.to_string())
    }
}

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
