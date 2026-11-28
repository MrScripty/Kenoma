#!/usr/bin/env python3
"""R25b M1(b): the subcutaneous fat profile across the elbow on nine MULTIS elbow CT slabs.

Usage:
    MAIN/.tools/seg-env/bin/python -I m1b_elbow_profile.py <main checkout> <out dir> [r_open_mm]

Data: MULTIS in vitro elbow slabs (200 contiguous 0.6 mm axial CT slices, int16 HU, 0.31-0.56 mm pixels; CC BY 4.0,
`multis-simtk`, `schimmoeller2020`; credit "MULTIS on SimTK, A. Erdemir and colleagues"), read only as arrays.
Nine donors CMULTIS004-1 ... 012-1, right arms, fresh-frozen cadavers, straight in a neutral fixture, lying on the
back (the posterior soft tissue is flattened).

Method (constructed here; thresholds stated):
1. Elbow reference level and frame: `elbow_frame.py` (the epicondylar level = the slice where the tracked humerus is
   widest; the Feret ends are the epicondyle tips; lateral = the radius side; posterior = image +y square to the
   epicondylar axis, confirmed by the olecranon).
2. Levels every 3 mm (5 slices) from -39 to +39 mm (negative = distal) of the epicondylar level.
3. Per level: the arm section (largest region above -400 HU, holes filled), its centroid, rays every 5 degrees sampled
   every 0.1 mm (bilinear HU). On each ray from the outside in: the skin surface (the outermost arm sample); the
   dermis (first sample above -30 HU within 3 mm; the air-skin edge's partial volume passes through the fat window
   and is skipped); then the first sample in the fat window (-190 to -30 HU) between the dermis and S (the fat's
   start; none = 0 mm); the fat layer ends where the ray enters the subfascial section S (`fascia.py`: the muscle
   compartment's envelope by opening 2.0 mm / closing 4.0 mm; its edge stands for the deep fascia). The thickness is
   start to end, septa and superficial veins inside the layer included (as the MULTIS analysts read skin to fascia).
   `first_run_mean_mm` keeps R25a's MRI rule (the first fat run, gaps under 0.6 mm closed), which stops at the first
   septum and under-reads septated fat (donor 007). The skin value is surface to fat start (coarse).
4. A ray is rejected (not averaged) if within 30 mm of the surface it leaves and re-enters the arm (skin flaps,
   open incisions, folds), or if from the dermis to 3 mm beyond the fat layer's end it meets gas (< -400 HU): the
   donors carry incisions for the bone sensors (Optotrak plugs) and gas pockets. Valid rays with no fat before S
   count as 0 mm (fat absent or under about 1 mm: thinner layers do not fall below -30 HU at these pixel sizes).
5. Sites (windows, constructed): olecranon = rays within 15 deg of posterior, levels -24..0 mm; medial and lateral
   epicondyles = rays within 10 deg of the direction from the section centroid to each epicondyle tip, levels
   -3..+3 mm; cubital fossa = rays within 15 deg of anterior, levels -15..0 mm. Mean and minimum of the valid rays.
6. Every donor's lateral elbow was opened for the bone sensors (check images: skin flaps, open cavities, a sensor post
   near the lateral epicondyle). Flaps attached at one end are not caught by step 4, so the per-level means are also
   given without the lateral sector (rays within 60 deg of lateral; `*_nolat`), the primary profile. The lateral
   epicondyle site is written but judged unreliable.

Writes <out>/m1_elbow_profile.csv (donor, level, mean, median, min, max, valid rays, section and fat area, with sex,
age, BMI) and <out>/m1_elbow_sites.csv (per donor, the four sites). Check images /tmp/r25b-ct/m1b_<donor>_<level>.png
(green = skin surface, yellow = fat layer, red = its end, blue = S's edge, magenta = rejected rays).
The optional r_open argument (mm) reruns with another opening radius (outputs suffixed `_ropen<r>`).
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

STEP = 0.1
CLOSE = 0.6  # mm: gaps closed in the first fat run (t_run, the R25a MRI rule, reported for comparison)
ANGLES = np.arange(0, 360, 5)
SKIN_MAX = 4.0
DERMIS_MAX = 3.0   # the dermis (above -30 HU) must be met within this of the surface ...
EDGE_SKIP = 0.6    # ... else the first 0.6 mm (the air-skin edge's partial volume) is skipped
LAT_SECTOR = 60.0  # deg each side of lateral: the sensor incisions' sector, left out of the *_nolat means
REJECT_MARGIN = 3.0  # mm beyond the fat run's end checked for gas or re-entry
GAS_HU = -400.0
REENTRY_DEPTH = 30.0  # mm: a ray that leaves the arm (open incision, flap, fold) within this depth is rejected
LEVELS = np.arange(-39, 40, 3)
CHECK_LEVELS = (-21, -12, -3, 0, 18)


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


def ray_fat(img, arm, cy, cx, th_deg, px, close_mm, S=None):
    """One ray from the centroid. Returns None if it misses the arm, else a dict with (mm from the surface):
    s0 the fat's start (after the dermis), e0 its deep end, t its thickness, t_run the first fat run's length, and
    the valid flag and rejection reason. With S (the subfascial mask, `fascia.py`) the fat layer ends where the ray
    enters S (the deep fascia), so septa inside the fat do not end it; without S it ends with the first fat run."""
    th = math.radians(th_deg)
    r = np.arange(0, 150.0 / px, STEP / px)
    ys, xs = cy + r * math.sin(th), cx + r * math.cos(th)
    ins = (ys >= 0) & (ys < arm.shape[0] - 1) & (xs >= 0) & (xs < arm.shape[1] - 1)
    on = np.zeros(len(r), bool)
    yi, xi = ys[ins].round().astype(int), xs[ins].round().astype(int)
    on[ins] = arm[yi, xi]
    if not on.any():
        return None
    k_out = int(np.nonzero(on)[0].max())
    hu = ndi.map_coordinates(img, [ys[:k_out + 1], xs[:k_out + 1]], order=1, mode="nearest")[::-1]
    onr = on[:k_out + 1][::-1]
    fat = close_gaps((hu >= ctio.FAT[0]) & (hu <= ctio.FAT[1]), int(round(close_mm / STEP)))
    # skip the air-skin edge: its partial volume passes through the fat window. The dermis is the first sample above
    # -30 HU within DERMIS_MAX of the surface; the fat must start after it.
    derm = np.nonzero(hu[:int(DERMIS_MAX / STEP)] > ctio.FAT[1])[0]
    d0 = int(derm[0]) if len(derm) else int(EDGE_SKIP / STEP)
    fat[:d0] = False
    r_out = k_out * STEP  # mm from the centroid (samples are STEP mm apart)
    k_s = None
    if S is not None:
        sm = np.zeros(len(r), bool)
        sm[ins] = S[yi, xi]
        sm = sm[:k_out + 1][::-1]
        ks = np.nonzero(sm)[0]
        k_s = int(ks[0]) if len(ks) else len(sm)
        # with S: the fat starts at the first fat sample between the dermis and S (septa or a vein under the skin
        # do not hide a deeper layer)
        idx = np.nonzero(fat[:k_s])[0]
    else:
        idx = np.nonzero(fat[:int(SKIN_MAX / STEP)])[0]
    if len(idx) == 0:
        s0 = e0 = None
        t_run = 0.0
        span = int((SKIN_MAX + REJECT_MARGIN) / STEP)
    else:
        s0 = int(idx[0])
        e0 = s0
        while e0 < len(fat) and fat[e0]:
            e0 += 1
        t_run = (e0 - s0) * STEP
        if k_s is not None:
            e0 = max(k_s, s0)
        span = e0 + int(REJECT_MARGIN / STEP)
    # reject the ray if within REENTRY_DEPTH it leaves and re-enters the arm (skin flaps, incisions, folds), or if
    # from the dermis to REJECT_MARGIN beyond the fat's end it meets gas
    valid, reason = True, ""
    if (~onr[:int(REENTRY_DEPTH / STEP)]).any():
        valid, reason = False, "re-entry"
    elif (hu[d0:span] < GAS_HU).any():  # from the dermis in: the surface sample itself is partial volume
        valid, reason = False, "gas"
    if s0 is None or e0 == s0:
        return dict(r_out=r_out, s0=float("nan"), e0=float("nan"), t=0.0, t_run=t_run, valid=valid, reason=reason,
                    th=th, k_out=k_out)
    return dict(r_out=r_out, s0=s0 * STEP, e0=e0 * STEP, t=(e0 - s0) * STEP, t_run=t_run, valid=valid, reason=reason,
                th=th, k_out=k_out)


def angle_of(vec):
    """vec (row, col) -> degrees in the ray convention (x = col, y = row)."""
    return math.degrees(math.atan2(vec[0], vec[1])) % 360


def angdiff(a, b):
    return abs((a - b + 180) % 360 - 180)


def section(vol, i, px, r_open):
    img = np.asarray(vol[i], dtype=np.float32)
    arm = elbow_frame.arm_mask(img)
    _, S = fascia.subfascial(img, px, arm, r_open=r_open)
    yy, xx = np.nonzero(arm)
    cy, cx = yy.mean(), xx.mean()
    rays = [ray_fat(img, arm, cy, cx, th, px, CLOSE, S) for th in ANGLES]
    return img, arm, S, cy, cx, rays


def check_image(img, arm, cy, cx, rays, px, path, S=None):
    """Grey CT (-200..150 HU) cropped to the arm, upscaled; per ray: surface green, fat run yellow, its end red,
    rejected rays' surface magenta."""
    ys, xs = np.nonzero(arm)
    y0, y1, x0, x1 = max(ys.min() - 10, 0), ys.max() + 10, max(xs.min() - 10, 0), xs.max() + 10
    k = 4 if px > 0.45 else 3
    pic = np.stack([ctio.grey(img[y0:y1, x0:x1], -200, 150)] * 3, -1)
    if S is not None:
        e = (S & ~ndi.binary_erosion(S))[y0:y1, x0:x1]
        pic[e] = (0, 120, 255)
    pic = np.repeat(np.repeat(pic, k, 0), k, 1)

    def put(thr, rr, col):
        y = int(round((cy + rr / px * math.sin(thr) - y0) * k))
        x = int(round((cx + rr / px * math.cos(thr) - x0) * k))
        if 1 <= y < pic.shape[0] - 1 and 1 <= x < pic.shape[1] - 1:
            pic[y - 1:y + 1, x - 1:x + 1] = col
    for th, r in zip(ANGLES, rays):
        if r is None:
            continue
        thr = math.radians(th)
        if not r["valid"]:
            put(thr, r["r_out"], (255, 0, 255))
            continue
        put(thr, r["r_out"], (0, 255, 0))
        if r["t"] > 0:
            for dd in np.arange(r["s0"], r["e0"], 0.25):
                put(thr, r["r_out"] - dd, (255, 255, 0))
            put(thr, r["r_out"] - r["e0"], (255, 0, 0))
    ctio.write_png(path, pic)


def main():
    main_dir, out_dir = sys.argv[1:3]
    r_open = float(sys.argv[3]) if len(sys.argv) > 3 else fascia.R_OPEN
    tag = "" if r_open == fascia.R_OPEN else f"_ropen{r_open:g}"
    os.makedirs(out_dir, exist_ok=True)
    os.makedirs("/tmp/r25b-ct", exist_ok=True)
    prof, sites = [], []
    for d in ctio.DONORS:
        vol, z = ctio.elbow(main_dir, d)
        px = ctio.meta(main_dir, d)["header"]["dx"]
        demo = ctio.demographics(main_dir, d)
        f = elbow_frame.frame(vol, px)
        ie = f["ie"]
        ant_ang = angle_of(-f["posterior"])
        post_ang = angle_of(f["posterior"])
        lat_dir_ang = angle_of(f["lateral"])
        site_vals = {"olecranon": [], "medial_epicondyle": [], "lateral_epicondyle": [], "cubital_fossa": []}
        site_rej = {k: 0 for k in site_vals}
        for lev in LEVELS:
            i = ie + int(round(lev / ctio.DZ))
            if i < 0 or i >= vol.shape[0]:
                continue
            img, arm, S, cy, cx, rays = section(vol, i, px, r_open)
            good = [r for r in rays if r is not None and r["valid"]]
            t = np.array([r["t"] for r in good]) if good else np.array([np.nan])
            t_run = np.array([r["t_run"] for r in good]) if good else np.array([np.nan])
            tn = np.array([r["t"] for th, r in zip(ANGLES, rays) if r is not None and r["valid"]
                           and angdiff(th, lat_dir_ang) > LAT_SECTOR])
            a_sec = sum(0.5 * math.radians(5) * r["r_out"] ** 2 for r in rays if r is not None)
            a_fat = sum(0.5 * math.radians(5) * (max(r["r_out"] - r["s0"], 0) ** 2 - max(r["r_out"] - r["e0"], 0) ** 2)
                        for r in good if r["t"] > 0)
            reasons = [r["reason"] for r in rays if r is not None and not r["valid"]]
            prof.append(dict(donor=d, sex=demo["sex"], age=demo["age"], bmi=demo["bmi"], level_mm=int(lev),
                             slab_index=i, z=int(z[i]), fat_mean_mm=float(np.mean(t)),
                             fat_median_mm=float(np.median(t)), fat_min_mm=float(np.min(t)),
                             fat_max_mm=float(np.max(t)), first_run_mean_mm=float(np.mean(t_run)),
                             rays_valid=len(good),
                             fat_mean_nolat_mm=float(np.mean(tn)), fat_min_nolat_mm=float(np.min(tn)),
                             rays_valid_nolat=len(tn),
                             rays_rejected=len(reasons), rejected_reentry=reasons.count("re-entry"),
                             rejected_gas=reasons.count("gas"), zero_fat_rays=int((t == 0).sum()),
                             section_cm2=a_sec / 100, fat_valid_rays_cm2=a_fat / 100,
                             skin_median_mm=float(np.nanmedian([r["s0"] for r in good])) if good else float("nan")))
            # sites
            med_ang = angle_of(f["med_pt"] - np.array([cy, cx]))
            lat_ang = angle_of(f["lat_pt"] - np.array([cy, cx]))
            for name, ang, tol, lo, hi in (("olecranon", post_ang, 15, -24, 0), ("cubital_fossa", ant_ang, 15, -15, 0),
                                            ("medial_epicondyle", med_ang, 10, -3, 3),
                                            ("lateral_epicondyle", lat_ang, 10, -3, 3)):
                if lo <= lev <= hi:
                    for th, r in zip(ANGLES, rays):
                        if r is None or angdiff(th, ang) > tol:
                            continue
                        if r["valid"]:
                            site_vals[name].append(r["t"])
                        else:
                            site_rej[name] += 1
            if lev in CHECK_LEVELS and tag == "":
                check_image(img, arm, cy, cx, rays, px, f"/tmp/r25b-ct/m1b_{d}_{lev:+d}.png", S)
        row = dict(donor=d, sex=demo["sex"], age=demo["age"], bmi=demo["bmi"])
        for k, v in site_vals.items():
            row[f"{k}_mean_mm"] = float(np.mean(v)) if v else float("nan")
            row[f"{k}_min_mm"] = float(np.min(v)) if v else float("nan")
            row[f"{k}_rays"] = len(v)
            row[f"{k}_rejected"] = site_rej[k]
        sites.append(row)

    def fmtv(v):
        if isinstance(v, (float, np.floating)):
            return "" if math.isnan(v) else round(float(v), 3)
        return v
    for name, data in ((f"m1_elbow_profile{tag}.csv", prof), (f"m1_elbow_sites{tag}.csv", sites)):
        with open(os.path.join(out_dir, name), "w", newline="") as fh:
            w = csv.DictWriter(fh, fieldnames=list(data[0].keys()))
            w.writeheader()
            for r in data:
                w.writerow({k: fmtv(v) for k, v in r.items()})
    print(f"R_OPEN = {r_open} mm; per level: mean/min fat (mm) without the lateral sector (valid rays)")
    for d in ctio.DONORS:
        rr = [r for r in prof if r["donor"] == d]
        print(d, rr[0]["sex"], f"{rr[0]['age']:.0f}y BMI {rr[0]['bmi']:.1f}",
              " ".join(f"{r['level_mm']:+d}:{r['fat_mean_nolat_mm']:.1f}/{r['fat_min_nolat_mm']:.1f}({r['rays_valid_nolat']})"
                       for r in rr))
    for s in sites:
        print({k: (round(float(v), 2) if isinstance(v, (float, np.floating)) else v) for k, v in s.items()})


if __name__ == "__main__":
    main()
