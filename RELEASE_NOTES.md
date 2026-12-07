# kokomc 0.0.10 (pre-release)

Tenth public build of kokomc, the Slint rewrite of Koko Launcher.
Koko Launcher by 7amdi (https://7amdi.is-a.dev), inspired by Prism Launcher.
The GUI is built with Slint under the Slint Royalty-free License 2.0 (see docs/LICENSING.md; the licence choice is still an open owner decision).

## Fixed since 0.0.9

- The get mods sheet did not focus its search box when opened (0.0.1 to 0.0.9), so typing needed a click first. It now takes focus. Checked live.

## New since 0.0.9

- Activity page: "stop game" closes a running game cleanly (Ctrl+C to the launch process; on Windows the process tree is ended) and "retry last launch" starts the last instance again. A user stop shows "stopped", not "crashed". Stop checked live on Linux with a real 1.8.9 launch. The retry button was not clicked.
- There is no pause button: downloads run in a child process without a pause protocol.

## Not tested

The Windows stop path is compile-only (CI). A real Bedrock APK import has not been run. Windows and macOS builds and the Windows installer are built by CI only; nobody has run them. Microsoft sign-in and CurseForge are untested. `kokomc update --apply` has not been run and there is no rollback. Technic and ATLauncher imports are not built. See qa/REPORT.md.
