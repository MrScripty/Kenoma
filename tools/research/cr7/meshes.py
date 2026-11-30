"""Carpus round 7: surface readers and the signed gap between two closed surfaces (numpy, scipy).

The Brown carpal database's surfaces (VRML 1, `IndexedFaceSet`) and the committed BodyParts3D OBJ files, and
`gap(a, b)`: the closest-surface distance between two closed triangle meshes when they are apart, or minus the
deepest penetration of a vertex of one inside the other (generalised winding number above one half) when they
overlap. The rule is carpus round 1's (`tools/research/carpus1/carpus_reseat.py`, `gap`), so that the spaces read
here and there mean the same; this is a vectorised copy of it.
"""
import re

import numpy as np
from scipy.spatial import cKDTree


class Mesh:
    def __init__(self, vertices, faces):
        self.V = np.asarray(vertices, dtype=float)
        self.F = np.asarray(faces, dtype=int)
        self.A = self.V[self.F[:, 0]]
        self.B = self.V[self.F[:, 1]]
        self.C = self.V[self.F[:, 2]]
        self.tree = cKDTree((self.A + self.B + self.C) / 3.0)
        self.lo = self.V.min(axis=0)
        self.hi = self.V.max(axis=0)

    def moved(self, rotation, translation):
        return Mesh(self.V @ np.asarray(rotation).T + np.asarray(translation), self.F)

    def centroid(self):
        """Volume centroid (divergence theorem), mm."""
        a, b, c = self.A, self.B, self.C
        v = np.einsum("ij,ij->i", a, np.cross(b, c)) / 6.0
        return ((a + b + c) / 4.0 * v[:, None]).sum(axis=0) / v.sum()

    def volume(self):
        a, b, c = self.A, self.B, self.C
        return float(abs(np.einsum("ij,ij->i", a, np.cross(b, c)).sum() / 6.0))

    def winding(self, points):
        """Generalised winding number of each point (van Oosterom and Strackee's solid angle)."""
        out = np.zeros(len(points))
        for start in range(0, len(points), 64):
            p = points[start:start + 64][:, None, :]
            a, b, c = self.A[None] - p, self.B[None] - p, self.C[None] - p
            la, lb, lc = (np.linalg.norm(x, axis=2) for x in (a, b, c))
            det = np.einsum("pij,pij->pi", a, np.cross(b, c))
            den = (la * lb * lc + np.einsum("pij,pij->pi", a, b) * lc
                   + np.einsum("pij,pij->pi", b, c) * la + np.einsum("pij,pij->pi", c, a) * lb)
            out[start:start + 64] = np.arctan2(det, den).sum(axis=1) / (2.0 * np.pi)
        return out

    def closest(self, points, k=24):
        """Distance from each point to the surface, and the closest surface point (exact over the k triangles
        whose centroids are nearest; ample for these dense bone surfaces)."""
        k = min(k, len(self.F))
        _, idx = self.tree.query(points, k=k)
        idx = idx.reshape(len(points), k)
        q = closest_on_triangles(points[:, None, :], self.A[idx], self.B[idx], self.C[idx])
        d = np.linalg.norm(q - points[:, None, :], axis=2)
        j = d.argmin(axis=1)
        rows = np.arange(len(points))
        return d[rows, j], q[rows, j]

    def candidates_inside(self, points):
        """The points that may lie inside: those on the inner side of their closest triangle's plane (its
        normal oriented outward by the sign of the volume). The winding number then decides; it is exact, the
        plane test only spares it the points plainly outside."""
        k = min(24, len(self.F))
        _, idx = self.tree.query(points, k=k)
        idx = idx.reshape(len(points), k)
        q = closest_on_triangles(points[:, None, :], self.A[idx], self.B[idx], self.C[idx])
        d = np.linalg.norm(q - points[:, None, :], axis=2)
        j = d.argmin(axis=1)
        rows = np.arange(len(points))
        t = idx[rows, j]
        a, b, c = self.A, self.B, self.C
        signed = np.einsum("ij,ij->i", a, np.cross(b, c)).sum()
        normal = np.cross(b[t] - a[t], c[t] - a[t]) * np.sign(signed)
        side = np.einsum("ij,ij->i", points - q[rows, j], normal)
        return points[(side <= 0) | (d[rows, j] < 1e-9)]


def closest_on_triangles(p, a, b, c):
    """Closest points on triangles (a, b, c) to p (Ericson, Real-Time Collision Detection 5.1.5), broadcast."""
    ab, ac, ap = b - a, c - a, p - a
    d1, d2 = (ab * ap).sum(-1), (ac * ap).sum(-1)
    bp = p - b
    d3, d4 = (ab * bp).sum(-1), (ac * bp).sum(-1)
    cp = p - c
    d5, d6 = (ab * cp).sum(-1), (ac * cp).sum(-1)
    va = d3 * d6 - d5 * d4
    vb = d5 * d2 - d1 * d6
    vc = d1 * d4 - d3 * d2
    denom = va + vb + vc
    denom = np.where(np.abs(denom) < 1e-30, 1e-30, denom)
    v = vb / denom
    w = vc / denom
    out = a + ab * v[..., None] + ac * w[..., None]
    # Edge and vertex regions, in Ericson's order (later assignments take precedence over the face).
    with np.errstate(divide="ignore", invalid="ignore"):
        t_bc = (d4 - d3) / ((d4 - d3) + (d5 - d6))
        m = (va <= 0) & ((d4 - d3) >= 0) & ((d5 - d6) >= 0)
        out = np.where(m[..., None], b + (c - b) * t_bc[..., None], out)
        t_ac = d2 / (d2 - d6)
        m = (vb <= 0) & (d2 >= 0) & (d6 <= 0)
        out = np.where(m[..., None], a + ac * t_ac[..., None], out)
        t_ab = d1 / (d1 - d3)
        m = (vc <= 0) & (d1 >= 0) & (d3 <= 0)
        out = np.where(m[..., None], a + ab * t_ab[..., None], out)
    m = (d6 >= 0) & (d5 <= d6)
    out = np.where(m[..., None], c, out)
    m = (d3 >= 0) & (d4 <= d3)
    out = np.where(m[..., None], b, out)
    m = (d1 <= 0) & (d2 <= 0)
    out = np.where(m[..., None], a, out)
    return out


def _near(points, other, margin):
    keep = np.all((points >= other.lo - margin) & (points <= other.hi + margin), axis=1)
    return points[keep]


def gap(a, b, margin=6.0):
    """Signed gap between closed meshes a and b, mm (carpus round 1's rule)."""
    deepest = 0.0
    overlap = False
    for P, other in ((a.V, b), (b.V, a)):
        near = _near(P, other, 0.0)
        if len(near) == 0:
            continue
        near = other.candidates_inside(near)
        if len(near) == 0:
            continue
        inside = near[other.winding(near) > 0.5]
        if len(inside):
            d, _ = other.closest(inside)
            overlap = True
            deepest = max(deepest, float(d.max()))
    if overlap:
        return -deepest
    best = float("inf")
    for P, other in ((a.V, b), (b.V, a)):
        near = _near(P, other, margin)
        if len(near):
            d, _ = other.closest(near)
            best = min(best, float(d.min()))
    return best


def read_iv(path):
    """Vertices and triangles of a Brown database VRML 1 surface (mm)."""
    text = open(path, encoding="latin-1").read()
    block = re.search(r"point\s*\[(.*?)\]", text, re.S).group(1)
    values = [float(x) for x in re.split(r"[\s,]+", block.strip()) if x]
    V = np.array(values).reshape(-1, 3)
    block = re.search(r"coordIndex\s*\[(.*?)\]", text, re.S).group(1)
    index = [int(x) for x in re.split(r"[\s,]+", block.strip()) if x]
    faces, current = [], []
    for i in index:
        if i < 0:
            for j in range(1, len(current) - 1):
                faces.append((current[0], current[j], current[j + 1]))
            current = []
        else:
            current.append(i)
    return Mesh(V, faces)


def read_obj(path):
    V, F = [], []
    with open(path) as fh:
        for line in fh:
            if line.startswith("v "):
                V.append([float(x) for x in line.split()[1:4]])
            elif line.startswith("f "):
                F.append([int(t.split("/")[0]) - 1 for t in line.split()[1:4]])
    return Mesh(V, F)
