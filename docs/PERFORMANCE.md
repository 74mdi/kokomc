# Performance

## Measured again on 2026-12-15, against the old launcher's published build

Both binaries on the same machine in the same session (4 cores, 8 GB, Xvfb at 1024x700, Mesa
software GL), five runs each, `scripts/measure-startup.sh` doing the timing. The old launcher
is its published `v0.3.2` Linux tarball, not a build of my own, so the comparison is against
what a user could actually download.

| | Koko Launcher 0.3.2 (old, iced) | kokomc 0.0.101 (Slint) |
|---|---|---|
| Time from exec to a window, median of 5 | 30 ms (27-34) | 37 ms (30-42) |
| Idle RSS after 8 s | about 24.0 MB | about 24.6 MB |

Read plainly: kokomc is about 7 ms slower to put a window up and about half a megabyte
heavier sitting idle. That is the opposite of what the earlier table below claimed, and the
earlier table was taken from an older kokomc build, so it is kept with its date rather than
deleted.

What this method does not measure: the first painted frame. The clock stops when a window
exists and can be found, which can be a few milliseconds before anything is drawn in it, so a
launcher that creates its window early and fills it late looks fast here. Measuring to the
first non-blank frame is the next step, and until it is done these numbers say "window up",
not "usable".

# Performance

Measured with `qa/measure.sh` on one Linux x86_64 machine (4 cores, 8 GB,
Xvfb, Mesa software GL), both apps idle on the same machine in the same
session. Startup is the median of 11 timed runs to a mapped window; memory is
read after 8 s idle. Re-run the script before trusting these numbers again.

| | Koko Launcher 0.3.2 (old, iced) | kokomc (new, Slint) |
|---|---|---|
| Idle RAM (RSS) | ~24 MB | ~20-21 MB |
| Time to window | tie (within run noise) | tie (within run noise) |
| GUI binary size | ~15.5 MB | ~17.2 MB |
| Clean release build time | baseline | +3% |
| Files in git | 14,479 | 112 |

Where the new app stands against the rule "not worse on any metric":

- Better: idle RAM, file count.
- Tied: startup time.
- Worse: GUI-only binary size (+1.7 MB, Slint and its font renderer are
  linked in) and clean build time (+3%).

The GPU renderer (`--features gpu`, FemtoVG) has not been measured: the test
machine has no real GPU. Startup and idle numbers above are the default
software renderer.

## 0.0.5 re-measure (after the TLS ring change and the GUI additions)

One run of `qa/measure.sh target/release/kokomc` on the same kind of machine
(Xvfb, software renderer). The old app was not re-run in this session, so the
comparison table above is from the earlier session.

| | kokomc 0.0.5 dev build |
|---|---|
| Binary size | 19.3 MB (about 3.8 MB over the old 15.5 MB; the table above is stale) |
| Startup median / min of 11 | 43 ms / 22 ms (first run 299 ms, cold cache; runs ranged 32 to 56 ms) |
| Idle RSS / PSS | 22 MB / 18 MB |

The 20 ms budget to a window is met only by the best run, not the median, on
this machine, and idle RSS sits at the 22 MB budget. Both are open items, not
solved. The machine was not otherwise idle, so treat the startup spread as noisy.
