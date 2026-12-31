//! Bedrock Edition support through the external mcpelauncher project
//! (https://github.com/minecraft-linux/mcpelauncher-manifest, GPLv3).
//!
//! kokomc never downloads the game and never opens mcpelauncher's Qt window.
//! It runs only the headless `mcpelauncher-client` binary straight into the
//! game, against game files the owner imports from their own Minecraft
//! Bedrock APK (`mcpelauncher-extract`). Google Play sign-in and the game
//! download live in mcpelauncher's Qt UI, which kokomc does not ship, so the
//! owner brings the APK from their own purchase. kokomc ships or fetches the
//! project's official build, unmodified apart from dropping the Qt parts it
//! never runs. No mcpelauncher code is part of kokomc's MIT sources.

use std::path::{Path, PathBuf};
use std::process::Command;

use crate::download::{Downloader, Job, OnProgress};
use crate::settings::NetPurpose;

/// What the user needs to know before pressing play on a Bedrock instance.
pub const REQUIREMENTS: &str = "Bedrock Edition runs through the mcpelauncher project's \
headless client, with no Qt window. It needs the Minecraft: Bedrock APK from your own Google Play \
purchase (kokomc cannot sign in to Google Play; import the APK once and kokomc extracts it), \
a 64-bit x86 CPU with SSSE3/SSE4.1/SSE4.2/POPCNT, and OpenGL ES 3.0 for recent versions. \
Xbox Live sign-in needs mcpelauncher's Qt UI, so online Xbox features are not available \
from kokomc. On ARM Linux upstream publishes an arm64 build, but kokomc has not tested it; \
treat Bedrock there as unverified.";

/// Shown when mcpelauncher is not set up yet. kokomc sets it up itself.
pub const INSTALL_HINT: &str =
    "press play and kokomc downloads the official mcpelauncher build itself (one time)";

/// License honesty: whose code this is and where it comes from.
pub const BUNDLE_NOTICE: &str = "mcpelauncher is its own GPLv3 project by the minecraft-linux \
authors. kokomc ships or downloads the project's official build, Qt window dropped \
(github.com/minecraft-linux/appimage-builder releases) and only starts it; the source is at \
github.com/minecraft-linux/mcpelauncher-manifest.";

/// The official build kokomc bundles and downloads.
pub const MCPE_VERSION: &str = "1.1.1.802";
const MCPE_BASE: &str =
    "https://github.com/minecraft-linux/appimage-builder/releases/download/v1.1.1-802";

/// The official AppImage for this machine's CPU.
pub struct Asset {
    pub name: &'static str,
    pub url: String,
    pub size: u64,
    pub sha1: &'static str,
}

/// The official build for this CPU, or None on architectures it has no build for.
pub fn asset() -> Option<Asset> {
    let (name, size, sha1) = match std::env::consts::ARCH {
        "x86_64" => (
            "Minecraft_Bedrock_Launcher-x86_64-v1.1.1.802.AppImage",
            118_121_664,
            "fd4e1e9dabc8ccbc41b5ab3ffba76b3d4877fe09",
        ),
        "aarch64" => (
            "Minecraft_Bedrock_Launcher-arm64-v1.1.1.802.AppImage",
            116_236_672,
            "eea7660c375ba78ebc7e2fc79b1a018d5324253d",
        ),
        _ => return None,
    };
    Some(Asset {
        name,
        url: format!("{MCPE_BASE}/{name}"),
        size,
        sha1,
    })
}

/// A way to start the headless mcpelauncher client on this machine.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Backend {
    /// The trimmed official build shipped inside kokomc's packages (tree root).
    Bundled(PathBuf),
    /// The trimmed official build kokomc downloaded into its data dir (tree root).
    Managed(PathBuf),
    /// `mcpelauncher-client` on PATH (distro package or manual install).
    Native(PathBuf),
}

impl Backend {
    /// The headless client binary.
    pub fn client(&self) -> PathBuf {
        match self {
            Backend::Bundled(root) | Backend::Managed(root) => {
                root.join("usr/bin/mcpelauncher-client")
            }
            Backend::Native(p) => p.clone(),
        }
    }

    fn extract_bin(&self) -> PathBuf {
        match self {
            Backend::Bundled(root) | Backend::Managed(root) => {
                root.join("usr/bin/mcpelauncher-extract")
            }
            Backend::Native(p) => p
                .parent()
                .map(|d| d.join("mcpelauncher-extract"))
                .filter(|p| p.is_file())
                .or_else(|| on_path("mcpelauncher-extract"))
                .unwrap_or_else(|| PathBuf::from("mcpelauncher-extract")),
        }
    }

    fn apply_env(&self, c: &mut Command) {
        if let Backend::Bundled(root) | Backend::Managed(root) = self {
            let lib = root.join("usr/lib");
            let existing = std::env::var_os("LD_LIBRARY_PATH").unwrap_or_default();
            let mut paths = vec![lib];
            paths.extend(std::env::split_paths(&existing));
            if let Ok(joined) = std::env::join_paths(paths) {
                c.env("LD_LIBRARY_PATH", joined);
            }
        }
    }

    /// The command that runs the game straight from `game_dir`, no window of
    /// mcpelauncher's own.
    pub fn command(&self, game_dir: &Path) -> Command {
        self.command_with(game_dir, None)
    }

    /// Same, with the game's own data (worlds, options) kept in `data_dir` instead of the
    /// shared mcpelauncher folder.
    pub fn command_with(&self, game_dir: &Path, data_dir: Option<&Path>) -> Command {
        let mut c = crate::platform::with_no_window(Command::new(self.client()));
        self.apply_env(&mut c);
        c.arg("-dg").arg(game_dir);
        if let Some(d) = data_dir {
            c.arg("-dd").arg(d);
        }
        c
    }

    pub fn label(&self) -> String {
        match self {
            Backend::Bundled(_) => {
                format!("mcpelauncher-client v{MCPE_VERSION} (comes with kokomc)")
            }
            Backend::Managed(root) => {
                let v = root
                    .parent()
                    .and_then(|d| std::fs::read_to_string(d.join("version.txt")).ok())
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty())
                    .unwrap_or_else(|| MCPE_VERSION.to_string());
                format!("mcpelauncher-client v{v} (downloaded by kokomc)")
            }
            Backend::Native(p) => format!("mcpelauncher-client ({})", p.display()),
        }
    }
}

/// Where the extracted game files live.
pub fn game_dir(data_dir: &Path) -> PathBuf {
    data_dir.join("bedrock").join("game")
}

/// Whether game files were imported already.
pub fn game_ready(data_dir: &Path) -> bool {
    !list_games(data_dir).is_empty()
}

/// Extract the owner's own Minecraft Bedrock APK(s) into kokomc's default game dir.
pub async fn import_apk(
    backend: &Backend,
    data_dir: &Path,
    apks: &[PathBuf],
) -> Result<(), BedrockError> {
    extract_into(backend, data_dir, apks, &game_dir(data_dir)).await
}

async fn extract_into(
    backend: &Backend,
    data_dir: &Path,
    apks: &[PathBuf],
    dest: &Path,
) -> Result<(), BedrockError> {
    if apks.is_empty() {
        return Err(BedrockError::Unpack("no APK given".into()));
    }
    for a in apks {
        let ok = a
            .extension()
            .map(|e| e.eq_ignore_ascii_case("apk"))
            .unwrap_or(false);
        if !ok || !a.is_file() {
            return Err(BedrockError::Unpack(format!(
                "{} is not an .apk file",
                a.display()
            )));
        }
    }
    let staging = data_dir.join("bedrock").join("game.new");
    let _ = tokio::fs::remove_dir_all(&staging).await;
    tokio::fs::create_dir_all(&staging).await?;
    let mut cmd =
        crate::platform::with_no_window_tokio(tokio::process::Command::new(backend.extract_bin()));
    if let Backend::Bundled(root) | Backend::Managed(root) = backend {
        cmd.env("LD_LIBRARY_PATH", root.join("usr/lib"));
    }
    cmd.args(apks).arg(&staging);
    let out = cmd.output().await?;
    if !out.status.success() {
        let _ = tokio::fs::remove_dir_all(&staging).await;
        return Err(BedrockError::Unpack(format!(
            "mcpelauncher-extract failed: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        )));
    }
    let _ = tokio::fs::remove_dir_all(dest).await;
    if let Some(parent) = dest.parent() {
        tokio::fs::create_dir_all(parent).await?;
    }
    tokio::fs::rename(&staging, dest).await?;
    Ok(())
}

/// One imported game build. The user's own APK, extracted; kokomc never downloads the game.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GameBuild {
    pub id: String,
    pub label: String,
    pub dir: PathBuf,
}

pub fn games_root(data_dir: &Path) -> PathBuf {
    data_dir.join("bedrock").join("games")
}

/// A folder-safe id from a label: lowercase letters, digits and dashes.
pub fn slug(label: &str) -> String {
    let mut s = String::new();
    for c in label.trim().to_lowercase().chars() {
        if c.is_ascii_alphanumeric() {
            s.push(c);
        } else if !s.ends_with('-') && !s.is_empty() {
            s.push('-');
        }
    }
    s.trim_matches('-').to_string()
}

fn dir_has_files(p: &Path) -> bool {
    std::fs::read_dir(p)
        .map(|mut d| d.next().is_some())
        .unwrap_or(false)
}

/// Every imported build: the one from before labels existed (id `default`), then the labelled ones.
pub fn list_games(data_dir: &Path) -> Vec<GameBuild> {
    let mut out = Vec::new();
    if dir_has_files(&game_dir(data_dir)) {
        out.push(GameBuild {
            id: "default".into(),
            label: std::fs::read_to_string(game_dir(data_dir).join("..").join("default.label"))
                .map(|s| s.trim().to_string())
                .ok()
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| "Imported game".into()),
            dir: game_dir(data_dir),
        });
    }
    let mut named: Vec<GameBuild> = std::fs::read_dir(games_root(data_dir))
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| {
            let id = e.file_name().to_string_lossy().into_owned();
            GameBuild {
                label: std::fs::read_to_string(e.path().join("label.txt"))
                    .map(|s| s.trim().to_string())
                    .ok()
                    .filter(|s| !s.is_empty())
                    .unwrap_or_else(|| id.clone()),
                dir: e.path().join("game"),
                id,
            }
        })
        .filter(|g| dir_has_files(&g.dir))
        .collect();
    named.sort_by(|a, b| a.id.cmp(&b.id));
    out.extend(named);
    out
}

/// The build for an id; an empty id means the first one.
pub fn find_game(data_dir: &Path, id: &str) -> Option<GameBuild> {
    let all = list_games(data_dir);
    if id.is_empty() {
        all.into_iter().next()
    } else {
        all.into_iter().find(|g| g.id == id)
    }
}

/// Import an APK as a new labelled build next to the others.
pub async fn import_build(
    backend: &Backend,
    data_dir: &Path,
    apks: &[PathBuf],
    label: &str,
) -> Result<GameBuild, BedrockError> {
    let id = slug(label);
    if id.is_empty() || id == "default" {
        return Err(BedrockError::Unpack(
            "give the build a label such as release-1.21.0 (not empty, not \"default\")".into(),
        ));
    }
    if games_root(data_dir).join(&id).exists() {
        return Err(BedrockError::Unpack(format!(
            "a build named {id} already exists; remove it first or pick another label"
        )));
    }
    let dir = games_root(data_dir).join(&id).join("game");
    extract_into(backend, data_dir, apks, &dir).await?;
    std::fs::write(
        games_root(data_dir).join(&id).join("label.txt"),
        label.trim(),
    )?;
    Ok(GameBuild {
        id,
        label: label.trim().to_string(),
        dir,
    })
}

/// Delete a labelled build. Instances that point at it will say so when launched.
pub fn remove_build(data_dir: &Path, id: &str) -> std::io::Result<()> {
    if id == "default" {
        return std::fs::remove_dir_all(game_dir(data_dir));
    }
    std::fs::remove_dir_all(games_root(data_dir).join(slug(id)))
}

/// The command that starts this instance, plus the build it uses. The error is plain text for the user.
pub fn launch_command(
    backend: &Backend,
    data_dir: &Path,
    inst: &crate::instance::Instance,
) -> Result<(Command, GameBuild), String> {
    let want = inst.config.bedrock_game.as_str();
    let build = find_game(data_dir, want).ok_or_else(|| {
        if want.is_empty() {
            "no Bedrock game files yet: run `kokomc bedrock import PATH.apk --label NAME` with your own Minecraft Bedrock APK (kokomc cannot sign in to Google Play)".to_string()
        } else {
            format!(
                "this instance wants the game build \"{want}\", which is not imported. See `kokomc bedrock games`, then `kokomc bedrock use <instance> <id>`"
            )
        }
    })?;
    let data = inst
        .config
        .bedrock_isolated
        .then(|| instance_data_dir(inst));
    if let Some(d) = &data {
        std::fs::create_dir_all(d).map_err(|e| e.to_string())?;
    }
    let mut cmd = backend.command_with(&build.dir, data.as_deref());
    apply_settings(&mut cmd, inst);
    let cmd = with_wrapper(cmd, &inst.config.wrapper);
    // gamemode / mangohud / prime, same helpers as Java.
    let helpers = crate::wrappers::compose(
        &inst.config.tools,
        false,
        cfg!(target_os = "linux"),
        crate::wrappers::on_path,
    );
    let cmd = if helpers.prefix.is_empty() {
        cmd
    } else {
        let mut parts = helpers.prefix.clone();
        let first = parts.remove(0);
        let mut w = crate::platform::with_no_window(Command::new(first));
        w.args(parts).arg(cmd.get_program()).args(cmd.get_args());
        for (k, v) in cmd.get_envs() {
            match v {
                Some(v) => w.env(k, v),
                None => w.env_remove(k),
            };
        }
        for (k, v) in &helpers.env {
            w.env(k, v);
        }
        if let Some(d) = cmd.get_current_dir() {
            w.current_dir(d);
        }
        w
    };
    Ok((cmd, build))
}

/// Write the chosen game options into the game's options.txt. Call right before starting the
/// client (not for a dry run). A failure is reported but should not stop the launch.
pub fn write_game_options(inst: &crate::instance::Instance) -> Result<(), crate::CoreError> {
    if inst.config.bedrock_game_options.is_empty() {
        return Ok(());
    }
    let m = crate::bedrock_worlds::mojang_for(inst)
        .ok_or_else(|| crate::CoreError::NotFound("the mcpelauncher data folder".into()))?;
    crate::bedrock_options::write_options(
        &m.join("minecraftpe/options.txt"),
        &inst.config.bedrock_game_options,
    )
}

/// Start the client with stdout and stderr going to `<game dir>/logs/latest.log`, so
/// `kokomc logs`, the log viewer and the crash analyzer work for Bedrock like they do for Java.
/// The previous latest.log is kept as `<time>.log`. The first line records the command.
pub fn spawn_logged(
    mut cmd: Command,
    inst: &crate::instance::Instance,
) -> std::io::Result<std::process::Child> {
    use std::io::Write;
    let dir = inst.game_dir().join("logs");
    std::fs::create_dir_all(&dir)?;
    let latest = dir.join("latest.log");
    if latest.is_file() {
        let _ = std::fs::rename(&latest, dir.join(format!("{}.log", crate::instance::now())));
    }
    let mut f = std::fs::File::create(&latest)?;
    writeln!(
        f,
        "[koko] {} {}",
        cmd.get_program().to_string_lossy(),
        cmd.get_args()
            .map(|a| a.to_string_lossy().into_owned())
            .collect::<Vec<_>>()
            .join(" ")
    )?;
    cmd.stdout(f.try_clone()?).stderr(f);
    cmd.spawn()
}

/// Per-instance launch settings. Only options the headless client really has: window size,
/// FMOD off, forced GLES. Fullscreen, UI scale and frame rate are in-game settings, not flags.
pub fn apply_settings(cmd: &mut Command, inst: &crate::instance::Instance) {
    let c = &inst.config;
    if let Some(w) = c.width {
        cmd.arg("-ww").arg(w.to_string());
    }
    if let Some(h) = c.height {
        cmd.arg("-wh").arg(h.to_string());
    }
    if c.bedrock_no_audio {
        cmd.arg("-df");
    }
    if c.bedrock_gles {
        cmd.arg("-fes");
    }
    if c.bedrock_texture_patch {
        cmd.arg("-tp");
    }
    if c.bedrock_free_only {
        cmd.arg("-f");
    }
    if !c.bedrock_v8_flags.trim().is_empty() {
        cmd.arg("-v8f").arg(c.bedrock_v8_flags.trim());
    }
    if !c.bedrock_mods.is_empty() {
        cmd.arg("-m").arg(c.bedrock_mods.join(","));
    }
    cmd.args(crate::launcher::split_args(&c.bedrock_extra_args));
    if c.bedrock_software_gl {
        cmd.env("LIBGL_ALWAYS_SOFTWARE", "1");
    }
    if !c.bedrock_mesa_gl.is_empty() {
        cmd.env("MESA_GL_VERSION_OVERRIDE", &c.bedrock_mesa_gl);
        if let Some(glsl) = crate::bedrock_options::mesa_glsl_version(&c.bedrock_mesa_gl) {
            cmd.env("MESA_GLSL_VERSION_OVERRIDE", glsl);
        }
    }
    match c.bedrock_driver_vsync.as_str() {
        "on" => {
            cmd.env("vblank_mode", "1").env("__GL_SYNC_TO_VBLANK", "1");
        }
        "off" => {
            cmd.env("vblank_mode", "0").env("__GL_SYNC_TO_VBLANK", "0");
        }
        _ => {}
    }
    if c.force_x11 {
        cmd.env_remove("WAYLAND_DISPLAY");
    }
    match c.bedrock_gpu.as_str() {
        "offload" => {
            cmd.env("DRI_PRIME", "1");
        }
        "nvidia" => {
            cmd.env("__NV_PRIME_RENDER_OFFLOAD", "1")
                .env("__GLX_VENDOR_LIBRARY_NAME", "nvidia")
                .env("__VK_LAYER_NV_optimus", "NVIDIA_only");
        }
        _ => {}
    }
    for (k, v) in &c.env {
        cmd.env(k, v);
    }
}

/// Put a wrapper command (for example `gamemoderun` or `mangohud --dlsym`) in front of the client.
pub fn with_wrapper(cmd: Command, wrapper: &str) -> Command {
    let mut words = wrapper.split_whitespace();
    let Some(first) = words.next() else {
        return cmd;
    };
    let mut w = crate::platform::with_no_window(Command::new(first));
    w.args(words).arg(cmd.get_program()).args(cmd.get_args());
    for (k, v) in cmd.get_envs() {
        match v {
            Some(v) => w.env(k, v),
            None => w.env_remove(k),
        };
    }
    if let Some(d) = cmd.get_current_dir() {
        w.current_dir(d);
    }
    w
}

/// Where this instance's own Bedrock data goes when it is isolated.
pub fn instance_data_dir(inst: &crate::instance::Instance) -> PathBuf {
    inst.game_dir()
}

/// The extracted official build shipped next to kokomc's binaries.
/// Packagers put it at `<prefix>/lib/kokomc/mcpelauncher/` (deb, rpm,
/// AppImage) or in a `mcpelauncher/` folder beside the binaries (tarball).
fn bundled_root() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    let dir = exe.parent()?;
    for candidate in [
        dir.join("../lib/kokomc/mcpelauncher"),
        dir.join("mcpelauncher"),
    ] {
        if candidate.join("usr/bin/mcpelauncher-client").is_file() {
            return candidate.canonicalize().ok();
        }
    }
    None
}

/// Where kokomc keeps the official build it downloaded itself.
pub fn managed_dir(data_dir: &Path) -> PathBuf {
    data_dir.join("bedrock").join("mcpelauncher")
}

fn managed_root(data_dir: &Path) -> Option<PathBuf> {
    let p = managed_dir(data_dir);
    p.join("usr/bin/mcpelauncher-client").is_file().then_some(p)
}

/// What kokomc never runs: mcpelauncher's Qt window, its web engine and the
/// AppImage plumbing. Only the headless client, 32-bit client and extractor
/// stay.
pub const DROPPED_FROM_BUILD: &[&str] = &[
    "AppRun",
    "usr/bin/mcpelauncher-ui-qt",
    "usr/bin/msa-ui-qt",
    "usr/bin/mcpelauncher-webview",
    "usr/bin/appimageupdatetool",
    "usr/bin/qt.conf",
    "usr/qml",
    "usr/plugins",
    "usr/translations",
    "usr/resources",
    "usr/libexec",
    "usr/include",
    "usr/share",
    "apprun-hooks",
    "mcpelauncher-ui-qt.desktop",
    "mcpelauncher-ui-qt.svg",
    ".DirIcon",
];

/// Strip the Qt parts from an unpacked official build, leaving the headless client.
pub fn trim_to_headless(root: &Path) -> std::io::Result<()> {
    for rel in DROPPED_FROM_BUILD {
        let p = root.join(rel);
        if p.is_dir() {
            std::fs::remove_dir_all(&p)?;
        } else if p.exists() {
            std::fs::remove_file(&p)?;
        }
    }
    for lib_dir in ["usr/lib", "usr/lib32"] {
        if let Ok(rd) = std::fs::read_dir(root.join(lib_dir)) {
            for e in rd.flatten() {
                let n = e.file_name().to_string_lossy().into_owned();
                if n.starts_with("libQt5") || n.starts_with("libappimageupdate") {
                    let _ = std::fs::remove_file(e.path());
                }
            }
        }
    }
    Ok(())
}

/// Find an executable `name` on PATH.
fn on_path(name: &str) -> Option<PathBuf> {
    let paths = std::env::var_os("PATH")?;
    for dir in std::env::split_paths(&paths) {
        let p = dir.join(name);
        if p.is_file() {
            return Some(p);
        }
    }
    None
}

/// Find a usable mcpelauncher: kokomc's own copy first, then the system's.
pub fn detect(data_dir: &Path) -> Option<Backend> {
    // A copy kokomc downloaded or updated itself wins over the shipped one:
    // it only exists because it is newer or the package had none.
    if let Some(p) = managed_root(data_dir) {
        return Some(Backend::Managed(p));
    }
    if let Some(p) = bundled_root() {
        return Some(Backend::Bundled(p));
    }
    on_path("mcpelauncher-client").map(Backend::Native)
}

/// Setting mcpelauncher up can fail.
#[derive(Debug, thiserror::Error)]
pub enum BedrockError {
    #[error("no official mcpelauncher build for this CPU ({0}); Linux x86_64 and arm64 only")]
    UnsupportedArch(&'static str),
    #[error(transparent)]
    Download(#[from] crate::download::DownloadError),
    #[error(transparent)]
    Io(#[from] std::io::Error),
    #[error("mcpelauncher unpack failed: {0}")]
    Unpack(String),
}

/// Download the official build into `data_dir/bedrock/` and unpack it, so no
/// FUSE or manual install is ever needed. Returns the ready backend.
pub async fn install(
    data_dir: &Path,
    dl: &Downloader,
    on_progress: Option<OnProgress>,
) -> Result<Backend, BedrockError> {
    let asset = asset().ok_or(BedrockError::UnsupportedArch(std::env::consts::ARCH))?;
    let bedrock_dir = data_dir.join("bedrock");
    tokio::fs::create_dir_all(&bedrock_dir).await?;
    let archive = bedrock_dir.join(asset.name);
    let job = Job::new(asset.url.clone(), &archive, NetPurpose::GameFiles)
        .sha1(asset.sha1)
        .size(asset.size);
    dl.run(vec![job], on_progress).await?;

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mut perms = std::fs::metadata(&archive)?.permissions();
        perms.set_mode(0o755);
        std::fs::set_permissions(&archive, perms)?;
    }

    // Unpack without FUSE: --appimage-extract writes squashfs-root/ in the cwd.
    let scratch = bedrock_dir.join("unpack");
    let _ = tokio::fs::remove_dir_all(&scratch).await;
    tokio::fs::create_dir_all(&scratch).await?;
    let out = crate::platform::with_no_window_tokio(tokio::process::Command::new(&archive))
        .arg("--appimage-extract")
        .current_dir(&scratch)
        .output()
        .await?;
    let unpacked = out.status.success();
    if !unpacked {
        return Err(BedrockError::Unpack(
            String::from_utf8_lossy(&out.stderr).trim().to_string(),
        ));
    }
    let target = managed_dir(data_dir);
    let _ = tokio::fs::remove_dir_all(&target).await;
    tokio::fs::rename(scratch.join("squashfs-root"), &target).await?;
    let _ = tokio::fs::remove_dir_all(&scratch).await;
    let _ = tokio::fs::remove_file(&archive).await;
    trim_to_headless(&target)?;
    if !target.join("usr/bin/mcpelauncher-client").is_file() {
        return Err(BedrockError::Unpack(
            "no mcpelauncher-client in the build".to_string(),
        ));
    }
    let _ = std::fs::write(data_dir.join("bedrock").join("version.txt"), MCPE_VERSION);
    Ok(Backend::Managed(target))
}

/// Whether a Bedrock game (mcpelauncher-client) is running right now.
/// Updates wait while it is. Linux only; elsewhere always false.
pub fn is_running() -> bool {
    std::fs::read_dir("/proc")
        .map(|rd| {
            rd.flatten().any(|e| {
                std::fs::read_to_string(e.path().join("comm"))
                    .map(|c| c.trim().starts_with("mcpelauncher-cl"))
                    .unwrap_or(false)
            })
        })
        .unwrap_or(false)
}

/// A newer official build found upstream.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UpstreamRelease {
    pub tag: String,
    /// `1.1.1.802` style.
    pub version: String,
    pub asset_name: String,
    pub url: String,
    pub size: u64,
}

const MCPE_API_LIST: &str =
    "https://api.github.com/repos/minecraft-linux/appimage-builder/releases?per_page=30";

/// Parse `1.1.1.802` or `v1.1.1-802` into comparable numbers.
pub fn mcpe_version_parts(s: &str) -> Option<Vec<u64>> {
    let s = s.trim().trim_start_matches('v').replace('-', ".");
    let parts: Option<Vec<u64>> = s.split('.').map(|p| p.parse().ok()).collect();
    parts.filter(|p| !p.is_empty())
}

/// The version of the copy kokomc would start now (managed copy, else the
/// shipped one).
pub fn installed_version(data_dir: &Path) -> String {
    std::fs::read_to_string(data_dir.join("bedrock").join("version.txt"))
        .map(|s| s.trim().to_string())
        .ok()
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| MCPE_VERSION.to_string())
}

/// Pick the release to follow from a feed. The feed is a JSON array (newest first) or one
/// release object. `pin` (a version like 1.1.1.802) wins over the channel; `beta` allows
/// pre-releases, `stable` skips them. Drafts are never used.
pub fn select_release<'a>(
    feed: &'a serde_json::Value,
    channel: &str,
    pin: &str,
) -> Option<&'a serde_json::Value> {
    let one;
    let list: &[serde_json::Value] = match feed.as_array() {
        Some(a) => a,
        None => {
            one = [feed.clone()];
            // A single object has no channel to filter on.
            return if pin.is_empty() || tag_version(&one[0]) == normalize_version(pin) {
                Some(feed)
            } else {
                None
            };
        }
    };
    let want = normalize_version(pin);
    list.iter()
        .filter(|r| r["draft"].as_bool() != Some(true))
        .find(|r| {
            if !pin.is_empty() {
                tag_version(r) == want
            } else {
                channel == "beta" || r["prerelease"].as_bool() != Some(true)
            }
        })
}

fn normalize_version(s: &str) -> String {
    s.trim().trim_start_matches('v').replace('-', ".")
}

fn tag_version(r: &serde_json::Value) -> String {
    normalize_version(r["tag_name"].as_str().unwrap_or_default())
}

/// Ask upstream whether a different official build should be installed, following the
/// channel and pin in Settings (`mcpe_channel`, `mcpe_pin`). `None` means nothing to do. With
/// a pin, any other version counts (that includes going back); without one only newer builds
/// do. `KOKO_MCPE_API` points the check at another release feed (tests).
pub async fn check_update(
    dl: &Downloader,
    data_dir: &Path,
) -> Result<Option<UpstreamRelease>, BedrockError> {
    let s = crate::settings::Settings::load(
        &crate::layout::Layout::new(data_dir.to_path_buf()).settings_file(),
    )
    .unwrap_or_default();
    check_update_with(dl, data_dir, &s.mcpe_channel, &s.mcpe_pin).await
}

pub async fn check_update_with(
    dl: &Downloader,
    data_dir: &Path,
    channel: &str,
    pin: &str,
) -> Result<Option<UpstreamRelease>, BedrockError> {
    let api = std::env::var("KOKOMC_MCPE_API").unwrap_or_else(|_| MCPE_API_LIST.to_string());
    let body = dl
        .get_text(&api, NetPurpose::GameFiles)
        .await
        .map_err(|e| BedrockError::Unpack(format!("update check failed: {e}")))?;
    let feed: serde_json::Value =
        serde_json::from_str(&body).map_err(|e| BedrockError::Unpack(e.to_string()))?;
    let Some(v) = select_release(&feed, channel, pin) else {
        return Err(BedrockError::Unpack(if pin.is_empty() {
            format!("no {channel} release found upstream")
        } else {
            format!("upstream has no release {pin}")
        }));
    };
    let tag = v["tag_name"].as_str().unwrap_or_default().to_string();
    let arch = match std::env::consts::ARCH {
        "x86_64" => "x86_64",
        "aarch64" => "arm64",
        _ => return Err(BedrockError::UnsupportedArch(std::env::consts::ARCH)),
    };
    let version = tag.trim_start_matches('v').replace('-', ".");
    let want = format!("Minecraft_Bedrock_Launcher-{arch}-v{version}.AppImage");
    let asset = v["assets"]
        .as_array()
        .and_then(|a| a.iter().find(|x| x["name"].as_str() == Some(want.as_str())))
        .ok_or_else(|| BedrockError::Unpack(format!("release {tag} has no {want}")))?;
    let url = asset["browser_download_url"]
        .as_str()
        .ok_or_else(|| BedrockError::Unpack("asset has no download url".into()))?
        .to_string();
    let size = asset["size"].as_u64().unwrap_or(0);
    let installed = installed_version(data_dir);
    let change = match (mcpe_version_parts(&version), mcpe_version_parts(&installed)) {
        (Some(n), Some(c)) if pin.is_empty() => n > c,
        (Some(n), Some(c)) => n != c,
        _ => false,
    };
    Ok(change.then_some(UpstreamRelease {
        tag,
        version,
        asset_name: want,
        url,
        size,
    }))
}

/// Download, unpack and test a newer official build next to the current
/// one, then swap it in. Any failure before the swap leaves the working
/// copy untouched; a failed swap is rolled back. Upstream publishes no
/// checksums, so the checks are the exact size from the release feed, a
/// clean unpack and `mcpelauncher-client --version` running from the new
/// tree. Never call this while a Bedrock game is running.
pub async fn update(
    data_dir: &Path,
    dl: &Downloader,
    rel: &UpstreamRelease,
    on_progress: Option<OnProgress>,
) -> Result<Backend, BedrockError> {
    let bedrock_dir = data_dir.join("bedrock");
    tokio::fs::create_dir_all(&bedrock_dir).await?;
    let archive = bedrock_dir.join(format!("update-{}", rel.asset_name));
    let staging = bedrock_dir.join("mcpelauncher.new");
    let scratch = bedrock_dir.join("update-unpack");
    let cleanup = || async {
        let _ = tokio::fs::remove_file(&archive).await;
        let _ = tokio::fs::remove_dir_all(&staging).await;
        let _ = tokio::fs::remove_dir_all(&scratch).await;
    };
    let mut job = Job::new(rel.url.clone(), &archive, NetPurpose::GameFiles);
    if rel.size > 0 {
        job = job.size(rel.size);
    }
    if let Err(e) = dl.run(vec![job], on_progress).await {
        cleanup().await;
        return Err(e.into());
    }
    let r = stage_and_swap(data_dir, &archive, &staging, &scratch, &rel.version).await;
    cleanup().await;
    r
}

async fn stage_and_swap(
    data_dir: &Path,
    archive: &Path,
    staging: &Path,
    scratch: &Path,
    version: &str,
) -> Result<Backend, BedrockError> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mut perms = std::fs::metadata(archive)?.permissions();
        perms.set_mode(0o755);
        std::fs::set_permissions(archive, perms)?;
    }
    let _ = tokio::fs::remove_dir_all(scratch).await;
    let _ = tokio::fs::remove_dir_all(staging).await;
    tokio::fs::create_dir_all(scratch).await?;
    let out = crate::platform::with_no_window_tokio(tokio::process::Command::new(archive))
        .arg("--appimage-extract")
        .current_dir(scratch)
        .output()
        .await?;
    if !out.status.success() {
        return Err(BedrockError::Unpack(format!(
            "the new build would not unpack: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        )));
    }
    tokio::fs::rename(scratch.join("squashfs-root"), staging).await?;
    trim_to_headless(staging)?;
    let probe = Backend::Managed(staging.to_path_buf());
    // `--version` prints the build even without a display, then exits
    // non-zero while it fails to open one, so judge by what it says.
    let ok = crate::platform::with_no_window_tokio(tokio::process::Command::new(probe.client()))
        .arg("--version")
        .env("LD_LIBRARY_PATH", staging.join("usr/lib"))
        .output()
        .await
        .map(|o| {
            String::from_utf8_lossy(&o.stdout).contains("mcpelauncher-client")
                || String::from_utf8_lossy(&o.stderr).contains("mcpelauncher-client")
        })
        .unwrap_or(false);
    if !ok {
        return Err(BedrockError::Unpack(
            "the new build's mcpelauncher-client does not run here; keeping the current copy"
                .into(),
        ));
    }
    let live = managed_dir(data_dir);
    let old = data_dir.join("bedrock").join("mcpelauncher.old");
    let _ = tokio::fs::remove_dir_all(&old).await;
    let had_live = live.exists();
    if had_live {
        tokio::fs::rename(&live, &old).await?;
    }
    if let Err(e) = tokio::fs::rename(staging, &live).await {
        if had_live {
            let _ = tokio::fs::rename(&old, &live).await;
        }
        return Err(e.into());
    }
    let _ = tokio::fs::write(data_dir.join("bedrock").join("version.txt"), version).await;
    let _ = tokio::fs::remove_dir_all(&old).await;
    Ok(Backend::Managed(live))
}

/// The CPU features mcpelauncher needs on x86_64 Linux, and which are present.
/// (missing, ok); `missing` is empty when everything needed is there.
/// Always `(vec![], true)` off Linux, where the check does not apply.
pub fn cpu_features() -> (Vec<&'static str>, bool) {
    let needed = ["ssse3", "sse4_1", "sse4_2", "popcnt"];
    let Ok(info) = std::fs::read_to_string("/proc/cpuinfo") else {
        return (Vec::new(), true);
    };
    let flags = info
        .lines()
        .find(|l| l.starts_with("flags"))
        .unwrap_or_default();
    let missing: Vec<&'static str> = needed
        .into_iter()
        .filter(|f| !flags.split_whitespace().any(|w| w == *f))
        .collect();
    let ok = missing.is_empty();
    (missing, ok)
}

#[cfg(test)]
mod tests {
    #[cfg(unix)]
    #[test]
    fn client_output_is_captured_in_the_instance_log() {
        use crate::instance::{Instance, InstanceConfig, Loader};
        let t = tempfile::tempdir().unwrap();
        let d = t.path();
        let g = games_root(d).join("a").join("game");
        std::fs::create_dir_all(&g).unwrap();
        std::fs::write(g.join("libminecraftpe.so"), b"x").unwrap();
        let mut cfg = InstanceConfig::new("b", "", Loader::default());
        cfg.edition = crate::instance::Edition::Bedrock;
        cfg.bedrock_isolated = true;
        let inst = Instance::create(&d.join("inst"), cfg).unwrap();
        // the client's output lands in logs/latest.log and the old log is kept
        let be2 = Backend::Native(PathBuf::from("/bin/echo"));
        let (c, _) = launch_command(&be2, d, &inst).unwrap();
        spawn_logged(c, &inst).unwrap().wait().unwrap();
        let (c, _) = launch_command(&be2, d, &inst).unwrap();
        spawn_logged(c, &inst).unwrap().wait().unwrap();
        let text = std::fs::read_to_string(inst.game_dir().join("logs/latest.log")).unwrap();
        assert!(text.starts_with("[koko] /bin/echo -dg"));
        assert!(text.contains("-dd"), "echo printed its own arguments");
        assert!(!crate::logs::list_logs(&inst).is_empty());
    }

    /// Downloads the official client for THIS cpu and runs `--version`. Needs the network, so it
    /// is ignored by default; CI runs it on Linux x86_64 and Linux arm64 runners.
    #[cfg(target_os = "linux")]
    #[test]
    #[ignore = "downloads the official client; run with --ignored"]
    fn real_client_installs_and_runs_on_this_cpu() {
        let t = tempfile::tempdir().unwrap();
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        let dl = Downloader::new(4, "kokomc-ci", crate::settings::NetRules::all()).unwrap();
        let b = rt.block_on(install(t.path(), &dl, None)).unwrap();
        let out = crate::platform::with_no_window(std::process::Command::new(b.client()))
            .arg("--version")
            .env(
                "LD_LIBRARY_PATH",
                t.path().join("bedrock/mcpelauncher/usr/lib"),
            )
            .output()
            .unwrap();
        let text = format!(
            "{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
        assert!(
            text.contains("manifest") && !text.contains("error while loading shared libraries"),
            "the client did not print its version: {text}"
        );
        println!(
            "{} runs on {}: {}",
            b.label(),
            std::env::consts::ARCH,
            text.trim()
        );
    }

    #[test]
    fn channel_and_pin_pick_the_release() {
        let feed: serde_json::Value = serde_json::from_str(
            r#"[{"tag_name":"v1.2.0-900","prerelease":true},{"tag_name":"v1.1.1-802","prerelease":false},{"tag_name":"v1.1.0-700","prerelease":false},{"tag_name":"v9","draft":true}]"#,
        )
        .unwrap();
        let tag = |c: &str, p: &str| {
            select_release(&feed, c, p).map(|r| r["tag_name"].as_str().unwrap().to_string())
        };
        assert_eq!(tag("stable", "").as_deref(), Some("v1.1.1-802"));
        assert_eq!(tag("beta", "").as_deref(), Some("v1.2.0-900"));
        assert_eq!(
            tag("stable", "1.1.0.700").as_deref(),
            Some("v1.1.0-700"),
            "pin wins and can go back"
        );
        assert_eq!(tag("beta", "1.2.0.900").as_deref(), Some("v1.2.0-900"));
        assert_eq!(tag("stable", "7.7.7.7"), None);
        let one: serde_json::Value = serde_json::from_str(r#"{"tag_name":"v1.1.1-802"}"#).unwrap();
        assert!(select_release(&one, "stable", "").is_some());
        assert!(select_release(&one, "stable", "2.0").is_none());
    }

    #[test]
    fn builds_are_listed_found_and_launched_per_instance() {
        use crate::instance::{Instance, InstanceConfig, Loader, LoaderKind};
        let t = tempfile::tempdir().unwrap();
        let d = t.path();
        assert_eq!(slug("Release 1.21.0!"), "release-1-21-0");
        assert!(list_games(d).is_empty());
        for id in ["beta-x", "release-a"] {
            let g = games_root(d).join(id).join("game");
            std::fs::create_dir_all(&g).unwrap();
            std::fs::write(g.join("libminecraftpe.so"), b"x").unwrap();
        }
        std::fs::write(
            games_root(d).join("release-a").join("label.txt"),
            "Release A",
        )
        .unwrap();
        let l = list_games(d);
        assert_eq!(l.len(), 2);
        assert_eq!(l[1].label, "Release A");
        assert_eq!(find_game(d, "").unwrap().id, "beta-x");
        assert!(find_game(d, "nope").is_none());

        let mut cfg = InstanceConfig::new(
            "b",
            "",
            Loader {
                kind: LoaderKind::Vanilla,
                version: String::new(),
            },
        );
        cfg.edition = crate::instance::Edition::Bedrock;
        cfg.bedrock_game = "release-a".into();
        cfg.bedrock_isolated = true;
        let inst = Instance::create(&d.join("inst"), cfg).unwrap();
        let be = Backend::Native(PathBuf::from("/bin/true"));
        let (cmd, b) = launch_command(&be, d, &inst).unwrap();
        assert_eq!(b.id, "release-a");
        let args: Vec<String> = cmd
            .get_args()
            .map(|a| a.to_string_lossy().into_owned())
            .collect();
        assert_eq!(args[0], "-dg");
        assert!(Path::new(&args[1]).ends_with("release-a/game"));
        assert_eq!(args[2], "-dd");
        assert!(Path::new(&args[3]).ends_with("minecraft"));

        let mut inst2 = inst.clone();
        inst2.config.bedrock_isolated = false;
        let (cmd, _) = launch_command(&be, d, &inst2).unwrap();
        assert_eq!(cmd.get_args().count(), 2, "shared data adds no -dd");
        inst2.config.bedrock_game = "gone".into();
        assert!(launch_command(&be, d, &inst2).unwrap_err().contains("gone"));
        let mut inst3 = inst.clone();
        inst3.config.width = Some(1280);
        inst3.config.height = Some(720);
        inst3.config.bedrock_no_audio = true;
        inst3.config.bedrock_gles = true;
        inst3.config.bedrock_gpu = "nvidia".into();
        inst3.config.wrapper = "gamemoderun --x".into();
        inst3.config.env.insert("FOO".into(), "bar".into());
        let (cmd, _) = launch_command(&be, d, &inst3).unwrap();
        assert_eq!(cmd.get_program(), "gamemoderun");
        let a: Vec<String> = cmd
            .get_args()
            .map(|a| a.to_string_lossy().into_owned())
            .collect();
        assert_eq!(&a[..2], ["--x", "/bin/true"]);
        for want in ["-ww", "1280", "-wh", "720", "-df", "-fes"] {
            assert!(a.iter().any(|x| x == want), "missing {want}");
        }
        let envs: Vec<_> = cmd
            .get_envs()
            .filter_map(|(k, v)| Some((k.to_str()?, v?.to_str()?)))
            .collect();
        assert!(envs.contains(&("FOO", "bar")));
        assert!(envs.contains(&("__NV_PRIME_RENDER_OFFLOAD", "1")));
        let mut inst4 = inst.clone();
        let c4 = &mut inst4.config;
        c4.bedrock_texture_patch = true;
        c4.bedrock_free_only = true;
        c4.bedrock_v8_flags = "--max-old-space-size=512".into();
        c4.bedrock_mods = vec!["/m1".into(), "/m2".into()];
        c4.bedrock_extra_args = "-gs".into();
        c4.bedrock_software_gl = true;
        c4.bedrock_mesa_gl = "4.6".into();
        c4.bedrock_driver_vsync = "off".into();
        c4.force_x11 = true;
        let (cmd, _) = launch_command(&be, d, &inst4).unwrap();
        let a: Vec<String> = cmd
            .get_args()
            .map(|a| a.to_string_lossy().into_owned())
            .collect();
        for want in [
            "-tp",
            "-f",
            "-v8f",
            "--max-old-space-size=512",
            "-m",
            "/m1,/m2",
            "-gs",
        ] {
            assert!(a.iter().any(|x| x == want), "missing {want}");
        }
        let envs: Vec<_> = cmd
            .get_envs()
            .filter_map(|(k, v)| Some((k.to_str()?, v?.to_str()?)))
            .collect();
        assert!(envs.contains(&("LIBGL_ALWAYS_SOFTWARE", "1")));
        assert!(envs.contains(&("MESA_GL_VERSION_OVERRIDE", "4.6")));
        assert!(envs.contains(&("vblank_mode", "0")));
        assert!(cmd
            .get_envs()
            .any(|(k, v)| k == "WAYLAND_DISPLAY" && v.is_none()));
        remove_build(d, "release-a").unwrap();
        assert_eq!(list_games(d).len(), 1);
    }
    use super::*;

    #[test]
    fn bundled_command_runs_the_headless_client() {
        let b = Backend::Bundled(PathBuf::from("/x/mcpelauncher"));
        let c = b.command(Path::new("/g"));
        assert_eq!(
            Path::new(c.get_program()),
            Path::new("/x/mcpelauncher")
                .join("usr/bin")
                .join("mcpelauncher-client")
        );
        let args: Vec<_> = c.get_args().collect();
        assert_eq!(args, ["-dg", "/g"]);
        let env: Vec<_> = c.get_envs().collect();
        assert!(env.iter().any(|(k, _)| *k == "LD_LIBRARY_PATH"));
    }

    #[test]
    fn trim_removes_qt_and_keeps_the_client() {
        let tmp = tempfile::tempdir().unwrap();
        let r = tmp.path();
        std::fs::create_dir_all(r.join("usr/bin")).unwrap();
        std::fs::create_dir_all(r.join("usr/lib")).unwrap();
        std::fs::create_dir_all(r.join("usr/qml")).unwrap();
        for f in [
            "usr/bin/mcpelauncher-client",
            "usr/bin/mcpelauncher-ui-qt",
            "usr/lib/libQt5Core.so.5",
            "usr/lib/libcurl.so.4",
            "AppRun",
        ] {
            std::fs::write(r.join(f), b"x").unwrap();
        }
        trim_to_headless(r).unwrap();
        assert!(r.join("usr/bin/mcpelauncher-client").is_file());
        assert!(r.join("usr/lib/libcurl.so.4").is_file());
        assert!(!r.join("usr/bin/mcpelauncher-ui-qt").exists());
        assert!(!r.join("usr/lib/libQt5Core.so.5").exists());
        assert!(!r.join("usr/qml").exists());
        assert!(!r.join("AppRun").exists());
    }

    #[test]
    fn mcpe_versions_compare() {
        assert_eq!(mcpe_version_parts("v1.1.1-802"), Some(vec![1, 1, 1, 802]));
        assert!(mcpe_version_parts("1.1.2.803") > mcpe_version_parts("1.1.1.802"));
        assert!(mcpe_version_parts("1.1.1.9") < mcpe_version_parts("1.1.1.802"));
        assert_eq!(mcpe_version_parts("junk"), None);
    }

    #[test]
    fn installed_version_defaults_to_the_shipped_build() {
        let tmp = tempfile::tempdir().unwrap();
        assert_eq!(installed_version(tmp.path()), MCPE_VERSION);
        std::fs::create_dir_all(tmp.path().join("bedrock")).unwrap();
        std::fs::write(tmp.path().join("bedrock/version.txt"), "1.2.0.1\n").unwrap();
        assert_eq!(installed_version(tmp.path()), "1.2.0.1");
    }

    #[test]
    fn game_ready_only_after_import() {
        let tmp = tempfile::tempdir().unwrap();
        assert!(!game_ready(tmp.path()));
        std::fs::create_dir_all(game_dir(tmp.path())).unwrap();
        assert!(!game_ready(tmp.path()));
        std::fs::write(game_dir(tmp.path()).join("x"), b"1").unwrap();
        assert!(game_ready(tmp.path()));
    }

    #[test]
    fn official_build_is_pinned() {
        let a = asset().expect("this CI machine is x86_64 or arm64");
        assert!(a.url.starts_with(MCPE_BASE));
        assert!(a.url.ends_with(a.name));
        assert_eq!(a.sha1.len(), 40);
        assert!(a.size > 100_000_000, "the official build is ~110 MB");
    }

    #[test]
    fn detect_finds_kokos_own_download() {
        let tmp = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(managed_dir(tmp.path())).unwrap();
        std::fs::create_dir_all(managed_dir(tmp.path()).join("usr/bin")).unwrap();
        std::fs::write(
            managed_dir(tmp.path()).join("usr/bin/mcpelauncher-client"),
            b"#!/bin/sh\n",
        )
        .unwrap();
        match detect(tmp.path()) {
            // The dev binary has no bundled copy, so the managed one wins.
            Some(Backend::Managed(_)) | Some(Backend::Bundled(_)) => {}
            other => panic!("expected kokomc's own copy, got {other:?}"),
        }
    }

    #[test]
    fn detect_empty_without_any_backend() {
        let tmp = tempfile::tempdir().unwrap();
        // May still find a bundled copy in a packaged tree; in dev it is None.
        if let Some(b) = detect(tmp.path()) {
            assert!(matches!(b, Backend::Bundled(_) | Backend::Native(_)));
        }
    }

    #[test]
    fn cpu_check_runs_on_this_machine() {
        let (missing, ok) = cpu_features();
        assert_eq!(missing.is_empty(), ok);
    }

    #[test]
    fn notice_names_license_and_source() {
        assert!(BUNDLE_NOTICE.contains("GPLv3"));
        assert!(BUNDLE_NOTICE.contains("minecraft-linux"));
    }

    #[test]
    fn removing_a_labelled_build_leaves_the_others() {
        let d = tempfile::tempdir().unwrap();
        for id in ["one", "two"] {
            let g = games_root(d.path()).join(id).join("game");
            std::fs::create_dir_all(&g).unwrap();
            std::fs::write(g.join("libminecraftpe.so"), b"x").unwrap();
        }
        assert_eq!(list_games(d.path()).len(), 2);
        remove_build(d.path(), "one").unwrap();
        let left: Vec<_> = list_games(d.path()).into_iter().map(|b| b.id).collect();
        assert_eq!(left, ["two"]);
        assert!(remove_build(d.path(), "one").is_err());
    }
}
