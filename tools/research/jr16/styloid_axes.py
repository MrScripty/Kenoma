#!/usr/bin/env python3
"""Joint round 16 (R24a's styloid item): how far the atlas ulnar styloid stands beyond the head's central dome,
read along four axes.

    .tools/opensim-env/bin/python3 -I tools/research/jr16/styloid_axes.py      (numpy; seconds)

R24a quoted the atlas as 0.00 mm against the three CT wrists' 2.08 +/- 0.82 mm. The CT wrists are read along each
radius's own distal-shaft axis (joint round 13's rule); the atlas line R24a quoted (`../jr13/out_forearm_lengths.txt`)
was read along the seated forearm axis. This reads the atlas ulna (`FJ3391`, unshortened: the shortening and the
seat move the head rigidly) by the same rule, `forearm_lengths.central_dome` (the dome within 3 mm of the head's
centroid line against the ulna's most distal point), along: the atlas radius's distal-shaft axis (the CT rule), the
ulna's own principal axis (Martin's M1 extent), the seated forearm axis, and the radius frame's distal axis; on the
vertices and on 0.5 mm samples (as the CT and `../jr15/joint_fit.py`).
"""
import json
import os
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
for sub in ("r14", "jr13", "jr11"):
    sys.path.insert(0, os.path.join(HERE, "..", sub))
import atlas_obj  # noqa: E402
import forearm_lengths as FL  # noqa: E402
from druj_relation import densify  # noqa: E402

W = np.array([[0.0, -1.0, 0.0], [0.0, 0.0, 1.0], [-1.0, 0.0, 0.0]])  # world = W atlas


def main():
    V, F = atlas_obj.load("FJ3391")
    V = np.array(V, float)
    D = densify(V, np.array(F), 0.5)
    R, RF = atlas_obj.load("FJ3349")
    Rd = densify(np.array(R, float), np.array(RF), 0.5)
    with open(os.path.join(ROOT, "models/atlas/bodyparts3d/carpus_seating.json")) as fh:
        distal = np.array(json.load(fh)["rcs_axes_in_atlas"]["distal"])
    a_s = FL.shaft_axis(Rd, distal)
    _, a_u = FL.principal(D)
    a_u = a_u if a_u @ distal > 0 else -a_u
    with open(os.path.join(ROOT, "models/arm/elbow-seated.json")) as fh:
        seat = json.load(fh)["seating"]
    a_x = W.T @ (np.array(seat["ulna"]["rotation"]).T @ -np.array(seat["forearm_axis"]))
    a_x /= np.linalg.norm(a_x)
    print("axis | styloid tip beyond the central dome, 0.5 mm samples (vertices) | angle to the radius's shaft (deg)")
    for name, a in (("the radius's distal-shaft axis (the CT wrists' rule)", a_s), ("the ulna's principal axis", a_u),
                    ("the seated forearm axis", a_x), ("the radius frame's distal axis", distal)):
        print(f"{name} | {-FL.central_dome(D, a):.2f} ({-FL.central_dome(V, a):.2f}) | "
              f"{np.degrees(np.arccos(np.clip(a @ a_s, -1, 1))):.1f}")


if __name__ == "__main__":
    main()
