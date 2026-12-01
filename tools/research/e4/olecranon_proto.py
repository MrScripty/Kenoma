"""Prototype: the olecranon's back in the flexion plane, from the model's ulna (elbow round E4).

Usage: python -I olecranon_proto.py <repo root>

Reads models/arm/bones/ulna.obj (the ulna as the model draws it, atlas mm:
world = (-y, z, -x)) and models/arm/arm.json (the elbow axis, the triceps
insertions). Projects the ulna's surface near the triceps insertion onto the
plane across the flexion axis and prints its outline about the axis: how far
the bone reaches behind and above the axis at each bearing, so a wrapping
circle can be read off the bone. Nothing is fitted to a lever curve.
"""
import json
import sys

import numpy as np

root = sys.argv[1]
V = []
F = []
for line in open(f"{root}/models/arm/bones/ulna.obj"):
    if line.startswith("v "):
        x, y, z = map(float, line.split()[1:4])
        V.append((-y, z, -x))
    elif line.startswith("f "):
        F.append([int(t.split("/")[0]) - 1 for t in line.split()[1:4]])
V = np.array(V) * 1e-3
F = np.array(F)
arm = json.load(open(f"{root}/models/arm/arm.json"))
ulna = next(b for b in arm["bodies"] if b["name"] == "ulna")
P = np.array(ulna["joint_centre"])
a = np.array(ulna["joints"][0]["axis"])
a /= np.linalg.norm(a)
# plane frame: e1 anterior (world +x made square to the axis), e2 proximal
e1 = np.array([1.0, 0, 0]) - a * a[0]
e1 /= np.linalg.norm(e1)
e2 = np.cross(a, e1)
if e2[1] < 0:
    e2 = -e2
print("axis", a, "e1 (anterior)", e1, "e2 (proximal)", e2)
tip = np.array([0.0570246, 1.05245, 0.206537])
lm = {m["name"]: np.array(m["at"]) for m in arm["landmarks"]}
print("olecranon landmark", lm["olecranon"], "nearest ulna vertex", np.min(np.linalg.norm(V - lm["olecranon"], axis=1)) * 1e3, "mm")


def plane(p):
    r = p - P
    return np.array([r @ e1, r @ e2, r @ a])


ins = {}
for m in arm["muscles"]:
    if m["name"].startswith("triceps"):
        ins[m["name"]] = plane(np.array(m["points"][-1]["at"]))
        org = plane(np.array(m["points"][0]["at"]))
        print(f"{m['name']}: insertion (ant, prox, along axis) mm {np.round(ins[m['name']] * 1e3, 1)}; first point {np.round(org * 1e3, 1)}")
print("olecranon tip", np.round(plane(lm["olecranon"]) * 1e3, 1))

# dense surface samples
samples = []
for f in F:
    A, B, C = V[f]
    for u in np.linspace(0, 1, 7):
        for v in np.linspace(0, 1 - u, max(1, int(7 * (1 - u)))):
            samples.append(A + (B - A) * u + (C - A) * v)
S = np.array([plane(s) for s in samples])
zs = [v[2] for v in ins.values()]
zlo, zhi = min(zs) - 0.006, max(zs) + 0.006
slab = S[(S[:, 2] >= zlo) & (S[:, 2] <= zhi)]
print(f"slab along the axis {zlo * 1e3:.1f} to {zhi * 1e3:.1f} mm: {len(slab)} samples")
# outline: for each bearing (deg, 0 = anterior, 90 = proximal, 180 = posterior), the furthest reach
ang = np.degrees(np.arctan2(slab[:, 1], slab[:, 0])) % 360
rad = np.hypot(slab[:, 0], slab[:, 1])
print("bearing (0 ant, 90 prox, 180 post, 270 dist): furthest reach mm")
for b in range(60, 300, 10):
    m = (ang >= b - 5) & (ang < b + 5)
    if m.any():
        print(f"  {b:3d}: {rad[m].max() * 1e3:5.1f}")
np.save("/dev/null" if False else f"{root}/local/e4/olecranon_slab.npy", slab)
