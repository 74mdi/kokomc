# Roadmap: next version (0.0.15 and on)

Built from what is really open: qa/REPORT.md known issues and "Top 10 next steps", docs/FEATURES.md gaps, the owner's asks, and what the audits found. Each item has a size (S under half a day, M about a day, L several days) and a test route: CI (GitHub Actions can prove it), WIN (needs the owner to run the Windows test build), DESK (needs a real desktop or account).

Rules that stay: no history rewrite, no tag moves, pre-releases only until every FEATURES.md item is ported and tested or listed as a known issue, honest tested/untested labels.

## Done on branches, waiting for the owner's Windows result (PR #4)
- Native window drag, flat min/max/close, Windows exe icon, Linux app id. (WIN)
- 12 smaller fixes listed in docs/UI-BATCH.md items 46 to 57.

## Order by value
1. **Frameless window resize on Linux and macOS.** The window has no OS frame, so only Windows keeps its resize border. Add thin edge and corner handles that call the OS resize (winit drag_resize_window), skipped on Windows. M, DESK (Xvfb has no window manager, so only "it builds and starts" is provable in CI).
2. **GUI regression guard in CI.** Keep the screenshot tour, store a baseline per screen, fail the build when a screen changes by more than a small pixel threshold, upload diffs. This is the "per-screen reference-image diffs" gap. M, CI.
3. **Startup and memory.** Measured: window about 46 ms on Xvfb (budget 20 ms), idle RSS 27 MB on the CI runner (budget 22 MB). Profile first (KOKOMC_TIMING, smaps), then trim: lazy-build pages that are hidden, drop unused fonts and Slint features, skip work before first paint. M, CI (trend numbers from the shots job, not the budget machine).
4. **Play-button end-to-end in CI.** Create an instance, press play under Xvfb with Mesa, assert the game process starts and the activity row ends "finished" or "stopped". Catches launch regressions before a release. M, CI.
5. **Error paths with a headless GUI test.** Unit tests through the Slint testing backend that trigger each error toast (bad name, bad memory, bad java path, missing instance) so the 18 compiled-only messages get real tests. M, CI.
6. **Split the run() dispatcher** out of kokomc/src/main.rs (still one large function). Pure refactor, covered by the existing 250+ tests and the CLI audit. M, CI.
7. **Keyboard-only audit, rest of the app.** Done for the settings page, the new-instance sheet, the get-mods sheet, the command palette, and the accounts, java, bedrock, server and activity pages: each was driven under Xvfb with one screenshot per Tab stop. Nothing is unreachable and no page traps the keyboard. Two defects came out of it and are fixed: Ctrl+1..8 switched the page but left the cursor in the left rail (274a6ca), and the palette stayed open over a window whose cursor had already moved behind it (58b7890). The get-mods sheet and the pages keep the keyboard; the palette, being a popover, closes with it. Still unverified: the same walk on Windows, where the frame and title bar differ.
8. **Windows pause and resume.** One scoped unsafe call (NtSuspendProcess / NtResumeProcess) in the kokomc crate, documented. M, WIN.
9. **Technic and ATLauncher imports.** Parsers from the public formats. No sample packs to verify against, so unit-tested only and labelled so. Technic needs a build key and Solder support. L, CI (unit only) plus WIN/DESK for a real pack.
10. **Live checks nobody has run:** Microsoft sign-in with a real account, CurseForge with a real key, self-update and rollback against a real release, Bedrock with an imported APK, GPU renderer measurement. Each S to M, DESK (owner or his machines).

## Bugs and polish still open
- Fabulously Optimized and Vanilla Perfected on Minecraft 26.3 show "No supported graphics backend" under Xvfb (cause unconfirmed). S to investigate, CI.
- Mods tab shows launch progress as a status line, not a per-file bar. S, CI.
- Hover and focus states for the new title bar controls under keyboard (they are mouse only by design). S, WIN.
- Licence choice for Slint (Royalty-free 2.0 default vs GPLv3) is the owner's decision, see docs/LICENSING.md.

## Not planned
Ely.by, authlib-injector, skin servers (owner decision). Downloading the Bedrock game (never; APK import only).
