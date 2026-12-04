//! Bedrock content: worlds, resource packs and behavior packs.
//!
//! Bedrock instances run inside mcpelauncher, so their content lives in
//! mcpelauncher's own com.mojang folder and is shared by every Bedrock
//! instance. kokomc reads and manages that folder honestly: the lists say
//! where the files are and that they are shared.

use std::path::{Path, PathBuf};

/// mcpelauncher's com.mojang folder, native/managed or flatpak.
pub fn mojang_dir() -> Option<PathBuf> {
    let home = std::env::var_os("HOME").map(PathBuf::from)?;
    let data = std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| home.join(".local/share"));
    [
        data.join("mcpelauncher/games/com.mojang"),
        home.join(".var/app/io.mrarm.mcpelauncher/data/mcpelauncher/games/com.mojang"),
    ]
    .into_iter()
    .find(|c| c.is_dir())
}

/// A bedrock world save.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BedrockWorld {
    pub folder: String,
    pub name: String,
}

/// A pack entry (folder or .mcpack/.zip file).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pack {
    pub name: String,
    pub is_file: bool,
}

fn entries(dir: &Path) -> impl Iterator<Item = (String, bool)> {
    std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .filter_map(|e| e.ok())
        .map(|e| {
            (
                e.file_name().to_string_lossy().into_owned(),
                e.file_type().map(|t| t.is_file()).unwrap_or(false),
            )
        })
}

/// Saved worlds, newest name first by folder order.
pub fn worlds(mojang: &Path) -> Vec<BedrockWorld> {
    let mut out: Vec<BedrockWorld> = entries(&mojang.join("minecraftWorlds"))
        .filter(|(_, is_file)| !is_file)
        .map(|(folder, _)| {
            let name = std::fs::read_to_string(
                mojang
                    .join("minecraftWorlds")
                    .join(&folder)
                    .join("levelname.txt"),
            )
            .map(|s| s.trim().to_string())
            .unwrap_or_default();
            BedrockWorld {
                name: if name.is_empty() {
                    folder.clone()
                } else {
                    name
                },
                folder,
            }
        })
        .collect();
    out.sort_by(|a, b| a.name.cmp(&b.name));
    out
}

/// Resource packs (.mcpack/.zip files or unpacked folders).
pub fn resource_packs(mojang: &Path) -> Vec<Pack> {
    packs(mojang, "resource_packs")
}

/// Behavior packs (.mcpack/.zip files or unpacked folders).
pub fn behavior_packs(mojang: &Path) -> Vec<Pack> {
    packs(mojang, "behavior_packs")
}

fn packs(mojang: &Path, kind: &str) -> Vec<Pack> {
    let mut out: Vec<Pack> = entries(&mojang.join(kind))
        .map(|(name, is_file)| Pack { name, is_file })
        .collect();
    out.sort_by(|a, b| a.name.cmp(&b.name));
    out
}

/// Files in a Java instance's pack folder (resourcepacks or shaderpacks).
pub fn java_packs(inst_dir: &Path, kind: &str) -> Vec<Pack> {
    let mut out: Vec<Pack> = entries(&inst_dir.join(".minecraft").join(kind))
        .chain(entries(&inst_dir.join(kind)))
        .map(|(name, is_file)| Pack { name, is_file })
        .collect();
    out.sort_by(|a, b| a.name.cmp(&b.name));
    out.dedup_by(|a, b| a.name == b.name);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_world_names_from_levelname() {
        let tmp = tempfile::tempdir().unwrap();
        let w = tmp.path().join("minecraftWorlds").join("abc123=");
        std::fs::create_dir_all(&w).unwrap();
        std::fs::write(w.join("levelname.txt"), "My World\n").unwrap();
        let got = worlds(tmp.path());
        assert_eq!(got.len(), 1);
        assert_eq!(got[0].name, "My World");
        assert_eq!(got[0].folder, "abc123=");
    }

    #[test]
    fn packs_list_files_and_folders() {
        let tmp = tempfile::tempdir().unwrap();
        let rp = tmp.path().join("resource_packs");
        std::fs::create_dir_all(rp.join("unpacked-one")).unwrap();
        std::fs::write(rp.join("cool.mcpack"), b"x").unwrap();
        let got = resource_packs(tmp.path());
        assert_eq!(got.len(), 2);
        assert!(got.iter().any(|p| p.name == "cool.mcpack" && p.is_file));
        assert!(got.iter().any(|p| p.name == "unpacked-one" && !p.is_file));
    }

    #[test]
    fn missing_folders_are_empty_lists() {
        let tmp = tempfile::tempdir().unwrap();
        assert!(worlds(tmp.path()).is_empty());
        assert!(behavior_packs(tmp.path()).is_empty());
        assert!(java_packs(tmp.path(), "resourcepacks").is_empty());
    }
}
