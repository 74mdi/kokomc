//! One-click optimized profile: the well-known performance mods from Modrinth for an instance's
//! loader and Minecraft version. The list per loader is editable and lives in `optimize.json`.

use crate::instance::LoaderKind;
use crate::modrinth::{Modrinth, Planned};
use crate::{CoreError, Layout};
use std::collections::{BTreeMap, BTreeSet};

/// Modrinth slugs. Mods without a build for the instance's version are skipped, not failed.
pub fn default_list(kind: LoaderKind) -> Vec<String> {
    let s: &[&str] = match kind {
        LoaderKind::Fabric | LoaderKind::Quilt => &[
            "sodium",
            "lithium",
            "ferrite-core",
            "modernfix",
            "immediatelyfast",
            "entityculling",
            "krypton",
            "dynamic-fps",
        ],
        LoaderKind::Forge | LoaderKind::Neoforge => &[
            "embeddium",
            "ferrite-core",
            "modernfix",
            "immediatelyfast",
            "entityculling",
        ],
        _ => &[],
    };
    s.iter().map(|x| x.to_string()).collect()
}

fn key(kind: LoaderKind) -> &'static str {
    match kind {
        LoaderKind::Fabric | LoaderKind::Quilt => "fabric",
        LoaderKind::Forge => "forge",
        LoaderKind::Neoforge => "neoforge",
        _ => "other",
    }
}

fn file(layout: &Layout) -> std::path::PathBuf {
    layout.root().join("optimize.json")
}

fn load_all(layout: &Layout) -> BTreeMap<String, Vec<String>> {
    std::fs::read_to_string(file(layout))
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_default()
}

/// The list for a loader: the user's if they edited it, else the default.
pub fn list(layout: &Layout, kind: LoaderKind) -> Vec<String> {
    load_all(layout)
        .remove(key(kind))
        .unwrap_or_else(|| default_list(kind))
}

/// Add and remove slugs (order kept, no duplicates), or reset to the default. Returns the new list.
pub fn edit(
    layout: &Layout,
    kind: LoaderKind,
    add: &[String],
    remove: &[String],
    reset: bool,
) -> Result<Vec<String>, CoreError> {
    let mut all = load_all(layout);
    let mut cur = if reset {
        default_list(kind)
    } else {
        list(layout, kind)
    };
    for a in add {
        if !cur.contains(a) {
            cur.push(a.clone());
        }
    }
    cur.retain(|s| !remove.contains(s));
    if reset {
        all.remove(key(kind));
    } else {
        all.insert(key(kind).to_string(), cur.clone());
    }
    std::fs::write(
        file(layout),
        serde_json::to_string_pretty(&all).map_err(|e| CoreError::Config(e.to_string()))?,
    )?;
    Ok(cur)
}

/// What one slug turned into.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Outcome {
    pub slug: String,
    /// `None` when skipped.
    pub files: Vec<Planned>,
    pub skipped: Option<String>,
}

/// Plan the whole list. Needed dependencies are included once; files already in the mods folder are dropped.
pub async fn plan(
    m: &Modrinth,
    slugs: &[String],
    loader: &str,
    mc: &str,
    existing_files: &BTreeSet<String>,
) -> Vec<Outcome> {
    let mut seen: BTreeSet<String> = BTreeSet::new();
    let mut out = Vec::new();
    for s in slugs {
        match m.plan_install(s, loader, mc, &seen).await {
            Ok(files) => {
                let files: Vec<Planned> = files
                    .into_iter()
                    .filter(|p| !existing_files.contains(&p.filename))
                    .collect();
                seen.extend(files.iter().map(|p| p.project_id.clone()));
                out.push(Outcome {
                    slug: s.clone(),
                    files,
                    skipped: None,
                });
            }
            Err(e) => out.push(Outcome {
                slug: s.clone(),
                files: vec![],
                skipped: Some(e.to_string()),
            }),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_per_loader() {
        assert!(default_list(LoaderKind::Fabric).contains(&"sodium".to_string()));
        assert!(default_list(LoaderKind::Forge).contains(&"embeddium".to_string()));
        assert!(default_list(LoaderKind::Vanilla).is_empty());
    }

    #[test]
    fn editing_the_list_persists() {
        let d = tempfile::tempdir().unwrap();
        let l = Layout::new(d.path());
        let v = edit(
            &l,
            LoaderKind::Fabric,
            &["iris".into()],
            &["krypton".into()],
            false,
        )
        .unwrap();
        assert!(v.contains(&"iris".to_string()) && !v.contains(&"krypton".to_string()));
        assert_eq!(list(&l, LoaderKind::Fabric), v);
        assert_eq!(
            list(&l, LoaderKind::Quilt),
            v,
            "quilt shares the fabric list"
        );
        let v = edit(&l, LoaderKind::Fabric, &[], &[], true).unwrap();
        assert_eq!(v, default_list(LoaderKind::Fabric));
    }
}
