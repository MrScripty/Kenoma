#!/usr/bin/env python3
"""Prepares the bone and muscle surfaces drawn by the laboratories.

    decimate_bones.py          write crates/biomech_labs/assets/bones/, assets/arm/ and assets/muscles/
    decimate_bones.py --check  fail if the committed files differ from what this script writes

Three sets of surfaces are written, all from BodyParts3D 4.0 files kept in
models/atlas/bodyparts3d/original/release4.0_isa_obj99:

- assets/bones/: the humerus and radius of the skeleton laboratories (the ulna
  is the arm builder's, `models/arm/bones/ulna.obj`, since joint round 14);
- assets/arm/: every other surface that models/arm/arm.json lists under
  `bodies[].meshes`, one file per atlas element, named by its file id, with a
  manifest (manifest.csv) of what was done to each. The list is read from the
  model file, so the set follows the model;
- assets/muscles/: the muscle surfaces named in MUSCLES, which the laboratory
  of the chapter "What a muscle is" cuts open, with a manifest of their own.

A bone surface with at most LIMIT triangles is copied byte for byte. A larger
one is welded (vertices at the same position are merged) and reduced to
TARGET triangles by quadric-error edge collapse (Garland and Heckbert 1997).

A muscle surface is never copied byte for byte, because two thirds of an
atlas muscle file is vertex normals that no laboratory reads. It is welded,
the specks the atlas's own polygon reduction left behind (pieces that enclose
no volume) are dropped, and the normals are not written. That changes neither
the shape nor the enclosed volume. A muscle with more than MUSCLE_LIMIT
triangles is then reduced to MUSCLE_TARGET by the same edge collapse. Edge
collapse wears a rounded surface down a little, so afterwards every vertex is
moved outward along its normal by the one distance (a few hundredths of a
millimetre) at which the surface again encloses the volume the atlas gives it.

Units and axes are not changed: the output is still in atlas millimetres.
Only the standard library is used, and the result is the same on every run.
"""
import hashlib
import heapq
import json
import pathlib
import sys

ROOT = pathlib.Path(__file__).resolve().parents[2]
SOURCE = ROOT / "models" / "atlas" / "bodyparts3d" / "original" / "release4.0_isa_obj99"
ASSETS = ROOT / "crates" / "biomech_labs" / "assets"
OUTPUT = ASSETS / "bones"
ARM_OUTPUT = ASSETS / "arm"
ARM_MODEL = ROOT / "models" / "arm" / "arm.json"
MUSCLE_OUTPUT = ASSETS / "muscles"
# The ulna is not decimated here: since joint round 14 the laboratories draw the
# model's own ulna (`models/arm/bones/ulna.obj`, written by the arm builder).
BONES = (("humerus", "FJ3368"), ("radius", "FJ3349"))
# Surfaces the laboratories take from the arm builder instead of the atlas.
BUILDER_DRAWN = {"FJ3391"}
LIMIT = 3000
TARGET = 2000
# The muscles the laboratory of "What a muscle is" can cut: the long head of
# biceps brachii, brachialis, brachioradialis and the long head of triceps
# brachii.
MUSCLES = ("FJ1478", "FJ1486", "FJ1487", "FJ1479")
# The other heads of biceps and triceps. Their surfaces are not written; the
# manifest records their volumes, which the laboratory adds to the long
# heads' when it compares a whole muscle with published measurements.
OTHER_HEADS = ("FJ1512", "FJ1477", "FJ1480")
MUSCLE_LIMIT = 1500
MUSCLE_TARGET = 500
# A piece of surface enclosing less than this, in cubic centimetres, is a speck.
SPECK_CM3 = 1e-6
MUSCLE_MANIFEST_COLUMNS = (
    "file",
    "atlas_file_id",
    "concept_id",
    "english_name",
    "source_triangles",
    "triangles",
    "source_volume_cm3",
    "volume_cm3",
    "change",
    "source_sha256",
    "sha256",
)
MANIFEST_COLUMNS = (
    "file",
    "atlas_file_id",
    "concept_id",
    "english_name",
    "model_body",
    "source_triangles",
    "triangles",
    "source_volume_cm3",
    "volume_cm3",
    "change",
    "source_sha256",
    "sha256",
)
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


def header_field(text, field):
    """The value of a `# Field : value` line in an atlas file's header comment."""
    for line in text.splitlines():
        if not line.startswith("#"):
            break
        name, _, value = line[1:].partition(":")
        if name.strip() == field:
            return value.strip()
    return ""


def enclosed_volume_cm3(vertices, faces):
    """Volume inside a closed surface given in millimetres, in cubic centimetres."""
    six_times = sum(dot(vertices[a], cross(vertices[b], vertices[c])) for a, b, c in faces)
    return abs(six_times) / 6.0 / 1000.0


def prepare(name, file_id):
    """The bytes to store for one atlas element and the facts about them.
    `name` heads a reduced file; None uses the atlas's English name."""
    source = (SOURCE / f"{file_id}.obj").read_bytes()
    text = source.decode("utf-8")
    vertices, faces = read_obj(text)
    volume = enclosed_volume_cm3(vertices, faces)
    facts = {
        "atlas_file_id": file_id,
        "concept_id": header_field(text, "Concept ID"),
        "english_name": header_field(text, "English name"),
        "source_triangles": len(faces),
        "source_volume_cm3": f"{volume:.1f}",
        "source_sha256": sha256(source),
    }
    name = name or facts["english_name"].lower() or file_id
    if len(faces) <= LIMIT:
        facts.update(
            triangles=len(faces),
            volume_cm3=f"{volume:.1f}",
            change="copied byte for byte",
            sha256=sha256(source),
        )
        return source, f"{name}: {file_id}, {len(faces)} triangles, copied unchanged", facts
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
    data = ("\n".join(lines) + "\n").encode("utf-8")
    reduced_volume = enclosed_volume_cm3(out_vertices, out_faces)
    note = (
        f"{name}: {file_id}, {len(faces)} triangles reduced to {len(out_faces)}; "
        f"enclosed volume {volume:.1f} cm3 became {reduced_volume:.1f} cm3"
    )
    facts.update(
        triangles=len(out_faces),
        volume_cm3=f"{reduced_volume:.1f}",
        change=f"vertices at the same position merged; reduced from {len(faces)} to "
        f"{len(out_faces)} triangles by quadric-error edge collapse; vertex normals not kept",
        sha256=sha256(data),
    )
    return data, note, facts


def solid_pieces(vertices, faces):
    """The faces of the pieces of a welded surface that enclose a volume, and
    the number of pieces that do not. Faces keep their order."""
    parent = list(range(len(vertices)))

    def root(index):
        while parent[index] != index:
            parent[index] = parent[parent[index]]
            index = parent[index]
        return index

    for face in faces:
        lowest = min(root(index) for index in face)
        for index in face:
            parent[root(index)] = lowest
    pieces = {}
    for face in faces:
        pieces.setdefault(root(face[0]), []).append(face)
    solid = {
        piece for piece, members in pieces.items()
        if enclosed_volume_cm3(vertices, members) >= SPECK_CM3
    }
    return [face for face in faces if root(face[0]) in solid], len(pieces) - len(solid)


def inflated(vertices, faces, target_cm3):
    """The vertices moved along their normals by the one distance at which
    the surface encloses `target_cm3`, and that distance in millimetres.

    A vertex's normal is the mean of the normals of the faces round it,
    weighted by their areas. Moving every vertex outward by a small distance
    adds that distance times the surface area to the volume, to first order,
    so a few steps of that estimate settle on the distance."""
    normals = [[0.0, 0.0, 0.0] for _ in vertices]
    for face in faces:
        weighted = face_normal(vertices, face)
        for index in face:
            normals[index] = [a + b for a, b in zip(normals[index], weighted)]
    for index, normal in enumerate(normals):
        length = dot(normal, normal) ** 0.5
        normals[index] = [value / length for value in normal] if length > 0.0 else [0.0, 0.0, 0.0]

    def moved(distance):
        return [
            tuple(value + distance * along for value, along in zip(vertex, normal))
            for vertex, normal in zip(vertices, normals)
        ]

    distance = 0.0
    for _ in range(8):
        now = moved(distance)
        area_mm2 = sum(0.5 * dot(n, n) ** 0.5 for n in (face_normal(now, face) for face in faces))
        missing_mm3 = 1000.0 * (target_cm3 - enclosed_volume_cm3(now, faces))
        distance += missing_mm3 / area_mm2
    return moved(distance), distance


def compact(vertices, faces):
    """The vertices the faces use, in their first order, and the faces renumbered."""
    used = sorted({index for face in faces for index in face})
    remap = {old: new for new, old in enumerate(used)}
    return [vertices[index] for index in used], [tuple(remap[index] for index in face) for face in faces]


def prepare_muscle(file_id):
    """The bytes to store for one atlas muscle and the facts about them."""
    source = (SOURCE / f"{file_id}.obj").read_bytes()
    text = source.decode("utf-8")
    vertices, faces = read_obj(text)
    volume = enclosed_volume_cm3(vertices, faces)
    name = header_field(text, "English name")
    facts = {
        "atlas_file_id": file_id,
        "concept_id": header_field(text, "Concept ID"),
        "english_name": name,
        "source_triangles": len(faces),
        "source_volume_cm3": f"{volume:.1f}",
        "source_sha256": sha256(source),
    }
    welded, kept = weld(vertices, faces)
    kept, specks = solid_pieces(welded, kept)
    welded, kept = compact(welded, kept)
    change = "vertices at the same position merged; "
    if specks:
        change += f"{specks} speck{'s' if specks > 1 else ''} enclosing no volume dropped; "
    change += "vertex normals not kept"
    if len(kept) > MUSCLE_LIMIT:
        whole = len(kept)
        welded, kept = decimate(welded, kept, MUSCLE_TARGET)
        welded, outward = inflated(welded, kept, enclosed_volume_cm3(vertices, faces))
        change += (
            f"; reduced from {whole} to {len(kept)} triangles by quadric-error edge collapse"
            f"; every vertex then moved {outward:.3f} mm outward along its normal, which"
            " restores the enclosed volume"
        )
        # A hundredth of a millimetre, finer than any screen.
        rows = ["v " + " ".join(f"{value:.2f}" for value in vertex) for vertex in welded]
        welded = [tuple(float(field) for field in row.split()[1:]) for row in rows]
    else:
        change += "; shape unchanged"
        # The shortest text that reads back as the same number, which for an
        # untouched vertex is the atlas's own.
        rows = ["v " + " ".join(repr(value) for value in vertex) for vertex in welded]
    lines = [
        f"# {name}: BodyParts3D 4.0 element {file_id}, prepared by tools/meshes/decimate_bones.py:",
        f"# {change}.",
        f"# {ATTRIBUTION}.",
        "# https://creativecommons.org/licenses/by/4.0/",
        f"# Source file SHA-256: {sha256(source)}",
        "# Units and axes as in the atlas: millimetres; x toward the left, y toward the back, z up.",
    ]
    lines += rows
    lines += ["f " + " ".join(str(index + 1) for index in face) for face in kept]
    data = ("\n".join(lines) + "\n").encode("utf-8")
    written = enclosed_volume_cm3(welded, kept)
    facts.update(
        file=f"muscles/{file_id}.obj",
        triangles=len(kept),
        volume_cm3=f"{written:.1f}",
        change=change,
        sha256=sha256(data),
    )
    note = (
        f"{name}: {file_id}, {len(faces)} triangles written as {len(kept)}; "
        f"enclosed volume {volume:.2f} cm3 written as {written:.2f} cm3; {len(data)} bytes"
    )
    return data, note, facts


def volume_only(file_id):
    """The manifest row of an atlas muscle whose surface is not written."""
    source = (SOURCE / f"{file_id}.obj").read_bytes()
    text = source.decode("utf-8")
    vertices, faces = read_obj(text)
    return {
        "file": "",
        "atlas_file_id": file_id,
        "concept_id": header_field(text, "Concept ID"),
        "english_name": header_field(text, "English name"),
        "source_triangles": len(faces),
        "triangles": "",
        "source_volume_cm3": f"{enclosed_volume_cm3(vertices, faces):.1f}",
        "volume_cm3": "",
        "change": "surface not written; volume recorded for comparison of whole muscles",
        "source_sha256": sha256(source),
        "sha256": "",
    }


def arm_surfaces():
    """(file id, model body) of every surface the arm model draws that is not
    already one of the three skeleton-laboratory bones, in the model's order."""
    model = json.loads(ARM_MODEL.read_text(encoding="utf-8"))
    shared = {file_id for _, file_id in BONES} | BUILDER_DRAWN
    found = []
    for body in model["bodies"]:
        for file_id in body.get("meshes", []):
            if file_id not in shared and all(file_id != known for known, _ in found):
                found.append((file_id, body["name"]))
    return found


def csv_field(value):
    text = str(value)
    return '"' + text.replace('"', '""') + '"' if any(c in text for c in ',"\n') else text


def main():
    check = "--check" in sys.argv[1:]
    problems = []

    def store(path, data):
        if check:
            if not path.exists() or path.read_bytes() != data:
                problems.append(f"{path.relative_to(ROOT)} is out of date")
        else:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_bytes(data)

    for name, file_id in BONES:
        data, note, facts = prepare(name, file_id)
        store(OUTPUT / f"{name}.obj", data)
        print(f"{note}\n  source sha256 {facts['source_sha256']}\n  output sha256 {facts['sha256']}")

    rows = []
    for file_id, body in arm_surfaces():
        data, note, facts = prepare(None, file_id)
        store(ARM_OUTPUT / f"{file_id}.obj", data)
        rows.append({**facts, "file": f"arm/{file_id}.obj", "model_body": body})
        print(f"{note}\n  source sha256 {facts['source_sha256']}\n  output sha256 {facts['sha256']}")
    manifest = [",".join(MANIFEST_COLUMNS)]
    manifest += [",".join(csv_field(row[column]) for column in MANIFEST_COLUMNS) for row in rows]
    store(ARM_OUTPUT / "manifest.csv", ("\n".join(manifest) + "\n").encode("utf-8"))

    # A surface the model no longer lists must not stay behind.
    wanted = {f"{file_id}.obj" for file_id, _ in arm_surfaces()} | {"manifest.csv"}
    if ARM_OUTPUT.is_dir():
        for path in sorted(ARM_OUTPUT.iterdir()):
            if path.name not in wanted:
                if check:
                    problems.append(f"{path.relative_to(ROOT)} is not produced by this script")
                else:
                    path.unlink()
    total = sum(row["triangles"] for row in rows)
    print(f"arm: {len(rows)} surfaces, {total} triangles")

    muscle_rows = []
    for file_id in MUSCLES:
        data, note, facts = prepare_muscle(file_id)
        store(MUSCLE_OUTPUT / f"{file_id}.obj", data)
        muscle_rows.append(facts)
        print(f"{note}\n  source sha256 {facts['source_sha256']}\n  output sha256 {facts['sha256']}")
    muscle_rows += [volume_only(file_id) for file_id in OTHER_HEADS]
    manifest = [",".join(MUSCLE_MANIFEST_COLUMNS)]
    manifest += [
        ",".join(csv_field(row[column]) for column in MUSCLE_MANIFEST_COLUMNS) for row in muscle_rows
    ]
    store(MUSCLE_OUTPUT / "manifest.csv", ("\n".join(manifest) + "\n").encode("utf-8"))
    # A muscle no longer named above must not stay behind.
    wanted = {f"{file_id}.obj" for file_id in MUSCLES} | {"manifest.csv"}
    if MUSCLE_OUTPUT.is_dir():
        for path in sorted(MUSCLE_OUTPUT.iterdir()):
            if path.name not in wanted:
                if check:
                    problems.append(f"{path.relative_to(ROOT)} is not produced by this script")
                else:
                    path.unlink()
    total = sum(row["triangles"] for row in muscle_rows if row["file"])
    print(f"muscles: {len(MUSCLES)} surfaces, {total} triangles")
    if problems:
        sys.exit("\n".join(problems))


if __name__ == "__main__":
    main()
