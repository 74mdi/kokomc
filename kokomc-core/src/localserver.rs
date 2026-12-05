//! One-click local server: resolve and download the official server jar for vanilla, Paper or
//! Fabric, then run it. The Mojang EULA is never accepted for the user: `eula.txt` is only written
//! when the user passes `--accept-eula` after reading it.

use crate::download::{Downloader, Job};
use crate::CoreError;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Vanilla,
    Paper,
    Fabric,
}

impl Kind {
    pub fn parse(s: &str) -> Option<Kind> {
        match s.to_ascii_lowercase().as_str() {
            "vanilla" => Some(Kind::Vanilla),
            "paper" => Some(Kind::Paper),
            "fabric" => Some(Kind::Fabric),
            _ => None,
        }
    }
}

#[derive(Debug, Clone)]
pub struct Endpoints {
    pub manifest: String,
    pub paper: String,
    pub fabric_meta: String,
}

impl Default for Endpoints {
    fn default() -> Self {
        Endpoints {
            manifest: "https://piston-meta.mojang.com/mc/game/version_manifest_v2.json".into(),
            paper: "https://fill.papermc.io/v3/projects/paper".into(),
            fabric_meta: "https://meta.fabricmc.net/v2".into(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ServerJar {
    pub url: String,
    pub sha1: Option<String>,
    pub sha256: Option<String>,
    pub size: Option<u64>,
}

fn dl(e: crate::download::DownloadError) -> CoreError {
    CoreError::Invalid(e.to_string())
}

async fn json(d: &Downloader, url: &str) -> Result<serde_json::Value, CoreError> {
    let t = d.get_text(url).await.map_err(dl)?;
    serde_json::from_str(&t).map_err(|e| CoreError::Invalid(format!("{url}: {e}")))
}

fn missing(what: &str, mc: &str) -> CoreError {
    CoreError::NotFound(format!("{what} for Minecraft {mc}"))
}

/// Find the official server jar for a game version.
pub async fn resolve(
    d: &Downloader,
    ep: &Endpoints,
    kind: Kind,
    mc: &str,
) -> Result<ServerJar, CoreError> {
    match kind {
        Kind::Vanilla => {
            let m = json(d, &ep.manifest).await?;
            let url = m["versions"]
                .as_array()
                .and_then(|v| v.iter().find(|x| x["id"] == mc))
                .and_then(|x| x["url"].as_str())
                .ok_or_else(|| missing("a version", mc))?;
            let v = json(d, url).await?;
            let s = &v["downloads"]["server"];
            Ok(ServerJar {
                url: s["url"]
                    .as_str()
                    .ok_or_else(|| missing("a vanilla server", mc))?
                    .into(),
                sha1: s["sha1"].as_str().map(Into::into),
                sha256: None,
                size: s["size"].as_u64(),
            })
        }
        Kind::Paper => {
            let b = json(d, &format!("{}/versions/{mc}/builds/latest", ep.paper))
                .await
                .map_err(|_| missing("a Paper build", mc))?;
            let s = &b["downloads"]["server:default"];
            Ok(ServerJar {
                url: s["url"]
                    .as_str()
                    .ok_or_else(|| missing("a Paper build", mc))?
                    .into(),
                sha1: None,
                sha256: s["checksums"]["sha256"].as_str().map(Into::into),
                size: s["size"].as_u64(),
            })
        }
        Kind::Fabric => {
            let base = &ep.fabric_meta;
            let loaders = json(d, &format!("{base}/versions/loader/{mc}")).await?;
            let loader = loaders
                .as_array()
                .and_then(|l| l.iter().find(|x| x["loader"]["stable"] == true))
                .and_then(|x| x["loader"]["version"].as_str())
                .ok_or_else(|| missing("a Fabric loader", mc))?;
            let inst = json(d, &format!("{base}/versions/installer")).await?;
            let installer = inst
                .as_array()
                .and_then(|l| l.iter().find(|x| x["stable"] == true))
                .and_then(|x| x["version"].as_str())
                .ok_or_else(|| missing("a Fabric installer", mc))?;
            Ok(ServerJar {
                url: format!("{base}/versions/loader/{mc}/{loader}/{installer}/server/jar"),
                sha1: None,
                sha256: None,
                size: None,
            })
        }
    }
}

/// Download the jar into `dir/server.jar` (hash checked when the source gives one).
pub async fn install(d: &Downloader, dir: &Path, jar: &ServerJar) -> Result<PathBuf, CoreError> {
    std::fs::create_dir_all(dir)?;
    let dest = dir.join("server.jar");
    let mut job = Job::new(&jar.url, &dest);
    if let Some(h) = &jar.sha1 {
        job = job.sha1(h);
    }
    if let Some(h) = &jar.sha256 {
        job.hash = Some(crate::download::Hash::Sha256(h.clone()));
    }
    if let Some(n) = jar.size {
        job = job.size(n);
    }
    d.run(vec![job], None).await.map_err(dl)?;
    Ok(dest)
}

/// Write `eula.txt`. Only call this after the user has said they accept the EULA.
pub fn accept_eula(dir: &Path) -> Result<(), CoreError> {
    std::fs::write(dir.join("eula.txt"), "eula=true\n")?;
    Ok(())
}

pub fn eula_accepted(dir: &Path) -> bool {
    std::fs::read_to_string(dir.join("eula.txt"))
        .is_ok_and(|t| t.lines().any(|l| l.trim() == "eula=true"))
}

/// Arguments after the java binary.
pub fn run_args(max_mem_mb: u32) -> Vec<String> {
    vec![
        format!("-Xmx{max_mem_mb}M"),
        "-jar".into(),
        "server.jar".into(),
        "nogui".into(),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kinds_and_eula() {
        assert_eq!(Kind::parse("Paper"), Some(Kind::Paper));
        assert_eq!(Kind::parse("forge"), None);
        let t = tempfile::tempdir().unwrap();
        assert!(!eula_accepted(t.path()));
        accept_eula(t.path()).unwrap();
        assert!(eula_accepted(t.path()));
        assert_eq!(run_args(2048)[0], "-Xmx2048M");
    }
}

/// The Java major version a Minecraft server of version `mc` needs (1.20.5+ -> 21, 1.18+ -> 17, 1.17 -> 16, older -> 8).
pub fn server_java_major(mc: &str) -> u32 {
    let mut p = mc.split('.').skip(1).map(|x| x.parse::<u32>().unwrap_or(0));
    let (minor, patch) = (p.next().unwrap_or(0), p.next().unwrap_or(0));
    if minor > 20 || (minor == 20 && patch >= 5) {
        21
    } else if minor >= 18 {
        17
    } else if minor == 17 {
        16
    } else {
        8
    }
}

#[cfg(test)]
mod java_major_tests {
    #[test]
    fn majors() {
        assert_eq!(super::server_java_major("1.20.6"), 21);
        assert_eq!(super::server_java_major("1.20.4"), 17);
        assert_eq!(super::server_java_major("1.18.2"), 17);
        assert_eq!(super::server_java_major("1.17.1"), 16);
        assert_eq!(super::server_java_major("1.16.5"), 8);
        assert_eq!(super::server_java_major("1.12.2"), 8);
    }
}
