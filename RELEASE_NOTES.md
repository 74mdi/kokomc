# kokomc 0.0.15 (pre-release)

Fifteenth public build of kokomc, the Slint rewrite of Koko Launcher.
Inspired by Prism Launcher.
The GUI is built with Slint under the Slint Royalty-free License 2.0 (see docs/LICENSING.md; the licence choice is still an open owner decision).

## Fixed since 0.0.14

- Esc and Ctrl+K did nothing while a text field had focus (seen in a virtual display); Ctrl+N and Ctrl+1 to 8 share the fix (compiled only).
- Esc did not close the get mods sheet. Seen in a virtual display.
- Shortcut focus was lost after closing a sheet. Seen.
- Ctrl+3 to Ctrl+5 jumped to the wrong pages; bedrock, activity and server now have shortcuts (Ctrl+1 to 8 follow the left rail). Seen.
- Window drag on Windows was glitchy: the old code moved the window itself from window-relative mouse coordinates. The title bar now hands the move to the OS. Code-reasoned and built by CI; NOT verified on Windows.
- The Windows exe had no icon, so Explorer and shortcuts showed a blank one. It now embeds the K icon. Built by CI; NOT verified on Windows. Linux windows now set their app id to match the launcher entry (not tested on a real desktop).
- Instance folder names avoid Windows device names (CON, NUL, COM1 ...) and are capped at 48 characters. Unit-tested.
- Saving instance details with an empty name or a java path that is not a file now says so up front.
- Mouse clicks on tabs no longer leave a keyboard focus frame (compiled only). "1 results" now reads "1 result" and row icons in worlds and mods are centred (seen). Small sizes read "40 KB" instead of "0 MB" (unit-tested).
- 18 error messages now say what failed instead of showing a bare OS error (compiled only, no failure triggered).

## Added since 0.0.14

- New K logo: one colour, flat arms, no ring. In the app, the window icon and the Windows icon. Seen in the app; the Windows icon is generated, not seen.
- Total play time across all instances on the activity page ("total played 3 h 00 min across 2 instances"). Unit-tested and seen. CLI: `kokomc playtime`.
- Backups: `kokomc backup-instance <id>` zips a whole instance (mods, configs, saves; world backups left out). `kokomc backup-settings` zips settings (accounts left out, they hold tokens). Both have buttons in the app (instance overview, settings). Unit-tested; the CLI ran on a test folder; the app buttons were not clicked.
- Author credit now shows only at the bottom of Settings. Removed from About, README and these notes.
- New title bar: flat min, max and close as plain text, close turns red on hover. Seen in a virtual display.
- LiteLoader tab in the new-instance sheet (it existed only on the CLI).
- Activity history shows how long each launch ran. Unit-tested; row not seen on screen.
- Empty states say what to do next. Footer shows the real shortcuts.
- docs/UI-BATCH.md lists all 57 changes with seen or compiled-only per item. docs/ROADMAP.md lists what comes next.

## Known issues

- Windows drag, the Windows icon and the new title bar are unverified on a real Windows machine.
- No pause on Windows. macOS shares the Linux code but was not run.
- Window appears in about 46 ms on a virtual display (budget 20 ms) and idles near 27 MB on the CI runner (budget 22 MB). Not fixed yet.
- The download bar is one bar for the whole batch. Mod-detail tables are rows, not columns.

## Not tested

Windows and macOS GUI runtime and the Windows installer (built by CI only). Microsoft sign-in, CurseForge, `kokomc update --apply` and a real Bedrock APK import. Technic and ATLauncher imports are not built.
