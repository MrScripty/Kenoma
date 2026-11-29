"""Shared helpers for the R19a carpal-kinematics scripts (standard library only).

Reading (every file is sha256-checked against r19a_inputs.SHA256 before use):
    load_trial(data_dir, participant, motion) -> {bone: [(time_s, R, t), ...]}
    load_stl(data_dir, participant, bone)     -> (vertices, triangles), deduplicated, mm

Frames. The Andreassen 2026 transforms map each bone's static-CT geometry into the radius coordinate system
(RCS, "a modified ISB standard", Coburn 2007) at each 4DCT time point; the radius matrix is the identity.
Read from the geometry (checked in r19a_carpal_kinematics.py): +x points to the ulna, +y volar (the
pisiform), +z distal along the radius. A bone's motion "from the static pose" is therefore its matrix itself.

Angle convention used throughout R19a: a rotation's attitude vector theta*n (degrees) split on the RCS axes:
    flexion  FE  = -theta*n_x  (flexion positive: the distal end moves volar)
    ulnar    RUD = +theta*n_y  (ulnar deviation positive: the distal end moves toward the ulna)
    pronation-type twist PS = +theta*n_z
For rotations under about 50 deg the components differ from Euler angles by a few per cent; the report says so.
"""
import csv
import hashlib
import math
import os
import struct
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(HERE, "..", "r14"))
sys.path.insert(0, os.path.join(HERE, ".."))
from r19a_inputs import SHA256  # noqa: E402
import linalg  # noqa: E402
from local_root import research_data  # noqa: E402

CARPALS = ["Scaphoid", "Lunate", "Triquetrum", "Pisiform", "Trapezium", "Trapezoid", "Capitate", "Hamate"]
PARTICIPANTS = {  # andreassen2026 (full) Table 1 and section 2.1
    "1": {"sex": "F", "age": 39, "motion": "radial-ulnar deviation"},
    "2": {"sex": "M", "age": 38, "motion": "grip"},
    "3": {"sex": "F", "age": 29, "motion": "flexion-extension"},
}


# Participant 3's trapezium and trapezoid files carry each other's names: the file named "Trapezium" lies dorsal
# and next to the capitate (12 mm centroid to centroid) with 1.23 cm^3, the one named "Trapezoid" lies volar-radial
# (21 mm from the capitate) with 1.74 cm^3, the reverse of participants 1 and 2. Each transform stays with its
# file through every frame, so only the names are swapped. R19a reads them under the corrected names.
FILE_NAME = {("3", "Trapezium"): "Trapezoid", ("3", "Trapezoid"): "Trapezium"}


# The dataset's committed record (README, licence, manifest.json with every file's sha256, the derived
# digit_joints_h2.json). Its meshes and transforms are not committed (owner, 2026-11-28: third-party data the
# model's code does not read stays local): they are read from LOCAL, which r19a_fetch.py fills. Scripts pass
# COMMITTED when no data directory is given; _checked then finds the files under LOCAL.
COMMITTED = os.path.abspath(os.path.join(HERE, "..", "..", "..", "models", "ct", "andreassen2026"))
LOCAL = research_data("andreassen2026")


def data_dir_from(args):
    """The data directory named on the command line, or the committed copy."""
    return args[0] if args else COMMITTED


def _checked(data_dir, rel):
    # A download by r19a_fetch.py keeps the files under extracted/; a copy laid out as the manifest lists them
    # under original/. The named directory first, then the git-ignored local download.
    tried = [os.path.join(d, sub, rel) for d in (data_dir, LOCAL) for sub in ("extracted", "original")]
    p = next((c for c in tried if os.path.exists(c)), None)
    if p is None:
        raise SystemExit(f"{rel}: not found (looked in {data_dir} and {LOCAL}). The Andreassen 2026 data are not "
                         f"in git; fetch them once with: python3 -I tools/research/r19a/r19a_fetch.py "
                         f"local/research-data/andreassen2026")
    with open(p, "rb") as fh:
        b = fh.read()
    h = hashlib.sha256(b).hexdigest()
    if SHA256.get(rel) != h:
        raise SystemExit(f"{p}: sha256 {h} is not the one recorded in r19a_inputs.py")
    return b


def load_trial(data_dir, participant, motion):
    d = f"Data/Participant_{participant}_R/Kinematics/{motion}/"
    pre = f"Participant_{participant}_R_{motion}_Transformation_Matrices_"
    out = {}
    for rel in sorted(k for k in SHA256 if k.startswith(d) and k.endswith(".csv")):
        bone = rel[len(d) + len(pre):-4]
        bone = FILE_NAME.get((participant, bone), bone)
        rows = []
        for r in csv.DictReader(_checked(data_dir, rel).decode().splitlines()):
            R = [[float(r[f"T{i}{j}"]) for j in (1, 2, 3)] for i in (1, 2, 3)]
            t = [float(r[f"T{i}4"]) for i in (1, 2, 3)]
            rows.append((float(r["Time"]), R, t))
        out[bone] = rows
    return out


def load_stl(data_dir, participant, bone):
    bone = FILE_NAME.get((participant, bone), bone)
    rel = f"Data/Participant_{participant}_R/Geometries/Smoothed/Participant_{participant}_R_{bone}_Ac_Smooth.stl"
    b = _checked(data_dir, rel)
    n = struct.unpack("<I", b[80:84])[0]
    index, V, F = {}, [], []
    for i in range(n):
        o = 84 + 50 * i + 12
        tri = []
        for k in range(3):
            v = struct.unpack("<3f", b[o + 12 * k:o + 12 * k + 12])
            key = tuple(round(x, 5) for x in v)
            if key not in index:
                index[key] = len(V)
                V.append(tuple(float(x) for x in v))
            tri.append(index[key])
        F.append(tuple(tri))
    return V, F


# ------------------------------------------------------------------ vectors and rotations
def sub(a, b):
    return [a[0] - b[0], a[1] - b[1], a[2] - b[2]]


def add(a, b):
    return [a[0] + b[0], a[1] + b[1], a[2] + b[2]]


def scale(a, s):
    return [a[0] * s, a[1] * s, a[2] * s]


def dot(a, b):
    return a[0] * b[0] + a[1] * b[1] + a[2] * b[2]


def cross(a, b):
    return [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]


def norm(a):
    return math.sqrt(dot(a, a))


def unit(a):
    n = norm(a)
    return [a[0] / n, a[1] / n, a[2] / n]


def matmul(A, B):
    return [[sum(A[i][k] * B[k][j] for k in range(3)) for j in range(3)] for i in range(3)]


def matvec(A, v):
    return [A[i][0] * v[0] + A[i][1] * v[1] + A[i][2] * v[2] for i in range(3)]


def transpose(A):
    return [[A[j][i] for j in range(3)] for i in range(3)]


def orthonormalise(R):
    """Nearest rotation by Gram-Schmidt on the columns (the CSVs print 5 decimals)."""
    c0 = unit([R[0][0], R[1][0], R[2][0]])
    c1 = [R[0][1], R[1][1], R[2][1]]
    c1 = unit(sub(c1, scale(c0, dot(c0, c1))))
    c2 = cross(c0, c1)
    return [[c0[i], c1[i], c2[i]] for i in range(3)]


def rotvec(R):
    """Attitude vector theta*n in degrees."""
    c = max(-1.0, min(1.0, (R[0][0] + R[1][1] + R[2][2] - 1) / 2))
    th = math.acos(c)
    if th < 1e-9:
        return [0.0, 0.0, 0.0]
    s = 2 * math.sin(th)
    n = [(R[2][1] - R[1][2]) / s, (R[0][2] - R[2][0]) / s, (R[1][0] - R[0][1]) / s]
    return scale(n, math.degrees(th))


def angles(R):
    """(FE, RUD, PS) in degrees: flexion, ulnar deviation and twist positive (module docstring)."""
    v = rotvec(R)
    return (-v[0], v[1], v[2])


def angle_of(R):
    return norm(rotvec(R))


def helical(R1, t1, R2, t2):
    """Finite helical axis of the motion from pose 1 to pose 2 (poses map body to RCS).

    Returns (angle_deg, unit axis n, translation along n in mm, point on the axis nearest the RCS origin).
    """
    R = matmul(R2, transpose(R1))
    d = sub(t2, matvec(R, t1))  # x2 = R x1 + d
    v = rotvec(R)
    th = norm(v)
    n = unit(v)
    s = dot(d, n)
    # axis point p solves (I - R) p = d - s n, restricted to the plane through the origin normal to n
    dp = sub(d, scale(n, s))
    thr = math.radians(th)
    # closed form (Spoor & Veldpaus): p = 0.5 * (dp + cot(theta/2) * n x dp)
    p = scale(add(dp, scale(cross(n, dp), 1.0 / math.tan(thr / 2))), 0.5)
    return th, n, s, p


def apply(R, t, x):
    return add(matvec(R, x), t)


# ------------------------------------------------------------------ fits and statistics
def mean(xs):
    return sum(xs) / len(xs)


def sd(xs):
    m = mean(xs)
    return math.sqrt(sum((x - m) ** 2 for x in xs) / (len(xs) - 1))


def fit(rows, y):
    """Least squares y ~ rows @ c. Returns (coefficients, residual RMS, standard errors)."""
    c = linalg.lstsq(rows, y)
    res = [yi - sum(a * b for a, b in zip(r, c)) for r, yi in zip(rows, y)]
    n, k = len(y), len(c)
    rms = math.sqrt(sum(e * e for e in res) / n)
    s2 = sum(e * e for e in res) / max(1, n - k)
    AtA = [[sum(r[i] * r[j] for r in rows) for j in range(k)] for i in range(k)]
    se = []
    for i in range(k):
        e = [1.0 if j == i else 0.0 for j in range(k)]
        se.append(math.sqrt(max(0.0, s2 * linalg.solve(AtA, e)[i])))
    return c, rms, se


# ------------------------------------------------------------------ meshes
def centroid_volume(V, F):
    """Enclosed volume (mm^3) and its centroid, by the divergence theorem."""
    vol, c = 0.0, [0.0, 0.0, 0.0]
    for a, b, d in F:
        A, B, D = V[a], V[b], V[d]
        v6 = dot(A, cross(B, D))
        vol += v6
        c = add(c, scale(add(add(A, B), D), v6))
    return vol / 6.0, scale(c, 1.0 / (4.0 * vol))


def vertex_areas(V, F):
    w = [0.0] * len(V)
    for a, b, d in F:
        ar = 0.5 * norm(cross(sub(V[b], V[a]), sub(V[d], V[a])))
        for i in (a, b, d):
            w[i] += ar / 3.0
    return w


def surface_area(V, F):
    return sum(vertex_areas(V, F))


def inertia_axes(V, F):
    """Principal axes of the solid (uniform density) and the extents of the surface along them (mm).

    Returns (axes as rows, longest first; extents along them; volume; centroid).
    """
    vol, c = centroid_volume(V, F)
    # second moments of the solid about the centroid, by summing signed tetrahedra (origin at c)
    S = [[0.0] * 3 for _ in range(3)]
    for a, b, d in F:
        P = [sub(V[a], c), sub(V[b], c), sub(V[d], c)]
        v6 = dot(P[0], cross(P[1], P[2]))
        for i in range(3):
            for j in range(3):
                s = sum(P[k][i] * P[k][j] for k in range(3))
                s += sum(P[k][i] for k in range(3)) * sum(P[k][j] for k in range(3))
                S[i][j] += v6 * s / 120.0
    vals, vecs = jacobi(S)
    order = sorted(range(3), key=lambda i: -vals[i])
    axes = [vecs[i] for i in order]
    ext = []
    for ax in axes:
        proj = [dot(sub(v, c), ax) for v in V]
        ext.append(max(proj) - min(proj))
    return axes, ext, vol, c


def jacobi(S):
    """Eigenvalues and eigenvectors (as rows) of a symmetric 3x3 matrix."""
    A = [row[:] for row in S]
    Vm = [[1.0 if i == j else 0.0 for j in range(3)] for i in range(3)]
    for _ in range(60):
        p, q = max(((0, 1), (0, 2), (1, 2)), key=lambda pq: abs(A[pq[0]][pq[1]]))
        if abs(A[p][q]) < 1e-14:
            break
        th = 0.5 * math.atan2(2 * A[p][q], A[q][q] - A[p][p])
        c, s = math.cos(th), math.sin(th)
        J = [[1.0 if i == j else 0.0 for j in range(3)] for i in range(3)]
        J[p][p] = c
        J[q][q] = c
        J[p][q] = s
        J[q][p] = -s
        A = matmul(transpose(J), matmul(A, J))
        Vm = matmul(Vm, J)
    return [A[i][i] for i in range(3)], [[Vm[r][i] for r in range(3)] for i in range(3)]


class Grid:
    """Uniform hash grid over points, for neighbour queries within a radius."""

    def __init__(self, pts, h):
        self.h, self.pts, self.cells = h, pts, {}
        for i, p in enumerate(pts):
            self.cells.setdefault(self._key(p), []).append(i)

    def _key(self, p):
        return (math.floor(p[0] / self.h), math.floor(p[1] / self.h), math.floor(p[2] / self.h))

    def nearest(self, q, rmax):
        """(distance, index) of the nearest point within rmax (assumes rmax <= h), else (None, None)."""
        kx, ky, kz = self._key(q)
        best, bi = rmax * rmax, None
        for dx in (-1, 0, 1):
            for dy in (-1, 0, 1):
                for dz in (-1, 0, 1):
                    for i in self.cells.get((kx + dx, ky + dy, kz + dz), ()):
                        p = self.pts[i]
                        d2 = (p[0] - q[0]) ** 2 + (p[1] - q[1]) ** 2 + (p[2] - q[2]) ** 2
                        if d2 <= best:
                            best, bi = d2, i
        return (math.sqrt(best), bi) if bi is not None else (None, None)
