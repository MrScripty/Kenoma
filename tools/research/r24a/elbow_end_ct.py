#!/usr/bin/env python3
"""R24a: the elbow end of the forearm bones, measured alike on MULTIS in vitro CT and on the atlas.

    .tools/opensim-env/bin/python3 -I tools/research/r24a/elbow_end_ct.py <worktree root> <multis data dir> [--write]

numpy is needed (no scipy). The MULTIS slices are untrusted data (CC BY 4.0, `multis-simtk`, `schimmoeller2020`); this
script only reads them as arrays. They were fetched by earlier rounds into the main checkout's git-ignored
`local/research-data/` (`multis-ct/` elbow slabs and labels, joint round 6; `multis-ct-jr11/` every 6th forearm slice,
joint round 11; `multis-ct-jr12/` wrist slabs, joint round 12). Nothing new was downloaded.

For each of MULTIS donors 005-007 (005 M 65 y, 006 M 55 y, 007 F 55 y; `r22a-own-mesh-pipeline.md` section 5) and for
the atlas (BodyParts3D 4.0 FJ3368 humerus, FJ3349 radius, FJ3391 ulna, in the seated pose of
`models/arm/elbow-seated.json`, as `../jr13/forearm_lengths.py` places them) it measures, with one rule (constructed):

  bone surfaces   CT: the boundary voxels of each bone (elbow: joint round 6's labels, 400/400/450 HU, checked here by
                  eye on slices through each bone: the olecranon's and the radial head's cortex are labelled to their
                  tips; wrist: seeds above 550 HU eroded once, every seed, carpals included, grown back by turns inside
                  300 HU; forearm: the bone outlines in every 6th slice, tracked from the elbow); atlas: the meshes
                  sampled 0.5 mm apart (`../jr9/forearm_paths.load_obj`).
  M1              each bone's extent along its own principal axis (the axis from points sampled uniformly along the
                  bone: the CT's slices 3.6 mm apart, the atlas's surface), and the largest chord from its proximal to
                  its distal tenth (the osteometric board's maximum length).
  forearm axis    d, from the radial head's centre (centroid of the radius within 10 mm of its proximal end) to the
                  ulnar head's centre (centroid of the ulna within 12 mm of its distal end), pointing distally.
  flexion axis    the humeral articular surface (humerus within 4 mm of the ulna or radius) fitted by a surface of
                  revolution (`../jr6/measure_notch.py`'s fit). Anterior is square to it and to d, the olecranon behind.
  levels along d  from the radial head's top (the radius's most proximal point): the olecranon tip (the ulna's most
                  proximal point) and the coronoid tip; and, for the atlas only, the ulnar dome and the radius's
                  distal rim (joint round 11's rule) and both styloid tips.
  coronoid tip    about the flexion axis, among ulna points within the humeral surface's axial range and within
                  TIP_REACH (6 mm) of the notch floor's radius, the one furthest round towards anterior (joint round
                  6's bony notch end); joint round 13's rule (the most proximal ulna point in front of the radial
                  head's centre) is printed beside it.
  on the ulna's axis  the olecranon tip and the coronoid tip beyond the radial head's top, along the ulna's own
                  principal axis (the frame of Martin's M1 for the ulna).
  about the axis  the olecranon and coronoid tips' distances from the flexion axis and their angles round it (0 = the
                  forearm's distal direction, + anterior); the radial head top's distance; the axis's level along d
                  (its point nearest the forearm axis); the trochlear groove's least radius; the notch's arc.
  rotation proxy  the angle, square to d, between the flexion axis's lateral direction and the line from the ulnar
                  head's centre to the radius's distal end (0 = the radius lateral of the ulna, as in supination).

**The MULTIS distal ends are not usable for lengths** (checked by eye on coronal and sagittal projections and slices):
in these donors (55-65 y) the distal epiphyses' trabecular bone lies under 300 HU and the thin cortex does not close,
while the radiocarpal joint bridges at the elbow's thresholds. Seeds above 550 HU grown back inside 300 HU keep the
carpus out but lose parts of the epiphyses (005, 006: the radial styloid stands only 1.4-3.6 mm beyond the rim; the
three Andreassen wrists 5.5-8.2 mm). So the M1 lengths, their difference and the distal levels are printed for the
record and flagged `distal_usable: false`; only the ulnar head's centroid (for d; a 4 mm error tilts d by about 1
degree and moves an elbow level by about 0.3 mm) and the bones' principal axes are used from the wrist.

Prints the table; --write also writes `out_elbow_end_ct.json` (the committed numbers that `check_elbow_end.py`, standard
library, re-derives from).
"""
import json
import os
import sys
from pathlib import Path

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
for sub in ("jr6", "jr9"):
    sys.path.insert(0, os.path.join(HERE, "..", sub))
import ctutil  # noqa: E402
import forearm_paths as jr9  # noqa: E402

PZ = 0.6
# donor: px (mm), elbow slab z0, elbow HU (joint round 6), radius labels, wrist crop (x0, x1, y0, y1), elbow crop
DONORS = {
    "005": dict(px=0.333984375, z0=570, hu=400, radius=(2, 3), wrist=(100, 360, 170, 350), elbow=(200, 430, 150, 360),
                meta="M, 65 y, 162.6 cm"),
    "006": dict(px=0.478515625, z0=590, hu=400, radius=(2, 3), wrist=(100, 330, 200, 360), elbow=(190, 430, 170, 390),
                meta="M, 55 y, 177.8 cm"),
    "007": dict(px=0.322265625, z0=560, hu=450, radius=(2, 3), wrist=(80, 340, 220, 380), elbow=(260, 490, 190, 410),
                meta="F, 55 y, 157.5 cm"),
}
TIP_REACH = 6.0
WRIST_HU, WRIST_CORE_HU, WRIST_GROW = 300.0, 550.0, 10
ANT_IMAGE = np.array([0.0, -1.0, 0.0])  # anterior is -y in the MULTIS images (joint round 6, checked by eye)


def unit(v):
    return v / np.linalg.norm(v)


def principal(points):
    c = points.mean(0)
    _, _, vt = np.linalg.svd(points - c, full_matrices=False)
    return c, vt[0]


def boundary(mask):
    return mask & ~ctutil.erode(mask, 1)


def boundary2(mask2):
    return mask2 & ~ctutil.erode(mask2, 1)


# ---------------------------------------------------------------- the flexion axis (joint round 6's fit)
def frame(axis):
    t = np.array([1.0, 0, 0]) if abs(axis[0]) < 0.9 else np.array([0, 1.0, 0])
    e1 = unit(np.cross(axis, t))
    return e1, np.cross(axis, e1)


def outer(P, axis, p, ds=1.0, dth=4.0):
    e1, e2 = frame(axis)
    Q = P - p
    s = Q @ axis
    r = np.hypot(Q @ e1, Q @ e2)
    th = np.degrees(np.arctan2(Q @ e2, Q @ e1))
    key = np.floor(s / ds).astype(np.int64) * 1000 + np.floor((th + 180) / dth).astype(np.int64)
    order = np.lexsort((-r, key))
    first = np.r_[True, key[order][1:] != key[order][:-1]]
    return P[order[first]]


def sor_cost(params, P, x0, e1, e2, pc):
    d = unit(x0 + params[0] * e1 + params[1] * e2)
    p = pc + params[2] * e1 + params[3] * e2
    f1, f2 = frame(d)
    Q = P - p
    s = Q @ d
    r = np.hypot(Q @ f1, Q @ f2)
    k = np.floor(s).astype(np.int64)
    k -= k.min()
    n = np.bincount(k)
    m = np.bincount(k, r) / np.maximum(n, 1)
    return float(np.sqrt(((r - m[k]) ** 2).mean()))


def nelder_mead(f, x0, step, iters=600):
    n = len(x0)
    simplex = [np.array(x0, float)]
    for i in range(n):
        v = np.array(x0, float)
        v[i] += step[i]
        simplex.append(v)
    vals = [f(v) for v in simplex]
    for _ in range(iters):
        order = np.argsort(vals)
        simplex = [simplex[i] for i in order]
        vals = [vals[i] for i in order]
        c = np.mean(simplex[:-1], axis=0)
        xr = c + (c - simplex[-1])
        fr = f(xr)
        if fr < vals[0]:
            xe = c + 2 * (c - simplex[-1])
            fe = f(xe)
            simplex[-1], vals[-1] = (xe, fe) if fe < fr else (xr, fr)
        elif fr < vals[-2]:
            simplex[-1], vals[-1] = xr, fr
        else:
            xc = c + 0.5 * (simplex[-1] - c)
            fc = f(xc)
            if fc < vals[-1]:
                simplex[-1], vals[-1] = xc, fc
            else:
                simplex = [simplex[0] + 0.5 * (v - simplex[0]) for v in simplex]
                vals = [f(v) for v in simplex]
    i = int(np.argmin(vals))
    return simplex[i], vals[i]


def near(P, Q, reach):
    """Points of P within `reach` mm of any point of Q (grid hashing)."""
    g = reach
    keys = {}
    for i, q in enumerate(np.floor(Q / g).astype(np.int64)):
        keys.setdefault(tuple(q), []).append(i)
    cell = np.floor(P / g).astype(np.int64)
    keep = np.zeros(len(P), bool)
    offs = [(a, b, c) for a in (-1, 0, 1) for b in (-1, 0, 1) for c in (-1, 0, 1)]
    for i, c in enumerate(cell):
        for o in offs:
            idx = keys.get((c[0] + o[0], c[1] + o[1], c[2] + o[2]))
            if idx is not None and (((Q[idx] - P[i]) ** 2).sum(1) < reach * reach).any():
                keep[i] = True
                break
    return keep


def flexion_axis(Hc, start):
    pc = Hc.mean(0)
    x0 = unit(start)
    e1, e2 = frame(x0)
    best = None
    for t1 in (-0.3, 0.0, 0.3):
        for t2 in (-0.3, 0.0, 0.3):
            axis = unit(x0 + t1 * e1 + t2 * e2)
            p = pc.copy()
            for _ in range(3):
                Ho = outer(Hc, axis, p)
                ea, eb = frame(axis)
                prm, cost = nelder_mead(lambda v: sor_cost(v, Ho, axis, ea, eb, p), [0, 0, 0, 0], [0.1, 0.1, 3, 3])
                nd = axis + prm[0] * ea + prm[1] * eb
                p = p + prm[2] * ea + prm[3] * eb
                axis = unit(nd)
            if best is None or cost < best[0]:
                best = (cost, axis, p)
    return best


# ---------------------------------------------------------------- one rule for every arm
def max_lengths(P, axis_pts, distal):
    _, a = principal(axis_pts)
    a = a if a @ distal > 0 else -a
    s = P @ a
    ext = float(s.max() - s.min())
    lo, hi = P[s < s.min() + 0.1 * ext], P[s > s.max() - 0.1 * ext]
    best = 0.0
    for i in range(0, len(lo), 400):
        d2 = ((lo[i:i + 400, None, :] - hi[None, :, :]) ** 2).sum(-1)
        best = max(best, float(np.sqrt(d2.max())))
    return ext, best, a


def dome_and_rim(radius, ulna, d, cut=6.0, reach=8.0):
    """Joint round 11's rule (`../jr13/forearm_lengths.py`)."""
    su, sr = ulna @ d, radius @ d
    head = ulna[su > su.max() - 15.0]
    off = head - head.mean(0)
    off = off - np.outer(off @ d, d)
    tip = float((head[np.linalg.norm(off, axis=1) < cut] @ d).max())
    cand = radius[sr > tip - 15.0]
    end = ulna[su > tip - 25.0]
    keep = np.zeros(len(cand), bool)
    for i in range(0, len(cand), 1000):
        d2 = ((cand[i:i + 1000, None, :] - end[None, :, :]) ** 2).sum(-1)
        keep[i:i + 1000] = np.sqrt(d2.min(1)) < reach
    return tip, float((cand[keep] @ d).max())


def measure(name, R, U, H, Raxis, Uaxis, distal, ant, lateral_hint):
    out = {"name": name}
    r_ext, r_chord, a_r = max_lengths(R, Raxis, distal)
    u_ext, u_chord, a_u = max_lengths(U, Uaxis, distal)
    out.update(radius_m1_extent=r_ext, radius_m1_chord=r_chord, ulna_m1_extent=u_ext, ulna_m1_chord=u_chord)
    rs = R @ a_r
    head_c = R[rs < rs.min() + 10.0].mean(0)
    us = U @ a_u
    uhead_c = U[us > us.max() - 12.0].mean(0)
    d = unit(uhead_c - head_c)
    sr, su = R @ d, U @ d
    top = float(sr.min())
    olec_i = int(np.argmin(su))
    # flexion axis (lateral: towards the radius)
    Hn = H[near(H, np.r_[U, R], 4.0)]
    cost, fa, fp = flexion_axis(Hn, lateral_hint)
    if (R.mean(0) - fp) @ fa < 0:
        fa = -fa
    # anterior: square to the forearm and flexion axes, the olecranon tip behind (so no image convention is needed;
    # `ant` only breaks a tie and is reported)
    ant_p = unit(np.cross(fa, d))
    if (U[olec_i] - head_c) @ ant_p > 0:
        ant_p = -ant_p
    out["anterior_vs_image_deg"] = float(np.degrees(np.arccos(np.clip(ant_p @ unit(ant - d * (ant @ d)), -1, 1))))
    # joint round 13's coronoid rule (the most proximal ulna point in front of the radial head's centre), kept for
    # comparison with joint round 15's relation
    centre = R[sr < top + 20.0].mean(0)
    sel = ((U - centre) @ ant_p > 0) & (su < top + 40.0) & (su > su.min() + 10.0)
    front = U[sel]
    jr13_cor = float((front @ d).min()) - top
    # the coronoid tip (constructed, as joint round 6's bony notch ends): about the flexion axis, among ulna points
    # within the humeral articular surface's axial range and within TIP_REACH of the notch floor's radius, the one
    # furthest round towards anterior
    dd = unit(d - (d @ fa) * fa)
    QU = U - fp
    ax_u = QU @ fa
    radial_u = QU - np.outer(ax_u, fa)
    rho = np.linalg.norm(radial_u, axis=1)
    theta = np.degrees(np.arctan2(radial_u @ ant_p, radial_u @ dd))
    ax_h = (Hn - fp) @ fa
    inside = (ax_u > ax_h.min()) & (ax_u < ax_h.max())
    r0 = float(rho[inside].min())
    cand = inside & (rho < r0 + TIP_REACH) & (theta > -175.0) & (theta < 175.0)
    cor_i = int(np.flatnonzero(cand)[np.argmax(theta[cand])])
    notch_olec_i = int(np.flatnonzero(cand)[np.argmin(theta[cand])])
    out["notch_floor_radius"] = r0
    out["coronoid_level_jr13_rule"] = jr13_cor
    tip, rim = dome_and_rim(R, U, d)
    lev = {
        "olecranon_tip": float(su.min()) - top,
        "coronoid_tip": float(U[cor_i] @ d) - top,
        "ulnar_dome": tip - top,
        "radius_rim": rim - top,
        "radial_styloid_tip": float(sr.max()) - top,
        "ulnar_styloid_tip": float(su.max()) - top,
    }
    out["levels_from_radial_head_top"] = lev
    out["axis_lengths"] = {"radius_head_top_to_styloid": lev["radial_styloid_tip"],
                           "ulna_olecranon_to_styloid": lev["ulnar_styloid_tip"] - lev["olecranon_tip"]}
    olec, cor = U[olec_i], U[cor_i]
    out["olecranon_to_coronoid_mm"] = float(np.linalg.norm(olec - cor))
    out["notch_tip_to_tip_mm"] = float(np.linalg.norm(U[notch_olec_i] - cor))
    out["notch_arc_deg"] = float(theta[cor_i] - theta[notch_olec_i])
    out["coronoid_beyond_head_top_on_ulna_axis"] = float((cor - R[int(np.argmin(R @ a_u))]) @ a_u)
    # the olecranon tip along the ulna's own principal axis, beyond the radial head's top along the same axis
    out["olecranon_beyond_head_top_on_ulna_axis"] = float((R @ a_u).min() - (U @ a_u).min())

    def dist_axis(p):  # noqa: E306
        q = p - fp
        return float(np.linalg.norm(q - (q @ fa) * fa))

    def angle_about(p):
        """Angle of p about the flexion axis from the forearm's distal direction, + towards anterior (deg)."""
        q = p - fp
        q = q - (q @ fa) * fa
        dd = unit(d - (d @ fa) * fa)
        return float(np.degrees(np.arctan2(q @ ant_p, q @ dd)))

    out["flexion_axis_rms_mm"] = cost
    out["olecranon_tip_from_flexion_axis"] = dist_axis(olec)
    out["coronoid_tip_from_flexion_axis"] = dist_axis(cor)
    out["olecranon_tip_angle_deg"] = angle_about(olec)
    out["coronoid_tip_angle_deg"] = angle_about(cor)
    out["radial_head_top_from_flexion_axis"] = dist_axis(R[int(np.argmin(sr))])
    # the flexion axis's point nearest the forearm axis line (head_c + t d)
    w0 = fp - head_c
    b = fa @ d
    t_f = ((w0 @ fa) * b - (w0 @ d)) / (1 - b * b)
    pf = fp + t_f * fa
    out["flexion_axis_level"] = float(pf @ d) - top
    out["flexion_axis_to_forearm_axis_deg"] = float(np.degrees(np.arccos(abs(b))))
    # trochlear groove: the surface of revolution's least mean radius along the axis, humerus near the ulna
    Hu = H[near(H, U, 4.0)]
    Ho = outer(Hu, fa, fp)
    e1, e2 = frame(fa)
    Q = Ho - fp
    r = np.hypot(Q @ e1, Q @ e2)
    k = np.floor(Q @ fa).astype(np.int64)
    k -= k.min()
    n = np.bincount(k)
    m = np.bincount(k, r) / np.maximum(n, 1)
    out["trochlear_groove_radius"] = float(m[n >= 8].min())
    # rotation proxy
    rd = R[sr > sr.max() - 15.0].mean(0) - uhead_c
    rd = unit(rd - (rd @ d) * d)
    fl = unit(fa - (fa @ d) * d)
    out["rotation_proxy_deg"] = float(np.degrees(np.arccos(np.clip(rd @ fl, -1, 1))))
    out["counts"] = {"radius": int(len(R)), "ulna": int(len(U)), "humerus_articular": int(len(Hn))}
    return out


# ---------------------------------------------------------------- CT
def ct_donor(D, d, cfg):
    px, z0, hu = cfg["px"], cfg["z0"], cfg["hu"]
    scale = np.array([PZ, px, px])
    lab = np.load(f"{D}/multis-ct/d{d}_labels.npz")
    L, off = lab["labels"], lab["offset"]
    off = off + np.array([z0, 0, 0])
    masks = {"humerus": L == 0, "ulna": L == 1, "radius": np.isin(L, cfg["radius"])}
    surf, grid = {}, {}
    for b, m in masks.items():
        surf[b] = [(np.argwhere(boundary(m)) + off) * scale]
        grid[b] = []
        for zl in range(m.shape[0]):
            if (zl + off[0]) % 6 == 0 and m[zl].any():
                grid[b].append((np.c_[np.full(boundary2(m[zl]).sum(), zl), np.argwhere(boundary2(m[zl]))] + off) * scale)
    # wrist slab: 3-D components
    w = np.load(f"{D}/multis-ct-jr12/d{d}_wrist.npy", mmap_mode="r")
    wz = np.load(f"{D}/multis-ct-jr12/d{d}_wrist.npy.z.npy")
    assert np.all(np.diff(wz) == 1)
    x0, x1, y0, y1 = cfg["wrist"]
    crop = np.asarray(w[:, y0:y1, x0:x1])
    # the radiocarpal and ulnocarpal joints bridge at the elbow's threshold in these donors' osteopenic ends, so the
    # seeds are the bone above WRIST_CORE_HU eroded once (cortex and subchondral plates), and every seed, carpals
    # included, grows back by turns inside the WRIST_HU mask (checked by eye on coronal and sagittal projections)
    mask = crop > WRIST_HU
    core = ctutil.erode(crop > WRIST_CORE_HU, 1)
    labw, cnt = ctutil.label(core)
    top = labw[-3]  # near the most proximal slice (largest z); the erosion empties the edge slice
    ids = [int(k) for k in np.unique(top[top >= 0])]
    ids = sorted(ids, key=lambda k: -cnt[k])[:2]
    ids = ids + [int(k) for k in np.nonzero(cnt > 100)[0] if k not in ids]
    lab2 = np.full(mask.shape, -1, np.int32)
    for i, k in enumerate(ids):
        lab2[labw == k] = i
    for _ in range(WRIST_GROW):
        for i in range(len(ids)):
            grow = ctutil.dilate(lab2 == i, 1) & mask & (lab2 < 0)
            lab2[grow] = i
    woff = np.array([wz[0], y0, x0])
    # name them by tracking the elbow's radius and ulna down the forearm slices
    f6 = np.load(f"{D}/multis-ct-jr11/d{d}_forearm6.npy", mmap_mode="r")
    f6z = np.load(f"{D}/multis-ct-jr11/d{d}_forearm6.npy.z.npy")
    prev = {}
    for b in ("radius", "ulna"):
        m0 = masks[b][0]
        yy, xx = np.nonzero(m0)
        prev[b] = np.array([yy.mean() + off[1], xx.mean() + off[2]])
    ex0, ex1, ey0, ey1 = cfg["elbow"]
    order = [i for i in np.argsort(-f6z) if wz[-1] < f6z[i] < z0]
    for i in order:
        z = int(f6z[i])
        t = (z - wz[-1]) / (z0 - wz[-1])
        cx0, cx1 = int(x0 + t * (ex0 - x0)) - 20, int(x1 + t * (ex1 - x1)) + 20
        cy0, cy1 = int(y0 + t * (ey0 - y0)) - 20, int(y1 + t * (ey1 - y1)) + 20
        sl = np.asarray(f6[i, cy0:cy1, cx0:cx1]) > hu
        # fill the medulla: bone outline = the outer boundary of each filled component
        l2, c2 = ctutil.label(sl)
        cands = []
        for k in np.nonzero(c2 > 15)[0]:
            yy, xx = np.nonzero(l2 == k)
            cands.append((k, np.array([yy.mean() + cy0, xx.mean() + cx0])))
        for b in ("radius", "ulna"):
            if not cands:
                continue
            k, c = min(cands, key=lambda kc: np.linalg.norm(kc[1] - prev[b]))
            if np.linalg.norm(c - prev[b]) * cfg["px"] > 12.0:
                continue
            prev[b] = c
            bd = np.argwhere(boundary2(l2 == k)) + np.array([cy0, cx0])
            grid[b].append(np.c_[np.full(len(bd), z), bd] * scale)
    # the wrist components against the tracked centroids at the slab's top
    cents = []
    for i in range(2):
        yy, xx = np.nonzero(lab2[-3] == i)
        cents.append(np.array([yy.mean() + y0, xx.mean() + x0]))
    which = {}
    for b in ("radius", "ulna"):
        which[b] = int(np.argmin([np.linalg.norm(c - prev[b]) for c in cents]))
    assert which["radius"] != which["ulna"], which
    for b in ("radius", "ulna"):
        m = lab2 == which[b]
        surf[b].append((np.argwhere(boundary(m)) + woff) * scale)
        for zl in range(m.shape[0]):
            if (zl + woff[0]) % 6 == 0 and m[zl].any():
                bd = np.argwhere(boundary2(m[zl]))
                grid[b].append((np.c_[np.full(len(bd), zl), bd] + woff) * scale)
    ext = {b: (int((lab2 == which[b]).nonzero()[0].min() + wz[0])) for b in ("radius", "ulna")}
    R = np.concatenate(surf["radius"])
    U = np.concatenate(surf["ulna"])
    H = surf["humerus"][0]
    Rg, Ug = np.concatenate(grid["radius"]), np.concatenate(grid["ulna"])
    res = measure(f"MULTIS {d}", R, U, H, Rg, Ug, np.array([-1.0, 0, 0]), ANT_IMAGE, np.array([0, 0, 1.0]))
    res["meta"] = cfg["meta"]
    res["distal_usable"] = False
    res["wrist_slab_z"] = [int(wz[0]), int(wz[-1])]
    res["distal_ends_z"] = ext
    res["wrist_components_voxels"] = [int((lab2 == i).sum()) for i in range(2)]
    return res


def atlas(root):
    A = root / jr9.ATLAS
    hum = 1e3 * jr9.load_obj(A / "FJ3368.obj", 0.5e-3)
    rad = 1e3 * jr9.load_obj(A / "FJ3349.obj", 0.5e-3)
    uln = 1e3 * jr9.load_obj(A / "FJ3391.obj", 0.5e-3)
    seat = json.loads((root / "models/arm/elbow-seated.json").read_text())["seating"]
    rot = np.array(seat["ulna"]["rotation"])
    tr = 1e3 * np.array(seat["ulna"]["translation"])
    slide = 1e3 * np.array(seat["radius_slide"])
    U = uln @ rot.T + tr
    R = rad @ rot.T + tr + slide
    distal = -unit(np.array(seat["forearm_axis"]))
    res = measure("atlas (seated)", R, U, hum, R, U, distal, np.array([1.0, 0, 0]), np.array([0, 0, 1.0]))
    res["meta"] = "M, 22 y, 172.8 cm (nagaoka2002)"
    res["distal_usable"] = True
    return res


def main():
    root = Path(sys.argv[1]).resolve()
    D = sys.argv[2]
    rows = [ct_donor(D, d, cfg) for d, cfg in DONORS.items()]
    rows.append(atlas(root))
    keys = ["radius_m1_extent", "radius_m1_chord", "ulna_m1_extent", "ulna_m1_chord"]
    print("arm | meta | radius M1 extent / chord | ulna M1 extent / chord | ulna - radius (extent; chord)")
    for r in rows:
        print(f"{r['name']} | {r['meta']}{'' if r['distal_usable'] else ' (distal ends not usable)'} | {r[keys[0]]:.1f} / {r[keys[1]]:.1f} | "
              f"{r[keys[2]]:.1f} / {r[keys[3]]:.1f} | {r[keys[2]] - r[keys[0]]:.1f}; {r[keys[3]] - r[keys[1]]:.1f}")
    print("\nlevels along the forearm axis from the radial head's top (mm, + distal)")
    names = list(rows[0]["levels_from_radial_head_top"])
    print("arm | " + " | ".join(names))
    for r in rows:
        print(f"{r['name']} | " + " | ".join(f"{r['levels_from_radial_head_top'][k]:+.2f}" for k in names))
    print("\nthe elbow end")
    ek = ["olecranon_to_coronoid_mm", "notch_tip_to_tip_mm", "notch_arc_deg", "notch_floor_radius",
          "coronoid_level_jr13_rule", "coronoid_beyond_head_top_on_ulna_axis", "olecranon_beyond_head_top_on_ulna_axis", "olecranon_tip_from_flexion_axis",
          "coronoid_tip_from_flexion_axis", "olecranon_tip_angle_deg", "coronoid_tip_angle_deg",
          "radial_head_top_from_flexion_axis", "flexion_axis_level", "flexion_axis_to_forearm_axis_deg",
          "flexion_axis_rms_mm", "trochlear_groove_radius", "rotation_proxy_deg", "anterior_vs_image_deg"]
    print("arm | " + " | ".join(ek))
    for r in rows:
        print(f"{r['name']} | " + " | ".join(f"{r[k]:.2f}" for k in ek))
    for r in rows[:3]:
        print(f"{r['name']}: wrist slab z {r['wrist_slab_z']}, distal ends at z {r['distal_ends_z']}, "
              f"components {r['wrist_components_voxels']}, counts {r['counts']}")
    if "--write" in sys.argv:
        with open(os.path.join(HERE, "out_elbow_end_ct.json"), "w") as fh:
            json.dump({"note": "written by elbow_end_ct.py; mm", "arms": rows}, fh, indent=1, sort_keys=True,
                      default=float)
            fh.write("\n")


if __name__ == "__main__":
    main()
