# Brainstorm: what testing showed

Written from what went wrong or felt slow while building and testing kokomc. Ranked by impact over effort. "Done" means it is in main.

## Done
- A game killed by a signal reported success. A signal kill (no exit code) is now a crash unless the user pressed stop.
- The crash dialog text ran off the window. It now wraps.
- Creating an instance from the GUI panicked (a tokio runtime created on the GUI thread). Fixed, with a headless test.
- The activity row kept its last progress text after the game exited. Cleared on exit; a crash says "see logs tab".
- Windows opened a console window behind the app and behind every child process. The GUI exe uses the windows subsystem and every spawn uses CREATE_NO_WINDOW (build-checked on the Windows CI runner, not run on a Windows machine).
- The logs tab painted nothing because a bare text sat inside a Flickable. Wrapped in a layout.

## Next, high value
1. Real GUI play-button run in CI-like conditions, so launch regressions show up before a release.
2. GUI binary is 1.7 MB bigger than the old one. Try opt-level "s" for the GUI crate only, or drop unused Slint features, then re-measure.
3. Keyboard-only traversal and a reduce-motion check of every screen.
4. Wire desktop notifications to launch completion (only `notify-test` works today).
5. GUI surfaces for loadouts, lockfile and local server (CLI-only today).

## Next, lower value
6. Modpack install straight from the browser tab has only been compile-checked at runtime.
7. A per-file download bar instead of the single status line.
8. Packs built for Minecraft 26.3 showed "No supported graphics backend" under Mesa; confirm the cause on a real GPU.
9. Live self-update and rollback test against a real release.
10. A favicon and Windows/macOS screenshots once someone runs the GUI there.
