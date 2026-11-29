#!/usr/bin/env python3
"""Own-mesh stage 1b, step 2: every hand bone of one MULTIS donor, by a watershed seeded from the registered prior.

    .tools/seg-env/bin/python -I tools/research/ownmesh2b/hand_segment.py <research-data dir> <donor>

Reads the crop (`crop.py`) and the registrations (`register.py`). Writes <research-data>/ownmesh2b/d<donor>/
hand_labels.npz (`lab`, the crop grid; label numbers in `handlib.LABEL`: 2 ulna and 3 radius as stage 1 left them,
20-27 carpals, 31-35 metacarpals, 41-45 proximal, 52-55 middle, 61-65 distal phalanges, 100 and up hand bone
groups with no seed: sesamoids and pieces) and hand_seg.json (per bone: which participant seeded it, its fit, its
volume against the registered prior's, the share of the prior's inside it covers, its pieces; per touching pair:
the interface's area and how much of it is bright on both sides).

The rule (constructed):
 1. Per bone, the participant whose registered bone fits best (share within 1 mm, less twice its overlap with bones
    placed before it) gives the seed: the registered bone's inside at least 1.5 mm from its surface (in a bone thinner than 7.5 mm, 40 % of its largest
    inner depth), kept where it
    falls in those hand bone voxels (step 2), and not within 1 mm of another bone's seed. A large seed
    is needed because these osteopenic bones' insides are often darker than the bright bridges across their joints:
    a small seed's watershed front loses the far end of its own bone to a neighbour (seen on donor 004's capitate).
 2. Stage 1's hand bone voxels at or above 200 HU (its flood from 550 HU cores, without its fills: it filled each
    group of bones as a whole, which closed the joint spaces inside a group) are divided among the seeds by a
    watershed on the negated CT (lightly smoothed, Gaussian 0.25 mm), 6-connected: each seed grows into the
    brightest voxel touching it, so two bones meet along the darkest surface between their seeds, the joint line
    where the CT shows one. Pieces of hand bone with no seed keep their own labels (100 and up).
 3. Holes: each bone filled slice by slice in three orientations, twice, then across up to four slices along z
    (stage 1's `filled`, mode "all"), into voxels no other bone holds.
 4. The radius and ulna stay as stage 1 segmented them.
"""
import json
import os
import sys
import time

import numpy as np
from scipy import ndimage as ndi
from skimage.segmentation import watershed

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(HERE, "..", "ownmesh1"))
import handlib as H  # noqa: E402
import segment as S1  # noqa: E402  (stage 1's `filled`)

SMOOTH_MM = 0.25
STOP_HU = 200.0  # stage 1's flood floor (`../ownmesh1/segment.py`, STOP)
SEED_DEPTH_MM = 1.5
SEED_GAP_MM = 1.0
SEED_CAP_SHARE = 0.4  # small bones (distal phalanges): the seed reaches out to 60 % of the inner depth
BRIGHT_HU = (300.0, 400.0)
CROSS = ndi.generate_binary_structure(3, 1)


def T_of(r):
    return r["s"], np.asarray(r["R"]), np.asarray(r["t"])


def choose(reg):
    out = {}
    for b in H.HAND:
        cands = [(r[b]["share"] - 2 * r[b]["overlap"], p) for p, r in reg["participants"].items()]
        score, p = max(cands)
        out[b] = p
    return out


def interfaces(lab, ct, sp):
    """Per touching label pair: interface area (mm^2) and the area where both voxels are at or above each level."""
    face = {0: sp[1] * sp[2], 1: sp[0] * sp[2], 2: sp[0] * sp[1]}
    acc = {}
    for ax in range(3):
        a = [slice(None)] * 3
        b = [slice(None)] * 3
        a[ax], b[ax] = slice(0, -1), slice(1, None)
        la, lb = lab[tuple(a)], lab[tuple(b)]
        m = (la > 0) & (lb > 0) & (la != lb)
        if not m.any():
            continue
        lo = np.minimum(la[m], lb[m]).astype(np.int64)
        hi = np.maximum(la[m], lb[m]).astype(np.int64)
        mn = np.minimum(ct[tuple(a)][m], ct[tuple(b)][m])
        key = lo * 1000 + hi
        for k in np.unique(key):
            sel = key == k
            e = acc.setdefault(int(k), [0.0] + [0.0] * len(BRIGHT_HU) + [-1e9])
            e[0] += float(sel.sum() * face[ax])
            for j, L in enumerate(BRIGHT_HU):
                e[1 + j] += float((mn[sel] >= L).sum() * face[ax])
            e[-1] = max(e[-1], float(mn[sel].max()))
    out = {}
    for k, e in sorted(acc.items()):
        a, b = H.NAME.get(k // 1000, str(k // 1000)), H.NAME.get(k % 1000, str(k % 1000))
        out[f"{a}-{b}"] = {"area_mm2": round(e[0], 2),
                           **{f"bright_{int(L)}_mm2": round(e[1 + j], 2) for j, L in enumerate(BRIGHT_HU)},
                           "pass_hu": round(e[-1], 1)}
    return out


def main():
    D, d = sys.argv[1], sys.argv[2]
    t0 = time.time()
    od = os.path.join(D, "ownmesh2b", f"d{d}")
    f = np.load(os.path.join(od, "crop.npz"))
    ct, lab1, sp = f["ct"], f["lab"], f["spacing"]
    grid = H.Grid(f["offset"], f["affine"], lab1.shape)
    with open(os.path.join(od, "register.json")) as fh:
        reg = json.load(fh)
    pick = choose(reg)
    # stage 1's hand voxels without its fills: its groups were filled as wholes, which closed joint spaces
    # lying between bones of one group; each bone is filled alone below
    handm = (lab1 >= 10) & (ct >= STOP_HU)
    vox = float(np.prod(sp))
    # 1: seeds
    owner = np.zeros(lab1.shape, np.int16)
    contested = np.zeros(lab1.shape, bool)
    prior = {}
    for b in H.HAND:
        p = pick[b]
        V, F = H.load_andreassen(p, [b])[b]
        T = T_of(reg["participants"][p][b])
        core, vol = H.interior_points(V, F, h=0.3, depth_share=0.0, min_depth=SEED_DEPTH_MM,
                                      cap_share=SEED_CAP_SHARE)
        full, _ = H.interior_points(V, F, h=0.5, depth_share=0.0, min_depth=0.0)
        prior[b] = dict(volume_mm3=vol * T[0] ** 3, full=H.apply(T, full))
        v, ok = grid.index(H.apply(T, core))
        v = np.unique(v[ok], axis=0)
        v = v[handm[v[:, 0], v[:, 1], v[:, 2]]]
        cur = owner[v[:, 0], v[:, 1], v[:, 2]]
        contested[v[cur > 0, 0], v[cur > 0, 1], v[cur > 0, 2]] = True
        owner[v[cur == 0, 0], v[cur == 0, 1], v[cur == 0, 2]] = H.LABEL[b]
    owner[contested] = 0
    # seeds of two bones are kept SEED_GAP_MM apart: the watershed, not the prior, places every boundary
    r = np.ceil(SEED_GAP_MM / sp).astype(int)
    zz, yy, xx = np.ogrid[-r[0]:r[0] + 1, -r[1]:r[1] + 1, -r[2]:r[2] + 1]
    foot = (zz * sp[0]) ** 2 + (yy * sp[1]) ** 2 + (xx * sp[2]) ** 2 <= SEED_GAP_MM ** 2
    hi = ndi.maximum_filter(owner, footprint=foot)
    lo = ndi.minimum_filter(np.where(owner > 0, owner, np.int16(32000)), footprint=foot)
    near = (owner > 0) & ((hi != owner) | (lo != owner))
    contested |= near
    owner[near] = 0
    seed_vox = {b: int((owner == H.LABEL[b]).sum()) for b in H.HAND}
    # hand pieces with no seed keep labels of their own
    comp, n = ndi.label(handm, structure=CROSS)
    seeded = np.unique(comp[owner > 0])
    k = H.UNNAMED0
    unnamed = {}
    for c in range(1, n + 1):
        if c in seeded:
            continue
        m = comp == c
        if m.sum() * vox < 8.0:
            continue
        pt = np.argwhere(m)[0]
        owner[tuple(pt)] = k
        unnamed[k] = round(float(m.sum() * vox), 1)
        k += 1
    del comp
    # 2: the watershed
    img = ndi.gaussian_filter(ct.astype(np.float32), SMOOTH_MM / sp)
    ws = watershed(-img, owner.astype(np.int32), mask=handm, connectivity=1)
    del img
    # 3: holes; 4: the radius and ulna
    out = np.zeros(lab1.shape, np.uint8)
    out[lab1 == 2] = 2
    out[lab1 == 3] = 3
    labels_present = [int(v) for v in np.unique(ws[ws > 0])]
    for v in labels_present:
        out[(ws == v) & (out == 0)] = v
    for v in labels_present:
        m = out == v
        fl = S1.filled(m, "all")
        out[fl & (out == 0)] = v
    # checks
    bones = {}
    for b in H.HAND:
        v = H.LABEL[b]
        m = out == v
        nvox = int(m.sum())
        r = reg["participants"][pick[b]][b]
        e = {"participant": pick[b], "fit_share_1mm": r["share"], "fit_rms_mm": r["rms"], "overlap": r["overlap"],
             "scale": r["s"], "seed_voxels": seed_vox[b], "volume_mm3": round(nvox * vox, 1),
             "prior_volume_mm3": round(prior[b]["volume_mm3"], 1)}
        if nvox:
            e["volume_ratio"] = round(nvox * vox / prior[b]["volume_mm3"], 3)
            pl, pn = ndi.label(m, structure=CROSS)
            cnt = np.bincount(pl.ravel())[1:]
            e["pieces"] = int(pn)
            e["largest_piece_share"] = round(float(cnt.max() / cnt.sum()), 4)
            pv, ok = grid.index(prior[b]["full"])
            pv = pv[ok]
            e["prior_inside_share"] = round(float(m[pv[:, 0], pv[:, 1], pv[:, 2]].mean()), 3) if len(pv) else 0.0
        bones[b] = e
    info = {"donor": d, "generated_by": "tools/research/ownmesh2b/hand_segment.py", "smooth_mm": SMOOTH_MM,
            "seed_depth_mm": SEED_DEPTH_MM, "seed_gap_mm": SEED_GAP_MM, "seed_cap_share": SEED_CAP_SHARE, "bones": bones, "unnamed_mm3": {str(k): v for k, v in unnamed.items()},
            "contested_seed_voxels": int(contested.sum()), "interfaces": interfaces(out, ct, sp),
            "seconds": round(time.time() - t0, 1)}
    np.savez_compressed(os.path.join(od, "hand_labels.npz"), lab=out)
    with open(os.path.join(od, "hand_seg.json"), "w") as fh:
        json.dump(info, fh, indent=1, sort_keys=True)
        fh.write("\n")
    print(d, info["seconds"], "s;", {b: (e.get("volume_ratio"), e.get("prior_inside_share"), e.get("pieces"))
                                     for b, e in bones.items()}, "unnamed", unnamed)


if __name__ == "__main__":
    main()
