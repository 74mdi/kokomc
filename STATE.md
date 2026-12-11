# KOKOMC state

GUARDRAILS (user rules, 2026-12-06 03:11Z, override the original brief)
- Never force-push or rewrite history. Never move or delete existing tags or releases.
- Continue with 0.0.3, 0.0.4 and so on, all pre-releases. v0.1.0 only when every FEATURES.md item is ported and tested or listed as a known issue.
- Fix known bugs in released versions before new features, and list them in the changelog.
- Slint licence stays an open owner decision (docs/LICENSING.md).
- Run order: size fix, keyboard + reduce-motion audit, notifications on launch completion, missing GUI screens, verify unconfirmed brief items, cut 0.0.3.
- Done since 0.0.2: activity-row fix, main.rs split (cmds/modscmd/launchcmd), BRAINSTORM.md, README licence line, TLS ring provider (-0.76 MB). All on main, not yet released.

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

## 14:39Z screenshots sent + window-shrink investigated
- Sent parent 4 shots: title bar, mods-tab jar icons, browser Modrinth icons,
  modpacks tab (bug fix verified live). "Test all the app" acknowledged.
- Modpack install TESTED end-to-end under Xvfb: Cobblemon pack downloaded and
  imported as new instance (~30s), status line showed progress.
- Window-shrink scare: after xdotool windowsize to 1024x700 the window later
  reverted to 760x700/760x640 during downloads. Root cause: Xvfb has no WM,
  winit keeps its own size record and re-asserts it after external XResizeWindow.
  At the natural size (no xdotool resize) the window NEVER shrinks through the
  same flows. Headless artifact, not an app bug. Not chasing.
- instabox /tmp filled during Cobblemon test (2G tmpfs): cleaned koko-smoke,
  appimage_extracted, asan, old gshots, both cobblemon test instances.
  NOTE: pkill -f "release/kokomc" self-matches the remote bash -c wrapper and
  kills the ssh session; use pkill -f "release/kokom[c]".
- NEXT: finish GUI test pass (create instance flow, first-run wizard on fresh
  data dir, play-button launch [Old school 1.8.9, small download], settings/
  accounts/about pages, min/max/close buttons, toast), per-screen pass/fail
  report, then release 0.0.2, delete STATE.md.

## 14:42Z first-run + shrink verdict
- First-run wizard page 1 renders on fresh data dir (tested); typing into
  slint TextInput does NOT work under Xvfb/xdotool (XTEST keys not delivered;
  click focus works, border shows). Typing = can't-test-here, headless quirk.
- setup_done persistence TESTED: seeded settings.toml with setup_done=true at
  data root (layout.settings_file() = <data>/settings.toml, NOT s/) -> wizard
  skipped, empty-state guidance shows. Wizard appears without it. Fix works.
- Cosmetic issues to fix: (1) at 760px min width the instances header clips
  the "new instance" button; (2) browser status line overlaps "download
  selected" on long messages at min width.
- NEXT: fix those two cosmetic issues; continue GUI pass (create instance,
  play-button launch on Old school 1.8.9, settings/accounts/about/java/
  bedrock/activity pages, min/max/close click test, wizard page 2 skip click
  needs typing workaround or accept as untestable); then release 0.0.2.

## 15:15Z CREATE CRASH SOLVED
- Root cause (two stacked): (1) release profile had panic="abort", making
  create_guarded's catch_unwind dead code in every shipped build; (2)
  create_instance built its own tokio runtime on the GUI thread even for
  no-network creates, and tokio aborts when a runtime drops inside the app's
  #[tokio::main] context. Reproduced via wizard create click-path: release
  aborted (black window), debug survived with toast (guard works there).
- Fix pushed: panic="abort" removed; runtime built only when network needed;
  regression test vanilla_create_inside_tokio_context_does_not_panic.
- VERIFIED on fresh release binary: wizard create click-path creates
  "Minecraft 1.21.1 Vanilla", app stays alive, settings.toml written.
  Release binary now 20.0MB (unwind tables).
- Bonus in same shot: min-width header fixes verified at 760px. Found+fixed
  stale "0 total" subtitle: set_instance_list helper now refreshes list+sub
  together at all three mutation paths (create x2, duplicate, pack install).
- Typing under Xvfb SOLVED: xdotool windowfocus (XSetInputFocus) makes
  xdotool type land in slint TextInputs. Retracts earlier "can't type".
- NEXT: instabox pull+clippy+test+build the subtitle commits; re-verify
  subtitle after create in one shot; continue GUI pass (play-button launch,
  remaining pages, min/max/close click test); then release 0.0.2; delete
  STATE.md. kb15 build (B=0) + kt15 (T=0) were for the crash fix commit.

## 15:25Z play-button launch tested + exit-code bug fixed
- Play launch TESTED end-to-end under Xvfb (Survival Fabric 1.21.1): activity
  row "launch survival / running" with live progress bar; downloaded
  client+libraries+fabric+~800MB assets; game process actually started
  (fabric loader log) and died scanning my FAKE stub jei jar (corrupt zip
  from seeding, removed; only real fabric-api+sodium remain).
- REAL BUG FIXED: game exit code was printed but never propagated, so a
  crashed game exited the CLI 0 and the GUI showed "finished", no crash
  dialog. Now launch returns Err on non-zero game exit; activity row says
  "crashed"; GUI crash_report dialog fires (GUI side already handled
  ok=false). Pushed, building in kb17.
- Minor: activity row detail text ("starting the game") stays after finish.
- NEXT: when kb17 B=0, relaunch Survival -> expect mod scan to pass, game to
  die on headless GL (environmental), launcher to show CRASHED + crash
  dialog (verifies the fix end-to-end). Screenshot crash dialog. Then
  remaining pages (accounts/java/bedrock/settings/about), min/max/close
  click test, new-instance sheet via Ctrl+N + typing. Then release 0.0.2.

## 15:40Z — Play test: game boots to title screen (full PASS); signal-kill gap fixed
- Release binary launched Minecraft 1.21.1 (Survival, Fabric + fabric-api + sodium) to the real title screen in Xvfb/llvmpipe. Screenshot 32-crash.png sent to parent. Play flow = PASS end-to-end.
- Gap found: SIGKILL'd game (OOM-style) reported code None -> GUI said "finished", no crash dialog. Fixed: None code = crash unless user-initiated stop (stopping flag in ctrl_c arm). Pushed (clippy/tests on instabox pass: kc19 C=0, kt19 T=0). Release rebuild kb19 still running at handoff.
- NEXT (in order): 1) confirm kb19 B=0 and re-run kill test on new binary -> expect "crashed" + crash dialog (screenshot to parent). 2) Finish GUI pass: accounts/java/bedrock/settings/about pages, min/max/close clicks, Ctrl+N new-instance sheet + typing, wizard page 2 skip, details pane. 3) Update wake prompt to 0.0.2 phase, then release 0.0.2 (Windows NSIS installer ships untested), then delete STATE.md.
- Xvfb GUI scripts: /tmp/gshot34.sh (launch+play), /tmp/gshot35.sh (kill java + shots); shots in /tmp/gshots14/. Test data: /tmp/gdata (assets pre-downloaded, /tmp tmpfs 54% used).

## 16:12Z — GUI pass done; logs-tab fix building; Windows no-console fix in check
- Full GUI click-through complete, per-screen report sent to parent 16:07Z. All PASS except logs tab (blank even with latest.log on disk: bare Text inside Flickable painted nothing; switched to wrapping-Label pattern, kb21 B=0, visual re-verify still owed) and min/max (untestable: WM-less Xvfb).
- USER REPORT (16:09Z): "When koko launch in windows os theres a terminal". Fixed: (1) release exe is now windows-subsystem (#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")] in main.rs); (2) every child spawn wrapped in CREATE_NO_WINDOW via kokomc_core::platform::with_no_window[_tokio] (game launch, java probes, bedrock, updaters, URL/file openers, notify, GUI's own-exe spawns); (3) CLI mode with args AttachConsole(ATTACH_PARENT_PROCESS) so terminal use still shows output; (4) NSIS shortcuts already target kokomc.exe directly. Label: BUILD-CHECKED ONLY, never run on Windows.
- IN FLIGHT on instabox: kw1 = cargo check --workspace --target x86_64-pc-windows-msvc (verifies cfg(windows) code compiles; target installed this session), then kb22 = Linux release rebuild. Poll /tmp/kw1.log for W= and /tmp/kb22.log for B=.
- NEXT: 1) read kw1 W= (fix any windows-target errors, likely creation_flags trait import or AttachConsole signature). 2) Re-verify logs tab + crash-dialog wrap on kb21/kb22 binary (scripts /tmp/gshot43.sh pattern, shots /tmp/gshots15/). 3) Report no-console fix to parent. 4) Release 0.0.2 (includes NSIS installer, untested on Windows), update wake prompt, delete STATE.md.

## 16:39Z — Windows no-console checked; logs-tab fix take 2 building; 0.0.2 prepped
- Windows full cargo check for x86_64-pc-windows-msvc CANNOT run on instabox: aws-lc-sys (TLS dep) needs MSVC to compile C. Irrelevant for release: CI's windows-latest runner builds it for real (as it did for 0.0.1). My exact cfg(windows) code (creation_flags/CommandExt, AttachConsole extern, windows_subsystem attr) type-checks for the msvc target via a standalone rustc probe (/tmp/wincheck.rs — compiles, only link.exe missing as expected).
- Windows target left installed on instabox; /data back to 67% after deleting target/debug (6.5G!). target/debug was the disk hog; never keep debug builds.
- Logs-tab blank: CLI reads the same log fine (kokomc logs survival) — pure Slint rendering. Take 1 (Label width: parent.width in Flickable) still blank. Take 2 (16:26Z push): VerticalLayout inside Flickable, exactly matching working tabs 1/2/4. Building in kb23 chain (clippy C=0 done; tests compiling at handoff).
- 0.0.2 PREPPED locally: RELEASE_NOTES.md rewritten for 0.0.2 (uncommitted). Still to do: bump Cargo.toml workspace version 0.0.1 -> 0.0.2 and ci.yml env VERSION -> 0.0.2, commit, verify logs tab visually on kb23 binary (script /tmp/gshot44.sh, shot /tmp/gshots15/67-*), then git tag 0.0.2 + push tag (manual token command), watch CI, update wake prompt to post-release phase, delete STATE.md.
- CI releases via tag push: softprops/action-gh-release, prerelease: true, body from RELEASE_NOTES.md.

## 16:49Z — logs tab VERIFIED fixed; 0.0.2 staged, tag push remaining
- Logs tab renders the real game log now (VerticalLayout-in-Flickable pattern; shot /tmp/gshots15/66-logs-fixed_000.png, local /tmp/67-logs-vl.png, sent to parent). GUI pass 100% done, all findings fixed+verified.
- Windows no-console code compiles for msvc target (standalone rustc probe; full workspace check impossible here due to aws-lc-sys needing MSVC - CI windows runner covers it).
- Clippy C=0, tests T=0, release kb23 B=0 (all at 16:47Z).
- PUSHED: version bump 0.0.2 (Cargo.toml + ci.yml VERSION) + RELEASE_NOTES.md rewritten for 0.0.2.
- REMAINING (next run): git tag 0.0.2 && push tag via the manual token command; watch CI (build/linux-packages/flatpak/windows-installer/release jobs); verify release assets + report link; update wake prompt to post-release phase; delete STATE.md.

## 17:11Z — 0.0.2 tag pushed, CI building (2nd attempt)
- Tag 0.0.2 (on commit incl. fmt + unsafe-scoping fixes) pushed 17:04Z. Active CI run: https://github.com/74mdi/kokomc/actions/runs/47545685903 — audit+test green, matrix builds (linux/windows/macos) in progress at handoff. After builds: linux-packages, flatpak, windows-installer, then release job publishes the pre-release from RELEASE_NOTES.md.
- First CI attempt failed: (1) cargo fmt --check (python-patched code never fmt'd — now fmt-verified before every push); (2) windows build: crate denies unsafe, AttachConsole FFI is unsafe -> one scoped #[allow(unsafe_code)] fn attach_parent_console_for_cli in main.rs, documented; removed unused CommandExt import in no_window_tokio (tokio has inherent creation_flags on Windows).
- Tag re-push procedure (works): delete remote tag via token extraheader push :refs/tags/0.0.2, local git tag -d, retag, push. Token: same as /tmp/pushkokomc.sh uses.
- Verified via API: 0.0.1 release still live (11 assets) — parent asked after the site showed an empty releases page (transient).
- NEXT: poll run 47545685903 (curl api.github.com/repos/74mdi/kokomc/actions/runs/47545685903/jobs). If a job fails, read job log (needs Authorization: Bearer token from /home/sandbox/.vault/github-token-koko-ca78e6/password). When green: verify release assets via releases API, report link to parent, update wake prompt to post-release phase, delete STATE.md.

## 17:49Z — installer CI fixes x2, third tag push building
- Installer attempt 1: makensis not on PATH after choco install -> full path "/c/Program Files (x86)/NSIS/makensis.exe".
- Installer attempt 2: Git Bash MSYS path conversion ate /DVERSION=0.0.2 into C:/Program Files/Git/DVERSION=0.0.2 -> MSYS_NO_PATHCONV=1 prefix.
- Active CI run: https://github.com/74mdi/kokomc/actions/runs/47550070791 (tag 0.0.2 on commit with both installer fixes). All other jobs were green twice already; only the installer step kept failing, so watch windows-installer then release.
- NEXT (unchanged): run green -> verify release assets via releases API -> report link to parent -> update wake prompt to post-release -> delete STATE.md. If windows-installer fails again, read its job log with the Bearer token.

## Releases since 0.0.2 (updated 18:40Z)
- 0.0.3: activity-row fix, TLS ring, licence lines, main.rs split, keyboard shortcut fix. 0.0.4: `kokomc man`, notifications. 0.0.5: lockfile GUI, loadouts GUI. 0.0.6: update-check 404 fix and stable/beta channel, local server page. 0.0.7: channel toggle, Discord row fix, inert auto-update toggle removed, log share GUI. 0.0.8: visible focus on toggles, options sync GUI. 0.0.9: new-instance sheet takes keyboard focus (bug since 0.0.1), bedrock APK import GUI (only the missing-file path tested). 0.0.10: get mods search focus fix (bug since 0.0.1), activity stop game and retry last launch (stop tested live on Linux; Windows stop untested; retry click tested live). No pause button by design. 0.0.11: get mods checkboxes keyboard-reachable (bug since 0.0.1), mod detail markup cleanup, download file-count bar on the activity row (parser unit-tested, bar visual unseen). 0.0.12: tab rows take keyboard focus (KNOWN BUG: mouse clicks on tab rows only focused, fixed in 0.0.13), nested image-in-link markdown fix. 0.0.13: tab mouse clicks fixed, stop during download works (bug since 0.0.1), focus traps in new-instance and get mods sheets, bar seen live. 0.0.14: download pause/resume (Unix, tested live), byte progress, mod-detail tables as rows, Shift+Tab traps in both sheets. All pre-releases with 13 assets, verified via API. 0.0.15: new K logo, total play time, back up settings and a whole instance (CLI and GUI, buttons not clicked in the app), author credit moved to a Settings footer, site source in web/ (not deployed yet). Pre-release, 13 assets, verified via API. 0.0.16: self-update fixed (real asset names, checksum, version check, rollback; mock-tested), install button in the update dialog on Linux. 0.0.17: Linux builds moved to Ubuntu 22.04 (glibc 2.35), every earlier Linux binary needed glibc 2.43 and did not start on common distros; CI guard added. 0.0.18: restore-instance and restore-settings (CLI, unit-tested, no GUI yet), credit line out of --version and the man page. 0.0.19: backups list with restore buttons in Settings (instance restore seen, settings restore not clicked), "1 instance" wording.
- Still open: tasks panel (pause/cancel/retry), keyboard walk of wizard, mods browse, server, bedrock pages, per-file download bar, per-screen reference diffs, Technic/ATLauncher import (deferred, known issue), GPU renderer measurement. Licence choice (Royalty-free 2.0 vs GPLv3) is still an open owner decision.
- Never run: Windows/macOS GUI, installer, arm64, Microsoft sign-in, CurseForge, Bedrock APK, `update --apply`.
- 0.0.20: bedrock page remove button (two presses, seen), backend check-for-update and update-now buttons (clicked, output shown), bedrock tab in the new-instance sheet (seen, creates offline), liteloader tab made vanilla since 0.0.15 fixed, bedrock rows say Bedrock not Vanilla (seen), backup rows show bytes under 1 KB and a kind tag (0 KB bug and missing kind, both from 0.0.19). Bedrock game runtime and real backend update still untested.
- 0.0.21: bedrock instance page: worlds tab (backup, duplicate seen, delete sure?), packs tab (list, install input, check button), game build picker on overview (seen, config verified), java-only controls hidden for bedrock, d-info reads Bedrock Edition. Pack install button and world backup/delete buttons not clicked in the window.
- 0.0.22: bedrock worlds tab export (seen, file verified) and import .mcworld (seen, folder verified); packs tab per-world on/off with a world selector (seen, world_resource_packs.json verified); world row size column fix. Backup/delete buttons still not clicked in the window.
- 0.0.23: bedrock options tab (set/unset/error toast all clicked, config verified on disk).

## 0.0.24 (2026-12-08)
- Keyboard audit: NavItem gains a FocusScope (Space/Enter activates, accent focus border); Tab component forwards unhandled keys to the Keys global and fs.focus() on click. Window shortcuts were dead inside focused tabs before.
- Pixel-verified on local build: b24-tab.png (focus border), b24-ctrl1.png (Ctrl+1 from focused worlds tab). Re-shot on the 0.0.24 build before report.

## 0.0.25 (2026-12-08)
- Bedrock pads tab in the window: pad_rows() maps bedrock_pads::detect() to rows (name, plain status, device + fix hints), refresh button re-scans. Empty state clicked; no controller on the test machine, so populated rows not pixel-tested.
## 0.0.26 (2026-12-08)
- Frameless resize: 6px edge strips (w/e/s) and 12px bottom corners (sw/se) call win-resize-start; gui.rs maps the direction to winit drag_resize_window so the OS runs the resize.
- Found and fixed a pre-existing X11 cap: Window had no explicit max-width, Slint derived max=760 from min-width, so the window opened at 760x640 (not preferred 980x640) and could not grow. Added max-width: 100000px; hints now min 760x480, opens 980x640.
- Pixel-verified on local build under Xvfb+xfwm4: east edge 980->1123 wide; SE corner 980x640->1066x706. Title-bar drag (move) still works. Re-shoot from the 0.0.26 build before report.
## 0.0.27 (2026-12-08)
- New-instance sheet: version KInput disabled when loader is bedrock (KInput gains an enabled passthrough to the inner TextInput, opacity 0.45 when off).
- ci-shots.sh: seeds a Pocket bedrock instance (2 worlds + Test Pack + gfx_fancyskies=0), tours all six bedrock tabs, starts xfwm4 when present and ends with an edge-resize and title-bar-drag shot. Fixed hover coords for min/max/close (945/823 at y=14). shots.yml installs xfwm4.
- Tour quirk documented in-script: first synthetic press after a jumped mousemove can land at the old position; chrome drags use a settle press first.
- Pixel-verified on this build: full tour run, every new shot eyeballed (bedrock tabs show seeded rows, resize narrows the window, drag moves it, bedrock loader greys the version field).
## 0.0.28 (2026-12-08)
- GUI launch path kept a 6-line tail of the CLI's stderr (minus download progress); on a failed launch the crash sheet prefers the CLI's "error:" line over the generic log fallback (crash_report takes cli_note). Before, a pre-game failure (e.g. no Bedrock APK) showed "see the logs tab" with an empty logs tab.
- on_play guard: running_id non-empty -> toast "a game is already running; stop it first". Fixes double-click spawning two CLI children (seen as duplicate crash notifications in the harness).
- notify.rs game_ended copy: "The Logs tab in kokomc has the details."
- Pixel-verified on this build: b28 crash sheet shows the import hint; single notification with new wording; double-click on play = one launch. Game runtime untested (no APK).

## 0.0.29 (2026-12-08)
- Crash dialog in main.slint: height follows content (min(crash-vl.preferred-height, 460px)), Flickable dropped. Parent relayed the owner's "no empty spaces in dialogs or pages" rule; new-instance sheet and mods page checked in the ci-shots tour, no similar gap; update dialog and the 250px centered sheet not individually re-checked.
- Pixel-verified on this build (see the report shot).

## 0.0.31 (2026-12-08; includes the untagged 0.0.30 dialog work)
- main.slint: get-content browser height = min(480, max(300, 235 + results*60)); update dialog height follows upd-vl.preferred-height. Browser pixel-verified at 1 result and 10 results on this build (footer v0.0.30). Update dialog not rendered in the tour (needs a newer release feed); change is the same pattern as the crash sheet.
- Windows: .cargo/config.toml sets +crt-static for windows-msvc; scripts/check-pe-imports.py (byte scan of DLL names) runs in the Windows build job. Reported by the user: VCRUNTIME140.dll not found on real hardware.
- Icon: K shifted 19px left in assets/icon-256.png so margins are 57/57 (L/R) and 51/51 (T/B); icon.ico rebuilt (256/64/48/32/16); scripts/check-icon.py in the audit job (pip pillow).

## 0.0.32
- main.slint/gui.rs: java page install row (vendor tabs, major input, install) via a child `java-runtime install` process; java-status label; list refreshes on success. Fixed the wrong CLI hint text.

## 0.0.33
- main.slint handle-key: Escape also closes update-open (unless update-busy) and crash-open. Update dialog pixel-checked: Escape closes it; dialog tight (feed trick: KOKOMC_UPDATE_API to a local http.server).

## 0.0.34
- main.slint: modpack tab on the new-instance sheet (width 680), open-modpacks callback; gui.rs on_open_modpacks clears cur, opens browse kind 3; pack install streams child stdout into browse status. modscmd PackInstall prints "files N/M".

## 0.0.35
- settings: curseforge key field (setting-str-changed curseforge_api_key, cf-key property); curseforge.rs error text fixed (KOKOMC_CURSEFORGE_KEY, names the settings field).

## 0.0.36
- ftb.rs search (modpacks.ch /search, per-hit detail); mods ftb-search prints modrinth-shaped JSON; gui on_browse_search appends it for kind modpack; download handler routes slug ftb:ID to import.

## 0.0.37
- main.rs Import ftb: passes an on_progress that prints "files N/M" per finished file.
- backup.rs: backup_settings re-serializes Settings with curseforge_api_key cleared; restore_settings keeps the local key when set. Regression test added.

## 0.0.38
- settings.rs save(): chmod 0600 on the tmp file before rename (unix). Test saved_settings_are_owner_only.

## 0.0.39
- main.slint: cf-key-shown property, curseforge key input-type password unless shown, show/hide KButton.

## 0.0.40
- gui.rs on_browse_info: ftb: slugs show row.desc locally, no mods info call. main.slint: detail Heading wrap word-wrap.

## 0.0.41
- main.slint details pane: height min(parent.height, dhead+dlines preferred + padding); named dhead and dlines.

## 0.0.42
- localserver.rs: Entry/entry/list/read_mc/write_mc/read_kind/write_kind/kind_label; setup writes .kokomc-kind; run reads mc through read_mc; `local-server list` prints name, mc, kind; unit test lists_set_up_servers.
- gui.rs: srv_refresh (list + srv-ready + EULA mirror), srv_open fills name/mc/kind/eula, start and geyser refuse a server that is not set up, start explains an unaccepted EULA in plain words, CLI "error: " prefix stripped from failure text, list refreshed after every server child exits.
- main.slint server page: "set up here" list with open buttons, geyser gated on paper, start gated on the name existing, name field re-checks readiness on edit.

## 0.0.43
- main.slint/components.slint: KButton danger variant; overview tab ends with a delete button (armed label red); instances filter text bound to filter-text and the empty state now separates "no instances" from "nothing matches".
- gui.rs: filter_instances helper shared by the filter and the delete refresh; on_delete_instance (arm, 0.7s guard, refuse while running, refresh list under the current filter, back to instances, toast); detail() disarms.
- docs/FEATURES.md: delete section, row 13 cell, and the stale "missing" line trimmed to what is still missing.

## 0.0.44
- main.slint accounts page: "sign in with microsoft" button plus login-status label; the remove button arms (red "sure? sign-in goes"); settings gains a microsoft client id field.
- gui.rs: Arm helper shared by the instance delete and account remove (0.7s, refuses a double-click); on_login_microsoft spawns `kokomc login` as a child, streams stdout into login-status, maps the missing-client-id failure to a plain sentence, refreshes the accounts model in the event loop; remove-account toast names the account.
- docs/microsoft-login.md written (three error messages already pointed at it).

## 0.0.45
- main.slint: "cancel" button in the accounts sign-in row, shown only while login-busy; new cancel-login callback.
- gui.rs: the sign-in child lives in a shared slot with a cancelled flag; the worker reaps it with try_wait so cancel can kill it, a cancelled run returns without touching the status line or the account list, and a missing current_exe no longer leaves the button stuck busy.
- tests.rs: cancel_clears_a_pending_sign_in in the gui_suite.
- docs/FEATURES.md: cancel line in the sign-in section.

## 0.0.46
- main.slint: accepted handlers on the seven settings inputs (discord app id, min/max memory, downloads at once, curseforge key, microsoft client id) and on the accounts offline name field, each mirroring its save button.
- gui.rs: setting_str_changed gained the missing "ms_client_id" arm (0.0.44 shipped the field without it, so the value was never saved); tests.rs: ms_client_id_setting_persists.

## 0.0.47
- main.slint: the dark theme toggle now writes setting-str-changed("theme", ...) instead of only flipping the window property.
- gui.rs: "theme" arm in setting_str_changed; build() reads settings.theme and calls set_dark(theme != "light"), which was never read at startup.
- tests.rs: theme_choice_persists (writes the setting, then builds a second window and asserts it starts light).

## 0.0.48
- main.slint: accepted handlers on the server form's name and minecraft version fields (both call root.srv-setup, guarded while a server is running) and on the new-instance sheet's version field (mcv calls nm.accepted, so both fields create with the same reset).
- No Rust change; the validation lives in gui.rs already (name is a plain folder name, version is not empty, both toast the reason), so the Enter keys add no new code path.
- Window checks on the 0.0.48 build: Enter in the version field created "entertest" 1.21.1 and closed the sheet; Enter in the server form with the name probe and 1.21.1 set up the server and downloaded servers/probe/server.jar; empty fields showed the same two messages the button gives.
- Gates on this tree: cargo fmt, clippy --workspace --all-targets -D warnings, cargo test --workspace (262 + 19 + 7 pass), scripts/audit-files.sh.

## 0.0.49
- main.slint: the instance overview's "versions and loaders: kokomc instance --help" line is replaced by a version field, five loader tabs and an apply button that arms first (danger, "sure? mods"); the tab 0 content is wrapped in a Flickable because the new section overflowed the window.
- gui.rs: on_save_version loads the instance by the current id, rejects an empty version, clears the loader version when the loader kind changes, saves, refreshes the list and the detail, and toasts; loader_index and loader_kind map the tab order; detail() seeds d-edit-mc and d-edit-loader and resets d-mc-confirm.
- gui tests: version_and_loader_survive_a_reload.
- Window checks on the 0.0.49 build: the two-step apply took probe2 from 1.21.1 Vanilla to 1.20.1 Fabric, Enter in the version field took it to 1.20.4, instance.cfg showed mc_version and loader kind = "fabric" with an empty loader version, and the header and summary rows followed.
- Gates on this tree: cargo fmt, clippy --workspace --all-targets -D warnings, cargo test --workspace (262 + 20 + 7 pass), scripts/audit-files.sh.

## 0.0.50
- main.slint: the accounts page, the local server page and the activity page each wrap their VerticalLayout in a Flickable; nothing else changes.
- Window check on the 0.0.50 build: ten offline profiles on the accounts page, wheel scroll brought the add-offline row and the sign-in button into view.
- Window check on the 0.0.58 build: the first run's second step showed the defaults filled and the create button live, emptying the name showed the line and greyed the button, and Enter in the name field created the instance and closed the wizard. Report image /downloads/b58-firstrun.png (980x640, footer v0.0.58).
- Gates on this tree: cargo fmt, clippy --workspace --all-targets -D warnings, cargo test --workspace, scripts/audit-files.sh.

## 0.0.51
- main.slint: Enter in the version field arms and confirms through the same d-mc-confirm flag the apply button uses; changed d-edit-mc and changed d-edit-loader clear the flag, and opening another instance already cleared it.
- Window check on the 0.0.51 build: one Enter armed the button and left instance.cfg at 1.20.4, a second Enter wrote 1.21; editing the field or picking another loader tab disarmed without saving.
- Window check on the 0.0.58 build: the first run's second step showed the defaults filled and the create button live, emptying the name showed the line and greyed the button, and Enter in the name field created the instance and closed the wizard. Report image /downloads/b58-firstrun.png (980x640, footer v0.0.58).
- Gates on this tree: cargo fmt, clippy --workspace --all-targets -D warnings, cargo test --workspace, scripts/audit-files.sh.

## 0.0.52
- main.slint: the apply version button is disabled while the version field is empty, and Enter in that field does nothing until a version is typed.
- Window check on the 0.0.52 build: field cleared, button greyed, Enter left instance.cfg at 1.20.4.
- Window check on the 0.0.58 build: the first run's second step showed the defaults filled and the create button live, emptying the name showed the line and greyed the button, and Enter in the name field created the instance and closed the wizard. Report image /downloads/b58-firstrun.png (980x640, footer v0.0.58).
- Gates on this tree: cargo fmt, clippy --workspace --all-targets -D warnings, cargo test --workspace, scripts/audit-files.sh.

## 0.0.53
- main.slint: a mem-ok guard (empty or 512 or more) disables the save button, ignores Enter in the name and memory fields, and shows a line under the row explaining the field.
- Window check on the 0.0.53 build: 200 in the memory field showed the line, greyed save, and Enter left max_mem_mb at 4096.
- Window check on the 0.0.58 build: the first run's second step showed the defaults filled and the create button live, emptying the name showed the line and greyed the button, and Enter in the name field created the instance and closed the wizard. Report image /downloads/b58-firstrun.png (980x640, footer v0.0.58).
- Gates on this tree: cargo fmt, clippy --workspace --all-targets -D warnings, cargo test --workspace, scripts/audit-files.sh.

## 0.0.54
- main.slint: InstanceCard gets a FocusScope before the play button; Enter or Space calls open(), unhandled keys go to the Keys global, and the card border and background light up on focus like a hover.
- Window check on the 0.0.54 build: Tab from the sidebar reached the first card with the accent border, Enter opened its overview, Esc returned.
- Window check on the 0.0.58 build: the first run's second step showed the defaults filled and the create button live, emptying the name showed the line and greyed the button, and Enter in the name field created the instance and closed the wizard. Report image /downloads/b58-firstrun.png (980x640, footer v0.0.58).
- Gates on this tree: cargo fmt, clippy --workspace --all-targets -D warnings, cargo test --workspace, scripts/audit-files.sh.

## 0.0.55
- main.slint: three more resize strips at the top of the window, the north edge (6px) and the two top corners (12px), each starting the OS resize on a left press; they sit above the title bar, so the top 6px resizes rather than drags.
- gui.rs: win-resize-start maps "n", "nw" and "ne" to the matching ResizeDirection.
- Window check on the 0.0.55 build: dragging the top edge changed the height from above and the top-left corner changed both the left side and the top.
- Window check on the 0.0.58 build: the first run's second step showed the defaults filled and the create button live, emptying the name showed the line and greyed the button, and Enter in the name field created the instance and closed the wizard. Report image /downloads/b58-firstrun.png (980x640, footer v0.0.58).
- Gates on this tree: cargo fmt, clippy --workspace --all-targets -D warnings, cargo test --workspace, scripts/audit-files.sh.

## 0.0.56
- main.slint: InstanceCard gets idx, cols, count and want, a move-to(int) callback, and left/right/up/down handling in its FocusScope; the card focuses itself in changed want when the wanted index is its own; root.card-want carries the request and the grid wires idx, grid.cols, root.instances.length and want.
- Window check on the 0.0.56 build: with three instances, Tab reached the first card, the right arrow moved the border to the second, the down arrow moved it to the card below, Enter opened the focused card.
- Window check on the 0.0.58 build: the first run's second step showed the defaults filled and the create button live, emptying the name showed the line and greyed the button, and Enter in the name field created the instance and closed the wizard. Report image /downloads/b58-firstrun.png (980x640, footer v0.0.58).
- Gates on this tree: cargo fmt, clippy --workspace --all-targets -D warnings, cargo test --workspace, scripts/audit-files.sh.

## 0.0.57
- main.slint: a line under the new instance name field, shown while the name is empty, that says a name is needed before the instance can be created.
- Window check on the 0.0.57 build: Ctrl+N opened the sheet with the line and a greyed create button, typing a name removed the line and enabled the button.
- Window check on the 0.0.58 build: the first run's second step showed the defaults filled and the create button live, emptying the name showed the line and greyed the button, and Enter in the name field created the instance and closed the wizard. Report image /downloads/b58-firstrun.png (980x640, footer v0.0.58).
- Gates on this tree: cargo fmt, clippy --workspace --all-targets -D warnings, cargo test --workspace, scripts/audit-files.sh.

## 0.0.58
- main.slint: first run step two takes Enter in the name and version fields (same callback as the create button, inert while either is empty), a line under the fields while either is empty, and the wizard box sizes to wiz-vl.preferred-height instead of a fixed 250px. The Bedrock import label field takes Enter and starts the import when a path is filled in.
- Window check on the 0.0.58 build: the first run's second step showed the defaults filled and the create button live, emptying the name showed the line and greyed the button, and Enter in the name field created the instance and closed the wizard. Report image /downloads/b58-firstrun.png (980x640, footer v0.0.58).
- Gates on this tree: cargo fmt, clippy --workspace --all-targets -D warnings, cargo test --workspace, scripts/audit-files.sh.

## 0.0.59
- main.slint: Ctrl+F sets page 0 and bumps filter-want, and a changed filter-want handler focuses the filter field; Esc clears the filter when no sheet or detail page is open, and otherwise closes what is open as before. components.slint: KInput forwards Ctrl+F through the Keys global with the other window shortcuts.
- Window check on the 0.0.59 build: typing zzz in the filter showed the nothing matches line, Esc cleared it and the grid came back, Ctrl+F focused the filter and typing min narrowed the grid. Report image /downloads/b59-filter.png (980x640, footer v0.0.59).
- Gates on this tree: cargo fmt, clippy --workspace --all-targets -D warnings, cargo test --workspace, scripts/audit-files.sh.

## 0.0.60
- main.slint: the filter field's accepted handler opens the only remaining match (open-instance, tab 0, page 4); the Esc branch no longer clears nm, mcv and new-loader, so every dismissal path keeps the draft.
- Window check on the 0.0.60 build: Enter in the filter with one match opened the instance page; a typed name survived Esc and came back on Ctrl+N. Report image /downloads/b60-draft.png (980x640, footer v0.0.60).
- Gates on this tree: cargo fmt, clippy --workspace --all-targets -D warnings, cargo test --workspace, scripts/audit-files.sh.

## 0.0.61
- main.slint: the filter field's accepted handler calls keys.focus() after opening the instance, since the field it was focused in belongs to the page that is hidden by the switch.
- Window check on the 0.0.61 build: filter to one instance, Enter opened its page, Ctrl+N then opened the new instance sheet. Report image /downloads/b61-keys.png (980x640, footer v0.0.61).
- Gates on this tree: cargo fmt, clippy --workspace --all-targets -D warnings, cargo test --workspace, scripts/audit-files.sh.

## 0.0.62
- gui.rs: on_browse_download's modpack branch snapshots the instance ids before the install, and after the pack-install child exits the event loop callback refreshes the grid (set_instance_list) and, when exactly one new id appeared, calls invoke_open_instance plus tab 0, page 4, browse_open false. The closure only carries the data dir PathBuf and the id set, since upgrade_in_event_loop needs Send. New helper only_new(before, after) with unit tests (one new id -> Some, none or two -> None).
- Window check on the 0.0.62 build: the browse sheet searched "fabulously", the modpacks tab listed Fabulously Optimized, selecting it and pressing download selected installed it, the sheet closed on its own and the Fabulously Optimized page was on screen (26.2 Fabric, 49 mods), so the sheet closed and the new instance page opened by itself. Report image /downloads/b62-pack.png (980x640, footer v0.0.62).
- Gates on this tree: cargo fmt, clippy --workspace --all-targets -D warnings, cargo test --workspace (262 + 23 + 7 passed), scripts/audit-files.sh.

## 0.0.63
- gui.rs: the Bedrock overview rows gain a "game files" row from a new game_files_label(builds, want) helper: "none yet" when nothing is imported, the newest build's label when the instance uses the newest, the picked build's label otherwise, and a named "none yet, this instance wants X" when the picked build is gone. set_d_bd_nogame feeds a new d-bd-nogame flag.
- main.slint: d-bd-nogame property plus a wrapped line under the overview table telling the user to import their own APK on the bedrock page.
- Window check on the 0.0.63 build: a fresh Bedrock instance showed "game files  none yet" and the import line under the table. Report image /downloads/b63-bedrock.png (980x640, footer v0.0.63). The imported-build labels are unit tested only (checked in CI).
- Gates on this tree: cargo fmt, clippy --workspace --all-targets -D warnings, cargo test --workspace (262 + 27 + 7 passed), scripts/audit-files.sh.

## 0.0.64
- main.slint: the overview tab is a plain VerticalLayout instead of a Flickable. Inside a Flickable the content layout takes its natural width, so a short overview (a Bedrock instance) left the rows at about 420px: the import line wrapped in a narrow column and the bottom buttons were squeezed until their labels were clipped. Three other attempts are recorded in the wake prompt as dead ends (parent.width is circular, a layout id shifted the content, a Rectangle wrapper collapsed the content).
- Window check on the 0.0.64 build: a Bedrock instance's overview spanned the page with the import line across it and a full duplicate / back up instance / delete instance row; a Fabric instance (49 mods) looked unchanged. Report image /downloads/b64-width.png (980x640, footer v0.0.64).
- Gates on this tree: cargo fmt, clippy --workspace --all-targets -D warnings, cargo test --workspace (262 + 27 + 7 passed), scripts/audit-files.sh.

## 0.0.65
- gui.rs: on_play checks a Bedrock instance before spawning the launcher: with no imported build (or with its picked build gone) it toasts and switches to the bedrock page (set_page 6) instead of launching something that can only fail. New helper bedrock_can_play(builds, want) with three unit tests.
- components.slint: Toast width is min(620px, text preferred width + padding) instead of a fixed 360px, so a longer message is no longer elided mid-word.
- Window check on the 0.0.65 build: play on a Bedrock instance with no APK opened the bedrock page and showed the full toast. Report image /downloads/b65-bedrockplay.png (980x640, footer v0.0.65).
- Gates on this tree: cargo fmt, clippy --workspace --all-targets -D warnings, cargo test --workspace (262 + 30 + 7 passed), scripts/audit-files.sh.

## 0.0.66
- main.slint: new PickRow struct, pick-open / pick-dir / pick-note / pick-rows properties and pick-open-at / pick-up / pick-enter callbacks; a browse button on the bedrock page next to the path box; a picker sheet (folders first, then .apk files, sized to the folder) that fills bd-path; a clearer empty state ("browse to the .apk you downloaded from your own Google Play purchase, then press import").
- gui.rs: is_apk / apk_rows / pick_start helpers plus the three picker handlers; the import handler now refuses a missing file and a non-.apk file with plain sentences before spawning the CLI. Four unit tests in mod pick_tests.

## 0.0.67
- gui.rs: on_play checks the backend as well as the game files for a Bedrock instance and toasts "the bedrock backend is not set up yet: download it on the bedrock page" before opening the bedrock page; set_bd_ready at build time; a finished backend install refreshes the backend line and the button set in the event loop.
- main.slint: bd-ready property; the page explains the backend step when it is missing, and the backend row shows one primary "download backend" button until it is installed, then check for update / update now.

## 0.0.68
- gui.rs: cached_newest_release reads layout.cache()/version_manifest.json through kokomc_core::meta::mojang::Manifest; at build time the server page's version box fills from it when empty and srv-newest-ver carries the value; on_srv_use_newest puts it back (toast when nothing is cached). Three unit tests in mod newest_release_tests (good cache, missing cache, broken cache).
- main.slint: srv-mc defaults to empty instead of a fixed 1.21.1, srv-newest-ver property, srv-use-newest callback, a newest button beside the version box, and a line that names the newest version or tells the user to type one.

## 0.0.69
- main.rs: `login` prints the page and the code on their own lines (`open <uri>`, `code <CODE>`) instead of one sentence, for the launcher as much as for a terminal.
- gui.rs: login_line() splits those lines into LoginLine::Url / Code / Other, feeding the new login-url and login-code properties; the code and page are cleared when a sign-in starts, finishes, fails or is cancelled; a copy-text callback puts text on the clipboard through arboard (already in the tree via slint's winit backend, no new crate) with a "copied" toast. Three unit tests in mod login_line_tests.
- main.slint: login-code / login-url properties and a copy-text callback; the accounts page shows an empty-state sentence when there are no accounts yet, and a sign-in panel with the code at 26px, letter-spaced, plus copy code and open the page buttons.

## 0.0.70
- gui.rs: pack_target() reads a typed pack code (number or ftb:<n> -> FTB, lowercase slug -> Modrinth) with three unit tests in mod pack_target_tests; stream_pack() and open_new_instance() pull the pack install plumbing out of the bulk loop so the code path and the selected rows behave the same; on_pack_from_code installs the code and opens the new instance.
- main.slint: pack-from-code callback; on the modpacks tab a line saying a pack installs as its own instance, an install from code row with a code box and button, and the sheet button reading install selected instead of download selected.

## 0.0.71
- .github/workflows/ci.yml: the flatpak job pins runs-on ubuntu-24.04 and enables universe before installing flatpak and flatpak-builder; 0.0.70's tag run failed on ubuntu-latest with "Unable to locate package flatpak", which skipped the release.
- main.slint: the java page says which major version goes with which Minecraft version (1.20.5+ 21, 1.18 to 1.20.4 17, older 8).
- .github/workflows/ci.yml: the test job and the Linux build job enable universe before installing the X11 and font development packages (main CI on e40b82b failed there: "Unable to locate package libfontconfig1-dev" on the new ubuntu-latest image). Version stays 0.0.71; this ships in the same release.

# KOKOMC state — 2026-12-10 16:00Z

Round 0.0.72: an instance says which modpack it came from.
- gui.rs: pack_name() and pack_label() read kokomc_core::modpack::load_state; the instances card uses the pack name in the loader slot, the overview gains a "pack" row ("not from a pack" when there is no record); instance_json gained "pack" and "pack_version".
- main.slint: the card's text column reserves room for the play button and the second line elides, because a long pack name used to run under the button.
- main.rs: recursion_limit raised to 256, the instance JSON object outgrew the default.
- Gates: fmt, clippy -D warnings, cargo test --workspace (262 + 7 tests), scripts/audit-files.sh all clean before the push.

Real-machine evidence this day, no code change: the 0.0.71 AppImage from the release extracts and launches on Linux (window up, footer v0.0.71, only a missing session-bus warning for xdg desktop settings), and the 0.0.71 .deb ships /usr/share/applications/kokomc.desktop plus the hicolor 256x256 icon.

# KOKOMC state — 2026-12-10 17:50Z

Round 0.0.73: first-run CLI messages. launch/skin with no account name the offline profile, import names a missing path, import --help documents ftb:ID and mods ftb-search. Live check: ftb:19 installed (547 files) and launched to the display error in a headless shell.

# KOKOMC state — 2026-12-10 17:56Z

Round 0.0.74 (user steering): version suggestions under the three Minecraft version boxes, from the cached Mojang manifest, newest first with the kind beside each. Clicking fills the box. Checked in the window on the v0.0.74 build for all three boxes. Background fetch path not exercised (cache was present).

# KOKOMC state — 2026-12-10 19:36Z

Round 0.0.74 follow-up (parent check): version suggestions now also come up on an empty data dir from one keystroke (download starts at startup, and a box typed in before it lands is filled with whatever it holds when it arrives), releases sort before snapshots and old builds so a number still reaches them, and the arrow keys plus Enter pick the highlighted row instead of submitting the form. Verified in the window on the v0.0.74 build against both a cached list and an empty data directory.

# KOKOMC state — 2026-12-10 22:06Z

Round 0.0.75: the activity page keeps the last launch across restarts. New kokomc-core module lastlaunch.rs writes `<data>/cache/last_launch.json` {instance, outcome, at} with load/save/record and three tests (round trip, nothing saved, damaged file reads as empty); gui.rs records "running" at launch start and the outcome at exit in the wait thread, reads the file back at build and fills last-launch plus a new slint last-note, which words a stale "running" record as "was running when kokomc closed". main.slint shows the line above the activity list. Checked in the window on the v0.0.75 build: launch, stop, restart, retry. Gates clean before the push.

# KOKOMC state — 2026-12-11 00:10Z

Round 0.0.76 (parent check): the settings page was taller than the default window, so Tab reached controls below the fold while the page did not follow. Fixed by splitting the page into two columns in main.slint (toggles left at 340px, settings right), tightening the right-hand labels to "on game launch" and "microsoft id", and narrowing the memory boxes and the button widths so both columns fit the 980x640 window. Slint scroll was tried three ways first (absolute-y does not exist, viewport-y leaves the page offset and dimmed, content-y does nothing, a hand-rolled clipped container loses the wheel) and the two-column layout was the one that held. Checked in the window on the v0.0.76 build: all controls visible, Tab through 26 stops with the ring always on screen, wheel leaves the page alone. Gates clean before the push.

# KOKOMC state — 2026-12-11 01:07Z

Round 0.0.77: the instance overview page had the same overflow as the settings page. On the "probe" 1.21.4 instance the overview ran past the bottom edge, so the "copy options from another instance" row sat below the fold while Tab could still reach it. Fixed in main.slint: the overview rows are now two columns (four rows each, `for o[i]` with `visible: mod(i, 2) == 0/1`), the java path and notes boxes share one row, and the instance page spacing went from Tokens.s3 to Tokens.s2. Checked in the window on the v0.0.77 build: the whole page is visible and Tab reaches the last row.

# KOKOMC state — 2026-12-11 02:00Z

Round 0.0.78: the instances grid had no scroll, so past ~14 instances the cards ran off the bottom while Tab could still focus them. The grid now sits in a `Flickable` with an explicit `height: rows * (58px + Tokens.s3) - Tokens.s3`, and each card reports its y when it takes focus (`property <bool> card-focus: fs.has-focus; changed card-focus => { root.focused-at(self.y); }`) so the page can nudge `grid-fl.content-y` just enough to show it. Writing content-y works cleanly here (unlike the page-level Flickable attempts in 0.0.76). Checked in the window on the v0.0.78 build with 20 instances in /tmp/g80: wheel scrolls, Tab walks the whole grid with the ring in view.

# KOKOMC state — 2026-12-11 02:37Z

Round 0.0.79: the window size and maximized state are now remembered. Settings gained `window_w`, `window_h`, `window_max` (defaults 980x640, false); gui.rs has `remember_window()` called from `on_win_close` and from `window().on_close_requested` (so a WM close counts too), and the restore runs after `w.show()`: the size directly, the maximized flag through a 120 ms single-shot timer because a window manager ignores it before the window is mapped. Checked in the window on the v0.0.79 build: 1200x780 saved and reopened; maximized saved and reopened maximized.

# KOKOMC state — 2026-12-11 04:15Z

Round 0.0.80: the scroll from 0.0.78 only guaranteed the focused play button was visible, so a card could be clipped by the bottom edge (inst17 in the parent's screenshot) and the last row could be half reachable. Fixed by making the card the only Tab stop in the list: the play button in InstanceCard is now `focusable: false`, the card's FocusScope handles Enter/Space as play and `o` / Ctrl+Enter as open, and the old `focused-at` callback plus the manual content-y nudge are gone, so nothing fights the toolkit's own scroll-to-focus. A 48px air Rectangle is the last child of `grid-fl`'s VerticalLayout so the last row never sits against the edge. KButton also gained `out property <bool> focused: fs.has-focus;` for the ring. Checked in the window on the v0.0.80 build with 20 instances: 30 Tabs lands the whole last card with air under it, and the wheel to the end leaves the last row whole. Gates clean before the push (fmt, audit, clippy -D warnings, 321 tests).

# KOKOMC state — 2026-12-11 05:00Z

Round 0.0.81: on the settings page the jvm preset row (vanilla / performance / modded) ran into the right edge of a 980x640 window, the last tab's text touching the border, and the launch row was nearly as tight. The Tab component's width formula dropped from `2 * Tokens.s3` to `2 * Tokens.s2`, and those two rows use `spacing: Tokens.s2`. Measured from the v0.0.81 build: the preset row's right edge went from x=977 (window edge 979, page margin 956) to x=946, the launch row to 930. Next audit item: the about page is more than half empty below the Slint card.

# KOKOMC state — 2026-12-11 05:31Z

Round 0.0.82: the about page was more than half empty below the Slint card, and the card sat in the middle of the sheet. It is now two columns: identity and attribution on the left, a full-height "this install" panel on the right with version, license, data folder, instances folder and settings path, and the Slint card pinned to the bottom of the panel. The paths come from a new `data-dir` property on AppWindow set from `layout.root` in gui.rs. Two layout traps cost a build each: `alignment: start` on the page's outer VerticalLayout and on the panel's inner one both stop `vertical-stretch` from doing anything, so the panel did not fill the page and the badge did not move to the bottom until both were removed. Also: `cargo build` was SIGKILLed once with leftover GUI processes running on the 2 GB box; pkill the harness before building.

# KOKOMC state — 2026-12-11 06:40Z

Round 0.0.83: two things the parent reported on the settings page plus a correction to 0.0.82's about page. Settings: the three hint boxes held sentences that the narrow fields sliced ("only for Curs", "needed for Microsoft s", "your own, discord"); each field now says "optional" and the pointer is a Label under the row (console.curseforge.com, docs/microsoft-login.md, discord.com/developers). The left column also stopped a third of the page early, so "check now" moved under the toggles and the columns now end within a row of each other. About: the full-height panel with the Slint card pinned to its bottom left a hole in the box, so the panel hugs its rows with the card under it, and the left column gained a keys list (Ctrl+K, Ctrl+N, Ctrl+1..8, Tab, Enter, o). Checked from the built app at 980x640: /downloads/s83-about.png and /downloads/s83-set2.png. Build note: the default dev profile started dying with SIGKILL at link time (the box has 2 GB); `CARGO_PROFILE_DEV_DEBUG=0 cargo build -j 1` builds fine and is enough for screenshots.

# KOKOMC state — 2026-12-11 07:15Z

Round 0.0.84: the new instance sheet had `height: 258px + suggestions`, a fixed number that did not match its rows, so at 980x640 the cancel and create buttons sat outside the panel on the dimmed page. The sheet now sizes itself with `height: nsheet-vl.preferred-height`, the same pattern the update and crash dialogs use, so a version suggestion list grows the panel instead of spilling past it. Checked in the window on Linux with the v0.0.84 build; Windows and macOS await real-machine confirmation.

# KOKOMC state — 2026-12-11 07:50Z

Round 0.0.85: bedrock and local server were single columns that ended a third of the way down the page, which is the same "ran out of content" read the owner called out twice. Both are two columns now. Bedrock: game builds and the import row on the left, the mcpelauncher backend with its note and buttons on the right. Server: setup form and buttons on the left, a notes column on the right with the EULA line, the cached-version hint and the status line. Checked in the window on Linux with the v0.0.85 build (/downloads/s85-bedrock.png, /downloads/s85-server.png, footer v0.0.85); Windows and macOS await real-machine confirmation.

# KOKOMC state — 2026-12-11 08:36Z

Round 0.0.86: the activity page was three lines and three buttons on a blank page. It now lists the instances you have played, most recent first, with loader, version, playtime and a play button, and only while nothing is running so live launch and download rows keep the top of the page. The rows come from the playtime and last-launched stamps already in each instance config; `instance_rows` was split so the new `recent_rows` reuses the same row shape. Checked in the window on Linux with the v0.0.86 build (/downloads/s86-activity.png, footer v0.0.86) against a data dir with four stamped instances; Windows and macOS await real-machine confirmation.

# KOKOMC state — 2026-12-11 09:36Z

Round 0.0.87: found by resizing the window to 800x520. The instance card's second line was one Label (version + loader + playtime), so on a narrow card the tail was sliced and the playtime read "played..." with the number gone. It is a HorizontalLayout now: version always, loader hidden under a 320px card, playtime last and never cut. Checked at 800x520 (/downloads/s87-small.png) and 980x640 (/downloads/s87-normal.png) from the v0.0.87 build; Windows and macOS await real-machine confirmation. Build note: the second build in this round was SIGKILLed at link time; `CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_DEV_INCREMENTAL=false cargo build -j 1` built it in 40s, so add CARGO_PROFILE_DEV_INCREMENTAL=false to the usual build line.

# KOKOMC state — 2026-12-11 10:15Z

Round 0.0.88: below about 980px the settings page's two columns ran past the window edge and the right column lost its save buttons, its third tab and the tail of the backups note, with no way to scroll to them. The window now declares `min-width: 980px`, the width that page is laid out for. Verified with xfwm4 running (a window manager that honours the minimum): asking for 800x520 gives 980x520 and every control is visible (/downloads/a88-minwidth.png, footer v0.0.87 at the time of the shot; the release build says v0.0.88). Note for later: 0.0.87's card fix (loader steps aside under a 320px card) is now a safety net that the minimum width rarely reaches, which is fine; a real reflow of the settings page into one column below ~900px would be the better long-term fix.

# KOKOMC state — 2026-12-11 11:22Z

Round 0.0.89: 0.0.88 clamped the window at 980px so the settings columns could not be cut off, which also stopped the window from being narrow at all. The two columns are now two components (SettingsLeft / SettingsRight, declared above AppWindow with the same property and callback names the page used, bound through in the page) and the page shows them side by side above 900px and stacked below it. min-width goes back to 760px. The local server page gets the same split (setup form, then notes under it below 900px), where the notes text used to run past the right edge. Checked at 800x600 (stacked, every row reachable by scrolling) and at 980x640 (two columns, unchanged) from the v0.0.89 build; Windows and macOS await real-machine confirmation.

# KOKOMC state — 2026-12-11 12:27Z

Round 0.0.90: pressing play when a launch cannot start (no account, or anything else the launch itself rejects) used to end in a desktop notice saying the game stopped with code 1 and pointing at the logs tab, while no log existed, and the window said nothing. The GUI read the launch's stderr without waiting for the reader to finish, so a launch that died at once lost its own error line. The reader thread is now joined before the outcome is decided, the crash dialog shows the launcher's own message, it is titled "the game did not start" and hides the logs button when there is no log, and the activity row says "did not start after 0 s". Verified in the window on Linux with the v0.0.90 build: play on a fresh instance with no account opens the dialog with "no account yet. Sign in with `kokomc login`, or play without one: `kokomc account add-offline NAME`". Windows and macOS await real-machine confirmation.

# KOKOMC state — 2026-12-11 13:26Z

Round 0.0.91: the settings file has carried a `proxy` field and nothing read it, so downloads ignored it. Found by testing: with `proxy = "http://127.0.0.1:1"` a fresh instance still downloaded 722 MB of game files and launched the game. `Downloader::with_proxy` now builds the HTTP client with `reqwest::Proxy::all`, `Downloader::new` delegates to it with an empty proxy, and both the CLI and core service downloader helpers pass `settings.proxy`. The CLI launch path also names the proxy when a launch fails while one is set, so a dead proxy is not read as "no internet". Verified on Linux with the v0.0.91 build: dead proxy gives "error sending request (a proxy is set: http://127.0.0.1:1; check it or clear it)" in the window; with the proxy cleared the version list downloads (26.4, 26.3, 26.2). A full install and a real Minecraft 1.21.4 launch were completed earlier in the same session on the build before this one, same downloader path with an empty proxy. Windows and macOS await real-machine confirmation.

# KOKOMC state — 2026-12-11 14:18Z

Round 0.0.92: the new-instance sheet created a second instance with the same display name when the typed name was already taken (the folder id was uniquified to name-2, but the card kept the typed name), so two cards read the same. Found by testing: creating "ptest" beside an existing "ptest" produced ptest-2 with the display name "ptest". The sheet now asks Rust for a hint on every keystroke (callback new-name-hint, properties new-name-note and new-name-taken), shows "an instance called X already exists; pick another name" and holds the create button while the name is taken. Verified in the window on Linux with the v0.0.92 build: typing ptest shows the line and greys out create. Windows and macOS await real-machine confirmation.
