//! Forge and NeoForge. Both ship an installer jar that downloads libraries and writes a version
//! profile. We run that installer against our own data folder, whose `libraries` and `versions`
//! folders have the layout the installer expects, then read the profile it wrote.

use crate::download::{Downloader, Job};
use crate::instance::LoaderKind;
use crate::settings::NetPurpose;
use crate::{java, CoreError, Layout};
use std::path::{Path, PathBuf};

pub const FORGE_MAVEN: &str = "https://maven.minecraftforge.net/net/minecraftforge/forge";
pub const FORGE_PROMOS: &str =
    "https://files.minecraftforge.net/net/minecraftforge/forge/promotions_slim.json";
pub const NEOFORGE_MAVEN: &str = "https://maven.neoforged.net/releases/net/neoforged/neoforge";

fn dl_err(e: crate::download::DownloadError) -> CoreError {
    CoreError::Invalid(e.to_string())
}

/// `1.21.4` becomes `21.4.`, `1.21` becomes `21.0.`, and the year-style `26.3` stays `26.3.`.
pub fn neoforge_prefix(mc: &str) -> String {
    let parts: Vec<&str> = mc.split('.').collect();
    match parts.as_slice() {
        ["1", minor] => format!("{minor}.0."),
        ["1", minor, patch] => format!("{minor}.{patch}."),
        _ => format!("{mc}."),
    }
}

/// Versions from the NeoForge `maven-metadata.xml` that belong to `mc`, newest first.
pub fn parse_neoforge_versions(xml: &str, mc: &str) -> Vec<(String, bool)> {
    let prefix = neoforge_prefix(mc);
    let mut out: Vec<(String, bool)> = xml
        .split("<version>")
        .skip(1)
        .filter_map(|s| s.split("</version>").next())
        .filter(|v| v.starts_with(&prefix))
        .map(|v| (v.to_string(), !v.contains('-')))
        .collect();
    out.reverse();
    out
}

/// `promos` from Forge's promotions_slim.json: `<mc>-latest` and `<mc>-recommended`.
pub fn parse_forge_promos(json: &str, mc: &str) -> Result<Vec<(String, bool)>, CoreError> {
    let v: serde_json::Value =
        serde_json::from_str(json).map_err(|e| CoreError::Config(e.to_string()))?;
    let promos = v
        .get("promos")
        .ok_or_else(|| CoreError::Config("no promos".into()))?;
    let get = |k: &str| {
        promos
            .get(format!("{mc}-{k}"))
            .and_then(|x| x.as_str())
            .map(str::to_string)
    };
    let (latest, rec) = (get("latest"), get("recommended"));
    let mut out = Vec::new();
    if let Some(l) = &latest {
        out.push((l.clone(), rec.is_none() || rec.as_deref() == Some(l)));
    }
    if let Some(r) = rec {
        if latest.as_deref() != Some(&r) {
            out.push((r, true));
        }
    }
    Ok(out)
}

pub async fn versions(
    dl: &Downloader,
    kind: LoaderKind,
    mc: &str,
) -> Result<Vec<(String, bool)>, CoreError> {
    let list = match kind {
        LoaderKind::Forge => parse_forge_promos(
            &dl.get_text(FORGE_PROMOS, NetPurpose::VersionManifest)
                .await
                .map_err(dl_err)?,
            mc,
        )?,
        LoaderKind::Neoforge => parse_neoforge_versions(
            &dl.get_text(
                &format!("{NEOFORGE_MAVEN}/maven-metadata.xml"),
                NetPurpose::VersionManifest,
            )
            .await
            .map_err(dl_err)?,
            mc,
        ),
        _ => Vec::new(),
    };
    if list.is_empty() {
        return Err(CoreError::NotFound(format!(
            "no {} build for Minecraft {mc}",
            kind.label()
        )));
    }
    Ok(list)
}

pub fn installer_url(kind: LoaderKind, mc: &str, version: &str) -> String {
    match kind {
        LoaderKind::Neoforge => {
            format!("{NEOFORGE_MAVEN}/{version}/neoforge-{version}-installer.jar")
        }
        _ => format!("{FORGE_MAVEN}/{mc}-{version}/forge-{mc}-{version}-installer.jar"),
    }
}

/// Pre-1.6 forge: download the universal (1.5.x) or client (1.1-1.4) zip and
/// merge it into the minecraft jar. Returns the new profile id, or None when
/// neither zip exists at the plain coordinate.
async fn install_jar_mod(
    layout: &Layout,
    dl: &Downloader,
    mc: &str,
    version: &str,
) -> Result<Option<String>, CoreError> {
    let mut zip_path: Option<PathBuf> = None;
    for suffix in ["universal", "client"] {
        let url = format!("{FORGE_MAVEN}/{mc}-{version}/forge-{mc}-{version}-{suffix}.zip");
        let dest = layout
            .cache()
            .join("installers")
            .join(url.rsplit('/').next().unwrap_or("forge.zip"));
        if dl
            .run(vec![Job::new(&url, &dest, NetPurpose::GameFiles)], None)
            .await
            .is_ok()
        {
            zip_path = Some(dest);
            break;
        }
    }
    let Some(zip_path) = zip_path else {
        return Ok(None);
    };
    let id = format!("{mc}-forge-{version}");
    // The vanilla jar the zip patches.
    let vanilla_jar = layout.version_jar(mc);
    if !vanilla_jar.exists() {
        let text = std::fs::read_to_string(layout.version_json(mc))?;
        let v: serde_json::Value =
            serde_json::from_str(&text).map_err(|e| CoreError::Config(e.to_string()))?;
        let url = v["downloads"]["client"]["url"]
            .as_str()
            .ok_or_else(|| CoreError::Invalid("vanilla version has no client download".into()))?;
        let mut job = Job::new(url, &vanilla_jar, NetPurpose::GameFiles);
        if let Some(h) = v["downloads"]["client"]["sha1"].as_str() {
            job = job.sha1(h);
        }
        dl.run(vec![job], None).await.map_err(dl_err)?;
    }
    let merged = layout.version_jar(&id);
    merge_jar_mod(&vanilla_jar, &zip_path, &merged)?;
    // The profile json is the vanilla json under the forge id; the merged jar
    // next to it is what install() picks up.
    let mut v: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(layout.version_json(mc))?)
            .map_err(|e| CoreError::Config(e.to_string()))?;
    v["id"] = serde_json::Value::String(id.clone());
    let path = layout.version_json(&id);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(
        &path,
        serde_json::to_string_pretty(&v).map_err(|e| CoreError::Config(e.to_string()))?,
    )?;
    Ok(Some(id))
}

/// Overlay `patch` onto `vanilla`, stripping jar signatures: the patched
/// classes no longer match Mojang's signature, and a sealed package would
/// refuse to load. Written to a temp file first.
fn merge_jar_mod(vanilla: &Path, patch: &Path, out: &Path) -> Result<(), CoreError> {
    use std::io::Read;
    let mut src = zip::ZipArchive::new(std::fs::File::open(vanilla)?)
        .map_err(|e| CoreError::Invalid(e.to_string()))?;
    let mut patch = zip::ZipArchive::new(std::fs::File::open(patch)?)
        .map_err(|e| CoreError::Invalid(e.to_string()))?;
    if let Some(dir) = out.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let tmp = out.with_extension("part");
    let mut w = zip::ZipWriter::new(std::fs::File::create(&tmp)?);
    let opts = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);
    let is_signature = |name: &str| {
        let u = name.to_uppercase();
        u.starts_with("META-INF/")
            && (u.ends_with(".SF") || u.ends_with(".RSA") || u.ends_with(".DSA"))
    };
    let mut patched = std::collections::HashSet::new();
    for i in 0..patch.len() {
        let mut e = patch
            .by_index(i)
            .map_err(|e| CoreError::Invalid(e.to_string()))?;
        let name = e
            .name()
            .map(|n| n.into_owned())
            .map_err(|e| CoreError::Invalid(e.to_string()))?;
        patched.insert(name.clone());
        if is_signature(&name) {
            continue;
        }
        w.start_file(&name, opts)
            .map_err(|e| CoreError::Invalid(e.to_string()))?;
        std::io::copy(&mut e, &mut w)?;
    }
    for i in 0..src.len() {
        let mut e = src
            .by_index(i)
            .map_err(|e| CoreError::Invalid(e.to_string()))?;
        let name = e
            .name()
            .map(|n| n.into_owned())
            .map_err(|e| CoreError::Invalid(e.to_string()))?;
        if patched.contains(&name) || is_signature(&name) {
            continue;
        }
        let mut buf = Vec::new();
        e.read_to_end(&mut buf)?;
        w.start_file(&name, opts)
            .map_err(|e| CoreError::Invalid(e.to_string()))?;
        std::io::Write::write_all(&mut w, &buf)?;
    }
    w.finish().map_err(|e| CoreError::Invalid(e.to_string()))?;
    std::fs::rename(&tmp, out)?;
    Ok(())
}

const FORGE_MAVEN_METADATA: &str =
    "https://maven.minecraftforge.net/net/minecraftforge/forge/maven-metadata.xml";

/// The exact maven coordinate for `<mc>-<version>`, allowing an era suffix
/// (1.7.2-10.12.2.1161-mc172, 1.10-12.18.0.2000-1.10.0).
pub fn maven_version_in(metadata: &str, mc: &str, version: &str) -> Option<String> {
    let base = format!("{mc}-{version}");
    let mut prefixed = None;
    for line in metadata.lines() {
        let Some(v) = line
            .trim()
            .strip_prefix("<version>")
            .and_then(|l| l.strip_suffix("</version>"))
        else {
            continue;
        };
        if v == base {
            return None; // the plain coordinate exists, no lookup was needed
        }
        if prefixed.is_none() && v.starts_with(&format!("{base}-")) {
            prefixed = Some(v.to_string());
        }
    }
    prefixed
}

async fn resolve_maven_version(dl: &Downloader, mc: &str, version: &str) -> Option<String> {
    let text = dl
        .get_text(FORGE_MAVEN_METADATA, NetPurpose::VersionManifest)
        .await
        .ok()?;
    maven_version_in(&text, mc, version)
        .map(|v| v.strip_prefix(&format!("{mc}-")).unwrap_or(&v).to_string())
}

/// Old Forge builds (1.7.x to 1.10) were published with the Minecraft version added again at the
/// end of the version, e.g. `1.7.10-10.13.4.1614-1.7.10`. Newest-style URL first, old style second.
pub fn installer_url_candidates(kind: LoaderKind, mc: &str, version: &str) -> Vec<String> {
    let mut out = vec![installer_url(kind, mc, version)];
    if kind == LoaderKind::Forge {
        let v = format!("{version}-{mc}");
        out.push(installer_url(kind, mc, &v));
    }
    out
}

/// The folder name the installer wrote under `versions/`, if any.
pub fn find_profile(layout: &Layout, kind: LoaderKind, version: &str) -> Option<String> {
    let want = if kind == LoaderKind::Neoforge {
        "neoforge"
    } else {
        "forge"
    };
    std::fs::read_dir(layout.versions())
        .ok()?
        .flatten()
        .filter_map(|e| e.file_name().into_string().ok())
        .find(|n| {
            n.to_lowercase().contains(want)
                && n.contains(version)
                && layout.version_json(n).exists()
        })
}

/// Download the installer and run it once. Does nothing when the profile already exists.
pub async fn ensure_installed(
    layout: &Layout,
    dl: &Downloader,
    kind: LoaderKind,
    mc: &str,
    version: &str,
) -> Result<String, CoreError> {
    if let Some(id) = find_profile(layout, kind, version) {
        if generated_libs_present(layout, &id) {
            return Ok(id);
        }
        // An interrupted installer can leave the profile json without the
        // jars its processors generate (empty-url entries). Wipe and re-run.
        let _ = std::fs::remove_dir_all(layout.versions().join(&id));
    }
    let mut jar: PathBuf = PathBuf::new();
    let mut last_err = None;
    for url in installer_url_candidates(kind, mc, version) {
        jar = layout
            .cache()
            .join("installers")
            .join(url.rsplit('/').next().unwrap_or("installer.jar"));
        match dl
            .run(vec![Job::new(&url, &jar, NetPurpose::GameFiles)], None)
            .await
        {
            Ok(_) => {
                last_err = None;
                break;
            }
            Err(e) => last_err = Some(e),
        }
    }
    if last_err.is_some() {
        // Era-specific maven coordinates (1.7.2 -> -mc172, 1.10 -> -1.10.0):
        // resolve the real version string from the forge maven metadata.
        if let Some(v) = resolve_maven_version(dl, mc, version).await {
            let url = installer_url(kind, mc, &v);
            jar = layout
                .cache()
                .join("installers")
                .join(url.rsplit('/').next().unwrap_or("installer.jar"));
            if dl
                .run(vec![Job::new(&url, &jar, NetPurpose::GameFiles)], None)
                .await
                .is_ok()
            {
                last_err = None;
            }
        }
    }
    if last_err.is_some() {
        // Pre-1.6 Forge has no installer at all: it is a jar mod, a zip
        // merged into the minecraft jar.
        if let Some(id) = install_jar_mod(layout, dl, mc, version).await? {
            return Ok(id);
        }
    }
    if let Some(e) = last_err {
        return Err(dl_err(e));
    }

    // Installers for Forge 1.7 to 1.11 cannot run headless; their install_profile.json already holds
    // the version json, so write that and let the launcher fetch the libraries.
    if let Some(id) = install_old_profile(layout, &jar)? {
        return Ok(id);
    }
    let found = java::detect(layout).await;
    let java = match java::pick(&found, 17) {
        Some(j) => j.clone(),
        None => java::install_managed(layout, dl, java::ADOPTIUM_API, 21).await?,
    };
    std::fs::create_dir_all(layout.root())?;
    // The installer refuses a folder that is not a launcher folder.
    let profiles = layout.root().join("launcher_profiles.json");
    if !profiles.exists() {
        std::fs::write(&profiles, "{\"profiles\":{}}")?;
    }
    run_installer(&java.path, &jar, layout.root()).await?;
    find_profile(layout, kind, version).ok_or_else(|| {
        CoreError::Invalid("the installer finished but wrote no version profile".into())
    })
}

/// Every jar the profile's processors were supposed to generate (library
/// entries with an empty download url) exists on disk.
fn generated_libs_present(layout: &Layout, id: &str) -> bool {
    let Ok(text) = std::fs::read_to_string(layout.version_json(id)) else {
        return false;
    };
    let Ok(v) = serde_json::from_str::<serde_json::Value>(&text) else {
        return false;
    };
    v["libraries"]
        .as_array()
        .map(|libs| {
            libs.iter().all(|l| {
                let generated = l["downloads"]["artifact"]["url"].as_str() == Some("");
                if !generated {
                    return true;
                }
                l["name"]
                    .as_str()
                    .and_then(maven_rel_path)
                    .map(|rel| layout.libraries().join(rel).exists())
                    .unwrap_or(false)
            })
        })
        .unwrap_or(true)
}

/// Old-style installer: take `versionInfo` from install_profile.json as the version json.
/// Returns None when the installer is the new style (no `versionInfo`).
fn install_old_profile(layout: &Layout, jar: &Path) -> Result<Option<String>, CoreError> {
    let text = match read_zip_text(jar, "install_profile.json") {
        Some(t) => t,
        None => return Ok(None),
    };
    // The Forge jar itself is inside the installer, not on a server.
    if let Ok(v) = serde_json::from_str::<serde_json::Value>(&text) {
        let inst = &v["install"];
        if let (Some(coord), Some(file)) = (inst["path"].as_str(), inst["filePath"].as_str()) {
            if let Some(rel) = maven_rel_path(coord) {
                let dest = layout.libraries().join(rel);
                if !dest.exists() {
                    if let Some(bytes) = read_zip_bytes(jar, file) {
                        if let Some(parent) = dest.parent() {
                            std::fs::create_dir_all(parent)?;
                        }
                        std::fs::write(dest, bytes)?;
                    }
                }
            }
        }
    }
    old_profile_version(&text, |id, json| {
        let path = layout.version_json(id);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(path, json)?;
        Ok(())
    })
}

/// Pure part of [`install_old_profile`]: find `versionInfo`, hand its id and json to `write`.
pub fn old_profile_version(
    profile_json: &str,
    write: impl FnOnce(&str, &str) -> Result<(), CoreError>,
) -> Result<Option<String>, CoreError> {
    let v: serde_json::Value =
        serde_json::from_str(profile_json).map_err(|e| CoreError::Config(e.to_string()))?;
    let Some(info) = v.get("versionInfo") else {
        return Ok(None);
    };
    let id = info
        .get("id")
        .and_then(|x| x.as_str())
        .ok_or_else(|| CoreError::Invalid("install_profile.json has no version id".into()))?
        .to_string();
    write(&id, &info.to_string())?;
    Ok(Some(id))
}

/// `group:artifact:version` as `group/artifact/version/artifact-version.jar`.
pub fn maven_rel_path(coord: &str) -> Option<String> {
    let mut p = coord.split(':');
    let (g, a, v) = (p.next()?, p.next()?, p.next()?);
    let classifier = p.next().map(|c| format!("-{c}")).unwrap_or_default();
    Some(format!(
        "{}/{a}/{v}/{a}-{v}{classifier}.jar",
        g.replace('.', "/")
    ))
}

fn read_zip_bytes(jar: &Path, name: &str) -> Option<Vec<u8>> {
    use std::io::Read;
    let mut z = zip::ZipArchive::new(std::fs::File::open(jar).ok()?).ok()?;
    let mut f = z.by_name(name).ok()?;
    let mut out = Vec::new();
    f.read_to_end(&mut out).ok()?;
    Some(out)
}

fn read_zip_text(jar: &Path, name: &str) -> Option<String> {
    use std::io::Read;
    let mut z = zip::ZipArchive::new(std::fs::File::open(jar).ok()?).ok()?;
    let mut f = z.by_name(name).ok()?;
    let mut out = String::new();
    f.read_to_string(&mut out).ok()?;
    Some(out)
}

async fn run_installer(java: &Path, jar: &Path, target: &Path) -> Result<(), CoreError> {
    let out = tokio::process::Command::new(java)
        .arg("-jar")
        .arg(jar)
        .arg("--installClient")
        .arg(target)
        .output()
        .await?;
    if !out.status.success() {
        let tail: String = String::from_utf8_lossy(&out.stdout)
            .lines()
            .rev()
            .take(6)
            .collect::<Vec<_>>()
            .join("\n");
        return Err(CoreError::Invalid(format!(
            "the loader installer failed:\n{tail}"
        )));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn old_installer_profile_gives_the_version_json() {
        let json = r#"{"install":{},"versionInfo":{"id":"1.7.10-Forge10.13.4.1614-1.7.10","libraries":[]}}"#;
        let mut got = None;
        let id = old_profile_version(json, |i, j| {
            got = Some((i.to_string(), j.to_string()));
            Ok(())
        })
        .unwrap();
        assert_eq!(id.as_deref(), Some("1.7.10-Forge10.13.4.1614-1.7.10"));
        assert!(got.unwrap().1.contains("libraries"));
        assert_eq!(
            old_profile_version(r#"{"data":{}}"#, |_, _| Ok(())).unwrap(),
            None
        );
    }

    #[test]
    fn maven_paths() {
        assert_eq!(
            maven_rel_path("net.minecraftforge:forge:1.7.10-10.13.4.1614-1.7.10").unwrap(),
            "net/minecraftforge/forge/1.7.10-10.13.4.1614-1.7.10/forge-1.7.10-10.13.4.1614-1.7.10.jar"
        );
        assert!(maven_rel_path("nope").is_none());
    }

    #[test]
    fn old_forge_has_a_second_installer_url() {
        let c = installer_url_candidates(LoaderKind::Forge, "1.7.10", "10.13.4.1614");
        assert_eq!(c.len(), 2);
        assert!(c[1].ends_with("forge-1.7.10-10.13.4.1614-1.7.10-installer.jar"));
        assert_eq!(
            installer_url_candidates(LoaderKind::Neoforge, "1.21.4", "21.4.1").len(),
            1
        );
    }

    #[test]
    fn neoforge_prefix_follows_the_mc_version() {
        assert_eq!(neoforge_prefix("1.21.4"), "21.4.");
        assert_eq!(neoforge_prefix("1.21"), "21.0.");
        assert_eq!(neoforge_prefix("26.3"), "26.3.");
    }

    #[test]
    fn neoforge_versions_are_filtered_and_newest_first() {
        let xml = "<versions><version>21.4.1</version><version>21.4.2-beta</version><version>21.1.9</version><version>21.4.10</version></versions>";
        let v = parse_neoforge_versions(xml, "1.21.4");
        assert_eq!(
            v,
            vec![
                ("21.4.10".to_string(), true),
                ("21.4.2-beta".to_string(), false),
                ("21.4.1".to_string(), true)
            ]
        );
    }

    #[test]
    fn forge_promos_mark_the_recommended_build_stable() {
        let j = r#"{"promos":{"1.20.1-latest":"47.4.29","1.20.1-recommended":"47.4.28","1.21.4-latest":"54.1.22","1.21.4-recommended":"54.1.22"}}"#;
        assert_eq!(
            parse_forge_promos(j, "1.20.1").unwrap(),
            vec![("47.4.29".into(), false), ("47.4.28".into(), true)]
        );
        assert_eq!(
            parse_forge_promos(j, "1.21.4").unwrap(),
            vec![("54.1.22".into(), true)]
        );
        assert!(parse_forge_promos(j, "1.2").unwrap().is_empty());
    }

    #[test]
    fn installer_urls() {
        assert_eq!(
            installer_url(LoaderKind::Forge, "1.20.1", "47.4.28"),
            "https://maven.minecraftforge.net/net/minecraftforge/forge/1.20.1-47.4.28/forge-1.20.1-47.4.28-installer.jar"
        );
        assert!(installer_url(LoaderKind::Neoforge, "1.21.4", "21.4.157")
            .ends_with("/21.4.157/neoforge-21.4.157-installer.jar"));
    }
}

#[cfg(test)]
mod maven_version_tests {
    #[test]
    fn era_suffixed_coordinates_resolve() {
        let meta = "<metadata><versioning><versions>
<version>1.7.2-10.12.2.1147</version>
<version>1.7.2-10.12.2.1161-mc172</version>
<version>1.10-12.18.0.2000-1.10.0</version>
<version>1.21.1-52.1.20</version>
</versions></versioning></metadata>";
        assert_eq!(
            super::maven_version_in(meta, "1.7.2", "10.12.2.1161"),
            Some("1.7.2-10.12.2.1161-mc172".to_string())
        );
        assert_eq!(
            super::maven_version_in(meta, "1.10", "12.18.0.2000"),
            Some("1.10-12.18.0.2000-1.10.0".to_string())
        );
        // The plain coordinate exists: no suffixed lookup wanted.
        assert_eq!(super::maven_version_in(meta, "1.21.1", "52.1.20"), None);
        assert_eq!(super::maven_version_in(meta, "1.7.2", "10.12.2.9999"), None);
    }
}

#[cfg(test)]
mod jar_mod_tests {
    use std::io::Write;

    fn make_zip(path: &std::path::Path, entries: &[(&str, &[u8])]) {
        let mut w = zip::ZipWriter::new(std::fs::File::create(path).unwrap());
        let o = zip::write::SimpleFileOptions::default();
        for (name, bytes) in entries {
            w.start_file(*name, o).unwrap();
            w.write_all(bytes).unwrap();
        }
        w.finish().unwrap();
    }

    #[test]
    fn jar_mod_overlays_classes_and_strips_signatures() {
        let dir = std::env::temp_dir().join(format!("koko-jarmod-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let vanilla = dir.join("vanilla.jar");
        let patch = dir.join("forge.zip");
        let out = dir.join("out.jar");
        make_zip(
            &vanilla,
            &[
                ("META-INF/MANIFEST.MF", b"Manifest-Version: 1.0"),
                ("META-INF/MOJANGCS.SF", b"signature"),
                ("META-INF/MOJANGCS.RSA", b"rsa"),
                ("net/minecraft/Minecraft.class", b"old"),
                ("a.class", b"a"),
            ],
        );
        make_zip(
            &patch,
            &[
                ("net/minecraft/Minecraft.class", b"patched"),
                ("cpw/mods/fml/FML.class", b"fml"),
            ],
        );
        super::merge_jar_mod(&vanilla, &patch, &out).unwrap();
        let mut z = zip::ZipArchive::new(std::fs::File::open(&out).unwrap()).unwrap();
        let names: Vec<String> = (0..z.len())
            .map(|i| {
                z.by_index(i)
                    .unwrap()
                    .name()
                    .map(|n| n.into_owned())
                    .unwrap()
            })
            .collect();
        assert!(!names
            .iter()
            .any(|n| n.ends_with(".SF") || n.ends_with(".RSA")));
        assert!(names.contains(&"META-INF/MANIFEST.MF".to_string()));
        assert!(names.contains(&"cpw/mods/fml/FML.class".to_string()));
        use std::io::Read;
        let mut s = String::new();
        z.by_name("net/minecraft/Minecraft.class")
            .unwrap()
            .read_to_string(&mut s)
            .unwrap();
        assert_eq!(s, "patched");
        let _ = std::fs::remove_dir_all(&dir);
    }
}

/// FML relaunch libraries for jar-mod-era forge (MC 1.4.4-1.5.2), with the
/// sha1 FML itself verifies against. FML downloads these from
/// files.minecraftforge.net at first launch; that host is gone, so the game
/// process stays alive but never starts. MultiMC's mirror carries the same
/// files (verified byte-identical against FML's expected sha1); Prism's is
/// the fallback.
const FML_LIBS_1_4: &[(&str, &str)] = &[
    ("argo-2.25.jar", "bb672829fde76cb163004752b86b0484bd0a7f4b"),
    (
        "asm-all-4.0.jar",
        "98308890597acb64047f7e896638e0d98753ae82",
    ),
    (
        "bcprov-jdk15on-147.jar",
        "b6f5d9926b0afbde9f4dbe3db88c5247be7794bb",
    ),
    (
        "guava-12.0.1.jar",
        "b8e78b9af7bf45900e14c6f958486b6ca682195f",
    ),
];
const FML_LIBS_1_5: &[(&str, &str)] = &[
    (
        "argo-small-3.2.jar",
        "58912ea2858d168c50781f956fa5b59f0f7c6b51",
    ),
    (
        "asm-all-4.1.jar",
        "054986e962b88d8660ae4566475658469595ef58",
    ),
    (
        "bcprov-jdk15on-148.jar",
        "960dea7c9181ba0b17e8bab0c06a43f0a5f04e65",
    ),
    (
        "guava-14.0-rc3.jar",
        "931ae21fa8014c3ce686aaa621eae565fefb1a6a",
    ),
    (
        "scala-library.jar",
        "458d046151ad179c85429ed7420ffb1eaf6ddf85",
    ),
];
const FML_LIB_MIRRORS: &[&str] = &[
    "https://files.multimc.org/fmllibs",
    "https://files.prismlauncher.org/fmllibs",
];

/// Pre-seed `<game>/lib` with the FML relaunch libraries for jar-mod-era
/// forge. Files already present with the right sha1 are left alone (the
/// downloader skips them). Other versions need nothing.
pub async fn ensure_fml_libs(dl: &Downloader, game_dir: &Path, mc: &str) -> Result<(), CoreError> {
    let libs = if mc.starts_with("1.3.") || mc.starts_with("1.4.") {
        FML_LIBS_1_4
    } else if mc.starts_with("1.5") {
        FML_LIBS_1_5
    } else {
        return Ok(());
    };
    let dir = game_dir.join("lib");
    std::fs::create_dir_all(&dir)?;
    // FML 7.7+ (forge for 1.5.x) also downloads the deobfuscation data for
    // its MC version; same dead host, same treatment.
    let deobf_sha1 = match mc {
        "1.5.1" => Some("22e221a0d89516c1f721d6cab056a7e37471d0a6"),
        "1.5.2" => Some("446e55cd986582c70fcf12cb27bc00114c5adfd9"),
        _ => None,
    };
    let deobf: Vec<(String, &str)> = deobf_sha1
        .map(|h| (format!("deobfuscation_data_{mc}.zip"), h))
        .into_iter()
        .collect();
    for (name, sha1) in libs.iter().map(|(n, h)| (n.to_string(), *h)).chain(deobf) {
        let dest = dir.join(&name);
        let mut got = false;
        let mut last = None;
        for base in FML_LIB_MIRRORS {
            let job = Job::new(format!("{base}/{name}"), &dest, NetPurpose::GameFiles).sha1(sha1);
            match dl.run(vec![job], None).await {
                Ok(_) => {
                    got = true;
                    break;
                }
                Err(e) => last = Some(e),
            }
        }
        if !got {
            let _ = std::fs::remove_file(&dest);
            return Err(CoreError::Invalid(format!(
                "could not fetch FML library {name}: {}",
                last.map(|e| e.to_string()).unwrap_or_default()
            )));
        }
    }
    Ok(())
}

#[cfg(test)]
mod fml_libs_tests {
    #[test]
    fn fml_lib_pins_are_sha1() {
        for (name, sha1) in super::FML_LIBS_1_4.iter().chain(super::FML_LIBS_1_5) {
            assert!(name.ends_with(".jar"));
            assert_eq!(sha1.len(), 40);
            assert!(sha1.chars().all(|c| c.is_ascii_hexdigit()));
        }
        assert!(super::FML_LIB_MIRRORS
            .iter()
            .all(|m| m.starts_with("https://")));
    }
}
