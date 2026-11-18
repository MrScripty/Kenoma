"""Shared geometry for R18f: closed BodyParts3D bone meshes, their mass properties and sections.

The atlas files repeat vertices along seams. `welded(fid)` merges vertices that coincide to
1e-4 mm, drops faces that collapse, and checks that every edge is shared by exactly two faces
and that no directed edge repeats (a closed, consistently oriented surface). Only then are
volume integrals meaningful.

Coordinates are converted to the builder's world frame (x anterior, y superior, z to the right;
metres), as crates/arm_builder/src/atlas.rs does: world = [[0,-1,0],[0,0,1],[-1,0,0]] * atlas_mm
* 1e-3, with no translation (same matrix as tools/research/r14/r14m_lib.py).
"""
import math
import os
import sys
from collections import Counter

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "r14"))
import atlas_obj  # noqa: E402

TO_WORLD = [[0, -1, 0], [0, 0, 1], [-1, 0, 0]]
BONES = {"humerus": "FJ3368", "ulna": "FJ3391", "radius": "FJ3349"}


def welded(fid):
    V0, F0 = atlas_obj.load(fid)
    key, rep = {}, []
    for v in V0:
        rep.append(key.setdefault(tuple(round(x, 4) for x in v), len(key)))
    V = [None] * len(key)
    for i, v in enumerate(V0):
        w = [sum(TO_WORLD[r][c] * v[c] for c in range(3)) * 1e-3 for r in range(3)]
        V[rep[i]] = w
    F = [tuple(rep[i] for i in f) for f in F0]
    F = [f for f in F if len(set(f)) == 3]
    und, dirc = Counter(), Counter()
    for a, b, c in F:
        for e in ((a, b), (b, c), (c, a)):
            und[tuple(sorted(e))] += 1
            dirc[e] += 1
    closed = all(n == 2 for n in und.values()) and all(n == 1 for n in dirc.values())
    return V, F, closed, len(V0), len(V)


def mass_properties(V, F):
    """Volume (m^3), centroid (m) and inertia tensor about the centroid per unit density (m^5),
    by signed tetrahedra from the origin (exact for a closed oriented polyhedron)."""
    vol = 0.0
    c = [0.0, 0.0, 0.0]
    # second moments S_ij = integral x_i x_j dV
    S = [[0.0] * 3 for _ in range(3)]
    for f in F:
        a, b, d = (V[i] for i in f)
        dv = (a[0] * (b[1] * d[2] - b[2] * d[1]) - a[1] * (b[0] * d[2] - b[2] * d[0])
              + a[2] * (b[0] * d[1] - b[1] * d[0])) / 6.0
        vol += dv
        for i in range(3):
            c[i] += dv * (a[i] + b[i] + d[i]) / 4.0
        for i in range(3):
            for j in range(3):
                S[i][j] += dv / 20.0 * (a[i] * a[j] + b[i] * b[j] + d[i] * d[j]
                                         + (a[i] + b[i] + d[i]) * (a[j] + b[j] + d[j]))
    c = [x / vol for x in c]
    for i in range(3):
        for j in range(3):
            S[i][j] -= vol * c[i] * c[j]
    tr = S[0][0] + S[1][1] + S[2][2]
    I = [[(tr if i == j else 0.0) - S[i][j] for j in range(3)] for i in range(3)]
    return vol, c, I


def sym_eig(A, iters=100):
    """Eigenvalues and eigenvectors (columns) of a symmetric 3x3 by Jacobi rotations."""
    a = [row[:] for row in A]
    v = [[1.0 if i == j else 0.0 for j in range(3)] for i in range(3)]
    for _ in range(iters):
        p, q = max(((0, 1), (0, 2), (1, 2)), key=lambda t: abs(a[t[0]][t[1]]))
        if abs(a[p][q]) < 1e-30:
            break
        th = 0.5 * math.atan2(2 * a[p][q], a[q][q] - a[p][p])
        cs, sn = math.cos(th), math.sin(th)
        for k in range(3):
            akp, akq = a[k][p], a[k][q]
            a[k][p], a[k][q] = cs * akp - sn * akq, sn * akp + cs * akq
        for k in range(3):
            apk, aqk = a[p][k], a[q][k]
            a[p][k], a[q][k] = cs * apk - sn * aqk, sn * apk + cs * aqk
        for k in range(3):
            vkp, vkq = v[k][p], v[k][q]
            v[k][p], v[k][q] = cs * vkp - sn * vkq, sn * vkp + cs * vkq
    return [a[i][i] for i in range(3)], v


def dot(a, b):
    return sum(x * y for x, y in zip(a, b))


def sub(a, b):
    return [x - y for x, y in zip(a, b)]


def cross(a, b):
    return [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]


def unit(a):
    n = math.sqrt(dot(a, a))
    return [x / n for x in a]


def long_axis(V, F):
    """Unit long axis (smallest principal moment of the solid), pointing superior (+y)."""
    _, c, I = mass_properties(V, F)
    w, vec = sym_eig(I)
    k = min(range(3), key=lambda i: w[i])
    ax = [vec[0][k], vec[1][k], vec[2][k]]
    if ax[1] < 0:
        ax = [-x for x in ax]
    return c, ax


def frame(ax):
    """Two unit vectors perpendicular to ax: e1 nearest world x (anterior), e2 = ax x e1."""
    e1 = sub([1.0, 0.0, 0.0], [ax[0] * ax[0], ax[0] * ax[1], ax[0] * ax[2]])
    e1 = unit(e1)
    return e1, cross(ax, e1)


def section(V, F, origin, ax, s):
    """Cross-section loops of the surface with the plane dot(x - origin, ax) = s.
    Returns a list of loops, each a list of 2-D points (m) in the (e1, e2) frame."""
    e1, e2 = frame(ax)
    h = [dot(sub(v, origin), ax) - s for v in V]
    segs = []
    for f in F:
        pts = []
        for i, j in ((f[0], f[1]), (f[1], f[2]), (f[2], f[0])):
            if (h[i] > 0) != (h[j] > 0):
                t = h[i] / (h[i] - h[j])
                p = [V[i][k] + t * (V[j][k] - V[i][k]) for k in range(3)]
                q = sub(p, origin)
                pts.append((round(dot(q, e1), 9), round(dot(q, e2), 9), (min(i, j), max(i, j))))
        if len(pts) == 2:
            segs.append((pts[0], pts[1]))
    # chain segments by shared mesh edge
    by_edge = {}
    for k, (p, q) in enumerate(segs):
        by_edge.setdefault(p[2], []).append(k)
        by_edge.setdefault(q[2], []).append(k)
    used = [False] * len(segs)
    loops = []
    for k0 in range(len(segs)):
        if used[k0]:
            continue
        used[k0] = True
        p, q = segs[k0]
        loop = [p[:2]]
        cur = q
        while True:
            loop.append(cur[:2])
            nxt = [k for k in by_edge.get(cur[2], []) if not used[k]]
            if not nxt:
                break
            k = nxt[0]
            used[k] = True
            a, b = segs[k]
            cur = b if a[2] == cur[2] else a
        loops.append(loop)
    return loops


def polygon_props(loop):
    """|area|, perimeter, centroid, and second moments Ixx, Iyy, Ixy about the centroid."""
    A = cx = cy = ixx = iyy = ixy = P = 0.0
    n = len(loop)
    for i in range(n):
        x0, y0 = loop[i]
        x1, y1 = loop[(i + 1) % n]
        cr = x0 * y1 - x1 * y0
        A += cr
        cx += (x0 + x1) * cr
        cy += (y0 + y1) * cr
        ixx += (y0 * y0 + y0 * y1 + y1 * y1) * cr   # integral y^2
        iyy += (x0 * x0 + x0 * x1 + x1 * x1) * cr   # integral x^2
        ixy += (x0 * y1 + 2 * x0 * y0 + 2 * x1 * y1 + x1 * y0) * cr
        P += math.hypot(x1 - x0, y1 - y0)
    A /= 2.0
    cx /= 6.0 * A
    cy /= 6.0 * A
    ixx = ixx / 12.0 - A * cy * cy
    iyy = iyy / 12.0 - A * cx * cx
    ixy = ixy / 24.0 - A * cx * cy
    sgn = 1.0 if A > 0 else -1.0
    return abs(A), P, (cx, cy), sgn * ixx, sgn * iyy, sgn * ixy


def principal_2d(ixx, iyy, ixy):
    m = 0.5 * (ixx + iyy)
    r = math.sqrt((0.5 * (ixx - iyy)) ** 2 + ixy ** 2)
    return m - r, m + r


def extent(V, origin, ax):
    s = [dot(sub(v, origin), ax) for v in V]
    return min(s), max(s)
