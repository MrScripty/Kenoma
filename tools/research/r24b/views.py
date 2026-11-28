#!/usr/bin/env python3
"""R24b: check images and passes of the watershed segmentation, for judging it by eye.

    .tools/opensim-env/bin/python3 -I tools/research/r24b/views.py <research-data dir> <donor> <png dir> [elbow|wrist]

Writes <png dir>/d<d>_<which>_{cor,sag}.png: three coronal (x-z) and three sagittal (y-z) planes through the crop,
proximal at the top, about isotropic. The anchored bones after merging and splitting are tinted red, green and blue
(elbow: the humerus, then the larger and the smaller forearm shaft in the slab's most distal slice; wrist: the larger
and the smaller shaft in its most proximal slice); every other watershed region yellow. Prints, per anchor group, the
weakest link its merging took and the strongest link to a region it left out (with that region's slices), and the
strongest pass between groups that were never joined, so that MERGE can be judged (`out_passes.txt`).
numpy only; the CT is read as arrays.
"""
import os
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import boneseg  # noqa: E402
import donors  # noqa: E402
from donors import ctutil  # noqa: E402

COLOURS = [(230, 60, 60), (60, 210, 60), (70, 110, 250)]
OTHER = (230, 210, 40)


def tint(img, m, c):
    img[m] = (img[m] * 0.45 + np.array(c) * 0.55).astype(np.uint8)


def panels(crop, masks, other, px, axis):
    rep = max(1, int(round(0.6 / px)))
    out = []
    for f in (0.35, 0.5, 0.65):
        k = int(f * crop.shape[1 if axis == "cor" else 2])
        cut = (slice(None, None, -1), k, slice(None)) if axis == "cor" else (slice(None, None, -1), slice(None), k)
        img = np.repeat(ctutil.grey(crop[cut], -200, 1300)[..., None], 3, 2)
        tint(img, other[cut], OTHER)
        for m, c in zip(masks, COLOURS):
            tint(img, m[cut], c)
        out.append(np.repeat(img, rep, 0))
        out.append(np.full((out[-1].shape[0], 3, 3), 255, np.uint8))
    return np.concatenate(out, 1)


def main():
    D, d, out = sys.argv[1], sys.argv[2], sys.argv[3]
    which = sys.argv[4:] or ["elbow", "wrist"]
    der = os.path.join(D, "r24b-derived")
    os.makedirs(der, exist_ok=True)
    os.makedirs(out, exist_ok=True)
    px = donors.meta(D, d)["px"]
    for w in which:
        lab, off, crop, pas = donors.regions(D, d, w, der)
        if w == "elbow":
            groups, split = [boneseg.anchors_in(lab, -1, 1), boneseg.anchors_in(lab, 0, 2)], {1: (0, 1)}
        else:
            groups, split = [boneseg.anchors_in(lab, -1, 2)], {0: (lab.shape[0] - 1, -1)}
        anchors = [a for g in groups for a in g]
        masks, joined = boneseg.bones(crop, lab, pas, groups, boneseg.MERGE, split, three=(w == "wrist"))
        find = boneseg.merge(pas, groups, boneseg.MERGE)
        ms = [masks[a] for a in anchors]
        other = (lab >= 0) & ~np.any(ms, axis=0)
        for ax in ("cor", "sag"):
            ctutil.write_png(os.path.join(out, f"d{d}_{w}_{ax}.png"), panels(crop, ms, other, px, ax))
        print(f"{d} {w}: anchors {anchors}, regions joined {joined}, crop {crop.shape}")
        held = {find(a): "+".join(str(b) for b in g) for g in groups for a in g}
        used, miss, blocked = {}, {}, {}
        # the spanning tree's links (strongest first, as merge() takes them) and the strongest links not taken
        parent = {}

        def root(i):
            while parent.get(i, i) != i:
                i = parent[i]
            return i
        for (i, j), v in sorted(pas.items(), key=lambda kv: -kv[1]):
            gi, gj = held.get(find(i)), held.get(find(j))
            if find(i) == find(j) or (gi and gj and gi == gj):
                if root(i) != root(j):
                    parent[root(j)] = root(i)
                    g = gi or gj
                    used[g] = min(used.get(g, 1e9), v)
            elif gi and gj:
                blocked[(gi, gj)] = max(blocked.get((gi, gj), -1e9), v)
            else:
                g, other = (gi, j) if gi else (gj, i)
                if g and v > miss.get(g, (-1e9,))[0]:
                    zz = np.nonzero((lab == other).any(axis=(1, 2)))[0]
                    miss[g] = (v, other, int(zz.min()), int(zz.max()))
        for g in sorted(set(held.values())):
            m = miss.get(g)
            print(f"   group {g}: weakest link taken {used.get(g, float('nan')):.0f} HU; strongest link to a region "
                  f"left out {'none' if m is None else f'{m[0]:.0f} HU (region {m[1]}, slices {m[2]}-{m[3]})'}")
        for (a, b), v in blocked.items():
            print(f"   between groups {a} and {b} (never joined): strongest pass {v:.0f} HU")

if __name__ == "__main__":
    main()
