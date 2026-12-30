//! Importing instances made by Prism Launcher and MultiMC.

use crate::instance::{copy_dir, Instance, InstanceConfig, Loader, LoaderKind};
use crate::CoreError;
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

/// Parse the INI-like `instance.cfg`. Keys before any `[section]` and inside `[General]` are merged.
pub fn parse_cfg(text: &str) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty()
            || line.starts_with('[')
            || line.starts_with('#')
            || line.starts_with(';')
        {
            continue;
        }
        if let Some((k, v)) = line.split_once('=') {
            out.insert(k.trim().to_string(), v.trim().to_string());
        }
    }
    out
}

fn components(pack_json: &str) -> (String, Loader) {
    let mut mc = String::new();
    let mut loader = Loader::default();
    let Ok(v) = serde_json::from_str::<serde_json::Value>(pack_json) else {
        return (mc, loader);
    };
    for c in v["components"].as_array().into_iter().flatten() {
        let uid = c["uid"].as_str().unwrap_or("");
        let ver = c["version"].as_str().unwrap_or("").to_string();
        match uid {
            "net.minecraft" => mc = ver,
            "net.fabricmc.fabric-loader" => {
                loader = Loader {
                    kind: LoaderKind::Fabric,
                    version: ver,
                }
            }
            "org.quiltmc.quilt-loader" => {
                loader = Loader {
                    kind: LoaderKind::Quilt,
                    version: ver,
                }
            }
            "net.minecraftforge" => {
                loader = Loader {
                    kind: LoaderKind::Forge,
                    version: ver,
                }
            }
            "net.neoforged" => {
                loader = Loader {
                    kind: LoaderKind::Neoforge,
                    version: ver,
                }
            }
            _ => {}
        }
    }
    (mc, loader)
}

fn flag(m: &BTreeMap<String, String>, k: &str) -> bool {
    m.get(k).is_some_and(|v| v == "true")
}

fn num(m: &BTreeMap<String, String>, k: &str) -> Option<u32> {
    m.get(k).and_then(|v| v.parse().ok())
}

/// `groups` is the `instgroups.json` next to the instance folders, if there is one.
pub fn import(
    dir: &Path,
    instances_root: &Path,
    groups: Option<&Path>,
) -> Result<Instance, CoreError> {
    let cfg_text = fs::read_to_string(dir.join("instance.cfg")).map_err(|_| {
        CoreError::Invalid(
            "this folder has no instance.cfg, it is not a Prism or MultiMC instance".into(),
        )
    })?;
    let m = parse_cfg(&cfg_text);
    let pack = fs::read_to_string(dir.join("mmc-pack.json"))
        .map_err(|_| CoreError::Invalid("this folder has no mmc-pack.json".into()))?;
    let (mc, loader) = components(&pack);
    if mc.is_empty() {
        return Err(CoreError::Invalid(
            "mmc-pack.json names no Minecraft version".into(),
        ));
    }
    let name = m.get("name").cloned().unwrap_or_else(|| {
        dir.file_name()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_default()
    });
    let mut cfg = InstanceConfig::new(&name, &mc, loader);
    cfg.notes = m
        .get("notes")
        .cloned()
        .unwrap_or_default()
        .replace("\\n", "\n");
    cfg.icon = m.get("iconKey").cloned().unwrap_or_default();
    if flag(&m, "OverrideMemory") {
        cfg.max_mem_mb = num(&m, "MaxMemAlloc");
        cfg.min_mem_mb = num(&m, "MinMemAlloc");
    }
    if flag(&m, "OverrideJavaArgs") || m.contains_key("JvmArgs") {
        if let Some(a) = m.get("JvmArgs") {
            cfg.jvm_args = crate::launcher::split_args(a);
        }
    }
    if flag(&m, "OverrideJavaLocation") {
        cfg.java_path = m.get("JavaPath").cloned().unwrap_or_default();
    }
    if flag(&m, "OverrideWindow") {
        cfg.width = num(&m, "MinecraftWinWidth");
        cfg.height = num(&m, "MinecraftWinHeight");
    }
    if flag(&m, "OverrideCommands") {
        cfg.pre_launch = m.get("PreLaunchCommand").cloned().unwrap_or_default();
        cfg.post_exit = m.get("PostExitCommand").cloned().unwrap_or_default();
        cfg.wrapper = m.get("WrapperCommand").cloned().unwrap_or_default();
    }
    cfg.play_time_secs = m
        .get("totalTimePlayed")
        .and_then(|v| v.parse().ok())
        .unwrap_or(0);
    cfg.last_played = m
        .get("lastLaunchTime")
        .and_then(|v| v.parse::<u64>().ok())
        .map(|ms| ms / 1000)
        .unwrap_or(0);

    let folder = dir
        .file_name()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_default();
    if let Some(g) = groups {
        if let Ok(text) = fs::read_to_string(g) {
            if let Ok(v) = serde_json::from_str::<serde_json::Value>(&text) {
                if let Some(map) = v["groups"].as_object() {
                    for (gname, gv) in map {
                        if gv["instances"]
                            .as_array()
                            .into_iter()
                            .flatten()
                            .any(|i| i.as_str() == Some(folder.as_str()))
                        {
                            cfg.group = gname.clone();
                        }
                    }
                }
            }
        }
    }
    // Built in a staging folder and moved into place only once the copy is whole: an import that
    // stopped halfway would otherwise sit in the list as a real instance with files missing.
    crate::staging::with_staging(instances_root, "import", |stage| {
        let made = Instance::create(stage, cfg)?;
        for game in ["minecraft", ".minecraft"] {
            let src = dir.join(game);
            if src.is_dir() {
                copy_dir(&src, &made.game_dir())?;
                break;
            }
        }
        let final_dir = instances_root.join(&made.id);
        fs::rename(&made.dir, &final_dir)?;
        let inst = Instance::load(&final_dir)?;
        println!("installing as {}", inst.id);
        Ok(inst)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn imports_a_prism_instance_with_its_group() {
        let d = tempfile::tempdir().unwrap();
        let src = d.path().join("src/Pack One");
        fs::create_dir_all(src.join(".minecraft/mods")).unwrap();
        fs::write(src.join(".minecraft/mods/a.jar"), b"j").unwrap();
        fs::write(
            src.join("instance.cfg"),
            "[General]\nname=Pack One\nOverrideMemory=true\nMaxMemAlloc=6144\nMinMemAlloc=512\nJvmArgs=-XX:+UseZGC -Dx=\"a b\"\nOverrideWindow=true\nMinecraftWinWidth=1000\nMinecraftWinHeight=600\ntotalTimePlayed=3600\nlastLaunchTime=1700000000000\nnotes=hello\\nworld\n",
        )
        .unwrap();
        fs::write(src.join("mmc-pack.json"), r#"{"components":[{"uid":"net.minecraft","version":"1.20.1"},{"uid":"net.fabricmc.fabric-loader","version":"0.15.0"}],"formatVersion":1}"#).unwrap();
        fs::write(d.path().join("src/instgroups.json"), r#"{"formatVersion":"1","groups":{"Modded":{"hidden":false,"instances":["Pack One"]}}}"#).unwrap();
        let i = import(
            &src,
            &d.path().join("out"),
            Some(&d.path().join("src/instgroups.json")),
        )
        .unwrap();
        let c = &i.config;
        assert_eq!(
            (c.mc_version.as_str(), c.loader.kind, c.max_mem_mb, c.width),
            ("1.20.1", LoaderKind::Fabric, Some(6144), Some(1000))
        );
        assert_eq!(c.jvm_args, vec!["-XX:+UseZGC", "-Dx=a b"]);
        assert_eq!(
            (c.group.as_str(), c.play_time_secs, c.last_played),
            ("Modded", 3600, 1_700_000_000)
        );
        assert_eq!(c.notes, "hello\nworld");
        assert!(i.mods_dir().join("a.jar").exists());
    }

    #[test]
    fn rejects_other_folders() {
        let d = tempfile::tempdir().unwrap();
        assert!(import(d.path(), &d.path().join("o"), None).is_err());
    }

    #[test]
    fn forge_and_neoforge_components() {
        let (mc, l) = components(
            r#"{"components":[{"uid":"net.minecraft","version":"1.20.4"},{"uid":"net.neoforged","version":"20.4.1"}]}"#,
        );
        assert_eq!((mc.as_str(), l.kind), ("1.20.4", LoaderKind::Neoforge));
    }
}
