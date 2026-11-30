"""ST4 steps 4-5: R25b M3's own contouring rule applied to the model's voxels (like for like with T-F6).

    <main>/.tools/seg-env/bin/python -I tools/research/st4/m3_on_model.py target/st4/labels.bin [cube_mm]

R25b M3 (`tools/research/r25b/ct/m3_fat_volumes.py`) contoured the elbow's fat pads and the cubital fossa fat on
nine donors' CT. Here the same rule runs on a CT-like image made from the model: the labelled volume
(`arm_volume --labels`, 1 mm voxels, atlas frame: z up, the arm hanging straight as the donors lay), with the two
fat bodies as ST4 builds them (`biomech_arm::tissue_fat_pads`): each label's voxels gathered on cubes of
`cube_mm` (2 mm), a cube filled when at least half its voxels are the label; the fossa fat only in front of the
epicondylar plane (the plane through the epicondyles' midpoint holding the epicondylar axis and the vertical).

The image: bone 1000 HU, every fat the model builds -100 HU (the subcutaneous fat, the pads and the fossa fat as
built), every other tissue +50 HU (muscle, tendon, ligament, cartilage, capsule, fascia, filler, bundles, skin),
voxels of the two fat labels the model does not build -100 HU but not counted as fat, outside -1000 HU. The rule
is M3's, with its constants (`fascia.subfascial` for the envelope at a closing radius of 4 and 12 mm; pads: fat
under the envelope within 10 mm of bone, 10 mm below to 45 mm above the epicondylar level, seeded within 3 mm of
bone 3-25 mm above it between the pillars; cubital fossa: fat under the envelope in front of the epicondylar axis
line at humerus levels 0.92-1.12, outside the anterior pad). The frame is the atlas's landmarks
(`models/atlas/bodyparts3d/landmarks.json`): the epicondyles and the humeral head's centre.

Prints the built bodies' volumes and M3's reading of them; writes `tools/research/st4/out/m3_on_model.txt`.
"""
import json
import os
import sys

import numpy as np
from scipy import ndimage as ndi

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(ROOT, "tools", "research", "r25b", "ct"))
import fascia  # noqa: E402

PAD_LO, PAD_HI = -10.0, 45.0
SEED_LO, SEED_HI, SEED_D, SEED_U = 3.0, 25.0, 3.0, 0.25
DMAX = 10.0
WIDE_CLOSE = 12.0
FAT_KINDS = ("subcutaneous_fat", "axillary_fat")
BONES = ("humerus", "ulna", "radius", "scapula")


def landmarks():
    d = json.load(open(os.path.join(ROOT, "models", "atlas", "bodyparts3d", "landmarks.json")))
    out = {}
    for e in d["landmarks"]:
        if e["landmark"] in ("humeral_head_centre", "medial_epicondyle", "lateral_epicondyle"):
            out[e["landmark"]] = np.array(e["release4_mesh_m"]) * 1e3
    return out


def cubes(mask, factor, origin_ok=None):
    """The mask gathered on cubes of `factor` voxels (aligned to the grid's origin), a cube filled when at least
    half its voxels are set; returned on the voxels (each filled cube's voxels all set)."""
    nz, ny, nx = mask.shape
    cz, cy, cx = nz // factor, ny // factor, nx // factor
    m = mask[:cz * factor, :cy * factor, :cx * factor].reshape(cz, factor, cy, factor, cx, factor)
    share = m.mean(axis=(1, 3, 5))
    filled = share >= 0.5
    if origin_ok is not None:
        filled &= origin_ok(cz, cy, cx, factor)
    out = np.zeros_like(mask)
    out[:cz * factor, :cy * factor, :cx * factor] = np.repeat(np.repeat(np.repeat(filled, factor, 0), factor, 1),
                                                             factor, 2)
    return out, int(filled.sum())


def main():
    path = sys.argv[1]
    cube_mm = float(sys.argv[2]) if len(sys.argv) > 2 else 2.0
    header = json.load(open(os.path.splitext(path)[0] + ".json"))
    n = header["size"]
    h = header["voxel_mm"]
    origin = np.array(header["origin_mm"])
    names = header["labels"]
    labels = np.fromfile(path, dtype=np.uint8).reshape(n[2], n[1], n[0])  # [k][j][i]
    lm = landmarks()
    med, lat, head = lm["medial_epicondyle"], lm["lateral_epicondyle"], lm["humeral_head_centre"]
    mid = 0.5 * (med + lat)
    z_ie = mid[2]
    span = head[2] - z_ie
    axis = lat - med
    axis[2] = 0.0
    lateral = axis / np.linalg.norm(axis)
    # Posterior: horizontal, square to the epicondylar axis, toward +y (atlas y is back).
    posterior = np.array([-lateral[1], lateral[0], 0.0])
    if posterior[1] < 0:
        posterior = -posterior
    width = float(np.linalg.norm((lat - med)[:2]))
    # Work on the elbow's box: levels -0.15 .. +0.10 of the span and 45 mm round.
    k_lo = int(np.floor((z_ie - 0.15 * span - origin[2]) / h))
    k_hi = int(np.ceil((z_ie + max(0.10 * span, PAD_HI + 5.0) - origin[2]) / h))
    centre_ij = (mid[:2] - origin[:2]) / h
    r = int(70 / h)
    i_lo, i_hi = max(0, int(centre_ij[0]) - r), min(n[0], int(centre_ij[0]) + r)
    j_lo, j_hi = max(0, int(centre_ij[1]) - r), min(n[1], int(centre_ij[1]) + r)
    L = labels[k_lo:k_hi, j_lo:j_hi, i_lo:i_hi]
    kk, jj, ii = np.meshgrid(np.arange(k_lo, k_hi), np.arange(j_lo, j_hi), np.arange(i_lo, i_hi), indexing="ij")
    X = origin[0] + (ii + 0.5) * h
    Y = origin[1] + (jj + 0.5) * h
    Z = origin[2] + (kk + 0.5) * h
    id_of = {name: idx for idx, name in enumerate(names)}
    pads_label = L == id_of["elbow_fat_pads"]
    fossa_label = L == id_of["elbow_fat"]
    # The built bodies, on cubes aligned to the volume's grid.
    factor = int(round(cube_mm / h))
    pad_full = labels == id_of["elbow_fat_pads"]
    fossa_full = labels == id_of["elbow_fat"]
    pads_built_full, pad_cubes = cubes(pad_full, factor)

    def in_front(cz, cy, cx, f):
        zc = origin[2] + (np.arange(cz) + 0.5) * f * h
        yc = origin[1] + (np.arange(cy) + 0.5) * f * h
        xc = origin[0] + (np.arange(cx) + 0.5) * f * h
        Zc, Yc, Xc = np.meshgrid(zc, yc, xc, indexing="ij")
        w = (Xc - mid[0]) * posterior[0] + (Yc - mid[1]) * posterior[1]
        return w < 0.0
    fossa_built_full, fossa_cubes = cubes(fossa_full, factor, in_front)
    pads_built = pads_built_full[k_lo:k_hi, j_lo:j_hi, i_lo:i_hi]
    fossa_built = fossa_built_full[k_lo:k_hi, j_lo:j_hi, i_lo:i_hi]
    vv = h ** 3 / 1000.0
    # The CT-like image.
    hu = np.full(L.shape, 50.0, dtype=np.float32)
    hu[L == 0] = -1000.0
    fat = np.zeros(L.shape, bool)
    for name in FAT_KINDS:
        if name in id_of:
            fat |= L == id_of[name]
    fat |= pads_built | fossa_built
    hu[fat | pads_label | fossa_label] = -100.0
    bone = np.zeros(L.shape, bool)
    for name in BONES:
        if name in id_of:
            bone |= L == id_of[name]
    hu[bone] = 1000.0
    # Per slice: the envelope (4 and 12 mm) and the frame.
    S = np.zeros(L.shape, bool)
    SW = np.zeros(L.shape, bool)
    U = np.zeros(L.shape, np.float32)
    W = np.zeros(L.shape, np.float32)
    for k in range(L.shape[0]):
        arm = L[k] != 0
        if not arm.any():
            continue
        arm = ndi.binary_fill_holes(arm)
        _, S[k] = fascia.subfascial(hu[k], h, arm)
        _, SW[k] = fascia.subfascial(hu[k], h, arm, r_close=WIDE_CLOSE)
        b = bone[k]
        if b.any():
            cy, cx = ndi.center_of_mass(b)
            by, bx = origin[1] + (j_lo + cy + 0.5) * h, origin[0] + (i_lo + cx + 0.5) * h
        else:
            by, bx = mid[1], mid[0]
        U[k] = (X[k] - bx) * lateral[0] + (Y[k] - by) * lateral[1]
        W[k] = (X[k] - bx) * posterior[0] + (Y[k] - by) * posterior[1]
    Wax = (X - mid[0]) * posterior[0] + (Y - mid[1]) * posterior[1]
    D = ndi.distance_transform_edt(~bone, sampling=(h, h, h))
    lev = Z - z_ie  # mm, + proximal
    padz = (lev >= PAD_LO) & (lev <= PAD_HI)
    R = fat & S & (D <= DMAX) & padz
    seedz = (lev >= SEED_LO) & (lev <= SEED_HI)
    seed = R & seedz & (D <= SEED_D) & (np.abs(U) < SEED_U * width)
    lab, _ = ndi.label(R)
    a_ids = np.unique(lab[seed & (W < 0)])
    p_ids = np.unique(lab[seed & (W > 0)])
    a_ids, p_ids = a_ids[a_ids > 0], p_ids[p_ids > 0]
    pads = np.isin(lab, np.union1d(a_ids, p_ids))
    ant = pads & (W < 0)
    pos = pads & (W >= 0)
    cfz = (lev >= -0.12 * span) & (lev <= 0.08 * span)
    cub = fat & S & (Wax < 0) & cfz & ~ant
    cub_wide = fat & SW & (Wax < 0) & cfz & ~ant
    lines = [
        f"ST4: R25b M3's rule on the model's voxels (cubes of {cube_mm:g} mm; {path})",
        f"frame: epicondylar level z {z_ie:.1f} mm, width {width:.1f} mm, humerus span {span:.1f} mm",
        f"labels (1 mm voxels): elbow_fat_pads {pad_full.sum() * vv:.3f} cm3, elbow_fat {fossa_full.sum() * vv:.3f} cm3",
        f"built: pads {pad_cubes} cubes = {pads_built_full.sum() * vv:.3f} cm3; fossa fat (in front of the "
        f"epicondylar plane) {fossa_cubes} cubes = {fossa_built_full.sum() * vv:.3f} cm3",
        f"M3 on the model: pads {(ant.sum() + pos.sum()) * vv:.3f} cm3 (anterior {ant.sum() * vv:.3f}, posterior "
        f"{pos.sum() * vv:.3f}); of them in the built pads {((ant | pos) & pads_built).sum() * vv:.3f}, in the built "
        f"fossa fat {((ant | pos) & fossa_built).sum() * vv:.3f}, subcutaneous {((ant | pos) & ~pads_built & ~fossa_built).sum() * vv:.3f}",
        f"M3 on the model: cubital fossa {cub.sum() * vv:.3f} cm3 (4 mm envelope), {cub_wide.sum() * vv:.3f} cm3 "
        f"(12 mm); of the 4 mm reading in the built fossa fat {(cub & fossa_built).sum() * vv:.3f}, in the built "
        f"pads {(cub & pads_built).sum() * vv:.3f}, other fat {(cub & ~fossa_built & ~pads_built).sum() * vv:.3f}",
        f"the built pads against M3's conditions: in its levels ({PAD_LO:+.0f} to {PAD_HI:+.0f} mm) "
        f"{(pads_built & padz).sum() * vv:.3f}, under the 4 mm envelope {(pads_built & S).sum() * vv:.3f}, within "
        f"{DMAX:.0f} mm of bone {(pads_built & (D <= DMAX)).sum() * vv:.3f}, all three {(pads_built & R).sum() * vv:.3f}, "
        f"of which seeded {(pads_built & pads).sum() * vv:.3f}; below the window {(pads_built & (lev < PAD_LO)).sum() * vv:.3f}",
        "R25b M3 on nine donors (sexes equal): pads 3.24 (3.23 +/- 0.65) cm3; cubital fossa 2.85 (2.9 +/- 1.3, 4 mm) "
        "and 3.96 (4.1 +/- 1.5, 12 mm) cm3",
    ]
    text = "\n".join(lines) + "\n"
    print(text, end="")
    os.makedirs(os.path.join(HERE, "out"), exist_ok=True)
    name = "m3_on_model.txt" if cube_mm == 2.0 else f"m3_on_model_{cube_mm:g}mm.txt"
    open(os.path.join(HERE, "out", name), "w").write(text)


if __name__ == "__main__":
    main()
