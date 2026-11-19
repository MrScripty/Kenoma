"""Montage of axial slices of a fetched volume (fetch_slices.py output) as a PNG.

Usage: python3 -I montage.py <vol.npy> <out.png> [cols] [lo_pct hi_pct] [step]
The slice indices of the tiles (row-major) are printed.
"""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "jr6"))
import ctutil  # noqa: E402

v = np.load(sys.argv[1]).astype(np.float32)
zs = np.load(sys.argv[1] + ".z.npy")
cols = int(sys.argv[3]) if len(sys.argv) > 3 else 8
lo_p, hi_p = (float(sys.argv[4]), float(sys.argv[5])) if len(sys.argv) > 5 else (1, 99.5)
step = int(sys.argv[6]) if len(sys.argv) > 6 else 1
v, zs = v[::step], zs[::step]
lo, hi = np.percentile(v, lo_p), np.percentile(v, hi_p)
n, h, w = v.shape
rows = (n + cols - 1) // cols
sub = 2
img = np.zeros((rows * (h // sub), cols * (w // sub)), np.uint8)
for i in range(n):
    r, c = divmod(i, cols)
    tile = ctutil.grey(v[i, ::sub, ::sub], lo, hi)[: h // sub, : w // sub]
    img[r * (h // sub):(r + 1) * (h // sub), c * (w // sub):(c + 1) * (w // sub)] = tile
ctutil.write_png(sys.argv[2], img)
print("tiles (row-major) z =", list(zs))
