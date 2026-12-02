#!/usr/bin/env python3
"""Own-mesh stage 6, blocker 5: the nerves of the variant mean-bones placed by their own measured rules.

    python3 -I tools/research/ownmesh6/variant_nerves.py <human-nerves directory> [--check]   (from the worktree root)

The variant's build carries every station of `models/arm/nerves/nerves.json` onto the mean bones by the bones'
blended move (`crates/arm_builder/src/mean_bones.rs`), so a station that a measured rule puts at a distance from a
landmark (the arcade of Struthers 48.2 mm from the medial epicondyle, the ulnar nerve's groove entry at the medial
epicondyle's proximal end, the cubital tunnel between the epicondyle and the olecranon's tip, the dorsal branch
51 mm above the styloids, ...) keeps the atlas's distance, not the rule's on the mean bones, and the held cylinder
behind the elbow keeps the atlas's radius (own-mesh stage 5, blocker 5).

This runs `tools/meshes/nerves_from_annotations.py`'s own build on the variant's files instead of the atlas's:
- `arm.json`: the variant's (the elbow's axis and centre, the muscles' points it reads, the hand's seat);
- the landmarks: the variant's bones' own (`models/arm/variants/mean-bones/landmarks.json`, the atlas file's form,
  written by the build);
- the humerus it reads the medial epicondyle and the groove's floor from: the mean humerus as placed
  (`fit-inputs/world/FJ3368.obj`, atlas axes, mm, as the atlas's OBJ);
- the brachial artery: the variant's carried centreline;
- the annotations (AnatomicMaps human-nerves, the textbook-placed course between the measured stations): carried
  onto the mean bones by the move of the nearest station of the carried file (`nerves/nerves-carried.json` against
  the committed `nerves.json`), as the build carries the stations themselves (constructed: the blend is sampled at
  the stations, which lie along every nerve, at most a few centimetres apart).

It writes `models/imaging/multis-invitro/shape/stage3/fits/nerves.json`, which the variant's build uses in place of
the carried file. `--check` compares instead of writing. Standard library only.
"""
import importlib.util
import json
import math
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
VARIANT = os.path.join(ROOT, "models", "arm", "variants", "mean-bones")
FITS = os.path.join(ROOT, "models", "imaging", "multis-invitro", "shape", "stage3", "fits")


def load_builder():
    path = os.path.join(ROOT, "tools", "meshes", "nerves_from_annotations.py")
    spec = importlib.util.spec_from_file_location("nerves_from_annotations", path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def points(nerves):
    """Every station's and wrap's point, in file order."""
    found = []
    for line in nerves["lines"]:
        for item in line["stations"] + line["wraps"]:
            for key in ("at", "point"):
                if key in item:
                    found.append(tuple(item[key]))
    return found


def main():
    args = [a for a in sys.argv[1:] if a != "--check"]
    if len(args) != 1:
        raise SystemExit(__doc__)
    n = load_builder()
    n.ARM = os.path.join(VARIANT, "arm.json")
    n.LANDMARKS = os.path.join(VARIANT, "landmarks.json")
    n.HUMERUS_OBJ = os.path.join(VARIANT, "fit-inputs", "world", "FJ3368.obj")
    n.CENTRELINES = os.path.join(VARIANT, "vessels_interim", "centrelines.json")
    for path in (n.ARM, n.LANDMARKS, n.HUMERUS_OBJ, n.CENTRELINES):
        if not os.path.exists(path):
            raise SystemExit(f"{path}: build the variant first")
    with open(os.path.join(ROOT, "models", "arm", "nerves", "nerves.json")) as fh:
        atlas = points(json.load(fh))
    with open(os.path.join(VARIANT, "nerves", "nerves-carried.json")) as fh:
        carried = points(json.load(fh))
    if len(atlas) != len(carried):
        raise SystemExit("the carried file does not match the committed one")
    moves = [(a, tuple(c - b for b, c in zip(a, k))) for a, k in zip(atlas, carried)]
    read = n.annotations

    def carried_annotations(directory):
        out = {}
        for nerve, labels in read(directory).items():
            out[nerve] = {}
            for label, p in labels.items():
                _, move = min(moves, key=lambda m: math.dist(m[0], p))
                out[nerve][label] = tuple(x + d for x, d in zip(p, move))
        return out

    n.annotations = carried_annotations
    n.check_pressures()
    built = n.build(args[0])
    built["generated_by"] = ("tools/research/ownmesh6/variant_nerves.py (tools/meshes/nerves_from_annotations.py's "
                             "build on the variant mean-bones' arm, landmarks, humerus and artery; the annotations "
                             "carried by the nearest station's move)")
    text = json.dumps(built, indent=1) + "\n"
    target = os.path.join(FITS, "nerves.json")
    if "--check" in sys.argv:
        with open(target) as fh:
            if fh.read() != text:
                raise SystemExit(f"{target} differs from what the variant's files give")
        print("ok")
        return
    with open(target, "w") as fh:
        fh.write(text)
    print("wrote", os.path.relpath(target, ROOT))
    for item in built["build"]:
        print(f"  {item['quantity']}: {item['value']}")


if __name__ == "__main__":
    main()
