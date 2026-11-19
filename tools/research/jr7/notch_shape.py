"""Joint round 7: the bony notch's width, its profile across the joint and its area.

Usage: python3 -I notch_shape.py <out_profile.csv> <out_summary.csv> <map.npz> [<map.npz> ...]

Input: the per-section ray maps written by ct_notch_map.py (MULTIS in vitro
CT, CC BY 4.0). Each 1 mm section perpendicular to the fitted trochlear axis
holds r_min(theta), the nearest ulnar bone along a ray from the axis in 1
degree bins, and the notch's run (olecranon tip to coronoid tip: bins
contiguous with the deepest point with r_min < r0 + tip reach).

Computed here:
  - width: the extent along the axis of the sections whose notch arc is at
    least 90 and at least 140 degrees;
  - profile across the joint: per section, the notch's deepest radius r0 and
    the median radius over the central 60 degrees about the run's bisector;
    the humeral bone's outer radius at the same angles;
  - area: the notch surface r(s, theta) over its run in every section,
    dA = sqrt(r^2 + r_theta^2 + r^2 r_s^2) ds dtheta (the exact element of a
    surface given as radius over angle and axial position), r smoothed over
    7 degrees and 3 sections first; also the cylindrical element r ds dtheta
    as a lower bound. Sections with arcs under 90 degrees (the facets' edges
    and the radial notch's rim) are reported separately.
The surface is bone (subchondral), not cartilage.
"""
import csv
import sys

import numpy as np


def smooth_theta(r, k=7):
    pad = k // 2
    ext = np.concatenate([r[-pad:], r, r[:pad]])
    ok = np.isfinite(ext)
    val = np.where(ok, ext, 0.0)
    kern = np.ones(k)
    num = np.convolve(val, kern, "valid")
    den = np.convolve(ok.astype(float), kern, "valid")
    return np.where(den > 0, num / np.maximum(den, 1), np.nan)


def run_mask(m, i):
    s_r = m["rmin"][i]
    co, ol, r0 = int(m["coronoid"][i]), int(m["olecranon"][i]), float(m["r0"][i])
    reach = float(m["tip_reach"])
    mask = np.zeros(360, bool)
    for b in range(ol, co + 1):
        k = (b + 180) % 360
        if s_r[k] < r0 + reach:
            mask[k] = True
    return mask, co - ol + 1


prof_rows, summ_rows = [], []
for path in sys.argv[3:]:
    m = np.load(path)
    donor = path.split("/")[-1].split("_")[0]
    s = m["s"]
    lat = float(m["lateral"])
    order = np.argsort(s)
    s = s[order]
    rmin = m["rmin"][order]
    hum = m["hum_r"][order]
    n = len(s)
    masks, arcs = [], []
    for j in range(n):
        mk, arc = run_mask({k: (m[k][order] if np.ndim(m[k]) > 0 and len(m[k]) == n else m[k]) for k in m.files}, j)
        masks.append(mk)
        arcs.append(arc)
    masks, arcs = np.array(masks), np.array(arcs)
    dth = np.radians(1.0)
    big = arcs >= 90

    def elements(k):
        rs = np.array([smooth_theta(np.where(np.isfinite(rmin[j]), rmin[j], np.nan), k) for j in range(n)])
        # three-section smoothing along s
        rss = rs.copy()
        for j in range(1, n - 1):
            stack = np.vstack([rs[j - 1], rs[j], rs[j + 1]])
            with np.errstate(all="ignore"):
                rss[j] = np.nanmean(stack, axis=0)
        r_th = (np.roll(rss, -1, 1) - np.roll(rss, 1, 1)) / (2 * dth)
        r_s = np.gradient(rss, s, axis=0)
        full = np.sqrt(rss ** 2 + r_th ** 2 + (rss * r_s) ** 2) * dth
        no_th = np.sqrt(rss ** 2 + (rss * r_s) ** 2) * dth
        return full, no_th, rss * dth

    elem, elem_no_th, cyl = elements(7)
    elem15, _, _ = elements(15)
    good = masks & np.isfinite(elem)

    def total(e, rows):
        return float(np.nansum(np.where(good & rows[:, None] & np.isfinite(e), e, 0)))

    area_all = total(elem, np.ones(n, bool))
    area_big = total(elem, big)
    cyl_big = total(cyl, big)
    no_th_big = total(elem_no_th, big)
    smooth15_big = total(elem15, big)
    w90 = s[big]
    w140 = s[arcs >= 140]
    for j in range(n):
        co, ol = int(m["coronoid"][order][j]), int(m["olecranon"][order][j])
        bis = (co + ol) / 2
        cen = [(int(round(bis)) + d + 180) % 360 for d in range(-30, 31)]
        prof_rows.append(dict(donor=donor, s_lateral_mm=round(float(s[j] * lat), 1), arc_deg=int(arcs[j]),
                              r0_mm=round(float(m["r0"][order][j]), 2),
                              notch_central_r_mm=round(float(np.nanmedian(rmin[j][cen])), 2),
                              humerus_central_r_mm=round(float(np.nanmedian(hum[j][cen])), 2) if np.isfinite(hum[j][cen]).any() else "",
                              section_area_mm2=round(float(np.nansum(np.where(good[j], elem[j], 0))), 1)))
    summ_rows.append(dict(donor=donor,
                          width_arc_ge_90_mm=round(float(w90.max() - w90.min() + 1), 1) if len(w90) else 0,
                          width_arc_ge_140_mm=round(float(w140.max() - w140.min() + 1), 1) if len(w140) else 0,
                          area_arc_ge_90_mm2=round(area_big, 0),
                          area_arc_ge_90_smoothed_15deg_mm2=round(smooth15_big, 0),
                          area_arc_ge_90_without_r_theta_mm2=round(no_th_big, 0),
                          area_arc_ge_90_cylindrical_mm2=round(cyl_big, 0),
                          area_all_sections_mm2=round(area_all, 0),
                          r0_min_mm=round(float(m["r0"].min()), 2)))
    print(summ_rows[-1])
with open(sys.argv[1], "w", newline="") as f:
    w = csv.DictWriter(f, fieldnames=list(prof_rows[0].keys()))
    w.writeheader()
    w.writerows(prof_rows)
with open(sys.argv[2], "w", newline="") as f:
    w = csv.DictWriter(f, fieldnames=list(summ_rows[0].keys()))
    w.writeheader()
    w.writerows(summ_rows)
