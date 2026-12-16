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

Time to a window is not the number a person feels, so it was measured separately with
`scripts/measure-first-frame2.sh`: the display is recorded at 240 fps and every frame is
scored, five runs per case, giving exec to the first frame that carries anything and then to
the last change before the UI settles.

| | before the overlay fix | after 58565d7 |
|---|---|---|
| first-run data dir: first visible / whole UI | 1134 ms / 1212 ms | 235 ms / 313 ms |
| seeded data dir: first visible / whole UI | 1132 ms / 1418 ms | 228 ms / 312 ms |

### Memory with a game running

Same box, same instance (1.21.1 vanilla, one seeded offline profile), same Java 21, the game
started by each launcher's own `launch` command under software GL and left running while the
launcher's peak RSS was read from `/proc/<pid>/status`:

| | Koko Launcher 0.3.2 (old, iced) | kokomc (Slint) |
|---|---|---|
| launcher peak RSS, game running | 22.3 MB | 24.3 MB |
| game's own peak RSS | 0.97 GB | 1.10 GB |

The launcher's own figure barely moves from idle (24.0 and 24.6 MB), which is the useful
finding: holding a running game costs the launcher nothing. The game's own peak is not a
launcher comparison and is not used as one: it grows with how long the game has been up and
what it has loaded, and the two runs were not the same length.

### First visible frame, both launchers on the same job

`scripts/measure-first-frame.sh`, same machine and session, five runs each, both launchers
showing one seeded instance (1.21.1 vanilla, offline profile). The display is recorded at
240 fps; the numbers are exec to the window, exec to the first frame where the screen changes
at all, and exec to the last frame before the UI stops changing.

| | Koko Launcher 0.3.2 (old, iced) | kokomc (Slint) |
|---|---|---|
| window | 22-28 ms | 44-53 ms |
| first visible frame | 37-44 ms | 50-60 ms |
| UI stops changing | about 100 ms | 150-153 ms |

Read plainly: on the same job the rewrite is about 10-15 ms slower to show anything and about
50 ms slower to show the finished screen. The old launcher has no launch animation at all;
this one shows the mark on the first frame and fades it off over 120 ms. What is left of the
difference is that animation by design, not a cost that could not be removed: the fade is
short enough that the mark clears before it can be read as a wait. It stays in the table
because "not worse on any metric" is a claim someone will check, and on this one we are worse.

How it got here, so the improvement is legible: the overlay used to fade over 1760 ms, which
put the first visible frame at 1134 ms and the finished screen at 1212 ms; the first fix cut
the fade to 300 ms, this one to 120 ms.

The second was not start-up work. The app is built and its window shown inside 20 ms, and the
main thread is idle at 300 ms. It was the launch overlay: it faded over 1760 ms and drew its
mark in from nothing, so the first third of every launch was an empty dark rectangle. 58565d7
puts the mark on the first frame, clears the overlay in 300 ms and skips it entirely under
reduce-motion.

## The numbers before this, kept with their date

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
