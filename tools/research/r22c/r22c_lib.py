"""Shared helpers for R22c (hand stage H2): the digit bones of Andreassen 2026 (standard library only).

Reads the smoothed CT meshes through tools/research/r19a/r19a_lib.py, which checks every file's sha256
against r19a_inputs.py. The digit bones (metacarpals Mc1-5, proximal phalanges Fp1-5, middle phalanges
Sp2-5, distal phalanges Tp1-5) are not in the committed copy; fetch them once with
    python3 -I tools/research/r19a/r19a_fetch.py local/research-data/andreassen2026
and pass that directory to the R22c scripts.

Frames. Every static mesh is in the radius coordinate system of its participant (+x ulnar, +y volar,
+z distal; r19a_lib docstring). Per bone this module builds an anatomical frame:
    long axis  L : the principal axis of least inertia, pointed distal (from base to head)
    volar      V : the participant's +y made perpendicular to L, then corrected per digit (see bone_frame)
    lateral    U = V x L  (for a right hand: towards the radial side when L is distal and V volar ... checked
                 in the scripts, not assumed)
"""
import math
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "r19a"))
sys.path.insert(0, os.path.join(HERE, "..", "r14"))
import r19a_lib as L  # noqa: E402
import linalg  # noqa: E402

PARTICIPANTS = L.PARTICIPANTS
DIGIT_BONES = {
    1: ["Mc1", "Fp1", "Tp1"],
    2: ["Mc2", "Fp2", "Sp2", "Tp2"],
    3: ["Mc3", "Fp3", "Sp3", "Tp3"],
    4: ["Mc4", "Fp4", "Sp4", "Tp4"],
    5: ["Mc5", "Fp5", "Sp5", "Tp5"],
}

sub, add, scale, dot, cross, norm, unit = L.sub, L.add, L.scale, L.dot, L.cross, L.norm, L.unit
mean, sd = L.mean, L.sd

_cache = {}


def mesh(data_dir, p, bone):
    key = (p, bone)
    if key not in _cache:
        V, F = L.load_stl(data_dir, p, bone)
        _cache[key] = (V, F, vertex_normals(V, F))
    return _cache[key]


def vertex_normals(V, F):
    n = [[0.0, 0.0, 0.0] for _ in V]
    for a, b, c in F:
        f = cross(sub(V[b], V[a]), sub(V[c], V[a]))  # area-weighted, outward for a closed CCW mesh
        for i in (a, b, c):
            n[i][0] += f[0]
            n[i][1] += f[1]
            n[i][2] += f[2]
    return [unit(x) if norm(x) > 0 else [0.0, 0.0, 0.0] for x in n]


def principal(V, F):
    axes, ext, vol, c = L.inertia_axes(V, F)
    return axes, ext, vol, c


# ------------------------------------------------------------------ fits
def fit_sphere(P):
    """Algebraic least-squares sphere: |x|^2 = 2 c.x + k. Returns (centre, radius, rms residual)."""
    rows = [[2 * x[0], 2 * x[1], 2 * x[2], 1.0] for x in P]
    y = [dot(x, x) for x in P]
    s = linalg.lstsq(rows, y)
    c = s[:3]
    r = math.sqrt(s[3] + dot(c, c))
    res = [norm(sub(x, c)) - r for x in P]
    return c, r, math.sqrt(sum(e * e for e in res) / len(res))


def fit_circle_2d(P):
    rows = [[2 * x[0], 2 * x[1], 1.0] for x in P]
    y = [x[0] * x[0] + x[1] * x[1] for x in P]
    s = linalg.lstsq(rows, y)
    c = s[:2]
    r = math.sqrt(s[2] + c[0] * c[0] + c[1] * c[1])
    res = [math.hypot(x[0] - c[0], x[1] - c[1]) - r for x in P]
    return c, r, math.sqrt(sum(e * e for e in res) / len(res))


def _perp_basis(n):
    a = [1.0, 0.0, 0.0] if abs(n[0]) < 0.9 else [0.0, 1.0, 0.0]
    e1 = unit(cross(n, a))
    e2 = cross(n, e1)
    return e1, e2


def cylinder_residuals(P, axis, point):
    """Distances of P from the line (point, axis), less their mean; and that mean (the radius)."""
    d = []
    for x in P:
        w = sub(x, point)
        d.append(norm(sub(w, scale(axis, dot(w, axis)))))
    r = mean(d)
    return [e - r for e in d], r


def fit_cylinder(P, axis0, point0, iters=40):
    """Least-squares cylinder (Gauss-Newton on 4 parameters: two tilts of the axis, two shifts of its point).

    Returns (axis, point nearest the centroid of P, radius, rms residual)."""
    c0 = [mean([x[i] for x in P]) for i in range(3)]
    axis = unit(axis0)
    w = sub(point0, c0)
    point = sub(point0, scale(axis, dot(w, axis)))

    def params_to(axis_b, point_b, q):
        e1, e2 = _perp_basis(axis_b)
        a = unit(add(axis_b, add(scale(e1, q[0]), scale(e2, q[1]))))
        p = add(point_b, add(scale(e1, q[2]), scale(e2, q[3])))
        return a, p

    rms_prev = None
    for _ in range(iters):
        res0, _ = cylinder_residuals(P, axis, point)
        J = [[0.0] * 4 for _ in P]
        h = 1e-6
        for k in range(4):
            q = [0.0] * 4
            q[k] = h
            a, p = params_to(axis, point, q)
            r1, _ = cylinder_residuals(P, a, p)
            for i in range(len(P)):
                J[i][k] = (r1[i] - res0[i]) / h
        step = linalg.lstsq(J, [-e for e in res0])
        axis, point = params_to(axis, point, step)
        rms = math.sqrt(sum(e * e for e in res0) / len(res0))
        if rms_prev is not None and abs(rms_prev - rms) < 1e-9:
            break
        rms_prev = rms
    res, r = cylinder_residuals(P, axis, point)
    w = sub(c0, point)
    point = add(point, scale(axis, dot(w, axis)))
    return axis, point, r, math.sqrt(sum(e * e for e in res) / len(res))


def fit_quadric_patch(P, n0):
    """Fit z = a x^2 + b x y + c y^2 + d x + e y + f in a frame whose z is n0. Returns principal curvatures
    (k1 <= k2, 1/mm; positive = surface curving away from +n0, i.e. convex towards +n0... see caller) with
    their directions in 3-D, and the rms residual."""
    c0 = [mean([x[i] for x in P]) for i in range(3)]
    e1, e2 = _perp_basis(n0)
    rows, z = [], []
    for x in P:
        w = sub(x, c0)
        u, v, h = dot(w, e1), dot(w, e2), dot(w, n0)
        rows.append([u * u, u * v, v * v, u, v, 1.0])
        z.append(h)
    s = linalg.lstsq(rows, z)
    a, b, c = s[0], s[1], s[2]
    # Hessian [[2a, b], [b, 2c]]; principal curvatures (small-slope approximation)
    tr, det = 2 * a + 2 * c, 4 * a * c - b * b
    disc = math.sqrt(max(0.0, tr * tr / 4 - det))
    k1, k2 = tr / 2 - disc, tr / 2 + disc
    ang = 0.5 * math.atan2(2 * b, 2 * a - 2 * c)
    d_a = add(scale(e1, math.cos(ang)), scale(e2, math.sin(ang)))  # direction of curvature 2a.. (the larger
    d_b = add(scale(e1, -math.sin(ang)), scale(e2, math.cos(ang)))
    # which direction carries which curvature: evaluate the Hessian along each
    def curv(d):
        u, v = dot(d, e1), dot(d, e2)
        return 2 * a * u * u + 2 * b * u * v + 2 * c * v * v
    dirs = sorted([(curv(d_a), d_a), (curv(d_b), d_b)], key=lambda t: t[0])
    res = [zi - sum(r * q for r, q in zip(row, s)) for row, zi in zip(rows, z)]
    rms = math.sqrt(sum(e * e for e in res) / len(res))
    return (dirs[0][0], dirs[0][1]), (dirs[1][0], dirs[1][1]), rms, c0


def angle_deg(a, b):
    return math.degrees(math.acos(max(-1.0, min(1.0, dot(unit(a), unit(b))))))


def signed_angle(a, b, n):
    """Angle from a to b about n (degrees), both projected on the plane normal to n."""
    a = sub(a, scale(n, dot(a, n)))
    b = sub(b, scale(n, dot(b, n)))
    return math.degrees(math.atan2(dot(cross(a, b), n), dot(a, b)))
