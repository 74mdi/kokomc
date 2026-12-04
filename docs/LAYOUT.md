# Target layout (written before any copying)

Old: 8 crates, 62 core modules, 27.4k lines of Rust, 136 tracked files outside fuzz/qa/web/docs/design, 14.5k tracked files in total (fuzz corpus is most of it).
New goal: 2 crates plus one test-support crate, fewer files, no corpus, no site, no generated copies.

## Crates
1. `kokomc-core` (library, no UI). Modules:
   - `meta` (Mojang manifest, version JSON, rules) from koko-meta
   - `download` (queue, resume, hash, cache) from koko-download
   - `java` (detect, managed runtimes, version to Java map) from java.rs + java_manager.rs
   - `launch` (command builder, natives, process, crash analysis, log4shell) from koko-launch + crashes.rs + log4shell.rs
   - `accounts` (offline, Microsoft device code, keyring) from accounts.rs + auth.rs + koko-platform keyring
   - `instance` (instances, settings, groups, shortcut, wrappers, tune, jvm presets)
   - `loaders` (fabric, quilt, legacyfabric, forge, neoforge)
   - `mods` (folder ops, modrinth, curseforge, updates, snapshots, bisect, optimize)
   - `packs` (mrpack, prism, ftb, curseforge zip, pack update and rollback)
   - `worlds` (java worlds, backups, servers.dat, ping)
   - `bedrock` (mcpelauncher, import APK, worlds, packs, options, pads)
   - `update` (self-update, uri)
   - `doctor` (doctor, clean, activity, crash bundle)
2. `kokomc` (binary: CLI and GUI). `src/cli/*.rs` (one file per command group, `--json` on all), `src/gui/*.rs` (callbacks and models only), `ui/*.slint` (screens, components, tokens, logo). Slint 1.19.1.
3. `kokomc-testkit` (dev only): mock HTTP servers for Mojang, Modrinth, Microsoft and update feeds, plus fixtures. Dropped if the core tests can hold it.

## Top level
`Cargo.toml`, `Cargo.lock`, `LICENSE`, `README.md`, `CHANGELOG.md`, `STATE.md` (removed before release), `assets/` (logo, Paper Mono, icon), `tokens.json` (single design tokens file, generates `ui/tokens.slint` at build time), `tests/` (integration), `packaging/` (only targets built: linux tarball + deb? decided after Phase D; windows zip; macos zip), `scripts/audit-files.sh`, `scripts/install.sh`, `scripts/install.ps1`, `.github/workflows/{ci,release}.yml`, `docs/{FEATURES,LAYOUT,LICENSING,PERFORMANCE,BUILDING}.md`.

## Not copied
`fuzz/` (13.6k corpus files), `web/` (site stays in the old repo), `qa/*.sh` experiment scripts, `docs/` other than the five above, `design/generated`, flatpak, arch, nix, deny.toml (re-add only if CI uses it), PROGRESS.md, THIRD-PARTY-NOTICES.md (regenerate with cargo about if needed), the stray installer logs.

## Dependencies (each justified in Cargo.toml when written)
tokio, reqwest (rustls), serde, serde_json, toml, thiserror, zip, flate2+tar, sha1+sha2 (one digest crate family), hex, clap (+clap_complete), keyring, directories, slint. Candidates to remove: chrono (use std time), md-5, hkdf+chacha20poly1305 (keyring fallback, check if needed), futures-util, tokio-util, webbrowser (open via xdg-open/open/start), discord-rich-presence (dropped).
