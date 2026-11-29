"""Own-mesh stage 1b: shared pieces for the hand bones of the MULTIS donors.

- the bone names and the label numbers used in every donor's hand labels;
- Andreassen 2026's three CT hands (`andreassen2026data`, CC BY 4.0), the prior that places one seed per bone. The
  files are in git-ignored `local/research-data/andreassen2026/extracted/` (fetched by `../r19a/r19a_fetch.py`; owner's
  rule of 2026-11-28), each checked against its sha256 in the committed `models/ct/andreassen2026/manifest.json`;
- rigid and similarity alignment (Umeyama's closed form, `umeyama1991`) and iterative closest points;
- a closed triangle mesh's volume, centroid and voxelisation;
- the crop grid's voxel <-> world (RAS mm) maps.
numpy and scipy only.
"""
import hashlib
import json
import os
import sys

import numpy as np
from scipy import ndimage as ndi
from scipy.spatial import cKDTree

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
ANDREASSEN = os.path.join(ROOT, "models", "ct", "andreassen2026")
sys.path.insert(0, os.path.join(HERE, ".."))
from local_root import research_data  # noqa: E402

ANDREASSEN_LOCAL = research_data("andreassen2026")

CARPALS = ["Scaphoid", "Lunate", "Triquetrum", "Pisiform", "Trapezium", "Trapezoid", "Capitate", "Hamate"]
METACARPALS = ["Mc1", "Mc2", "Mc3", "Mc4", "Mc5"]
# rays: metacarpal, then proximal (Fp), middle (Sp) and distal (Tp) phalanx; the thumb has no middle phalanx
RAYS = {1: ["Mc1", "Fp1", "Tp1"], 2: ["Mc2", "Fp2", "Sp2", "Tp2"], 3: ["Mc3", "Fp3", "Sp3", "Tp3"],
        4: ["Mc4", "Fp4", "Sp4", "Tp4"], 5: ["Mc5", "Fp5", "Sp5", "Tp5"]}
PHALANGES = [b for r in RAYS.values() for b in r[1:]]
HAND = CARPALS + METACARPALS + PHALANGES
LABEL = {"Ulna": 2, "Radius": 3}
LABEL.update({b: 20 + i for i, b in enumerate(CARPALS)})
LABEL.update({b: 31 + i for i, b in enumerate(METACARPALS)})
LABEL.update({f"Fp{k}": 40 + k for k in range(1, 6)})
LABEL.update({f"Sp{k}": 50 + k for k in range(2, 6)})
LABEL.update({f"Tp{k}": 60 + k for k in range(1, 6)})
NAME = {v: k for k, v in LABEL.items()}
UNNAMED0 = 100
# participant 3's trapezium and trapezoid files carry each other's names (models/ct/andreassen2026/README.md)
FILE_NAME = {("3", "Trapezium"): "Trapezoid", ("3", "Trapezoid"): "Trapezium"}


# ------------------------------------------------------------------ Andreassen 2026's CT hands
def _manifest():
    with open(os.path.join(ANDREASSEN, "manifest.json")) as fh:
        return {f["file"]: f["sha256"] for f in json.load(fh)["files"]}


def load_andreassen(participant, bones):
    """{bone: (V (n, 3) float64 mm in the participant's radius frame, F (m, 3) int64)}: +x ulnar, +y volar,
    +z distal (Andreassen's radius coordinate system)."""
    sha = _manifest()
    out = {}
    for b in bones:
        fb = FILE_NAME.get((participant, b), b)
        rel = (f"extracted/Data/Participant_{participant}_R/Geometries/Smoothed/"
               f"Participant_{participant}_R_{fb}_Ac_Smooth.stl")
        path = os.path.join(ANDREASSEN_LOCAL, rel)
        if not os.path.exists(path):
            raise SystemExit(f"{path}: not found. Fetch the Andreassen 2026 data once with: python3 -I "
                             "tools/research/r19a/r19a_fetch.py local/research-data/andreassen2026")
        with open(path, "rb") as fh:
            raw = fh.read()
        if hashlib.sha256(raw).hexdigest() != sha.get(rel):
            raise SystemExit(f"{rel}: sha256 does not match models/ct/andreassen2026/manifest.json")
        n = int(np.frombuffer(raw[80:84], "<u4")[0])
        if len(raw) < 84 + 50 * n:
            raise SystemExit(f"{rel}: truncated STL")
        rec = np.frombuffer(raw[84:84 + 50 * n], dtype=np.dtype([("n", "<3f4"), ("v", "<3f4", (3,)), ("a", "<u2")]))
        P = rec["v"].reshape(-1, 3).astype(np.float64)
        key = np.round(P, 5)
        uniq, inv = np.unique(key, axis=0, return_inverse=True)
        V = np.zeros((len(uniq), 3))
        V[inv.ravel()] = P
        out[b] = (V, inv.reshape(-1, 3).astype(np.int64))
    return out


# ------------------------------------------------------------------ meshes
def volume_centroid(V, F):
    a, b, c = V[F[:, 0]], V[F[:, 1]], V[F[:, 2]]
    tv = np.einsum("ij,ij->i", a, np.cross(b, c)) / 6.0
    vol = tv.sum()
    return float(vol), (tv[:, None] * (a + b + c) / 4.0).sum(0) / vol


def voxelise(V, F, h):
    """Inside of a closed mesh on a grid of spacing h (z-ray parity). Returns (mask (nx, ny, nz), origin)."""
    lo = V.min(0) - 2 * h
    n = np.ceil((V.max(0) + 2 * h - lo) / h).astype(int) + 1
    xs = lo[0] + h * np.arange(n[0])
    ys = lo[1] + h * np.arange(n[1])
    cross = [[[] for _ in range(n[1])] for _ in range(n[0])]
    a, b, c = V[F[:, 0]], V[F[:, 1]], V[F[:, 2]]
    for t in range(len(F)):
        p0, p1, p2 = a[t], b[t], c[t]
        x0, x1 = min(p0[0], p1[0], p2[0]), max(p0[0], p1[0], p2[0])
        y0, y1 = min(p0[1], p1[1], p2[1]), max(p0[1], p1[1], p2[1])
        i0, i1 = int(np.ceil((x0 - lo[0]) / h)), int(np.floor((x1 - lo[0]) / h))
        j0, j1 = int(np.ceil((y0 - lo[1]) / h)), int(np.floor((y1 - lo[1]) / h))
        if i1 < i0 or j1 < j0:
            continue
        det = (p1[1] - p2[1]) * (p0[0] - p2[0]) + (p2[0] - p1[0]) * (p0[1] - p2[1])
        if abs(det) < 1e-12:
            continue
        for i in range(i0, i1 + 1):
            for j in range(j0, j1 + 1):
                x, y = xs[i], ys[j]
                l0 = ((p1[1] - p2[1]) * (x - p2[0]) + (p2[0] - p1[0]) * (y - p2[1])) / det
                l1 = ((p2[1] - p0[1]) * (x - p2[0]) + (p0[0] - p2[0]) * (y - p2[1])) / det
                l2 = 1 - l0 - l1
                if l0 >= 0 and l1 >= 0 and l2 >= 0:
                    cross[i][j].append(l0 * p0[2] + l1 * p1[2] + l2 * p2[2])
    m = np.zeros(n, bool)
    zs = lo[2] + h * np.arange(n[2])
    for i in range(n[0]):
        for j in range(n[1]):
            zc = sorted(cross[i][j])
            for k in range(0, len(zc) - 1, 2):
                m[i, j, (zs >= zc[k]) & (zs < zc[k + 1])] = True
    return m, lo


def interior_points(V, F, h=0.3, depth_share=0.4, min_depth=0.6, cap_share=1.0):
    """Points of the mesh's inside at least max(min_depth, depth_share x D) from its surface, but no more than
    cap_share x D (D: its largest inner depth), and the inside's volume (mm^3)."""
    m, lo = voxelise(V, F, h)
    dist = ndi.distance_transform_edt(m) * h
    d = min(max(min_depth, depth_share * float(dist.max())), cap_share * float(dist.max()))
    idx = np.argwhere(m & (dist >= d))
    return lo + h * idx, float(m.sum() * h ** 3)


# ------------------------------------------------------------------ alignment
def umeyama(src, dst, with_scale):
    """s, R, t minimising |s R src + t - dst|^2 (no reflection)."""
    ms, md = src.mean(0), dst.mean(0)
    A, B = src - ms, dst - md
    U, S, Vt = np.linalg.svd(B.T @ A / len(src))
    D = np.eye(3)
    if np.linalg.det(U) * np.linalg.det(Vt) < 0:
        D[2, 2] = -1
    R = U @ D @ Vt
    s = float(np.trace(np.diag(S) @ D) / (A ** 2).sum(1).mean()) if with_scale else 1.0
    return s, R, md - s * R @ ms


def icp(src, tree, tgt, T, gates, with_scale=False, scale_range=None, iters=8):
    """Iterative closest points from src (template points) to the target points (a cKDTree over tgt), starting at
    T = (s, R, t) (rigid: s kept; similarity: s fitted, within scale_range); gates: the correspondence cut-off (mm) of each stage (iters iterations each). Returns the
    final (s, R, t), and the share of src within 1.0 mm of the target and the RMS of the pairs within the last gate."""
    s, R, t = T
    for g in gates:
        for _ in range(iters):
            Y = s * src @ R.T + t
            d, i = tree.query(Y, distance_upper_bound=g)
            ok = np.isfinite(d)
            if ok.sum() < 12:
                break
            if with_scale:
                s1, R1, t1 = umeyama(src[ok], tgt[i[ok]], True)
                if scale_range is not None:
                    s1 = float(np.clip(s1, *scale_range))
                    t1 = tgt[i[ok]].mean(0) - s1 * R1 @ src[ok].mean(0)
            else:  # rigid: the scale stays as it is
                _, R1, t1 = umeyama(s * src[ok], tgt[i[ok]], False)
                s1 = s
            s, R, t = s1, R1, t1
    Y = s * src @ R.T + t
    d, _ = tree.query(Y)
    last = d[d < gates[-1]]
    rms = float(np.sqrt((last ** 2).mean())) if len(last) else float("inf")
    return (s, R, t), float((d < 1.0).mean()), rms


def apply(T, P):
    s, R, t = T
    return s * P @ R.T + t


def compose(A, B):
    """A after B."""
    sa, Ra, ta = A
    sb, Rb, tb = B
    return sa * sb, Ra @ Rb, sa * Ra @ tb + ta


def rot(axis, deg):
    a = np.asarray(axis, float) / np.linalg.norm(axis)
    th = np.radians(deg)
    K = np.array([[0, -a[2], a[1]], [a[2], 0, -a[0]], [-a[1], a[0], 0]])
    return np.eye(3) + np.sin(th) * K + (1 - np.cos(th)) * K @ K


def about(pivot, R):
    """The rotation R about the point pivot, as (1, R, t)."""
    pivot = np.asarray(pivot, float)
    return 1.0, R, pivot - R @ pivot


# ------------------------------------------------------------------ the crop grid
class Grid:
    """Voxel (z, y, x) of the crop <-> world (RAS mm), through the CT file's affine of its (x, y, z) grid."""

    def __init__(self, offset, affine, shape):
        self.off = np.asarray(offset, float)
        self.A = np.asarray(affine, float)
        self.Ai = np.linalg.inv(self.A)
        self.shape = tuple(shape)

    def world(self, zyx):
        zyx = np.asarray(zyx, float) + self.off
        ijk = zyx[..., ::-1]
        return ijk @ self.A[:3, :3].T + self.A[:3, 3]

    def voxel(self, W):
        ijk = np.asarray(W, float) @ self.Ai[:3, :3].T + self.Ai[:3, 3]
        return ijk[..., ::-1] - self.off

    def index(self, W):
        """Nearest crop voxel of each world point, and whether it lies inside the crop."""
        v = np.rint(self.voxel(W)).astype(np.int64)
        ok = np.all((v >= 0) & (v < np.array(self.shape)), axis=1)
        return v, ok


def surface_voxels(mask):
    return mask & ~ndi.binary_erosion(mask, structure=ndi.generate_binary_structure(3, 1))
