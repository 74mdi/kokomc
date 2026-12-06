# kokomc 0.0.9 (pre-release)

Ninth public build of kokomc, the Slint rewrite of Koko Launcher.
Koko Launcher by 7amdi (https://7amdi.is-a.dev), inspired by Prism Launcher.
The GUI is built with Slint under the Slint Royalty-free License 2.0 (see docs/LICENSING.md; the licence choice is still an open owner decision).

## Fixed since 0.0.8

- The new-instance sheet (Ctrl+N or the "new instance" button) left keyboard focus on the page behind it, so typing and Tab never reached the name field. This was present in 0.0.1 to 0.0.8. Opening the sheet now focuses the name field. Checked live: typed text lands in the name field and Tab moves to the version field.
- The bedrock page named a wrong CLI command. It now names `kokomc bedrock-import`.

## New since 0.0.8

- Bedrock page: an APK path input, a label input and an import button. It runs the same import as the CLI. Never downloads the game. Only the missing-file error was checked live.

## Not tested

A real Bedrock APK import has not been run. Windows and macOS builds and the Windows installer are built by CI only; nobody has run them. Microsoft sign-in and CurseForge are untested. `kokomc update --apply` has not been run and there is no rollback. Technic and ATLauncher imports are not built. The keyboard-only walk covers settings, the new-instance sheet, the server page and the shortcuts; mods browse is not walked. See qa/REPORT.md.
