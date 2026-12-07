# kokomc 0.0.11 (pre-release)

Eleventh public build of kokomc, the Slint rewrite of Koko Launcher.
Koko Launcher by 7amdi (https://7amdi.is-a.dev), inspired by Prism Launcher.
The GUI is built with Slint under the Slint Royalty-free License 2.0 (see docs/LICENSING.md; the licence choice is still an open owner decision).

## Fixed since 0.0.10

- Get mods: result checkboxes could not be reached with Tab, so a mod could not be selected by keyboard. They now take focus with a visible border and toggle with Space or Enter. Checked live.
- Get mods details: Modrinth descriptions showed "&nbsp;" and stray image alt-text lines such as "Banner" and "Divider". Entities are decoded and image alt text is dropped. A lone "!" in text now stays. Unit-tested and seen live.

## New since 0.0.10

- Activity page: the launch row's bar fills by files downloaded instead of the sliding pulse. It is a file-count bar, not per-file bytes. The parser is unit-tested; the bar itself was not seen live, so treat the visual as untested.

## Known issues

Images nested inside links leave stray text in mod details, and tables show as raw pipes.

## Not tested

The Windows stop path is compile-only (CI). A real Bedrock APK import has not been run. Windows and macOS builds and the Windows installer are built by CI only; nobody has run them. Microsoft sign-in and CurseForge are untested. `kokomc update --apply` has not been run and there is no rollback. Technic and ATLauncher imports are not built. See qa/REPORT.md.
