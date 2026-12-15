# Where kokomc stands against the old app

Generated from `docs/FEATURES.md` and the test binaries themselves: the per-module numbers
come from `scripts/test-census.sh`, which asks `cargo test -- --list` what it will run
rather than counting attributes in the source. A grep for `#[test]` missed every
`#[tokio::test]` in the tree and reported two well-tested modules as having no tests.

States: **run here** means it was exercised in this app and what was seen is named;
**unit tests only** means tests pass but nothing has driven it end to end;
**implemented, untested** means the code is there and named, and nothing has driven it;
**not run** means it has never been driven, and the reason says what it would take.

The eleven rows below that no test and no run here can settle are collected one per line in
`docs/MANUAL-CHECKS.md`, with what a person has to do and what they should see.

| # | Feature | tests now | state |
|---|---|---|---|
| 1 | Minecraft version list and per-version JSON (Mojang) | mojang 7 | unit tests only |
| 2 | Allow/disallow rules for libraries and args | rules 5 | unit tests only |
| 3 | Download engine: parallel, resume, retry, SHA-1/256, mirror fallback, shared cache | download 18 | unit tests only |
| 4 | Install a version (client, libraries, assets, natives) | install 1 | unit tests only |
| 5 | Java detection | java 6 | unit tests only |
| 6 | Managed Java runtimes (Temurin, Zulu, GraalVM), right Java per MC version | java_manager 2 | unit tests only |
| 7 | Launch command builder, natives, process control, live log | command 6, natives 2, process 5 | unit tests only |
| 8 | Crash and log analysis | crash 11, crashes 4, logs 1 | unit tests only |
| 9 | Log4Shell protection for old versions | log4shell 4 | unit tests only |
| 10 | Offline accounts (first-class) | accounts 10 | unit tests only |
| 11 | Microsoft device-code login, tokens in OS keyring | auth 4 | not run: Microsoft sign-in has never been run against the real service |
| 12 | Skin and cape manager (Microsoft only) | skins 4 | unit tests only |
| 13 | Instances: create, show, set, duplicate, rename, delete, groups, notes | instance 10 | unit tests only |
| 14 | Instance shortcut (Linux .desktop) | shortcut 2 | unit tests only |
| 15 | Fabric, Quilt, LegacyFabric install | install 1 | implemented, untested: kokomc-core/src/install.rs installs the loader from Fabric's own meta (fabric_meta endpoints, install()); the version picker offers fabric, and no test drives a Fabric install and no run of it was recorded |
| 16 | Forge, NeoForge install (installer jar) | forge 7 | unit tests only |
| 17 | LiteLoader (1.5.2 to 1.12.2) | liteloader 3 | unit tests only |
| 18 | Mods folder: list, enable, disable, duplicates, jar metadata, dependency check | mods 8 | run here: mods list and toggle in the window, and .zip mods listed after the Hexxit import |
| 19 | Modrinth: search, add with dependencies, verify by hash | modrinth 2 | unit tests only |
| 20 | CurseForge (needs API key) | curseforge 5 | not run: CurseForge needs an API key; mock-tested only |
| 21 | Safe mod updates with snapshot and undo | modupdate 1 | run here: check, apply and undo pressed in the window; the jar changed and changed back |
| 22 | Mod loadouts | loadouts 1 | unit tests only |
| 23 | Mod bisect | bisect 2 | unit tests only |
| 24 | Optimized profile (Sodium, Lithium ...) | optimize 2 | unit tests only |
| 25 | .mrpack import and export | mrpack 5 | run here: BMC4 imported in the window, 340 files, bar and file names seen |
| 26 | Prism/MultiMC import | prism 3, setup 1 | run here: Prism import run against a fixture folder |
| 27 | CurseForge pack zip import | curseforge 5 | unit tests only |
| 28 | FTB packs (modpacks.ch) | ftb 2 | run here: an FTB pack imported |
| 29 | Pack update with diff, kept user changes, rollback | modpack 2 | unit tests only |
| 30 | Worlds list, zip backup, restore, auto-backup, prune | worlds 4 | unit tests only |
| 31 | Screenshots list | worlds 4 | implemented, untested: the `screenshots` command in kokomc/src/cli.rs, reading the folder in kokomc-core/src/worlds.rs |
| 32 | Server list editor (servers.dat, NBT) | nbt 2, serverlist 1 | unit tests only |
| 33 | Server ping | servers 4 | unit tests only |
| 34 | Local server (vanilla, Paper, Fabric) and Geyser | geyser 1, localserver 2 | run here: local server commands run |
| 35 | Bedrock on Linux via mcpelauncher: import APK, builds, use, update, launch, doctor | bedrock 15 | not run: no real Bedrock APK has ever been imported |
| 36 | Bedrock worlds and packs (list, backup, export, import, enable) | bedrock_content 3, bedrock_packs 2, bedrock_worlds 2 | unit tests only |
| 37 | Bedrock options, controllers | bedrock_options 4, bedrock_pads 3 | unit tests only |
| 38 | Windows official Bedrock locate/start | bedrock_official 2 | not run: needs Windows, and no Windows machine has run it |
| 39 | Launch helpers: gamemode, MangoHud, PRIME, X11 fallback | wrappers 6 | unit tests only |
| 40 | JVM presets | none | implemented, untested: `jvm-preset` in kokomc/src/cli.rs |
| 41 | Heap size suggestion | tune 4 | unit tests only |
| 42 | Doctor (data folder, instances, Java, network) | doctor 11 | unit tests only |
| 43 | Self-update with SHA-256 check and rollback | update 5 | not run: self-update tested against a fake feed only |
| 44 | koko:// links | uri 2 | unit tests only |
| 45 | Settings (toml) | settings 4 | unit tests only |
| 46 | Lockfile (pin and verify) | lockfile 1 | unit tests only |
| 47 | Sync options.txt between instances | optsync 2 | unit tests only |
| 48 | Disk clean | clean 1 | unit tests only |
| 49 | Network activity log | none | implemented, untested: the `activity` command in kokomc/src/cli.rs, recording in kokomc/src/presence.rs |
| 50 | Log share to mclo.gs (opt-in) | share 3 | not run: log share has never been uploaded to mclo.gs |
| 51 | Crash report bundle with redaction | export 1 | unit tests only |
| 52 | Desktop notifications | notify 2 | unit tests only |
| 53 | Discord rich presence | none | implemented, untested: kokomc/src/presence.rs speaks the Discord IPC protocol directly, and nothing has been run against a running Discord |
| 54 | Shell completions | none | implemented, untested: clap_complete in kokomc/src/cli.rs |
| 55 | First-run setup | setup 1 | unit tests only |
| 56 | Command palette (Ctrl+K) | gui tests 1 | implemented and tested: kokomc/src/gui/tests.rs drives the palette query and runs its first item |
| 57 | Keyboard navigation | none | implemented, untested: the key handlers in kokomc/ui/main.slint, photographed by hand but not tested |
| 58 | Installer scripts, site | install 1 | unit tests only |

## Features that are new here, not in the old app

These are not rows in `docs/FEATURES.md`, which is a port list. They are the ones a reader
should judge on their own evidence.

| Feature | tests now | state |
|---|---|---|
| Technic import (`import technic:PACK[:BUILD]`) | technic 11 | run here: hexxit imported twice, 55 files each, every file checked against its md5 |
| The Forge version a pack ships as a jar | technic 11 | run here: against a fixture Solder, the version came out of the file's name (14.23.5.2860), and the control pack with no jar fell back and said so |
| ATLauncher import (`import atl:PACK[:VERSION]`) | atlauncher 9 | run here: SkyFactory4 4.2.4, 202 mods, configs unpacked, Forge from the manifest |
| An ATLauncher client-side extract entry | atlauncher 9 | run here: against a fixture ATL server, the zip unpacked to config/fixture/ and the server-only file was refused by name |
| Technic's own pack list in the sheet | - | run here: the nine packs listed by name, and installing Hexxit from that row made the Hexxit instance |
| Applying mod updates from the window, with undo | modupdate 1 | run here: check, apply, undo, the jar changing and changing back |
