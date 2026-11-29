#!/usr/bin/env python3
"""Own-mesh stage 1b, step 1: place Andreassen 2026's three CT hands on one MULTIS donor's hand, bone by bone, as
the prior that puts one seed in each hand bone.

    .tools/seg-env/bin/python -I tools/research/ownmesh2b/register.py . <research-data dir> <donor>

Reads the crop (`crop.py`), stage 1's radius frame and distal landmark (`../ownmesh1/out/d<d>_measure.json`) and
the 27 hand bones, radius and ulna of each Andreassen participant (`handlib.load_andreassen`). Writes
<research-data>/ownmesh2b/d<donor>/register.json: per participant and bone, the similarity (s, R, t) that carries
the participant's bone (radius frame, mm) onto the donor (world, RAS mm), and its fit (share of the bone's outer
surface within 1 mm of the donor's bone surface; RMS; overlap with bones already placed).

The rule (constructed; every step is a stated choice):
 1. Start: the participant's radius frame (+x ulnar, +y volar, +z distal) is laid on the donor's ISB radius frame
    (stage 1: X volar, Y proximal, Z radial), so x -> -Z, y -> X, z -> -Y, with the centroid of the participant's
    distal 6 mm of radius on the donor's distal-radius centre.
 2. The radius: similarity ICP of the participant's radius onto the donor's radius surface (gates 5, 3, 2, 1.5 mm),
    from the start scaled by 1.0, 1.15 or 1.3 about the distal centroid and turned about the radius's long axis by
    -40 to 40 deg in 20 deg steps (from scale 1 alone, the fit stays small on the largest donors: 012's radius
    reaches a share of 0.54 at scale 0.98 and 0.83 at 1.24); the best share within 1 mm wins. The scale s found here sizes the hand to begin with.
 3. The distal row with metacarpals 2-5 as one body (their outer surfaces: vertices more than 1.5 mm from any other
    bone of the participant, so joint faces, which a fused donor joint does not show, are left out) onto the donor's
    hand surface, from 105 wrist postures (flexion -45 to 45 deg, deviation -30 to 30 deg, in 15 deg steps, and
    turns of -20, 0 and 20 deg about the radius's long axis, about the capitate's proximal pole), rigid then similarity (scale within 0.85-1.2 s); the best share within 1 mm wins.
    Then the proximal row as one body, from that pose and from the radius's, turned 0, 15 or 30 deg about the
    lunate's centroid in 8 directions (scale within 0.9-1.1 of the distal body's).
 4. Each carpal alone, rigid, largest first, from its body's pose turned 0, 8 or 16 deg about its centroid in 8
    directions (gates 2.5, 1.5 mm); the score is the share within 1 mm less twice the share of its inside lying in
    carpals already placed.
 5. Each metacarpal, similarity (scale within 0.85-1.2 of the distal body's), from the distal body's pose turned
    about the bone's base by 0-20 deg (the thumb's 0-60 deg) in 8 directions; each ray's phalanges in turn the same
    way about the head of the bone before (0-100 deg, scale within 0.8-1.25 of that bone's), with the same score.
"""
import json
import os
import sys
import time

import numpy as np
from scipy.spatial import cKDTree

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import handlib as H  # noqa: E402

PARTICIPANTS = ("1", "2", "3")
OUTER_MM = 1.5
FE = (-45, -30, -15, 0, 15, 30, 45)
RUD = (-30, -15, 0, 15, 30)
RADIUS_ROLL = (-40, -20, 0, 20, 40)
RADIUS_SCALE = (1.0, 1.15, 1.3)
BLOCK_ROLL = (-20, 0, 20)
DISTAL_BLOCK = ["Trapezium", "Trapezoid", "Capitate", "Hamate", "Mc2", "Mc3", "Mc4", "Mc5"]
PROXIMAL_ROW = ["Scaphoid", "Lunate", "Triquetrum", "Pisiform"]


def frame_start(meas, Vrad):
    F = np.asarray(meas["isb_frames"]["radius"], float)
    X, Y, Z = F[:3, 0], F[:3, 1], F[:3, 2]
    R0 = np.column_stack([-Z, X, -Y])
    tip = Vrad[Vrad[:, 2] > Vrad[:, 2].max() - 6.0].mean(0)
    o = np.asarray(meas["landmarks_world"]["radius_distal_centre"], float)
    return 1.0, R0, o - R0 @ tip


def long_axis(V, toward):
    c = V.mean(0)
    w, U = np.linalg.eigh(np.cov((V - c).T))
    a = U[:, 2]
    return a if a @ (toward - c) > 0 else -a


def perp_basis(a):
    b1 = np.cross(a, [1.0, 0, 0])
    if np.linalg.norm(b1) < 0.3:
        b1 = np.cross(a, [0, 1.0, 0])
    b1 /= np.linalg.norm(b1)
    return b1, np.cross(a, b1)


class Claimed:
    """Donor voxels inside bones already placed (their template insides), to keep bones off each other."""

    def __init__(self, grid):
        self.g = grid
        self.m = np.zeros(grid.shape, bool)

    def share(self, W):
        v, ok = self.g.index(W)
        if not ok.any():
            return 0.0
        v = v[ok]
        return float(self.m[v[:, 0], v[:, 1], v[:, 2]].sum() / len(W))

    def add(self, W):
        v, ok = self.g.index(W)
        v = v[ok]
        self.m[v[:, 0], v[:, 1], v[:, 2]] = True


def register_participant(p, meas, grid, rad_pts, hand_pts):
    bones = H.load_andreassen(p, ["Radius", "Ulna"] + H.HAND)
    allV = {b: V for b, (V, F) in bones.items()}
    trees = {b: cKDTree(V) for b, V in allV.items()}
    outer = {}
    for b in H.HAND:
        V = allV[b]
        near = np.zeros(len(V), bool)
        for o, t in trees.items():
            if o != b:
                d, _ = t.query(V, distance_upper_bound=OUTER_MM)
                near |= np.isfinite(d)
        outer[b] = V[~near]
    inside = {b: H.interior_points(*bones[b], h=0.5, depth_share=0.0, min_depth=0.0)[0] for b in H.HAND}
    rt, ht = cKDTree(rad_pts), cKDTree(hand_pts)
    res = {}
    # 1-2: the radius
    T0 = frame_start(meas, allV["Radius"])
    tip = allV["Radius"][allV["Radius"][:, 2] > allV["Radius"][:, 2].max() - 6.0].mean(0)
    best = None
    for sc in RADIUS_SCALE:
        for roll in RADIUS_ROLL:
            T = H.compose(T0, H.compose((sc, np.eye(3), (1 - sc) * tip), H.about(tip, H.rot([0, 0, 1.0], roll))))
            T, f, r = H.icp(allV["Radius"][::2], rt, rad_pts, T, (5, 3, 2, 1.5), with_scale=True)
            if best is None or f > best[1]:
                best = (T, f, r, (sc, roll))
    Tr, fr, rr, roll = best
    res["Radius"] = dict(T=Tr, share=fr, rms=rr, overlap=0.0, start_scale_roll=list(roll))
    s0 = Tr[0]
    # 3: the distal row with metacarpals 2-5 as one body (the carpometacarpal joints of 2-5 move little), then the
    # proximal row as one body
    pole = allV["Capitate"][np.argmin(allV["Capitate"][:, 2])]

    def block(names, T_from, pivot, rots, sr):
        pts = np.concatenate([outer[b] for b in names])
        best = None
        for tag, Rs in rots:
            T = H.compose(T_from, H.about(pivot, Rs))
            T, _, _ = H.icp(pts, ht, hand_pts, T, (6, 4, 3), iters=6)
            T, f, r = H.icp(pts, ht, hand_pts, T, (2.5, 1.5), with_scale=True, scale_range=sr, iters=6)
            if best is None or f > best[1]:
                best = (T, f, r, tag)
        return best

    rots = [((fe, rud, ro), H.rot([0, 0, 1.0], ro) @ H.rot([1, 0, 0], fe) @ H.rot([0, 1, 0], rud))
            for fe in FE for rud in RUD for ro in BLOCK_ROLL]
    Td, fd, rd, tag = block(DISTAL_BLOCK, Tr, pole, rots, (0.85 * s0, 1.2 * s0))
    res["distal_block"] = dict(T=Td, share=fd, rms=rd, start_fe=tag[0], start_rud=tag[1], start_roll=tag[2])
    sc = Td[0]
    lun = allV["Lunate"].mean(0)
    small = [("0", np.eye(3))] + [(f"{th}/{ph}", H.rot([np.cos(np.radians(ph)), np.sin(np.radians(ph)), 0], th))
                                  for th in (15, 30) for ph in range(0, 360, 45)]
    bp = [block(PROXIMAL_ROW, T0_, lun, small, (0.9 * sc, 1.1 * sc)) for T0_ in (Td, Tr)]
    Tp, fp, rp, tag = max(bp, key=lambda x: x[1])
    res["proximal_block"] = dict(T=Tp, share=fp, rms=rp)
    claimed = Claimed(grid)
    # 4: each carpal alone, rigid, largest first, from its block's pose turned 0-16 deg about its centroid; the score
    # is the share within 1 mm less twice its overlap with the carpals already placed
    for b in sorted(H.CARPALS, key=lambda x: -len(inside[x])):
        Tb = Td if b in DISTAL_BLOCK else Tp
        c = allV[b].mean(0)
        best = None
        for th in (0, 8, 16):
            for ph in (range(0, 360, 45) if th else (0,)):
                ax = np.array([np.cos(np.radians(ph)), np.sin(np.radians(ph)), 0.3])
                T = H.compose(Tb, H.about(c, H.rot(ax, th)))
                T, f, r = H.icp(outer[b], ht, hand_pts, T, (2.5, 1.5), iters=8)
                ov = claimed.share(H.apply(T, inside[b]))
                if best is None or f - 2 * ov > best[0]:
                    best = (f - 2 * ov, T, f, r, ov)
        _, T, f, r, ov = best
        res[b] = dict(T=T, share=f, rms=r, overlap=ov)
        claimed.add(H.apply(T, inside[b]))
    Tc = Td
    # 5: the rays
    for k, chain in H.RAYS.items():
        parent_T = Tc
        for i, b in enumerate(chain):
            V = allV[b]
            if i == 0:
                base = V[np.argsort(V[:, 2])[:max(20, len(V) // 20)]].mean(0)
                pivot = base
                thetas = (0, 15, 30, 45, 60) if k == 1 else (0, 10, 20)
                sr = (0.85 * sc, 1.2 * sc)
            else:
                P = allV[chain[i - 1]]
                ax = long_axis(P, V.mean(0))
                proj = (P - P.mean(0)) @ ax
                pivot = P[proj > proj.max() - 8.0].mean(0)
                thetas = (0, 20, 40, 60, 80, 100)
                sr = (0.8 * parent_T[0], 1.25 * parent_T[0])
            a = long_axis(V, V.mean(0) + (V.mean(0) - pivot))
            b1, b2 = perp_basis(a)
            starts = [np.eye(3)] + [H.rot(np.cos(ph) * b1 + np.sin(ph) * b2, th) for th in thetas if th
                                    for ph in np.radians(np.arange(0, 360, 45))]
            best = None
            for Rs in starts:
                T = H.compose(parent_T, H.about(pivot, Rs))
                T, _, _ = H.icp(outer[b], ht, hand_pts, T, (5, 3), iters=6)
                T, f, r = H.icp(outer[b], ht, hand_pts, T, (2, 1.5), with_scale=True, scale_range=sr, iters=6)
                ov = claimed.share(H.apply(T, inside[b]))
                score = f - 2 * ov
                if best is None or score > best[0]:
                    best = (score, T, f, r, ov)
            _, T, f, r, ov = best
            res[b] = dict(T=T, share=f, rms=r, overlap=ov)
            claimed.add(H.apply(T, inside[b]))
            parent_T = T
    return res


def as_json(T):
    s, R, t = T
    return {"s": round(float(s), 6), "R": np.round(R, 8).tolist(), "t": np.round(t, 5).tolist()}


def main():
    root, D, d = sys.argv[1], sys.argv[2], sys.argv[3]
    t0 = time.time()
    f = np.load(os.path.join(D, "ownmesh2b", f"d{d}", "crop.npz"))
    lab = f["lab"]
    grid = H.Grid(f["offset"], f["affine"], lab.shape)
    with open(os.path.join(root, "tools", "research", "ownmesh1", "out", f"d{d}_measure.json")) as fh:
        meas = json.load(fh)
    rad_pts = grid.world(np.argwhere(H.surface_voxels(lab == 3)))
    hand_pts = grid.world(np.argwhere(H.surface_voxels(lab >= 10)))
    out = {"donor": d, "generated_by": "tools/research/ownmesh2b/register.py", "prior": "andreassen2026data",
           "participants": {}}
    for p in PARTICIPANTS:
        res = register_participant(p, meas, grid, rad_pts, hand_pts)
        out["participants"][p] = {b: dict({k: (round(v, 5) if isinstance(v, float) else v) for k, v in r.items()
                                          if k != "T"}, **as_json(r["T"])) for b, r in res.items()}
        sh = {b: round(r["share"], 2) for b, r in res.items()}
        print(d, "P" + p, "radius s", round(res["Radius"]["T"][0], 3), "distal block",
              round(res["distal_block"]["share"], 2), "start", res["distal_block"]["start_fe"],
              res["distal_block"]["start_rud"], sh, flush=True)
    out["seconds"] = round(time.time() - t0, 1)
    with open(os.path.join(D, "ownmesh2b", f"d{d}", "register.json"), "w") as fh:
        json.dump(out, fh, indent=1, sort_keys=True)
        fh.write("\n")


if __name__ == "__main__":
    main()
