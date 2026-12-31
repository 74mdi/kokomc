//! Modrinth API v2: search, versions, dependency planning and update checks.

use crate::download::{Downloader, Hash, Job};
use crate::settings::NetPurpose;
use crate::util::urlenc;
use crate::CoreError;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

pub const API: &str = "https://api.modrinth.com/v2";

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Hit {
    pub project_id: String,
    pub slug: String,
    pub title: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub downloads: u64,
    #[serde(default)]
    pub icon_url: Option<String>,
    #[serde(default)]
    pub author: String,
    #[serde(default)]
    pub categories: Vec<String>,
    #[serde(default)]
    pub project_type: String,
}

/// A project page: the short description plus the long readme `body` (markdown).
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Project {
    pub title: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub body: String,
    #[serde(default)]
    pub downloads: u64,
    #[serde(default)]
    pub followers: u64,
    #[serde(default)]
    pub source_url: Option<String>,
    #[serde(default)]
    pub issues_url: Option<String>,
    #[serde(default)]
    pub wiki_url: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct SearchResult {
    pub hits: Vec<Hit>,
    #[serde(default)]
    pub total_hits: u64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct FileHashes {
    #[serde(default)]
    pub sha1: String,
    #[serde(default)]
    pub sha512: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct VersionFile {
    pub filename: String,
    pub url: String,
    #[serde(default)]
    pub primary: bool,
    pub hashes: FileHashes,
    #[serde(default)]
    pub size: u64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Dependency {
    #[serde(default)]
    pub project_id: Option<String>,
    #[serde(default)]
    pub version_id: Option<String>,
    pub dependency_type: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Version {
    pub id: String,
    pub project_id: String,
    pub version_number: String,
    #[serde(default)]
    pub version_type: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub changelog: Option<String>,
    #[serde(default)]
    pub game_versions: Vec<String>,
    #[serde(default)]
    pub loaders: Vec<String>,
    pub files: Vec<VersionFile>,
    #[serde(default)]
    pub dependencies: Vec<Dependency>,
}

impl Version {
    pub fn primary_file(&self) -> Option<&VersionFile> {
        self.files
            .iter()
            .find(|f| f.primary)
            .or_else(|| self.files.first())
    }
}

/// One file to install, with why it is there.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Planned {
    pub project_id: String,
    pub version_id: String,
    pub filename: String,
    pub url: String,
    pub sha1: String,
    pub sha512: String,
    pub is_dependency: bool,
    /// The size the catalogue reports, or zero when it does not say. Used to count progress only.
    pub size: u64,
}

impl Planned {
    pub fn job(&self, dir: &Path) -> Job {
        let mut j = Job::new(&self.url, dir.join(&self.filename), NetPurpose::ModApis);
        j.hash = Some(if self.sha512.is_empty() {
            Hash::Sha1(self.sha1.clone())
        } else {
            Hash::Sha512(self.sha512.clone())
        });
        // Modrinth publishes the file's size, so a mod download can count against it. It is not
        // the size the file is verified against: a wrong number here must not fail a good download,
        // it may only stop the count from being shown.
        if self.size > 0 {
            j.progress_size = Some(self.size);
        }
        j
    }
}

pub struct Modrinth {
    pub dl: Downloader,
    pub base: String,
}

fn json_list(items: &[&str]) -> String {
    serde_json::to_string(items).unwrap_or_else(|_| "[]".into())
}

impl Modrinth {
    pub fn new(dl: Downloader) -> Modrinth {
        Modrinth {
            dl,
            base: API.to_string(),
        }
    }

    async fn get<T: for<'de> Deserialize<'de>>(
        &self,
        path_and_query: &str,
    ) -> Result<T, CoreError> {
        let text = self
            .dl
            .get_text(
                &format!("{}{path_and_query}", self.base),
                NetPurpose::ModApis,
            )
            .await
            .map_err(|e| CoreError::Invalid(e.to_string()))?;
        serde_json::from_str(&text).map_err(|e| CoreError::Config(format!("modrinth reply: {e}")))
    }

    /// `project_type` is one of mod, modpack, resourcepack, shader. `loader` and `mc` narrow the search.
    pub async fn search(
        &self,
        query: &str,
        project_type: &str,
        loader: Option<&str>,
        mc: Option<&str>,
        offset: u32,
        limit: u32,
    ) -> Result<SearchResult, CoreError> {
        let mut facets: Vec<Vec<String>> = vec![vec![format!("project_type:{project_type}")]];
        if let Some(l) = loader {
            facets.push(vec![format!("categories:{l}")]);
        }
        if let Some(v) = mc {
            facets.push(vec![format!("versions:{v}")]);
        }
        let f = serde_json::to_string(&facets).unwrap_or_default();
        // No query means the user has not typed anything: show the top of the
        // category instead of an arbitrary relevance order.
        let index = if query.trim().is_empty() {
            "downloads"
        } else {
            "relevance"
        };
        self.get(&format!(
            "/search?query={}&facets={}&index={index}&offset={offset}&limit={limit}",
            urlenc(query),
            urlenc(&f)
        ))
        .await
    }

    pub async fn versions(
        &self,
        project: &str,
        loader: Option<&str>,
        mc: Option<&str>,
    ) -> Result<Vec<Version>, CoreError> {
        let mut q = String::new();
        if let Some(l) = loader {
            q.push_str(&format!("&loaders={}", urlenc(&json_list(&[l]))));
        }
        if let Some(v) = mc {
            q.push_str(&format!("&game_versions={}", urlenc(&json_list(&[v]))));
        }
        let q = q.trim_start_matches('&');
        self.get(&format!("/project/{}/version?{q}", urlenc(project)))
            .await
    }

    pub async fn version_by_id(&self, id: &str) -> Result<Version, CoreError> {
        self.get(&format!("/version/{}", urlenc(id))).await
    }

    /// Full project page: description plus the long readme body.
    pub async fn project(&self, id_or_slug: &str) -> Result<Project, CoreError> {
        self.get(&format!("/project/{}", urlenc(id_or_slug))).await
    }

    /// Everything needed to install `project`: its newest matching release plus required dependencies, recursively.
    /// Projects in `installed` (project ids) are skipped.
    pub async fn plan_install(
        &self,
        project: &str,
        loader: &str,
        mc: &str,
        installed: &BTreeSet<String>,
    ) -> Result<Vec<Planned>, CoreError> {
        self.plan(project, Some(loader), mc, installed).await
    }

    /// Like plan_install, but for content that has no loader (resource packs,
    /// shaders): no loader filter, so every build for the Minecraft version matches.
    pub async fn plan_content(
        &self,
        project: &str,
        mc: &str,
        installed: &BTreeSet<String>,
    ) -> Result<Vec<Planned>, CoreError> {
        self.plan(project, None, mc, installed).await
    }

    /// The primary file of the newest release of a project, any Minecraft
    /// version. Used for modpacks, whose file is the .mrpack archive itself.
    pub async fn plan_file(&self, project: &str) -> Result<Planned, CoreError> {
        let list = self.versions(project, None, None).await?;
        let version = pick_version(list)
            .ok_or_else(|| CoreError::NotFound(format!("no release of {project}")))?;
        let file = version
            .primary_file()
            .ok_or_else(|| CoreError::NotFound(format!("{} has no files", version.id)))?;
        Ok(Planned {
            project_id: version.project_id.clone(),
            version_id: version.id.clone(),
            filename: file.filename.clone(),
            url: file.url.clone(),
            sha1: file.hashes.sha1.clone(),
            sha512: file.hashes.sha512.clone(),
            is_dependency: false,
            size: file.size,
        })
    }

    async fn plan(
        &self,
        project: &str,
        loader: Option<&str>,
        mc: &str,
        installed: &BTreeSet<String>,
    ) -> Result<Vec<Planned>, CoreError> {
        let mut out: Vec<Planned> = Vec::new();
        let mut seen: BTreeSet<String> = installed.clone();
        let mut queue: Vec<(String, Option<String>, bool)> =
            vec![(project.to_string(), None, false)];
        while let Some((proj, version_id, is_dep)) = queue.pop() {
            let version = match version_id {
                Some(id) => self.version_by_id(&id).await?,
                None => {
                    let list = self.versions(&proj, loader, Some(mc)).await?;
                    // Newest release first, then beta, then alpha. Modrinth lists newest first.
                    pick_version(list).ok_or_else(|| {
                        CoreError::NotFound(match loader {
                            Some(l) => format!("no {l} build of {proj} for Minecraft {mc}"),
                            None => format!("no build of {proj} for Minecraft {mc}"),
                        })
                    })?
                }
            };
            if !seen.insert(version.project_id.clone()) {
                continue;
            }
            let file = version
                .primary_file()
                .ok_or_else(|| CoreError::NotFound(format!("{} has no files", version.id)))?;
            out.push(Planned {
                project_id: version.project_id.clone(),
                version_id: version.id.clone(),
                filename: file.filename.clone(),
                url: file.url.clone(),
                sha1: file.hashes.sha1.clone(),
                sha512: file.hashes.sha512.clone(),
                is_dependency: is_dep,
                size: file.size,
            });
            for d in &version.dependencies {
                if d.dependency_type == "required" {
                    if let Some(p) = &d.project_id {
                        queue.push((p.clone(), d.version_id.clone(), true));
                    }
                }
            }
        }
        Ok(out)
    }

    /// Which of these sha1s are published Modrinth files. Unknown hashes are left out.
    pub async fn identify(&self, sha1s: &[String]) -> Result<BTreeMap<String, Version>, CoreError> {
        if sha1s.is_empty() {
            return Ok(BTreeMap::new());
        }
        let body = serde_json::json!({"hashes": sha1s, "algorithm": "sha1"});
        let r = self
            .dl
            .client()
            .post(format!("{}/version_files", self.base))
            .header("content-type", "application/json")
            .body(body.to_string())
            .send()
            .await
            .map_err(|e| CoreError::Invalid(e.to_string()))?;
        if !r.status().is_success() {
            return Err(CoreError::Invalid(format!(
                "modrinth answered http {}",
                r.status().as_u16()
            )));
        }
        let text = r
            .text()
            .await
            .map_err(|e| CoreError::Invalid(e.to_string()))?;
        serde_json::from_str(&text).map_err(|e| CoreError::Config(format!("modrinth reply: {e}")))
    }

    /// For each installed file's sha1, the newest matching version, when it differs from the installed one.
    pub async fn updates(
        &self,
        sha1s: &[String],
        loader: &str,
        mc: &str,
    ) -> Result<BTreeMap<String, Version>, CoreError> {
        let body = serde_json::json!({"hashes": sha1s, "algorithm": "sha1", "loaders": [loader], "game_versions": [mc]});
        let r = self
            .dl
            .client()
            .post(format!("{}/version_files/update", self.base))
            .header("content-type", "application/json")
            .body(body.to_string())
            .send()
            .await
            .map_err(|e| CoreError::Invalid(e.to_string()))?;
        let text = r
            .text()
            .await
            .map_err(|e| CoreError::Invalid(e.to_string()))?;
        let map: BTreeMap<String, Version> = serde_json::from_str(&text)
            .map_err(|e| CoreError::Config(format!("modrinth reply: {e}")))?;
        Ok(map
            .into_iter()
            .filter(|(old, v)| {
                !v.files
                    .iter()
                    .any(|f| f.hashes.sha1.eq_ignore_ascii_case(old))
            })
            .collect())
    }
}

fn pick_version(list: Vec<Version>) -> Option<Version> {
    for kind in ["release", "beta", "alpha"] {
        if let Some(v) = list.iter().find(|v| v.version_type == kind) {
            return Some(v.clone());
        }
    }
    list.into_iter().next()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(id: &str, kind: &str) -> Version {
        Version {
            id: id.into(),
            project_id: "p".into(),
            version_number: id.into(),
            version_type: kind.into(),
            name: String::new(),
            changelog: None,
            game_versions: vec![],
            loaders: vec![],
            files: vec![],
            dependencies: vec![],
        }
    }

    #[test]
    fn prefers_release_over_newer_beta() {
        let got = pick_version(vec![v("3", "beta"), v("2", "release"), v("1", "release")]).unwrap();
        assert_eq!(got.id, "2");
        assert_eq!(
            pick_version(vec![v("a", "alpha"), v("b", "beta")])
                .unwrap()
                .id,
            "b"
        );
        assert!(pick_version(vec![]).is_none());
    }

    #[test]
    fn parses_a_real_version_reply() {
        let json = r#"{"id":"c3YkZvne","project_id":"AANobbMI","version_number":"mc1.21.4-0.6.13-fabric","version_type":"release","game_versions":["1.21.4"],"loaders":["fabric"],
          "files":[{"filename":"s.jar","primary":true,"url":"https://cdn.modrinth.com/s.jar","hashes":{"sha1":"aa","sha512":"bb"},"size":9}],"dependencies":[{"project_id":"x","version_id":null,"dependency_type":"required"}]}"#;
        let v: Version = serde_json::from_str(json).unwrap();
        assert_eq!(v.primary_file().unwrap().hashes.sha512, "bb");
        assert_eq!(v.dependencies[0].dependency_type, "required");
    }
}
