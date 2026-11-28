#!/usr/bin/env python3
"""Joint round 17: the distal radio-ulnar joint's bone-to-bone space through rotation, on the model's bones (numpy).

    .tools/opensim-env/bin/python3 -I tools/research/jr17/druj_space.py

A check of `geometry.py`'s frames against joint round 16's `druj_rotation.py` (out_druj_rotation.txt): the seated
radius turned rigidly about the seated forearm axis, the least signed space between dense surface samples of the
two distal ends (negative: overlap).
"""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import geometry as G  # noqa: E402


def main():
    (u, uf), (r, rf), _ = G.seated_bones()
    s = G.seating()
    point, axis = np.array(s["forearm_point"]), np.array(s["forearm_axis"])
    axis /= np.linalg.norm(axis)
    _, joint = G.arm_joint("radius", "forearm_pronation")
    ref = np.degrees(joint["reference_angle"])
    lo, hi = np.degrees(joint["range"])
    # The distal 40 mm of each bone along the axis (the axis points towards the elbow).
    keep_u = np.all((u[uf] @ axis) < min(u @ axis) + 0.040, axis=1)
    keep_r = np.all((r[rf] @ axis) < min(r @ axis) + 0.040, axis=1)
    UP, _, UN = G.samples(u, uf, 3, keep_u)
    RP, _, RN = G.samples(r, rf, 3, keep_r)
    print(f"reference {ref:.2f} deg; ulna samples {len(UP)}, radius samples {len(RP)}")
    print("rotation (deg) | least space (mm): radius from ulna / ulna from radius")
    for angle in sorted(set([lo, ref, hi] + list(range(-85, 80, 5)))):
        if angle < lo - 1e-9 or angle > hi + 1e-9:
            continue
        Rz = G.rodrigues(axis, np.radians(angle - ref))
        P = (Rz @ (RP - point).T).T + point
        N = (Rz @ RN.T).T
        g1, _ = G.signed_gap(P, UP, UN)
        g2, _ = G.signed_gap(UP, P, N)
        print(f"{angle:+7.2f} | {1e3 * g1.min():+.2f} / {1e3 * g2.min():+.2f}", flush=True)


if __name__ == "__main__":
    main()
