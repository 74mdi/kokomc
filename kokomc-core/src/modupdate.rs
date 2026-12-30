//! Safe mod updates: show what would change, snapshot the mods folder, apply, and undo.

use crate::{
    instance::{now, Instance},
    modrinth::{Modrinth, Planned},
    mods, CoreError,
};
use sha1::{Digest, Sha1};
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct Update {
    pub old_path: PathBuf,
    pub old_name: String,
    pub new: Planned,
    pub new_version: String,
}

pub fn sha1_of(p: &Path) -> Result<String, CoreError> {
    let mut f = fs::File::open(p)?;
    let mut h = Sha1::new();
    let mut buf = [0u8; 64 * 1024];
    loop {
        let n = f.read(&mut buf)?;
        if n == 0 {
            break;
        }
        h.update(&buf[..n]);
    }
    Ok(hex::encode(h.finalize()))
}

/// Dry run: the enabled mods that have a newer version for this instance's loader and game version.
pub async fn plan(inst: &Instance, mr: &Modrinth) -> Result<Vec<Update>, CoreError> {
    let loader = inst.config.loader.kind.modrinth_slug();
    let local: Vec<_> = mods::list(&inst.mods_dir())
        .into_iter()
        .filter(|m| m.enabled)
        .collect();
    let mut by_hash = Vec::new();
    for m in &local {
        by_hash.push((sha1_of(&m.path)?, m));
    }
    let hashes: Vec<String> = by_hash.iter().map(|(h, _)| h.clone()).collect();
    if hashes.is_empty() {
        return Ok(Vec::new());
    }
    let found = mr
        .updates(&hashes, &loader, &inst.config.mc_version)
        .await?;
    let mut out = Vec::new();
    for (old_hash, v) in found {
        let Some((_, m)) = by_hash.iter().find(|(h, _)| *h == old_hash) else {
            continue;
        };
        let Some(f) = v.primary_file() else { continue };
        out.push(Update {
            old_path: m.path.clone(),
            old_name: m.file_name.clone(),
            new_version: v.version_number.clone(),
            new: Planned {
                project_id: v.project_id.clone(),
                version_id: v.id.clone(),
                filename: f.filename.clone(),
                url: f.url.clone(),
                sha1: f.hashes.sha1.clone(),
                sha512: f.hashes.sha512.clone(),
                is_dependency: false,
                size: f.size,
            },
        });
    }
    out.sort_by(|a, b| a.old_name.cmp(&b.old_name));
    Ok(out)
}

fn snapshots_dir(inst: &Instance) -> PathBuf {
    inst.meta_dir().join("snapshots")
}

/// Zip the whole mods folder to `.koko/snapshots/mods-<time>.zip`.
pub fn snapshot(inst: &Instance) -> Result<PathBuf, CoreError> {
    let dir = snapshots_dir(inst);
    fs::create_dir_all(&dir)?;
    let mut out = dir.join(format!("mods-{}.zip", now()));
    let mut n = 1;
    while out.exists() {
        out = dir.join(format!("mods-{}-{n}.zip", now()));
        n += 1;
    }
    let mods_dir = inst.mods_dir();
    fs::create_dir_all(&mods_dir)?;
    // Written whole or not at all: a snapshot that stopped halfway is offered as the way back
    // from a mod update, and would not open when it is needed.
    crate::staging::write_whole(&out, |stage| {
        let mut zip = zip::ZipWriter::new(fs::File::create(stage)?);
        crate::worlds::add_dir(&mut zip, &mods_dir, &mods_dir, "mods")?;
        zip.finish()
            .map_err(|e| CoreError::Invalid(e.to_string()))?;
        Ok(())
    })?;
    Ok(out)
}

/// Snapshot, download the new files, then remove the old ones. Returns the snapshot path.
pub async fn apply(
    inst: &Instance,
    dl: &crate::download::Downloader,
    updates: &[Update],
) -> Result<PathBuf, CoreError> {
    let snap = snapshot(inst)?;
    let jobs = updates
        .iter()
        .map(|u| u.new.job(&inst.mods_dir()))
        .collect();
    dl.run(jobs, None)
        .await
        .map_err(|e| CoreError::Invalid(e.to_string()))?;
    for u in updates {
        // A new file with the same name has already replaced the old one.
        if u.old_name != u.new.filename {
            let _ = fs::remove_file(&u.old_path);
        }
    }
    Ok(snap)
}

/// Newest snapshot, if any.
pub fn latest_snapshot(inst: &Instance) -> Option<PathBuf> {
    let mut all: Vec<(std::time::SystemTime, PathBuf)> = fs::read_dir(snapshots_dir(inst))
        .ok()?
        .flatten()
        .filter(|e| e.path().extension().is_some_and(|x| x == "zip"))
        .filter_map(|e| Some((e.metadata().ok()?.modified().ok()?, e.path())))
        .collect();
    all.sort();
    all.pop().map(|(_, p)| p)
}

/// Put the mods folder back exactly as the snapshot had it.
pub fn restore(inst: &Instance, snap: &Path) -> Result<usize, CoreError> {
    let mut z = zip::ZipArchive::new(fs::File::open(snap)?)
        .map_err(|e| CoreError::Invalid(e.to_string()))?;
    let mods_dir = inst.mods_dir();
    // Read everything first so a bad snapshot cannot leave the folder half cleared.
    let mut files: Vec<(PathBuf, Vec<u8>)> = Vec::new();
    for i in 0..z.len() {
        let mut e = z
            .by_index(i)
            .map_err(|e| CoreError::Invalid(e.to_string()))?;
        if e.is_dir() {
            continue;
        }
        let name = e.name().map(|c| c.into_owned()).unwrap_or_default();
        let Some(rel) = name
            .strip_prefix("mods/")
            .and_then(crate::mrpack::safe_relative)
        else {
            continue;
        };
        let mut buf = Vec::new();
        e.read_to_end(&mut buf)?;
        files.push((rel, buf));
    }
    if mods_dir.exists() {
        fs::remove_dir_all(&mods_dir)?;
    }
    fs::create_dir_all(&mods_dir)?;
    for (rel, data) in &files {
        let out = mods_dir.join(rel);
        if let Some(p) = out.parent() {
            fs::create_dir_all(p)?;
        }
        fs::write(out, data)?;
    }
    Ok(files.len())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::instance::{InstanceConfig, Loader, LoaderKind};

    #[test]
    fn snapshot_then_restore_brings_back_removed_and_changed_files() {
        let t = tempfile::tempdir().unwrap();
        let cfg = InstanceConfig::new(
            "m",
            "1.21.4",
            Loader {
                kind: LoaderKind::Fabric,
                version: "0.16.0".into(),
            },
        );
        let i = Instance::create(t.path(), cfg).unwrap();
        fs::create_dir_all(i.mods_dir()).unwrap();
        fs::write(i.mods_dir().join("a.jar"), b"old a").unwrap();
        fs::write(i.mods_dir().join("b.jar.disabled"), b"b").unwrap();
        let snap = snapshot(&i).unwrap();
        fs::remove_file(i.mods_dir().join("a.jar")).unwrap();
        fs::write(i.mods_dir().join("c.jar"), b"new").unwrap();
        assert_eq!(restore(&i, &snap).unwrap(), 2);
        assert_eq!(fs::read(i.mods_dir().join("a.jar")).unwrap(), b"old a");
        assert!(i.mods_dir().join("b.jar.disabled").exists());
        assert!(!i.mods_dir().join("c.jar").exists());
        assert_eq!(latest_snapshot(&i), Some(snap));
    }
}
