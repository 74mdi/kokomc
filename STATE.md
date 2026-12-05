# KOKOMC state — 2026-12-05 12:11Z

NOW: verifying REAL per-item icons (user ask 11:41Z: each mod's own icon from Modrinth / installed jar, cached on disk, plain fallback).
- Implemented + pushed (commits through "fmt"): mods.rs read_icon pack.png fallback (+test); gui.rs mod_icon/cache_project_icons/cached_image; Row/ModRow/BrowseRow gained icon: image; slint rows show real icon when width>0 else generic glyph; browse worker downloads icon_url -> <data>/cache/icons/mr-<project_id>.<ext>.
- Clippy C=0, tests 247+7 green on e7b28fa.
- PENDING: release build running on instabox (log /tmp/kb9.log). When B=0: run /tmp/gshot13.sh (Xvfb :97, release binary, seeds /tmp/gdata) -> check /tmp/gshots13/1-modstab.png for "get mods" button coords (~260,150), then click it, type "sodium" in search field, wait ~4s for icon downloads, scrot the browser; ALSO make the mods tab show a real jar icon: seed /tmp/gdata/instances/*/minecraft/mods with a REAL fabric jar that has an embedded icon (download fabric-api jar via CLI mods add) instead of the fake text jars.
- Eye-check screenshots, send ONE image to parent with tested/not-tested, then remove STATE.md content down to remaining release items.

DONE SINCE: docs/PERFORMANCE.md + docs/BUILDING.md written; qa/REPORT.md updated to current truth (247+7 tests, 83/83 CLI audit row, new feature rows, known issues, top-10 next steps filled). INSTABOX IN COOLDOWN UNTIL 14:11:58Z — release build was killed mid-compile; one-shot wake at 14:13Z resumes. Recurring wake updated: hold quietly before 14:12Z unless local-only work remains.

RELEASE (user ask 12:06Z, parent relay 12:07Z): tag 0.0.1 (NOT v0.1.0), pre-release, artifacts: linux binary, deb, rpm, AppImage, flatpak, windows zip, mac tar.gz + SHA256. ALL WRITTEN AND PUSHED (commit 66764e5): scripts/make-packages.sh, packaging/{kokomc.desktop,kokomc.spec,flatpak/dev.is_a._7amdi.kokomc.yml}, ci.yml (linux-packages + flatpak jobs, tag triggers v* and 0.*, release job body RELEASE_NOTES.md), Cargo 0.0.1, CHANGELOG not needed. Audit + YAML pass.
TAG PUSH (pushkokomc.sh pushes main only): T=$(cat /home/sandbox/.vault/github-token-koko-ca78e6/password); B=$(printf 'x-access-token:%s' "$T" | base64 -w0); git -C ~/kokomc tag 0.0.1 && git -C ~/kokomc -c http.extraheader="Authorization: Basic $B" push https://github.com/74mdi/kokomc.git 0.0.1
NEXT: watch CI run for 66764e5 on main (curl https://api.github.com/repos/74mdi/kokomc/actions/runs?per_page=3). When green: git tag 0.0.1 && push tag via /tmp/pushkokomc.sh (check it pushes tags; if not: git push origin 0.0.1 with the same auth), then watch the TAG pipeline: linux-packages (deb/rpm/AppImage), flatpak (first-ever flatpak-builder run, likely failure point: runtime download size, sudo flatpak-builder perms), release job creates the pre-release with all dist/* artifacts. Fix failures, re-tag if needed (delete tag: git push origin :0.0.1). Verify release page shows 7 artifacts + SHA256SUMS. Then report to parent with the release URL.

REMAINING: (1) tag 0.0.1 + verify release; (2) icons screenshot report (after 14:12Z on instabox); (3) main.rs split (compile-check on instabox); (4) GPU measure (no real GPU — documented unmeasured in PERFORMANCE.md); (5) delete STATE.md.

INSTABOX: ssh -p 2222 ibssh_rtf7tna2miqlmlcugcihbaid4m@ssh.instabox.sh, repo /data/home/kokomc (git pull before builds). Shared box, load high — use nohup + poll logs, never foreground long cargo. cargo fmt ONLY on instabox: after fmt, scp /tmp/fmt.patch back, git apply locally, commit, push, then instabox checkout+pull. Never run concurrent cargo (file lock stalls); pgrep -af cargo before starting one.

LOCAL: ~/kokomc, push via /tmp/pushkokomc.sh (check exit=0 in /tmp/pushkokomc.log). No cargo locally.

NOT TESTED list in qa/REPORT.md draft notes + last parent report. Old repo ~/kl untouched.
