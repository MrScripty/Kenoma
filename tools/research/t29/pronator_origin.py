#!/usr/bin/env python3
"""Tissue round T29: where pronator teres is bound to the humerus, against
where it lies beside brachialis, in the atlas pose (the committed
`models/arm/tissue.json`, standard library only).

Prints the bound origin's extent up the humerus's axis (from the elbow's
centre, the arm.json landmark; positive up), and the pronator teres
vertices within 3 mm of a brachialis vertex with their height and their
distance from the nearest bound origin vertex.

Run from the repository root: python3 tools/research/t29/pronator_origin.py
"""
import json
import math


def sub(a, b):
    return [x - y for x, y in zip(a, b)]


def dot(a, b):
    return sum(x * y for x, y in zip(a, b))


def norm(a):
    return math.sqrt(dot(a, a))


tissue = json.load(open("models/arm/tissue.json"))
arm = json.load(open("models/arm/arm.json"))
marks = {m["name"]: m["at"] for m in arm["landmarks"]}
elbow, shoulder = marks["elbow_centre"], marks["shoulder_centre"]
up = sub(shoulder, elbow)
up = [x / norm(up) for x in up]


def height(p):
    return dot(sub(p, elbow), up) * 1e3


def body(name):
    return next(m for m in tissue["muscles"] if m["name"] == name)


pt, br = body("pronator_teres"), body("brachialis")
v = pt["surface"]["vertices"]
origin = [v[i] for i in pt["origin"]["vertices"]]
heights = sorted(height(p) for p in origin)
print(
    f"pronator teres origin: {len(origin)} vertices, area "
    f"{pt['origin']['area'] * 1e6:.0f} mm2, from {heights[0]:.1f} to "
    f"{heights[-1]:.1f} mm above the elbow's centre (median "
    f"{heights[len(heights) // 2]:.1f})"
)
brv = br["surface"]["vertices"]
near = []
for index, p in enumerate(v):
    gap = min(norm(sub(p, q)) for q in brv)
    if gap < 0.003:
        to_origin = min(norm(sub(p, q)) for q in origin)
        near.append((height(p), gap * 1e3, to_origin * 1e3, index))
near.sort()
print(f"pronator teres vertices within 3 mm of brachialis: {len(near)}")
for h, gap, to_origin, index in near:
    bound = "bound" if index in pt["origin"]["vertices"] else ""
    print(
        f"  vertex {index}: {h:+.1f} mm up, {gap:.1f} mm from brachialis, "
        f"{to_origin:.1f} mm from the bound origin {bound}"
    )
