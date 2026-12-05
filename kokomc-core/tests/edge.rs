//! Edge-case tests: odd names, corrupt files, read-only folders.
//! Every case must fail with a clean error, never a panic.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use kokomc_core::instance::{Instance, InstanceConfig, Loader, LoaderKind};
use kokomc_core::lockfile;
use kokomc_core::settings::Settings;
use kokomc_core::worlds;
use std::fs;

fn cfg(name: &str) -> InstanceConfig {
    InstanceConfig::new(
        name,
        "1.21.4",
        Loader {
            kind: LoaderKind::Vanilla,
            version: String::new(),
        },
    )
}

#[test]
fn non_ascii_instance_names_roundtrip() {
    let t = tempfile::tempdir().unwrap();
    let a = Instance::create(t.path(), cfg("Café au lait")).unwrap();
    let b = Instance::create(t.path(), cfg("Café au lait")).unwrap();
    assert_ne!(a.dir, b.dir, "same name must not collide");
    let loaded = Instance::load(&a.dir).unwrap();
    assert_eq!(loaded.config.name, "Café au lait");
    // A name with no ascii at all still gets a stable, non-empty folder.
    let c = Instance::create(t.path(), cfg("世界")).unwrap();
    assert!(c.dir.is_dir());
    assert_eq!(Instance::load(&c.dir).unwrap().config.name, "世界");
}

#[test]
fn names_with_shell_and_path_metachars_are_contained() {
    let t = tempfile::tempdir().unwrap();
    for name in [
        "a;b$(id)`id`",
        "dots/../escape",
        "trail space ",
        "UPPER lower 123",
    ] {
        let i = Instance::create(t.path(), cfg(name)).unwrap();
        // The folder must live directly under the instances root.
        assert_eq!(i.dir.parent().unwrap(), t.path());
        assert!(Instance::load(&i.dir).is_ok());
    }
    // Nothing may have escaped the instances root.
    assert!(!t.path().join("escape").exists());
}

#[test]
fn corrupt_settings_file_is_a_clean_error() {
    let t = tempfile::tempdir().unwrap();
    let p = t.path().join("settings.toml");
    fs::write(&p, "this is [not toml").unwrap();
    let r = Settings::load(&p);
    assert!(r.is_err());
    // A missing file falls back to defaults instead.
    assert!(Settings::load(&t.path().join("nope.toml")).is_ok());
    // Truncated (half-written) file must also be a clean error.
    fs::write(&p, b"theme = \"da").unwrap();
    assert!(Settings::load(&p).is_err());
}

#[test]
fn corrupt_instance_config_is_a_clean_error() {
    let t = tempfile::tempdir().unwrap();
    let i = Instance::create(t.path(), cfg("Break Me")).unwrap();
    fs::write(i.dir.join("instance.cfg"), "\u{0}\u{1}\u{2} not a config").unwrap();
    assert!(Instance::load(&i.dir).is_err());
    // A directory that is not an instance at all.
    let other = t.path().join("random");
    fs::create_dir(&other).unwrap();
    assert!(Instance::load(&other).is_err());
}

#[cfg(unix)]
#[test]
fn read_only_instance_dir_fails_cleanly() {
    use std::os::unix::fs::PermissionsExt;
    let t = tempfile::tempdir().unwrap();
    let mut i = Instance::create(t.path(), cfg("Frozen")).unwrap();
    i.config.notes = "changed".into();
    fs::set_permissions(&i.dir, fs::Permissions::from_mode(0o555)).unwrap();
    let r = i.save();
    fs::set_permissions(&i.dir, fs::Permissions::from_mode(0o755)).unwrap();
    assert!(r.is_err());
}

#[test]
fn lockfile_verify_reports_changes() {
    let t = tempfile::tempdir().unwrap();
    let i = Instance::create(t.path(), cfg("Locked")).unwrap();
    let mods = i.mods_dir();
    fs::create_dir_all(&mods).unwrap();
    fs::write(mods.join("a.jar"), b"aaa").unwrap();
    fs::write(mods.join("b.jar"), b"bbb").unwrap();
    let lf = lockfile::pin(&i).unwrap();
    assert_eq!(lf.mods.len(), 2);
    lockfile::write(&i, &lf).unwrap();
    let stored = lockfile::read(&i).unwrap().unwrap();
    assert!(lockfile::drift(&i, &stored).unwrap().is_empty());
    // Change one file and remove another: drift must name both.
    fs::write(mods.join("a.jar"), b"changed").unwrap();
    fs::remove_file(mods.join("b.jar")).unwrap();
    let d = lockfile::drift(&i, &stored).unwrap();
    let text = d.join("\n").to_lowercase();
    assert!(
        text.contains("a.jar"),
        "drift must name the changed mod: {text}"
    );
    assert!(
        text.contains("b.jar"),
        "drift must name the removed mod: {text}"
    );
}

#[test]
fn world_backup_roundtrip_with_unicode_name() {
    let t = tempfile::tempdir().unwrap();
    let i = Instance::create(t.path(), cfg("Worlds")).unwrap();
    let saves = i.game_dir().join("saves");
    let w = saves.join("Île flottante");
    fs::create_dir_all(&w).unwrap();
    fs::write(w.join("level.dat"), b"level").unwrap();
    fs::write(w.join("data.bin"), b"x".repeat(1000)).unwrap();
    let names: Vec<String> = worlds::list_worlds(&i)
        .into_iter()
        .map(|x| x.folder)
        .collect();
    assert_eq!(names, vec!["Île flottante"]);
    let zip = worlds::backup_world(&i, "Île flottante").unwrap();
    assert!(zip.is_file());
    worlds::delete_world(&i, "Île flottante").unwrap();
    assert!(worlds::list_worlds(&i).is_empty());
    worlds::restore_backup(&i, zip.file_name().unwrap().to_str().unwrap()).unwrap();
    assert_eq!(worlds::list_worlds(&i).len(), 1);
}
