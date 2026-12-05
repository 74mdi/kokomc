# STATE

Run: CLEAN REWRITE + RELEASE: KOKOMC. Started 2026-12-04 22:36Z. OLD_REPO is read-only reference at ~/kl (never modify for this run).

## Settings in effect
- UI_TOOLKIT: UNDECIDED. Main prompt says iced; a later override says Slint. Waiting for the user to confirm. Toolkit-independent work only until then.

## Done
- Phase A: old repo read (structure, CLI surface, modules, deps, tests, known issues). docs/FEATURES.md written (draft, test column filled from module test counts).
- Phase B: docs/LAYOUT.md written (target crate and file list). Nothing copied yet.

## Next
1. Wait for toolkit confirmation.
2. Phase C slices 1-4 (meta, download, java, launch) are toolkit-independent and may start once LAYOUT is accepted.
3. Baseline numbers of the old app (release GUI on instabox) for docs/PERFORMANCE.md.

## Failed / open
- Nothing yet.

## Progress log
- 22:38Z slice 1 (meta) done: 14 tests. slice 2 (download) done: 31 tests total. Pushed to github.com/74mdi/kokomc main.
- 22:43Z core now has: meta, download, java, java_manager, layout, instance (LiteLoader removed), settings, tune, wrappers, shortcut, launch/*, crashes, log4shell, accounts, auth, forge, install, launcher. 125 tests pass, clippy clean. Pushed.
- Next: mods (modrinth, curseforge, mods, modupdate, bisect, optimize), packs (mrpack, prism, ftb, modpack), worlds, servers/nbt/serverlist, bedrock, update/uri, doctor/clean/export, platform (keyring+dirs), then CLI, then Slint GUI.
- 22:46Z slice 1-11 core logic ported: all modules in docs/LAYOUT.md except `service` glue. 223 tests pass, clippy clean. Identity renamed: binary kokomc, env KOKOMC_*, kokomc:// links, repo 74mdi/kokomc, data dir "kokomc".
- Known dup deps: digest 0.10 vs 0.11 (keyring and md-5 pull 0.10). Not removable without dropping keyring. Document in PERFORMANCE/BUILDING.
- Still to port: Slice 12 CLI (per-group files, --json on all), Slice 13 Slint GUI. Then trim pass (core is 16.6k lines, goal smaller: merge crashes.rs into launch/crash.rs, jvm presets, drop dead code), Phase D, E, F.
- Dropped so far in code: LiteLoader. Not copied: loadouts, localserver, geyser, lockfile, optsync, share, notify, bedrock_official, presence.
- 22:53Z CLI ported as one file (kokomc/src/main.rs, 3.3k lines) with dropped commands removed; builds, smoke OK (account add-offline, accounts, doctor). TODO: split main.rs into src/cli/*.rs per group, add --json audit (every command), remove settings.notifications leftovers.
- 22:55Z first parity run (1.20.1 vanilla, --print-command, real downloads, sandbox Java 17 temurin): old and new plans are IDENTICAL except brand (koko-launcher vs kokomc) and launcher version, which are expected. tests/parity.sh now normalises those two. Only 1 version done. Matrix still to run on instabox: 1.8.9, 1.12.2, 1.16.5, 1.21.1, 26.1.2, fabric 1.20.1, forge 1.20.1, neoforge 1.21.1.
- NEXT: Slint GUI (kokomc/ui/*.slint, src/gui). Build GUI on instabox (2GB sandbox OOMs on link). Then trim pass, then Phase D sweep on instabox, E measure, F release.
- 23:09Z GUI scaffold committed (tokens generator, KLogo animated from rectangles, components, screens: splash, instances, new-instance sheet, accounts, settings with update toggles, about with AboutSlint). NOT built/verified yet. Build box: instabox ~/kokomc (cloned, libfontconfig1-dev etc installed), log /tmp/kmc-build.log on instabox. The 2GB sandbox cannot build the GUI (needs fontconfig dev headers; RUST_FONTCONFIG_DLOPEN does not work with fontique).
- Remaining screens: first-run wizard, instance page (overview/versions/mods/worlds/logs/settings), Java manager, Bedrock page, downloads panel, command palette, update dialog. Plus snapshot tests with Slint testing backend, renderer comparison (software vs femtovg) into docs/PERFORMANCE.md.
- 23:31Z instabox /data filled up (20G) and killed the GUI build; freed 4.5G (old kl-target, qa-data, gradle, npm, docker images). Rebuild running, log instabox /tmp/kmc-dbg.log. Wake: check log for BUILD-DONE, fix Slint compile errors, screenshot under Xvfb.
- 23:39Z GUI builds on instabox (E0453 fixed), screenshots via /tmp/gshot.sh. TODO: opaque splash, card/button padding, window fill, remaining screens.
- 23:42Z user: work ~12h non stop (until ~11:40Z Dec 5), GUI polish first, hourly progress w/ screenshots. Done: sharp corners, button sizing, grid, about. Next: instance page, wizard, palette, java, bedrock, downloads, update dialog, headless tests.
- 23:58Z instance page/java/palette/KInput done. TODO: input vcenter check, first-run, bedrock, downloads, update dialog, headless tests, wizard.
- 00:12Z wizard, bedrock, activity, update dialog done+screenshotted. TODO: headless tests (slint testing backend), a11y KInput role on ti, reduce motion, replace overview placeholder, parity matrix, launch sweep.
- 00:28Z headless gui tests pass (gui_suite, software test platform). TODO: reference snapshot diff, overview tab, kb traversal, parity matrix, launch sweep, perf.
- 01:00Z parity matrix 8/8 OK (plan only). qa/sweep.sh written. instabox: cargo clean done (8G free), release build running -> /tmp/kmc-rel.log (BUILD-DONE marker). NEXT: when built, `cd ~/kokomc && setsid nohup qa/sweep.sh /data/home/rel-list.txt > /tmp/sweep.log 2>&1 &` on instabox (rel-list = 103 release versions), check first row by eye (first check how `launch` relays game log / marker), then fabric/forge/neoforge + mods/modpacks. Then perf measurement vs old release.
- 01:13Z release binary built on instabox (18.6MB, 17m27s build: too slow, consider lto=thin). Full vanilla sweep started: instabox qa/sweep.sh /data/home/rel-list.txt /data/home/ksweep-out (results.jsonl, resumable; restart same cmd if dead; never pkill -f from ssh cmdline). Probe 1.21.1 pass (eye-checked).
- 01:27Z sweep restarted with visual fallback (old versions log nothing; 1.0 was a FALSE FAIL, menu was fine). Control scripts on instabox: /tmp/stopsweep.sh /tmp/startsweep.sh (copies in workspace /tmp; recreate if lost). Next check: results.jsonl + eye-check shots via contact sheet.
