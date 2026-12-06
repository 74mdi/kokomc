# kokomc 0.0.3 (pre-release)

Third public build of kokomc, the Slint rewrite of Koko Launcher.
Koko Launcher by 7amdi (https://7amdi.is-a.dev), inspired by Prism Launcher.
The GUI is built with Slint under the Slint Royalty-free License 2.0 (see docs/LICENSING.md; the licence choice is still an open owner decision).

## Fixed since 0.0.2

- The activity row kept its last progress text after the game exited. A clean exit clears it; a crash shows "see logs tab".

## New since 0.0.2

- A desktop notification when the game exits with a non-zero code (Linux notify-send, macOS osascript, Windows powershell). Never seen on a real desktop yet.
- Smaller binary: TLS now uses the ring crypto provider instead of aws-lc (-0.76 MB on the Linux release binary).
- README and About carry the Slint licence and attribution lines.

## Inside

- main.rs split into cmds.rs, modscmd.rs and launchcmd.rs (3799 to 2338 lines). No behavior change.
- docs/BRAINSTORM.md, and docs/FEATURES.md now lists the gaps against the brief.

## Not tested

Windows and macOS builds and the Windows installer are built by CI only; nobody has run them. Microsoft sign-in, CurseForge and Bedrock with a real APK are untested. See qa/REPORT.md.
