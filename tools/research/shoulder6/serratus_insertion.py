#!/usr/bin/env python3
"""Shoulder round 6: the upper serratus anterior's scapular attachment, from Klein Breteler's cadaver.

Report: docs/plans/accurate-arm-baseline/reports/shoulder-round6.md, section 5.

Round 5 (tools/research/shoulder5/serratus_origins.py) mapped the upper part's rib attachment
(parts 10-12 of the Delft parameter file l1091_2024.dsp) onto the atlas by round 4's similarity
fit of seven landmarks. This script maps the same parts' scapular nodes (the PCSA-weighted
centre) with the same map, and puts the result on the atlas scapula's surface: the nearest
point of its triangles. Klein Breteler's cadaver l1091r is cited as kleinbreteler1996 through
the CC0 deposit veeger2024-4tu (doi 10.4121/61a954ad-43ff-4736-996f-b2dc23683d8f.v1). Inputs are
read in memory, never extracted.

    .tools/opensim-env/bin/python -I tools/research/shoulder6/serratus_insertion.py   # numpy

Prints the measures beside the report's values; exits 1 on a mismatch.
"""
import json
import os
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(HERE, "..", "shoulder4"))
sys.path.insert(0, os.path.join(HERE, "..", "r14"))
import cuff_footprints as cuff  # noqa: E402
import serratus_origin as r4  # noqa: E402
from arith import check, note, summary  # noqa: E402

# Values printed in the report (section 5).
PRINTED = {
    "mapped": ("35.8", "1327.5", "63.6"), "on_bone": ("27.7", "1326.9", "70.1"),
    "to_bone": "10.4", "from_model": "7.6", "height": "0.86",
}
UPPER = (9, 12)  # parts 10-12 among the sorted serratus elements (R21a, round 4)


def atlas_scapula():
    with open(os.path.join(cuff.ATLAS, "manifest.json")) as fh:
        m = json.load(fh)
    entry = next(e for e in m["elements"] if e["file_id"] == "FJ3384" and e.get("release") == "release4.0_isa_obj99")
    raw = cuff.checked(os.path.join(cuff.ATLAS, "original", "release4.0_isa_obj99", "FJ3384.obj"), entry["sha256"])
    v, f = cuff.parse_obj(raw)
    return np.stack([-v[:, 1], v[:, 2], -v[:, 0]], axis=1), f


def closest_on_triangles(p, v, f):
    """The nearest point to p on a triangle mesh (brute force; Ericson's closest-point test)."""
    best, at = np.inf, None
    for tri in f:
        a, b, c = v[tri[0]], v[tri[1]], v[tri[2]]
        ab, ac, ap = b - a, c - a, p - a
        d1, d2 = ab @ ap, ac @ ap
        if d1 <= 0 and d2 <= 0:
            q = a
        else:
            bp = p - b
            d3, d4 = ab @ bp, ac @ bp
            cp = p - c
            d5, d6 = ab @ cp, ac @ cp
            vc, vb, va = d1 * d4 - d3 * d2, d5 * d2 - d1 * d6, d3 * d6 - d5 * d4
            if d3 >= 0 and d4 <= d3:
                q = b
            elif vc <= 0 and d1 >= 0 and d3 <= 0:
                q = a + ab * (d1 / (d1 - d3))
            elif d6 >= 0 and d5 <= d6:
                q = c
            elif vb <= 0 and d2 >= 0 and d6 <= 0:
                q = a + ac * (d2 / (d2 - d6))
            elif va <= 0 and (d4 - d3) >= 0 and (d5 - d6) >= 0:
                q = b + (c - b) * ((d4 - d3) / ((d4 - d3) + (d5 - d6)))
            else:
                den = 1.0 / (va + vb + vc)
                q = a + ab * (vb * den) + ac * (vc * den)
        d = np.linalg.norm(p - q)
        if d < best:
            best, at = d, q
    return at, best


def main():
    nodes, curves, muspar, _ = r4.read_dsp()
    arm = json.load(open(os.path.join(ROOT, "models", "arm", "arm.json")))
    g = arm["girdle"]
    st = g["scapulothoracic"]

    def cad(p):
        return np.array([-p[2], p[1], p[0]]) * 1e-2

    kb = np.array([cad(nodes[k]) for k in (31, 32, 33, 35, 46, 47, 48)])
    a_ai, a_ts = st["scapula_points"]
    aa = np.array([0.0356, 1.3335, 0.1618])  # as round 4: ISB landmark AA of the atlas scapula
    at = np.array([r4.atlas_ij(), g["sternoclavicular_centre"], g["acromioclavicular_centre"],
                   arm["landmarks"][0]["at"], aa, a_ts, a_ai])
    s, r, t = r4.similarity(kb, at)
    check("landmark map: scale (the round-4 map)", s, "0.902")
    els = sorted(curves)[UPPER[0]:UPPER[1]]
    w = np.array([muspar[e][0] for e in els])
    scaps = np.array([cad(nodes[curves[e][0]]) for e in els])
    for k, e in enumerate(els):
        note(f"part {UPPER[0] + k + 1}: scapular node {curves[e][0]}, PCSA {muspar[e][0]} cm2")
    mapped = s * r @ ((w[:, None] * scaps).sum(axis=0) / w.sum()) + t
    for i, axis in enumerate(("forward", "up", "right")):
        check(f"scapular attachment, mapped, world {axis} (mm)", mapped[i] * 1e3, PRINTED["mapped"][i])
    v, f = atlas_scapula()
    on_bone, gap = closest_on_triangles(mapped * 1e3, v, f)
    check("its distance to the atlas scapula's surface (mm)", gap, PRINTED["to_bone"])
    for i, axis in enumerate(("forward", "up", "right")):
        check(f"on the atlas scapula, world {axis} (mm)", on_bone[i], PRINTED["on_bone"][i])
    m = next(m for m in g["muscles"] if m["name"] == "serratus_anterior_superior")
    model = np.array(m["points"][1]["at"]) * 1e3
    check("from the model's (atlas) insertion (mm)", np.linalg.norm(on_bone - model), PRINTED["from_model"])
    # Height on the scapula, inferior angle 0 to its highest point 1 (the builder's measure).
    bottom, top = v[:, 1].min(), v[:, 1].max()
    check("its height on the scapula (inferior angle 0, top 1)", (on_bone[1] - bottom) / (top - bottom), PRINTED["height"])
    print("insertion for spec.toml (world m):", [round(float(x) * 1e-3, 4) for x in on_bone])
    summary()


if __name__ == "__main__":
    main()
