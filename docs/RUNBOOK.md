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

## The test count

A `#[test]` attribute that is missing is a test that does not exist: a function that
looks like a test but has no attribute is never compiled as one and never runs, so a
suite can read as covered while the case is absent. The number in the release notes is
the number `cargo test` printed, and it only moves when a test is actually added - not
when a test is renamed, moved into another module or made to assert something new.
