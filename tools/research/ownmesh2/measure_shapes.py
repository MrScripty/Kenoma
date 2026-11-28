#!/usr/bin/env python3
"""Own-mesh stage 2: stage 1's measurement rules on surfaces, to check the shape models.

    .tools/seg-env/bin/python -I tools/research/ownmesh2/measure_shapes.py <worktree root> <case> [<case> ...]

Cases:
  mean        the three mean forms (`models/imaging/multis-invitro/shape/<bone>_mean.ply`), each in the mean ISB frame
              of its bone, put together in the humerus's frame by the mean placement in `shape_model.json`;
  fit:<d>     donor <d>'s fitted templates (`<bone>_donors.ply`, columns d<d>x...), each in its own ISB frame, put
              in the donor's humerus frame by its stage-1 frames (`../ownmesh1/out/d<d>_measure.json`);
  mesh:<d>    donor <d>'s stage-1 surfaces (`models/imaging/multis-invitro/bones/d<d>_<bone>.ply`), moved into its
              humerus frame by the same frames.

Every case is measured the way stage 1 measured the atlas (`../ownmesh1/measure.py`, `atlas`): each surface sampled
0.5 mm apart over its triangles; R24a's `measure`, R24b's `extras` and `distal`, and stage 1's humerus measures and
frames, unchanged; anterior +X and lateral +Z of the humerus frame (the atlas's model frame has the same axes). The
humerus is cut to its distal 70 mm for R24a's elbow rules, as stage 1 did for the donors.

The distal direction the rules start from is the scanner's (world -z, the arm lying along the scanner's axis, which
stage 1 passed as R24b's `DISTAL`) in the case's humerus frame; for the mean, the mean of the nine donors' (unit). It
matters: the radius's distal-shaft axis (`jr13`'s `shaft_axis`) does not converge to one line from every start. On
donor 004's surfaces, started from the ulna's ISB axis (10 degrees away) it reads the radial styloid beyond the rim
11.35 mm and the variance 1.19 mm; started from the scanner's axis, 7.73 and 2.97 mm (voxels: 5.53 and 3.83). So `mesh:<d>` against stage 1's voxel readings shows what the change of
input (surface samples for boundary voxels) does, and `fit:<d>` against `mesh:<d>` what the template fit does.

Writes `out/<case>_measure.json` (':' becomes '_'). numpy, scipy (stage 1's k-d tree `near`).
"""
import json
import os
import sys
from pathlib import Path

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "ownmesh1"))
import measure as M  # noqa: E402  (stage 1; installs the k-d tree `near` into R24a's module)

r24a, r24b, FL = M.r24a, M.r24b, M.FL
OUT = os.path.join(HERE, "out")
SHAPE = "models/imaging/multis-invitro/shape"
BONES = "models/imaging/multis-invitro/bones"
SPACING = 0.5
# The scanner's distal axis in world coordinates (the CT's z rises proximally; R24b's `DISTAL`).
SCANNER_DISTAL = np.array([0.0, 0.0, -1.0])
DONORS = ("004", "005", "006", "007", "008", "009", "010", "011", "012")


def read_ply(path):
    """Binary little-endian PLY with float vertex properties and uchar/int triangle lists (stage 1's and
    `bone_shape`'s files): a dict of vertex columns, and the triangles."""
    data = Path(path).read_bytes()
    end = data.index(b"end_header\n") + len(b"end_header\n")
    names, nv, nf = [], 0, 0
    for line in data[:end].decode().splitlines():
        w = line.split()
        if w[:2] == ["element", "vertex"]:
            nv = int(w[2])
        elif w[:2] == ["element", "face"]:
            nf = int(w[2])
        elif w[:2] == ["property", "float"]:
            names.append(w[2])
    table = np.frombuffer(data, dtype="<f4", count=nv * len(names), offset=end).reshape(nv, len(names))
    faces = np.frombuffer(data, dtype=np.dtype([("n", "u1"), ("i", "<i4", 3)]), count=nf,
                          offset=end + 4 * nv * len(names))
    assert (faces["n"] == 3).all()
    return {n: table[:, k].astype(float) for k, n in enumerate(names)}, faces["i"].astype(np.int64)


def sample(V, F, spacing=SPACING):
    """The surface sampled about `spacing` apart over its triangles (as stage 1 sampled the atlas, `jr9.load_obj`)."""
    out = [V]
    for f in F:
        a, b, c = V[f]
        n = int(np.ceil(max(np.linalg.norm(b - a), np.linalg.norm(c - a), np.linalg.norm(c - b)) / spacing))
        i, j = np.meshgrid(np.arange(n + 1), np.arange(n + 1))
        keep = i + j <= n
        u, v = i[keep] / n, j[keep] / n
        out.append(a + np.outer(u, b - a) + np.outer(v, c - a))
    return np.concatenate(out)


def apply(T, P):
    return P @ T[:3, :3].T + T[:3, 3]


def frames_of(root, d):
    m = json.loads((Path(root) / "tools/research/ownmesh1/out" / f"d{d}_measure.json").read_text())
    return {b: np.array(t) for b, t in m["isb_frames"].items()}


def surfaces(root, case):
    """The three surfaces (vertices, triangles) in the case's humerus frame, and the distal direction to start from."""
    root = Path(root)
    if case == "mean":
        place = json.loads((root / SHAPE / "shape_model.json").read_text())["mean_placement"]
        rel = {"humerus": np.eye(4), "ulna": np.array(place["ulna"]), "radius": np.array(place["radius"])}
        out = {}
        for b in ("humerus", "ulna", "radius"):
            cols, F = read_ply(root / SHAPE / f"{b}_mean.ply")
            V = np.c_[cols["x"], cols["y"], cols["z"]]
            out[b] = (apply(rel[b], V), F)
        hints = [np.linalg.inv(frames_of(root, d)["humerus"])[:3, :3] @ SCANNER_DISTAL for d in DONORS]
        h = np.mean(hints, axis=0)
        return out, h / np.linalg.norm(h)
    kind, d = case.split(":")
    T = frames_of(root, d)
    inv_h = np.linalg.inv(T["humerus"])
    out = {}
    for b in ("humerus", "ulna", "radius"):
        if kind == "fit":
            cols, F = read_ply(root / SHAPE / f"{b}_donors.ply")
            V = apply(inv_h @ T[b], np.c_[cols[f"d{d}x"], cols[f"d{d}y"], cols[f"d{d}z"]])
        else:
            cols, F = read_ply(root / BONES / f"d{d}_{b}.ply")
            V = apply(inv_h, np.c_[cols["x"], cols["y"], cols["z"]])
        out[b] = (V, F)
    return out, inv_h[:3, :3] @ SCANNER_DISTAL


def measure_case(root, case):
    S, distal = surfaces(root, case)
    H, U, R = (sample(*S[b]) for b in ("humerus", "ulna", "radius"))
    ant, lateral = np.array([1.0, 0, 0]), np.array([0, 0, 1.0])
    Hd = H[H[:, 1] < H[:, 1].min() + 70.0]
    res = r24a.measure(case, R, U, Hd, R, U, distal, ant, lateral)
    res.update(r24b.extras(R, U, Hd, R, U, distal, lateral))
    _, _, a_u = r24a.max_lengths(U, U, distal)
    res["distal"] = r24b.distal(R, U, a_u, a=FL.shaft_axis(R, distal))
    hm, gh, el, em, _ = M.humerus_measures(H, R, U, np.array([0.0, -1.0, 0.0]), 0.0)
    res.update(hm)
    T, lm, checks = M.frames(H, R, U, U, gh, el, em, res, distal)
    res.update({"case": case, "frame": "humerus ISB frame of the case, mm", "sample_spacing_mm": SPACING,
                "distal_start": [float(x) for x in distal],
                "isb_frames": {b: t.tolist() for b, t in T.items()},
                "landmarks": {k: [float(x) for x in v] for k, v in lm.items()}, "frame_checks": checks,
                "surface_points": {"humerus": int(len(H)), "ulna": int(len(U)), "radius": int(len(R))}})
    return res


def jsonable(o):
    if isinstance(o, dict):
        return {k: jsonable(v) for k, v in o.items()}
    if isinstance(o, (list, tuple)):
        return [jsonable(v) for v in o]
    if isinstance(o, np.ndarray):
        return jsonable(o.tolist())
    if isinstance(o, (np.floating,)):
        return float(o)
    if isinstance(o, (np.integer,)):
        return int(o)
    if isinstance(o, np.bool_):
        return bool(o)
    return o


def main():
    root = sys.argv[1]
    os.makedirs(OUT, exist_ok=True)
    for case in sys.argv[2:]:
        res = measure_case(root, case)
        path = os.path.join(OUT, case.replace(":", "_") + "_measure.json")
        Path(path).write_text(json.dumps(jsonable(res), indent=1, sort_keys=True) + "\n")
        print("wrote", path, flush=True)


if __name__ == "__main__":
    main()
