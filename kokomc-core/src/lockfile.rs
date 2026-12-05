//! Instance lockfiles: pin exactly what an instance runs, detect drift later.

use crate::{instance::Instance, mods, CoreError};
use serde::{Deserialize, Serialize};
use sha1::{Digest, Sha1};
use std::fs;
use std::io::Read;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LockedMod {
    pub file: String,
    pub enabled: bool,
    pub sha1: String,
    pub size: u64,
    /// Mod id from the jar metadata, when readable.
    pub id: String,
    pub version: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Lockfile {
    pub mc_version: String,
    pub loader: String,
    pub loader_version: String,
    pub mods: Vec<LockedMod>,
}

pub fn path(inst: &Instance) -> PathBuf {
    inst.dir.join("kokomc.lock.json")
}

fn sha1_of(p: &std::path::Path) -> Result<String, CoreError> {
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

/// Snapshot the instance as it stands. Mods keep their `.disabled` base name.
pub fn pin(inst: &Instance) -> Result<Lockfile, CoreError> {
    let mods = mods::list(&inst.mods_dir())
        .iter()
        .map(|m| {
            Ok(LockedMod {
                file: m
                    .file_name
                    .strip_suffix(".disabled")
                    .unwrap_or(&m.file_name)
                    .to_string(),
                enabled: m.enabled,
                sha1: sha1_of(&m.path)?,
                size: fs::metadata(&m.path)?.len(),
                id: m.meta.id.clone(),
                version: m.meta.version.clone(),
            })
        })
        .collect::<Result<Vec<_>, CoreError>>()?;
    Ok(Lockfile {
        mc_version: inst.config.mc_version.clone(),
        loader: inst.config.loader.kind.label().to_string(),
        loader_version: inst.config.loader.version.clone(),
        mods,
    })
}

pub fn write(inst: &Instance, lock: &Lockfile) -> Result<(), CoreError> {
    let s = serde_json::to_string_pretty(lock).map_err(|e| CoreError::Invalid(e.to_string()))?;
    fs::write(path(inst), s)?;
    Ok(())
}

pub fn read(inst: &Instance) -> Result<Option<Lockfile>, CoreError> {
    match fs::read_to_string(path(inst)) {
        Ok(s) => serde_json::from_str(&s)
            .map(Some)
            .map_err(|e| CoreError::Invalid(format!("kokomc.lock.json: {e}"))),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e.into()),
    }
}

/// One line per difference between the lock and the current instance.
pub fn drift(inst: &Instance, lock: &Lockfile) -> Result<Vec<String>, CoreError> {
    let mut out = Vec::new();
    if inst.config.mc_version != lock.mc_version {
        out.push(format!(
            "minecraft changed: lock {} -> now {}",
            lock.mc_version, inst.config.mc_version
        ));
    }
    let now_loader = format!(
        "{} {}",
        inst.config.loader.kind.label(),
        inst.config.loader.version
    );
    let lock_loader = format!("{} {}", lock.loader, lock.loader_version);
    if now_loader != lock_loader {
        out.push(format!(
            "loader changed: lock {lock_loader} -> now {now_loader}"
        ));
    }
    let current = pin(inst)?;
    for lm in &lock.mods {
        match current.mods.iter().find(|m| m.file == lm.file) {
            None => out.push(format!("mod removed: {}", lm.file)),
            Some(cm) if cm.sha1 != lm.sha1 => out.push(format!(
                "mod changed: {} ({} -> {})",
                lm.file, lm.version, cm.version
            )),
            Some(cm) if cm.enabled != lm.enabled => out.push(format!(
                "mod {}: lock has it {}, now {}",
                lm.file,
                if lm.enabled { "on" } else { "off" },
                if cm.enabled { "on" } else { "off" }
            )),
            _ => {}
        }
    }
    for cm in &current.mods {
        if !lock.mods.iter().any(|m| m.file == cm.file) {
            out.push(format!("mod added: {}", cm.file));
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::instance::{InstanceConfig, Loader, LoaderKind};

    fn demo() -> (tempfile::TempDir, Instance) {
        let tmp = tempfile::tempdir().unwrap();
        let cfg = InstanceConfig::new(
            "inst",
            "1.20.1",
            Loader {
                kind: LoaderKind::Fabric,
                version: "0.15.0".into(),
            },
        );
        let inst = Instance::create(tmp.path(), cfg).unwrap();
        fs::create_dir_all(inst.mods_dir()).unwrap();
        (tmp, inst)
    }

    #[test]
    fn pin_and_drift() {
        let (_t, inst) = demo();
        fs::write(inst.mods_dir().join("a.jar"), b"one").unwrap();
        let lock = pin(&inst).unwrap();
        assert_eq!(lock.mods.len(), 1);
        write(&inst, &lock).unwrap();
        let back = read(&inst).unwrap().unwrap();
        assert!(drift(&inst, &back).unwrap().is_empty());

        fs::write(inst.mods_dir().join("a.jar"), b"changed bytes").unwrap();
        fs::write(inst.mods_dir().join("b.jar"), b"new").unwrap();
        let d = drift(&inst, &back).unwrap();
        assert!(d.iter().any(|l| l.contains("mod changed: a.jar")));
        assert!(d.iter().any(|l| l.contains("mod added: b.jar")));
    }
}
