//! Modrinth `.mrpack` modpacks: import and export.

use crate::download::{Downloader, Hash, Job, OnProgress};
use crate::instance::{Instance, InstanceConfig, Loader, LoaderKind};
use crate::settings::NetPurpose;
use crate::CoreError;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::io::{Read, Write};
use std::path::{Component, Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Hashes {
    #[serde(default)]
    pub sha1: String,
    #[serde(default)]
    pub sha512: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct FileEnv {
    #[serde(default)]
    pub client: String,
    #[serde(default)]
    pub server: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PackFile {
    pub path: String,
    pub hashes: Hashes,
    #[serde(default)]
    pub env: Option<FileEnv>,
    pub downloads: Vec<String>,
    #[serde(rename = "fileSize", default)]
    pub file_size: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Index {
    #[serde(rename = "formatVersion")]
    pub format_version: u32,
    pub game: String,
    #[serde(rename = "versionId", default)]
    pub version_id: String,
    pub name: String,
    #[serde(default)]
    pub summary: Option<String>,
    pub files: Vec<PackFile>,
    pub dependencies: BTreeMap<String, String>,
}

impl Index {
    pub fn loader(&self) -> Loader {
        for (key, kind) in [
            ("fabric-loader", LoaderKind::Fabric),
            ("quilt-loader", LoaderKind::Quilt),
            ("neoforge", LoaderKind::Neoforge),
            ("forge", LoaderKind::Forge),
        ] {
            if let Some(v) = self.dependencies.get(key) {
                return Loader {
                    kind,
                    version: v.clone(),
                };
            }
        }
        Loader::default()
    }
}

/// A zip that has a CurseForge `manifest.json` and no Modrinth index.
pub fn is_curseforge_pack(path: &Path) -> bool {
    let Ok(f) = fs::File::open(path) else {
        return false;
    };
    let Ok(mut z) = zip::ZipArchive::new(f) else {
        return false;
    };
    let has_manifest = z.by_name("manifest.json").is_ok();
    let has_index = z.by_name("modrinth.index.json").is_ok();
    has_manifest && !has_index
}

/// A relative path that stays inside its folder.
pub fn safe_relative(p: &str) -> Option<PathBuf> {
    let path = Path::new(p);
    if path.is_absolute() || p.contains('\\') {
        return None;
    }
    let mut out = PathBuf::new();
    for c in path.components() {
        match c {
            Component::Normal(s) => out.push(s),
            Component::CurDir => {}
            _ => return None,
        }
    }
    if out.as_os_str().is_empty() {
        None
    } else {
        Some(out)
    }
}

pub fn read_index(pack: &Path) -> Result<Index, CoreError> {
    let f = fs::File::open(pack)?;
    let mut z =
        zip::ZipArchive::new(f).map_err(|e| CoreError::Invalid(format!("not a zip: {e}")))?;
    let mut s = String::new();
    z.by_name("modrinth.index.json")
        .map_err(|_| CoreError::Invalid("no modrinth.index.json in this file".into()))?
        .read_to_string(&mut s)?;
    let idx: Index = serde_json::from_str(&s)
        .map_err(|e| CoreError::Config(format!("modrinth.index.json: {e}")))?;
    if idx.game != "minecraft" {
        return Err(CoreError::Invalid(format!(
            "this pack is for {}, not Minecraft",
            idx.game
        )));
    }
    Ok(idx)
}

/// Upper bound on what one pack may unpack to. Real packs are far below this.
const MAX_UNPACKED: u64 = 8 * 1024 * 1024 * 1024;

pub(crate) fn extract_overrides(pack: &Path, game_dir: &Path) -> Result<usize, CoreError> {
    let mut z = zip::ZipArchive::new(fs::File::open(pack)?)
        .map_err(|e| CoreError::Invalid(e.to_string()))?;
    let mut n = 0;
    let mut total: u64 = 0;
    // `client-overrides` come second so they win over `overrides`.
    for prefix in ["overrides/", "client-overrides/"] {
        for i in 0..z.len() {
            let mut e = z
                .by_index(i)
                .map_err(|e| CoreError::Invalid(e.to_string()))?;
            let name = e.name().map(|c| c.into_owned()).unwrap_or_default();
            let Some(rel) = name.strip_prefix(prefix) else {
                continue;
            };
            if e.is_dir() || rel.is_empty() {
                continue;
            }
            let Some(rel) = safe_relative(rel) else {
                continue;
            };
            let out = game_dir.join(rel);
            if let Some(p) = out.parent() {
                fs::create_dir_all(p)?;
            }
            total = total.saturating_add(e.size());
            if total > MAX_UNPACKED {
                return Err(CoreError::Invalid("pack unpacks to more than 8 GiB".into()));
            }
            let mut f = fs::File::create(&out)?;
            // Trust what is actually read, not the size the header claims.
            let copied = std::io::copy(&mut (&mut e).take(MAX_UNPACKED), &mut f)?;
            if copied >= MAX_UNPACKED {
                return Err(CoreError::Invalid("pack file is too large".into()));
            }
            n += 1;
        }
    }
    Ok(n)
}

/// Create an instance from a `.mrpack`, download the files it lists and unpack its overrides.
pub async fn import(
    pack: &Path,
    instances_root: &Path,
    dl: &Downloader,
    on_progress: Option<OnProgress>,
) -> Result<Instance, CoreError> {
    let idx = read_index(pack)?;
    let mc =
        idx.dependencies.get("minecraft").cloned().ok_or_else(|| {
            CoreError::Invalid("the pack does not name a Minecraft version".into())
        })?;
    let mut cfg = InstanceConfig::new(&idx.name, &mc, idx.loader());
    cfg.notes = idx.summary.clone().unwrap_or_default();
    let inst = Instance::create(instances_root, cfg)?;
    // Named the moment the folder exists, so a caller can stop and clean up exactly this
    // instance and never something that appeared beside it.
    println!("installing as {}", inst.id);
    let game = inst.game_dir();
    extract_overrides(pack, &game)?;
    let mut jobs = Vec::new();
    for f in &idx.files {
        if f.env.as_ref().is_some_and(|e| e.client == "unsupported") {
            continue;
        }
        let Some(rel) = safe_relative(&f.path) else {
            return Err(CoreError::Invalid(format!(
                "unsafe path in pack: {}",
                f.path
            )));
        };
        let mut job = Job::new(
            f.downloads.first().cloned().unwrap_or_default(),
            game.join(rel),
            NetPurpose::ModApis,
        );
        job.urls = f.downloads.clone();
        job.size = if f.file_size > 0 {
            Some(f.file_size)
        } else {
            None
        };
        job.hash = Some(if f.hashes.sha512.is_empty() {
            Hash::Sha1(f.hashes.sha1.clone())
        } else {
            Hash::Sha512(f.hashes.sha512.clone())
        });
        if job.urls.is_empty() {
            return Err(CoreError::Invalid(format!(
                "no download url for {}",
                f.path
            )));
        }
        jobs.push(job);
    }
    dl.run(jobs, on_progress)
        .await
        .map_err(|e| CoreError::Invalid(e.to_string()))?;
    // Remember what the pack installed so a later update can keep your changes.
    if let Ok(spec) = crate::modpack::Spec::from_mrpack(pack) {
        let _ = crate::modpack::record(&inst, &spec);
    }
    Ok(inst)
}

/// Write the instance as a `.mrpack`. Everything goes in as overrides, so the pack works offline
/// and imports into other launchers. Logs, crash reports and caches are left out.
pub fn export(inst: &Instance, out: &Path, version_id: &str) -> Result<(), CoreError> {
    let mut deps = BTreeMap::new();
    deps.insert("minecraft".to_string(), inst.config.mc_version.clone());
    let key = match inst.config.loader.kind {
        LoaderKind::Fabric => Some("fabric-loader"),
        LoaderKind::Quilt => Some("quilt-loader"),
        LoaderKind::Forge => Some("forge"),
        LoaderKind::Neoforge => Some("neoforge"),
        LoaderKind::Vanilla
        | LoaderKind::LegacyFabric
        | LoaderKind::Babric
        | LoaderKind::LiteLoader => None,
    };
    if let Some(k) = key {
        deps.insert(k.to_string(), inst.config.loader.version.clone());
    }
    let idx = Index {
        format_version: 1,
        game: "minecraft".into(),
        version_id: version_id.into(),
        name: inst.config.name.clone(),
        summary: if inst.config.notes.is_empty() {
            None
        } else {
            Some(inst.config.notes.clone())
        },
        files: Vec::new(),
        dependencies: deps,
    };
    let mut z = zip::ZipWriter::new(fs::File::create(out)?);
    let opts = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);
    z.start_file("modrinth.index.json", opts)
        .map_err(|e| CoreError::Invalid(e.to_string()))?;
    z.write_all(
        serde_json::to_string_pretty(&idx)
            .map_err(|e| CoreError::Config(e.to_string()))?
            .as_bytes(),
    )?;
    let game = inst.game_dir();
    for top in [
        "mods",
        "config",
        "resourcepacks",
        "shaderpacks",
        "datapacks",
        "options.txt",
        "servers.dat",
    ] {
        add_tree(&mut z, &game, &game.join(top), opts)?;
    }
    z.finish().map_err(|e| CoreError::Invalid(e.to_string()))?;
    Ok(())
}

fn add_tree(
    z: &mut zip::ZipWriter<fs::File>,
    game: &Path,
    p: &Path,
    opts: zip::write::SimpleFileOptions,
) -> Result<(), CoreError> {
    let Ok(meta) = fs::symlink_metadata(p) else {
        return Ok(());
    };
    if meta.is_dir() {
        let mut entries: Vec<_> = fs::read_dir(p)?.filter_map(|e| e.ok()).collect();
        entries.sort_by_key(|e| e.file_name());
        for e in entries {
            add_tree(z, game, &e.path(), opts)?;
        }
    } else if meta.is_file() {
        let rel = p
            .strip_prefix(game)
            .map_err(|e| CoreError::Invalid(e.to_string()))?;
        let name = format!("overrides/{}", rel.to_string_lossy().replace('\\', "/"));
        z.start_file(name, opts)
            .map_err(|e| CoreError::Invalid(e.to_string()))?;
        z.write_all(&fs::read(p)?)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn overrides_skip_traversal_entries() {
        let t = tempfile::tempdir().unwrap();
        let pack = t.path().join("p.zip");
        let mut w = zip::ZipWriter::new(fs::File::create(&pack).unwrap());
        let o = zip::write::SimpleFileOptions::default();
        w.start_file("overrides/config/a.toml", o).unwrap();
        w.write_all(b"ok").unwrap();
        w.start_file("overrides/../evil.txt", o).unwrap();
        w.write_all(b"no").unwrap();
        w.finish().unwrap();
        let game = t.path().join("game");
        fs::create_dir_all(&game).unwrap();
        let n = extract_overrides(&pack, &game).unwrap();
        assert_eq!(n, 1);
        assert!(game.join("config/a.toml").is_file());
        assert!(!t.path().join("evil.txt").exists());
        assert!(!game.join("evil.txt").exists());
    }

    #[test]
    fn path_safety() {
        assert!(safe_relative("mods/a.jar").is_some());
        assert!(safe_relative("../x").is_none());
        assert!(safe_relative("/etc/passwd").is_none());
        assert!(safe_relative("mods/../../x").is_none());
        assert!(safe_relative("a\\b").is_none());
        assert!(safe_relative("").is_none());
    }

    fn pack(path: &Path, index: &str, extra: &[(&str, &str)]) {
        let mut z = zip::ZipWriter::new(fs::File::create(path).unwrap());
        let o = zip::write::SimpleFileOptions::default();
        z.start_file("modrinth.index.json", o).unwrap();
        z.write_all(index.as_bytes()).unwrap();
        for (n, d) in extra {
            z.start_file(*n, o).unwrap();
            z.write_all(d.as_bytes()).unwrap();
        }
        z.finish().unwrap();
    }

    const INDEX: &str = r#"{"formatVersion":1,"game":"minecraft","versionId":"1.0","name":"My Pack","summary":"fun","files":[],
        "dependencies":{"minecraft":"1.21.4","fabric-loader":"0.16.9"}}"#;

    #[tokio::test]
    async fn imports_overrides_and_picks_the_loader() {
        let d = tempfile::tempdir().unwrap();
        let p = d.path().join("p.mrpack");
        pack(
            &p,
            INDEX,
            &[
                ("overrides/config/a.toml", "a=1"),
                ("client-overrides/config/a.toml", "a=2"),
                ("overrides/../evil.txt", "x"),
                ("overrides/options.txt", "o"),
            ],
        );
        let dl = Downloader::new(1, "t", crate::settings::NetRules::all()).unwrap();
        let inst = import(&p, &d.path().join("instances"), &dl, None)
            .await
            .unwrap();
        assert_eq!(
            inst.config.loader,
            Loader {
                kind: LoaderKind::Fabric,
                version: "0.16.9".into()
            }
        );
        assert_eq!(inst.config.mc_version, "1.21.4");
        assert_eq!(
            fs::read_to_string(inst.game_dir().join("config/a.toml")).unwrap(),
            "a=2"
        );
        assert!(inst.game_dir().join("options.txt").exists());
        assert!(!d.path().join("instances/my-pack/evil.txt").exists());
    }

    #[test]
    fn rejects_non_minecraft_and_missing_index() {
        let d = tempfile::tempdir().unwrap();
        let p = d.path().join("p.mrpack");
        pack(
            &p,
            &INDEX.replace("\"minecraft\",\"versionId\"", "\"other\",\"versionId\""),
            &[],
        );
        assert!(read_index(&p).is_err());
        fs::write(d.path().join("z.zip"), b"nope").unwrap();
        assert!(read_index(&d.path().join("z.zip")).is_err());
    }

    #[tokio::test]
    async fn export_then_import_roundtrips() {
        let d = tempfile::tempdir().unwrap();
        let root = d.path().join("i");
        let mut cfg = InstanceConfig::new(
            "Round",
            "1.21.4",
            Loader {
                kind: LoaderKind::Quilt,
                version: "0.27".into(),
            },
        );
        cfg.notes = "notes".into();
        let inst = Instance::create(&root, cfg).unwrap();
        fs::create_dir_all(inst.mods_dir()).unwrap();
        fs::write(inst.mods_dir().join("m.jar"), b"jar").unwrap();
        fs::create_dir_all(inst.game_dir().join("logs")).unwrap();
        fs::write(inst.game_dir().join("logs/latest.log"), b"log").unwrap();
        let out = d.path().join("out.mrpack");
        export(&inst, &out, "1").unwrap();
        let dl = Downloader::new(1, "t", crate::settings::NetRules::all()).unwrap();
        let back = import(&out, &d.path().join("i2"), &dl, None).await.unwrap();
        assert_eq!(back.config.loader.kind, LoaderKind::Quilt);
        assert_eq!(fs::read(back.mods_dir().join("m.jar")).unwrap(), b"jar");
        assert!(!back.game_dir().join("logs").exists());
        assert_eq!(back.config.notes, "notes");
    }
}
