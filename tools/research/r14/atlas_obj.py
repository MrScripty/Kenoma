"""Shared reader for the committed BodyParts3D release 4.0 OBJ files (R14 research scripts).

The meshes are in models/atlas/bodyparts3d/original/release4.0_isa_obj99/ (CC BY 4.0, see
models/atlas/bodyparts3d/LICENSE-AND-ATTRIBUTION.md). Coordinates are the atlas's own, in mm:
x to the body's left, y posterior, z superior (the release's coordinate_system.png, kept locally).

Every file read is checked against the sha256 recorded in models/atlas/bodyparts3d/manifest.json,
so a script either reads the same bytes the report used or stops.
"""
import hashlib
import json
import os

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", "..", ".."))
ATLAS = os.path.join(ROOT, "models", "atlas", "bodyparts3d")
OBJ_DIR = os.path.join(ATLAS, "original", "release4.0_isa_obj99")

_manifest = None


def manifest():
    """file_id -> manifest entry for release 4.0 (is_a tree)."""
    global _manifest
    if _manifest is None:
        with open(os.path.join(ATLAS, "manifest.json")) as fh:
            m = json.load(fh)
        entries = m["elements"]
        _manifest = {e["file_id"]: e for e in entries if e.get("release") == "release4.0_isa_obj99"}
    return _manifest


def name(fid):
    return manifest()[fid]["concept_name"]


def path(fid):
    """Path of an OBJ file after checking its sha256 against the manifest.

    Own-mesh stage 4a: with `KENOMA_BONES` set (`../ownmesh4/variant_bones.py`), the variant mean-bones' radius,
    ulna and humerus replace the atlas's (written by the arm builder; no manifest entry)."""
    import sys
    sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "ownmesh4"))
    import variant_bones
    replaced = variant_bones.obj_path(fid)
    if replaced is not None:
        return replaced
    p = os.path.join(OBJ_DIR, fid + ".obj")
    with open(p, "rb") as fh:
        digest = hashlib.sha256(fh.read()).hexdigest()
    want = manifest()[fid]["sha256"]
    if digest != want:
        raise SystemExit(f"{p}: sha256 {digest} differs from the manifest's {want}")
    return p


def load(fid):
    """Vertices (list of (x, y, z) in mm) and triangles (list of index triples, 0-based)."""
    V, F = [], []
    with open(path(fid)) as fh:
        for line in fh:
            if line.startswith("v "):
                V.append(tuple(float(x) for x in line.split()[1:4]))
            elif line.startswith("f "):
                F.append(tuple(int(t.split("/")[0]) - 1 for t in line.split()[1:4]))
    return V, F
