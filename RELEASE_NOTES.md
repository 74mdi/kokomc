# kokomc 0.0.12 (pre-release)

Twelfth public build of kokomc, the Slint rewrite of Koko Launcher.
Koko Launcher by 7amdi (https://7amdi.is-a.dev), inspired by Prism Launcher.
The GUI is built with Slint under the Slint Royalty-free License 2.0 (see docs/LICENSING.md; the licence choice is still an open owner decision).

## Fixed since 0.0.11

- Tab rows could not be reached by keyboard (0.0.1 to 0.0.11): the loader picker in the new-instance sheet, the instance tabs and the get mods tabs. They now take focus with a visible border, and Space or Enter selects. Checked live on the loader picker.
- Mod details: images nested inside links (for example a badge that is also a link) left stray "!name(url" text. They now vanish. Unit-tested; not re-checked live.

## Known issues

- Tab continues past the "create" button of the new-instance sheet into the page behind it (focus is not trapped in sheets), and "create" shows a focus border while disabled.
- Tables in mod details show as raw pipes.
- The activity download bar (file count) was never seen live.

## Not tested

The Windows stop path is compile-only (CI). A real Bedrock APK import has not been run. Windows and macOS builds and the Windows installer are built by CI only; nobody has run them. Microsoft sign-in and CurseForge are untested. `kokomc update --apply` has not been run and there is no rollback. Technic and ATLauncher imports are not built. See qa/REPORT.md.
