#!/usr/bin/env python3
"""Own-mesh stage 1: surface meshes of the humerus, the ulna and the radius of one donor, in the CT's world frame.

    .tools/seg-env/bin/python -I tools/research/ownmesh1/mesh.py <research-data dir> <donor> <out dir> [--edge MM]

Writes <out dir>/d<donor>_<bone>.ply (binary little-endian, float32 vertices in mm, int32 triangles, outward
normals by the right-hand rule) and prints one JSON line per bone with its checks. The rule (constructed):
  1. the bone's filled label (`segment.py`), largest 26-connected piece only (others are counted and reported),
     with its enclosed cavities filled in 3-D (marrow spaces no slice fill reached; their volume is reported);
  2. smoothing that keeps the volume: the 0/1 mask is blurred by a Gaussian of SIGMA mm (per axis in voxels) and the
     surface is the 0.5 level of the blur. For a surface whose radii of curvature are much larger than SIGMA the
     0.5 level stays on the voxel boundary, so the enclosed volume is kept (the check below states how well);
  3. sampling to a stated edge length: the blurred field is resampled trilinearly on an isotropic grid of EDGE mm
     and the 0.5 level extracted there by marching cubes (scikit-image, Lewiner), so the edges are about EDGE long
     (their mean and spread are reported). This is the decimation: one rule, no quadric collapse, byte for byte
     reproducible;
  4. the largest piece of the surface is kept (the blur can cut a thread of bone thinner than about SIGMA off, or
     close a marrow space into an inner shell; the dropped pieces' signed volumes are reported);
  5. checks: every edge shared by exactly two triangles (closed, edge-manifold), one connected piece, Euler
     characteristic 2 (a sphere's topology), the mesh volume against the voxel volume.
The MULTIS CT is CC BY 4.0 (`multis-simtk`, `schimmoeller2020`); the meshes are derived works under the same
licence, credited to MULTIS (Cleveland Clinic Foundation).
"""
import json
import os
import struct
import sys

import nibabel as nib
import numpy as np
from scipy import ndimage as ndi
from scipy.sparse import coo_matrix
from scipy.sparse.csgraph import connected_components
from skimage.measure import marching_cubes

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import ctio  # noqa: E402

SIGMA = 0.5
EDGE = 1.3
BONES = (("humerus", 1), ("ulna", 2), ("radius", 3))


def largest_piece(mask):
    lab, n = ndi.label(mask, structure=np.ones((3, 3, 3), bool))
    if n <= 1:
        return mask, []
    cnt = np.bincount(lab.ravel())
    cnt[0] = 0
    k = int(np.argmax(cnt))
    rest = sorted((int(c) for i, c in enumerate(cnt) if i not in (0, k) and c > 0), reverse=True)
    return lab == k, rest


def extract(mask, sp, edge=EDGE, sigma=SIGMA):
    """Vertices in voxel-index (z, y, x) units of the mask's own grid, and triangles."""
    pad = int(np.ceil(3 * sigma / sp.min())) + 2
    m = np.pad(mask.astype(np.float32), pad)
    f = ndi.gaussian_filter(m, sigma=sigma / sp, mode="constant")
    shape_mm = (np.array(m.shape) - 1) * sp
    n = np.floor(shape_mm / edge).astype(int) + 1
    grids = [np.arange(k) * edge / s for k, s in zip(n, sp)]
    # trilinear resampling, axis by axis (separable, exact for trilinear)
    g = f
    for ax, coords in enumerate(grids):
        i0 = np.clip(np.floor(coords).astype(int), 0, g.shape[ax] - 2)
        t = (coords - i0).astype(np.float32)
        a = np.take(g, i0, axis=ax)
        b = np.take(g, i0 + 1, axis=ax)
        shp = [1, 1, 1]
        shp[ax] = len(coords)
        g = a + (b - a) * t.reshape(shp)
    v, tri, _, _ = marching_cubes(g, level=0.5, spacing=(edge, edge, edge), method="lewiner")
    v = v / sp - pad  # mm on the iso grid -> voxel index of the mask
    return v, tri.astype(np.int64)


def checks(V, F):
    e = np.sort(np.concatenate([F[:, [0, 1]], F[:, [1, 2]], F[:, [2, 0]]]), axis=1)
    _, cnt = np.unique(e[:, 0] * (len(V) + 1) + e[:, 1], return_counts=True)
    manifold = bool((cnt == 2).all())
    nE = len(cnt)
    chi = len(V) - nE + len(F)
    g = coo_matrix((np.ones(len(e)), (e[:, 0], e[:, 1])), shape=(len(V), len(V)))
    pieces, _ = connected_components(g, directed=False)
    a, b, c = V[F[:, 0]], V[F[:, 1]], V[F[:, 2]]
    vol = float(np.einsum("ij,ij->i", a, np.cross(b, c)).sum() / 6.0)
    area = float(np.linalg.norm(np.cross(b - a, c - a), axis=1).sum() / 2)
    el = np.linalg.norm(np.concatenate([b - a, c - b, a - c]), axis=1)
    return {"closed_manifold": manifold, "euler": int(chi), "pieces": int(pieces), "volume_mm3": vol,
            "area_mm2": area, "edge_mean_mm": float(el.mean()), "edge_p5_mm": float(np.percentile(el, 5)),
            "edge_p95_mm": float(np.percentile(el, 95)), "vertices": int(len(V)), "triangles": int(len(F))}


def keep_largest(V, F):
    """The mesh's largest piece by enclosed volume; the signed volumes of the others (negative: an inner shell)."""
    e = np.concatenate([F[:, [0, 1]], F[:, [1, 2]]])
    g = coo_matrix((np.ones(len(e)), (e[:, 0], e[:, 1])), shape=(len(V), len(V)))
    n, comp = connected_components(g, directed=False)
    if n == 1:
        return V, F, []
    a, b, c = V[F[:, 0]], V[F[:, 1]], V[F[:, 2]]
    tv = np.einsum("ij,ij->i", a, np.cross(b, c)) / 6.0
    fc = comp[F[:, 0]]
    vols = np.bincount(fc, weights=tv, minlength=n)
    k = int(np.argmax(np.abs(vols)))
    keepv = comp == k
    newidx = np.cumsum(keepv) - 1
    F2 = newidx[F[fc == k]]
    return V[keepv], F2, [round(float(v), 1) for i, v in enumerate(vols) if i != k]


def write_ply(path, V, F, comment):
    with open(path, "wb") as fh:
        hdr = ("ply\nformat binary_little_endian 1.0\n" + "".join(f"comment {c}\n" for c in comment) +
               f"element vertex {len(V)}\nproperty float x\nproperty float y\nproperty float z\n"
               f"element face {len(F)}\nproperty list uchar int vertex_indices\nend_header\n")
        fh.write(hdr.encode("ascii"))
        fh.write(np.ascontiguousarray(V, dtype="<f4").tobytes())
        rec = np.zeros(len(F), dtype=[("n", "u1"), ("i", "<i4", 3)])
        rec["n"] = 3
        rec["i"] = F
        fh.write(rec.tobytes())


def main():
    D, d, out = sys.argv[1], sys.argv[2], sys.argv[3]
    edge = float(sys.argv[sys.argv.index("--edge") + 1]) if "--edge" in sys.argv else EDGE
    os.makedirs(out, exist_ok=True)
    im = nib.load(os.path.join(D, "ownmesh1", f"d{d}", "labels.nii.gz"))
    lab = np.asarray(im.dataobj, dtype=np.uint8).T
    aff = np.asarray(im.affine, float)
    _, sp, _ = ctio.load_header(D, d)
    vox = float(np.prod(sp))
    for name, v in BONES:
        m = lab == v
        sl = tuple(slice(int(i.min()), int(i.max()) + 1) for i in np.nonzero(m))
        off = np.array([s.start for s in sl])
        piece, rest = largest_piece(m[sl])
        cavities = int(ndi.binary_fill_holes(piece).sum() - piece.sum())
        piece = ndi.binary_fill_holes(piece)
        V, F = extract(piece, sp, edge)
        idx = (V + off)[:, ::-1]  # (x, y, z) voxel index
        W = idx @ aff[:3, :3].T + aff[:3, 3]
        W, F, dropped = keep_largest(W, F)
        c = checks(W, F)
        if c["volume_mm3"] < 0:  # the (z, y, x) -> world map may mirror: turn the triangles so normals point out
            F = F[:, ::-1]
            c = checks(W, F)
        c.update({"donor": d, "bone": name, "edge_target_mm": edge, "sigma_mm": SIGMA,
                  "voxel_volume_mm3": float(piece.sum() * vox),
                  "cavities_filled_mm3": round(cavities * vox, 1),
                  "mesh_pieces_dropped_mm3": dropped, "other_pieces_mm3": [round(r * vox, 1) for r in rest]})
        c["volume_ratio"] = c["volume_mm3"] / c["voxel_volume_mm3"]
        write_ply(os.path.join(out, f"d{d}_{name}.ply"), W, F,
                  [f"Kenoma own-mesh stage 1: MULTIS in vitro donor {d}, {name}, CT world frame (RAS mm)",
                   "Derived from MULTIS (Cleveland Clinic Foundation, simtk.org/projects/multis), CC BY 4.0",
                   f"rule: tools/research/ownmesh1/mesh.py sigma {SIGMA} mm, edge {edge} mm"])
        print(json.dumps(c, sort_keys=True))


if __name__ == "__main__":
    main()
