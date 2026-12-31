//! Importing ATLauncher packs.
//!
//! ATLauncher has no pack file: a pack version is a remote `Configs.json` (game version, loader,
//! files) plus an optional `Configs.zip` of configs, both under its CDN. The public API names the
//! versions; none of it needs a key.

use crate::download::{Downloader, Hash, Job, OnProgress};
use crate::instance::{Instance, InstanceConfig, Loader, LoaderKind};
use crate::settings::NetPurpose;
use crate::CoreError;
use std::path::Path;

/// The public API, which names a pack's versions.
pub const API: &str = "https://api.atlauncher.com/v1";
/// Where the manifests, configs and files live.
pub const CDN: &str = "https://download.nodecdn.net/containers/atl";

/// One published version of a pack.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Version {
    pub version: String,
    pub minecraft: String,
    pub published: i64,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Pack {
    pub name: String,
    pub safe_name: String,
    pub versions: Vec<Version>,
}

/// One file a version asks for.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct File {
    pub name: String,
    pub version: String,
    pub file: String,
    pub url: String,
    /// "server" (relative to the CDN), "direct" (a full URL), or "browser" (cannot be fetched).
    pub download: String,
    pub md5: String,
    pub size: u64,
    pub kind: String,
    /// Server-only files say `client: false`: they must not land in a client instance.
    pub client: Option<bool>,
    /// Loader libraries are installed by the loader, not copied into mods.
    pub library: bool,
    /// Where an "extract" entry unpacks, relative to the game folder.
    pub extract_folder: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Configs {
    pub size: u64,
    pub sha1: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Config {
    pub version: String,
    pub minecraft: String,
    /// The loader, when the manifest names one (`{"type":"forge","metadata":{"version":..}}`).
    pub loader: Option<Loader>,
    pub mods: Vec<File>,
    pub configs: Option<Configs>,
    /// Paths the pack says must not be there after the install.
    pub deletes: Vec<String>,
}

/// "atl:SkyFactory4" or "atl:SkyFactory4:4.0.1".
pub fn parse_ref(s: &str) -> Option<(String, Option<String>)> {
    let rest = s
        .strip_prefix("atl:")
        .or_else(|| s.strip_prefix("atlauncher:"))?;
    let (pack, version) = match rest.split_once(':') {
        Some((a, b)) => (a, Some(b.to_string())),
        None => (rest, None),
    };
    if pack.is_empty() {
        return None;
    }
    Some((pack.to_string(), version.filter(|v| !v.is_empty())))
}

pub fn parse_pack(json: &str) -> Result<Pack, CoreError> {
    let v: serde_json::Value =
        serde_json::from_str(json).map_err(|e| CoreError::Config(format!("atlauncher: {e}")))?;
    if v["error"].as_bool().unwrap_or(false) {
        return Err(CoreError::NotFound(
            "that ATLauncher has no pack by that name".into(),
        ));
    }
    let d = &v["data"];
    let pack = Pack {
        name: d["name"].as_str().unwrap_or_default().to_string(),
        safe_name: d["safeName"].as_str().unwrap_or_default().to_string(),
        versions: d["versions"]
            .as_array()
            .map(|a| {
                a.iter()
                    .map(|x| Version {
                        version: x["version"].as_str().unwrap_or_default().to_string(),
                        minecraft: x["minecraft"].as_str().unwrap_or_default().to_string(),
                        published: x["published"].as_i64().unwrap_or(0),
                    })
                    .collect()
            })
            .unwrap_or_default(),
    };
    if pack.name.is_empty() || pack.versions.is_empty() {
        return Err(CoreError::NotFound(
            "that ATLauncher pack has no published versions".into(),
        ));
    }
    Ok(pack)
}

pub fn parse_config(json: &str) -> Result<Config, CoreError> {
    let v: serde_json::Value =
        serde_json::from_str(json).map_err(|e| CoreError::Config(format!("configs.json: {e}")))?;
    let c = Config {
        version: v["version"].as_str().unwrap_or_default().to_string(),
        minecraft: v["minecraft"].as_str().unwrap_or_default().to_string(),
        loader: {
            let kind = match v["loader"]["type"].as_str().unwrap_or_default() {
                "forge" => Some(LoaderKind::Forge),
                "neoforge" => Some(LoaderKind::Neoforge),
                "fabric" => Some(LoaderKind::Fabric),
                "quilt" => Some(LoaderKind::Quilt),
                _ => None,
            };
            kind.map(|kind| Loader {
                kind,
                version: v["loader"]["metadata"]["version"]
                    .as_str()
                    .unwrap_or_default()
                    .to_string(),
            })
        },
        mods: v["mods"]
            .as_array()
            .map(|a| {
                a.iter()
                    .map(|m| File {
                        name: m["name"].as_str().unwrap_or_default().to_string(),
                        version: m["version"].as_str().unwrap_or_default().to_string(),
                        file: m["file"].as_str().unwrap_or_default().to_string(),
                        url: m["url"].as_str().unwrap_or_default().to_string(),
                        download: m["download"].as_str().unwrap_or("server").to_string(),
                        md5: m["md5"].as_str().unwrap_or_default().to_string(),
                        size: m["filesize"].as_u64().unwrap_or(0),
                        kind: m["type"].as_str().unwrap_or_default().to_string(),
                        client: m["client"].as_bool(),
                        library: m["library"].as_bool().unwrap_or(false),
                        extract_folder: m["extractFolder"]
                            .as_str()
                            .unwrap_or_default()
                            .trim_start_matches('/')
                            .to_string(),
                    })
                    .collect()
            })
            .unwrap_or_default(),
        deletes: v["deletes"]
            .as_array()
            .map(|a| {
                a.iter()
                    .filter_map(|d| match d {
                        serde_json::Value::String(s) => Some(s.clone()),
                        other => other["file"]
                            .as_str()
                            .or_else(|| other["path"].as_str())
                            .map(str::to_string),
                    })
                    .collect()
            })
            .unwrap_or_default(),
        configs: v["configs"].as_object().map(|_| Configs {
            size: v["configs"]["filesize"].as_u64().unwrap_or(0),
            sha1: v["configs"]["sha1"]
                .as_str()
                .unwrap_or_default()
                .to_string(),
        }),
    };
    if c.minecraft.is_empty() {
        return Err(CoreError::Invalid(
            "that version does not name a Minecraft version".into(),
        ));
    }
    Ok(c)
}

/// The loader a version names, from the file that is the loader itself (`type` is forge, neoforge,
/// fabric or quilt). ATLauncher has no separate loader field on older packs.
pub fn loader_of(c: &Config) -> Loader {
    if let Some(l) = &c.loader {
        return l.clone();
    }
    for f in &c.mods {
        let kind = match f.kind.to_ascii_lowercase().as_str() {
            "forge" => LoaderKind::Forge,
            "neoforge" => LoaderKind::Neoforge,
            "fabric" => LoaderKind::Fabric,
            "quilt" => LoaderKind::Quilt,
            _ => continue,
        };
        return Loader {
            kind,
            version: f.version.clone(),
        };
    }
    Loader::default()
}

/// Which version to install: the one asked for, else the newest published one.
pub fn pick_version(pack: &Pack, wanted: Option<&str>) -> Result<Version, CoreError> {
    if let Some(w) = wanted {
        return pack
            .versions
            .iter()
            .find(|v| v.version == w)
            .cloned()
            .ok_or_else(|| CoreError::NotFound(format!("{} has no version {w}", pack.name)));
    }
    pack.versions
        .iter()
        .max_by_key(|v| v.published)
        .cloned()
        .ok_or_else(|| CoreError::NotFound(format!("{} has no published version", pack.name)))
}

/// The URL a file is fetched from: "server" entries are relative to the CDN, "direct" ones are
/// already whole. "browser" ones cannot be fetched at all and are reported instead.
pub fn file_url(f: &File) -> Option<String> {
    match f.download.as_str() {
        "browser" => None,
        "direct" => Some(f.url.clone()),
        _ => Some(format!("{CDN}/{}", f.url.trim_start_matches('/'))),
    }
}

/// What an import leaves behind.
pub struct Imported {
    pub inst: Instance,
    /// Files the pack asks for that were not installed, and why.
    pub skipped: Vec<String>,
    /// How many files the pack's own `deletes` list removed.
    pub deleted: usize,
    pub warning: Option<String>,
}

fn is_loader_entry(f: &File) -> bool {
    matches!(
        f.kind.to_ascii_lowercase().as_str(),
        "forge" | "neoforge" | "fabric" | "quilt"
    )
}

/// A file name safe to write: no separators, nothing that climbs out of the folder it is in.
fn safe_file_name(name: &str) -> String {
    let base = std::path::Path::new(name)
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| "file".to_string());
    let cleaned: String = base
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_' | '+') {
                c
            } else {
                '_'
            }
        })
        .collect();
    if cleaned.is_empty() {
        "file".to_string()
    } else {
        cleaned
    }
}

/// Unpacks a Configs.zip over the game folder. Its entries sit at the root, unlike a .mrpack's
/// overrides, and every path goes through the same "cannot climb out" check.
fn extract_root(zip_path: &Path, game: &Path) -> Result<usize, CoreError> {
    use std::fs;
    let mut z = zip::ZipArchive::new(fs::File::open(zip_path)?)
        .map_err(|e| CoreError::Invalid(e.to_string()))?;
    let mut n = 0;
    let mut total: u64 = 0;
    for i in 0..z.len() {
        let mut e = z
            .by_index(i)
            .map_err(|e| CoreError::Invalid(e.to_string()))?;
        let name = e.name().map(|c| c.into_owned()).unwrap_or_default();
        if e.is_dir() || name.is_empty() {
            continue;
        }
        let Some(rel) = crate::mrpack::safe_relative(&name) else {
            continue;
        };
        let out = game.join(rel);
        if let Some(p) = out.parent() {
            fs::create_dir_all(p)?;
        }
        total = total.saturating_add(e.size());
        if total > 8 * 1024 * 1024 * 1024 {
            return Err(CoreError::Invalid(
                "the configs unpack to more than 8 GiB".into(),
            ));
        }
        let mut f = fs::File::create(&out)?;
        std::io::copy(&mut e, &mut f)?;
        n += 1;
    }
    Ok(n)
}

/// Installs an ATLauncher pack version as its own instance.
pub async fn import(
    dl: &Downloader,
    instances_root: &Path,
    api: &str,
    cdn: &str,
    pack: &str,
    version: Option<&str>,
    on_progress: Option<OnProgress>,
) -> Result<Imported, CoreError> {
    let api = api.trim_end_matches('/');
    let cdn = cdn.trim_end_matches('/');
    let pack_json = dl
        .get_text(&format!("{api}/pack/{pack}"), NetPurpose::ModApis)
        .await
        .map_err(|e| CoreError::Invalid(format!("could not reach {api}: {e}")))?;
    let p = parse_pack(&pack_json)?;
    let v = pick_version(&p, version)?;
    let cfg_json = dl
        .get_text(
            &format!(
                "{cdn}/packs/{}/versions/{}/Configs.json",
                p.safe_name, v.version
            ),
            NetPurpose::ModApis,
        )
        .await
        .map_err(|e| CoreError::Invalid(format!("could not read {pack} {}: {e}", v.version)))?;
    let c = parse_config(&cfg_json)?;
    let loader = loader_of(&c);
    let mut cfg = InstanceConfig::new(&p.name, &c.minecraft, loader.clone());
    cfg.pack_source = format!("ATLauncher {} {}", p.safe_name, v.version);
    cfg.notes = format!("ATLauncher {} {}", p.safe_name, v.version);
    let inst = Instance::create(instances_root, cfg)?;
    let game = inst.game_dir();
    std::fs::create_dir_all(game.join("mods"))?;
    let mut jobs = Vec::new();
    let mut skipped = Vec::new();
    // Where a non-mod file lands, so an "extract" entry never sits in mods/ as a jar the game
    // tries to load, which is a crash with no explanation.
    let mut extract_jobs: Vec<(std::path::PathBuf, std::path::PathBuf)> = Vec::new();
    for f in &c.mods {
        if is_loader_entry(f) || f.library {
            continue;
        }
        if f.client == Some(false) {
            skipped.push(format!("{} {} (server only)", f.name, f.version));
            continue;
        }
        let Some(url) = file_url(f) else {
            skipped.push(format!("{} {} (browser only)", f.name, f.version));
            continue;
        };
        let name = if f.file.is_empty() { &f.name } else { &f.file };
        let is_extract = f.kind.eq_ignore_ascii_case("extract");
        let dest = if is_extract {
            game.join(".atlauncher-extract").join(safe_file_name(name))
        } else {
            game.join("mods").join(safe_file_name(name))
        };
        let mut job = Job::new(url, &dest, NetPurpose::ModApis);
        if f.size > 0 {
            job.size = Some(f.size);
        }
        if !f.md5.is_empty() {
            job.hash = Some(Hash::Md5(f.md5.clone()));
        }
        if is_extract {
            let into = if f.extract_folder.is_empty() {
                game.to_path_buf()
            } else {
                game.join(&f.extract_folder)
            };
            extract_jobs.push((dest.clone(), into));
        }
        jobs.push(job);
    }
    let cfg_zip = game.join(".atlauncher-configs.zip");
    if let Some(cfgs) = &c.configs {
        let mut job = Job::new(
            format!(
                "{cdn}/packs/{}/versions/{}/Configs.zip",
                p.safe_name, v.version
            ),
            &cfg_zip,
            NetPurpose::ModApis,
        );
        if cfgs.size > 0 {
            job.size = Some(cfgs.size);
        }
        if !cfgs.sha1.is_empty() {
            job.hash = Some(Hash::Sha1(cfgs.sha1.clone()));
        }
        jobs.push(job);
    }
    dl.run(jobs, on_progress)
        .await
        .map_err(|e| CoreError::Invalid(e.to_string()))?;
    if cfg_zip.exists() {
        extract_root(&cfg_zip, &game)?;
        let _ = std::fs::remove_file(&cfg_zip);
    }
    for (zip_path, into) in extract_jobs {
        if zip_path.exists() {
            std::fs::create_dir_all(&into)?;
            extract_root(&zip_path, &into)?;
            let _ = std::fs::remove_file(&zip_path);
        }
    }
    // The pack's own deletes: files its author knows must not be there after the install.
    let mut deleted = 0;
    for d in &c.deletes {
        let Some(rel) = crate::mrpack::safe_relative(d) else {
            continue;
        };
        let p = game.join(rel);
        let gone = if p.is_file() {
            std::fs::remove_file(&p)
        } else if p.is_dir() {
            std::fs::remove_dir_all(&p)
        } else {
            continue;
        };
        if gone.is_ok() {
            deleted += 1;
        }
    }

    let warning = if matches!(loader.kind, LoaderKind::Vanilla) {
        Some(
            "this version names no loader, so the instance is vanilla and its mods will not load until you set one."
                .to_string(),
        )
    } else {
        None
    };
    Ok(Imported {
        inst,
        skipped,
        deleted,
        warning,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    // Saved from api.atlauncher.com and download.nodecdn.net on 2026-12-15, trimmed.
    const PACK: &str = r#"{"error":false,"code":200,"message":null,"data":{"name":"Sky Factory 4","safeName":"SkyFactory4","type":"public","versions":[{"version":"4.0.1","minecraft":"1.12.2","published":1555375312},{"version":"4.2.0","minecraft":"1.12.2","published":1600000000}]}}"#;
    const CONFIG: &str = r#"{"version":"4.2.0","minecraft":"1.12.2","loader":null,
        "configs":{"filesize":19662366,"sha1":"f534e04e9c374301fd63e6238fdae9841f3b9714"},
        "mods":[
          {"name":"Minecraft Forge","version":"14.23.5.2831","url":"packs/SkyFactory4/files/4.2.0/forge-1.12.2-14.23.5.2831-universal.jar","file":"forge-1.12.2-14.23.5.2831-universal.jar","download":"server","md5":"1e553f2f2ecac7c7f24dfc9fb5995afe","filesize":5031219,"type":"forge"},
          {"name":"A mod","version":"1.0","url":"packs/SkyFactory4/files/4.2.0/amod-1.0.jar","file":"amod-1.0.jar","download":"server","md5":"","filesize":1234,"type":"mods"},
          {"name":"Browser only","version":"2.0","url":"https://example.invalid/x.jar","file":"x.jar","download":"browser","md5":"","filesize":1,"type":"mods"}]}"#;

    #[test]
    fn a_ref_names_a_pack_and_maybe_a_version() {
        assert_eq!(
            parse_ref("atl:SkyFactory4"),
            Some(("SkyFactory4".into(), None))
        );
        assert_eq!(
            parse_ref("atl:SkyFactory4:4.2.0"),
            Some(("SkyFactory4".into(), Some("4.2.0".into())))
        );
        assert_eq!(
            parse_ref("atlauncher:SkyFactory4"),
            Some(("SkyFactory4".into(), None))
        );
        assert_eq!(parse_ref("atl:"), None);
        assert_eq!(parse_ref("technic:hexxit"), None);
    }

    #[test]
    fn a_pack_lists_its_versions() {
        let p = parse_pack(PACK).unwrap();
        assert_eq!(p.safe_name, "SkyFactory4");
        assert_eq!(p.versions.len(), 2);
        assert_eq!(pick_version(&p, None).unwrap().version, "4.2.0");
        assert_eq!(pick_version(&p, Some("4.0.1")).unwrap().minecraft, "1.12.2");
        assert!(pick_version(&p, Some("9.9.9")).is_err());
    }

    #[test]
    fn an_api_error_is_not_a_pack() {
        assert!(parse_pack(r#"{"error":true,"message":"not found"}"#).is_err());
    }

    #[test]
    fn a_config_names_its_files_and_configs_zip() {
        let c = parse_config(CONFIG).unwrap();
        assert_eq!(c.minecraft, "1.12.2");
        assert_eq!(c.mods.len(), 3);
        assert_eq!(c.configs.as_ref().unwrap().size, 19662366);
        assert!(c.configs.unwrap().sha1.starts_with("f534"));
    }

    #[test]
    fn the_loader_is_the_file_that_is_the_loader() {
        let c = parse_config(CONFIG).unwrap();
        assert_eq!(loader_of(&c).kind, LoaderKind::Forge);
    }

    #[test]
    fn a_manifest_that_names_its_loader_is_believed() {
        // What SkyFactory4 4.2.4 really returns.
        let json = r#"{"version":"4.2.4","minecraft":"1.12.2",
            "loader":{"type":"forge","metadata":{"minecraft":"1.12.2","version":"14.23.5.2860"}},
            "mods":[]}"#;
        let c = parse_config(json).unwrap();
        let l = loader_of(&c);
        assert_eq!(l.kind, LoaderKind::Forge);
        assert_eq!(l.version, "14.23.5.2860");
    }

    #[test]
    fn a_server_only_file_is_not_part_of_a_client_install() {
        let json = r#"{"version":"1","minecraft":"1.12.2","mods":[
            {"name":"Configs for servers","version":"1","url":"packs/x/Configs.zip","file":"Configs.zip","download":"server","md5":"","filesize":273,"type":"extract","extractFolder":"/","client":false,"library":false},
            {"name":"A mod","version":"1","url":"packs/x/a.jar","file":"a.jar","download":"server","md5":"","filesize":1,"type":"mods","client":true,"library":false}]}"#;
        let c = parse_config(json).unwrap();
        assert_eq!(c.mods[0].client, Some(false));
        assert_eq!(c.mods[0].extract_folder, "");
        assert_eq!(c.mods[1].client, Some(true));
    }

    #[test]
    fn a_deletes_list_is_read_in_either_shape() {
        let json = r#"{"version":"1","minecraft":"1.12.2","mods":[],
            "deletes":["mods/old.jar",{"file":"config/old.cfg"}]}"#;
        let c = parse_config(json).unwrap();
        assert_eq!(c.deletes, vec!["mods/old.jar", "config/old.cfg"]);
    }

    #[test]
    fn a_server_file_is_fetched_from_the_cdn_and_a_browser_file_is_not_fetched() {
        let c = parse_config(CONFIG).unwrap();
        assert_eq!(
            file_url(&c.mods[0]).unwrap(),
            "https://download.nodecdn.net/containers/atl/packs/SkyFactory4/files/4.2.0/forge-1.12.2-14.23.5.2831-universal.jar"
        );
        assert_eq!(file_url(&c.mods[2]), None);
    }
}
