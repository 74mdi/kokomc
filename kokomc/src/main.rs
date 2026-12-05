//! `kokomc`: command line and window.

// On Windows a release build is a GUI-subsystem program: launching it never
// opens a console window (the user reported a terminal behind the app on
// Windows). Debug builds keep the console so logs stay visible while
// developing.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod gui;
mod markdown;
mod presence;

use clap::{CommandFactory, Parser, Subcommand};
use kokomc_core::accounts::{AccountRecord, Accounts, SecretStore};
use kokomc_core::auth::Auth;
use kokomc_core::download::Downloader;
use kokomc_core::install::Installer;
use kokomc_core::instance::{Instance, InstanceConfig, Loader, LoaderKind};
use kokomc_core::launch::{Account, Event};
use kokomc_core::platform::Keychain;
use kokomc_core::settings::Settings;
use kokomc_core::{launcher, Layout};
use std::path::PathBuf;
use std::sync::Arc;
use tokio::sync::mpsc;

const CREDITS: &str = "Koko Launcher by 7amdi (https://7amdi.is-a.dev), inspired by Prism Launcher.\nPrism Launcher is a project of the Prism Launcher Contributors (https://prismlauncher.org). Koko Launcher is not affiliated with it.\nMIT licensed.";

#[derive(Parser)]
#[command(name = "kokomc", version, about = "kokomc, a small and fast Minecraft launcher", long_version = concat!(env!("CARGO_PKG_VERSION"), "\nKoko Launcher by 7amdi (https://7amdi.is-a.dev), inspired by Prism Launcher."))]
struct Cli {
    /// Use this data directory instead of the default.
    #[arg(long, global = true)]
    data_dir: Option<PathBuf>,
    #[command(subcommand)]
    cmd: Option<Cmd>,
}

#[derive(Subcommand)]
enum ServerListCmd {
    /// Add a server.
    Add { name: String, address: String },
    /// Remove a server by position (from 1) or exact name.
    Remove { which: String },
    /// Move a server to another position.
    Move { from: usize, to: usize },
}

#[derive(Subcommand)]
enum SkinCmd {
    /// Show the active Microsoft account's skin and capes.
    Show {
        #[arg(long)]
        json: bool,
    },
    /// Upload a PNG skin (64x64 or 64x32). Variant is classic or slim.
    Set {
        png: PathBuf,
        #[arg(long, default_value = "classic")]
        variant: String,
    },
    /// Wear one of your capes by its id (see `kokomc skin show`), or take it off with --none.
    Cape {
        id: Option<String>,
        #[arg(long)]
        none: bool,
    },
}

#[derive(Subcommand)]
enum JvmPresetCmd {
    /// List the presets and their flags.
    List {
        #[arg(long)]
        json: bool,
    },
    /// Replace an instance's JVM arguments with a preset (`vanilla` clears them).
    Apply { instance: String, preset: String },
}

#[derive(Subcommand)]
enum JavaRuntimeCmd {
    /// Managed runtimes with size and which instances use them.
    List {
        #[arg(long)]
        json: bool,
    },
    /// Download a runtime: vendor is temurin, zulu or graalvm; the archive is checked against the vendor's SHA-256.
    Install { vendor: String, major: u32 },
    /// Delete a managed runtime by id (for example zulu-21).
    Remove {
        id: String,
        /// Delete it even though instances point at it.
        #[arg(long)]
        force: bool,
    },
    /// Make an instance use a managed runtime (or `auto`).
    Use { instance: String, id: String },
}

#[derive(Subcommand)]
enum BedrockPackCmd {
    /// List installed packs.
    List {
        instance: String,
        #[arg(long)]
        json: bool,
    },
    /// Install a .mcpack, .mcaddon or .zip.
    Install {
        instance: String,
        file: std::path::PathBuf,
    },
    /// Turn a pack on for a world (pack id or name).
    Enable {
        instance: String,
        world: String,
        pack: String,
    },
    /// Turn a pack off for a world.
    Disable {
        instance: String,
        world: String,
        pack: String,
    },
    /// Report duplicate packs, missing dependencies and worlds that use packs that are not installed.
    Check {
        instance: String,
        #[arg(long)]
        json: bool,
    },
}

#[derive(Subcommand)]
enum BedrockWorldCmd {
    /// List worlds with size and last played.
    List {
        instance: String,
        #[arg(long)]
        json: bool,
    },
    /// Back a world up into the instance's backups/bedrock folder.
    Backup { instance: String, world: String },
    /// Write a world as a .mcworld file.
    Export {
        instance: String,
        world: String,
        out: std::path::PathBuf,
    },
    /// Add a .mcworld file as a new world.
    Import {
        instance: String,
        file: std::path::PathBuf,
    },
    /// Copy a world.
    Duplicate { instance: String, world: String },
    /// Change the name the game shows.
    Rename {
        instance: String,
        world: String,
        name: String,
    },
    /// Delete a world. Needs --yes.
    Delete {
        instance: String,
        world: String,
        #[arg(long)]
        yes: bool,
    },
}

#[derive(Subcommand)]
#[allow(clippy::large_enum_variant)]
enum InstanceCmd {
    /// List instances. Filter by group or by text in the name, notes or group.
    List {
        #[arg(long)]
        group: Option<String>,
        #[arg(long)]
        search: Option<String>,
        #[arg(long)]
        json: bool,
    },
    /// Show one instance's settings.
    Show {
        instance: String,
        #[arg(long)]
        json: bool,
    },
    /// Copy an instance with its game folder. Playtime starts again at zero.
    Duplicate { instance: String, new_name: String },
    /// Change an instance's name. Its folder id stays the same.
    Rename { instance: String, new_name: String },
    /// Delete an instance and everything in it. Needs --yes.
    Delete {
        instance: String,
        #[arg(long)]
        yes: bool,
    },
    /// Change settings. Only the options you pass are changed. An empty value clears a text setting.
    Set {
        instance: String,
        #[arg(long)]
        group: Option<String>,
        #[arg(long)]
        notes: Option<String>,
        /// Path to a PNG or an icon name.
        #[arg(long)]
        icon: Option<String>,
        #[arg(long)]
        java: Option<String>,
        #[arg(long)]
        min_mem: Option<u32>,
        #[arg(long)]
        max_mem: Option<u32>,
        #[arg(long)]
        width: Option<u32>,
        #[arg(long)]
        height: Option<u32>,
        /// Extra JVM arguments as one string.
        #[arg(long, allow_hyphen_values = true)]
        jvm_args: Option<String>,
        #[arg(long)]
        wrapper: Option<String>,
        #[arg(long)]
        pre_launch: Option<String>,
        #[arg(long)]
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
        json: bool,
    },
    /// Write a desktop shortcut that starts the instance (Linux). Prints the path.
    Shortcut {
        instance: String,
        /// Write here instead of the applications folder.
        #[arg(long)]
        out: Option<PathBuf>,
    },
}

#[derive(Subcommand)]
enum AccountCmd {
    /// List accounts, offline and Microsoft side by side.
    List {
        #[arg(long)]
        json: bool,
    },
    /// Add an offline profile. No Microsoft account or network needed.
    /// Online-mode servers and Realms need a Microsoft account.
    AddOffline {
        /// Player name (3-16 letters, digits or _).
        name: String,
        #[arg(long)]
        json: bool,
    },
    /// Make an account the one that launches. Takes a name or uuid.
    Use {
        who: String,
        #[arg(long)]
        json: bool,
    },
    /// Rename an offline profile (its uuid follows the name).
    Rename {
        who: String,
        new_name: String,
        #[arg(long)]
        json: bool,
    },
    /// Remove an account (a Microsoft one also loses its saved sign-in).
    Remove {
        who: String,
        #[arg(long)]
        json: bool,
    },
}

#[derive(Subcommand)]
#[allow(clippy::large_enum_variant)]
enum Cmd {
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
        #[arg(long)]
        snapshots: bool,
    },
    /// Create an instance.
    Create {
        name: String,
        /// Minecraft version. Required unless --from is given.
        #[arg(long)]
        mc: Option<String>,
        #[arg(long)]
        loader: Option<String>,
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
        json: bool,
    },
    /// Choose which imported build a Bedrock instance runs, and where it keeps its data.
    BedrockUse {
        instance: String,
        /// Build id from `kokomc bedrock-games`.
        build: String,
        /// Keep worlds and settings in the instance (on) or in the shared mcpelauncher folder (off).
        #[arg(long)]
        isolated: Option<String>,
    },
    /// Delete an imported build (not the instances that used it).
    BedrockRemove { build: String },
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
    /// Add an offline profile (same as `account add-offline`).
    #[command(hide = true)]
    Offline {
        /// Player name (3-16 letters, digits or _).
        name: String,
    },
    /// List accounts (same as `account list`).
    #[command(hide = true)]
    Accounts,
    /// Skin and cape for the active Microsoft account. Offline profiles have none.
    Skin {
        #[command(subcommand)]
        cmd: SkinCmd,
    },
    /// One-click optimized profile: install the performance mods (Sodium, Lithium, ...) for an instance.
    Optimize {
        instance: String,
        /// Show what would be installed, change nothing.
        #[arg(long)]
        dry_run: bool,
        /// Also set a JVM preset (for example balanced).
        #[arg(long)]
        jvm_preset: Option<String>,
        #[arg(long)]
        json: bool,
    },
    /// Show or edit the list the optimized profile installs for a loader.
    OptimizeList {
        /// fabric, quilt, forge or neoforge
        loader: String,
        #[arg(long)]
        add: Vec<String>,
        #[arg(long)]
        remove: Vec<String>,
        #[arg(long)]
        reset: bool,
        #[arg(long)]
        json: bool,
    },
    /// Bedrock game options (options.txt keys written before each start): list, set, unset.
    BedrockOptions {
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
    /// Offline profiles and Microsoft accounts: list, add, switch, rename, remove.
    Account {
        #[command(subcommand)]
        cmd: AccountCmd,
    },
    /// Install what is missing and start an instance.
    Launch {
        name: String,
        /// Join this server on start: an address, or a name or position from `kokomc server-list`.
        #[arg(long)]
        server: Option<String>,
        /// Open this world on start (the saves folder name, Minecraft 1.20 and later).
        #[arg(long)]
        world: Option<String>,
        /// Do everything except start the game, and print the final command line (token hidden), the
        /// environment and any warnings. Downloads what is missing, like a real launch.
        #[arg(long)]
        print_command: bool,
        #[arg(long)]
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
        json: bool,
    },
    /// Check GitHub for a newer release of kokomc Launcher itself. Add --apply to install it (Linux only).
    Update {
        #[arg(long)]
        apply: bool,
    },
    /// Print a shell completion script: bash, zsh, fish, elvish or powershell.
    Completions { shell: clap_complete::Shell },
    /// Run a local game server (vanilla, Paper or Fabric) in <data>/servers, with optional Geyser for Bedrock players.
    LocalServer {
        #[command(subcommand)]
        cmd: LocalServerCmd,
    },
    /// Share a log on mclo.gs, only when you say so. Shows the redacted text first; --yes uploads it.
    LogsShare {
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
        json: bool,
    },
    /// Pin the exact mod files of an instance to kokomc.lock.json, or check the folder against it.
    Lock {
        instance: String,
        #[arg(long)]
        verify: bool,
    },
    /// Copy selected options.txt keys (default: keybinds, resource packs, video basics) between instances. Backs up the target.
    SyncOptions {
        from: String,
        to: String,
        keys: Vec<String>,
    },
    /// Check a server.
    Ping { address: String },
    /// List the worlds in an instance.
    Worlds {
        instance: String,
        #[arg(long)]
        json: bool,
    },
    /// Edit the multiplayer list (servers.dat): list, add, remove, move.
    ServerList {
        instance: String,
        #[command(subcommand)]
        cmd: Option<ServerListCmd>,
        #[arg(long)]
        json: bool,
    },
    /// List world backups, newest first.
    BackupList {
        instance: String,
        world: Option<String>,
        #[arg(long)]
        json: bool,
    },
    /// Restore a backup by file name. The current world is moved aside, never deleted.
    Restore { instance: String, backup: String },
    /// Back up every changed world that has no backup newer than --every-hours; for cron or a timer.
    BackupAuto {
        instance: String,
        #[arg(long, default_value_t = 6)]
        every_hours: u64,
        #[arg(long, default_value_t = 5)]
        keep: usize,
    },
    /// Delete all but the newest N backups of a world.
    BackupPrune {
        instance: String,
        world: String,
        #[arg(long, default_value_t = 5)]
        keep: usize,
    },
    /// Zip a world into the instance's backups folder.
    Backup { instance: String, world: String },
    /// List an instance's screenshots, newest first.
    Screenshots { instance: String },
    /// Mods in an instance.
    Mods {
        #[command(subcommand)]
        cmd: ModsCmd,
    },
    /// List reclaimable disk space. Add --apply to delete it.
    Clean {
        #[arg(long)]
        apply: bool,
    },
    /// Show every URL the launcher has contacted, newest last.
    Activity {
        #[arg(long, default_value = "20")]
        lines: usize,
    },
    /// Handle a koko:// link, as registered with the desktop.
    Uri { url: String },
    /// Import a Prism or MultiMC instance folder, a .mrpack, or a CurseForge pack zip.
    Import { path: PathBuf },
    /// Update a pack instance from a newer .mrpack, or ftb:PACKID[:VERSIONID]: show the diff, keep your changes. Add --apply to do it.
    PackUpdate {
        instance: String,
        pack: PathBuf,
        #[arg(long)]
        apply: bool,
        #[arg(long)]
        json: bool,
    },
    /// Undo the last pack update of an instance (or the one named by --id), or list them with --list.
    PackRollback {
        instance: String,
        #[arg(long)]
        id: Option<String>,
        #[arg(long)]
        list: bool,
        #[arg(long)]
        json: bool,
    },
    /// First-run setup: show what is set up and what other launchers can be imported. Flags do the steps.
    Setup {
        /// Add an offline profile with this name.
        #[arg(long)]
        offline_name: Option<String>,
        /// Import every instance found in Prism or MultiMC.
        #[arg(long)]
        import_all: bool,
        /// Mark setup as finished.
        #[arg(long)]
        done: bool,
        #[arg(long)]
        json: bool,
    },
    /// Export an instance as a .mrpack.
    Export { name: String, out: PathBuf },
    /// Zip logs, crash reports and the config into a shareable bundle, with secrets and your home path removed.
    CrashReport { instance: String, out: PathBuf },
    /// Show what an instance is made of: Minecraft, loader, Java, memory and hooks.
    Components { instance: String },
    /// Read an instance's game logs: list files, or show one filtered by level and text.
    Logs {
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
        json: bool,
    },
    /// Scan the newest log and crash report for known problems and how to fix them.
    Analyze {
        instance: String,
        #[arg(long)]
        json: bool,
    },
}

#[derive(Subcommand)]
enum ModsCmd {
    List {
        instance: String,
        #[arg(long)]
        json: bool,
    },
    /// Turn a mod on. Matches by file name or mod id. Renames x.jar.disabled to x.jar.
    Enable { instance: String, which: String },
    /// Turn a mod off without deleting it (x.jar becomes x.jar.disabled).
    Disable { instance: String, which: String },
    /// Check each jar against Modrinth by hash. A jar Modrinth does not know is not necessarily bad: it may come from elsewhere or be edited.
    Verify {
        instance: String,
        #[arg(long)]
        json: bool,
    },
    /// Print the installed mods as plain text, one per line, for sharing.
    ExportList {
        instance: String,
        #[arg(long)]
        json: bool,
    },
    /// Check declared dependencies: required mods that are missing, and mods another mod says it cannot run with. Fabric metadata only.
    Deps {
        instance: String,
        #[arg(long)]
        json: bool,
    },
    Search {
        query: String,
        #[arg(long)]
        mc: Option<String>,
        #[arg(long)]
        loader: Option<String>,
        /// What to look for: mod (default), resourcepack, shader or modpack.
        #[arg(long, default_value = "mod")]
        kind: String,
        #[arg(long)]
        json: bool,
    },
    /// Show one Modrinth project: the short description and the long readme body (markdown).
    Info {
        project: String,
        #[arg(long)]
        json: bool,
    },
    /// Install a Modrinth modpack as a NEW instance (downloads the .mrpack and imports it).
    PackInstall { project: String },
    /// Install one or more Modrinth projects and the libraries they need. Required dependencies come from each version's declared metadata.
    Add {
        instance: String,
        #[arg(required = true, num_args = 1..)]
        projects: Vec<String>,
        /// What is being installed: mod (default, needs a mod loader), resourcepack or shader (no loader needed).
        #[arg(long, default_value = "mod")]
        kind: String,
    },
    /// Show which Modrinth mods have newer versions. Add --apply to update (a snapshot is taken first).
    Update {
        instance: String,
        #[arg(long)]
        apply: bool,
    },
    /// Put the mods folder back to the newest snapshot.
    Undo { instance: String },
    /// Bisect mods to find which jar breaks a launch.
    Bisect {
        #[command(subcommand)]
        cmd: BisectCmd,
    },
    /// Search CurseForge (needs an API key, see `kokomc --help`).
    CfSearch {
        query: String,
        #[arg(long)]
        mc: Option<String>,
        #[arg(long)]
        loader: Option<String>,
    },
    /// Install a CurseForge mod by its numeric id, with its required dependencies.
    CfAdd { instance: String, mod_id: u64 },
    /// Named mod sets: save the enabled mods under a name and switch between them.
    Loadouts {
        instance: String,
        #[command(subcommand)]
        cmd: LoadoutCmd,
    },
}

#[derive(Subcommand)]
enum LocalServerCmd {
    /// Download the server jar into <data>/servers/<name>. Kind: vanilla, paper or fabric.
    Setup {
        name: String,
        #[arg(long, default_value = "vanilla")]
        kind: String,
        #[arg(long)]
        mc: String,
        /// Say you accept the Minecraft EULA (https://aka.ms/MinecraftEULA). kokomc never does this for you.
        #[arg(long)]
        accept_eula: bool,
    },
    /// Start the server in this terminal. Press Ctrl+C or type `stop` to end it.
    Run {
        name: String,
        #[arg(long, default_value_t = 2048)]
        memory: u32,
    },
    /// Add Geyser and Floodgate to a Paper server so Bedrock players can join it.
    Geyser { name: String },
    /// List set-up local servers.
    List,
}

#[derive(Subcommand)]
enum LoadoutCmd {
    /// Remember which mods are currently enabled under a name.
    Save { name: String },
    /// Switch the mods folder to a saved loadout.
    Apply { name: String },
    /// List saved loadouts.
    List,
    /// Delete a saved loadout.
    Delete { name: String },
}

#[derive(Subcommand)]
enum BisectCmd {
    /// Disable half the mods; launch the game and report good or bad.
    Start { instance: String },
    /// The last launch worked: the culprit is among the disabled half.
    Good { instance: String },
    /// The last launch still failed: the culprit is among the enabled half.
    Bad { instance: String },
    /// Re-enable every mod and forget the bisection.
    Stop { instance: String },
}

type R<T> = Result<T, Box<dyn std::error::Error>>;

fn loader_kind(s: &str) -> R<LoaderKind> {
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

fn find(layout: &Layout, name: &str) -> R<Instance> {
    let all: Vec<Instance> = Instance::list(&layout.instances())
        .into_iter()
        .flatten()
        .collect();
    all.into_iter()
        .find(|i| i.id == name || i.config.name == name)
        .ok_or_else(|| format!("no instance named {name}").into())
}

fn downloader(settings: &Settings) -> R<Downloader> {
    Ok(Downloader::new(
        settings.download_concurrency,
        concat!(
            "kokomc/",
            env!("CARGO_PKG_VERSION"),
            " (https://github.com/74mdi/kokomc)"
        ),
    )?)
}

/// Windows only: a GUI-subsystem binary has no console, so CLI use would
/// print into the void. When started with arguments, borrow the caller's
/// terminal. This is the one allowed unsafe in this crate: AttachConsole is
/// only available as an FFI call, the crate lints deny unsafe by default,
/// and a raw extern avoids a new dependency for one API call.
#[cfg(windows)]
#[allow(unsafe_code)]
fn attach_parent_console_for_cli() {
    if std::env::args_os().len() > 1 {
        extern "C" {
            fn AttachConsole(pid: u32) -> i32;
        }
        unsafe { AttachConsole(u32::MAX) }; // ATTACH_PARENT_PROCESS
    }
}

#[tokio::main]
async fn main() {
    // A GUI-subsystem binary has no console. When it is run from a terminal
    // with arguments (CLI mode), borrow that terminal so output stays
    // readable; with no arguments (GUI launch) nothing opens.
    #[cfg(windows)]
    attach_parent_console_for_cli();
    // `kokomc ... | head` closes stdout early; leave quietly instead of printing a panic.
    let default_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let msg = info.to_string();
        if msg.contains("Broken pipe") {
            std::process::exit(0);
        }
        // A GUI panic has no console to print to, so it must land in a file
        // the user can find and send back.
        let dir = std::env::var("KOKOMC_DATA_DIR")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|_| kokomc_core::platform::data_dir())
            .join("logs");
        let _ = std::fs::create_dir_all(&dir);
        let when = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        if let Ok(mut f) = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(dir.join("panics.log"))
        {
            use std::io::Write;
            let _ = writeln!(f, "[{when}] {msg}");
        }
        default_hook(info);
    }));
    if std::env::args().nth(1).as_deref() == Some("--credits") {
        println!("{CREDITS}");
        return;
    }
    let cli = Cli::parse();
    if let Err(e) = run(cli).await {
        eprintln!("error: {e}");
        std::process::exit(1);
    }
}

async fn run(cli: Cli) -> R<()> {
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
                        "{:>10.1} MB  {}  ({})",
                        c.bytes as f64 / 1e6,
                        c.path.display(),
                        c.why
                    );
                }
                if apply {
                    let freed = kokomc_core::clean::apply(&list)?;
                    println!("freed {:.1} MB", freed as f64 / 1e6);
                } else {
                    println!(
                        "{:.1} MB can go. Run with --apply to delete.",
                        total as f64 / 1e6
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
        Cmd::Update { apply } => {
            let dl = downloader(&settings)?;
            // Test hook: pretend to run an older version.
            let current = std::env::var("KOKO_UPDATE_CURRENT")
                .unwrap_or_else(|_| env!("CARGO_PKG_VERSION").to_string());
            if apply {
                let msg = kokomc_core::update::apply(&dl, &current).await?;
                println!("{msg}");
            } else {
                let r = kokomc_core::update::check(&dl, &current).await?;
                if r.newer {
                    println!("new release {} available: {}", r.tag, r.url);
                } else {
                    println!("up to date ({})", env!("CARGO_PKG_VERSION"));
                }
            }
        }
        Cmd::Completions { shell } => {
            clap_complete::generate(shell, &mut Cli::command(), "kokomc", &mut std::io::stdout());
        }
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
                    "pinned {} ({} mods)",
                    kokomc_core::lockfile::path(&inst).display(),
                    n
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
                "{} lines, {n} private item(s) removed (paths, tokens, e-mails, public IPs).",
                text.lines().count()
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
            println!(
                "Open {} and enter the code {}",
                code.verification_uri, code.user_code
            );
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
            launch(
                &layout,
                &settings,
                &name,
                server,
                world,
                print_command,
                json,
            )
            .await?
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
                let v: Vec<_> = ws.iter().map(|w| serde_json::json!({"folder": w.folder, "size_bytes": w.size_bytes, "modified": w.modified})).collect();
                println!("{}", serde_json::to_string_pretty(&v)?);
            } else {
                for w in ws {
                    println!("{:<32} {:>8.1} MB", w.folder, w.size_bytes as f64 / 1e6);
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
            } else {
                for b in bs {
                    println!("{:<40} {:>8.1} MB", b.file, b.size_bytes as f64 / 1e6);
                }
            }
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
            println!("deleted {n} old backup(s), kept the newest {keep}");
        }
        Cmd::Backup { instance, world } => {
            let inst = find(&layout, &instance)?;
            let out = kokomc_core::worlds::backup_world(&inst, &world)?;
            println!("saved {}", out.display());
        }
        Cmd::Screenshots { instance } => {
            let inst = find(&layout, &instance)?;
            for s in kokomc_core::worlds::list_screenshots(&inst) {
                println!("{}", s.path.display());
            }
        }
        Cmd::Mods { cmd } => mods(&layout, &settings, cmd).await?,
        Cmd::Import { path } if path.to_str().is_some_and(|s| s.starts_with("ftb:")) => {
            let (id, ver) = kokomc_core::ftb::parse_ref(path.to_str().unwrap_or(""))
                .ok_or("use ftb:PACKID or ftb:PACKID:VERSIONID")?;
            let (inst, no_url) = kokomc_core::ftb::import(
                &downloader(&settings)?,
                &layout.instances(),
                id,
                ver,
                None,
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
                    "{} files have no download URL and were not installed:",
                    no_url.len()
                );
                for p in no_url.iter().take(20) {
                    println!("  {p}");
                }
            }
        }
        Cmd::Import { path } => {
            let inst = if kokomc_core::mrpack::is_curseforge_pack(&path) {
                let cf = kokomc_core::curseforge::CurseForge::new(
                    downloader(&settings)?,
                    &settings.curseforge_key(),
                )?;
                cf.import_pack(&path, &layout.instances(), None).await?
            } else if path.extension().is_some_and(|e| e == "mrpack") {
                kokomc_core::mrpack::import(
                    &path,
                    &layout.instances(),
                    &downloader(&settings)?,
                    None,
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
                steps.push(format!("added offline profile {n}"));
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
                        "{}: {} instances in {}",
                        f.launcher,
                        f.instances.len(),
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

async fn mods(layout: &Layout, settings: &Settings, cmd: ModsCmd) -> R<()> {
    if !settings.allows_network(kokomc_core::settings::NetPurpose::ModApis)
        && !matches!(
            cmd,
            ModsCmd::List { .. }
                | ModsCmd::Enable { .. }
                | ModsCmd::Disable { .. }
                | ModsCmd::ExportList { .. }
        )
    {
        return Err("mod APIs are switched off in settings".into());
    }
    match cmd {
        ModsCmd::Update { instance, apply } => {
            let inst = find(layout, &instance)?;
            let dl = downloader(settings)?;
            let mr = kokomc_core::modrinth::Modrinth::new(dl.clone());
            let ups = kokomc_core::modupdate::plan(&inst, &mr).await?;
            if ups.is_empty() {
                println!("everything is up to date");
            }
            for u in &ups {
                println!("{}  ->  {} ({})", u.old_name, u.new.filename, u.new_version);
            }
            if apply && !ups.is_empty() {
                let snap = kokomc_core::modupdate::apply(&inst, &dl, &ups).await?;
                println!(
                    "updated {}. Undo with: kokomc mods undo {instance} (snapshot {})",
                    ups.len(),
                    snap.display()
                );
            } else if !ups.is_empty() {
                println!("dry run, nothing changed. Run again with --apply.");
            }
        }
        ModsCmd::Bisect { cmd } => {
            fn report(out: kokomc_core::bisect::Outcome) {
                match out {
                    kokomc_core::bisect::Outcome::Launched {
                        round,
                        suspects,
                        enabled,
                    } => println!(
                        "round {round}: {suspects} suspects, {enabled} enabled. Launch the game, then run `kokomc mods bisect good` or `bad`."
                    ),
                    kokomc_core::bisect::Outcome::Found(name) => println!(
                        "the culprit is {name}. Fix or remove it, then run `kokomc mods bisect stop`."
                    ),
                }
            }
            match cmd {
                BisectCmd::Start { instance } => report(kokomc_core::bisect::Bisect::start(
                    &find(layout, &instance)?,
                )?),
                BisectCmd::Good { instance } => report(kokomc_core::bisect::Bisect::good(&find(
                    layout, &instance,
                )?)?),
                BisectCmd::Bad { instance } => {
                    report(kokomc_core::bisect::Bisect::bad(&find(layout, &instance)?)?)
                }
                BisectCmd::Stop { instance } => {
                    kokomc_core::bisect::Bisect::stop(&find(layout, &instance)?)?;
                    println!("bisection stopped, all mods re-enabled");
                }
            }
        }
        ModsCmd::Undo { instance } => {
            let inst = find(layout, &instance)?;
            let Some(snap) = kokomc_core::modupdate::latest_snapshot(&inst) else {
                return Err("no snapshot to restore".into());
            };
            let n = kokomc_core::modupdate::restore(&inst, &snap)?;
            println!("restored {n} files from {}", snap.display());
        }
        ModsCmd::CfSearch { query, mc, loader } => {
            let cf = kokomc_core::curseforge::CurseForge::new(
                downloader(settings)?,
                &settings.curseforge_key(),
            )?;
            let kind = match loader {
                Some(l) => loader_kind(&l)?,
                None => LoaderKind::Vanilla,
            };
            for m in cf.search(&query, kind, mc.as_deref()).await? {
                println!(
                    "{:<10} {:<28} {:>10.0} downloads  {}",
                    m.id, m.name, m.download_count, m.summary
                );
            }
        }
        ModsCmd::CfAdd { instance, mod_id } => {
            let inst = find(layout, &instance)?;
            if inst.config.loader.kind == LoaderKind::Vanilla {
                return Err("this instance has no mod loader".into());
            }
            let dl = downloader(settings)?;
            let cf =
                kokomc_core::curseforge::CurseForge::new(dl.clone(), &settings.curseforge_key())?;
            let plan = cf
                .plan_install(
                    mod_id,
                    inst.config.loader.kind,
                    &inst.config.mc_version,
                    &Default::default(),
                )
                .await?;
            let jobs = plan
                .iter()
                .map(|p| kokomc_core::curseforge::job_for(p, &inst.mods_dir()))
                .collect();
            dl.run(jobs, None).await?;
            for p in plan {
                println!(
                    "installed {}{}",
                    p.filename,
                    if p.is_dependency {
                        " (needed by it)"
                    } else {
                        ""
                    }
                );
            }
        }
        ModsCmd::Loadouts { instance, cmd } => {
            let inst = find(layout, &instance)?;
            match cmd {
                LoadoutCmd::Save { name } => {
                    let n = kokomc_core::loadouts::save(&inst, &name)?;
                    println!("saved loadout {name} ({n} mods)");
                }
                LoadoutCmd::Apply { name } => {
                    let n = kokomc_core::loadouts::apply(&inst, &name)?;
                    println!("applied loadout {name} ({n} mods changed)");
                }
                LoadoutCmd::List => {
                    for name in kokomc_core::loadouts::list(&inst) {
                        println!("{name}");
                    }
                }
                LoadoutCmd::Delete { name } => {
                    if kokomc_core::loadouts::delete(&inst, &name)? {
                        println!("deleted loadout {name}");
                    } else {
                        return Err(format!("no loadout named {name}").into());
                    }
                }
            }
        }
        ModsCmd::List { instance, json } => {
            let inst = find(layout, &instance)?;
            let list = kokomc_core::mods::list(&inst.mods_dir());
            if json {
                let rows: Vec<_> = list
                    .iter()
                    .map(|m| serde_json::json!({"file": m.file_name, "enabled": m.enabled, "id": m.meta.id, "name": m.meta.name, "version": m.meta.version, "loader": m.meta.loader, "side": m.meta.side}))
                    .collect();
                println!("{}", serde_json::to_string_pretty(&rows)?);
                return Ok(());
            }
            for m in &list {
                let side = match m.meta.side.as_str() {
                    "client" | "server" => format!(" ({})", m.meta.side),
                    _ => String::new(),
                };
                println!(
                    "{} {:<40} {:<24} {}{}",
                    if m.enabled { "on " } else { "off" },
                    m.file_name,
                    m.meta.id,
                    m.meta.version,
                    side
                );
            }
            for (id, files) in kokomc_core::mods::duplicates(&list) {
                eprintln!("duplicate mod {id}: {}", files.join(", "));
            }
        }
        ModsCmd::Enable { instance, which } => toggle_mod(layout, &instance, &which, true)?,
        ModsCmd::Disable { instance, which } => toggle_mod(layout, &instance, &which, false)?,
        ModsCmd::Verify { instance, json } => {
            let inst = find(layout, &instance)?;
            let list = kokomc_core::mods::list(&inst.mods_dir());
            let mut hashes = Vec::new();
            for m in &list {
                hashes.push(kokomc_core::modupdate::sha1_of(&m.path)?);
            }
            let mr = kokomc_core::modrinth::Modrinth::new(downloader(settings)?);
            let known = mr.identify(&hashes).await?;
            let rows: Vec<_> = list
                .iter()
                .zip(&hashes)
                .map(|(m, h)| match known.get(h) {
                    Some(v) => serde_json::json!({"file": m.file_name, "status": "published", "project": v.project_id, "version": v.version_number}),
                    None => serde_json::json!({"file": m.file_name, "status": "unknown"}),
                })
                .collect();
            if json {
                println!("{}", serde_json::to_string_pretty(&rows)?);
            } else {
                for r in &rows {
                    println!(
                        "{:<10} {}",
                        r["status"].as_str().unwrap_or(""),
                        r["file"].as_str().unwrap_or("")
                    );
                }
                let unknown = rows.iter().filter(|r| r["status"] == "unknown").count();
                println!(
                    "{} of {} jars match a file published on Modrinth",
                    rows.len() - unknown,
                    rows.len()
                );
            }
        }
        ModsCmd::ExportList { instance, json } => {
            let inst = find(layout, &instance)?;
            let list = kokomc_core::mods::list(&inst.mods_dir());
            let lines: Vec<String> = list
                .iter()
                .filter(|m| m.enabled)
                .map(|m| {
                    let name = if m.meta.name.is_empty() {
                        &m.meta.id
                    } else {
                        &m.meta.name
                    };
                    if m.meta.version.is_empty() {
                        format!("{name} ({})", m.file_name)
                    } else {
                        format!("{name} {} ({})", m.meta.version, m.file_name)
                    }
                })
                .collect();
            if json {
                println!("{}", serde_json::to_string_pretty(&lines)?);
            } else {
                for l in lines {
                    println!("{l}");
                }
            }
        }
        ModsCmd::Deps { instance, json } => {
            use kokomc_core::mods::DepIssue;
            let inst = find(layout, &instance)?;
            let list = kokomc_core::mods::list(&inst.mods_dir());
            let issues = kokomc_core::mods::deps_check(&list);
            if json {
                let rows: Vec<_> = issues
                    .iter()
                    .map(|i| match i {
                        DepIssue::Missing { by, id, range } => {
                            serde_json::json!({"kind": "missing", "by": by, "id": id, "range": range})
                        }
                        DepIssue::Conflict { by, id, file } => {
                            serde_json::json!({"kind": "conflict", "by": by, "id": id, "file": file})
                        }
                    })
                    .collect();
                println!("{}", serde_json::to_string_pretty(&rows)?);
            } else if issues.is_empty() {
                println!("every declared dependency is satisfied");
            } else {
                for i in &issues {
                    match i {
                        DepIssue::Missing { by, id, range } => {
                            println!("missing  {by} needs {id} ({range}), which is not installed")
                        }
                        DepIssue::Conflict { by, id, file } => {
                            println!("conflict {by} cannot run with {id} ({file})")
                        }
                    }
                }
            }
        }
        ModsCmd::Search {
            query,
            mc,
            loader,
            kind,
            json,
        } => {
            if !["mod", "resourcepack", "shader", "modpack"].contains(&kind.as_str()) {
                return Err(
                    format!("unknown kind {kind}: mod, resourcepack, shader or modpack").into(),
                );
            }
            let m = kokomc_core::modrinth::Modrinth::new(downloader(settings)?);
            // Only mods filter by loader; other content has no loader builds.
            let lf = if kind == "mod" {
                loader.as_deref()
            } else {
                None
            };
            let r = m.search(&query, &kind, lf, mc.as_deref(), 0, 10).await?;
            if json {
                println!(
                    "{}",
                    serde_json::to_string(&r.hits).map_err(|e| e.to_string())?
                );
            } else {
                for h in r.hits {
                    println!(
                        "{:<24} {:<28} {:>10} downloads  {}",
                        h.slug, h.title, h.downloads, h.description
                    );
                }
            }
        }
        ModsCmd::PackInstall { project } => {
            let dl = downloader(settings)?;
            let m = kokomc_core::modrinth::Modrinth::new(dl.clone());
            let p = m.plan_file(&project).await?;
            let tmp = std::env::temp_dir().join(format!("kokomc-pack-{}", p.version_id));
            std::fs::create_dir_all(&tmp)?;
            eprintln!("downloading {}", p.filename);
            dl.run(vec![p.job(&tmp)], None).await?;
            let inst =
                kokomc_core::mrpack::import(&tmp.join(&p.filename), &layout.instances(), &dl, None)
                    .await?;
            println!(
                "imported as {} ({} {})",
                inst.id,
                inst.config.mc_version,
                inst.config.loader.kind.label()
            );
        }
        ModsCmd::Info { project, json } => {
            let m = kokomc_core::modrinth::Modrinth::new(downloader(settings)?);
            let p = m.project(&project).await?;
            if json {
                println!("{}", serde_json::to_string(&p).map_err(|e| e.to_string())?);
            } else {
                println!("{} - {}", p.title, p.description);
                println!("{} downloads, {} followers", p.downloads, p.followers);
                println!();
                println!("{}", p.body);
            }
        }
        ModsCmd::Add {
            instance,
            projects,
            kind,
        } => add_modrinth(layout, settings, &instance, &projects, &kind).await?,
    }
    Ok(())
}

async fn add_modrinth(
    layout: &Layout,
    settings: &Settings,
    instance: &str,
    projects: &[String],
    kind: &str,
) -> R<()> {
    let inst = find(layout, instance)?;
    // Mods need a loader and land in mods/. Resource packs and shaders need
    // no loader and land in their own game-dir folders.
    let (loader, target) = match kind {
        "mod" => (
            Some(match inst.config.loader.kind {
                LoaderKind::Vanilla => return Err("this instance has no mod loader".into()),
                k => k.modrinth_slug(),
            }),
            inst.mods_dir(),
        ),
        "resourcepack" => (None, inst.game_dir().join("resourcepacks")),
        "shader" => (None, inst.game_dir().join("shaderpacks")),
        other => {
            return Err(format!("unknown kind {other}: mod, resourcepack or shader").into());
        }
    };
    std::fs::create_dir_all(&target)?;
    let dl = downloader(settings)?;
    let m = kokomc_core::modrinth::Modrinth::new(dl.clone());
    let mut have: std::collections::BTreeSet<String> = Default::default();
    for project in projects {
        let plan = match &loader {
            Some(l) => {
                m.plan_install(project, l, &inst.config.mc_version, &have)
                    .await?
            }
            None => {
                m.plan_content(project, &inst.config.mc_version, &have)
                    .await?
            }
        };
        let mut jobs = Vec::new();
        let mut skipped = Vec::new();
        for p in &plan {
            if target.join(&p.filename).is_file() {
                skipped.push(p.filename.clone());
            } else {
                jobs.push(p.job(&target));
            }
        }
        dl.run(jobs, None).await?;
        for p in &plan {
            have.insert(p.project_id.clone());
            if skipped.contains(&p.filename) {
                println!("already there {}", p.filename);
            } else {
                println!(
                    "installed {}{}",
                    p.filename,
                    if p.is_dependency {
                        " (required library)"
                    } else {
                        ""
                    }
                );
            }
        }
    }
    // Some mods only declare Fabric API in their jar, not on Modrinth. Read the installed jars
    // and fetch what they say they need, a few rounds deep. Mods only.
    let mod_loader = loader.clone().unwrap_or_default();
    for _ in 0..if loader.is_some() { 3 } else { 0 } {
        let local = kokomc_core::mods::list(&inst.mods_dir());
        let mut wanted: Vec<String> = Vec::new();
        for issue in kokomc_core::mods::deps_check(&local) {
            if let kokomc_core::mods::DepIssue::Missing { id, .. } = issue {
                let slug = match id.as_str() {
                    "fabric" | "fabric-api" | "fabric-api-base" => {
                        if loader.as_deref() == Some("quilt") {
                            "qsl".to_string()
                        } else {
                            "fabric-api".to_string()
                        }
                    }
                    other => other.to_string(),
                };
                if !wanted.contains(&slug) {
                    wanted.push(slug);
                }
            }
        }
        if wanted.is_empty() {
            break;
        }
        let mut got_any = false;
        for slug in wanted {
            let Ok(plan) = m
                .plan_install(&slug, &mod_loader, &inst.config.mc_version, &have)
                .await
            else {
                println!("still missing: {slug} (not found on Modrinth for this version)");
                continue;
            };
            let jobs: Vec<_> = plan
                .iter()
                .filter(|p| !inst.mods_dir().join(&p.filename).is_file())
                .map(|p| p.job(&inst.mods_dir()))
                .collect();
            got_any |= !jobs.is_empty();
            dl.run(jobs, None).await?;
            for p in &plan {
                have.insert(p.project_id.clone());
                println!("installed {} (required by an installed mod)", p.filename);
            }
        }
        if !got_any {
            break;
        }
    }
    Ok(())
}

async fn launch(
    layout: &Layout,
    settings: &Settings,
    name: &str,
    server: Option<String>,
    world: Option<String>,
    print_command: bool,
    json: bool,
) -> R<()> {
    let mut inst = find(layout, name)?;
    // Quick-join: --server may be a name or position from this instance's server list.
    let server = match server {
        Some(w) if !w.contains(['.', ':']) || w.parse::<usize>().is_ok() => {
            let l = kokomc_core::serverlist::list(&inst).unwrap_or_default();
            let hit = match w.parse::<usize>() {
                Ok(n) if n >= 1 => l.get(n - 1),
                _ => l.iter().find(|e| e.name == w),
            };
            Some(hit.map_or(w, |e| e.ip.clone()))
        }
        other => other,
    };
    if inst.is_bedrock() {
        let b = match kokomc_core::bedrock::detect(&layout.root) {
            Some(b) => b,
            None => {
                println!(
                    "mcpelauncher not set up yet; downloading the official build v{} (one time)",
                    kokomc_core::bedrock::MCPE_VERSION
                );
                let dl = downloader(settings)?;
                let b = kokomc_core::bedrock::install(&layout.root, &dl, None).await?;
                println!("ready: {}", b.label());
                b
            }
        };
        let (cmd, build) = kokomc_core::bedrock::launch_command(&b, &layout.root, &inst)?;
        if print_command {
            let args: Vec<String> = cmd
                .get_args()
                .map(|a| a.to_string_lossy().into_owned())
                .collect();
            let env: std::collections::BTreeMap<String, String> = cmd
                .get_envs()
                .filter_map(|(k, v)| {
                    Some((
                        k.to_string_lossy().into_owned(),
                        v?.to_string_lossy().into_owned(),
                    ))
                })
                .collect();
            let line = format!("{} {}", cmd.get_program().to_string_lossy(), args.join(" "));
            if json {
                println!(
                    "{}",
                    serde_json::to_string_pretty(
                        &serde_json::json!({"command": line, "program": cmd.get_program().to_string_lossy(), "args": args, "env": env, "game_build": build.id, "game_options": inst.config.bedrock_game_options})
                    )?
                );
            } else {
                println!("{line}");
                for (k, v) in &env {
                    println!("env {k}={v}");
                }
            }
            return Ok(());
        }
        println!(
            "starting {} with game build {} ({})",
            b.label(),
            build.id,
            build.label
        );
        if let Err(e) = kokomc_core::bedrock::write_game_options(&inst) {
            eprintln!("note: could not write the game options: {e}");
        }
        let started = kokomc_core::instance::now();
        let mut child = kokomc_core::bedrock::spawn_logged(cmd, &inst)?;
        println!("log: {}", inst.game_dir().join("logs/latest.log").display());
        child.wait()?;
        let _ = inst.record_played(started, kokomc_core::instance::now());
        return Ok(());
    }
    let dl = downloader(settings)?;
    let accounts = Accounts::load(&layout.accounts_file())?;
    let rec = match accounts.active_account() {
        Some(r) => r.clone(),
        None if print_command => AccountRecord {
            name: "Player".into(),
            uuid: "00000000-0000-0000-0000-000000000000".into(),
            kind: kokomc_core::accounts::AccountKind::Offline,
        },
        None => return Err("no account, run `kokomc login` first".into()),
    };
    let account = if rec.kind == kokomc_core::accounts::AccountKind::Offline || print_command {
        // No sign-in, no token, no network: the offline uuid the game itself would use.
        eprintln!(
            "offline profile {}: online-mode servers and Realms need a Microsoft account",
            rec.name
        );
        Account {
            name: rec.name.clone(),
            uuid: rec.uuid.clone(),
            access_token: "0".to_string(),
            xuid: String::new(),
            client_id: String::new(),
        }
    } else {
        let store = Keychain;
        let refresh = tokio::task::block_in_place(|| accounts.refresh_token(&rec.uuid, &store))?
            .ok_or("the saved sign-in is gone from the keychain, run `kokomc login` again")?;
        let auth = Auth::new(&settings.client_id(), dl.clone())?;
        let tokens = auth.refresh(&refresh).await?;
        if tokens.refresh_token != refresh {
            tokio::task::block_in_place(|| {
                store.set(
                    &format!("refresh-token:{}", rec.uuid),
                    &tokens.refresh_token,
                )
            })?;
        }
        let session = auth.minecraft_session(&tokens.access_token).await?;
        Account {
            name: session.name,
            uuid: session.uuid,
            access_token: session.access_token.clone(),
            xuid: session.xuid,
            client_id: settings.client_id(),
        }
    };
    let access_token = account.access_token.clone();
    let installer = Installer::new(layout.clone(), dl);
    let last = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let l2 = last.clone();
    let cb: kokomc_core::download::OnProgress = Arc::new(move |p| {
        // Piped (GUI) gets every file, a terminal gets every 100.
        use std::io::IsTerminal;
        let step = if std::io::stderr().is_terminal() {
            p.files_done / 100
        } else {
            p.files_done
        };
        if l2.swap(step, std::sync::atomic::Ordering::Relaxed) != step {
            eprintln!("downloaded {}/{} files", p.files_done, p.files_total);
        }
    });
    let ready =
        launcher::prepare(layout, &installer, &inst, account, server, world, Some(cb)).await?;
    eprintln!(
        "Java {} at {}",
        ready.java.version,
        ready.java.path.display()
    );
    for n in &ready.notes {
        eprintln!("note: {n}");
    }
    eprintln!("{}", ready.command.display_redacted(&access_token));
    if print_command {
        let cfg = &inst.config;
        let preset = launcher::PRESETS
            .iter()
            .find(|p| {
                p.flags.iter().map(|s| s.to_string()).collect::<Vec<_>>() == cfg.jvm_args
                    && !cfg.jvm_args.is_empty()
            })
            .map_or("custom", |p| p.name);
        let warnings = launcher::preset_warnings(
            preset,
            Some(ready.java.major),
            cfg.max_mem_mb,
            kokomc_core::tune::total_ram_mb(),
        );
        let line = ready.command.display_redacted(&access_token);
        if json {
            println!(
                "{}",
                serde_json::to_string_pretty(&serde_json::json!({
                    "command": line,
                    "program": ready.command.program,
                    "args": ready.command.args.iter().map(|a| if a == &access_token { "<token>".to_string() } else { a.clone() }).collect::<Vec<_>>(),
                    "cwd": ready.command.cwd,
                    "env": ready.env,
                    "java": ready.java.path,
                    "warnings": warnings,
                }))?
            );
        } else {
            println!("{line}");
            for (k, v) in &ready.env {
                println!("env {k}={v}");
            }
            for w in warnings {
                println!("warning: {w}");
            }
        }
        return Ok(());
    }
    let started = kokomc_core::instance::now();
    let (tx, mut rx) = mpsc::unbounded_channel();
    let proc = kokomc_core::launch::spawn(&ready.command, &ready.env, tx)?;
    let mut log = String::new();
    let mut exit_code: Option<i32> = None;
    let mut stopping = false;
    loop {
        tokio::select! {
            e = rx.recv() => match e {
                Some(Event::Line { text, .. }) => { println!("{text}"); log.push_str(&text); log.push('\n'); }
                Some(Event::Exited { code }) => { eprintln!("game exited with {code:?}"); exit_code = code; break; }
                None => break,
            },
            _ = tokio::signal::ctrl_c() => { eprintln!("stopping the game"); stopping = true; proc.stop(std::time::Duration::from_secs(10)).await; }
        }
    }
    inst.record_played(started, kokomc_core::instance::now())?;
    for h in kokomc_core::launch::analyze(&log) {
        eprintln!("\n{}\n  {}", h.title, h.advice);
    }
    // A crashed game must fail the command too: the GUI reads this exit
    // status to show the crash dialog instead of reporting "finished". A
    // signal death (OOM killer, kill -9) reports no code and is also a
    // crash, unless the user asked to stop the game themselves.
    match exit_code {
        Some(0) => Ok(()),
        None if stopping => Ok(()),
        Some(c) => {
            Err(kokomc_core::CoreError::Invalid(format!("the game exited with code {c}")).into())
        }
        None => Err(
            kokomc_core::CoreError::Invalid("the game was killed by a signal".to_string()).into(),
        ),
    }
}

fn kind_name(k: kokomc_core::accounts::AccountKind) -> &'static str {
    match k {
        kokomc_core::accounts::AccountKind::Microsoft => "microsoft",
        kokomc_core::accounts::AccountKind::Offline => "offline",
    }
}

fn account_json(r: &AccountRecord, active: &str) -> serde_json::Value {
    serde_json::json!({
        "name": r.name,
        "uuid": r.uuid,
        "kind": kind_name(r.kind),
        "active": r.uuid == active,
    })
}

const ONLINE_NOTE: &str = "online-mode servers and Realms need a Microsoft account";

fn account_cmd(layout: &Layout, cmd: AccountCmd) -> Result<(), Box<dyn std::error::Error>> {
    let file = layout.accounts_file();
    let mut a = Accounts::load(&file)?;
    match cmd {
        AccountCmd::List { json } => {
            if json {
                let rows: Vec<_> = a
                    .accounts
                    .iter()
                    .map(|r| account_json(r, &a.active))
                    .collect();
                println!("{}", serde_json::to_string_pretty(&rows)?);
            } else if a.accounts.is_empty() {
                println!("no accounts yet. `kokomc account add-offline NAME` works with no sign-in and no network");
            } else {
                for r in &a.accounts {
                    println!(
                        "{} {} ({}){}",
                        r.uuid,
                        r.name,
                        kind_name(r.kind),
                        if r.uuid == a.active { "  (active)" } else { "" }
                    );
                }
            }
        }
        AccountCmd::AddOffline { name, json } => {
            let rec = a.add_offline(&name)?;
            a.save(&file)?;
            if json {
                let mut v = account_json(&rec, &a.active);
                v["note"] = ONLINE_NOTE.into();
                println!("{}", serde_json::to_string_pretty(&v)?);
            } else {
                println!(
                    "added offline profile {} ({}), now active",
                    rec.name, rec.uuid
                );
                println!("note: {ONLINE_NOTE}");
            }
        }
        AccountCmd::Use { who, json } => {
            let uuid = a.find(&who)?.uuid.clone();
            a.set_active(&uuid);
            a.save(&file)?;
            let rec = a.find(&uuid)?;
            if json {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&account_json(rec, &a.active))?
                );
            } else {
                println!("now using {} ({})", rec.name, kind_name(rec.kind));
            }
        }
        AccountCmd::Rename {
            who,
            new_name,
            json,
        } => {
            let rec = a.rename_offline(&who, &new_name)?;
            a.save(&file)?;
            if json {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&account_json(&rec, &a.active))?
                );
            } else {
                println!("renamed to {} ({})", rec.name, rec.uuid);
            }
        }
        AccountCmd::Remove { who, json } => {
            let rec = a.find(&who)?.clone();
            tokio::task::block_in_place(|| a.remove(&rec.uuid, &Keychain))?;
            a.save(&file)?;
            if json {
                println!(
                    "{}",
                    serde_json::to_string_pretty(
                        &serde_json::json!({"removed": account_json(&rec, &a.active)})
                    )?
                );
            } else {
                println!("removed {} ({})", rec.name, kind_name(rec.kind));
            }
        }
    }
    Ok(())
}

fn instance_json(i: &Instance) -> serde_json::Value {
    let c = &i.config;
    serde_json::json!({
        "id": i.id,
        "name": c.name,
        "edition": if i.is_bedrock() { "bedrock" } else { "java" },
        "minecraft": c.mc_version,
        "loader": c.loader.kind.label(),
        "loader_version": c.loader.version,
        "group": c.group,
        "icon": c.icon,
        "notes": c.notes,
        "java": c.java_path,
        "min_mem_mb": c.min_mem_mb,
        "max_mem_mb": c.max_mem_mb,
        "width": c.width,
        "height": c.height,
        "jvm_args": c.jvm_args,
        "wrapper": c.wrapper,
        "pre_launch": c.pre_launch,
        "post_exit": c.post_exit,
        "env": c.env,
        "tools": c.tools,
        "force_x11": c.force_x11,
        "system_glfw": c.system_glfw,
        "system_openal": c.system_openal,
        "bedrock_game": c.bedrock_game,
        "bedrock_isolated": c.bedrock_isolated,
        "bedrock_gpu": c.bedrock_gpu,
        "bedrock_no_audio": c.bedrock_no_audio,
        "bedrock_gles": c.bedrock_gles,
        "bedrock_texture_patch": c.bedrock_texture_patch,
        "bedrock_free_only": c.bedrock_free_only,
        "bedrock_v8_flags": c.bedrock_v8_flags,
        "bedrock_mods": c.bedrock_mods,
        "bedrock_extra_args": c.bedrock_extra_args,
        "bedrock_software_gl": c.bedrock_software_gl,
        "bedrock_mesa_gl": c.bedrock_mesa_gl,
        "bedrock_driver_vsync": c.bedrock_driver_vsync,
        "bedrock_game_options": c.bedrock_game_options,
        "created": c.created,
        "last_played": c.last_played,
        "play_time_secs": c.play_time_secs,
    })
}

/// A zero from the command line means "unset", like the options page.
fn nz(n: u32) -> Option<u32> {
    (n != 0).then_some(n)
}

fn bedrock_pack_cmd(
    layout: &Layout,
    cmd: BedrockPackCmd,
) -> Result<(), Box<dyn std::error::Error>> {
    use kokomc_core::bedrock_packs as bp;
    let bedrock = |name: &str| -> Result<Instance, Box<dyn std::error::Error>> {
        let i = find(layout, name)?;
        if !i.is_bedrock() {
            return Err("that is a Java instance".into());
        }
        Ok(i)
    };
    match cmd {
        BedrockPackCmd::List { instance, json } => {
            let l = bp::scan(&bedrock(&instance)?);
            if json {
                let v: Vec<_> = l
                    .iter()
                    .map(|p| serde_json::json!({"name": p.name, "kind": p.kind, "uuid": p.uuid, "version": p.version, "dir": p.dir, "dependencies": p.deps}))
                    .collect();
                println!("{}", serde_json::to_string_pretty(&v)?);
            } else if l.is_empty() {
                println!("no packs installed");
            } else {
                for p in l {
                    println!("{:<9} {:<30} {}", p.kind, p.name, p.uuid);
                }
            }
        }
        BedrockPackCmd::Install { instance, file } => {
            for p in bp::install(&bedrock(&instance)?, &file)? {
                println!("installed {} pack \"{}\" ({})", p.kind, p.name, p.uuid);
            }
        }
        BedrockPackCmd::Enable {
            instance,
            world,
            pack,
        } => {
            bp::set_enabled(&bedrock(&instance)?, &world, &pack, true)?;
            println!("enabled");
        }
        BedrockPackCmd::Disable {
            instance,
            world,
            pack,
        } => {
            bp::set_enabled(&bedrock(&instance)?, &world, &pack, false)?;
            println!("disabled");
        }
        BedrockPackCmd::Check { instance, json } => {
            let l = bp::check(&bedrock(&instance)?);
            if json {
                println!("{}", serde_json::to_string_pretty(&l)?);
            } else if l.is_empty() {
                println!("no problems found");
            } else {
                for x in &l {
                    println!("- {x}");
                }
            }
            if !l.is_empty() {
                std::process::exit(1);
            }
        }
    }
    Ok(())
}

fn bedrock_world_cmd(
    layout: &Layout,
    cmd: BedrockWorldCmd,
) -> Result<(), Box<dyn std::error::Error>> {
    use kokomc_core::bedrock_worlds as bw;
    let bedrock = |name: &str| -> Result<Instance, Box<dyn std::error::Error>> {
        let i = find(layout, name)?;
        if !i.is_bedrock() {
            return Err("that is a Java instance; use `kokomc worlds`".into());
        }
        Ok(i)
    };
    match cmd {
        BedrockWorldCmd::List { instance, json } => {
            let l = bw::list(&bedrock(&instance)?);
            if json {
                let v: Vec<_> = l
                    .iter()
                    .map(|w| serde_json::json!({"folder": w.folder, "name": w.name, "size_bytes": w.size_bytes, "last_played": w.last_played}))
                    .collect();
                println!("{}", serde_json::to_string_pretty(&v)?);
            } else if l.is_empty() {
                println!("no worlds yet");
            } else {
                for w in l {
                    println!(
                        "{:<24} {:>8} KiB  {}",
                        w.folder,
                        w.size_bytes / 1024,
                        w.name
                    );
                }
            }
        }
        BedrockWorldCmd::Backup { instance, world } => {
            println!("{}", bw::backup(&bedrock(&instance)?, &world)?.display());
        }
        BedrockWorldCmd::Export {
            instance,
            world,
            out,
        } => {
            bw::export(&bedrock(&instance)?, &world, &out)?;
            println!("{}", out.display());
        }
        BedrockWorldCmd::Import { instance, file } => {
            println!("imported as {}", bw::import(&bedrock(&instance)?, &file)?);
        }
        BedrockWorldCmd::Duplicate { instance, world } => {
            println!("copied to {}", bw::duplicate(&bedrock(&instance)?, &world)?);
        }
        BedrockWorldCmd::Rename {
            instance,
            world,
            name,
        } => {
            bw::rename(&bedrock(&instance)?, &world, &name)?;
            println!("renamed");
        }
        BedrockWorldCmd::Delete {
            instance,
            world,
            yes,
        } => {
            if !yes {
                return Err(
                    "deleting a world cannot be undone; back it up, then pass --yes".into(),
                );
            }
            bw::delete(&bedrock(&instance)?, &world)?;
            println!("deleted {world}");
        }
    }
    Ok(())
}

fn instance_cmd(layout: &Layout, cmd: InstanceCmd) -> Result<(), Box<dyn std::error::Error>> {
    match cmd {
        InstanceCmd::List {
            group,
            search,
            json,
        } => {
            let q = search.map(|s| s.to_lowercase());
            let rows: Vec<Instance> = Instance::list(&layout.instances())
                .into_iter()
                .flatten()
                .filter(|i| {
                    group
                        .as_ref()
                        .is_none_or(|g| i.config.group.eq_ignore_ascii_case(g))
                })
                .filter(|i| {
                    q.as_ref().is_none_or(|q| {
                        [&i.config.name, &i.config.notes, &i.config.group, &i.id]
                            .iter()
                            .any(|f| f.to_lowercase().contains(q.as_str()))
                    })
                })
                .collect();
            if json {
                let v: Vec<_> = rows.iter().map(instance_json).collect();
                println!("{}", serde_json::to_string_pretty(&v)?);
            } else {
                for i in &rows {
                    println!(
                        "{:<24} {:<10} {:<12} {}",
                        i.id,
                        if i.is_bedrock() {
                            "bedrock"
                        } else {
                            i.config.mc_version.as_str()
                        },
                        i.config.group,
                        i.config.name
                    );
                }
            }
        }
        InstanceCmd::Show { instance, json } => {
            let i = find(layout, &instance)?;
            if json {
                println!("{}", serde_json::to_string_pretty(&instance_json(&i))?);
            } else if let serde_json::Value::Object(m) = instance_json(&i) {
                for (k, v) in m {
                    println!("{k:<16} {v}");
                }
            }
        }
        InstanceCmd::Duplicate { instance, new_name } => {
            let src = find(layout, &instance)?;
            let copy = src.duplicate(&layout.instances(), &new_name)?;
            println!(
                "duplicated {} as {} ({})",
                src.config.name, copy.config.name, copy.id
            );
        }
        InstanceCmd::Rename { instance, new_name } => {
            let mut i = find(layout, &instance)?;
            i.rename(&new_name)?;
            println!(
                "renamed to {} (folder id {} unchanged)",
                i.config.name, i.id
            );
        }
        InstanceCmd::Delete { instance, yes } => {
            let i = find(layout, &instance)?;
            if !yes {
                return Err(format!(
                    "this deletes {} and its worlds and mods. Run again with --yes",
                    i.config.name
                )
                .into());
            }
            let name = i.config.name.clone();
            i.delete()?;
            println!("deleted {name}");
        }
        InstanceCmd::Set {
            instance,
            group,
            notes,
            icon,
            java,
            min_mem,
            max_mem,
            width,
            height,
            jvm_args,
            wrapper,
            pre_launch,
            post_exit,
            env,
            bedrock_gpu,
            bedrock_no_audio,
            bedrock_gles,
            bedrock_texture_patch,
            bedrock_free_only,
            bedrock_v8_flags,
            bedrock_mods,
            bedrock_extra_args,
            bedrock_software_gl,
            bedrock_mesa_gl,
            bedrock_driver_vsync,
            json,
        } => {
            let mut i = find(layout, &instance)?;
            let c = &mut i.config;
            let onoff = |v: &str| match v {
                "on" | "true" => Ok(true),
                "off" | "false" => Ok(false),
                _ => Err("this option takes on or off"),
            };
            if let Some(v) = bedrock_gpu {
                if !["", "offload", "nvidia"].contains(&v.as_str()) {
                    return Err("--bedrock-gpu takes offload, nvidia, or empty".into());
                }
                c.bedrock_gpu = v;
            }
            if let Some(v) = bedrock_no_audio {
                c.bedrock_no_audio = onoff(&v)?;
            }
            if let Some(v) = bedrock_gles {
                c.bedrock_gles = onoff(&v)?;
            }
            if let Some(v) = bedrock_texture_patch {
                c.bedrock_texture_patch = onoff(&v)?;
            }
            if let Some(v) = bedrock_free_only {
                c.bedrock_free_only = onoff(&v)?;
            }
            if let Some(v) = bedrock_software_gl {
                c.bedrock_software_gl = onoff(&v)?;
            }
            if let Some(v) = bedrock_v8_flags {
                c.bedrock_v8_flags = v;
            }
            if let Some(v) = bedrock_mods {
                c.bedrock_mods = v
                    .split(',')
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .map(str::to_string)
                    .collect();
            }
            if let Some(v) = bedrock_extra_args {
                c.bedrock_extra_args = v;
            }
            if let Some(v) = bedrock_mesa_gl {
                if !v.is_empty() && kokomc_core::bedrock_options::mesa_glsl_version(&v).is_none() {
                    return Err("--bedrock-mesa-gl takes a version like 4.6, or empty".into());
                }
                c.bedrock_mesa_gl = v;
            }
            if let Some(v) = bedrock_driver_vsync {
                if !["", "on", "off"].contains(&v.as_str()) {
                    return Err("--bedrock-driver-vsync takes on, off or empty".into());
                }
                c.bedrock_driver_vsync = v;
            }
            if let Some(v) = group {
                c.group = v;
            }
            if let Some(v) = notes {
                c.notes = v;
            }
            if let Some(v) = icon {
                c.icon = v;
            }
            if let Some(v) = java {
                c.java_path = v;
            }
            if let Some(v) = min_mem {
                c.min_mem_mb = nz(v);
            }
            if let Some(v) = max_mem {
                c.max_mem_mb = nz(v);
            }
            if let Some(v) = width {
                c.width = nz(v);
            }
            if let Some(v) = height {
                c.height = nz(v);
            }
            if let Some(v) = jvm_args {
                c.jvm_args = kokomc_core::launcher::split_args(&v);
            }
            if let Some(v) = wrapper {
                c.wrapper = v;
            }
            if let Some(v) = pre_launch {
                c.pre_launch = v;
            }
            if let Some(v) = post_exit {
                c.post_exit = v;
            }
            for kv in env {
                let (k, v) = kv.split_once('=').ok_or("--env takes KEY=VALUE")?;
                if k.is_empty() || k.contains(char::is_whitespace) {
                    return Err("an environment variable name has no spaces".into());
                }
                if v.is_empty() {
                    c.env.remove(k);
                } else {
                    c.env.insert(k.to_string(), v.to_string());
                }
            }
            i.save()?;
            if json {
                println!("{}", serde_json::to_string_pretty(&instance_json(&i))?);
            } else {
                println!("saved {}", i.config.name);
            }
        }
        InstanceCmd::Shortcut { instance, out } => {
            let i = find(layout, &instance)?;
            let exe = std::env::current_exe()?;
            let icon = i.icon_path().map(|p| p.display().to_string());
            let text = kokomc_core::shortcut::desktop_entry(
                &i,
                &exe.display().to_string(),
                icon.as_deref(),
            );
            let path = match out {
                Some(p) => p,
                None => {
                    let home = std::env::var_os("HOME")
                        .ok_or("no HOME to find the applications folder")?;
                    let dir = PathBuf::from(home).join(".local/share/applications");
                    std::fs::create_dir_all(&dir)?;
                    dir.join(format!("kokomc-{}.desktop", i.id))
                }
            };
            std::fs::write(&path, text)?;
            println!("{}", path.display());
        }
    }
    Ok(())
}

/// Enable or disable one mod, matched by exact file name or by mod id. An id that matches
/// several jars is refused instead of guessing.
fn toggle_mod(
    layout: &Layout,
    instance: &str,
    which: &str,
    enable: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    let inst = find(layout, instance)?;
    let list = kokomc_core::mods::list(&inst.mods_dir());
    let w = which.to_lowercase();
    let by_file: Vec<_> = list
        .iter()
        .filter(|m| {
            let f = m.file_name.to_lowercase();
            f == w || f.strip_suffix(".disabled") == Some(w.as_str())
        })
        .collect();
    let hits = if by_file.is_empty() {
        list.iter()
            .filter(|m| !m.meta.id.is_empty() && m.meta.id.eq_ignore_ascii_case(which))
            .collect()
    } else {
        by_file
    };
    match hits.as_slice() {
        [] => Err(format!("no mod matches {which}. See: kokomc mods list {instance}").into()),
        [m] => {
            let to = kokomc_core::mods::set_enabled(m, enable)?;
            println!(
                "{} {}",
                if enable { "enabled" } else { "disabled" },
                to.file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_default()
            );
            Ok(())
        }
        many => Err(format!(
            "{which} matches {} jars ({}). Use the exact file name",
            many.len(),
            many.iter()
                .map(|m| m.file_name.as_str())
                .collect::<Vec<_>>()
                .join(", ")
        )
        .into()),
    }
}

async fn skin_cmd(
    layout: &Layout,
    settings: &Settings,
    cmd: SkinCmd,
) -> Result<(), Box<dyn std::error::Error>> {
    use kokomc_core::skins::{SkinApi, Variant};
    let accounts = Accounts::load(&layout.accounts_file())?;
    match accounts.active_account() {
        Some(a) if a.kind == kokomc_core::accounts::AccountKind::Microsoft => {}
        Some(_) => {
            return Err("skins belong to a Microsoft account. The active profile is offline, so there is nothing to change. Sign in with `kokomc login` and pick that account with `kokomc account use`.".into())
        }
        None => return Err("no account yet. Sign in with `kokomc login`".into()),
    }
    let acct = kokomc_core::service::launch_account(layout, settings, &Keychain).await?;
    let api = SkinApi::new(downloader(settings)?);
    match cmd {
        SkinCmd::Show { json } => {
            let p = api.profile(&acct.access_token).await?;
            if json {
                let skin = p
                    .active_skin()
                    .map(|s| serde_json::json!({"id": s.id, "variant": s.variant, "url": s.url}));
                let capes: Vec<_> = p.capes.iter().map(|c| serde_json::json!({"id": c.id, "alias": c.alias, "active": c.state == "ACTIVE"})).collect();
                println!(
                    "{}",
                    serde_json::to_string_pretty(
                        &serde_json::json!({"name": p.name, "skin": skin, "capes": capes})
                    )?
                );
            } else {
                println!("{}", p.name);
                match p.active_skin() {
                    Some(s) => println!("skin   {} ({})", s.variant.to_lowercase(), s.url),
                    None => println!("skin   none"),
                }
                for c in &p.capes {
                    println!(
                        "cape   {} {} {}",
                        c.id,
                        c.alias,
                        if c.state == "ACTIVE" { "(worn)" } else { "" }
                    );
                }
            }
        }
        SkinCmd::Set { png, variant } => {
            let v = Variant::parse(&variant).ok_or("--variant is classic or slim")?;
            let bytes = std::fs::read(&png)?;
            api.set_skin_png(&acct.access_token, v, &bytes).await?;
            println!("skin uploaded");
        }
        SkinCmd::Cape { id, none } => {
            if none {
                api.hide_cape(&acct.access_token).await?;
                println!("cape removed");
            } else {
                let id = id.ok_or("give a cape id, or --none")?;
                api.set_cape(&acct.access_token, &id).await?;
                println!("cape changed");
            }
        }
    }
    Ok(())
}

async fn local_server(layout: &Layout, settings: &Settings, cmd: LocalServerCmd) -> R<()> {
    use kokomc_core::localserver as ls;
    let root = layout.root().join("servers");
    let dir_of = |n: &str| -> R<PathBuf> {
        if n.is_empty() || n.contains(['/', '\\']) || n.starts_with('.') {
            return Err("server name must be a plain folder name".into());
        }
        Ok(root.join(n))
    };
    match cmd {
        LocalServerCmd::Setup {
            name,
            kind,
            mc,
            accept_eula,
        } => {
            let kind = ls::Kind::parse(&kind).ok_or("kind is vanilla, paper or fabric")?;
            let dir = dir_of(&name)?;
            let d = downloader(settings)?;
            let jar = ls::resolve(&d, &ls::Endpoints::default(), kind, &mc).await?;
            ls::install(&d, &dir, &jar).await?;
            std::fs::write(dir.join(".kokomc-server"), format!("{mc}\n"))?;
            if accept_eula {
                ls::accept_eula(&dir)?;
            }
            println!("server ready in {}", dir.display());
            if !accept_eula {
                println!("Before it can start, read https://aka.ms/MinecraftEULA and re-run setup with --accept-eula if you agree.");
            }
        }
        LocalServerCmd::Geyser { name } => {
            let dir = dir_of(&name)?;
            if !dir.join("server.jar").is_file() {
                return Err(format!("no server {name}: set up a Paper server first").into());
            }
            let d = downloader(settings)?;
            let plugins = dir.join("plugins");
            std::fs::create_dir_all(&plugins)?;
            for (project, platform, file) in [
                ("geyser", "spigot", "Geyser-Spigot.jar"),
                ("floodgate", "spigot", "floodgate-spigot.jar"),
            ] {
                let jar =
                    kokomc_core::geyser::resolve(&d, kokomc_core::geyser::API, project, platform)
                        .await?;
                let mut job = kokomc_core::download::Job::new(&jar.url, plugins.join(file));
                if let Some(h) = &jar.sha256 {
                    job.hash = Some(kokomc_core::download::Hash::Sha256(h.clone()));
                }
                d.run(vec![job], None).await?;
                println!("installed {file}");
            }
            println!("{}", kokomc_core::geyser::NOTES);
        }
        LocalServerCmd::Run { name, memory } => {
            let dir = dir_of(&name)?;
            if !dir.join("server.jar").is_file() {
                return Err(format!(
                    "no server {name}: run `kokomc local-server setup {name} --mc VERSION`"
                )
                .into());
            }
            if !ls::eula_accepted(&dir) {
                return Err("the Minecraft EULA is not accepted for this server. Read https://aka.ms/MinecraftEULA, then run setup again with --accept-eula".into());
            }
            let mc = std::fs::read_to_string(dir.join(".kokomc-server")).unwrap_or_default();
            let need = ls::server_java_major(mc.trim());
            let installs = kokomc_core::java::detect(layout).await;
            let java = match kokomc_core::java::pick(&installs, need) {
                Some(j) => j.clone(),
                None => {
                    println!("no Java {need} found, downloading one (one time)");
                    kokomc_core::java::install_managed(
                        layout,
                        &downloader(settings)?,
                        kokomc_core::java::ADOPTIUM_API,
                        need,
                    )
                    .await?
                }
            };
            println!(
                "starting with Java {} ({})",
                java.major,
                java.path.display()
            );
            let status =
                kokomc_core::platform::with_no_window(std::process::Command::new(&java.path))
                    .args(ls::run_args(memory))
                    .current_dir(&dir)
                    .status()?;
            println!("server stopped ({status})");
        }
        LocalServerCmd::List => {
            for e in std::fs::read_dir(&root).into_iter().flatten().flatten() {
                if e.path().join("server.jar").is_file() {
                    println!("{}", e.file_name().to_string_lossy());
                }
            }
        }
    }
    Ok(())
}
