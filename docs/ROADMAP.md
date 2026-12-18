# Roadmap: next version (0.0.15 and on)

Built from what is really open: qa/REPORT.md known issues and "Top 10 next steps", docs/FEATURES.md gaps, the owner's asks, and what the audits found. Each item has a size (S under half a day, M about a day, L several days) and a test route: CI (GitHub Actions can prove it), WIN (needs the owner to run the Windows test build), DESK (needs a real desktop or account).

Rules that stay: no history rewrite, no tag moves, pre-releases only until every FEATURES.md item is ported and tested or listed as a known issue, honest tested/untested labels.

## Done on branches, waiting for the owner's Windows result (PR #4)
- Native window drag, flat min/max/close, Windows exe icon, Linux app id. (WIN)
- 12 smaller fixes listed in docs/UI-BATCH.md items 46 to 57.

## Order by value
1. **DONE - frameless window resize on Linux and macOS.** Eight handles, 6 px on the edges and 12 px at the corners, sit in kokomc/ui/main.slint (from line 1622) with the matching mouse cursors, and the callback hands the drag to the OS through winit's drag_resize_window so it snaps like a native window. What was missing was a test of the mapping from the handle's string to the resize direction, which is a match with eight arms where a typo turns a corner into an edge and nothing else notices; that mapping is now a function of its own with a test over all eight and two unknown strings. Still not provable in CI: that a drag actually resizes, because Xvfb has no window manager.
2. **DONE - GUI regression guard in CI.** The tour drives 43 screens at 1024x700 and 11 at 760x480, every step asserts the page, sheet, instance and tab it landed on, a click that does not register is retried once and counted, and the compare fails over a 40-pixel budget with diffs uploaded. Green against a baseline a different run produced: run 49383152246. Still open from it: the baseline is CI's renderer, so a local run can differ for environmental reasons - RUNBOOK says how to tell that from a regression.
3. **DONE, closed as measured.** Window in 54-61 ms and idle RSS about 26 MB, flat across 24 page switches, and the same numbers with a 30-instance, 2,971-file fixture as with three instances: the data size does not reach the first paint. There is nothing here worth optimising, so the item is closed rather than trimmed.
4. **DONE - the launch path end to end, without starting the game.** `kokomc launch NAME --print-command`
   resolves a real version, fetches the assets, picks a JRE and builds the command line, environment
   and warnings; scripts/launch-e2e.sh asserts twelve things about that plan. Proven in CI on 1.21.1
   (run 49419687044): temurin-21 JRE resolved, -Xms512M -Xmx4096M, main class, version, asset index
   and folder, classpath, cwd, environment, warnings, token redacted. It costs 917.7 MB of downloads,
   so it runs weekly (Mondays 04:00 UTC) and on demand rather than on every push. What it does not
   cover: the game process itself starting and ending, which still needs a machine with a GPU.
5. **Error paths with a headless GUI test.** Unit tests through the Slint testing backend that trigger each error toast so the compiled-only messages get real tests. Done so far: bad name, bad memory, bad java path, missing instance, a server name that is not a plain folder, a search that filters by loader and version, the delete that must be pressed twice, a delete refused while that game runs, a stale backup row, copying options from an instance onto itself, a second launch while one runs, geyser on a server that is not Paper, a Bedrock instance with no imported game, a server that was never set up, a name that is not an instance, an instance that has never launched, and two instances with no option in common. Every one drives the real callback, asserts the words the window shows, and was proven able to fail by removing the guard on the box. They run inside `gui_suite` because Slint's platform is bound to one thread: three separate `#[test]` functions for the same windows failed three of sixty-one with "Could not initialize backend", a different three each run. The last two, a save and a delete, needed a filesystem made to fail on purpose: they now run against an
instance folder made read-only, assert the words the window shows, and check nothing was half-written. M, CI. One defect came out of this: copying options from an instance that had never launched put a raw filesystem path in the toast, so the guard now says to launch it once first.
6. **DONE - run() split out of main.rs.** main.rs is 72 lines; the command line, handlers and dispatcher live in cli.rs. Its own commit (220499b), green on the tour and the guard against a baseline it did not produce (run 49377299992).
7. **Keyboard-only audit, rest of the app.** Done for the settings page, the new-instance sheet, the get-mods sheet, the command palette, and the accounts, java, bedrock, server and activity pages: each was driven under Xvfb with one screenshot per Tab stop. Nothing is unreachable and no page traps the keyboard. Two defects came out of it and are fixed: Ctrl+1..8 switched the page but left the cursor in the left rail (274a6ca), and the palette stayed open over a window whose cursor had already moved behind it (58b7890). The get-mods sheet and the pages keep the keyboard; the palette, being a popover, closes with it. Still unverified: the same walk on Windows, where the frame and title bar differ.
8. **Windows pause and resume.** One scoped unsafe call (NtSuspendProcess / NtResumeProcess) in the kokomc crate, documented. M, WIN.
9. **Technic and ATLauncher imports - the by-name path is done, the rest needs a real pack.** `kokomc import atl:SkyFactory4` and `kokomc import technic:hexxit` are in the CLI (kokomc/src/cli.rs, the Import command's help names both), and an ATLauncher SkyFactory4 import has been run here. What is still untested is a pack from somebody's own Solder (`--solder`) and a Technic build that names its Forge version; both need a real pack, so they stay WIN/DESK, not CI.
10. **Live checks nobody has run:** Microsoft sign-in with a real account, CurseForge with a real key, Bedrock with an imported APK, GPU renderer measurement. Each S to M, DESK (owner or his machines). Self-update and rollback are no longer on this list: they were run on Linux against the real feed on 2026-12-18, from 0.1.18 to 0.1.20 and back with --rollback. What is left there is the wrong-checksum refusal and Windows and macOS.

## Bugs and polish still open
- Fabulously Optimized and Vanilla Perfected on Minecraft 26.3 show "No supported graphics backend" under Xvfb. Narrowed: the sentence is the game's, not ours (it is nowhere in the source); the box is Mesa 25.0.7 software rasterizing under Xvfb; both packs ship a renderer mod. What is left to confirm is that the pack's renderer needs a newer OpenGL than llvmpipe advertises, which needs one launch on a real GPU (DESK), not more CI time.
- DONE - the mods tab has a per-file bar, not a status line. The row at kokomc/ui/main.slint:980 shows the counts, the file name when it reads as one, and a bar driven by mods-frac; gui.rs fills all three from the same line it parses (progress_parts), and names_a_file keeps hash-named asset objects out of the row because they tell a person nothing. names_a_file and progress_fraction already had tests; progress_parts got one now. A launch started from the instance page shows the same counts, file and bar on the mods tab as one started from the list: checked in the window on 0.1.14, which closes the leftover this item used to carry.
- DONE - the title bar controls have hover and keyboard focus states. Hover was already there (background and glyph colour); focus was not, and the three controls could not be reached from the keyboard at all, which de18ad7 fixed with a focus scope, Space and Return, and an accent ring. Photographed under Xvfb in both themes: the ring is visible on minimise and on close, in the dark theme and the light one.
- DONE - the launch line names no file on a vanilla install, and the notes had claimed it did. The downloader
  did name a current file per job all along; `names_a_file` in kokomc/src/gui.rs dropped it, because a vanilla
  install's files are asset objects stored under their hashes and a hash tells a person nothing. `file_label`
  puts the kind in the hash's place now, so the row reads "downloaded 3843/3948 files, 827.2 MB of 917.7 MB ·
  assets", and a name a person can read is still shown as it is. Shipped in 0.1.14, photographed from the
  released binary at 980 and 760 wide. The leftover this item used to carry - that nothing in the mods tab
  mirrors a launch started from the instance page - is not there: the released 0.1.14 binary shows the same counts
  and "assets" there, photographed. What was still wrong after 0.1.14 is fixed in 0.1.15: the kind comes from
  the folder, so a pack says "mods" and not "assets".
- DONE - a pack's files carry real names, and the launch row names them. The 0.1.11 and 0.1.12 notes said every
  file in a pack download is named by its hash and that no frame could show a readable one; that was one pack
  format's behaviour written down as if it were all of them. A Technic import on 0.1.15 prints "files 53/55 ·
  mods/twilightforest-v1.18.1.zip", and with an offline account on that Hexxit instance the mods tab listed the
  real jars, the instance sitting on 1.5.2 Forge 7.8.1.738. The correction shipped in 0.1.16's notes, and the two
  old pages were left as they were.
- Licence choice for Slint (Royalty-free 2.0 default vs GPLv3) is the owner's decision, see docs/LICENSING.md.

## Not planned
Ely.by, authlib-injector, skin servers (owner decision). Downloading the Bedrock game (never; APK import only).
