#!/usr/bin/env python3
"""Own-mesh stage 1b: check images of one donor's hand labels, for judging the segmentation by eye (local only).

    .tools/seg-env/bin/python -I tools/research/ownmesh2b/hand_checkimg.py <research-data dir> <donor>

Writes <research-data>/ownmesh2b/checks/d<donor>_hand_{cor,ax}.png: coronal (x-z) planes through the carpus and
the metacarpals, and axial planes through the carpus, isotropic, each label tinted by a fixed colour; and
d<donor>_hand_mip.png, the labels projected along y. Images of the CT stay in git-ignored local/ (owner's rule).
"""
import os
import sys

import numpy as np
from PIL import Image

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "ownmesh1"))
import checkimg as C  # noqa: E402


def tile_row(tiles, gap=4):
    W = sum(t.width for t in tiles) + gap * (len(tiles) - 1)
    Hh = max(t.height for t in tiles)
    can = Image.new("RGB", (W, Hh), (255, 255, 255))
    x = 0
    for t in tiles:
        can.paste(t, (x, 0))
        x += t.width + gap
    return can


def main():
    D, d = sys.argv[1], sys.argv[2]
    od = os.path.join(D, "ownmesh2b", f"d{d}")
    f = np.load(os.path.join(od, "crop.npz"))
    ct, sp, ze = f["ct"], f["spacing"], int(f["forearm_end_z"])
    lab = np.load(os.path.join(od, "hand_labels.npz"))["lab"]
    out = os.path.join(D, "ownmesh2b", "checks")
    os.makedirs(out, exist_ok=True)
    carp = (lab >= 20) & (lab <= 27)
    zc = np.nonzero(carp.any(axis=(1, 2)))[0] if carp.any() else np.array([ze - 30, ze])
    z0, z1 = max(int(zc[0]) - 60, 0), min(int(zc[-1]) + 15, ct.shape[0])
    pts = np.argwhere(carp)
    yc = int(np.median(pts[:, 1])) if len(pts) else ct.shape[1] // 2
    step = int(round(3.0 / sp[1]))
    tiles = []
    for dy in (-2, -1, 0, 1, 2):
        y = int(np.clip(yc + dy * step, 0, ct.shape[1] - 1))
        tiles.append(C.iso(C.tinted(ct[z0:z1, y, :], lab[z0:z1, y, :], 0.35), sp[0], sp[2], 2.0))
    tile_row(tiles).save(os.path.join(out, f"d{d}_hand_cor.png"))
    tiles = []
    for z in np.linspace(zc[0] + 3, zc[-1] - 3, 4).astype(int):
        im = Image.fromarray(C.tinted(ct[z], lab[z], 0.35))
        tiles.append(im.resize((im.width * 2, im.height * 2), Image.NEAREST))
    tile_row(tiles).save(os.path.join(out, f"d{d}_hand_ax.png"))
    C.iso(C.mip_rgb(lab), sp[0], sp[2], 1.0).save(os.path.join(out, f"d{d}_hand_mip.png"))
    print(d, "check images in", out)


if __name__ == "__main__":
    main()
