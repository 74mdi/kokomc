//! The command line: every subcommand, the helpers they share, and the dispatch that runs them.
//! Kept out of `main.rs` so the binary entry point stays readable.

use crate::cmds::*;
use crate::gui;
use crate::launchcmd::*;
use crate::modscmd::*;

pub(crate) use clap::{CommandFactory, Parser, Subcommand};
pub(crate) use kokomc_core::accounts::{AccountRecord, Accounts, SecretStore};
pub(crate) use kokomc_core::auth::Auth;
pub(crate) use kokomc_core::download::Downloader;
pub(crate) use kokomc_core::install::Installer;
pub(crate) use kokomc_core::instance::{Instance, InstanceConfig, Loader, LoaderKind};
pub(crate) use kokomc_core::launch::{Account, Event};
pub(crate) use kokomc_core::platform::Keychain;
pub(crate) use kokomc_core::settings::NetPurpose;
pub(crate) use kokomc_core::settings::Settings;
pub(crate) use kokomc_core::{launcher, Layout};
pub(crate) use std::path::PathBuf;
pub(crate) use std::sync::Arc;
pub(crate) use tokio::sync::mpsc;

pub(crate) const CREDITS: &str = "Inspired by Prism Launcher.\nPrism Launcher is a project of the Prism Launcher Contributors (https://prismlauncher.org). Koko Launcher is not affiliated with it.\nMIT licensed.";

/// The command tree with the name the program carries, not the name of the file it was run from.
/// clap takes the program name from argv[0] unless it is told otherwise, so a released asset called
/// kokomc-linux-x86_64 printed "Usage: kokomc-linux-x86_64 lock ..." - the first thing a person sees
/// under --help was the file name, which reads as a build artifact that leaked. Set here, once, so
/// every usage line, the man page and the completions say kokomc.
pub(crate) fn command() -> clap::Command {
    Cli::command().bin_name("kokomc")
}

#[derive(Parser)]
#[command(name = "kokomc", version, about = "kokomc, a small and fast Minecraft launcher", long_version = env!("KOKOMC_VERSION"))]
pub(crate) struct Cli {
    /// Use this data directory instead of the default.
    #[arg(long, global = true)]
    data_dir: Option<PathBuf>,
    #[command(subcommand)]
    cmd: Option<Cmd>,
}

#[derive(Subcommand)]
pub(crate) enum ServerListCmd {
    /// Add a server.
    Add {
        /// A name for the entry, as you will type it in `--server`.
        name: String,
        /// The server address, host:port.
        address: String,
    },
    /// Remove a server by position (from 1) or exact name.
    Remove {
        /// The entry to remove, by name or by the number `kokomc server-list` prints.
        which: String,
    },
    /// Move a server to another position.
    Move {
        /// The entry's number now, as `kokomc server-list` prints it.
        from: usize,
        /// The number to move it to.
        to: usize,
    },
}

#[derive(Subcommand)]
pub(crate) enum SkinCmd {
    /// Show the active Microsoft account's skin and capes.
    Show {
        #[arg(long)]
        /// Print the result as JSON instead of text.
        json: bool,
    },
    /// Upload a PNG skin (64x64 or 64x32). Variant is classic or slim.
    Set {
        /// The PNG to upload: 64x64, or 64x32 for the classic layout.
        png: PathBuf,
        #[arg(long, default_value = "classic")]
        /// classic or slim.
        variant: String,
    },
    /// Wear one of your capes by its id (see `kokomc skin show`), or take it off with --none.
    Cape {
        /// The cape id, as `kokomc skin show` prints it. Leave it out with --none.
        id: Option<String>,
        /// Take the cape off instead of putting one on.
        #[arg(long)]
        none: bool,
    },
}

#[derive(Subcommand)]
pub(crate) enum JvmPresetCmd {
    /// List the presets and their flags.
    List {
        #[arg(long)]
        /// Print the result as JSON instead of text.
        json: bool,
    },
    /// Replace an instance's JVM arguments with a preset (`vanilla` clears them).
    Apply {
        /// The instance name, as `kokomc instance list` prints it.
        instance: String,
        /// The preset name, as `kokomc jvm-preset list` prints it.
        preset: String,
    },
}

#[derive(Subcommand)]
pub(crate) enum JavaRuntimeCmd {
    /// Managed runtimes with size and which instances use them.
    List {
        #[arg(long)]
        /// Print the result as JSON instead of text.
        json: bool,
    },
    /// Download a runtime: vendor is temurin, zulu or graalvm; the archive is checked against the vendor's SHA-256.
    Install {
        /// temurin, zulu or graalvm.
        vendor: String,
        /// The Java major version to install, for example 21.
        major: u32,
    },
    /// Delete a managed runtime by id (for example zulu-21).
    Remove {
        /// The runtime id, as `kokomc java-runtime list` prints it, for example zulu-21.
        id: String,
        /// Delete it even though instances point at it.
        #[arg(long)]
        force: bool,
    },
    /// Make an instance use a managed runtime (or `auto`).
    Use {
        /// The instance name, as `kokomc instance list` prints it.
        instance: String,
        /// The runtime id, as `kokomc java-runtime list` prints it, or `auto`.
        id: String,
    },
}

#[derive(Subcommand)]
pub(crate) enum BedrockPackCmd {
    /// List installed packs.
    List {
        /// The instance name, as `kokomc instance list` prints it.
        instance: String,
        #[arg(long)]
        /// Print the result as JSON instead of text.
        json: bool,
    },
    /// Install a .mcpack, .mcaddon or .zip.
    Install {
        /// The instance name, as `kokomc instance list` prints it.
        instance: String,
        /// The pack file to install.
        file: std::path::PathBuf,
    },
    /// Turn a pack on for a world (pack id or name).
    Enable {
        /// The instance name, as `kokomc instance list` prints it.
        instance: String,
        /// The world folder name, as `kokomc bedrock-world list` prints it.
        world: String,
        /// The pack id or name, as `kokomc bedrock-pack list` prints it.
        pack: String,
    },
    /// Turn a pack off for a world.
    Disable {
        /// The instance name, as `kokomc instance list` prints it.
        instance: String,
        /// The world folder name, as `kokomc bedrock-world list` prints it.
        world: String,
        /// The pack id or name, as `kokomc bedrock-pack list` prints it.
        pack: String,
    },
    /// Report duplicate packs, missing dependencies and worlds that use packs that are not installed.
    Check {
        /// The instance name, as `kokomc instance list` prints it.
        instance: String,
        #[arg(long)]
        /// Print the result as JSON instead of text.
        json: bool,
    },
}

#[derive(Subcommand)]
pub(crate) enum BedrockWorldCmd {
    /// List worlds with size and last played.
    List {
        /// The instance name, as `kokomc instance list` prints it.
        instance: String,
        #[arg(long)]
        /// Print the result as JSON instead of text.
        json: bool,
    },
    /// Back a world up into the instance's backups/bedrock folder.
    Backup {
        /// The instance name, as `kokomc instance list` prints it.
        instance: String,
        /// The world folder name, as `kokomc bedrock-world list` prints it.
        world: String,
    },
    /// Write a world as a .mcworld file.
    Export {
        /// The instance name, as `kokomc instance list` prints it.
        instance: String,
        /// The world folder name, as `kokomc bedrock-world list` prints it.
        world: String,
        /// Where to write the .mcworld file.
        out: std::path::PathBuf,
    },
    /// Add a .mcworld file as a new world.
    Import {
        /// The instance name, as `kokomc instance list` prints it.
        instance: String,
        /// The .mcworld file to add.
        file: std::path::PathBuf,
    },
    /// Copy a world.
    Duplicate {
        /// The instance name, as `kokomc instance list` prints it.
        instance: String,
        /// The world folder name, as `kokomc bedrock-world list` prints it.
        world: String,
    },
    /// Change the name the game shows.
    Rename {
        /// The instance name, as `kokomc instance list` prints it.
        instance: String,
        /// The world folder name, as `kokomc bedrock-world list` prints it.
        world: String,
        /// The name the game shows in the world list.
        name: String,
    },
    /// Delete a world. Needs --yes.
    Delete {
        /// The instance name, as `kokomc instance list` prints it.
        instance: String,
        /// The world folder name, as `kokomc bedrock-world list` prints it.
        world: String,
        /// Delete without asking.
        #[arg(long)]
        yes: bool,
    },
}

#[derive(Subcommand)]
#[allow(clippy::large_enum_variant)]
pub(crate) enum InstanceCmd {
    /// List instances. Filter by group or by text in the name, notes or group.
    List {
        /// Only instances in this group.
        #[arg(long)]
        group: Option<String>,
        /// Only instances whose name, notes or group contains this text.
        #[arg(long)]
        search: Option<String>,
        #[arg(long)]
        /// Print the result as JSON instead of text.
        json: bool,
    },
    /// Show one instance's settings.
    Show {
        /// The instance name, as `kokomc instance list` prints it.
        instance: String,
        #[arg(long)]
        /// Print the result as JSON instead of text.
        json: bool,
        /// Print every key in the record instead of the summary.
        #[arg(long)]
        raw: bool,
    },
    /// Copy an instance with its game folder. Playtime starts again at zero.
    Duplicate {
        /// The instance name, as `kokomc instance list` prints it.
        instance: String,
        /// The name for the copy.
        new_name: String,
    },
    /// Change an instance's name. Its folder id stays the same.
    Rename {
        /// The instance name, as `kokomc instance list` prints it.
        instance: String,
        /// The new instance name. Its folder id stays the same.
        new_name: String,
    },
    /// Delete an instance and everything in it. Needs --yes.
    Delete {
        /// The instance name, as `kokomc instance list` prints it.
        instance: String,
        /// Delete without asking.
        #[arg(long)]
        yes: bool,
    },
    /// Change settings. Only the options you pass are changed. An empty value clears a text setting.
    Set {
        /// The instance name, as `kokomc instance list` prints it.
        instance: String,
        /// Group name. An empty value clears it.
        #[arg(long)]
        group: Option<String>,
        #[arg(long)]
        /// Notes. An empty value clears them.
        notes: Option<String>,
        /// Path to a PNG or an icon name.
        #[arg(long)]
        icon: Option<String>,
        #[arg(long)]
        /// Path to a Java executable. An empty value picks one automatically.
        java: Option<String>,
        #[arg(long)]
        /// Minimum heap in MB.
        min_mem: Option<u32>,
        #[arg(long)]
        /// Maximum heap in MB.
        max_mem: Option<u32>,
        #[arg(long)]
        /// Window width in pixels.
        width: Option<u32>,
        #[arg(long)]
        /// Window height in pixels.
        height: Option<u32>,
        /// Extra JVM arguments as one string.
        #[arg(long, allow_hyphen_values = true)]
        jvm_args: Option<String>,
        #[arg(long)]
        /// Command that wraps the Java command, e.g. gamemoderun.
        wrapper: Option<String>,
        #[arg(long)]
        /// Command to run before the game starts.
        pre_launch: Option<String>,
        #[arg(long)]
        /// Command to run after the game exits.
        post_exit: Option<String>,
        /// KEY=VALUE, repeatable. KEY= removes the variable.
        #[arg(long = "env")]
        env: Vec<String>,
        /// Bedrock: "", offload (Mesa/PRIME) or nvidia.
        #[arg(long)]
        bedrock_gpu: Option<String>,
        /// Bedrock: on turns FMOD off (no sound).
        #[arg(long)]
        bedrock_no_audio: Option<String>,
        /// Bedrock: on forces an OpenGL ES surface.
        #[arg(long)]
        bedrock_gles: Option<String>,
        /// Bedrock: on rewrites textures for 1.16.210 to 1.17.4x (-tp).
        #[arg(long)]
        bedrock_texture_patch: Option<String>,
        /// Bedrock: on only allows free versions (-f).
        #[arg(long)]
        bedrock_free_only: Option<String>,
        /// Bedrock: flags for the game's V8 engine (-v8f). Empty clears.
        #[arg(long)]
        bedrock_v8_flags: Option<String>,
        /// Bedrock: extra mod folders, comma separated (-m). Empty clears.
        #[arg(long)]
        bedrock_mods: Option<String>,
        /// Bedrock: extra client arguments, split like a shell would. Empty clears.
        #[arg(long)]
        bedrock_extra_args: Option<String>,
        /// Bedrock: on uses Mesa software rendering (LIBGL_ALWAYS_SOFTWARE).
        #[arg(long)]
        bedrock_software_gl: Option<String>,
        /// Bedrock: Mesa GL version override such as 4.6. Empty clears.
        #[arg(long)]
        bedrock_mesa_gl: Option<String>,
        /// Bedrock: driver v-sync override: on, off or empty to leave it.
        #[arg(long)]
        bedrock_driver_vsync: Option<String>,
        #[arg(long)]
        /// Print the result as JSON instead of text.
        json: bool,
    },
    /// Write a desktop shortcut that starts the instance (Linux). Prints the path.
    Shortcut {
        /// The instance name, as `kokomc instance list` prints it.
        instance: String,
        /// Write here instead of the applications folder.
        #[arg(long)]
        /// Where to write the file.
        out: Option<PathBuf>,
    },
}

#[derive(Subcommand)]
pub(crate) enum AccountCmd {
    /// List accounts, local and Microsoft side by side.
    List {
        #[arg(long)]
        /// Print the result as JSON instead of text.
        json: bool,
    },
    /// Add a local profile. No Microsoft account or network needed.
    /// Online-mode servers and Realms need a Microsoft account.
    AddOffline {
        /// Player name (3-16 letters, digits or _).
        name: String,
        #[arg(long)]
        /// Print the result as JSON instead of text.
        json: bool,
    },
    /// Make an account the one that launches. Takes a name or uuid.
    Use {
        /// The account name or uuid, as `kokomc account list` prints it.
        who: String,
        #[arg(long)]
        /// Print the result as JSON instead of text.
        json: bool,
    },
    /// Rename a local profile (its uuid follows the name).
    Rename {
        /// The account name or uuid, as `kokomc account list` prints it.
        who: String,
        /// The new player name (3-16 letters, digits or _).
        new_name: String,
        #[arg(long)]
        /// Print the result as JSON instead of text.
        json: bool,
    },
    /// Remove an account (a Microsoft one also loses its saved sign-in).
    Remove {
        /// The account name or uuid, as `kokomc account list` prints it.
        who: String,
        #[arg(long)]
        /// Print the result as JSON instead of text.
        json: bool,
    },
}

#[derive(Subcommand)]
#[allow(clippy::large_enum_variant)]
pub(crate) enum Cmd {
    /// Show who made this and what it is based on.
    Credits,
    /// Check the data folder, instances, Java and network, and say how to fix what is wrong.
    Doctor {
        /// Also write a local diagnostics bundle (zip in <data>/doctor) with secrets removed. Nothing is sent anywhere.
        #[arg(long)]
        bundle: bool,
    },
    /// List instances.
    List,
    /// List Minecraft versions.
    Versions {
        /// Include snapshots as well as releases.
        #[arg(long)]
        snapshots: bool,
    },
    /// Create an instance.
    Create {
        /// A name for the new instance.
        name: String,
        /// Minecraft version. Required unless --from is given.
        #[arg(long)]
        mc: Option<String>,
        #[arg(long)]
        /// Which loader: fabric, quilt, forge or neoforge.
        loader: Option<String>,
        /// Loader version. Without it, the newest for that loader.
        #[arg(long)]
        loader_version: Option<String>,
        /// Template: copy the setup of this instance (no worlds or mods).
        #[arg(long)]
        from: Option<String>,
        /// Bedrock Edition via the external mcpelauncher project.
        #[arg(long)]
        bedrock: bool,
    },
    /// Sign in with a Microsoft account.
    Login,
    /// Import your own Minecraft Bedrock APK once (Bedrock instances need it).
    BedrockImport {
        /// One or more .apk files from your own Google Play purchase.
        apks: Vec<std::path::PathBuf>,
        /// Keep it as its own labelled build (for example release-1.21.0) next to others.
        #[arg(long)]
        label: Option<String>,
    },
    /// List the imported Bedrock game builds.
    BedrockGames {
        #[arg(long)]
        /// Print the result as JSON instead of text.
        json: bool,
    },
    /// Choose which imported build a Bedrock instance runs, and where it keeps its data.
    BedrockUse {
        /// The instance name, as `kokomc instance list` prints it.
        instance: String,
        /// Build id from `kokomc bedrock-games`.
        build: String,
        /// Keep worlds and settings in the instance (on) or in the shared mcpelauncher folder (off).
        #[arg(long)]
        isolated: Option<String>,
    },
    /// Delete an imported build (not the instances that used it).
    BedrockRemove {
        /// The build id, as `kokomc bedrock-games` prints it.
        build: String,
    },
    /// Check for a newer official mcpelauncher build and install it (keeps the old copy on failure).
    BedrockUpdate {
        /// Only look, do not install.
        #[arg(long)]
        check: bool,
        /// Follow stable (full releases) or beta (pre-releases too). Saved in settings.
        #[arg(long)]
        channel: Option<String>,
        /// Stay on this exact version (for example 1.1.1.802), or `none` to follow the channel. Saved in settings.
        #[arg(long)]
        pin: Option<String>,
    },
    /// Add a local profile (same as `account add-offline`).
    #[command(hide = true)]
    Offline {
        /// Player name (3-16 letters, digits or _).
        name: String,
    },
    /// List accounts (same as `account list`).
    #[command(hide = true)]
    Accounts,
    /// Skin and cape for the active Microsoft account. Local profiles have none.
    Skin {
        #[command(subcommand)]
        cmd: SkinCmd,
    },
    /// One-click optimized profile: install the performance mods (Sodium, Lithium, ...) for an instance.
    Optimize {
        /// The instance name, as `kokomc instance list` prints it.
        instance: String,
        /// Show what would be installed, change nothing.
        #[arg(long)]
        dry_run: bool,
        /// Also set a JVM preset (for example balanced).
        #[arg(long)]
        jvm_preset: Option<String>,
        #[arg(long)]
        /// Print the result as JSON instead of text.
        json: bool,
    },
    /// Show or edit the list the optimized profile installs for a loader.
    OptimizeList {
        /// fabric, quilt, forge or neoforge
        loader: String,
        /// Add these mod ids to the list.
        #[arg(long)]
        add: Vec<String>,
        /// Remove these mod ids from the list.
        #[arg(long)]
        remove: Vec<String>,
        /// Put the list back to the default for this loader.
        #[arg(long)]
        reset: bool,
        #[arg(long)]
        /// Print the result as JSON instead of text.
        json: bool,
    },
    /// Bedrock game options (options.txt keys written before each start). Passing no flag prints them; --set writes one and --unset stops writing it.
    BedrockOptions {
        /// The instance name, as `kokomc instance list` prints it.
        instance: Option<String>,
        /// KEY=VALUE, repeatable. on/off work for yes/no options.
        #[arg(long = "set")]
        set: Vec<String>,
        /// Remove a key so the game's own value is left alone. Repeatable.
        #[arg(long)]
        unset: Vec<String>,
        /// List every option kokomc knows, with its range.
        #[arg(long)]
        known: bool,
        #[arg(long)]
        /// Print the result as JSON instead of text.
        json: bool,
    },
    /// JVM flag presets: list them, or apply one to an instance (with warnings).
    JvmPreset {
        #[command(subcommand)]
        cmd: JvmPresetCmd,
    },
    /// Managed Java runtimes: list (with disk use), install, remove, use.
    JavaRuntime {
        #[command(subcommand)]
        cmd: JavaRuntimeCmd,
    },
    /// Bedrock worlds of one instance: list, backup, export, import, duplicate, rename, delete.
    BedrockWorld {
        #[command(subcommand)]
        cmd: BedrockWorldCmd,
    },
    /// Detect game controllers and check the game can read them (Linux).
    BedrockControllers {
        #[arg(long)]
        /// Print the result as JSON instead of text.
        json: bool,
    },
    /// Bedrock packs of one instance: list, install, enable, disable, check.
    BedrockPack {
        #[command(subcommand)]
        cmd: BedrockPackCmd,
    },
    /// Manage instances: list, show, duplicate, rename, delete, set, shortcut.
    Instance {
        #[command(subcommand)]
        cmd: InstanceCmd,
    },
    /// Local profiles and Microsoft accounts: list them, add-offline, switch, rename, remove.
    Account {
        #[command(subcommand)]
        cmd: AccountCmd,
    },
    /// Install what is missing and start an instance.
    Launch {
        /// The instance to launch, as `kokomc instance list` prints it.
        name: String,
        /// Join this server on start: an address, or a name or position from `kokomc server-list`.
        #[arg(long)]
        server: Option<String>,
        /// Open this world on start (the saves folder name, Minecraft 1.20 and later).
        #[arg(long)]
        /// The world folder name, as `kokomc worlds` prints it.
        world: Option<String>,
        /// Do everything except start the game, and print the final command line (token hidden), the
        /// environment and any warnings. Downloads what is missing, like a real launch.
        #[arg(long)]
        print_command: bool,
        #[arg(long)]
        /// Print the result as JSON instead of text.
        json: bool,
    },
    /// List the Java installs found on this machine.
    Java,
    /// Show or set launch helpers for an instance: gamemode, mangohud, prime, X11 fallback.
    LaunchOptions {
        /// Instance name. Leave out with --available to list the helpers.
        instance: Option<String>,
        /// Helpers to run under, comma separated (gamemode,mangohud,prime). Empty string clears them.
        #[arg(long)]
        tools: Option<String>,
        /// Hide the Wayland display from the game (on or off).
        #[arg(long)]
        force_x11: Option<String>,
        /// Use the system GLFW (on or off). Helps on Wayland and arm64 with old versions.
        #[arg(long)]
        system_glfw: Option<String>,
        /// Use the system OpenAL (on or off).
        #[arg(long)]
        system_openal: Option<String>,
        /// List the known helpers and whether each is installed.
        #[arg(long)]
        available: bool,
        #[arg(long)]
        /// Print the result as JSON instead of text.
        json: bool,
    },
    /// Check GitHub for a newer release of kokomc Launcher itself. Add --apply to install it (Linux only).
    Update {
        #[arg(long)]
        /// Do it. Without this, nothing is changed.
        apply: bool,
        /// Put back the version the last update replaced (Linux only).
        #[arg(long)]
        rollback: bool,
        /// Follow stable (full releases) or beta (pre-releases too). Saved in settings.
        #[arg(long)]
        channel: Option<String>,
    },
    /// Print a shell completion script: bash, zsh, fish, elvish or powershell.
    Completions {
        /// bash, zsh, fish, powershell or elvish.
        shell: clap_complete::Shell,
    },
    /// Print the manual page (roff). Save it as kokomc.1 in a man directory, or pipe it to `man -l -`.
    Man,
    /// Run a local game server (vanilla, Paper or Fabric) in <data>/servers, with optional Geyser for Bedrock players.
    LocalServer {
        #[command(subcommand)]
        cmd: LocalServerCmd,
    },
    /// Share a log on mclo.gs, only when you say so. Shows the redacted text first; --yes uploads it.
    LogsShare {
        /// The instance name, as `kokomc instance list` prints it.
        instance: String,
        /// Which file, as numbered by `kokomc logs <instance> --list` (0 is the newest).
        #[arg(long, default_value_t = 0)]
        file: usize,
        /// Last N lines to share.
        #[arg(long, default_value_t = 2000)]
        tail: usize,
        /// Upload now. Without this, nothing leaves the machine.
        #[arg(long)]
        yes: bool,
    },
    /// Show a test desktop notification, to see whether this machine can display them.
    NotifyTest,
    /// Find the official Windows Bedrock install (worlds and packs folders). Windows only; kokomc does not run the game there, it only links to it. Not testable on this Linux machine.
    BedrockOfficial {
        /// Start the official game.
        #[arg(long)]
        launch: bool,
        #[arg(long)]
        /// Print the result as JSON instead of text.
        json: bool,
    },
    /// Pin the exact mod files of an instance to kokomc.lock.json, or check the folder against it. Pinning writes the file; --verify only reads.
    Lock {
        /// The instance name, as `kokomc instance list` prints it.
        instance: String,
        /// Check the folder against the lock file instead of writing it.
        #[arg(long)]
        verify: bool,
    },
    /// Copy selected options.txt keys (default: keybinds, resource packs, video basics) between instances. Backs up the target.
    SyncOptions {
        /// The instance to copy from, as `kokomc instance list` prints it.
        from: String,
        /// The instance to copy to.
        to: String,
        /// The option keys to copy, comma separated.
        keys: Vec<String>,
    },
    /// Check a server.
    Ping {
        /// The server address, host:port.
        address: String,
    },
    /// List the worlds in an instance.
    Worlds {
        /// The instance name, as `kokomc instance list` prints it.
        instance: String,
        #[arg(long)]
        /// Print the result as JSON instead of text.
        json: bool,
    },
    /// Edit the multiplayer list (servers.dat). With no subcommand it prints the list; add, remove and move change it.
    ServerList {
        /// The instance name, as `kokomc instance list` prints it.
        instance: String,
        #[command(subcommand)]
        cmd: Option<ServerListCmd>,
        #[arg(long)]
        /// Print the result as JSON instead of text.
        json: bool,
    },
    /// List world backups, newest first.
    BackupList {
        /// The instance name, as `kokomc instance list` prints it.
        instance: String,
        /// The world folder name, as `kokomc worlds` prints it.
        world: Option<String>,
        #[arg(long)]
        /// Print the result as JSON instead of text.
        json: bool,
    },
    /// Zip a whole instance (mods, configs, saves) into <root>/backups.
    BackupInstance {
        /// The instance name, as `kokomc instance list` prints it.
        instance: String,
    },
    /// Zip the launcher settings into <root>/backups (accounts are not included).
    BackupSettings,
    /// Unpack an instance backup zip as a new instance named "<name> (restored)". Nothing is overwritten.
    RestoreInstance {
        /// The backup file to restore.
        backup: PathBuf,
    },
    /// Put settings back from a settings backup zip. The current file is kept as settings.toml.before-restore-*.
    RestoreSettings {
        /// The backup file to restore.
        backup: PathBuf,
    },
    /// Total play time over every instance.
    Playtime,
    /// Restore a backup by file name. The current world is moved aside, never deleted.
    Restore {
        /// The instance name, as `kokomc instance list` prints it.
        instance: String,
        /// The backup to restore, as `kokomc backup-list` prints it.
        backup: String,
    },
    /// Back up every changed world that has no backup newer than --every-hours; for cron or a timer.
    BackupAuto {
        /// The instance name, as `kokomc instance list` prints it.
        instance: String,
        #[arg(long, default_value_t = 6)]
        /// Only back up a world whose newest backup is older than this many hours.
        every_hours: u64,
        #[arg(long, default_value_t = 5)]
        /// How many backups to keep per world.
        keep: usize,
    },
    /// Delete all but the newest N backups of a world.
    BackupPrune {
        /// The instance name, as `kokomc instance list` prints it.
        instance: String,
        /// The world folder name, as `kokomc worlds` prints it.
        world: String,
        #[arg(long, default_value_t = 5)]
        /// How many backups to keep per world.
        keep: usize,
    },
    /// Zip a world into the instance's backups folder.
    Backup {
        /// The instance name, as `kokomc instance list` prints it.
        instance: String,
        /// The world folder name, as `kokomc worlds` prints it.
        world: String,
    },
    /// List an instance's screenshots, newest first.
    Screenshots {
        /// The instance name, as `kokomc instance list` prints it.
        instance: String,
    },
    /// Mods in an instance.
    Mods {
        #[command(subcommand)]
        cmd: ModsCmd,
    },
    /// List reclaimable disk space. Add --apply to delete it.
    Clean {
        #[arg(long)]
        /// Do it. Without this, nothing is changed.
        apply: bool,
    },
    /// Show every URL the launcher has contacted, newest last.
    Activity {
        #[arg(long, default_value = "20")]
        /// How many lines of the log to show.
        lines: usize,
    },
    /// Handle a koko:// link, as registered with the desktop.
    Uri {
        /// The address to open.
        url: String,
    },
    /// Import a Prism or MultiMC instance folder, a .mrpack, a CurseForge pack zip, an FTB pack by id (ftb:96), a Technic pack by name (technic:hexxit) or an ATLauncher pack by name (atl:SkyFactory4). Find FTB ids with `kokomc mods ftb-search NAME`.
    Import {
        /// The file to add.
        path: PathBuf,
        /// Read a Technic pack from this Solder instead of Technic's own: people run their own,
        /// and the pack endpoints are the same shape.
        #[arg(long)]
        solder: Option<String>,
        /// Read an ATLauncher pack's versions from here instead of api.atlauncher.com.
        #[arg(long)]
        atl_api: Option<String>,
        /// Read an ATLauncher pack's manifests and files from here instead of its CDN.
        #[arg(long)]
        atl_cdn: Option<String>,
    },
    /// Update a pack instance from a newer .mrpack, or ftb:PACKID[:VERSIONID]: show the diff, keep your changes. Add --apply to do it.
    PackUpdate {
        /// The instance name, as `kokomc instance list` prints it.
        instance: String,
        /// The pack id or name, as `kokomc bedrock-pack list` prints it.
        pack: PathBuf,
        #[arg(long)]
        /// Do it. Without this, nothing is changed.
        apply: bool,
        #[arg(long)]
        /// Print the result as JSON instead of text.
        json: bool,
    },
    /// Undo the last pack update of an instance (or the one named by --id), or list them with --list.
    PackRollback {
        /// The instance name, as `kokomc instance list` prints it.
        instance: String,
        #[arg(long)]
        /// Which pack version to go back to.
        id: Option<String>,
        #[arg(long)]
        /// List the versions you can go back to.
        list: bool,
        #[arg(long)]
        /// Print the result as JSON instead of text.
        json: bool,
    },
    /// First-run setup: show what is set up and what other launchers can be imported. Flags do the steps.
    Setup {
        /// Add a local profile with this name.
        #[arg(long)]
        offline_name: Option<String>,
        /// Import every instance found in Prism or MultiMC.
        #[arg(long)]
        import_all: bool,
        /// Mark setup as finished.
        #[arg(long)]
        done: bool,
        #[arg(long)]
        /// Print the result as JSON instead of text.
        json: bool,
    },
    /// Export an instance as a .mrpack.
    Export {
        /// The instance to export, as `kokomc instance list` prints it.
        name: String,
        /// Where to write the .mrpack file.
        out: PathBuf,
    },
    /// Zip logs, crash reports and the config into a shareable bundle, with secrets and your home path removed.
    CrashReport {
        /// The instance name, as `kokomc instance list` prints it.
        instance: String,
        /// Where to write the zip.
        out: PathBuf,
    },
    /// Show what an instance is made of: Minecraft, loader, Java, memory and hooks.
    Components {
        /// The instance name, as `kokomc instance list` prints it.
        instance: String,
    },
    /// Read an instance's game logs: list files, or show one filtered by level and text.
    Logs {
        /// The instance name, as `kokomc instance list` prints it.
        instance: String,
        /// List the log files instead of showing one.
        #[arg(long)]
        list: bool,
        /// Which file, as numbered by --list (0 is the newest).
        #[arg(long, default_value_t = 0)]
        file: usize,
        /// Last N lines to read before filtering.
        #[arg(long, default_value_t = 500)]
        tail: usize,
        /// Lowest level to show: info, warn or error.
        #[arg(long, default_value = "info")]
        level: String,
        /// Only lines containing this text, ignoring case.
        #[arg(long)]
        grep: Option<String>,
        #[arg(long)]
        /// Print the result as JSON instead of text.
        json: bool,
    },
    /// Scan the newest log and crash report for known problems and how to fix them.
    Analyze {
        /// The instance name, as `kokomc instance list` prints it.
        instance: String,
        #[arg(long)]
        /// Print the result as JSON instead of text.
        json: bool,
    },
}

#[derive(Subcommand)]
pub(crate) enum ModsCmd {
    List {
        /// The instance name, as `kokomc instance list` prints it.
        instance: String,
        #[arg(long)]
        /// Print the result as JSON instead of text.
        json: bool,
    },
    /// Turn a mod on. Matches by file name or mod id. Renames x.jar.disabled to x.jar.
    Enable {
        /// The instance name, as `kokomc instance list` prints it.
        instance: String,
        /// The mod file name, as `kokomc mods list` prints it.
        which: String,
    },
    /// Turn a mod off without deleting it (x.jar becomes x.jar.disabled).
    Disable {
        /// The instance name, as `kokomc instance list` prints it.
        instance: String,
        /// The mod file name, as `kokomc mods list` prints it.
        which: String,
    },
    /// Check each jar against Modrinth by hash. A jar Modrinth does not know is not necessarily bad: it may come from elsewhere or be edited.
    Verify {
        /// The instance name, as `kokomc instance list` prints it.
        instance: String,
        #[arg(long)]
        /// Print the result as JSON instead of text.
        json: bool,
    },
    /// Print the installed mods as plain text, one per line, for sharing.
    ExportList {
        /// The instance name, as `kokomc instance list` prints it.
        instance: String,
        #[arg(long)]
        /// Print the result as JSON instead of text.
        json: bool,
    },
    /// Check declared dependencies: required mods that are missing, and mods another mod says it cannot run with. Fabric metadata only.
    Deps {
        /// The instance name, as `kokomc instance list` prints it.
        instance: String,
        #[arg(long)]
        /// Print the result as JSON instead of text.
        json: bool,
    },
    Search {
        /// The search text.
        query: String,
        #[arg(long)]
        /// Minecraft version.
        mc: Option<String>,
        #[arg(long)]
        /// Which loader: fabric, quilt, forge or neoforge.
        loader: Option<String>,
        /// What to look for: mod (default), resourcepack, shader or modpack.
        #[arg(long, default_value = "mod")]
        kind: String,
        /// How many results to ask for (1-50, default 10).
        #[arg(long, default_value_t = 10)]
        limit: u32,
        /// How many results to skip: the offset the next page starts at.
        #[arg(long, default_value_t = 0)]
        offset: u32,
        #[arg(long)]
        /// Print the result as JSON instead of text.
        json: bool,
    },
    /// Show one Modrinth project: the short description and the long readme body (markdown).
    Info {
        /// The project id or slug, as `kokomc mods search` prints it.
        project: String,
        #[arg(long)]
        /// Print the result as JSON instead of text.
        json: bool,
    },
    /// Install a Modrinth modpack as a NEW instance (downloads the .mrpack and imports it).
    PackInstall {
        /// The project id or slug, as `kokomc mods search` prints it.
        project: String,
    },
    /// Search FTB modpacks by name (no key). Prints a JSON list; install one with `kokomc import ftb:ID`.
    FtbSearch {
        /// The search text.
        query: String,
    },
    /// Install one or more Modrinth projects and the libraries they need. Required dependencies come from each version's declared metadata.
    Add {
        /// The instance name, as `kokomc instance list` prints it.
        instance: String,
        #[arg(required = true, num_args = 1..)]
        /// Project ids or slugs, comma separated.
        projects: Vec<String>,
        /// What is being installed: mod (default, needs a mod loader), resourcepack or shader (no loader needed).
        #[arg(long, default_value = "mod")]
        kind: String,
    },
    /// Show which Modrinth mods have newer versions. Add --apply to update (a snapshot is taken first).
    Update {
        /// The instance name, as `kokomc instance list` prints it.
        instance: String,
        #[arg(long)]
        /// Do it. Without this, nothing is changed.
        apply: bool,
    },
    /// Put the mods folder back to the newest snapshot.
    Undo {
        /// The instance name, as `kokomc instance list` prints it.
        instance: String,
    },
    /// Bisect mods to find which jar breaks a launch.
    Bisect {
        #[command(subcommand)]
        cmd: BisectCmd,
    },
    /// Search CurseForge (needs an API key, see `kokomc --help`).
    CfSearch {
        /// The search text.
        query: String,
        #[arg(long)]
        /// Minecraft version.
        mc: Option<String>,
        #[arg(long)]
        /// Which loader: fabric, quilt, forge or neoforge.
        loader: Option<String>,
    },
    /// Install a CurseForge mod by its numeric id, with its required dependencies.
    CfAdd {
        /// The instance name, as `kokomc instance list` prints it.
        instance: String,
        /// The CurseForge mod id.
        mod_id: u64,
    },
    /// Named mod sets: save the enabled mods under a name and switch between them.
    Loadouts {
        /// The instance name, as `kokomc instance list` prints it.
        instance: String,
        #[command(subcommand)]
        cmd: LoadoutCmd,
    },
}

#[derive(Subcommand)]
pub(crate) enum LocalServerCmd {
    /// Download the server jar into <data>/servers/<name>. Kind: vanilla, paper or fabric.
    Setup {
        /// A name for the server.
        name: String,
        #[arg(long, default_value = "vanilla")]
        /// vanilla, paper or fabric.
        kind: String,
        #[arg(long)]
        /// Minecraft version.
        mc: String,
        /// Say you accept the Minecraft EULA (https://aka.ms/MinecraftEULA). kokomc never does this for you.
        #[arg(long)]
        accept_eula: bool,
        /// Replace a server that is already set up on another version. Without this, set up refuses:
        /// the world stays, and the older version cannot open it again once the newer one has.
        #[arg(long)]
        replace: bool,
    },
    /// Start the server in this terminal. Press Ctrl+C or type `stop` to end it.
    Run {
        /// The server name, as `kokomc local-server setup` made it.
        name: String,
        #[arg(long, default_value_t = 2048)]
        /// Heap for the server in MB.
        memory: u32,
    },
    /// Add Geyser and Floodgate to a Paper server so Bedrock players can join it.
    Geyser {
        /// The server name, as `kokomc local-server setup` made it.
        name: String,
    },
    /// List set-up local servers.
    List,
}

#[derive(Subcommand)]
pub(crate) enum LoadoutCmd {
    /// Remember which mods are currently enabled under a name.
    Save {
        /// The loadout name.
        name: String,
    },
    /// Switch the mods folder to a saved loadout.
    Apply {
        /// The loadout name, as `kokomc mods loadouts` prints it.
        name: String,
    },
    /// List saved loadouts.
    List,
    /// Delete a saved loadout.
    Delete {
        /// The loadout name, as `kokomc mods loadouts` prints it.
        name: String,
    },
}

#[derive(Subcommand)]
pub(crate) enum BisectCmd {
    /// Disable half the mods; launch the game and report good or bad.
    Start {
        /// The instance name, as `kokomc instance list` prints it.
        instance: String,
    },
    /// The last launch worked: the culprit is among the disabled half.
    Good {
        /// The instance name, as `kokomc instance list` prints it.
        instance: String,
    },
    /// The last launch still failed: the culprit is among the enabled half.
    Bad {
        /// The instance name, as `kokomc instance list` prints it.
        instance: String,
    },
    /// Re-enable every mod and forget the bisection.
    Stop {
        /// The instance name, as `kokomc instance list` prints it.
        instance: String,
    },
}

pub(crate) type R<T> = Result<T, Box<dyn std::error::Error>>;

pub(crate) fn loader_kind(s: &str) -> R<LoaderKind> {
    Ok(match s {
        "vanilla" => LoaderKind::Vanilla,
        "fabric" => LoaderKind::Fabric,
        "quilt" => LoaderKind::Quilt,
        "forge" => LoaderKind::Forge,
        "neoforge" => LoaderKind::Neoforge,
        "legacy-fabric" | "legacyfabric" => LoaderKind::LegacyFabric,
        "babric" => LoaderKind::Babric,
        "liteloader" => LoaderKind::LiteLoader,
        other => return Err(format!("unknown loader {other}").into()),
    })
}

pub(crate) fn find(layout: &Layout, name: &str) -> R<Instance> {
    let all: Vec<Instance> = Instance::list(&layout.instances())
        .into_iter()
        .flatten()
        .collect();
    all.into_iter()
        .find(|i| i.id == name || i.config.name == name)
        .ok_or_else(|| format!("no instance named {name}").into())
}

pub(crate) fn downloader(settings: &Settings) -> R<Downloader> {
    Ok(Downloader::with_proxy(
        settings.download_concurrency,
        concat!(
            "kokomc/",
            env!("CARGO_PKG_VERSION"),
            " (https://github.com/74mdi/kokomc)"
        ),
        &settings.proxy,
        settings.net_rules(),
    )?)
}

/// One line per finished file, for a window to read: the count, and the file the download is on
/// once one is in flight. Every import path prints through this, so a window that streams the
/// output can name the file instead of only counting them.
/// A progress line moves on whichever comes first: a quarter of a megabyte, or a fifth of a
/// second. A twentieth of the total was too coarse on a large file - a 30 MB download sat at
/// "0.0 of 30 MB" for half a minute, which reads as nothing happening at all.
pub(crate) const PROGRESS_STEP_BYTES: u64 = 256 * 1024;
pub(crate) const PROGRESS_STEP_MS: u64 = 200;

/// Whether a progress line is due now. Held apart from the printing so a test can hold it to the
/// two limits instead of the clock: a finished file always prints, and while bytes are arriving a
/// quarter of a megabyte or a fifth of a second is enough, whichever comes first.
pub(crate) fn progress_line_is_due(
    counted: bool,
    total_known: bool,
    since_bytes: u64,
    since_ms: u64,
) -> bool {
    counted
        || (total_known
            && since_bytes > 0
            && (since_bytes >= PROGRESS_STEP_BYTES || since_ms >= PROGRESS_STEP_MS))
}

pub(crate) fn file_progress() -> kokomc_core::download::OnProgress {
    use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
    let last = std::sync::Arc::new(AtomicUsize::new(usize::MAX));
    let last_bytes = std::sync::Arc::new(AtomicU64::new(0));
    let last_ms = std::sync::Arc::new(AtomicU64::new(0));
    let start = std::time::Instant::now();
    std::sync::Arc::new(move |pr: kokomc_core::download::Progress| {
        let counted = last.swap(pr.files_done, Ordering::Relaxed) != pr.files_done;
        // A single large file gives the count nothing to say for minutes, so the bytes are printed
        // too, as they move: often enough that a row moves within a second of the press, rare
        // enough to stay a log and not a stream.
        let now = start.elapsed().as_millis() as u64;
        let since_bytes = pr
            .bytes_done
            .saturating_sub(last_bytes.load(Ordering::Relaxed));
        let since_ms = now.saturating_sub(last_ms.load(Ordering::Relaxed));
        if !progress_line_is_due(counted, pr.bytes_total_known, since_bytes, since_ms) {
            return;
        }
        last_bytes.store(pr.bytes_done, Ordering::Relaxed);
        last_ms.store(now, Ordering::Relaxed);
        let mut line = format!("files {}/{}", pr.files_done, pr.files_total);
        if pr.bytes_total_known {
            line.push_str(" · ");
            line.push_str(&bytes_text(pr.bytes_done, pr.bytes_total));
        }
        if !pr.current.is_empty() {
            line.push_str(" · ");
            line.push_str(&pr.current);
        }
        println!("{line}");
    })
}

/// "1.4 of 2.1 MB": how far a download is in the unit its total is in, so the two halves read
/// against each other instead of in different units.
pub(crate) fn bytes_text(done: u64, total: u64) -> String {
    if total >= 1_000_000 {
        format!("{:.1} of {} MB", done as f64 / 1_000_000.0, short(total))
    } else if total >= 1_000 {
        format!("{:.1} of {} KB", done as f64 / 1_000.0, short(total))
    } else {
        format!("{done} of {total} B")
    }
}

/// A total in the same unit, without a ".0" hanging off the end of it.
fn short(n: u64) -> String {
    if n >= 1_000_000 {
        trim_zero(n as f64 / 1_000_000.0)
    } else if n >= 1_000 {
        trim_zero(n as f64 / 1_000.0)
    } else {
        n.to_string()
    }
}

fn trim_zero(v: f64) -> String {
    if (v - v.round()).abs() < 0.05 {
        format!("{:.0}", v)
    } else {
        format!("{:.1}", v)
    }
}

/// Windows only: a GUI-subsystem binary has no console, so CLI use would
/// print into the void. When started with arguments, borrow the caller's
/// terminal. This is the one allowed unsafe in this crate: AttachConsole is
/// only available as an FFI call, the crate lints deny unsafe by default,
/// and a raw extern avoids a new dependency for one API call.
#[cfg(windows)]
#[allow(unsafe_code)]
pub(crate) fn attach_parent_console_for_cli() {
    if std::env::args_os().len() > 1 {
        extern "C" {
            fn AttachConsole(pid: u32) -> i32;
        }
        unsafe { AttachConsole(u32::MAX) }; // ATTACH_PARENT_PROCESS
    }
}

pub(crate) async fn run(cli: Cli) -> R<()> {
    let layout = Layout::new(
        cli.data_dir
            .clone()
            .unwrap_or_else(kokomc_core::platform::data_dir),
    );
    kokomc_core::download::set_activity_log(layout.root().join("activity.log"));
    let settings = Settings::load(&layout.settings_file())?;
    let Some(cmd) = cli.cmd else {
        return gui::run(layout).map_err(Into::into);
    };
    match cmd {
        Cmd::Credits => println!("{CREDITS}"),
        Cmd::Activity { lines } => {
            let path = layout.root().join("activity.log");
            match std::fs::read_to_string(&path) {
                Ok(t) => {
                    let all: Vec<&str> = t.lines().collect();
                    let start = all.len().saturating_sub(lines);
                    for l in &all[start..] {
                        println!("{l}");
                    }
                    if all.is_empty() {
                        println!("no network activity recorded yet");
                    }
                }
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                    println!("no network activity recorded yet")
                }
                Err(e) => return Err(e.into()),
            }
        }
        Cmd::Clean { apply } => {
            let list = kokomc_core::clean::candidates(&layout);
            if list.is_empty() {
                println!("nothing to reclaim");
            } else {
                let total: u64 = list.iter().map(|c| c.bytes).sum();
                for c in &list {
                    println!(
                        "{:>10}  {}  ({})",
                        kokomc_core::util::mb(c.bytes),
                        c.path.display(),
                        c.why
                    );
                }
                if apply {
                    let freed = kokomc_core::clean::apply(&list)?;
                    println!("freed {}", kokomc_core::util::mb(freed));
                } else {
                    println!(
                        "{} can go. Run with --apply to delete.",
                        kokomc_core::util::mb(total)
                    );
                }
            }
        }
        Cmd::Uri { url } => match kokomc_core::uri::parse(&url)? {
            kokomc_core::uri::Action::InstallModrinth { instance, project } => {
                add_modrinth(
                    &layout,
                    &settings,
                    &instance,
                    std::slice::from_ref(&project),
                    "mod",
                )
                .await?
            }
        },
        Cmd::Update {
            apply,
            rollback,
            channel,
        } => {
            if rollback {
                println!(
                    "{}",
                    kokomc_core::update::rollback(&std::env::current_exe()?)?
                );
                return Ok(());
            }
            let mut settings = settings.clone();
            if let Some(c) = channel {
                if c != "stable" && c != "beta" {
                    return Err("--channel takes stable or beta".into());
                }
                settings.update_channel = c;
                settings.save(&layout.settings_file())?;
                println!("update channel: {}", settings.update_channel);
            }
            let ch = settings.update_channel.clone();
            let dl = downloader(&settings)?;
            // Test hook: pretend to run an older version.
            let current = std::env::var("KOKO_UPDATE_CURRENT")
                .unwrap_or_else(|_| env!("CARGO_PKG_VERSION").to_string());
            if apply {
                let msg = kokomc_core::update::apply(&dl, &current, &ch).await?;
                println!("{msg}");
            } else {
                let r = kokomc_core::update::check(&dl, &current, &ch).await?;
                if r.newer {
                    println!("new release {} available: {}", r.tag, r.url);
                } else {
                    println!("up to date ({})", env!("CARGO_PKG_VERSION"));
                }
            }
        }
        Cmd::Completions { shell } => {
            clap_complete::generate(shell, &mut command(), "kokomc", &mut std::io::stdout());
        }
        Cmd::Man => print!("{}", man_page(&command())),
        Cmd::NotifyTest => {
            if kokomc_core::notify::send("kokomc", "This is a test notification.") {
                println!("notification sent");
            } else {
                return Err("no notifier found (Linux needs notify-send, macOS osascript, Windows powershell)".into());
            }
        }
        Cmd::LocalServer { cmd } => local_server(&layout, &settings, cmd).await?,
        Cmd::BedrockOfficial { launch, json } => {
            if launch {
                kokomc_core::bedrock_official::launch().map_err(kokomc_core::CoreError::Invalid)?;
                println!("started the official game");
                return Ok(());
            }
            let found = kokomc_core::bedrock_official::detect();
            if json {
                println!("{}", serde_json::to_string_pretty(&found)?);
            } else if found.is_empty() {
                println!("no official Bedrock install found. This works on Windows only; kokomc does not run the game on Windows or macOS, it only links to the official install");
            } else {
                for o in found {
                    println!("{}: {}", o.kind, o.mojang.display());
                    println!("  worlds {}", o.worlds.display());
                    println!("  resource packs {}", o.resource_packs.display());
                    println!("  behavior packs {}", o.behavior_packs.display());
                }
            }
        }
        Cmd::SyncOptions { from, to, keys } => {
            let src = find(&layout, &from)?;
            let dst = find(&layout, &to)?;
            let applied = kokomc_core::optsync::sync(&src, &dst, &keys)?;
            if applied.is_empty() {
                println!("no matching keys to sync");
            } else {
                println!(
                    "synced {} keys into {} (backup alongside options.txt)",
                    applied.len(),
                    dst.id
                );
            }
        }
        Cmd::Lock { instance, verify } => {
            let inst = find(&layout, &instance)?;
            if verify {
                match kokomc_core::lockfile::read(&inst)? {
                    None => return Err("no kokomc.lock.json; run `kokomc lock` first".into()),
                    Some(lock) => {
                        let drift = kokomc_core::lockfile::drift(&inst, &lock)?;
                        if drift.is_empty() {
                            println!("instance matches the lockfile");
                        } else {
                            for line in drift {
                                println!("{line}");
                            }
                        }
                    }
                }
            } else {
                let lock = kokomc_core::lockfile::pin(&inst)?;
                let n = lock.mods.len();
                kokomc_core::lockfile::write(&inst, &lock)?;
                println!(
                    "pinned {} ({})",
                    kokomc_core::lockfile::path(&inst).display(),
                    kokomc_core::util::count(n, "mod", "mods")
                );
            }
        }
        Cmd::LogsShare {
            instance,
            file,
            tail,
            yes,
        } => {
            let inst = find(&layout, &instance)?;
            let logs = kokomc_core::logs::list_logs(&inst);
            let f = logs
                .get(file)
                .ok_or("no such log file; see `kokomc logs <instance> --list`")?;
            let raw = kokomc_core::logs::read_log_tail(&f.path, 4 << 20, tail)?;
            let home = std::env::var("HOME")
                .or_else(|_| std::env::var("USERPROFILE"))
                .ok();
            let user = std::env::var("USER")
                .or_else(|_| std::env::var("USERNAME"))
                .ok();
            let (text, n) = kokomc_core::share::redact(&raw, home.as_deref(), user.as_deref());
            println!(
                "{}, {} removed (paths, tokens, e-mails, public IPs).",
                kokomc_core::util::count(text.lines().count(), "line", "lines"),
                kokomc_core::util::count(n, "private item", "private items")
            );
            if !yes {
                println!("--- first lines of what would be sent ---");
                for l in text.lines().take(15) {
                    println!("{l}");
                }
                println!("--- nothing was uploaded. To send it to https://mclo.gs (anyone with the link can read it): re-run with --yes ---");
            } else {
                let url = kokomc_core::share::upload(
                    &downloader(&settings)?,
                    kokomc_core::share::ENDPOINT,
                    &text,
                )
                .await?;
                println!("shared: {url}");
            }
        }
        Cmd::Doctor { bundle } => {
            if kokomc_core::platform::is_portable() {
                println!(
                    "info  portable       data lives in {}",
                    layout.root().display()
                );
            }
            use kokomc_core::doctor::Level;
            let checks = kokomc_core::doctor::run_all(&layout, &downloader(&settings)?).await;
            let mut failed = false;
            for c in &checks {
                let mark = match c.level {
                    Level::Ok => "ok  ",
                    Level::Warn => "warn",
                    Level::Fail => {
                        failed = true;
                        "FAIL"
                    }
                };
                println!("{mark}  {:<14} {}", c.name, c.detail);
                if !c.fix.is_empty() {
                    println!("      fix: {}", c.fix);
                }
            }
            if bundle {
                let path = kokomc_core::doctor::bundle(&layout, &settings, &checks)?;
                println!(
                    "bundle written to {} (local only, secrets removed)",
                    path.display()
                );
            }
            if failed {
                std::process::exit(1);
            }
        }
        Cmd::List => {
            for r in Instance::list(&layout.instances()) {
                match r {
                    Ok(i) => println!(
                        "{:<24} {:<10} {:<8} {}",
                        i.id,
                        if i.is_bedrock() {
                            "bedrock"
                        } else {
                            i.config.mc_version.as_str()
                        },
                        if i.is_bedrock() {
                            "Bedrock"
                        } else {
                            i.config.loader.kind.label()
                        },
                        i.config.name
                    ),
                    Err(e) => eprintln!("broken instance: {e}"),
                }
            }
        }
        Cmd::Versions { snapshots } => {
            let inst = Installer::new(layout.clone(), downloader(&settings)?);
            let m = match inst.manifest().await {
                Ok(m) => m,
                Err(e) => inst.cached_manifest().ok_or(e)?,
            };
            for v in m
                .versions
                .iter()
                .filter(|v| snapshots || v.kind == kokomc_core::meta::VersionKind::Release)
            {
                println!("{}", v.id);
            }
        }
        Cmd::Create {
            name,
            mc,
            loader,
            loader_version,
            from,
            bedrock,
        } => {
            if bedrock {
                let mut cfg = InstanceConfig::new(&name, "", Loader::default());
                cfg.edition = kokomc_core::instance::Edition::Bedrock;
                cfg.bedrock_isolated = true;
                let i = Instance::create(&layout.instances(), cfg)?;
                println!("created {} (Bedrock Edition, via mcpelauncher)", i.id);
                println!("note: {}", kokomc_core::bedrock::REQUIREMENTS);
                return Ok(());
            }
            let mut cfg = if let Some(src_name) = &from {
                let src = find(&layout, src_name)?;
                let mut c = src.config.clone();
                c.name = name.clone();
                c.created = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map(|d| d.as_secs())
                    .unwrap_or(0);
                c.last_played = 0;
                c.play_time_secs = 0;
                c
            } else {
                let mc = mc
                    .clone()
                    .ok_or("--mc is required unless --from is given")?;
                let kind = loader_kind(loader.as_deref().unwrap_or("vanilla"))?;
                let inst = Installer::new(layout.clone(), downloader(&settings)?);
                let version = match (kind, loader_version.clone()) {
                    (LoaderKind::Vanilla, _) => String::new(),
                    (_, Some(v)) => v,
                    (k, None) => inst
                        .loader_versions(k, &mc)
                        .await?
                        .into_iter()
                        .find(|(_, stable)| *stable)
                        .map(|(v, _)| v)
                        .ok_or("no stable loader version for that Minecraft version")?,
                };
                let mut c = InstanceConfig::new(&name, &mc, Loader { kind, version });
                c.min_mem_mb = Some(settings.default_min_mem_mb);
                c.max_mem_mb = Some(settings.default_max_mem_mb);
                c.jvm_args = launcher::preset_args(&settings.jvm_preset);
                c
            };
            // Explicit flags override the template.
            if let Some(mc) = mc {
                cfg.mc_version = mc;
            }
            if let Some(l) = loader {
                cfg.loader.kind = loader_kind(&l)?;
            }
            if let Some(v) = loader_version {
                cfg.loader.version = v;
            }
            let i = Instance::create(&layout.instances(), cfg)?;
            println!(
                "created {} ({} {} {})",
                i.id,
                i.config.mc_version,
                i.config.loader.kind.label(),
                i.config.loader.version
            );
        }
        Cmd::Login => {
            let auth = Auth::new(&settings.client_id(), downloader(&settings)?)?;
            let code = auth.start_device().await?;
            // Two plain lines instead of one sentence: the launcher's accounts page
            // shows the code on its own, with a copy button, and opens the page itself.
            println!("open {}", code.verification_uri);
            println!("code {}", code.user_code);
            let _ = kokomc_core::platform::open_url(&code.verification_uri);
            let tokens = auth.finish_device(&code).await?;
            let session = auth.minecraft_session(&tokens.access_token).await?;
            let mut accounts = Accounts::load(&layout.accounts_file())?;
            accounts.upsert(
                AccountRecord {
                    uuid: session.uuid.clone(),
                    name: session.name.clone(),
                    kind: kokomc_core::accounts::AccountKind::Microsoft,
                },
                &tokens.refresh_token,
                &Keychain,
            )?;
            accounts.save(&layout.accounts_file())?;
            println!("signed in as {}", session.name);
        }
        Cmd::BedrockImport { apks, label } => {
            let settings = Settings::load(&layout.settings_file()).unwrap_or_default();
            let b = match kokomc_core::bedrock::detect(&layout.root) {
                Some(b) => b,
                None => {
                    println!("getting the official mcpelauncher client (one time)");
                    kokomc_core::bedrock::install(&layout.root, &downloader(&settings)?, None)
                        .await?
                }
            };
            if let Some(label) = label {
                let g = kokomc_core::bedrock::import_build(&b, &layout.root, &apks, &label).await?;
                println!(
                    "imported build {} ({}) into {}",
                    g.id,
                    g.label,
                    g.dir.display()
                );
            } else {
                kokomc_core::bedrock::import_apk(&b, &layout.root, &apks).await?;
                println!(
                    "game files imported into {}",
                    kokomc_core::bedrock::game_dir(&layout.root).display()
                );
            }
        }
        Cmd::BedrockGames { json } => {
            let g = kokomc_core::bedrock::list_games(&layout.root);
            if json {
                let v: Vec<_> = g
                    .iter()
                    .map(|b| serde_json::json!({"id": b.id, "label": b.label, "dir": b.dir}))
                    .collect();
                println!("{}", serde_json::to_string_pretty(&v)?);
            } else if g.is_empty() {
                println!("no game builds yet: kokomc bedrock-import PATH.apk --label NAME");
            } else {
                for b in g {
                    println!("{:<20} {}", b.id, b.label);
                }
            }
        }
        Cmd::BedrockUse {
            instance,
            build,
            isolated,
        } => {
            let mut inst = find(&layout, &instance)?;
            if !inst.is_bedrock() {
                return Err("that is a Java instance".into());
            }
            if kokomc_core::bedrock::find_game(&layout.root, &build).is_none() {
                return Err(format!("no build {build}; see `kokomc bedrock-games`").into());
            }
            inst.config.bedrock_game = build;
            if let Some(x) = isolated {
                inst.config.bedrock_isolated = match x.as_str() {
                    "on" | "true" => true,
                    "off" | "false" => false,
                    _ => return Err("--isolated takes on or off".into()),
                };
            }
            inst.save()?;
            println!(
                "{} runs build {} with {} data",
                inst.config.name,
                inst.config.bedrock_game,
                if inst.config.bedrock_isolated {
                    "its own"
                } else {
                    "shared"
                }
            );
        }
        Cmd::BedrockRemove { build } => {
            kokomc_core::bedrock::remove_build(&layout.root, &build)?;
            println!("removed {build}");
        }
        Cmd::BedrockUpdate {
            check,
            channel,
            pin,
        } => {
            let mut settings = settings.clone();
            if channel.is_some() || pin.is_some() {
                if let Some(c) = channel {
                    if c != "stable" && c != "beta" {
                        return Err("--channel takes stable or beta".into());
                    }
                    settings.mcpe_channel = c;
                }
                if let Some(p) = pin {
                    settings.mcpe_pin = if p == "none" { String::new() } else { p };
                }
                settings.save(&layout.settings_file())?;
            }
            println!(
                "channel: {}, pin: {}",
                settings.mcpe_channel,
                if settings.mcpe_pin.is_empty() {
                    "none"
                } else {
                    &settings.mcpe_pin
                }
            );
            if kokomc_core::bedrock::detect(&layout.root).is_none() {
                println!("mcpelauncher is not set up yet. It is downloaded the first time you launch a Bedrock instance.");
                return Ok(());
            }
            let dl = downloader(&settings)?;
            println!(
                "installed: mcpelauncher v{}",
                kokomc_core::bedrock::installed_version(&layout.root)
            );
            match kokomc_core::bedrock::check_update(&dl, &layout.root).await? {
                None => println!("up to date"),
                Some(rel) if check => {
                    println!(
                        "build to install: {} ({} MB)",
                        rel.tag,
                        rel.size / 1_000_000
                    )
                }
                Some(rel) => {
                    println!("updating to {} ({} MB) ...", rel.tag, rel.size / 1_000_000);
                    match kokomc_core::bedrock::update(&layout.root, &dl, &rel, None).await {
                        Ok(b) => println!(
                            "updated: {} (now v{})",
                            b.label(),
                            kokomc_core::bedrock::installed_version(&layout.root)
                        ),
                        Err(e) => {
                            return Err(format!(
                                "update failed, the previous copy is untouched: {e}"
                            )
                            .into())
                        }
                    }
                }
            }
        }
        Cmd::Offline { name } => {
            account_cmd(&layout, AccountCmd::AddOffline { name, json: false })?
        }
        Cmd::Accounts => account_cmd(&layout, AccountCmd::List { json: false })?,
        Cmd::Account { cmd } => account_cmd(&layout, cmd)?,
        Cmd::Instance { cmd } => instance_cmd(&layout, cmd)?,
        Cmd::BedrockControllers { json } => {
            let pads = kokomc_core::bedrock_pads::detect();
            if json {
                let v: Vec<_> = pads.iter().map(|p| serde_json::json!({"name": p.name, "vendor": p.vendor, "product": p.product, "js": p.js, "event": p.event, "readable": p.readable, "notes": p.notes})).collect();
                println!("{}", serde_json::to_string_pretty(&v)?);
            } else if pads.is_empty() {
                println!("no controller found. Plug one in and run this again");
            } else {
                for p in pads {
                    println!(
                        "{} ({}:{}) {}",
                        p.name,
                        p.vendor,
                        p.product,
                        if p.readable { "ready" } else { "NOT ready" }
                    );
                    for n in p.notes {
                        println!("  - {n}");
                    }
                }
            }
        }
        Cmd::OptimizeList {
            loader,
            add,
            remove,
            reset,
            json,
        } => {
            let kind = loader_kind(&loader)?;
            let l = if add.is_empty() && remove.is_empty() && !reset {
                kokomc_core::optimize::list(&layout, kind)
            } else {
                kokomc_core::optimize::edit(&layout, kind, &add, &remove, reset)?
            };
            if json {
                println!("{}", serde_json::to_string_pretty(&l)?);
            } else {
                for s in l {
                    println!("{s}");
                }
            }
        }
        Cmd::Optimize {
            instance,
            dry_run,
            jvm_preset,
            json,
        } => {
            let mut inst = find(&layout, &instance)?;
            let kind = inst.config.loader.kind;
            if inst.is_bedrock() || kind == LoaderKind::Vanilla {
                return Err(
                    "optimized profiles need a Fabric, Quilt, Forge or NeoForge instance".into(),
                );
            }
            let slugs = kokomc_core::optimize::list(&layout, kind);
            if slugs.is_empty() {
                return Err("no optimized list for this loader".into());
            }
            let dl = downloader(&settings)?;
            let m = kokomc_core::modrinth::Modrinth::new(dl.clone());
            let existing: std::collections::BTreeSet<String> = std::fs::read_dir(inst.mods_dir())
                .map(|d| {
                    d.flatten()
                        .filter_map(|e| e.file_name().into_string().ok())
                        .collect()
                })
                .unwrap_or_default();
            let out = kokomc_core::optimize::plan(
                &m,
                &slugs,
                &kind.modrinth_slug(),
                &inst.config.mc_version,
                &existing,
            )
            .await;
            if !dry_run {
                let jobs: Vec<_> = out
                    .iter()
                    .flat_map(|o| o.files.iter())
                    .map(|p| p.job(&inst.mods_dir()))
                    .collect();
                dl.run(jobs, None).await?;
                if let Some(p) = &jvm_preset {
                    let pr = launcher::find_preset(p)
                        .ok_or("no such preset; see `kokomc jvm-preset list`")?;
                    inst.config.jvm_args = launcher::preset_args(pr.name);
                    inst.save()?;
                }
            }
            if json {
                let v: Vec<_> = out
                    .iter()
                    .map(|o| serde_json::json!({
                        "mod": o.slug,
                        "files": o.files.iter().map(|p| serde_json::json!({"file": p.filename, "dependency": p.is_dependency})).collect::<Vec<_>>(),
                        "skipped": o.skipped,
                    }))
                    .collect();
                println!(
                    "{}",
                    serde_json::to_string_pretty(
                        &serde_json::json!({"dry_run": dry_run, "results": v})
                    )?
                );
            } else {
                for o in &out {
                    match &o.skipped {
                        Some(why) => println!("skipped {}: {why}", o.slug),
                        None if o.files.is_empty() => println!("have    {}", o.slug),
                        None => {
                            for p in &o.files {
                                println!(
                                    "{} {}",
                                    if dry_run {
                                        "would install"
                                    } else {
                                        "installed"
                                    },
                                    p.filename
                                );
                            }
                        }
                    }
                }
            }
        }
        Cmd::BedrockOptions {
            instance,
            set,
            unset,
            known,
            json,
        } => {
            use kokomc_core::bedrock_options as bo;
            if known {
                if json {
                    let v: Vec<_> = bo::KNOWN.iter().map(|k| serde_json::json!({"key": k.key, "label": k.label, "kind": format!("{:?}", k.kind), "note": k.note})).collect();
                    println!("{}", serde_json::to_string_pretty(&v)?);
                } else {
                    for k in bo::KNOWN {
                        println!("{:<22} {:<28} {:?} {}", k.key, k.label, k.kind, k.note);
                    }
                }
                return Ok(());
            }
            let name = instance.ok_or("give an instance name, or --known")?;
            let mut inst = find(&layout, &name)?;
            if !inst.is_bedrock() {
                return Err("this is a Java instance".into());
            }
            for kv in &set {
                let (k, v) = kv.split_once('=').ok_or("--set takes KEY=VALUE")?;
                let v = bo::normalise(k, v)?;
                inst.config.bedrock_game_options.insert(k.to_string(), v);
            }
            for k in &unset {
                inst.config.bedrock_game_options.remove(k);
            }
            if !set.is_empty() || !unset.is_empty() {
                inst.save()?;
            }
            let m = &inst.config.bedrock_game_options;
            if json {
                println!("{}", serde_json::to_string_pretty(m)?);
            } else if m.is_empty() {
                println!("no game options set; the game keeps its own values");
            } else {
                for (k, v) in m {
                    println!("{k}:{v}");
                }
            }
        }
        Cmd::JvmPreset { cmd } => match cmd {
            JvmPresetCmd::List { json } => {
                if json {
                    let v: Vec<_> = launcher::PRESETS.iter().map(|p| serde_json::json!({"name": p.name, "about": p.about, "min_java": p.min_java, "flags": p.flags})).collect();
                    println!("{}", serde_json::to_string_pretty(&v)?);
                } else {
                    for p in launcher::PRESETS {
                        println!("{:<12} {}", p.name, p.about);
                    }
                }
            }
            JvmPresetCmd::Apply { instance, preset } => {
                let mut i = find(&layout, &instance)?;
                let p = launcher::find_preset(&preset)
                    .ok_or("no such preset; see `kokomc jvm-preset list`")?;
                i.config.jvm_args = launcher::preset_args(p.name);
                i.save()?;
                println!(
                    "{} now uses the {} preset ({} flags)",
                    i.config.name,
                    p.name,
                    p.flags.len()
                );
                let java_major = if i.config.java_path.is_empty() {
                    None
                } else {
                    kokomc_core::java::probe(std::path::Path::new(&i.config.java_path), false)
                        .await
                        .map(|j| j.major)
                };
                for w in launcher::preset_warnings(
                    p.name,
                    java_major,
                    i.config.max_mem_mb,
                    kokomc_core::tune::total_ram_mb(),
                ) {
                    println!("warning: {w}");
                }
            }
        },
        Cmd::JavaRuntime { cmd } => {
            use kokomc_core::java_manager as jm;
            match cmd {
                JavaRuntimeCmd::List { json } => {
                    let l = jm::list_managed(&layout);
                    let total: u64 = l.iter().map(|m| m.size_bytes).sum();
                    if json {
                        let v: Vec<_> = l.iter().map(|m| serde_json::json!({"id": m.id, "vendor": m.vendor, "major": m.major, "path": m.dir, "size_bytes": m.size_bytes, "used_by": m.used_by, "unused": m.used_by.is_empty()})).collect();
                        println!("{}", serde_json::to_string_pretty(&v)?);
                    } else if l.is_empty() {
                        println!("no managed runtimes. `kokomc java-runtime install temurin 21`");
                    } else {
                        for m in &l {
                            println!(
                                "{:<14} {:>6} MiB  {}",
                                m.id,
                                m.size_bytes >> 20,
                                if m.used_by.is_empty() {
                                    "unused".to_string()
                                } else {
                                    format!("used by {}", m.used_by.join(", "))
                                }
                            );
                        }
                        println!("total {} MiB", total >> 20);
                    }
                }
                JavaRuntimeCmd::Install { vendor, major } => {
                    let v =
                        jm::Vendor::parse(&vendor).ok_or("vendor is temurin, zulu or graalvm")?;
                    let j = jm::install(&layout, &downloader(&settings)?, v, major).await?;
                    println!("Java {} ready: {}", j.version, j.path.display());
                }
                JavaRuntimeCmd::Remove { id, force } => {
                    let n = jm::remove(&layout, &id, force)?;
                    println!("removed {id}, freed {} MiB", n >> 20);
                }
                JavaRuntimeCmd::Use { instance, id } => {
                    let mut i = find(&layout, &instance)?;
                    if id == "auto" {
                        i.config.java_path.clear();
                    } else {
                        let m = jm::list_managed(&layout)
                            .into_iter()
                            .find(|m| m.id == id)
                            .ok_or("no such managed runtime; see `kokomc java-runtime list`")?;
                        let bin = kokomc_core::java::find_java_in(&m.dir)
                            .ok_or("that runtime has no java binary")?;
                        i.config.java_path = bin.to_string_lossy().into_owned();
                    }
                    i.save()?;
                    println!("{} now uses {}", i.config.name, id);
                }
            }
        }
        Cmd::BedrockPack { cmd } => bedrock_pack_cmd(&layout, cmd)?,
        Cmd::BedrockWorld { cmd } => bedrock_world_cmd(&layout, cmd)?,
        Cmd::Skin { cmd } => skin_cmd(&layout, &settings, cmd).await?,
        Cmd::Launch {
            name,
            server,
            world,
            print_command,
            json,
        } => {
            let out = launch(
                &layout,
                &settings,
                &name,
                server,
                world,
                print_command,
                json,
            )
            .await;
            // A proxy in settings that is wrong or dead looks exactly like "no internet" from
            // here, so name it instead of leaving the user to guess.
            if let Err(e) = out {
                if !settings.proxy.trim().is_empty() {
                    return Err(format!(
                        "{e} {}",
                        crate::launchcmd::proxy_hint(settings.proxy.trim())
                    )
                    .into());
                }
                return Err(e);
            }
        }
        Cmd::LaunchOptions {
            instance,
            tools,
            force_x11,
            system_glfw,
            system_openal,
            available,
            json,
        } => {
            use kokomc_core::wrappers::{on_path, TOOLS};
            if available || instance.is_none() {
                let rows: Vec<_> = TOOLS
                    .iter()
                    .map(|t| {
                        let found = t.program.is_empty() || on_path(t.program);
                        serde_json::json!({"id": t.id, "installed": found, "about": t.about})
                    })
                    .collect();
                if json {
                    println!("{}", serde_json::to_string_pretty(&rows)?);
                } else {
                    for r in &rows {
                        println!(
                            "{:<10} {:<14} {}",
                            r["id"].as_str().unwrap_or(""),
                            if r["installed"] == true {
                                "installed"
                            } else {
                                "not found"
                            },
                            r["about"].as_str().unwrap_or("")
                        );
                    }
                }
                return Ok(());
            }
            let mut inst = find(&layout, &instance.unwrap_or_default())?;
            if let Some(t) = tools {
                let list: Vec<String> = t
                    .split(',')
                    .map(|x| x.trim().to_string())
                    .filter(|x| !x.is_empty())
                    .collect();
                if let Some(bad) = list
                    .iter()
                    .find(|x| !TOOLS.iter().any(|k| k.id == x.as_str()))
                {
                    return Err(
                        format!("unknown tool {bad}. Known: gamemode, mangohud, prime").into(),
                    );
                }
                inst.config.tools = list;
            }
            if let Some(x) = force_x11 {
                inst.config.force_x11 = match x.as_str() {
                    "on" | "true" => true,
                    "off" | "false" => false,
                    _ => return Err("--force-x11 takes on or off".into()),
                };
            }
            for (v, slot, flag) in [
                (system_glfw, &mut inst.config.system_glfw, "--system-glfw"),
                (
                    system_openal,
                    &mut inst.config.system_openal,
                    "--system-openal",
                ),
            ] {
                if let Some(x) = v {
                    *slot = match x.as_str() {
                        "on" | "true" => true,
                        "off" | "false" => false,
                        _ => return Err(format!("{flag} takes on or off").into()),
                    };
                }
            }
            inst.save()?;
            if json {
                println!(
                    "{}",
                    serde_json::json!({"instance": inst.config.name, "tools": inst.config.tools, "force_x11": inst.config.force_x11, "system_glfw": inst.config.system_glfw, "system_openal": inst.config.system_openal})
                );
            } else {
                println!(
                    "tools     {}",
                    if inst.config.tools.is_empty() {
                        "none".into()
                    } else {
                        inst.config.tools.join(", ")
                    }
                );
                println!(
                    "force x11 {}",
                    if inst.config.force_x11 { "on" } else { "off" }
                );
            }
        }
        Cmd::Java => {
            for j in kokomc_core::java::detect(&layout).await {
                println!(
                    "Java {:<3} {:<14} {}{}",
                    j.major,
                    j.version,
                    j.path.display(),
                    if j.managed { "  (managed)" } else { "" }
                );
            }
        }
        Cmd::Ping { address } => {
            // The command line obeys the setting the same way the window does. A person typing ping
            // on purpose does not change what offline mode means, and an exemption for one command
            // grows a second one the first time it is inconvenient.
            let settings = Settings::load(&layout.settings_file()).unwrap_or_default();
            if !settings.allows_network(NetPurpose::ServerQuery) {
                return Err(settings.net_rules().refusal(NetPurpose::ServerQuery).into());
            }
            let s = kokomc_core::servers::ping(&address, std::time::Duration::from_secs(8)).await?;
            println!(
                "{}\n{} | {}/{} players | {} ms{}",
                s.motd,
                s.version,
                s.online,
                s.max,
                s.ping_ms,
                if s.modded { " | modded" } else { "" }
            );
        }
        Cmd::Worlds { instance, json } => {
            let inst = find(&layout, &instance)?;
            let ws = kokomc_core::worlds::list_worlds(&inst);
            if json {
                let v: Vec<_> = ws.iter().map(|w| serde_json::json!({"name": w.name, "folder": w.folder, "size_bytes": w.size_bytes, "modified": w.modified, "kept_at": w.kept_at})).collect();
                println!("{}", serde_json::to_string_pretty(&v)?);
            } else {
                for w in ws {
                    // The name the game shows, and the folder beside it when they differ, so a
                    // world renamed in the game can still be found on disk.
                    let label = if w.kept_at.is_some() {
                        format!("{}  ({}, safety copy)", w.name, w.folder)
                    } else if w.name == w.folder {
                        w.name.clone()
                    } else {
                        format!("{}  ({})", w.name, w.folder)
                    };
                    println!(
                        "{:<32} {:>10}",
                        label,
                        kokomc_core::util::size(w.size_bytes)
                    );
                }
            }
        }
        Cmd::ServerList {
            instance,
            cmd,
            json,
        } => {
            use kokomc_core::serverlist as sl;
            let inst = find(&layout, &instance)?;
            match cmd {
                Some(ServerListCmd::Add { name, address }) => {
                    sl::add(&inst, &name, &address)?;
                    println!("added {name}");
                }
                Some(ServerListCmd::Remove { which }) => {
                    let e = sl::remove(&inst, &which)?;
                    println!("removed {} ({})", e.name, e.ip);
                }
                Some(ServerListCmd::Move { from, to }) => {
                    sl::move_to(&inst, from, to)?;
                    println!("moved");
                }
                None => {
                    let l = sl::list(&inst)?;
                    if json {
                        let v: Vec<_> = l
                            .iter()
                            .map(|e| serde_json::json!({"name": e.name, "address": e.ip}))
                            .collect();
                        println!("{}", serde_json::to_string_pretty(&v)?);
                    } else if l.is_empty() {
                        println!("{}", empty_servers_line(&instance));
                    } else {
                        for (i, e) in l.iter().enumerate() {
                            println!("{:>2}  {:<24} {}", i + 1, e.name, e.ip);
                        }
                    }
                }
            }
        }
        Cmd::BackupList {
            instance,
            world,
            json,
        } => {
            let inst = find(&layout, &instance)?;
            let bs = kokomc_core::worlds::list_backups(&inst, world.as_deref());
            if json {
                let v: Vec<_> = bs.iter().map(|b| serde_json::json!({"file": b.file, "world": b.world, "size_bytes": b.size_bytes, "created": b.created})).collect();
                println!("{}", serde_json::to_string_pretty(&v)?);
            } else if bs.is_empty() {
                println!("{}", empty_backups_line(&instance));
            } else {
                for b in bs {
                    println!(
                        "{:<40} {:>10}",
                        b.file,
                        kokomc_core::util::size(b.size_bytes)
                    );
                }
            }
        }
        Cmd::BackupInstance { instance } => {
            let inst = find(&layout, &instance)?;
            let out = kokomc_core::backup::backup_instance(&layout, &inst)?;
            println!("{}", out.display());
        }
        Cmd::BackupSettings => {
            let out = kokomc_core::backup::backup_settings(&layout)?;
            println!("{}", out.display());
        }
        Cmd::RestoreInstance { backup } => {
            let inst = kokomc_core::backup::restore_instance(&layout, &backup)?;
            println!("restored as {} ({})", inst.config.name, inst.id);
        }
        Cmd::RestoreSettings { backup } => {
            let kept = kokomc_core::backup::restore_settings(&layout, &backup)?;
            println!("settings restored. The previous file is {}", kept.display());
        }
        Cmd::Playtime => {
            let (secs, n) = kokomc_core::backup::total_play_time(&layout.instances());
            println!(
                "{secs} s over {}",
                kokomc_core::util::count(n, "instance", "instances")
            );
        }
        Cmd::Restore { instance, backup } => {
            let inst = find(&layout, &instance)?;
            let w = kokomc_core::worlds::restore_backup(&inst, &backup)?;
            println!("restored {w}. The previous copy, if any, was kept as {w}.before-restore-*");
        }
        Cmd::BackupAuto {
            instance,
            every_hours,
            keep,
        } => {
            let inst = find(&layout, &instance)?;
            let made = kokomc_core::worlds::auto_backup(&inst, every_hours * 3600, keep)?;
            if made.is_empty() {
                println!("nothing to back up");
            }
            for m in made {
                println!("saved {}", m.display());
            }
        }
        Cmd::BackupPrune {
            instance,
            world,
            keep,
        } => {
            let inst = find(&layout, &instance)?;
            let n = kokomc_core::worlds::prune_backups(&inst, &world, keep)?;
            println!(
                "deleted {}, kept the newest {keep}",
                kokomc_core::util::count(n, "old backup", "old backups")
            );
        }
        Cmd::Backup { instance, world } => {
            let inst = find(&layout, &instance)?;
            let out = kokomc_core::worlds::backup_world(&inst, &world)?;
            println!("saved {}", out.display());
        }
        Cmd::Screenshots { instance } => {
            let inst = find(&layout, &instance)?;
            let shots = kokomc_core::worlds::list_screenshots(&inst);
            if shots.is_empty() {
                println!("{}", empty_screenshots_line(&inst.config.name));
            }
            for s in shots {
                println!("{}", s.path.display());
            }
        }
        Cmd::Mods { cmd } => mods(&layout, &settings, cmd).await?,
        Cmd::Import {
            path,
            atl_api,
            atl_cdn,
            ..
        } if path
            .to_str()
            .is_some_and(|s| s.starts_with("atl:") || s.starts_with("atlauncher:")) =>
        {
            let (pack, version) = kokomc_core::atlauncher::parse_ref(path.to_str().unwrap_or(""))
                .ok_or("use atl:PACK, or atl:PACK:VERSION to pick a version")?;
            let done = kokomc_core::atlauncher::import(
                &downloader(&settings)?,
                &layout.instances(),
                atl_api.as_deref().unwrap_or(kokomc_core::atlauncher::API),
                atl_cdn.as_deref().unwrap_or(kokomc_core::atlauncher::CDN),
                &pack,
                version.as_deref(),
                Some(file_progress()),
            )
            .await?;
            let inst = done.inst;
            println!(
                "imported as {} ({} {})",
                inst.id,
                inst.config.mc_version,
                inst.config.loader.kind.label()
            );
            if let Some(w) = &done.warning {
                println!("{w}");
            }
            if done.deleted > 0 {
                println!(
                    "{}",
                    kokomc_core::util::count(done.deleted, "file", "files")
                        + " the pack said must not be there were removed"
                );
            }
            if !done.skipped.is_empty() {
                if done.skipped.len() == 1 {
                    println!(
                        "one file cannot be downloaded by a launcher, so it was not installed: {}",
                        done.skipped[0]
                    );
                } else {
                    println!(
                        "{} cannot be downloaded by a launcher, so they were not installed:",
                        kokomc_core::util::count(done.skipped.len(), "file", "files")
                    );
                    for p in done.skipped.iter().take(20) {
                        println!("  {p}");
                    }
                }
            }
        }
        Cmd::Import { path, solder, .. }
            if path.to_str().is_some_and(|s| s.starts_with("technic:")) =>
        {
            let (slug, build) = kokomc_core::technic::parse_ref(path.to_str().unwrap_or(""))
                .ok_or("use technic:PACK, or technic:PACK:BUILD to pick a build")?;
            let done = kokomc_core::technic::import(
                &downloader(&settings)?,
                &layout.instances(),
                solder.as_deref().unwrap_or(kokomc_core::technic::SOLDER),
                &slug,
                build.as_deref(),
                Some(file_progress()),
            )
            .await?;
            let inst = done.inst;
            println!(
                "imported as {} ({} {})",
                inst.id,
                inst.config.mc_version,
                inst.config.loader.kind.label()
            );
            if let Some(w) = &done.warning {
                println!("{w}");
            }
            if !done.no_url.is_empty() {
                let no_url = done.no_url;
                println!(
                    "{} {} no download URL and were not installed:",
                    kokomc_core::util::count(no_url.len(), "file", "files"),
                    if no_url.len() == 1 { "has" } else { "have" }
                );
                for p in no_url.iter().take(20) {
                    println!("  {p}");
                }
            }
        }
        Cmd::Import { path, .. } if path.to_str().is_some_and(|s| s.starts_with("ftb:")) => {
            let (id, ver) = kokomc_core::ftb::parse_ref(path.to_str().unwrap_or(""))
                .ok_or("use ftb:PACKID or ftb:PACKID:VERSIONID")?;
            let (inst, no_url) = kokomc_core::ftb::import(
                &downloader(&settings)?,
                &layout.instances(),
                id,
                ver,
                Some(file_progress()),
            )
            .await?;
            println!(
                "imported as {} ({} {})",
                inst.id,
                inst.config.mc_version,
                inst.config.loader.kind.label()
            );
            if !no_url.is_empty() {
                println!(
                    "{} {} no download URL and were not installed:",
                    kokomc_core::util::count(no_url.len(), "file", "files"),
                    if no_url.len() == 1 { "has" } else { "have" }
                );
                for p in no_url.iter().take(20) {
                    println!("  {p}");
                }
            }
        }
        Cmd::Import { path, .. } => {
            // Name the path: the bare "io: No such file or directory" did not say which one.
            if !path.exists() {
                return Err(format!(
                    "{} does not exist. Give a pack file (.mrpack or a CurseForge .zip), a Prism or MultiMC instance folder, an FTB id like ftb:96, or a Technic pack like technic:hexxit",
                    path.display()
                )
                .into());
            }
            let inst = if kokomc_core::mrpack::is_curseforge_pack(&path) {
                let cf = kokomc_core::curseforge::CurseForge::new(
                    downloader(&settings)?,
                    &settings.curseforge_key(),
                )?;
                cf.import_pack(&path, &layout.instances(), Some(file_progress()))
                    .await?
            } else if path.extension().is_some_and(|e| e == "mrpack") {
                kokomc_core::mrpack::import(
                    &path,
                    &layout.instances(),
                    &downloader(&settings)?,
                    Some(file_progress()),
                )
                .await?
            } else {
                let groups = path.parent().map(|p| p.join("instgroups.json"));
                kokomc_core::prism::import(&path, &layout.instances(), groups.as_deref())?
            };
            println!(
                "imported as {} ({} {})",
                inst.id,
                inst.config.mc_version,
                inst.config.loader.kind.label()
            );
        }
        Cmd::PackUpdate {
            instance,
            pack,
            apply,
            json,
        } => {
            let mut inst = find(&layout, &instance)?;
            let spec = match pack.to_str().and_then(kokomc_core::ftb::parse_ref) {
                Some((id, ver)) => {
                    kokomc_core::ftb::fetch(&downloader(&settings)?, id, ver)
                        .await?
                        .spec
                }
                None => kokomc_core::modpack::Spec::from_mrpack(&pack)?,
            };
            let plan = kokomc_core::modpack::plan(&inst, &spec)?;
            let mut backup = None;
            if apply {
                backup = Some(
                    kokomc_core::modpack::apply(
                        &mut inst,
                        &spec,
                        &plan,
                        &downloader(&settings)?,
                        None,
                    )
                    .await?,
                );
            }
            if json {
                println!(
                    "{}",
                    serde_json::json!({"plan": plan, "applied": apply, "backup": backup})
                );
            } else {
                println!("{} -> {}", plan.from_version, plan.to_version);
                for (label, list) in [
                    ("add", &plan.added),
                    ("update", &plan.changed),
                    ("remove", &plan.removed),
                ] {
                    for p in list {
                        println!("  {label} {p}");
                    }
                }
                for (p, why) in &plan.kept {
                    println!("  keep {p} ({why})");
                }
                println!(
                    "{} unchanged, {} of your own files untouched",
                    plan.unchanged,
                    plan.yours.len()
                );
                match backup {
                    Some(b) => {
                        println!("updated; undo with: kokomc pack-rollback {instance} --id {b}")
                    }
                    None => println!("dry run; add --apply to update"),
                }
            }
        }
        Cmd::PackRollback {
            instance,
            id,
            list,
            json,
        } => {
            let mut inst = find(&layout, &instance)?;
            if list {
                let all = kokomc_core::modpack::backups(&inst);
                if json {
                    println!("{}", serde_json::to_string(&all)?);
                } else if all.is_empty() {
                    println!("no pack updates to undo");
                }
                if !json {
                    for b in all {
                        println!("{}  {} -> {}", b.id, b.from_version, b.to_version);
                    }
                }
            } else {
                let b = kokomc_core::modpack::rollback(&mut inst, id.as_deref())?;
                if json {
                    println!("{}", serde_json::to_string(&b)?);
                } else {
                    println!("rolled back to {}", b.from_version);
                }
            }
        }
        Cmd::Setup {
            offline_name,
            import_all,
            done,
            json,
        } => {
            let mut steps: Vec<String> = Vec::new();
            if let Some(n) = offline_name {
                account_cmd(
                    &layout,
                    AccountCmd::AddOffline {
                        name: n.clone(),
                        json: false,
                    },
                )?;
                steps.push(format!("added local profile {n}"));
            }
            let found = kokomc_core::setup::detect();
            if import_all {
                for f in &found {
                    for d in &f.instances {
                        let groups = d.parent().map(|p| p.join("instgroups.json"));
                        match kokomc_core::prism::import(d, &layout.instances(), groups.as_deref())
                        {
                            Ok(i) => steps.push(format!("imported {}", i.id)),
                            Err(e) => steps.push(format!("could not import {}: {e}", d.display())),
                        }
                    }
                }
            }
            let mut s = Settings::load(&layout.settings_file()).unwrap_or_default();
            if done {
                s.setup_done = true;
                s.save(&layout.settings_file())?;
            }
            let accounts = kokomc_core::accounts::Accounts::load(&layout.accounts_file())
                .map(|a| a.accounts.len())
                .unwrap_or(0);
            let instances = kokomc_core::instance::Instance::list(&layout.instances()).len();
            if json {
                println!(
                    "{}",
                    serde_json::json!({"setup_done": s.setup_done, "accounts": accounts,
                    "instances": instances, "other_launchers": found, "did": steps,
                    "java": "found on this computer, or downloaded when a game needs it"})
                );
            } else {
                for st in &steps {
                    println!("{st}");
                }
                println!(
                    "setup done: {}, accounts: {accounts}, instances: {instances}",
                    s.setup_done
                );
                for f in &found {
                    println!(
                        "{}: {} in {}",
                        f.launcher,
                        kokomc_core::util::count(f.instances.len(), "instance", "instances"),
                        f.dir.display()
                    );
                }
                if found.is_empty() {
                    println!("no Prism or MultiMC instances found");
                } else if !import_all {
                    println!("import them with: kokomc setup --import-all");
                }
            }
        }
        Cmd::Export { name, out } => {
            let inst = find(&layout, &name)?;
            kokomc_core::mrpack::export(&inst, &out, "1.0.0")?;
            println!("wrote {}", out.display());
        }
        Cmd::Logs {
            instance,
            list,
            file,
            tail,
            level,
            grep,
            json,
        } => {
            let inst = find(&layout, &instance)?;
            let logs = kokomc_core::logs::list_logs(&inst);
            if list {
                if json {
                    let rows: Vec<_> = logs
                        .iter()
                        .enumerate()
                        .map(|(i, l)| serde_json::json!({"index": i, "name": l.name, "bytes": l.size_bytes, "modified": l.modified}))
                        .collect();
                    println!("{}", serde_json::to_string_pretty(&rows)?);
                } else {
                    for (i, l) in logs.iter().enumerate() {
                        println!("{i:<3} {:<28} {} bytes", l.name, l.size_bytes);
                    }
                }
                return Ok(());
            }
            let min =
                kokomc_core::logs::Level::parse(&level).ok_or("--level is info, warn or error")?;
            let l = logs
                .get(file)
                .ok_or("no such log file. Run kokomc logs <instance> --list")?;
            let text = kokomc_core::logs::read_log_tail(&l.path, 1 << 22, tail)?;
            let lines = kokomc_core::logs::filter_lines(&text, min, grep.as_deref());
            if json {
                println!("{}", serde_json::to_string_pretty(&lines)?);
            } else {
                for line in lines {
                    println!("{line}");
                }
            }
        }
        Cmd::Analyze { instance, json } => {
            let inst = find(&layout, &instance)?;
            let mut text = String::new();
            for l in kokomc_core::logs::list_logs(&inst).iter().take(1) {
                if let Ok(t) = kokomc_core::logs::read_log_tail(&l.path, 1 << 20, 4000) {
                    text.push_str(&t);
                }
            }
            let crash_dir = inst.game_dir().join("crash-reports");
            let mut reports: Vec<_> = std::fs::read_dir(crash_dir)
                .into_iter()
                .flatten()
                .flatten()
                .map(|e| e.path())
                .filter(|p| p.extension().is_some_and(|x| x == "txt"))
                .collect();
            reports.sort();
            if let Some(r) = reports.last() {
                if let Ok(t) = std::fs::read_to_string(r) {
                    text.push_str(&t);
                }
            }
            let findings = kokomc_core::crashes::analyze(&text);
            // The launch crate knows a few more causes (Wayland, missing libraries, full disk, ...).
            use kokomc_core::launch::crash::CrashKind as K;
            let extra: Vec<_> = kokomc_core::launch::crash::analyze(&text)
                .into_iter()
                .filter(|h| {
                    matches!(
                        h.kind,
                        K::WaylandWindow
                            | K::MissingNativeLibrary
                            | K::DiskFull
                            | K::CorruptFile
                            | K::PermissionDenied
                            | K::PortInUse
                            | K::OldOpenGl
                            | K::LoaderTooOld
                    )
                })
                .collect();
            if json {
                let mut rows: Vec<serde_json::Value> = findings
                    .iter()
                    .map(|f| serde_json::json!({"rule": f.rule, "fix": f.fix, "evidence": f.evidence}))
                    .collect();
                rows.extend(
                    extra
                        .iter()
                        .map(|h| serde_json::json!({"rule": h.title, "fix": h.advice})),
                );
                println!("{}", serde_json::to_string_pretty(&rows)?);
                return Ok(());
            }
            if findings.is_empty() && extra.is_empty() {
                println!("no known crash patterns in the newest logs");
            }
            for f in findings {
                println!("{}: {}", f.rule, f.fix);
                println!("   evidence: {}", f.evidence);
            }
            for h in extra {
                println!("{}: {}", h.title, h.advice);
            }
        }
        Cmd::Components { instance } => {
            let inst = find(&layout, &instance)?;
            let c = &inst.config;
            let row = |k: &str, v: String| println!("{k:<14} {v}");
            if inst.is_bedrock() {
                row("edition", "Bedrock".to_string());
                row(
                    "backend",
                    match kokomc_core::bedrock::detect(&layout.root) {
                        Some(b) => b.label(),
                        None => format!("not found ({})", kokomc_core::bedrock::INSTALL_HINT),
                    },
                );
                return Ok(());
            }
            row("minecraft", c.mc_version.clone());
            row(
                "loader",
                format!("{} {}", c.loader.kind.label(), c.loader.version),
            );
            row(
                "java",
                if c.java_path.is_empty() {
                    "picked automatically".to_string()
                } else {
                    c.java_path.clone()
                },
            );
            row(
                "memory mb",
                format!(
                    "{} .. {}",
                    c.min_mem_mb
                        .map(|m| m.to_string())
                        .unwrap_or_else(|| "default".into()),
                    c.max_mem_mb
                        .map(|m| m.to_string())
                        .unwrap_or_else(|| "default".into())
                ),
            );
            row("jvm args", c.jvm_args.len().to_string());
            if !c.pre_launch.is_empty() {
                row("pre-launch", c.pre_launch.clone());
            }
            if !c.wrapper.is_empty() {
                row("wrapper", c.wrapper.clone());
            }
            if !c.post_exit.is_empty() {
                row("post-exit", c.post_exit.clone());
            }
        }
        Cmd::CrashReport { instance, out } => {
            let inst = find(&layout, &instance)?;
            let home = std::env::var_os("HOME")
                .map(std::path::PathBuf::from)
                .unwrap_or_default();
            kokomc_core::export::crash_bundle(&inst, &out, &home)?;
            println!("wrote {} (tokens and home path redacted)", out.display());
        }
    }
    Ok(())
}

#[cfg(test)]
mod bytes_text_tests {
    #[test]
    fn bytes_read_against_their_total_in_one_unit() {
        assert_eq!(super::bytes_text(1_400_000, 2_097_152), "1.4 of 2.1 MB");
        assert_eq!(super::bytes_text(0, 2_000_000), "0.0 of 2 MB");
        assert_eq!(super::bytes_text(1536, 4096), "1.5 of 4.1 KB");
        assert_eq!(super::bytes_text(12, 40), "12 of 40 B");
    }
}

#[cfg(test)]
mod progress_line_tests {
    use super::*;

    #[test]
    fn a_finished_file_always_prints() {
        assert!(progress_line_is_due(true, false, 0, 0));
        assert!(progress_line_is_due(true, true, 0, 0));
    }

    #[test]
    fn a_quarter_of_a_megabyte_prints_before_the_clock_does() {
        assert!(progress_line_is_due(false, true, PROGRESS_STEP_BYTES, 0));
        assert!(!progress_line_is_due(
            false,
            true,
            PROGRESS_STEP_BYTES - 1,
            199
        ));
    }

    #[test]
    fn a_fifth_of_a_second_prints_before_a_quarter_megabyte_does() {
        assert!(progress_line_is_due(false, true, 4096, PROGRESS_STEP_MS));
        assert!(!progress_line_is_due(
            false,
            true,
            4096,
            PROGRESS_STEP_MS - 1
        ));
    }

    #[test]
    fn a_still_download_prints_nothing_however_long_it_waits() {
        assert!(!progress_line_is_due(false, true, 0, 60_000));
    }

    #[test]
    fn an_unknown_total_prints_no_bytes() {
        assert!(!progress_line_is_due(false, false, 5 * 1024 * 1024, 10_000));
    }
}

/// What a list prints when it has nothing in it. Silence is not an answer: on 0.1.167
/// server-list printed nothing at all for an instance with no servers.dat, which reads as a broken
/// command rather than an empty list, and backup-list did the same for an instance with no backups.
fn empty_servers_line(instance: &str) -> String {
    format!(
        "no servers yet in {instance}. Add one with: kokomc server-list {instance} add NAME ADDRESS"
    )
}

fn empty_backups_line(instance: &str) -> String {
    format!("no backups yet in {instance}. Make one with: kokomc backup-instance {instance}")
}

/// The screenshots list printed nothing at all for an instance with no screenshots folder - the same
/// silence server-list and backup-list had, and it reads the same way: a command that broke rather
/// than a list with nothing in it. Found on the 0.1.177 survey.
fn empty_screenshots_line(instance: &str) -> String {
    format!("no screenshots yet in {instance}. The game saves them when you press F2")
}

#[cfg(test)]
mod tests {
    use super::{empty_backups_line, empty_screenshots_line, empty_servers_line};

    #[test]
    fn an_empty_list_says_so_and_names_the_next_command() {
        let s = empty_servers_line("inlist");
        assert!(s.starts_with("no servers yet in inlist"), "{s}");
        assert!(
            s.contains("kokomc server-list inlist add"),
            "the next command is named: {s}"
        );
        let b = empty_backups_line("inlist");
        assert!(b.starts_with("no backups yet in inlist"), "{b}");
        assert!(
            b.contains("kokomc backup-instance inlist"),
            "the next command is named: {b}"
        );
        let s = empty_screenshots_line("inlist");
        assert!(s.starts_with("no screenshots yet in inlist"), "{s}");
        assert!(s.contains("F2"), "it says where screenshots come from: {s}");
    }
}

#[cfg(test)]
mod help_tests {

    /// The help has to promise what the command has. Two holes found on 0.1.170: lock --verify was
    /// the only flag on screen with no words, and bedrock-options said "list, set, unset" when it has
    /// no subcommands at all, so typing bedrock-options list x gave "unexpected argument". Written as
    /// a walk over the parser so the next command cannot arrive with the same hole: every flag must
    /// say what it does, and a summary that lists verbs after a colon must be listing subcommands
    /// that exist.
    /// The usage line names the program, not the file it was run from. clap takes the program name
    /// from argv[0] unless it is told otherwise, and a released asset is called kokomc-linux-x86_64
    /// or kokomc-0.1.171-linux-x86_64, so the first line of --help read as a leaked build artifact.
    /// This fails the moment the bin_name in command() is dropped.
    #[test]
    fn the_usage_line_names_the_program_not_the_file() {
        let cmd = super::command();
        assert_eq!(
            cmd.get_bin_name(),
            Some("kokomc"),
            "the command carries the program name"
        );
        let usage = cmd.clone().render_usage().to_string();
        assert!(usage.contains("kokomc"), "{usage}");
        assert!(!usage.contains("r01"), "{usage}");
    }

    #[test]
    fn the_help_promises_what_the_command_has() {
        fn walk(cmd: &clap::Command, path: &str, gaps: &mut Vec<String>) {
            for a in cmd.get_arguments() {
                let id = a.get_id().as_str();
                if id == "help" || id == "version" {
                    continue;
                }
                if let Some(long) = a.get_long() {
                    // A description has to say something: a hyphen, a space, or the flag name with
                    // its dashes stripped would satisfy a plain non-empty check and tell nobody
                    // anything, which is the same shape as a check that passes on an empty sample.
                    let said = a.get_help().map(|h| h.to_string()).unwrap_or_default();
                    let text = said.trim();
                    let rest: String = text
                        .trim_matches(|c: char| c == '-' || c == '<' || c == '>')
                        .chars()
                        .filter(|c| *c != '-' && !c.is_whitespace())
                        .collect();
                    let echo = rest.eq_ignore_ascii_case(&long.replace('-', ""));
                    if text.chars().count() < 4 || echo {
                        gaps.push(format!(
                            "{path}: --{long} says nothing about what it does ({text:?})"
                        ));
                    }
                } else if a.get_short().is_none() {
                    // A positional carries no flag name, so its help line is just its placeholder:
                    // `Arguments: <NAME>` with nothing beside it says nothing about what to put
                    // there. Found on 0.1.176 - export's <NAME> and <OUT> were both blank - and the
                    // walk below only ever looked at flags, so it could not see them.
                    let said = a.get_help().map(|h| h.to_string()).unwrap_or_default();
                    let text = said.trim().to_string();
                    let bare = text.chars().count() < 4
                        || text.eq_ignore_ascii_case(&id.replace(['-', '_'], ""));
                    if bare {
                        gaps.push(format!(
                            "{path}: the positional {id} says nothing about what to put there ({text:?})"
                        ));
                    }
                }
            }
            if let Some(about) = cmd.get_about() {
                let text = about.to_string();
                if let Some((_, tail)) = text.rsplit_once(':') {
                    let verbs: Vec<&str> = tail
                        .split(',')
                        .map(|v| v.trim().trim_end_matches('.'))
                        .filter(|v| !v.is_empty())
                        .collect();
                    let bare = verbs.len() >= 2
                        && verbs
                            .iter()
                            .all(|v| v.chars().all(|c| c.is_ascii_lowercase() || c == '-'));
                    if bare {
                        let names: Vec<String> = cmd
                            .get_subcommands()
                            .map(|s| s.get_name().to_string())
                            .collect();
                        for v in verbs {
                            if !names.iter().any(|n| n == v) {
                                gaps.push(format!(
                                    "{path}: the summary names {v} but there is no subcommand by that name"
                                ));
                            }
                        }
                    }
                }
            }
            for sub in cmd.get_subcommands() {
                let name = format!("{path} {}", sub.get_name());
                walk(sub, &name, gaps);
            }
        }
        let mut gaps = Vec::new();
        walk(&super::command(), "kokomc", &mut gaps);
        assert!(
            gaps.is_empty(),
            "the help promises what the command does not have:
{}",
            gaps.join(
                "
"
            )
        );
    }
}
