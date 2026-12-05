# KOKOMC state — 2026-12-05 14:08Z

NOW: verifying REAL per-item icons (user ask 11:41Z: each mod's own icon from Modrinth / installed jar, cached on disk, plain fallback).
- Implemented + pushed (commits through "fmt"): mods.rs read_icon pack.png fallback (+test); gui.rs mod_icon/cache_project_icons/cached_image; Row/ModRow/BrowseRow gained icon: image; slint rows show real icon when width>0 else generic glyph; browse worker downloads icon_url -> <data>/cache/icons/mr-<project_id>.<ext>.
- Clippy C=0, tests 247+7 green on e7b28fa.
- PENDING: release build running on instabox (log /tmp/kb9.log). When B=0: run /tmp/gshot13.sh (Xvfb :97, release binary, seeds /tmp/gdata) -> check /tmp/gshots13/1-modstab.png for "get mods" button coords (~260,150), then click it, type "sodium" in search field, wait ~4s for icon downloads, scrot the browser; ALSO make the mods tab show a real jar icon: seed /tmp/gdata/instances/*/minecraft/mods with a REAL fabric jar that has an embedded icon (download fabric-api jar via CLI mods add) instead of the fake text jars.
- Eye-check screenshots, send ONE image to parent with tested/not-tested, then remove STATE.md content down to remaining release items.

DONE SINCE: docs/PERFORMANCE.md + docs/BUILDING.md written; qa/REPORT.md updated to current truth (247+7 tests, 83/83 CLI audit row, new feature rows, known issues, top-10 next steps filled). INSTABOX IN COOLDOWN UNTIL 14:11:58Z — release build was killed mid-compile; one-shot wake at 14:13Z resumes. Recurring wake updated: hold quietly before 14:12Z unless local-only work remains.

RELEASE DONE: 0.0.1 pre-release live at https://github.com/74mdi/kokomc/releases/tag/0.0.1 — verified via API: 11 assets (AppImage, deb, rpm, flatpak, windows zip, mac tar.gz, linux binary, SHA256SUMS). Tag 0.0.1 on c591d00. Reported to parent 13:13Z.

REMAINING:
(1) COMPILE ROUND on instabox (14:13Z wake): commits 86ed221 (crash hardening: panics.log hook, create_guarded catch_unwind, unicode regression test, NSIS installer+CI), f59a8b8 (webp icons via image crate, no new deps), c11c56b (browser: modpacks kind bug fix + instance loader/mc filter), and title-bar/first-run commits are UNBUILT. Run clippy+tests+build; fix what breaks.
(2) TITLE BAR Rust side: win-minimize/win-maximize/win-close/win-drag callbacks declared in slint but NOT wired in gui.rs. Check slint 1.19.1 Window API on instabox (grep ~/.cargo/registry/src/*/slint-1.19.1/api/window.rs or slint-1.19.1/src/api/window.rs for set_minimized/set_maximized/move_window; fallback for drag: none — report if missing). Also check no-frame renders right (screenshot).
(3) SCREENSHOTS owed to parent: real icons in browser (search "sodium" on fabric instance, wait for icon cache), mods tab with real jar icon (seed real fabric-api jar via CLI into /tmp/gdata Survival), modpacks tab showing real modpacks, title bar.
(4) CRASH: real cause unknown (Windows-only, user has 0.0.1). panics.log + toast now capture it; ask user for panics.log after next build. NSIS installer untested until next tag.
(5) main.rs split; delete STATE.md; release 0.0.2 when title bar + fixes verified (installer included).

INSTABOX: ssh -p 2222 ibssh_rtf7tna2miqlmlcugcihbaid4m@ssh.instabox.sh, repo /data/home/kokomc (git pull before builds). Shared box, load high — use nohup + poll logs, never foreground long cargo. cargo fmt ONLY on instabox: after fmt, scp /tmp/fmt.patch back, git apply locally, commit, push, then instabox checkout+pull. Never run concurrent cargo (file lock stalls); pgrep -af cargo before starting one.

LOCAL: ~/kokomc, push via /tmp/pushkokomc.sh (check exit=0 in /tmp/pushkokomc.log). No cargo locally.

NOT TESTED list in qa/REPORT.md draft notes + last parent report. Old repo ~/kl untouched.

## 14:28Z title bar done + full build green
- Title bar wired in gui.rs: minimize (Window::set_minimized), maximize toggle
  (is_maximized/set_maximized), close (hide), drag by pointer deltas
  (no move_window in slint 1.19; ignored while maximized).
- Title bar UI fixed: was accidentally inside RowItem, now direct child of
  AppWindow; content pushed down 30px; lengths not floats; drag seeded from
  hover tracking (no pressed callback in slint 1.19).
- instabox: clippy C=0, tests T=0 (247+7+4 pass), release build running
  (/tmp/kb12.log). Commits pushed through "slint: drag positions are lengths".
- NEXT: when kb12 B=0 -> seed real fabric-api jar into /tmp/gdata Survival,
  Xvfb screenshot pass (browser real icons, mods tab jar icon, modpacks tab,
  title bar), eye-check, report to parent one image per message; then the
  14:14Z "Test all the app" full GUI click-through (not yet acknowledged);
  measure webp binary delta; release 0.0.2; delete STATE.md.
