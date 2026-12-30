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
    // Written whole or not at all: a half-written file here would read back as no loadouts at all.
    crate::staging::write_whole(&store_file(inst), |stage| {
        fs::write(stage, &s)?;
        Ok(())
    })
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

/// What switching to a loadout did.
#[derive(Debug)]
pub struct Applied {
    /// How many mods were switched.
    pub changed: usize,
    /// Mods that could not be switched, with the reason. The folder is left part loadout and part
    /// not, so the caller has to name these rather than report a plain failure.
    pub failed: Vec<(String, String)>,
}

/// Switch the mods folder to the named loadout. Mods added after the loadout was saved are left as
/// they are. Every mod is attempted: one file that cannot be renamed does not stop the rest, and the
/// ones that stayed as they were are reported instead of being hidden behind one error.
pub fn apply(inst: &Instance, name: &str) -> Result<Applied, CoreError> {
    let store = read_store(inst);
    let lo = store
        .get(name)
        .ok_or_else(|| CoreError::Invalid(format!("no loadout named {name}")))?;
    let mut changed = 0;
    let mut failed: Vec<(String, String)> = Vec::new();
    for m in mods::list(&inst.mods_dir()) {
        let base = m
            .file_name
            .strip_suffix(".disabled")
            .unwrap_or(&m.file_name);
        if let Some(&want) = lo.mods.get(base) {
            if want != m.enabled {
                match mods::set_enabled(&m, want) {
                    Ok(_) => changed += 1,
                    Err(e) => failed.push((base.to_string(), e.to_string())),
                }
            }
        }
    }
    Ok(Applied { changed, failed })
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
    fn a_mod_that_cannot_be_switched_is_named_and_the_others_still_switch() {
        let (_tmp, inst) = demo_instance();
        let mods_dir = inst.mods_dir();
        // a sorts before z, so a is switched before z is attempted: the folder is already part
        // loadout when z refuses, which is the state the old code hid behind one error line.
        fs::write(mods_dir.join("a.jar"), b"a").unwrap();
        fs::write(mods_dir.join("z.jar"), b"z").unwrap();
        save(&inst, "off").unwrap();
        let mut store = read_store(&inst);
        let lo = store.get_mut("off").unwrap();
        lo.mods.insert("a.jar".into(), false);
        lo.mods.insert("z.jar".into(), false);
        write_store(&inst, &store).unwrap();
        // A folder where z's .disabled name would go makes that rename fail.
        fs::create_dir_all(mods_dir.join("z.jar.disabled")).unwrap();
        fs::write(mods_dir.join("z.jar.disabled").join("hold"), b"x").unwrap();

        let done = apply(&inst, "off").unwrap();
        assert_eq!(done.changed, 1, "{:?}", done.failed);
        assert_eq!(done.failed.len(), 1);
        assert_eq!(done.failed[0].0, "z.jar");
        assert!(mods_dir.join("a.jar.disabled").is_file(), "a switched");
        assert!(mods_dir.join("z.jar").is_file(), "z stayed as it was");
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

        assert_eq!(apply(&inst, "all-on").unwrap().changed, 1);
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
