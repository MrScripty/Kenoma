#!/usr/bin/env python3
"""Joint round 15, item 4: pronator quadratus's attachments in the atlas against the measured ones.

    python3 -I tools/research/jr15/pq_attachments.py     (numpy)

The atlas muscle (FJ1503) and bones (FJ3349 radius, FJ3391 ulna) are sampled 0.5 mm apart; a muscle point within
2 mm of a bone (the builder's contact reach) is on that bone's attachment. Prints each attachment's length along the
bone (its extent along the bone's principal axis) and its proximal edge's distance from the bone's distal end, the
muscle's width across the forearm, and its thickness over the ulna, against `zeybek2025` (radius attachment length:
female median 44.56 mm, n 16; male 51.19 mm, n 28; full).
"""
import os
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "r14"))
sys.path.insert(0, os.path.join(HERE, "..", "jr11"))
import atlas_obj  # noqa: E402
from druj_relation import densify  # noqa: E402


def points(fid, spacing=0.5):
    V, F = atlas_obj.load(fid)
    return densify(np.array(V, float), np.array(F), spacing)


def nearest(P, Q):
    d = np.empty(len(P))
    for i in range(0, len(P), 1000):
        d[i:i + 1000] = np.sqrt(((P[i:i + 1000, None, :] - Q[None, :, :]) ** 2).sum(-1)).min(1)
    return d


def main():
    pq = points("FJ1503")
    for name, fid in (("radius", "FJ3349"), ("ulna", "FJ3391")):
        bone = points(fid, 1.0)
        c = bone.mean(0)
        _, _, vt = np.linalg.svd(bone - c, full_matrices=False)
        axis = vt[0] if vt[0][2] > 0 else -vt[0]  # atlas z is up: + towards the elbow
        lo_bone = (bone - c) @ axis
        near = bone[np.abs(lo_bone - lo_bone.min()) < 80.0]
        on = pq[nearest(pq, near) < 2.0]
        s = (on - c) @ axis
        print(f"{name}: attachment length along the bone {s.max() - s.min():.1f} mm; from the bone's distal end "
              f"{s.min() - lo_bone.min():.1f} to {s.max() - lo_bone.min():.1f} mm")
    print(f"muscle: {len(pq)} points; extent {np.ptp(pq, 0).round(1)} mm (atlas x, y, z)")
    print("zeybek2025 (full): radius attachment length, median, female 44.56 mm (n 16), male 51.19 mm (n 28)")


if __name__ == "__main__":
    main()
