#!/usr/bin/env python3
"""Joint round J27: could the seat, rather than the atlas ulna's shape, put its diaphysis into varus? A rough
sensitivity, printed only.

    .tools/seg-env/bin/python -I tools/research/j27/ulna_valgus_seat.py <worktree root>

Report: docs/plans/accurate-arm-baseline/reports/joints-j27.md, section 1.4.

The seated atlas ulna (models/arm/elbow-seated.json) is turned into valgus about the anterior direction (the ulna's
diaphysis crossed with the flexion axis) through the centroid of its notch's points (the ulna's surface within 4 mm
of the humerus, within 16 mm of the flexion axis, on the trochlea's side of the capitellum). For each turn: the
flexion axis's medial end against the ulna's diaphysis (b2', `axis_shaft.py`'s rule; the donors read 95.5 +/- 4.4)
and the notch points' distances from the humerus's surface, their mean and their scatter about the mean (the seat's
own measure; the atlas notch's noise is about 0.5 mm, R14m). Rough: the turn is about a fixed point, not re-seated,
so the mean distance drifts; only the scatter is read.
"""
import json
import sys
from pathlib import Path

import numpy as np
from scipy.spatial import cKDTree

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent / "r52a"))
sys.path.insert(0, str(HERE))
import axis_shaft as j27  # noqa: E402
import capitellum_axis as r52a  # noqa: E402


def main():
    root = Path(sys.argv[1]).resolve()
    seat = json.loads((root / "models/arm/elbow-seated.json").read_text())
    s = seat["seating"]
    rot, tr = np.array(s["ulna"]["rotation"]), 1e3 * np.array(s["ulna"]["translation"])
    H = r52a.sample(*r52a.read_obj(root / r52a.ATLAS / "FJ3368.obj"), spacing=0.3)
    U = r52a.sample(*r52a.read_obj(root / r52a.ATLAS / "FJ3391.obj")) @ rot.T + tr
    ax = j27.unit(np.array(seat["humeroulnar"]["axis"]))
    p = 1e3 * np.array(seat["humeroulnar"]["axis_point"])
    tree = cKDTree(H)
    notch = U[tree.query(U)[0] < 4.0]
    q = notch - p
    along = q @ ax
    radial = np.linalg.norm(q - np.outer(along, ax), axis=1)
    cap_along = (1e3 * np.array(seat["humeroradial"]["centre"]) - p) @ ax
    notch = notch[(radial < 16.0) & (along < cap_along - 6.0)]
    am = json.loads((root / "tools/research/ownmesh1/out/atlas_measure.json").read_text())
    Y = np.array(am["isb_frames"]["humerus"])[:3, 1]
    a, *_ = j27.shaft_line(U, *j27.ULNA_WINDOW, -Y)
    k = j27.unit(np.cross(a, ax))
    K = np.array([[0, -k[2], k[1]], [k[2], 0, -k[0]], [-k[1], k[0], 0]])
    centre = notch.mean(0)
    print(f"notch points {len(notch)}")
    for deg in (-4, 0, 4, 8, 12):
        t = np.radians(deg)
        R = np.eye(3) + np.sin(t) * K + (1 - np.cos(t)) * K @ K
        d = tree.query((notch - centre) @ R.T + centre)[0]
        print(f"turned {deg:+d} deg: b2' {j27.frontal_angle(-ax, R @ a):.1f} deg; notch distance mean {d.mean():.2f}, "
              f"scatter about the mean {d.std():.2f} mm")


if __name__ == "__main__":
    main()
