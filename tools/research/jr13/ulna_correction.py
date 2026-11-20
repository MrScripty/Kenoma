"""Joint round 13: the atlas ulna shortened so that its ulnar variance is the
measured mean, like for like.

The rule (`forearm_lengths.py`): joint round 11's dome-against-rim rule
read along each radius's own distal-shaft axis (the centroid line of its
slices 20-35 mm from its distal end), as radiographs read variance square to
the radius. Andreassen's three CT wrists read -0.58, -0.86, -0.87 mm (mean
-0.77); the seated atlas +2.69.

The correction is the arm builder's (`crates/arm_builder/src/ulna_length.rs`):
in the atlas, along the ulna's line from the olecranon tip to the ulnar
styloid tip (landmarks), a point at s from the olecranon moves by -c w(s)
along it, with w = 0 up to 30 % of the length (the elbow's joint surfaces and
the proximal attachments untouched), w = 1 over the last 25 mm (the head and
styloid moved rigidly), linear between (the shaft shortened evenly). This
script finds c by the secant method so that the corrected atlas reads the CT
mean, and prints the other readings after the correction.

Run: python3 -I ulna_correction.py <worktree root>   (numpy needed)
"""
import json
import os
import sys
from pathlib import Path

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import forearm_lengths as fl  # noqa: E402

# Constants shared with the builder (`ulna_length.rs`).
RAMP_START = 0.30
HEAD_MM = 25.0


def world(atlas_m):
    x, y, z = atlas_m
    return np.array([-y, z, -x])


def landmarks(root):
    data = json.loads((root / "models/atlas/bodyparts3d/landmarks.json").read_text())
    return {e["landmark"]: world(e["release4_mesh_m"]) * 1e3 for e in data["landmarks"] if "release4_mesh_m" in e}


def shortened(points, olecranon, styloid, c):
    along = (styloid - olecranon) / np.linalg.norm(styloid - olecranon)
    length = (styloid - olecranon) @ along
    s = (points - olecranon) @ along
    s0, s1 = RAMP_START * length, length - HEAD_MM
    w = np.clip((s - s0) / (s1 - s0), 0.0, 1.0)
    return points - np.outer(c * w, along)


def main():
    root = Path(sys.argv[1])
    marks = landmarks(root)
    olecranon, styloid = marks["olecranon_tip"], marks["ulnar_styloid_tip"]
    ulna_w = 1e3 * fl.jr11.jr9.load_obj(root / fl.jr11.jr9.ATLAS / "FJ3391.obj", 0.5e-3)
    radius_w = 1e3 * fl.jr11.jr9.load_obj(root / fl.jr11.jr9.ATLAS / "FJ3349.obj", 0.5e-3)
    seat = json.loads((root / "models/arm/elbow-seated.json").read_text())["seating"]
    rot = np.array(seat["ulna"]["rotation"])
    tr = 1e3 * np.array(seat["ulna"]["translation"])
    slide = 1e3 * np.array(seat["radius_slide"])
    axis = np.array(seat["forearm_axis"])
    distal = -axis / np.linalg.norm(axis)
    radius = radius_w @ rot.T + tr + slide
    shaft = fl.shaft_axis(radius, distal)

    def read(c):
        ulna = shortened(ulna_w, olecranon, styloid, c) @ rot.T + tr
        tip, rim, *_ = fl.dome_and_rim(radius, ulna, shaft)
        return tip - rim, ulna

    if len(sys.argv) > 2:
        # `ulna_correction.py <root> <mm>`: the readings at a given shortening.
        c = float(sys.argv[2])
        variance, ulna = read(c)
        tip, rim, *_ = fl.dome_and_rim(radius, ulna, distal)
        ext, r_ext = fl.max_length(ulna)[0], fl.max_length(radius)[0]
        print(f"shortening {c:.2f} mm: variance along the radius's distal-shaft axis {variance:+.2f} mm, "
              f"along the seated forearm axis {tip - rim:+.2f} mm; ulna maximum length {ext:.1f} mm, "
              f"ratio {r_ext / ext:.3f}, ulna - radius {ext - r_ext:.1f} mm")
        return
    target = -0.77
    c0, c1 = 0.0, 3.0
    v0, v1 = read(c0)[0], read(c1)[0]
    for _ in range(6):
        if abs(v1 - target) < 1e-3:
            break
        c0, c1, v0 = c1, c1 - (v1 - target) * (c1 - c0) / (v1 - v0), v1
        v1 = read(c1)[0]
    variance, ulna = read(c1)
    print(f"atlas as drawn, along the radius's distal-shaft axis: {v0 if c0 == 0 else read(0.0)[0]:+.2f} mm")
    print(f"shortening c = {c1:.2f} mm gives {variance:+.2f} mm (target, CT mean {target:+.2f})")
    tip, rim, *_ = fl.dome_and_rim(radius, ulna, distal)
    print(f"after it, along the seated forearm axis (joint round 11's frame): {tip - rim:+.2f} mm")
    ext = fl.max_length(ulna)[0]
    r_ext = fl.max_length(radius)[0]
    print(f"ulna maximum length {ext:.1f} mm (as drawn {fl.max_length(ulna_w)[0]:.1f}); radius {r_ext:.1f}; "
          f"ratio {r_ext / ext:.3f}; ulna - radius {ext - r_ext:.1f} mm")
    along = (styloid - olecranon) / np.linalg.norm(styloid - olecranon)
    print(f"ulna line against the seated forearm axis: "
          f"{np.degrees(np.arccos(abs((rot @ along) @ distal))):.1f} deg")


if __name__ == "__main__":
    main()
