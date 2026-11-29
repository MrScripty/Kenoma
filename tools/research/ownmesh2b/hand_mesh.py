#!/usr/bin/env python3
"""Own-mesh stage 1b, step 5: one MULTIS donor's hand bones meshed, with their ISB frames, landmarks and checks.

    .tools/seg-env/bin/python -I tools/research/ownmesh2b/hand_mesh.py . <research-data dir> <donor>

Meshes: stage 1's rule (`../ownmesh1/mesh.py`: largest 26-connected piece, cavities filled, Gaussian 0.5 mm on the
0/1 mask, 0.5 level, resampled to EDGE mm, marching cubes, largest surface piece), in the CT's world frame (RAS mm),
written to <research-data>/ownmesh2b/meshes/d<donor>_<bone>.ply with MULTIS's CC BY 4.0 credit in the header. They
stay in git-ignored local/: no code of the model reads them yet (owner's rule of 2026-11-28).

Frames (`wu-isb-upper-limb-2005`, section 4.3; right arm: X volar, Y proximal, Z radial; written in world mm):
- carpals (4.3.3): O at the bone's volumetric centroid (the mesh's), as the ISB proposes. The axes are to be
  parallel to the radius's in the neutral wrist; these wrists are not neutral (see the posture in the spaces file),
  so each carpal carries the radius-frame axes of its registered prior bone (Andreassen's static, near-neutral
  wrist: x ulnar, y volar, z distal, so X = y, Y = -z, Z = -x) through the prior's rotation onto it (constructed;
  the prior wrist's own few degrees from neutral are not removed).
- metacarpals and phalanges (4.3.4-4.3.5): Y from the head's centre (a sphere fitted to the surface within 6 mm of
  the distal end) to the base's midpoint (the centroid of the surface within 2 mm of the proximal end); O midway,
  at the section centroid there; X volar in the plane of mirror symmetry, stood for by the registered prior's volar
  direction made square to Y (constructed); Z = X x Y. Distal phalanges have no articular head: the tuft's
  centroid (surface within 4 mm of the tip) stands for it.
Writes tools/research/ownmesh2b/out/d<donor>_hand.json: per bone, the mesh checks, volume, centroid, frame,
landmarks, length (extent along Y), and the segmentation's flags (`hand_segment.py`).
"""
import json
import os
import sys

import numpy as np
from scipy import ndimage as ndi

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(HERE, "..", "ownmesh1"))
import handlib as H  # noqa: E402
import mesh as M1  # noqa: E402  (stage 1's meshing rule)

EDGE = 0.8


def sphere_fit(P):
    A = np.column_stack([2 * P, np.ones(len(P))])
    b = (P ** 2).sum(1)
    x, *_ = np.linalg.lstsq(A, b, rcond=None)
    c = x[:3]
    return c, float(np.sqrt(x[3] + c @ c))


def long_bone_frame(W, R, b):
    """Frame and landmarks of a metacarpal or phalanx from its surface vertices W (world) and its prior's rotation."""
    c = W.mean(0)
    w, U = np.linalg.eigh(np.cov((W - c).T))
    a = U[:, 2]
    if a @ (R @ np.array([0, 0, 1.0])) < 0:  # distal, as the prior (fingers straight, +z distal) points
        a = -a
    t = (W - c) @ a
    base = W[t < t.min() + 2.0].mean(0)
    if b.startswith("Tp"):
        head, rad = W[t > t.max() - 4.0].mean(0), None
    else:
        head, rad = sphere_fit(W[t > t.max() - 6.0])
    Y = base - head
    length = float(t.max() - t.min())
    Y /= np.linalg.norm(Y)
    mid = 0.5 * (base + head)
    sec = W[np.abs((W - mid) @ Y) < 1.0]
    O = sec.mean(0) if len(sec) > 10 else mid
    X = R @ np.array([0, 1.0, 0])
    X = X - (X @ Y) * Y
    X /= np.linalg.norm(X)
    Z = np.cross(X, Y)
    lm = {"base_midpoint": base, "head_centre": head, "proximal_end": W[np.argmin(t)], "distal_end": W[np.argmax(t)]}
    return O, np.column_stack([X, Y, Z]), lm, length, rad


def main():
    root, D, d = sys.argv[1], sys.argv[2], sys.argv[3]
    od = os.path.join(D, "ownmesh2b", f"d{d}")
    f = np.load(os.path.join(od, "crop.npz"))
    sp = f["spacing"]
    grid = H.Grid(f["offset"], f["affine"], f["lab"].shape)
    lab = np.load(os.path.join(od, "hand_labels.npz"))["lab"]
    with open(os.path.join(od, "register.json")) as fh:
        reg = json.load(fh)
    with open(os.path.join(od, "hand_seg.json")) as fh:
        seg = json.load(fh)
    mdir = os.path.join(D, "ownmesh2b", "meshes")
    os.makedirs(mdir, exist_ok=True)
    vox = float(np.prod(sp))
    out = {"donor": d, "generated_by": "tools/research/ownmesh2b/hand_mesh.py", "edge_mm": EDGE,
           "frame_convention": "wu-isb-upper-limb-2005 4.3, right arm: X volar, Y proximal, Z radial; columns of "
                               "'axes' are X, Y, Z in world (RAS mm)", "bones": {}}
    for b in H.HAND:
        v = H.LABEL[b]
        m = lab == v
        e = {"segmentation": seg["bones"][b]}
        if m.sum() < 50:
            e["meshed"] = False
            out["bones"][b] = e
            continue
        sl = tuple(slice(int(i.min()), int(i.max()) + 1) for i in np.nonzero(m))
        off = np.array([s.start for s in sl])
        piece, rest = M1.largest_piece(m[sl])
        piece = ndi.binary_fill_holes(piece)
        V, F = M1.extract(piece, sp, EDGE)
        W = grid.world(V + off)
        W, F, dropped = M1.keep_largest(W, F)
        c = M1.checks(W, F)
        if c["volume_mm3"] < 0:
            F = F[:, ::-1]
            c = M1.checks(W, F)
        c["voxel_volume_mm3"] = round(float(piece.sum() * vox), 1)
        c["volume_ratio"] = round(c["volume_mm3"] / c["voxel_volume_mm3"], 4)
        c["other_pieces_mm3"] = [round(r * vox, 1) for r in rest][:8]
        c["mesh_pieces_dropped_mm3"] = dropped
        M1.write_ply(os.path.join(mdir, f"d{d}_{b}.ply"), W, F,
                     [f"Kenoma own-mesh stage 1b: MULTIS in vitro donor {d}, {b}, CT world frame (RAS mm)",
                      "Derived from MULTIS (Cleveland Clinic Foundation, simtk.org/projects/multis), CC BY 4.0",
                      f"rule: tools/research/ownmesh2b/hand_mesh.py (stage 1 mesh rule) edge {EDGE} mm"])
        vol, cen = H.volume_centroid(W, F)
        p = seg["bones"][b]["participant"]
        R = np.asarray(reg["participants"][p][b]["R"])
        e.update({"meshed": True, "mesh": {k: (round(x, 4) if isinstance(x, float) else x) for k, x in c.items()},
                  "volume_mm3": round(vol, 1), "centroid": np.round(cen, 3).tolist()})
        if b in H.CARPALS:
            axes = np.column_stack([R @ [0, 1.0, 0], R @ [0, 0, -1.0], R @ [-1.0, 0, 0]])
            e["frame"] = {"origin": np.round(cen, 3).tolist(), "axes": np.round(axes, 6).tolist(),
                          "rule": "ISB 4.3.3 origin; axes of the registered prior's radius frame (constructed)"}
            e["landmarks"] = {"centroid": np.round(cen, 3).tolist()}
        else:
            O, axes, lm, length, rad = long_bone_frame(W, R, b)
            e["frame"] = {"origin": np.round(O, 3).tolist(), "axes": np.round(axes, 6).tolist(),
                          "rule": "ISB 4.3.4-4.3.5 (X from the registered prior, constructed)"}
            e["landmarks"] = {k: np.round(x, 3).tolist() for k, x in lm.items()}
            e["length_mm"] = round(length, 2)
            e["head_radius_mm"] = None if rad is None else round(rad, 2)
        out["bones"][b] = e
    os.makedirs(os.path.join(HERE, "out"), exist_ok=True)
    with open(os.path.join(HERE, "out", f"d{d}_hand.json"), "w") as fh:
        json.dump(out, fh, indent=1, sort_keys=True)
        fh.write("\n")
    print(d, "meshed", sum(1 for e in out["bones"].values() if e.get("meshed")), "of", len(H.HAND),
          {b: (e["mesh"]["euler"], round(e["mesh"]["volume_ratio"], 3)) for b, e in out["bones"].items()
           if e.get("meshed")})


if __name__ == "__main__":
    main()
