"""Locate the elbow in a sparse set of axial slices of a whole-arm CT.

Usage: python3 -I overview.py <slices.npy> <out_prefix>
Writes <out_prefix>_mipx.png and _mipy.png (maximum-intensity projections,
z down the page) and prints per-slice bone area (HU > 300) and its 2-D component count.
"""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import ctutil  # noqa: E402

vol = np.load(sys.argv[1])
zs = np.load(sys.argv[1] + ".z.npy")
pre = sys.argv[2]
mipx = vol.max(axis=1)  # (nz, nx)
mipy = vol.max(axis=2)  # (nz, ny)
# aspect: in-plane 0.334 mm, downsample by 4 (1.34 mm); z step * 0.6 mm
dz = (zs[1] - zs[0]) * 0.6 if len(zs) > 1 else 0.6
rep = max(1, int(round(dz / 1.336)))
ctutil.write_png(pre + "_mipx.png", np.repeat(ctutil.grey(mipx[:, ::4], -200, 1500), rep, axis=0))
ctutil.write_png(pre + "_mipy.png", np.repeat(ctutil.grey(mipy[:, ::4], -200, 1500), rep, axis=0))
for i, z in enumerate(zs):
    m = vol[i] > 300
    if m.sum() == 0:
        print(z, 0)
        continue
    lab, cnt = ctutil.label(m)
    big = sorted(cnt[cnt > 40].tolist(), reverse=True)
    ys, xs = np.nonzero(m)
    print(z, int(m.sum()), big[:4], "x", xs.min(), xs.max(), "y", ys.min(), ys.max())
