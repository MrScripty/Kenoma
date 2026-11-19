#!/usr/bin/env python3
"""Shoulder round 5: the upper and middle serratus anterior's rib attachments, from Klein Breteler's cadaver.

Report: docs/plans/accurate-arm-baseline/reports/shoulder-round5.md, section 1.

Round 4 (tools/research/shoulder4/serratus_origin.py) mapped the lower part's rib attachment
(parts 1-3) onto the atlas by a similarity fit of the seven landmarks the Delft parameter file
l1091_2024.dsp holds. This script uses the same map for the middle part (parts 4-9, to the
medial border) and the upper part (parts 10-12, to the superior angle): the PCSA-weighted
centre of each group's rib nodes, mapped. Klein Breteler's cadaver l1091r is cited as
kleinbreteler1996 through the CC0 deposit veeger2024-4tu
(doi 10.4121/61a954ad-43ff-4736-996f-b2dc23683d8f.v1). Inputs are read in memory, never extracted.

    .tools/opensim-env/bin/python -I tools/research/shoulder5/serratus_origins.py   # numpy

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
import serratus_origin as r4  # noqa: E402
from arith import check, note, summary  # noqa: E402

# Values printed in the report (section 1).
PRINTED = {
    "middle": {"origin": ("118.3", "1287.2", "106.6"), "straight": "114.1", "cad_straight": "12.51",
               "ins_gap": "26.7", "radius": "0.96", "bearing": "72.3"},
    "superior": {"origin": ("88.2", "1328.8", "88.3"), "straight": "58.7", "cad_straight": "6.43",
                 "ins_gap": "13.8", "radius": "0.97", "bearing": "84.2"},
}
# Indices into the sorted serratus elements: parts 4-9 and 10-12 (R21a, round 4).
GROUPS = {"middle": (3, 9), "superior": (9, 12)}
NAMES = {"middle": "serratus_anterior_middle", "superior": "serratus_anterior_superior"}


def chk(label, value, printed):
    if printed is None:
        note(f"{label}: {value:.4f} (no printed value yet)")
    else:
        check(label, value, printed)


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
    elements = sorted(curves)
    c, ax, rad = np.array(st["centre"]), np.array(st["axes"]), np.array(st["radii"])
    out = {}
    for group, (a, b) in GROUPS.items():
        pr = PRINTED[group]
        els = elements[a:b]
        w = np.array([muspar[e][0] for e in els])
        ribs = np.array([cad(nodes[curves[e][1]]) for e in els])
        scaps = np.array([cad(nodes[curves[e][0]]) for e in els])
        for k, e in enumerate(els):
            note(f"{group} part {a + k + 1}: rib node {curves[e][1]}, scapular node {curves[e][0]}, "
                 f"PCSA {muspar[e][0]} cm2, straight {np.linalg.norm(ribs[k] - scaps[k]) * 100:.2f} cm")
        rib = (w[:, None] * ribs).sum(axis=0) / w.sum()
        scap = (w[:, None] * scaps).sum(axis=0) / w.sum()
        chk(f"{group}: cadaver straight, PCSA-weighted rib centre to scapular centre (cm)",
            np.linalg.norm(rib - scap) * 100, pr["cad_straight"])
        origin = s * r @ rib + t
        for i, axis in enumerate(("forward", "up", "right")):
            chk(f"{group}: rib attachment, mapped, world {axis} (mm)", origin[i] * 1e3,
                None if pr["origin"] is None else pr["origin"][i])
        m = next(m for m in g["muscles"] if m["name"] == NAMES[group])
        ins = np.array(m["points"][1]["at"])
        chk(f"{group}: straight from it to the model's insertion, atlas pose (mm)",
            np.linalg.norm(origin - ins) * 1e3, pr["straight"])
        chk(f"{group}: mapped scapular end, from the model's insertion (mm)",
            np.linalg.norm(s * r @ scap + t - ins) * 1e3, pr["ins_gap"])
        u = ax @ (origin - c) / rad
        chk(f"{group}: its elliptic radius on the atlas gliding surface", float(np.linalg.norm(u)), pr["radius"])
        bearing = np.degrees(np.arctan2(ax[2] @ (origin - c), ax[0] @ (origin - c)))
        chk(f"{group}: its bearing from forward (deg)", bearing, pr["bearing"])
        out[group] = [round(float(x), 4) for x in origin]
    print("origins for spec.toml (world m):", out)
    summary()


if __name__ == "__main__":
    main()
