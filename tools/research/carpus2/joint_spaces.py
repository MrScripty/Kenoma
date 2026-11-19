#!/usr/bin/env python3
"""Carpus round 2, item 1: the carpal joint spaces of the built model, with the hand seated.

    python3 -I tools/research/carpus2/joint_spaces.py

Reads models/arm/arm.json, places every atlas bone the definition places (`carpus.seated`, world frame, metres)
back in atlas millimetres, and measures the 17 neighbouring joint spaces of carpus round 1 (signed closest surface
distance, `carpus_reseat.gap`) against their CT windows (smallest to largest of the three participants' static CT,
`carpus_seating.json`, adopted.gaps_mm), and the carpometacarpal joints with the metacarpals where the model now
draws them. Exit status 1 if a joint space lies outside its window or the hand is not seated. Standard library only;
about two minutes.
"""

import json
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(HERE, "..", "carpus1"))
sys.path.insert(0, os.path.join(HERE, "..", "r19a"))
sys.path.insert(0, os.path.join(HERE, "..", "r14"))
import atlas_obj  # noqa: E402
import carpus_reseat as C  # noqa: E402

# world = W atlas (atlas axes to world axes, crates/arm_builder/src/atlas.rs)
W = [[0.0, -1.0, 0.0], [0.0, 0.0, 1.0], [-1.0, 0.0, 0.0]]


def transpose(m):
    return [list(r) for r in zip(*m)]


def matmul(a, b):
    return [[sum(a[i][k] * b[k][j] for k in range(3)) for j in range(3)] for i in range(3)]


def matvec(a, v):
    return [sum(a[i][k] * v[k] for k in range(3)) for i in range(3)]


def main():
    with open(os.path.join(ROOT, "models", "arm", "arm.json")) as fh:
        arm = json.load(fh)
    carpus = arm.get("carpus") or {}
    if not carpus.get("hand_seated"):
        print("the hand is not seated in arm.json")
        return 1
    with open(C.OUT) as fh:
        seating = json.load(fh)
    windows = seating["adopted"]["gaps_mm"]
    Wt = transpose(W)
    placed = {}
    for bone in carpus["seated"]:
        # atlas: R_a = Wᵀ R_w W, t_a = Wᵀ t_w · 1000
        placed[bone["mesh"]] = (matmul(matmul(Wt, bone["rotation"]), W),
                                [1000.0 * x for x in matvec(Wt, bone["translation"])])
    meshes = {}
    for name, fid in list(C.ATLAS.items()) + list(C.METACARPALS.items()):
        V, F = atlas_obj.load(fid)
        mesh = C.Mesh(V, F)
        if fid in placed:
            R, t = placed[fid]
            mesh = mesh.moved(R, t)
        elif name not in C.FIXED:
            print(f"{name} ({fid}) is not placed by the model")
            return 1
        meshes[name] = mesh
    bad = 0
    print("joint space: model (mm) | CT window | inside")
    for pair, entry in windows.items():
        a, b = pair.split("-")
        g = C.gap(meshes[a], meshes[b])[0]
        low, high = entry["window"]
        inside = low - 0.005 <= g <= high + 0.005
        bad += not inside
        print(f"{pair}: {g:.2f} | {low:.2f}-{high:.2f} | {'yes' if inside else 'NO'}")
    print(f"{len(windows) - bad} of {len(windows)} joint spaces inside their windows")
    print("carpometacarpal joint: model (mm), metacarpals moved with the hand (no CT window)")
    for a, b in C.CMC:
        print(f"{a}-{b}: {C.gap(meshes[a], meshes[b], margin=3.0)[0]:.2f}")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
