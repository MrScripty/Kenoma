"""Joint round 12: how far the constructed ulnar variance depends on its rule.

Joint round 11's rule (`../jr11/druj_relation.py`) reads the atlas at
+4.26 mm and the three Andreassen 2026 wrists at -0.5 to -1.5 mm; the arm
builder's rougher rule (`crates/arm_builder/src/elbow/seating.rs`, the
fitted head sphere) reads the atlas at +1.2 mm. This re-reads the atlas and
the three wrists with the styloid cut at 4, 6 and 8 mm from the head's
centroid and the notch's rim taken within 6, 8 and 10 mm of the ulna, and
prints the atlas against each wrist under each rule, so that the atlas's
offset from the wrists can be judged apart from the rule.

Run: python3 -I variance_sensitivity.py <worktree root>   (numpy needed)
"""
import json
import os
import sys
from pathlib import Path

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "jr11"))
import druj_relation as jr11  # noqa: E402


def variance(radius, ulna, distal, styloid_cut, reach):
    su, sr = ulna @ distal, radius @ distal
    head = ulna[su > su.max() - 15.0]
    off = head - head.mean(0)
    off = off - np.outer(off @ distal, distal)
    dome = head[np.linalg.norm(off, axis=1) < styloid_cut]
    tip = float((dome @ distal).max())
    cand = radius[sr > tip - 15.0]
    end = ulna[su > tip - 25.0]
    keep = np.zeros(len(cand), bool)
    for i in range(0, len(cand), 1500):
        d = ((cand[i:i + 1500, None, :] - end[None, :, :]) ** 2).sum(-1)
        keep[i:i + 1500] = np.sqrt(d.min(1)) < reach
    return tip - float((cand[keep] @ distal).max())


def main():
    root = Path(sys.argv[1])
    data = root / "models/ct/andreassen2026"
    sets = []
    for p in (1, 2, 3):
        rv, rt = jr11.r19a.load_stl(data, p, "Radius")
        uv, ut = jr11.r19a.load_stl(data, p, "Ulna")
        sets.append((f"andreassen2026 participant {p}",
                     jr11.densify(np.array(rv), np.array(rt), 1.0),
                     jr11.densify(np.array(uv), np.array(ut), 1.0),
                     np.array([0.0, 0.0, 1.0])))
    seated = json.loads((root / "models/arm/elbow-seated.json").read_text())
    seat = seated["seating"]
    rot, tr = np.array(seat["ulna"]["rotation"]), np.array(seat["ulna"]["translation"])
    slide = np.array(seat["radius_slide"])
    axis = np.array(seat["forearm_axis"])
    ulna = 1e3 * (jr11.jr9.load_obj(root / jr11.jr9.ATLAS / "FJ3391.obj", 1.0e-3) @ rot.T + tr)
    radius = 1e3 * (jr11.jr9.load_obj(root / jr11.jr9.ATLAS / "FJ3349.obj", 1.0e-3) @ rot.T + tr + slide)
    sets.append(("atlas (seated)", radius, ulna, -axis))
    print("rule (styloid cut mm, rim reach mm): " + "; ".join(name for name, *_ in sets) + "; atlas minus wrists' mean")
    for cut in (4.0, 6.0, 8.0):
        for reach in (6.0, 8.0, 10.0):
            values = [variance(r, u, d, cut, reach) for _, r, u, d in sets]
            print(f"({cut:.0f}, {reach:.0f}): " + ", ".join(f"{v:+.2f}" for v in values)
                  + f"; {values[-1] - np.mean(values[:-1]):+.2f}")


if __name__ == "__main__":
    main()
