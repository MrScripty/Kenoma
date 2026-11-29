#!/usr/bin/env python3
"""Estimates joint landmarks on the BodyParts3D arm bones.

    bone_landmarks.py    print the landmarks used by the skeleton laboratories

The laboratories place ideal joints on the atlas bones. This script finds where
those joints sit by fitting simple shapes to the joint surfaces of the source
meshes in models/atlas/bodyparts3d/original/release4.0_isa_obj99:

  shoulder centre   centre of a sphere fitted to the head of the humerus
  elbow axis        line through the centre of a circle fitted to the trochlea
                    and the centre of a sphere fitted to the capitulum
  wrist centre      midpoint of the tips of the radial and ulnar styloids
  forearm axis      line through the centre of the radial head and the centre
                    of the head of the ulna

Coordinates are printed in atlas millimetres (x toward the left, y toward the
back, z up), ready to paste into crates/biomech_labs/src/labs/skeleton/bones.rs.
The fits are estimates for drawing, not surveyed anatomical measurements. Only
the standard library is used.
"""
import math
import pathlib

ROOT = pathlib.Path(__file__).resolve().parents[2]
SOURCE = ROOT / "models" / "atlas" / "bodyparts3d" / "original" / "release4.0_isa_obj99"


def vertices(file_id):
    points = []
    for line in (SOURCE / f"{file_id}.obj").read_text(encoding="utf-8").splitlines():
        parts = line.split()
        if parts and parts[0] == "v":
            points.append(tuple(float(value) for value in parts[1:4]))
    return points


def solve(matrix, rhs):
    """Gaussian elimination with partial pivoting."""
    n = len(matrix)
    rows = [row[:] + [rhs[i]] for i, row in enumerate(matrix)]
    for i in range(n):
        pivot = max(range(i, n), key=lambda r: abs(rows[r][i]))
        rows[i], rows[pivot] = rows[pivot], rows[i]
        for r in range(n):
            if r != i:
                factor = rows[r][i] / rows[i][i]
                for c in range(i, n + 1):
                    rows[r][c] -= factor * rows[i][c]
    return [rows[i][n] / rows[i][i] for i in range(n)]


def fit_round(points):
    """Least-squares circle (2D points) or sphere (3D points): centre and radius."""
    size = len(points[0]) + 1
    normal = [[0.0] * size for _ in range(size)]
    rhs = [0.0] * size
    for point in points:
        row = [2.0 * value for value in point] + [1.0]
        target = sum(value * value for value in point)
        for i in range(size):
            rhs[i] += row[i] * target
            for j in range(size):
                normal[i][j] += row[i] * row[j]
    *centre, offset = solve(normal, rhs)
    return tuple(centre), math.sqrt(offset + sum(value * value for value in centre))


def centroid(points):
    return tuple(sum(p[i] for p in points) / len(points) for i in range(3))


def main():
    humerus, radius, ulna = vertices("FJ3368"), vertices("FJ3349"), vertices("FJ3391")

    # Head of the humerus: the upper, inner end. Refit to the points that lie on the sphere.
    head = [p for p in humerus if p[2] > 1295 and p[0] > -172]
    for _ in range(6):
        centre, r = fit_round(head)
        head = [
            p for p in humerus
            if p[2] > 1285 and abs(math.dist(p, centre) - r) < 1.5 and p[0] > centre[0] - 0.3 * r
        ]
    shoulder, head_radius = fit_round(head)

    # Trochlea: the spool on the inner side of the lower end, seen from the side (y–z plane).
    spool = [(p[1], p[2]) for p in humerus if -204 <= p[0] <= -198 and p[2] < 1046]
    (ty, tz), trochlea_radius = fit_round(spool)
    trochlea = (-201.0, ty, tz)

    # Capitulum: the ball on the outer side of the lower end, facing forward and down.
    ball = [p for p in humerus if -236 <= p[0] <= -216 and p[2] < 1047 and p[1] < -60]
    for _ in range(3):
        capitulum, capitulum_radius = fit_round(ball)
        ball = [
            p for p in humerus
            if p[2] < 1052 and -240 < p[0] < -212
            and abs(math.dist(p, capitulum) - capitulum_radius) < 1.2
            and (p[1] < capitulum[1] + 2 or p[2] < capitulum[2])
        ]
    capitulum, capitulum_radius = fit_round(ball)

    radial_head = centroid([p for p in radius if p[2] > 1024])
    ulnar_head = centroid([p for p in ulna if p[2] < 816])
    radial_styloid = min(radius, key=lambda p: p[2])
    ulnar_styloid = min(ulna, key=lambda p: p[2])
    wrist = tuple(0.5 * (a + b) for a, b in zip(radial_styloid, ulnar_styloid))
    elbow = tuple(0.5 * (a + b) for a, b in zip(trochlea, capitulum))

    def show(name, point, note=""):
        print(f"{name:16s} [{point[0]:8.1f}, {point[1]:8.1f}, {point[2]:8.1f}]  {note}")

    show("shoulder", shoulder, f"sphere radius {head_radius:.1f} mm")
    show("trochlea", trochlea, f"circle radius {trochlea_radius:.1f} mm")
    show("capitulum", capitulum, f"sphere radius {capitulum_radius:.1f} mm")
    show("elbow", elbow, "midpoint of trochlea and capitulum centres")
    show("radial head", radial_head)
    show("ulnar head", ulnar_head)
    show("wrist", wrist, "midpoint of the styloid tips")
    print(f"shoulder to elbow {math.dist(shoulder, elbow):.1f} mm")
    print(f"elbow to wrist    {math.dist(elbow, wrist):.1f} mm")


if __name__ == "__main__":
    main()
