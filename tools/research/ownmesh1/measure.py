#!/usr/bin/env python3
"""Own-mesh stage 1: the bone lengths and landmarks the model uses, on each donor's whole-bone labels, and the ISB
frames.

    .tools/seg-env/bin/python -I tools/research/ownmesh1/measure.py <worktree root> <research-data dir> <donor>|atlas [tag]

Writes tools/research/ownmesh1/out/d<donor>_measure.json (or atlas_measure.json); `tables.py` gathers them.

Surfaces are the boundary voxels of each bone's filled label (6-neighbour), in mm in R24b's frame ((z, y, x) voxel
index times the spacing, z rising proximally), so that R24a's and R24b's rules read exactly as they did on the slabs:
  - R24a's `elbow_end_ct.measure` (M1 extents and chords, olecranon and coronoid against the radial head's top along
    the ulna's axis, notch arc, flexion axis, trochlear groove's least radius, rotation proxy), with the long axes
    from the bones' outlines in every 8th whole-volume slice (R24b used the same grid, partly from tracked shafts);
  - R24b's `extras` (Doornberg's rim-plane relation, the capitellum's sphere) and `distal` (the ulnar styloid beyond
    the dome along the radius's distal-shaft axis and the ulna's own axis, the ulnar variance, the radial styloid
    beyond the rim; joint round 13's and the neck rule);
  - `landmarks.py` for the humerus (H1, head sphere, TEW) and the frames.
The humerus is passed to R24a's elbow rules cut to its distal 70 mm (they use only the part within 4 mm of the
forearm bones), which changes no reading and saves time. R24a's `near` (a Python grid search) is replaced by a k-d
tree query with the same rule (any point of Q within `reach`, strictly).

The frames and landmarks are also given in the CT's world frame (nibabel's affine, RAS mm), which is right-handed;
R24b's (z, y, x) mm frame is mirrored, so frames are built in world coordinates only.
"""
import json
import os
import sys
from pathlib import Path

import nibabel as nib
import numpy as np
from scipy import ndimage as ndi
from scipy.spatial import cKDTree

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(HERE, "..", "r24b"))
import ctio  # noqa: E402
import landmarks as L  # noqa: E402
import elbow_wrist_ct as r24b  # noqa: E402

r24a = r24b.r24a
FL = r24b.FL
CROSS3 = ndi.generate_binary_structure(3, 1)
CROSS2 = ndi.generate_binary_structure(2, 1)
OUT = os.path.join(HERE, "out")


def near_kd(P, Q, reach):
    """R24a's `near` (any point of Q with squared distance < reach**2), by a k-d tree: every point of Q within
    reach * 1.001 is tested with R24a's own squared-distance comparison, so boundary cases fall the same way."""
    tree = cKDTree(Q)
    keep = np.zeros(len(P), bool)
    for i, js in enumerate(tree.query_ball_point(P, reach * 1.001)):
        if js and (((Q[js] - P[i]) ** 2).sum(1) < reach * reach).any():
            keep[i] = True
    return keep


r24a.near = near_kd


def load_labels(D, d, tag=""):
    im = nib.load(os.path.join(D, "ownmesh1", f"d{d}", f"labels{tag}.nii.gz"))
    return np.asarray(im.dataobj, dtype=np.uint8).T, np.asarray(im.affine, float)


def surface(mask, off, sp):
    m = np.pad(mask, 1)
    b = m & ~ndi.binary_erosion(m, structure=CROSS3)
    return (np.argwhere(b[1:-1, 1:-1, 1:-1]) + off) * sp


def sections(mask, off, sp, every=8):
    out = []
    for zl in range(mask.shape[0]):
        if (zl + off[0]) % every == 0 and mask[zl].any():
            m = np.pad(mask[zl], 1)
            bd = np.argwhere((m & ~ndi.binary_erosion(m, structure=CROSS2))[1:-1, 1:-1])
            out.append((np.c_[np.full(len(bd), zl), bd] + off) * sp)
    return np.concatenate(out)


def bone(lab, v):
    m = lab == v
    sl = tuple(slice(int(i.min()), int(i.max()) + 1) for i in np.nonzero(m))
    return m[sl], np.array([s.start for s in sl])


def to_world(P, sp, aff):
    """R24b-frame mm (z, y, x) to the CT's world mm."""
    idx = P / sp
    return idx[:, ::-1] @ aff[:3, :3].T + aff[:3, 3]


def dir_world(v, sp, aff):
    w = (v / sp)[::-1] @ aff[:3, :3].T
    return w / np.linalg.norm(w)


def humerus_measures(H, R, U, distal, pixel):
    ext, chord, a_h = r24a.max_lengths(H, H[::7], distal)
    gh, r, rms, n = L.head_sphere(H, a_h)
    w, el, em, u = L.tew(H, a_h, pixel, R)
    return {"humerus_h1_extent": ext, "humerus_h1_chord": chord, "humeral_head_radius": r, "humeral_head_rms": rms,
            "humeral_head_points": n, "tew": w, "tew_end_above_distal_end": [float((H @ u).max() - el @ u),
                                                                               float((H @ u).max() - em @ u)],
            "humerus_axis_vs_distal_shaft_deg": float(np.degrees(np.arccos(abs(a_h @ u))))}, gh, el, em, a_h


def frames(H, R, U, Uaxis, gh, el, em, res, distal):
    """The three ISB frames and their landmarks, all in the frame of the points given (right-handed only)."""
    _, _, a_r = r24a.max_lengths(R, R[::7], distal)
    _, _, a_u = r24a.max_lengths(U, Uaxis, distal)
    us = U @ a_u
    olec = U[int(np.argmin(us))]
    cor = np.array(res["coronoid_check"])
    dome = L.dome_point(U, a_u)
    Th = L.humerus_frame(gh, el, em)
    Tr, lr = L.radius_frame(R, U, a_r)
    Tu, lu = L.ulna_frame(U, a_u, dome, cor, olec)
    lm = {"GH": gh, "EL": el, "EM": em, **lr, **lu}
    # the radial head lies lateral of the ulna's notch in every rotation (the proximal radio-ulnar joint), whereas
    # the radius's distal end crosses in pronation, so the checks use the head
    rs = R @ a_r
    rhead = R[rs < rs.min() + 10.0].mean(0)
    checks = {
        "humerus_X_away_from_olecranon": float(Th[:3, 0] @ (olec - (el + em) / 2)) < 0,
        "humerus_Z_towards_radial_head": float(Th[:3, 2] @ (rhead - (el + em) / 2)) > 0,
        "ulna_Z_towards_radial_head": float(Tu[:3, 2] @ (rhead - cor)) > 0,
        # the elbows are straight: the ulna's X (from its own coronoid and olecranon) must point the humerus's way
        "ulna_X_with_humerus_X": float(Tu[:3, 0] @ Th[:3, 0]) > 0,
    }
    return {"humerus": Th, "radius": Tr, "ulna": Tu}, lm, checks


def donor(D, d, tag=""):
    lab, aff = load_labels(D, d, tag)
    _, sp, aff_ct = ctio.load_header(D, d)
    assert np.allclose(aff, aff_ct)
    m = ctio.meta(D, d)
    pts, grid = {}, {}
    for b, v in (("humerus", 1), ("ulna", 2), ("radius", 3)):
        mk, off = bone(lab, v)
        pts[b] = surface(mk, off, sp)
        grid[b] = sections(mk, off, sp)
    H, U, R = pts["humerus"], pts["ulna"], pts["radius"]
    Hd = H[H[:, 0] < H[:, 0].min() + 70.0]
    res = r24a.measure(f"MULTIS {d}", R, U, Hd, grid["radius"], grid["ulna"], r24b.DISTAL, r24a.ANT_IMAGE,
                       np.array([0, 0, 1.0]))
    res.update(r24b.extras(R, U, Hd, grid["radius"], grid["ulna"], r24b.DISTAL, np.array([0, 0, 1.0])))
    _, _, a_u = r24a.max_lengths(U, grid["ulna"], r24b.DISTAL)
    res["distal"] = r24b.distal(R, U, a_u)
    hm, gh, el, em, _ = humerus_measures(H, R, U, r24b.DISTAL, float(sp[1]))
    res.update(hm)
    # frames in world coordinates
    W = {b: to_world(p, sp, aff) for b, p in pts.items()}
    Wg = to_world(grid["ulna"], sp, aff)
    dist_w = dir_world(r24b.DISTAL, sp, aff)
    resw = dict(res)
    resw["coronoid_check"] = to_world(np.array([res["coronoid_check"]]), sp, aff)[0]
    ghw, elw, emw = (to_world(np.array([p]), sp, aff)[0] for p in (gh, el, em))
    T, lm, checks = frames(W["humerus"], W["radius"], W["ulna"], Wg, ghw, elw, emw, resw, dist_w)
    res.update({"donor": d, "sex": m["sex"], "age": m["age"], "height_cm": m["height_cm"], "mass_kg": m["mass_kg"],
                "px_mm": float(sp[1]), "frame": "CT world (nibabel affine, RAS mm)",
                "isb_frames": {b: t.tolist() for b, t in T.items()},
                "landmarks_world": {k: [float(x) for x in v] for k, v in lm.items()}, "frame_checks": checks,
                "surface_points": {b: int(len(p)) for b, p in pts.items()}})
    return res


def atlas(root):
    """The atlas row (BodyParts3D 4.0, seated as `models/arm/elbow-seated.json`): R24b's `atlas_row` unchanged, plus
    the humerus measures and frames by the same rules (mesh sampled 0.5 mm apart; model world frame, m -> mm)."""
    res = r24b.atlas_row(root)
    A = root / r24a.jr9.ATLAS
    hum = 1e3 * r24a.jr9.load_obj(A / "FJ3368.obj", 0.5e-3)
    rad = 1e3 * r24a.jr9.load_obj(A / "FJ3349.obj", 0.5e-3)
    uln = 1e3 * r24a.jr9.load_obj(A / "FJ3391.obj", 0.5e-3)
    seat = json.loads((root / "models/arm/elbow-seated.json").read_text())["seating"]
    rot = np.array(seat["ulna"]["rotation"])
    tr = 1e3 * np.array(seat["ulna"]["translation"])
    slide = 1e3 * np.array(seat["radius_slide"])
    U = uln @ rot.T + tr
    R = rad @ rot.T + tr + slide
    distal = np.array([0.0, -1.0, 0.0])
    hm, gh, el, em, _ = humerus_measures(hum, R, U, distal, 0.0)
    res.update(hm)
    distal_dir = -r24a.unit(np.array(seat["forearm_axis"]))
    T, lm, checks = frames(hum, R, U, U, gh, el, em, res, distal_dir)
    res.update({"isb_frames": {b: t.tolist() for b, t in T.items()}, "frame": "model world (atlas, seated), mm",
                "landmarks_world": {k: [float(x) for x in v] for k, v in lm.items()}, "frame_checks": checks})
    return res


def main():
    root = Path(sys.argv[1]).resolve()
    D, d = sys.argv[2], sys.argv[3]
    tag = sys.argv[4] if len(sys.argv) > 4 else ""
    os.makedirs(OUT, exist_ok=True)
    res = atlas(root) if d == "atlas" else donor(D, d, tag)
    name = "atlas_measure.json" if d == "atlas" else f"d{d}{tag}_measure.json"
    with open(os.path.join(OUT, name), "w") as fh:
        json.dump(res, fh, indent=1, sort_keys=True, default=lambda o: o.tolist() if hasattr(o, "tolist") else float(o))
        fh.write("\n")
    keys = ["humerus_h1_extent", "humerus_h1_chord", "humeral_head_radius", "tew", "radius_m1_extent",
            "ulna_m1_extent", "olecranon_beyond_head_top_on_ulna_axis", "coronoid_beyond_head_top_on_ulna_axis",
            "trochlear_groove_radius", "capitellum_sphere_radius", "notch_arc_deg"]
    print(d, " ".join(f"{k}={res[k]:.2f}" for k in keys), res.get("frame_checks"))


if __name__ == "__main__":
    main()
