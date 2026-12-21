# Runbook

How to run the things around the app: the screenshot tours, the pixel guard, and the checks CI
runs on every push.

## Cutting a release

Tags are annotated from 0.1.37 on and lightweight before it, and that is written here so no script has to guess: `git cat-file -t 0.1.36` says commit, `git cat-file -t 0.1.37` says tag. Nothing in the pipeline reads the tag object, and a script that needs the commit behind a tag should use `git rev-list -n 1 <tag>`, which answers for either shape. The switch is because an annotated tag carries its date, tagger and message in the object, which is what a later audit of who cut a release and when would want. Older tags keep their shape: a published tag is never moved to change it.

## Reading a red run

Before hunting a regression in a run marked "failure", look at the job list rather than the run
conclusion. A job that was cancelled before it ran is not a code failure: build-macos has been
cancelled with zero steps recorded twice, on runs where every other job was green, and succeeded on
the next commit with no change to the workflow. A run also reads as failure when one job of ten was
cancelled, so the conclusion alone cannot tell you whether anything actually failed.

A red flatpak job is usually the runner, not the tree. Its "install flatpak tooling" step runs
apt-get update, and packages.microsoft.com has answered 403 Forbidden on a runner before, which
fails that step with exit 127 and skips the release job behind it. The fix is to re-run the failed
jobs on that run (POST /repos/74mdi/kokomc/actions/runs/<id>/rerun-failed-jobs with the token), not
to push another commit: the release then publishes from the same tag. Seen on 0.1.54, 2026-12-21.

## A build that dies on the disk

`cargo build` failing with `collect2: fatal error: ld terminated with signal 7 [Bus error]` is not a
linker bug, it is the box out of space: /data holds the checkout and every test download, and it
runs near full. Check `df -h /data` first. A real 1.21.1 install for a screenshot costs 917.7 MB
(3,948 files) under `<data-dir>/assets`, `libraries`, `cache` and `versions`, and a failed
`launch-e2e` once left 712 MB of a partial one behind. Freeing it:

    rm -rf <data-dir>/assets <data-dir>/cache <data-dir>/libraries <data-dir>/versions \
           <data-dir>/instances/<name>/minecraft /data/tmp/tmp.* /data/tmp/w*

`target/debug` also grows past a gigabyte; `rm -rf target/debug` when nothing is building. Do not
run a fresh install while the disk is under about 1.2 GB free: the download stops at "No space left
on device" and the launcher reports it as a failed download, not as a full disk.

## Screenshot tours

- `scripts/ci-shots.sh BINARY OUTDIR` drives the whole window at 1024x700: the rail, the pages,
  the sheets, the palette and the instance detail with its tabs.
- `scripts/ci-shots-narrow.sh BINARY OUTDIR 760x480` does the same at the smallest window the app
  allows. It clicks the left rail (fixed 180px wide, one item every 38px) so the same click lands
  at any size, and it sizes the window to the screen first: there is no window manager under
  Xvfb, so nothing else would.
- Both write `<OUTDIR>/*.png` plus `app.log`, and both refuse to run without disk space
  (`scripts/preflight.sh`).

## The pixel guard

`scripts/compare-shots.py --baseline qa/shots-baseline/<size> --new shots/<size> --diff-out DIR`
compares each screen against a same-named baseline and fails past the pixel budget, writing a
diff image per changed screen. The baselines are captured by `.github/workflows/shots.yml` on
Linux, not by hand, so the fonts and the Xvfb setup match what CI renders. A deliberate UI change
fails the guard until the baseline is re-captured from a run on the new commit.

## Shot state flag

The state line is the full identity of a screen: page, sheet, instance and, on the detail page, the
active tab by name (`overview`, `mods`, `worlds`, `logs`, `shots`, `packs`, `options`, `pads`). The
names come from `tab_name` in gui.rs, which mirrors the Tab order in ui/main.slint, so adding or
reordering a tab means updating that function and re-measuring the positions of every step that
clicks one. The tab steps assert the name, not the index, because a name that moves shows up as a
failing step naming the wrong tab while an index would just be a different screen.

`KOKOMC_SHOT_STATE=1` makes the app print `STATE page=<n> sheet=<palette|new|browse|update|crash|detail|none>`
to stderr whenever either changes, so the tour can check that a step landed where it meant to
instead of naming a screen after a page it may not be showing. Unset, the app writes nothing extra
to stderr. On the instance detail page (page 4) the line also carries `instance=<name>`, read from
`d-name`; `detail-title` is the heading of the mod/pack sheet and is a different property, so a
state check that wants the instance must not reach for it.

Four screens hold a focused text field and Slint blinks that field's caret on its own timer, so their
pixels depend on when the shot landed: two runs of one build agree and still differ from a baseline
made on a busier runner, which is a difference the control run cannot see. They are listed in
`CARET_SCREENS` in compare-shots.py, still captured and uploaded, and named in the summary on every
run instead of being compared. Adding a screen to that list is a decision to stop guarding its
pixels, so it should have a caret and nothing else worth guarding.

The guard runs the tour twice in one job: the second run is a control. A screen that the two runs
do not agree on is named in the summary as unstable and left out of the baseline comparison, because
what moves there moves on its own - a blinking caret, the input-device list on the bedrock pads tab.
A real change on a stable screen still fails, and a screen that starts wobbling shows up in that
summary line instead of being absorbed.

The committed baseline is captured by CI, on CI's fonts and renderer. A tour run on a laptop
compared against it can differ on a screen or two for no reason but the environment. To tell that
apart from a regression, run the previous build's tour on the same machine and compare the two runs
directly: the machine cancels out, and anything that still differs is yours.

A click that does not register at all is retried once by `clickto`, and only that: if the state
changed to something else the click landed in the wrong place and fails on the first try. Every
retry is printed with the step and counted in the closing `ci-shots: N steps checked, M click
retries` line. A step that needs a retry on every run is a focus-handling defect in the app, not a
flaky runner, and the count is how that gets noticed.

## Catching a frame mid-download

A download can also be too fast to see at all. Point the launcher at a proxy that paces the bytes
and the same fetch takes minutes:

    scripts/throttle-proxy.py 8899 150 &          # 150 KB/s through an HTTP CONNECT tunnel
    HTTPS_PROXY=http://127.0.0.1:8899 HTTP_PROXY=http://127.0.0.1:8899 \
      ./kokomc --data-dir /data/tmp/w13

Delete `libraries` and `cache` in that data dir first, or the launcher copies them back from its own
cache and the row goes straight to "starting the game". At 150 KB/s the row sits on
"downloaded 9/3948 files, 1.8 MB of 917.7 MB · libraries" long enough to photograph at 980 and 760,
which is how the folder label was first seen in the window rather than only in a test.

A launch on this machine fetches the whole asset and library set (3948 files, 917.7 MB on 1.21.1)
in under two seconds, so a screenshot after the click always shows the finished line. To see the
line while it is still counting, throw the set away first and capture on a short interval:

    D=/data/tmp/w13                       # the data dir of a throwaway instance
    rm -rf $D/assets $D/versions $D/libraries
    # press play, then open the instance's mods tab, then:
    for i in $(seq 1 30); do scrot -o /tmp/u_$i.png; sleep 0.5; done

Each of those data dirs holds about 800 MB of assets once it has launched, and a debug build holds
several gigabytes, so two or three of them fill this machine's 20 GB volume. A full volume does not
look like a full volume: slint's generated file and the linker both die with a signal number, and
the gate reports a code fault. `scripts/pre-push-check.sh` now names the number, clears a leftover
`target/debug` and the `/data/tmp/w*` data dirs (`KOKOMC_SCRATCH_DIRS` replaces that list), and
fails with the disk as the stated reason when there is still not enough room; it checks again right
before the tests link, which is where a build that grew past the disk dies. Clear a data dir yourself
when you are done with it rather than leaving it for the gate.

The frames around the first half-second carry "downloading files" with a partial count. Crop the
band rather than reading whole frames: the stage line and the counts line sit together under the
mods tab's buttons, so one 780x100 crop from y=150 shows both.

A download driven through the slow test proxy dies after about thirty seconds, every time: the
proxy closes the connection when the client, which is only receiving, sends nothing for thirty
seconds. So a "failed" row in a proxy run is the rig, not the product - a retry still resumes from
the byte it stopped at and the count still moves. Do not read it as a product bug, and do not count
it as having driven a real network failure, which is a separate test and still not driven.

## The test count

A `#[test]` attribute that is missing is a test that does not exist: a function that
looks like a test but has no attribute is never compiled as one and never runs, so a
suite can read as covered while the case is absent. The number in the release notes is
the number `cargo test` printed, and it only moves when a test is actually added - not
when a test is renamed, moved into another module or made to assert something new.

## Driving the app from a script

Four things in a scripted run produce a void result, and each of them has already cost a night.

**Kill by full name.** The released binary is `kokomc-linux-x86_64`; only the tree build is called
`kokomc`. `pkill -9 -x kokomc` therefore matches the tree build and nothing else, so a script that
kills with `-x` and then launches a release build leaves the previous app running, and two windows
share one data dir, one settings file and one instances folder. Kill with
`pkill -9 -f 'kokomc-linux-x86_64'` and `pkill -9 -f 'target/debug/kokomc'`, and print the live
process list into the log before touching the UI and again after launch. Two matching processes
during a mod download is normal: the download runs as a second invocation of the same binary
(`... mods add <instance> --kind mod <slug>`). The GUI is the one with no subcommand.

**The gate reclaims `target/debug`.** `scripts/pre-push-check.sh` clears it on the way out, so a
script that launches `target/debug/kokomc` after a gate run launches nothing and every frame comes
back black. Either run the probe against the released binary in `/data/tmp/relNNN/`, or build
first and probe before the next gate.

**Raise the window before a shot.** An unmapped or buried window captures as a pure black frame, and
`scrot` reports success either way. `xdotool windowraise <id>` before every `scrot`, and treat a
frame under about 5 KB as black rather than as evidence.

**Start from a fresh app.** A leftover modal sheet swallows every click: the coordinates all land on
the sheet's backdrop, nothing changes, and it reads exactly like a dead UI. Relaunch and navigate
from the top for each probe.

## The import box on the mods tab

`import zip` on an instance's mods tab opens an inline path box, not a file picker, and the box is
not focused by the button. It moves down one row for every status line above it (221 with none, 278
with one progress row, 335 with two), Enter does not submit, and a click on `import` straight after
typing submits nothing. Click into the box, type, press Tab to commit, then activate the button.
After a pack import the app jumps to the new instance's page, so a second press needs the walk back:
instances, the instance's row, its mods tab, `import zip`.

## The frame comes before the sentence

When a change is about what a person sees, take the frame from the released binary first, then write
the words that describe it - not the release notes, not the report. A green gate cannot tell you that
a callback was never wired, and neither can a test written about the number the change just added: both
passed while a mod download still showed no count, because the size was there and nothing asked for it.
The frame is the only check that runs the thing a person runs.

## A fresh app is not the same as a fresh process

The mods tab has no import path box until an import has already run in that session. A fresh app shows
"import zip", which opens a file dialog, and the path box only appears in the tab afterwards. A script
that clicks where that box sits on a tab which has imported once types into the loadout name field
instead, and no job ever starts. That produced two "the failed row vanished" false alarms in one
morning: the activity page said "nothing running" because nothing had been started. Check the app's own
state, not just that the process is new, and frame the step that was supposed to start the job before
concluding anything from its absence.

## A queued job touches nothing until its turn

A queued import writes nothing at all: no request in the activity log, no instance folder, no
`.part`. Checking those three right after the press and concluding the press was dropped is wrong,
and it produced four false negatives in one evening. The only immediate signal is the status line
above the path box, which changes to `importing <pack>...`, and the row on the activity page that
says `queued  waiting for <batch> to finish`. Wait for the running job to finish before judging a
queued one.

## Window tests

A test that opens a window belongs inside `gui_suite`, the one `#[test]` that sets up the headless
Slint platform for the process. A window test with its own `#[test]` passes when it is run alone in
a shell that has a display and dies in the gate with "neither WAYLAND_DISPLAY nor WAYLAND_SOCKET nor
DISPLAY is set", because it tries the real backend. The attribute is not the problem there; the
entry point is.

## A check that cannot fail

A test that asserts "nothing is left behind" for a refused connection says nothing about a download
that dies halfway through, and the defect that got through was exactly the second case. When a fix
is about a failure, the test has to fail the way the user's does: the same timeout, the same partial
file. Watch it go red against the old behaviour before it goes green against the new one, and if the
assertion is about what a person sees, assert the row they see rather than only the disk.

## The notes say what the frame proves

A frame proves what the window showed at that moment, and nothing beyond it. When a failure was
produced by hand, the note says so and says what it does not cover: "this proves what the window
shows when a body breaks mid-transfer, not what the CDN does when it drops a client." Keep the
sentence that separates a claim from a demonstration; it is the one a reader needs to know how far
to trust the rest.
