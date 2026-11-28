#!/usr/bin/env python3
"""R25b M1(c) and M2: subcutaneous fat along the whole arm and the subfascial area budget by level, nine donors.

Usage:
    MAIN/.tools/seg-env/bin/python -I wholearm.py <main checkout> <out dir> [donor ...]

Data: MULTIS in vitro whole-arm CT, every 8th axial slice (4.8 mm apart; 0.31-0.56 mm pixels; int16 HU), and the
elbow slabs for the elbow level (CC BY 4.0, `multis-simtk`, `schimmoeller2020`; credit "MULTIS on SimTK,
A. Erdemir and colleagues"), read only as arrays. Right arms, fresh-frozen cadavers, straight, lying on the back.

Levels (constructed):
  epicondylar level  from `elbow_frame.py` on the elbow slab (whole-arm slice index = the slab's z).
  humeral head       the humerus is tracked upward slice by slice from 30 mm above the epicondylar level (bone above
                     200 HU, holes filled; the union of the regions whose centroids are within 25 mm of the previous
                     slice's centroid: the osteoporotic head breaks into pieces at 200 HU). The head's
                     top is the last tracked slice + half a step (the scans end in a clamp above the bare head); its
                     radius is half the largest Feret diameter among the tracked head slices (the top 60 mm); the
                     head centre is top - radius (derived, about +-3 mm).
  fraction f         0 at the head centre, 1 at the epicondylar level, along the scanner z (as R14f's atlas levels:
                     the head centre to the epicondyles). f > 1 is distal of the epicondyles. Humerus length L =
                     the z distance / cos(tilt), tilt from the shaft centroids (reported, not used in f).

Per slice (arm section = largest region above -400 HU, holes filled; slices with under 15 cm2 of arm, or above the
epicondylar level where the tracked humerus's centroid is not inside that region (fixture larger than the arm), are
skipped):
  M1c  rays every 2.5 deg from the section centroid, as m1b (fat -190..-30 HU from its start after the dermis to the
       subfascial section S of `fascia.py`; rays re-entering the arm within 30 mm or meeting gas rejected). Mean fat thickness over all valid rays and without
       the lateral 120 deg sector (`_nolat`, the sensor incisions; lateral = the elbow frame's lateral direction).
  M2   the subfascial section S (`fascia.py`: the muscle compartment's envelope, opening 2.0 mm, closing 4.0 mm,
       holes filled, less the outer 1.3 mm skin; its edge stands for the deep fascia). In S: bone (above 200 HU, each region closed
       with a 2.5 mm disk and holes filled, `fascia.bone_solid`: marrow included, screw tracks sealed), muscle (0..100 HU), intermuscular fat (-190..-30 HU), rest (everything else: -30..0 and 100..200 HU
       non-bone, below -190 HU). The bone-sensor plugs (round regions above 100 HU over 60 mm2, filled,
       `implants`) are taken out of S (column `implant_cm2`). The filler share = (intermuscular fat + rest) / S (`filler_share`, the strict upper
       bound: every partial-volume pixel counts). `share_loose` counts the -30..0 and 100..200 HU pixels as muscle
       (filler = fat + gas only, the lower bound). `share_mid` (judged best estimate): fat + gas + half the -30..0 HU
       pixels (fat-muscle partial volume, half fat) + the 100..200 HU pixels not within 1 mm of bone (that rim is
       the cortex's partial volume; the rest is tendon, septa and vessel walls).

Writes <out>/m2_filler_budget.csv (one row per donor and slice: the M1c fat thickness and the M2 areas),
<out>/m2_filler_levels.csv (the R14f levels, nearest slice within 0.6 step, per donor) and m2_humerus_levels.csv. Check images /tmp/r25b-ct/m2_<donor>_<f>.png
(S outlined; bone white, muscle grey, fat yellow, rest red).
"""
import csv
import math
import os
import sys

import numpy as np
from scipy import ndimage as ndi

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import ctio  # noqa: E402
import elbow_frame  # noqa: E402
import fascia  # noqa: E402
from m1b_elbow_profile import ray_fat, angle_of, angdiff  # noqa: E402

ANGLES = np.arange(0, 360, 2.5)
CLOSE = 0.6
LAT_SECTOR = 60.0
R14F_LEVELS = [0.13, 0.25, 0.36, 0.50, 0.63, 0.75, 0.82, 0.90, 0.95, 1.00]
CHECK_F = (0.25, 0.50, 0.75, 0.90)
STEP_MM = 8 * ctio.DZ
TRACK_REACH = 25.0
IMPLANT_MIN_AREA = 60.0  # mm2


def bone_filled(img, arm, px):
    return fascia.bone_solid(img, px, arm)


def track_humerus(a, z, z_epi, px):
    """Return (head_top_z, head_radius_mm, track list of (z, cy, cx, area mm2, feret mm)).

    The humerus at each slice is the union of the bone regions (above 200 HU, closed once, holes filled) whose
    centroids lie within TRACK_REACH of the previous slice's centroid (the osteoporotic head breaks into pieces at
    200 HU). Tracking stops at the first slice with none (the bare head's top; the clamp lies beyond a gap)."""
    i0 = int(np.argmin(np.abs(z - (z_epi + 30 / ctio.DZ))))
    prev = None
    track = []
    for i in range(i0, len(z)):
        img = a[i].astype(np.float32)
        b = ndi.binary_fill_holes(ndi.binary_closing(img > ctio.BONE, iterations=1))
        lab, n = ndi.label(b)
        if n == 0:
            break
        cents = ndi.center_of_mass(b, lab, range(1, n + 1))
        sizes = ndi.sum(b, lab, range(1, n + 1)) * px * px
        if prev is None:
            arm = elbow_frame.arm_mask(img)
            inside = [k for k in range(n) if arm[int(cents[k][0]), int(cents[k][1])]]
            ks = [max(inside, key=lambda k: sizes[k])]
        else:
            ks = [k for k in range(n) if sizes[k] > 5.0
                  and math.hypot((cents[k][0] - prev[0]) * px, (cents[k][1] - prev[1]) * px) < TRACK_REACH]
            if not ks:
                break
        hm = np.isin(lab, [k + 1 for k in ks])
        c = ndi.center_of_mass(hm)
        w, _, _ = elbow_frame.feret(hm, px)
        track.append((int(z[i]), c[0], c[1], hm.sum() * px * px, w))
        prev = c
    top = track[-1][0] + 4  # + half a step (8 slices)
    head = [t for t in track if (top - t[0]) * ctio.DZ <= 60.0]
    radius = max(t[4] for t in head) / 2.0
    return top, radius, track


def implants(img, soft, px):
    """The Optotrak bone-sensor plugs (round plastic posts, a 100-400 HU ring round a dark core, about 12-15 mm
    across, check images): regions of soft-tissue pixels above 100 HU whose filled area is over IMPLANT_MIN_AREA
    and round (4 pi A / P^2 over 0.6). Their filled area is taken out of S (neither tissue nor filler)."""
    hi = soft & (img > ctio.MUSCLE[1])
    lab, n = ndi.label(hi)
    out = np.zeros_like(hi)
    for k, sl in enumerate(ndi.find_objects(lab)):
        if sl is None:
            continue
        m = ndi.binary_fill_holes(lab[sl] == k + 1)
        area = m.sum() * px * px
        if area < IMPLANT_MIN_AREA:
            continue
        per = (m & ~ndi.binary_erosion(m)).sum() * px
        if 4 * math.pi * area / max(per, 1e-9) ** 2 > 0.6:
            out[sl] |= m
    return out


def subfascial(img, px, angles=ANGLES, arm=None):
    """(arm, S, rays, cy, cx) or None: S from `fascia.py`; rays as m1b, their fat layer ending at S."""
    if arm is None:
        arm = elbow_frame.arm_mask(img)
    if arm is None or arm.sum() * px * px < 1500:
        return None
    _, S = fascia.subfascial(img, px, arm)
    yy, xx = np.nonzero(arm)
    cy, cx = yy.mean(), xx.mean()
    rays = [ray_fat(img, arm, cy, cx, th, px, CLOSE, S) for th in angles]
    if sum(1 for r in rays if r is not None and r["valid"]) < len(angles) // 2:
        return None
    return arm, S, rays, cy, cx


def slice_measure(img, px, lat_ang, want_image=None):
    sf = subfascial(img, px)
    if sf is None:
        return None
    arm, S, rays, cy, cx = sf
    good = [(th, r) for th, r in zip(ANGLES, rays) if r is not None and r["valid"]]
    t = np.array([r["t"] for _, r in good])
    tn = np.array([r["t"] for th, r in good if angdiff(th, lat_ang) > LAT_SECTOR])
    bone = bone_filled(img, arm, px) & S
    implant = implants(img, S & ~bone, px)
    S = S & ~implant
    bone &= S
    soft = S & ~bone
    v = img
    musc = soft & (v >= ctio.MUSCLE[0]) & (v <= ctio.MUSCLE[1])
    fat = soft & (v >= ctio.FAT[0]) & (v <= ctio.FAT[1])
    low = soft & (v > ctio.FAT[1]) & (v < ctio.MUSCLE[0])
    high = soft & (v > ctio.MUSCLE[1])
    gas = soft & (v < ctio.FAT[0])
    a = px * px / 100.0
    out = dict(section_cm2=arm.sum() * a, subfascial_cm2=S.sum() * a, implant_cm2=implant.sum() * a,
               bone_cm2=bone.sum() * a,
               muscle_cm2=musc.sum() * a, imfat_cm2=fat.sum() * a, rest_low_cm2=low.sum() * a,
               rest_high_cm2=high.sum() * a, rest_gas_cm2=gas.sum() * a,
               fat_mean_mm=float(t.mean()), fat_mean_nolat_mm=float(tn.mean()) if len(tn) else float("nan"),
               fat_min_mm=float(t.min()), rays_valid=len(good))
    s = max(S.sum(), 1)
    out["filler_share"] = (fat.sum() + low.sum() + high.sum() + gas.sum()) / s
    out["share_loose"] = (fat.sum() + gas.sum()) / s
    rim = ndi.binary_dilation(bone, structure=fascia.disk(1.0 / px))
    high_free = high & ~rim
    out["rest_high_bone_rim_cm2"] = (high & rim).sum() * a
    out["share_mid"] = (fat.sum() + gas.sum() + 0.5 * low.sum() + high_free.sum()) / s
    out["imfat_share"] = fat.sum() / s
    out["muscle_share"] = musc.sum() / s
    out["bone_share"] = bone.sum() / s
    out["subcut_cm2"] = (arm.sum() - S.sum()) * a
    if want_image:
        ys, xs = np.nonzero(arm)
        y0, y1, x0, x1 = max(ys.min() - 8, 0), ys.max() + 8, max(xs.min() - 8, 0), xs.max() + 8
        g = ctio.grey(img, -200, 150)
        pic = np.stack([g] * 3, -1)
        pic[fat] = (230, 200, 0)
        pic[low | high | gas] = (220, 40, 40)
        pic[bone] = (255, 255, 255)
        pic[implant] = (60, 120, 255)
        edge = S & ~ndi.binary_erosion(S)
        pic[edge] = (0, 255, 0)
        crop = pic[y0:y1, x0:x1]
        k = 3 if px > 0.45 else 2
        crop = np.repeat(np.repeat(crop, k, 0), k, 1)
        raw = np.repeat(np.repeat(np.stack([g[y0:y1, x0:x1]] * 3, -1), k, 0), k, 1)
        ctio.write_png(want_image, np.concatenate([raw, crop], 1))
    return out


def main():
    main_dir, out_dir = sys.argv[1:3]
    donors = sys.argv[3:] or ctio.DONORS
    os.makedirs(out_dir, exist_ok=True)
    os.makedirs("/tmp/r25b-ct", exist_ok=True)
    rows, lev_rows, humerus = [], [], []
    for d in donors:
        m, a, z = ctio.whole_arm(main_dir, d)
        px = m["header"]["dx"]
        demo = ctio.demographics(main_dir, d)
        vol, zs = ctio.elbow(main_dir, d)
        f = elbow_frame.frame(vol, px)
        z_epi = int(zs[f["ie"]])
        lat_ang = angle_of(f["lateral"])
        top, radius, track = track_humerus(a, z, z_epi, px)
        z_hc = top - radius / ctio.DZ
        span = (z_hc - z_epi) * ctio.DZ  # mm along z
        sh = np.array([(t[0] * ctio.DZ, t[1] * px, t[2] * px) for t in track
                       if (top - t[0]) * ctio.DZ > 60 and (t[0] - z_epi) * ctio.DZ > 40])
        if len(sh) >= 3:
            c = sh.mean(0)
            _, _, vt = np.linalg.svd(sh - c)
            tilt = math.degrees(math.acos(abs(vt[0][0])))
        else:
            tilt = 0.0
        L = span / math.cos(math.radians(tilt))
        humerus.append(dict(donor=d, z_epicondylar=z_epi, z_head_top=top, head_radius_mm=radius,
                            z_head_centre=z_hc, span_z_mm=span, tilt_deg=tilt, length_mm=L))
        print(f"d{d} {demo['sex']} {demo['age']:.0f}y BMI {demo['bmi']:.1f}: epicondylar z {z_epi}, head top z {top}, "
              f"radius {radius:.1f} mm, head centre-epicondyles {span:.1f} mm along z, tilt {tilt:.1f} deg, "
              f"L {L:.1f} mm")
        done_img = set()
        for i in range(len(z)):
            zi = int(z[i])
            frac = (z_hc - zi) / (z_hc - z_epi)
            if zi > top or frac > 1.0 + 150.0 / span:  # above the head, or beyond 150 mm distal
                continue
            img = a[i].astype(np.float32)
            if zi >= track[0][0]:
                hc = [t for t in track if t[0] == zi]
                if not hc:
                    continue
                arm = elbow_frame.arm_mask(img)
                if not arm[int(hc[0][1]), int(hc[0][2])]:
                    continue
            want = None
            for cf in CHECK_F:
                if abs(frac - cf) < 0.5 * STEP_MM / span and cf not in done_img:
                    want = f"/tmp/r25b-ct/m2_{d}_{cf:.2f}.png"
                    done_img.add(cf)
            r = slice_measure(img, px, lat_ang, want)
            if r is None:
                continue
            r = dict(donor=d, sex=demo["sex"], age=demo["age"], bmi=demo["bmi"], z=zi, f=frac,
                     mm_from_epicondyles=(zi - z_epi) * ctio.DZ, **r)
            rows.append(r)
        dr = [r for r in rows if r["donor"] == d]
        for lv in R14F_LEVELS:
            best = min(dr, key=lambda r: abs(r["f"] - lv))
            if abs(best["f"] - lv) <= 0.6 * STEP_MM / span:
                lev_rows.append(dict(level=lv, **best))
    keys = list(rows[0].keys())

    def fmt(v):
        if isinstance(v, (float, np.floating)):
            return "" if math.isnan(v) else round(float(v), 4)
        return v
    for name, data, ks in (("m2_filler_budget.csv", rows, keys), ("m2_filler_levels.csv", lev_rows, ["level"] + keys),
                           ("m2_humerus_levels.csv", humerus, list(humerus[0].keys()))):
        with open(os.path.join(out_dir, name), "w", newline="") as fh:
            w = csv.DictWriter(fh, fieldnames=ks)
            w.writeheader()
            for r in data:
                w.writerow({k: fmt(r[k]) for k in ks})
    print("level  " + "  ".join(f"d{d}" for d in donors) + "   (filler share strict/mid/loose; subcut fat mean nolat mm)")
    for lv in R14F_LEVELS:
        cells = []
        for d in donors:
            r = [x for x in lev_rows if x["donor"] == d and x["level"] == lv]
            cells.append(f"{r[0]['filler_share']:.3f}/{r[0]['share_mid']:.3f}/{r[0]['share_loose']:.3f}/"
                         f"{r[0]['fat_mean_nolat_mm']:.1f}"
                         if r else "-")
        print(f"{lv:.2f}  " + "  ".join(cells))


if __name__ == "__main__":
    main()
