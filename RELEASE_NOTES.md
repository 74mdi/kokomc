# kokomc 0.0.18 (pre-release)

Eighteenth public build of kokomc, the Slint rewrite of Koko Launcher.
The GUI is built with Slint under the Slint Royalty-free License 2.0 (see docs/LICENSING.md; the licence choice is still an open owner decision).

## Added since 0.0.17

- Restore from backups, so the backups from 0.0.15 can be used:
  - `kokomc restore-instance <zip>` unpacks an instance backup as a new instance named "<name> (restored)". The original is never touched, and restoring twice makes two copies. A zip that is not an instance backup, or holds a path that climbs out of the folder, is refused and leaves nothing behind.
  - `kokomc restore-settings <zip>` puts settings back. The current file is kept as settings.toml.before-restore-<time>, and the zip's settings must parse first.
  - Unit-tested, and run end to end from the command line on a test folder. There are no buttons for restore in the app yet.

## Changed since 0.0.17

- `kokomc --version` and the man page no longer carry a credit line. The credit is only in Settings.
