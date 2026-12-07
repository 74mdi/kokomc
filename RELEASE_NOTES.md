# kokomc 0.0.14 (pre-release)

Fourteenth public build of kokomc, the Slint rewrite of Koko Launcher.
Koko Launcher by 7amdi (https://7amdi.is-a.dev), inspired by Prism Launcher.
The GUI is built with Slint under the Slint Royalty-free License 2.0 (see docs/LICENSING.md; the licence choice is still an open owner decision).

## Added since 0.0.13

- Pause and resume for downloads (activity page). Pause is SIGSTOP/SIGCONT on the launch process and is offered only while files download. Checked live on Linux: the counters froze, then resume continued. Stop while paused also works (checked live).
- The download bar now fills by bytes and shows "downloaded N/M files, X of Y MB". Checked live.
- Mod details: markdown tables show as rows instead of raw pipes (unit-tested, seen live). Not a column grid.

## Fixed since 0.0.13

- Shift+Tab no longer leaves the new-instance sheet (checked in a virtual display) or the get mods sheet (21 presses stayed inside the sheet; exact wrap target not captured on screen).

## Known issues

- No pause on Windows (no safe equivalent without unsafe code). macOS shares the Linux code but was not run.
- The download bar is one bar for the whole batch, not one per file.
- Mod-detail tables are rows, not aligned columns.
- A very long pause may time out server connections; stop then "retry last launch" resumes from kept files.

## Not tested

The Windows stop path is compile-only (CI). A real Bedrock APK import has not been run. Windows and macOS builds and the Windows installer are built by CI only; nobody has run them. Microsoft sign-in and CurseForge are untested. `kokomc update --apply` has not been run and there is no rollback. Technic and ATLauncher imports are not built (deferred, open choice). See qa/REPORT.md.
