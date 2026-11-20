"""Joint round 13: carpus round 2's 17 carpal joint spaces on the built model
with the ulna shortened as the arm builder shortens it.

`tools/research/carpus2/joint_spaces.py` draws the ulna from the atlas file
as drawn; the builder now shortens it (`crates/arm_builder/src/ulna_length.rs`,
3.88 mm). This runs the same measurement with the ulna's surface moved by
the same rule (`ulna_correction.shortened`, applied in atlas millimetres
with the atlas's olecranon and ulnar styloid tips), and prints both the
radius-and-carpus spaces (unchanged: the carpus is seated on the radius) and
the ulna-lunate space, which the shortening moves.

Run: python3 -I joint_spaces_shortened.py   (numpy for the shortening)
"""
import json
import os
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(HERE, "..", "carpus2"))
import joint_spaces as J  # noqa: E402
import ulna_correction as U  # noqa: E402

SHORTENING_MM = float(sys.argv[1]) if len(sys.argv) > 1 else 3.88  # mm; the default is the full correction


def main():
    with open(os.path.join(J.ROOT, "models", "arm", "arm.json")) as fh:
        arm = json.load(fh)
    with open(os.path.join(J.ROOT, "models", "atlas", "bodyparts3d", "landmarks.json")) as fh:
        marks = {e["landmark"]: np.array(e["release4_mesh_m"]) * 1e3
                 for e in json.load(fh)["landmarks"] if "release4_mesh_m" in e}
    with open(J.C.OUT) as fh:
        windows = json.load(fh)["adopted"]["gaps_mm"]
    Wt = J.transpose(J.W)
    placed = {}
    for bone in arm["carpus"]["seated"]:
        placed[bone["mesh"]] = (J.matmul(J.matmul(Wt, bone["rotation"]), J.W),
                                [1000.0 * x for x in J.matvec(Wt, bone["translation"])])
    meshes = {}
    for name, fid in J.C.ATLAS.items():
        V, F = J.atlas_obj.load(fid)
        if name.lower() == "ulna":
            V = [list(p) for p in U.shortened(np.array(V, float), marks["olecranon_tip"],
                                               marks["ulnar_styloid_tip"], SHORTENING_MM)]
        mesh = J.C.Mesh(V, F)
        if fid in placed:
            R, t = placed[fid]
            mesh = mesh.moved(R, t)
        meshes[name] = mesh
    bad = 0
    print(f"joint space with the ulna shortened {SHORTENING_MM} mm: model (mm) | CT window | inside")
    for pair, entry in windows.items():
        a, b = pair.split("-")
        g = J.C.gap(meshes[a], meshes[b])[0]
        low, high = entry["window"]
        inside = low - 0.005 <= g <= high + 0.005
        bad += not inside
        print(f"{pair}: {g:.2f} | {low:.2f}-{high:.2f} | {'yes' if inside else 'NO'}")
    print(f"{len(windows) - bad} of {len(windows)} joint spaces inside their windows")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
