# kokomc 0.0.16 (pre-release)

Sixteenth public build of kokomc, the Slint rewrite of Koko Launcher.
The GUI is built with Slint under the Slint Royalty-free License 2.0 (see docs/LICENSING.md; the licence choice is still an open owner decision).

## Fixed since 0.0.15

- Self-update never worked. `kokomc update --apply` looked for a tarball and a SHA256SUMS file that no release has. It now downloads the real `kokomc-linux-x86_64` asset, checks it against SHA256SUMS.txt (or the per-platform sums file), runs it with --version to confirm the new number, then swaps it in. Unit-tested end to end against a local mock server. Not yet run against a real GitHub release: 0.0.16 is the first release it can update to.
- A long update message in Settings pushed the toggles and buttons off the right edge. It now cuts off with "...". Seen in a virtual display.

## Added since 0.0.15

- Update dialog has an "install" button on Linux when the program's folder is writable. Packaged installs (deb, rpm, AppImage) and Windows and macOS keep "release notes" only. Dialog and the failure message seen in a virtual display; a successful install from the app was not run.
- `kokomc update --rollback` puts back the version the last update replaced. Unit-tested.

## Wording

- Docs no longer describe who wrote them.
