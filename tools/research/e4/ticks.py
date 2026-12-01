"""Find tick marks beside a panel's axes in a 1-bit figure image.

Usage: python -I ticks.py <image> <axis_x> <axis_y> <x_lo> <x_hi> <y_lo> <y_hi>
Prints ink runs just outside the y axis (ticks to its left) and just below/above
the x axis, as centre pixel positions.
"""
import sys

import imageio.v3 as iio
import numpy as np

a = iio.imread(sys.argv[1])
ink = a if a.mean() < 0.5 else ~a
ax, ay, xlo, xhi, ylo, yhi = map(int, sys.argv[2:8])


def runs(v, off):
    out, start = [], None
    for i, b in enumerate(v):
        if b and start is None:
            start = i
        if not b and start is not None:
            out.append(((start + i - 1) / 2 + off, i - start))
            start = None
    if start is not None:
        out.append(((start + len(v) - 1) / 2 + off, len(v) - start))
    return out


for dx in (-14, -10, -6, 6, 10):
    col = ink[ylo:yhi, ax + dx]
    print(f"column axis{dx:+d}:", [(round(c, 1), w) for c, w in runs(col, ylo)])
for dy in (-14, -10, -6, 6, 10, 14):
    row = ink[ay + dy, xlo:xhi]
    print(f"row axis{dy:+d}:", [(round(c, 1), w) for c, w in runs(row, xlo)])
