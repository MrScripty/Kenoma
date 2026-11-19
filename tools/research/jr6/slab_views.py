"""Quick-look images of a contiguous CT slab: MIPs and chosen axial slices.

Usage: python3 -I slab_views.py <slab.npy> <out_prefix> <pixel_mm> [z_indices_in_slab ...]
z runs down the page; images are resampled so 1 px = pixel_mm in all directions.
"""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import ctutil  # noqa: E402

vol = np.load(sys.argv[1])
pre = sys.argv[2]
px = float(sys.argv[3])
zsel = [int(a) for a in sys.argv[4:]]
nz = vol.shape[0]
zi = np.clip(np.round(np.arange(0, nz * 0.6, px) / 0.6).astype(int), 0, nz - 1)
mipx = vol.max(axis=1)[zi]
mipy = vol.max(axis=2)[zi]
ctutil.write_png(pre + "_slab_mipx.png", ctutil.grey(mipx, -200, 1500))
ctutil.write_png(pre + "_slab_mipy.png", ctutil.grey(mipy, -200, 1500))
for z in zsel:
    ctutil.write_png(pre + f"_ax{z}.png", ctutil.grey(vol[z], -200, 1500))
