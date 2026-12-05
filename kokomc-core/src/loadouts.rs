//! Named mod loadouts: save which mods are enabled, switch whole sets later.

use crate::{instance::Instance, mods, CoreError};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

/// One loadout: mod file base name (no `.disabled`) -> enabled.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Loadout {
    pub mods: BTreeMap<String, bool>,
}

fn store_file(inst: &Instance) -> PathBuf {
    inst.dir.join("loadouts.json")
}

fn read_store(inst: &Instance) -> BTreeMap<String, Loadout> {
    fs::read_to_string(store_file(inst))
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

fn write_store(inst: &Instance, store: &BTreeMap<String, Loadout>) -> Result<(), CoreError> {
    let s = serde_json::to_string_pretty(store).map_err(|e| CoreError::Invalid(e.to_string()))?;
    fs::write(store_file(inst), s)?;
    Ok(())
}

pub fn list(inst: &Instance) -> Vec<String> {
    read_store(inst).into_keys().collect()
}

/// Remember the current enabled/disabled state of every mod under `name`.
pub fn save(inst: &Instance, name: &str) -> Result<usize, CoreError> {
    if name.trim().is_empty() {
        return Err(CoreError::Invalid("loadout name is empty".into()));
    }
    let mut store = read_store(inst);
    let mut lo = Loadout::default();
    for m in mods::list(&inst.mods_dir()) {
        let base = m
            .file_name
            .strip_suffix(".disabled")
            .unwrap_or(&m.file_name);
        lo.mods.insert(base.to_string(), m.enabled);
    }
    let n = lo.mods.len();
    store.insert(name.to_string(), lo);
    write_store(inst, &store)?;
    Ok(n)
}

/// Switch the mods folder to the named loadout. Mods added after the
/// loadout was saved are left as they are. Returns how many mods changed.
pub fn apply(inst: &Instance, name: &str) -> Result<usize, CoreError> {
    let store = read_store(inst);
    let lo = store
        .get(name)
        .ok_or_else(|| CoreError::Invalid(format!("no loadout named {name}")))?;
    let mut changed = 0;
    for m in mods::list(&inst.mods_dir()) {
        let base = m
            .file_name
            .strip_suffix(".disabled")
            .unwrap_or(&m.file_name);
        if let Some(&want) = lo.mods.get(base) {
            if want != m.enabled {
                mods::set_enabled(&m, want)?;
                changed += 1;
            }
        }
    }
    Ok(changed)
}

pub fn delete(inst: &Instance, name: &str) -> Result<bool, CoreError> {
    let mut store = read_store(inst);
    let had = store.remove(name).is_some();
    if had {
        write_store(inst, &store)?;
    }
    Ok(had)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::instance::{InstanceConfig, LoaderKind};

    fn demo_instance() -> (tempfile::TempDir, Instance) {
        let tmp = tempfile::tempdir().unwrap();
        let cfg = InstanceConfig::new(
            "inst",
            "1.20.1",
            crate::instance::Loader {
                kind: LoaderKind::Fabric,
                version: "0.15.0".into(),
            },
        );
        let inst = Instance::create(tmp.path(), cfg).unwrap();
        fs::create_dir_all(inst.mods_dir()).unwrap();
        (tmp, inst)
    }

    #[test]
    fn save_apply_roundtrip() {
        let (_tmp, inst) = demo_instance();
        let mods_dir = inst.mods_dir();
        fs::write(mods_dir.join("a.jar"), b"x").unwrap();
        fs::write(mods_dir.join("b.jar"), b"x").unwrap();
        assert_eq!(save(&inst, "all-on").unwrap(), 2);

        let m = mods::list(&mods_dir)
            .into_iter()
            .find(|m| m.file_name == "b.jar")
            .unwrap();
        mods::set_enabled(&m, false).unwrap();

        assert_eq!(apply(&inst, "all-on").unwrap(), 1);
        let all: Vec<_> = mods::list(&mods_dir)
            .iter()
            .map(|m| (m.file_name.clone(), m.enabled))
            .collect();
        assert_eq!(
            all,
            vec![("a.jar".to_string(), true), ("b.jar".to_string(), true)]
        );

        assert!(delete(&inst, "all-on").unwrap());
        assert!(list(&inst).is_empty());
        assert!(!delete(&inst, "all-on").unwrap());
    }
}
