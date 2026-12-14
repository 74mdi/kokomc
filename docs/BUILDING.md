# Building kokomc

## Requirements

- Rust 1.99.0. The version is pinned in `rust-toolchain.toml`, so rustup resolves the same
  compiler, rustfmt and clippy here and in CI; without rustup, install 1.99.0 yourself.
- On Linux: the fontconfig and xkbcommon development packages
  (`libfontconfig-dev`, `libxkbcommon-dev` on Debian/Ubuntu).
- Windows and macOS need nothing extra; CI builds both.

## Build

    cargo build --release -p kokomc              # software renderer (default)
    cargo build --release -p kokomc --features gpu   # FemtoVG GPU renderer

The binary is `target/release/kokomc`. It is one file with no runtime
dependencies beyond the system font stack.

## Run

    kokomc                  # the window
    kokomc --help           # the full command line

Data lives in the platform data dir (override with `--data-dir` or
`KOKOMC_DATA_DIR`).

## Check

    scripts/preflight.sh        # free space, before a build or a screenshot run
    cargo test --workspace      # unit tests plus the headless GUI test
    cargo clippy --workspace --all-targets
    cargo fmt --check
    qa/cli-audit.sh             # every CLI command, expected exit codes
    qa/sweep.sh                 # launches real games under Xvfb (slow)
    qa/measure.sh BIN           # startup, idle RAM, binary size

## CI

GitHub Actions builds Linux, Windows and macOS on every push, runs the tests,
and attaches per-OS binaries with SHA-256 checksums to tagged releases.

## Licence

MIT. Slint is used under its Royalty-free 2.0 license; see docs/LICENSING.md.
