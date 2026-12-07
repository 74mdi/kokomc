# kokomc 0.0.13 (pre-release)

Thirteenth public build of kokomc, the Slint rewrite of Koko Launcher.
Koko Launcher by 7amdi (https://7amdi.is-a.dev), inspired by Prism Launcher.
The GUI is built with Slint under the Slint Royalty-free License 2.0 (see docs/LICENSING.md; the licence choice is still an open owner decision).

## Fixed since 0.0.12

- Mouse clicks on tab rows (instance tabs, get mods tabs, loader picker) did nothing in 0.0.12 (a bug I introduced there; 0.0.12 has a known-issue note). Clicks work again. Checked live on the instance "mods" tab.
- "stop game" was ignored while files were downloading (0.0.1 to 0.0.12). It now ends the launch within seconds, and "retry last launch" resumes from the files already downloaded. Checked live on a fresh 1.16.5 data dir (2639 files).
- Focus no longer escapes the new-instance sheet and the get mods sheet with Tab, and Tab skips the disabled "create" button. Checked live.
- The activity download bar (files downloaded) was seen live for the first time and fills as expected.

## Known issues

- Shift+Tab out of the name field in the new-instance sheet is not trapped.
- Tables in mod details show as raw pipes.
- No pause for downloads and no download-only controls (stop and retry exist). Download progress counts files, not bytes.

## Not tested

The Windows stop path is compile-only (CI). A real Bedrock APK import has not been run. Windows and macOS builds and the Windows installer are built by CI only; nobody has run them. Microsoft sign-in and CurseForge are untested. `kokomc update --apply` has not been run and there is no rollback. Technic and ATLauncher imports are not built. See qa/REPORT.md.
