//! Version metadata for Minecraft. Pure parsing: no network and no disk, so every part is testable with fixtures.

pub mod mojang;
pub mod rules;

pub use mojang::{
    ArgValue, Argument, Artifact, AssetIndexRef, JavaVersion, Library, LibraryDownloads, Manifest,
    ManifestEntry, VersionJson, VersionKind,
};
pub use rules::{Env, Os, Rule, RuleAction};

#[derive(Debug, thiserror::Error)]
pub enum MetaError {
    #[error("bad json: {0}")]
    Json(#[from] serde_json::Error),
    #[error("version {0} not found")]
    NotFound(String),
    #[error("{0}")]
    Invalid(String),
}
