#!/usr/bin/env python3
"""R25b M1: the automatic CT fat thickness (m1b's ray rule) against the MULTIS analysts' manual CT reads at the
same 24 arm sites, nine donors: a check of the automatic method.

Usage:
    MAIN/.tools/seg-env/bin/python -I m1_site_check.py <main checkout> <out dir>

Needs <out dir>/m1_site_thickness.csv (m1a_site_thickness.py). Data: MULTIS in vitro whole-arm CT every 8th slice and
the archive's probe positions (CC BY 4.0, `multis-simtk`, `schimmoeller2020`; credit "MULTIS on SimTK, A. Erdemir and
colleagues"), read only as numbers.

Method (constructed): each site's CT probe position (`USPosition CoordinateSys="CT"`, m -> mm) is mapped to voxel
indices through the NIfTI header (sform where set; donors 011 and 012 have only a qform, quaternion (0, 0, 1), which is
the same diagonal (-dx, -dy, +dz) map with the qform offsets, read from `d0NN_header.bin`). On the nearest stored slice
(every 8th, at most 2.4 mm away along the arm) the arm is the region above -400 HU nearest the probe point (not the
largest: distally the fixture can be larger), and a ray is cast from its centroid towards the probe point
and the fat layer is measured as in m1b (fat start after the dermis to the subfascial section of `fascia.py`); the
value is the mean of that ray and its two neighbours 2.5 deg either side (valid rays only). `probe_to_skin_mm` is the
probe point's distance to the arm's outline (a registration check).

Writes <out>/m1_site_check.csv and prints the paired difference (automatic - manual CT) overall and by segment.
"""
import csv
import math
import os
import struct
import sys

import numpy as np
from scipy import ndimage as ndi

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import ctio  # noqa: E402
import elbow_frame  # noqa: E402
import fascia  # noqa: E402
from m1b_elbow_profile import ray_fat, CLOSE  # noqa: E402


def world_to_voxel(main_dir, donor, p):
    m = ctio.meta(main_dir, donor)
    h = m["header"]
    srow = np.array(h["srow"], float)
    if h.get("sform_code", 0) and np.abs(srow[:, :3]).sum() > 0:
        A, b = srow[:, :3], srow[:, 3]
    else:
        raw = open(os.path.join(ctio.data_root(main_dir), "bone2-ct", f"d{donor}_header.bin"), "rb").read()
        qb, qc, qd, qx, qy, qz = struct.unpack("<6f", raw[256:280])
        if (round(qb, 6), round(qc, 6), round(qd, 6)) != (0.0, 0.0, 1.0):
            raise SystemExit(f"d{donor}: unexpected qform quaternion")
        A = np.diag([-h["dx"], -h["dy"], h["dz"]])
        b = np.array([qx, qy, qz])
    ijk = np.linalg.solve(A, np.asarray(p, float) - b)
    return ijk  # (i = column x, j = row y, k = slice)


def probe_arm(img, j, i):
    """The region above -400 HU nearest the probe point (holes filled): at distal slices the fixture or the
    calibration block can be larger than the arm, so the largest-region rule of `elbow_frame.arm_mask` is not used."""
    lab, n = ndi.label(img > elbow_frame.ARM_HU)
    sizes = ndi.sum(np.ones_like(lab), lab, range(1, n + 1))
    best, bd = None, 1e18
    for k in range(n):
        if sizes[k] < 2000:
            continue
        yy, xx = np.nonzero(lab == k + 1)
        dd = np.min((yy - j) ** 2 + (xx - i) ** 2)
        if dd < bd:
            best, bd = k + 1, dd
    return ndi.binary_fill_holes(lab == best)


def main():
    main_dir, out_dir = sys.argv[1:3]
    rows = [r for r in csv.DictReader(open(os.path.join(out_dir, "m1_site_thickness.csv"))) if r["modality"] == "CT"]
    out = []
    cache = {}
    for r in rows:
        d = r["donor"]
        if r["ct_x_mm"] == "" or r["fat"] == "":
            continue
        if d not in cache:
            m, a, z = ctio.whole_arm(main_dir, d)
            cache.clear()
            cache[d] = (m, a, z, {})
        m, a, z, _ = cache[d]
        px = m["header"]["dx"]
        i, j, k = world_to_voxel(main_dir, d, (float(r["ct_x_mm"]), float(r["ct_y_mm"]), float(r["ct_z_mm"])))
        n = int(np.argmin(np.abs(z - k)))
        if abs(z[n] - k) > 4.5:
            continue
        img = a[n].astype(np.float32)
        arm = probe_arm(img, j, i)
        _, S = fascia.subfascial(img, px, arm)
        yy, xx = np.nonzero(arm)
        cy, cx = yy.mean(), xx.mean()
        edge = arm & ~ndi.binary_erosion(arm)
        ey, ex = np.nonzero(edge)
        dist = float(np.min(np.hypot(ey - j, ex - i)) * px)
        th = math.degrees(math.atan2(j - cy, i - cx)) % 360
        vals = []
        for dth in (-2.5, 0.0, 2.5):
            rr = ray_fat(img, arm, cy, cx, th + dth, px, CLOSE, S)
            if rr is not None and rr["valid"]:
                vals.append(rr["t"])
        auto = float(np.mean(vals)) if vals else float("nan")
        out.append(dict(donor=d, site=r["site"], sex=r["sex"], age=r["age"], bmi=r["bmi"], slice_z=int(z[n]),
                        dk_slices=float(z[n] - k), probe_to_skin_mm=dist, manual_ct_fat_mm=float(r["fat"]),
                        auto_fat_mm=auto, diff_mm=auto - float(r["fat"]), rays=len(vals)))
    with open(os.path.join(out_dir, "m1_site_check.csv"), "w", newline="") as fh:
        w = csv.DictWriter(fh, fieldnames=list(out[0].keys()))
        w.writeheader()
        for o in out:
            w.writerow({k: (round(v, 3) if isinstance(v, float) else v) for k, v in o.items()})
    good = [o for o in out if not math.isnan(o["diff_mm"]) and o["probe_to_skin_mm"] <= 5.0]
    for name, sel in (("all", good), ("UA", [o for o in good if o["site"].startswith("UA")]),
                      ("LA", [o for o in good if o["site"].startswith("LA")])):
        dd = np.array([o["diff_mm"] for o in sel])
        man = np.array([o["manual_ct_fat_mm"] for o in sel])
        au = np.array([o["auto_fat_mm"] for o in sel])
        rc = np.corrcoef(man, au)[0, 1] if len(sel) > 2 else float("nan")
        print(f"{name}: n {len(sel)}, auto - manual CT fat mean {dd.mean():+.2f} mm, SD {dd.std(ddof=1):.2f}, "
              f"median abs {np.median(np.abs(dd)):.2f}, r {rc:.3f}; manual mean {man.mean():.2f}, auto mean {au.mean():.2f}")
    far = [o for o in out if o["probe_to_skin_mm"] > 5.0]
    print(f"sites with the probe point over 5 mm from the outline (excluded): {len(far)} of {len(out)}")


if __name__ == "__main__":
    main()
