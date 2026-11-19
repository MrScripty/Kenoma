"""Brachialis thickness in front of the humerus at the elbow's joint line, MULTIS MRI.

Usage (numpy only; the data are untrusted, so run with -I):
    python3 -I brachialis_mri.py <multis-mri dir> <out dir>

Input: the elbow slabs <donor>_T1_elbow.npy and <donor>_FS_elbow.npy (with their
.z.npy slice lists) of MULTIS in vitro donors 005-007 (CC BY 4.0, `multis-simtk`,
`schimmoeller2020`): 3 T axial T1 and fat-saturated T1, 0.469 mm in plane,
3 mm slice pitch, whole arm straight in a neutral fixture. Arrays are
(slice, row, column); the slice index rises towards the shoulder.

Method (all computed here):
1. Tissue modes per donor: T1 muscle and fat modes, FS muscle mode
   (histogram peaks).
2. Marrow (and fat) = T1 above the muscle-fat midpoint and FS below 0.55 of
   the FS muscle mode; eroded one pixel in plane; 3-D 6-connected labels. The
   humerus is the component that reaches the slab's most proximal slice and
   holds the most interior marrow there; the olecranon and radius are separate
   components (dark cortex and cartilage part them).
3. In each slice, the humerus's cross-section gives its mediolateral (major)
   and anteroposterior (minor) directions; anterior is away from the ulna.
4. Joint line: the flexion axis runs through the centres of the trochlea and
   capitulum. The condyle's anteroposterior depth is greatest at that level
   (the supracondylar region above is thinned by the coronoid and olecranon
   fossae, the condyle below is a cap). The axis level is the vertex of a
   parabola fitted to the depth over the three slices round the deepest
   condylar slice; the axis point in plane is the middle of the marrow's
   anteroposterior extent there.
5. Rays from the axis line forward (anterior), at mediolateral offsets over the
   middle half of the condyle's width, every 1 mm, sampled every 0.1 mm
   (bilinear): leave the marrow, cross cortex, cartilage and capsule, then
   the first run of muscle (T1 between 0.6 of the muscle mode and the
   muscle-fat midpoint, FS between 0.6 and 1.45 of its muscle mode) of at
   least 2 mm, ended by a non-muscle run of at least 1 mm (fat, tendon or
   vessel). Brachialis is the muscle on the capsule at this level (it inserts
   on the coronoid process below it); the biceps tendon and the vessels lie
   in front of it in fat.
6. Reported per donor at the axis level (interpolated between the two
   nearest slices) and at each slice: bone front (outer edge of the dark
   cortex, from the axis), the gap to the muscle (cartilage, capsule), the
   muscle's thickness, and the depth of its middle from the axis.

Writes <out>/brachialis_mri_slices.csv, brachialis_mri_summary.csv and a check
image per donor (<donor>_axis.png: T1 at the axis level, rays in colour).
"""
import csv
import os
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "jr6"))
import ctutil  # noqa: E402

PIXEL = 0.46875  # mm, in plane (NIfTI pixdim)
PITCH = 3.0  # mm, slice to slice (2 mm slices, 1 mm gap; schimmoeller2020)
GAP = float(os.environ.get("GAP_MM", "0.5"))  # mm; see the ray rule
DONORS = ["d005", "d006", "d007"]
# The humerus's shaft marrow in each slab's top slice (row, column), picked
# by eye on the check images (judgement).
SEEDS = {"d005": (273, 304), "d006": (265, 339), "d007": (269, 316)}


def mode(a, lo, hi):
    h, e = np.histogram(a[(a > lo) & (a < hi)], bins=60)
    i = int(h.argmax())
    return 0.5 * (e[i] + e[i + 1])


def erode2d(m):
    out = m.copy()
    for ax in (1, 2):
        for s in (1, -1):
            out &= ctutil.shift(m, ax, s, False)
    return out


def bilinear(img, y, x):
    y0 = np.clip(np.floor(y).astype(int), 0, img.shape[0] - 2)
    x0 = np.clip(np.floor(x).astype(int), 0, img.shape[1] - 2)
    fy, fx = y - y0, x - x0
    return (img[y0, x0] * (1 - fy) * (1 - fx) + img[y0 + 1, x0] * fy * (1 - fx)
            + img[y0, x0 + 1] * (1 - fy) * fx + img[y0 + 1, x0 + 1] * fy * fx)


def runs(flags):
    """(start, end) index pairs of True runs."""
    out, start = [], None
    for i, f in enumerate(flags):
        if f and start is None:
            start = i
        if not f and start is not None:
            out.append((start, i))
            start = None
    if start is not None:
        out.append((start, len(flags)))
    return out


def measure(donor, directory, out_dir):
    t1 = np.load(os.path.join(directory, f"{donor}_T1_elbow.npy"), allow_pickle=False).astype(float)
    fs = np.load(os.path.join(directory, f"{donor}_FS_elbow.npy"), allow_pickle=False).astype(float)
    zs = np.load(os.path.join(directory, f"{donor}_T1_elbow.npy.z.npy"), allow_pickle=False)
    p = np.percentile(t1, 99.5)
    t1m, t1f = mode(t1, 0.15 * p, 0.5 * p), mode(t1, 0.6 * p, p)
    pf = np.percentile(fs, 99.5)
    fsm = mode(fs, 0.4 * pf, pf)
    mid = 0.5 * (t1m + t1f)
    top = len(zs) - 1
    arm = t1[top] > 0.3 * t1m
    rows, cols = np.nonzero(arm)
    cy, cx = rows.mean(), cols.mean()
    # Marrow: bright in T1 and, where the fat saturation works, dark in FS.
    # Donor 007's shaft marrow keeps 0.6-1.1 of the muscle's FS signal, so
    # if the first rule finds no humerus over 10 slices long, T1 alone is
    # used (the dark cortex parts marrow from the fat outside), eroded more.
    rules = [("T1 and FS", (t1 > mid) & (fs < 0.55 * fsm), 1),
             ("T1 only", t1 > mid, 1), ("T1 only", t1 > mid, 2)]
    for rule, mask, erosions in rules:
        marrow = mask
        for _ in range(erosions):
            marrow = erode2d(marrow)
        lab, cnt = ctutil.label(marrow)
        # The humerus: the label at the shaft's marrow in the slab's top
        # slice (SEEDS, picked on the check images): of the labels within
        # 4 mm of it, the one that runs through the most slices.
        sy, sx = SEEDS[donor]
        yy, xx = np.nonzero(lab[top] >= 0)
        near = np.hypot(yy - sy, xx - sx) * PIXEL < 4
        humerus, longest = -1, 0
        for k in np.unique(lab[top][yy[near], xx[near]]):
            length = len(np.unique(np.nonzero(lab == k)[0]))
            if length > longest:
                humerus, longest = int(k), length
        if longest >= 10:
            break
    marrow_rule = f"{rule}, eroded {erosions} px"
    hum = lab == humerus
    others = (lab >= 0) & ~hum & (cnt[np.maximum(lab, 0)] > 2000)
    slices = []
    for i in range(len(zs)):
        yy, xx = np.nonzero(hum[i])
        if len(yy) < 30:
            continue
        P = np.stack([yy, xx], 1).astype(float)
        c = P.mean(0)
        w, V = np.linalg.eigh(np.cov((P - c).T))
        major, minor = V[:, 1], V[:, 0]
        # anterior: away from the ulna (the largest other component nearby)
        oy, ox = np.nonzero(others[i])
        if len(oy):
            near = np.hypot(oy - c[0], ox - c[1]) < 60 / PIXEL
            if near.any():
                away = c - np.array([oy[near].mean(), ox[near].mean()])
                if away @ minor < 0:
                    minor = -minor
        s_minor = (P - c) @ minor
        s_major = (P - c) @ major
        slices.append(dict(i=i, z=int(zs[i]), c=c, major=major, minor=minor,
                           depth=(s_minor.max() - s_minor.min() + 1) * PIXEL,
                           width=(s_major.max() - s_major.min() + 1) * PIXEL,
                           front=s_minor.max(), back=s_minor.min(),
                           lo=s_major.min(), hi=s_major.max()))
    # the condyle: the distal slices whose width exceeds 1.5 of the shaft's
    shaft = np.median([s["width"] for s in slices[-5:]])
    if os.environ.get("DEBUG"):
        print(donor, "humerus label", humerus, [(s["z"], round(s["width"], 1), round(s["depth"], 1)) for s in slices])
    condyle = [s for s in slices if s["width"] > 1.5 * shaft]
    deepest = max(condyle, key=lambda s: s["depth"])
    k = slices.index(deepest)
    near = slices[max(k - 1, 0):k + 2]
    if len(near) == 3:
        d = [s["depth"] for s in near]
        denom = d[0] - 2 * d[1] + d[2]
        offset = 0.5 * (d[0] - d[2]) / denom if denom != 0 else 0.0
    else:
        offset = 0.0
    offset = float(np.clip(offset, -0.5, 0.5))
    axis_index = deepest["i"] + offset
    results = []
    for s in slices:
        img_t, img_f = t1[s["i"]], fs[s["i"]]
        # the axis point in plane: the middle of the marrow's front-back extent
        axis_pt = s["c"] + s["minor"] * 0.5 * (s["front"] + s["back"])
        span = 0.25 * (s["hi"] - s["lo"])
        mid_major = 0.5 * (s["hi"] + s["lo"])
        per_ray = []
        for u in np.arange(-span, span + 1e-9, 1.0 / PIXEL):
            o = axis_pt + s["major"] * (mid_major + u)
            r = np.arange(0, 40 / PIXEL, 0.1 / PIXEL)
            ys, xs = o[0] + r * s["minor"][0], o[1] + r * s["minor"][1]
            vt, vf = bilinear(img_t, ys, xs), bilinear(img_f, ys, xs)
            bone = (vt > mid) & (vf < 0.55 * fsm) if rule == "T1 and FS" else vt > mid
            idx = np.nonzero(bone)[0]
            if len(idx) == 0:
                continue
            # leave the marrow: the last marrow sample of the first marrow run
            first = runs(bone)[0]
            leave = first[1]
            # the outer edge of the cortex: the end of the dark run after it
            dark = (vt < 0.6 * t1m) & (vf < 0.6 * fsm)
            cortex_end = leave
            for a, b in runs(dark):
                if a <= leave + int(0.5 / (0.1)) and b > leave:
                    cortex_end = b
                    break
            muscle = ((vt > 0.6 * t1m) & (vt < mid) & (vf > 0.6 * fsm) & (vf < 1.45 * fsm))
            # close gaps under GAP mm (noise); a fascia between two muscles is
            # about 0.5 mm and dark, so a wider gap ends the run
            m = muscle.copy()
            for a, b in runs(~muscle):
                if b - a < round(GAP / 0.1) and a > 0:
                    m[a:b] = True
            found = None
            for a, b in runs(m):
                if a >= cortex_end and b - a >= 20:
                    found = (a, b)
                    break
            if found is None:
                continue
            step = 0.1
            per_ray.append((cortex_end * step, found[0] * step, found[1] * step))
        if not per_ray:
            continue
        arr = np.array(per_ray)
        # distances along the ray are from the axis point (mm)
        bone_front = np.median(arr[:, 0])
        start = np.median(arr[:, 1])
        end = np.median(arr[:, 2])
        results.append(dict(donor=donor, z=s["z"], index=s["i"],
                            above_axis_mm=(s["i"] - axis_index) * PITCH,
                            condyle_width_mm=s["width"], condyle_depth_mm=s["depth"],
                            bone_front_mm=bone_front, muscle_start_mm=start,
                            muscle_end_mm=end, thickness_mm=end - start,
                            gap_mm=start - bone_front, middle_mm=0.5 * (start + end),
                            rays=len(per_ray)))
        if s is deepest:
            pic = np.stack([ctutil.grey(img_t, 0, p)] * 3, -1)
            for (b0, a, b), u in zip(per_ray, np.arange(len(per_ray))):
                pass
            for u in np.arange(-span, span + 1e-9, 1.0 / PIXEL):
                o = axis_pt + s["major"] * (mid_major + u)
                for rr, col in ((bone_front, (0, 0, 255)), (start, (0, 255, 0)), (end, (255, 0, 0))):
                    q = o + s["minor"] * rr / PIXEL
                    pic[int(round(q[0])), int(round(q[1]))] = col
            a = axis_pt
            pic[int(a[0]) - 1:int(a[0]) + 2, int(a[1]) - 1:int(a[1]) + 2] = (255, 255, 0)
            yy, xx = np.nonzero(arm | (t1[s["i"]] > 0.3 * t1m))
            crop = pic[max(yy.min() - 5, 0):yy.max() + 5, max(xx.min() - 5, 0):xx.max() + 5]
            crop = np.repeat(np.repeat(crop, 2, 0), 2, 1)
            ctutil.write_png(os.path.join(out_dir, f"{donor}_axis.png"), crop)
    # at the axis level: interpolate between the two nearest slices
    by_index = {r["index"]: r for r in results}
    lo_i = int(np.floor(axis_index))
    hi_i = lo_i + 1
    w = axis_index - lo_i
    keys = ["bone_front_mm", "muscle_start_mm", "muscle_end_mm", "thickness_mm", "gap_mm", "middle_mm"]
    at_axis = {}
    for key in keys:
        if lo_i in by_index and hi_i in by_index:
            at_axis[key] = (1 - w) * by_index[lo_i][key] + w * by_index[hi_i][key]
        else:
            at_axis[key] = by_index[deepest["i"]][key]
    summary = dict(donor=donor, marrow_rule=marrow_rule, axis_z=float(zs[0]) + axis_index, condyle_width_mm=deepest["width"],
                   condyle_depth_mm=deepest["depth"], t1_muscle=t1m, t1_fat=t1f, fs_muscle=fsm,
                   **at_axis)
    return results, summary


def main():
    directory, out_dir = sys.argv[1], sys.argv[2]
    os.makedirs(out_dir, exist_ok=True)
    every, summaries = [], []
    for donor in DONORS:
        rows, summary = measure(donor, directory, out_dir)
        every += rows
        summaries.append(summary)
    with open(os.path.join(out_dir, "brachialis_mri_slices.csv"), "w", newline="") as f:
        w = csv.DictWriter(f, fieldnames=list(every[0].keys()))
        w.writeheader()
        for r in every:
            w.writerow({k: (round(v, 2) if isinstance(v, float) else v) for k, v in r.items()})
    with open(os.path.join(out_dir, "brachialis_mri_summary.csv"), "w", newline="") as f:
        w = csv.DictWriter(f, fieldnames=list(summaries[0].keys()))
        w.writeheader()
        for r in summaries:
            w.writerow({k: (round(v, 2) if isinstance(v, float) else v) for k, v in r.items()})
    for r in every:
        print(r["donor"], r["z"], f"{r['above_axis_mm']:+.1f}", f"w {r['condyle_width_mm']:.1f} d {r['condyle_depth_mm']:.1f}",
              f"bone {r['bone_front_mm']:.1f} start {r['muscle_start_mm']:.1f} end {r['muscle_end_mm']:.1f}"
              f" t {r['thickness_mm']:.1f} mid {r['middle_mm']:.1f} rays {r['rays']}")
    for s in summaries:
        print({k: (round(v, 2) if isinstance(v, float) else v) for k, v in s.items()})
    t = [s["thickness_mm"] for s in summaries]
    m = [s["middle_mm"] for s in summaries]
    g = [s["gap_mm"] for s in summaries]
    print(f"thickness mean {np.mean(t):.2f} SD {np.std(t, ddof=1):.2f}; gap mean {np.mean(g):.2f}; "
          f"middle from axis mean {np.mean(m):.2f} SD {np.std(m, ddof=1):.2f}")


if __name__ == "__main__":
    main()
