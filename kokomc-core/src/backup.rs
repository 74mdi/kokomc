//! Backups of a whole instance and of the launcher settings, plus the total play time.
//! Files go to `<root>/backups/`. World backups stay in worlds.rs.

use crate::{instance::Instance, layout::Layout, CoreError};
use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

fn zip_err(e: zip::result::ZipError) -> CoreError {
    CoreError::Invalid(e.to_string())
}

/// Play time summed over every readable instance, and how many instances that is.
pub fn total_play_time(instances_root: &Path) -> (u64, usize) {
    let mut secs = 0;
    let mut n = 0;
    for inst in Instance::list(instances_root).into_iter().flatten() {
        secs += inst.config.play_time_secs;
        n += 1;
    }
    (secs, n)
}

fn walk(
    zip: &mut zip::ZipWriter<fs::File>,
    base: &Path,
    dir: &Path,
    skip: &Path,
) -> Result<(), CoreError> {
    let opts = zip::write::SimpleFileOptions::default();
    let mut entries: Vec<_> = fs::read_dir(dir)?.flatten().collect();
    entries.sort_by_key(|e| e.file_name());
    for e in entries {
        let p = e.path();
        if p == skip {
            continue;
        }
        let rel = p.strip_prefix(base).unwrap_or(&p);
        let name = rel
            .components()
            .map(|c| c.as_os_str().to_string_lossy())
            .collect::<Vec<_>>()
            .join("/");
        let meta = e.metadata()?;
        if meta.is_dir() {
            zip.add_directory(format!("{name}/"), opts)
                .map_err(zip_err)?;
            walk(zip, base, &p, skip)?;
        } else if meta.is_file() {
            zip.start_file(name, opts).map_err(zip_err)?;
            let mut f = fs::File::open(&p)?;
            let mut buf = [0u8; 64 * 1024];
            loop {
                let n = f.read(&mut buf)?;
                if n == 0 {
                    break;
                }
                zip.write_all(&buf[..n])?;
            }
        }
    }
    Ok(())
}

/// Zip the whole instance (settings, mods, configs, saves, everything) into
/// `<root>/backups/instance-<id>-<time>.zip`. Its world backups are left out, since
/// they are zips already and would grow every new backup.
pub fn backup_instance(layout: &Layout, inst: &Instance) -> Result<PathBuf, CoreError> {
    let out_dir = layout.root().join("backups");
    fs::create_dir_all(&out_dir)?;
    let out = out_dir.join(format!(
        "instance-{}-{}.zip",
        inst.id,
        crate::instance::now()
    ));
    let mut zip = zip::ZipWriter::new(fs::File::create(&out)?);
    let skip = inst.meta_dir().join("backups");
    walk(&mut zip, &inst.dir, &inst.dir, &skip)?;
    zip.finish().map_err(zip_err)?;
    Ok(out)
}

/// Zip the launcher settings into `<root>/backups/settings-<time>.zip`.
/// The accounts file is not included: it holds sign-in tokens.
pub fn backup_settings(layout: &Layout) -> Result<PathBuf, CoreError> {
    let src = layout.settings_file();
    if !src.is_file() {
        return Err(CoreError::NotFound("settings (nothing saved yet)".into()));
    }
    let out_dir = layout.root().join("backups");
    fs::create_dir_all(&out_dir)?;
    let out = out_dir.join(format!("settings-{}.zip", crate::instance::now()));
    let mut zip = zip::ZipWriter::new(fs::File::create(&out)?);
    zip.start_file("settings.toml", zip::write::SimpleFileOptions::default())
        .map_err(zip_err)?;
    zip.write_all(&fs::read(&src)?)?;
    zip.finish().map_err(zip_err)?;
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::instance::{InstanceConfig, Loader, LoaderKind};

    fn cfg(name: &str) -> InstanceConfig {
        InstanceConfig::new(
            name,
            "1.21.4",
            Loader {
                kind: LoaderKind::Fabric,
                version: "0.16.9".into(),
            },
        )
    }

    fn names(zip_path: &Path) -> Vec<String> {
        let mut z = zip::ZipArchive::new(fs::File::open(zip_path).unwrap()).unwrap();
        (0..z.len())
            .map(|i| z.by_index(i).unwrap().name().unwrap().into_owned())
            .collect()
    }

    #[test]
    fn total_play_time_sums_all_instances() {
        let d = tempfile::tempdir().unwrap();
        let mut a = Instance::create(d.path(), cfg("A")).unwrap();
        let mut b = Instance::create(d.path(), cfg("B")).unwrap();
        a.record_played(0, 100).unwrap();
        b.record_played(0, 50).unwrap();
        assert_eq!(total_play_time(d.path()), (150, 2));
        assert_eq!(total_play_time(&d.path().join("none")), (0, 0));
    }

    #[test]
    fn instance_backup_holds_mods_and_config_but_not_world_backups() {
        let d = tempfile::tempdir().unwrap();
        let layout = Layout::new(d.path());
        let inst = Instance::create(&layout.instances(), cfg("Pack")).unwrap();
        fs::create_dir_all(inst.mods_dir()).unwrap();
        fs::write(inst.mods_dir().join("m.jar"), b"mod").unwrap();
        fs::create_dir_all(inst.meta_dir().join("backups")).unwrap();
        fs::write(inst.meta_dir().join("backups").join("w-1.zip"), b"old").unwrap();
        let out = backup_instance(&layout, &inst).unwrap();
        assert!(out.starts_with(d.path().join("backups")));
        let n = names(&out);
        assert!(n.contains(&"minecraft/mods/m.jar".to_string()), "{n:?}");
        assert!(n.contains(&"instance.cfg".to_string()), "{n:?}");
        assert!(!n.iter().any(|x| x.contains("w-1.zip")), "{n:?}");
        let mut z = zip::ZipArchive::new(fs::File::open(&out).unwrap()).unwrap();
        let mut s = String::new();
        z.by_name("minecraft/mods/m.jar")
            .unwrap()
            .read_to_string(&mut s)
            .unwrap();
        assert_eq!(s, "mod");
    }

    #[test]
    fn settings_backup_leaves_out_accounts() {
        let d = tempfile::tempdir().unwrap();
        let layout = Layout::new(d.path());
        assert!(backup_settings(&layout).is_err());
        fs::write(layout.settings_file(), "a = 1\n").unwrap();
        fs::write(layout.accounts_file(), "{\"token\":\"secret\"}").unwrap();
        let out = backup_settings(&layout).unwrap();
        assert_eq!(names(&out), vec!["settings.toml".to_string()]);
    }
}
