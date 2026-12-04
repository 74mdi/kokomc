//! Find reclaimable disk space: version folders no instance uses and old
//! mod-update snapshots. Listing is always safe; deleting is explicit.

use crate::{instance::Instance, layout::Layout, CoreError};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Candidate {
    pub path: PathBuf,
    pub bytes: u64,
    pub why: String,
}

fn dir_size(p: &PathBuf) -> u64 {
    let Ok(rd) = fs::read_dir(p) else { return 0 };
    rd.flatten()
        .map(|e| match e.metadata() {
            Ok(m) if m.is_dir() => dir_size(&e.path()),
            Ok(m) => m.len(),
            Err(_) => 0,
        })
        .sum()
}

/// Everything that can go, with a reason. Never lists anything an instance
/// still references.
pub fn candidates(layout: &Layout) -> Vec<Candidate> {
    let mut out = Vec::new();
    let instances: Vec<Instance> = Instance::list(&layout.instances())
        .into_iter()
        .flatten()
        .collect();
    let used_versions: std::collections::BTreeSet<String> = instances
        .iter()
        .map(|i| i.config.mc_version.clone())
        .collect();

    // Version folders no instance points at. Loader profile folders (their
    // name is not a plain MC version) are left alone.
    if let Ok(rd) = fs::read_dir(layout.versions()) {
        for e in rd.flatten() {
            let name = e.file_name().to_string_lossy().into_owned();
            let looks_like_mc = name.chars().next().is_some_and(|c| c.is_ascii_digit());
            if e.path().is_dir() && looks_like_mc && !used_versions.contains(&name) {
                out.push(Candidate {
                    bytes: dir_size(&e.path()),
                    path: e.path(),
                    why: format!("no instance uses Minecraft {name}"),
                });
            }
        }
    }

    // Mod-update snapshots older than the newest one per instance.
    for inst in &instances {
        let dir = inst.meta_dir().join("snapshots");
        let mut zips: Vec<PathBuf> = fs::read_dir(&dir)
            .into_iter()
            .flatten()
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.extension().is_some_and(|x| x == "zip"))
            .collect();
        zips.sort();
        for old in zips.iter().take(zips.len().saturating_sub(1)) {
            let bytes = old.metadata().map(|m| m.len()).unwrap_or(0);
            let name = old.file_name().map(|n| n.to_string_lossy().into_owned());
            out.push(Candidate {
                bytes,
                path: old.clone(),
                why: format!(
                    "older mods snapshot of {} ({} stays)",
                    inst.config.name,
                    name.unwrap_or_default()
                ),
            });
        }
    }
    out.sort_by_key(|c| std::cmp::Reverse(c.bytes));
    out
}

/// Delete the candidates, returning the bytes freed.
pub fn apply(list: &[Candidate]) -> Result<u64, CoreError> {
    let mut freed = 0;
    for c in list {
        if c.path.is_dir() {
            fs::remove_dir_all(&c.path)?;
        } else if c.path.is_file() {
            fs::remove_file(&c.path)?;
        }
        freed += c.bytes;
    }
    Ok(freed)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::instance::{InstanceConfig, Loader, LoaderKind};

    fn make_instance(root: &std::path::Path, name: &str, mc: &str) -> Instance {
        let cfg = InstanceConfig::new(
            name,
            mc,
            Loader {
                kind: LoaderKind::Fabric,
                version: "0.16.9".into(),
            },
        );
        Instance::create(root, cfg).unwrap()
    }

    #[test]
    fn finds_orphan_versions_and_old_snapshots() {
        let t = tempfile::tempdir().unwrap();
        let layout = Layout::new(t.path().to_path_buf());
        let inst = make_instance(&layout.instances(), "Pack", "1.21.4");
        // Used version, orphan version, loader profile (kept), two snapshots.
        for (dir, file) in [("1.21.4", "1.21.4.jar"), ("1.20.1", "1.20.1.jar")] {
            let d = layout.versions().join(dir);
            fs::create_dir_all(&d).unwrap();
            fs::write(d.join(file), vec![0u8; 100]).unwrap();
        }
        let prof = layout.versions().join("fabric-loader-0.16.9-1.21.4");
        fs::create_dir_all(&prof).unwrap();
        let snaps = inst.meta_dir().join("snapshots");
        fs::create_dir_all(&snaps).unwrap();
        fs::write(snaps.join("mods-20260101-000000.zip"), vec![0u8; 50]).unwrap();
        fs::write(snaps.join("mods-20260102-000000.zip"), vec![0u8; 60]).unwrap();

        let list = candidates(&layout);
        assert!(list.iter().any(|c| c.path.ends_with("1.20.1")));
        assert!(!list.iter().any(|c| c.path.ends_with("1.21.4")));
        assert!(!list
            .iter()
            .any(|c| c.path.ends_with("fabric-loader-0.16.9-1.21.4")));
        assert!(list
            .iter()
            .any(|c| c.path.ends_with("mods-20260101-000000.zip")));
        assert!(!list
            .iter()
            .any(|c| c.path.ends_with("mods-20260102-000000.zip")));

        let freed = apply(&list).unwrap();
        assert!(freed >= 150);
        assert!(!layout.versions().join("1.20.1").exists());
        assert!(snaps.join("mods-20260102-000000.zip").exists());
    }
}
