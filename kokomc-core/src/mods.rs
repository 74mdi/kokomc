//! The mods folder: listing, enabling and disabling, metadata from the jars, duplicate detection.

use crate::CoreError;
use serde::Deserialize;
use std::collections::BTreeMap;
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ModMeta {
    pub id: String,
    pub name: String,
    pub version: String,
    pub description: String,
    pub authors: Vec<String>,
    /// `fabric`, `quilt`, `forge`, `neoforge` or empty when no metadata was found.
    pub loader: String,
    /// Where the mod runs: `client`, `server`, `both`, or empty when the jar
    /// does not say. Only Fabric's `environment` field declares this today.
    pub side: String,
    /// Required dependencies (mod id -> version range), Fabric only so far.
    pub depends: BTreeMap<String, String>,
    /// Mod ids this jar says it cannot run with, Fabric only so far.
    pub breaks: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocalMod {
    pub path: PathBuf,
    pub file_name: String,
    pub enabled: bool,
    pub meta: ModMeta,
}

#[derive(Debug, Deserialize)]
struct FabricJson {
    id: String,
    #[serde(default)]
    name: String,
    #[serde(default)]
    version: String,
    #[serde(default)]
    description: String,
    #[serde(default)]
    authors: Vec<serde_json::Value>,
    #[serde(default)]
    environment: String,
    #[serde(default)]
    depends: BTreeMap<String, String>,
    #[serde(default)]
    breaks: Vec<String>,
}

/// Fabric's `environment` value as a side word: `*` means both, empty means undeclared.
fn side_of(environment: &str) -> String {
    match environment {
        "*" => "both".into(),
        "client" | "server" => environment.into(),
        _ => String::new(),
    }
}

fn author_names(v: &[serde_json::Value]) -> Vec<String> {
    v.iter()
        .filter_map(|a| match a {
            serde_json::Value::String(s) => Some(s.clone()),
            serde_json::Value::Object(o) => o
                .get("name")
                .and_then(|n| n.as_str())
                .map(|s| s.to_string()),
            _ => None,
        })
        .collect()
}

fn read_entry(z: &mut zip::ZipArchive<fs::File>, name: &str) -> Option<String> {
    let mut f = z.by_name(name).ok()?;
    let mut s = String::new();
    f.read_to_string(&mut s).ok()?;
    Some(s)
}

/// The value of `key = "value"` inside a `[[mods]]` block, which is all we need from `mods.toml`.
fn toml_mods_meta(text: &str, loader: &str) -> Option<ModMeta> {
    let v: toml::Value = toml::from_str(text).ok()?;
    let m = v.get("mods")?.as_array()?.first()?;
    let s = |k: &str| m.get(k).and_then(|x| x.as_str()).unwrap_or("").to_string();
    let authors = v
        .get("authors")
        .and_then(|a| a.as_str())
        .or_else(|| m.get("authors").and_then(|a| a.as_str()))
        .map(|a| vec![a.to_string()])
        .unwrap_or_default();
    Some(ModMeta {
        id: s("modId"),
        name: s("displayName"),
        version: s("version"),
        description: s("description").trim().to_string(),
        authors,
        loader: loader.into(),
        ..Default::default()
    })
}

pub fn read_meta(jar: &Path) -> ModMeta {
    let Ok(file) = fs::File::open(jar) else {
        return ModMeta::default();
    };
    let Ok(mut z) = zip::ZipArchive::new(file) else {
        return ModMeta::default();
    };
    for (entry, loader) in [("fabric.mod.json", "fabric"), ("quilt.mod.json", "quilt")] {
        if let Some(text) = read_entry(&mut z, entry) {
            if loader == "quilt" {
                if let Ok(v) = serde_json::from_str::<serde_json::Value>(&text) {
                    let ql = &v["quilt_loader"];
                    let s = |p: &serde_json::Value| p.as_str().unwrap_or("").to_string();
                    return ModMeta {
                        id: s(&ql["id"]),
                        name: s(&ql["metadata"]["name"]),
                        version: s(&ql["version"]),
                        description: s(&ql["metadata"]["description"]),
                        authors: Vec::new(),
                        loader: "quilt".into(),
                        ..Default::default()
                    };
                }
            } else if let Ok(f) = serde_json::from_str::<FabricJson>(&text) {
                return ModMeta {
                    name: if f.name.is_empty() {
                        f.id.clone()
                    } else {
                        f.name
                    },
                    id: f.id,
                    version: f.version,
                    description: f.description,
                    authors: author_names(&f.authors),
                    loader: "fabric".into(),
                    side: side_of(&f.environment),
                    depends: f.depends,
                    breaks: f.breaks,
                };
            }
        }
    }
    for (entry, loader) in [
        ("META-INF/neoforge.mods.toml", "neoforge"),
        ("META-INF/mods.toml", "forge"),
    ] {
        if let Some(text) = read_entry(&mut z, entry) {
            if let Some(mut m) = toml_mods_meta(&text, loader) {
                m.version = fill_version_template(&m.version, &mut z, jar);
                return m;
            }
        }
    }
    ModMeta::default()
}

/// Forge lets a mod write `${file.jarVersion}` where its version goes and fills it from the jar's
/// own manifest when the game loads it. Nothing fills it in a launcher, so the token reached the
/// mod list and read as part of the name ("Protect Your Moa ${file.jarVersion}"). The manifest's
/// Implementation-Version goes in its place; with no manifest the token is dropped rather than
/// printed, along with the separator it left behind.
fn fill_version_template(version: &str, z: &mut zip::ZipArchive<fs::File>, jar: &Path) -> String {
    if !version.contains("${") {
        return version.to_string();
    }
    let from_manifest = read_entry(z, "META-INF/MANIFEST.MF").and_then(|t| {
        t.lines().find_map(|l| {
            l.strip_prefix("Implementation-Version:")
                .map(|v| v.trim().to_string())
        })
    });
    let from_name = || {
        let stem = jar.file_stem()?.to_string_lossy().to_string();
        let parts: Vec<&str> = stem.split('-').collect();
        let start = parts
            .iter()
            .position(|p| p.starts_with(|c: char| c.is_ascii_digit()))?;
        Some(parts[start..].join("-"))
    };
    match from_manifest.filter(|v| !v.is_empty()).or_else(from_name) {
        Some(v) => version.replace("${file.jarVersion}", &v),
        None => version
            .replace("${file.jarVersion}", "")
            .trim_end_matches(['-', '+', '_', ' '])
            .to_string(),
    }
}

/// Which zip entry holds the icon, from the first metadata file the jar has:
/// Fabric's `icon` (a path string, or a size map where the largest size wins),
/// Quilt's `metadata.icon`, or `logoFile` in a Forge/NeoForge mods.toml.
fn icon_entry_name(z: &mut zip::ZipArchive<fs::File>) -> Option<String> {
    if let Some(text) = read_entry(z, "fabric.mod.json") {
        let v: serde_json::Value = serde_json::from_str(&text).ok()?;
        let icon = &v["icon"];
        if let Some(s) = icon.as_str() {
            return Some(s.to_string());
        }
        let mut best: Option<(u64, String)> = None;
        for (size, path) in icon.as_object()? {
            if let Some(p) = path.as_str() {
                let n = size.parse::<u64>().unwrap_or(0);
                if best.as_ref().is_none_or(|(bs, _)| n >= *bs) {
                    best = Some((n, p.to_string()));
                }
            }
        }
        return best.map(|(_, p)| p);
    }
    if let Some(text) = read_entry(z, "quilt.mod.json") {
        let v: serde_json::Value = serde_json::from_str(&text).ok()?;
        return v["quilt_loader"]["metadata"]["icon"]
            .as_str()
            .map(|s| s.to_string());
    }
    for entry in ["META-INF/neoforge.mods.toml", "META-INF/mods.toml"] {
        if let Some(text) = read_entry(z, entry) {
            let v: toml::Value = toml::from_str(&text).ok()?;
            return v
                .get("logoFile")
                .and_then(|x| x.as_str())
                .map(|s| s.to_string());
        }
    }
    None
}

/// The icon image embedded in the jar, if the metadata points at one and the
/// entry is there and under 1 MiB. Jars with no declared icon and plain
/// packs fall back to `pack.png`. `None` means the file carries no icon:
/// the caller shows the item name without an image rather than inventing one.
pub fn read_icon(jar: &Path) -> Option<Vec<u8>> {
    let file = fs::File::open(jar).ok()?;
    let mut z = zip::ZipArchive::new(file).ok()?;
    let name = icon_entry_name(&mut z).unwrap_or_else(|| "pack.png".to_string());
    let mut f = z.by_name(&name).ok()?;
    if f.size() > 1024 * 1024 {
        return None;
    }
    let mut buf = Vec::new();
    f.read_to_end(&mut buf).ok()?;
    if buf.is_empty() {
        None
    } else {
        Some(buf)
    }
}

/// Every `.jar` and `.jar.disabled` in the folder, sorted by file name.
pub fn list(mods_dir: &Path) -> Vec<LocalMod> {
    let Ok(rd) = fs::read_dir(mods_dir) else {
        return Vec::new();
    };
    let mut out: Vec<LocalMod> = rd
        .filter_map(|e| e.ok())
        .filter_map(|e| {
            let path = e.path();
            let file_name = e.file_name().to_string_lossy().to_string();
            let lower = file_name.to_lowercase();
            let enabled = lower.ends_with(".jar") || lower.ends_with(".zip");
            let disabled = lower.ends_with(".jar.disabled") || lower.ends_with(".zip.disabled");
            if !enabled && !disabled {
                return None;
            }
            let meta = read_meta(&path);
            Some(LocalMod {
                path,
                file_name,
                enabled,
                meta,
            })
        })
        .collect();
    out.sort_by_key(|m| m.file_name.to_lowercase());
    out
}

/// Enable or disable a mod by renaming it, the same way Prism does: `x.jar` and `x.jar.disabled`.
pub fn set_enabled(m: &LocalMod, enabled: bool) -> Result<PathBuf, CoreError> {
    let name = &m.file_name;
    let new_name = if enabled {
        name.strip_suffix(".disabled").unwrap_or(name).to_string()
    } else if name.to_lowercase().ends_with(".disabled") {
        name.clone()
    } else {
        format!("{name}.disabled")
    };
    let to = m.path.with_file_name(new_name);
    if to != m.path {
        fs::rename(&m.path, &to)?;
    }
    Ok(to)
}

/// A dependency problem among the enabled mods: a required mod id that is not
/// installed, or a mod another enabled mod says it cannot run with.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DepIssue {
    Missing {
        by: String,
        id: String,
        range: String,
    },
    Conflict {
        by: String,
        id: String,
        file: String,
    },
}

/// Ids the game or loader always provides; they are never a jar in the mods folder.
const PROVIDED: [&str; 4] = ["minecraft", "java", "fabricloader", "quilt_loader"];

/// Check declared dependencies between enabled mods. Only jars whose metadata
/// declares depends/breaks (Fabric today) take part; everything else is skipped.
pub fn deps_check(mods: &[LocalMod]) -> Vec<DepIssue> {
    let enabled: BTreeMap<&str, &LocalMod> = mods
        .iter()
        .filter(|m| m.enabled && !m.meta.id.is_empty())
        .map(|m| (m.meta.id.as_str(), m))
        .collect();
    let mut out = Vec::new();
    for m in mods.iter().filter(|m| m.enabled) {
        let by = if m.meta.id.is_empty() {
            m.file_name.clone()
        } else {
            m.meta.id.clone()
        };
        for (id, range) in &m.meta.depends {
            if PROVIDED.contains(&id.as_str()) || enabled.contains_key(id.as_str()) {
                continue;
            }
            out.push(DepIssue::Missing {
                by: by.clone(),
                id: id.clone(),
                range: range.clone(),
            });
        }
        for id in &m.meta.breaks {
            if let Some(other) = enabled.get(id.as_str()) {
                out.push(DepIssue::Conflict {
                    by: by.clone(),
                    id: id.clone(),
                    file: other.file_name.clone(),
                });
            }
        }
    }
    out
}

/// Mod ids that appear in more than one enabled jar.
pub fn duplicates(mods: &[LocalMod]) -> BTreeMap<String, Vec<String>> {
    let mut by_id: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for m in mods.iter().filter(|m| m.enabled && !m.meta.id.is_empty()) {
        by_id
            .entry(m.meta.id.clone())
            .or_default()
            .push(m.file_name.clone());
    }
    by_id.retain(|_, v| v.len() > 1);
    by_id
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn jar(path: &Path, entries: &[(&str, &str)]) {
        let mut z = zip::ZipWriter::new(fs::File::create(path).unwrap());
        for (n, d) in entries {
            z.start_file(*n, zip::write::SimpleFileOptions::default())
                .unwrap();
            z.write_all(d.as_bytes()).unwrap();
        }
        z.finish().unwrap();
    }

    #[test]
    fn falls_back_to_pack_png() {
        let d = tempfile::tempdir().unwrap();
        jar(&d.path().join("p.zip"), &[("pack.png", "PACK_ICON")]);
        assert_eq!(
            read_icon(&d.path().join("p.zip")),
            Some(b"PACK_ICON".to_vec())
        );
        jar(
            &d.path().join("n.jar"),
            &[("fabric.mod.json", r#"{"schemaVersion":1,"id":"x"}"#)],
        );
        assert_eq!(read_icon(&d.path().join("n.jar")), None);
    }

    #[test]
    fn reads_fabric_icon_string_and_size_map() {
        let d = tempfile::tempdir().unwrap();
        jar(
            &d.path().join("a.jar"),
            &[
                (
                    "fabric.mod.json",
                    r#"{"schemaVersion":1,"id":"x","icon":"assets/x/icon.png"}"#,
                ),
                ("assets/x/icon.png", "PNG_BYTES"),
            ],
        );
        assert_eq!(
            read_icon(&d.path().join("a.jar")),
            Some(b"PNG_BYTES".to_vec())
        );
        jar(
            &d.path().join("b.jar"),
            &[
                (
                    "fabric.mod.json",
                    r#"{"schemaVersion":1,"id":"x","icon":{"32":"assets/x/32.png","128":"assets/x/128.png"}}"#,
                ),
                ("assets/x/32.png", "SMALL"),
                ("assets/x/128.png", "BIG"),
            ],
        );
        // the largest declared size wins
        assert_eq!(read_icon(&d.path().join("b.jar")), Some(b"BIG".to_vec()));
    }

    #[test]
    fn no_icon_means_none() {
        let d = tempfile::tempdir().unwrap();
        jar(
            &d.path().join("c.jar"),
            &[("fabric.mod.json", r#"{"schemaVersion":1,"id":"x"}"#)],
        );
        assert_eq!(read_icon(&d.path().join("c.jar")), None);
        // icon declared but the entry is missing from the jar
        jar(
            &d.path().join("d.jar"),
            &[(
                "fabric.mod.json",
                r#"{"schemaVersion":1,"id":"x","icon":"gone.png"}"#,
            )],
        );
        assert_eq!(read_icon(&d.path().join("d.jar")), None);
    }

    #[test]
    fn reads_forge_logofile() {
        let d = tempfile::tempdir().unwrap();
        jar(
            &d.path().join("e.jar"),
            &[
                (
                    "META-INF/mods.toml",
                    "modLoader=\"javafml\"\nlogoFile=\"logo.png\"\n[[mods]]\nmodId=\"x\"\n",
                ),
                ("logo.png", "LOGO"),
            ],
        );
        assert_eq!(read_icon(&d.path().join("e.jar")), Some(b"LOGO".to_vec()));
    }

    #[test]
    fn a_forge_version_template_is_filled_or_dropped() {
        let d = tempfile::tempdir().unwrap();
        // The manifest has the version Forge would have substituted.
        jar(
            &d.path().join("Protect-Your-Moa-1.2.3.jar"),
            &[
                (
                    "META-INF/mods.toml",
                    "modLoader=\"javafml\"\n[[mods]]\nmodId=\"pym\"\ndisplayName=\"Protect Your Moa\"\nversion=\"${file.jarVersion}\"\n",
                ),
                ("META-INF/MANIFEST.MF", "Manifest-Version: 1.0\nImplementation-Version: 1.2.3\n"),
            ],
        );
        let m = read_meta(&d.path().join("Protect-Your-Moa-1.2.3.jar"));
        assert_eq!(m.version, "1.2.3");
        // No manifest: the token goes, and so does the separator it leaves behind.
        jar(
            &d.path().join("Other-2.0.jar"),
            &[(
                "META-INF/mods.toml",
                "modLoader=\"javafml\"\n[[mods]]\nmodId=\"o\"\nversion=\"build-${file.jarVersion}\"\n",
            )],
        );
        let m = read_meta(&d.path().join("Other-2.0.jar"));
        assert_eq!(m.version, "build-2.0");
        jar(
            &d.path().join("Third.jar"),
            &[(
                "META-INF/mods.toml",
                "modLoader=\"javafml\"\n[[mods]]\nmodId=\"t\"\nversion=\"${file.jarVersion}\"\n",
            )],
        );
        let m = read_meta(&d.path().join("Third.jar"));
        assert_eq!(m.version, "");
    }

    #[test]
    fn reads_fabric_quilt_forge_and_neoforge() {
        let d = tempfile::tempdir().unwrap();
        jar(
            &d.path().join("f.jar"),
            &[(
                "fabric.mod.json",
                r#"{"schemaVersion":1,"id":"sodium","name":"Sodium","version":"0.6","description":"fast","authors":["jellysquid3",{"name":"IMS"}]}"#,
            )],
        );
        let m = read_meta(&d.path().join("f.jar"));
        assert_eq!(
            (m.id.as_str(), m.name.as_str(), m.loader.as_str()),
            ("sodium", "Sodium", "fabric")
        );
        assert_eq!(m.authors, vec!["jellysquid3", "IMS"]);

        jar(
            &d.path().join("q.jar"),
            &[(
                "quilt.mod.json",
                r#"{"quilt_loader":{"id":"qmod","version":"1","metadata":{"name":"Q","description":"d"}}}"#,
            )],
        );
        assert_eq!(read_meta(&d.path().join("q.jar")).id, "qmod");

        let toml = "modLoader=\"javafml\"\nauthors=\"Someone\"\n[[mods]]\nmodId=\"jei\"\ndisplayName=\"JEI\"\nversion=\"19.0\"\ndescription='''\nitems\n'''\n";
        jar(&d.path().join("j.jar"), &[("META-INF/mods.toml", toml)]);
        let m = read_meta(&d.path().join("j.jar"));
        assert_eq!(
            (m.id.as_str(), m.loader.as_str(), m.description.as_str()),
            ("jei", "forge", "items")
        );
        jar(
            &d.path().join("n.jar"),
            &[("META-INF/neoforge.mods.toml", toml)],
        );
        assert_eq!(read_meta(&d.path().join("n.jar")).loader, "neoforge");

        fs::write(d.path().join("junk.jar"), b"not a zip").unwrap();
        assert_eq!(read_meta(&d.path().join("junk.jar")), ModMeta::default());
    }

    #[test]
    fn list_toggle_and_duplicates() {
        let d = tempfile::tempdir().unwrap();
        let fj = r#"{"id":"dup","version":"1"}"#;
        jar(&d.path().join("a-1.jar"), &[("fabric.mod.json", fj)]);
        jar(&d.path().join("a-2.jar"), &[("fabric.mod.json", fj)]);
        jar(
            &d.path().join("off.jar.disabled"),
            &[("fabric.mod.json", r#"{"id":"dup"}"#)],
        );
        fs::write(d.path().join("readme.txt"), b"x").unwrap();
        let l = list(d.path());
        assert_eq!(l.len(), 3);
        assert!(
            !l.iter()
                .find(|m| m.file_name == "off.jar.disabled")
                .unwrap()
                .enabled
        );
        assert_eq!(duplicates(&l)["dup"], vec!["a-1.jar", "a-2.jar"]);

        let a1 = l.iter().find(|m| m.file_name == "a-1.jar").unwrap();
        let p = set_enabled(a1, false).unwrap();
        assert!(p.ends_with("a-1.jar.disabled") && p.exists());
        let l2 = list(d.path());
        assert!(duplicates(&l2).is_empty());
        let back = l2
            .iter()
            .find(|m| m.file_name == "a-1.jar.disabled")
            .unwrap();
        assert!(set_enabled(back, true).unwrap().ends_with("a-1.jar"));
    }
    #[test]
    fn fabric_side_and_deps_are_parsed_and_checked() {
        let d = tempfile::tempdir().unwrap();
        jar(
            &d.path().join("sodium.jar"),
            &[(
                "fabric.mod.json",
                r#"{"id":"sodium","version":"1","environment":"client","depends":{"fabric-api":"*","minecraft":"~1.21"}}"#,
            )],
        );
        jar(
            &d.path().join("bad.jar"),
            &[(
                "fabric.mod.json",
                r#"{"id":"trouble","environment":"*","breaks":["sodium"]}"#,
            )],
        );
        jar(
            &d.path().join("off.jar.disabled"),
            &[("fabric.mod.json", r#"{"id":"gone"}"#)],
        );
        let l = list(d.path());
        let sodium = l.iter().find(|m| m.meta.id == "sodium").unwrap();
        assert_eq!(sodium.meta.side, "client");
        let trouble = l.iter().find(|m| m.meta.id == "trouble").unwrap();
        assert_eq!(trouble.meta.side, "both");
        let issues = deps_check(&l);
        assert!(issues.contains(&DepIssue::Missing {
            by: "sodium".into(),
            id: "fabric-api".into(),
            range: "*".into(),
        }));
        assert!(issues.contains(&DepIssue::Conflict {
            by: "trouble".into(),
            id: "sodium".into(),
            file: "sodium.jar".into(),
        }));
        assert_eq!(
            issues.len(),
            2,
            "minecraft is provided, disabled jars are skipped"
        );
    }
}
