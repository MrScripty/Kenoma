#!/usr/bin/env python3
"""Shoulder round 5: the infraspinatus footprint at its measured size and place on the atlas humerus.

Report: docs/plans/accurate-arm-baseline/reports/shoulder-round5.md, section 2.

Round 4 carried van Beesel's infraspinatus patch (vanbeesel2025, Zenodo 14063538, CC BY 4.0,
specimen 36) onto the atlas humerus (tools/research/shoulder4/cuff_footprints.py). It landed over
the posterosuperior margin of the head, and it was scaled to 31.1 x 14.0 mm, twice the measured
area. Every study read puts the insertion on the greater tuberosity's superior and middle facets,
lateral of the capsule's attachment, which separates it from the articular cartilage. So:

1. Size. The round-4 patch is stretched in its own plane, about its centre, to the measured means
   weighted by the number of shoulders, and projected back onto the atlas humerus each pass:
   - anteroposterior length (the patch's first principal axis), five series, n 144:
     mochizuki2008 32.7 (n 26), curtis2006 29 (20), lumsdaine2015 25.4 (lateral edge; 43),
     wegmann2026 20.05 (28), dizon2023 17.2 (27): 24.6 mm;
   - mediolateral width: 10.2, 19, 12.0, 13.81, 10.72 with the same weights: 12.8 mm.
   The area that results is checked against the four series that measured area directly
   (dugas2002 176, n 20; lumsdaine2015 294.9, 43; wegmann2026 231.9, 28; dizon2023 215.5, 27):
   241.6 mm2.
2. Place. The patch is slid over the bone, away from the articular surface (the largest connected
   set of atlas humerus vertices on the head's fitted sphere, the builder's 22.9 mm, see
   articular_surface), until its nearest point lies the capsule's measured width from the
   cartilage: momma2018 (9 formalin shoulders, full) 5.2 mm at the supraspinatus's posterior
   edge, where the infraspinatus begins, and 8.3 mm at the infraspinatus-teres minor border
   (nimura2012: 3.5 to 9.1 mm). The band of capsule runs along the margin, so the patch is first
   turned in its own plane (5-degree steps, -60 to +60) to the turn that best puts its front end
   5.2 mm and its back end 8.3 mm from the cartilage once slid clear.
3. Resampled to 1.5 mm cells, as round 4.

    .tools/opensim-env/bin/python -I tools/research/shoulder5/infraspinatus_footprint.py [--write]

Output (committed): models/arm/footprints/infraspinatus-measured.json. A run without --write
fails if the committed file differs from what it would write, or a printed value differs.
"""
import json
import os
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(HERE, "..", "shoulder4"))
sys.path.insert(0, os.path.join(HERE, "..", "r14"))
import cuff_footprints as r4  # noqa: E402
from arith import check as _check, note, summary  # noqa: E402


def check(label, value, printed):
    if printed is None:
        note(f"{label}: {value:.4f} (no printed value yet)")
    else:
        _check(label, value, printed)

SOURCE = os.path.join(ROOT, "models", "arm", "footprints", "vanbeesel2025-cuff.json")
OUT = os.path.join(ROOT, "models", "arm", "footprints", "infraspinatus-measured.json")
LENGTHS = [(32.7, 26), (29.0, 20), (25.4, 43), (20.05, 28), (17.2, 27)]
WIDTHS = [(10.2, 26), (19.0, 20), (12.0, 43), (13.81, 28), (10.72, 27)]
AREAS = [(176.0, 20), (294.9, 43), (231.9, 28), (215.5, 27)]
GAP_FRONT, GAP_BACK = 5.2, 8.3
ARTICULAR_MM = 1.5
STEP_MM = 0.25
PRINTED = {
    "length": "24.6", "width": "12.8", "area_measured": "241.6",
    "area": "255", "size": ("24.5", "12.7"), "slid": "10.75", "turn": "25", "gap_front": "5.2",
    "gap_back": "8.9", "centre_from_head": "19.6", "centre_moved": "8.9", "cells": "156",
}


def weighted(pairs):
    return sum(v * n for v, n in pairs) / sum(n for _, n in pairs)


def articular_surface(v, f, head, radius):
    """The atlas humerus's articular surface, densely sampled (mm): the largest connected set of
    vertices within ARTICULAR_MM of the head's fitted sphere whose outward normal is within 26
    degrees of the radial direction (cos > 0.9); the tubercles also touch the sphere in places,
    as smaller separate sets. Each triangle whose three vertices are in the set is sampled at
    its vertices, edge midpoints and centre."""
    d = np.linalg.norm(v - head, axis=1)
    a, b, c = v[f[:, 0]], v[f[:, 1]], v[f[:, 2]]
    vn = np.zeros_like(v)
    for k in range(3):
        np.add.at(vn, f[:, k], np.cross(b - a, c - a))
    vn /= np.linalg.norm(vn, axis=1)[:, None] + 1e-12
    good = (np.abs(d - radius) <= ARTICULAR_MM) & (((v - head) / d[:, None] * vn).sum(axis=1) > 0.9)
    parent = np.arange(len(v))

    def find(x):
        while parent[x] != x:
            parent[x] = parent[parent[x]]
            x = parent[x]
        return x
    for t in f:
        for i, j in ((t[0], t[1]), (t[1], t[2]), (t[0], t[2])):
            if good[i] and good[j]:
                parent[find(i)] = find(j)
    roots = np.array([find(i) for i in range(len(v))])
    labels, counts = np.unique(roots[good], return_counts=True)
    order = np.argsort(-counts)
    note(f"head-like vertices: {good.sum()} in {len(labels)} sets, the largest {counts[order[0]]}, "
         f"the next {counts[order[1]]} and {counts[order[2]]} (the tubercles)")
    keep = good & (roots == labels[order[0]])
    tris = f[keep[f].all(axis=1)]
    ta, tb, tc = v[tris[:, 0]], v[tris[:, 1]], v[tris[:, 2]]
    sample = np.concatenate([ta, tb, tc, (ta + tb) / 2, (tb + tc) / 2, (ta + tc) / 2, (ta + tb + tc) / 3])
    note(f"articular surface: {keep.sum()} vertices, {len(tris)} triangles")
    return sample


def main():
    write = "--write" in sys.argv
    src = json.load(open(SOURCE))["footprints"]["infraspinatus"]
    pts = np.array(src["points"]) * 1e3
    w = np.array(src["areas"]) * 1e6
    v, f = r4.atlas_humerus()
    arm = json.load(open(os.path.join(ROOT, "models", "arm", "arm.json")))
    head = np.array(next(l["at"] for l in arm["landmarks"] if l["name"] == "shoulder_centre")) * 1e3
    radius = 1e3 * next(m for m in arm["muscles"] if m["name"] == "supraspinatus")["wraps"][0]["surface"]["sphere"]["radius"]
    note(f"head of the humerus: centre {np.round(head, 1)} mm, radius {radius:.1f} mm (the builder's fit)")
    articular = articular_surface(v, f, head, radius)

    length, width = weighted(LENGTHS), weighted(WIDTHS)
    check("measured mean length, n-weighted over 144 shoulders (mm)", length, PRINTED["length"])
    check("measured mean width (mm)", width, PRINTED["width"])
    check("measured mean area over the four area series, 118 shoulders (mm2)", weighted(AREAS), PRINTED["area_measured"])

    def gaps(p):
        return np.array([np.linalg.norm(articular - q, axis=1).min() for q in p])

    start_centre = (pts * w[:, None]).sum(axis=0) / w.sum()
    up = np.array([0.0, 1.0, 0.0])

    def sized(cur, w):
        """Stretch in the patch's plane about its centre and project, until the size settles;
        each cell's area follows the stretch."""
        for _ in range(12):
            c, a, b, n = r4.plane_frame(cur, w, up, "principal")
            ra, rb, rn = (cur - c) @ a, (cur - c) @ b, (cur - c) @ n
            sa, sb = length / (ra.max() - ra.min()), width / (rb.max() - rb.min())
            if abs(sa - 1) < 0.002 and abs(sb - 1) < 0.002:
                break
            w = w * sa * sb
            cur, _ = r4.closest_on_triangles(c + np.outer(ra * sa, a) + np.outer(rb * sb, b) + np.outer(rn, n), v, f)
        return cur, w

    def turned(cur, w, degrees):
        """Turned in the patch's own plane about its centre, and projected."""
        c, a, b, n = r4.plane_frame(cur, w, up, "principal")
        out, _ = r4.closest_on_triangles(c + (r4.rotation_about(n, np.radians(degrees)) @ (cur - c).T).T, v, f)
        return out

    def slide(cur, w):
        """Slide away from the cartilage until no point lies nearer than GAP_FRONT."""
        slid = 0.0
        g = gaps(cur)
        while g.min() < GAP_FRONT:
            c = (cur * w[:, None]).sum(axis=0) / w.sum()
            nearest = articular[np.argmin(np.linalg.norm(articular - c, axis=1))]
            _, _, _, n = r4.plane_frame(cur, w, up, "principal")
            d = c - nearest
            d = d - n * (n @ d)
            cur, _ = r4.closest_on_triangles(cur + d / np.linalg.norm(d) * STEP_MM, v, f)
            slid += STEP_MM
            g = gaps(cur)
            if slid > 40:
                raise SystemExit("the patch never cleared the cartilage")
        return cur, slid, g

    def end_gaps(cur, w, g):
        """The gap at the front (forward) and back ends of the long axis: the least gap of the
        points within 3 mm of each end."""
        c, a, _, _ = r4.plane_frame(cur, w, up, "principal")
        if a[0] < 0:
            a = -a
        ra = (cur - c) @ a
        return g[ra >= ra.max() - 3.0].min(), g[ra <= ra.min() + 3.0].min()

    # 1. Size.
    cur, w = sized(pts.copy(), w)
    # 2. Turn and place: the turn in the patch's plane (5-degree steps) that best puts its front
    # end GAP_FRONT and its back end GAP_BACK from the cartilage once slid clear (momma2018: the
    # capsule's band between cartilage and cuff runs along the margin, 5.2 to 8.3 mm wide).
    best = None
    for degrees in range(-60, 61, 5):
        trial = turned(cur, w, degrees)
        trial, slid, g = slide(trial, w)
        front, back = end_gaps(trial, w, g)
        miss = (front - GAP_FRONT) ** 2 + (back - GAP_BACK) ** 2
        note(f"turned {degrees:+d} deg: slid {slid:.2f} mm, gaps front {front:.1f}, back {back:.1f} mm")
        if best is None or miss < best[0]:
            best = (miss, degrees, trial, slid)
    _, degrees, cur, slid = best
    # The turn and slide move the size a little over the curved bone: size once more, and clear.
    cur, w = sized(cur, w)
    cur, more, g = slide(cur, w)
    slid += more
    front, back = end_gaps(cur, w, g)
    c, a, b, n = r4.plane_frame(cur, w, up, "principal")
    ra, rb = (cur - c) @ a, (cur - c) @ b
    check("turned in its plane (deg)", degrees, PRINTED["turn"])
    check("slid away from the cartilage (mm, steps of 0.25)", slid, PRINTED["slid"])
    check("final size, length (mm)", ra.max() - ra.min(), PRINTED["size"][0])
    check("final size, width (mm)", rb.max() - rb.min(), PRINTED["size"][1])
    check("final area (mm2)", w.sum(), PRINTED["area"])
    check("gap to the cartilage at the front end (mm)", front, PRINTED["gap_front"])
    check("gap to the cartilage at the back end (mm)", back, PRINTED["gap_back"])
    centre = (cur * w[:, None]).sum(axis=0) / w.sum()
    check("centre from the head's centre (mm)", np.linalg.norm(centre - head), PRINTED["centre_from_head"])
    check("centre moved from round 4's (mm)", np.linalg.norm(centre - start_centre), PRINTED["centre_moved"])
    # 3. Resample to cells.
    key = np.floor(cur / r4.CELL_MM).astype(np.int64)
    groups = {}
    for k, idx in zip(map(tuple, key), range(len(cur))):
        groups.setdefault(k, []).append(idx)
    points, areas = [], []
    for k in sorted(groups):
        js = np.array(groups[k])
        aa = w[js]
        points.append([round(float(x) * 1e-3, 7) for x in (cur[js] * aa[:, None]).sum(axis=0) / aa.sum()])
        areas.append(float(f"{aa.sum() * 1e-6:.4e}"))
    check("cells", len(points), PRINTED["cells"])
    out = {
        "schema": "kenoma-footprints-1",
        "units": "metres, the arm builder's world frame (x forward, y up, z right), on the atlas humerus FJ3368",
        "attribution": json.load(open(SOURCE))["attribution"],
        "changes": "Shoulder round 5: van Beesel's infraspinatus patch as carried onto the atlas humerus in "
                   "round 4 (vanbeesel2025-cuff.json), stretched in its own plane to the measured mean size "
                   f"({length:.1f} x {width:.1f} mm, five series, 144 shoulders), slid over the bone away from "
                   f"the articular surface until {GAP_FRONT} mm from it (momma2018's capsular width), and "
                   "resampled to 1.5 mm cells. Produced by tools/research/shoulder5/infraspinatus_footprint.py.",
        "footprints": {
            "infraspinatus": {
                "size_mm": [round(float(ra.max() - ra.min()), 1), round(float(rb.max() - rb.min()), 1)],
                "area_mm2": round(float(w.sum()), 0),
                "scaled_to": "n-weighted means: length mochizuki2008 32.7 (n 26), curtis2006 29 (20), "
                             "lumsdaine2015 25.4 (43), wegmann2026 20.05 (28), dizon2023 17.2 (27); width "
                             "10.2, 19, 12.0, 13.81, 10.72 with the same weights",
                "placed": f"nearest point {GAP_FRONT} mm from the articular surface (momma2018)",
                "points": points,
                "areas": areas,
            }
        },
    }
    text = json.dumps(out, indent=1) + "\n"
    if write:
        with open(OUT, "w") as fh:
            fh.write(text)
        print(f"wrote {OUT}")
    else:
        same = os.path.exists(OUT) and open(OUT).read() == text
        print("committed file matches" if same else "committed file DIFFERS (run with --write)")
        if not same:
            summary()
            sys.exit(1)
    summary()


if __name__ == "__main__":
    main()
