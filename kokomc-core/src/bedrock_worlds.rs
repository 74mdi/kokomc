//! Bedrock worlds: list with size and last played, back up and export as .mcworld,
//! import, duplicate, rename, delete.
//!
//! An isolated instance keeps its worlds in `<instance>/minecraft/games/com.mojang`; an older
//! shared one uses mcpelauncher's own com.mojang folder. A .mcworld is a zip with the world
//! files at its root.

use std::fs;
use std::io::{Read, Write};
use std::path::{Component, Path, PathBuf};

use crate::instance::Instance;
use crate::CoreError;

/// The com.mojang folder this instance really uses.
pub fn mojang_for(inst: &Instance) -> Option<PathBuf> {
    if inst.config.bedrock_isolated {
        Some(inst.game_dir().join("games/com.mojang"))
    } else {
        crate::bedrock_content::mojang_dir()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BWorld {
    pub folder: String,
    pub name: String,
    pub size_bytes: u64,
    /// Seconds since the Unix epoch of the newest change in the world's db folder.
    pub last_played: u64,
}

fn worlds_dir(inst: &Instance) -> Result<PathBuf, CoreError> {
    let m = mojang_for(inst)
        .ok_or_else(|| CoreError::NotFound("the mcpelauncher data folder".into()))?;
    Ok(m.join("minecraftWorlds"))
}

fn safe_name(s: &str) -> Result<(), CoreError> {
    if s.is_empty() || s == "." || s == ".." || s.contains(['/', '\\']) {
        return Err(CoreError::Invalid("bad world folder name".into()));
    }
    Ok(())
}

fn dir_stats(p: &Path) -> (u64, u64) {
    let (mut size, mut newest) = (0u64, 0u64);
    if let Ok(rd) = fs::read_dir(p) {
        for e in rd.flatten() {
            let Ok(md) = e.metadata() else { continue };
            if md.is_dir() {
                let (s, n) = dir_stats(&e.path());
                size += s;
                newest = newest.max(n);
            } else {
                size += md.len();
                let t = md
                    .modified()
                    .ok()
                    .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                    .map_or(0, |d| d.as_secs());
                newest = newest.max(t);
            }
        }
    }
    (size, newest)
}

pub fn list(inst: &Instance) -> Vec<BWorld> {
    let Ok(dir) = worlds_dir(inst) else {
        return Vec::new();
    };
    let mut out: Vec<BWorld> = fs::read_dir(&dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.path().join("level.dat").is_file())
        .map(|e| {
            let folder = e.file_name().to_string_lossy().into_owned();
            let name = fs::read_to_string(e.path().join("levelname.txt"))
                .map(|s| s.trim().to_string())
                .unwrap_or_default();
            let (size_bytes, last_played) = dir_stats(&e.path());
            BWorld {
                name: if name.is_empty() {
                    folder.clone()
                } else {
                    name
                },
                folder,
                size_bytes,
                last_played,
            }
        })
        .collect();
    out.sort_by_key(|w| std::cmp::Reverse(w.last_played));
    out
}

fn add_dir(zip: &mut zip::ZipWriter<fs::File>, root: &Path, dir: &Path) -> Result<(), CoreError> {
    let opts = zip::write::SimpleFileOptions::default();
    let zerr = |e: zip::result::ZipError| CoreError::Invalid(e.to_string());
    let mut entries: Vec<_> = fs::read_dir(dir)?.flatten().collect();
    entries.sort_by_key(|e| e.file_name());
    for e in entries {
        let p = e.path();
        let rel = p
            .strip_prefix(root)
            .map_err(|e| CoreError::Invalid(e.to_string()))?
            .to_string_lossy()
            .replace('\\', "/");
        if p.is_dir() {
            zip.add_directory(format!("{rel}/"), opts).map_err(zerr)?;
            add_dir(zip, root, &p)?;
        } else {
            zip.start_file(rel, opts).map_err(zerr)?;
            zip.write_all(&fs::read(&p)?)?;
        }
    }
    Ok(())
}

/// Write one world as a .mcworld at `out`.
pub fn export(inst: &Instance, folder: &str, out: &Path) -> Result<(), CoreError> {
    safe_name(folder)?;
    let src = worlds_dir(inst)?.join(folder);
    if !src.join("level.dat").is_file() {
        return Err(CoreError::NotFound(format!("world {folder}")));
    }
    if let Some(p) = out.parent() {
        fs::create_dir_all(p)?;
    }
    let mut zip = zip::ZipWriter::new(fs::File::create(out)?);
    add_dir(&mut zip, &src, &src)?;
    zip.finish()
        .map_err(|e| CoreError::Invalid(e.to_string()))?;
    Ok(())
}

/// Back up into `<instance>/backups/bedrock/<folder>-<time>.mcworld`.
pub fn backup(inst: &Instance, folder: &str) -> Result<PathBuf, CoreError> {
    let out = inst
        .meta_dir()
        .join("backups/bedrock")
        .join(format!("{folder}-{}.mcworld", crate::instance::now()));
    export(inst, folder, &out)?;
    Ok(out)
}

/// Import a .mcworld into a new world folder. Returns the folder name. Paths that try to leave
/// the world folder are refused.
pub fn import(inst: &Instance, file: &Path) -> Result<String, CoreError> {
    let bad = |e: zip::result::ZipError| CoreError::Invalid(format!("not a .mcworld: {e}"));
    let mut ar = zip::ZipArchive::new(fs::File::open(file)?).map_err(bad)?;
    let has_level = (0..ar.len()).any(|i| {
        ar.by_index(i)
            .map(|f| f.name().map(|n| n == "level.dat").unwrap_or(false))
            .unwrap_or(false)
    });
    if !has_level {
        return Err(CoreError::Invalid(
            "not a Bedrock world: level.dat is missing at the top of the file".into(),
        ));
    }
    let dir = worlds_dir(inst)?;
    fs::create_dir_all(&dir)?;
    let stem = file
        .file_stem()
        .map_or("world".into(), |s| s.to_string_lossy().into_owned());
    let base: String = stem
        .chars()
        .map(|c| {
            if c.is_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect();
    let mut folder = base.clone();
    let mut n = 1;
    while dir.join(&folder).exists() {
        n += 1;
        folder = format!("{base}-{n}");
    }
    let dest = dir.join(&folder);
    fs::create_dir_all(&dest)?;
    let res = (|| -> Result<(), CoreError> {
        for i in 0..ar.len() {
            let mut f = ar.by_index(i).map_err(bad)?;
            let name = f
                .name()
                .map_err(|_| CoreError::Invalid("unsafe path in archive".into()))?
                .into_owned();
            let rel = PathBuf::from(&name);
            if rel
                .components()
                .any(|c| !matches!(c, Component::Normal(_) | Component::CurDir))
            {
                return Err(CoreError::Invalid(format!(
                    "unsafe path in archive: {name}"
                )));
            }
            let target = dest.join(&rel);
            if f.is_dir() {
                fs::create_dir_all(&target)?;
            } else {
                if let Some(p) = target.parent() {
                    fs::create_dir_all(p)?;
                }
                let mut buf = Vec::new();
                f.read_to_end(&mut buf)?;
                fs::write(&target, buf)?;
            }
        }
        Ok(())
    })();
    if let Err(e) = res {
        let _ = fs::remove_dir_all(&dest);
        return Err(e);
    }
    Ok(folder)
}

fn copy_tree(from: &Path, to: &Path) -> std::io::Result<()> {
    fs::create_dir_all(to)?;
    for e in fs::read_dir(from)?.flatten() {
        let t = to.join(e.file_name());
        if e.path().is_dir() {
            copy_tree(&e.path(), &t)?;
        } else {
            fs::copy(e.path(), t)?;
        }
    }
    Ok(())
}

/// Copy a world. The copy is named "<name> copy". Returns the new folder.
pub fn duplicate(inst: &Instance, folder: &str) -> Result<String, CoreError> {
    safe_name(folder)?;
    let dir = worlds_dir(inst)?;
    let src = dir.join(folder);
    if !src.join("level.dat").is_file() {
        return Err(CoreError::NotFound(format!("world {folder}")));
    }
    let mut new = format!("{folder}-copy");
    let mut n = 1;
    while dir.join(&new).exists() {
        n += 1;
        new = format!("{folder}-copy{n}");
    }
    // Copied beside the world and moved into place only once the copy is whole. A copy that stopped
    // halfway keeps level.dat, so the world list would draw it as a real world with everything else
    // missing - the same wreck a failed instance duplicate used to leave.
    let dest = dir.join(&new);
    let stage = crate::staging::stage_path(&dest, "world");
    let _ = fs::remove_dir_all(&stage);
    let copied = (|| -> Result<(), CoreError> {
        copy_tree(&src, &stage)?;
        let name = fs::read_to_string(src.join("levelname.txt")).unwrap_or_else(|_| folder.into());
        fs::write(stage.join("levelname.txt"), format!("{} copy", name.trim()))?;
        fs::rename(&stage, &dest)?;
        Ok(())
    })();
    if let Err(e) = copied {
        let _ = fs::remove_dir_all(&stage);
        return Err(e);
    }
    Ok(new)
}

/// Change the name the game shows (levelname.txt). level.dat is left as it is; the game
/// updates its own copy the next time the world is saved.
pub fn rename(inst: &Instance, folder: &str, name: &str) -> Result<(), CoreError> {
    safe_name(folder)?;
    if name.trim().is_empty() || name.contains('\n') {
        return Err(CoreError::Invalid(
            "a world name is one non-empty line".into(),
        ));
    }
    let p = worlds_dir(inst)?.join(folder);
    if !p.join("level.dat").is_file() {
        return Err(CoreError::NotFound(format!("world {folder}")));
    }
    fs::write(p.join("levelname.txt"), name.trim())?;
    Ok(())
}

/// Delete a world. Back it up first if you want it back.
pub fn delete(inst: &Instance, folder: &str) -> Result<(), CoreError> {
    safe_name(folder)?;
    let p = worlds_dir(inst)?.join(folder);
    if !p.join("level.dat").is_file() {
        return Err(CoreError::NotFound(format!("world {folder}")));
    }
    fs::remove_dir_all(p)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::instance::{Edition, InstanceConfig, Loader};

    fn inst(root: &Path) -> Instance {
        let mut cfg = InstanceConfig::new("b", "", Loader::default());
        cfg.edition = Edition::Bedrock;
        cfg.bedrock_isolated = true;
        Instance::create(root, cfg).unwrap()
    }

    #[cfg(unix)]
    #[test]
    fn a_world_copy_that_fails_partway_leaves_no_world_behind() {
        use std::os::unix::fs::PermissionsExt;
        let t = tempfile::tempdir().unwrap();
        let i = inst(t.path());
        make_world(&i, "w1", "One");
        let dir = mojang_for(&i).unwrap().join("minecraftWorlds");
        let blocked = dir.join("w1").join("db").join("secret.ldb");
        fs::create_dir_all(blocked.parent().unwrap()).unwrap();
        fs::write(&blocked, b"x").unwrap();
        fs::set_permissions(&blocked, fs::Permissions::from_mode(0o000)).unwrap();

        let err = duplicate(&i, "w1").expect_err("the copy cannot read a locked file");
        assert!(
            err.to_string().to_lowercase().contains("permission denied"),
            "{err}"
        );
        let left: Vec<String> = fs::read_dir(&dir)
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().to_string())
            .collect();
        assert_eq!(
            left,
            vec!["w1".to_string()],
            "only the original world is left: {left:?}"
        );
        fs::set_permissions(&blocked, fs::Permissions::from_mode(0o600)).unwrap();
    }

    fn make_world(i: &Instance, folder: &str, name: &str) {
        let w = mojang_for(i).unwrap().join("minecraftWorlds").join(folder);
        fs::create_dir_all(w.join("db")).unwrap();
        fs::write(w.join("level.dat"), b"dat").unwrap();
        fs::write(w.join("levelname.txt"), name).unwrap();
        fs::write(w.join("db/000001.ldb"), vec![7u8; 1000]).unwrap();
    }

    #[test]
    fn export_import_duplicate_rename_delete_roundtrip() {
        let t = tempfile::tempdir().unwrap();
        let i = inst(t.path());
        assert!(list(&i).is_empty());
        make_world(&i, "abc=", "My World");
        let l = list(&i);
        assert_eq!(l.len(), 1);
        assert_eq!(l[0].name, "My World");
        assert!(l[0].size_bytes >= 1003 && l[0].last_played > 0);

        let out = t.path().join("x/My_World.mcworld");
        export(&i, "abc=", &out).unwrap();
        let f = import(&i, &out).unwrap();
        assert_eq!(f, "My_World");
        assert_eq!(
            fs::read(
                mojang_for(&i)
                    .unwrap()
                    .join("minecraftWorlds/My_World/db/000001.ldb")
            )
            .unwrap()
            .len(),
            1000
        );
        assert_eq!(import(&i, &out).unwrap(), "My_World-2");

        let d = duplicate(&i, "abc=").unwrap();
        rename(&i, &d, "Other").unwrap();
        assert!(list(&i).iter().any(|w| w.name == "Other"));
        assert!(backup(&i, "abc=").unwrap().is_file());
        delete(&i, &d).unwrap();
        assert!(!list(&i).iter().any(|w| w.name == "Other"));
        assert!(delete(&i, "../etc").is_err());
    }

    #[test]
    fn hostile_and_foreign_archives_are_refused() {
        let t = tempfile::tempdir().unwrap();
        let i = inst(t.path());
        let bad = t.path().join("evil.mcworld");
        let mut z = zip::ZipWriter::new(fs::File::create(&bad).unwrap());
        let o = zip::write::SimpleFileOptions::default();
        z.start_file("level.dat", o).unwrap();
        z.write_all(b"x").unwrap();
        z.start_file("../escape.txt", o).unwrap();
        z.write_all(b"x").unwrap();
        z.finish().unwrap();
        assert!(import(&i, &bad).is_err());
        assert!(!t.path().join("escape.txt").exists());
        assert!(list(&i).is_empty(), "failed import leaves nothing behind");

        let plain = t.path().join("plain.zip");
        let mut z = zip::ZipWriter::new(fs::File::create(&plain).unwrap());
        z.start_file("readme.txt", o).unwrap();
        z.finish().unwrap();
        assert!(import(&i, &plain)
            .unwrap_err()
            .to_string()
            .contains("level.dat"));
    }
}
