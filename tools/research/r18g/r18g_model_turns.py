#!/usr/bin/env python3
"""R18g: how far each line-model tendon turns at its holding points, in the reference pose.

Report: docs/plans/accurate-arm-baseline/reports/r18g-tendon-sheaths.md, section 5.

Reads the committed model `models/arm/arm.json` (checks its sha256 first) and prints, for every
muscle with a holding (via) point, the angle between the incoming and outgoing straight segments at
each intermediate point. Wrapping cylinders and spheres add turn of their own that this does not
count, and the pose is the file's reference pose only, so these are lower bounds on the arc a
sheath would see at that pose. Checked values are the ones the report prints.

    python3 -I tools/research/r18g/r18g_model_turns.py
"""
import hashlib
import json
import math
import os
import sys

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "r14"))
import arith  # noqa: E402

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "..")
PATH = os.path.join(ROOT, "models", "arm", "arm.json")
SHA = "ed1c0f78b694fa52966937dc4eec25a4eb245e8ea39b0fe966991760e128fef5"

data = open(PATH, "rb").read()
got = hashlib.sha256(data).hexdigest()
if got != SHA:
    print(f"arm.json sha256 {got} differs from {SHA}: the model changed; rerun and update the report")
    sys.exit(1)
model = json.loads(data)


def turn(a, b, c):
    u = [b[i] - a[i] for i in range(3)]
    v = [c[i] - b[i] for i in range(3)]
    cos = sum(u[i] * v[i] for i in range(3)) / math.sqrt(sum(x * x for x in u) * sum(x * x for x in v))
    return math.degrees(math.acos(max(-1.0, min(1.0, cos))))


turns = {}
for m in model["muscles"]:
    pts = [p["at"] for p in m["points"]]
    t = [turn(pts[i - 1], pts[i], pts[i + 1]) for i in range(1, len(pts) - 1)]
    if t:
        turns[m["name"]] = t
        bodies = [p["body"] for p in m["points"]]
        print(f"{m['name']:40s} {'-'.join(bodies):28s} " + ", ".join(f"{x:.1f}" for x in t))

printed = {
    "biceps_long": ["42.9"],
    "extensor_carpi_ulnaris": ["15.6"],
    "extensor_digitorum": ["6.9", "25.6"],
    "extensor_pollicis_longus": ["26.2"],
    "abductor_pollicis_longus": ["17.8"],
    "extensor_pollicis_brevis": ["24.4"],
    "flexor_pollicis_longus": ["6.0", "28.8"],
    "flexor_digitorum_profundus": ["6.4", "8.2"],
    "flexor_digitorum_superficialis": ["3.6", "4.1"],
    "flexor_carpi_radialis": ["9.9"],
}
for name, vals in printed.items():
    for i, v in enumerate(vals):
        arith.check(f"{name} turn at holding point {i + 1} (deg)", turns[name][i], v)
arith.summary()
