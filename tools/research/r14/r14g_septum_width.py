"""R14g2 section 4.2: widths of the medial and lateral intermuscular septa derived from the atlas.

Cleaned from the round's scratch `septum_width.py` (same algorithm and files).

Method (report r14g2-fascia-fibres-prestress.md, section 4.2), on BodyParts3D release 4.0 meshes
(committed; sha256-checked against the manifest by atlas_obj.py), atlas coordinates in mm:
- humerus axis: principal axis of the humerus vertices (FJ3368; power iteration on the covariance),
  oriented proximal to distal (the scapula FJ3384 marks the proximal end);
- medial-lateral direction: the widest chord, perpendicular to the axis, of the humerus section at
  95 % of its length (the epicondylar axis), pointing to the scapula's side (medial);
  anterior = axis x medial, signed so that the biceps long head (FJ1478) is anterior;
- at each level, sections of the anterior group (biceps both heads FJ1478 FJ1512, brachialis FJ1486,
  coracobrachialis FJ1488, brachioradialis FJ1487, ECRL FJ1490) and the posterior group (triceps
  three heads FJ1479 FJ1477 FJ1480, anconeus FJ1485) and of the humerus are projected on the
  (medial, anterior) plane;
- width: from the humerus section's most medial (lateral) point, along the medial-lateral direction,
  to the convex hull of all the sections (standing in for the deep fascia).

Command:  python3 -I tools/research/r14/r14g_septum_width.py
Expected: humerus length 309.35 mm, epicondylar width 61.8 mm, then per level and side the width
(mm), the numbers of section points and the two groups' extents beyond the bone; the widths are the
table of section 4.2 (0.5 medial 25.4, lateral 12.8; 0.9 medial 0.0, lateral 6.1).
"""
import math
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import atlas_obj  # noqa: E402

GROUPS = {"ant": ["FJ1478", "FJ1512", "FJ1486", "FJ1488", "FJ1487", "FJ1490"],
          "post": ["FJ1479", "FJ1477", "FJ1480", "FJ1485"]}
LEVELS = [0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8, 0.85, 0.9]


def sub(a, b):
    return (a[0] - b[0], a[1] - b[1], a[2] - b[2])


def dot(a, b):
    return a[0] * b[0] + a[1] * b[1] + a[2] * b[2]


def cross(a, b):
    return (a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0])


def unit(a):
    n = math.sqrt(dot(a, a))
    return (a[0] / n, a[1] / n, a[2] / n)


def neg(a):
    return (-a[0], -a[1], -a[2])


def mean(P):
    n = len(P)
    return (sum(p[0] for p in P) / n, sum(p[1] for p in P) / n, sum(p[2] for p in P) / n)


def principal_axis(P, c):
    C = [[0.0] * 3 for _ in range(3)]
    for p in P:
        d = sub(p, c)
        for i in range(3):
            for j in range(3):
                C[i][j] += d[i] * d[j]
    v = (0.3, 0.2, 1.0)
    for _ in range(200):
        v = unit(tuple(sum(C[i][j] * v[j] for j in range(3)) for i in range(3)))
    return v


def slice_points(V, F, c, ax, s):
    """Points where the triangle edges cross the plane (p - c) . ax = s."""
    pts = []
    for f in F:
        a, b, cc = (V[i] for i in f)
        da, db, dc = (dot(sub(x, c), ax) - s for x in (a, b, cc))
        for (p, dp), (q, dq) in (((a, da), (b, db)), ((b, db), (cc, dc)), ((cc, dc), (a, da))):
            if (dp < 0) != (dq < 0):
                t = dp / (dp - dq)
                pts.append((p[0] + t * (q[0] - p[0]), p[1] + t * (q[1] - p[1]), p[2] + t * (q[2] - p[2])))
    return pts


def hull(pts):
    pts = sorted(set(pts))
    if len(pts) < 3:
        return pts

    def cr(o, a, b):
        return (a[0] - o[0]) * (b[1] - o[1]) - (a[1] - o[1]) * (b[0] - o[0])

    lo, up = [], []
    for p in pts:
        while len(lo) >= 2 and cr(lo[-2], lo[-1], p) <= 0:
            lo.pop()
        lo.append(p)
    for p in reversed(pts):
        while len(up) >= 2 and cr(up[-2], up[-1], p) <= 0:
            up.pop()
        up.append(p)
    return lo[:-1] + up[:-1]


def ray_to_hull(o, d, H):
    """Largest t >= 0 at which o + t d meets the hull's boundary."""
    best = None
    for i in range(len(H)):
        a, b = H[i], H[(i + 1) % len(H)]
        ex, ey = b[0] - a[0], b[1] - a[1]
        den = d[0] * ey - d[1] * ex
        if abs(den) < 1e-12:
            continue
        t = ((a[0] - o[0]) * ey - (a[1] - o[1]) * ex) / den
        u = ((a[0] - o[0]) * d[1] - (a[1] - o[1]) * d[0]) / den
        if t >= 0 and 0 <= u <= 1:
            best = t if best is None else max(best, t)
    return best


def main():
    hV, hF = atlas_obj.load("FJ3368")
    c = mean(hV)
    ax = principal_axis(hV, c)
    proj = [dot(sub(p, c), ax) for p in hV]
    lo, hi = min(proj), max(proj)
    L = hi - lo
    sV, _ = atlas_obj.load("FJ3384")
    sc = mean(sV)
    if dot(sub(sc, c), ax) > 0:  # make ax point proximal -> distal, lo the proximal end
        ax = neg(ax)
        lo, hi = -hi, -lo
    print("humerus length", round(L, 2))
    P = slice_points(hV, hF, c, ax, lo + 0.95 * L)
    best = (0, None)
    for i in range(len(P)):
        for j in range(i + 1, len(P)):
            d = sub(P[i], P[j])
            d = sub(d, tuple(dot(d, ax) * k for k in ax))
            n = dot(d, d)
            if n > best[0]:
                best = (n, d)
    ml = unit(best[1])
    if dot(sub(sc, c), ml) < 0:
        ml = neg(ml)  # medial
    ant = unit(cross(ax, ml))
    M = {k: [atlas_obj.load(f) for f in v] for k, v in GROUPS.items()}
    bc = mean(M["ant"][0][0])  # biceps long head
    if dot(sub(bc, c), ant) < 0:
        ant = neg(ant)
    print("epicondylar width", round(math.sqrt(best[0]), 1))

    def to2(p):
        d = sub(p, c)
        return (dot(d, ml), dot(d, ant))

    print("level(frac prox->dist), side, humerus_edge_to_hull(mm), ant_pts, post_pts, "
          "ant_extent_beyond_bone, post_extent_beyond_bone")
    for frac in LEVELS:
        s = lo + frac * L
        H2 = [to2(p) for p in slice_points(hV, hF, c, ax, s)]
        A = [to2(p) for (V, F) in M["ant"] for p in slice_points(V, F, c, ax, s)]
        B = [to2(p) for (V, F) in M["post"] for p in slice_points(V, F, c, ax, s)]
        if not H2:
            continue
        Hh = hull(A + B + H2)
        for side, sgn in (("medial", 1), ("lateral", -1)):
            e = max(H2, key=lambda p: sgn * p[0])
            w = ray_to_hull(e, (sgn, 0.0), Hh)
            aext = max([sgn * p[0] for p in A], default=float("nan"))
            bext = max([sgn * p[0] for p in B], default=float("nan"))
            print(frac, side, round(w, 1) if w is not None else None, len(A), len(B),
                  round(aext - sgn * e[0], 1), round(bext - sgn * e[0], 1))


if __name__ == "__main__":
    main()
