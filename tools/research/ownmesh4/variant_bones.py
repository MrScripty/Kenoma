"""Own-mesh stage 4a: the joint rounds' fits run on the variant `mean-bones`' bones.

Every fit of joint rounds 10-17 reads the atlas's radius, ulna and humerus (BodyParts3D FJ3349, FJ3391, FJ3368) and
its landmarks (`models/atlas/bodyparts3d/landmarks.json`). With `KENOMA_BONES` naming a directory written by the
variant's build (`models/arm/variants/mean-bones/fit-inputs/world` or `.../hand`; `crates/arm_builder/src/
mean_bones.rs`, `write_fit_inputs`), those readers take the variant's bones and carried landmarks instead, in the same
atlas axes and millimetres. Unset, everything reads the atlas as before (the committed outputs are unchanged).

- `world`: the mean bones as placed in the arm, unseated (the fits apply the seated elbow, `elbow-seated.json`,
  themselves, as on the atlas).
- `hand`: the same pulled back by the hand's rigid move onto the mean radius (`atlas_map.json`, `hand`): the frame in
  which the builder seats the atlas carpus before moving it with the hand, so the carpal seat's translations solved
  there go into a seating file unchanged.

Standard library only (numpy optional, for `hand_pullback`).
"""
import json
import os

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
ENV = "KENOMA_BONES"
STAGE3 = os.path.join(ROOT, "models", "imaging", "multis-invitro", "shape", "stage3")
PLACED = os.path.join(ROOT, "tools", "research", "ownmesh3", "out", "placed_measure.json")
# world = W atlas (crates/arm_builder/src/atlas.rs)
W = [[0.0, -1.0, 0.0], [0.0, 0.0, 1.0], [-1.0, 0.0, 0.0]]


def directory():
    """The variant's fit-input directory, or None (the atlas)."""
    found = os.environ.get(ENV)
    if not found:
        return None
    found = os.path.abspath(found if os.path.isabs(found) else os.path.join(ROOT, found))
    if not os.path.isdir(found):
        raise SystemExit(f"{ENV}={found}: no such directory (build the variant first)")
    return found


def frame():
    """`world`, `hand`, or None on the atlas."""
    found = directory()
    return None if found is None else os.path.basename(found.rstrip(os.sep))


def obj_path(fid):
    """The variant's OBJ for atlas file `fid` when it replaces it, else None."""
    found = directory()
    if found is None:
        return None
    path = os.path.join(found, fid + ".obj")
    return path if os.path.exists(path) else None


def landmarks_path(default):
    """The variant's carried landmarks (the atlas file's schema: `landmarks`, `release4_mesh_m`), or `default`."""
    found = directory()
    return default if found is None else os.path.join(found, "landmarks.json")


def arm_path(name):
    """A model file of `models/arm/` (`elbow-seated.json`, `arm.json`, `bones/ulna.obj`, `elbow-druj.json`, ...):
    the variant's own, built beside its fit inputs (`models/arm/variants/mean-bones/`), when `KENOMA_BONES` is set.
    The fits' `--write` outputs go there too, so the committed model's files are never touched."""
    found = directory()
    if found is None:
        return os.path.join(ROOT, "models", "arm", name)
    return os.path.join(os.path.dirname(os.path.dirname(found)), name)


def hand_pullback():
    """The rotation (3x3, atlas axes) that carries a direction of the arm's world into the `hand` frame: identity in
    the `world` frame and on the atlas."""
    eye = [[1.0 if i == j else 0.0 for j in range(3)] for i in range(3)]
    if frame() != "hand":
        return eye
    with open(os.path.join(STAGE3, "atlas_map.json")) as fh:
        motion = json.load(fh)["hand"]["motion_world_mm"]
    rw = [row[:3] for row in motion[:3]]
    # R_atlas = W^T R_world W; the pull-back is its transpose
    wt = [[W[j][i] for j in range(3)] for i in range(3)]
    mul = lambda a, b: [[sum(a[i][k] * b[k][j] for k in range(3)) for j in range(3)] for i in range(3)]  # noqa: E731
    ra = mul(mul(wt, rw), W)
    return [[ra[j][i] for j in range(3)] for i in range(3)]


def elbow_end(default):
    """R24b's elbow-end relations of the bones in use: `default` (the atlas's row) on the atlas, the variant's own
    row (own-mesh stage 3's `measure_stage3.py`, the same rules on the seated mean bones) on the variant."""
    if directory() is None:
        return default
    with open(PLACED) as fh:
        return json.load(fh)
