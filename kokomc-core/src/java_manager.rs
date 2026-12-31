//! Java runtime manager: download, list and remove managed runtimes from Adoptium (Temurin),
//! Azul (Zulu) and Oracle GraalVM, one folder per vendor and major version under `java/`.

use crate::download::{Downloader, Hash, Job};
use crate::instance::Instance;
use crate::java::{self, JavaInstall};
use crate::layout::Layout;
use crate::settings::NetPurpose;
use crate::CoreError;
use serde::Deserialize;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Vendor {
    Temurin,
    Zulu,
    Graal,
}

impl Vendor {
    pub fn parse(s: &str) -> Option<Vendor> {
        match s.to_lowercase().as_str() {
            "temurin" | "adoptium" => Some(Vendor::Temurin),
            "zulu" | "azul" => Some(Vendor::Zulu),
            "graal" | "graalvm" => Some(Vendor::Graal),
            _ => None,
        }
    }
    pub fn id(self) -> &'static str {
        match self {
            Vendor::Temurin => "temurin",
            Vendor::Zulu => "zulu",
            Vendor::Graal => "graalvm",
        }
    }
}

/// What to download.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Package {
    pub link: String,
    pub name: String,
    pub sha256: String,
    pub size: u64,
}

#[derive(Deserialize)]
struct ZuluItem {
    name: String,
    download_url: String,
    #[serde(default)]
    sha256_hash: String,
}

/// Azul metadata API answer: an array, newest first.
pub fn parse_zulu(json: &str) -> Result<Package, CoreError> {
    let bad = |e: serde_json::Error| CoreError::Config(e.to_string());
    let items: Vec<ZuluItem> = match serde_json::from_str::<ZuluItem>(json) {
        Ok(one) => vec![one],
        Err(_) => serde_json::from_str(json).map_err(bad)?,
    };
    let z = items.into_iter().next().ok_or_else(|| {
        CoreError::Invalid("no Zulu runtime is published for this platform".into())
    })?;
    Ok(Package {
        link: z.download_url,
        name: z.name,
        sha256: z.sha256_hash,
        // Azul's size field is a few bytes off the real file (seen live); the SHA-256 is the check.
        size: 0,
    })
}

fn os_arch() -> (&'static str, &'static str, &'static str) {
    // (zulu os, zulu arch, graal arch)
    let os = if cfg!(windows) {
        "windows"
    } else if cfg!(target_os = "macos") {
        "macos"
    } else {
        "linux"
    };
    if cfg!(target_arch = "aarch64") {
        (os, "aarch64", "aarch64")
    } else {
        (os, "x64", "x64")
    }
}

/// GraalVM JDKs are only published for 17 and newer, as full JDKs.
pub fn graal_url(major: u32) -> Result<String, CoreError> {
    if major < 17 {
        return Err(CoreError::Invalid(
            "GraalVM is published for Java 17 and newer only".into(),
        ));
    }
    let (os, _, arch) = os_arch();
    let os = if os == "windows" {
        "windows"
    } else if os == "macos" {
        "macos"
    } else {
        "linux"
    };
    let ext = if os == "windows" { "zip" } else { "tar.gz" };
    Ok(format!(
        "https://download.oracle.com/graalvm/{major}/latest/graalvm-jdk-{major}_{os}-{arch}_bin.{ext}"
    ))
}

async fn resolve(dl: &Downloader, vendor: Vendor, major: u32) -> Result<Package, CoreError> {
    let (os, arch, _) = os_arch();
    let err = |e: crate::download::DownloadError| CoreError::Invalid(e.to_string());
    match vendor {
        Vendor::Temurin => {
            let url = format!(
                "{}/assets/latest/{major}/hotspot?architecture={}&image_type=jre&os={}&vendor=eclipse",
                java::ADOPTIUM_API,
                if arch == "aarch64" { "aarch64" } else { "x64" },
                if os == "macos" { "mac" } else { os }
            );
            let p = java::parse_adoptium(
                &dl.get_text(&url, NetPurpose::JavaRuntime)
                    .await
                    .map_err(err)?,
            )?;
            Ok(Package {
                link: p.link,
                name: p.name,
                sha256: p.checksum,
                size: p.size,
            })
        }
        Vendor::Zulu => {
            let archive = if os == "windows" { "zip" } else { "tar.gz" };
            let libc = if os == "linux" {
                "&lib_c_type=glibc"
            } else {
                ""
            };
            let url = format!(
                "https://api.azul.com/metadata/v1/zulu/packages/?java_version={major}&os={os}&arch={arch}&archive_type={archive}&java_package_type=jre&latest=true&release_status=ga&availability_types=CA&javafx_bundled=false&crac_supported=false&page_size=1{libc}"
            );
            // The list has no checksum; the package detail page does.
            let list: serde_json::Value = serde_json::from_str(
                &dl.get_text(&url, NetPurpose::JavaRuntime)
                    .await
                    .map_err(err)?,
            )
            .map_err(|e| CoreError::Config(e.to_string()))?;
            let uuid = list[0]["package_uuid"].as_str().ok_or_else(|| {
                CoreError::Invalid("no Zulu runtime is published for this platform".into())
            })?;
            parse_zulu(
                &dl.get_text(
                    &format!("https://api.azul.com/metadata/v1/zulu/packages/{uuid}"),
                    NetPurpose::JavaRuntime,
                )
                .await
                .map_err(err)?,
            )
        }
        Vendor::Graal => {
            let link = graal_url(major)?;
            let sum = dl
                .get_text(&format!("{link}.sha256"), NetPurpose::JavaRuntime)
                .await
                .map_err(err)?;
            let name = link
                .rsplit('/')
                .next()
                .unwrap_or("graalvm.tar.gz")
                .to_string();
            Ok(Package {
                link,
                name,
                sha256: sum.split_whitespace().next().unwrap_or("").to_string(),
                size: 0,
            })
        }
    }
}

/// Download and unpack one runtime. The archive is checked against the vendor's SHA-256.
/// Returns the java binary. Skips the download when it is already there.
pub async fn install(
    layout: &Layout,
    dl: &Downloader,
    vendor: Vendor,
    major: u32,
) -> Result<JavaInstall, CoreError> {
    let target = layout.java().join(format!("{}-{major}", vendor.id()));
    if let Some(p) = java::find_java_in(&target) {
        if let Some(j) = java::probe(&p, true).await {
            return Ok(j);
        }
    }
    let pkg = resolve(dl, vendor, major).await?;
    if pkg.sha256.len() != 64 {
        return Err(CoreError::Invalid(
            "the vendor gave no SHA-256 for this download, so kokomc will not install it".into(),
        ));
    }
    let archive = layout.cache().join("java").join(&pkg.name);
    let mut job = Job::new(&pkg.link, &archive, NetPurpose::JavaRuntime);
    if pkg.size > 0 {
        job = job.size(pkg.size);
    }
    job.hash = Some(Hash::Sha256(pkg.sha256.clone()));
    dl.run(vec![job], None)
        .await
        .map_err(|e| CoreError::Invalid(e.to_string()))?;
    let staging = layout
        .java()
        .join(format!(".{}-{major}.partial", vendor.id()));
    let _ = std::fs::remove_dir_all(&staging);
    std::fs::create_dir_all(&staging)?;
    java::unpack(&archive, &staging)?;
    let _ = std::fs::remove_dir_all(&target);
    std::fs::rename(&staging, &target)?;
    let bin = java::find_java_in(&target)
        .ok_or_else(|| CoreError::NotFound("java binary in the downloaded runtime".into()))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mut perm = std::fs::metadata(&bin)?.permissions();
        perm.set_mode(perm.mode() | 0o755);
        std::fs::set_permissions(&bin, perm)?;
    }
    let _ = std::fs::remove_file(&archive);
    java::probe(&bin, true).await.ok_or_else(|| {
        CoreError::Invalid("the downloaded Java does not run on this machine".into())
    })
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Managed {
    /// Folder name, like `zulu-21`.
    pub id: String,
    pub vendor: String,
    pub major: u32,
    pub dir: PathBuf,
    pub size_bytes: u64,
    /// Names of instances whose Java path points inside this runtime.
    pub used_by: Vec<String>,
}

fn dir_size(p: &Path) -> u64 {
    std::fs::read_dir(p)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| match e.metadata() {
            Ok(m) if m.is_dir() => dir_size(&e.path()),
            Ok(m) => m.len(),
            Err(_) => 0,
        })
        .sum()
}

/// Managed runtimes with disk use and which instances use them.
pub fn list_managed(layout: &Layout) -> Vec<Managed> {
    let insts: Vec<Instance> = Instance::list(&layout.instances())
        .into_iter()
        .flatten()
        .collect();
    let mut out: Vec<Managed> = std::fs::read_dir(layout.java())
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.path().is_dir())
        .filter_map(|e| {
            let id = e.file_name().to_string_lossy().into_owned();
            if id.starts_with('.') {
                return None;
            }
            let (vendor, major) = id.rsplit_once('-')?;
            let (vendor, major) = (vendor.to_string(), major.parse::<u32>().ok()?);
            let dir = e.path();
            let used_by = insts
                .iter()
                .filter(|i| {
                    !i.config.java_path.is_empty()
                        && Path::new(&i.config.java_path).starts_with(&dir)
                })
                .map(|i| i.config.name.clone())
                .collect();
            Some(Managed {
                size_bytes: dir_size(&dir),
                id,
                vendor,
                major,
                dir,
                used_by,
            })
        })
        .collect();
    out.sort_by(|a, b| (&a.vendor, a.major).cmp(&(&b.vendor, b.major)));
    out
}

/// Remove one managed runtime by id (`zulu-21`). Refuses while an instance points at it unless
/// `force` is set.
pub fn remove(layout: &Layout, id: &str, force: bool) -> Result<u64, CoreError> {
    let m = list_managed(layout)
        .into_iter()
        .find(|m| m.id == id)
        .ok_or_else(|| CoreError::NotFound(format!("managed Java {id}")))?;
    if !m.used_by.is_empty() && !force {
        return Err(CoreError::Invalid(format!(
            "{id} is chosen by {}; pick another Java for them first or pass --force",
            m.used_by.join(", ")
        )));
    }
    std::fs::remove_dir_all(&m.dir)?;
    Ok(m.size_bytes)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::instance::{InstanceConfig, Loader};

    #[test]
    fn vendors_parse_and_zulu_json_reads() {
        assert_eq!(Vendor::parse("Adoptium"), Some(Vendor::Temurin));
        assert_eq!(Vendor::parse("graalvm"), Some(Vendor::Graal));
        assert_eq!(Vendor::parse("oracle"), None);
        let p = parse_zulu(r#"[{"name":"zulu21-jre.tar.gz","download_url":"https://x/z.tar.gz","sha256_hash":"ab"}]"#).unwrap();
        assert_eq!(
            (p.name.as_str(), p.sha256.as_str()),
            ("zulu21-jre.tar.gz", "ab")
        );
        assert!(parse_zulu("[]").is_err());
        assert!(graal_url(8).is_err());
        assert!(graal_url(21).unwrap().contains("graalvm-jdk-21_"));
    }

    #[test]
    fn list_shows_size_and_use_and_remove_refuses_in_use() {
        let t = tempfile::tempdir().unwrap();
        let layout = Layout::new(t.path().to_path_buf());
        let z = layout.java().join("zulu-21");
        let u = layout.java().join("temurin-17");
        std::fs::create_dir_all(z.join("bin")).unwrap();
        std::fs::create_dir_all(u.join("bin")).unwrap();
        std::fs::write(z.join("bin/java"), vec![0u8; 2048]).unwrap();
        std::fs::create_dir_all(layout.java().join(".temurin-8.partial")).unwrap();
        let mut cfg = InstanceConfig::new("pack", "1.21.4", Loader::default());
        cfg.java_path = z.join("bin/java").to_string_lossy().into_owned();
        Instance::create(&layout.instances(), cfg).unwrap();
        let l = list_managed(&layout);
        assert_eq!(l.len(), 2, "partial downloads are not listed");
        let zl = l.iter().find(|m| m.id == "zulu-21").unwrap();
        assert!(zl.size_bytes >= 2048);
        assert_eq!(zl.used_by, vec!["pack"]);
        assert!(l
            .iter()
            .find(|m| m.id == "temurin-17")
            .unwrap()
            .used_by
            .is_empty());
        assert!(remove(&layout, "zulu-21", false).is_err());
        assert!(remove(&layout, "temurin-17", false).is_ok());
        assert!(remove(&layout, "nope-1", false).is_err());
        assert!(remove(&layout, "zulu-21", true).is_ok());
        assert!(list_managed(&layout).is_empty());
    }
}
