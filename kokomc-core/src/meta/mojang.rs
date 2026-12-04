//! The Mojang version manifest and the per-version JSON.

use super::rules::{Env, Rule};
use super::MetaError;
use serde::Deserialize;
use std::collections::HashMap;

pub const MANIFEST_URL: &str = "https://piston-meta.mojang.com/mc/game/version_manifest_v2.json";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VersionKind {
    Release,
    Snapshot,
    OldBeta,
    OldAlpha,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ManifestEntry {
    pub id: String,
    #[serde(rename = "type")]
    pub kind: VersionKind,
    pub url: String,
    pub sha1: String,
    #[serde(rename = "releaseTime")]
    pub release_time: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Latest {
    pub release: String,
    pub snapshot: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Manifest {
    pub latest: Latest,
    pub versions: Vec<ManifestEntry>,
}

impl Manifest {
    pub fn parse(json: &str) -> Result<Manifest, MetaError> {
        Ok(serde_json::from_str(json)?)
    }

    pub fn find(&self, id: &str) -> Result<&ManifestEntry, MetaError> {
        self.versions
            .iter()
            .find(|v| v.id == id)
            .ok_or_else(|| MetaError::NotFound(id.to_string()))
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct Artifact {
    #[serde(default)]
    pub path: Option<String>,
    pub sha1: String,
    pub size: u64,
    pub url: String,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct LibraryDownloads {
    #[serde(default)]
    pub artifact: Option<Artifact>,
    #[serde(default)]
    pub classifiers: HashMap<String, Artifact>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ExtractRule {
    #[serde(default)]
    pub exclude: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Library {
    pub name: String,
    #[serde(default)]
    pub downloads: Option<LibraryDownloads>,
    /// Maven repository base, used by loader profiles that ship no `downloads` block.
    #[serde(default)]
    pub url: Option<String>,
    #[serde(default)]
    pub rules: Vec<Rule>,
    /// Legacy natives: os name to classifier, e.g. `"linux": "natives-linux"`.
    #[serde(default)]
    pub natives: HashMap<String, String>,
    #[serde(default)]
    pub extract: Option<ExtractRule>,
}

/// A downloadable file with its place under the libraries directory.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LibraryFile {
    pub path: String,
    pub url: String,
    pub sha1: Option<String>,
    pub size: Option<u64>,
}

impl Library {
    /// `group:artifact:version[:classifier]` to the Maven relative path.
    pub fn maven_path(name: &str, classifier: Option<&str>) -> Result<String, MetaError> {
        let (coords, ext) = match name.split_once('@') {
            Some((c, e)) => (c, e),
            None => (name, "jar"),
        };
        let parts: Vec<&str> = coords.split(':').collect();
        if parts.len() < 3 {
            return Err(MetaError::Invalid(format!("bad maven name: {name}")));
        }
        let (group, artifact, version) = (parts[0], parts[1], parts[2]);
        let cls = classifier.or_else(|| parts.get(3).copied());
        let file = match cls {
            Some(c) => format!("{artifact}-{version}-{c}.{ext}"),
            None => format!("{artifact}-{version}.{ext}"),
        };
        Ok(format!(
            "{}/{artifact}/{version}/{file}",
            group.replace('.', "/")
        ))
    }

    fn classifier_key(&self, env: &Env) -> Option<String> {
        let c = self.natives.get(env.os.mojang_name())?;
        let bits = if env.arch == "x86" { "32" } else { "64" };
        Some(c.replace("${arch}", bits))
    }

    /// The jar that goes on the classpath, or None when rules exclude it or it is natives only.
    pub fn classpath_file(&self, env: &Env) -> Result<Option<LibraryFile>, MetaError> {
        if !env.allows(&self.rules) {
            return Ok(None);
        }
        if !self.natives.is_empty() && self.downloads.as_ref().is_none_or(|d| d.artifact.is_none())
        {
            return Ok(None);
        }
        if let Some(a) = self.downloads.as_ref().and_then(|d| d.artifact.as_ref()) {
            let path = match &a.path {
                Some(p) => p.clone(),
                None => Self::maven_path(&self.name, None)?,
            };
            return Ok(Some(LibraryFile {
                path,
                url: a.url.clone(),
                sha1: Some(a.sha1.clone()),
                size: Some(a.size),
            }));
        }
        let path = Self::maven_path(&self.name, None)?;
        let base = self
            .url
            .clone()
            .unwrap_or_else(|| "https://libraries.minecraft.net/".to_string());
        let url = format!(
            "{}{}",
            if base.ends_with('/') {
                base
            } else {
                format!("{base}/")
            },
            path
        );
        Ok(Some(LibraryFile {
            path,
            url,
            sha1: None,
            size: None,
        }))
    }

    /// The natives jar for this platform, if the library has one.
    pub fn natives_file(&self, env: &Env) -> Result<Option<LibraryFile>, MetaError> {
        if !env.allows(&self.rules) {
            return Ok(None);
        }
        // New style: separate library entries named with a classifier, e.g. `lwjgl:3.3.3:natives-linux`.
        let in_name = self
            .name
            .split(':')
            .nth(3)
            .is_some_and(|c| c.starts_with("natives-"));
        if in_name {
            return Ok(None);
        }
        let Some(key) = self.classifier_key(env) else {
            return Ok(None);
        };
        if let Some(a) = self
            .downloads
            .as_ref()
            .and_then(|d| d.classifiers.get(&key))
        {
            let path = match &a.path {
                Some(p) => p.clone(),
                None => Self::maven_path(&self.name, Some(&key))?,
            };
            return Ok(Some(LibraryFile {
                path,
                url: a.url.clone(),
                sha1: Some(a.sha1.clone()),
                size: Some(a.size),
            }));
        }
        // Old format (1.6-era forge versionInfo): a natives map without any
        // downloads block. Derive the classifier jar from the maven base,
        // the same way classpath_file does. A downloads block that simply
        // lacks this platform's classifier stays a no-result.
        if self.downloads.is_some() {
            return Ok(None);
        }
        let path = Self::maven_path(&self.name, Some(&key))?;
        let base = self
            .url
            .clone()
            .unwrap_or_else(|| "https://libraries.minecraft.net/".to_string());
        let url = format!(
            "{}{}",
            if base.ends_with('/') {
                base
            } else {
                format!("{base}/")
            },
            path
        );
        Ok(Some(LibraryFile {
            path,
            url,
            sha1: None,
            size: None,
        }))
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(untagged)]
pub enum ArgValue {
    One(String),
    Many(Vec<String>),
}

#[derive(Debug, Clone, Deserialize)]
#[serde(untagged)]
pub enum Argument {
    Plain(String),
    Ruled { rules: Vec<Rule>, value: ArgValue },
}

impl Argument {
    pub fn resolve(&self, env: &Env) -> Vec<String> {
        match self {
            Argument::Plain(s) => vec![s.clone()],
            Argument::Ruled { rules, value } => {
                if !env.allows(rules) {
                    return Vec::new();
                }
                match value {
                    ArgValue::One(s) => vec![s.clone()],
                    ArgValue::Many(v) => v.clone(),
                }
            }
        }
    }
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct Arguments {
    #[serde(default)]
    pub game: Vec<Argument>,
    #[serde(default)]
    pub jvm: Vec<Argument>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct AssetIndexRef {
    pub id: String,
    pub sha1: String,
    pub size: u64,
    pub url: String,
    #[serde(rename = "totalSize", default)]
    pub total_size: u64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct JavaVersion {
    pub component: String,
    #[serde(rename = "majorVersion")]
    pub major: u32,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Download {
    pub sha1: String,
    pub size: u64,
    pub url: String,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct VersionDownloads {
    pub client: Option<Download>,
    pub server: Option<Download>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct LoggingFile {
    pub id: String,
    pub sha1: String,
    pub size: u64,
    pub url: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct LoggingClient {
    pub argument: String,
    pub file: LoggingFile,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct Logging {
    #[serde(default)]
    pub client: Option<LoggingClient>,
}

/// The JSON for one version. Loader profiles (Fabric, Quilt, Forge) use the same shape and
/// name the vanilla version in `inheritsFrom`.
#[derive(Debug, Clone, Deserialize)]
pub struct VersionJson {
    pub id: String,
    #[serde(rename = "inheritsFrom", default)]
    pub inherits_from: Option<String>,
    #[serde(rename = "mainClass", default)]
    pub main_class: Option<String>,
    #[serde(rename = "minecraftArguments", default)]
    pub minecraft_arguments: Option<String>,
    #[serde(default)]
    pub arguments: Option<Arguments>,
    #[serde(default)]
    pub libraries: Vec<Library>,
    #[serde(rename = "assetIndex", default)]
    pub asset_index: Option<AssetIndexRef>,
    #[serde(default)]
    pub assets: Option<String>,
    #[serde(default)]
    pub downloads: VersionDownloads,
    #[serde(rename = "javaVersion", default)]
    pub java_version: Option<JavaVersion>,
    #[serde(rename = "type", default)]
    pub kind: Option<String>,
    #[serde(default)]
    pub logging: Option<Logging>,
}

impl VersionJson {
    pub fn parse(json: &str) -> Result<VersionJson, MetaError> {
        Ok(serde_json::from_str(json)?)
    }

    /// Merge a loader profile over its vanilla parent. Loader libraries come first on the classpath,
    /// loader arguments are appended, and the loader's main class wins.
    pub fn merged_over(self, parent: VersionJson) -> VersionJson {
        // A loader may replace a vanilla library, e.g. a newer asm. Keep the loader's.
        // Dedup only against the loader's own libraries: the vanilla list can carry
        // intentional same-GA duplicates (1.14 ships lwjgl twice, the second entry
        // holds the natives classifiers), and dropping those loses the natives.
        let loader_keys: Vec<String> = self.libraries.iter().map(|l| ga(&l.name)).collect();
        // A bare loader entry (old forge versionInfo: no downloads, no url)
        // cannot produce a file, so it must not shadow the parent's
        // downloads-carrying entry for the same library.
        let usable_keys: Vec<String> = self
            .libraries
            .iter()
            .filter(|l| l.downloads.is_some() || l.url.is_some())
            .map(|l| ga(&l.name))
            .collect();
        // asm-all is the monolith bundle of the asm:* modules; when the
        // loader ships the modern modules, the parent's old asm-all puts the
        // same classes on the classpath twice and Fabric's Knot refuses to
        // start ("duplicate ASM classes found on classpath").
        let loader_has_asm_modules = self
            .libraries
            .iter()
            .any(|l| ga(&l.name) == "org.ow2.asm:asm:");
        let mut libs: Vec<Library> = self
            .libraries
            .into_iter()
            .filter(|l| !loader_has_asm_modules || ga(&l.name) != "org.ow2.asm:asm-all:")
            .collect();
        for l in parent.libraries {
            if loader_has_asm_modules && ga(&l.name) == "org.ow2.asm:asm-all:" {
                continue;
            }
            if !loader_keys.iter().any(|k| *k == ga(&l.name))
                || !usable_keys.iter().any(|k| *k == ga(&l.name))
            {
                libs.push(l);
            }
        }
        let arguments = match (self.arguments, parent.arguments) {
            (Some(c), Some(p)) => Some(Arguments {
                game: p.game.into_iter().chain(c.game).collect(),
                jvm: p.jvm.into_iter().chain(c.jvm).collect(),
            }),
            (c, p) => c.or(p),
        };
        VersionJson {
            id: self.id,
            inherits_from: None,
            main_class: self.main_class.or(parent.main_class),
            minecraft_arguments: self.minecraft_arguments.or(parent.minecraft_arguments),
            arguments,
            libraries: libs,
            asset_index: self.asset_index.or(parent.asset_index),
            assets: self.assets.or(parent.assets),
            downloads: if self.downloads.client.is_some() {
                self.downloads
            } else {
                parent.downloads
            },
            java_version: self.java_version.or(parent.java_version),
            kind: self.kind.or(parent.kind),
            // Forge profiles carry an empty `logging: {}`; that must not hide the vanilla config.
            logging: match self.logging {
                Some(l) if l.client.is_some() => Some(l),
                _ => parent.logging,
            },
        }
    }

    pub fn required_java(&self) -> u32 {
        // Versions before 1.17 omit javaVersion and run on Java 8.
        self.java_version.as_ref().map_or(8, |j| j.major)
    }

    pub fn classpath_files(&self, env: &Env) -> Result<Vec<LibraryFile>, MetaError> {
        let mut out = Vec::new();
        for l in &self.libraries {
            if let Some(f) = l.classpath_file(env)? {
                out.push(f);
            }
        }
        Ok(out)
    }

    pub fn natives_files(&self, env: &Env) -> Result<Vec<(LibraryFile, Vec<String>)>, MetaError> {
        let mut out = Vec::new();
        for l in &self.libraries {
            if let Some(f) = l.natives_file(env)? {
                out.push((
                    f,
                    l.extract
                        .as_ref()
                        .map(|e| e.exclude.clone())
                        .unwrap_or_default(),
                ));
            }
        }
        Ok(out)
    }
}

fn ga(name: &str) -> String {
    let mut it = name.split(':');
    let g = it.next().unwrap_or("");
    let a = it.next().unwrap_or("");
    let c = it.nth(1).unwrap_or("");
    format!("{g}:{a}:{c}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::meta::Os;
    use std::collections::HashMap;

    fn env(os: Os) -> Env {
        Env {
            os,
            arch: "x86_64".into(),
            features: HashMap::new(),
        }
    }

    const MANIFEST: &str = r#"{"latest":{"release":"1.21.4","snapshot":"25w01a"},"versions":[
      {"id":"1.21.4","type":"release","url":"https://example.invalid/1.21.4.json","sha1":"aa","releaseTime":"2024-12-03T10:12:57+00:00"},
      {"id":"b1.7.3","type":"old_beta","url":"https://example.invalid/b1.7.3.json","sha1":"bb","releaseTime":"2011-07-08T00:00:00+00:00"}]}"#;

    #[test]
    fn manifest_parses_and_finds() {
        let m = Manifest::parse(MANIFEST).unwrap();
        assert_eq!(m.latest.release, "1.21.4");
        assert_eq!(m.find("b1.7.3").unwrap().kind, VersionKind::OldBeta);
        assert!(m.find("9.9").is_err());
    }

    const MODERN: &str = r#"{
      "id":"1.21.4","mainClass":"net.minecraft.client.main.Main","assets":"19",
      "assetIndex":{"id":"19","sha1":"ab","size":10,"url":"https://example.invalid/19.json","totalSize":99},
      "javaVersion":{"component":"java-runtime-delta","majorVersion":21},
      "downloads":{"client":{"sha1":"cc","size":5,"url":"https://example.invalid/client.jar"}},
      "arguments":{"game":["--username","${auth_player_name}",{"rules":[{"action":"allow","features":{"is_demo_user":true}}],"value":"--demo"}],
                   "jvm":[{"rules":[{"action":"allow","os":{"name":"osx"}}],"value":["-XstartOnFirstThread"]},"-cp","${classpath}"]},
      "libraries":[
        {"name":"org.lwjgl:lwjgl:3.3.3","downloads":{"artifact":{"path":"org/lwjgl/lwjgl/3.3.3/lwjgl-3.3.3.jar","sha1":"d1","size":1,"url":"https://libraries.minecraft.net/org/lwjgl/lwjgl/3.3.3/lwjgl-3.3.3.jar"}}},
        {"name":"org/lwjgl:lwjgl:3.3.3:natives-linux","rules":[{"action":"allow","os":{"name":"linux"}}],"downloads":{"artifact":{"path":"org/lwjgl/lwjgl/3.3.3/lwjgl-3.3.3-natives-linux.jar","sha1":"d2","size":1,"url":"https://libraries.minecraft.net/x"}}},
        {"name":"ca.weblite:java-objc-bridge:1.1","rules":[{"action":"allow","os":{"name":"osx"}}],"downloads":{"artifact":{"path":"ca/weblite/b.jar","sha1":"d3","size":1,"url":"https://libraries.minecraft.net/b"}}}
      ]}"#;

    #[test]
    fn modern_version_resolves_for_linux() {
        let v = VersionJson::parse(MODERN).unwrap();
        assert_eq!(v.required_java(), 21);
        let cp = v.classpath_files(&env(Os::Linux)).unwrap();
        assert_eq!(cp.len(), 2);
        assert!(cp.iter().all(|f| !f.path.contains("java-objc")));
        let a = v.arguments.as_ref().unwrap();
        let game: Vec<String> = a
            .game
            .iter()
            .flat_map(|x| x.resolve(&env(Os::Linux)))
            .collect();
        assert_eq!(game, vec!["--username", "${auth_player_name}"]);
        let jvm: Vec<String> = a
            .jvm
            .iter()
            .flat_map(|x| x.resolve(&env(Os::Osx)))
            .collect();
        assert_eq!(jvm[0], "-XstartOnFirstThread");
    }

    const LEGACY: &str = r#"{
      "id":"1.8.9","mainClass":"net.minecraft.client.main.Main","assets":"1.8","minecraftArguments":"--username ${auth_player_name} --version ${version_name}",
      "libraries":[{"name":"org.lwjgl.lwjgl:lwjgl-platform:2.9.4-nightly-20150209",
        "downloads":{"classifiers":{"natives-linux":{"path":"org/lwjgl/lwjgl/lwjgl-platform/2.9.4-nightly-20150209/lwjgl-platform-2.9.4-nightly-20150209-natives-linux.jar","sha1":"n1","size":3,"url":"https://libraries.minecraft.net/n"}}},
        "natives":{"linux":"natives-linux","windows":"natives-windows","osx":"natives-osx"},"extract":{"exclude":["META-INF/"]}}]}"#;

    #[test]
    fn legacy_natives_come_from_classifiers() {
        let v = VersionJson::parse(LEGACY).unwrap();
        assert_eq!(v.required_java(), 8);
        assert!(v.classpath_files(&env(Os::Linux)).unwrap().is_empty());
        let n = v.natives_files(&env(Os::Linux)).unwrap();
        assert_eq!(n.len(), 1);
        assert_eq!(n[0].1, vec!["META-INF/".to_string()]);
        assert!(v.natives_files(&env(Os::Windows)).unwrap().is_empty());
    }

    #[test]
    fn maven_paths() {
        assert_eq!(
            Library::maven_path("net.fabricmc:fabric-loader:0.16.9", None).unwrap(),
            "net/fabricmc/fabric-loader/0.16.9/fabric-loader-0.16.9.jar"
        );
        assert_eq!(
            Library::maven_path("org.lwjgl:lwjgl:3.3.3:natives-linux", None).unwrap(),
            "org/lwjgl/lwjgl/3.3.3/lwjgl-3.3.3-natives-linux.jar"
        );
        assert_eq!(
            Library::maven_path("a.b:c:1.0@zip", None).unwrap(),
            "a/b/c/1.0/c-1.0.zip"
        );
        assert!(Library::maven_path("broken", None).is_err());
    }

    #[test]
    fn loader_profile_without_downloads_uses_its_repo() {
        let l: Library = serde_json::from_str(
            r#"{"name":"net.fabricmc:fabric-loader:0.16.9","url":"https://maven.fabricmc.net/"}"#,
        )
        .unwrap();
        let f = l.classpath_file(&env(Os::Linux)).unwrap().unwrap();
        assert_eq!(
            f.url,
            "https://maven.fabricmc.net/net/fabricmc/fabric-loader/0.16.9/fabric-loader-0.16.9.jar"
        );
        assert!(f.sha1.is_none());
    }

    #[test]
    fn merge_puts_loader_first_and_overrides_main_class() {
        let parent = VersionJson::parse(MODERN).unwrap();
        let child = VersionJson::parse(
            r#"{"id":"fabric-loader-0.16.9-1.21.4","inheritsFrom":"1.21.4","mainClass":"net.fabricmc.loader.impl.launch.knot.KnotClient",
                "libraries":[{"name":"net.fabricmc:fabric-loader:0.16.9","url":"https://maven.fabricmc.net/"}]}"#,
        )
        .unwrap();
        let m = child.merged_over(parent);
        assert_eq!(
            m.main_class.as_deref(),
            Some("net.fabricmc.loader.impl.launch.knot.KnotClient")
        );
        assert_eq!(m.libraries[0].name, "net.fabricmc:fabric-loader:0.16.9");
        assert!(m.asset_index.is_some());
        assert_eq!(m.required_java(), 21);
    }

    #[test]
    fn merge_drops_parent_asm_all_when_loader_ships_asm_modules() {
        let parent: VersionJson = serde_json::from_str(
            r#"{"id":"1.3.1",
                "libraries":[{"name":"org.ow2.asm:asm-all:4.1","url":"https://libraries.minecraft.net/"}]}"#,
        )
        .unwrap();
        let child: VersionJson = serde_json::from_str(
            r#"{"id":"fabric-loader-0.20.1-1.3.1",
                "libraries":[
                  {"name":"org.ow2.asm:asm:9.10.1","url":"https://maven.fabricmc.net/"},
                  {"name":"org.ow2.asm:asm-all:4.1","url":"https://maven.fabricmc.net/"}]}"#,
        )
        .unwrap();
        let m = child.merged_over(parent);
        // asm-all duplicates the modern asm:* modules' classes; Fabric's
        // Knot refuses to start with both on the classpath. Verified live:
        // legacyfabric 1.3.1 + loader 0.20.1 boots without it.
        assert!(!m
            .libraries
            .iter()
            .any(|l| l.name.starts_with("org.ow2.asm:asm-all:")));
        assert!(m
            .libraries
            .iter()
            .any(|l| l.name == "org.ow2.asm:asm:9.10.1"));
    }
}

#[cfg(test)]
mod old_format_natives_tests {
    use super::*;

    fn env() -> Env {
        Env {
            os: crate::meta::Os::Linux,
            arch: "x86_64".into(),
            features: Default::default(),
        }
    }

    #[test]
    fn old_format_natives_derive_the_maven_url() {
        // 1.6-era forge versionInfo entry: natives map, no downloads block.
        let l: Library = serde_json::from_str(
            r#"{"name":"org.lwjgl.lwjgl:lwjgl-platform:2.9.0",
                "natives":{"linux":"natives-linux","osx":"natives-osx","windows":"natives-windows"}}"#,
        )
        .unwrap();
        let f = l.natives_file(&env()).unwrap().unwrap();
        assert_eq!(
            f.url,
            "https://libraries.minecraft.net/org/lwjgl/lwjgl/lwjgl-platform/2.9.0/lwjgl-platform-2.9.0-natives-linux.jar"
        );
    }

    #[test]
    fn merge_prefers_the_parents_downloadable_entry() {
        let parent: VersionJson = serde_json::from_str(
            r#"{"id":"1.6.4","downloads":{"client":{"sha1":"a","size":1,"url":"https://x/c.jar"}},
                "libraries":[
                  {"name":"org.lwjgl.lwjgl:lwjgl-platform:2.9.0",
                   "natives":{"linux":"natives-linux"},
                   "downloads":{"classifiers":{"natives-linux":{"sha1":"b","size":2,"url":"https://x/n.jar"}}}}]}"#,
        )
        .unwrap();
        let child: VersionJson = serde_json::from_str(
            r#"{"id":"1.6.4-Forge9.11.1.1345",
                "libraries":[
                  {"name":"org.lwjgl.lwjgl:lwjgl-platform:2.9.0",
                   "natives":{"linux":"natives-linux"}},
                  {"name":"net.minecraftforge:forge:1.6.4-9.11.1.1345","url":"https://maven.minecraftforge.net/"}]}"#,
        )
        .unwrap();
        let merged = child.merged_over(parent);
        let natives: Vec<_> = merged
            .libraries
            .iter()
            .filter_map(|l| l.natives_file(&env()).transpose())
            .collect::<Result<_, _>>()
            .unwrap();
        // Both the derived old-format url and Mojang's authoritative entry
        // resolve; neither may be dropped.
        assert!(natives.iter().any(|f| f.url == "https://x/n.jar"));
    }
}
