"""Subcutaneous fat and skin by level on MULTIS MRI (R25a).

Usage (numpy only; the data are untrusted, so run with -I):
    python3 -I mri_soft_tissue.py <multis-mri dir> <axis summary csv> <out dir>

<axis summary csv> is tools/research/refit/brachialis_mri_summary.csv (the
elbow's flexion-axis slice per donor, computed by refit/brachialis_mri.py).

Data: MULTIS in vitro donors 005-007 (CC BY 4.0, `multis-simtk`,
`schimmoeller2020`): 3 T axial T1 and fat-saturated T1, 0.469 mm in plane,
3 mm slice pitch (2 mm slices, 1 mm gap), whole arm straight in a neutral
fixture, lying on its back (posterior) side. The `overview` slab is every 5th
slice of the whole arm (15 mm apart); the `elbow` slab is every slice over
135 mm round the joint. Slice index rises towards the shoulder.

Method (all computed here; thresholds as refit/brachialis_mri.py):
1. Tissue modes per donor from the elbow slab: T1 muscle and fat modes; fat
   is T1 above their midpoint (T1 alone: fat is bright, muscle grey, cortex,
   tendon and fluid dark; the FS series is not needed and fails in 007's
   marrow).
2. Overview slices: the arm is the largest connected region of T1 above 0.35
   of the muscle mode, holes filled. Rays every 5 degrees from its centroid,
   sampled every 0.1 mm. On each ray from outside in: the skin surface (first
   arm sample), then the first fat sample within 4 mm of it (the dermis-fat
   boundary; the skin is the distance between, at 0.47 mm pixels a coarse
   value), then the fat run with gaps under CLOSE (0.6 mm) closed (superficial
   fascia, veins), ended
   by muscle, bone, tendon or fascia. The fat thickness is that run's length.
   Areas by the ray sectors: section = sum(r_out^2 dtheta/2), subcutaneous
   fat = sum((r_fat_start^2 - r_fat_end^2) dtheta/2).
3. Levels are mm above the elbow's flexion axis (refit/brachialis_mri.py's
   axis slice; its d007 value rests on a narrow condyle and is less sure).
   Bands: upper arm 60-200 mm above the axis, forearm 40-180 mm below,
   elbow within 20 mm.
4. The elbow's fat pads were also tried here (rays from the humerus into the
   fossae on the elbow slab) and dropped: at 3 mm slices, with marrow as bright
   as fat and gas and signal loss at the joint in these cadaver arms, the runs
   did not delineate the pads (R25a report, section 2). They need contours
   on the whole-arm MRI and CT.

Writes <out>/r25a_mri_overview.csv (per slice), r25a_mri_summary.csv and a
check image per donor at CHECK_LEVEL (fat runs in red, skin in green).
Prints the summary. Exit 0 (a measurement, no printed value to check).
"""
import csv
import math
import os
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "jr6"))
import ctutil  # noqa: E402

PIXEL = 0.46875
PITCH = 3.0
DONORS = ["d005", "d006", "d007"]
# Gaps in the fat run under this are closed: the superficial fascia (0.40-0.53
# mm, `pirri2022`) and small veins, but not the deep fascia (0.60-0.80 mm,
# `pirri2021`) with the partial volume of its two edges. Judgement.
CLOSE = 0.6
CHECK_LEVEL = 120.0  # mm above the axis: the check image's slice


def mode(a, lo, hi):
    h, e = np.histogram(a[(a > lo) & (a < hi)], bins=60)
    i = int(h.argmax())
    return 0.5 * (e[i] + e[i + 1])


def runs(flags):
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


def close_gaps(flags, n):
    f = flags.copy()
    for a, b in runs(~flags):
        if b - a < n and a > 0 and b < len(flags):
            f[a:b] = True
    return f


def bilinear(img, y, x):
    y0 = np.clip(np.floor(y).astype(int), 0, img.shape[0] - 2)
    x0 = np.clip(np.floor(x).astype(int), 0, img.shape[1] - 2)
    fy, fx = y - y0, x - x0
    return (img[y0, x0] * (1 - fy) * (1 - fx) + img[y0 + 1, x0] * fy * (1 - fx)
            + img[y0, x0 + 1] * (1 - fy) * fx + img[y0 + 1, x0 + 1] * fy * fx)


def arm_mask(img, t1m):
    body = img > 0.35 * t1m
    lab, cnt = ctutil.label(body)
    if len(cnt) == 0:
        return None
    arm = lab == int(np.argmax(cnt))
    out, ocnt = ctutil.label(~arm)
    border = set(np.unique(np.concatenate([out[0], out[-1], out[:, 0], out[:, -1]]))) - {-1}
    holes = (out >= 0) & ~np.isin(out, list(border))
    return arm | holes


def overview(donor, directory, axis_z, t1m, mid, out_dir=None):
    t1 = np.load(os.path.join(directory, f"{donor}_T1_overview.npy"), allow_pickle=False).astype(float)
    zs = np.load(os.path.join(directory, f"{donor}_T1_overview.npy.z.npy"), allow_pickle=False)
    rows = []
    step = 0.1
    angles = np.radians(np.arange(0, 360, 5))
    dth = math.radians(5)
    for i in range(len(zs)):
        arm = arm_mask(t1[i], t1m)
        if arm is None or arm.sum() * PIXEL ** 2 < 1500:  # under 15 cm2: hand, shoulder edge
            continue
        yy, xx = np.nonzero(arm)
        cy, cx = yy.mean(), xx.mean()
        r = np.arange(0, 90 / PIXEL, step / PIXEL)
        thick, skin, a_sec, a_fat, marks = [], [], 0.0, 0.0, []
        for th in angles:
            ys, xs = cy + r * math.sin(th), cx + r * math.cos(th)
            inside = (ys >= 0) & (ys < arm.shape[0] - 1) & (xs >= 0) & (xs < arm.shape[1] - 1)
            on = np.zeros(len(r), bool)
            on[inside] = arm[ys[inside].round().astype(int), xs[inside].round().astype(int)]
            if not on.any():
                continue
            k_out = int(np.nonzero(on)[0].max())
            vt = bilinear(t1[i], ys[:k_out + 1], xs[:k_out + 1])[::-1]  # from the surface in
            fat = close_gaps(vt > mid, int(round(CLOSE / step)))
            r_out = k_out * step
            a_sec += 0.5 * dth * r_out ** 2
            idx = np.nonzero(fat[: int(4.0 / step)])[0]
            if len(idx) == 0:
                thick.append(0.0)
                continue
            s0 = int(idx[0])
            e0 = s0
            while e0 < len(fat) and fat[e0]:
                e0 += 1
            t = (e0 - s0) * step
            thick.append(t)
            skin.append(s0 * step)
            r_fs, r_fe = r_out - s0 * step, r_out - e0 * step
            marks.append((th, r_out, r_fs, r_fe))
            a_fat += 0.5 * dth * (r_fs ** 2 - max(r_fe, 0) ** 2)
        thick = np.array(thick)
        level = (int(zs[i]) - axis_z) * PITCH
        if out_dir and abs(level - CHECK_LEVEL) < 7.5:
            p = float(np.percentile(t1[i], 99.5))
            pic = np.stack([ctutil.grey(t1[i], 0, p)] * 3, -1)
            for th, r_out, r_fs, r_fe in marks:
                for rr, col in ((r_out, (0, 255, 0)), (r_fs, (0, 255, 0)), (r_fe, (255, 0, 0))):
                    y, x = int(round(cy + rr / PIXEL * math.sin(th))), int(round(cx + rr / PIXEL * math.cos(th)))
                    pic[y, x] = col
            ctutil.write_png(os.path.join(out_dir, f"{donor}_fat_z{int(zs[i])}.png"),
                             np.repeat(np.repeat(pic, 2, 0), 2, 1))
        rows.append(dict(donor=donor, z=int(zs[i]), above_axis_mm=(int(zs[i]) - axis_z) * PITCH,
                         section_cm2=a_sec / 100, pixel_area_cm2=arm.sum() * PIXEL ** 2 / 100,
                         fat_cm2=a_fat / 100, fat_share=a_fat / a_sec if a_sec else float("nan"),
                         fat_mean_mm=float(thick.mean()), fat_median_mm=float(np.median(thick)),
                         fat_min_mm=float(thick.min()), fat_max_mm=float(thick.max()),
                         skin_median_mm=float(np.median(skin)) if skin else float("nan"),
                         perimeter_cm=float(2 * math.pi * math.sqrt(a_sec / math.pi)) / 10))
    return rows


def main():
    directory, axis_csv, out_dir = sys.argv[1:4]
    os.makedirs(out_dir, exist_ok=True)
    axes = {r["donor"]: float(r["axis_z"]) for r in csv.DictReader(open(axis_csv))}
    ov, summ = [], []
    for donor in DONORS:
        t1e = np.load(os.path.join(directory, f"{donor}_T1_elbow.npy"), allow_pickle=False).astype(float)
        p = np.percentile(t1e, 99.5)
        t1m, t1f = mode(t1e, 0.15 * p, 0.5 * p), mode(t1e, 0.6 * p, p)
        mid = 0.5 * (t1m + t1f)
        rows = overview(donor, directory, axes[donor], t1m, mid, out_dir)
        ov += rows
        ua = [r for r in rows if 60 <= r["above_axis_mm"] <= 200]
        fa = [r for r in rows if -180 <= r["above_axis_mm"] <= -40]
        el = [r for r in rows if -20 <= r["above_axis_mm"] <= 20]
        summ.append(dict(
            donor=donor, axis_z=axes[donor], t1_muscle=t1m, t1_fat=t1f,
            upper_arm_slices=len(ua), upper_arm_fat_mean_mm=np.mean([r["fat_mean_mm"] for r in ua]),
            upper_arm_fat_share=np.mean([r["fat_share"] for r in ua]),
            upper_arm_skin_mm=np.nanmean([r["skin_median_mm"] for r in ua]),
            forearm_slices=len(fa), forearm_fat_mean_mm=np.mean([r["fat_mean_mm"] for r in fa]),
            forearm_fat_share=np.mean([r["fat_share"] for r in fa]),
            forearm_skin_mm=np.nanmean([r["skin_median_mm"] for r in fa]),
            elbow_fat_mean_mm=np.mean([r["fat_mean_mm"] for r in el]) if el else float("nan"),
            elbow_fat_min_mm=min(r["fat_min_mm"] for r in el) if el else float("nan")))
    for name, data in (("r25a_mri_overview.csv", ov), ("r25a_mri_summary.csv", summ)):
        with open(os.path.join(out_dir, name), "w", newline="") as f:
            w = csv.DictWriter(f, fieldnames=list(data[0].keys()))
            w.writeheader()
            for r in data:
                w.writerow({k: (round(float(v), 3) if isinstance(v, (float, np.floating)) else v) for k, v in r.items()})
    for r in ov:
        print(r["donor"], r["z"], f"{r['above_axis_mm']:+.0f}", f"sec {r['section_cm2']:.1f} ({r['pixel_area_cm2']:.1f})",
              f"fat {r['fat_mean_mm']:.1f} med {r['fat_median_mm']:.1f} [{r['fat_min_mm']:.1f}-{r['fat_max_mm']:.1f}]",
              f"share {r['fat_share']:.3f} skin {r['skin_median_mm']:.2f}")
    for s in summ:
        print({k: (round(float(v), 3) if isinstance(v, (float, np.floating)) else v) for k, v in s.items()})


if __name__ == "__main__":
    main()
