"""Joint round 11: where the radius's distal restraints attach on the atlas bones.

The membrane's fibres that run the other way from the central band (their
ulnar end proximal of their radial end), so that a radius moving away from
the elbow stretches them (`noda2009`, abstract, 30 embalmed forearms:
attachment centres as % of each bone's length from its distal end; fibre
sense confirmed by `carrillo2020`, full, signed angles; `poitevin2008`,
abstract, sectioning; `tubbs2007`, abstract, the cord tautens under distal
traction of the radius):

- the proximal oblique cord (Weitbrecht's cord): ulna 80 %, radius 79 %;
- the dorsal oblique accessory cord: ulna 64 %, radius 62 %;
- the distal oblique bundle: ulna 15 %, radius 10 %.

Each end is the bone's surface point at its level nearest the other bone's
shaft line (its interosseous border), the rule of `../jr9/forearm_paths.py`
(constructed). Adds them as `restraints` to models/arm/elbow-forearm-paths.json
(with --write), keeping everything else in the file as it is.

Run: python3 -I forearm_restraints.py <worktree root> [--write]
numpy needed.
"""
import json
import os
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "jr9"))
import forearm_paths as jr9  # noqa: E402
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "ownmesh4"))
import variant_bones as VB  # noqa: E402

NODA = {
    "oblique_cord": {"ulna": 0.80, "radius": 0.79},
    "dorsal_oblique_accessory_cord": {"ulna": 0.64, "radius": 0.62},
    "distal_oblique_bundle": {"ulna": 0.15, "radius": 0.10},
}


def main():
    root = Path(sys.argv[1])
    seated = json.loads((Path(VB.arm_path("elbow-seated.json"))).read_text())
    seat = seated["seating"]
    rot, tr = np.array(seat["ulna"]["rotation"]), np.array(seat["ulna"]["translation"])
    slide = np.array(seat["radius_slide"])
    axis = np.array(seat["forearm_axis"])  # towards the elbow
    ulna = jr9.load_obj(root / jr9.ATLAS / "FJ3391.obj") @ rot.T + tr
    radius = jr9.load_obj(root / jr9.ATLAS / "FJ3349.obj") @ rot.T + tr + slide
    ends, lines = {}, {}
    for name, vs in (("radius", radius), ("ulna", ulna)):
        s = vs @ axis
        ends[name] = (s.min(), s.max())
        lo, hi = ends[name]
        lines[name] = jr9.shaft_line(vs, axis, lo + 0.2 * (hi - lo), lo + 0.8 * (hi - lo))
    rods = []
    for part, at in NODA.items():
        pts = {}
        for name, vs, other in (("radius", radius, "ulna"), ("ulna", ulna, "radius")):
            lo, hi = ends[name]
            p, _ = jr9.nearest_to_line(vs, axis, lo + at[name] * (hi - lo), lines[other])
            pts[name] = p
        v = pts["ulna"] - pts["radius"]
        length = np.linalg.norm(v)
        along = v @ axis
        angle = np.degrees(np.arccos(abs(along) / length))
        print(f"{part}: length {1e3 * length:.1f} mm, {angle:.1f} deg from the forearm axis; "
              f"ulnar end {1e3 * along:+.1f} mm towards the elbow of the radial end; "
              f"axial share of a rod's stiffness cos^2 = {np.cos(np.radians(angle)) ** 2:.2f}")
        rods.append({"name": part, "on_radius": list(pts["radius"]), "on_ulna": list(pts["ulna"])})
    if "--write" in sys.argv:
        path = Path(VB.arm_path("elbow-forearm-paths.json"))
        out = json.loads(path.read_text())
        out["restraints"] = rods
        out["note"] = (out["note"].rstrip(".") + "; restraints (the distal restraints of the radius, noda2009's "
                       "attachment centres) added by tools/research/jr11/forearm_restraints.py (joint round 11).")
        path.write_text(json.dumps(out, indent=2) + "\n")
        print(f"wrote {path}")


if __name__ == "__main__":
    main()
