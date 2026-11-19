"""Joint round 11: the distal radius-ulna relation, CT against the atlas.

On the Andreassen 2026 static CT surfaces (`andreassen2026data`, CC BY 4.0;
three healthy right wrists, participants 1 F 39 y, 2 M 38 y, 3 F 29 y; each
in the radius frame, +z distal) and on the atlas forearm in the seated pose
(BodyParts3D FJ3349, FJ3391; positions along the seated forearm axis):

- the distal radio-ulnar joint's least bone-to-bone distance (the ulnar head
  against the radius's sigmoid notch; cartilage included, as on CT);
- the ulnar variance as a bone-surface offset (constructed definition):
  how far the ulna's most distal point on its head (the styloid excluded:
  points more than 6 mm ulnar of the head's centroid in the plane square to
  the axis are dropped) lies proximal (-) or distal (+) of the radius's
  most distal point within 8 mm of the ulna (the sigmoid notch's distal
  rim, at the lunate fossa's ulnar corner);
- the least distance between the bones' surfaces at 10, 20 and 30 mm
  proximal of the ulnar head's most distal point.

Run: python3 -I druj_relation.py <worktree root>
numpy needed. Andreassen's STL loading is r19a's (`../r19a/r19a_lib.py`).
"""
import json
import os
import sys
from pathlib import Path

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "r19a"))
import r19a_lib as r19a  # noqa: E402

sys.path.insert(0, os.path.join(HERE, "..", "jr9"))
import forearm_paths as jr9  # noqa: E402


def least(a, b):
    best = np.inf
    for i in range(0, len(a), 1500):
        d = ((a[i:i + 1500, None, :] - b[None, :, :]) ** 2).sum(-1)
        best = min(best, float(np.sqrt(d.min())))
    return best


def densify(v, t, spacing):
    out = [v]
    for f in t:
        a, b, c = v[list(f)]
        n = int(np.ceil(max(np.linalg.norm(b - a), np.linalg.norm(c - a), np.linalg.norm(c - b)) / spacing))
        if n <= 1:
            continue
        i, j = np.meshgrid(np.arange(n + 1), np.arange(n + 1))
        keep = i + j <= n
        u, w = i[keep] / n, j[keep] / n
        out.append(a + np.outer(u, b - a) + np.outer(w, c - a))
    return np.concatenate(out)


def relation(radius, ulna, distal):
    """`distal`: unit vector towards the hand. Points in mm."""
    su, sr = ulna @ distal, radius @ distal
    head = ulna[su > su.max() - 15.0]
    centre = head.mean(0)
    off = head - centre
    off = off - np.outer(off @ distal, distal)
    dome = head[np.linalg.norm(off, axis=1) < 6.0]
    dome_tip = float((dome @ distal).max())
    # The radius within 8 mm of the ulna, near the joint.
    cand = radius[sr > dome_tip - 15.0]
    ulna_end = ulna[su > dome_tip - 25.0]
    keep = np.zeros(len(cand), bool)
    for i in range(0, len(cand), 1500):
        d = ((cand[i:i + 1500, None, :] - ulna_end[None, :, :]) ** 2).sum(-1)
        keep[i:i + 1500] = np.sqrt(d.min(1)) < 8.0
    near = cand[keep]
    rim = float((near @ distal).max())
    joint = least(radius[sr > dome_tip - 25.0], ulna[su > dome_tip - 25.0])
    gaps = {}
    for mm in (10.0, 20.0, 30.0):
        a = ulna[np.abs(su - (dome_tip - mm)) < 0.75]
        b = radius[np.abs(sr - (dome_tip - mm)) < 0.75]
        gaps[mm] = least(a, b) if len(a) and len(b) else float("nan")
    return dome_tip - rim, joint, gaps


def main():
    root = Path(sys.argv[1])
    data = root / "models/ct/andreassen2026"
    print("source, ulnar variance (mm, + ulna distal), DRUJ least gap (mm), least gap at 10 / 20 / 30 mm proximal")
    rows = []
    for p in r19a.PARTICIPANTS if hasattr(r19a, "PARTICIPANTS") else (1, 2, 3):
        rv, rt = r19a.load_stl(data, p, "Radius")
        uv, ut = r19a.load_stl(data, p, "Ulna")
        radius = densify(np.array(rv), np.array(rt), 1.0)
        ulna = densify(np.array(uv), np.array(ut), 1.0)
        var, joint, gaps = relation(radius, ulna, np.array([0.0, 0.0, 1.0]))
        rows.append((var, joint))
        print(f"andreassen2026 participant {p}: {var:+.2f}, {joint:.2f}, "
              + " / ".join(f"{g:.1f}" for g in gaps.values()))
    print(f"andreassen2026 mean: ulnar variance {np.mean([r[0] for r in rows]):+.2f} mm, DRUJ least gap {np.mean([r[1] for r in rows]):.2f} mm")

    seated = json.loads((root / "models/arm/elbow-seated.json").read_text())
    seat = seated["seating"]
    rot, tr = np.array(seat["ulna"]["rotation"]), np.array(seat["ulna"]["translation"])
    slide = np.array(seat["radius_slide"])
    axis = np.array(seat["forearm_axis"])
    ulna = 1e3 * (jr9.load_obj(root / jr9.ATLAS / "FJ3391.obj", 1.0e-3) @ rot.T + tr)
    radius = 1e3 * (jr9.load_obj(root / jr9.ATLAS / "FJ3349.obj", 1.0e-3) @ rot.T + tr + slide)
    var, joint, gaps = relation(radius, ulna, -axis)
    print(f"atlas (seated, reference rotation): {var:+.2f}, {joint:.2f}, " + " / ".join(f"{g:.1f}" for g in gaps.values()))


if __name__ == "__main__":
    main()
