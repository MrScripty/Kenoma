#!/usr/bin/env python3
"""Own-mesh stage 2: the atlas bones (BodyParts3D 4.0, seated as the model seats them) against the mean forms.

    .tools/seg-env/bin/python -I tools/research/ownmesh2/compare_atlas.py <worktree root> [--write]

Each atlas bone is moved into its own ISB frame (stage 1's `atlas_measure.json`, the same rules as the donors); the
mean form lies in the mean ISB frame. Both surfaces are sampled 0.5 mm apart (`measure_shapes.sample`) and compared
both ways by nearest points (scipy's k-d tree):
  - as placed by the frames (size, shape and frame differences together);
  - after the atlas is scaled about its centroid by the ratio of the two surfaces' areas' square roots, and aligned to
    the mean by iterative closest points with a rigid motion (shape alone);
and, after that alignment, the share of the mean's surface lying more than 2 mm from the atlas's, by fifth of the
mean's length along its ISB Y axis. `--write` writes out_atlas.txt.
"""
import json
import os
import sys
from pathlib import Path

import numpy as np
from scipy.spatial import cKDTree

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import measure_shapes as S  # noqa: E402

FILES = {"humerus": "FJ3368", "ulna": "FJ3391", "radius": "FJ3349"}


def atlas_mesh(root, bone):
    """The atlas bone's vertices (model world, mm, seated as stage 1 seated it) and triangles."""
    vs, fs = [], []
    for line in (Path(root) / S.r24a.jr9.ATLAS / f"{FILES[bone]}.obj").read_text().splitlines():
        p = line.split()
        if p and p[0] == "v":
            vs.append([float(t) for t in p[1:4]])
        elif p and p[0] == "f":
            fs.append([int(t.split("/")[0]) - 1 for t in p[1:4]])
    a = np.array(vs)
    V = np.c_[-a[:, 1], a[:, 2], -a[:, 0]]  # atlas axes to the model's world axes, as `jr9.load_obj`
    if bone != "humerus":
        seat = json.loads((Path(root) / "models/arm/elbow-seated.json").read_text())["seating"]
        V = V @ np.array(seat["ulna"]["rotation"]).T + 1e3 * np.array(seat["ulna"]["translation"])
        if bone == "radius":
            V = V + 1e3 * np.array(seat["radius_slide"])
    return V, np.array(fs)


def area(V, F):
    return 0.5 * np.linalg.norm(np.cross(V[F[:, 1]] - V[F[:, 0]], V[F[:, 2]] - V[F[:, 0]]), axis=1).sum()


def rigid(A, B):
    ca, cb = A.mean(0), B.mean(0)
    u, _, vt = np.linalg.svd((B - cb).T @ (A - ca))
    d = np.eye(3)
    d[2, 2] = np.sign(np.linalg.det(u @ vt))
    R = u @ d @ vt
    return R, cb - ca @ R.T


def gaps(P, Q):
    return cKDTree(Q).query(P)[0], cKDTree(P).query(Q)[0]


def main():
    root = sys.argv[1]
    atlas = json.loads((Path(root) / "tools/research/ownmesh1/out/atlas_measure.json").read_text())
    lines = []

    def p(s=""):
        lines.append(s)
        print(s, flush=True)

    p("atlas bone against the mean form, surfaces sampled 0.5 mm apart; nearest-point distances (mm): "
      "mean | 95th percentile, mean->atlas and atlas->mean")
    for bone in ("humerus", "ulna", "radius"):
        T = np.array(atlas["isb_frames"][bone])
        Va, Fa = atlas_mesh(root, bone)
        Va = (Va - T[:3, 3]) @ T[:3, :3]
        cols, F = S.read_ply(Path(root) / S.SHAPE / f"{bone}_mean.ply")
        V = np.c_[cols["x"], cols["y"], cols["z"]]
        P, Q = S.sample(Va, Fa), S.sample(V, F)
        a, b = gaps(Q, P)
        p(f"\n{bone}: by the ISB frames: {a.mean():.2f} | {np.percentile(a, 95):.2f}, {b.mean():.2f} | "
          f"{np.percentile(b, 95):.2f}")
        k = np.sqrt(area(V, F) / area(Va, Fa))
        c = P.mean(0)
        Ps = (P - c) * k + c
        tree_q = cKDTree(Q)
        for _ in range(60):
            _, j = tree_q.query(Ps[::8])
            R, t = rigid(Ps[::8], Q[j])
            Ps = Ps @ R.T + t
        a, b = gaps(Q, Ps)
        p(f"  atlas scaled by {k:.4f} (surface area {area(Va, Fa):.0f} -> {area(V, F):.0f} mm2) and aligned by rigid "
          f"ICP: {a.mean():.2f} | {np.percentile(a, 95):.2f}, {b.mean():.2f} | {np.percentile(b, 95):.2f}")
        y = Q[:, 1]
        edges = np.linspace(y.min(), y.max(), 6)
        share = [f"{100 * (a[(y >= lo) & (y <= hi)] > 2.0).mean():.0f} %" for lo, hi in zip(edges[:-1], edges[1:])]
        p("  share of the mean's surface more than 2 mm from the scaled atlas, by fifth of its length from distal: "
          + ", ".join(share))
    if "--write" in sys.argv:
        Path(HERE, "out_atlas.txt").write_text("\n".join(lines) + "\n")


if __name__ == "__main__":
    main()
