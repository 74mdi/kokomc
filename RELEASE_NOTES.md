# kokomc 0.0.6 (pre-release)

Sixth public build of kokomc, the Slint rewrite of Koko Launcher.
Koko Launcher by 7amdi (https://7amdi.is-a.dev), inspired by Prism Launcher.
The GUI is built with Slint under the Slint Royalty-free License 2.0 (see docs/LICENSING.md; the licence choice is still an open owner decision).

## One-time manual upgrade (builds 0.0.1 to 0.0.5)

Builds 0.0.1 to 0.0.5 cannot find this release from inside the app. Their update check asks GitHub for the "latest" release, and GitHub answers 404 because every kokomc release so far is a pre-release. Download 0.0.6 from this release page and install it by hand. From 0.0.6 on, the in-app check works.

## Fixed since 0.0.5

- The update check failed with a 404 whenever every release was a pre-release. It now reads the release list.

## New since 0.0.5

- `kokomc update --channel stable|beta` (saved in settings, default beta until v0.1.0). The GUI check uses the same setting. Tested live against GitHub; `--apply` was not run and there is no rollback.
- Server page in the GUI: set up, geyser, start and stop a local server. Vanilla 1.21.1 was set up, started and stopped live. Paper and Geyser are untested.
- Performance numbers re-measured in docs/PERFORMANCE.md (startup and idle memory are not yet inside the budget).

## Not tested

Windows and macOS builds and the Windows installer are built by CI only; nobody has run them. Microsoft sign-in, CurseForge and Bedrock with a real APK are untested. No GUI toggle for the update channel yet. See qa/REPORT.md.
