#!/usr/bin/env python3
"""Prepares the muscle surfaces used by the deformable-tissue laboratories.

    lab_muscles.py          write crates/biomech_labs/assets/muscles/
    lab_muscles.py --check  fail if the committed files differ from what this script writes

Each surface is one BodyParts3D 4.0 element, taken from
models/atlas/bodyparts3d/original/release4.0_isa_obj99 by the rules of
decimate_bones.py: a surface with at most 3,000 triangles is copied byte for
byte, a larger one is welded and reduced to 2,000 triangles. A manifest
(manifest.csv) records what was done to each. Units and axes are not changed:
the output is still in atlas millimetres. Only the standard library is used,
and the result is the same on every run.
"""
import pathlib
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))

import decimate_bones as bones  # noqa: E402  (the path is set on the line above)

OUTPUT = bones.ASSETS / "muscles"
# (atlas file id, what the laboratories use it for)
MUSCLES = (("FJ1478", "lattice-from-surface and fibre-field laboratories"),)
COLUMNS = (
    "file",
    "atlas_file_id",
    "concept_id",
    "english_name",
    "used_by",
    "source_triangles",
    "triangles",
    "source_volume_cm3",
    "volume_cm3",
    "change",
    "source_sha256",
    "sha256",
)


def main():
    check = "--check" in sys.argv[1:]
    problems = []

    def store(path, data):
        if check:
            if not path.exists() or path.read_bytes() != data:
                problems.append(f"{path.relative_to(bones.ROOT)} is out of date")
        else:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_bytes(data)

    rows = []
    for file_id, used_by in MUSCLES:
        data, note, facts = bones.prepare(None, file_id)
        store(OUTPUT / f"{file_id}.obj", data)
        rows.append({**facts, "file": f"muscles/{file_id}.obj", "used_by": used_by})
        print(f"{note}\n  source sha256 {facts['source_sha256']}\n  output sha256 {facts['sha256']}")
    manifest = [",".join(COLUMNS)]
    manifest += [",".join(bones.csv_field(row[column]) for column in COLUMNS) for row in rows]
    store(OUTPUT / "manifest.csv", ("\n".join(manifest) + "\n").encode("utf-8"))

    # A surface this script no longer lists must not stay behind.
    wanted = {f"{file_id}.obj" for file_id, _ in MUSCLES} | {"manifest.csv"}
    if OUTPUT.is_dir():
        for path in sorted(OUTPUT.iterdir()):
            if path.name not in wanted:
                if check:
                    problems.append(f"{path.relative_to(bones.ROOT)} is not produced by this script")
                else:
                    path.unlink()
    if problems:
        sys.exit("\n".join(problems))


if __name__ == "__main__":
    main()
