#!/usr/bin/env python3
"""Atlas flexion axis, carrying angle, epicondylar width and forearm line (report R14m, sections 1.5 and 2).

No scratch script of this survived from round R14 (the numbers were printed by inline commands); the
definitions below were reconstructed from the report's wording and reproduce every printed value.

Inputs (committed):
- models/arm/elbow.json: `humeroulnar.axis`, the axis fitted to the trochlea and capitellum (world frame);
- models/atlas/bodyparts3d/landmarks.json: release-4.0 landmarks (atlas axes, m), turned into the world
  frame with atlas.rs `to_world_axes` (world x anterior, y superior, z lateral for the right arm).

Definitions:
- Humeral long axis: humeral head centre to the midpoint of the epicondyles.
- Ulnar long axis: trochlea centre to the ulnar styloid tip.
- Frontal plane: world y-z (anterior component dropped); transverse plane: world x-z (superior dropped).
- Axis to the epicondylar line: angle between the fitted axis and the medial-lateral epicondyle line.
- Carrying angle: humeral long axis against (a) epicondyle midpoint to the styloid midpoint, (b) the
  ulnar long axis, in the frontal plane.
- Forearm line: radial head centre to ulnar styloid tip, against the fitted axis (3-D).

    python3 -I tools/research/r14/r14m_axis.py

Expected output (report values in brackets; all reproduce):
    axis to humeral long axis, frontal 90.10 (90.1); axis to ulnar long axis, frontal 88.50 (88.5)
    axis to epicondylar line: frontal 3.51, transverse 0.79 (3.5, 0.8)
    carrying angle 1.32 (humerus vs epicondyles-wrist) and 1.59 (ulna) (1.3 and 1.6)
    transepicondylar width 63.83 mm (63.8); radial head centre - ulnar styloid line to axis 81.00 (81)
"""
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from r14m_lib import TO_WORLD, angle_deg, load_json, matvec, mid, norm, repo_root, sub  # noqa: E402


def drop(v, i):
    return [0.0 if k == i else x for k, x in enumerate(v)]


def acute(a):
    return min(a, 180.0 - a)


def main():
    root = repo_root()
    E = load_json(root, "models/arm/elbow.json")
    L = load_json(root, "models/atlas/bodyparts3d/landmarks.json")
    P = {(d["bone"], d["landmark"]): matvec(TO_WORLD, d["release4_mesh_m"]) for d in L["landmarks"]}
    ax = E["humeroulnar"]["axis"]
    HH = P["humerus", "humeral_head_centre"]
    ME, LE = P["humerus", "medial_epicondyle"], P["humerus", "lateral_epicondyle"]
    TC = P["humerus", "trochlea_centre"]
    US, RS = P["ulna", "ulnar_styloid_tip"], P["radius", "radial_styloid_tip"]
    RH = P["radius", "radial_head_centre"]
    EM = mid(ME, LE)
    hum = sub(HH, EM)
    uln = sub(TC, US)
    print(f"axis to humeral long axis, frontal plane: {angle_deg(drop(ax, 0), drop(hum, 0)):.2f} deg")
    print(f"axis to ulnar long axis (trochlea centre - ulnar styloid), frontal: {angle_deg(drop(ax, 0), drop(uln, 0)):.2f} deg")
    epi = sub(ME, LE)
    print(f"axis to epicondylar line: frontal {acute(angle_deg(drop(ax, 0), drop(epi, 0))):.2f}, "
          f"transverse {acute(angle_deg(drop(ax, 1), drop(epi, 1))):.2f} deg")
    print(f"carrying angle, frontal: humerus vs epicondyle midpoint - styloid midpoint "
          f"{angle_deg(drop(hum, 0), drop(sub(EM, mid(US, RS)), 0)):.2f} deg; humerus vs ulna {angle_deg(drop(hum, 0), drop(uln, 0)):.2f} deg")
    print(f"transepicondylar width {1e3 * norm(epi):.2f} mm")
    print(f"radial head centre - ulnar styloid tip line to the flexion axis (3-D): {angle_deg(ax, sub(RH, US)):.2f} deg")


if __name__ == "__main__":
    main()
