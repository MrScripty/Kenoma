#!/usr/bin/env python3
"""R20a: where the atlas puts the elbow flexors as they cross the elbow.

Report: docs/plans/accurate-arm-baseline/reports/r20a-flexor-moment-arms-extension.md, section 2.3.

Slices the committed BodyParts3D release 4.0 surfaces (CC BY 4.0; sha256 checked against
models/atlas/bodyparts3d/manifest.json by tools/research/r14/atlas_obj.py) by planes across the
humerus at given heights from the elbow axis of models/arm/arm.json (the atlas pose, elbow at
11.9 degrees). For each slice: the centroid of the cut outline (perimeter-weighted, an
approximation to the cross-section's centroid) and its distance in front of the elbow axis, and
the front-most point of the outline. Meshes: brachialis FJ1486, biceps long head FJ1478,
brachioradialis FJ1487, pronator teres FJ1474, humerus FJ3368.

    python3 -I tools/research/r20a/r20a_atlas_slices.py     # a few seconds
"""
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "r14"))
sys.path.insert(0, HERE)
import atlas_obj  # noqa: E402
from arith import check, summary  # noqa: E402
from r20a_lib import Arm, add, cross, dot, mul, norm, sub, unit  # noqa: E402

TO_WORLD = [[0, -1, 0], [0, 0, 1], [-1, 0, 0]]  # crates/arm_builder/src/atlas.rs, then mm -> m


def mesh(fid):
    V, F = atlas_obj.load(fid)
    return [[1e-3 * sum(TO_WORLD[i][k] * v[k] for k in range(3)) for i in range(3)] for v in V], F


arm = Arm()
ulna = arm.bodies["ulna"]
C = ulna["joint_centre"]
AX = unit(ulna["joints"][0]["axis"])
down = unit(sub(C, arm.bodies["humerus"]["joint_centre"]))
DOWN = unit(sub(down, mul(dot(down, AX), AX)))
ANT = cross(AX, DOWN)  # points to the front of the arm (world +x mostly)


def cut(V, F, h):
    segs = []
    for f in F:
        P = [V[i] for i in f]
        H = [dot(sub(p, C), DOWN) - h for p in P]
        pts = []
        for i in range(3):
            a, b, ha, hb = P[i], P[(i + 1) % 3], H[i], H[(i + 1) % 3]
            if (ha < 0) != (hb < 0):
                pts.append(add(a, mul(ha / (ha - hb), sub(b, a))))
        if len(pts) == 2:
            segs.append(pts)
    total, acc, front = 0.0, [0.0, 0.0, 0.0], -1.0
    for a, b in segs:
        ln = norm(sub(b, a))
        total += ln
        acc = add(acc, mul(ln, mul(0.5, add(a, b))))
        for p in (a, b):
            front = max(front, dot(sub(p, C), ANT))
    cen = mul(1 / total, acc)
    return 1000 * dot(sub(cen, C), ANT), 1000 * front


printed = {  # (mesh, height mm below the axis): (centroid in front, front-most), mm
    ("FJ1486", 0): ("11.4", "15.1"), ("FJ1486", -10): ("10.0", "16.2"),
    ("FJ1486", 10): ("11.8", "14.6"),
    ("FJ1478", 0): ("16.3", "18.9"), ("FJ1478", -10): ("16.3", "19.1"),
    ("FJ1487", 0): ("15.5", "28.2"),
    ("FJ1474", 0): ("14.7", "19.8"),
    ("FJ3368", 0): ("-1.3", "11.6"),
}
cache = {}
for (fid, h), (pc, pf) in printed.items():
    if fid not in cache:
        cache[fid] = mesh(fid)
    c, fr = cut(*cache[fid], h / 1000)
    label = f"{atlas_obj.name(fid)} ({fid}), {h} mm below the axis"
    check(f"{label}: outline centroid in front of the axis (mm)", c, pc)
    check(f"{label}: front-most point (mm)", fr, pf)
check("brachialis in front of the humerus at the axis's level (mm)",
      cut(*cache["FJ1486"], 0)[1] - cut(*cache["FJ3368"], 0)[1], "3.5")
summary()
