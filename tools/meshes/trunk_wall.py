#!/usr/bin/env python3
"""Outlines the right half of the trunk under latissimus dorsi, level by level.

    .tools/seg-env/bin/python3 -I tools/meshes/trunk_wall.py PARTS_DIR models/arm/muscles/trunk-wall.json

PARTS_DIR is what `fetch_trunk_parts.py` fetched: the atlas's back muscles and external oblique, 13 MB that the
repository does not hold. Their hashes are checked. With them go the atlas's own ribs, spine, hip bone, rhomboids and
serratus anterior. At every level the outline is the convex hull of all their cuts right of the midline, so gaps
between ribs and between muscles are closed. `--check` compares with the committed file instead of writing it.
Needs numpy and scipy.
"""
import hashlib
import importlib.util
import json
import os
import sys

import numpy as np
from scipy.spatial import ConvexHull

HERE = os.path.dirname(os.path.abspath(__file__))
PINS = os.path.join(HERE, "../../models/atlas/bodyparts3d/audit/isa_archive_republished_2026-11.json")
LOW, HIGH, STEP = 780.0, 1330.0, 2.0
MIDLINE = 1.0


def load(name):
    spec = importlib.util.spec_from_file_location(name, os.path.join(HERE, name + ".py"))
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


nerves = load("shoulder_nerves")
base = nerves.base


def cut(vertices, faces, level):
    """Where a surface's edges cross a level."""
    found = []
    for a, b in ((0, 1), (1, 2), (2, 0)):
        p, q = vertices[faces[:, a]], vertices[faces[:, b]]
        cross = (p[:, 2] - level) * (q[:, 2] - level) < 0
        p, q = p[cross], q[cross]
        found.append(p + ((level - p[:, 2]) / (q[:, 2] - p[:, 2]))[:, None] * (q - p))
    return np.concatenate(found)[:, :2]


def main():
    folder, target = sys.argv[1], sys.argv[2]
    surfaces = []
    with open(PINS) as fh:
        pins = json.load(fh)["trunk_parts"]
    for part in pins:
        path = os.path.join(folder, part["file_id"] + ".obj")
        with open(path, "rb") as fh:
            if hashlib.sha256(fh.read()).hexdigest() != part["sha256"]:
                sys.exit(f"{path} is not the recorded file")
        surfaces.append(nerves.mesh(path))
    mine = {p["file_id"] for p in pins}
    for e in base.read_json(base.ATLAS, "manifest.json")["elements"]:
        name = e["concept_name"].lower()
        if e["release"] == "release4.0_isa_obj99" and e["file_id"] not in mine:
            if any(word in name for word in ("thoracic vertebra", "right serratus anterior", "right rhomboid")) or (name.endswith(" rib") and "right" in name):
                surfaces.append(nerves.mesh(os.path.join(base.ATLAS, e["path"])))
    levels = []
    for level in np.arange(LOW, HIGH + 0.5, STEP) + 0.013:
        points = np.concatenate([cut(v, f, level) for v, f in surfaces])
        points = points[points[:, 0] < MIDLINE]
        if len(points) > 3:
            levels.append({"z": round(float(level), 3), "outline": points[ConvexHull(points).vertices].round(1).tolist()})
    text = json.dumps({"generated_by": "tools/meshes/trunk_wall.py", "frame": "the atlas's, mm: x to the subject's left, y back, z up",
                       "licence": "Derived from BodyParts3D, © The Database Center for Life Science licensed under CC Attribution 4.0 International",
                       "parts": len(surfaces), "levels": levels}, separators=(",", ":"), ensure_ascii=False) + "\n"
    if "--check" in sys.argv:
        with open(target) as fh:
            sys.exit(0 if fh.read() == text else f"{target} is not what this script writes")
    with open(target, "w") as fh:
        fh.write(text)
    print(len(surfaces), "surfaces,", len(levels), "levels")


if __name__ == "__main__":
    main()
