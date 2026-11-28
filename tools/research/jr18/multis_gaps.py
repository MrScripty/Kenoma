#!/usr/bin/env python3
"""Joint round 18, decision 1: the bone-to-bone joint spaces of the nine MULTIS cadaver arms' CT, for the
segmentation-bias test (numpy).

    .tools/opensim-env/bin/python3 -I tools/research/jr18/multis_gaps.py <research-data> [DONOR ...]

The data are the MULTIS in vitro CT (CC BY 4.0, `multis-simtk`, `schimmoeller2020`; 0.31 x 0.31 x 0.60 mm voxels),
untrusted, only read as arrays, in the git-ignored `local/research-data/` (R24b's slabs and its cached watershed
regions, `../r24b/donors.py`). For four joints, the distal radio-ulnar (radius against ulna), the radiocarpal (radius
against the carpal bones beyond it), the humeroulnar and the humeroradial, it reads the space between the two bones
along intensity profiles, not on the labels' voxels:

  for every boundary voxel of the first bone within 3 mm of the second, the segment from it to the second bone's
  nearest boundary voxel, extended 1 mm at both ends, is sampled every 0.05 mm by trilinear interpolation of the CT;
  the space is the distance between where the intensity falls below a threshold leaving the first bone and where it
  rises above it reaching the second (0 where it never falls below). Thresholds: 200, 300 and 400 HU, and each
  profile's own half-maximum, half way between the lower of its two bone peaks and its minimum (the edge of a blurred
  step; the reading least biased by the threshold, judgement).

Printed per donor and joint: the least space and the 5th and 25th percentiles over the profiles that read under
3 mm. The joints whose cartilage is measured (the radiocarpal, the elbow's two) test how far a CT surface reads the
space below the cartilage between the bones; the distal radio-ulnar joint is read the same way.
"""
import os
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "r24b"))
sys.path.insert(0, os.path.join(HERE, "..", "jr6"))
import boneseg  # noqa: E402
import ctutil  # noqa: E402
import donors  # noqa: E402

THRESHOLDS = (200.0, 300.0, 400.0)
REACH_MM = 3.0
STEP_MM = 0.05
EXTEND_MM = 1.0


def boundary(mask):
    return np.argwhere(mask & ~ctutil.erode(mask, 1))


def trilinear(img, P):
    """img (z, y, x) at fractional voxel positions P (n x 3); outside reads -1000."""
    z, y, x = P[:, 0], P[:, 1], P[:, 2]
    z0, y0, x0 = np.floor(z).astype(int), np.floor(y).astype(int), np.floor(x).astype(int)
    out = np.zeros(len(P))
    ok = (z0 >= 0) & (y0 >= 0) & (x0 >= 0) & (z0 < img.shape[0] - 1) & (y0 < img.shape[1] - 1) & (x0 < img.shape[2] - 1)
    fz, fy, fx = z - z0, y - y0, x - x0
    for dz in (0, 1):
        for dy in (0, 1):
            for dx in (0, 1):
                w = (fz if dz else 1 - fz) * (fy if dy else 1 - fy) * (fx if dx else 1 - fx)
                zz, yy, xx = np.clip(z0 + dz, 0, img.shape[0] - 1), np.clip(y0 + dy, 0, img.shape[1] - 1), \
                    np.clip(x0 + dx, 0, img.shape[2] - 1)
                out += w * img[zz, yy, xx]
    return np.where(ok, out, -1000.0)


def nearest(P, Q, chunk=1000):
    idx = np.empty(len(P), dtype=int)
    dist = np.empty(len(P))
    for i in range(0, len(P), chunk):
        d2 = ((P[i:i + chunk, None, :] - Q[None, :, :]) ** 2).sum(-1)
        j = d2.argmin(1)
        idx[i:i + chunk] = j
        dist[i:i + chunk] = np.sqrt(d2[np.arange(len(j)), j])
    return idx, dist


def spaces(img, a, b, spacing):
    """Profile spaces (rows: profiles; columns: THRESHOLDS then the half-maximum), mm, between masks a and b."""
    A, B = boundary(a), boundary(b)
    Am, Bm = A * spacing, B * spacing
    lo, hi = Bm.min(0) - REACH_MM - 1, Bm.max(0) + REACH_MM + 1
    A, Am = A[np.all((Am > lo) & (Am < hi), axis=1)], Am[np.all((Am > lo) & (Am < hi), axis=1)]
    if len(A) == 0:
        return np.zeros((0, len(THRESHOLDS) + 1))
    j, d = nearest(Am, Bm)
    keep = d < REACH_MM + 1.0
    Am, Bm_, d = Am[keep], Bm[j[keep]], d[keep]
    rows = []
    for p, q, dist in zip(Am, Bm_, d):
        u = (q - p) / max(dist, 1e-9)
        t = np.arange(-EXTEND_MM, dist + EXTEND_MM + 1e-9, STEP_MM)
        pts = p + np.outer(t, u)
        I = trilinear(img, pts / spacing)
        # the profile's minimum between the two voxels (the joint space); peaks on each side up to it
        inner = (t >= 0) & (t <= dist)
        k = np.nonzero(inner)[0]
        if len(k) == 0:  # the two bones' voxels touch: no space between them is resolved
            rows.append([0.0] * (len(THRESHOLDS) + 1))
            continue
        m = k[np.argmin(I[k])]
        left, right = I[:m + 1].max(), I[m:].max()
        out = []
        for T in list(THRESHOLDS) + [0.5 * (min(left, right) + I[m])]:
            if I[m] >= T:
                out.append(0.0)
                continue
            # leaving the first bone: the last sample at or above T before m; reaching the second: the first after
            above_l = np.nonzero(I[:m] >= T)[0]
            above_r = np.nonzero(I[m:] >= T)[0]
            if len(above_l) == 0 or len(above_r) == 0:
                out.append(np.nan)
                continue
            i0 = above_l[-1]
            i1 = m + above_r[0]
            # sub-sample crossings
            t0 = t[i0] + STEP_MM * (I[i0] - T) / max(I[i0] - I[i0 + 1], 1e-9)
            t1 = t[i1 - 1] + STEP_MM * (T - I[i1 - 1]) / max(I[i1] - I[i1 - 1], 1e-9)
            out.append(t1 - t0)
        rows.append(out)
    return np.array(rows)


def wrist(D, d, der):
    lab, off, crop, pas = donors.regions(D, d, "wrist", der)
    sh = boneseg.anchors_in(lab, -1, 2)
    masks, _ = boneseg.bones(crop, lab, pas, [sh], boneseg.MERGE, split={0: (lab.shape[0] - 1, -1)})
    # the radius's distal end is the wider: the larger of the two in the slab
    rad = max(sh, key=lambda a: masks[a].sum())
    uln = [a for a in sh if a != rad][0]
    rest = (lab >= 0) & ~masks[rad] & ~masks[uln]
    # the carpus: the pieces of the rest beyond the radius's distal end (slab z rises proximally) of at least
    # 300 voxels
    pieces, cnt = ctutil.label(rest)
    zr = np.nonzero(masks[rad].any(axis=(1, 2)))[0].min()
    carpus = np.zeros_like(rest)
    for k in np.nonzero(cnt >= 300)[0]:
        piece = pieces == k
        if np.nonzero(piece.any(axis=(1, 2)))[0].min() < zr + 5:
            carpus |= piece
    carpus = boneseg.fill(carpus)
    return crop, {"radius": masks[rad], "ulna": masks[uln], "carpus": carpus}


def main():
    D = sys.argv[1]
    which = sys.argv[2:] or list(donors.DONORS)
    der = os.path.join(D, "r24b-derived")
    names = [f"{int(T)} HU" for T in THRESHOLDS] + ["half-max"]
    print("donor | joint | profiles | least / 5th / 25th percentile space (mm) at " + ", ".join(names))
    summary = {}
    for d in which:
        m = donors.meta(D, d)
        spacing = np.array([donors.PZ, m["px"], m["px"]])
        crop, w = wrist(D, d, der)
        em, eoff, _, _ = donors.elbow_bones(D, d, der)
        ecrop = donors.regions(D, d, "elbow", der)[2]
        for joint, img, a, b in (("distal radio-ulnar", crop, w["radius"], w["ulna"]),
                                 ("radiocarpal", crop, w["radius"], w["carpus"]),
                                 ("humeroulnar", ecrop, em["humerus"], em["ulna"]),
                                 ("humeroradial", ecrop, em["humerus"], em["radius"])):
            S = spaces(img, a, b, spacing)
            cells = []
            for k in range(S.shape[1]):
                s = S[:, k]
                s = s[np.isfinite(s) & (s < REACH_MM)]
                if len(s) == 0:
                    cells.append("-")
                    continue
                cells.append(f"{s.min():.2f} / {np.percentile(s, 5):.2f} / {np.percentile(s, 25):.2f}")
                summary.setdefault((joint, names[k]), []).append((s.min(), np.percentile(s, 5),
                                                                   np.percentile(s, 25)))
            print(f"{d} ({m['text']}) | {joint} | {len(S)} | " + " | ".join(cells), flush=True)
    print("\nMean over the donors (SD), least / 5th / 25th percentile, mm:")
    for (joint, name), r in summary.items():
        r = np.array(r)
        print(f"{joint} | {name} | n {len(r)} | " + " / ".join(
            f"{r[:, k].mean():.2f} ({r[:, k].std(ddof=1) if len(r) > 1 else 0:.2f})" for k in range(3)))


if __name__ == "__main__":
    main()
