//! Windows: find the official Minecraft Bedrock install, link to its worlds and packs, launch it.
//!
//! kokomc never runs the game itself on Windows or macOS. It only finds the folders that the
//! official game already uses, and starts the official game through its registered `minecraft:`
//! link. There is no official Bedrock Edition for macOS (only iOS apps on Apple silicon), so
//! nothing is detected there.

use serde::Serialize;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct Official {
    /// `windows-store` (UWP) or `windows-gdk` (newer builds).
    pub kind: String,
    /// The `com.mojang` folder.
    pub mojang: PathBuf,
    pub worlds: PathBuf,
    pub resource_packs: PathBuf,
    pub behavior_packs: PathBuf,
}

fn entry(kind: &str, mojang: PathBuf) -> Official {
    Official {
        kind: kind.into(),
        worlds: mojang.join("minecraftWorlds"),
        resource_packs: mojang.join("resource_packs"),
        behavior_packs: mojang.join("behavior_packs"),
        mojang,
    }
}

/// Every install found under the given `LOCALAPPDATA` and `APPDATA` folders.
pub fn detect_in(local_app_data: Option<&Path>, app_data: Option<&Path>) -> Vec<Official> {
    let mut out = Vec::new();
    if let Some(l) = local_app_data {
        let m = l
            .join("Packages")
            .join("Microsoft.MinecraftUWP_8wekyb3d8bbwe")
            .join("LocalState")
            .join("games")
            .join("com.mojang");
        if m.is_dir() {
            out.push(entry("windows-store", m));
        }
    }
    if let Some(a) = app_data {
        // GDK builds keep data per Xbox user: Minecraft Bedrock/Users/<id>/games/com.mojang.
        let users = a.join("Minecraft Bedrock").join("Users");
        let mut ids: Vec<PathBuf> = std::fs::read_dir(users)
            .into_iter()
            .flatten()
            .flatten()
            .map(|e| e.path())
            .collect();
        ids.sort();
        for u in ids {
            let m = u.join("games").join("com.mojang");
            if m.is_dir() {
                out.push(entry("windows-gdk", m));
            }
        }
    }
    out
}

pub fn detect() -> Vec<Official> {
    if !cfg!(windows) {
        return Vec::new();
    }
    let l = std::env::var_os("LOCALAPPDATA").map(PathBuf::from);
    let a = std::env::var_os("APPDATA").map(PathBuf::from);
    detect_in(l.as_deref(), a.as_deref())
}

/// Start the official game through its `minecraft:` link. Windows only.
pub fn launch() -> Result<(), String> {
    if !cfg!(windows) {
        return Err("launching the official game is only supported on Windows".into());
    }
    std::process::Command::new("cmd")
        .args(["/C", "start", "", "minecraft:"])
        .spawn()
        .map(|_| ())
        .map_err(|e| format!("could not start the official game: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_store_and_gdk_installs() {
        let t = tempfile::tempdir().unwrap();
        let local = t.path().join("local");
        let roam = t.path().join("roam");
        std::fs::create_dir_all(
            local.join("Packages/Microsoft.MinecraftUWP_8wekyb3d8bbwe/LocalState/games/com.mojang"),
        )
        .unwrap();
        std::fs::create_dir_all(roam.join("Minecraft Bedrock/Users/123/games/com.mojang")).unwrap();
        std::fs::create_dir_all(roam.join("Minecraft Bedrock/Users/Shared")).unwrap();
        let f = detect_in(Some(&local), Some(&roam));
        assert_eq!(f.len(), 2);
        assert_eq!(f[0].kind, "windows-store");
        assert_eq!(f[1].kind, "windows-gdk");
        assert!(f[1].worlds.ends_with("minecraftWorlds"));
        assert!(detect_in(None, None).is_empty());
    }

    #[cfg(unix)]
    #[test]
    fn launch_is_refused_off_windows() {
        assert!(launch().is_err());
        assert!(detect().is_empty());
    }
}
