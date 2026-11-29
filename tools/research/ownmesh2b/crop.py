#!/usr/bin/env python3
"""Own-mesh stage 1b: cut one donor's hand and wrist out of its MULTIS whole-arm CT and stage 1's labels.

    .tools/seg-env/bin/python -I tools/research/ownmesh2b/crop.py <research-data dir> <donor>

Writes <research-data>/ownmesh2b/d<donor>/crop.npz (git-ignored): `ct` (int16 HU, (z, y, x), z rising proximally as
`../ownmesh1/ctio.py` reads it), `lab` (stage 1's labels on the same grid: 2 ulna, 3 radius, 10 and up the hand's
unnamed groups), `offset` (the crop's first voxel in the whole CT), `spacing` (dz, dy, dx mm) and `affine` (the
file's (x, y, z) voxel-to-world matrix, RAS mm). The crop runs from the CT's first slice to 45 mm proximal of the
forearm's most distal bone voxel (so the distal radius and ulna, their styloids and the DRUJ are inside), and over
the hand groups' and the forearm bones' in-plane extent there, plus 4 mm.

The CT is untrusted data (CC BY 4.0, `multis-simtk`, `schimmoeller2020`): nibabel parses it as numbers only.
"""
import os
import sys

import nibabel as nib
import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "ownmesh1"))
import ctio  # noqa: E402

ABOVE_FOREARM_END_MM = 45.0
MARGIN_MM = 4.0


def labels(D, d):
    im = nib.load(os.path.join(D, "ownmesh1", f"d{d}", "labels.nii.gz"))
    return np.asarray(im.dataobj, dtype=np.uint8).T.copy()


def crop(D, d):
    vol, sp, aff = ctio.load(D, d)
    lab = labels(D, d)
    assert lab.shape == vol.shape, (lab.shape, vol.shape)
    fore = (lab == 2) | (lab == 3)
    z_end = int(np.nonzero(fore.any(axis=(1, 2)))[0][0])
    z1 = min(z_end + int(round(ABOVE_FOREARM_END_MM / sp[0])) + 1, vol.shape[0])
    part = lab[:z1]
    keep = (part >= 2) & (part != 1)
    ys = np.nonzero(keep.any(axis=(0, 2)))[0]
    xs = np.nonzero(keep.any(axis=(0, 1)))[0]
    my, mx = int(np.ceil(MARGIN_MM / sp[1])), int(np.ceil(MARGIN_MM / sp[2]))
    y0, y1 = max(int(ys[0]) - my, 0), min(int(ys[-1]) + my + 1, vol.shape[1])
    x0, x1 = max(int(xs[0]) - mx, 0), min(int(xs[-1]) + mx + 1, vol.shape[2])
    ct = vol[:z1, y0:y1, x0:x1].copy()
    lb = lab[:z1, y0:y1, x0:x1].copy()
    lb[lb == 1] = 0
    return ct, lb, np.array([0, y0, x0]), sp, aff, z_end


def main():
    D, d = sys.argv[1], sys.argv[2]
    ct, lb, off, sp, aff, z_end = crop(D, d)
    od = os.path.join(D, "ownmesh2b", f"d{d}")
    os.makedirs(od, exist_ok=True)
    np.savez_compressed(os.path.join(od, "crop.npz"), ct=ct, lab=lb, offset=off, spacing=sp, affine=aff,
                        forearm_end_z=np.array(z_end))
    print(d, "crop", ct.shape, "offset", off.tolist(), "spacing", [round(float(s), 4) for s in sp],
          "forearm end z", z_end)


if __name__ == "__main__":
    main()
