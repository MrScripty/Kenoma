#!/usr/bin/env python3
"""Carpus round 1, item 2: re-seat the atlas carpus on its radius from the measured relations (R19a 5.5).

    python3 -I tools/research/carpus1/carpus_reseat.py [--write] [--cache FILE] [--ulna-shortening MM]

Reads the committed BodyParts3D 4.0 bones (sha256-checked, tools/research/r14/atlas_obj.py) and the committed
Andreassen 2026 CT bones (CC BY 4.0, models/ct/andreassen2026/, sha256-checked by r19a_lib). Standard library
only; about five minutes (the registrations are R19a's, sections C and B/D, recomputed here). `--cache FILE`
keeps the registrations between runs while developing. `--write` writes
models/atlas/bodyparts3d/carpus_seating.json; without it the script checks that the committed file is what it
computes (exit 1 otherwise) and prints the report tables of reports/carpus-round1.md section 2.

`--ulna-shortening MM` (joint round 13) re-seats against the atlas ulna shortened as the arm builder shortens
it (crates/arm_builder/src/ulna_length.rs: the head and styloid moved MM towards the elbow along the line from
the olecranon tip to the ulnar styloid tip, the shaft shortened evenly from 30 % of that line to 25 mm from its
end). Without it the ulna is as drawn and the output is unchanged.

Method (every step is a rule written here, so that a different rule can be tried and compared):

 1. Frame transfer (R19a C): each participant's distal radius is registered to the atlas radius (similarity ICP),
    carrying the participant's radius coordinate system (RCS: +x ulnar, +y volar, +z distal) into the atlas.
 2. Per-bone registration (R19a B/D): each participant's carpal bone, scaled to the atlas bone's volume, is
    registered rigidly onto the atlas bone. Composing 1 and 2 gives, for each participant, where each atlas bone
    would sit (position and attitude) if it were that participant's bone on the atlas radius.
 3. The participants' static wrists are not in the atlas hand's posture (R19a 5.3: the atlas capitate is 4-5 deg
    from P1-P3 in FE and 7-13 deg in RUD). Each participant's carpus is first moved to the atlas hand's posture by
    the measured two-row kinematics (R19a 3.1 and 4.1): the proximal row (scaphoid, lunate, triquetrum,
    pisiform) turns by the pooled coupling (row FE = 0.61 FE - 0.70 RUD, row RUD = 0.32 RUD, -0.03 FE ignored
    as R19a 4.1 proposes) about the radiocarpal centre, 2 mm distal to the capitate's proximal pole; the distal
    row turns with the capitate about the midcarpal centre, 4.5 mm distal to the pole.
 4. Target pose of each atlas bone = the mean over the three participants (positions averaged, attitudes by
    the normalised mean quaternion).
 5. Re-seat, in R19a 5.5's order:
    a. the whole carpus (eight bones) as one body, translated by the mean of the bones' centroid offsets (a
       translation only, so the capitate keeps the atlas hand's attitude, which step 3 made its target);
    b. a bone whose remaining attitude error exceeds 10 deg in the mean, with every participant's error
       reaching at least half of that mean in its direction, is turned about its centroid to its target attitude (the rule picks the
       scaphoid only; the lunate and the rest are below it);
    c. joint spaces: every pair of neighbouring bones (any pair closer than 5 mm in a participant's static CT)
       has a target window [smallest, largest] of the three participants' static gaps; each carpal is
       translated (radius and ulna fixed) by an iterative relaxation along the pairs' closest-point directions
       until every gap is inside its window (or 80 iterations). The atlas carpus is 5 % smaller than the
       participants' mean (R19a 5.1); gaps are not scaled, since cartilage thickness is not proportional to size.
    The rule is run twice: with the whole carpus free (`adopted`) and with the capitate held where the hand
    carries it (`hand_fixed_rejected`, the four proximal bones moved as one body in 5a; it fails, which is the
    finding that the atlas hand itself sits off the radius).
 6. Joint centres for the two-row line model (R19a 4.1, lengths scaled 0.95 by 5.3): radiocarpal 2 x 0.95 mm and
    midcarpal 4.5 x 0.95 mm distal to the capitate's proximal pole, along the mean RCS distal axis; for the line
    model (`line_model`) on the capitate as the hand carries it.
"""
import json
import math
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(HERE, "..", "r19a"))
sys.path.insert(0, os.path.join(HERE, "..", "r14"))
import atlas_obj  # noqa: E402
import r19a_lib as L  # noqa: E402
from r19a_atlas_carpus import NN, icp, point_tri, subdivide  # noqa: E402

OUT = os.path.join(ROOT, "models", "atlas", "bodyparts3d", "carpus_seating.json")
ATLAS = {"Scaphoid": "FJ3383", "Lunate": "FJ3374", "Triquetrum": "FJ3390", "Pisiform": "FJ3382",
         "Trapezium": "FJ3388", "Trapezoid": "FJ3389", "Capitate": "FJ3361", "Hamate": "FJ3367",
         "Radius": "FJ3349", "Ulna": "FJ3391"}
METACARPALS = {"Mc1": "FJ3350", "Mc2": "FJ3352", "Mc3": "FJ3354", "Mc4": "FJ3356", "Mc5": "FJ3358"}
PROXIMAL = ["Scaphoid", "Lunate", "Triquetrum", "Pisiform"]
DISTAL = ["Trapezium", "Trapezoid", "Capitate", "Hamate"]
FIXED = ["Radius", "Ulna"]
# R19a section 3.1, pooled over P1 and P3 (andreassen2026data): proximal row = mean of scaphoid and lunate.
ROW_FE_PER_FE, ROW_FE_PER_RUD, ROW_RUD_PER_RUD = 0.61, -0.70, 0.32
RADIOCARPAL_MM, MIDCARPAL_MM = 2.0, 4.5   # distal to the capitate's proximal pole (R19a 4.1)
ATLAS_LENGTH_SCALE = 0.95                 # atlas carpus / participants' mean (R19a 5.1)
REPOSE_DEG = 10.0
NEIGHBOUR_MM = 5.0
CMC = [("Trapezium", "Mc1"), ("Trapezoid", "Mc2"), ("Capitate", "Mc3"), ("Hamate", "Mc4"), ("Hamate", "Mc5"),
       ("Capitate", "Mc2"), ("Trapezium", "Mc2")]


# ------------------------------------------------------------------ small helpers
def ident():
    return [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]


def rot_from_vec(v_deg):
    """Rotation matrix of an attitude vector theta*n (degrees)."""
    th = math.radians(L.norm(v_deg))
    if th < 1e-12:
        return ident()
    n = L.scale(v_deg, 1 / L.norm(v_deg))
    c, s = math.cos(th), math.sin(th)
    x, y, z = n
    C = 1 - c
    return [[c + x * x * C, x * y * C - z * s, x * z * C + y * s],
            [y * x * C + z * s, c + y * y * C, y * z * C - x * s],
            [z * x * C - y * s, z * y * C + x * s, c + z * z * C]]


def quat(R):
    tr = R[0][0] + R[1][1] + R[2][2]
    if tr > 0:
        s = math.sqrt(tr + 1.0) * 2
        return [0.25 * s, (R[2][1] - R[1][2]) / s, (R[0][2] - R[2][0]) / s, (R[1][0] - R[0][1]) / s]
    i = max(range(3), key=lambda k: R[k][k])
    j, k = (i + 1) % 3, (i + 2) % 3
    s = math.sqrt(1.0 + R[i][i] - R[j][j] - R[k][k]) * 2
    q = [0.0] * 4
    q[0] = (R[k][j] - R[j][k]) / s
    q[1 + i] = 0.25 * s
    q[1 + j] = (R[j][i] + R[i][j]) / s
    q[1 + k] = (R[k][i] + R[i][k]) / s
    return q


def mat(q):
    w, x, y, z = q
    return [[1 - 2 * (y * y + z * z), 2 * (x * y - w * z), 2 * (x * z + w * y)],
            [2 * (x * y + w * z), 1 - 2 * (x * x + z * z), 2 * (y * z - w * x)],
            [2 * (x * z - w * y), 2 * (y * z + w * x), 1 - 2 * (x * x + y * y)]]


def mean_rotation(Rs):
    qs = [quat(R) for R in Rs]
    ref = qs[0]
    acc = [0.0] * 4
    for q in qs:
        if sum(a * b for a, b in zip(q, ref)) < 0:
            q = [-a for a in q]
        acc = [a + b for a, b in zip(acc, q)]
    n = math.sqrt(sum(a * a for a in acc))
    return mat([a / n for a in acc])


def move(V, R, t):
    return [L.add(L.matvec(R, v), t) for v in V]


def about(R, c):
    """(R, t) of the turn R about the point c."""
    return R, L.sub(c, L.matvec(R, c))


def compose(A, B):
    """(R, t) of applying B then A."""
    return L.matmul(A[0], B[0]), L.add(L.matvec(A[0], B[1]), A[1])


def fmt(v, nd=1):
    return "(" + ", ".join(f"{x:+.{nd}f}" for x in v) + ")"


# ------------------------------------------------------------------ mesh measures
class Mesh:
    def __init__(self, V, F):
        self.V, self.F = [tuple(v) for v in V], F
        self.lo = [min(v[i] for v in self.V) for i in range(3)]
        self.hi = [max(v[i] for v in self.V) for i in range(3)]
        self.cen = [L.scale(L.add(L.add(self.V[a], self.V[b]), self.V[c]), 1 / 3) for a, b, c in F]
        self.rad = [max(math.dist(self.cen[i], self.V[j]) for j in F[i]) for i in range(len(F))]

    def moved(self, R, t):
        return Mesh(move(self.V, R, t), self.F)

    def closest(self, p, best=float("inf")):
        """(distance, closest point) from p to the surface, pruning triangles beyond `best`."""
        bq = None
        for i, (a, b, c) in enumerate(self.F):
            if math.dist(p, self.cen[i]) - self.rad[i] < best:
                A, B, C = self.V[a], self.V[b], self.V[c]
                d = point_tri(p, A, B, C)
                if d < best:
                    best, bq = d, closest_on_tri(p, A, B, C)
        return best, bq

    def winding(self, p):
        """Generalised winding number of the closed surface about p (1 inside, 0 outside)."""
        w = 0.0
        for a, b, c in self.F:
            A, B, C = L.sub(self.V[a], p), L.sub(self.V[b], p), L.sub(self.V[c], p)
            la, lb, lc = L.norm(A), L.norm(B), L.norm(C)
            num = L.dot(A, L.cross(B, C))
            den = la * lb * lc + L.dot(A, B) * lc + L.dot(B, C) * la + L.dot(C, A) * lb
            w += 2 * math.atan2(num, den)
        return w / (4 * math.pi)


def closest_on_tri(p, A, B, C):
    """Closest point of triangle ABC to p (barycentric clamp; Ericson 5.1.5)."""
    ab, ac, ap = L.sub(B, A), L.sub(C, A), L.sub(p, A)
    d1, d2 = L.dot(ab, ap), L.dot(ac, ap)
    if d1 <= 0 and d2 <= 0:
        return A
    bp = L.sub(p, B)
    d3, d4 = L.dot(ab, bp), L.dot(ac, bp)
    if d3 >= 0 and d4 <= d3:
        return B
    vc = d1 * d4 - d3 * d2
    if vc <= 0 and d1 >= 0 and d3 <= 0:
        return L.add(A, L.scale(ab, d1 / (d1 - d3)))
    cp = L.sub(p, C)
    d5, d6 = L.dot(ab, cp), L.dot(ac, cp)
    if d6 >= 0 and d5 <= d6:
        return C
    vb = d5 * d2 - d1 * d6
    if vb <= 0 and d2 >= 0 and d6 <= 0:
        return L.add(A, L.scale(ac, d2 / (d2 - d6)))
    va = d3 * d6 - d5 * d4
    if va <= 0 and (d4 - d3) >= 0 and (d5 - d6) >= 0:
        w = (d4 - d3) / ((d4 - d3) + (d5 - d6))
        return L.add(B, L.scale(L.sub(C, B), w))
    den = 1.0 / (va + vb + vc)
    return L.add(A, L.add(L.scale(ab, vb * den), L.scale(ac, vc * den)))


def near(P, m, margin):
    return [p for p in P if all(m.lo[i] - margin <= p[i] <= m.hi[i] + margin for i in range(3))]


def gap(a, b, margin=6.0):
    """Signed gap between two closed meshes and the direction to move b to open it.

    Positive: the closest surface distance. Negative: minus the deepest penetration of a vertex of one mesh
    inside the other (generalised winding number > 0.5). Returns (gap, unit direction for b)."""
    deepest = None
    for P, other, sign in ((a.V, b, 1.0), (b.V, a, -1.0)):
        for p in near(P, other, 0.0):
            if other.winding(p) > 0.5:
                d, q = other.closest(p)
                if deepest is None or d > deepest[0]:
                    # p of a inside b: b moves along p - q; p of b inside a: b moves along q - p
                    deepest = (d, L.scale(L.sub(p, q), sign))
    if deepest is not None:
        d, n = deepest
        return -d, (L.scale(n, 1 / L.norm(n)) if L.norm(n) > 1e-12 else [0.0, 0.0, 0.0])
    best, pair = float("inf"), None
    for P, other, sign in ((a.V, b, 1.0), (b.V, a, -1.0)):
        for p in near(P, other, margin):
            d, q = other.closest(p, best)
            if q is not None and d < best:
                best, pair = d, (L.scale(L.sub(q, p), sign))
    if pair is None:
        return float("inf"), [0.0, 0.0, 0.0]
    return best, L.scale(pair, 1 / max(L.norm(pair), 1e-12))


# ------------------------------------------------------------------ registrations (R19a C and B/D)
def registrations(atl, ds):
    R0 = [[1.0, 0.0, 0.0], [0.0, -1.0, 0.0], [0.0, 0.0, -1.0]]
    Va_rad = atl["Radius"][0]
    tip_a = min(v[2] for v in Va_rad)
    reg, bone = {}, {}
    for p in "123":
        Vd = ds[p]["Radius"][0]
        zmax = max(v[2] for v in Vd)
        src = [v for v in Vd if v[2] > zmax - 30.0][::4]
        length = zmax - min(v[2] for v in Vd)
        tgt_tri = [f for f in atl["Radius"][1] if all(Va_rad[i][2] < tip_a + length + 15 for i in f)]
        tgt = subdivide(Va_rad, tgt_tri, 2)
        nn = NN(tgt, 2.0)
        cs = L.scale([sum(v[i] for v in src) for i in range(3)], 1 / len(src))
        near_tip = [v for v in Va_rad if v[2] < tip_a + 25]
        ca = [L.mean([v[i] for v in near_tip]) for i in range(3)]
        s, R, t, _ = icp(src, nn, tgt, 1.0, R0, L.sub(ca, L.matvec(R0, cs)), iters=60)
        reg[p] = (s, R, t)
        print(f"   P{p} radius registered: scale {s:.3f}", flush=True)
    inits = [None] + [(ax, sg) for ax in range(3) for sg in (-1, 1)]
    for p in "123":
        RR = reg[p][1]
        bone[p] = {}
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
                Rs = RR
                if init is not None:
                    ax, sg = init
                    th = math.radians(30 * sg)
                    c, s_ = math.cos(th), math.sin(th)
                    Q = ident()
                    i, j = [(1, 2), (2, 0), (0, 1)][ax]
                    Q[i][i], Q[j][j], Q[i][j], Q[j][i] = c, c, -s_, s_
                    Rs = L.matmul(RR, Q)
                _, R1, t1, res = icp(src, nn, tgt, 1.0, Rs, ca, iters=40, with_scale=False)
                rms = math.sqrt(L.mean([x * x for x in res]))
                if best is None or rms < best[0]:
                    best = (rms, R1, t1)
            bone[p][b] = {"R": best[1], "t": best[2], "k": k, "cd": cd}
        print(f"   P{p} carpals registered", flush=True)
    return reg, bone


# ------------------------------------------------------------------ main
def shortened_ulna(V, mm):
    """The atlas ulna's vertices (atlas mm) shortened by `mm` as the arm builder shortens it (joint round 13)."""
    with open(os.path.join(ROOT, "models", "atlas", "bodyparts3d", "landmarks.json")) as fh:
        marks = {e["landmark"]: [1000.0 * x for x in e["release4_mesh_m"]]
                 for e in json.load(fh)["landmarks"] if "release4_mesh_m" in e}
    o, s_tip = marks["olecranon_tip"], marks["ulnar_styloid_tip"]
    line = L.sub(s_tip, o)
    length = math.sqrt(sum(x * x for x in line))
    along = [x / length for x in line]
    start, end = 0.30 * length, length - 25.0
    out = []
    for v in V:
        s = sum((v[k] - o[k]) * along[k] for k in range(3))
        w = min(1.0, max(0.0, (s - start) / (end - start)))
        out.append(tuple(v[k] - mm * w * along[k] for k in range(3)))
    return out


def main():
    args = sys.argv[1:]
    cache = args[args.index("--cache") + 1] if "--cache" in args else None
    atl = {b: atlas_obj.load(f) for b, f in ATLAS.items()}
    atl = {b: ([tuple(v) for v in V], F) for b, (V, F) in atl.items()}
    if "--ulna-shortening" in args:
        V, F = atl["Ulna"]
        atl["Ulna"] = (shortened_ulna(V, float(args[args.index("--ulna-shortening") + 1])), F)
    mcs = {b: atlas_obj.load(f) for b, f in METACARPALS.items()}
    ds = {p: {b: L.load_stl(L.COMMITTED, p, b) for b in L.CARPALS + FIXED} for p in "123"}

    print("1-2. registrations (R19a C, B/D)")
    if cache and os.path.exists(cache):
        with open(cache) as fh:
            c = json.load(fh)
        reg = {p: tuple(v) for p, v in c["reg"].items()}
        bone = c["bone"]
    else:
        reg, bone = registrations(atl, ds)
        if cache:
            with open(cache, "w") as fh:
                json.dump({"reg": reg, "bone": bone}, fh)

    # ---- 3. each participant's carpus moved to the atlas hand posture, then into atlas space
    print("\n3. participants' carpi moved to the atlas hand's posture by the two-row coupling")
    targets = {b: [] for b in L.CARPALS}
    rcs_axes = []
    for p in "123":
        sR, RR, tR = reg[p]
        rcs_axes.append(RR)
        Vc = ds[p]["Capitate"][0]
        pole = min(Vc, key=lambda v: v[2])
        c_rc = L.add(pole, [0.0, 0.0, RADIOCARPAL_MM])
        c_mc = L.add(pole, [0.0, 0.0, MIDCARPAL_MM])
        delta = L.matmul(L.transpose(RR), bone[p]["Capitate"]["R"])  # atlas capitate vs static, in RCS
        fe, rud, tw = L.angles(delta)
        row_fe = ROW_FE_PER_FE * fe + ROW_FE_PER_RUD * rud
        row_rud = ROW_RUD_PER_RUD * rud
        phi = rot_from_vec([-row_fe, row_rud, 0.0])
        row = about(phi, c_rc)
        c_mc2 = L.apply(row[0], row[1], c_mc)
        mid = about(L.matmul(delta, L.transpose(phi)), c_mc2)
        hand = compose(mid, row)
        print(f"   P{p}: atlas hand vs static FE {fe:+.1f}, RUD {rud:+.1f}, twist {tw:+.1f} deg; "
              f"proximal row turned FE {row_fe:+.1f}, RUD {row_rud:+.1f} deg")
        for b in L.CARPALS:
            A = row if b in PROXIMAL else hand
            reg_b = bone[p][b]
            Q = L.matmul(L.matmul(RR, A[0]), L.transpose(reg_b["R"]))
            cd = L.apply(A[0], A[1], reg_b["cd"])
            T = L.add(L.scale(L.matvec(RR, cd), sR), tR)
            targets[b].append((Q, T))
    target = {b: (mean_rotation([q for q, _ in v]), [L.mean([t[i] for _, t in v]) for i in range(3)])
              for b, v in targets.items()}
    RRm = mean_rotation(rcs_axes)  # RCS axes in atlas axes (columns), mean over participants

    def in_rcs(v):
        return L.matvec(L.transpose(RRm), v)

    meshes = {b: Mesh(*atl[b]) for b in ATLAS}
    mc = {b: Mesh(*mcs[b]) for b in METACARPALS}
    centroid = {b: L.centroid_volume(*atl[b])[1] for b in L.CARPALS}

    # ---- CT gap windows (neighbouring pairs among the ten bones)
    print("\n5c. joint-space windows from the participants' static CT (closest vertex distance, mm)")
    bones10 = L.CARPALS + FIXED
    ct = {}
    for p in "123":
        nnm = {b: NN(list(ds[p][b][0]), 2.0) for b in bones10}
        for i, a in enumerate(bones10):
            for b in bones10[i + 1:]:
                if a in FIXED and b in FIXED:
                    continue
                Va, Vb = ds[p][a][0], ds[p][b][0]
                lo_b = [min(v[k] for v in Vb) - NEIGHBOUR_MM for k in range(3)]
                hi_b = [max(v[k] for v in Vb) + NEIGHBOUR_MM for k in range(3)]
                cand = [v for v in Va if all(lo_b[k] <= v[k] <= hi_b[k] for k in range(3))]
                if not cand:
                    continue
                g = min(nnm[b].query(v)[0] for v in cand)
                ct.setdefault((a, b), []).append(g)
    windows = {k: (min(v), max(v)) for k, v in ct.items() if len(v) == 3 and min(v) < NEIGHBOUR_MM}
    # The carpometacarpal joints: the participants' metacarpals are not in the committed subset, so the rule
    # there is only "no deeper than the atlas draws it" (the atlas trapezium already overlaps Mc1).
    before_cmc = {(a, b): gap(meshes[a], mc[b], margin=3.0)[0] for a, b in CMC}
    cmc_windows = {k: (min(g, 0.0), float("inf")) for k, g in before_cmc.items()}
    before_atlas = {k: gap(meshes[k[0]], meshes[k[1]])[0] for k in windows}

    variants = {}
    for name, carried, still in (("whole", L.CARPALS, ["Radius", "Ulna"]),
                                 ("hand", PROXIMAL, ["Radius", "Ulna", "Capitate"])):
        print(f"\n=== variant `{name}`: moved as one body {carried}; fixed {still}")
        variants[name] = seat(carried, still, atl, meshes, mc, centroid, target, targets, RRm,
                              windows, cmc_windows if name == "hand" else {}, before_atlas, before_cmc, in_rcs)

    out = {
        "schema_version": "1.0",
        "generated_by": "tools/research/carpus1/carpus_reseat.py",
        "report": "docs/plans/accurate-arm-baseline/reports/carpus-round1.md",
        "sources": ["andreassen2026data", "bodyparts3d-2009"],
        "units": "mm; atlas axes (x toward the subject's left, y toward the back, z up)",
        "meaning": ("Each carpal bone's re-seated pose: a point x of the release-4.0 mesh moves to rotation * x + "
                    "translation. `adopted` moves the whole carpus onto the participants' mean relations (every "
                    "joint space inside its CT window, no overlap); the distal row then sits "
                    "`adopted.hand_translation_rcs_mm` from where the atlas draws the hand, so the metacarpals "
                    "would have to move with it (owner decision, not applied: carpus-round1.md section 2). "
                    "`hand_fixed_rejected` keeps the capitate, and with it the hand, as drawn: it cannot meet the "
                    "CT joint spaces. `line_model` holds the two-row joint centres on the capitate as the hand "
                    "carries it, which the arm builder uses."),
        "rcs_axes_in_atlas": {"ulnar": [r4(RRm[i][0]) for i in range(3)],
                              "volar": [r4(RRm[i][1]) for i in range(3)],
                              "distal": [r4(RRm[i][2]) for i in range(3)]},
        "rule": {"coupling": [ROW_FE_PER_FE, ROW_FE_PER_RUD, ROW_RUD_PER_RUD],
                 "radiocarpal_mm_distal_to_pole": RADIOCARPAL_MM, "midcarpal_mm_distal_to_pole": MIDCARPAL_MM,
                 "atlas_length_scale": ATLAS_LENGTH_SCALE, "repose_deg": REPOSE_DEG,
                 "neighbour_mm": NEIGHBOUR_MM},
        "line_model": {"capitate_proximal_pole": variants["hand"]["capitate_proximal_pole"],
                       "radiocarpal_centre": variants["hand"]["radiocarpal_centre"],
                       "midcarpal_centre": variants["hand"]["midcarpal_centre"]},
        "adopted": variants["whole"],
        "hand_fixed_rejected": variants["hand"],
    }
    text = json.dumps(out, indent=1) + "\n"
    if "--write" in args:
        with open(OUT, "w") as fh:
            fh.write(text)
        print(f"\nwrote {OUT}")
        return
    if not os.path.exists(OUT):
        raise SystemExit("no committed carpus_seating.json; run with --write")
    with open(OUT) as fh:
        if fh.read() != text:
            raise SystemExit("carpus_seating.json differs from what this script computes")
    print("\ncarpus_seating.json matches")


def r4(x):
    return round(x, 4)


def r9(x):
    """Poses to 1e-9: the bones lie up to 1 m from the atlas origin, so a rotation rounded to 1e-4 moves their
    surfaces by up to 0.1 mm, enough to take a joint space at the edge of its window outside it (carpus round 2)."""
    return round(x, 9)


def seat(carried, still, atl, meshes, mc, centroid, target, targets, RRm, windows, cmc_windows,
         before_atlas, before_cmc, in_rcs):
    """Steps 5a-5c and 6 for one choice of which bones move as one body and which stay."""
    # 5a: translation only, so that the bones keep their attitudes (the capitate's is the hand's posture)
    shift = [L.mean([target[b][1][i] - centroid[b][i] for b in carried]) for i in range(3)]
    one = (ident(), shift)
    print(f"5a. one-body translation in RCS (x ulnar, y volar, z distal): {fmt(in_rcs(shift))} mm")
    pose = {b: (one if b in carried else (ident(), [0.0, 0.0, 0.0])) for b in L.CARPALS}
    # 5b
    print("5b. attitude error per bone (target vs atlas, in RCS: FE, RUD, twist; deg)")
    attitude = {}
    for b in L.CARPALS:
        errs = [L.angles(L.matmul(L.matmul(L.transpose(RRm), Q), RRm)) for Q, _ in targets[b]]
        E = target[b][0]
        mean_err = L.angles(L.matmul(L.matmul(L.transpose(RRm), E), RRm))
        size = L.norm(mean_err)
        apply_it = (b not in still and size > REPOSE_DEG
                    and all(L.dot(e, mean_err) > 0.5 * size * size for e in errs))
        attitude[b] = {"mean_fe_rud_twist_deg": [round(x, 1) for x in mean_err],
                       "per_participant": [[round(x, 1) for x in e] for e in errs], "re_posed": apply_it}
        if apply_it:
            c = L.apply(pose[b][0], pose[b][1], centroid[b])
            pose[b] = compose(about(E, c), pose[b])
        print(f"   {b:10s} mean {fmt(mean_err)} |{size:5.1f}|  per participant "
              + " ".join(fmt(e, 0) for e in errs) + ("  -> re-posed" if apply_it else ""))
    # 5c
    bones10 = L.CARPALS + FIXED
    state = {b: (meshes[b].moved(*pose[b]) if b in pose else meshes[b]) for b in bones10}
    state.update(mc)
    allw = dict(windows)
    allw.update(cmc_windows)
    after_one = {k: gap(state[k[0]], state[k[1]]) for k in allw}
    movable = [b for b in L.CARPALS if b not in still]
    shift_b = {b: [0.0, 0.0, 0.0] for b in L.CARPALS}
    g = after_one
    for it in range(1, 81):
        if it > 1:
            g = {k: gap(state[k[0]], state[k[1]]) for k in allw}
        push = {b: [0.0, 0.0, 0.0] for b in L.CARPALS}
        worst = 0.0
        for (a, b), (lo, hi) in allw.items():
            gv, n = g[(a, b)]
            if lo <= gv <= hi:
                continue
            if gv < lo:
                aim = lo + 0.25 * (hi - lo) if hi < float("inf") else lo + 0.1
            else:
                aim = hi - 0.25 * (hi - lo)
            v = aim - gv
            worst = max(worst, (lo - gv) if gv < lo else (gv - hi))
            mv = [x for x in (a, b) if x in movable]
            if not mv:
                continue
            share = 1.0 / len(mv)
            if b in movable:
                push[b] = L.add(push[b], L.scale(n, v * share))
            if a in movable:
                push[a] = L.add(push[a], L.scale(n, -v * share))
        if worst < 1e-3:
            break
        for b in movable:
            step = L.scale(push[b], 0.5)
            shift_b[b] = L.add(shift_b[b], step)
            state[b] = state[b].moved(ident(), step)
        print(f"   iteration {it}: worst violation {worst:.3f} mm", flush=True)
    final = {k: gap(state[k[0]], state[k[1]])[0] for k in allw}
    for b in L.CARPALS:
        pose[b] = compose((ident(), shift_b[b]), pose[b])

    print("   pair                      atlas   after 5a/5b  re-seated   window")
    gaps = {}
    for k in list(windows) + list(cmc_windows):
        lo, hi = allw[k]
        b0 = before_atlas[k] if k in before_atlas else before_cmc[k]
        flag = "" if lo - 2e-3 <= final[k] <= hi + 2e-3 else "  OUTSIDE"
        print(f"   {k[0] + '-' + k[1]:24s} {b0:6.2f}   {after_one[k][0]:6.2f}      {final[k]:6.2f}      "
              f"{lo:.2f}-{hi:.2f}{flag}")
        gaps[f"{k[0]}-{k[1]}"] = {"atlas": round(b0, 2), "reseated": round(final[k], 2),
                                   "window": [round(lo, 2), None if hi == float("inf") else round(hi, 2)],
                                   "inside": not flag}
    deepest = 0.0
    for i, a in enumerate(bones10):
        for b in bones10[i + 1:]:
            gv, _ = gap(state[a], state[b], margin=1.0)
            if gv < 0:
                deepest = max(deepest, -gv)
                print(f"   overlap {a}-{b}: {gv:.2f}")
    print(f"   deepest overlap among the ten bones {deepest:.2f} mm")
    cmc_after = {f"{a}-{b}": round(gap(state[a], mc[b], margin=3.0)[0], 2) for a, b in CMC}
    print(f"   carpometacarpal gaps after, metacarpals as drawn: {cmc_after}")
    hand_shift = pose["Capitate"][1] if L.angle_of(pose["Capitate"][0]) < 1e-9 else None
    cmc_moved = None
    if hand_shift is not None and L.norm(hand_shift) > 0:
        cmc_moved = {f"{a}-{b}": round(gap(state[a], mc[b].moved(ident(), hand_shift), margin=3.0)[0], 2)
                     for a, b in CMC}
        print(f"   carpometacarpal gaps with the metacarpals moved with the capitate {fmt(in_rcs(hand_shift))}: "
              f"{cmc_moved}")
    moved = {}
    for b in L.CARPALS:
        R, t = pose[b]
        d = L.sub(L.apply(R, t, centroid[b]), centroid[b])
        res = L.sub(L.apply(R, t, centroid[b]), target[b][1])
        moved[b] = {"centroid_moved_rcs_mm": [round(x, 2) for x in in_rcs(d)],
                    "turned_deg": round(L.angle_of(R), 1),
                    "from_target_rcs_mm": [round(x, 2) for x in in_rcs(res)]}
        print(f"   {b:10s} moved {fmt(in_rcs(d))}  turned {L.angle_of(R):4.1f} deg  "
              f"left from target {fmt(in_rcs(res))}")
    # 6. joint centres on the seated capitate
    distal = [RRm[i][2] for i in range(3)]
    Rc, tc = pose["Capitate"]
    cap = move(atl["Capitate"][0], Rc, tc)
    pole = min(cap, key=lambda v: L.dot(v, distal))
    rc = L.add(pole, L.scale(distal, RADIOCARPAL_MM * ATLAS_LENGTH_SCALE))
    mcj = L.add(pole, L.scale(distal, MIDCARPAL_MM * ATLAS_LENGTH_SCALE))
    print(f"6. capitate proximal pole {fmt(pole, 2)}; radiocarpal centre {fmt(rc, 2)}; midcarpal {fmt(mcj, 2)}")
    return {
        "moved_as_one": carried, "fixed": still,
        "one_body_translation_rcs_mm": [round(x, 2) for x in in_rcs(shift)],
        "bones": {b: {"atlas_file_id": ATLAS[b], "rotation": [[r9(x) for x in row] for row in pose[b][0]],
                      "translation": [r9(x) for x in pose[b][1]], **moved[b], "attitude_error": attitude[b]}
                  for b in L.CARPALS},
        "capitate_proximal_pole": [r4(x) for x in pole],
        "radiocarpal_centre": [r4(x) for x in rc],
        "midcarpal_centre": [r4(x) for x in mcj],
        "gaps_mm": gaps,
        "deepest_overlap_mm": round(deepest, 2),
        "carpometacarpal_gaps_mm": cmc_after,
        "hand_translation_rcs_mm": None if hand_shift is None else [round(x, 2) for x in in_rcs(hand_shift)],
        "carpometacarpal_gaps_hand_moved_mm": cmc_moved,
    }


if __name__ == "__main__":
    main()
