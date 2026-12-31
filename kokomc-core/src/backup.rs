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
    // Written whole or not at all: a zip that stopped halfway cannot be restored, and the list
    // would offer it like any other backup.
    crate::staging::write_whole(&out, |stage| {
        let mut zip = zip::ZipWriter::new(fs::File::create(stage)?);
        let skip = inst.meta_dir().join("backups");
        walk(&mut zip, &inst.dir, &inst.dir, &skip)?;
        zip.finish().map_err(zip_err)?;
        Ok(())
    })?;
    Ok(out)
}

/// Zip the launcher settings into `<root>/backups/settings-<time>.zip`.
/// The accounts file is not included: it holds sign-in tokens. The CurseForge API key is
/// left out too, so a settings zip is safe to share.
pub fn backup_settings(layout: &Layout) -> Result<PathBuf, CoreError> {
    let src = layout.settings_file();
    if !src.is_file() {
        return Err(CoreError::NotFound("settings (nothing saved yet)".into()));
    }
    let out_dir = layout.root().join("backups");
    fs::create_dir_all(&out_dir)?;
    let out = out_dir.join(format!("settings-{}.zip", crate::instance::now()));
    crate::staging::write_whole(&out, |stage| {
        let mut zip = zip::ZipWriter::new(fs::File::create(stage)?);
        zip.start_file("settings.toml", zip::write::SimpleFileOptions::default())
            .map_err(zip_err)?;
        // Re-write the settings without credentials instead of copying the raw file.
        let mut settings = crate::settings::Settings::load(&src)?;
        settings.curseforge_api_key.clear();
        let text =
            toml::to_string_pretty(&settings).map_err(|e| CoreError::Config(e.to_string()))?;
        zip.write_all(text.as_bytes())?;
        zip.finish().map_err(zip_err)?;
        Ok(())
    })?;
    Ok(out)
}

/// Unpack an instance backup zip as a NEW instance, named "<name> (restored)". The original,
/// if it still exists, is never touched. The zip is unpacked into a hidden staging folder
/// first and only moved into place once it holds a readable instance.cfg, so a bad zip
/// leaves nothing behind.
pub fn restore_instance(layout: &Layout, zip_path: &Path) -> Result<Instance, CoreError> {
    let mut a = zip::ZipArchive::new(fs::File::open(zip_path)?)
        .map_err(|e| CoreError::Invalid(format!("not a readable zip: {e}")))?;
    let root = layout.instances();
    fs::create_dir_all(&root)?;
    let stage = root.join(format!(".restore-{}", crate::instance::now()));
    let _ = fs::remove_dir_all(&stage);
    fs::create_dir_all(&stage)?;
    let res = (|| -> Result<Instance, CoreError> {
        for i in 0..a.len() {
            let mut f = a
                .by_index(i)
                .map_err(|x| CoreError::Invalid(x.to_string()))?;
            let Some(rel) = f.enclosed_name() else {
                return Err(CoreError::Invalid("backup holds an unsafe path".into()));
            };
            let out = stage.join(&rel);
            if f.is_dir() {
                fs::create_dir_all(&out)?;
            } else {
                if let Some(d) = out.parent() {
                    fs::create_dir_all(d)?;
                }
                std::io::copy(&mut f, &mut fs::File::create(&out)?)?;
            }
        }
        if !stage.join("instance.cfg").is_file() {
            return Err(CoreError::Invalid(
                "this zip is not an instance backup (no instance.cfg)".into(),
            ));
        }
        let mut inst = Instance::load(&stage)?;
        inst.config.name = format!("{} (restored)", inst.config.name.trim());
        let base = crate::instance::slug(&inst.config.name);
        let mut id = base.clone();
        let mut n = 2;
        while root.join(&id).exists() {
            id = format!("{base}-{n}");
            n += 1;
        }
        let dir = root.join(&id);
        fs::rename(&stage, &dir)?;
        let inst = Instance {
            id,
            dir,
            config: inst.config,
        };
        fs::create_dir_all(inst.meta_dir())?;
        inst.save()?;
        Ok(inst)
    })();
    if res.is_err() {
        let _ = fs::remove_dir_all(&stage);
    }
    res
}

/// Put the settings from a settings backup zip back. The file in place is kept next to it as
/// settings.toml.before-restore-<time>, and the zip's settings must parse before anything
/// is written.
pub fn restore_settings(layout: &Layout, zip_path: &Path) -> Result<PathBuf, CoreError> {
    let mut a = zip::ZipArchive::new(fs::File::open(zip_path)?)
        .map_err(|e| CoreError::Invalid(format!("not a readable zip: {e}")))?;
    let mut text = String::new();
    a.by_name("settings.toml")
        .map_err(|_| CoreError::Invalid("this zip is not a settings backup".into()))?
        .read_to_string(&mut text)?;
    let mut parsed: crate::settings::Settings = toml::from_str(&text)
        .map_err(|e| CoreError::Config(format!("settings in the zip: {e}")))?;
    let dest = layout.settings_file();
    // Backups carry no key. Keep the one already on this machine.
    if let Ok(cur) = crate::settings::Settings::load(&dest) {
        if !cur.curseforge_api_key.is_empty() {
            parsed.curseforge_api_key = cur.curseforge_api_key;
        }
    }
    let kept = dest.with_file_name(format!(
        "settings.toml.before-restore-{}",
        crate::instance::now()
    ));
    if dest.is_file() {
        fs::copy(&dest, &kept)?;
    }
    parsed.save(&dest)?;
    Ok(kept)
}

/// One zip in `<root>/backups` made by `backup_instance` or `backup_settings`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BackupFile {
    pub name: String,
    pub path: PathBuf,
    /// "instance" or "settings".
    pub kind: &'static str,
    pub size: u64,
    /// The file's own modification time in seconds since the epoch, for a list that shows when a
    /// backup was made. The name carries the same moment as a number; a number is not a date.
    pub modified: u64,
}

/// The instance and settings backups on disk, newest first (their names end in a timestamp).
pub fn list_backups(layout: &Layout) -> Vec<BackupFile> {
    let Ok(rd) = fs::read_dir(layout.root().join("backups")) else {
        return Vec::new();
    };
    let mut out: Vec<(u64, BackupFile)> = rd
        .flatten()
        .filter_map(|e| {
            let name = e.file_name().to_string_lossy().into_owned();
            let stem = name.strip_suffix(".zip")?;
            let kind = if stem.starts_with("instance-") {
                "instance"
            } else if stem.starts_with("settings-") {
                "settings"
            } else {
                return None;
            };
            let stamp = stem.rsplit('-').next()?.parse::<u64>().ok()?;
            let meta = e.metadata().ok()?;
            meta.is_file().then(|| {
                (
                    stamp,
                    BackupFile {
                        name,
                        path: e.path(),
                        kind,
                        size: meta.len(),
                        modified: meta
                            .modified()
                            .ok()
                            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                            .map(|d| d.as_secs())
                            .unwrap_or(stamp),
                    },
                )
            })
        })
        .collect();
    out.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.name.cmp(&b.1.name)));
    out.into_iter().map(|(_, f)| f).collect()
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

    #[cfg(unix)]
    #[test]
    fn a_backup_that_fails_partway_leaves_no_zip_to_restore() {
        use std::os::unix::fs::PermissionsExt;
        let d = tempfile::tempdir().unwrap();
        let layout = Layout::new(d.path());
        let inst = Instance::create(&layout.instances(), cfg("Held")).unwrap();
        fs::create_dir_all(inst.mods_dir()).unwrap();
        let secret = inst.mods_dir().join("secret.jar");
        fs::write(&secret, b"x").unwrap();
        fs::set_permissions(&secret, fs::Permissions::from_mode(0o000)).unwrap();
        let err = backup_instance(&layout, &inst).expect_err("the walk cannot read that file");
        assert!(
            err.to_string().to_lowercase().contains("permission denied"),
            "{err}"
        );
        let left: Vec<String> = fs::read_dir(d.path().join("backups"))
            .map(|rd| {
                rd.map(|e| e.unwrap().file_name().to_string_lossy().to_string())
                    .collect()
            })
            .unwrap_or_default();
        assert!(left.is_empty(), "a half-written zip was left: {left:?}");
        fs::set_permissions(&secret, fs::Permissions::from_mode(0o600)).unwrap();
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

    #[test]
    fn instance_restore_makes_a_new_instance_and_keeps_the_old() {
        let d = tempfile::tempdir().unwrap();
        let layout = Layout::new(d.path());
        let inst = Instance::create(&layout.instances(), cfg("Pack")).unwrap();
        fs::create_dir_all(inst.mods_dir()).unwrap();
        fs::write(inst.mods_dir().join("m.jar"), b"mod").unwrap();
        let zip = backup_instance(&layout, &inst).unwrap();
        fs::write(inst.mods_dir().join("m.jar"), b"changed").unwrap();
        let back = restore_instance(&layout, &zip).unwrap();
        assert_ne!(back.id, inst.id);
        assert_eq!(back.config.name, "Pack (restored)");
        assert_eq!(fs::read(back.mods_dir().join("m.jar")).unwrap(), b"mod");
        // the original is untouched
        assert_eq!(fs::read(inst.mods_dir().join("m.jar")).unwrap(), b"changed");
        // restoring twice makes a second copy
        let again = restore_instance(&layout, &zip).unwrap();
        assert_ne!(again.id, back.id);
    }

    #[test]
    fn instance_restore_refuses_other_zips_and_unsafe_paths() {
        let d = tempfile::tempdir().unwrap();
        let layout = Layout::new(d.path());
        // a zip with no instance.cfg
        let p = d.path().join("x.zip");
        let mut z = zip::ZipWriter::new(fs::File::create(&p).unwrap());
        z.start_file("hello.txt", zip::write::SimpleFileOptions::default())
            .unwrap();
        z.write_all(b"hi").unwrap();
        z.finish().unwrap();
        assert!(restore_instance(&layout, &p).is_err());
        // a path that climbs out of the folder
        let q = d.path().join("y.zip");
        let mut z = zip::ZipWriter::new(fs::File::create(&q).unwrap());
        z.start_file("../evil.txt", zip::write::SimpleFileOptions::default())
            .unwrap();
        z.write_all(b"x").unwrap();
        z.finish().unwrap();
        assert!(restore_instance(&layout, &q).is_err());
        assert!(!d.path().join("evil.txt").exists());
        // nothing half-made is left behind
        let left: Vec<_> = fs::read_dir(layout.instances())
            .map(|r| r.flatten().collect())
            .unwrap_or_default();
        assert!(left.is_empty(), "{left:?}");
    }

    #[test]
    fn settings_backup_has_no_curseforge_key_and_restore_keeps_the_local_one() {
        let d = tempfile::tempdir().unwrap();
        let layout = Layout::new(d.path());
        fs::write(
            layout.settings_file(),
            "update_channel = \"beta\"\ncurseforge_api_key = \"fake-key-12345\"\n",
        )
        .unwrap();
        let out = backup_settings(&layout).unwrap();
        let mut a = zip::ZipArchive::new(fs::File::open(&out).unwrap()).unwrap();
        let mut text = String::new();
        a.by_name("settings.toml")
            .unwrap()
            .read_to_string(&mut text)
            .unwrap();
        assert!(!text.contains("fake-key-12345"), "{text}");
        assert!(text.contains("beta"), "{text}");
        // restore leaves the key on this machine alone
        restore_settings(&layout, &out).unwrap();
        let now = fs::read_to_string(layout.settings_file()).unwrap();
        assert!(now.contains("fake-key-12345"), "{now}");
        assert!(now.contains("beta"), "{now}");
    }

    #[test]
    fn settings_restore_keeps_the_current_file_and_checks_the_content() {
        let d = tempfile::tempdir().unwrap();
        let layout = Layout::new(d.path());
        fs::write(layout.settings_file(), "update_channel = \"beta\"\n").unwrap();
        let zip = backup_settings(&layout).unwrap();
        fs::write(layout.settings_file(), "update_channel = \"stable\"\n").unwrap();
        restore_settings(&layout, &zip).unwrap();
        let now = fs::read_to_string(layout.settings_file()).unwrap();
        assert!(now.contains("beta"), "{now}");
        let kept = fs::read_dir(d.path())
            .unwrap()
            .flatten()
            .filter(|e| e.file_name().to_string_lossy().contains("before-restore"))
            .count();
        assert_eq!(kept, 1);
        // a zip whose settings.toml is not valid settings changes nothing
        let bad = d.path().join("bad.zip");
        let mut z = zip::ZipWriter::new(fs::File::create(&bad).unwrap());
        z.start_file("settings.toml", zip::write::SimpleFileOptions::default())
            .unwrap();
        z.write_all(b"this is = = not toml").unwrap();
        z.finish().unwrap();
        assert!(restore_settings(&layout, &bad).is_err());
        assert!(fs::read_to_string(layout.settings_file())
            .unwrap()
            .contains("beta"));
    }

    #[test]
    fn backups_list_newest_first_and_ignores_other_files() {
        let d = tempfile::tempdir().unwrap();
        let layout = Layout::new(d.path());
        assert!(list_backups(&layout).is_empty());
        let b = d.path().join("backups");
        fs::create_dir_all(&b).unwrap();
        for n in [
            "instance-pack-100.zip",
            "settings-300.zip",
            "instance-pack-200.zip",
            "notes.txt",
            "random.zip",
            "settings-abc.zip",
        ] {
            fs::write(b.join(n), b"x").unwrap();
        }
        let l = list_backups(&layout);
        let names: Vec<_> = l.iter().map(|f| f.name.as_str()).collect();
        assert_eq!(
            names,
            [
                "settings-300.zip",
                "instance-pack-200.zip",
                "instance-pack-100.zip"
            ]
        );
        assert_eq!(l[0].kind, "settings");
        assert_eq!(l[1].kind, "instance");
    }
}
