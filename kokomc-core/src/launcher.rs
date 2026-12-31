//! From an instance and a signed-in account to a running game.

use crate::download::OnProgress;
use crate::install::{Installer, Prepared};
use crate::instance::Instance;
use crate::java::{self, JavaInstall};
use crate::launch::{Account, LaunchCommand, LaunchSpec};
use crate::meta::Env;
use crate::settings::NetPurpose;
use crate::{CoreError, Layout};
use std::collections::HashMap;
use std::path::Path;

pub const LAUNCHER_NAME: &str = "kokomc";

pub struct Ready {
    pub command: LaunchCommand,
    pub env: HashMap<String, String>,
    pub java: JavaInstall,
    /// Plain notes about helpers that were skipped.
    pub notes: Vec<String>,
}

/// A named set of JVM flags.
pub struct Preset {
    pub name: &'static str,
    pub about: &'static str,
    /// Oldest Java major these flags work on (0 = any).
    pub min_java: u32,
    pub flags: &'static [&'static str],
}

pub const PRESETS: &[Preset] = &[
    Preset {
        name: "vanilla",
        about: "no extra flags, the JVM defaults",
        min_java: 0,
        flags: &[],
    },
    Preset {
        name: "low-memory",
        about: "small heap use for 4 GB machines: serial collector, no extras",
        min_java: 0,
        flags: &["-XX:+UseSerialGC", "-Xss1M", "-XX:TieredStopAtLevel=1"],
    },
    Preset {
        name: "balanced",
        about: "G1 with shorter pauses, safe on every Java",
        min_java: 8,
        flags: &[
            "-XX:+UseG1GC",
            "-XX:MaxGCPauseMillis=100",
            "-XX:+ParallelRefProcEnabled",
        ],
    },
    Preset {
        name: "performance",
        about: "G1 tuned for smooth frames on a modern desktop",
        min_java: 8,
        flags: &[
            "-XX:+UseG1GC",
            "-XX:+ParallelRefProcEnabled",
            "-XX:MaxGCPauseMillis=200",
            "-XX:+UnlockExperimentalVMOptions",
            "-XX:+DisableExplicitGC",
            "-XX:G1NewSizePercent=30",
            "-XX:G1MaxNewSizePercent=40",
            "-XX:G1HeapRegionSize=8M",
        ],
    },
    Preset {
        name: "modded",
        about: "G1 with a larger reserve for big modpacks",
        min_java: 8,
        flags: &[
            "-XX:+UseG1GC",
            "-XX:+UnlockExperimentalVMOptions",
            "-XX:G1NewSizePercent=20",
            "-XX:G1ReservePercent=20",
            "-XX:MaxGCPauseMillis=50",
        ],
    },
    Preset {
        name: "aikar",
        about: "Aikar's well-known G1 flags (popular on servers and big packs)",
        min_java: 8,
        flags: &[
            "-XX:+UseG1GC",
            "-XX:+ParallelRefProcEnabled",
            "-XX:MaxGCPauseMillis=200",
            "-XX:+UnlockExperimentalVMOptions",
            "-XX:+DisableExplicitGC",
            "-XX:+AlwaysPreTouch",
            "-XX:G1NewSizePercent=30",
            "-XX:G1MaxNewSizePercent=40",
            "-XX:G1HeapRegionSize=8M",
            "-XX:G1ReservePercent=20",
            "-XX:G1HeapWastePercent=5",
            "-XX:G1MixedGCCountTarget=4",
            "-XX:InitiatingHeapOccupancyPercent=15",
            "-XX:G1MixedGCLiveThresholdPercent=90",
            "-XX:G1RSetUpdatingPauseTimePercent=5",
            "-XX:SurvivorRatio=32",
            "-XX:+PerfDisableSharedMem",
            "-XX:MaxTenuringThreshold=1",
        ],
    },
    Preset {
        name: "zgc",
        about: "ZGC, very short pauses, needs a big heap (Java 21+ for generational)",
        min_java: 17,
        flags: &["-XX:+UseZGC", "-XX:+ZGenerational"],
    },
    Preset {
        name: "shenandoah",
        about: "Shenandoah, short pauses (not in every JDK build)",
        min_java: 17,
        flags: &["-XX:+UseShenandoahGC", "-XX:+UnlockExperimentalVMOptions"],
    },
];

pub fn find_preset(name: &str) -> Option<&'static Preset> {
    PRESETS.iter().find(|p| p.name == name)
}

/// Extra JVM flag presets from the settings page. Unknown names give no flags.
pub fn preset_args(name: &str) -> Vec<String> {
    find_preset(name)
        .map(|p| p.flags.iter().map(|s| s.to_string()).collect())
        .unwrap_or_default()
}

/// A plain warning when a preset does not suit this Java, or the heap does not suit this
/// machine. `java_major` and `ram_mb` are None when unknown.
pub fn preset_warnings(
    preset: &str,
    java_major: Option<u32>,
    max_mem_mb: Option<u32>,
    ram_mb: Option<u64>,
) -> Vec<String> {
    let mut out = Vec::new();
    if let (Some(p), Some(j)) = (find_preset(preset), java_major) {
        if j < p.min_java {
            out.push(format!(
                "{} needs Java {}+, this instance uses Java {j}",
                p.name, p.min_java
            ));
        }
        if preset == "zgc" && j < 21 {
            out.push("-XX:+ZGenerational is only understood by Java 21+; older Java will refuse to start with it".into());
        }
    }
    if let (Some(m), Some(r)) = (max_mem_mb, ram_mb) {
        let m = m as u64;
        if m >= r {
            out.push(format!("the memory limit ({m} MB) is not below this machine's RAM ({r} MB); the game will swap or be killed"));
        } else if m * 100 > r * 75 {
            out.push(format!("the memory limit ({m} MB) takes over 75% of this machine's RAM ({r} MB); the system and other apps will starve"));
        }
    }
    if matches!(max_mem_mb, Some(m) if m > 16384) && preset != "zgc" && preset != "shenandoah" {
        out.push("a heap over 16 GB with G1 can pause for long; ZGC suits it better".into());
    }
    out
}

/// Split a line of JVM arguments the way a shell would for simple cases: spaces, and double or single quotes.
pub fn split_args(s: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut quote: Option<char> = None;
    let mut has = false;
    for c in s.chars() {
        match (quote, c) {
            (Some(q), c) if c == q => quote = None,
            (Some(_), c) => cur.push(c),
            (None, '"') | (None, '\'') => {
                quote = Some(c);
                has = true;
            }
            (None, c) if c.is_whitespace() => {
                if has || !cur.is_empty() {
                    out.push(std::mem::take(&mut cur));
                    has = false;
                }
            }
            (None, c) => cur.push(c),
        }
    }
    if has || !cur.is_empty() {
        out.push(cur);
    }
    out
}

/// Install what is missing, pick Java (downloading a managed one if none fits), extract natives and build the command.
pub async fn prepare(
    layout: &Layout,
    installer: &Installer,
    inst: &Instance,
    account: Account,
    join_server: Option<String>,
    join_world: Option<String>,
    on_progress: Option<OnProgress>,
) -> Result<Ready, CoreError> {
    let cfg = &inst.config;
    let version = installer.resolve(&cfg.mc_version, &cfg.loader).await?;
    let prepared: Prepared = installer
        .install(version, &cfg.mc_version, &inst.game_dir(), on_progress)
        .await?;

    let java = if !cfg.java_path.is_empty() {
        java::probe(Path::new(&cfg.java_path), false)
            .await
            .ok_or_else(|| CoreError::Invalid(format!("{} is not a working Java", cfg.java_path)))?
    } else {
        let need = prepared.version.required_java();
        let found = java::detect(layout).await;
        match java::pick(&found, need) {
            Some(j) => j.clone(),
            None => java::install_managed(layout, &installer.dl, java::ADOPTIUM_API, need).await?,
        }
    };

    let natives_dir = inst.meta_dir().join("natives");
    let _ = std::fs::remove_dir_all(&natives_dir);
    for (jar, exclude) in &prepared.native_jars {
        crate::launch::natives::extract(jar, &natives_dir, exclude)
            .map_err(|e| CoreError::Invalid(e.to_string()))?;
    }
    std::fs::create_dir_all(&natives_dir)?;
    std::fs::create_dir_all(inst.game_dir())?;

    // Log4Shell: old versions ship a vulnerable log4j. Turn lookups off, and give versions with no
    // logging config at all Mojang's fixed one.
    let mut extra_jvm = cfg.jvm_args.clone();
    let mut logging_config = prepared.logging_config.clone();
    if let Some(l4j) = crate::log4shell::vulnerable_log4j(&prepared.version) {
        extra_jvm.extend(crate::log4shell::flags(&l4j));
        if let Some(fixed) = crate::log4shell::fixed_config(&l4j) {
            let dest = layout.assets().join("log_configs").join(fixed.file);
            let job =
                crate::download::Job::new(fixed.url, &dest, NetPurpose::GameFiles).sha1(fixed.sha1);
            // A failed download must not stop the game from starting; the flags above still apply.
            if installer.dl.run(vec![job], None).await.is_ok() {
                extra_jvm.push(format!("-Dlog4j.configurationFile={}", dest.display()));
                logging_config = None;
            }
        }
    }

    // FML 1.6 (forge before 1.7) validates the client jar's signing
    // certificate against a hardcoded one; the jar Mojang serves today no
    // longer matches it, so FML refuses to launch. FML's own escape hatch.
    if cfg.loader.kind == crate::LoaderKind::Forge && pre_1_7(&cfg.mc_version) {
        extra_jvm.push("-Dfml.ignoreInvalidMinecraftCertificates=true".into());
    }

    // Pre-1.6 Minecraft ignores --gameDir: its game dir comes from this
    // legacy system property. Without it every old instance shares
    // ~/.minecraft, and FML's relaunch lib dir lands there too.
    if pre_1_6(&cfg.mc_version) {
        extra_jvm.push(format!(
            "-Dminecraft.applet.TargetDirectory={}",
            inst.game_dir().display()
        ));
    }

    // Jar-mod-era FML (MC 1.4.4-1.5.2) bootstraps its relaunch libraries
    // from a dead host and then hangs; seed them from a mirror instead.
    if cfg.loader.kind == crate::LoaderKind::Forge {
        crate::forge::ensure_fml_libs(&installer.dl, &inst.game_dir(), &cfg.mc_version).await?;
    }

    let mut sys_notes = Vec::new();
    if cfg!(target_os = "linux") && (cfg.system_glfw || cfg.system_openal) {
        let (f, n) = crate::wrappers::system_lib_flags(
            cfg.system_glfw,
            cfg.system_openal,
            crate::wrappers::system_lib_dirs(),
        );
        extra_jvm.extend(f);
        sys_notes = n;
    }

    let spec = LaunchSpec {
        java: java.path.clone(),
        version: prepared.version.clone(),
        game_dir: inst.game_dir(),
        assets_root: prepared.assets_root.clone(),
        libraries_dir: layout.libraries(),
        natives_dir,
        classpath: prepared.classpath.clone(),
        min_mem_mb: cfg.min_mem_mb,
        max_mem_mb: cfg.max_mem_mb.or_else(|| {
            // Nothing chosen: size the heap from RAM and the number of mods.
            let mods = std::fs::read_dir(inst.game_dir().join("mods"))
                .map(|d| d.flatten().count())
                .unwrap_or(0);
            Some(crate::tune::suggest_mem_mb(crate::tune::total_ram_mb(), mods) as u32)
        }),
        extra_jvm,
        extra_game: Vec::new(),
        width: cfg.width,
        height: cfg.height,
        account,
        launcher_name: LAUNCHER_NAME.into(),
        launcher_version: env!("CARGO_PKG_VERSION").into(),
        logging_config,
        join_server,
        join_world,
        legacy_assets_dir: prepared.legacy_assets_dir.clone(),
    };
    let mut command = crate::launch::command::build(&spec, &Env::current())
        .map_err(|e| CoreError::Invalid(e.to_string()))?;
    if !cfg.wrapper.is_empty() {
        let mut parts = split_args(&cfg.wrapper);
        if !parts.is_empty() {
            let program = parts.remove(0);
            parts.push(command.program.display().to_string());
            parts.extend(std::mem::take(&mut command.args));
            command.program = program.into();
            command.args = parts;
        }
    }
    let helpers = crate::wrappers::compose(
        &cfg.tools,
        cfg.force_x11,
        cfg!(target_os = "linux"),
        crate::wrappers::on_path,
    );
    if !helpers.prefix.is_empty() {
        let mut parts = helpers.prefix;
        let program = parts.remove(0);
        parts.push(command.program.display().to_string());
        parts.extend(std::mem::take(&mut command.args));
        command.program = program.into();
        command.args = parts;
    }
    let mut env: HashMap<String, String> = helpers.env;
    // The instance's own variables win over a helper's.
    env.extend(cfg.env.iter().map(|(k, v)| (k.clone(), v.clone())));
    ensure_utf8_locale(&mut env);
    Ok(Ready {
        command,
        env,
        java,
        notes: helpers.notes.into_iter().chain(sys_notes).collect(),
    })
}

/// A C/POSIX locale makes the JVM decode file paths as ASCII
/// (sun.jnu.encoding), so a game installed under a non-ASCII path cannot even
/// read its own jars (fails with "Error loading java.security file"). Give the
/// child a UTF-8 locale unless one is already set.
pub(crate) fn ensure_utf8_locale(env: &mut HashMap<String, String>) {
    let utf8_locale = ["LC_ALL", "LC_CTYPE", "LANG"].iter().any(|k| {
        env.get(*k)
            .map(|v| {
                let v = v.to_uppercase();
                v.contains("UTF-8") || v.contains("UTF8")
            })
            .unwrap_or(false)
    });
    if !utf8_locale {
        env.insert("LC_ALL".into(), "C.UTF-8".into());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn utf8_locale_added_when_missing() {
        let mut env = HashMap::new();
        ensure_utf8_locale(&mut env);
        assert_eq!(env.get("LC_ALL").map(String::as_str), Some("C.UTF-8"));
    }

    #[test]
    fn utf8_locale_added_when_posix() {
        let mut env = HashMap::from([("LANG".to_string(), "POSIX".to_string())]);
        ensure_utf8_locale(&mut env);
        assert_eq!(env.get("LC_ALL").map(String::as_str), Some("C.UTF-8"));
    }

    #[test]
    fn utf8_locale_kept_when_set() {
        let mut env = HashMap::from([("LANG".to_string(), "en_US.UTF-8".to_string())]);
        ensure_utf8_locale(&mut env);
        assert!(!env.contains_key("LC_ALL"));
    }

    #[test]
    fn splits_quoted_arguments() {
        assert_eq!(
            split_args("-Xmx2G -Dname=\"a b\" 'c d'"),
            vec!["-Xmx2G", "-Dname=a b", "c d"]
        );
        assert_eq!(split_args("  "), Vec::<String>::new());
        assert_eq!(split_args("\"\""), vec![""]);
    }

    #[test]
    fn preset_table_and_warnings() {
        assert!(find_preset("aikar").unwrap().flags.len() > 10);
        assert!(preset_args("nonsense").is_empty());
        assert!(preset_args("low-memory").contains(&"-XX:+UseSerialGC".to_string()));
        let w = preset_warnings("zgc", Some(17), Some(7000), Some(8000));
        assert_eq!(w.len(), 2, "{w:?}");
        assert!(preset_warnings("balanced", Some(21), Some(4096), Some(16000)).is_empty());
        assert!(!preset_warnings("balanced", Some(21), Some(8000), Some(8000)).is_empty());
        assert!(
            preset_warnings("balanced", Some(21), Some(20000), Some(64000))[0].contains("16 GB")
        );
    }

    #[test]
    fn presets() {
        assert!(preset_args("performance").contains(&"-XX:+UseG1GC".to_string()));
        assert!(preset_args("vanilla").is_empty());
    }
}

/// True for Minecraft versions before 1.7 (1.6.x, 1.5.x, alpha/beta).
fn era_minor(mc: &str) -> Option<u32> {
    let mut it = mc.split('.');
    let major = it.next()?.parse::<u32>().ok()?;
    let minor = it.next()?.parse::<u32>().ok()?;
    (major == 1).then_some(minor)
}

fn pre_1_7(mc: &str) -> bool {
    // alpha/beta ids (a1.0.4, b1.7.3) do not parse and are all pre-1.7
    match era_minor(mc) {
        Some(minor) => minor < 7,
        None => !mc.starts_with("26"),
    }
}

fn pre_1_6(mc: &str) -> bool {
    match era_minor(mc) {
        Some(minor) => minor < 6,
        None => !mc.starts_with("26"),
    }
}

#[cfg(test)]
mod pre_1_7_tests {
    #[test]
    fn pre_1_6_detection() {
        assert!(super::pre_1_6("1.5.2"));
        assert!(super::pre_1_6("1.4.7"));
        assert!(super::pre_1_6("b1.7.3"));
        assert!(!super::pre_1_6("1.6.4"));
        assert!(!super::pre_1_6("1.20.1"));
        assert!(!super::pre_1_6("26.1"));
    }

    #[test]
    fn era_detection() {
        assert!(super::pre_1_7("1.6.4"));
        assert!(super::pre_1_7("1.5.2"));
        assert!(super::pre_1_7("b1.7.3"));
        assert!(super::pre_1_7("a1.0.4"));
        assert!(!super::pre_1_7("1.7.10"));
        assert!(!super::pre_1_7("1.20.1"));
        assert!(!super::pre_1_7("26.1"));
    }
}
