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

### Where the last 20 ms and 2 MB come from

The rule for this rewrite was performance equal or better than the old app. Two numbers did not
meet it: about 20 ms slower to a window, and about 2 MB heavier at idle. Both were chased down
on the same machine, and what follows is what they turned out to be.

**The time.** Measured stage by stage, kokomc against the old iced build, five runs each:

| | old 0.3.2 | kokomc |
|---|---|---|
| exec to a window | 23-31 ms | 41-48 ms |
| process start, `--version`, 15 runs | 1 ms | 1-2 ms |
| minor page faults at 6 s | 2,724 | 2,572 |

So it is not process start (both about a millisecond), not dynamic linking, and not page
faults, where we are slightly better than the old app. The app's own timing flag puts the whole
of it in one place: `AppWindow::new` takes 14 ms, `build` 15 ms, `show()` 16 ms. That 14 ms is
Slint constructing the component tree, and it is not the renderer and not the fonts: forcing the
software backend gives the same 14 ms, and a fontconfig exposing only DejaVu gives the same
14 ms again. It is the cost of instantiating the UI itself.

Two things were tried to close it. `opt-level = 3` instead of the size-optimised `z`: the
component construction went from 14 ms to 13 ms, time to a window did not move (43-50 ms
against 41-48), and resident memory went from 25.4 MB to 30.0 MB because the binary grew from
21.6 MB to 31.5 MB. That is a bad trade on both sides, so the profile stayed at `z`. Closing
the remaining 14 ms would mean building the window before the rest of the UI, which means
splitting the component into lazily created parts; that is a structural change, and it would
need to be measured before anyone claims it works.

**The memory.** Both launchers at idle after 6 s, from `/proc/<pid>/smaps`:

| | old 0.3.2 | kokomc |
|---|---|---|
| total RSS | 23.7 MB | 25.4 MB |
| own binary, text pages resident | 8.6 MB | 10.6 MB |
| own binary, read-only data resident | 2.1 MB | 2.3 MB |
| heap | 1.1 MB | 2.6 MB |
| framebuffer (`/dev/shm/softbuffer-*`) | 3.1 MB | 2.5 MB |

So the 1.7 MB is 2 MB more of our own code resident, 1.5 MB more heap, and 0.7 MB less
framebuffer. It is not a leak and it does not grow: it is a bigger program running more of
itself. The release profile is already `opt-level = "z"`, fat LTO, one codegen unit and
stripped, so there is no cheap size win left; `opt-level = 3` made it 4.6 MB worse.

**The floor.** To know whether the UI is the cost or the framework is, a bare Slint window was
built beside the app: one 640x420 window, one line of text, same crate, same Slint version and
features (`kokomc/examples/minwin.rs`). Measured the same way, five runs, twice:

| | exec to a window |
|---|---|
| old Koko Launcher 0.3.2, the whole app | 23-31 ms |
| bare Slint window, one text line | 31-49 ms, median about 34 |
| kokomc, the whole app | 41-70 ms, median about 50 in the same batch |

An empty Slint window is already slower to appear than the old app's entire window. So the gap
is the framework's floor, not this UI: our component tree adds roughly 10-15 ms on top of a
floor that is itself above where the old app lands. Splitting the UI into lazily created parts
could recover part of that 10-15 ms and could never recover the floor, which is why nothing was
restructured on the strength of a hope.

**What this means for the rule.** We do not meet "equal or better" on these two. The honest
statement is the one above: about 15 ms of window time is Slint instantiating this UI, about
2 MB is the size of the program that does it, and neither is a defect that was overlooked, both
are the shape of the toolkit and the size of the app. What would change it is a structural
change to how the UI is built, which is work for after 0.1.0 rather than something to claim
now.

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
