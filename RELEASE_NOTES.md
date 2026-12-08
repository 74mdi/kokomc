# kokomc 0.0.19 (pre-release)

Nineteenth public build of kokomc, the Slint rewrite of Koko Launcher.
The GUI is built with Slint under the Slint Royalty-free License 2.0 (see docs/LICENSING.md; the licence choice is still an open owner decision).

## Added since 0.0.18

- Settings lists your newest 8 backups (instance and settings zips) with a "restore" button on each. Restoring an instance adds "<name> (restored)" to the instance list and leaves the original alone. Restoring settings keeps the old file and asks you to restart kokomc. The list and the instance restore were seen working in a virtual display. The settings restore button was not clicked. A restored settings file can be overwritten if you change a setting before restarting.

## Fixed since 0.0.18

- The instance count read "1 instances". It now reads "1 instance". Unit-tested.
- The count did not update after an instance was restored. Seen fixed.
