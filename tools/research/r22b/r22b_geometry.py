"""R22b sections 4 and 6: the forearm muscles' atlas surfaces as a lattice would see them, and who
touches whom (reports/r22b-forearm-muscles-3d.md).

Standard library only. Run from the repository root:

    python3 -I tools/research/r22b/r22b_geometry.py            # checks the report's values; exit 1 on a mismatch
    python3 -I tools/research/r22b/r22b_geometry.py --table    # prints the tables in full

What it computes, from the committed BodyParts3D release 4.0 OBJ files (CC BY 4.0; each file's
sha256 checked against models/atlas/bodyparts3d/manifest.json by tools/research/r14/atlas_obj.py):

- per surface: the volume (signed tetrahedra), the area, 2V/A (the thickness of a thin sheet, the
  radius of a cylinder), the belly's median and 10th-percentile slice thickness (R14k's measure: 2 mm
  slices square to the principal axis, 4 sqrt(lambda_min) of each slice's in-plane covariance, over
  the slices of at least a quarter of the largest section), and the lattice cubes of edge 8, 6, 5 and
  4 mm (aligned at the atlas origin) that hold any of its 1 mm voxels (ray parity along z, voxel
  centres; R14k's rule). The 8 mm counts and the slice thicknesses are checked against R14k's
  printed census (reports/r14k-remaining-muscles.md section 1), which used numpy on the same rule.
- who touches whom: every labelled voxel of the forearm's muscles, the four bodies already built that
  reach the forearm (brachioradialis, pronator teres humeral head, ECRL, brachialis), the ulna,
  radius and humerus and the interosseous membrane (FJ1476), each voxel to the label that claims it
  (bone first, then the membrane, then the deeper (smaller) muscle, judged); each empty voxel within
  GAP mm (6-neighbour steps) of a label is given to the nearest (multi-source breadth-first growth),
  so that an atlas gap of up to 2 GAP mm still counts as a neighbour; the area of the faces between
  two labels is then the area of their shared interface in the atlas pose. A gap wider than that is
  filler or fat in the arm, not contact.

The atlas frame: x to the body's left, y posterior, z superior, mm. Nothing here moves a vertex.
"""
import math
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "r14"))
import atlas_obj  # noqa: E402
from arith import check, note, summary  # noqa: E402

# Forearm muscle surfaces without bodies (the 21 line muscles of tissue round 15 that have an atlas
# surface; the interossei are the grasp's, not a forearm surface), by group (roadmap step 5).
GROUPS = {
    "superficial flexors": {"FJ1516": "PT ulnar", "FJ1496": "FCR", "FJ1502": "PL", "FJ1475": "FDS",
                            "FJ1499": "FDS radial", "FJ1473": "FCU humeral", "FJ1518": "FCU ulnar"},
    "deep flexors": {"FJ1497": "FDP", "FJ1498": "FPL"},
    "extensors": {"FJ1489": "ECRB", "FJ1492": "ED", "FJ1491": "EDM", "FJ1472": "ECU",
                  "FJ1517": "ECU ulnar", "FJ1485": "anconeus", "FJ1484": "APL", "FJ1494": "EPB",
                  "FJ1495": "EPL", "FJ1493": "EI"},
    "supinator and PQ": {"FJ1505": "supinator", "FJ1503": "PQ"},
}
BODIES = {"FJ1487": "BR (body)", "FJ1474": "PT (body)", "FJ1490": "ECRL (body)", "FJ1486": "brachialis (body)"}
NINE = ["FJ1478", "FJ1512", "FJ1486", "FJ1479", "FJ1477", "FJ1480", "FJ1474", "FJ1490", "FJ1487"]
BONES = {"FJ3391": "ulna", "FJ3349": "radius", "FJ3368": "humerus"}
IOM = {"FJ1476": "IOM"}
SPACINGS = (8.0, 6.0, 5.0, 4.0)
GAP = 2  # voxels (mm) of growth into empty space for the neighbour table

# R14k section 1 as printed (cells at 8 mm; belly thickness median / p10, mm).
R14K = {"FJ1516": (48, 6.5, 4.7), "FJ1503": (65, 6.5, 4.1), "FJ1505": (103, 11.6, 6.1),
        "FJ1485": (66, 7.8, 5.7), "FJ1489": (165, 9.5, 6.6), "FJ1472": (131, 7.3, 4.5),
        "FJ1517": (82, 5.5, 4.4), "FJ1496": (176, 7.6, 4.9), "FJ1473": (194, 9.4, 7.5),
        "FJ1518": (165, 8.0, 5.4), "FJ1502": (182, 6.5, 3.2), "FJ1475": (382, 14.3, 8.4),
        "FJ1499": (141, 7.7, 6.6), "FJ1497": (386, 19.2, 12.3), "FJ1498": (94, 5.7, 3.3),
        "FJ1492": (311, 9.2, 5.2), "FJ1491": (124, 5.1, 3.3), "FJ1493": (68, 6.7, 4.3),
        "FJ1495": (83, 6.8, 4.4), "FJ1494": (61, 6.3, 4.1), "FJ1484": (128, 11.4, 7.7)}


def weld(V, F):
    key = {}
    idx = []
    W = []
    for p in V:
        k = (round(p[0] / 1e-4), round(p[1] / 1e-4), round(p[2] / 1e-4))
        if k not in key:
            key[k] = len(W)
            W.append(p)
        idx.append(key[k])
    return W, [(idx[a], idx[b], idx[c]) for a, b, c in F]


def volume_area(V, F):
    vol = 0.0
    area = 0.0
    for a, b, c in F:
        A, B, C = V[a], V[b], V[c]
        cx = B[1] * C[2] - B[2] * C[1]
        cy = B[2] * C[0] - B[0] * C[2]
        cz = B[0] * C[1] - B[1] * C[0]
        vol += A[0] * cx + A[1] * cy + A[2] * cz
        u = (B[0] - A[0], B[1] - A[1], B[2] - A[2])
        w = (C[0] - A[0], C[1] - A[1], C[2] - A[2])
        n = (u[1] * w[2] - u[2] * w[1], u[2] * w[0] - u[0] * w[2], u[0] * w[1] - u[1] * w[0])
        area += 0.5 * math.sqrt(n[0] ** 2 + n[1] ** 2 + n[2] ** 2)
    return abs(vol) / 6.0, area


def voxelise(V, F):
    """Integer voxel indices (i, j, k) whose centres (i + 0.5, ...) mm lie inside (ray parity along z)."""
    hits = {}
    for a, b, c in F:
        P = (V[a], V[b], V[c])
        x0 = min(p[0] for p in P); x1 = max(p[0] for p in P)
        y0 = min(p[1] for p in P); y1 = max(p[1] for p in P)
        d = (P[1][1] - P[2][1]) * (P[0][0] - P[2][0]) + (P[2][0] - P[1][0]) * (P[0][1] - P[2][1])
        if abs(d) < 1e-12:
            continue
        for i in range(math.ceil(x0 - 0.5), math.floor(x1 - 0.5) + 1):
            X = i + 0.5
            for j in range(math.ceil(y0 - 0.5), math.floor(y1 - 0.5) + 1):
                Y = j + 0.5
                l1 = ((P[1][1] - P[2][1]) * (X - P[2][0]) + (P[2][0] - P[1][0]) * (Y - P[2][1])) / d
                l2 = ((P[2][1] - P[0][1]) * (X - P[2][0]) + (P[0][0] - P[2][0]) * (Y - P[2][1])) / d
                l3 = 1 - l1 - l2
                if l1 >= 0 and l2 >= 0 and l3 >= 0:
                    hits.setdefault((i, j), []).append(l1 * P[0][2] + l2 * P[1][2] + l3 * P[2][2])
    out = []
    for (i, j), zs in hits.items():
        zs.sort()
        keep = [zs[0]]
        for z in zs[1:]:
            if z - keep[-1] > 1e-6:
                keep.append(z)
        if len(keep) % 2:
            keep = keep[:-1]
        for z0, z1 in zip(keep[0::2], keep[1::2]):
            for k in range(math.ceil(z0 - 0.5), math.floor(z1 - 0.5) + 1):
                out.append((i, j, k))
    return out


def sym3_eig(c):
    """Eigenvalues (ascending) of a symmetric 3x3 matrix given as (xx, yy, zz, xy, xz, yz)."""
    xx, yy, zz, xy, xz, yz = c
    p1 = xy * xy + xz * xz + yz * yz
    q = (xx + yy + zz) / 3.0
    if p1 < 1e-30:
        return sorted([xx, yy, zz])
    p2 = (xx - q) ** 2 + (yy - q) ** 2 + (zz - q) ** 2 + 2 * p1
    p = math.sqrt(p2 / 6.0)
    b = [[(xx - q) / p, xy / p, xz / p], [xy / p, (yy - q) / p, yz / p], [xz / p, yz / p, (zz - q) / p]]
    detb = (b[0][0] * (b[1][1] * b[2][2] - b[1][2] * b[2][1]) - b[0][1] * (b[1][0] * b[2][2] - b[1][2] * b[2][0])
            + b[0][2] * (b[1][0] * b[2][1] - b[1][1] * b[2][0]))
    r = max(-1.0, min(1.0, detb / 2.0))
    phi = math.acos(r) / 3.0
    e1 = q + 2 * p * math.cos(phi)
    e3 = q + 2 * p * math.cos(phi + 2 * math.pi / 3)
    e2 = 3 * q - e1 - e3
    return sorted([e1, e2, e3])


def cov(pts):
    n = len(pts)
    mx = sum(p[0] for p in pts) / n; my = sum(p[1] for p in pts) / n; mz = sum(p[2] for p in pts) / n
    s = [0.0] * 6
    for x, y, z in pts:
        dx, dy, dz = x - mx, y - my, z - mz
        s[0] += dx * dx; s[1] += dy * dy; s[2] += dz * dz; s[3] += dx * dy; s[4] += dx * dz; s[5] += dy * dz
    f = 1.0 / (n - 1)
    return (mx, my, mz), [v * f for v in s]


def principal_axis(c):
    lam = sym3_eig(c)[2]
    xx, yy, zz, xy, xz, yz = c
    rows = [(xx - lam, xy, xz), (xy, yy - lam, yz), (xz, yz, zz - lam)]
    best = None
    for r1 in range(3):
        for r2 in range(r1 + 1, 3):
            a, b = rows[r1], rows[r2]
            v = (a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0])
            n = math.sqrt(v[0] ** 2 + v[1] ** 2 + v[2] ** 2)
            if best is None or n > best[0]:
                best = (n, v)
    n, v = best
    return (v[0] / n, v[1] / n, v[2] / n)


def median(xs):
    s = sorted(xs); n = len(s)
    return s[n // 2] if n % 2 else 0.5 * (s[n // 2 - 1] + s[n // 2])


def percentile(xs, q):
    s = sorted(xs); n = len(s)
    pos = (n - 1) * q / 100.0
    lo = math.floor(pos); hi = math.ceil(pos)
    return s[lo] + (s[hi] - s[lo]) * (pos - lo)


def slices(vox):
    pts = [(i + 0.5, j + 0.5, k + 0.5) for i, j, k in vox]
    m, c = cov(pts)
    ax = principal_axis(c)
    s = [(p[0] - m[0]) * ax[0] + (p[1] - m[1]) * ax[1] + (p[2] - m[2]) * ax[2] for p in pts]
    smin = min(s)
    nb = int((max(s) - smin) / 2.0) + 2
    bins = [[] for _ in range(nb + 1)]
    for p, t in zip(pts, s):
        # numpy's digitize on edges smin, smin + 2, ...: bin = floor((t - smin) / 2) + 1
        bins[int((t - smin) / 2.0) + 1].append((p[0] - m[0] - t * ax[0], p[1] - m[1] - t * ax[1], p[2] - m[2] - t * ax[2]))
    areas, thick = [], []
    for Q in bins:
        if len(Q) < 6:
            continue
        _, cq = cov(Q)
        ev = sym3_eig(cq)
        areas.append(len(Q) / 2.0)
        thick.append(4 * math.sqrt(max(ev[1], 0.0)))
    top = max(areas)
    belly = [t for a, t in zip(areas, thick) if a >= 0.25 * top]
    return median(belly), percentile(belly, 10), sum(1 for t in belly if t < 8) / len(belly)


def surface(fid):
    V, F = atlas_obj.load(fid)
    V, F = weld(V, F)
    vol, area = volume_area(V, F)
    vox = voxelise(V, F)
    cells = {h: len({(math.floor((i + 0.5) / h), math.floor((j + 0.5) / h), math.floor((k + 0.5) / h))
                     for i, j, k in vox}) for h in SPACINGS}
    return dict(volume=vol / 1000.0, area=area / 100.0, two_v_a=2 * vol / area, cells=cells, vox=vox)


def neighbours(labelled):
    """labelled: list of (name, voxels) in claim order. Returns {(a, b): mm2} and unclaimed-face areas."""
    owner = {}
    for n, vox in labelled:
        for v in vox:
            if v not in owner:
                owner[v] = n
    frontier = list(owner.items())
    grown = dict(owner)
    steps = ((1, 0, 0), (-1, 0, 0), (0, 1, 0), (0, -1, 0), (0, 0, 1), (0, 0, -1))
    for _ in range(GAP):
        nxt = []
        for (i, j, k), n in frontier:
            for di, dj, dk in steps:
                q = (i + di, j + dj, k + dk)
                if q not in grown:
                    grown[q] = n
                    nxt.append((q, n))
        frontier = nxt
    pair = {}
    free = {}
    for (i, j, k), n in owner.items():
        for di, dj, dk in steps:
            q = (i + di, j + dj, k + dk)
            m = owner.get(q)
            if m == n:
                continue
            g = grown.get(q)
            if g is None or g == n:
                free[n] = free.get(n, 0) + 1
                continue
            key = tuple(sorted((n, g)))
            pair[key] = pair.get(key, 0) + 0.5  # each shared face is seen from both sides
    return pair, free


def main(full):
    rows = {}
    order = []
    for g, members in GROUPS.items():
        for fid, nm in members.items():
            order.append((g, fid, nm))
    print("-- section 6.1: atlas surfaces on lattices of 8, 6, 5 and 4 mm (cubes holding a 1 mm voxel)")
    print("group | muscle | file | volume cm3 | 2V/A mm | belly thickness median / p10 mm | <8 mm share | cubes 8 / 6 / 5 / 4 mm")
    for g, fid, nm in order:
        r = surface(fid)
        t_med, t_p10, lt8 = slices(r["vox"])
        r.update(t_med=t_med, t_p10=t_p10, lt8=lt8)
        rows[fid] = r
        c = r["cells"]
        print(f"{g} | {nm} | {fid} | {r['volume']:.2f} | {r['two_v_a']:.2f} | {t_med:.1f} / {t_p10:.1f} | {lt8:.2f} | "
              f"{c[8.0]} / {c[6.0]} / {c[5.0]} / {c[4.0]}")
    print("-- checks against R14k's census (8 mm cubes; belly thickness median and p10)")
    for fid, (c8, tm, tp) in R14K.items():
        check(f"{fid} cubes at 8 mm", rows[fid]["cells"][8.0], str(c8), tol=max(2, 0.02 * c8))
        # within 0.5 mm: this pure-Python port differs from R14k's numpy census by up to 0.45 mm on a
        # slice percentile (the 8 mm cube counts and the volumes are equal)
        check(f"{fid} belly thickness median", rows[fid]["t_med"], f"{tm}", tol=0.5)
        check(f"{fid} belly thickness p10", rows[fid]["t_p10"], f"{tp}", tol=0.5)
    print("-- group totals (cubes at 8 / 6 / 5 / 4 mm)")
    tot = {h: 0 for h in SPACINGS}
    gsum = {}
    for g, members in GROUPS.items():
        s = {h: sum(rows[f]["cells"][h] for f in members) for h in SPACINGS}
        gsum[g] = s
        for h in SPACINGS:
            tot[h] += s[h]
        print(f"{g}: " + " / ".join(str(s[h]) for h in SPACINGS))
    print("all 21: " + " / ".join(str(tot[h]) for h in SPACINGS))
    nine = {}
    for fid in NINE:
        r = rows.get(fid) or surface(fid)
        rows[fid] = r
        for h in SPACINGS:
            nine[h] = nine.get(h, 0) + r["cells"][h]
    print("nine bodies: " + " / ".join(str(nine[h]) for h in SPACINGS))
    check("nine bodies' cubes at 8 mm (R14k: 3,119)", nine[8.0], "3119", tol=30)
    expect = {"superficial flexors": (1288, 2209, 3227, 5217), "deep flexors": (480, 826, 1191, 1893),
              "extensors": (1219, 2010, 2802, 4299), "supinator and PQ": (168, 279, 422, 669)}
    for g, e in expect.items():
        for h, v in zip(SPACINGS, e):
            check(f"{g}, cubes at {h:.0f} mm", gsum[g][h], str(v), tol=0.5)
    check("all 21, cubes at 8 mm", tot[8.0], "3155", tol=0.5)
    check("nine bodies, cubes at 5 mm", nine[5.0], "9349", tol=0.5)
    check("all 21, cubes at 5 mm", tot[5.0], "7642", tol=0.5)
    check("all 21, cubes at 4 mm", tot[4.0], "12078", tol=0.5)
    check("21 muscles' cubes over the nine's at 8 mm", tot[8.0] / nine[8.0], "1.01")
    check("21 muscles' cubes at 5 mm over the nine's at 8 mm", tot[5.0] / nine[8.0], "2.45")
    # Thin bodies: 2V/A against the cube edge (cells across a sheet) at measured size; the factors are
    # r22b_shares.py's (printed in the report's section 5), a body's thickness scaling as sqrt(factor).
    print("-- section 6.2: through-thickness cubes, 2V/A at the atlas size over the edge")
    for g, fid, nm in order:
        r = rows[fid]
        line = " / ".join(f"{r['two_v_a'] / h:.2f}" for h in SPACINGS)
        if full:
            print(f"{nm}: 2V/A {r['two_v_a']:.2f} mm; over 8 / 6 / 5 / 4 mm: {line}")
    thin = [nm for g, fid, nm in order if rows[fid]["t_med"] < 8.0]
    check("surfaces with a belly median thickness under 8 mm (R14k's 13 forearm of its 15)", len(thin), "13", tol=0.5)
    note(", ".join(thin))
    for h, printed in ((8.0, "21"), (5.0, "19"), (4.0, "13")):
        under = [nm for g, fid, nm in order if rows[fid]["two_v_a"] < h]
        check(f"surfaces whose 2V/A is under one {h:.0f} mm cube", len(under), printed, tol=0.5)
        if h == 4.0:
            note(", ".join(under))
    check("largest 2V/A (FDP), mm", max(rows[fid]["two_v_a"] for g, fid, nm in order), "5.81")
    check("smallest 2V/A (EI), mm", min(rows[fid]["two_v_a"] for g, fid, nm in order), "2.12")
    print("-- section 4.3: who touches whom in the atlas pose (faces within a 4 mm gap)")
    labelled = []
    for fid, nm in BONES.items():
        V, F = atlas_obj.load(fid)
        V, F = weld(V, F)
        vox = voxelise(V, F)
        labelled.append((nm, [v for v in vox if v[2] < 1100]))  # the humerus below its distal 15 cm only
    for fid, nm in IOM.items():
        V, F = atlas_obj.load(fid)
        V, F = weld(V, F)
        labelled.append((nm, voxelise(V, F)))
    mus = [(rows[fid]["volume"], nm, rows[fid]["vox"]) for g, fid, nm in order]
    for fid, nm in BODIES.items():
        r = rows.get(fid) or surface(fid)
        mus.append((r["volume"], nm, r["vox"]))
    for _, nm, vox in sorted(mus, key=lambda t: t[0]):
        labelled.append((nm, vox))
    pair, free = neighbours(labelled)
    names21 = {nm for g, fid, nm in order}
    big = sorted(((a, b, v / 100.0) for (a, b), v in pair.items() if (a in names21 or b in names21) and v >= 50),
                 key=lambda t: -t[2])
    print("pair | shared area cm2")
    for a, b, v in big if full else big[:40]:
        print(f"{a} | {b} | {v:.1f}")
    mm = [t for t in big if t[0] in names21 or t[1] in names21]
    musc = {nm for _, nm, _ in mus}
    m_m = [t for t in mm if t[0] in musc and t[1] in musc]
    m_b = [t for t in mm if (t[0] in BONES.values() or t[1] in BONES.values() or t[0] == "IOM" or t[1] == "IOM")]
    check("pairs with at least 0.5 cm2 that involve one of the 21", len(mm), "85", tol=0.5)
    check("of them muscle against muscle (the four bodies included)", len(m_m), "50", tol=0.5)
    check("of them muscle against bone or the membrane", len(m_b), "35", tol=0.5)
    check("their shared area, cm2", sum(t[2] for t in mm), "526", tol=0.5)
    look = {("FDP", "FDS"): "50.7", ("FDP", "FDS radial"): "22.3", ("FDP", "ulna"): "23.0", ("FDP", "IOM"): "9.4",
            ("FPL", "radius"): "16.7", ("FDS", "FCR"): "22.2", ("FCU humeral", "FDS"): "10.4",
            ("ED", "ECRB"): "11.3", ("ECRB", "ECRL (body)"): "18.2", ("supinator", "radius"): "17.1",
            ("PQ", "radius"): "9.1", ("PQ", "ulna"): "2.3", ("FDP", "FPL"): "5.0", ("ECU", "ECU ulnar"): "27.9",
            ("FDP", "PQ"): "7.2", ("PT (body)", "PT ulnar"): "12.8", ("FCU ulnar", "ulna"): "12.4",
            ("ECRB", "supinator"): "9.7", ("APL", "IOM"): "5.3"}
    for (a, b), printed in look.items():
        v = pair.get(tuple(sorted((a, b))), 0.0) / 100.0
        check(f"{a} / {b}, cm2", v, printed, tol=0.051)
    summary()


if __name__ == "__main__":
    main("--table" in sys.argv[1:])
