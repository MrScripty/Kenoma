#!/usr/bin/env python3
"""Joint round 16 (R24b's olecranon): where the olecranon's tip meets the humerus as the elbow extends.

    python3 -I tools/research/jr16/olecranon_stop.py [--extension MM ...]

The model has no bony contact behind the elbow: extension stops at `elbow_flexion`'s range, -0.8 deg
(`cdc-normal-rom`), and the notch's contact patch covers the trochlear notch only. In the body the olecranon's tip
enters the olecranon fossa in full extension. This turns the seated ulna (the atlas ulna, its olecranon's tip region
extended by the arm builder's rule, `crates/arm_builder/src/ulna_length.rs` `OLECRANON_REACH`, then moved by the
seating, `models/arm/elbow-seated.json`) about the elbow's hinge (`models/arm/arm.json`, the ulna's
`elbow_flexion` joint) from the atlas's 12 deg towards hyperextension, and prints the least bone-to-bone space
between the olecranon's proximal 8 mm (beyond its tip) and the humerus (its distal 60 mm) by carpus round 1's
closest-surface gap (`carpus_reseat.gap`; negative: the deepest vertex inside the other bone). The tip's distance
from the hinge and its angle about it are printed for each extension. Standard library only; about two minutes per
extension.
"""
import json
import math
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(HERE, "..", "carpus1"))
sys.path.insert(0, HERE)
import carpus_reseat as C  # noqa: E402
import druj_rotation as D  # noqa: E402

L = C.L
REACH_MM, INNER_MM, OUTER_MM = 8.0, 15.0, 16.0  # crates/arm_builder/src/ulna_length.rs OLECRANON_REACH, _INNER, _OUTER
HUMERUS = "FJ3368"


def main():
    extensions = [0.0, 3.12]
    if "--extension" in sys.argv:
        extensions = [float(x) for x in sys.argv[sys.argv.index("--extension") + 1:]]
    with open(os.path.join(ROOT, "models", "atlas", "bodyparts3d", "landmarks.json")) as fh:
        marks = {e["landmark"]: [1000.0 * x for x in e["release4_mesh_m"]]
                 for e in json.load(fh)["landmarks"] if "release4_mesh_m" in e}
    tip, styloid = marks["olecranon_tip"], marks["ulnar_styloid_tip"]
    trochlea, capitellum = marks["trochlea_centre"], marks["capitellum_centre"]
    elbow_axis = L.unit(L.sub(capitellum, trochlea))
    along = L.unit(L.sub(styloid, tip))
    with open(os.path.join(ROOT, "models", "arm", "elbow-seated.json")) as fh:
        seating = json.load(fh)["seating"]
    with open(os.path.join(ROOT, "models", "arm", "arm.json")) as fh:
        arm = json.load(fh)
    ulna_body = next(b for b in arm["bodies"] if b["name"] == "ulna")
    hinge = ulna_body["joints"][0]
    reference = math.degrees(hinge["reference_angle"])
    lo = math.degrees(hinge["range"][0])
    # world (m) <-> atlas (mm)
    R, t = seating["ulna"]["rotation"], seating["ulna"]["translation"]
    centre_a = L.matvec(D.WT, L.scale(ulna_body["joint_centre"], 1e3))
    axis_a = L.unit(L.matvec(D.WT, hinge["axis"]))
    # the seating's move in atlas mm: p' = W^T (R (W p) / 1e3 + t) 1e3
    Ra = L.matmul(D.WT, L.matmul(R, D.W))
    ta = L.matvec(D.WT, L.scale(t, 1e3))
    hv, hf = C.atlas_obj.load(HUMERUS)
    hv = [tuple(v) for v in hv]
    hdist = max(v[2] for v in hv)  # atlas z up: the humerus's distal end has the least z
    hmin = min(v[2] for v in hv)
    humerus = C.Mesh(hv, [f for f in hf if all(hv[i][2] < hmin + 60.0 for i in f)])
    uv, uf = C.atlas_obj.load(C.ATLAS["Ulna"])
    print(f"hinge reference {reference:.1f} deg; range from {lo:.1f} deg (extension limit); the olecranon's tip region "
          f"{REACH_MM:.0f} mm; humerus clipped to its distal 60 mm ({hdist - hmin:.0f} mm long)")
    for extension in extensions:
        moved = []
        for v in uv:
            s = L.dot(L.sub(v, tip), along)
            q = L.sub(v, trochlea)
            rho = L.norm(L.sub(q, L.scale(elbow_axis, L.dot(q, elbow_axis))))
            w = min(1.0, max(0.0, 1.0 - s / REACH_MM)) * min(1.0, max(0.0, (rho - INNER_MM) / (OUTER_MM - INNER_MM)))
            moved.append(tuple(L.sub(v, L.scale(along, extension * w))))
        seated = [L.add(L.matvec(Ra, v), ta) for v in moved]
        tip_moved = L.add(L.matvec(Ra, L.sub(tip, L.scale(along, extension))), ta)
        keep = [L.dot(L.sub(v, tip_moved), L.matvec(Ra, along)) < 8.0 + extension for v in seated]
        print(f"\nolecranon extended {extension:.2f} mm: flexion (deg) | least space to the humerus (mm) | tip from the "
              f"hinge (mm)")
        first = None
        for angle in [reference] + [a for a in range(10, -14, -2)]:
            Rz = D.rodrigues(axis_a, math.radians(angle - reference))
            shift = L.sub(centre_a, L.matvec(Rz, centre_a))
            pts = [L.add(L.matvec(Rz, v), shift) for v in seated]
            mesh = C.Mesh(pts, [f for f in uf if all(keep[i] for i in f)])
            g = C.gap(humerus, mesh)[0]
            tp = L.add(L.matvec(Rz, tip_moved), shift)
            q = L.sub(tp, centre_a)
            radial = L.norm(L.sub(q, L.scale(axis_a, L.dot(q, axis_a))))
            print(f"  {angle:+6.1f} | {g:+.2f} | {radial:.2f}", flush=True)
            if first is None and g <= 0.0:
                first = angle
        print(f"  bone meets bone at {first if first is not None else 'none down to -12'} deg"
              f"{'' if first is None else ''} (the model's extension limit {lo:.1f} deg)")


if __name__ == "__main__":
    main()
