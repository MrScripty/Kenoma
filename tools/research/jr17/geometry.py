"""Joint round 17: shared geometry for the distal radio-ulnar and olecranon contacts (numpy).

Frames. The atlas mesh frame is millimetres with x to the body's left, y to its back, z up. The arm's world is metres
with `world = W atlas / 1000` (the arm builder's axes). The seated elbow moves the ulna (and the radius and hand on it)
by `seating.ulna` (`p' = R p + t`, world metres; `models/arm/elbow-seated.json`) and slides the radius by
`seating.radius_slide`. Every position this module returns is in the seated world, in metres, in the arm's reference
pose (the atlas's forearm rotation, `forearm_pronation` = -78.36 deg).
"""
import hashlib
import json
import os

import sys

import numpy as np

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "ownmesh4"))
import variant_bones as VB  # noqa: E402

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
ATLAS = os.path.join(ROOT, "models", "atlas", "bodyparts3d")
W = np.array([[0.0, -1.0, 0.0], [0.0, 0.0, 1.0], [-1.0, 0.0, 0.0]])
RADIUS, HUMERUS = "FJ3349", "FJ3368"


def load_obj(path):
    V, F = [], []
    with open(path) as fh:
        for line in fh:
            if line.startswith("v "):
                V.append([float(x) for x in line.split()[1:4]])
            elif line.startswith("f "):
                F.append([int(t.split("/")[0]) - 1 for t in line.split()[1:4]])
    return np.array(V), np.array(F, dtype=int)


def atlas_mesh(fid):
    """An atlas mesh as released (sha256 checked against the manifest). Own-mesh stage 4a: with `KENOMA_BONES` set
    (`../ownmesh4/variant_bones.py`) the variant mean-bones' radius and humerus replace the atlas's."""
    replaced = VB.obj_path(fid)
    if replaced is not None:
        return load_obj(replaced)
    path = os.path.join(ATLAS, "original", "release4.0_isa_obj99", fid + ".obj")
    with open(os.path.join(ATLAS, "manifest.json")) as fh:
        entry = next(e for e in json.load(fh)["elements"]
                     if e.get("file_id") == fid and e.get("release") == "release4.0_isa_obj99")
    with open(path, "rb") as fh:
        digest = hashlib.sha256(fh.read()).hexdigest()
    if digest != entry["sha256"]:
        raise SystemExit(f"{path}: sha256 differs from the manifest")
    return load_obj(path)


def seating():
    with open(VB.arm_path("elbow-seated.json")) as fh:
        return json.load(fh)["seating"]


def arm_joint(body, coordinate):
    with open(VB.arm_path("arm.json")) as fh:
        arm = json.load(fh)
    b = next(b for b in arm["bodies"] if b["name"] == body)
    return b, next(j for j in b["joints"] if j["coordinate"] == coordinate)


def to_world(V_mm):
    return (W @ (V_mm / 1000.0).T).T


def seated_bones():
    """(ulna V, F), (radius V, F), (humerus V, F) in the seated world (m). The ulna is the model's own
    (`models/arm/bones/ulna.obj`: shortened, its head seated, its olecranon extended by the arm builder)."""
    s = seating()
    R, t = np.array(s["ulna"]["rotation"]), np.array(s["ulna"]["translation"])
    uv, uf = load_obj(VB.arm_path("bones/ulna.obj"))
    rv, rf = atlas_mesh(RADIUS)
    hv, hf = atlas_mesh(HUMERUS)
    ulna = ((R @ to_world(uv).T).T + t, uf)
    radius = ((R @ to_world(rv).T).T + t + np.array(s["radius_slide"]), rf)
    humerus = (to_world(hv), hf)
    return ulna, radius, humerus


def landmarks_world():
    with open(VB.landmarks_path(os.path.join(ATLAS, "landmarks.json"))) as fh:
        marks = {e["landmark"]: np.array(e["release4_mesh_m"]) * 1000.0
                 for e in json.load(fh)["landmarks"] if "release4_mesh_m" in e}
    return {k: to_world(v[None, :])[0] for k, v in marks.items()}


def rodrigues(axis, angle):
    x, y, z = axis / np.linalg.norm(axis)
    c, s = np.cos(angle), np.sin(angle)
    k = 1 - c
    return np.array([[c + x * x * k, x * y * k - z * s, x * z * k + y * s],
                     [y * x * k + z * s, c + y * y * k, y * z * k - x * s],
                     [z * x * k - y * s, z * y * k + x * s, c + z * z * k]])


def signed_volume(V, F):
    a, b, c = V[F[:, 0]], V[F[:, 1]], V[F[:, 2]]
    return np.einsum("ij,ij->i", a, np.cross(b, c)).sum() / 6.0


def samples(V, F, levels=3, keep=None):
    """Surface samples: each triangle (or those with keep[f]) split `levels` times 4-way; returns centroids,
    areas and outward unit normals of the small triangles (the mesh's orientation made outward)."""
    if VB.directory() is not None:
        # own-mesh stage 4a: the mean bones' triangles are 1.5-1.8 mm across where these fits sample them, the
        # atlas's 2.9-4.6 mm; one split fewer keeps the samples as dense as on the atlas (0.4 against 0.6 mm at the
        # wrist), not four times denser, which the brute-force nearest search cannot afford
        levels = max(0, levels - 1)
    sign = 1.0 if signed_volume(V, F) > 0 else -1.0
    tris = V[F] if keep is None else V[F[keep]]
    for _ in range(levels):
        a, b, c = tris[:, 0], tris[:, 1], tris[:, 2]
        ab, bc, ca = (a + b) / 2, (b + c) / 2, (c + a) / 2
        tris = np.concatenate([np.stack(x, axis=1) for x in
                               ((a, ab, ca), (ab, b, bc), (ca, bc, c), (ab, bc, ca))])
    a, b, c = tris[:, 0], tris[:, 1], tris[:, 2]
    n = np.cross(b - a, c - a) * sign
    area = np.linalg.norm(n, axis=1) / 2
    return (a + b + c) / 3, area, n / np.linalg.norm(n, axis=1)[:, None]


def nearest(P, Q, chunk=2000):
    """Index of the nearest point of Q to each point of P, and the distance."""
    idx = np.empty(len(P), dtype=int)
    dist = np.empty(len(P))
    for i in range(0, len(P), chunk):
        d2 = ((P[i:i + chunk, None, :] - Q[None, :, :]) ** 2).sum(-1)
        j = d2.argmin(1)
        idx[i:i + chunk] = j
        dist[i:i + chunk] = np.sqrt(d2[np.arange(len(j)), j])
    return idx, dist


def signed_gap(P, Q, NQ):
    """Signed distance of points P from a densely sampled surface (Q, outward normals NQ): the distance to the
    nearest sample, negative where P lies behind its normal (inside)."""
    j, d = nearest(P, Q)
    side = np.einsum("ij,ij->i", P - Q[j], NQ[j])
    return np.where(side < 0, -d, d), j
