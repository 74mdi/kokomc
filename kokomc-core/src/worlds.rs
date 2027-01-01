//! Worlds and screenshots of an instance: listing and zip backups.

use crate::{instance::Instance, CoreError};
use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct World {
    /// The name the game shows, from `Data.LevelName` in level.dat, or the folder name when that
    /// cannot be read. Two worlds can carry the same name: they are two folders and both are shown.
    pub name: String,
    /// The folder on disk, and the key every action uses: play, backup and delete act on the
    /// directory, never on the label.
    pub folder: String,
    pub path: PathBuf,
    pub size_bytes: u64,
    pub modified: u64,
    /// Some(seconds) when this folder is the copy a restore kept beside the world it replaced,
    /// named world.before-restore-time. The copy holds a world, but it is a snapshot and not one to
    /// play, so the list has to say which it is instead of showing two identical rows.
    pub kept_at: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Screenshot {
    pub path: PathBuf,
    pub modified: u64,
}

fn secs(t: std::io::Result<SystemTime>) -> u64 {
    t.ok()
        .and_then(|t| t.duration_since(SystemTime::UNIX_EPOCH).ok())
        .map_or(0, |d| d.as_secs())
}

fn dir_size(p: &Path) -> u64 {
    let Ok(rd) = fs::read_dir(p) else { return 0 };
    rd.flatten()
        .map(|e| match e.metadata() {
            Ok(m) if m.is_dir() => dir_size(&e.path()),
            Ok(m) => m.len(),
            Err(_) => 0,
        })
        .sum()
}

/// Worlds are the folders in `saves/` that hold a `level.dat`.
pub fn list_worlds(inst: &Instance) -> Vec<World> {
    let saves = inst.game_dir().join("saves");
    let mut out: Vec<World> = fs::read_dir(saves)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.path().join("level.dat").is_file())
        .map(|e| {
            let folder = e.file_name().to_string_lossy().into_owned();
            World {
                name: level_name(&e.path()).unwrap_or_else(|| folder.clone()),
                kept_at: kept_copy_at(&folder),
                folder,
                size_bytes: dir_size(&e.path()),
                modified: secs(e.metadata().and_then(|m| m.modified())),
                path: e.path(),
            }
        })
        .collect();
    out.sort_by_key(|x| std::cmp::Reverse(x.modified));
    out
}

/// The name the game shows for a world, read from `level.dat`: gzipped NBT with the name at
/// `Data.LevelName`. Anything unreadable - no file, not gzip, no such key, a name that is only
/// spaces - is `None`, and the caller keeps the folder name, which is the only honest label left.
fn level_name(world: &Path) -> Option<String> {
    const CAP: u64 = 8 * 1024 * 1024;
    let f = fs::File::open(world.join("level.dat")).ok()?;
    // The cap counts what comes out of the gzip, not what goes in. A few kilobytes of compressed
    // zeros expand to gigabytes, so capping the file would never fire and read_to_end would allocate
    // the lot first. The reader stops at the cap; the tree is then truncated, the parse fails, and
    // the folder name is the label.
    let mut gz = flate2::read::GzDecoder::new(f).take(CAP);
    let mut bytes = Vec::new();
    gz.read_to_end(&mut bytes).ok()?;
    let (_, root) = crate::nbt::parse(&bytes).ok()?;
    let name = root
        .get("Data")?
        .get("LevelName")?
        .as_str()?
        .trim()
        .to_string();
    if name.is_empty() {
        None
    } else {
        Some(name)
    }
}

/// Delete a world. The name must be a plain folder name, so no path tricks.
pub fn delete_world(inst: &Instance, folder: &str) -> Result<(), CoreError> {
    // The same rule backup_world uses, and for the same reason: what must be refused is a name that
    // is a path trick, not a name that starts with a dot. list_worlds shows a dot-folder as a world,
    // so refusing to delete one gave the row a delete button that could never work - it answered
    // "bad world folder name" and the world stayed.
    if folder.is_empty() || folder.contains(['/', '\\']) || folder == ".." || folder == "." {
        return Err(CoreError::Invalid("bad world folder name".into()));
    }
    let dir = inst.game_dir().join("saves").join(folder);
    if !dir.is_dir() {
        return Err(CoreError::NotFound(format!("world {folder}")));
    }
    fs::remove_dir_all(&dir)?;
    Ok(())
}

/// Newest first.
pub fn list_screenshots(inst: &Instance) -> Vec<Screenshot> {
    let dir = inst.game_dir().join("screenshots");
    let mut out: Vec<Screenshot> = fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| {
            e.path()
                .extension()
                .is_some_and(|x| x.eq_ignore_ascii_case("png"))
        })
        .map(|e| Screenshot {
            modified: secs(e.metadata().and_then(|m| m.modified())),
            path: e.path(),
        })
        .collect();
    out.sort_by_key(|x| std::cmp::Reverse(x.modified));
    out
}

pub(crate) fn add_dir(
    zip: &mut zip::ZipWriter<fs::File>,
    root: &Path,
    dir: &Path,
    prefix: &str,
) -> Result<(), CoreError> {
    let opts = zip::write::SimpleFileOptions::default();
    for e in fs::read_dir(dir)?.flatten() {
        let p = e.path();
        let rel = p.strip_prefix(root).unwrap_or(&p);
        let name = format!(
            "{prefix}/{}",
            rel.components()
                .map(|c| c.as_os_str().to_string_lossy())
                .collect::<Vec<_>>()
                .join("/")
        );
        if e.metadata()?.is_dir() {
            zip.add_directory(format!("{name}/"), opts)
                .map_err(|x| CoreError::Invalid(x.to_string()))?;
            add_dir(zip, root, &p, prefix)?;
        } else {
            zip.start_file(name, opts)
                .map_err(|x| CoreError::Invalid(x.to_string()))?;
            let mut buf = Vec::new();
            fs::File::open(&p)?.read_to_end(&mut buf)?;
            zip.write_all(&buf)?;
        }
    }
    Ok(())
}

/// Zip one world into `<instance>/backups/<folder>-<unix time>.zip`.
pub fn backup_world(inst: &Instance, folder: &str) -> Result<PathBuf, CoreError> {
    if folder.contains(['/', '\\']) || folder == ".." || folder == "." || folder.is_empty() {
        return Err(CoreError::Invalid("bad world folder name".into()));
    }
    let src = inst.game_dir().join("saves").join(folder);
    if !src.join("level.dat").is_file() {
        return Err(CoreError::NotFound(format!("world {folder}")));
    }
    let out_dir = inst.meta_dir().join("backups");
    fs::create_dir_all(&out_dir)?;
    let out = out_dir.join(format!("{folder}-{}.zip", crate::instance::now()));
    let mut zip = zip::ZipWriter::new(fs::File::create(&out)?);
    add_dir(&mut zip, &src, &src, folder)?;
    zip.finish()
        .map_err(|x| CoreError::Invalid(x.to_string()))?;
    Ok(out)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Backup {
    pub file: String,
    pub path: PathBuf,
    pub world: String,
    pub size_bytes: u64,
    pub created: u64,
}

/// Backups of this instance, newest first. `world` narrows to one world.
pub fn list_backups(inst: &Instance, world: Option<&str>) -> Vec<Backup> {
    let mut out: Vec<Backup> = fs::read_dir(inst.meta_dir().join("backups"))
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let file = e.file_name().to_string_lossy().into_owned();
            let stem = file.strip_suffix(".zip")?;
            let (w, t) = stem.rsplit_once('-')?;
            let created: u64 = t.parse().ok()?;
            if world.is_some_and(|x| x != w) {
                return None;
            }
            Some(Backup {
                world: w.to_string(),
                size_bytes: e.metadata().map_or(0, |m| m.len()),
                path: e.path(),
                file,
                created,
            })
        })
        .collect();
    out.sort_by_key(|b| std::cmp::Reverse(b.created));
    out
}

/// Keep the newest `keep` backups of a world and delete the rest. Returns how many were deleted.
pub fn prune_backups(inst: &Instance, world: &str, keep: usize) -> Result<usize, CoreError> {
    let mut n = 0;
    for b in list_backups(inst, Some(world)).into_iter().skip(keep) {
        fs::remove_file(&b.path)?;
        n += 1;
    }
    Ok(n)
}

/// The suffix a restore puts on the copy it keeps of the world it replaces. One writer, one reader:
/// restore names the copy with it and the list recognises the copy with it.
pub const KEPT_SUFFIX: &str = ".before-restore-";

/// When a folder name is a copy a restore kept, the time it was kept. The suffix is written by
/// restore_backup and nowhere else, so a folder carrying it is a copy and not a world somebody
/// made; a folder named like one by hand still reads as a copy, which is the honest reading.
pub fn kept_copy_at(folder: &str) -> Option<u64> {
    let (_, tail) = folder.rsplit_once(KEPT_SUFFIX)?;
    if tail.is_empty() || !tail.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    tail.parse().ok()
}

/// Restore a backup zip into `saves/`. An existing world of the same name is first moved aside
/// to `<name>.before-restore-<time>`, so a restore never destroys anything.
pub fn restore_backup(inst: &Instance, backup_file: &str) -> Result<String, CoreError> {
    if backup_file.contains(['/', '\\']) || !backup_file.ends_with(".zip") {
        return Err(CoreError::Invalid(
            "give a backup file name from `kokomc backup-list`".into(),
        ));
    }
    let path = inst.meta_dir().join("backups").join(backup_file);
    if !path.is_file() {
        return Err(CoreError::NotFound(format!("backup {backup_file}")));
    }
    let mut a = zip::ZipArchive::new(fs::File::open(&path)?)
        .map_err(|x| CoreError::Invalid(x.to_string()))?;
    let saves = inst.game_dir().join("saves");
    fs::create_dir_all(&saves)?;
    let mut world = String::new();
    // Stage first so a corrupt zip leaves saves/ untouched.
    let stage = saves.join(format!(".restore-{}", crate::instance::now()));
    fs::create_dir_all(&stage)?;
    let res = (|| -> Result<(), CoreError> {
        for i in 0..a.len() {
            let mut f = a
                .by_index(i)
                .map_err(|x| CoreError::Invalid(x.to_string()))?;
            let Some(rel) = f.enclosed_name() else {
                return Err(CoreError::Invalid("backup holds an unsafe path".into()));
            };
            if world.is_empty() {
                world = rel
                    .components()
                    .next()
                    .map(|c| c.as_os_str().to_string_lossy().into_owned())
                    .unwrap_or_default();
            }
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
        if world.is_empty() || !stage.join(&world).join("level.dat").is_file() {
            return Err(CoreError::Invalid(
                "backup holds no world (no level.dat)".into(),
            ));
        }
        Ok(())
    })();
    if let Err(e) = res {
        let _ = fs::remove_dir_all(&stage);
        return Err(e);
    }
    let dest = saves.join(&world);
    if dest.exists() {
        fs::rename(
            &dest,
            saves.join(format!("{world}{KEPT_SUFFIX}{}", crate::instance::now())),
        )?;
    }
    fs::rename(stage.join(&world), &dest)?;
    let _ = fs::remove_dir_all(&stage);
    Ok(world)
}

/// Back up every world whose newest backup is older than `min_age_secs` (or missing), then keep
/// only the newest `keep` per world. Safe to run from cron or a systemd timer. A world that has
/// not changed since its last backup is skipped. Returns the backups made.
pub fn auto_backup(
    inst: &Instance,
    min_age_secs: u64,
    keep: usize,
) -> Result<Vec<PathBuf>, CoreError> {
    let now = crate::instance::now();
    let mut made = Vec::new();
    for w in list_worlds(inst) {
        let last = list_backups(inst, Some(&w.folder))
            .first()
            .map(|b| b.created);
        let due = match last {
            None => true,
            Some(t) => now.saturating_sub(t) >= min_age_secs && w.modified > t,
        };
        if due {
            made.push(backup_world(inst, &w.folder)?);
        }
        if keep > 0 {
            prune_backups(inst, &w.folder, keep)?;
        }
    }
    Ok(made)
}

#[cfg(test)]
mod tests {
    #[test]
    fn screenshots_are_listed_newest_first_and_only_png() {
        let t = tempfile::tempdir().unwrap();
        let inst = Instance::create(
            t.path(),
            InstanceConfig::new("T", "1.21.1", Loader::default()),
        )
        .unwrap();
        let dir = inst.game_dir().join("screenshots");
        std::fs::create_dir_all(&dir).unwrap();
        // Three files with known times: two png, one not a screenshot at all.
        let old = dir.join("2026-01-01_10.00.00.png");
        let new = dir.join("2026-12-01_11.00.00.png");
        let other = dir.join("notes.txt");
        for (p, body) in [(&old, "old"), (&new, "new"), (&other, "x")] {
            std::fs::write(p, body).unwrap();
        }
        let set = |p: &std::path::Path, secs: u64| {
            let f = std::fs::File::options().write(true).open(p).unwrap();
            f.set_modified(
                std::time::SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(secs),
            )
            .unwrap();
        };
        set(&old, 1_700_000_000);
        set(&new, 1_780_000_000);
        let list = list_screenshots(&inst);
        let names: Vec<String> = list
            .iter()
            .map(|s| s.path.file_name().unwrap().to_string_lossy().to_string())
            .collect();
        assert_eq!(
            names,
            vec!["2026-12-01_11.00.00.png", "2026-01-01_10.00.00.png"]
        );
        // An empty or missing folder is a list, not a panic.
        std::fs::remove_dir_all(&dir).unwrap();
        assert!(list_screenshots(&inst).is_empty());
    }

    use super::*;
    use crate::instance::{InstanceConfig, Loader};

    fn inst(dir: &Path) -> Instance {
        Instance::create(
            dir,
            InstanceConfig::new(
                "w",
                "1.21.4",
                Loader {
                    kind: crate::instance::LoaderKind::Vanilla,
                    version: String::new(),
                },
            ),
        )
        .unwrap()
    }

    #[test]
    fn a_world_the_list_shows_can_be_deleted() {
        // 0.1.160 listed a dot-folder as a world, backed it up, and refused to delete it with "bad
        // world folder name" - the row offered a button that could never work.
        let t = tempfile::tempdir().unwrap();
        let i = inst(t.path());
        let w = i.game_dir().join("saves/.hidden-world");
        fs::create_dir_all(&w).unwrap();
        fs::write(w.join("level.dat"), b"x").unwrap();
        let ws = list_worlds(&i);
        assert_eq!(ws.len(), 1, "the list shows the dot-folder");
        assert_eq!(ws[0].folder, ".hidden-world");
        assert!(
            backup_world(&i, ".hidden-world").is_ok(),
            "backup already worked on it"
        );
        delete_world(&i, ".hidden-world").unwrap();
        assert!(!w.exists(), "the world is gone");
        // What is refused is a path trick, which is what the guard is for.
        for bad in ["..", ".", "", "a/b", "a\\b"] {
            assert!(delete_world(&i, bad).is_err(), "{bad:?} was accepted");
        }
    }

    fn level_dat_named(name: &str) -> Vec<u8> {
        use std::io::Write as _;
        let mut enc = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
        let mut root = crate::nbt::Tag::Compound(Vec::new());
        let mut data = crate::nbt::Tag::Compound(Vec::new());
        data.set("LevelName", crate::nbt::Tag::String(name.into()));
        root.set("Data", data);
        enc.write_all(&crate::nbt::write("", &root)).unwrap();
        enc.finish().unwrap()
    }

    #[test]
    fn a_world_shows_the_name_the_game_gives_it_and_keeps_its_folder() {
        // A world renamed in the game keeps its folder and changes LevelName. 0.1.161 showed the
        // folder, which is the filesystem rather than the person's world.
        let t = tempfile::tempdir().unwrap();
        let i = inst(t.path());
        let w = i.game_dir().join("saves/Good World");
        fs::create_dir_all(&w).unwrap();
        fs::write(w.join("level.dat"), level_dat_named("My Real World")).unwrap();
        let ws = list_worlds(&i);
        assert_eq!(ws.len(), 1);
        assert_eq!(ws[0].name, "My Real World", "the game's name is shown");
        assert_eq!(ws[0].folder, "Good World", "the folder is still the key");
        // Every action is keyed on the folder, so it still works after the rename.
        assert!(backup_world(&i, "Good World").is_ok());
        delete_world(&i, "Good World").unwrap();
        assert!(!w.exists());
    }

    #[test]
    fn a_world_whose_level_dat_cannot_be_read_keeps_its_folder_name() {
        let t = tempfile::tempdir().unwrap();
        let i = inst(t.path());
        for (folder, bytes) in [
            ("no name", b"x".to_vec()),
            ("not gzip", b"not nbt at all".to_vec()),
        ] {
            let w = i.game_dir().join("saves").join(folder);
            fs::create_dir_all(&w).unwrap();
            fs::write(w.join("level.dat"), &bytes).unwrap();
        }
        let ws = list_worlds(&i);
        assert_eq!(ws.len(), 2, "both worlds still get a row");
        let mut names: Vec<&str> = ws.iter().map(|w| w.name.as_str()).collect();
        names.sort();
        assert_eq!(names, vec!["no name", "not gzip"]);
    }

    #[test]
    fn a_level_dat_that_expands_past_the_cap_costs_one_label_not_the_tab() {
        use std::io::Write as _;
        let t = tempfile::tempdir().unwrap();
        let i = inst(t.path());
        // A gzip bomb: about 64 KB on disk that expands to 64 MB of zeros.
        let w = i.game_dir().join("saves/bomb");
        fs::create_dir_all(&w).unwrap();
        let mut enc = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::best());
        enc.write_all(&vec![0u8; 64 * 1024 * 1024]).unwrap();
        let bomb = enc.finish().unwrap();
        assert!(bomb.len() < 200 * 1024, "the fixture is a small file");
        fs::write(w.join("level.dat"), &bomb).unwrap();
        // A valid gzip cut in half: the stream ends mid-tree.
        let mut cut = level_dat_named("Half A World");
        cut.truncate(cut.len() / 2);
        let w2 = i.game_dir().join("saves/cut");
        fs::create_dir_all(&w2).unwrap();
        fs::write(w2.join("level.dat"), &cut).unwrap();

        let ws = list_worlds(&i);
        assert_eq!(ws.len(), 2, "both worlds still get a row");
        let mut names: Vec<&str> = ws.iter().map(|w| w.name.as_str()).collect();
        names.sort();
        assert_eq!(names, vec!["bomb", "cut"], "the folder name is the label");
    }

    #[test]
    fn the_copy_a_restore_keeps_is_listed_as_a_copy_and_not_as_the_world() {
        let t = tempfile::tempdir().unwrap();
        let i = inst(t.path());
        for folder in ["Good World", "Good World.before-restore-1798763224"] {
            let w = i.game_dir().join("saves").join(folder);
            fs::create_dir_all(&w).unwrap();
            fs::write(w.join("level.dat"), level_dat_named("My Real World")).unwrap();
        }
        let ws = list_worlds(&i);
        assert_eq!(ws.len(), 2, "two folders on disk, two rows: {ws:?}");
        let live = ws
            .iter()
            .find(|w| w.folder == "Good World")
            .expect("the live world is listed");
        let copy = ws
            .iter()
            .find(|w| w.folder.starts_with("Good World.before-restore-"))
            .expect("the copy is listed");
        assert_eq!(live.kept_at, None, "the world itself is not a copy");
        assert_eq!(
            copy.kept_at,
            Some(1798763224),
            "the copy carries the time it was kept: {copy:?}"
        );
        assert_eq!(
            copy.name, "My Real World",
            "the copy is still named from inside its own level"
        );
    }

    #[test]
    fn a_folder_named_like_a_copy_without_a_time_is_not_one() {
        assert_eq!(kept_copy_at("Good World"), None);
        assert_eq!(kept_copy_at("Good World.before-restore-"), None);
        assert_eq!(kept_copy_at("Good World.before-restore-later"), None);
        assert_eq!(kept_copy_at("Good World.before-restore-17"), Some(17));
    }

    #[test]
    fn two_worlds_with_the_same_name_are_both_shown() {
        let t = tempfile::tempdir().unwrap();
        let i = inst(t.path());
        for folder in ["first", "second"] {
            let w = i.game_dir().join("saves").join(folder);
            fs::create_dir_all(&w).unwrap();
            fs::write(w.join("level.dat"), level_dat_named("Survival")).unwrap();
        }
        let ws = list_worlds(&i);
        assert_eq!(ws.len(), 2, "two folders, two rows");
        assert!(ws.iter().all(|w| w.name == "Survival"));
        let mut folders: Vec<&str> = ws.iter().map(|w| w.folder.as_str()).collect();
        folders.sort();
        assert_eq!(folders, vec!["first", "second"]);
    }

    #[test]
    fn lists_and_backs_up() {
        let t = tempfile::tempdir().unwrap();
        let i = inst(t.path());
        let w = i.game_dir().join("saves/My World");
        fs::create_dir_all(w.join("region")).unwrap();
        fs::write(w.join("level.dat"), b"x").unwrap();
        fs::write(w.join("region/r.0.0.mca"), b"abc").unwrap();
        fs::create_dir_all(i.game_dir().join("saves/junk")).unwrap();
        let ws = list_worlds(&i);
        assert_eq!(ws.len(), 1);
        assert_eq!(ws[0].size_bytes, 4);
        let z = backup_world(&i, "My World").unwrap();
        let mut a = zip::ZipArchive::new(fs::File::open(z).unwrap()).unwrap();
        assert!(a.by_name("My World/level.dat").is_ok());
        assert!(a.by_name("My World/region/r.0.0.mca").is_ok());
        assert!(backup_world(&i, "../x").is_err());
    }

    #[test]
    fn restore_moves_the_old_world_aside_and_prune_keeps_newest() {
        let t = tempfile::tempdir().unwrap();
        let i = inst(t.path());
        let w = i.game_dir().join("saves/Home");
        fs::create_dir_all(&w).unwrap();
        fs::write(w.join("level.dat"), b"v1").unwrap();
        let z = backup_world(&i, "Home").unwrap();
        fs::write(w.join("level.dat"), b"v2").unwrap();
        let name = z.file_name().unwrap().to_string_lossy().into_owned();
        assert_eq!(restore_backup(&i, &name).unwrap(), "Home");
        assert_eq!(fs::read(w.join("level.dat")).unwrap(), b"v1");
        let aside = fs::read_dir(i.game_dir().join("saves"))
            .unwrap()
            .flatten()
            .filter(|e| e.file_name().to_string_lossy().contains("before-restore"))
            .count();
        assert_eq!(aside, 1);
        assert!(restore_backup(&i, "../x.zip").is_err());
        fs::copy(&z, z.with_file_name("Home-1.zip")).unwrap();
        fs::copy(&z, z.with_file_name("Home-2.zip")).unwrap();
        assert_eq!(list_backups(&i, Some("Home")).len(), 3);
        assert_eq!(prune_backups(&i, "Home", 1).unwrap(), 2);
        assert_eq!(list_backups(&i, None).len(), 1);
    }

    #[test]
    fn delete_world_removes_only_plain_folders() {
        let t = tempfile::tempdir().unwrap();
        let i = inst(t.path());
        let w = i.game_dir().join("saves/A");
        fs::create_dir_all(&w).unwrap();
        fs::write(w.join("level.dat"), b"x").unwrap();
        assert!(delete_world(&i, "../A").is_err());
        assert!(delete_world(&i, "").is_err());
        assert!(delete_world(&i, ".hidden").is_err());
        assert!(w.is_dir());
        delete_world(&i, "A").unwrap();
        assert!(!w.exists());
        assert!(delete_world(&i, "A").is_err());
    }

    #[test]
    fn auto_backup_skips_unchanged_and_recent() {
        let t = tempfile::tempdir().unwrap();
        let i = inst(t.path());
        let w = i.game_dir().join("saves/A");
        fs::create_dir_all(&w).unwrap();
        fs::write(w.join("level.dat"), b"x").unwrap();
        assert_eq!(auto_backup(&i, 3600, 3).unwrap().len(), 1);
        // Just backed up: not due again.
        assert_eq!(auto_backup(&i, 3600, 3).unwrap().len(), 0);
        // Old enough but the world never changed after the backup: still skipped.
        assert_eq!(auto_backup(&i, 0, 3).unwrap().len(), 0);
    }
}
