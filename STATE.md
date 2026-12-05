# kokomc rewrite state (2026-12-05, ~10:45 UTC)

UI toolkit: Slint 1.19.1 (user-chosen). Software renderer default; GPU optional behind --features gpu.

## Done
- Phases A (features), B (layout), C (all slices), most of D and E. See qa/REPORT.md.
- Sweeps: vanilla 103/103, loaders 26/26, mods 27/27, modpacks 5/5 (qa/results/).
- Perf: idle 20-21 MB RSS (old 24), startup ~100-190 ms (tie), binary 17.2 MB opt-z (old GUI 15.5 + CLI 8.3), clean build 15m52 (old 15m20).
- ALL old-app features ported, including the 8 once proposed as drops (user 2026-12-05): LiteLoader
  (create --loader liteloader), loadouts, local-server + Geyser, bedrock-official (UNTESTED, Windows
  only), lockfile (kokomc.lock.json), sync-options, logs-share (opt-in), notify-test, Discord presence
  (hand-written IPC, no crate). FEATURES.md says "Dropped: nothing".
- New features beyond the old app: quick play (--world + GUI worlds play button), GUI crash dialog
  with pattern analysis, mods tab enable/disable + check-updates, worlds backup + two-step delete,
  screenshot gallery tab, overview editors (rename, memory, java path, notes) + duplicate button,
  accounts remove, settings page (offline mode, jvm preset, launch behavior, memory, concurrency,
  Discord), home filter + subtitle, new-instance sheet with loader tabs.
- Validation: clippy --workspace --all-targets -D warnings PASS; 248 tests PASS (pre-GUI-gallery).
- Infra: scripts/audit-files.sh, .github/workflows/ci.yml (unverified on GitHub), README, LICENSE (MIT),
  docs/{FEATURES,LAYOUT,LICENSING}.md, line-tables-only debug profile.

## In flight / next
1. instabox rebuild + clippy + tests on latest commits (mods/worlds/gallery/editors).
2. Screenshots of new screens (mods, worlds, crash dialog, settings, accounts) + eye-check + report.
3. Edge tests: offline, interrupted download, full disk, spaces/non-ASCII, read-only, self-update
   rollback, every-CLI-command audit, keyboard traversal/reduce-motion/snapshot tests.
4. main.rs split (~3.5k lines) into src/cli/*.rs.
5. GPU renderer measure; docs/PERFORMANCE.md + BUILDING.md; final qa/REPORT.md.
6. Delete this file before release; tag v0.1.0; verify CI on GitHub.

## Rules still in force
- Old repo ~/kl is reference only, never modify. English only. Offline accounts first-class.
- No Ely.by/authlib-injector/skin servers. Bedrock never downloads the game.
- Honest labels: tested / unit-tested / compile-only / untested. "Dont ask do what the best."
- Never relaunch the old master sweep. kokomc's own qa/sweep.sh is allowed.
- Push via /tmp/pushkokomc.sh (vault token). instabox builds via ssh -p 2222 (see history).
