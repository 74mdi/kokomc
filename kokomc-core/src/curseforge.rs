//! CurseForge API v1: mod search, dependency planning and modpack import.
//! Needs the user's own API key (settings or `KOKOMC_CURSEFORGE_KEY`). Live calls are untested until a key is available;
//! the parsers are tested against recorded-shape fixtures.

use crate::download::{Downloader, Hash, Job, OnProgress};
use crate::instance::{Instance, InstanceConfig, Loader, LoaderKind};
use crate::modrinth::Planned;
use crate::settings::NetPurpose;
use crate::util::urlenc;
use crate::CoreError;
use serde::Deserialize;
use std::collections::BTreeSet;
use std::path::Path;

pub const API: &str = "https://api.curseforge.com/v1";
/// CurseForge's id for Minecraft.
pub const GAME_ID: u32 = 432;
/// Class id of the "Mods" category.
pub const CLASS_MODS: u32 = 6;

/// CurseForge's loader numbers. Vanilla has none.
pub fn loader_type(kind: LoaderKind) -> Option<u32> {
    match kind {
        LoaderKind::Forge => Some(1),
        LoaderKind::Fabric => Some(4),
        LoaderKind::Quilt => Some(5),
        LoaderKind::Neoforge => Some(6),
        LoaderKind::Vanilla
        | LoaderKind::LegacyFabric
        | LoaderKind::Babric
        | LoaderKind::LiteLoader => None,
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct Mod {
    pub id: u64,
    pub name: String,
    pub slug: String,
    #[serde(default)]
    pub summary: String,
    #[serde(default, rename = "downloadCount")]
    pub download_count: f64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Hashed {
    pub value: String,
    /// 1 is SHA-1, 2 is MD5.
    pub algo: u32,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Dep {
    #[serde(rename = "modId")]
    pub mod_id: u64,
    /// 3 is a required dependency.
    #[serde(rename = "relationType")]
    pub relation: u32,
}

#[derive(Debug, Clone, Deserialize)]
pub struct File {
    pub id: u64,
    #[serde(rename = "modId", default)]
    pub mod_id: u64,
    #[serde(rename = "fileName")]
    pub file_name: String,
    /// Null when the author blocked third-party downloads.
    #[serde(rename = "downloadUrl", default)]
    pub download_url: Option<String>,
    /// 1 release, 2 beta, 3 alpha.
    #[serde(rename = "releaseType", default)]
    pub release_type: u32,
    /// Bytes, when the file list says; 0 when it does not, and then the row shows no count.
    #[serde(rename = "fileLength", default)]
    pub file_length: u64,
    #[serde(default)]
    pub hashes: Vec<Hashed>,
    #[serde(default)]
    pub dependencies: Vec<Dep>,
}

#[derive(Deserialize)]
struct Data<T> {
    data: T,
}

pub fn parse_search(json: &str) -> Result<Vec<Mod>, CoreError> {
    serde_json::from_str::<Data<Vec<Mod>>>(json)
        .map(|d| d.data)
        .map_err(|e| CoreError::Config(format!("curseforge reply: {e}")))
}

pub fn parse_files(json: &str) -> Result<Vec<File>, CoreError> {
    serde_json::from_str::<Data<Vec<File>>>(json)
        .map(|d| d.data)
        .map_err(|e| CoreError::Config(format!("curseforge reply: {e}")))
}

/// Newest release, else newest beta, else newest alpha. CurseForge lists newest first.
pub fn pick_file(files: Vec<File>) -> Option<File> {
    for t in [1, 2, 3] {
        if let Some(f) = files.iter().find(|f| f.release_type == t) {
            return Some(f.clone());
        }
    }
    files.into_iter().next()
}

impl File {
    fn sha1(&self) -> String {
        self.hashes
            .iter()
            .find(|h| h.algo == 1)
            .map(|h| h.value.clone())
            .unwrap_or_default()
    }
}

pub fn job_for(p: &Planned, dir: &Path) -> Job {
    let mut j = Job::new(&p.url, dir.join(&p.filename), NetPurpose::ModApis);
    if !p.sha1.is_empty() {
        j.hash = Some(Hash::Sha1(p.sha1.clone()));
    }
    j
}

#[derive(Debug, Deserialize)]
struct PackManifest {
    minecraft: PackMinecraft,
    #[serde(default)]
    name: String,
    #[serde(default)]
    files: Vec<PackFile>,
}

#[derive(Debug, Deserialize)]
struct PackMinecraft {
    version: String,
    #[serde(default, rename = "modLoaders")]
    mod_loaders: Vec<PackLoader>,
}

#[derive(Debug, Deserialize)]
struct PackLoader {
    id: String,
    #[serde(default)]
    primary: bool,
}

#[derive(Debug, Deserialize)]
struct PackFile {
    #[serde(rename = "fileID")]
    file_id: u64,
    #[serde(default = "yes")]
    required: bool,
}

fn yes() -> bool {
    true
}

/// `forge-47.1.0` and friends become a loader kind and version.
pub fn parse_loader_id(id: &str) -> Loader {
    let (name, version) = id.split_once('-').unwrap_or((id, ""));
    let kind = match name {
        "forge" => LoaderKind::Forge,
        "neoforge" => LoaderKind::Neoforge,
        "fabric" => LoaderKind::Fabric,
        "quilt" => LoaderKind::Quilt,
        _ => LoaderKind::Vanilla,
    };
    Loader {
        kind,
        version: version.to_string(),
    }
}

pub struct CurseForge {
    pub dl: Downloader,
    pub key: String,
    pub base: String,
}

impl CurseForge {
    pub fn new(dl: Downloader, key: &str) -> Result<CurseForge, CoreError> {
        if key.trim().is_empty() {
            return Err(CoreError::Invalid(
                "CurseForge needs an API key: add it under Settings > curseforge key, or set KOKOMC_CURSEFORGE_KEY".into(),
            ));
        }
        Ok(CurseForge {
            dl,
            key: key.trim().to_string(),
            base: API.to_string(),
        })
    }

    async fn request(&self, req: http::Req<'_>) -> Result<String, CoreError> {
        req.send(&self.dl, &self.key).await
    }

    pub async fn search(
        &self,
        query: &str,
        loader: LoaderKind,
        mc: Option<&str>,
    ) -> Result<Vec<Mod>, CoreError> {
        let mut url = format!(
            "{}/mods/search?gameId={GAME_ID}&classId={CLASS_MODS}&searchFilter={}&sortField=2&sortOrder=desc&pageSize=20",
            self.base,
            urlenc(query)
        );
        if let Some(v) = mc {
            url.push_str(&format!("&gameVersion={}", urlenc(v)));
        }
        if let Some(t) = loader_type(loader) {
            url.push_str(&format!("&modLoaderType={t}"));
        }
        parse_search(&self.request(http::Req::Get(&url)).await?)
    }

    pub async fn files(
        &self,
        mod_id: u64,
        loader: LoaderKind,
        mc: &str,
    ) -> Result<Vec<File>, CoreError> {
        let mut url = format!(
            "{}/mods/{mod_id}/files?gameVersion={}&pageSize=50",
            self.base,
            urlenc(mc)
        );
        if let Some(t) = loader_type(loader) {
            url.push_str(&format!("&modLoaderType={t}"));
        }
        parse_files(&self.request(http::Req::Get(&url)).await?)
    }

    /// The newest matching file of `mod_id` plus its required dependencies. A file whose author
    /// blocked third-party downloads is an error that names the file, never a silent skip.
    pub async fn plan_install(
        &self,
        mod_id: u64,
        loader: LoaderKind,
        mc: &str,
        installed: &BTreeSet<u64>,
    ) -> Result<Vec<Planned>, CoreError> {
        let mut out: Vec<Planned> = Vec::new();
        let mut seen = installed.clone();
        let mut queue = vec![(mod_id, false)];
        while let Some((id, is_dep)) = queue.pop() {
            if !seen.insert(id) {
                continue;
            }
            let file = pick_file(self.files(id, loader, mc).await?).ok_or_else(|| {
                CoreError::Invalid(format!("CurseForge has no file for mod {id} on {mc}"))
            })?;
            let url = file.download_url.clone().ok_or_else(|| {
                CoreError::Invalid(format!(
                    "{} cannot be downloaded by launchers (the author blocked it). Get it from curseforge.com",
                    file.file_name
                ))
            })?;
            for d in file.dependencies.iter().filter(|d| d.relation == 3) {
                queue.push((d.mod_id, true));
            }
            out.push(Planned {
                project_id: id.to_string(),
                version_id: file.id.to_string(),
                filename: file.file_name.clone(),
                url,
                sha1: file.sha1(),
                sha512: String::new(),
                is_dependency: is_dep,
                size: file.file_length,
            });
        }
        Ok(out)
    }

    /// Create an instance from a CurseForge modpack zip.
    pub async fn import_pack(
        &self,
        pack: &Path,
        instances_root: &Path,
        on_progress: Option<OnProgress>,
    ) -> Result<Instance, CoreError> {
        let manifest: PackManifest = {
            let mut z = zip::ZipArchive::new(std::fs::File::open(pack)?)
                .map_err(|e| CoreError::Invalid(format!("not a zip: {e}")))?;
            let mut f = z
                .by_name("manifest.json")
                .map_err(|_| CoreError::Invalid("no manifest.json in the pack".into()))?;
            let mut text = String::new();
            std::io::Read::read_to_string(&mut f, &mut text)?;
            serde_json::from_str(&text)
                .map_err(|e| CoreError::Config(format!("pack manifest: {e}")))?
        };
        let id = manifest
            .minecraft
            .mod_loaders
            .iter()
            .find(|l| l.primary)
            .or(manifest.minecraft.mod_loaders.first())
            .map(|l| l.id.as_str())
            .unwrap_or("");
        let loader = parse_loader_id(id);
        let name = if manifest.name.is_empty() {
            "CurseForge pack".to_string()
        } else {
            manifest.name.clone()
        };
        let cfg = InstanceConfig::new(&name, &manifest.minecraft.version, loader);
        let inst = Instance::create(instances_root, cfg)?;
        crate::mrpack::extract_overrides(pack, &inst.game_dir())?;

        let wanted: Vec<&PackFile> = manifest.files.iter().filter(|f| f.required).collect();
        if !wanted.is_empty() {
            let ids: Vec<u64> = wanted.iter().map(|f| f.file_id).collect();
            let body = serde_json::json!({ "fileIds": ids }).to_string();
            let text = self
                .request(http::Req::Post(&format!("{}/mods/files", self.base), &body))
                .await?;
            let files = parse_files(&text)?;
            let mods_dir = inst.mods_dir();
            let mut jobs = Vec::new();
            for f in files {
                let url = f.download_url.clone().ok_or_else(|| {
                    CoreError::Invalid(format!(
                        "{} cannot be downloaded by launchers (the author blocked it). Get it from curseforge.com and put it in the mods folder",
                        f.file_name
                    ))
                })?;
                let p = Planned {
                    project_id: f.mod_id.to_string(),
                    version_id: f.id.to_string(),
                    filename: f.file_name.clone(),
                    url,
                    sha1: f.sha1(),
                    sha512: String::new(),
                    is_dependency: false,
                    // The file list gives the length when it has one; 0 means it did not, and
                    // the row then shows no count rather than a guess.
                    size: f.file_length,
                };
                jobs.push(job_for(&p, &mods_dir));
            }
            self.dl
                .run(jobs, on_progress)
                .await
                .map_err(|e| CoreError::Invalid(e.to_string()))?;
        }
        Ok(inst)
    }
}

/// The two request shapes the API needs, sent with the key header.
mod http {
    use super::{CoreError, Downloader};

    pub enum Req<'a> {
        Get(&'a str),
        Post(&'a str, &'a str),
    }

    impl Req<'_> {
        pub async fn send(self, dl: &Downloader, key: &str) -> Result<String, CoreError> {
            let c = dl.client();
            let (url, rb) = match self {
                Req::Get(u) => (u, c.get(u)),
                Req::Post(u, body) => (
                    u,
                    c.post(u)
                        .header("content-type", "application/json")
                        .body(body.to_string()),
                ),
            };
            let r = rb
                .header("x-api-key", key)
                .header("accept", "application/json")
                .send()
                .await
                .map_err(|e| CoreError::Invalid(format!("{url}: {e}")))?;
            let status = r.status();
            if status.as_u16() == 403 || status.as_u16() == 401 {
                return Err(CoreError::Invalid("CurseForge refused the API key".into()));
            }
            let r = r
                .error_for_status()
                .map_err(|e| CoreError::Invalid(format!("{url}: {e}")))?;
            r.text()
                .await
                .map_err(|e| CoreError::Invalid(format!("{url}: {e}")))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FILES: &str = r#"{"data":[
      {"id":3,"modId":9,"fileName":"a-beta.jar","downloadUrl":"https://x/a-beta.jar","releaseType":2,"hashes":[{"value":"aa","algo":1}],"dependencies":[]},
      {"id":2,"modId":9,"fileName":"a.jar","downloadUrl":null,"releaseType":1,"hashes":[{"value":"bb","algo":2},{"value":"cc","algo":1}],"dependencies":[{"modId":5,"relationType":3},{"modId":6,"relationType":2}]}
    ]}"#;

    #[test]
    fn parses_search_results() {
        let j = r#"{"data":[{"id":1,"name":"Jade","slug":"jade","summary":"tooltips","downloadCount":12.0}]}"#;
        let m = parse_search(j).unwrap();
        assert_eq!(m[0].slug, "jade");
        assert_eq!(m[0].id, 1);
    }

    #[test]
    fn release_beats_beta_and_sha1_is_picked() {
        let f = pick_file(parse_files(FILES).unwrap()).unwrap();
        assert_eq!(f.file_name, "a.jar");
        assert_eq!(f.sha1(), "cc");
        assert!(f.download_url.is_none());
        assert_eq!(f.dependencies.iter().filter(|d| d.relation == 3).count(), 1);
    }

    #[test]
    fn loader_numbers_and_pack_ids() {
        assert_eq!(loader_type(LoaderKind::Forge), Some(1));
        assert_eq!(loader_type(LoaderKind::Neoforge), Some(6));
        assert_eq!(loader_type(LoaderKind::Vanilla), None);
        let l = parse_loader_id("forge-47.1.0");
        assert_eq!(l.kind, LoaderKind::Forge);
        assert_eq!(l.version, "47.1.0");
        assert_eq!(
            parse_loader_id("neoforge-21.4.1").kind,
            LoaderKind::Neoforge
        );
    }

    #[test]
    fn a_missing_key_is_a_clear_error() {
        let dl = Downloader::new(1, "t", crate::settings::NetRules::all()).unwrap();
        let e = CurseForge::new(dl, " ").err().unwrap().to_string();
        assert!(e.contains("API key"));
    }

    #[test]
    fn pack_manifest_parses() {
        let j = r#"{"minecraft":{"version":"1.20.1","modLoaders":[{"id":"forge-47.1.0","primary":true}]},"name":"Pack","files":[{"projectID":1,"fileID":2,"required":true}],"overrides":"overrides"}"#;
        let m: PackManifest = serde_json::from_str(j).unwrap();
        assert_eq!(m.files[0].file_id, 2);
        assert_eq!(m.minecraft.mod_loaders[0].id, "forge-47.1.0");
    }
}
