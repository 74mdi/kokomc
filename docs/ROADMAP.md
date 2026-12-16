# Roadmap: next version (0.0.15 and on)

Built from what is really open: qa/REPORT.md known issues and "Top 10 next steps", docs/FEATURES.md gaps, the owner's asks, and what the audits found. Each item has a size (S under half a day, M about a day, L several days) and a test route: CI (GitHub Actions can prove it), WIN (needs the owner to run the Windows test build), DESK (needs a real desktop or account).

Rules that stay: no history rewrite, no tag moves, pre-releases only until every FEATURES.md item is ported and tested or listed as a known issue, honest tested/untested labels.

## Done on branches, waiting for the owner's Windows result (PR #4)
- Native window drag, flat min/max/close, Windows exe icon, Linux app id. (WIN)
- 12 smaller fixes listed in docs/UI-BATCH.md items 46 to 57.

## Order by value
1. **Frameless window resize on Linux and macOS.** The window has no OS frame, so only Windows keeps its resize border. Add thin edge and corner handles that call the OS resize (winit drag_resize_window), skipped on Windows. M, DESK (Xvfb has no window manager, so only "it builds and starts" is provable in CI).
2. **DONE - GUI regression guard in CI.** The tour drives 43 screens at 1024x700 and 11 at 760x480, every step asserts the page, sheet, instance and tab it landed on, a click that does not register is retried once and counted, and the compare fails over a 40-pixel budget with diffs uploaded. Green against a baseline a different run produced: run 49383152246. Still open from it: the baseline is CI's renderer, so a local run can differ for environmental reasons - RUNBOOK says how to tell that from a regression.
3. **DONE, closed as measured.** Window in 54-61 ms and idle RSS about 26 MB, flat across 24 page switches, and the same numbers with a 30-instance, 2,971-file fixture as with three instances: the data size does not reach the first paint. There is nothing here worth optimising, so the item is closed rather than trimmed.
4. **DONE - the launch path end to end, without starting the game.** `kokomc launch NAME --print-command`
   resolves a real version, fetches the assets, picks a JRE and builds the command line, environment
   and warnings; scripts/launch-e2e.sh asserts twelve things about that plan. Proven in CI on 1.21.1
   (run 49419687044): temurin-21 JRE resolved, -Xms512M -Xmx4096M, main class, version, asset index
   and folder, classpath, cwd, environment, warnings, token redacted. It costs 917.7 MB of downloads,
   so it runs weekly (Mondays 04:00 UTC) and on demand rather than on every push. What it does not
   cover: the game process itself starting and ending, which still needs a machine with a GPU.
5. **Error paths with a headless GUI test.** Unit tests through the Slint testing backend that trigger each error toast so the compiled-only messages get real tests. Done so far: bad name, bad memory, bad java path, missing instance, a server name that is not a plain folder, a search that filters by loader and version, the delete that must be pressed twice, a delete refused while that game runs, a stale backup row, copying options from an instance onto itself, a second launch while one runs, and geyser on a server that is not Paper. Every one drives the real callback, asserts the words the window shows, and was proven able to fail by removing the guard on the box. They run inside `gui_suite` because Slint's platform is bound to one thread: three separate `#[test]` functions for the same windows failed three of sixty-one with "Could not initialize backend", a different three each run. Still open: the remaining toasts in the sheet and page flows. M, CI.
6. **DONE - run() split out of main.rs.** main.rs is 72 lines; the command line, handlers and dispatcher live in cli.rs. Its own commit (220499b), green on the tour and the guard against a baseline it did not produce (run 49377299992).
7. **Keyboard-only audit, rest of the app.** Done for the settings page, the new-instance sheet, the get-mods sheet, the command palette, and the accounts, java, bedrock, server and activity pages: each was driven under Xvfb with one screenshot per Tab stop. Nothing is unreachable and no page traps the keyboard. Two defects came out of it and are fixed: Ctrl+1..8 switched the page but left the cursor in the left rail (274a6ca), and the palette stayed open over a window whose cursor had already moved behind it (58b7890). The get-mods sheet and the pages keep the keyboard; the palette, being a popover, closes with it. Still unverified: the same walk on Windows, where the frame and title bar differ.
8. **Windows pause and resume.** One scoped unsafe call (NtSuspendProcess / NtResumeProcess) in the kokomc crate, documented. M, WIN.
9. **Technic and ATLauncher imports.** Parsers from the public formats. No sample packs to verify against, so unit-tested only and labelled so. Technic needs a build key and Solder support. L, CI (unit only) plus WIN/DESK for a real pack.
10. **Live checks nobody has run:** Microsoft sign-in with a real account, CurseForge with a real key, self-update and rollback against a real release, Bedrock with an imported APK, GPU renderer measurement. Each S to M, DESK (owner or his machines).

## Bugs and polish still open
- Fabulously Optimized and Vanilla Perfected on Minecraft 26.3 show "No supported graphics backend" under Xvfb. Narrowed: the sentence is the game's, not ours (it is nowhere in the source); the box is Mesa 25.0.7 software rasterizing under Xvfb; both packs ship a renderer mod. What is left to confirm is that the pack's renderer needs a newer OpenGL than llvmpipe advertises, which needs one launch on a real GPU (DESK), not more CI time.
- DONE - the mods tab has a per-file bar, not a status line. The row at kokomc/ui/main.slint:980 shows the counts, the file name when it reads as one, and a bar driven by mods-frac; gui.rs fills all three from the same line it parses (progress_parts), and names_a_file keeps hash-named asset objects out of the row because they tell a person nothing. names_a_file and progress_fraction already had tests; progress_parts got one now. What this does not cover: a launch started from the overview shows its own counts, file and bar on the activity row (gui.rs, the launch timer), and nothing in the mods tab mirrors it, which is the only reading of the original line that is still open.
- Hover and focus states for the new title bar controls under keyboard (they are mouse only by design). S, WIN.
- Licence choice for Slint (Royalty-free 2.0 default vs GPLv3) is the owner's decision, see docs/LICENSING.md.

## Not planned
Ely.by, authlib-injector, skin servers (owner decision). Downloading the Bedrock game (never; APK import only).
