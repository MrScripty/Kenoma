"""The olecranon's outline about the flexion axis on the MULTIS mean ulna and the atlas ulna (elbow round E4).

Usage: python -I mean_olecranon.py <repo root>

Prints, for each bone, the convex outline of the ulna within +-11.85 mm
(half keener2010's tendon width) of the olecranon tip's level along the
flexion axis, in the plane across the axis (mm; u towards the tip), as
bearing from the tip and distance from the axis, so the shape of the
corner the triceps tendon wraps can be judged on a fine mesh (the mean
ulna, 6,000 vertices) beside the model's coarse one (500 vertices).
"""
import json
import struct
import sys

import numpy as np
from scipy.spatial import ConvexHull

root = sys.argv[1]
amap = json.load(open(f"{root}/models/imaging/multis-invitro/shape/stage3/atlas_map.json"))


def read_ply(path):
    raw = open(path, "rb").read()
    head, body = raw.split(b"end_header\n", 1)
    nv = int([l for l in head.split(b"\n") if l.startswith(b"element vertex")][0].split()[-1])
    return np.frombuffer(body[: nv * 12], dtype="<f4").reshape(nv, 3).astype(float)


def outline(V, elbow, axis, tip, label):
    axis = axis / np.linalg.norm(axis)
    flat = lambda v: v - np.outer(v @ axis, axis) if v.ndim == 2 else v - axis * (v @ axis)
    u = flat(tip - elbow)
    u /= np.linalg.norm(u)
    v = np.cross(axis, u)
    lvl = (tip - elbow) @ axis
    R = V - elbow
    keep = np.abs(R @ axis - lvl) <= 11.85
    P = np.c_[R[keep] @ u, R[keep] @ v]
    H = P[ConvexHull(P).vertices]
    print(f"{label}: tip {np.linalg.norm(flat(tip - elbow)):.1f} mm from the axis; outline near the tip "
          "(bearing from the tip in deg, distance from the axis mm):")
    b = np.degrees(np.arctan2(H[:, 1], H[:, 0]))
    order = np.argsort(b)
    for k in order:
        if -70 <= b[k] <= 120:
            print(f"   {b[k]:7.1f} {np.hypot(*H[k]):6.1f}   ({H[k][0]:6.1f}, {H[k][1]:6.1f})")


# mean ulna, placed in the world
Vm = read_ply(f"{root}/models/imaging/multis-invitro/shape/stage3/ulna_mean.ply")
T = np.array(amap["bones"]["ulna"]["placement_world_mm"])
Vm = Vm @ T[:3, :3].T + T[:3, 3]
ax = amap["elbow_axis_world_mm"]["mean"]
cap, tro = np.array(ax["capitellum_centre"]), np.array(ax["trochlea_centre"])
tipm = np.array(amap["bones"]["ulna"]["landmarks_world_mm"]["olecranon_tip"]["mean"])
outline(Vm, (cap + tro) / 2, cap - tro, tipm, "mean ulna")
# atlas ulna as the model draws it (atlas mm: world = (-y, z, -x))
Va = []
for line in open(f"{root}/models/arm/bones/ulna.obj"):
    if line.startswith("v "):
        x, y, z = map(float, line.split()[1:4])
        Va.append((-y, z, -x))
Va = np.array(Va)
arm = json.load(open(f"{root}/models/arm/arm.json"))
ulna = next(b for b in arm["bodies"] if b["name"] == "ulna")
tipa = np.array(next(m for m in arm["landmarks"] if m["name"] == "olecranon")["at"]) * 1e3
outline(Va, np.array(ulna["joint_centre"]) * 1e3, np.array(ulna["joints"][0]["axis"]), tipa, "model ulna (atlas)")
