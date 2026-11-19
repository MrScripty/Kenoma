#!/usr/bin/env python3
"""The coarse paths of the arm's four nerve trunks, for arm_volume's filler minimum (tissue round 17).

Reads the AnatomicMaps `human-nerves` point annotations (Apache-2.0; fetched by
tools/research/r18a/r18a_human_nerves_fetch.py into local/research-data/human-nerves/, git-ignored)
and writes models/arm/volume/nerve-paths.json: for each of the right median, ulnar, radial and
musculocutaneous nerves, its annotated points in the atlas frame (BodyParts3D, mm: x to the
subject's left, y to the back, z up), ordered from proximal to distal by height, as R18a section 2.3
orders them. Points within 2 mm of the one before are dropped (the annotations repeat a point where
two branches start). No point is moved: R18a section 2.4's corrections, added points, snapping to
the brachial artery and smoothing are not done here, so each path is a coarse polyline.

    python3 -I tools/meshes/nerve_paths_from_annotations.py local/research-data/human-nerves \
        models/arm/volume/nerve-paths.json

`--check` compares with the committed file instead of writing it.
"""
import hashlib
import json
import math
import os
import sys
import urllib.parse

SHA = "3664fcc55d7988d06d47285d9509c50065805822b212ca4d1cc33b776b9300e0"
COMMIT = "4e64bd1baeec806f9a3bd532c88dabacfab27f5a"
# The trunks, by the annotation's nerve name; the radial nerve ends at its division in the elbow,
# where its superficial branch and the posterior interosseous nerve start.
TRUNKS = {
    "median": "Right median nerve",
    "ulnar": "Right ulnar nerve",
    "radial": "Right radial nerve",
    "musculocutaneous": "Right musculocutaneous nerve",
}
REPEAT_MM = 2.0


def build(directory):
    path = os.path.join(directory, "nerve_point_annotations.json")
    with open(path, "rb") as fh:
        raw = fh.read()
    if hashlib.sha256(raw).hexdigest() != SHA:
        raise SystemExit(f"{path}: sha256 differs from the pinned {SHA}")
    points = {}
    for annotation in json.loads(raw):
        ident = urllib.parse.unquote(annotation["item"]["id"]).replace("__annotation/", "")
        nerve, _ = ident.split("/", 1)
        coordinates = annotation["feature"]["geometry"]["coordinates"][0]
        points.setdefault(nerve, []).append(tuple(float(c) for c in coordinates))
    nerves = {}
    for key, name in TRUNKS.items():
        ordered = sorted(set(points[name]), key=lambda p: -p[2])
        kept = []
        for p in ordered:
            if kept and math.dist(p, kept[-1]) < REPEAT_MM:
                continue
            kept.append(p)
        nerves[key] = {"annotation": name, "points_mm": [[round(c, 2) for c in p] for p in kept]}
    return {
        "description": "Coarse paths of the arm's nerve trunks: the AnatomicMaps human-nerves point "
        "annotations of each right-arm trunk, ordered by height, repeats within 2 mm dropped; atlas "
        "frame (BodyParts3D), mm. Not corrected, snapped or smoothed (R18a section 2.4 not applied).",
        "generated_by": "tools/meshes/nerve_paths_from_annotations.py",
        "source": {
            "data_set": "AnatomicMaps human-nerves (University of Auckland, NIH SPARC MAP-Core)",
            "url": "https://github.com/AnatomicMaps/human-nerves",
            "commit": COMMIT,
            "file": "nerve_point_annotations.json",
            "sha256": SHA,
            "licence": "Apache-2.0",
        },
        "units": "mm",
        "nerves": nerves,
    }


def main():
    args = [a for a in sys.argv[1:] if a != "--check"]
    if len(args) != 2:
        raise SystemExit(__doc__)
    text = json.dumps(build(args[0]), indent=1) + "\n"
    if "--check" in sys.argv:
        with open(args[1]) as fh:
            if fh.read() != text:
                raise SystemExit(f"{args[1]} differs from what the annotations give")
        print("ok")
        return
    with open(args[1], "w") as fh:
        fh.write(text)


if __name__ == "__main__":
    main()
