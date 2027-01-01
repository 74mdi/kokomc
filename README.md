# kokomc

A small, fast Minecraft launcher with a Slint window and a full command line. Rewrite of Koko Launcher.

Inspired by Prism Launcher.

**Status: pre-release.** Only Linux x86_64 has been run on a real machine. Windows and macOS builds come from CI and are untested. Read [qa/REPORT.md](qa/REPORT.md) for what was and was not tested.

## What it does

- Offline accounts first, Microsoft sign-in optional.
- Java editions: vanilla and Fabric, Quilt, Forge, NeoForge. Managed Java runtimes.
- Mods and modpacks from Modrinth, `.mrpack` import and export, CurseForge with your own API key.
- Worlds, backups, servers list, logs and a crash analyzer.
- Bedrock on Linux through mcpelauncher. You import your own APK, kokomc never downloads the game.
- Every GUI feature is also a command, and `--json` is available for scripting.

The full list is in [docs/FEATURES.md](docs/FEATURES.md) and the code layout in [docs/LAYOUT.md](docs/LAYOUT.md).
Measured before-and-after numbers for the window, page by page, are in [PROGRESS.md](PROGRESS.md).

## Download

Pre-release packages are on the
[releases page](https://github.com/74mdi/kokomc/releases): Linux
(AppImage, deb, rpm, Flatpak via `packaging/flatpak/dev.is_a._7amdi.kokomc.yml`),
Windows and macOS, with SHA-256 checksums. The Linux packages are built by
`scripts/make-packages.sh` (deb, rpm, AppImage) and the Flatpak manifest in
`packaging/`. Only the Linux build has run on a real machine; see
[qa/REPORT.md](qa/REPORT.md).

## Use

    kokomc                      # open the window
    kokomc --help               # every command
    kokomc account add-offline Steve
    kokomc create demo --mc 1.21.1 --loader fabric --loader-version 0.20.1
    kokomc mods add demo sodium
    kokomc launch demo

## Build

    cargo build --release -p kokomc              # software renderer (default)
    cargo build --release -p kokomc --features gpu   # FemtoVG renderer

On Linux you need the fontconfig and xkbcommon development packages.

## Checks

- `cargo test --workspace` runs the unit tests and the headless GUI test.
- `tests/parity.sh` compares the launch plan with the old Koko Launcher.
- `qa/sweep.sh` launches real games under Xvfb and Mesa. Results are in `qa/results/`.
- `qa/measure.sh` measures startup, idle memory and binary size, see [docs/PERFORMANCE.md](docs/PERFORMANCE.md).
- What testing showed and what is next: [docs/BRAINSTORM.md](docs/BRAINSTORM.md).
- `scripts/audit-files.sh` fails when a tracked file is not referenced.
- Why a number or a shape is what it is: [decisions.md](decisions.md). The disk guard's thresholds are there with the peaks they were measured from, and so is why the guard asks for the phase it precedes.
- `scripts/pre-push-check.sh` runs the same gates CI runs, on the tree about to be pushed: the lock is current, fmt, clippy with warnings denied, and the whole test suite. It refuses to start on a full disk with its own verdict, because a full disk had failed five unrelated tests and looked like a code failure.
- `scripts/test-census.sh` asks the test binaries what they will run and counts per module, so a per-module figure never depends on how an attribute is spelled. Its output is what [docs/AUDIT.md](docs/AUDIT.md) is built from.
- `scripts/measure-startup.sh` times a binary from exec to a window and reads its idle and peak memory from /proc, for both launchers on one machine.
- [docs/AUDIT.md](docs/AUDIT.md) is where this stands against the old app: every feature row with its tests and one of three states, run here with what was seen, unit-tested only, or not run with the reason.

## Licence

MIT for kokomc. The GUI is built with Slint, used under the Slint Royalty-free License 2.0 (https://slint.dev); the About screen shows the required "Made with Slint" badge. Font and Slint terms are in [docs/LICENSING.md](docs/LICENSING.md); the font licence is `assets/OFL.txt`.

UI change log for the latest polish batch: [docs/UI-BATCH.md](docs/UI-BATCH.md). Next steps: [docs/ROADMAP.md](docs/ROADMAP.md). Screenshot tours, the pixel guard and the shot-state flag: [docs/RUNBOOK.md](docs/RUNBOOK.md). Site source: [web/README.md](web/README.md).
