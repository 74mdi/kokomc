//! Modpack updates: a diff against what the pack installed, user changes kept, and rollback.
//!
//! After a pack import kokomc records the SHA-1 of every file the pack placed (`.koko/pack.json`).
//! An update compares the new pack with that record and with what is on disk:
//!
//! - a file you did not touch is updated or removed with the pack;
//! - a file you changed, disabled or deleted is kept as it is and listed as kept;
//! - a file the pack never owned (your own mods) is never touched.
//!
//! Before anything changes, the files that will be replaced or removed are copied to
//! `.koko/pack-backups/<id>/`, so `rollback` restores the previous state.

use crate::download::{Downloader, Hash, Job, OnProgress};
use crate::instance::{Instance, Loader};
use crate::mrpack;
use crate::settings::NetPurpose;
use crate::CoreError;
use serde::{Deserialize, Serialize};
use sha1::{Digest, Sha1};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};

/// One file a pack asks to be downloaded.
#[derive(Debug, Clone)]
pub struct SpecFile {
    pub path: String,
    pub sha1: String,
    pub sha512: String,
    pub urls: Vec<String>,
    pub size: u64,
}

/// A pack reduced to what an update needs, whatever format it came in.
#[derive(Debug, Clone)]
pub struct Spec {
    pub format: String,
    pub name: String,
    pub version: String,
    pub mc: String,
    pub loader: Loader,
    pub files: Vec<SpecFile>,
    /// Files unpacked from the pack itself: relative path to SHA-1.
    pub overrides: BTreeMap<String, String>,
    pub pack: PathBuf,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PackState {
    pub format: String,
    pub name: String,
    pub version: String,
    /// Relative path (inside the game folder) to the SHA-1 the pack installed.
    pub files: BTreeMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Plan {
    pub from_version: String,
    pub to_version: String,
    pub added: Vec<String>,
    pub changed: Vec<String>,
    pub removed: Vec<String>,
    /// Kept because you changed, disabled or deleted them, with the reason.
    pub kept: Vec<(String, String)>,
    pub unchanged: usize,
    /// Mods in `mods/` that the pack does not own. Never touched.
    pub yours: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Backup {
    pub id: String,
    pub from_version: String,
    pub to_version: String,
    pub added: Vec<String>,
    pub changed: Vec<String>,
    pub removed: Vec<String>,
    pub old_state: PackState,
    pub old_mc: String,
    pub old_loader: Loader,
}

fn state_path(inst: &Instance) -> PathBuf {
    inst.meta_dir().join("pack.json")
}
fn backups_dir(inst: &Instance) -> PathBuf {
    inst.meta_dir().join("pack-backups")
}

pub fn load_state(inst: &Instance) -> Option<PackState> {
    serde_json::from_str(&fs::read_to_string(state_path(inst)).ok()?).ok()
}

fn save_state(inst: &Instance, s: &PackState) -> Result<(), CoreError> {
    fs::create_dir_all(inst.meta_dir())?;
    fs::write(
        state_path(inst),
        serde_json::to_string_pretty(s).map_err(|e| CoreError::Config(e.to_string()))?,
    )?;
    Ok(())
}

fn sha1_reader(r: &mut impl Read) -> Result<String, CoreError> {
    let mut h = Sha1::new();
    let mut buf = [0u8; 64 * 1024];
    loop {
        let n = r.read(&mut buf)?;
        if n == 0 {
            break;
        }
        h.update(&buf[..n]);
    }
    Ok(hex::encode(h.finalize()))
}

fn disk_sha1(p: &Path) -> Option<String> {
    if !p.is_file() {
        return None;
    }
    sha1_reader(&mut fs::File::open(p).ok()?).ok()
}

impl Spec {
    /// Read a Modrinth `.mrpack`.
    pub fn from_mrpack(pack: &Path) -> Result<Spec, CoreError> {
        let idx = mrpack::read_index(pack)?;
        let mc = idx.dependencies.get("minecraft").cloned().ok_or_else(|| {
            CoreError::Invalid("the pack does not name a Minecraft version".into())
        })?;
        let mut z = zip::ZipArchive::new(fs::File::open(pack)?)
            .map_err(|e| CoreError::Invalid(e.to_string()))?;
        let mut overrides = BTreeMap::new();
        for prefix in ["overrides/", "client-overrides/"] {
            for i in 0..z.len() {
                let mut e = z
                    .by_index(i)
                    .map_err(|e| CoreError::Invalid(e.to_string()))?;
                let name = e.name().map(|c| c.into_owned()).unwrap_or_default();
                let Some(rel) = name.strip_prefix(prefix) else {
                    continue;
                };
                if e.is_dir() || mrpack::safe_relative(rel).is_none() {
                    continue;
                }
                overrides.insert(rel.to_string(), sha1_reader(&mut e)?);
            }
        }
        let mut files = Vec::new();
        for f in &idx.files {
            if f.env.as_ref().is_some_and(|e| e.client == "unsupported") {
                continue;
            }
            if mrpack::safe_relative(&f.path).is_none() {
                return Err(CoreError::Invalid(format!(
                    "unsafe path in pack: {}",
                    f.path
                )));
            }
            files.push(SpecFile {
                path: f.path.clone(),
                sha1: f.hashes.sha1.clone(),
                sha512: f.hashes.sha512.clone(),
                urls: f.downloads.clone(),
                size: f.file_size,
            });
        }
        Ok(Spec {
            format: "modrinth".into(),
            name: idx.name.clone(),
            version: idx.version_id.clone(),
            mc,
            loader: idx.loader(),
            files,
            overrides,
            pack: pack.to_path_buf(),
        })
    }

    /// Every path the pack owns and the SHA-1 it should have. Downloads win over overrides.
    fn wanted(&self) -> BTreeMap<String, String> {
        let mut m = self.overrides.clone();
        for f in &self.files {
            m.insert(f.path.clone(), f.sha1.clone());
        }
        m
    }
}

/// Record what a fresh import installed, so later updates can tell your changes from the pack's.
pub fn record(inst: &Instance, spec: &Spec) -> Result<(), CoreError> {
    let game = inst.game_dir();
    let mut files = BTreeMap::new();
    for (p, want) in spec.wanted() {
        // Record what is really on disk, so a later check compares like with like.
        if let Some(h) = disk_sha1(&game.join(&p)) {
            let _ = want;
            files.insert(p, h);
        }
    }
    save_state(
        inst,
        &PackState {
            format: spec.format.clone(),
            name: spec.name.clone(),
            version: spec.version.clone(),
            files,
        },
    )
}

/// Compare the new pack with the old record and the files on disk. Changes nothing.
pub fn plan(inst: &Instance, spec: &Spec) -> Result<Plan, CoreError> {
    let old = load_state(inst).ok_or_else(|| {
        CoreError::Invalid(
            "this instance has no pack record; it was not imported from a pack by kokomc".into(),
        )
    })?;
    let game = inst.game_dir();
    let new = spec.wanted();
    let mut plan = Plan {
        from_version: old.version.clone(),
        to_version: spec.version.clone(),
        ..Plan::default()
    };
    for (p, n) in &new {
        let disk = disk_sha1(&game.join(p));
        match old.files.get(p) {
            None => match disk {
                None => plan.added.push(p.clone()),
                Some(c) if &c == n => plan.unchanged += 1,
                Some(_) => plan
                    .kept
                    .push((p.clone(), "you already have a different file here".into())),
            },
            Some(o) if o == n => plan.unchanged += 1,
            Some(o) => match disk {
                Some(c) if &c == o => plan.changed.push(p.clone()),
                Some(_) => plan.kept.push((p.clone(), "you changed this file".into())),
                None => {
                    let off = game.join(format!("{p}.disabled"));
                    plan.kept.push((
                        p.clone(),
                        if off.exists() {
                            "you disabled this mod".into()
                        } else {
                            "you deleted this file".into()
                        },
                    ));
                }
            },
        }
    }
    for (p, o) in &old.files {
        if new.contains_key(p) {
            continue;
        }
        match disk_sha1(&game.join(p)) {
            Some(c) if &c == o => plan.removed.push(p.clone()),
            Some(_) => plan.kept.push((p.clone(), "you changed this file".into())),
            None => {}
        }
    }
    if let Ok(rd) = fs::read_dir(inst.mods_dir()) {
        for e in rd.flatten() {
            let n = format!("mods/{}", e.file_name().to_string_lossy());
            let base = n.strip_suffix(".disabled").unwrap_or(&n).to_string();
            if e.path().is_file() && !old.files.contains_key(&base) && !new.contains_key(&base) {
                plan.yours.push(n);
            }
        }
        plan.yours.sort();
    }
    Ok(plan)
}

fn extract_some(pack: &Path, game: &Path, want: &BTreeSet<String>) -> Result<(), CoreError> {
    let mut z = zip::ZipArchive::new(fs::File::open(pack)?)
        .map_err(|e| CoreError::Invalid(e.to_string()))?;
    for prefix in ["overrides/", "client-overrides/"] {
        for i in 0..z.len() {
            let mut e = z
                .by_index(i)
                .map_err(|e| CoreError::Invalid(e.to_string()))?;
            let name = e.name().map(|c| c.into_owned()).unwrap_or_default();
            let Some(rel) = name.strip_prefix(prefix) else {
                continue;
            };
            if e.is_dir() || !want.contains(rel) {
                continue;
            }
            let Some(safe) = mrpack::safe_relative(rel) else {
                continue;
            };
            let out = game.join(safe);
            if let Some(p) = out.parent() {
                fs::create_dir_all(p)?;
            }
            let mut f = fs::File::create(&out)?;
            std::io::copy(&mut (&mut e).take(8 * 1024 * 1024 * 1024), &mut f)?;
        }
    }
    Ok(())
}

fn stamp() -> String {
    let t = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    format!("{t}")
}

/// Apply a plan. Backs up what it will replace or remove first. Returns the backup id.
pub async fn apply(
    inst: &mut Instance,
    spec: &Spec,
    plan: &Plan,
    dl: &Downloader,
    on_progress: Option<OnProgress>,
) -> Result<String, CoreError> {
    let old = load_state(inst)
        .ok_or_else(|| CoreError::Invalid("this instance has no pack record".into()))?;
    let game = inst.game_dir();
    let id = stamp();
    let bdir = backups_dir(inst).join(&id);
    for p in plan.changed.iter().chain(plan.removed.iter()) {
        let src = game.join(p);
        if src.is_file() {
            let dst = bdir.join("files").join(p);
            if let Some(d) = dst.parent() {
                fs::create_dir_all(d)?;
            }
            fs::copy(&src, &dst)?;
        }
    }
    fs::create_dir_all(&bdir)?;
    let backup = Backup {
        id: id.clone(),
        from_version: plan.from_version.clone(),
        to_version: plan.to_version.clone(),
        added: plan.added.clone(),
        changed: plan.changed.clone(),
        removed: plan.removed.clone(),
        old_state: old.clone(),
        old_mc: inst.config.mc_version.clone(),
        old_loader: inst.config.loader.clone(),
    };
    fs::write(
        bdir.join("meta.json"),
        serde_json::to_string_pretty(&backup).map_err(|e| CoreError::Config(e.to_string()))?,
    )?;

    let todo: BTreeSet<&String> = plan.added.iter().chain(plan.changed.iter()).collect();
    for p in &plan.removed {
        let _ = fs::remove_file(game.join(p));
    }
    let mut jobs = Vec::new();
    for f in &spec.files {
        if !todo.contains(&f.path) {
            continue;
        }
        let rel = mrpack::safe_relative(&f.path)
            .ok_or_else(|| CoreError::Invalid(format!("unsafe path in pack: {}", f.path)))?;
        if f.urls.is_empty() {
            return Err(CoreError::Invalid(format!(
                "no download url for {}",
                f.path
            )));
        }
        let mut job = Job::new(f.urls[0].clone(), game.join(rel), NetPurpose::ModApis);
        job.urls = f.urls.clone();
        job.size = (f.size > 0).then_some(f.size);
        job.hash = Some(if f.sha512.is_empty() {
            Hash::Sha1(f.sha1.clone())
        } else {
            Hash::Sha512(f.sha512.clone())
        });
        jobs.push(job);
    }
    let dl_paths: BTreeSet<&String> = spec.files.iter().map(|f| &f.path).collect();
    let from_pack: BTreeSet<String> = todo
        .iter()
        .filter(|p| !dl_paths.contains(**p))
        .map(|p| (*p).clone())
        .collect();
    let result = async {
        if !from_pack.is_empty() {
            extract_some(&spec.pack, &game, &from_pack)?;
        }
        dl.run(jobs, on_progress)
            .await
            .map_err(|e| CoreError::Invalid(e.to_string()))
    }
    .await;
    if let Err(e) = result {
        // Put things back so a failed update leaves the instance as it was.
        let _ = restore(inst, &backup);
        return Err(CoreError::Invalid(format!(
            "update failed and was rolled back: {e}"
        )));
    }
    let mut files = old.files.clone();
    for p in &plan.removed {
        files.remove(p);
    }
    for p in todo {
        if let Some(h) = disk_sha1(&game.join(p)) {
            files.insert(p.clone(), h);
        }
    }
    save_state(
        inst,
        &PackState {
            format: spec.format.clone(),
            name: spec.name.clone(),
            version: spec.version.clone(),
            files,
        },
    )?;
    inst.config.mc_version = spec.mc.clone();
    inst.config.loader = spec.loader.clone();
    inst.save()?;
    Ok(id)
}

fn restore(inst: &mut Instance, b: &Backup) -> Result<(), CoreError> {
    let game = inst.game_dir();
    let bdir = backups_dir(inst).join(&b.id);
    for p in &b.added {
        let _ = fs::remove_file(game.join(p));
    }
    for p in b.changed.iter().chain(b.removed.iter()) {
        let src = bdir.join("files").join(p);
        if src.is_file() {
            let dst = game.join(p);
            if let Some(d) = dst.parent() {
                fs::create_dir_all(d)?;
            }
            fs::copy(&src, &dst)?;
        }
    }
    save_state(inst, &b.old_state)?;
    inst.config.mc_version = b.old_mc.clone();
    inst.config.loader = b.old_loader.clone();
    inst.save()
}

/// Backups, newest first.
pub fn backups(inst: &Instance) -> Vec<Backup> {
    let mut v: Vec<Backup> = fs::read_dir(backups_dir(inst))
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            serde_json::from_str(&fs::read_to_string(e.path().join("meta.json")).ok()?).ok()
        })
        .collect();
    v.sort_by(|a, b| b.id.cmp(&a.id));
    v
}

/// Undo an update: the newest one, or the named backup. The backup is kept.
pub fn rollback(inst: &mut Instance, id: Option<&str>) -> Result<Backup, CoreError> {
    let all = backups(inst);
    let b = match id {
        Some(i) => all.into_iter().find(|b| b.id == i),
        None => all.into_iter().next(),
    }
    .ok_or_else(|| CoreError::NotFound("a pack update backup".into()))?;
    restore(inst, &b)?;
    Ok(b)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::instance::InstanceConfig;
    use std::io::Write;

    fn pack(dir: &Path, ver: &str, cfg: &[(&str, &str)]) -> PathBuf {
        let p = dir.join(format!("p{ver}.mrpack"));
        let mut z = zip::ZipWriter::new(fs::File::create(&p).unwrap());
        let o = zip::write::SimpleFileOptions::default();
        z.start_file("modrinth.index.json", o).unwrap();
        z.write_all(
            format!(
                r#"{{"formatVersion":1,"game":"minecraft","versionId":"{ver}","name":"T","files":[],"dependencies":{{"minecraft":"1.20.4"}}}}"#
            )
            .as_bytes(),
        )
        .unwrap();
        for (k, v) in cfg {
            z.start_file(format!("overrides/{k}"), o).unwrap();
            z.write_all(v.as_bytes()).unwrap();
        }
        z.finish().unwrap();
        p
    }

    #[tokio::test]
    async fn update_keeps_your_changes_and_rolls_back() {
        let t = tempfile::tempdir().unwrap();
        let mut inst = Instance::create(
            t.path(),
            InstanceConfig::new("T", "1.20.4", Loader::default()),
        )
        .unwrap();
        let g = inst.game_dir();
        let v1 = Spec::from_mrpack(&pack(
            t.path(),
            "1",
            &[
                ("config/a.toml", "a1"),
                ("config/b.toml", "b1"),
                ("config/c.toml", "c1"),
            ],
        ))
        .unwrap();
        extract_some(&v1.pack, &g, &v1.overrides.keys().cloned().collect()).unwrap();
        record(&inst, &v1).unwrap();
        fs::write(g.join("config/b.toml"), "mine").unwrap();
        fs::create_dir_all(g.join("mods")).unwrap();
        fs::write(g.join("mods/own.jar"), "x").unwrap();
        let v2 = Spec::from_mrpack(&pack(
            t.path(),
            "2",
            &[
                ("config/a.toml", "a2"),
                ("config/b.toml", "b2"),
                ("config/d.toml", "d2"),
            ],
        ))
        .unwrap();
        let plan = plan(&inst, &v2).unwrap();
        assert_eq!(plan.added, ["config/d.toml"]);
        assert_eq!(plan.changed, ["config/a.toml"]);
        assert_eq!(plan.removed, ["config/c.toml"]);
        assert_eq!(plan.kept.len(), 1);
        assert_eq!(plan.kept[0].0, "config/b.toml");
        assert_eq!(plan.yours, ["mods/own.jar"]);
        let dl = Downloader::new(1, "t", crate::settings::NetRules::all()).unwrap();
        apply(&mut inst, &v2, &plan, &dl, None).await.unwrap();
        assert_eq!(fs::read_to_string(g.join("config/a.toml")).unwrap(), "a2");
        assert_eq!(fs::read_to_string(g.join("config/b.toml")).unwrap(), "mine");
        assert!(!g.join("config/c.toml").exists());
        assert!(g.join("config/d.toml").exists());
        rollback(&mut inst, None).unwrap();
        assert_eq!(fs::read_to_string(g.join("config/a.toml")).unwrap(), "a1");
        assert_eq!(fs::read_to_string(g.join("config/c.toml")).unwrap(), "c1");
        assert!(!g.join("config/d.toml").exists());
        assert_eq!(fs::read_to_string(g.join("config/b.toml")).unwrap(), "mine");
        assert_eq!(load_state(&inst).unwrap().version, "1");
    }

    /// A pack update that cannot finish must leave the instance exactly as it was: same files,
    /// same pack record. Half an update is worse than none, because the game then runs a mix of
    /// two pack versions and nothing on disk says so.
    #[tokio::test]
    async fn a_failed_update_leaves_the_instance_as_it_was() {
        let t = tempfile::tempdir().unwrap();
        let mut inst = Instance::create(
            t.path(),
            InstanceConfig::new("T", "1.20.4", Loader::default()),
        )
        .unwrap();
        let g = inst.game_dir();
        let v1 = Spec::from_mrpack(&pack(
            t.path(),
            "1",
            &[("config/a.toml", "a1"), ("config/b.toml", "b1")],
        ))
        .unwrap();
        extract_some(&v1.pack, &g, &v1.overrides.keys().cloned().collect()).unwrap();
        record(&inst, &v1).unwrap();
        // v2 changes a.toml and removes b.toml, and the new file cannot be downloaded: the
        // address is closed, so the download fails rather than the pack being malformed.
        let mut v2 = Spec::from_mrpack(&pack(t.path(), "2", &[("config/b.toml", "b1")])).unwrap();
        v2.files.push(SpecFile {
            path: "mods/unreachable.jar".into(),
            sha1: "0000000000000000000000000000000000000000".into(),
            sha512: String::new(),
            urls: vec!["http://127.0.0.1:1/unreachable.jar".into()],
            size: 0,
        });
        let plan = plan(&inst, &v2).unwrap();
        assert_eq!(plan.added, ["mods/unreachable.jar"]);
        let dl = Downloader::new(1, "t", crate::settings::NetRules::all()).unwrap();
        let err = apply(&mut inst, &v2, &plan, &dl, None).await;
        assert!(err.is_err(), "the update should have failed");
        // Nothing the update would have touched is different, and the pack record still says v1.
        assert!(!g.join("mods/unreachable.jar").exists());
        assert_eq!(fs::read_to_string(g.join("config/a.toml")).unwrap(), "a1");
        assert_eq!(fs::read_to_string(g.join("config/b.toml")).unwrap(), "b1");
        assert_eq!(load_state(&inst).unwrap().version, "1");
    }
}
