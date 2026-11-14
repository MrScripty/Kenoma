#!/usr/bin/env python3
"""Prepares the bone surfaces drawn by the skeleton laboratories.

    decimate_bones.py          write crates/biomech_labs/assets/bones/*.obj
    decimate_bones.py --check  fail if the committed files differ from what this script writes

The sources are three BodyParts3D 4.0 surfaces kept in
models/atlas/bodyparts3d/original/release4.0_isa_obj99. A surface with at most LIMIT
triangles is copied byte for byte. A larger one is welded (vertices at the same
position are merged) and reduced to TARGET triangles by quadric-error edge
collapse (Garland and Heckbert 1997). Units and axes are not changed: the
output is still in atlas millimetres. Only the standard library is used, and
the result is the same on every run.
"""
import hashlib
import heapq
import pathlib
import sys

ROOT = pathlib.Path(__file__).resolve().parents[2]
SOURCE = ROOT / "models" / "atlas" / "bodyparts3d" / "original" / "release4.0_isa_obj99"
OUTPUT = ROOT / "crates" / "biomech_labs" / "assets" / "bones"
BONES = (("humerus", "FJ3368"), ("radius", "FJ3349"), ("ulna", "FJ3391"))
LIMIT = 3000
TARGET = 2000
ATTRIBUTION = (
    "BodyParts3D, (c) The Database Center for Life Science "
    "licensed under CC Attribution 4.0 International"
)


def read_obj(text):
    vertices, faces = [], []
    for line in text.splitlines():
        parts = line.split()
        if not parts:
            continue
        if parts[0] == "v":
            vertices.append(tuple(float(value) for value in parts[1:4]))
        elif parts[0] == "f":
            faces.append(tuple(int(token.split("/")[0]) - 1 for token in parts[1:]))
    return vertices, faces


def weld(vertices, faces):
    """Merges vertices that share a position and drops faces that collapse."""
    index, remap = {}, []
    for vertex in vertices:
        remap.append(index.setdefault(vertex, len(index)))
    welded = [list(vertex) for vertex in index]
    kept = []
    for face in faces:
        face = tuple(remap[i] for i in face)
        if len(set(face)) == 3:
            kept.append(face)
    return welded, kept


def sub(a, b):
    return (a[0] - b[0], a[1] - b[1], a[2] - b[2])


def cross(a, b):
    return (a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0])


def dot(a, b):
    return a[0] * b[0] + a[1] * b[1] + a[2] * b[2]


def face_normal(positions, face):
    a, b, c = (positions[i] for i in face)
    return cross(sub(b, a), sub(c, a))


def plane_quadric(positions, face):
    """The 10 distinct entries of the 4x4 matrix p pᵀ for the face's plane, weighted by area."""
    normal = face_normal(positions, face)
    length = dot(normal, normal) ** 0.5
    if length == 0.0:
        return [0.0] * 10
    nx, ny, nz = (value / length for value in normal)
    d = -dot((nx, ny, nz), positions[face[0]])
    w = 0.5 * length
    p = (nx, ny, nz, d)
    return [w * p[i] * p[j] for i in range(4) for j in range(i, 4)]


def quadric_error(q, v):
    x, y, z = v
    return (
        q[0] * x * x + 2 * q[1] * x * y + 2 * q[2] * x * z + 2 * q[3] * x
        + q[4] * y * y + 2 * q[5] * y * z + 2 * q[6] * y
        + q[7] * z * z + 2 * q[8] * z
        + q[9]
    )


def decimate(vertices, faces, target):
    positions = [list(v) for v in vertices]
    faces = [list(f) for f in faces]
    alive = [True] * len(faces)
    around = [set() for _ in positions]
    quadrics = [[0.0] * 10 for _ in positions]
    for index, face in enumerate(faces):
        k = plane_quadric(positions, face)
        for v in face:
            around[v].add(index)
            quadrics[v] = [a + b for a, b in zip(quadrics[v], k)]
    stamp = [0] * len(positions)

    def neighbours(v):
        return {u for f in around[v] for u in faces[f] if u != v}

    def candidate(u, v):
        q = [a + b for a, b in zip(quadrics[u], quadrics[v])]
        mid = [0.5 * (a + b) for a, b in zip(positions[u], positions[v])]
        best = min((positions[u], positions[v], mid), key=lambda p: (quadric_error(q, p), p))
        return max(quadric_error(q, best), 0.0), list(best)

    heap = []

    def push(u, v):
        u, v = min(u, v), max(u, v)
        cost, _ = candidate(u, v)
        heapq.heappush(heap, (cost, u, v, stamp[u], stamp[v]))

    for v in range(len(positions)):
        for u in neighbours(v):
            if v < u:
                push(v, u)

    remaining = len(faces)
    while remaining > target and heap:
        _, u, v, su, sv = heapq.heappop(heap)
        if su != stamp[u] or sv != stamp[v] or not around[u] or not around[v]:
            continue
        shared = around[u] & around[v]
        # Keep the surface a closed manifold: the edge must have exactly two faces,
        # and the two ends may share no neighbour other than those faces' third corners.
        if len(shared) != 2 or len(neighbours(u) & neighbours(v)) != 2:
            continue
        _, place = candidate(u, v)
        # Reject a collapse that would turn a surviving face over or flatten it.
        flips = False
        for f in (around[u] | around[v]) - shared:
            before = face_normal(positions, faces[f])
            moved = [place if i in (u, v) else positions[i] for i in faces[f]]
            after = cross(sub(moved[1], moved[0]), sub(moved[2], moved[0]))
            if dot(before, after) <= 0.1 * dot(before, before) ** 0.5 * dot(after, after) ** 0.5:
                flips = True
                break
        if flips:
            continue
        for f in shared:
            alive[f] = False
            for w in faces[f]:
                around[w].discard(f)
        remaining -= 2
        for f in around[v]:
            faces[f] = [u if i == v else i for i in faces[f]]
            around[u].add(f)
        around[v] = set()
        positions[u] = place
        quadrics[u] = [a + b for a, b in zip(quadrics[u], quadrics[v])]
        stamp[u] += 1
        for w in neighbours(u):
            push(u, w)

    used = sorted({i for f, keep in zip(faces, alive) if keep for i in f})
    remap = {old: new for new, old in enumerate(used)}
    out_vertices = [positions[i] for i in used]
    out_faces = [[remap[i] for i in f] for f, keep in zip(faces, alive) if keep]
    return out_vertices, out_faces


def sha256(data):
    return hashlib.sha256(data).hexdigest()


def prepare(name, file_id):
    source = (SOURCE / f"{file_id}.obj").read_bytes()
    vertices, faces = read_obj(source.decode("utf-8"))
    if len(faces) <= LIMIT:
        return source, f"{name}: {file_id}, {len(faces)} triangles, copied unchanged"
    welded, kept = weld(vertices, faces)
    out_vertices, out_faces = decimate(welded, kept, TARGET)
    lines = [
        f"# {name}: BodyParts3D 4.0 element {file_id}, reduced from {len(faces)} to "
        f"{len(out_faces)} triangles by tools/meshes/decimate_bones.py.",
        f"# {ATTRIBUTION}.",
        "# https://creativecommons.org/licenses/by/4.0/",
        f"# Source file SHA-256: {sha256(source)}",
        "# Units and axes as in the atlas: millimetres; x toward the left, y toward the back, z up.",
    ]
    lines += ["v " + " ".join(f"{value:.4f}" for value in v) for v in out_vertices]
    lines += ["f " + " ".join(str(i + 1) for i in f) for f in out_faces]
    text = "\n".join(lines) + "\n"
    note = f"{name}: {file_id}, {len(faces)} triangles reduced to {len(out_faces)}"
    return text.encode("utf-8"), note


def main():
    check = "--check" in sys.argv[1:]
    problems = []
    for name, file_id in BONES:
        data, note = prepare(name, file_id)
        path = OUTPUT / f"{name}.obj"
        source_hash = sha256((SOURCE / f"{file_id}.obj").read_bytes())
        if check:
            if not path.exists() or path.read_bytes() != data:
                problems.append(f"{path.relative_to(ROOT)} is out of date")
        else:
            OUTPUT.mkdir(parents=True, exist_ok=True)
            path.write_bytes(data)
        print(f"{note}\n  source sha256 {source_hash}\n  output sha256 {sha256(data)}")
    if problems:
        sys.exit("\n".join(problems))


if __name__ == "__main__":
    main()
