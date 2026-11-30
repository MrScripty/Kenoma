"""Joint round 10: the membrane's central band at its measured angle.

Rewrites models/arm/elbow-forearm-paths.json (read by
biomech_arm::forearm_paths) from joint round 9's construction
(tools/research/jr9/forearm_paths.py), changing only the rods' ulnar ends.

- The levels stay `noda2009`'s footprint end-points (as quoted by
  `shiode2024` and, with SDs, `jang2021`): the band's proximal margin from
  64 % of the radius to 44 % of the ulna, its distal margin from 53 % to
  29 %, each % of bone length from the distal end. They are the band's
  margins, so the two rods are its edges.
- On the atlas bones those levels give fibres 6-9 deg from the forearm's
  axis, against 21 deg measured (`skahen1997`, 20 cadavers, to the ulna's
  axis; `farr2015` 22 deg), because the atlas's crests stand only 4-10 mm
  apart at the band (tools/research/jr10/interosseous_space.py), against
  about 15-16 mm implied by `jang2021`'s margin lengths (41.7 and 45.0 mm)
  at 21 deg.
- Research beats the atlas: each rod keeps its radial end on the radius's
  interosseous border at its level, and its ulnar end at its level, but the
  ulnar end is moved along the crest-to-crest direction until the rod makes
  21 deg with the seated forearm axis (constructed). The ulnar end then lies
  inside the atlas ulna, standing for the wider forearm; the rod's force acts
  on the ulna as a rigid body, so only its line matters.

Run: python3 -I forearm_paths.py <worktree root> [--write]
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

ANGLE_DEG = 21.0  # skahen1997 (abstract), fibres to the ulna's long axis


def main():
    root = Path(sys.argv[1])
    write = "--write" in sys.argv
    path = Path(VB.arm_path("elbow-forearm-paths.json"))
    seated = json.loads((Path(VB.arm_path("elbow-seated.json"))).read_text())
    axis = np.array(seated["seating"]["forearm_axis"])
    # Joint round 9's attachments, rebuilt, so that the result does not
    # depend on what the file holds now.
    out = jr9_definition(root)
    for rod in out["membrane"]:
        r, u = np.array(rod["on_radius"]), np.array(rod["on_ulna"])
        v = u - r
        along = v @ axis
        across = v - along * axis
        width = np.linalg.norm(across)
        before = np.degrees(np.arctan2(width, abs(along)))
        wanted = abs(along) * np.tan(np.radians(ANGLE_DEG))
        u_new = r + along * axis + across / width * wanted
        rod["on_ulna"] = list(u_new)
        length = np.linalg.norm(u_new - r)
        print(f"{rod['name']}: {abs(1e3 * along):.1f} mm along the axis; across {1e3 * width:.1f} mm "
              f"({before:.1f} deg) -> {1e3 * wanted:.1f} mm ({ANGLE_DEG:.0f} deg); length {1e3 * length:.1f} mm; "
              f"ulnar end moved {1e3 * (wanted - width):.1f} mm")
    out["note"] = ("Written by tools/research/jr10/forearm_paths.py (joint round 10): the central band's margins "
                   "at noda2009's levels, at 21 deg to the forearm axis (skahen1997); positions in the seated "
                   "reference pose, metres.")
    if write:
        path.write_text(json.dumps(out, indent=2) + "\n")
        print(f"wrote {path}")


def jr9_definition(root):
    """Joint round 9's definition, as its script computes it."""
    seated = json.loads((Path(VB.arm_path("elbow-seated.json"))).read_text())
    seat = seated["seating"]
    rot, tr = np.array(seat["ulna"]["rotation"]), np.array(seat["ulna"]["translation"])
    slide = np.array(seat["radius_slide"])
    axis = np.array(seat["forearm_axis"])
    ulna = jr9.load_obj(root / jr9.ATLAS / "FJ3391.obj") @ rot.T + tr
    radius = jr9.load_obj(root / jr9.ATLAS / "FJ3349.obj") @ rot.T + tr + slide
    ends, lines = {}, {}
    for name, vs in (("radius", radius), ("ulna", ulna)):
        s = vs @ axis
        ends[name] = (s.min(), s.max())
    for name, vs in (("radius", radius), ("ulna", ulna)):
        lo, hi = ends[name]
        lines[name] = jr9.shaft_line(vs, axis, lo + 0.2 * (hi - lo), lo + 0.8 * (hi - lo))
    rods = []
    for part, at in jr9.SHIODE.items():
        pts = {}
        for name, vs, other in (("radius", radius, "ulna"), ("ulna", ulna, "radius")):
            lo, hi = ends[name]
            p, _ = jr9.nearest_to_line(vs, axis, lo + at[name] * (hi - lo), lines[other])
            pts[name] = p
        rods.append({"name": f"iom_central_{part}", "on_radius": list(pts["radius"]), "on_ulna": list(pts["ulna"])})
    lo, hi = ends["ulna"]
    head = ulna[ulna @ axis < lo + 12e-3].mean(0)
    return {
        "schema": 1,
        "note": "",
        "bone_length": {k: hi_ - lo_ for k, (lo_, hi_) in ends.items()},
        "membrane": rods,
        "ulnar_head": list(head),
    }


if __name__ == "__main__":
    main()
