"""Own-mesh stage 1b: least distances between bone surfaces (the joint spaces), exactly, point to triangle.

`least_distance(Va, Fa, Vb, Fb)` is the least distance between two triangle meshes, read as the least of the
vertex-to-surface distances both ways (each vertex of one mesh to the closest point of the other's triangles).
Near the least distance the vertex candidates are short-listed by a k-d tree on vertices, then measured exactly
(Ericson's closest point on a triangle). numpy and scipy only.
"""
import numpy as np
from scipy.spatial import cKDTree


def closest_on_triangles(p, A, B, C):
    """Closest points to p (3,) on each triangle (A, B, C: (n, 3)); Ericson 2005, section 5.1.5, vectorised."""
    ab, ac, ap = B - A, C - A, p - A
    d1, d2 = (ab * ap).sum(1), (ac * ap).sum(1)
    bp = p - B
    d3, d4 = (ab * bp).sum(1), (ac * bp).sum(1)
    cp = p - C
    d5, d6 = (ab * cp).sum(1), (ac * cp).sum(1)
    va = d3 * d6 - d5 * d4
    vb = d5 * d2 - d1 * d6
    vc = d1 * d4 - d3 * d2
    den = va + vb + vc
    den = np.where(np.abs(den) < 1e-18, 1e-18, den)
    v, w = vb / den, vc / den
    out = A + ab * v[:, None] + ac * w[:, None]
    # the edge and vertex regions (Voronoi regions of a triangle: disjoint, so the order only settles ties)
    t = d2 / np.where(np.abs(d2 - d6) < 1e-18, 1e-18, d2 - d6)
    m = (vb <= 0) & (d2 >= 0) & (d6 <= 0)
    out[m] = (A + ac * t[:, None])[m]
    t = (d4 - d3) / np.where(np.abs((d4 - d3) + (d5 - d6)) < 1e-18, 1e-18, (d4 - d3) + (d5 - d6))
    m = (va <= 0) & ((d4 - d3) >= 0) & ((d5 - d6) >= 0)
    out[m] = (B + (C - B) * t[:, None])[m]
    t = d1 / np.where(np.abs(d1 - d3) < 1e-18, 1e-18, d1 - d3)
    m = (vc <= 0) & (d1 >= 0) & (d3 <= 0)
    out[m] = (A + ab * t[:, None])[m]
    m = (d6 >= 0) & (d5 <= d6)
    out[m] = C[m]
    m = (d3 >= 0) & (d4 <= d3)
    out[m] = B[m]
    m = (d1 <= 0) & (d2 <= 0)
    out[m] = A[m]
    return out


def _one_way(Vp, Vt, Ft, k=40, reach=3.0):
    """Least distance from the vertices Vp to the surface (Vt, Ft), and the vertex and closest point."""
    tv = cKDTree(Vt)
    d, _ = tv.query(Vp)
    cand = np.argsort(d)[:k]
    cent = Vt[Ft].mean(1)
    tc = cKDTree(cent)
    A, B, C = Vt[Ft[:, 0]], Vt[Ft[:, 1]], Vt[Ft[:, 2]]
    best = (np.inf, None, None)
    for i in cand:
        p = Vp[i]
        tri = tc.query_ball_point(p, d[i] + reach)
        if not tri:
            continue
        tri = np.asarray(tri)
        q = closest_on_triangles(p, A[tri], B[tri], C[tri])
        dd = np.linalg.norm(q - p, axis=1)
        j = int(np.argmin(dd))
        if dd[j] < best[0]:
            best = (float(dd[j]), p, q[j])
    return best


def least_distance(Va, Fa, Vb, Fb):
    """(least distance, point on a, point on b)."""
    d1, p1, q1 = _one_way(Va, Vb, Fb)
    d2, p2, q2 = _one_way(Vb, Va, Fa)
    return (d1, p1, q1) if d1 <= d2 else (d2, q2, p2)


def vertex_least_distance(Va, Vb):
    """The least vertex-to-vertex distance (the rule of `../jr15/ct_relations.py`)."""
    d, _ = cKDTree(Vb).query(Va)
    return float(d.min())
