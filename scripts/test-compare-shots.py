#!/usr/bin/env python3
"""Tests for scripts/compare-shots.py, on images made in the test rather than stored.

Every case gets its own baseline and tour directories, so one case cannot leak into the next.

Run: python3 scripts/test-compare-shots.py
"""

import contextlib
import importlib.util
import io
import os
import sys
import tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
spec = importlib.util.spec_from_file_location("compare_shots", os.path.join(HERE, "compare-shots.py"))
cs = importlib.util.module_from_spec(spec)
spec.loader.exec_module(cs)

FAILURES = []


def check(name, got, want):
    if got != want:
        FAILURES.append(name)
        print(f"FAIL {name}: got {got!r}, wanted {want!r}")
    else:
        print(f"ok   {name}")


def rows(width, height, colours):
    """A flat RGB buffer from a list of row colours (one per row)."""
    out = bytearray()
    for y in range(height):
        out += bytes(colours[y % len(colours)]) * width
    return bytes(out)


def make(path, width, height, colour):
    cs.write_png(path, width, height, bytes(bytearray(colour) * (width * height)))


def case(label, baseline, tour, extra=None, want_code=0, want_text=()):
    """baseline and tour are dicts of filename -> (width, height, colour or rows-buffer)."""
    with tempfile.TemporaryDirectory() as tmp:
        bdir = os.path.join(tmp, "baseline")
        ndir = os.path.join(tmp, "tour")
        os.makedirs(bdir)
        os.makedirs(ndir)
        for d, files in ((bdir, baseline), (ndir, tour)):
            for name, spec_ in files.items():
                w, h, fill = spec_
                if isinstance(fill, tuple):
                    make(os.path.join(d, name), w, h, fill)
                else:
                    cs.write_png(os.path.join(d, name), w, h, fill)
        args = ["--baseline", bdir, "--new", ndir] + list(extra or [])
        buf = io.StringIO()
        with contextlib.redirect_stdout(buf):
            code = cs.main(args)
        out = buf.getvalue()
        check(f"{label}: exit code", code, want_code)
        for text in want_text:
            check(f"{label}: says {text!r}", text in out, True)
        return tmp, out


def main():
    dark = (20, 20, 20)
    light = (240, 240, 240)

    case(
        "identical screens",
        {"a.png": (40, 30, dark)},
        {"a.png": (40, 30, dark)},
        want_text=("all 1 screens match",),
    )

    # Two rows of a thirty-row screen turn white: 80 pixels, over the default threshold.
    case(
        "a small block changes",
        {"a.png": (40, 30, dark)},
        {"a.png": (40, 30, rows(40, 30, [dark] * 10 + [light] * 2 + [dark] * 18))},
        extra=["--threshold", "200"],
        want_code=0,
        want_text=("80 of 1200 pixels changed",),
    )

    case(
        "the same block fails a tighter threshold",
        {"a.png": (40, 30, dark)},
        {"a.png": (40, 30, rows(40, 30, [dark] * 10 + [light] * 2 + [dark] * 18))},
        extra=["--threshold", "20"],
        want_code=1,
        want_text=("80 of 1200 pixels changed",),
    )

    case(
        "a whole screen changing fails",
        {"a.png": (40, 30, dark)},
        {"a.png": (40, 30, light)},
        want_code=1,
        want_text=("a.png:", "1200 of 1200 pixels changed"),
    )

    case(
        "a channel shift within tolerance is noise",
        {"b.png": (10, 10, (100, 100, 100))},
        {"b.png": (10, 10, (110, 110, 110))},
    )

    case(
        "the same shift fails a tighter tolerance",
        {"b.png": (10, 10, (100, 100, 100))},
        {"b.png": (10, 10, (110, 110, 110))},
        extra=["--tolerance", "4"],
        want_code=1,
    )

    case(
        "a resized screen fails",
        {"c.png": (10, 10, (50, 50, 50))},
        {"c.png": (12, 10, (50, 50, 50))},
        want_code=1,
        want_text=("size changed from 10x10 to 12x10",),
    )

    case(
        "a screen missing from the tour fails",
        {"d.png": (8, 8, (30, 30, 30))},
        {},
        want_code=1,
        want_text=("d.png: missing from the new tour",),
    )

    case(
        "two screens, one changed",
        {"a.png": (8, 8, dark), "e.png": (8, 8, dark)},
        {"a.png": (8, 8, dark), "e.png": (8, 8, light)},
        want_code=1,
        want_text=("1 of 2 screens changed",),
    )

    # A baseline directory that does not exist is a hard error, not a silent pass.
    with tempfile.TemporaryDirectory() as tmp:
        os.makedirs(os.path.join(tmp, "tour"))
        buf = io.StringIO()
        with contextlib.redirect_stdout(buf):
            code = cs.main(["--baseline", os.path.join(tmp, "nope"), "--new", os.path.join(tmp, "tour")])
        check("a missing baseline directory is an error", code, 2)

    # The diff image is written for a failing screen only.
    with tempfile.TemporaryDirectory() as tmp:
        bdir, ndir, ddir = (os.path.join(tmp, n) for n in ("baseline", "tour", "diffs"))
        for d in (bdir, ndir):
            os.makedirs(d)
        make(os.path.join(bdir, "a.png"), 20, 20, dark)
        make(os.path.join(ndir, "a.png"), 20, 20, light)
        buf = io.StringIO()
        with contextlib.redirect_stdout(buf):
            cs.main(["--baseline", bdir, "--new", ndir, "--diff-out", ddir])
        check("a diff image is written for a failing screen", os.path.exists(os.path.join(ddir, "a.png")), True)

    if FAILURES:
        print(f"\n{len(FAILURES)} failed")
        return 1
    print("\nall compare-shots tests pass")
    return 0


if __name__ == "__main__":
    sys.exit(main())
