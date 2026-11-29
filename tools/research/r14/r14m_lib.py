"""Small standard-library helpers shared by the R14m scripts (vectors, 3x3 matrices, least squares,
interpolation, Levenberg-Marquardt, atlas mesh reading). No numpy.

The functions mirror the numpy calls of the scratch scripts that produced report R14m
(np.linalg.lstsq, np.polyfit, np.interp, np.std), so the printed numbers agree to the digits shown.
"""
import json
import math
import os

# ---------- vectors and 3x3 matrices (matrices are lists of rows) ----------


def add(a, b):
    return [x + y for x, y in zip(a, b)]


def sub(a, b):
    return [x - y for x, y in zip(a, b)]


def scale(a, s):
    return [x * s for x in a]


def dot(a, b):
    return sum(x * y for x, y in zip(a, b))


def cross(a, b):
    return [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]


def norm(a):
    return math.sqrt(dot(a, a))


def unit(a):
    n = norm(a)
    return [x / n for x in a]


def mid(a, b):
    return [(x + y) / 2 for x, y in zip(a, b)]


def matvec(M, v):
    return [dot(r, v) for r in M]


def transpose(M):
    return [list(c) for c in zip(*M)]


def matmul(A, B):
    Bt = transpose(B)
    return [[dot(r, c) for c in Bt] for r in A]


def col(M, j):
    return [r[j] for r in M]


def angle_deg(a, b):
    c = dot(a, b) / (norm(a) * norm(b))
    return math.degrees(math.acos(max(-1.0, min(1.0, c))))


def rotvec(w):
    """Rotation matrix of a rotation vector (Rodrigues)."""
    th = norm(w)
    if th < 1e-12:
        return [[1.0, 0, 0], [0, 1.0, 0], [0, 0, 1.0]]
    k = [x / th for x in w]
    K = [[0, -k[2], k[1]], [k[2], 0, -k[0]], [-k[1], k[0], 0]]
    KK = matmul(K, K)
    s, c = math.sin(th), 1 - math.cos(th)
    return [[(1.0 if i == j else 0.0) + s * K[i][j] + c * KK[i][j] for j in range(3)] for i in range(3)]


def quat_to_matrix(w, x, y, z):
    return [[1 - 2 * (y * y + z * z), 2 * (x * y - z * w), 2 * (x * z + y * w)],
            [2 * (x * y + z * w), 1 - 2 * (x * x + z * z), 2 * (y * z - x * w)],
            [2 * (x * z - y * w), 2 * (y * z + x * w), 1 - 2 * (x * x + y * y)]]


# ---------- dense linear algebra ----------


def solve(A, b):
    """Solve A x = b by Gaussian elimination with partial pivoting."""
    n = len(A)
    M = [list(map(float, A[i])) + [float(b[i])] for i in range(n)]
    for c in range(n):
        p = max(range(c, n), key=lambda r: abs(M[r][c]))
        M[c], M[p] = M[p], M[c]
        for r in range(c + 1, n):
            f = M[r][c] / M[c][c]
            if f:
                M[r] = [x - f * y for x, y in zip(M[r], M[c])]
    x = [0.0] * n
    for r in range(n - 1, -1, -1):
        x[r] = (M[r][n] - sum(M[r][k] * x[k] for k in range(r + 1, n))) / M[r][r]
    return x


def lstsq(rows, rhs):
    """Least squares by the normal equations; rows is a list of equation rows."""
    k = len(rows[0])
    AtA = [[sum(r[i] * r[j] for r in rows) for j in range(k)] for i in range(k)]
    Atb = [sum(r[i] * y for r, y in zip(rows, rhs)) for i in range(k)]
    return solve(AtA, Atb)


def polyfit(x, y, deg, x_scale=1.0):
    """Coefficients, highest power first (as np.polyfit). x is scaled internally for conditioning."""
    rows = [[(xi / x_scale) ** p for p in range(deg, -1, -1)] for xi in x]
    c = lstsq(rows, y)
    return [ci / x_scale ** p for ci, p in zip(c, range(deg, -1, -1))]


def polyval(c, x):
    v = 0.0
    for ci in c:
        v = v * x + ci
    return v


def interp(x, xp, fp):
    """np.interp for increasing xp."""
    if x <= xp[0]:
        return fp[0]
    if x >= xp[-1]:
        return fp[-1]
    lo, hi = 0, len(xp) - 1
    while hi - lo > 1:
        m = (lo + hi) // 2
        if xp[m] <= x:
            lo = m
        else:
            hi = m
    t = (x - xp[lo]) / (xp[hi] - xp[lo])
    return fp[lo] + t * (fp[hi] - fp[lo])


def mean(v):
    return sum(v) / len(v)


def std(v, ddof=0):
    m = mean(v)
    return math.sqrt(sum((x - m) ** 2 for x in v) / (len(v) - ddof))


def levenberg_marquardt(res, x0, iters=300, stop_lam=1e12):
    """The damped Gauss-Newton loop of the scratch scripts (forward-difference Jacobian, step 1e-6)."""
    x = list(x0)
    lam = 1e-3
    n = len(x)
    for _ in range(iters):
        r0 = res(x)
        cols = []
        for j in range(n):
            e = list(x)
            e[j] += 1e-6
            rj = res(e)
            cols.append([(a - b) / 1e-6 for a, b in zip(rj, r0)])
        A = [[dot(cols[i], cols[j]) for j in range(n)] for i in range(n)]
        g = [dot(cols[i], r0) for i in range(n)]
        s0 = dot(r0, r0)
        ok = False
        dx = [0.0] * n
        while lam < stop_lam:
            Ad = [[A[i][j] + (lam * (A[i][i] + 1e-12) if i == j else 0.0) for j in range(n)] for i in range(n)]
            dx = [-v for v in solve(Ad, g)]
            xt = add(x, dx)
            rt = res(xt)
            if dot(rt, rt) < s0:
                x = xt
                lam /= 3
                ok = True
                break
            lam *= 5
        if not ok or norm(dx) < 1e-10:
            break
    return x


# ---------- atlas meshes ----------

# Atlas axes (x to the subject's left, y posterior, z superior; mm) to the builder's world frame
# (x anterior, y superior, z to the right, which is lateral for the right arm; m).
# crates/arm_builder/src/atlas.rs: to_world_axes = [[0,-1,0],[0,0,1],[-1,0,0]], then mm -> m.
TO_WORLD = [[0, -1, 0], [0, 0, 1], [-1, 0, 0]]


def repo_root():
    return os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", ".."))


def atlas_obj(root, fid):
    """Vertices (world, m; not welded) and triangles of one BodyParts3D 4.0 mesh."""
    path = os.path.join(root, "models/atlas/bodyparts3d/original/release4.0_isa_obj99", fid + ".obj")
    V, F = [], []
    with open(path) as fh:
        for line in fh:
            if line.startswith("v "):
                a = [float(t) for t in line.split()[1:4]]
                V.append([1e-3 * x for x in matvec(TO_WORLD, a)])
            elif line.startswith("f "):
                F.append([int(t.split("/")[0]) - 1 for t in line.split()[1:4]])
    return V, F


def vertex_normals(V, F):
    """Area-weighted vertex normals (sum of the unnormalised face normals), as np.add.at did."""
    N = [[0.0, 0.0, 0.0] for _ in V]
    for f in F:
        a, b, c = (V[i] for i in f)
        fn = cross(sub(b, a), sub(c, a))
        for i in f:
            N[i] = add(N[i], fn)
    return [unit(n) for n in N]


def load_json(root, rel):
    with open(os.path.join(root, rel)) as fh:
        return json.load(fh)
