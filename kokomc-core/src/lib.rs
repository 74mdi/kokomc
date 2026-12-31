#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used, clippy::panic))]
//! kokomc core: launcher logic with no UI.

pub mod accounts;
pub mod atlauncher;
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
pub mod fault;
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
pub mod md5;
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
pub mod staging;
pub mod technic;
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

impl CoreError {
    /// The one place that turns a core error into a sentence for the window. The Display
    /// form keeps its "io: " and "config: " prefixes for the log, where a machine reads it;
    /// a person gets words that say what happened and what they can do about it.
    pub fn message(&self) -> String {
        match self {
            CoreError::Io(e) => match e.kind() {
                std::io::ErrorKind::NotFound => "that file is not there any more".to_string(),
                std::io::ErrorKind::PermissionDenied => {
                    "kokomc is not allowed to change that file".to_string()
                }
                std::io::ErrorKind::AlreadyExists => "that is already there".to_string(),
                std::io::ErrorKind::DirectoryNotEmpty => {
                    "that folder still has files in it".to_string()
                }
                _ => format!("the disk could not be read or written ({e})"),
            },
            CoreError::Config(s) => format!("the settings file could not be used: {s}"),
            // These are written as sentences where they are raised, so they pass through.
            CoreError::Invalid(s) => s.clone(),
            CoreError::NotFound(s) => format!("{s} is not there"),
        }
    }
}

#[cfg(test)]
mod error_tests {
    use super::CoreError;

    #[test]
    fn errors_read_as_sentences() {
        let missing = CoreError::Io(std::io::Error::from(std::io::ErrorKind::NotFound));
        assert_eq!(missing.message(), "that file is not there any more");
        let denied = CoreError::Io(std::io::Error::from(std::io::ErrorKind::PermissionDenied));
        assert_eq!(
            denied.message(),
            "kokomc is not allowed to change that file"
        );
        let other = CoreError::Io(std::io::Error::other("disk on fire"));
        assert!(other
            .message()
            .starts_with("the disk could not be read or written"));
        assert_eq!(
            CoreError::Invalid("an instance called x already exists".into()).message(),
            "an instance called x already exists"
        );
        assert_eq!(
            CoreError::NotFound("the 1.21.4 manifest".into()).message(),
            "the 1.21.4 manifest is not there"
        );
        assert_eq!(
            CoreError::Config("line 3 is not a table".into()).message(),
            "the settings file could not be used: line 3 is not a table"
        );
        let there = CoreError::Io(std::io::Error::from(std::io::ErrorKind::AlreadyExists));
        assert_eq!(there.message(), "that is already there");
        let full = CoreError::Io(std::io::Error::from(std::io::ErrorKind::DirectoryNotEmpty));
        assert_eq!(full.message(), "that folder still has files in it");
        assert!(!full.message().contains("os error"));
    }
}
