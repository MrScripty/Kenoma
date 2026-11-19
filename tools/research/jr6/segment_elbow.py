"""Threshold bone in a CT elbow slab and split it into connected components.

Usage: python3 -I segment_elbow.py <slab.npy> <out_labels.npz> <x0> <x1> <y0> <y1> <hu> [erode_n] [preview_prefix]

Crops the slab (x/y in voxel indices), thresholds at <hu>, labels 6-connected
components on a 2x in-plane downsampled grid (about 0.67 x 0.67 x 0.6 mm),
optionally after <erode_n> erosions (to cut thin bridges across the joint
space; the components are then grown back inside the threshold mask).
Saves the full-resolution crop mask and its labels; prints component sizes and
bounding boxes so the humerus, ulna and radius can be named.
"""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import ctutil  # noqa: E402

slab = np.load(sys.argv[1], mmap_mode="r")
out = sys.argv[2]
x0, x1, y0, y1 = (int(a) for a in sys.argv[3:7])
hu = float(sys.argv[7])
nero = int(sys.argv[8]) if len(sys.argv) > 8 else 0
prev = sys.argv[9] if len(sys.argv) > 9 else None

crop = np.asarray(slab[:, y0:y1, x0:x1])
mask = crop > hu
# downsample 2x in-plane: a coarse voxel is bone if any fine voxel is
nz, ny, nx = mask.shape
ny2, nx2 = ny // 2, nx // 2
m2 = mask[:, :ny2 * 2, :nx2 * 2].reshape(nz, ny2, 2, nx2, 2).any(axis=(2, 4))
core = ctutil.erode(m2, nero) if nero else m2
lab, cnt = ctutil.label(core)
order = np.argsort(cnt)[::-1]
keep = [k for k in order[:8] if cnt[k] > 200]
# grow back each kept component inside m2, by alternating dilation (ties go to the lower id)
lab2 = np.full(m2.shape, -1, dtype=np.int32)
for i, k in enumerate(keep):
    lab2[lab == k] = i
for _ in range(nero + 1):
    for i in range(len(keep)):
        grow = ctutil.dilate(lab2 == i, 1) & m2 & (lab2 < 0)
        lab2[grow] = i
# back to full resolution
full = np.full(mask.shape, -1, dtype=np.int8)
up = np.repeat(np.repeat(lab2, 2, axis=1), 2, axis=2)
full[:, :ny2 * 2, :nx2 * 2] = np.where(mask[:, :ny2 * 2, :nx2 * 2], up, -1)
np.savez_compressed(out, labels=full, offset=np.array([0, y0, x0]))
for i in range(len(keep)):
    zz, yy, xx = np.nonzero(full == i)
    print(i, len(zz), "z", zz.min(), zz.max(), "y", yy.min() + y0, yy.max() + y0, "x", xx.min() + x0, xx.max() + x0)
if prev:
    pal = np.array([[230, 80, 80], [80, 200, 80], [80, 120, 240], [220, 200, 60], [200, 80, 220], [60, 200, 200], [150, 150, 150], [250, 150, 50]], np.uint8)
    for z in range(0, nz, 10):
        img = np.zeros((ny, nx, 3), np.uint8)
        g = ctutil.grey(crop[z], -200, 1500)
        img[:] = g[..., None]
        for i in range(len(keep)):
            img[full[z] == i] = pal[i % len(pal)]
        ctutil.write_png(f"{prev}_lab{z:03d}.png", img)
    # sagittal-ish views through x columns
    for xc in range(0, nx, 40):
        img = np.zeros((nz, ny, 3), np.uint8)
        g = ctutil.grey(crop[:, :, xc], -200, 1500)
        img[:] = g[..., None]
        for i in range(len(keep)):
            img[full[:, :, xc] == i] = pal[i % len(pal)]
        img = np.repeat(img, 2, axis=0)  # z 0.6 mm vs ~0.33 mm in-plane
        ctutil.write_png(f"{prev}_sag{xc:03d}.png", img)
