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
| 13 | Instances: create, show, set, duplicate, rename, delete, groups, notes | `create`, `instance ...`, `list` | Instances page (delete sits in the overview with a two-step confirm) | instance.rs 7 unit | PORT |
| 14 | Instance shortcut (Linux .desktop) | `instance shortcut` | none | shortcut.rs 2 unit | PORT |
| 15 | Fabric, Quilt, LegacyFabric install | `create --loader` | Create | qa phase 2 | PORT |
| 16 | Forge, NeoForge install (installer jar) | `create --loader` | Create | forge.rs 10 unit; qa phase 2 | PORT |
| 17 | LiteLoader (1.5.2 to 1.12.2) | `create --loader` | none (no liteloader tab in the new-instance sheet) | liteloader.rs 3 unit | PORT (restored, CLI only) |
| 18 | Mods folder: list, enable, disable, duplicates, jar metadata, dependency check | `mods list/enable/disable/deps` | Mods tab | mods.rs 6 unit | PORT |
| 19 | Modrinth: search, add with dependencies, verify by hash | `mods search/add/verify` | Mod browser | modrinth.rs 2 unit; tests/modrinth_verify.rs | PORT |
| 20 | CurseForge (needs API key) | `mods cf-search/cf-add` | Mod browser | curseforge.rs 5 unit | PORT (key-gated, mock-tested only) |
| 21 | Safe mod updates with snapshot and undo | `mods update/undo` | Mods tab | modupdate.rs 1 unit | PORT |
| 22 | Mod loadouts | `mods loadouts` | none | loadouts.rs 1 unit | PORT (restored) |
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
| 34 | Local server (vanilla, Paper, Fabric) and Geyser | `local-server ...` | Server page | localserver.rs 1, geyser.rs 1 unit | PORT (restored) |
| 35 | Bedrock on Linux via mcpelauncher: import APK, builds, use, update, launch, doctor | `bedrock-*` | Play (Bedrock instance) | bedrock.rs 14 unit; no real APK ever tested | PORT (smaller) |
| 36 | Bedrock worlds and packs (list, backup, export, import, enable) | `bedrock-world`, `bedrock-pack` | Worlds/Packs tabs | bedrock_worlds 2, bedrock_packs 2, bedrock_content 3 unit | PORT |
| 37 | Bedrock options, controllers | `bedrock-options`, `bedrock-controllers` | Options tab | bedrock_options 4, bedrock_pads 3 unit | MERGE |
| 38 | Windows official Bedrock locate/start | `bedrock-official` | none | bedrock_official.rs 2 unit; no Windows machine | PORT (restored, UNTESTED on Windows) |
| 39 | Launch helpers: gamemode, MangoHud, PRIME, X11 fallback | `launch-options` | Options tab | wrappers.rs 6 unit | PORT |
| 40 | JVM presets | `jvm-preset` | Options tab | none found | MERGE with tune |
| 41 | Heap size suggestion | internal | Options tab | tune.rs 4 unit | PORT |
| 42 | Doctor (data folder, instances, Java, network) | `doctor` | none | doctor.rs 11 unit | PORT |
| 43 | Self-update with SHA-256 check and rollback | `update [--apply]` | Settings (check, auto) | update.rs 3 unit; qa p5-update-* (fake feed); real feed on Linux 2026-12-18: apply 0.1.18 to 0.1.20 and rollback | PORT |
| 44 | koko:// links | `uri` | desktop | uri.rs 2 unit | PORT |
| 45 | Settings (toml) | n/a | Settings page | settings.rs 3 unit | PORT |
| 46 | Lockfile (pin and verify) | `lock [--verify]` | overview buttons | lockfile.rs 1 unit | PORT (restored as kokomc.lock.json) |
| 47 | Sync options.txt between instances | `sync-options` | instance overview: copy options from another instance | optsync.rs 2 unit | PORT (restored) |
| 48 | Disk clean | `clean [--apply]` | none | clean.rs 1 unit | PORT |
| 49 | Network activity log | `activity` | none | none found | PORT (privacy feature) |
| 50 | Log share to mclo.gs (opt-in) | `logs-share` | logs tab: share log, preview, then upload or cancel | share.rs 3 unit | PORT (restored, still strictly opt-in: nothing uploads without --yes) |
| 51 | Crash report bundle with redaction | `crash-report` | none | export.rs 1 unit | PORT |
| 52 | Desktop notifications | `notify-test` | none; the GUI sends one on a crash exit code (compile + clippy only, never seen on a desktop) | notify.rs 2 unit | PORT (restored, notify-send/osascript/powershell, no new dependency) |
| 53 | Discord rich presence | none | settings toggle + lazy start on launch | presence.rs 1 unit (frame layout); real Discord untested | PORT (restored, hand-written IPC, off by default, needs own app id) |
| 54 | Shell completions | `completions` | none | generated | PORT |
| 55 | First-run setup | `setup` | Setup page | setup.rs 1 unit | PORT |
| 56 | Command palette (Ctrl+K) | n/a | palette | none (GUI) | PORT |
| 57 | Keyboard navigation | n/a | all | none (GUI) | PORT (cards, buttons, tabs, inputs take focus; Enter and Space act; arrows move between instance cards; Esc closes) |
| 58 | Installer scripts, site | n/a | n/a | test-install.sh 31 checks | PORT (scripts only; site stays in old repo) |

## Restored features: which surfaces actually exist (2026-12-05)

The 8 features the user asked to restore. CLI means the command works and is in
the every-command audit (83/83 clean). GUI means a visible control exists.
Test means automated coverage; "unit" = core unit test, nothing end-to-end.

| feature | CLI | GUI | test | honest status |
| --- | --- | --- | --- | --- |
| LiteLoader | `create --loader liteloader` | new-instance sheet tab | 3 unit (version resolve) | works on CLI; real LiteLoader game launch untested |
| mod loadouts | `mods loadouts save/apply/list/delete` | mods tab: name box, save loadout, apply loadout | 1 unit | CLI + GUI, clicked live |
| local server + Geyser | `local-server setup/run/geyser/list` | Server page | localserver 1, geyser 1 unit | CLI + GUI; vanilla 1.21.1 set up, start and stop clicked live; Paper 1.21.1 set up and started, Geyser and Floodgate added while it ran and loaded on the next start. A Bedrock player joining is untested |
| Windows official Bedrock | `bedrock-official` | none | 2 unit | UNTESTED: no Windows machine |
| lockfile | `lock [--verify]` | instance overview: pin mods, check pins | 1 unit + edge test; GUI buttons clicked live under Xvfb (no lockfile, pinned 2 mods, mods match) | CLI and GUI |
| options sync | `sync-options` | instance overview: copy options from another instance | 2 unit | CLI + GUI, clicked live with two test instances (4 options copied, backup written) |
| mclo.gs log share | `logs-share` (opt-in, shows redacted text, --yes uploads) | logs tab: share log, then upload or cancel | 3 unit | CLI + GUI; the preview was clicked live, the upload step never run (we do not upload without asking) |
| desktop notifications | `notify-test` | none; GUI sends a notice when the game exits with a non-zero code (signal kills stay quiet) | 2 unit | only the test command works; notify-send presence on a real desktop untested |
| Discord rich presence | none | settings toggle + app id, lazy start on game launch | 1 unit (IPC frame layout) | hand-written IPC, real Discord handshake untested |

None of these is full runtime parity, and several are CLI-only: the Windows
Bedrock helper, options sync from a script, notifications, Discord presence and
the lockfile have no window surface. Loadouts, options sync, log share and the
local server do (kokomc/ui/main.slint 1133, 1067, 1147 and the server page), so
an earlier version of this table saying they had none was wrong. What is still
missing from the owner's brief is the tasks panel, described below.

## Claimed but not proven
- Bedrock launch: never tested with a real APK (no APK available). Code and unit tests only.
- CurseForge search/add: needs an API key; mock-tested only.
- GUI typed input: cannot be tested headless (iced ignores injected keys under Xvfb). Snapshot-only.
- Windows and macOS: build in CI only, never run by a person.
- 1.19-quilt, 1.16.4-forge 35.1.4, 1.7.2-forge, 1.7.9-legacyfabric: fail upstream, recorded in the old QA report. Not koko defects, but they stay known issues.

## Dropped
Nothing. The user's call on 2026-12-05: port every feature of the old app, including the eight
I had proposed to drop (LiteLoader, loadouts, local server + Geyser, the Windows official
Bedrock helper, the lockfile, options sync, mclo.gs share, notifications + Discord presence).
All are back, each with its unit tests, marked UNTESTED where no machine here can exercise it
(Windows Bedrock helper, real Discord presence, a real notify-send desktop).

## Gaps against the owner's brief (checked in the code 2026-12-06)
Present: `doctor --bundle` (local zip, secrets removed), portable mode (a `kokomc-portable` file next to the exe), reduce-motion setting, Legacy Fabric and Babric names in the loader code, Bedrock stable/beta channel.
Man page: `kokomc man` prints roff built from the command tree (1 unit test, the roff text was read, never rendered with man (not installed here)).
Present and run against real packs: Technic and ATLauncher imports (`import technic:hexxit`, `import atl:SkyFactory4`). ATLauncher SkyFactory4 4.2.4 imported 202 mods with its configs unpacked and Forge from the manifest (docs/AUDIT.md), and a Technic Hexxit import on 0.1.15 fetched 55 files into an instance on 1.5.2 Forge 7.8.1.738 and named each file in the window.
Decided, not yet built: the tasks panel - a queue of tasks with per-row pause, cancel and retry, in docs/TASKS-PANEL.md. Also missing: per-screen reference-image diffs. The keyboard-only audit is done for the settings page, the new-instance sheet, the get-mods sheet, the palette and the accounts, java, bedrock, server and activity pages (docs/ROADMAP.md item 7); what remains untested there is the same walk on Windows.

## Update channel (0.0.6)

`kokomc update [--apply] [--channel stable|beta]` follows full releases (stable) or pre-releases too (beta); saved as `update_channel` in settings, default beta until v0.1.0. The GUI check reads the same setting. Tested live against GitHub (CLI, 1 unit test for the picker). GUI toggle in settings (include pre-releases), clicked live and kept after restart. Self-apply not run.

## Log share in the GUI (0.0.7)

Logs tab: "share log" previews (nothing is sent; it shows how many private items were removed), then "upload to mclo.gs" or "cancel". The preview was clicked live. The upload step reuses `kokomc logs-share --yes` and was not run from the GUI (no real upload made in testing). Options sync GUI is still missing.

## Options sync in the GUI (0.0.8)

Instance overview: type another instance's name or id and press "sync options". It copies fov, guiScale, renderDistance, resource packs and every key_* keybind, and keeps options.txt.bak. Clicked live with two test instances: 4 options copied, sound options untouched, backup written. Same core code as `kokomc sync-options`.

## Activity: stop and retry (after 0.0.9)
Activity page has "stop game" (sends Ctrl+C to the launch process so the game closes cleanly; Windows ends the process tree) and "retry last launch". A user stop shows "stopped", not "crashed". Pause is not built: downloads run in a child process without a pause protocol. Stop tested live on Linux with a real 1.8.9 launch; retry tested live (relaunched after a stop); Windows stop path compile-only (CI).

## Activity: download progress bar (after 0.0.10)
The launch row's bar fills by files downloaded (from the launch process's "downloaded A/B files" lines) instead of the sliding pulse. It is a file-count bar, not per-file bytes. The line parser is unit-tested. The bar render was not seen live: the test download finished before a screenshot (files were cached), so it is compile-only for the visual.

## Delete an instance from the window (0.0.43)

The overview tab ends with "delete instance". The first click arms it (the label turns red and reads "sure? worlds too"); a click at least 0.7s later deletes the folder and returns to the instances list with a toast. The arming lives in the launcher, not the button, so a habit double-click cannot wipe an instance before the label is read, and switching to another instance re-arms. Deleting is refused while that instance is running. Checked on Linux in the window: a double-click only armed it, a later click deleted "Old school" and left the other instance alone. Windows and macOS await real-machine confirmation.

The instances filter now says "Nothing matches <text>. Clear the filter to see every instance again." instead of claiming there are no instances at all.

## Microsoft sign-in from the window (0.0.44)

Accounts page: "sign in with microsoft" runs `kokomc login` as a child and streams its lines into the page, so the address and code Microsoft gives you are shown where you pressed the button. The window stays open while you finish, and the account list refreshes when the child exits. Settings has the "microsoft client id" field the flow needs; without it the page says to paste one there. `docs/microsoft-login.md` covers the app registration and every sign-in error.

Removing an account is a two-step click now (red "sure? sign-in goes", 0.7s apart), because a Microsoft account loses its saved refresh token on removal.

The theme choice is remembered (0.0.47): the "dark theme" switch in settings writes theme = "dark"/"light" to settings.toml, and the window reads it back at startup, so the app opens in the theme you left it in.

A sign-in that hangs can be stopped (0.0.45): a "cancel" button appears next to the sign-in button while a sign-in runs, stops the child process, and the page says "sign-in cancelled". The result of a stopped run is dropped, so it cannot overwrite the status line or rebuild the list afterwards.

Checked on Linux in the window: the button started the flow and the page reported the missing client id, and the armed remove asked and then removed the account. A completed sign-in against the real Microsoft servers has not been run (no account available here), and Windows and macOS await real-machine confirmation.

## Enter in the server form and the new-instance version field (0.0.48)

Enter in the server form's name or minecraft version field runs set up, the same callback the set up button runs, and stays inert while a server is running. Enter in the new-instance sheet's version field creates the instance, which the name field already did. The checks behind both are the ones gui.rs already had. Checked on Linux in the window: Enter with name probe and 1.21.1 wrote servers/probe/server.jar, Enter with an empty version showed "enter a Minecraft version", Enter with an empty name showed "server name must be a plain folder name", and Enter in the version field created entertest 1.21.1. Windows and macOS await real-machine confirmation.

## Changing an instance's version and loader from the window (0.0.49)

The overview tab carries a minecraft version field, tabs for vanilla, fabric, quilt, forge and neoforge, and an apply button that arms on the first click (danger, "sure? mods") and applies on the second; Enter in the version field applies at once. A loader change clears the stored loader version so the next launch resolves the newest build for the new loader. The page scrolls, since the section pushed the old last rows past the window. Checked on Linux in the window: 1.21.1 Vanilla to 1.20.1 Fabric by button and to 1.20.4 by Enter, with instance.cfg and the header following each change. Windows and macOS await real-machine confirmation.

## Pages that scroll (0.0.50)

The accounts page, the local server page and the activity page scroll now, so a long account list, several set-up servers or a pile of finished launches no longer push their controls past the bottom edge. Checked on Linux in the window with ten offline profiles on the accounts page; the server and activity pages are the same wrapper and are checked in CI only. Windows and macOS await real-machine confirmation.

## One confirmation for the version field (0.0.51)

Enter in the version field and the apply version button now share one confirmation: the first press arms it (the button turns red and reads "sure? mods"), the second press saves. Editing the version, picking another loader tab or opening another instance disarms it. Checked on Linux in the window; Windows and macOS await real-machine confirmation.

## The apply version button needs a version (0.0.52)

The apply version button is disabled while the version field is empty, and Enter in that field does nothing until a version is typed, the same rule the save button next to the name field follows. Checked on Linux in the window; Windows and macOS await real-machine confirmation.

## The save row explains itself (0.0.53)

The memory field takes an empty value or a number of MB, 512 or more. While the typed value cannot be saved, the save button is disabled, Enter does nothing and a line under the row says what the field wants. Checked on Linux in the window; Windows and macOS await real-machine confirmation.

## The first run takes Enter (0.0.58)

On the first instance step of the first run, Enter in the name or version field creates the instance, the same callback the create button runs, and it does nothing while either field is empty; a line under the fields says a name and a version are needed. The wizard box sizes to its content instead of a fixed 250px, so the line fits. Enter in the label field of the Bedrock import row starts the import when a path is filled in. Checked on Linux in the window; Windows and macOS await real-machine confirmation.

## Find, and clear the filter with Esc (0.0.59)

Ctrl+F switches to the instances page and focuses the filter field; it works from a text field too, since the filter is a window shortcut rather than a text command. Esc with nothing open clears the filter, and Esc still closes whatever sheet is open first. Checked on Linux in the window; Windows and macOS await real-machine confirmation.

## Enter in the filter, and a sheet that keeps your draft (0.0.60)

Enter in the instances filter opens the only instance the search leaves. Dismissing the new instance sheet, by Esc, the cancel button or a click beside it, keeps the typed name, version and loader tab; only a successful create clears them. Checked on Linux in the window; Windows and macOS await real-machine confirmation.

## Shortcuts survive Enter in the filter (0.0.61)

Opening an instance with Enter in the filter moves the keyboard back to the window, so Ctrl+N, Ctrl+K and the page keys keep working on the page that just opened. Checked on Linux in the window; Windows and macOS await real-machine confirmation.

## A pack install opens its instance (0.0.62)

Installing a modpack from the browse sheet now opens the instance the pack created instead of leaving you in the sheet. When one new instance appears, the sheet closes and its page is on screen; a multi-pack install stays in the sheet. Checked on Linux in the window; Windows and macOS await real-machine confirmation.

## Bedrock says when the game files are missing (0.0.63)

A Bedrock instance's overview shows the game build it will use, or "none yet" while no APK is imported, with a line pointing at the bedrock page where you import your own APK. kokomc still never downloads the game. Checked on Linux in the window for the empty case; the imported-build labels are covered by unit tests in CI; Windows and macOS await real-machine confirmation.

## The instance page fills the window (0.0.64)

The overview tab no longer stops at the width of its own table, so on a page with short details the rows, the fields and the button row at the bottom use the full width instead of being squeezed and clipped. Checked on Linux in the window; Windows and macOS await real-machine confirmation.

## Bedrock play points at the import (0.0.65)

Pressing play on a Bedrock instance with no imported game opens the bedrock page with a toast saying the game files are missing, instead of launching something that can only fail. Toasts size to their message up to 620px so the text is no longer cut off. A toast takes its own row above the footer instead of floating over the page: at 760 wide the
floating one covered the delete instance button, so the message and a control were drawn in the
same pixels. The row is as tall as the message, so the page above it shrinks and nothing can sit
under it at any width. Checked on Linux in the window; Windows and macOS await real-machine confirmation.

## Bedrock APK import

- Browse for the APK from the bedrock page instead of typing a path: the sheet opens at Downloads (or the folder of the path already typed), shows folders first and then .apk files, and a click fills the path box.
- The path box still takes a typed path; a missing file or a file that is not an .apk is refused with a plain sentence before the importer runs.

## Bedrock backend

- The bedrock page names the mcpelauncher backend as its own step and offers a single "download backend" button until it is installed; afterwards the usual check for update / update now pair returns.
- Play on a Bedrock instance with game files but no backend says so and opens that page instead of starting a launch that cannot work.

## Local server version

- The local server page fills its version box with the newest release from the cached version list, offers a newest button, and says what to type when nothing is cached.

## Microsoft sign-in

- The accounts page shows the device code on its own in large type while a sign-in runs, with a copy code button and an open the page button, instead of hiding it in a status sentence.
- An empty accounts page says what an offline profile and a Microsoft account each get you.
- The code disappears when the sign-in finishes, is cancelled or fails.

## Modpacks

- The modpacks tab says a pack installs as its own instance, labels its button install selected, and takes a typed FTB pack id or Modrinth slug in an install from code row.

## Packaging

- The flatpak job runs on a pinned ubuntu-24.04 image with universe enabled, because the ubuntu-latest image no longer carries the flatpak packages.

## An instance says which pack it came from (0.0.72)

A pack install records the pack name and version on the instance. The instance card names that pack where a plain instance names its loader, and the instance page's overview has a pack row: the name and version, or "not from a pack". The card's second line keeps clear of the play button and elides rather than running under it. `instance show` and `instance list --json` carry `pack` and `pack_version`. Checked in the window on Linux with a hand-written pack record; Windows and macOS await real-machine confirmation.

## First-run messages (0.0.73)

`launch` with no account points at the offline profile as well as the Microsoft sign-in, `import` names a path that does not exist, and `import --help` documents FTB ids and where to find them. An FTB pack (Skyfactory 2.5) was installed and launched through the CLI on Linux against the live API; the game itself stopped for want of a display in a headless shell. Windows and macOS await real-machine confirmation.

## Version suggestions (0.0.74)

The new instance sheet, an instance's version box and the local server page list matching Minecraft versions as you type, with the kind beside each (release, snapshot, old version). Releases come before snapshots and old builds, and versions that start with what was typed come before ones that only contain it. Clicking a suggestion fills the box; the arrow keys walk the list, Enter takes the highlighted row instead of submitting the form, and Escape closes it. The list comes from the Mojang manifest, which the launcher starts downloading at startup when the cache is missing; a box typed in before it lands is filled when it arrives, so one keystroke is enough. Checked in the window on Linux both against a cached list and against an empty data directory.

## Last launch survives a restart (0.0.75)

The activity page used to forget everything when the window closed: after a crash and a restart it said "nothing running" and "retry last launch" was disabled. The launcher now writes the last launch (instance, how it ended, the clock time) to a small file under `cache` as the launch starts and again when it ends, and reads it back at startup. The activity page names it above the list, and retry works straight after a restart. A record left at "running" because kokomc closed mid-game is worded as that, not as a result. Checked in the window on Linux with the v0.0.75 build through a launch, a stop, a restart and a retry; Windows and macOS await real-machine confirmation.

## Settings fits the window (0.0.76)

The settings page used to be taller than the default window: the microsoft id box, "check now", the backups and the author line sat below the bottom edge, and Tab could reach them without the page following, which left the focus ring off screen. The page is now two columns, toggles on the left and the rest on the right, with the right-hand labels and boxes tightened so both columns fit. Every control is on screen at the default size with no scrolling. Checked in the window on Linux with the v0.0.76 build through 26 Tab stops and a wheel pass; Windows and macOS await real-machine confirmation.

## Instance overview fits the window (0.0.77)

The overview tab of an instance had the same problem the settings page had: it was taller than the default window, so the "copy options from another instance" row sat below the bottom edge while Tab could still reach it. The details are now two columns, the java path and notes boxes share a row, and the page spacing is tighter, so the whole page is on screen at the default size. Checked in the window on Linux with the v0.0.77 build; Windows and macOS await real-machine confirmation.

## Instances scroll when there are many (0.0.78)

Past roughly fourteen instances the cards ran off the bottom of the instances page with no way to scroll to them, while Tab could still focus a card that was out of sight. The grid now scrolls with the mouse wheel, and when Tab or the arrow keys take focus to a card outside the view the list moves just enough to show it. Checked in the window on Linux with the v0.0.78 build and twenty instances; Windows and macOS await real-machine confirmation.

## Window size is remembered (0.0.79)

The launcher used to open a 980x640 window in the top left corner on every start. It now writes the window size and maximized state into its settings as the window closes, from the title bar close button and from a window manager close, and opens the same way next time; un-maximizing returns to the remembered size. Checked in the window on Linux with the v0.0.79 build by resizing, closing, reopening, then maximizing, closing and reopening; Windows and macOS await real-machine confirmation.

## The whole card scrolls into view (0.0.80)

The list from 0.0.78 only scrolled far enough to show the focused play button, so a card could still be cut by the bottom edge and the last row could be only half reachable. Focus now lands on the card itself, the play button is out of the Tab order, and a strip of air follows the last row, so every card arrives whole with space under it whether focus moved with Tab or the wheel reached the end. Enter on a focused card plays the instance; `o` or Ctrl+Enter opens it. Checked in the window on Linux with the v0.0.80 build and twenty instances; Windows and macOS await real-machine confirmation.

## Settings rows fit the window (0.0.81)

The jvm preset row on the settings page ended against the right edge of the default window, with the last tab touching the border, and the launch row was nearly as tight. The tabs are slightly narrower and those two rows sit closer, so both finish inside the page margin. Checked in the window on Linux with the v0.0.81 build at 980x640; Windows and macOS await real-machine confirmation.

## About page shows where things live (0.0.82)

More than half of the about page was empty below the Slint card, which sat in the middle of the sheet. The page is two columns now: name, version and attribution on the left, and a full-height panel on the right listing the version, the license, and the data folder, instances folder and settings path, with the Slint card at the bottom of the panel. Checked in the window on Linux with the v0.0.82 build; Windows and macOS await real-machine confirmation.

## Settings hints and about page filled out (0.0.83)

The curseforge key, microsoft id and discord app id boxes held hint sentences that the narrow fields cut in half; each box says "optional" now with the pointer on its own line underneath. The settings columns also ended a third of the page apart, so "check now" moved under the toggles to balance them. On the about page the full-height panel from 0.0.82 left a hole in the middle of the box: the panel hugs its rows with the Slint card under it, and the left column carries a keys list instead of air. Checked in the window on Linux with the v0.0.83 build; Windows and macOS await real-machine confirmation.

## New instance sheet fits its content (0.0.84)

The new instance sheet used a fixed height of 258px plus a row per version suggestion, so its cancel and create buttons could land outside the panel on the dimmed page. It sizes to its rows now, and the suggestion list makes the panel taller instead of pushing content out of it. Checked in the window on Linux with the v0.0.84 build; Windows and macOS await real-machine confirmation.

## Bedrock and server pages in two columns (0.0.85)

Both pages were a single column that ended near the top of the window. Bedrock puts game builds and the import row on the left with the mcpelauncher backend and its buttons on the right; the local server page keeps the setup form on the left and moves the EULA line, the cached-version hint and the status into a notes column. Checked in the window on Linux with the v0.0.85 build; Windows and macOS await real-machine confirmation.

## Activity page lists recently played instances (0.0.86)

When nothing is running, the activity page lists the instances you have played, most recent first, with the loader, version, playtime and a play button per row. It hides as soon as a launch or download row appears. Checked in the window on Linux with the v0.0.86 build; Windows and macOS await real-machine confirmation.

## Instance cards keep the playtime on a narrow window (0.0.87)

The card's second line used to be one string, so a narrow window sliced its tail and the playtime read "played..." with no number. Version, loader and playtime are laid out separately now: the loader drops out once a card is narrow, and the playtime is never cut. Checked at 800x520 and at the default size in the window on Linux with the v0.0.87 build; Windows and macOS await real-machine confirmation.

## Settings page cannot be clipped by a narrow window (0.0.88)

Under about 980px the settings page's right column used to run past the window edge, losing its save buttons, a tab and the end of the backups note. The window now stops at the width that page is laid out for, so nothing is clipped. Checked with a window manager that honours the minimum on Linux with the v0.0.88 build; Windows and macOS await real-machine confirmation.

## Settings stack into one column on a narrow window (0.0.89)

The two settings columns are separate components now, shown side by side above 900px wide and stacked below it, so the window can go back to its 760px minimum and a narrow or side-by-side window still shows every setting. The local server page stacks its notes under the setup form on the same narrow breakpoint. Checked at 800x600 and at the default size in the window on Linux with the v0.0.89 build; Windows and macOS await real-machine confirmation.

## A failed launch explains itself (0.0.90)

When a launch cannot start, the reason appears in a dialog in the window instead of only a desktop notice. The launcher waits for the launch's last stderr line before deciding, so a failure that happens at once keeps its message; a launch that never started is titled "the game did not start" and does not offer a logs button when no log exists. Verified in the window on Linux with the v0.0.90 build (play with no account); Windows and macOS await real-machine confirmation.

## Downloads honour the proxy setting (0.0.91)

`proxy` in settings.toml now reaches every download (game files, Java, mods) instead of being ignored. A launch that fails while a proxy is set names it, so a wrong or dead proxy is not mistaken for no internet. Checked on Linux with the v0.0.91 build (dead proxy fails with that message, cleared proxy downloads the version list); Windows and macOS await real-machine confirmation.

## The new instance sheet refuses a name that is taken (0.0.92)

Typing a name an instance already has shows "an instance called X already exists; pick another name" and holds the create button, instead of making a second instance whose card reads the same as the first. Checked in the window on Linux with the v0.0.92 build; Windows and macOS await real-machine confirmation.


## An install you can see and stop (0.1.38)

Every pack install and every mod download now goes up on the activity page as a row: the instance it touches, what it is fetching, and a cancel button. Closing the sheet no longer hides work that is still running. Cancel stops the child first (INT, then TERM, then KILL, waiting between them) and only then decides what to remove. A pack install's partial instance goes, but only when the importer itself named that path at the start. An import into an instance that already exists, and every mod download, leaves the instance alone and says what landed. When ownership is not known for certain nothing is deleted and the line says so. Checked in the window on Linux with the 0.1.38 build: a pack install cancelled while a second instance was created during it removed only the importer's own partial and left the second instance and every existing one; a mod download cancelled into an existing instance left the instance and its mods. Windows and macOS await real-machine confirmation.

## What the window showed (0.1.39)

Using the app as a person rather than working down a list found three defects in one pass.

Check pins on an instance with nothing pinned said "lockfile check failed: no lockfile yet, press pin mods first". Nothing had failed, and "check failed" is what a person reads as the app being broken. It says "nothing is pinned yet; press pin mods to pin this instance's files" now, and the failure wording stays for a check that really did fail.

The version field, apply version and the five loader tabs were the last thing in the instance body. The message row takes its height off that body, so with a message up on a 980x640 window the fold cut the field through the glyphs, the tabs were gone, and the action row sat right under the cut. The block now comes first, above the facts grid, so a short window cuts numbers instead of controls. Seen at 980x640 and 760x640 with a message up.

The About page cut its own attribution: a long version string widened the left column past its share, pushed the "this install" panel past the right edge, cut its values mid-glyph, and took the Slint logo, its version and the slint.dev link off the window with it. The left column now takes exactly what the panel leaves, the title elides, the panel tail-elides its version so the number stays readable at 760, and the logo is 64px below 820 wide. The attribution is whole at 760 and at 980. Checked on Linux at both widths; Windows and macOS await a real machine.

## A filter on the mods list, and an install you can watch (0.1.41)

The mods tab has a filter box, in the same place the instances list keeps its own. It
matches a mod's name, its version and its file name, and the count beside it follows the
same rule the instances header does: the total when nothing is filtered, "12 of 340 mods"
while a filter narrows the list, and a line that says nothing matches when it leaves
nothing, which is a different thing from an instance with no mods.

The activity row for an install leads with the bytes it has written while a download is
streaming, so a single large file no longer sits on "files 0/1" for its whole life; a pack
that does not declare sizes still shows the file count. A cancelled import says
"cancelled" rather than "failed", and removes only the instance the importer named when it
started, never one that was there before it.

## Saves that say saved, and a count that follows the filter (0.1.40)

A settings control used to write silently. Change a preset or a number, press save, and nothing on the page moved, so the only way to know it took was to leave the page and come back. Both setting handlers compare the value before and after the write now and put "saved" or "nothing changed" on the message row. Checked in the window on Linux: an unchanged jvm preset save said "nothing changed", and switching it to performance said "saved" with jvm_preset written to settings.toml. Windows and macOS await real-machine confirmation.

The instances header said "4 instances" over the one row a filter left, which reads like a miscount. It says "1 of 4 instances" while the filter hides something, and stays "4 instances" when it hides nothing; the same label is set after a delete. Renaming an instance with a filter on used to drop the filter, bringing every instance back while the box still held the query, so the row that had just been renamed out of the match stayed on screen; the filter on screen is re-applied now. Rename itself changes the display name only, never the folder: the id is the folder, so a second rename of an instance whose folder no longer matches its name still finds it. Checked in the window on Linux; Windows and macOS await real-machine confirmation.

## Activity: one row per import, and one at a time (0.1.42)

Starting a second install while one is running no longer folds both into a single activity row. Each import has its own row, its own state and its own cancel: the one holding the importer reads "installing" and leads with the bytes it has written, the one behind it reads "queued" and "waiting for <name> to finish" until its turn comes, and when the running import finishes the next one starts by itself. Cancelling a queued import takes the row away, starts nothing, leaves no folder or .part behind, and says "cancelled <name> before it started; nothing was downloaded". The design is in docs/IMPORTS.md. Checked in the window on Linux on the tree that became this build with two packs over a throttled local server; Windows and macOS await real-machine confirmation.

## The browse sheet clears its ticks when an install starts (0.1.43)

"Install selected" in the Modrinth browse sheet used to leave every tick in place, so a second press re-installed the pack that was already installing and left a duplicate instance (`essential-sodium` and `essential-sodium-2` from one ticked row). The ticks clear when the press starts an install, and what is installing stays on the activity page with its own row and cancel. With nothing ticked the button is unavailable. Checked on Linux in the window; Windows and macOS await real-machine confirmation.

## The browse sheet and the activity page agree about a queued batch (0.1.44)

A second "install selected" press while a pack was installing produced a batch the activity page called "queued, waiting for X to finish" and the sheet called "installing 1 pack…". Both now take the sentence from the batch's own row, and the sheet keeps it on a note line above the running batch's bytes so it stays readable until the batch's turn comes. Checked on Linux in the window; Windows and macOS await real-machine confirmation.
