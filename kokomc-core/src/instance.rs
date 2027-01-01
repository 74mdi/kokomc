//! Instances: a folder with `instance.cfg`, a `minecraft/` game directory and `.koko/` metadata.

use crate::CoreError;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

pub const CONFIG_FILE: &str = "instance.cfg";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum LoaderKind {
    #[default]
    Vanilla,
    Fabric,
    Quilt,
    Forge,
    Neoforge,
    /// Fabric for Minecraft 1.3 to 1.13 (Legacy Fabric project).
    LegacyFabric,
    /// Fabric for Beta 1.7.3 (Babric project).
    Babric,
    /// LiteLoader, Minecraft 1.5.2 to 1.12.2 (tweaker over launchwrapper).
    LiteLoader,
}

impl LoaderKind {
    /// The loader name Modrinth filters by. Legacy Fabric and Babric mods are listed under
    /// `fabric` there (not verified against every project).
    pub fn modrinth_slug(self) -> String {
        match self {
            LoaderKind::LegacyFabric | LoaderKind::Babric => "fabric".into(),
            LoaderKind::LiteLoader => "liteloader".into(),
            k => k.label().to_lowercase(),
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            LoaderKind::Vanilla => "Vanilla",
            LoaderKind::Fabric => "Fabric",
            LoaderKind::Quilt => "Quilt",
            LoaderKind::Forge => "Forge",
            LoaderKind::Neoforge => "NeoForge",
            LoaderKind::LegacyFabric => "Legacy Fabric",
            LoaderKind::Babric => "Babric",
            LoaderKind::LiteLoader => "LiteLoader",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct Loader {
    #[serde(default)]
    pub kind: LoaderKind,
    /// Empty for vanilla.
    #[serde(default)]
    pub version: String,
}

/// Which Minecraft edition an instance runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum Edition {
    #[default]
    Java,
    /// Runs through the external mcpelauncher project; see crate::bedrock.
    Bedrock,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InstanceConfig {
    pub name: String,
    pub mc_version: String,
    #[serde(default)]
    pub edition: Edition,
    #[serde(default)]
    pub loader: Loader,
    #[serde(default)]
    pub group: String,
    #[serde(default)]
    pub icon: String,
    #[serde(default)]
    pub notes: String,
    /// Where the instance came from when a pack platform made it, like "ATLauncher SkyFactory4
    /// 4.2.4". Empty for an instance made by hand or from a .mrpack, which records a pack state
    /// instead. Kept apart from `notes`, which is the user's own field.
    #[serde(default)]
    pub pack_source: String,
    /// Path to a Java executable. Empty means pick one automatically.
    #[serde(default)]
    pub java_path: String,
    #[serde(default)]
    pub min_mem_mb: Option<u32>,
    #[serde(default)]
    pub max_mem_mb: Option<u32>,
    #[serde(default)]
    pub jvm_args: Vec<String>,
    #[serde(default)]
    pub env: BTreeMap<String, String>,
    #[serde(default)]
    pub width: Option<u32>,
    #[serde(default)]
    pub height: Option<u32>,
    #[serde(default)]
    pub pre_launch: String,
    #[serde(default)]
    pub post_exit: String,
    /// A command that wraps the Java command, e.g. `gamemoderun`.
    #[serde(default)]
    pub wrapper: String,
    /// Helpers to run the game under: `gamemode`, `mangohud`, `prime`.
    #[serde(default)]
    pub tools: Vec<String>,
    /// Hide the Wayland display from the game so it runs through XWayland (Linux).
    #[serde(default)]
    pub force_x11: bool,
    /// Use the system GLFW instead of the one bundled in the game (Linux; fixes Wayland and arm64 on old versions).
    #[serde(default)]
    pub system_glfw: bool,
    /// Use the system OpenAL instead of the bundled one (Linux).
    #[serde(default)]
    pub system_openal: bool,
    /// Bedrock only: which imported game build to run (id from `kokomc bedrock games`). Empty means
    /// the first one.
    #[serde(default)]
    pub bedrock_game: String,
    /// Bedrock only: keep worlds and settings inside this instance instead of the shared
    /// mcpelauncher folder. New Bedrock instances turn this on; older ones keep their data where it was.
    #[serde(default)]
    pub bedrock_isolated: bool,
    /// Bedrock only: GPU choice. "" = system default, "offload" = Mesa/PRIME offload (DRI_PRIME=1),
    /// "nvidia" = NVIDIA render offload.
    #[serde(default)]
    pub bedrock_gpu: String,
    /// Bedrock only: start the client with FMOD off (no sound, avoids audio-device crashes).
    #[serde(default)]
    pub bedrock_no_audio: bool,
    /// Bedrock only: force an OpenGL ES surface instead of the desktop-GL patch.
    #[serde(default)]
    pub bedrock_gles: bool,
    /// Bedrock only: rewrite textures for 1.16.210 to 1.17.4x (`-tp`).
    #[serde(default)]
    pub bedrock_texture_patch: bool,
    /// Bedrock only: flags for the game's V8 engine (`-v8f`).
    #[serde(default)]
    pub bedrock_v8_flags: String,
    /// Bedrock only: extra mod folders the client loads (`-m`, joined with commas).
    #[serde(default)]
    pub bedrock_mods: Vec<String>,
    /// Bedrock only: only allow free (trial) versions (`-f`).
    #[serde(default)]
    pub bedrock_free_only: bool,
    /// Bedrock only: anything else for the client's command line, split like a shell would.
    #[serde(default)]
    pub bedrock_extra_args: String,
    /// Bedrock only: Mesa software rendering (`LIBGL_ALWAYS_SOFTWARE=1`), for machines without a GPU.
    #[serde(default)]
    pub bedrock_software_gl: bool,
    /// Bedrock only: Mesa GL version override such as `4.6` (`MESA_GL_VERSION_OVERRIDE`).
    #[serde(default)]
    pub bedrock_mesa_gl: String,
    /// Bedrock only: driver v-sync override, "" (leave), "on" or "off" (`vblank_mode`, `__GL_SYNC_TO_VBLANK`).
    #[serde(default)]
    pub bedrock_driver_vsync: String,
    /// Bedrock only: keys written into the game's options.txt before each start.
    #[serde(default)]
    pub bedrock_game_options: std::collections::BTreeMap<String, String>,
    /// Seconds since the Unix epoch.
    #[serde(default)]
    pub created: u64,
    #[serde(default)]
    pub last_played: u64,
    #[serde(default)]
    pub play_time_secs: u64,
}

impl InstanceConfig {
    pub fn new(name: &str, mc_version: &str, loader: Loader) -> InstanceConfig {
        InstanceConfig {
            name: name.to_string(),
            mc_version: mc_version.to_string(),
            edition: Edition::Java,
            loader,
            group: String::new(),
            icon: String::new(),
            notes: String::new(),
            pack_source: String::new(),
            java_path: String::new(),
            min_mem_mb: None,
            max_mem_mb: None,
            jvm_args: Vec::new(),
            env: BTreeMap::new(),
            width: None,
            height: None,
            pre_launch: String::new(),
            post_exit: String::new(),
            wrapper: String::new(),
            tools: Vec::new(),
            force_x11: false,
            system_glfw: false,
            system_openal: false,
            bedrock_game: String::new(),
            bedrock_isolated: false,
            bedrock_gpu: String::new(),
            bedrock_no_audio: false,
            bedrock_gles: false,
            bedrock_texture_patch: false,
            bedrock_v8_flags: String::new(),
            bedrock_mods: Vec::new(),
            bedrock_free_only: false,
            bedrock_extra_args: String::new(),
            bedrock_software_gl: false,
            bedrock_mesa_gl: String::new(),
            bedrock_driver_vsync: String::new(),
            bedrock_game_options: Default::default(),
            created: now(),
            last_played: 0,
            play_time_secs: 0,
        }
    }
}

pub fn now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

#[derive(Debug, Clone)]
pub struct Instance {
    pub id: String,
    pub dir: PathBuf,
    pub config: InstanceConfig,
}

/// A folder name from a display name: lowercase letters and digits joined by dashes.
pub fn slug(name: &str) -> String {
    let mut out = String::new();
    let mut dash = false;
    for c in name.chars() {
        if c.is_alphanumeric() && c.is_ascii() {
            out.push(c.to_ascii_lowercase());
            dash = false;
        } else if !dash && !out.is_empty() {
            out.push('-');
            dash = true;
        }
    }
    while out.ends_with('-') {
        out.pop();
    }
    // Long names make long paths; Windows stops at 260 characters.
    out.truncate(48);
    while out.ends_with('-') {
        out.pop();
    }
    if out.is_empty() {
        out.push_str("instance");
    }
    // Windows cannot create a folder with a device name (con, nul, com1, ...).
    const RESERVED: [&str; 4] = ["con", "prn", "aux", "nul"];
    let is_com_lpt = (out.starts_with("com") || out.starts_with("lpt"))
        && out.len() == 4
        && out.as_bytes()[3].is_ascii_digit();
    if RESERVED.contains(&out.as_str()) || is_com_lpt {
        out.push_str("-instance");
    }
    out
}

impl Instance {
    pub fn game_dir(&self) -> PathBuf {
        self.dir.join("minecraft")
    }
    pub fn meta_dir(&self) -> PathBuf {
        self.dir.join(".koko")
    }
    pub fn is_bedrock(&self) -> bool {
        self.config.edition == Edition::Bedrock
    }
    pub fn mods_dir(&self) -> PathBuf {
        self.game_dir().join("mods")
    }
    /// The instance's icon file: the configured one, or an `icon.png` dropped
    /// into the instance folder (the Prism convention).
    pub fn icon_path(&self) -> Option<PathBuf> {
        let name = if self.config.icon.is_empty() {
            "icon.png"
        } else {
            self.config.icon.as_str()
        };
        let p = self.dir.join(name);
        p.is_file().then_some(p)
    }

    pub fn create(instances_root: &Path, config: InstanceConfig) -> Result<Instance, CoreError> {
        if config.name.trim().is_empty() {
            return Err(CoreError::Invalid("an instance needs a name".into()));
        }
        fs::create_dir_all(instances_root)?;
        let base = slug(&config.name);
        let mut id = base.clone();
        let mut n = 2;
        while instances_root.join(&id).exists() {
            id = format!("{base}-{n}");
            n += 1;
        }
        let dir = instances_root.join(&id);
        fs::create_dir_all(dir.join("minecraft"))?;
        fs::create_dir_all(dir.join(".koko"))?;
        let inst = Instance { id, dir, config };
        inst.save()?;
        Ok(inst)
    }

    pub fn load(dir: &Path) -> Result<Instance, CoreError> {
        let text = fs::read_to_string(dir.join(CONFIG_FILE))?;
        let config: InstanceConfig = toml::from_str(&text)
            .map_err(|e| CoreError::Config(format!("{}: {e}", dir.display())))?;
        let id = dir
            .file_name()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_default();
        Ok(Instance {
            id,
            dir: dir.to_path_buf(),
            config,
        })
    }

    pub fn save(&self) -> Result<(), CoreError> {
        let full =
            toml::to_string_pretty(&self.config).map_err(|e| CoreError::Config(e.to_string()))?;
        let mut v: toml::Value =
            toml::from_str(&full).map_err(|e| CoreError::Config(e.to_string()))?;
        Self::strip_keys_for_edition(&mut v, self.is_bedrock());
        let text = toml::to_string_pretty(&v).map_err(|e| CoreError::Config(e.to_string()))?;
        // Write then rename so a crash never leaves half a config.
        let tmp = self.dir.join(format!("{CONFIG_FILE}.tmp"));
        fs::write(&tmp, text)?;
        fs::rename(&tmp, self.dir.join(CONFIG_FILE))?;
        Ok(())
    }

    /// A Java instance's config holds no bedrock key, and a Bedrock instance's holds no Java runtime key.
    /// On 0.1.169 a fresh Java instance wrote fourteen bedrock lines - bedrock_gles, bedrock_v8_flags,
    /// bedrock_texture_patch and the rest - that nothing reads and nothing ever will, so the file
    /// described an instance that cannot exist. The fields stay in the record and read back as their
    /// defaults, so nothing that saves and loads changes meaning; the file now says what the instance is.
    fn strip_keys_for_edition(v: &mut toml::Value, bedrock: bool) {
        const BEDROCK: &[&str] = &[
            "bedrock_game",
            "bedrock_isolated",
            "bedrock_gpu",
            "bedrock_no_audio",
            "bedrock_gles",
            "bedrock_texture_patch",
            "bedrock_v8_flags",
            "bedrock_mods",
            "bedrock_free_only",
            "bedrock_extra_args",
            "bedrock_software_gl",
            "bedrock_mesa_gl",
            "bedrock_driver_vsync",
            "bedrock_game_options",
        ];
        const JAVA: &[&str] = &[
            "java_path",
            "min_mem_mb",
            "max_mem_mb",
            "jvm_args",
            "force_x11",
            "system_glfw",
            "system_openal",
        ];
        let Some(t) = v.as_table_mut() else {
            return;
        };
        for k in if bedrock { JAVA } else { BEDROCK } {
            t.remove(*k);
        }
    }

    /// Every instance under `instances_root`. Folders with a broken config are returned as errors, not hidden.
    pub fn list(instances_root: &Path) -> Vec<Result<Instance, CoreError>> {
        let Ok(rd) = fs::read_dir(instances_root) else {
            return Vec::new();
        };
        let mut dirs: Vec<PathBuf> = rd
            .filter_map(|e| e.ok())
            .map(|e| e.path())
            .filter(|p| p.join(CONFIG_FILE).is_file())
            .collect();
        dirs.sort();
        dirs.iter().map(|d| Instance::load(d)).collect()
    }

    pub fn duplicate(&self, instances_root: &Path, new_name: &str) -> Result<Instance, CoreError> {
        let mut cfg = self.config.clone();
        // The copy needs a name whose folder is free. Duplicating the same instance twice used to
        // ask for the same folder twice: the copy was made in staging and then the rename failed
        // with "directory not empty", which reads as a broken app rather than "that name is taken".
        // The name is settled before anything is written, so a second press makes "wtest copy 2".
        let mut name = new_name.to_string();
        let mut n = 2;
        while instances_root.join(slug(&name)).exists() {
            name = format!("{new_name} {n}");
            n += 1;
        }
        cfg.name = name;
        cfg.created = now();
        cfg.last_played = 0;
        cfg.play_time_secs = 0;
        // Built in a staging folder and moved into place only once it is whole. A copy that stopped
        // halfway would leave a folder holding a valid instance config, so the list would draw it
        // as a real instance with files missing and offer a Play button for it.
        crate::staging::with_staging(instances_root, "dup", |stage| {
            let copy = Instance::create(stage, cfg)?;
            copy_dir(&self.game_dir(), &copy.game_dir())?;
            let dir = instances_root.join(&copy.id);
            fs::rename(&copy.dir, &dir)?;
            Instance::load(&dir)
        })
    }

    pub fn rename(&mut self, name: &str) -> Result<(), CoreError> {
        if name.trim().is_empty() {
            return Err(CoreError::Invalid("an instance needs a name".into()));
        }
        self.config.name = name.to_string();
        self.save()
    }

    /// Delete the instance folder and everything in it. This is the one irreversible call in the
    /// app, so it refuses a folder that does not hold an instance config: a wrong or empty `dir`
    /// would otherwise remove whatever it points at, including the instances root or the data dir.
    pub fn delete(self) -> Result<(), CoreError> {
        if !self.dir.join(CONFIG_FILE).is_file() {
            return Err(CoreError::Invalid(format!(
                "refusing to delete {}: it does not hold an instance config",
                self.dir.display()
            )));
        }
        fs::remove_dir_all(&self.dir)?;
        Ok(())
    }

    /// Note that a launch started, before the game has run a second. A launcher that is closed,
    /// killed or crashes while the game runs never reaches `record_played`, so the list kept
    /// saying "never played" for an instance somebody had just played.
    pub fn record_started(&mut self, started: u64) -> Result<(), CoreError> {
        self.config.last_played = started;
        self.save()
    }

    pub fn record_played(&mut self, started: u64, ended: u64) -> Result<(), CoreError> {
        self.config.last_played = started;
        self.config.play_time_secs += ended.saturating_sub(started);
        self.save()
    }
}

pub fn copy_dir(from: &Path, to: &Path) -> Result<(), CoreError> {
    fs::create_dir_all(to)?;
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        let target = to.join(entry.file_name());
        let ty = entry.file_type()?;
        if ty.is_dir() {
            copy_dir(&entry.path(), &target)?;
        } else if ty.is_file() {
            fs::copy(entry.path(), target)?;
        }
        // Symlinks are skipped on purpose, a copy should not reach outside the instance.
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_saved_config_carries_only_the_keys_its_edition_reads() {
        use super::{Edition, Instance};
        let t = tempfile::tempdir().unwrap();
        for (edition, name) in [(Edition::Java, "J"), (Edition::Bedrock, "B")] {
            let mut c = cfg(name);
            c.edition = edition;
            let mut v: toml::Value = toml::from_str(&toml::to_string_pretty(&c).unwrap()).unwrap();
            Instance::strip_keys_for_edition(&mut v, c.edition == Edition::Bedrock);
            let text = toml::to_string_pretty(&v).unwrap();
            if c.edition == Edition::Java {
                assert!(
                    !text.contains("bedrock"),
                    "a Java instance writes no bedrock key: {text}"
                );
            } else {
                for k in ["jvm_args", "java_path", "min_mem_mb", "max_mem_mb"] {
                    assert!(
                        !text.contains(k),
                        "a Bedrock instance writes no {k}: {text}"
                    );
                }
            }
            // What it writes still reads back as the same instance.
            let back: super::InstanceConfig = toml::from_str(&text).unwrap();
            assert_eq!(back.name, c.name);
            assert_eq!(back.edition, c.edition);
            assert_eq!(back.max_mem_mb, c.max_mem_mb);
        }
        drop(t);
    }

    fn cfg(name: &str) -> InstanceConfig {
        InstanceConfig::new(
            name,
            "1.21.4",
            Loader {
                kind: LoaderKind::Fabric,
                version: "0.16.9".into(),
            },
        )
    }

    #[cfg(unix)]
    #[test]
    fn a_duplicate_that_fails_partway_leaves_no_instance_behind() {
        use std::os::unix::fs::PermissionsExt;
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().join("instances");
        let inst = Instance::create(&root, cfg("held")).unwrap();
        let blocked = inst.game_dir().join("blocked");
        std::fs::create_dir_all(&blocked).unwrap();
        let secret = blocked.join("secret.bin");
        std::fs::write(&secret, b"x").unwrap();
        std::fs::set_permissions(&secret, std::fs::Permissions::from_mode(0o000)).unwrap();
        let err = inst
            .duplicate(&root, "held copy")
            .expect_err("the copy cannot read a file it was told to copy");
        assert!(
            err.to_string().to_lowercase().contains("permission denied"),
            "{err}"
        );
        let left: Vec<String> = std::fs::read_dir(&root)
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().to_string())
            .collect();
        assert_eq!(left.len(), 1, "only the original is left: {left:?}");
        assert!(left[0].starts_with("held"), "{left:?}");
        std::fs::set_permissions(&secret, std::fs::Permissions::from_mode(0o600)).unwrap();
    }

    #[test]
    fn duplicating_twice_takes_the_next_free_name() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().join("instances");
        std::fs::create_dir_all(&root).unwrap();
        let first = Instance::create(&root, cfg("wtest")).unwrap();
        std::fs::create_dir_all(first.game_dir().join("mods")).unwrap();
        let a = first.duplicate(&root, "wtest copy").unwrap();
        assert_eq!(a.config.name, "wtest copy");
        assert_eq!(a.id, "wtest-copy");
        let b = first.duplicate(&root, "wtest copy").unwrap();
        assert_eq!(b.config.name, "wtest copy 2", "the second copy is numbered");
        assert_eq!(b.id, "wtest-copy-2");
        assert!(
            Instance::load(&b.dir).is_ok(),
            "and the folder holds a real instance"
        );
        assert_eq!(Instance::list(&root).len(), 3, "all three are listed");
    }

    #[test]
    fn delete_refuses_a_folder_that_is_not_an_instance() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().join("instances");
        std::fs::create_dir_all(&root).unwrap();
        std::fs::write(root.join("something.txt"), "not an instance").unwrap();
        // A folder without an instance config is left alone, and says why.
        let stray = Instance {
            id: "stray".into(),
            dir: root.clone(),
            config: cfg("stray"),
        };
        let err = stray.delete().unwrap_err().to_string();
        assert!(err.contains("does not hold an instance config"), "{err}");
        assert!(
            root.join("something.txt").exists(),
            "the folder is still there"
        );

        // A real instance folder goes, with its game files.
        let made = Instance::create(&root, cfg("Old school")).unwrap();
        std::fs::create_dir_all(made.dir.join("minecraft/saves")).unwrap();
        let dir = made.dir.clone();
        made.delete().unwrap();
        assert!(!dir.exists(), "a real instance is deleted");
        assert!(root.exists(), "the instances root itself is not touched");
    }

    #[test]
    fn slug_avoids_windows_device_names() {
        assert_eq!(slug("CON"), "con-instance");
        assert_eq!(slug("nul"), "nul-instance");
        assert_eq!(slug("COM1"), "com1-instance");
        assert_eq!(slug("lpt9"), "lpt9-instance");
        assert_eq!(slug("console"), "console");
        assert_eq!(slug("com10"), "com10");
    }

    #[test]
    fn slug_is_capped() {
        let long = "a".repeat(200);
        assert_eq!(slug(&long).len(), 48);
        let dashy = format!("{} tail", "b".repeat(47));
        assert!(!slug(&dashy).ends_with('-'));
    }

    #[test]
    fn slugs() {
        assert_eq!(slug("My Cool Pack!"), "my-cool-pack");
        assert_eq!(slug("  "), "instance");
        assert_eq!(slug("نمط"), "instance");
        assert_eq!(slug("1.21.4 -- Fabric"), "1-21-4-fabric");
    }

    #[test]
    fn create_save_load_roundtrip() {
        let d = tempfile::tempdir().unwrap();
        let mut c = cfg("Survival");
        c.jvm_args = vec!["-XX:+UseZGC".into()];
        c.env.insert("MESA_GLTHREAD".into(), "true".into());
        c.max_mem_mb = Some(4096);
        let i = Instance::create(d.path(), c.clone()).unwrap();
        assert!(i.game_dir().is_dir() && i.meta_dir().is_dir());
        let back = Instance::load(&i.dir).unwrap();
        assert_eq!(back.config, c);
        assert_eq!(back.id, "survival");
    }

    #[test]
    fn duplicate_names_get_a_suffix() {
        let d = tempfile::tempdir().unwrap();
        let a = Instance::create(d.path(), cfg("Pack")).unwrap();
        let b = Instance::create(d.path(), cfg("Pack")).unwrap();
        assert_eq!((a.id.as_str(), b.id.as_str()), ("pack", "pack-2"));
    }

    #[test]
    fn duplicate_copies_the_game_dir_and_resets_stats() {
        let d = tempfile::tempdir().unwrap();
        let mut a = Instance::create(d.path(), cfg("Pack")).unwrap();
        fs::create_dir_all(a.mods_dir()).unwrap();
        fs::write(a.mods_dir().join("m.jar"), b"x").unwrap();
        // A launch that is still running, or a launcher killed while the game runs, records that
        // it started: the list must not say "never played" for an instance somebody just played.
        let mut c = a.clone();
        c.record_started(200).unwrap();
        assert_eq!(c.config.last_played, 200);
        assert_eq!(c.config.play_time_secs, 0);
        a.record_played(100, 160).unwrap();
        let b = a.duplicate(d.path(), "Pack copy").unwrap();
        assert_eq!(fs::read(b.mods_dir().join("m.jar")).unwrap(), b"x");
        assert_eq!(b.config.play_time_secs, 0);
        assert_eq!(a.config.play_time_secs, 60);
    }

    #[test]
    fn list_reports_broken_configs_instead_of_hiding_them() {
        let d = tempfile::tempdir().unwrap();
        Instance::create(d.path(), cfg("Good")).unwrap();
        fs::create_dir_all(d.path().join("bad")).unwrap();
        fs::write(d.path().join("bad").join(CONFIG_FILE), "name = [").unwrap();
        let l = Instance::list(d.path());
        assert_eq!(l.len(), 2);
        assert_eq!(l.iter().filter(|r| r.is_err()).count(), 1);
    }

    #[test]
    fn rename_and_delete() {
        let d = tempfile::tempdir().unwrap();
        let mut a = Instance::create(d.path(), cfg("Pack")).unwrap();
        assert!(a.rename(" ").is_err());
        a.rename("Renamed").unwrap();
        assert_eq!(Instance::load(&a.dir).unwrap().config.name, "Renamed");
        let dir = a.dir.clone();
        a.delete().unwrap();
        assert!(!dir.exists());
    }

    #[test]
    fn old_config_with_missing_fields_still_loads() {
        let d = tempfile::tempdir().unwrap();
        fs::create_dir_all(d.path().join("old")).unwrap();
        fs::write(
            d.path().join("old").join(CONFIG_FILE),
            "name = \"Old\"\nmc_version = \"1.12.2\"\n",
        )
        .unwrap();
        let i = Instance::load(&d.path().join("old")).unwrap();
        assert_eq!(i.config.loader.kind, LoaderKind::Vanilla);
    }
}
