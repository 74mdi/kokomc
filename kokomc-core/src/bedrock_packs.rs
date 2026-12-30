//! Bedrock packs: install .mcpack and .mcaddon, enable or disable per world, and report
//! duplicate packs and missing dependencies.
//!
//! A pack is a folder with a `manifest.json`. Its first module type says what it is:
//! `resources`, `data` (behavior) or `skin_pack`. Worlds list the packs they use in
//! `world_resource_packs.json` and `world_behavior_packs.json`.

use std::fs;
use std::io::Read;
use std::path::{Component, Path, PathBuf};

use serde_json::{json, Value};

use crate::bedrock_worlds::mojang_for;
use crate::instance::Instance;
use crate::CoreError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PackInfo {
    pub dir: PathBuf,
    /// "resource", "behavior" or "skin"
    pub kind: String,
    pub uuid: String,
    pub name: String,
    pub version: Vec<u64>,
    pub deps: Vec<String>,
}

fn kind_dir(kind: &str) -> &'static str {
    match kind {
        "behavior" => "behavior_packs",
        "skin" => "skin_packs",
        _ => "resource_packs",
    }
}

/// Read a manifest. Returns None when it is not a usable pack manifest.
pub fn parse_manifest(text: &str, dir: &Path) -> Option<PackInfo> {
    let v: Value = serde_json::from_str(text.trim_start_matches('\u{feff}')).ok()?;
    let h = v.get("header")?;
    let uuid = h.get("uuid")?.as_str()?.to_lowercase();
    let version = h
        .get("version")?
        .as_array()?
        .iter()
        .filter_map(Value::as_u64)
        .collect::<Vec<_>>();
    let kind = match v
        .get("modules")?
        .as_array()?
        .iter()
        .find_map(|m| m.get("type")?.as_str())?
    {
        "data" | "script" | "client_data" => "behavior",
        "skin_pack" => "skin",
        _ => "resource",
    };
    let deps = v
        .get("dependencies")
        .and_then(Value::as_array)
        .map(|a| {
            a.iter()
                .filter_map(|d| d.get("uuid")?.as_str().map(str::to_lowercase))
                .collect()
        })
        .unwrap_or_default();
    Some(PackInfo {
        dir: dir.to_path_buf(),
        kind: kind.into(),
        uuid,
        name: h
            .get("name")
            .and_then(Value::as_str)
            .unwrap_or("unnamed")
            .into(),
        version,
        deps,
    })
}

/// Installed packs in this instance's com.mojang folder.
pub fn scan(inst: &Instance) -> Vec<PackInfo> {
    let Some(m) = mojang_for(inst) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for sub in ["resource_packs", "behavior_packs", "skin_packs"] {
        for e in fs::read_dir(m.join(sub)).into_iter().flatten().flatten() {
            if let Some(p) = fs::read_to_string(e.path().join("manifest.json"))
                .ok()
                .and_then(|t| parse_manifest(&t, &e.path()))
            {
                out.push(p);
            }
        }
    }
    out.sort_by(|a, b| (&a.kind, &a.name).cmp(&(&b.kind, &b.name)));
    out
}

fn slug(s: &str) -> String {
    let t: String = s
        .chars()
        .map(|c| {
            if c.is_alphanumeric() {
                c.to_ascii_lowercase()
            } else {
                '-'
            }
        })
        .collect();
    t.trim_matches('-').chars().take(40).collect()
}

/// Files of one zip, as (path, bytes). Refuses paths that leave the folder.
fn zip_files(bytes: &[u8]) -> Result<Vec<(String, Vec<u8>)>, CoreError> {
    let bad = |e: zip::result::ZipError| CoreError::Invalid(format!("not a pack file: {e}"));
    let mut ar = zip::ZipArchive::new(std::io::Cursor::new(bytes)).map_err(bad)?;
    let mut out = Vec::new();
    for i in 0..ar.len() {
        let mut f = ar.by_index(i).map_err(bad)?;
        if f.is_dir() {
            continue;
        }
        let name = f
            .name()
            .map_err(|_| CoreError::Invalid("unsafe path in archive".into()))?
            .into_owned();
        if Path::new(&name)
            .components()
            .any(|c| !matches!(c, Component::Normal(_)))
        {
            return Err(CoreError::Invalid(format!(
                "unsafe path in archive: {name}"
            )));
        }
        let mut buf = Vec::new();
        f.read_to_end(&mut buf)?;
        out.push((name, buf));
    }
    Ok(out)
}

type Files = Vec<(String, Vec<u8>)>;
type Found = (PackInfo, Files);

/// Split the files into packs: each manifest.json marks a pack root (the archive root or a
/// folder). Nested .mcpack files are opened too (a .mcaddon often holds them).
fn collect(
    files: Vec<(String, Vec<u8>)>,
    depth: u8,
    out: &mut Vec<Found>,
) -> Result<(), CoreError> {
    let mut roots: Vec<(String, PackInfo)> = Vec::new();
    for (n, b) in &files {
        if n == "manifest.json" || n.ends_with("/manifest.json") {
            let root = n.strip_suffix("manifest.json").unwrap_or("").to_string();
            if let Some(p) = parse_manifest(&String::from_utf8_lossy(b), Path::new("")) {
                // Keep the shallowest manifest of a tree.
                if !roots.iter().any(|(r, _)| root.starts_with(r.as_str())) {
                    roots.push((root, p));
                }
            }
        }
    }
    for (root, info) in &roots {
        let inner = files
            .iter()
            .filter(|(n, _)| n.starts_with(root.as_str()))
            .map(|(n, b)| (n[root.len()..].to_string(), b.clone()))
            .collect();
        out.push((info.clone(), inner));
    }
    if depth < 2 {
        for (n, b) in &files {
            let under_root = roots.iter().any(|(r, _)| n.starts_with(r.as_str()));
            if !under_root && (n.ends_with(".mcpack") || n.ends_with(".zip")) {
                collect(zip_files(b)?, depth + 1, out)?;
            }
        }
    }
    Ok(())
}

/// Install a .mcpack, .mcaddon or .zip into the instance's com.mojang folder. Returns what was
/// installed. A pack with the same uuid and version is replaced.
pub fn install(inst: &Instance, file: &Path) -> Result<Installed, CoreError> {
    let m = mojang_for(inst)
        .ok_or_else(|| CoreError::NotFound("the mcpelauncher data folder".into()))?;
    let mut found = Vec::new();
    collect(zip_files(&fs::read(file)?)?, 0, &mut found)?;
    if found.is_empty() {
        return Err(CoreError::Invalid(
            "no pack found: the file has no manifest.json".into(),
        ));
    }
    let mut done = Vec::new();
    let mut failed: Vec<(String, String)> = Vec::new();
    for (mut info, files) in found {
        let name = format!(
            "{}-{}",
            slug(&info.name),
            info.uuid.chars().take(8).collect::<String>()
        );
        let dest = m.join(kind_dir(&info.kind)).join(name);
        if let Some(parent) = dest.parent() {
            fs::create_dir_all(parent)?;
        }
        // Written beside the pack and moved into place only once every file is down. The old
        // version used to be deleted first and the new files written into its place, so a failure
        // halfway left a pack that was neither the old one nor the new one, and the toast said
        // "installed" either way.
        let stage = crate::staging::stage_path(&dest, "pack");
        let _ = fs::remove_dir_all(&stage);
        let written = (|| -> Result<(), CoreError> {
            fs::create_dir_all(&stage)?;
            for (n, b) in &files {
                let t = stage.join(n);
                if let Some(p) = t.parent() {
                    fs::create_dir_all(p)?;
                }
                fs::write(t, b)?;
            }
            let aside = crate::staging::stage_path(&dest, "previous");
            let _ = fs::remove_dir_all(&aside);
            let had = dest.exists();
            if had {
                fs::rename(&dest, &aside)?;
            }
            if let Err(e) = fs::rename(&stage, &dest) {
                if had {
                    let _ = fs::rename(&aside, &dest);
                }
                return Err(e.into());
            }
            let _ = fs::remove_dir_all(&aside);
            Ok(())
        })();
        match written {
            Ok(()) => {
                info.dir = dest;
                done.push(info);
            }
            Err(e) => {
                let _ = fs::remove_dir_all(&stage);
                failed.push((info.name.clone(), e.to_string()));
            }
        }
    }
    Ok(Installed {
        packs: done,
        failed,
    })
}

/// What installing a pack file did: the packs that landed, and the ones that did not with the
/// reason. A file can hold more than one pack, and one of them failing does not undo the others.
#[derive(Debug)]
pub struct Installed {
    pub packs: Vec<PackInfo>,
    pub failed: Vec<(String, String)>,
}

fn world_file(inst: &Instance, world: &str, kind: &str) -> Result<PathBuf, CoreError> {
    if world.is_empty() || world.contains(['/', '\\']) || world == ".." {
        return Err(CoreError::Invalid("bad world folder name".into()));
    }
    let m = mojang_for(inst)
        .ok_or_else(|| CoreError::NotFound("the mcpelauncher data folder".into()))?;
    let w = m.join("minecraftWorlds").join(world);
    if !w.join("level.dat").is_file() {
        return Err(CoreError::NotFound(format!("world {world}")));
    }
    Ok(w.join(if kind == "behavior" {
        "world_behavior_packs.json"
    } else {
        "world_resource_packs.json"
    }))
}

/// Packs a world uses: (uuid, version) from its json file.
pub fn world_packs(
    inst: &Instance,
    world: &str,
    kind: &str,
) -> Result<Vec<(String, Vec<u64>)>, CoreError> {
    let f = world_file(inst, world, kind)?;
    let v: Value = fs::read_to_string(&f)
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_else(|| json!([]));
    Ok(v.as_array()
        .map(|a| {
            a.iter()
                .filter_map(|e| {
                    Some((
                        e.get("pack_id")?.as_str()?.to_lowercase(),
                        e.get("version")?
                            .as_array()?
                            .iter()
                            .filter_map(Value::as_u64)
                            .collect(),
                    ))
                })
                .collect()
        })
        .unwrap_or_default())
}

/// Turn a pack on or off for one world. Skin packs are not per world.
pub fn set_enabled(
    inst: &Instance,
    world: &str,
    pack_uuid: &str,
    on: bool,
) -> Result<(), CoreError> {
    let want = pack_uuid.to_lowercase();
    let info = scan(inst)
        .into_iter()
        .find(|p| p.uuid == want || p.name.eq_ignore_ascii_case(pack_uuid))
        .ok_or_else(|| CoreError::NotFound(format!("pack {pack_uuid}")))?;
    if info.kind == "skin" {
        return Err(CoreError::Invalid(
            "skin packs are not enabled per world".into(),
        ));
    }
    let f = world_file(inst, world, &info.kind)?;
    let mut list = world_packs(inst, world, &info.kind)?;
    list.retain(|(u, _)| *u != info.uuid);
    if on {
        list.push((info.uuid.clone(), info.version.clone()));
    }
    let v: Vec<Value> = list
        .iter()
        .map(|(u, ver)| json!({"pack_id": u, "version": ver}))
        .collect();
    fs::write(f, serde_json::to_string_pretty(&v).unwrap_or_default())?;
    Ok(())
}

/// Problems worth fixing, one sentence each, each with the fix.
pub fn check(inst: &Instance) -> Vec<String> {
    let packs = scan(inst);
    let mut out = Vec::new();
    for (i, a) in packs.iter().enumerate() {
        for b in &packs[i + 1..] {
            if a.uuid == b.uuid {
                out.push(format!(
                    "duplicate: \"{}\" and \"{}\" share one pack id; the game loads only one. Delete the older folder {}",
                    a.name,
                    b.name,
                    a.dir.display()
                ));
            }
        }
        for d in &a.deps {
            if !packs.iter().any(|p| &p.uuid == d) {
                out.push(format!(
                    "missing dependency: \"{}\" needs pack {d}, which is not installed. Install the pack that provides it",
                    a.name
                ));
            }
        }
    }
    if let Some(m) = mojang_for(inst) {
        for e in fs::read_dir(m.join("minecraftWorlds"))
            .into_iter()
            .flatten()
            .flatten()
        {
            let w = e.file_name().to_string_lossy().into_owned();
            for kind in ["resource", "behavior"] {
                for (u, _) in world_packs(inst, &w, kind).unwrap_or_default() {
                    if !packs.iter().any(|p| p.uuid == u) {
                        out.push(format!(
                            "world {w} uses {kind} pack {u}, which is not installed. Install it or run `kokomc bedrock-pack disable {w} {u}`"
                        ));
                    }
                }
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::instance::{Edition, InstanceConfig, Loader};
    use std::io::Write;

    fn inst(root: &Path) -> Instance {
        let mut cfg = InstanceConfig::new("b", "", Loader::default());
        cfg.edition = Edition::Bedrock;
        cfg.bedrock_isolated = true;
        Instance::create(root, cfg).unwrap()
    }

    fn manifest(uuid: &str, name: &str, ty: &str, dep: Option<&str>) -> String {
        let deps = dep.map_or(String::new(), |d| {
            format!(r#","dependencies":[{{"uuid":"{d}","version":[1,0,0]}}]"#)
        });
        format!(
            r#"{{"format_version":2,"header":{{"name":"{name}","uuid":"{uuid}","version":[1,2,3]}},"modules":[{{"type":"{ty}","uuid":"x","version":[1,0,0]}}]{deps}}}"#
        )
    }

    fn zip_of(path: &Path, files: &[(&str, Vec<u8>)]) {
        let mut z = zip::ZipWriter::new(fs::File::create(path).unwrap());
        let o = zip::write::SimpleFileOptions::default();
        for (n, b) in files {
            z.start_file(*n, o).unwrap();
            z.write_all(b).unwrap();
        }
        z.finish().unwrap();
    }

    #[test]
    fn a_pack_that_cannot_be_written_leaves_the_old_version_in_place() {
        let t = tempfile::tempdir().unwrap();
        let i = inst(t.path());
        let good = t.path().join("rp.mcpack");
        zip_of(
            &good,
            &[
                (
                    "manifest.json",
                    manifest("AAAAAAAA-1", "Cool Textures", "resources", None).into_bytes(),
                ),
                ("a.txt", b"old".to_vec()),
            ],
        );
        let first = install(&i, &good).unwrap();
        assert!(first.failed.is_empty(), "{:?}", first.failed);
        let dir = first.packs[0].dir.clone();
        assert!(dir.join("a.txt").is_file());

        // The same pack id, but one entry cannot be created: "a.txt" as a file with "a.txt/b.txt"
        // under it. The old install deleted the folder first, so this lost the pack that was there.
        let bad = t.path().join("bad.mcpack");
        zip_of(
            &bad,
            &[
                (
                    "manifest.json",
                    manifest("AAAAAAAA-1", "Cool Textures", "resources", None).into_bytes(),
                ),
                ("a.txt", b"new".to_vec()),
                ("a.txt/b.txt", b"b".to_vec()),
            ],
        );
        let second = install(&i, &bad).unwrap();
        assert!(second.packs.is_empty(), "nothing landed");
        assert_eq!(second.failed.len(), 1);
        assert_eq!(second.failed[0].0, "Cool Textures");
        assert_eq!(
            fs::read_to_string(dir.join("a.txt")).unwrap(),
            "old",
            "the pack that was there is still there"
        );
        let leftovers: Vec<String> = fs::read_dir(dir.parent().unwrap())
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().to_string())
            .filter(|n| n.starts_with('.'))
            .collect();
        assert!(leftovers.is_empty(), "staging left behind: {leftovers:?}");
    }

    #[test]
    fn mcpack_and_mcaddon_install_enable_and_check() {
        let t = tempfile::tempdir().unwrap();
        let i = inst(t.path());
        let rp = t.path().join("rp.mcpack");
        zip_of(
            &rp,
            &[
                (
                    "manifest.json",
                    manifest("AAAAAAAA-1", "Cool Textures", "resources", None).into_bytes(),
                ),
                ("pack_icon.png", vec![1, 2]),
            ],
        );
        let got = install(&i, &rp).unwrap().packs;
        assert_eq!(got.len(), 1);
        assert_eq!(got[0].kind, "resource");
        assert!(got[0].dir.join("pack_icon.png").is_file());

        // an addon holding a behavior pack folder that needs a missing pack
        let ad = t.path().join("x.mcaddon");
        zip_of(
            &ad,
            &[
                (
                    "BP/manifest.json",
                    manifest("bbbbbbbb-2", "Mobs", "data", Some("cccccccc-3")).into_bytes(),
                ),
                ("BP/entities/a.json", vec![0]),
            ],
        );
        let got = install(&i, &ad).unwrap().packs;
        assert_eq!(got[0].kind, "behavior");
        assert!(got[0].dir.join("entities/a.json").is_file());
        assert!(check(&i).iter().any(|s| s.contains("missing dependency")));

        let w = mojang_for(&i).unwrap().join("minecraftWorlds/w1");
        fs::create_dir_all(&w).unwrap();
        fs::write(w.join("level.dat"), b"d").unwrap();
        set_enabled(&i, "w1", "aaaaaaaa-1", true).unwrap();
        assert_eq!(
            world_packs(&i, "w1", "resource").unwrap(),
            vec![("aaaaaaaa-1".to_string(), vec![1, 2, 3])]
        );
        set_enabled(&i, "w1", "Cool Textures", false).unwrap();
        assert!(world_packs(&i, "w1", "resource").unwrap().is_empty());
        // world points at a pack that is not installed
        fs::write(
            w.join("world_resource_packs.json"),
            r#"[{"pack_id":"dddddddd","version":[1]}]"#,
        )
        .unwrap();
        assert!(check(&i).iter().any(|s| s.contains("dddddddd")));
        // duplicate id
        install(&i, &rp).unwrap();
        assert_eq!(
            scan(&i).iter().filter(|p| p.uuid == "aaaaaaaa-1").count(),
            1,
            "same pack is replaced, not doubled"
        );
    }

    #[test]
    fn nested_mcpack_and_bad_files() {
        let t = tempfile::tempdir().unwrap();
        let i = inst(t.path());
        let inner = t.path().join("in.mcpack");
        zip_of(
            &inner,
            &[(
                "manifest.json",
                manifest("eeeeeeee", "Skins", "skin_pack", None).into_bytes(),
            )],
        );
        let ad = t.path().join("n.mcaddon");
        zip_of(&ad, &[("Skins.mcpack", fs::read(&inner).unwrap())]);
        let got = install(&i, &ad).unwrap().packs;
        assert_eq!(got[0].kind, "skin");
        assert!(set_enabled(&i, "w1", "eeeeeeee", true).is_err());

        let none = t.path().join("none.zip");
        zip_of(&none, &[("readme.txt", vec![1])]);
        assert!(install(&i, &none).is_err());
        let junk = t.path().join("junk.mcpack");
        fs::write(&junk, b"not a zip").unwrap();
        assert!(install(&i, &junk).is_err());
    }
}
