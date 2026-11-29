#!/usr/bin/env python3
"""Own-mesh stage 1b, step 4: the joint spaces between one MULTIS donor's carpals (and with the radius and ulna), on
the CT's own intensities, and the wrist's posture.

    .tools/seg-env/bin/python -I tools/research/ownmesh2b/hand_spaces.py . <research-data dir> <donor>

Reads the crop and the hand labels; writes tools/research/ownmesh2b/out/d<donor>_spaces.json.

The pairs are the joint fit's 18 (`../jr15/ct_relations.json`: 17 carpal neighbours and the distal radio-ulnar
joint), read as `andreassen2026data`'s three CT wrists were read: the least distance between the two bones' surfaces.

Each bone's surface (constructed): the level-L surface of the CT, with the bone's own voxels deeper than 1 mm inside
its label raised to at least L + 1 (so its marrow and dark trabecular inside make no inner surface) and every voxel
outside its label lowered to at most L - 1 (other bones, and bright specks no bone took), so that the surface follows the CT's edge in the bone's outer 1 mm where
the CT shows a joint space, and the watershed's dividing surface where it does not; marching cubes (Lewiner) on the
crop's own voxels, in a box around the pair (8 mm beyond the parts of the two bones within 9 mm of each other;
vertices within one voxel of the box's faces are dropped). The space is the least vertex-to-surface distance both
ways, exact (`spacelib`); the least vertex-to-vertex distance (`../jr15/ct_relations.py`'s rule) is kept beside it.

The level: L_half, half-way between the soft tissue (median of -200 to 200 HU within 5 mm of the carpus) and the
carpal bone's bright edge (95th percentile of the carpal voxels' HU), the half-maximum edge of a blurred step; and,
for the sensitivity, 250 and 400 HU. Where the two labels touch through voxels at or above L on both sides, the
contact's area is recorded (`fused_mm2`): there the CT does not resolve the joint at that level and the space
reads as the watershed's surface (about zero).

Posture: the third metacarpal's long axis (its voxels' principal axis, pointing distally) in stage 1's ISB radius
frame: flexion = atan2(u.X, -u.Y) (volar positive), radial deviation = atan2(u.Z, -u.Y) (ISB Z is radial for a
right arm), zero when the axis is parallel to -Y (the ISB's neutral wrist).
"""
import json
import os
import sys

import numpy as np
from scipy import ndimage as ndi
from skimage.measure import marching_cubes

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import handlib as H  # noqa: E402
import spacelib as SL  # noqa: E402

LEVELS_FIXED = (250.0, 400.0)
NEAR_MM, BOX_MM = 9.0, 8.0
DEEP_MM = 1.0


def pairs(root):
    with open(os.path.join(root, "tools", "research", "jr15", "ct_relations.json")) as fh:
        return list(json.load(fh)["participants"]["1"]["spaces"])


def level_half(ct, lab, sp):
    carp = (lab >= 20) & (lab <= 27)
    peak = float(np.percentile(ct[carp], 95))
    d = ndi.distance_transform_edt(~carp, sampling=sp)
    soft = (d > 0) & (d <= 5.0) & (lab == 0) & (ct >= -200) & (ct <= 200)
    soft_hu = float(np.median(ct[soft]))
    return 0.5 * (peak + soft_hu), peak, soft_hu


def surface(ct, lab, v, box, L, sp):
    f = ct[box].astype(np.float32)
    lb = lab[box]
    own = lb == v
    other = ~own
    deep = ndi.distance_transform_edt(own, sampling=sp) >= DEEP_MM
    f[deep] = np.maximum(f[deep], L + 1)
    f[other] = np.minimum(f[other], L - 1)
    if f.min() >= L or f.max() <= L:
        return None
    V, F, _, _ = marching_cubes(f, level=L, method="lewiner")
    shape = np.array(f.shape)
    keep = np.all((V >= 1.0) & (V <= shape - 2.0), axis=1)
    if keep.sum() < 3:
        return None
    idx = np.cumsum(keep) - 1
    F = F[keep[F].all(1)]
    return V[keep] + np.array([s.start for s in box]), idx[F]


def pair_box(lab, va, vb, sp):
    m = (lab == va) | (lab == vb)
    sl = tuple(slice(int(i.min()), int(i.max()) + 1) for i in np.nonzero(m))
    sub = lab[sl]
    da = ndi.distance_transform_edt(sub != va, sampling=sp)
    db = ndi.distance_transform_edt(sub != vb, sampling=sp)
    near = ((sub == va) & (db <= NEAR_MM)) | ((sub == vb) & (da <= NEAR_MM))
    if not near.any():
        near = np.ones(sub.shape, bool)
    idx = np.nonzero(near)
    pad = np.ceil(BOX_MM / sp).astype(int)
    return tuple(slice(max(int(i.min()) + s.start - p, 0), min(int(i.max()) + s.start + p + 1, n))
                 for i, s, p, n in zip(idx, sl, pad, lab.shape))


def fused_area(ct, lab, va, vb, sp, L):
    face = {0: sp[1] * sp[2], 1: sp[0] * sp[2], 2: sp[0] * sp[1]}
    area = 0.0
    for ax in range(3):
        a = [slice(None)] * 3
        b = [slice(None)] * 3
        a[ax], b[ax] = slice(0, -1), slice(1, None)
        la, lb = lab[tuple(a)], lab[tuple(b)]
        m = ((la == va) & (lb == vb)) | ((la == vb) & (lb == va))
        if m.any():
            area += float((np.minimum(ct[tuple(a)][m], ct[tuple(b)][m]) >= L).sum() * face[ax])
    return area


def posture(lab, grid, meas):
    m3 = np.argwhere(lab == H.LABEL["Mc3"])
    cap = np.argwhere(lab == H.LABEL["Capitate"])
    if len(m3) < 100 or len(cap) < 100:
        return None
    W = grid.world(m3)
    c = W.mean(0)
    w, U = np.linalg.eigh(np.cov((W - c).T))
    u = U[:, 2]
    if u @ (c - grid.world(cap).mean(0)) < 0:
        u = -u
    Fr = np.asarray(meas["isb_frames"]["radius"], float)
    X, Y, Z = Fr[:3, 0], Fr[:3, 1], Fr[:3, 2]
    return {"flexion_deg": round(float(np.degrees(np.arctan2(u @ X, -(u @ Y)))), 1),
            "radial_deviation_deg": round(float(np.degrees(np.arctan2(u @ Z, -(u @ Y)))), 1)}


def main():
    root, D, d = sys.argv[1], sys.argv[2], sys.argv[3]
    od = os.path.join(D, "ownmesh2b", f"d{d}")
    f = np.load(os.path.join(od, "crop.npz"))
    ct, sp = f["ct"], f["spacing"]
    lab = np.load(os.path.join(od, "hand_labels.npz"))["lab"]
    grid = H.Grid(f["offset"], f["affine"], lab.shape)
    with open(os.path.join(root, "tools", "research", "ownmesh1", "out", f"d{d}_measure.json")) as fh:
        meas = json.load(fh)
    Lh, peak, soft = level_half(ct, lab, sp)
    levels = {"half": Lh, **{f"{int(L)}": L for L in LEVELS_FIXED}}
    out = {"donor": d, "generated_by": "tools/research/ownmesh2b/hand_spaces.py", "spacing_zyx_mm":
           [round(float(s), 4) for s in sp], "carpal_edge_hu": round(peak, 1), "soft_tissue_hu": round(soft, 1),
           "levels_hu": {k: round(v, 1) for k, v in levels.items()}, "posture": posture(lab, grid, meas),
           "spaces": {}}
    for pr in pairs(root):
        a, b = pr.split("-")
        va, vb = H.LABEL[a], H.LABEL[b]
        if not (lab == va).any() or not (lab == vb).any():
            out["spaces"][pr] = None
            continue
        box = pair_box(lab, va, vb, sp)
        e = {}
        for name, L in levels.items():
            sa, sb = surface(ct, lab, va, box, L, sp), surface(ct, lab, vb, box, L, sp)
            if sa is None or sb is None:
                e[name] = None
                continue
            Va, Fa = grid.world(sa[0]), sa[1]
            Vb, Fb = grid.world(sb[0]), sb[1]
            dist, p, q = SL.least_distance(Va, Fa, Vb, Fb)
            e[name] = {"space_mm": round(dist, 4), "vertex_space_mm": round(SL.vertex_least_distance(Va, Vb), 4),
                       "fused_mm2": round(fused_area(ct, lab, va, vb, sp, L), 2),
                       "at": np.round((p + q) / 2, 2).tolist()}
        out["spaces"][pr] = e
        h = e.get("half") or {}
        print(d, pr, {k: (v["space_mm"], v["fused_mm2"]) if v else None for k, v in e.items()}, flush=True)
    os.makedirs(os.path.join(HERE, "out"), exist_ok=True)
    with open(os.path.join(HERE, "out", f"d{d}_spaces.json"), "w") as fh:
        json.dump(out, fh, indent=1, sort_keys=True)
        fh.write("\n")


if __name__ == "__main__":
    main()
