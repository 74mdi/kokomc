//! Importing Technic packs from a Solder API.
//!
//! A Technic pack is a Solder build: `/modpack/<slug>` names the builds, `/modpack/<slug>/<build>`
//! lists the files. The same API is served by Technic's own Solder and by the ones people run
//! themselves, so the base URL is a parameter and only the default is Technic's.

use crate::download::{Downloader, Hash, Job, OnProgress};
use crate::instance::{Instance, InstanceConfig, Loader, LoaderKind};
use crate::settings::NetPurpose;
use crate::CoreError;
use std::path::Path;

/// Technic's own Solder. Another install passes its own base, ending in `/api`.
pub const SOLDER: &str = "https://solder.technicpack.net/api";

/// What `/modpack/<slug>` says: the builds this pack has.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Pack {
    pub name: String,
    pub display: String,
    pub recommended: String,
    pub latest: String,
    pub builds: Vec<String>,
}

/// One file a build asks for.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Mod {
    pub name: String,
    pub version: String,
    pub url: String,
    pub md5: String,
    pub size: u64,
}

/// What `/modpack/<slug>/<build>` says.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Build {
    pub minecraft: String,
    /// The Forge version Solder names. Empty on old builds, which shipped Forge inside the pack.
    pub forge: String,
    pub mods: Vec<Mod>,
}

/// "technic:hexxit" or "technic:hexxit:1.0.11".
pub fn parse_ref(s: &str) -> Option<(String, Option<String>)> {
    let rest = s.strip_prefix("technic:")?;
    let (slug, build) = match rest.split_once(':') {
        Some((a, b)) => (a, Some(b.to_string())),
        None => (rest, None),
    };
    if slug.is_empty() {
        return None;
    }
    Some((slug.to_string(), build.filter(|b| !b.is_empty())))
}

pub fn parse_pack(json: &str) -> Result<Pack, CoreError> {
    let v: serde_json::Value =
        serde_json::from_str(json).map_err(|e| CoreError::Config(format!("solder pack: {e}")))?;
    let s = |k: &str| v[k].as_str().unwrap_or_default().to_string();
    let pack = Pack {
        name: s("name"),
        display: s("display_name"),
        recommended: s("recommended"),
        latest: s("latest"),
        builds: v["builds"]
            .as_array()
            .map(|a| {
                a.iter()
                    .filter_map(|b| b.as_str().map(str::to_string))
                    .collect()
            })
            .unwrap_or_default(),
    };
    if pack.name.is_empty() {
        return Err(CoreError::Invalid(
            "that Solder has no pack by that name".into(),
        ));
    }
    Ok(pack)
}

pub fn parse_build(json: &str) -> Result<Build, CoreError> {
    let v: serde_json::Value =
        serde_json::from_str(json).map_err(|e| CoreError::Config(format!("solder build: {e}")))?;
    let b = Build {
        minecraft: v["minecraft"].as_str().unwrap_or_default().to_string(),
        forge: v["forge"].as_str().unwrap_or_default().to_string(),
        mods: v["mods"]
            .as_array()
            .map(|a| {
                a.iter()
                    .map(|m| Mod {
                        name: m["name"].as_str().unwrap_or_default().to_string(),
                        version: m["version"].as_str().unwrap_or_default().to_string(),
                        url: m["url"].as_str().unwrap_or_default().to_string(),
                        md5: m["md5"].as_str().unwrap_or_default().to_string(),
                        size: m["filesize"].as_u64().unwrap_or(0),
                    })
                    .collect()
            })
            .unwrap_or_default(),
    };
    if b.minecraft.is_empty() {
        return Err(CoreError::Invalid(
            "that build does not name a Minecraft version".into(),
        ));
    }
    Ok(b)
}

/// A file name safe to write: the mod's own name and version, with anything that could climb out
/// of the mods folder removed.
fn safe_name(name: &str, version: &str) -> String {
    let clean = |s: &str| {
        s.chars()
            .map(|c| {
                if c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_' | '+') {
                    c
                } else {
                    '_'
                }
            })
            .collect::<String>()
    };
    let n = clean(name);
    let v = clean(version);
    if v.is_empty() {
        format!("{n}.zip")
    } else {
        format!("{n}-{v}.zip")
    }
}

/// The Forge version a build ships as a file, when it ships one.
///
/// Solder's `forge` field is empty on every pack Technic itself serves: the loader travels as a
/// file instead. A custom Solder may list it as `forge-<mc>-<forge>.jar` or as `modpack.jar` with
/// the version in its own field, and that is the exact loader, not a guess.
pub fn forge_from_files(mods: &[Mod], mc: &str) -> Option<String> {
    let tag = format!("forge-{mc}-");
    for m in mods {
        let hay = format!("{} {} {}", m.name, m.version, m.url);
        let lower = hay.to_ascii_lowercase();
        if let Some(i) = lower.find(&tag) {
            let rest = &hay[i + tag.len()..];
            let ver: String = rest
                .chars()
                .take_while(|c| c.is_ascii_digit() || *c == '.')
                .collect();
            let ver = ver.trim_end_matches('.').to_string();
            if !ver.is_empty() {
                return Some(ver);
            }
        }
        if lower.contains("modpack.jar") {
            let v = m.version.trim_start_matches('v').trim().to_string();
            if v.chars().next().is_some_and(|c| c.is_ascii_digit()) {
                return Some(v);
            }
        }
    }
    None
}

/// True for the file that is the loader itself, which must not be downloaded into the mods
/// folder: kokomc installs Forge from the official installer instead.
fn is_loader_file(m: &Mod, mc: &str) -> bool {
    let hay = format!("{} {} {}", m.name, m.version, m.url).to_ascii_lowercase();
    hay.contains(&format!("forge-{mc}-")) || hay.contains("modpack.jar")
}

/// Which build to install: the one asked for, else the recommended one, else the latest.
pub fn pick_build(pack: &Pack, wanted: Option<&str>) -> Result<String, CoreError> {
    if let Some(b) = wanted {
        return Ok(b.to_string());
    }
    if !pack.recommended.is_empty() {
        return Ok(pack.recommended.clone());
    }
    if !pack.latest.is_empty() {
        return Ok(pack.latest.clone());
    }
    Err(CoreError::Invalid(format!(
        "{} has no builds to install",
        pack.name
    )))
}

/// What an import leaves behind: the instance, the files Solder gave no URL for, and the one
/// thing a person has to know before launching it, when there is one.
pub struct Imported {
    pub inst: Instance,
    pub no_url: Vec<String>,
    pub warning: Option<String>,
}

/// The packs Technic's own Solder serves, as (slug, name) sorted by name. Its index is the only
/// list it publishes: the pack endpoints are per slug, and the website's search API wants a key.
pub async fn official_packs(
    dl: &Downloader,
    solder: &str,
) -> Result<Vec<(String, String)>, CoreError> {
    let base = solder.trim_end_matches('/');
    let json = dl
        .get_text(&format!("{base}/modpack"), NetPurpose::ModApis)
        .await
        .map_err(|e| CoreError::Invalid(format!("could not reach {base}: {e}")))?;
    parse_index(&json)
}

/// Reads Solder's index: `{"modpacks":{"hexxit":"Hexxit", ...}}`.
pub fn parse_index(json: &str) -> Result<Vec<(String, String)>, CoreError> {
    #[derive(serde::Deserialize)]
    struct Index {
        modpacks: std::collections::BTreeMap<String, String>,
    }
    let idx: Index = serde_json::from_str(json)
        .map_err(|e| CoreError::Invalid(format!("unreadable index: {e}")))?;
    let mut out: Vec<(String, String)> = idx
        .modpacks
        .into_iter()
        .filter(|(slug, _)| !slug.is_empty())
        .collect();
    out.sort_by(|a, b| a.1.cmp(&b.1));
    Ok(out)
}

/// Installs a Technic pack as its own instance.
pub async fn import(
    dl: &Downloader,
    instances_root: &Path,
    solder: &str,
    slug: &str,
    build: Option<&str>,
    on_progress: Option<OnProgress>,
) -> Result<Imported, CoreError> {
    let base = solder.trim_end_matches('/');
    let pack_json = dl
        .get_text(&format!("{base}/modpack/{slug}"), NetPurpose::ModApis)
        .await
        .map_err(|e| CoreError::Invalid(format!("could not reach {base}: {e}")))?;
    let pack = parse_pack(&pack_json)?;
    let build = pick_build(&pack, build)?;
    let build_json = dl
        .get_text(
            &format!("{base}/modpack/{slug}/{build}"),
            NetPurpose::ModApis,
        )
        .await
        .map_err(|e| CoreError::Invalid(format!("could not read build {build}: {e}")))?;
    let b = parse_build(&build_json)?;
    // Technic's own Solder leaves `forge` empty on every pack it serves: the pack carries its own
    // Forge jar. Falling back to vanilla left the mods with nothing to load them, so the newest
    // Forge for the pack's game version is used instead, and the note says it was a fallback.
    let mut forge_fallback = false;
    let mut forge_lookup_failed = None;
    let from_files = forge_from_files(&b.mods, &b.minecraft);
    let forge = if !b.forge.is_empty() {
        Some(b.forge.clone())
    } else if from_files.is_some() {
        from_files.clone()
    } else {
        match crate::forge::versions(dl, LoaderKind::Forge, &b.minecraft).await {
            Ok(v) if !v.is_empty() => {
                forge_fallback = true;
                v.first().map(|(ver, _)| ver.clone())
            }
            Ok(_) => None,
            // Saying "none was found" when the lookup itself failed would be a false claim.
            Err(e) => {
                forge_lookup_failed = Some(e.to_string());
                None
            }
        }
    };
    let loader = match &forge {
        Some(v) => Loader {
            kind: LoaderKind::Forge,
            version: v.clone(),
        },
        None => Loader::default(),
    };
    let name = if pack.display.is_empty() {
        pack.name.clone()
    } else {
        pack.display.clone()
    };
    let mut cfg = InstanceConfig::new(&name, &b.minecraft, loader);
    // An old build carries its Forge inside the pack and names no version here. Saying so now
    // beats a launch that reports a missing loader after 55 mods are already in place.
    let warning = match (&forge, forge_fallback) {
        (Some(v), true) => Some(format!(
            "this build names no Forge version, so the newest Forge for {} ({v}) is used. If the pack does not start, set the loader it asks for.",
            b.minecraft
        )),
        (None, _) => Some(match &forge_lookup_failed {
            Some(why) => format!(
                "this build names no Forge version and the lookup failed ({why}), so the instance is vanilla and its {} will not load until you set a loader.",
                crate::util::count(b.mods.len(), "mod", "mods")
            ),
            None => format!(
                "this build names no Forge version and Forge has none for {}, so the instance is vanilla and its {} will not load until you set a loader.",
                b.minecraft,
                crate::util::count(b.mods.len(), "mod", "mods")
            ),
        }),
        _ => None,
    };
    cfg.pack_source = format!("Technic {slug} {build}");
    cfg.notes = match &warning {
        Some(w) => format!("Technic {slug} {build}: {w}"),
        None => format!("Technic {slug} {build}"),
    };
    let inst = Instance::create(instances_root, cfg)?;
    // Named the moment the folder exists, so a caller can stop and clean up exactly this
    // instance and never something that appeared beside it.
    println!("installing as {}", inst.id);
    let mods_dir = inst.mods_dir();
    std::fs::create_dir_all(&mods_dir)?;
    let mut jobs = Vec::new();
    let mut no_url = Vec::new();
    for m in &b.mods {
        if m.url.is_empty() {
            no_url.push(format!("{} {}", m.name, m.version));
            continue;
        }
        if is_loader_file(m, &b.minecraft) {
            continue;
        }
        let mut job = Job::new(
            m.url.clone(),
            mods_dir.join(safe_name(&m.name, &m.version)),
            NetPurpose::ModApis,
        );
        if m.size > 0 {
            job.size = Some(m.size);
        }
        if !m.md5.is_empty() {
            job.hash = Some(Hash::Md5(m.md5.clone()));
        }
        jobs.push(job);
    }
    dl.run(jobs, on_progress)
        .await
        .map_err(|e| CoreError::Invalid(e.to_string()))?;
    Ok(Imported {
        inst,
        no_url,
        warning,
    })
}

#[cfg(test)]
mod tests {
    use super::parse_index;

    #[test]
    fn the_index_reads_slugs_and_names() {
        let json = r#"{"modpacks":{"vanilla":"Vanilla","tekkitmain":"Tekkit","hexxit":"Hexxit","attack-of-the-bteam":"Attack of the B-Team"},"mirror_url":"https://mirror-mods.technicpack.net/"}"#;
        let packs = parse_index(json).expect("index parses");
        assert_eq!(
            packs,
            vec![
                (
                    "attack-of-the-bteam".to_string(),
                    "Attack of the B-Team".to_string()
                ),
                ("hexxit".to_string(), "Hexxit".to_string()),
                ("tekkitmain".to_string(), "Tekkit".to_string()),
                ("vanilla".to_string(), "Vanilla".to_string()),
            ]
        );
    }

    use super::*;

    // Saved from solder.technicpack.net on 2026-12-15, trimmed to what the parser reads.
    const PACK: &str = r#"{"name":"hexxit","display_name":"Hexxit","recommended":"1.0.11","latest":"2.0.1c","builds":["1.0.10","2.0.1c","1.0.11"]}"#;
    const BUILD: &str = r#"{"minecraft":"1.5.2","forge":null,"java":"","memory":0,"mods":[
        {"name":"armorbar","version":"v0.7.1","md5":"f323a8d582302ea0abd615a223f8a68b","url":"https://mirror-mods.technicpack.net/mods/armorbar/armorbar-v0.7.1.zip","filesize":24143},
        {"name":"no url here","version":"1","md5":"","url":"","filesize":0}]}"#;

    #[test]
    fn a_ref_names_a_slug_and_maybe_a_build() {
        assert_eq!(parse_ref("technic:hexxit"), Some(("hexxit".into(), None)));
        assert_eq!(
            parse_ref("technic:hexxit:1.0.11"),
            Some(("hexxit".into(), Some("1.0.11".into())))
        );
        assert_eq!(parse_ref("technic:"), None);
        assert_eq!(parse_ref("ftb:96"), None);
    }

    #[test]
    fn a_pack_lists_its_builds() {
        let p = parse_pack(PACK).unwrap();
        assert_eq!(p.display, "Hexxit");
        assert_eq!(p.recommended, "1.0.11");
        assert_eq!(p.builds.len(), 3);
    }

    #[test]
    fn a_pack_with_no_name_is_refused() {
        assert!(parse_pack(r#"{"error":"no such pack"}"#).is_err());
    }

    #[test]
    fn a_build_names_its_files_and_its_game() {
        let b = parse_build(BUILD).unwrap();
        assert_eq!(b.minecraft, "1.5.2");
        assert_eq!(b.mods.len(), 2);
        assert_eq!(b.mods[0].size, 24143);
        assert!(b.forge.is_empty(), "this build names no forge");
    }

    #[test]
    fn a_build_without_a_game_version_is_refused() {
        assert!(parse_build(r#"{"mods":[]}"#).is_err());
    }

    #[test]
    fn the_recommended_build_wins_over_the_latest() {
        let p = parse_pack(PACK).unwrap();
        assert_eq!(pick_build(&p, None).unwrap(), "1.0.11");
        assert_eq!(pick_build(&p, Some("2.0.1c")).unwrap(), "2.0.1c");
    }

    #[test]
    fn a_build_that_ships_forge_names_the_exact_loader() {
        let m = |name: &str, ver: &str, url: &str| Mod {
            name: name.into(),
            version: ver.into(),
            url: url.into(),
            md5: String::new(),
            size: 0,
        };
        let mods = vec![
            m("armorbar", "v0.7.1", "https://x/armorbar.zip"),
            m(
                "forge",
                "1.6.4",
                "https://x/bin/forge-1.6.4-9.11.1.965-universal.jar",
            ),
        ];
        assert_eq!(forge_from_files(&mods, "1.6.4"), Some("9.11.1.965".into()));
        // The loader file is not a mod, so it is not copied into the mods folder.
        assert!(is_loader_file(&mods[1], "1.6.4"));
        assert!(!is_loader_file(&mods[0], "1.6.4"));
    }

    #[test]
    fn a_modpack_jar_carries_its_version_in_the_version_field() {
        let mods = vec![Mod {
            name: "modpack.jar".into(),
            version: "v9.11.1.1345".into(),
            url: "https://x/bin/modpack.jar".into(),
            md5: String::new(),
            size: 0,
        }];
        assert_eq!(forge_from_files(&mods, "1.6.4"), Some("9.11.1.1345".into()));
    }

    #[test]
    fn a_pack_with_no_loader_file_names_none() {
        let b = parse_build(BUILD).unwrap();
        assert_eq!(forge_from_files(&b.mods, &b.minecraft), None);
    }

    #[test]
    fn a_file_name_cannot_climb_out_of_the_mods_folder() {
        assert_eq!(safe_name("../evil", "1.0"), ".._evil-1.0.zip");
        assert_eq!(safe_name("armorbar", "v0.7.1"), "armorbar-v0.7.1.zip");
        assert_eq!(safe_name("sodium", ""), "sodium.zip");
    }
}
