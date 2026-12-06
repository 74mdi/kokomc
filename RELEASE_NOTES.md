# kokomc 0.0.4 (pre-release)

Fourth public build of kokomc, the Slint rewrite of Koko Launcher.
Koko Launcher by 7amdi (https://7amdi.is-a.dev), inspired by Prism Launcher.
The GUI is built with Slint under the Slint Royalty-free License 2.0 (see docs/LICENSING.md; the licence choice is still an open owner decision).

## Fixed since 0.0.3

- Ctrl+K, Ctrl+N, Esc and Ctrl+1..5 did nothing while a button or toggle had keyboard focus. They now work from anywhere.
- Tab used to start on the title-bar min/max/close buttons, so three Tabs and Enter quit the app. Tab now starts at the page, and the focused control gets an accent border.

## New since 0.0.3

- `kokomc man` prints a manual page (roff) built from the command list.

## Not tested

Windows and macOS builds and the Windows installer are built by CI only; nobody has run them. Microsoft sign-in, CurseForge and Bedrock with a real APK are untested. The keyboard fix was checked live for Ctrl+K only. See qa/REPORT.md.
