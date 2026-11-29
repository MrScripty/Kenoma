"""Check images of MULTIS MRI slabs (R25a): a montage of T1 slices.

Usage (numpy only; the data are untrusted, so run with -I):
    python3 -I mri_montage.py <multis-mri dir> <out dir> <donor> <slab> [every]

<slab> is `overview` or `elbow`. Writes <out>/<donor>_<slab>_montage.png, the
T1 slices (every <every>-th, default 4) side by side with their slice index
burned in as a bar length (index / 5 pixels) along the top edge.
"""
import os
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "jr6"))
import ctutil  # noqa: E402


def main():
    directory, out_dir, donor, slab = sys.argv[1:5]
    every = int(sys.argv[5]) if len(sys.argv) > 5 else 4
    t1 = np.load(os.path.join(directory, f"{donor}_T1_{slab}.npy"), allow_pickle=False)
    zs = np.load(os.path.join(directory, f"{donor}_T1_{slab}.npy.z.npy"), allow_pickle=False)
    p = float(np.percentile(t1, 99.5))
    tiles = []
    for i in range(0, len(zs), every):
        g = ctutil.grey(t1[i], 0, p)[::2, ::2].copy()
        g[0:3, : max(1, int(zs[i]) // 5)] = 255
        tiles.append(g)
    cols = 6
    h, w = tiles[0].shape
    rows = (len(tiles) + cols - 1) // cols
    canvas = np.zeros((rows * h, cols * w), np.uint8)
    for k, g in enumerate(tiles):
        r, c = divmod(k, cols)
        canvas[r * h:(r + 1) * h, c * w:(c + 1) * w] = g
    os.makedirs(out_dir, exist_ok=True)
    path = os.path.join(out_dir, f"{donor}_{slab}_montage.png")
    ctutil.write_png(path, canvas)
    print(path, "slices", [int(zs[i]) for i in range(0, len(zs), every)])


if __name__ == "__main__":
    main()
