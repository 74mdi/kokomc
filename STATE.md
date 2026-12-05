# KOKOMC state — 2026-12-05 13:14Z

NOW: verifying REAL per-item icons (user ask 11:41Z: each mod's own icon from Modrinth / installed jar, cached on disk, plain fallback).
- Implemented + pushed (commits through "fmt"): mods.rs read_icon pack.png fallback (+test); gui.rs mod_icon/cache_project_icons/cached_image; Row/ModRow/BrowseRow gained icon: image; slint rows show real icon when width>0 else generic glyph; browse worker downloads icon_url -> <data>/cache/icons/mr-<project_id>.<ext>.
- Clippy C=0, tests 247+7 green on e7b28fa.
- PENDING: release build running on instabox (log /tmp/kb9.log). When B=0: run /tmp/gshot13.sh (Xvfb :97, release binary, seeds /tmp/gdata) -> check /tmp/gshots13/1-modstab.png for "get mods" button coords (~260,150), then click it, type "sodium" in search field, wait ~4s for icon downloads, scrot the browser; ALSO make the mods tab show a real jar icon: seed /tmp/gdata/instances/*/minecraft/mods with a REAL fabric jar that has an embedded icon (download fabric-api jar via CLI mods add) instead of the fake text jars.
- Eye-check screenshots, send ONE image to parent with tested/not-tested, then remove STATE.md content down to remaining release items.

DONE SINCE: docs/PERFORMANCE.md + docs/BUILDING.md written; qa/REPORT.md updated to current truth (247+7 tests, 83/83 CLI audit row, new feature rows, known issues, top-10 next steps filled). INSTABOX IN COOLDOWN UNTIL 14:11:58Z — release build was killed mid-compile; one-shot wake at 14:13Z resumes. Recurring wake updated: hold quietly before 14:12Z unless local-only work remains.

RELEASE DONE: 0.0.1 pre-release live at https://github.com/74mdi/kokomc/releases/tag/0.0.1 — verified via API: 11 assets (AppImage, deb, rpm, flatpak, windows zip, mac tar.gz, linux binary, SHA256SUMS). Tag 0.0.1 on c591d00. Reported to parent 13:13Z.

REMAINING: (1) icons screenshot report (after 14:12Z on instabox, one-shot wake 14:13Z); (2) main.rs split (compile-check on instabox); (3) gate linux-packages + flatpak CI jobs to tags only (branch pushes currently build all packages every time); (4) GPU measure documented unmeasured in PERFORMANCE.md; (5) delete STATE.md.

INSTABOX: ssh -p 2222 ibssh_rtf7tna2miqlmlcugcihbaid4m@ssh.instabox.sh, repo /data/home/kokomc (git pull before builds). Shared box, load high — use nohup + poll logs, never foreground long cargo. cargo fmt ONLY on instabox: after fmt, scp /tmp/fmt.patch back, git apply locally, commit, push, then instabox checkout+pull. Never run concurrent cargo (file lock stalls); pgrep -af cargo before starting one.

LOCAL: ~/kokomc, push via /tmp/pushkokomc.sh (check exit=0 in /tmp/pushkokomc.log). No cargo locally.

NOT TESTED list in qa/REPORT.md draft notes + last parent report. Old repo ~/kl untouched.
