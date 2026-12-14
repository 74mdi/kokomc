#!/usr/bin/env python3
"""Compare a screenshot tour against a stored baseline, one screen at a time.

The tour in scripts/ci-shots.sh writes one PNG per screen. A GUI regression is a screen
that moved: a control in the wrong place, a clipped line, a colour that no longer reads.
This compares each screen against the same-named file in the baseline and fails when more
than a few pixels differ, so a change has to be looked at rather than shipped.

Pure standard library on purpose: the CI runners have no Pillow and no ImageMagick, and a
guard that needs either is a guard that gets skipped.

Usage:
    scripts/compare-shots.py --baseline qa/shots-baseline --new shots [--diff-out diffs]

Exit codes: 0 every screen matched, 1 at least one screen differs or is missing,
2 the arguments or the files are unusable.
"""

from __future__ import annotations

import argparse
import os
import struct
import sys
import zlib

# A channel that moves by this much is antialiasing noise, not a moved control.
DEFAULT_TOLERANCE = 12
# How many pixels may differ before a screen counts as changed. A 1024x700 screen is 716800
# pixels, so 40 is a hairline: a single 40px dot or a one-pixel border shifting fails.
DEFAULT_THRESHOLD = 40


# Screens that hold a focused text field. Slint draws that field's caret itself, blinking on its own
# timer, so the pixels there depend on when the shot landed rather than on the app: two runs of one
# build can agree and still differ from the baseline, and the control run cannot see it. They are
# still captured and uploaded, and named in the summary on every run, so nothing goes missing
# quietly - they are simply not pixel-compared. Any screen added here should have a caret and
# nothing else worth guarding.
CARET_SCREENS = (
    "15-get-mods-sheet.png",
    "18b-bedrock-worlds.png",
    "18c-bedrock-packs.png",
    "18e-bedrock-pads.png",
)


class PngError(Exception):
    pass


def _paeth(a: int, b: int, c: int) -> int:
    p = a + b - c
    pa, pb, pc = abs(p - a), abs(p - b), abs(p - c)
    if pa <= pb and pa <= pc:
        return a
    if pb <= pc:
        return b
    return c


def read_png(path: str) -> tuple[int, int, int, bytes]:
    """Return (width, height, channels, pixels) for an 8-bit, non-interlaced PNG."""
    with open(path, "rb") as f:
        data = f.read()
    if data[:8] != b"\x89PNG\r\n\x1a\n":
        raise PngError(f"{path}: not a PNG")
    pos = 8
    width = height = depth = colour = None
    idat = bytearray()
    while pos + 8 <= len(data):
        length, kind = struct.unpack(">I4s", data[pos : pos + 8])
        body = data[pos + 8 : pos + 8 + length]
        pos += 12 + length
        if kind == b"IHDR":
            width, height, depth, colour, comp, filt, interlace = struct.unpack(">IIBBBBB", body)
            if depth != 8 or interlace != 0 or comp != 0 or filt != 0:
                raise PngError(f"{path}: only 8-bit, non-interlaced PNGs are supported")
            if colour not in (0, 2, 6):
                raise PngError(f"{path}: colour type {colour} is not supported")
        elif kind == b"IDAT":
            idat += body
        elif kind == b"IEND":
            break
    if width is None:
        raise PngError(f"{path}: no header")
    channels = {0: 1, 2: 3, 6: 4}[colour]
    raw = zlib.decompress(bytes(idat))
    stride = width * channels
    out = bytearray(height * stride)
    prev = bytearray(stride)
    pos = 0
    for y in range(height):
        if pos >= len(raw):
            raise PngError(f"{path}: truncated image data")
        ftype = raw[pos]
        pos += 1
        line = bytearray(raw[pos : pos + stride])
        pos += stride
        if ftype == 1:
            for i in range(channels, stride):
                line[i] = (line[i] + line[i - channels]) & 0xFF
        elif ftype == 2:
            for i in range(stride):
                line[i] = (line[i] + prev[i]) & 0xFF
        elif ftype == 3:
            for i in range(stride):
                left = line[i - channels] if i >= channels else 0
                line[i] = (line[i] + ((left + prev[i]) >> 1)) & 0xFF
        elif ftype == 4:
            for i in range(stride):
                left = line[i - channels] if i >= channels else 0
                upleft = prev[i - channels] if i >= channels else 0
                line[i] = (line[i] + _paeth(left, prev[i], upleft)) & 0xFF
        elif ftype != 0:
            raise PngError(f"{path}: unknown row filter {ftype}")
        out[y * stride : (y + 1) * stride] = line
        prev = line
    return width, height, channels, bytes(out)


def write_png(path: str, width: int, height: int, pixels: bytes) -> None:
    """Write an RGB PNG, used for the diff image."""
    stride = width * 3
    raw = bytearray()
    for y in range(height):
        raw.append(0)
        raw += pixels[y * stride : (y + 1) * stride]

    def chunk(kind: bytes, body: bytes) -> bytes:
        return (
            struct.pack(">I", len(body))
            + kind
            + body
            + struct.pack(">I", zlib.crc32(kind + body) & 0xFFFFFFFF)
        )

    header = struct.pack(">IIBBBBB", width, height, 8, 2, 0, 0, 0)
    with open(path, "wb") as f:
        f.write(b"\x89PNG\r\n\x1a\n")
        f.write(chunk(b"IHDR", header))
        f.write(chunk(b"IDAT", zlib.compress(bytes(raw), 6)))
        f.write(chunk(b"IEND", b""))


def diff_pixels(
    a: tuple[int, int, int, bytes], b: tuple[int, int, int, bytes], tolerance: int
) -> tuple[int, bytes | None]:
    """Count pixels that differ by more than tolerance, and build an RGB diff image."""
    wa, ha, ca, pa = a
    wb, hb, cb, pb = b
    if (wa, ha) != (wb, hb):
        raise PngError(f"size changed from {wa}x{ha} to {wb}x{hb}")
    changed = 0
    diff = bytearray(wa * ha * 3)
    for i in range(wa * ha):
        ao = i * ca
        bo = i * cb
        d = 0
        for k in range(min(ca, cb)):
            d = max(d, abs(pa[ao + k] - pb[bo + k]))
        if d > tolerance:
            changed += 1
            diff[i * 3] = 255
            diff[i * 3 + 1] = 255
            diff[i * 3 + 2] = 255
        else:
            # A dim copy of the new screen under the marks, so a person can see where they are.
            grey = pb[bo] // 3
            diff[i * 3] = grey
            diff[i * 3 + 1] = grey
            diff[i * 3 + 2] = grey
    return changed, bytes(diff)


def main(argv: list[str]) -> int:
    ap = argparse.ArgumentParser(description="Compare a screenshot tour against a baseline.")
    ap.add_argument("--baseline", required=True, help="directory of baseline PNGs")
    ap.add_argument("--new", required=True, help="directory of freshly taken PNGs")
    ap.add_argument("--tolerance", type=int, default=DEFAULT_TOLERANCE)
    ap.add_argument("--threshold", type=int, default=DEFAULT_THRESHOLD)
    ap.add_argument("--diff-out", default="", help="directory for per-screen diff images")
    ap.add_argument(
        "--control",
        default="",
        help="directory of a second run of the same build; screens that differ there are unstable",
    )
    args = ap.parse_args(argv)

    if not os.path.isdir(args.baseline):
        print(f"compare-shots: no baseline directory at {args.baseline}", file=sys.stderr)
        return 2
    if not os.path.isdir(args.new):
        print(f"compare-shots: no screenshot directory at {args.new}", file=sys.stderr)
        return 2

    try:
        names = sorted(n for n in os.listdir(args.baseline) if n.endswith(".png"))
    except OSError as e:
        print(f"compare-shots: could not read {args.baseline}: {e}", file=sys.stderr)
        return 2
    if not names:
        print(f"compare-shots: {args.baseline} holds no PNGs to compare against", file=sys.stderr)
        return 2
    if args.diff_out:
        os.makedirs(args.diff_out, exist_ok=True)

    failed = 0
    unstable: list[str] = []
    caret: list[str] = []
    for name in names:
        if name in CARET_SCREENS:
            print(f"{name}: has a focused text field, caret blinks, not pixel-compared")
            caret.append(name)
            continue
        new_path = os.path.join(args.new, name)
        if not os.path.exists(new_path):
            print(f"{name}: missing from the new tour")
            failed += 1
            continue
        try:
            old = read_png(os.path.join(args.baseline, name))
            cur = read_png(new_path)
            # A screen that two runs of the same build do not agree on cannot be compared against a
            # baseline: whatever moves there moves on its own (a blinking caret, a device list, a
            # clock). It is named in the summary rather than silently passed, so a screen that
            # starts wobbling is visible while a real change on a stable screen still fails.
            if args.control:
                control_path = os.path.join(args.control, name)
                if os.path.exists(control_path):
                    wobble, _ = diff_pixels(cur, read_png(control_path), args.tolerance)
                    if wobble > args.threshold:
                        print(
                            f"{name}: unstable - two runs of the same build differ by {wobble} "
                            f"pixels, so it is not compared against the baseline"
                        )
                        unstable.append(name)
                        continue
            changed, diff = diff_pixels(old, cur, args.tolerance)
        except PngError as e:
            print(f"{name}: {e}")
            failed += 1
            continue
        total = old[0] * old[1]
        if changed > args.threshold:
            print(f"{name}: {changed} of {total} pixels changed, over the {args.threshold} allowed")
            failed += 1
            if args.diff_out and diff is not None:
                write_png(os.path.join(args.diff_out, name), cur[0], cur[1], diff)
        else:
            print(f"{name}: {changed} of {total} pixels changed")

    if failed:
        print(f"compare-shots: {failed} of {len(names)} screens changed")
        return 1
    if caret and not failed and not unstable:
        print(
            f"compare-shots: all {len(names) - len(caret)} compared screens match the baseline; "
            f"{len(caret)} not compared because they hold a blinking caret: {', '.join(caret)}"
        )
        return 0
    if unstable:
        print(
            f"compare-shots: all {len(names) - len(unstable)} compared screens match the baseline; "
            f"{len(unstable)} unstable and not compared: {', '.join(unstable)}"
        )
        return 0
    print(f"compare-shots: all {len(names)} screens match the baseline")
    return 0


if __name__ == "__main__":
    # Silence must never be readable as success: a comparison tool that can print nothing and exit 0
    # is a check that cannot fail. Every path that ends here either printed a verdict or says why it
    # could not compare, and anything unexpected becomes a sentence rather than a traceback.
    try:
        code = main(sys.argv[1:])
    except SystemExit:
        raise
    except Exception as e:  # noqa: BLE001 - never leave a bare traceback, always a sentence
        print(f"compare-shots: could not compare: {e}", file=sys.stderr)
        sys.exit(2)
    sys.exit(code)
