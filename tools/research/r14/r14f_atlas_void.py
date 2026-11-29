"""R14f section 1.2: how much space the atlas leaves empty in horizontal sections of the right arm.

Cleaned from the round's scratch `slice2.py` (same algorithm, same files, same raster).

Method (report r14f-filler-tissues.md, section 1.2):
- the right humerus, radius and ulna and 32 right-arm muscle files of BodyParts3D release 4.0
  (committed, sha256-checked against the manifest by atlas_obj.py) are cut by horizontal planes
  z = const (atlas z, superior, mm);
- each structure's section is rasterised at 0.25 mm by even-odd filling along rows (cell centres);
- per level: each structure's area, the union, the overlap (cells claimed twice or more), the convex
  hull of all section points (area and perimeter), and the void in the hull = hull - union.

Command (from the repository root; about 1 min):

    python3 -I tools/research/r14/r14f_atlas_void.py            # the 14 levels of the report's table
    python3 -I tools/research/r14/r14f_atlas_void.py 1183 1035  # chosen levels

Expected output: one line per level matching the table of section 1.2 and the CSV rows proposed in
section 7 (z 1183: hull 48.34 cm2, perimeter 25.8 cm, muscle 38.12, bone 3.24, overlap 0.27, void
7.25 cm2 = 15.0 %), then the structures' areas above 0.05 cm2, largest first.
"""
import math
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import atlas_obj  # noqa: E402

USE = ("FJ1467 FJ1468 FJ1513 FJ1488 FJ1472 FJ1473 FJ1475 FJ1477 FJ1478 FJ1479 FJ1480 FJ1484 FJ1485 "
       "FJ1486 FJ1487 FJ1489 FJ1490 FJ1491 FJ1492 FJ1493 FJ1495 FJ1496 FJ1497 FJ1498 FJ1499 FJ1502 "
       "FJ1505 FJ1512 FJ1517 FJ1518 FJ1474 FJ1516 FJ3349 FJ3368 FJ3391").split()
BONES = {"FJ3349", "FJ3368", "FJ3391"}  # radius, humerus, ulna
LEVELS = [1280, 1249, 1220, 1183, 1150, 1117, 1100, 1078, 1065, 1052, 1035, 1020, 1000, 966]
H = 0.25  # raster cell, mm


def triangles(fid):
    """Triangles with their z range, for fast rejection."""
    V, F = atlas_obj.load(fid)
    T = []
    for f in F:
        t = [V[i] for i in f]
        T.append((min(p[2] for p in t), max(p[2] for p in t), t))
    return T


def segments(T, z):
    """Segments of the section of a closed surface by the plane at height z."""
    s = []
    for lo, hi, t in T:
        if lo > z or hi < z:
            continue
        pts = []
        for a, b in ((0, 1), (1, 2), (2, 0)):
            da, db = t[a][2] - z, t[b][2] - z
            if (da < 0) != (db < 0):
                u = da / (da - db)
                pts.append((t[a][0] + u * (t[b][0] - t[a][0]), t[a][1] + u * (t[b][1] - t[a][1])))
        if len(pts) == 2:
            s.append(pts)
    return s


def row_crossings(s, y0, ny):
    """Sorted x crossings of the section outline along each raster row's centre line."""
    R = {}
    for j in range(ny):
        y = y0 + (j + 0.5) * H
        xc = [ax + (y - ay) * (bx - ax) / (by - ay) for (ax, ay), (bx, by) in s if (ay < y) != (by < y)]
        if xc:
            xc.sort()
            R[j] = xc
    return R


def hull(pts):
    """Area and perimeter of the convex hull (monotone chain)."""
    pts = sorted(set(pts))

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
    Hh = lo[:-1] + up[:-1]
    n = len(Hh)
    A = 0.5 * abs(sum(Hh[k][0] * Hh[(k + 1) % n][1] - Hh[(k + 1) % n][0] * Hh[k][1] for k in range(n)))
    P = sum(math.dist(Hh[k], Hh[(k + 1) % n]) for k in range(n))
    return A, P


def level(M, z):
    S = {i: segments(M[i], z) for i in USE}
    S = {i: s for i, s in S.items() if s}
    allp = [p for s in S.values() for sg in s for p in sg]
    x0 = min(p[0] for p in allp) - 2
    x1 = max(p[0] for p in allp) + 2
    y0 = min(p[1] for p in allp) - 2
    y1 = max(p[1] for p in allp) + 2
    nx = int((x1 - x0) / H) + 1
    ny = int((y1 - y0) / H) + 1
    cnt = [[0] * nx for _ in range(ny)]
    A = {}
    for i, s in S.items():
        a = 0
        for j, xc in row_crossings(s, y0, ny).items():
            for k in range(0, len(xc) - 1, 2):
                c0 = max(0, int(math.ceil((xc[k] - x0) / H - 0.5)))
                c1 = min(nx - 1, int(math.floor((xc[k + 1] - x0) / H - 0.5)))
                for c in range(c0, c1 + 1):
                    cnt[j][c] += 1
                a += max(0, c1 - c0 + 1)
        A[i] = a * H * H / 100  # cm2
    union = sum(1 for r in cnt for v in r if v > 0) * H * H / 100
    over = sum(1 for r in cnt for v in r if v > 1) * H * H / 100
    ha, P = hull(allp)
    ha /= 100
    mus = sum(v for i, v in A.items() if i not in BONES)
    bone = sum(v for i, v in A.items() if i in BONES)
    print(f"z={z:.0f}: hull {ha:.2f} cm2 (perim {P / 10:.1f} cm), union {union:.2f}, muscle sum {mus:.2f}, "
          f"bone {bone:.2f}, overlap {over:.3f}, void in hull {ha - union:.2f} cm2 = {(ha - union) / ha * 100:.1f} %")
    names = {i: atlas_obj.name(i).replace("right ", "").replace("Right ", "") for i in A}
    print("   " + "; ".join(f"{names[i]} {v:.2f}" for i, v in sorted(A.items(), key=lambda t: -t[1]) if v > 0.05))


def main():
    zs = [float(z) for z in sys.argv[1:]] or LEVELS
    M = {i: triangles(i) for i in USE}
    for z in zs:
        level(M, z)


if __name__ == "__main__":
    main()
