#!/usr/bin/env python3
"""Print the share of sampled pixels that are the grey of Minecraft menu buttons (menu present when >= 0.01).
A loading screen, a fade-in or a bare panorama scores about 0.
Pure standard library PNG reader (8-bit RGB/RGBA, as scrot writes). Used by qa/sweep.sh so a
loading screen is never counted as a reached main menu."""
import struct, sys, zlib
d = open(sys.argv[1], "rb").read()
p, idat, w, h, ct = 8, b"", 0, 0, 2
while p < len(d):
    n, t = struct.unpack(">I4s", d[p:p + 8]); c = d[p + 8:p + 8 + n]; p += 12 + n
    if t == b"IHDR": w, h, _, ct = struct.unpack(">IIBB", c[:10])
    elif t == b"IDAT": idat += c
bpp = 4 if ct == 6 else 3
raw = zlib.decompress(idat); st = w * bpp; prev = bytearray(st); pos = 0; red = tot = 0
for y in range(h):
    f = raw[pos]; row = bytearray(raw[pos + 1:pos + 1 + st]); pos += 1 + st
    for i in range(st):
        a = row[i - bpp] if i >= bpp else 0; b = prev[i]; c = prev[i - bpp] if i >= bpp else 0
        if f == 1: row[i] = (row[i] + a) & 255
        elif f == 2: row[i] = (row[i] + b) & 255
        elif f == 3: row[i] = (row[i] + (a + b) // 2) & 255
        elif f == 4:
            pa, pb, pc = abs(b - c), abs(a - c), abs(a + b - 2 * c)
            row[i] = (row[i] + (a if pa <= pb and pa <= pc else b if pb <= pc else c)) & 255
    prev = row
    if y % 8 == 0:
        for x in range(0, w, 8):
            r, g, bl = row[x * bpp:x * bpp + 3]; tot += 1
            if abs(int(r) - int(g)) < 6 and abs(int(g) - int(bl)) < 6 and 105 <= r <= 135: red += 1
print("%.4f" % (red / tot)); sys.exit(0 if red / tot >= 0.01 else 1)
