#!/usr/bin/env python3
"""Own-mesh stage 1: per-donor quality checks of the humerus, ulna and radius labels.

    .tools/seg-env/bin/python -I tools/research/ownmesh1/quality.py <research-data dir> <donor>

Writes tools/research/ownmesh1/out/d<donor>_quality.json. Per bone (constructed checks):
  volume         filled label, mm3;
  pieces         6-connected pieces of the label, and the volume outside the largest;
  extent         along the bone's principal axis (from the label's voxel centres), mm;
  cortex ring    in every axial slice of the shaft (20-80 % of the extent; the bones lie within about 15 degrees of
                 the slices), whether the bone above 550 HU (R24b's CORE) closes round a lumen: its largest
                 8-connected piece's filled area exceeds its own by 5 % or more (trabecular islands in the lumen are
                 other pieces and do not count). Also at 400 HU. Bone round 2's
                 walls (`bone2`) are 2.9-3.9 mm thick here, so a slice without a closed ring is a defect or a
                 nutrient canal;
  end cover      the share of the outer surface voxels (6-neighbour boundary) of the distal and proximal 15 % with a
                 voxel of the bone at or above 400 HU within one voxel (3 x 3 x 3; the boundary voxel itself is
                 partial volume): how much of the end is closed by cortex, which R24a lost and R24b recovered;
  contacts       the brightest touching voxel pair between the final labels (`seg.json`), against MERGE (330 HU).
"""
import json
import os
import sys

import nibabel as nib
import numpy as np
from scipy import ndimage as ndi

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import ctio  # noqa: E402

CROSS3 = ndi.generate_binary_structure(3, 1)
EIGHT = np.ones((3, 3), bool)


def ring_closed(m2d):
    lab, n = ndi.label(m2d, structure=EIGHT)
    if n == 0:
        return False
    cnt = np.bincount(lab.ravel())
    cnt[0] = 0
    big = lab == int(np.argmax(cnt))
    return ndi.binary_fill_holes(big).sum() >= 1.05 * big.sum()


def main():
    D, d = sys.argv[1], sys.argv[2]
    vol, sp, _ = ctio.load(D, d)
    im = nib.load(os.path.join(D, "ownmesh1", f"d{d}", "labels.nii.gz"))
    lab = np.asarray(im.dataobj, dtype=np.uint8).T
    with open(os.path.join(D, "ownmesh1", f"d{d}", "seg.json")) as fh:
        seg = json.load(fh)
    vox = float(np.prod(sp))
    out = {"donor": d, "contacts_hu": seg["contacts_hu"], "merge_hu": seg["merge_hu"],
           "regions_joined": seg["regions_joined"], "dropped_groups_mm3": seg.get("dropped_groups_mm3"),
           "hand_groups": {k: round(v, 1) for k, v in seg["volumes_mm3"].items() if int(k) >= 10}}
    for name, v in (("humerus", 1), ("ulna", 2), ("radius", 3)):
        m = lab == v
        sl = tuple(slice(int(i.min()), int(i.max()) + 1) for i in np.nonzero(m))
        mk, ct = m[sl], vol[sl]
        pl, n = ndi.label(mk, structure=CROSS3)
        cnt = np.bincount(pl.ravel())[1:]
        idx = np.argwhere(mk) * sp
        c = idx.mean(0)
        _, _, vt = np.linalg.svd(idx[::50] - c, full_matrices=False)
        a = vt[0] if vt[0][0] > 0 else -vt[0]  # pointing proximally (z rises proximally)
        s = (idx - c) @ a
        ext = float(s.max() - s.min())
        tilt = float(np.degrees(np.arccos(abs(a[0]))))
        zs = np.nonzero(mk.any(axis=(1, 2)))[0]
        z0, z1 = zs[0], zs[-1]
        ring = {}
        for hu in (550, 400):
            ok = tot = 0
            for z in range(int(z0 + 0.2 * (z1 - z0)), int(z0 + 0.8 * (z1 - z0)) + 1):
                tot += 1
                ok += ring_closed(mk[z] & (ct[z] >= hu))
            ring[str(hu)] = round(ok / tot, 4)
        b = mk & ~ndi.binary_erosion(np.pad(mk, 1), structure=CROSS3)[1:-1, 1:-1, 1:-1]
        bz = np.argwhere(b)[:, 0]
        hu_b = ndi.maximum_filter(np.where(mk, ct, -1000), size=3)[b]
        span = z1 - z0
        cover = {"distal_15pct": round(float((hu_b[bz <= z0 + 0.15 * span] >= 400).mean()), 4),
                 "proximal_15pct": round(float((hu_b[bz >= z1 - 0.15 * span] >= 400).mean()), 4)}
        out[name] = {"volume_mm3": round(float(mk.sum() * vox), 1), "pieces": int(n),
                     "outside_largest_mm3": round(float((cnt.sum() - cnt.max()) * vox), 1),
                     "extent_principal_mm": round(ext, 2), "axis_tilt_to_slices_deg": round(tilt, 2),
                     "shaft_slices_with_closed_cortex_ring": ring, "end_surface_share_ge_400hu": cover}
    os.makedirs(os.path.join(HERE, "out"), exist_ok=True)
    with open(os.path.join(HERE, "out", f"d{d}_quality.json"), "w") as fh:
        json.dump(out, fh, indent=1, sort_keys=True)
        fh.write("\n")
    print(d, {b: (out[b]["volume_mm3"], out[b]["pieces"], out[b]["shaft_slices_with_closed_cortex_ring"],
                  out[b]["end_surface_share_ge_400hu"]) for b in ("humerus", "ulna", "radius")})


if __name__ == "__main__":
    main()
