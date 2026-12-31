//! FTB modpacks through the public modpacks.ch API (no key needed).
//!
//! A pack version lists every file with its URL and SHA-1, so FTB packs fit the same update,
//! diff and rollback code as Modrinth packs (`modpack.rs`). Files with no download URL are
//! reported, not guessed.

use crate::download::{Downloader, Hash, Job, OnProgress};
use crate::instance::{Instance, InstanceConfig, Loader, LoaderKind};
use crate::modpack::{self, Spec, SpecFile};
use crate::settings::NetPurpose;
use crate::CoreError;
use serde::Deserialize;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

const API: &str = "https://api.modpacks.ch/public/modpack";

#[derive(Deserialize)]
struct PackInfo {
    name: String,
    #[serde(default)]
    versions: Vec<VerInfo>,
}
#[derive(Deserialize)]
struct VerInfo {
    id: u64,
    #[serde(rename = "type", default)]
    kind: String,
}
#[derive(Deserialize)]
struct Version {
    name: String,
    #[serde(default)]
    targets: Vec<Target>,
    #[serde(default)]
    files: Vec<FileInfo>,
}
#[derive(Deserialize)]
struct Target {
    name: String,
    version: String,
    #[serde(rename = "type")]
    kind: String,
}
#[derive(Deserialize)]
struct FileInfo {
    path: String,
    name: String,
    #[serde(default)]
    url: String,
    #[serde(default)]
    mirrors: Vec<String>,
    #[serde(default)]
    sha1: String,
    #[serde(default)]
    size: u64,
    #[serde(default)]
    serveronly: bool,
}

/// What `fetch` returns: the pack in update-ready form, plus files that cannot be downloaded.
pub struct Fetched {
    pub spec: Spec,
    pub no_url: Vec<String>,
}

/// Turn the two API answers into a `Spec`. Pure, so it is unit tested without the network.
pub fn parse(pack_json: &str, version_json: &str) -> Result<Fetched, CoreError> {
    let p: PackInfo =
        serde_json::from_str(pack_json).map_err(|e| CoreError::Config(format!("FTB pack: {e}")))?;
    let v: Version = serde_json::from_str(version_json)
        .map_err(|e| CoreError::Config(format!("FTB version: {e}")))?;
    let mc = v
        .targets
        .iter()
        .find(|t| t.kind == "game" && t.name == "minecraft")
        .map(|t| t.version.clone())
        .ok_or_else(|| {
            CoreError::Invalid("the FTB pack does not name a Minecraft version".into())
        })?;
    let mut loader = Loader::default();
    for t in v.targets.iter().filter(|t| t.kind == "modloader") {
        let kind = match t.name.as_str() {
            "forge" => LoaderKind::Forge,
            "neoforge" => LoaderKind::Neoforge,
            "fabric" => LoaderKind::Fabric,
            "quilt" => LoaderKind::Quilt,
            _ => continue,
        };
        loader = Loader {
            kind,
            version: t.version.clone(),
        };
    }
    let mut files = Vec::new();
    let mut no_url = Vec::new();
    let mut seen = BTreeMap::new();
    for f in v.files.iter().filter(|f| !f.serveronly) {
        let dir = f.path.trim_start_matches("./").trim_matches('/');
        let rel = if dir.is_empty() {
            f.name.clone()
        } else {
            format!("{dir}/{}", f.name)
        };
        if crate::mrpack::safe_relative(&rel).is_none() {
            return Err(CoreError::Invalid(format!("unsafe path in pack: {rel}")));
        }
        if f.url.is_empty() {
            no_url.push(rel);
            continue;
        }
        if seen.insert(rel.clone(), ()).is_some() {
            continue;
        }
        let mut urls = vec![f.url.clone()];
        urls.extend(f.mirrors.iter().cloned());
        files.push(SpecFile {
            path: rel,
            sha1: f.sha1.clone(),
            sha512: String::new(),
            urls,
            size: f.size,
        });
    }
    Ok(Fetched {
        spec: Spec {
            format: "ftb".into(),
            name: p.name,
            version: v.name,
            mc,
            loader,
            files,
            overrides: BTreeMap::new(),
            pack: PathBuf::new(),
        },
        no_url,
    })
}

/// Fetch a pack version from the API. `version` None means the newest release.
pub async fn fetch(dl: &Downloader, id: u64, version: Option<u64>) -> Result<Fetched, CoreError> {
    let get = |u: String| async move {
        dl.get_text(&u, NetPurpose::ModApis)
            .await
            .map_err(|e| CoreError::Invalid(e.to_string()))
    };
    let pack = get(format!("{API}/{id}")).await?;
    let info: PackInfo =
        serde_json::from_str(&pack).map_err(|e| CoreError::Config(format!("FTB pack: {e}")))?;
    let vid = match version {
        Some(v) => v,
        None => info
            .versions
            .iter()
            .rfind(|v| v.kind == "release")
            .or(info.versions.last())
            .map(|v| v.id)
            .ok_or_else(|| CoreError::Invalid("this FTB pack has no versions".into()))?,
    };
    let ver = get(format!("{API}/{id}/{vid}")).await?;
    parse(&pack, &ver)
}

/// Search FTB packs by name. Each hit is shaped like a Modrinth search hit (slug `ftb:ID`) so a
/// window can list both together. Packs whose details cannot be read are skipped.
pub async fn search(
    dl: &Downloader,
    term: &str,
    limit: usize,
) -> Result<Vec<serde_json::Value>, CoreError> {
    let get = |u: String| async move {
        dl.get_text(&u, NetPurpose::ModApis)
            .await
            .map_err(|e| CoreError::Invalid(e.to_string()))
    };
    let q = crate::util::urlenc(term.trim());
    let found = get(format!("{API}/search/{limit}?term={q}")).await?;
    let v: serde_json::Value =
        serde_json::from_str(&found).map_err(|e| CoreError::Config(format!("FTB search: {e}")))?;
    let ids: Vec<u64> = v["packs"]
        .as_array()
        .map(|a| a.iter().filter_map(|x| x.as_u64()).collect())
        .unwrap_or_default();
    let mut out = Vec::new();
    for id in ids.into_iter().take(limit) {
        let Ok(body) = get(format!("{API}/{id}")).await else {
            continue;
        };
        let Ok(p) = serde_json::from_str::<serde_json::Value>(&body) else {
            continue;
        };
        let name = p["name"].as_str().unwrap_or("").trim();
        if name.is_empty() || p["status"].as_str() == Some("error") {
            continue;
        }
        out.push(serde_json::json!({
            "slug": format!("ftb:{id}"),
            "title": format!("{name} (FTB)"),
            "description": p["synopsis"].as_str().unwrap_or(""),
            "downloads": p["installs"].as_u64().unwrap_or(0),
        }));
    }
    Ok(out)
}

/// `ftb:19` or `ftb:19:97` (pack id, optional version id).
pub fn parse_ref(s: &str) -> Option<(u64, Option<u64>)> {
    let rest = s.strip_prefix("ftb:")?;
    let mut it = rest.split(':');
    let id = it.next()?.parse().ok()?;
    let v = match it.next() {
        Some(x) => Some(x.parse().ok()?),
        None => None,
    };
    Some((id, v))
}

/// Create an instance from an FTB pack and download its files.
pub async fn import(
    dl: &Downloader,
    instances_root: &Path,
    id: u64,
    version: Option<u64>,
    on_progress: Option<OnProgress>,
) -> Result<(Instance, Vec<String>), CoreError> {
    let f = fetch(dl, id, version).await?;
    let cfg = InstanceConfig::new(&f.spec.name, &f.spec.mc, f.spec.loader.clone());
    let inst = Instance::create(instances_root, cfg)?;
    // Named the moment the folder exists, so a caller can stop and clean up exactly this
    // instance and never something that appeared beside it.
    println!("installing as {}", inst.id);
    let game = inst.game_dir();
    let jobs: Vec<Job> = f
        .spec
        .files
        .iter()
        .map(|s| {
            let mut j = Job::new(s.urls[0].clone(), game.join(&s.path), NetPurpose::ModApis);
            j.urls = s.urls.clone();
            j.size = (s.size > 0).then_some(s.size);
            if !s.sha1.is_empty() {
                j.hash = Some(Hash::Sha1(s.sha1.clone()));
            }
            j
        })
        .collect();
    dl.run(jobs, on_progress)
        .await
        .map_err(|e| CoreError::Invalid(e.to_string()))?;
    modpack::record(&inst, &f.spec)?;
    Ok((inst, f.no_url))
}

#[cfg(test)]
mod tests {
    use super::*;

    const PACK: &str = r#"{"name":"FTB Test","versions":[{"id":5,"name":"1.0","type":"beta"},{"id":7,"name":"1.1","type":"release"}]}"#;
    const VER: &str = r#"{"name":"1.1","targets":[
      {"version":"10.13.4.1614","id":27,"name":"forge","type":"modloader"},
      {"version":"1.7.10","id":12,"name":"minecraft","type":"game"},
      {"version":"8","id":-1,"name":"java","type":"runtime"}],
     "files":[
      {"version":"1","path":"./mods","url":"https://x/a.jar","mirrors":["https://y/a.jar"],"sha1":"aa","size":3,"serveronly":false,"name":"a.jar","type":"mod"},
      {"version":"1","path":"./config","url":"","sha1":"bb","size":3,"name":"b.cfg","type":"config"},
      {"version":"1","path":"./mods","url":"https://x/s.jar","sha1":"cc","size":3,"serveronly":true,"name":"s.jar","type":"mod"}]}"#;

    #[test]
    fn parses_a_pack_version() {
        let f = parse(PACK, VER).unwrap();
        assert_eq!(f.spec.mc, "1.7.10");
        assert_eq!(f.spec.loader.kind, LoaderKind::Forge);
        assert_eq!(f.spec.loader.version, "10.13.4.1614");
        assert_eq!(f.spec.files.len(), 1);
        assert_eq!(f.spec.files[0].path, "mods/a.jar");
        assert_eq!(f.spec.files[0].urls.len(), 2);
        assert_eq!(f.no_url, ["config/b.cfg"]);
    }

    #[test]
    fn refs() {
        assert_eq!(parse_ref("ftb:19"), Some((19, None)));
        assert_eq!(parse_ref("ftb:19:97"), Some((19, Some(97))));
        assert_eq!(parse_ref("ftb:x"), None);
        assert_eq!(parse_ref("19"), None);
    }
}
