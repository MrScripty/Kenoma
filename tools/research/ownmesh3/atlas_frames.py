#!/usr/bin/env python3
"""Own-mesh stage 3: the atlas humerus, ulna and radius's ISB frames and landmarks where the builder draws them.

    .tools/seg-env/bin/python -I tools/research/ownmesh3/atlas_frames.py <worktree root>

Stage 1 (`../ownmesh1/measure.py`, `atlas`) measured the atlas with its ulna and radius seated by
`models/arm/elbow-seated.json`. The builder's atlas, and every soft-tissue surface it carries, is the atlas as drawn
(the seating is a separate model file). So the same rules are run here on the same seated bones, now with the
committed seating file, and each frame and landmark is moved back by its bone's seating motion (the ulna by its
rotation and translation, the radius by the same plus its slide): T_drawn = S^-1 T_seated. The rules are rigid
(frames from points; the distal start direction is moved with them), so this equals the rule run on the drawn bones,
except that the radius's frame also reads the ulna, which the radius's 0.66 mm slide moves relative to it (judged
negligible).

Writes `out/atlas_frames.json`: world frame (the builder's, x forward, y up, z right), mm.
"""
import json
import os
import sys
from pathlib import Path

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "ownmesh1"))
import measure as M  # noqa: E402

LANDMARK_BONE = {"GH": "humerus", "EL": "humerus", "EM": "humerus", "RS": "radius", "radius_distal_centre": "radius",
                 "radius_head_top_centre": "radius", "sigmoid_notch_base": "radius", "US": "ulna",
                 "coronoid_tip": "ulna", "olecranon_tip": "ulna", "ulnar_dome_centre": "ulna"}


def main():
    root = Path(sys.argv[1]).resolve()
    seated = M.atlas(root)
    seat = json.loads((root / "models/arm/elbow-seated.json").read_text())["seating"]
    rot = np.array(seat["ulna"]["rotation"])
    tr = 1e3 * np.array(seat["ulna"]["translation"])
    slide = 1e3 * np.array(seat["radius_slide"])
    motion = {"humerus": np.eye(4), "ulna": np.eye(4), "radius": np.eye(4)}
    motion["ulna"][:3, :3] = rot
    motion["ulna"][:3, 3] = tr
    motion["radius"][:3, :3] = rot
    motion["radius"][:3, 3] = tr + slide
    back = {b: np.linalg.inv(m) for b, m in motion.items()}
    frames = {b: (back[b] @ np.array(t)).tolist() for b, t in seated["isb_frames"].items()}
    landmarks = {}
    for name, p in seated["landmarks_world"].items():
        b = back[LANDMARK_BONE[name]]
        landmarks[name] = (b[:3, :3] @ np.array(p) + b[:3, 3]).tolist()
    out = {
        "note": "atlas (BodyParts3D 4.0) humerus FJ3368, ulna FJ3391, radius FJ3349 as drawn (not seated, ulna not "
                "shortened); stage 1's ISB frames and landmarks; written by atlas_frames.py",
        "frame": "builder world (x forward, y up, z right), mm",
        "isb_frames": frames,
        "landmarks": landmarks,
        "frame_checks_seated": seated["frame_checks"],
        "seating_file": "models/arm/elbow-seated.json",
        "seated_measures": {k: seated[k] for k in ("humerus_h1_chord", "ulna_m1_extent", "radius_m1_extent", "tew",
                                                    "humeral_head_radius", "rotation_proxy_deg")},
    }
    path = Path(HERE) / "out" / "atlas_frames.json"
    path.write_text(json.dumps(out, indent=1, sort_keys=True, default=float) + "\n")
    print("wrote", path)


if __name__ == "__main__":
    main()
