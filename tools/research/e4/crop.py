"""Crop a 1-bit figure image (ink True) to a viewable PNG; print axis-line candidates.

Usage: python -I crop.py <image> <y0> <y1> <x0> <x1> <step> <out.png>
Figure images stay in git-ignored local/; only derived numbers are committed.
"""
import sys

import imageio.v3 as iio
import numpy as np

a = iio.imread(sys.argv[1])
ink = a if a.mean() < 0.5 else ~a
y0, y1, x0, x1, s = map(int, sys.argv[2:7])
sub = ink[y0:y1, x0:x1]
iio.imwrite(sys.argv[7], (255 * (~sub[::s, ::s])).astype(np.uint8))
cols = sub.sum(0)
rows = sub.sum(1)
print("long vertical lines (x, ink):", [(i + x0, int(c)) for i, c in enumerate(cols) if c > 0.4 * (y1 - y0)])
print("long horizontal lines (y, ink):", [(i + y0, int(c)) for i, c in enumerate(rows) if c > 0.4 * (x1 - x0)])
