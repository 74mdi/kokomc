# Features of the old app (koko-launcher 0.3.2), from the code

Source of truth: the code in `koko-launcher` (clap tree in `koko-cli/src/main.rs`, modules in `koko-core`, pages in `koko-ui/src/app.rs`). Not the README.

Status column for kokomc: PORT (keep), MERGE (keep, simplified), DROP (see Dropped).
"Test" is what proves the feature in the OLD repo today: unit tests (count of `#[test]` in the module), or a QA row in `qa/results`. "none" means no automated test found. This is a draft: Phase D replaces it with results of the new app.

| # | Feature | CLI | GUI | Old-repo test | kokomc |
|---|---|---|---|---|---|
| 1 | Minecraft version list and per-version JSON (Mojang) | `versions`, `components` | Create instance | koko-meta mojang.rs 9 unit | PORT |
| 2 | Allow/disallow rules for libraries and args | internal | internal | rules.rs 5 unit | PORT |
| 3 | Download engine: parallel, resume, retry, SHA-1/256, mirror fallback, shared cache | internal | progress panel | koko-download 16 unit; qa p5-interrupt-resume | PORT |
| 4 | Install a version (client, libraries, assets, natives) | `launch` | Play | core tests/install.rs; qa vanilla sweep | PORT |
| 5 | Java detection | `java` | Settings | java.rs 6 unit | PORT |
| 6 | Managed Java runtimes (Temurin, Zulu, GraalVM), right Java per MC version | `java-runtime list/install/remove/use` | Settings | java_manager.rs 2 unit | MERGE (one module with 5) |
| 7 | Launch command builder, natives, process control, live log | `launch` | Play, console | command.rs 6, natives.rs 2, process.rs 4 unit | PORT |
| 8 | Crash and log analysis | `analyze`, `logs`, `crash-report` | Logs tab | crash.rs 11, crashes.rs 4, logs.rs 7 unit | MERGE (crash.rs + crashes.rs) |
| 9 | Log4Shell protection for old versions | automatic | automatic | log4shell.rs 4 unit | PORT |
| 10 | Offline accounts (first-class) | `account add-offline/use/rename/remove`, `offline`, `accounts` | Account page | accounts.rs 10 unit; qa p5-no-network-launch | PORT |
| 11 | Microsoft device-code login, tokens in OS keyring | `login` | Account page | auth.rs 4 unit; core tests/auth.rs (mock) | PORT |
| 12 | Skin and cape manager (Microsoft only) | `skin show/set/cape` | none | skins.rs 4 unit; tests/skins.rs (mock) | PORT (small) |
| 13 | Instances: create, show, set, duplicate, rename, delete, groups, notes | `create`, `instance ...`, `list` | Instances page | instance.rs 7 unit | PORT |
| 14 | Instance shortcut (Linux .desktop) | `instance shortcut` | none | shortcut.rs 2 unit | PORT |
| 15 | Fabric, Quilt, LegacyFabric install | `create --loader` | Create | qa phase 2 | PORT |
| 16 | Forge, NeoForge install (installer jar) | `create --loader` | Create | forge.rs 10 unit; qa phase 2 | PORT |
| 17 | LiteLoader (1.5.2 to 1.12.2) | `create --loader` | Create | liteloader.rs 3 unit | DROP |
| 18 | Mods folder: list, enable, disable, duplicates, jar metadata, dependency check | `mods list/enable/disable/deps` | Mods tab | mods.rs 6 unit | PORT |
| 19 | Modrinth: search, add with dependencies, verify by hash | `mods search/add/verify` | Mod browser | modrinth.rs 2 unit; tests/modrinth_verify.rs | PORT |
| 20 | CurseForge (needs API key) | `mods cf-search/cf-add` | Mod browser | curseforge.rs 5 unit | PORT (key-gated, mock-tested only) |
| 21 | Safe mod updates with snapshot and undo | `mods update/undo` | Mods tab | modupdate.rs 1 unit | PORT |
| 22 | Mod loadouts | `mods loadouts` | none | loadouts.rs 1 unit | DROP (snapshots cover it) |
| 23 | Mod bisect | `mods bisect` | none | bisect.rs 2 unit | PORT |
| 24 | Optimized profile (Sodium, Lithium ...) | `optimize`, `optimize-list` | Mods tab | optimize.rs 2 unit | PORT |
| 25 | .mrpack import and export | `import`, `export` | Modpack browser | mrpack.rs 5 unit; qa phase 4 | PORT |
| 26 | Prism/MultiMC import | `import`, `setup` | Setup page | prism.rs 3, setup.rs 1 unit; qa fixture | PORT |
| 27 | CurseForge pack zip import | `import` | Modpack browser | curseforge.rs; qa: author-disabled packs fail upstream | PORT |
| 28 | FTB packs (modpacks.ch) | `pack-update ftb:ID` | Modpack browser | ftb.rs 2 unit; qa StoneBlock 3 | PORT |
| 29 | Pack update with diff, kept user changes, rollback | `pack-update`, `pack-rollback` | none | modpack.rs 1 unit | PORT |
| 30 | Worlds list, zip backup, restore, auto-backup, prune | `worlds`, `backup*`, `restore` | Worlds tab | worlds.rs 3 unit; qa p5 | PORT |
| 31 | Screenshots list | `screenshots` | Worlds tab | none | PORT |
| 32 | Server list editor (servers.dat, NBT) | `server-list ...` | Servers tab | serverlist.rs 1, nbt.rs 2 unit | PORT |
| 33 | Server ping | `ping` | Servers tab | servers.rs 4 unit | PORT |
| 34 | Local server (vanilla, Paper, Fabric) and Geyser | `local-server ...` | none | localserver.rs 1, geyser.rs 1 unit | DROP (not a launcher job) |
| 35 | Bedrock on Linux via mcpelauncher: import APK, builds, use, update, launch, doctor | `bedrock-*` | Play (Bedrock instance) | bedrock.rs 14 unit; no real APK ever tested | PORT (smaller) |
| 36 | Bedrock worlds and packs (list, backup, export, import, enable) | `bedrock-world`, `bedrock-pack` | Worlds/Packs tabs | bedrock_worlds 2, bedrock_packs 2, bedrock_content 3 unit | PORT |
| 37 | Bedrock options, controllers | `bedrock-options`, `bedrock-controllers` | Options tab | bedrock_options 4, bedrock_pads 3 unit | MERGE |
| 38 | Windows official Bedrock locate/start | `bedrock-official` | none | bedrock_official.rs 2 unit; no Windows machine | DROP (untestable here) |
| 39 | Launch helpers: gamemode, MangoHud, PRIME, X11 fallback | `launch-options` | Options tab | wrappers.rs 6 unit | PORT |
| 40 | JVM presets | `jvm-preset` | Options tab | none found | MERGE with tune |
| 41 | Heap size suggestion | internal | Options tab | tune.rs 4 unit | PORT |
| 42 | Doctor (data folder, instances, Java, network) | `doctor` | none | doctor.rs 11 unit | PORT |
| 43 | Self-update with SHA-256 check and rollback | `update [--apply]` | Settings (check, auto) | update.rs 3 unit; qa p5-update-* (fake feed) | PORT |
| 44 | koko:// links | `uri` | desktop | uri.rs 2 unit | PORT |
| 45 | Settings (toml) | n/a | Settings page | settings.rs 3 unit | PORT |
| 46 | Lockfile (pin and verify) | `lock [--verify]` | none | lockfile.rs 1 unit | DROP (no user need shown) |
| 47 | Sync options.txt between instances | `sync-options` | none | optsync.rs 2 unit | DROP |
| 48 | Disk clean | `clean [--apply]` | none | clean.rs 1 unit | PORT |
| 49 | Network activity log | `activity` | none | none found | PORT (privacy feature) |
| 50 | Log share to mclo.gs (opt-in) | `logs-share` | none | share.rs 3 unit | DROP (third-party upload) |
| 51 | Crash report bundle with redaction | `crash-report` | none | export.rs 1 unit | PORT |
| 52 | Desktop notifications | `notify-test` | background | notify.rs 2 unit | DROP |
| 53 | Discord rich presence | none | background | none | DROP (extra dependency, privacy) |
| 54 | Shell completions | `completions` | none | generated | PORT |
| 55 | First-run setup | `setup` | Setup page | setup.rs 1 unit | PORT |
| 56 | Command palette (Ctrl+K) | n/a | palette | none (GUI) | PORT |
| 57 | Keyboard navigation | n/a | all | none (GUI) | PORT |
| 58 | Installer scripts, site | n/a | n/a | test-install.sh 31 checks | PORT (scripts only; site stays in old repo) |

## Claimed but not proven
- Bedrock launch: never tested with a real APK (no APK available). Code and unit tests only.
- CurseForge search/add: needs an API key; mock-tested only.
- GUI typed input: cannot be tested headless (iced ignores injected keys under Xvfb). Snapshot-only.
- Windows and macOS: build in CI only, never run by a person.
- 1.19-quilt, 1.16.4-forge 35.1.4, 1.7.2-forge, 1.7.9-legacyfabric: fail upstream, recorded in the old QA report. Not koko defects, but they stay known issues.

## Dropped (proposed, one line each)
- LiteLoader: 1.5.2 to 1.12.2 only, tiny user base, extra loader path to maintain.
- Mod loadouts: snapshot and undo already cover switching mod sets.
- Local server and Geyser: running servers is not what a launcher is for.
- Windows official Bedrock helper: no Windows machine to test it, so it could not be proven.
- Lockfile: no user need shown, one unit test only.
- Options sync: niche, one-off.
- Log sharing to mclo.gs: a third-party upload for a feature the crash bundle already covers.
- Desktop notifications and Discord presence: extra surface and a dependency for little value.

These drops are my judgment from the code. The user's brief lists no feature to keep that I dropped, but any of them can be restored.
