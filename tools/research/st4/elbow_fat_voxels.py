"""ST4 steps 4-5: the elbow's fat pads and fossa fat as the volume labels them, for the model to build on
its own cubes.

    <main>/.tools/seg-env/bin/python -I tools/research/st4/elbow_fat_voxels.py target/st4/labels.bin

`labels.bin` (and its header `labels.json`) is the labelled volume as `arm_volume --labels` writes it (one byte
per 1 mm voxel, atlas frame). Writes `models/arm/volume/elbow-fat-voxels.json`: for `elbow_fat_pads` and
`elbow_fat`, every voxel of the label as (i, j, k) in the volume's grid, with the grid's origin and voxel, so that
the model (`biomech_arm::tissue_fat_pads`) can build each label's closed body on cubes of its own. The voxels are
the label exactly (the closed surface `arm-surfaces.json` draws only where a label meets a builder body, so it is
not closed for these two labels; the voxels are).

Reproducible: run `arm_volume --quick --out target/st4/volume --labels target/st4/labels.bin` on the committed
rules, then this script.
"""
import json
import os
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", "..", ".."))
OUT = os.path.join(ROOT, "models", "arm", "volume", "elbow-fat-voxels.json")
NAMES = ("elbow_fat_pads", "elbow_fat")


def epicondyles():
    """The atlas's epicondyles (mm, atlas frame), for the fossa fat's epicondylar plane."""
    d = json.load(open(os.path.join(ROOT, "models", "atlas", "bodyparts3d", "landmarks.json")))
    out = {}
    for e in d["landmarks"]:
        if e["landmark"] in ("medial_epicondyle", "lateral_epicondyle"):
            out[e["landmark"].split("_")[0]] = [round(v * 1e3, 4) for v in e["release4_mesh_m"]]
    return out


def main():
    path = sys.argv[1]
    header = json.load(open(os.path.splitext(path)[0] + ".json"))
    n = header["size"]
    labels = np.fromfile(path, dtype=np.uint8).reshape(n[2], n[1], n[0])  # [k][j][i]
    out = {
        "schema": 1,
        "about": "The voxels of the volume's elbow fat labels (soft-tissue round ST4; "
                 "tools/research/st4/elbow_fat_voxels.py from `arm_volume --labels`).",
        "frame": header["frame"],
        "origin_mm": header["origin_mm"],
        "voxel_mm": header["voxel_mm"],
        "epicondyles_mm": epicondyles(),
        "labels": {},
    }
    for name in NAMES:
        index = header["labels"].index(name)
        k, j, i = np.nonzero(labels == index)
        voxels = np.stack([i, j, k], axis=1).tolist()
        out["labels"][name] = {
            "volume_cm3": round(len(voxels) * header["voxel_mm"] ** 3 / 1000.0, 3),
            "voxels": voxels,
        }
        print(f"{name}: {len(voxels)} voxels, {out['labels'][name]['volume_cm3']} cm3")
    with open(OUT, "w") as fh:
        json.dump(out, fh, separators=(",", ":"))
        fh.write("\n")
    print(f"wrote {OUT}")


if __name__ == "__main__":
    main()
