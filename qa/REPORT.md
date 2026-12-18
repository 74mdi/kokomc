# kokomc v0.1.0 QA report

Written during development, not an outside audit. Everything here was run on one Linux x86_64 machine (4 cores, 8 GB, Mesa software GL, Xvfb) unless it says otherwise. A pass is the weakest claim that fits the evidence; the Evidence column says which.

## Size, old against new

| | Koko Launcher 0.3.2 (old) | kokomc (new) |
|---|---|---|
| Counted on | 2026-12-15 | 2026-12-15 |
| Files in git | 14,267 | 238 |
| Toolkit | iced | Slint 1.19.1 |

The full performance table, with how each number was taken, is in docs/PERFORMANCE.md.

## Launch sweep (real games, Xvfb, Mesa software GL, offline account)

A pass means: the main menu was reached with its buttons visible in the screenshot, the game stayed alive 20 s after that, and no crash report was written. Raw rows: `qa/results/vanilla-sweep.jsonl`, `qa/results/loader-sweep.jsonl`, `qa/results/mod-sweep.jsonl`, `qa/results/pack-sweep-run1.jsonl`, `qa/results/pack-sweep-run2.jsonl`.

| Set | Result | Evidence |
|---|---|---|
| Vanilla release versions 1.0 to 26.3 | 103 of 103 pass | automatic menu-button check on every screenshot, about 45 eye-checked |
| Loaders: Fabric 10, Quilt 3, Forge 9, NeoForge 4 | 26 of 26 pass | button check on all, 6 eye-checked, loader named on the title screen |
| Mods on Fabric 1.21.1 (27 popular mods, one each) | 27 of 27 pass | button check on all, 6 eye-checked |
| Modpacks: Fabulously Optimized 6.5.0, Vanilla Perfected, FPS, Create Plus (NeoForge), Cobblemon | 5 of 5 | Cobblemon has its own menu so it is a manual pass by eye |

Honest history of the sweep: the first run reported 103 of 103 but 14 rows were the red Mojang loading screen and 7 more were fade-ins or the white loading screen. The check was tightened (`qa/splashcheck.py`) and those rows were re-run. One mod set (Jade, JourneyMap, EMI) failed because `mods add` did not install Fabric API; that was a real bug, fixed, and the three now pass. One pack row failed once with "no instance named s" and passed on a re-run; I could not reproduce it.

## Parity with the old app

`tests/parity.sh` compares the launch plan (`--print-command`) of the old and the new binary. 8 of 8 identical: vanilla 1.8.9, 1.12.2, 1.16.5, 1.21.1, 26.1.2; Fabric 1.20.1; Forge 1.20.1; NeoForge 1.21.1. No game was started by the parity script. It only compares the planned command line.

## Unit and headless tests

- kokomc-core: 247 unit tests plus 7 edge-case tests (`kokomc-core/tests/edge.rs`: odd names, corrupt files, read-only folders; every case must fail with a clean error, never a panic). Clippy and fmt clean.
- GUI: one headless test (`kokomc/src/gui/tests.rs`) with a software-rendered test platform. It checks the first-run flag, creating an offline account and an instance, the palette, opening the instance page, settings persistence, that all 8 pages render non-blank, and that every button, tab and checkbox has an accessible label.
- CLI audit: `qa/cli-audit.sh` drives all 83 commands; 83 of 83 give the documented output shape and exit code.

## Features

| Area | Status | Evidence |
|---|---|---|
| Versions, download, Java, launch | PASS | unit tests, parity, the sweep |
| Offline accounts | PASS | unit tests, headless GUI test, sweep |
| Microsoft sign-in | UNTESTED | needs a real account |
| Instances, loaders | PASS | unit tests, sweep |
| Mods (Modrinth), packs (.mrpack) | PASS | unit tests, sweep |
| CurseForge | UNTESTED | needs an API key |
| Worlds, backups, servers list | unit tests only | |
| Bedrock | UNTESTED | needs the user's own APK |
| Self-update and koko:// links | unit tests only | update dialog never shown live |
| CLI with --json | PASS | `qa/cli-audit.sh`: 83 of 83 commands, including every --json variant |
| Get-mods browser (search, multi-select download, details pane) | PASS on Linux | live Modrinth: selected jars, a shader and a resource pack landed in the right dirs; details pane renders project readmes through the built-in markdown renderer (unit-tested) |
| Modpack direct install from the browser | compile-verified only | runtime path not exercised |
| Real per-item icons | unit-tested (jar icon reading), GUI visual check pending | Modrinth project icons cached on disk; jar-embedded icons; world icon.png; plain glyph fallback |
| Download progress bar | compile-verified only | CLI prints per-file progress when piped; GUI shows it in the activity row |
| GUI screens | built, screenshot-checked under Xvfb | keyboard-only traversal, reduce-motion test and reference-image diffs not done |

## NOT tested

Windows, macOS, arm64, a real GPU, the GPU renderer (`--features gpu`), Microsoft sign-in, CurseForge, Bedrock with a real APK, sound, the GUI play button driving a real launch, full disk, interrupted downloads, read-only folders, self-update and rollback on a real release.

## Known issues

- Fabulously Optimized and Vanilla Perfected built for Minecraft 26.3 showed "No supported graphics backend" under Xvfb and Mesa. Plain vanilla 26.3 starts there, so the 1.21.1 builds of those packs were tested instead. Narrowed since: that sentence is not in our source at all, so it is the game's own message, not something kokomc prints; the test box runs Mesa 25.0.7 as a software rasterizer under Xvfb; and both packs ship a renderer mod. The remaining link - that the pack's renderer wants a newer OpenGL than llvmpipe advertises - is still unconfirmed, and the way to settle it is one launch on a real GPU, not more time on this box.
- `kokomc/src/main.rs` is 72 lines: the command line, the subcommand handlers and the run() dispatcher live in cli.rs, cmds.rs, modscmd.rs and launchcmd.rs (220499b).
- The mods tab shows the launch progress stream in the activity row; it is a status line, not a per-file bar.

## Licence decision

kokomc is MIT. Slint is used under its Royalty-free 2.0 license, with the AboutSlint badge in About. This is the default and the owner's call. See docs/LICENSING.md.

## iced features not reproduced

None. Every feature of the old app exists in kokomc. The 8 that were nearly
dropped in the rewrite were restored instead and are listed in
docs/FEATURES.md with the surfaces each one actually has (most are CLI-first
with a GUI entry point).

## Top 10 next steps

1. Visual check of the real per-item icons in the GUI (code landed, screenshot pending).
2. Done: run() and the subcommand tree moved out of `kokomc/src/main.rs` into cli.rs (220499b).
3. Exercise the GUI play button against a real install.
4. Measure the GPU renderer on a machine with a real GPU.
5. Run the GUI on Windows and macOS (CI builds exist, nobody has run them).
6. Microsoft sign-in against a real account.
7. CurseForge path with a real API key.
8. Bedrock with a user-imported APK.
9. Live self-update and rollback against a real release.
10. Keyboard-only traversal and reduce-motion audit of the GUI.

## Keyboard (2026-12-06, Xvfb, xdotool)
- Tab starts at the filter box, then new instance, then each row button, with an accent border on the focused control. The title-bar min/max/close buttons are skipped by Tab.
- Bug found and fixed: Ctrl+K, Ctrl+N, Esc and Ctrl+1..5 did nothing while a button or toggle had focus (Slint does not bubble key events to a parent FocusScope). Controls now forward unhandled keys through a global. Verified for Ctrl+K from a focused button (screenshot). The other shortcuts use the same path and were not re-run one by one.
- Walk 2 (after 0.0.7, Xvfb): Ctrl+2 opens accounts, Ctrl+4 settings, Ctrl+5 about (checked live). On settings, Tab moves through the toggles and Space flips the focused one (offline mode flipped).
- Bug found: toggles showed no focus indicator, so the keyboard user could not see where focus was. Fixed: the focused toggle track gets a 2 px light border. Verified live on dark theme (first Tab) and offline mode (third Tab).
- Closed since: the new-instance wizard, mods browse, the server page, the bedrock page and the palette's actions have each been walked (the walks are recorded below and in docs/UI-BATCH.md).

## Keyboard walk: new-instance sheet
Bug (0.0.1 to 0.0.8): Ctrl+N or the "new instance" button opened the sheet but left keyboard focus on the page behind it, so typing and Tab did not reach the name field. Fixed after 0.0.8: opening the sheet focuses the name field. Checked in Xvfb: typed text lands in name, Tab moves to the version field. Tab order past the loader row and create button was not walked.

## Keyboard walk: server and bedrock pages
Server page: Tab reaches inputs and buttons with a visible focus border (Xvfb). Bedrock page had no controls (only a CLI hint); added an APK path input, label input and import button that run the CLI import. Tested in Xvfb: missing-file error path only. A real APK import was not run (no APK).

## Keyboard walk: get mods sheet
Tab moves between sheet controls with a visible focus border (close button reached after 5 Tabs; Xvfb, live Modrinth results). The search box was not focused when the sheet opened; that is fixed - the "get mods" button calls `q.focus()` in the click that opens the sheet (kokomc/ui/main.slint, the get mods button on the instance page), so typing lands in the box. Space/Enter on result checkboxes and details was not walked.

## Activity page: stop and retry
Launched old-school (1.8.9) in Xvfb, clicked "stop game": game closed, row shows "stopped", stop disabled, retry enabled. Retry clicked: the game relaunched.

## Keyboard walk: get mods sheet, Space/Enter
Space and Enter on a focused "details" button open the detail pane (works). The result checkboxes are not in the Tab order, so a mod cannot be selected for "download selected" by keyboard (gap, open). The detail pane text shows leftover markup from Modrinth descriptions ("&nbsp;", "Banner", "Divider" lines) (bug, open).

Follow-up (after 0.0.10): result checkboxes in get mods now take focus (visible border) and toggle with Space or Enter; verified live in Xvfb (a row got selected by keyboard). Detail pane: image alt text and "&nbsp;" and other entities are gone (unit-tested, seen live). Closed since: an image nested inside a link no longer leaves its markup behind - `image_inside_link_vanishes` in kokomc/src/markdown.rs asserts that "[![Essential](https://x/y.png)](https://z) Host with us" renders as "Host with us". Still open: tables show as raw pipes, which is the documented limit of the one-line row layout, not a bug.

## Keyboard walk: new-instance sheet, loader row (after 0.0.11)
Found: the loader tabs (vanilla, fabric, quilt, forge, neoforge) were not in the Tab order, so a loader could not be picked by keyboard; this also applied to every other tab row (instance tabs, get mods tabs). Fixed: tabs take focus with a visible border and Space/Enter selects (checked live: fabric focused and selected on the sheet). Still open: Tab continues past "create" into the page behind the sheet (focus is not trapped in sheets); the create button shows a focus border while disabled.

Follow-up (after 0.0.12 prep): the new-instance sheet now traps focus (Tab past the last control returns to the name field) and the disabled "create" button is skipped by Tab. Checked live in Xvfb. Shift+Tab backwards out of the name field and the get mods sheet are not trapped yet.

- 0.0.13 prep: tab rows had a regression in 0.0.12 (focus item covered the mouse area, so clicks only focused). Reordered; live click on instance "mods" tab switches the page again. Get mods sheet now traps focus: 30 Tabs stayed inside the sheet (Xvfb, tested).

- 0.0.13 prep: stop game did nothing during the download phase (SIGINT only handled once the game process existed). Found live on a fresh 1.16.5 data dir (2639 files). Fixed: prepare() races Ctrl+C. Re-tested live: stop at 987/2639 files shows "stopped", retry last launch resumes from the kept files and reaches "starting the game". The file-count bar was seen live for the first time (half filled at 1392/2639). Pause and a download-only control are still not built (known issue for v0.1.0).

- 0.0.14 prep: markdown tables in mod details. The |---| separator is dropped, a header row is shown as a heading, body rows are one line with cells joined by a middle dot. Unit-tested; seen live on Entity Culling (Modrinth). Long rows wrap in the narrow pane, so it is readable but not a real grid (a column layout needs a Slint table component; known limit).

- 0.0.14 prep: Shift+Tab out of the new-instance name field now wraps to "cancel" (reverse focus sentinel). Tested in Xvfb: Shift+Tab goes name, cancel, neoforge (disabled create skipped); 8 forward Tabs cycle back inside the sheet. The get mods sheet has no reverse trap yet.

- 0.0.14 prep: download progress now shows megabytes next to the file count ("downloaded 1351/2639 files, 169.1 of 380.0 MB") and the activity bar fills by bytes when the total is known (file count otherwise). Parser unit-tested; seen live on a fresh 1.16.5 data dir (bar about 44% at 169.1 of 380.0 MB). It is total progress, not a per-file bar: the core reports bytes across the whole batch, not per file.

- 0.0.14 prep: pause/resume for downloads (activity page). Pause is SIGSTOP on the launch process, resume is SIGCONT, offered only while files download (the running game is never paused). Linux only is tested: counters froze at 276/2639 files, 136.2 MB for 3 s, then resume continued to 1295 files, 168.0 MB. macOS shares the code path but was not run. Windows has no safe equivalent, so the button is never enabled there. Stop while paused sends SIGCONT after the interrupt (not tested separately). A very long pause may let server connections time out; stop and "retry last launch" resumes from the kept files.

- 0.0.14 prep: get-mods sheet reverse focus trap (zero-height FocusScope wraps Shift+Tab to "download selected"). Tested in Xvfb: 21 Shift+Tab presses from the search box moved through the tabs and result rows and never left the sheet. The exact wrap landing on "download selected" was not captured on screen (the result list scrolls).
- Technic and ATLauncher: the by-name path exists now (`kokomc import atl:NAME`, `kokomc import technic:NAME`; an ATLauncher SkyFactory4 import has been run). Still open: a pack from somebody's own Solder, and a Technic build that names its Forge version - both need a real pack, so they are WIN/DESK items.

- UI polish, instances page: cards are 58 px (were 84) with name and "version loader played" on two lines and the play button centered; the header subtitle no longer clips ("2 instances"), the active account moved to the footer hint, and the stale "Ctrl+1..5 pages" hint was dropped. Seen live on Xvfb, before and after compared.
- Measured on Xvfb (4 cores, software renderer, release build 19.6 MB): window appears in about 46 ms (budget 20 ms, NOT met on this box; Xvfb poll granularity included), idle RSS about 23 MB (budget 22 MB, slightly over; 17 MB of it is file-backed shared pages).

- UI polish, settings and about: the labels in the "new instances" rows share one 170 px column so the tabs line up, the save buttons are 72 px wide instead of stretching, and the Slint badge's "Version / https://slint.dev/" text was dark on dark (unreadable) and now reads (Palette color scheme set to dark; the badge draws white). Seen live on Xvfb, before and after compared. Only a Rust-free .slint change; the light theme path was not looked at.

- UI polish, java and server pages: the java hint no longer wraps a lone "21" onto a second line; the server page has a caption naming its three fields (name, minecraft version, kind). Seen live on Xvfb. Accounts and bedrock pages were reviewed and left as they are; the new-instance and get-mods sheets are next.
