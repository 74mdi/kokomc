# Runbook

How to run the things around the app: the screenshot tours, the pixel guard, and the checks CI
runs on every push.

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

`KOKOMC_SHOT_STATE=1` makes the app print `STATE page=<n> sheet=<palette|new|browse|update|crash|detail|none>`
to stderr whenever either changes, so the tour can check that a step landed where it meant to
instead of naming a screen after a page it may not be showing. Unset, the app writes nothing extra
to stderr. On the instance detail page (page 4) the line also carries `instance=<name>`, read from
`d-name`; `detail-title` is the heading of the mod/pack sheet and is a different property, so a
state check that wants the instance must not reach for it.

A click that does not register at all is retried once by `clickto`, and only that: if the state
changed to something else the click landed in the wrong place and fails on the first try. Every
retry is printed with the step and counted in the closing `ci-shots: N steps checked, M click
retries` line. A step that needs a retry on every run is a focus-handling defect in the app, not a
flaky runner, and the count is how that gets noticed.
