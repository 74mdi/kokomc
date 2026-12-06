# kokomc 0.0.7 (pre-release)

Seventh public build of kokomc, the Slint rewrite of Koko Launcher.
Koko Launcher by 7amdi (https://7amdi.is-a.dev), inspired by Prism Launcher.
The GUI is built with Slint under the Slint Royalty-free License 2.0 (see docs/LICENSING.md; the licence choice is still an open owner decision).

From 0.0.6 on, the in-app update check finds new releases. Users on 0.0.1 to 0.0.5 had to install 0.0.6 by hand (see the 0.0.6 notes).

## Fixed since 0.0.6

- Settings: the Discord app id row ran off the right edge of the window. It now fits.
- Settings: "install updates automatically" did nothing (no code read it) but looked like it did. It is removed, and the stored default is now off.

## New since 0.0.6

- Settings has an "include pre-releases (beta channel)" switch for the launcher update channel. Clicked live and kept after a restart.
- Logs tab has "share log": it first shows how many private items were removed, then "upload to mclo.gs" or "cancel". The preview was clicked live. The upload click was not run from the GUI, so no log was sent in testing.

## Not tested

Windows and macOS builds and the Windows installer are built by CI only; nobody has run them. Microsoft sign-in, CurseForge and Bedrock with a real APK are untested. `kokomc update --apply` has not been run and there is no rollback. See qa/REPORT.md.
