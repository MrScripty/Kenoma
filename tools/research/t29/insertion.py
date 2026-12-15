#!/usr/bin/env python3
"""Tissue round T29: where each flexor body's insertion lies against its
line muscle's, measured from the elbow's axis in the atlas pose (12°).

For each body: the centroid of its insertion's vertices
(`models/arm/tissue.json`), their distance from the elbow's axis
(`models/arm/arm.json`, the ulna's joint), the line muscle's last path
point on the same bone and its distance, and the gap between the two.

Run from the repository root: python3 tools/research/t29/insertion.py
(the standard library only).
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
ulna = next(b for b in arm["bodies"] if b["name"] == "ulna")
centre = ulna["joint_centre"]
axis = ulna["joints"][0]["axis"]
axis = [x / norm(axis) for x in axis]


def from_axis(p):
    v = sub(p, centre)
    along = dot(v, axis)
    return norm([x - along * a for x, a in zip(v, axis)])


lines = {m["name"]: m for m in arm["muscles"]}
for name in ("biceps_long", "biceps_short", "brachialis", "brachioradialis"):
    body = next(m for m in tissue["muscles"] if m["name"] == name)
    vertices = body["surface"]["vertices"]
    inserted = [vertices[i] for i in body["insertion"]["vertices"]]
    centroid = [sum(p[k] for p in inserted) / len(inserted) for k in range(3)]
    line_end = lines[name]["points"][-1]
    distances = [from_axis(p) * 1e3 for p in inserted]
    print(
        f"{name}: body insertion {len(inserted)} vertices on "
        f"{list(body['insertion']['on'].values())[0]}, centroid "
        f"{from_axis(centroid) * 1e3:.1f} mm from the axis "
        f"({min(distances):.1f}-{max(distances):.1f}); line's last point on "
        f"{line_end['body']} {from_axis(line_end['at']) * 1e3:.1f} mm; centroid "
        f"to that point {norm(sub(centroid, line_end['at'])) * 1e3:.1f} mm"
    )
