"""Joint round 10: the atlas forearm's interosseous space, by level.

For the atlas radius (FJ3349) and ulna (FJ3391) in the seated pose of
models/arm/elbow-seated.json, at each level along the seated forearm axis
(as % of the ulna's length from its distal end), the least distance between
the two bones' surfaces in a 3 mm slab: the crest-to-crest width that the
interosseous membrane spans. Printed in the reference pose (the atlas's
supination, forearm_pronation = reference_angle) and turned to neutral
(forearm_pronation = 0) and to 60 deg of pronation about the seated forearm
axis, positive towards pronation as the model's coordinate.

Run: python3 -I interosseous_space.py <worktree root>
numpy needed. Reuses jr9's mesh sampling.
"""
import json
import os
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "jr9"))
import forearm_paths as jr9  # noqa: E402


def turn(points, centre, axis, angle):
    k = axis / np.linalg.norm(axis)
    p = points - centre
    c, s = np.cos(angle), np.sin(angle)
    return centre + p * c + np.cross(k, p) * s + np.outer(p @ k, k) * (1 - c)


def least_gap(a, b):
    best = np.inf
    for i in range(0, len(a), 1500):
        d = ((a[i:i + 1500, None, :] - b[None, :, :]) ** 2).sum(-1)
        best = min(best, float(np.sqrt(d.min())))
    return best


def main():
    root = Path(sys.argv[1])
    seated = json.loads((root / "models/arm/elbow-seated.json").read_text())
    arm = json.loads((root / "models/arm/arm.json").read_text())
    reference = next(j["reference_angle"] for b in arm["bodies"] for j in b.get("joints", [])
                     if j["coordinate"] == "forearm_pronation")
    seat = seated["seating"]
    rot, tr = np.array(seat["ulna"]["rotation"]), np.array(seat["ulna"]["translation"])
    slide = np.array(seat["radius_slide"])
    axis = np.array(seat["forearm_axis"])
    centre = np.array(seat["forearm_point"])
    ulna = jr9.load_obj(root / jr9.ATLAS / "FJ3391.obj", 1.0e-3) @ rot.T + tr
    radius0 = jr9.load_obj(root / jr9.ATLAS / "FJ3349.obj", 1.0e-3) @ rot.T + tr + slide
    su = ulna @ axis
    lo, hi = su.min(), su.max()
    poses = {
        f"reference ({np.degrees(reference):+.0f} deg)": radius0,
        "neutral (0 deg)": turn(radius0, centre, axis, -reference),
        "60 deg pronation": turn(radius0, centre, axis, np.radians(60.0) - reference),
    }
    print("level (% ulna from distal): least radius-ulna surface distance (mm) per pose")
    for pct in range(20, 81, 5):
        level = lo + pct / 100 * (hi - lo)
        row = []
        for name, radius in poses.items():
            a = ulna[np.abs(su - level) < 1.5e-3]
            b = radius[np.abs(radius @ axis - level) < 6e-3]
            row.append(f"{name} {1e3 * least_gap(a, b):5.1f}")
        print(f"{pct:3d} %: " + "; ".join(row))


if __name__ == "__main__":
    main()
