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
