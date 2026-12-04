//! First-run setup: find other launchers' instances so they can be imported.

use std::path::{Path, PathBuf};

#[derive(Debug, Clone, serde::Serialize)]
pub struct Found {
    pub launcher: String,
    pub dir: PathBuf,
    /// Instance folders (each has an `instance.cfg`).
    pub instances: Vec<PathBuf>,
}

/// Where Prism and MultiMC keep their instances, under a given home and data folder.
pub fn candidate_dirs(home: &Path, appdata: Option<&Path>) -> Vec<(&'static str, PathBuf)> {
    let mut v = vec![
        (
            "Prism Launcher",
            home.join(".local/share/PrismLauncher/instances"),
        ),
        (
            "Prism Launcher (Flatpak)",
            home.join(".var/app/org.prismlauncher.PrismLauncher/data/PrismLauncher/instances"),
        ),
        ("MultiMC", home.join(".local/share/multimc/instances")),
        (
            "Prism Launcher",
            home.join("Library/Application Support/PrismLauncher/instances"),
        ),
    ];
    if let Some(a) = appdata {
        v.push(("Prism Launcher", a.join("PrismLauncher/instances")));
        v.push(("MultiMC", a.join("MultiMC/instances")));
    }
    v
}

fn scan(name: &str, dir: &Path) -> Option<Found> {
    let mut instances: Vec<PathBuf> = std::fs::read_dir(dir)
        .ok()?
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.join("instance.cfg").is_file())
        .collect();
    instances.sort();
    if instances.is_empty() {
        return None;
    }
    Some(Found {
        launcher: name.to_string(),
        dir: dir.to_path_buf(),
        instances,
    })
}

/// Other launchers that have instances on this computer.
pub fn detect_in(home: &Path, appdata: Option<&Path>) -> Vec<Found> {
    candidate_dirs(home, appdata)
        .into_iter()
        .filter_map(|(n, d)| scan(n, &d))
        .collect()
}

pub fn detect() -> Vec<Found> {
    let home = std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(PathBuf::from);
    let appdata = std::env::var_os("APPDATA").map(PathBuf::from);
    match home {
        Some(h) => detect_in(&h, appdata.as_deref()),
        None => Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_instances_with_a_cfg_only() {
        let t = tempfile::tempdir().unwrap();
        let d = t.path().join(".local/share/PrismLauncher/instances");
        std::fs::create_dir_all(d.join("a")).unwrap();
        std::fs::write(d.join("a/instance.cfg"), "").unwrap();
        std::fs::create_dir_all(d.join("not-an-instance")).unwrap();
        let f = detect_in(t.path(), None);
        assert_eq!(f.len(), 1);
        assert_eq!(f[0].instances.len(), 1);
        assert!(detect_in(&t.path().join("none"), None).is_empty());
    }
}
