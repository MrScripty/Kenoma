"""Joint round 12: a check picture of a MULTIS donor's distal radio-ulnar joint.

Usage: python3 -I wrist_view.py <wrist.npy> <px_mm> <out.png>

A thick-slab maximum-intensity reslice (6 mm thick) through the plane that
holds the scanner's z axis and the line between the two largest bone
sections of the most proximal slice (the radius and the ulna), with 1 mm
on the image's vertical about 1 mm in z (slices repeated 0.6 / px times).
Distal is at the bottom. For checking `multis_ulnar_variance.py` by eye.
"""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "jr6"))
import ctutil  # noqa: E402

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from multis_ulnar_variance import blobs  # noqa: E402

path, px, out = sys.argv[1], float(sys.argv[2]), sys.argv[3]
vol = np.load(path)
zs = np.load(path + ".z.npy")
vol = vol[np.argsort(-zs)]
top = sorted(blobs(vol[0], px), key=lambda m: -m.sum())
last = blobs(vol[-1], px)
bones = [b for b in top if not any((b & l).sum() > 0.8 * b.sum() for l in last)][:2]
c = [np.argwhere(b).mean(0) for b in bones]
u = (c[1] - c[0]) / np.linalg.norm(c[1] - c[0])
n = np.array([-u[1], u[0]])
mid = (c[0] + c[1]) / 2
half = np.linalg.norm(c[1] - c[0]) / 2 + 25.0 / px
ts = np.arange(-half, half)
rows = []
for s in vol:
    best = np.full(len(ts), -1024.0)
    for k in np.arange(-3.0 / px, 3.0 / px + 1):
        p = mid + np.outer(ts, u) + k * n
        yi = np.clip(np.round(p[:, 0]).astype(int), 0, s.shape[0] - 1)
        xi = np.clip(np.round(p[:, 1]).astype(int), 0, s.shape[1] - 1)
        best = np.maximum(best, s[yi, xi])
    rows.append(best)
img = np.array(rows)
img = np.repeat(img, max(int(round(0.6 / px)), 1), axis=0)
ctutil.write_png(out, ctutil.grey(img, -200, 1200))
print("wrote", out, img.shape, "bone centroids (px)", [tuple(np.round(ci).astype(int)) for ci in c],
      "sizes", [int(b.sum()) for b in bones])
