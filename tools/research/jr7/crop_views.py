"""Cropped, enlarged axial slices of a fetched volume, as one PNG.

Usage: python3 -I crop_views.py <vol.npy> <out.png> <z_first> <z_last> <x0> <x1> <y0> <y1> [zoom] [cols] [hi_pct]
z values are the volume's own slice indices (from <vol>.z.npy). Check images
only (joint round 7): they locate the elbow and judge the cartilage contrast.
"""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "jr6"))
import ctutil  # noqa: E402

a = sys.argv
v = np.load(a[1])
zs = list(np.load(a[1] + ".z.npy"))
z0, z1, x0, x1, y0, y1 = (int(t) for t in a[3:9])
zoom = int(a[9]) if len(a) > 9 else 2
cols = int(a[10]) if len(a) > 10 else 6
hi_p = float(a[11]) if len(a) > 11 else 99.7
sel = [zs.index(z) for z in range(z0, z1 + 1) if z in zs]
crop = v[sel][:, y0:y1, x0:x1].astype(np.float32)
lo, hi = np.percentile(crop, 1), np.percentile(crop, hi_p)
n, h, w = crop.shape
rows = (n + cols - 1) // cols
img = np.zeros((rows * h * zoom, cols * w * zoom), np.uint8)
for i in range(n):
    r, c = divmod(i, cols)
    t = np.repeat(np.repeat(ctutil.grey(crop[i], lo, hi), zoom, 0), zoom, 1)
    img[r * h * zoom:(r + 1) * h * zoom, c * w * zoom:(c + 1) * w * zoom] = t
    img[r * h * zoom, c * w * zoom:(c + 1) * w * zoom] = 255
    img[r * h * zoom:(r + 1) * h * zoom, c * w * zoom] = 255
ctutil.write_png(a[2], img)
print("tiles z =", [zs[i] for i in sel])
