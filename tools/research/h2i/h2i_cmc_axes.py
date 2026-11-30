"""Hand H2i: where the model lays crisco2015's thumb CMC axes on its own bones (standard library only).

    python3 -I tools/research/h2i/h2i_cmc_axes.py [models/arm/arm.json]   # the comparison (about 90 s)
    python3 -I tools/research/h2i/h2i_cmc_axes.py --write                 # write the builder's table
    python3 -I tools/research/h2i/h2i_cmc_axes.py --check                 # compare it with a fresh one
    python3 -I tools/research/h2i/h2i_cmc_axes.py --contact ARM.json...   # the base on the trapezium

The CT meshes are read from the git-ignored local/research-data/andreassen2026/ (r19a_fetch.py).
What it does (every number printed is computed here; the report is hand-h2i.md):

1. Reads the model's CMC axes from arm.json (the thumb_cmc and thumb_cmc_abducted joints, at the
   posture the atlas draws, world frame) and the atlas bones the builder seats (the trapezium
   FJ3388 at its adopted carpal pose; the first metacarpal FJ3350 where the seating file's
   `thumb_ray` puts it, carried by the trapezium since hand H2k, carpus_seating_h2k.json; until then
   moved with the capitate, carpus_seating_jr15.json), as crates/arm_builder/src/hand_seat.rs and
   atlas.rs do: world = (-y, z, -x)
   of the atlas. Asks whether each axis pierces the bone it should (crisco2015 and hollister1992:
   FE in the trapezium, AA in the metacarpal).
2. Lays crisco2015's frame and axes on each of the three CT trapezia exactly as
   tools/research/hand2/digit_joints.py does (R22c's quadric saddle on the facing patch;
   halilaj2013's frame), carries them onto the seated atlas trapezium by a least-squares
   similarity of the CT bone onto the atlas bone (nearest-neighbour ICP from the four proper
   alignments of the principal axes), and gives the model's axes in crisco2015's own terms in each
   carried frame: azimuth, elevation and where each axis pierces the plane the paper names.
3. Each thenar muscle's and FPL's moment arm about the axes at the atlas posture, for two lines:
   arm.json's segment across the axial rotation (mirakhorlo2016data as hand H2g laid it: its
   proximal point is the donor's origin seen from the donor's first metacarpal) and the model's
   own anatomical line (the path's origin on the hand to the same point on the metacarpal), with
   the angle between them about the metacarpal's long axis.

--write produces models/ct/andreassen2026/thumb_cmc_on_atlas_trapezium.json (the builder's
`[hand.thumb] cmc_axes`): the carried frame and axes in the atlas trapezium file's own coordinates.
"""
import json
import math
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(HERE, "..", "r22c"))
sys.path.insert(0, os.path.join(HERE, "..", "hand2"))
import r22c_ct_hand as C  # noqa: E402
import r22c_lib as H  # noqa: E402
from digit_joints import CRISCO  # noqa: E402

L = H.L
MESHES = os.path.join(ROOT, "models", "atlas", "bodyparts3d", "original", "release4.0_isa_obj99")
SEATING = os.path.join(ROOT, "models", "atlas", "bodyparts3d", "carpus_seating_h2k.json")  # hand H2k (jr15 before)
TRAPEZIUM, FIRST, SECOND, CAPITATE = "FJ3388", "FJ3350", "FJ3352", "FJ3361"
sub, add, scale, dot, cross, norm, unit = H.sub, H.add, H.scale, H.dot, H.cross, H.norm, H.unit


def load_obj(path):
    V, F, index = [], [], {}
    raw = []
    with open(path) as fh:
        for line in fh:
            if line.startswith("v "):
                raw.append([float(x) for x in line.split()[1:4]])
            elif line.startswith("f "):
                F.append([int(t.split("/")[0]) - 1 for t in line.split()[1:4]])
    # weld repeated vertices (atlas.rs welds too)
    remap = []
    for p in raw:
        k = tuple(round(x, 6) for x in p)
        if k not in index:
            index[k] = len(V)
            V.append(p)
        remap.append(index[k])
    F = [[remap[i] for i in f] for f in F]
    F = [f for f in F if len(set(f)) == 3]
    return V, F


def seat():
    with open(SEATING) as fh:
        d = json.load(fh)
    out = {}
    for b in d["adopted"]["bones"].values():
        out[b["atlas_file_id"]] = (b["rotation"], b["translation"])
    # Hand H2k: the thumb ray is carried by the trapezium (the placement the file records, as hand_seat.rs
    # composes it); without the block it moves with the capitate (bone() below).
    ray = d["adopted"].get("thumb_ray")
    if ray:
        for file_id in ray["files"]:
            out[file_id] = (ray["rotation"], ray["translation"])
    return out


def world_mm(x):
    # world = (-y, z, -x) of the atlas, both in mm here
    return [-x[1], x[2], -x[0]]


def bone(file_id, placements, seated=True):
    V, F = load_obj(os.path.join(MESHES, file_id + ".obj"))
    if seated:
        if file_id in placements:
            R, t = placements[file_id]
            V = [add(L.matvec(R, v), t) for v in V]
        else:
            t = placements[CAPITATE][1]
            V = [add(v, t) for v in V]
    V = [world_mm(v) for v in V]
    # world_mm is a proper rotation (det +1), so the winding and the outward normals are kept
    N = H.vertex_normals(V, F)
    axes, ext, vol, c = H.principal(V, F)
    return {"V": V, "F": F, "N": N, "c": c, "L": axes[0], "vol": vol}


def ray_hits(o, d, V, F):
    n = 0
    for a, b, c in F:
        e1, e2 = sub(V[b], V[a]), sub(V[c], V[a])
        p = cross(d, e2)
        det = dot(e1, p)
        if abs(det) < 1e-12:
            continue
        s = sub(o, V[a])
        u = dot(s, p) / det
        if u < 0 or u > 1:
            continue
        q = cross(s, e1)
        v = dot(d, q) / det
        if v < 0 or u + v > 1:
            continue
        if dot(e2, q) / det > 0:
            n += 1
    return n


def inside(x, B):
    d = unit([0.5773, 0.5779, 0.5768])
    return ray_hits(x, d, B["V"], B["F"]) % 2 == 1


def nearest_vertex(x, B):
    return min(norm(sub(v, x)) for v in B["V"])


def line_through(p, u, B, half=25.0, step=0.25):
    """The axis's stretch inside the bone (mm) and its least distance from the bone's surface
    (negative inside), sampled along +-half mm about the point nearest the bone's centroid."""
    t0 = dot(sub(B["c"], p), u)
    inside_len, best = 0.0, 1e9
    k = -half
    while k <= half:
        x = add(p, scale(u, t0 + k))
        ins = inside(x, B)
        if ins:
            inside_len += step
        dist = nearest_vertex(x, B)
        best = min(best, -dist if ins else dist)
        k += step
    return inside_len, best, norm(cross(sub(B["c"], p), u))


def closest_points(p1, u1, p2, u2):
    w = sub(p1, p2)
    a, b, c, d, e = dot(u1, u1), dot(u1, u2), dot(u2, u2), dot(u1, w), dot(u2, w)
    den = a * c - b * b
    s, t = (b * e - c * d) / den, (a * e - b * d) / den
    return add(p1, scale(u1, s)), add(p2, scale(u2, t))


def line_gap(p1, u1, p2, u2, at):
    """Distance between two lines, measured from the point of line 1 nearest `at`."""
    x = add(p1, scale(u1, dot(sub(at, p1), u1)))
    w = sub(x, p2)
    return norm(sub(w, scale(u2, dot(w, u2))))


def lever(axis_p, axis_u, a, b):
    """Moment arm (mm) about the axis of a unit pull at b towards a (the line from b to a)."""
    f = unit(sub(a, b))
    return dot(axis_u, cross(sub(b, axis_p), f))


# ------------------------------------------------------------------ registration of the CT bones
def jacobi_n(S):
    """Eigenvalues and eigenvectors (as rows) of a small symmetric matrix (cyclic Jacobi)."""
    n = len(S)
    A = [row[:] for row in S]
    Vm = [[1.0 if i == j else 0.0 for j in range(n)] for i in range(n)]
    for _ in range(100):
        off = sum(A[i][j] ** 2 for i in range(n) for j in range(n) if i != j)
        if off < 1e-22:
            break
        for p in range(n - 1):
            for q in range(p + 1, n):
                if A[p][q] == 0.0:
                    continue
                th = 0.5 * math.atan2(2 * A[p][q], A[q][q] - A[p][p])
                c, s = math.cos(th), math.sin(th)
                for k in range(n):
                    akp, akq = A[k][p], A[k][q]
                    A[k][p], A[k][q] = c * akp - s * akq, s * akp + c * akq
                for k in range(n):
                    apk, aqk = A[p][k], A[q][k]
                    A[p][k], A[q][k] = c * apk - s * aqk, s * apk + c * aqk
                for k in range(n):
                    vkp, vkq = Vm[k][p], Vm[k][q]
                    Vm[k][p], Vm[k][q] = c * vkp - s * vkq, s * vkp + c * vkq
    return [A[i][i] for i in range(n)], [[Vm[r][i] for r in range(n)] for i in range(n)]


def similarity(P, Q):
    """Least-squares x -> s R x + t taking the points P onto Q (Horn 1987, unit quaternions)."""
    n = len(P)
    cp = [sum(p[i] for p in P) / n for i in range(3)]
    cq = [sum(q[i] for q in Q) / n for i in range(3)]
    S = [[0.0] * 3 for _ in range(3)]
    sp, sq = 0.0, 0.0
    for p, q in zip(P, Q):
        a, b = sub(p, cp), sub(q, cq)
        sp += dot(a, a)
        sq += dot(b, b)
        for i in range(3):
            for j in range(3):
                S[i][j] += a[i] * b[j]
    (xx, xy, xz), (yx, yy, yz), (zx, zy, zz) = S
    N = [[xx + yy + zz, yz - zy, zx - xz, xy - yx],
         [yz - zy, xx - yy - zz, xy + yx, zx + xz],
         [zx - xz, xy + yx, -xx + yy - zz, yz + zy],
         [xy - yx, zx + xz, yz + zy, -xx - yy + zz]]
    vals, vecs = jacobi_n(N)
    q = vecs[max(range(4), key=lambda i: vals[i])]
    w, x, y, z = (c / math.sqrt(sum(e * e for e in q)) for c in q)
    R = [[w * w + x * x - y * y - z * z, 2 * (x * y - w * z), 2 * (x * z + w * y)],
         [2 * (x * y + w * z), w * w - x * x + y * y - z * z, 2 * (y * z - w * x)],
         [2 * (x * z - w * y), 2 * (y * z + w * x), w * w - x * x - y * y + z * z]]
    # the scale that minimises the squared residual with R fixed
    num = sum(dot(sub(q, cq), L.matvec(R, sub(p, cp))) for p, q in zip(P, Q))
    s = num / sp
    t = sub(cq, scale(L.matvec(R, cp), s))
    return s, R, t


def apply_sim(T, x):
    s, R, t = T
    return add(scale(L.matvec(R, x), s), t)


def register(src, dst, iters=80):
    """Similarity ICP of the vertices of `src` onto the vertices of `dst` (nearest neighbours), from
    each of the four proper alignments of the principal axes. Returns (rms mm, transform, all rms)."""
    grid = L.Grid(dst["V"], 5.0)
    tried = []
    a_src, a_dst = src["axes"], dst["axes"]
    step = max(1, len(src["V"]) // 1500)
    pts = src["V"][::step]
    for s1, s2 in ((1, 1), (1, -1), (-1, 1), (-1, -1)):
        A = [a_src[0], a_src[1], cross(a_src[0], a_src[1])]
        b0, b1 = scale(a_dst[0], s1), scale(a_dst[1], s2)
        B = [b0, b1, cross(b0, b1)]
        R = L.matmul(L.transpose(B), A)  # takes the rows of A onto the rows of B
        s0 = (dst["vol"] / src["vol"]) ** (1.0 / 3.0)
        T = (s0, R, sub(dst["c"], scale(L.matvec(R, src["c"]), s0)))
        rms = None
        for _ in range(iters):
            P, Q = [], []
            for v in pts:
                x = apply_sim(T, v)
                d, i = grid.nearest(x, 5.0)
                if i is None:
                    continue
                P.append(v)
                Q.append(dst["V"][i])
            T = similarity(P, Q)
            new = math.sqrt(sum(norm(sub(apply_sim(T, p), q)) ** 2 for p, q in zip(P, Q)) / len(P))
            done = rms is not None and abs(rms - new) < 1e-6
            rms = new
            if done:
                break
        tried.append((rms, T))
    tried.sort(key=lambda r: r[0])
    return tried[0][0], tried[0][1], [round(r[0], 2) for r in tried]


def with_axes(B):
    axes, ext, vol, c = H.principal(B["V"], B["F"])
    B = dict(B)
    B["axes"], B["vol"], B["c"] = axes, vol, c
    return B


def ct_crisco(p):
    """crisco2015's axes laid on participant p's CT trapezium as digit_joints.py's thumb_row lays them
    (same functions and frame rules, in the CT's own radius frame)."""
    th = C.thumb(L.COMMITTED, p)
    st = C.saddle(th["tz_patch"])
    (ka, da), (kb, db) = st["k"]
    origin = st["c"]
    yc = unit(scale(st["n"], -1.0))
    zc = unit(C.perp(db, yc))
    xc = cross(yc, zc)
    if dot(xc, C.Y) < 0:
        xc, zc = scale(xc, -1.0), scale(zc, -1.0)

    def to_world(v):
        return add(add(scale(xc, v[0]), scale(yc, v[1])), scale(zc, v[2]))

    fe_u, fe_p = to_world(CRISCO["fe_dir"]), add(origin, to_world(CRISCO["fe_point"]))
    aa_u, aa_p = to_world(CRISCO["aa_dir"]), add(origin, to_world(CRISCO["aa_point"]))
    tip = th["mcp"]["centre"]

    def oriented(d, pt, want):
        return d if dot(cross(d, sub(tip, pt)), want) >= 0 else scale(d, -1.0)

    fe_u, aa_u = oriented(fe_u, fe_p, xc), oriented(aa_u, aa_p, zc)
    return {"tz": th["tz"], "mc1": th["mc1"], "x": xc, "y": yc, "z": zc, "origin": origin,
            "fe": (fe_p, fe_u), "aa": (aa_p, aa_u)}


def map_line(T, line):
    p, u = line
    return apply_sim(T, p), unit(L.matvec(T[1], u))


def segments(arm):
    """Each path's segment across the CMC's axial rotation: (its point on the link before the rotation,
    its next point) in mm, at the atlas posture."""
    out = {}
    entries = [e["muscle"] for e in arm["hand"]["muscles"]] + list(arm["hand"]["tendons"])
    for m in entries:
        pts = m["points"]
        for k in range(len(pts) - 1):
            if pts[k]["body"] == "thumb_cmc_abducted" and pts[k + 1]["body"] != "thumb_cmc_abducted":
                out[m["name"]] = ([1e3 * x for x in pts[k]["at"]], [1e3 * x for x in pts[k + 1]["at"]])
    return out


# The thenar muscles' and FPL's actions at the CMC as smutz1998 measured them (valerocuevas2003
# Table 1; flexion +, abduction +): the sign each lever should have ("~" where the mean is near 0).
ACTION = {
    "abductor_pollicis_brevis": (+1, +1),
    "opponens_pollicis": (+1, +1),
    "flexor_pollicis_brevis_superficial": (+1, +1),
    "flexor_pollicis_brevis_deep": (+1, +1),
    "adductor_pollicis_oblique": (+1, -1),
    "adductor_pollicis_transverse": (+1, -1),
    "flexor_pollicis_longus": (+1, 0),
}


def in_frame(F, v, point=True):
    o, x, y, z = F
    w = sub(v, o) if point else v
    return [dot(w, x), dot(w, y), dot(w, z)]


def crisco_terms(F, line, which):
    """A line in crisco2015's own terms in the trapezial frame F: azimuth and elevation (deg, signed as
    the paper reports them) and where it pierces the plane the paper gives (mm)."""
    p, u = in_frame(F, line[0]), in_frame(F, line[1], point=False)
    ref = CRISCO["fe_dir"] if which == "fe" else CRISCO["aa_dir"]
    if dot(u, ref) < 0:
        u = scale(u, -1.0)
    if which == "fe":
        # 63 deg radial of dorsal (-x towards +z), elevated 21 deg proximally (+y); pierces X-Y at x, y
        az, el = math.degrees(math.atan2(u[2], -u[0])), math.degrees(math.asin(u[1]))
        t = -p[2] / u[2]
        at = [p[0] + t * u[0], p[1] + t * u[1]]
    else:
        # 4 deg ulnar of volar (+x towards -z), elevated 25 deg distally (-y); pierces Y-Z at y, z
        az, el = math.degrees(math.atan2(-u[2], u[0])), math.degrees(math.asin(-u[1]))
        t = -p[0] / u[0]
        at = [p[1] + t * u[1], p[2] + t * u[2]]
    return az, el, at


def sex_weights(participants):
    """Each hand's weight in a mean, the sexes weighted equally whatever their n (the owner's rule of
    2026-11-29): 1 / (2 n_sex) each, or 1 / n when only one sex is present."""
    sexes = [H.PARTICIPANTS[p]["sex"] for p in participants]
    if len(set(sexes)) == 1:
        return [1.0 / len(sexes)] * len(sexes)
    return [1.0 / (len(set(sexes)) * sexes.count(x)) for x in sexes]


def weighted(vectors, w):
    return [sum(wi * v[i] for wi, v in zip(w, vectors)) for i in range(3)]


def mean_line(lines, near, w=None):
    w = w or [1.0 / len(lines)] * len(lines)
    u0 = lines[0][1]
    us = [u if dot(u, u0) >= 0 else scale(u, -1.0) for _, u in lines]
    u = unit(weighted(us, w))
    feet = [add(p, scale(v, dot(sub(near, p), v))) for p, v in lines]
    return weighted(feet, w), u


def model_at_zero(arm):
    """The model's CMC axes at the CMC's zero (h2h_cmc_levers.at_zero: every joint turned from its
    reference angle, proximal first), in mm."""
    sys.path.insert(0, os.path.join(HERE, "..", "h2h"))
    import h2h_cmc_levers as Z
    joints, _ = Z.at_zero(arm)
    return {k: ([1e3 * x for x in c], u) for k, (c, u) in joints.items()}


TABLE = os.path.join(ROOT, "models", "ct", "andreassen2026", "thumb_cmc_on_atlas_trapezium.json")


def r4(v):
    return [round(x, 4) for x in v]


def table():
    """crisco2015's trapezial frame and axes, laid on each CT trapezium as digit_joints.py lays them and
    carried onto the atlas trapezium (FJ3388) by a similarity registration of the CT bone onto the
    atlas bone, in the atlas file's own coordinates (atlas axes, mm, before the carpal seat); and the
    mean of the three hands, the model's default (the owner's data policy)."""
    V, F = load_obj(os.path.join(MESHES, TRAPEZIUM + ".obj"))
    atlas_tz = with_axes({"V": V, "F": F})
    per, rows = {}, []
    for p in "123":
        ct = ct_crisco(p)
        rms, T, all_rms = register(with_axes({"V": ct["tz"]["V"], "F": ct["tz"]["F"]}), atlas_tz)
        R = T[1]
        row = {
            "origin": apply_sim(T, ct["origin"]),
            "x": unit(L.matvec(R, ct["x"])), "y": unit(L.matvec(R, ct["y"])), "z": unit(L.matvec(R, ct["z"])),
            "fe": map_line(T, ct["fe"]), "aa": map_line(T, ct["aa"]),
        }
        rows.append(row)
        per[p] = {
            "sex": H.PARTICIPANTS[p]["sex"], "age_y": H.PARTICIPANTS[p]["age"], "side": "right",
            "registration_rms_mm": round(rms, 3), "scale": round(T[0], 4), "rms_of_the_four_starts": all_rms,
            "trapezium_origin": r4(row["origin"]), "trapezium_x_axis": r4(row["x"]),
            "trapezium_y_axis": r4(row["y"]), "trapezium_z_axis": r4(row["z"]),
            "fe_point": r4(row["fe"][0]), "fe_axis": r4(row["fe"][1]),
            "aa_point_at_neutral": r4(row["aa"][0]), "aa_axis_at_neutral": r4(row["aa"][1]),
        }
    w = sex_weights("123")
    origin = weighted([r["origin"] for r in rows], w)
    y = unit(weighted([r["y"] for r in rows], w))
    z = unit(C.perp(weighted([r["z"] for r in rows], w), y))
    x = cross(y, z)
    fe = mean_line([r["fe"] for r in rows], origin, w)
    aa = mean_line([r["aa"] for r in rows], origin, w)
    mean = {
        "trapezium_origin": r4(origin), "trapezium_x_axis": r4(x), "trapezium_y_axis": r4(y),
        "trapezium_z_axis": r4(z), "fe_point": r4(fe[0]), "fe_axis": r4(fe[1]),
        "aa_point_at_neutral": r4(aa[0]), "aa_axis_at_neutral": r4(aa[1]),
    }
    return {
        "schema_version": "1.0",
        "generated_by": "tools/research/h2i/h2i_cmc_axes.py --write",
        "report": "docs/plans/accurate-arm-baseline/reports/hand-h2i.md",
        "source_id": "crisco2015 (axes), halilaj2013 (frame), andreassen2026data (CT trapezia), BodyParts3D (atlas)",
        "licence": "Derived: crisco2015's published mean axes laid on the CT trapezia of andreassen2026data (CC BY 4.0: "
                   "Andreassen TE, Trentadue TP, Thoreson AR, An KN, Kakar S, Zhao KD. Rapid Personalized "
                   "Computational Modeling of the Wrist - Data. Zenodo, 2026, DOI 10.5281/zenodo.18166549) and "
                   "carried onto the BodyParts3D release 4.0 trapezium FJ3388 (CC BY 4.0).",
        "units": "mm; atlas axes (x to the subject's left, y back, z up), the trapezium file's own coordinates "
                 "before the carpal seat; the builder applies the trapezium's seat and the world transform",
        "method": "crisco2015's frame and axes laid on each CT trapezium exactly as tools/research/hand2/"
                  "digit_joints.py lays them (R22c's quadric saddle on the facing patch; halilaj2013's frame), then "
                  "a least-squares similarity (rotation, translation, uniform scale) of the CT trapezium's vertices "
                  "onto the atlas trapezium's (nearest neighbours, iterated from each of the four proper "
                  "alignments of the principal axes, the best kept). The AA axis is crisco2015's line in the "
                  "trapezial frame, where it lies with the first metacarpal at the CMC's neutral.",
        "default": "mean of the three hands (n = 3: 2 F, 1 M, 29-39 y), the sexes weighted equally (the owner's "
                   "rule of 2026-11-29: P2 0.5, P1 and P3 0.25 each): the frame's mean axes (y first, z made square "
                   "to it, x = y z), each axis the mean line (mean direction, through the mean of each line's "
                   "point nearest the mean origin)",
        "weights": {p: wi for p, wi in zip("123", sex_weights("123"))},
        "mean": mean,
        "per_participant": per,
    }


def main(argv):
    if argv and argv[0] == "--contact":
        return contact(argv[1:])
    if "--write" in argv or "--check" in argv:
        text = json.dumps(table(), indent=1) + "\n"
        if "--write" in argv:
            with open(TABLE, "w") as fh:
                fh.write(text)
            print(f"wrote {TABLE}")
            return 0
        with open(TABLE) as fh:
            same = fh.read() == text
        print("thumb_cmc_on_atlas_trapezium.json matches" if same else "the table DIFFERS; rerun with --write")
        return 0 if same else 1
    arm_path = argv[0] if argv else os.path.join(ROOT, "models", "arm", "arm.json")
    with open(arm_path) as fh:
        arm = json.load(fh)
    bodies = {b["name"]: b for b in arm["hand"]["bodies"]}

    def joint(body):
        b = bodies[body]
        return [1e3 * x for x in b["joint_centre"]], unit(b["joints"][0]["axis"])

    m_fe, m_aa, m_rot = joint("thumb_cmc"), joint("thumb_cmc_abducted"), joint("thumb_metacarpal")
    zero = model_at_zero(arm)
    m_aa0 = zero["thumb_cmc_abduction"]
    placements = seat()
    tz = with_axes(bone(TRAPEZIUM, placements))
    tz_drawn = with_axes(bone(TRAPEZIUM, placements, seated=False))
    mc1 = with_axes(bone(FIRST, placements))
    print(f"first metacarpal centroid vs arm.json's rotation centre: {norm(sub(mc1['c'], m_rot[0])):.2f} mm")
    gap = min(nearest_vertex(v, mc1) for v in tz["V"])
    gap_drawn = min(nearest_vertex(v, mc1) for v in tz_drawn["V"])
    print(f"trapezium to first metacarpal, least vertex gap: seated {gap:.2f} mm, as drawn {gap_drawn:.2f} mm; "
          f"the seat moves the trapezium's centroid {norm(sub(tz['c'], tz_drawn['c'])):.2f} mm")

    print("\n== 1. The model's axes on the atlas bones (atlas posture; crisco2015 and hollister1992: FE in the "
          "trapezium, AA in the metacarpal)")
    for name, (p, u), B in (("FE in the trapezium (seated)", m_fe, tz), ("FE in the trapezium (drawn)", m_fe, tz_drawn),
                            ("FE in the first metacarpal", m_fe, mc1), ("AA in the first metacarpal", m_aa, mc1)):
        ins, best, dc = line_through(p, u, B)
        print(f"{name:30s} inside {ins:5.2f} mm; least distance to the surface {best:+6.2f} mm (negative: inside)")

    print("\n== 2. crisco2015's frame carried from each CT trapezium onto the seated atlas trapezium "
          "(similarity ICP, best of four starts)")
    print("   crisco2015: FE azimuth 63 (13), elevation 21 (13) deg, pierces X-Y at x -2.1 (1.6), y 3.1 (1.9) mm; "
          "AA azimuth 4 (11), elevation 25 (14) deg, pierces Y-Z at y -9.2 (2.0), z -0.6 (1.5) mm")
    per = []
    for p in "123":
        ct = ct_crisco(p)
        ct_tz = with_axes({"V": ct["tz"]["V"], "F": ct["tz"]["F"]})
        rms, T, all_rms = register(ct_tz, tz)
        R = T[1]
        F = (apply_sim(T, ct["origin"]), unit(L.matvec(R, ct["x"])), unit(L.matvec(R, ct["y"])),
             unit(L.matvec(R, ct["z"])))
        fe, aa = map_line(T, ct["fe"]), map_line(T, ct["aa"])
        per.append((F, fe, aa, T))
        mf = crisco_terms(F, m_fe, "fe")
        ma = crisco_terms(F, m_aa0, "aa")
        print(f"[P{p}] fit rms {rms:.2f} mm, scale {T[0]:.3f} (the four starts: {all_rms})")
        print(f"    the model's FE axis in this frame: azimuth {mf[0]:6.1f}, elevation {mf[1]:6.1f} deg; "
              f"pierces X-Y at x {mf[2][0]:+6.2f}, y {mf[2][1]:+6.2f} mm")
        print(f"    the model's AA axis at the CMC's zero:  azimuth {ma[0]:6.1f}, elevation {ma[1]:6.1f} deg; "
              f"pierces Y-Z at y {ma[2][0]:+6.2f}, z {ma[2][1]:+6.2f} mm")
        print(f"    carried FE: {H.angle_deg(fe[1], m_fe[1]):5.1f} deg and {line_gap(*fe, *m_fe, F[0]):5.2f} mm "
              f"from the model's; carried AA (at the neutral): {H.angle_deg(aa[1], m_aa0[1]):5.1f} deg and "
              f"{line_gap(*aa, *m_aa0, F[0]):5.2f} mm from the model's at zero")
        ins_fe, best_fe, _ = line_through(*fe, tz)
        print(f"    carried FE inside the trapezium {ins_fe:5.2f} mm (least {best_fe:+.2f})")
    # the spread of the three carried frames, against the model's offset
    for i, j in ((0, 1), (0, 2), (1, 2)):
        a, b = per[i], per[j]
        print(f"    P{i + 1}-P{j + 1}: FE {H.angle_deg(a[1][1], b[1][1]):4.1f} deg, "
              f"{line_gap(*a[1], *b[1], a[0][0]):4.2f} mm; origins {norm(sub(a[0][0], b[0][0])):4.2f} mm")
    w = sex_weights("123")
    origin = weighted([f[0][0] for f in per], w)
    fe_mean = mean_line([f[1] for f in per], origin, w)
    aa_mean = mean_line([f[2] for f in per], origin, w)
    print(f"  mean of the three (the sexes weighted equally): FE {H.angle_deg(fe_mean[1], m_fe[1]):.1f} deg and "
          f"{line_gap(*fe_mean, *m_fe, origin):.2f} mm from the model's; AA at the neutral "
          f"{H.angle_deg(aa_mean[1], m_aa0[1]):.1f} deg and {line_gap(*aa_mean, *m_aa0, origin):.2f} mm")
    ins_fe, best_fe, _ = line_through(*fe_mean, tz)
    ins_m, best_m, _ = line_through(*fe_mean, mc1)
    print(f"  mean FE inside the trapezium {ins_fe:.2f} mm (least {best_fe:+.2f}); inside the atlas-posed "
          f"metacarpal {ins_m:.2f} mm")
    # where the model's FE axis lies from the mean carried one, in the hand's terms (mm, world)
    foot_model = add(m_fe[0], scale(m_fe[1], dot(sub(origin, m_fe[0]), m_fe[1])))
    foot_mean = add(fe_mean[0], scale(fe_mean[1], dot(sub(origin, fe_mean[0]), fe_mean[1])))
    off = sub(foot_model, foot_mean)
    Fm = per[0][0]
    print(f"  the model's FE axis lies {norm(off):.2f} mm from the carried one, in the trapezial frame "
          f"(volar, proximal, radial) {[round(v, 2) for v in in_frame((origin, Fm[1], Fm[2], Fm[3]), foot_model)]} "
          f"against {[round(v, 2) for v in in_frame((origin, Fm[1], Fm[2], Fm[3]), foot_mean)]} mm")

    print("\n== 3. Levers about the CMC axes at the atlas posture (mm, FE/AA; sign by anatomy, smutz1998)")
    print("   'laid line': the measured line across the axial rotation as arm.json lays it (its proximal point is the")
    print("   donor's origin seen from the donor's first metacarpal); 'own line': the model's own origin on the hand")
    print("   (the same donor's origin mapped by the hand's bones) to the same point on the metacarpal")
    seg = segments(arm)
    first = {e["muscle"]["name"]: [1e3 * x for x in e["muscle"]["points"][0]["at"]] for e in arm["hand"]["muscles"]}
    first.update({t["name"]: [1e3 * x for x in t["points"][0]["at"]] for t in arm["hand"]["tendons"]})
    print(f"{'muscle':36s} {'laid, model':>14s} {'own, model':>14s} {'own, carried':>14s}  expected  "
          f"angle laid-own (deg)")
    for name, (sf, sa) in ACTION.items():
        a, b = seg[name]
        o = first[name]
        cells = [f"{lever(*m_fe, a, b):+.1f}/{lever(*m_aa, a, b):+.1f}",
                 f"{lever(*m_fe, o, b):+.1f}/{lever(*m_aa, o, b):+.1f}"]
        # the carried AA axis is at the neutral; carry it to the atlas posture by the model's FE turn
        ref = bodies["thumb_cmc"]["joints"][0]["reference_angle"]
        aa_p, aa_u = aa_mean
        # (judgement: by the model's own FE reference angle, about the carried FE axis)
        aa_atlas = (add(fe_mean[0], rotate(sub(aa_p, fe_mean[0]), fe_mean[1], ref)), rotate(aa_u, fe_mean[1], ref))
        cells.append(f"{lever(*fe_mean, o, b):+.1f}/{lever(*aa_atlas, o, b):+.1f}")
        sign = {1: "+", -1: "-", 0: "~"}
        print(f"{name:36s} " + " ".join(f"{c:>14s}" for c in cells) + f"   {sign[sf]}/{sign[sa]}      "
              f"{H.angle_deg(sub(a, b), sub(o, b)):5.1f}")

    # Where the two proximal points lie about the first metacarpal's long axis, in its own frame (x the
    # thumb MCP's flexion axis made square to the long axis, z = x cross y, the thumb's volar side;
    # azimuth from x towards z), at the atlas posture.
    print("\n   the origin about the metacarpal's long axis (azimuth from the MCP flexion axis towards the "
          "thumb's volar side, deg)")
    mcp = [1e3 * v for v in bodies["thumb_proximal"]["joint_centre"]]
    long = unit(sub(mcp, mc1["c"]))
    mcp_ax = unit(bodies["thumb_proximal"]["joints"][0]["axis"])
    x = unit(sub(mcp_ax, scale(long, dot(mcp_ax, long))))
    z = cross(x, long)
    for name in ACTION:
        a, o = seg[name][0], first[name]
        az = [math.degrees(math.atan2(dot(sub(p, mc1["c"]), z), dot(sub(p, mc1["c"]), x))) for p in (a, o)]
        print(f"   {name:36s} laid {az[0]:7.1f}, own {az[1]:7.1f}, turned {az[0] - az[1]:+6.1f}")


CHAIN3 = ["thumb_cmc", "thumb_cmc_abducted", "thumb_metacarpal"]


def posed(arm, V, angles):
    """Vertices on the first metacarpal with the CMC's three coordinates at `angles` (rad; None: the
    atlas posture), each joint turned from its reference angle, proximal first, as
    h2h_cmc_levers.at_zero turns them."""
    bodies = {b["name"]: b for b in arm["hand"]["bodies"]}
    joints = []
    for name in CHAIN3:
        j = bodies[name]["joints"][0]
        joints.append([[1e3 * x for x in bodies[name]["joint_centre"]], unit(j["axis"]), j["reference_angle"]])
    V = [list(v) for v in V]
    for k in range(len(joints)):
        c, a, ref = joints[k]
        angle = (angles[k] - ref) if angles is not None else 0.0
        for later in joints[k + 1:]:
            later[0] = add(c, rotate(sub(later[0], c), a, angle))
            later[1] = rotate(later[1], a, angle)
        V = [add(c, rotate(sub(v, c), a, angle)) for v in V]
    return V


def contact(paths):
    """How the atlas first metacarpal's base meets the seated atlas trapezium as the CMC turns about
    each arm.json's axes: its vertices within 20 mm of the trapezium's centroid that lie inside it,
    the deepest of them, and the least gap."""
    placements = seat()
    tz = bone(TRAPEZIUM, placements)
    mc1 = bone(FIRST, placements)
    base = [v for v in mc1["V"] if norm(sub(v, tz["c"])) < 20.0]
    for path in paths:
        with open(path) as fh:
            arm = json.load(fh)
        print(path)
        for label, ang in (("atlas posture", None), ("CMC zero", (0.0, 0.0, 0.0)),
                           ("flexion +30", (0.5236, 0.0, 0.0)), ("flexion -30", (-0.5236, 0.0, 0.0)),
                           ("abduction +30", (0.0, 0.5236, 0.0)), ("abduction -30", (0.0, -0.5236, 0.0))):
            V = posed(arm, base, ang)
            ins = [v for v in V if inside(v, tz)]
            depth = max((nearest_vertex(v, tz) for v in ins), default=0.0)
            gap = min(nearest_vertex(v, tz) for v in V)
            print(f"  {label:14s} base vertices inside the trapezium {len(ins):3d} of {len(base)}, deepest "
                  f"{depth:5.2f} mm; least gap {gap:5.2f} mm")
    return 0


def rotate(v, axis, angle):
    k = unit(axis)
    c, s = math.cos(angle), math.sin(angle)
    return add(add(scale(v, c), scale(cross(k, v), s)), scale(k, dot(k, v) * (1 - c)))


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
