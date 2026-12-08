#!/usr/bin/env python3
"""Fail if the K glyph is off-centre in assets/icon-256.png or any frame of assets/icon.ico.

Needs Pillow. Margins are measured from the flat background colour; each pair (left/right,
top/bottom) may differ by at most 1px (a frame's resampling).
"""
import sys

from PIL import Image


def margins(im):
    im = im.convert("RGBA")
    w, h = im.size
    px = im.load()
    bg = px[0, 0]
    xs, ys = [], []
    for y in range(h):
        for x in range(w):
            p = px[x, y]
            if sum(abs(p[i] - bg[i]) for i in range(3)) > 60:
                xs.append(x)
                ys.append(y)
    return min(xs), min(ys), w - 1 - max(xs), h - 1 - max(ys)


def main() -> int:
    bad = 0
    frames = [("icon-256.png", Image.open("assets/icon-256.png"))]
    ico = Image.open("assets/icon.ico")
    for s in sorted(ico.info["sizes"]):
        ico.size = s
        f = ico.copy()
        f.load()
        frames.append((f"icon.ico {s[0]}px", f))
    for name, im in frames:
        l, t, r, b = margins(im)
        ok = abs(l - r) <= 1 and abs(t - b) <= 1
        print(f"{name}: left {l} right {r} top {t} bottom {b} {'ok' if ok else 'OFF-CENTRE'}")
        bad += not ok
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
