#!/usr/bin/env python3
"""R19a: the atlas carpal bones (BodyParts3D 4.0) against the Andreassen 2026 4DCT bones.

Report: docs/plans/accurate-arm-baseline/reports/r19a-carpal-kinematics.md, section 5.

    python3 -I tools/research/r19a/r19a_atlas_carpus.py local/research-data/andreassen2026 [--emit]

Inputs: the committed atlas meshes (sha256-checked against models/atlas/bodyparts3d/manifest.json by
tools/research/r14/atlas_obj.py) and the extracted 4DCT meshes (sha256-checked, r19a_inputs.py).
Frozen values: r19a_expected_atlas.py. Runs in about 4 minutes.

 A. size: volume, surface area and principal extents of each of the eight carpal bones, atlas and dataset;
    linear scale atlas / dataset = cube root of the volume ratio;
 B. shape: each dataset bone scaled to the atlas bone's volume and registered rigidly to it (trimmed ICP from
    seven starting rotations, best kept); RMS and 95th-percentile distance of the atlas vertices from the
    registered dataset surface;
 C. frame transfer: each participant's distal radius registered (similarity ICP) to the atlas radius, carrying
    the radius coordinate system (RCS) of the dataset into the atlas;
 D. the atlas carpus in each participant's RCS: centroid offsets, and the atlas capitate's and proximal-row
    bones' attitude relative to the participant's static pose (FE, RUD, twist), from per-bone registrations;
 E. joint gaps (closest surface distance) between neighbouring bones, atlas and dataset static pose.
"""
import math
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(HERE, "..", "r14"))
import arith  # noqa: E402
import atlas_obj  # noqa: E402
import r19a_lib as L  # noqa: E402

try:
    from r19a_expected_atlas import EXPECTED  # noqa: E402
except ImportError:
    EXPECTED = {}

EMIT = "--emit" in sys.argv
_emitted = []
ATLAS = {"Scaphoid": "FJ3383", "Lunate": "FJ3374", "Triquetrum": "FJ3390", "Pisiform": "FJ3382",
         "Trapezium": "FJ3388", "Trapezoid": "FJ3389", "Capitate": "FJ3361", "Hamate": "FJ3367",
         "Radius": "FJ3349", "Ulna": "FJ3391"}
PAIRS = [("Radius", "Scaphoid"), ("Radius", "Lunate"), ("Ulna", "Lunate"), ("Scaphoid", "Lunate"),
         ("Lunate", "Triquetrum"), ("Scaphoid", "Capitate"), ("Lunate", "Capitate"), ("Capitate", "Hamate"),
         ("Capitate", "Trapezoid"), ("Trapezoid", "Trapezium"), ("Scaphoid", "Trapezium"),
         ("Scaphoid", "Trapezoid"), ("Triquetrum", "Hamate"), ("Triquetrum", "Pisiform"), ("Lunate", "Hamate")]


def chk(label, value, nd):
    s = f"{value:.{nd}f}"
    if s.startswith("-") and float(s) == 0:
        s = s[1:]
    if EMIT:
        _emitted.append((label, s))
        print(f"         {label}: {s}")
        return
    if label not in EXPECTED:
        arith.note(f"NO FROZEN VALUE for {label}: {s}")
        arith._failed.append(label)
        arith._count[0] += 1
        return
    arith.check(label, value, EXPECTED[label])


note = arith.note


# ------------------------------------------------------------------ geometry helpers
def subdivide(V, F, levels):
    """Points on the surface: vertices plus midpoints of repeated 4-way splits (for dense NN targets)."""
    pts = list(V)
    tris = [(V[a], V[b], V[c]) for a, b, c in F]
    for _ in range(levels):
        nt = []
        for A, B, C in tris:
            ab, bc, ca = L.scale(L.add(A, B), 0.5), L.scale(L.add(B, C), 0.5), L.scale(L.add(C, A), 0.5)
            pts += [ab, bc, ca]
            nt += [(A, ab, ca), (ab, B, bc), (ca, bc, C), (ab, bc, ca)]
        tris = nt
    return pts


class NN:
    """Nearest point by a hash grid with expanding rings."""

    def __init__(self, pts, h=2.0):
        self.g = L.Grid(pts, h)

    def query(self, q):
        g = self.g
        kx, ky, kz = g._key(q)
        best, bi = float("inf"), None
        r = 0
        while True:
            for dx in range(-r, r + 1):
                for dy in range(-r, r + 1):
                    for dz in range(-r, r + 1):
                        if max(abs(dx), abs(dy), abs(dz)) != r:
                            continue
                        for i in g.cells.get((kx + dx, ky + dy, kz + dz), ()):
                            p = g.pts[i]
                            d2 = (p[0] - q[0]) ** 2 + (p[1] - q[1]) ** 2 + (p[2] - q[2]) ** 2
                            if d2 < best:
                                best, bi = d2, i
            if bi is not None and math.sqrt(best) <= r * g.h:
                return math.sqrt(best), bi
            r += 1
            if r > 60:
                return math.sqrt(best), bi


def umeyama(src, dst, with_scale=True):
    """Similarity (s, R, t) minimising |s R src + t - dst|^2 (Umeyama 1991), with a 4x4-free quaternion solve."""
    n = len(src)
    ms = L.scale([sum(p[i] for p in src) for i in range(3)], 1.0 / n)
    md = L.scale([sum(p[i] for p in dst) for i in range(3)], 1.0 / n)
    S = [[0.0] * 3 for _ in range(3)]
    vs = 0.0
    for a, b in zip(src, dst):
        a, b = L.sub(a, ms), L.sub(b, md)
        vs += L.dot(a, a)
        for i in range(3):
            for j in range(3):
                S[i][j] += a[i] * b[j]
    # Horn's quaternion method: largest eigenvector of the 4x4 N matrix, by power iteration on N + cI
    Sxx, Sxy, Sxz = S[0]
    Syx, Syy, Syz = S[1]
    Szx, Szy, Szz = S[2]
    N = [[Sxx + Syy + Szz, Syz - Szy, Szx - Sxz, Sxy - Syx],
         [Syz - Szy, Sxx - Syy - Szz, Sxy + Syx, Szx + Sxz],
         [Szx - Sxz, Sxy + Syx, -Sxx + Syy - Szz, Syz + Szy],
         [Sxy - Syx, Szx + Sxz, Syz + Szy, -Sxx - Syy + Szz]]
    c = sum(abs(x) for row in N for x in row) + 1.0
    q = [1.0, 0.0, 0.0, 0.0]
    for _ in range(500):
        nq = [sum(N[i][j] * q[j] for j in range(4)) + c * q[i] for i in range(4)]
        nn = math.sqrt(sum(x * x for x in nq))
        nq = [x / nn for x in nq]
        if sum((a - b) ** 2 for a, b in zip(nq, q)) < 1e-24:
            q = nq
            break
        q = nq
    w, x, y, z = q
    R = [[1 - 2 * (y * y + z * z), 2 * (x * y - w * z), 2 * (x * z + w * y)],
         [2 * (x * y + w * z), 1 - 2 * (x * x + z * z), 2 * (y * z - w * x)],
         [2 * (x * z - w * y), 2 * (y * z + w * x), 1 - 2 * (x * x + y * y)]]
    s = 1.0
    if with_scale:
        num = sum(L.dot(L.matvec(R, L.sub(a, ms)), L.sub(b, md)) for a, b in zip(src, dst))
        s = num / vs
    t = L.sub(md, L.scale(L.matvec(R, ms), s))
    return s, R, t


def icp(src, nn_target, target_pts, s, R, t, iters=40, with_scale=True, trim=0.9):
    """Trimmed ICP from src (list of points) to the target NN structure; returns s, R, t and residuals."""
    for _ in range(iters):
        moved = [L.add(L.scale(L.matvec(R, p), s), t) for p in src]
        pairs = []
        for p, m in zip(src, moved):
            d, i = nn_target.query(m)
            pairs.append((d, p, target_pts[i]))
        pairs.sort(key=lambda x: x[0])
        keep = pairs[:max(10, int(trim * len(pairs)))]
        s2, R2, t2 = umeyama([p for _, p, _ in keep], [q for _, _, q in keep], with_scale)
        if abs(s2 - s) < 1e-7 and L.angle_of(L.matmul(R2, L.transpose(R))) < 1e-5 and L.norm(L.sub(t2, t)) < 1e-5:
            s, R, t = s2, R2, t2
            break
        s, R, t = s2, R2, t2
    moved = [L.add(L.scale(L.matvec(R, p), s), t) for p in src]
    res = sorted(nn_target.query(m)[0] for m in moved)
    return s, R, t, res


def point_tri(p, A, B, C):
    """Distance from p to triangle ABC (Ericson, Real-Time Collision Detection 5.1.5)."""
    ab, ac, ap = L.sub(B, A), L.sub(C, A), L.sub(p, A)
    d1, d2 = L.dot(ab, ap), L.dot(ac, ap)
    if d1 <= 0 and d2 <= 0:
        return L.norm(ap)
    bp = L.sub(p, B)
    d3, d4 = L.dot(ab, bp), L.dot(ac, bp)
    if d3 >= 0 and d4 <= d3:
        return L.norm(bp)
    vc = d1 * d4 - d3 * d2
    if vc <= 0 and d1 >= 0 and d3 <= 0:
        v = d1 / (d1 - d3)
        return L.norm(L.sub(p, L.add(A, L.scale(ab, v))))
    cp = L.sub(p, C)
    d5, d6 = L.dot(ab, cp), L.dot(ac, cp)
    if d6 >= 0 and d5 <= d6:
        return L.norm(cp)
    vb = d5 * d2 - d1 * d6
    if vb <= 0 and d2 >= 0 and d6 <= 0:
        w = d2 / (d2 - d6)
        return L.norm(L.sub(p, L.add(A, L.scale(ac, w))))
    va = d3 * d6 - d5 * d4
    if va <= 0 and (d4 - d3) >= 0 and (d5 - d6) >= 0:
        w = (d4 - d3) / ((d4 - d3) + (d5 - d6))
        return L.norm(L.sub(p, L.add(B, L.scale(L.sub(C, B), w))))
    den = 1.0 / (va + vb + vc)
    v, w = vb * den, vc * den
    return L.norm(L.sub(p, L.add(A, L.add(L.scale(ab, v), L.scale(ac, w)))))


def mesh_gap(Va, Fa, Vb, Fb):
    """Closest distance between two triangle meshes, from vertices to triangles both ways (near pairs only)."""
    best = float("inf")
    for P, (V2, F2) in ((Va, (Vb, Fb)), (Vb, (Va, Fa))):
        cen = [L.scale(L.add(L.add(V2[a], V2[b]), V2[c]), 1 / 3) for a, b, c in F2]
        rad = [max(math.dist(cen[i], V2[j]) for j in F2[i]) for i in range(len(F2))]
        for p in P:
            for i, (a, b, c) in enumerate(F2):
                if math.dist(p, cen[i]) - rad[i] < best:
                    best = min(best, point_tri(p, V2[a], V2[b], V2[c]))
    return best


def load_atlas(name):
    V, F = atlas_obj.load(ATLAS[name])
    return [tuple(v) for v in V], F


def main():
    args = [a for a in sys.argv[1:] if not a.startswith("--")]
    if not args:
        print("no data directory given: reading the committed copy, models/ct/andreassen2026/")
    data = L.data_dir_from(args)
    atl = {b: load_atlas(b) for b in ATLAS}
    ds = {p: {b: L.load_stl(data, p, b) for b in list(ATLAS)} for p in "123"}

    # ---------------------------------------------------------------- A. size
    note("A. size: volume (cm^3), surface area (cm^2), principal extents (mm), atlas and dataset P1-P3")
    scale_of = {}
    for b in L.CARPALS:
        ax, ext, vol, c = L.inertia_axes(*atl[b])
        chk(f"A. atlas {b} volume (cm^3)", vol / 1000, 2)
        chk(f"A. atlas {b} longest extent (mm)", ext[0], 1)
        chk(f"A. atlas {b} middle extent (mm)", ext[1], 1)
        chk(f"A. atlas {b} shortest extent (mm)", ext[2], 1)
        vols = []
        for p in "123":
            axd, extd, vold, cd = L.inertia_axes(*ds[p][b])
            vols.append(vold)
            chk(f"A. P{p} {b} volume (cm^3)", vold / 1000, 2)
            chk(f"A. P{p} {b} longest extent (mm)", extd[0], 1)
            chk(f"A. P{p} {b} middle extent (mm)", extd[1], 1)
            chk(f"A. P{p} {b} shortest extent (mm)", extd[2], 1)
        k = (vol / L.mean(vols)) ** (1 / 3)
        scale_of[b] = k
        chk(f"A. {b} linear scale atlas / dataset mean (cube root of volume ratio)", k, 2)
    tot_a = sum(L.centroid_volume(*atl[b])[0] for b in L.CARPALS)
    tot_d = [sum(L.centroid_volume(*ds[p][b])[0] for b in L.CARPALS) for p in "123"]
    chk("A. atlas carpus total volume (cm^3)", tot_a / 1000, 2)
    for p, t in zip("123", tot_d):
        chk(f"A. P{p} carpus total volume (cm^3)", t / 1000, 2)
    chk("A. carpus linear scale atlas / dataset mean", (tot_a / L.mean(tot_d)) ** (1 / 3), 2)
    note("   spread of the per-bone linear scale (shows shape-proportion differences, not size)")
    ks = sorted(scale_of.values())
    chk("A. smallest per-bone linear scale", ks[0], 2)
    chk("A. largest per-bone linear scale", ks[-1], 2)

    # ---------------------------------------------------------------- C. frame transfer via the radius
    note("C. distal radius of each participant registered to the atlas radius (similarity ICP)")
    # initial guess: RCS x (ulnar) -> atlas +x (medial, body left), y (volar) -> atlas -y (anterior),
    # z (distal) -> atlas -z; translation matches the distal tips
    R0 = [[1.0, 0.0, 0.0], [0.0, -1.0, 0.0], [0.0, 0.0, -1.0]]
    Va_rad = atl["Radius"][0]
    tip_a = min(v[2] for v in Va_rad)
    reg = {}
    for p in "123":
        Vd = ds[p]["Radius"][0]
        zmax = max(v[2] for v in Vd)
        src = [v for v in Vd if v[2] > zmax - 30.0][::4]
        length = zmax - min(v[2] for v in Vd)
        tgt_tri = [f for f in atl["Radius"][1] if all(Va_rad[i][2] < tip_a + length + 15 for i in f)]
        tgt = subdivide(Va_rad, tgt_tri, 2)
        nn = NN(tgt, 2.0)
        cs = L.scale([sum(v[i] for v in src) for i in range(3)], 1 / len(src))
        ca = [L.mean([v[0] for v in Va_rad if v[2] < tip_a + 25]), L.mean([v[1] for v in Va_rad if v[2] < tip_a + 25]),
              L.mean([v[2] for v in Va_rad if v[2] < tip_a + 25])]
        t0 = L.sub(ca, L.matvec(R0, cs))
        s, R, t, res = icp(src, nn, tgt, 1.0, R0, t0, iters=60)
        reg[p] = (s, R, t)
        rms = math.sqrt(L.mean([x * x for x in res]))
        chk(f"C. P{p} radius registration scale atlas / dataset", s, 2)
        chk(f"C. P{p} radius registration RMS residual (mm)", rms, 2)
        chk(f"C. P{p} radius registration rotation from the initial guess (deg)",
            L.angle_of(L.matmul(R, L.transpose(R0))), 1)

    # ---------------------------------------------------------------- B and D. per-bone registration
    note("B/D. each dataset carpal (static pose), scaled to the atlas bone's volume, registered rigidly to the atlas")
    note("     bone: centroids aligned, seven starting rotations (the radius transfer and +-30 deg about each RCS")
    note("     axis), trimmed ICP from each, the best kept")
    inits = [None] + [(ax, sg) for ax in range(3) for sg in (-1, 1)]
    for p in "123":
        sR, RR, tR = reg[p]
        for b in L.CARPALS:
            Vd, Fd = ds[p][b]
            Va, Fa = atl[b]
            vol_d, cd = L.centroid_volume(Vd, Fd)
            vol_a, ca = L.centroid_volume(Va, Fa)
            k = (vol_a / vol_d) ** (1 / 3)
            tgt = subdivide(Va, Fa, 2)
            nn = NN(tgt, 1.5)
            src = [L.scale(L.sub(v, cd), k) for v in Vd[::max(1, len(Vd) // 300)]]
            best = None
            for init in inits:
                R0 = RR
                if init is not None:
                    ax, sg = init
                    th = math.radians(30 * sg)
                    c, s_ = math.cos(th), math.sin(th)
                    Q = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]
                    i, j = [(1, 2), (2, 0), (0, 1)][ax]
                    Q[i][i], Q[j][j], Q[i][j], Q[j][i] = c, c, -s_, s_
                    R0 = L.matmul(RR, Q)  # perturb about the participant's RCS axis
                s1, R1, t1, res = icp(src, nn, tgt, 1.0, R0, ca, iters=40, with_scale=False)
                rms = math.sqrt(L.mean([x * x for x in res]))
                if best is None or rms < best[0]:
                    best = (rms, R1, t1)
            rms, R, t = best
            # shape: atlas vertices against the registered, scaled dataset surface
            moved = [L.add(L.matvec(R, L.scale(L.sub(v, cd), k)), t) for v in Vd]
            nnd = NN(moved, 1.5)
            d = sorted(nnd.query(v)[0] for v in Va)
            chk(f"B. P{p} {b} volume scale atlas / participant (linear)", k, 2)
            chk(f"B. P{p} {b} shape RMS, atlas vertices to registered dataset surface (mm)",
                math.sqrt(L.mean([x * x for x in d])), 2)
            chk(f"B. P{p} {b} shape 95th percentile (mm)", d[int(0.95 * (len(d) - 1))], 2)
            # D: the atlas bone's attitude in the participant's RCS relative to the participant's static bone.
            # Radius transfer: x_a = sR RR x_rcs + tR, so a direction u_rcs maps to RR u_rcs; the bone
            # registration maps static-bone directions by R; hence the atlas bone sits at RR^T R in RCS terms.
            fe, ru, tw = L.angles(L.matmul(L.transpose(RR), R))
            ca_rcs = L.scale(L.matvec(L.transpose(RR), L.sub(ca, tR)), 1 / sR)
            off = L.sub(ca_rcs, cd)
            chk(f"D. P{p} atlas {b} attitude in RCS vs static: FE (deg)", fe, 0)
            chk(f"D. P{p} atlas {b} attitude in RCS vs static: RUD (deg)", ru, 0)
            chk(f"D. P{p} atlas {b} attitude in RCS vs static: twist (deg)", tw, 0)
            chk(f"D. P{p} atlas {b} centroid offset in RCS, scaled to the participant (mm)", L.norm(off), 1)
            for i, nm in enumerate(("x ulnar", "y volar", "z distal")):
                chk(f"D. P{p} atlas {b} centroid offset {nm} (mm)", off[i], 1)

    # ---------------------------------------------------------------- E. joint gaps
    note("E. closest surface distance between neighbouring bones (mm): atlas, and each participant's static pose")
    for a, b in PAIRS:
        chk(f"E. atlas gap {a}-{b} (mm)", mesh_gap(*atl[a], *atl[b]), 2)
        for p in "123":
            Va, Fa = ds[p][a]
            Vb, Fb = ds[p][b]
            nb = NN(list(Vb), 2.0)
            na = NN(list(Va), 2.0)
            g = min(min(nb.query(v)[0] for v in Va[::2]), min(na.query(v)[0] for v in Vb[::2]))
            chk(f"E. P{p} static gap {a}-{b} (mm, vertex to vertex)", g, 2)

    if EMIT:
        with open(os.path.join(HERE, "r19a_expected_atlas.py"), "w") as fh:
            fh.write('"""Values printed in reports/r19a-carpal-kinematics.md, frozen from r19a_atlas_carpus.py --emit."""\n'
                     "EXPECTED = {\n")
            for lab, s in _emitted:
                fh.write(f"    {lab!r}: {s!r},\n")
            fh.write("}\n")
        print(f"wrote {len(_emitted)} values")
        return
    arith.summary()


if __name__ == "__main__":
    main()
