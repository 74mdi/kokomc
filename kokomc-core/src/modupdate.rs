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
///
/// Each entry is streamed into a staging folder beside mods, and only once every entry is written
/// does the swap happen: mods is renamed aside, staging takes its place, and the old folder is
/// removed. A snapshot that fails partway - a cut zip, an entry that cannot be created - leaves the
/// staging folder removed and mods exactly as it was. The old version wrote straight into mods after
/// deleting it, so a failure there lost the files this is meant to bring back.
pub fn restore(inst: &Instance, snap: &Path) -> Result<usize, CoreError> {
    let mut z = zip::ZipArchive::new(fs::File::open(snap)?)
        .map_err(|e| CoreError::Invalid(e.to_string()))?;
    let mods_dir = inst.mods_dir();
    let parent = mods_dir.parent().ok_or_else(|| {
        CoreError::Invalid(format!("{} has no folder above it", mods_dir.display()))
    })?;
    fs::create_dir_all(parent)?;
    let stage = crate::staging::stage_path(&mods_dir, "restore");
    let _ = fs::remove_dir_all(&stage);
    fs::create_dir_all(&stage)?;

    let written = (|| -> Result<usize, CoreError> {
        let mut n = 0usize;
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
            let out = stage.join(rel);
            if let Some(p) = out.parent() {
                fs::create_dir_all(p)?;
            }
            let mut f = fs::File::create(&out)?;
            std::io::copy(&mut e, &mut f)?;
            n += 1;
        }
        Ok(n)
    })();

    let written = match written {
        Ok(n) => n,
        Err(e) => {
            let _ = fs::remove_dir_all(&stage);
            return Err(e);
        }
    };

    // Swap, never overwrite: the old folder is moved aside first, so a rename that fails can put it
    // back and the person still has what they had before they asked for the restore.
    let holding = crate::staging::stage_path(&mods_dir, "previous");
    let _ = fs::remove_dir_all(&holding);
    let had_mods = mods_dir.exists();
    if had_mods {
        fs::rename(&mods_dir, &holding)?;
    }
    if let Err(e) = fs::rename(&stage, &mods_dir) {
        let _ = fs::remove_dir_all(&stage);
        if had_mods {
            let _ = fs::rename(&holding, &mods_dir);
        }
        return Err(e.into());
    }
    let _ = fs::remove_dir_all(&holding);
    Ok(written)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::instance::{InstanceConfig, Loader, LoaderKind};

    fn made(name: &str) -> Instance {
        let t = tempfile::tempdir().unwrap();
        let cfg = InstanceConfig::new(
            name,
            "1.21.4",
            Loader {
                kind: LoaderKind::Fabric,
                version: "0.16.0".into(),
            },
        );
        Instance::create(t.path(), cfg).unwrap()
    }

    fn zip_with(path: &Path, entries: &[(&str, &[u8])]) {
        use std::io::Write;
        let mut z = zip::ZipWriter::new(fs::File::create(path).unwrap());
        let opts = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Deflated);
        for (name, data) in entries {
            z.start_file(*name, opts).unwrap();
            z.write_all(data).unwrap();
        }
        z.finish().unwrap();
    }

    fn mods_after_failed_restore(inst: &Instance, snap: &Path) -> String {
        let err = restore(inst, snap).expect_err("this snapshot cannot be written back");
        let a =
            fs::read_to_string(inst.mods_dir().join("a.jar")).expect("the original is still there");
        let leftovers: Vec<String> = fs::read_dir(inst.dir.clone())
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().to_string())
            .filter(|n| n.starts_with('.'))
            .collect();
        assert!(leftovers.is_empty(), "staging left behind: {leftovers:?}");
        format!("{err}|{a}")
    }

    #[test]
    fn a_snapshot_that_cannot_be_written_back_leaves_the_mods_folder_alone() {
        let inst = made("held");
        fs::create_dir_all(inst.mods_dir()).unwrap();
        fs::write(inst.mods_dir().join("a.jar"), b"original a").unwrap();
        fs::write(inst.mods_dir().join("keep.jar"), b"keep me").unwrap();
        // "a.jar" as a file and "a.jar/b.jar" under it: the second entry cannot be created once the
        // first is there, so the write-back stops after the folder would have been cleared.
        let snap = inst.dir.join("collide.zip");
        zip_with(
            &snap,
            &[("mods/a.jar", b"new a"), ("mods/a.jar/b.jar", b"b")],
        );
        let out = mods_after_failed_restore(&inst, &snap);
        assert!(out.ends_with("|original a"), "{out}");
        assert_eq!(
            fs::read_to_string(inst.mods_dir().join("keep.jar")).unwrap(),
            "keep me"
        );
    }

    #[test]
    fn a_cut_snapshot_leaves_the_mods_folder_alone() {
        let inst = made("cut");
        fs::create_dir_all(inst.mods_dir()).unwrap();
        fs::write(inst.mods_dir().join("a.jar"), b"original a").unwrap();
        let snap = inst.dir.join("cut.zip");
        zip_with(&snap, &[("mods/a.jar", b"new a"), ("mods/b.jar", b"new b")]);
        // Corrupt the last entry's stream: the zip still opens, and the failure lands while it is
        // being read, which is the moment the old code had already cleared the folder.
        let start = {
            let mut z = zip::ZipArchive::new(fs::File::open(&snap).unwrap()).unwrap();
            let f = z.by_index(1).unwrap();
            let at = f.data_start().unwrap();
            drop(f);
            at
        };
        let mut bytes = fs::read(&snap).unwrap();
        let at = start as usize + 2;
        bytes[at] ^= 0xff;
        fs::write(&snap, &bytes).unwrap();
        let out = mods_after_failed_restore(&inst, &snap);
        assert!(out.ends_with("|original a"), "{out}");
    }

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
