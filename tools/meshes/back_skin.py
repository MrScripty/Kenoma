#!/usr/bin/env python3
"""Lays skin, fat and deep fascia over the back, the neck, the side of the chest and the armpit, for the dissection view.

Reads models/arm/volume/back-spec.toml (thicknesses, and who measured them), the arm's voxels, the atlas, the drawn
latissimus dorsi and the outline of the trunk, and writes models/arm/volume/back-voxels.json: labels for the voxels
round the trunk.

    .tools/seg-env/bin/python3 -I tools/meshes/back_skin.py models/arm/volume/back-voxels.json

The arm's volume wraps its skin round every muscle that reaches the trunk, also between the shoulder blade and the ribs.
Here arm and trunk are covered as one body, so that the skin lies only outside.

`--check` compares with the committed file instead of writing it. Needs numpy and scipy, and 12 GB of memory.
"""
import importlib.util
import json
import os
import sys
import tomllib

import numpy as np
from scipy import ndimage
from scipy.spatial import ConvexHull

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.join(HERE, "../..")
SPEC = "models/arm/volume/back-spec.toml"
LOW, HIGH = np.array([-252.0, -244.0, 860.0]), np.array([20.0, 60.0, 1540.0])
BLEND = (12.0, 40.0)  # from how near the trunk to how far from it the arm's own thicknesses take over, mm
TAUT = 12  # hollows between muscles narrower than twice this are spanned by the fascia, mm
EVEN = 40  # notches in the skin's edge narrower than twice this are filled, mm
LEAST = 1.0  # least fat between fascia and skin, mm: one voxel
LABELS = [
    {"name": "unchanged", "kind": "none", "tissue": "as the arm's volume has it", "source": ""},
    {"name": "outside", "kind": "outside", "tissue": "outside the body", "source": ""},
    {"name": "skin", "kind": "skin", "tissue": "skin of the back and the chest", "source": "wang2023skin"},
    {"name": "subcutaneous_fat", "kind": "fat", "tissue": "fat of the back and the chest", "source": "kruschitz2013"},
    {"name": "deep_fascia", "kind": "fascia", "tissue": "deep fascia of the back, the chest and the armpit", "source": "gray1918"},
    {"name": "axillary_fat", "kind": "fat", "tissue": "fat of the armpit between its muscles, the ribs and the fascia", "source": "gray1918"},
    {"name": "trunk_inside", "kind": "muscle", "tissue": "the trunk under its deep fascia", "source": "bodyparts3d-licence"},
]
# What is shown of the trunk, and so gets skin.
HUNG = ("scapula", "clavicle", "subscapularis", "supraspinatus", "infraspinatus", "teres_minor", "teres_major", "pectoralis_major_clavicular", "pectoralis_major_sternocostal", "pectoralis_major_abdominal")  # of the arm's volume, what lies on the trunk
SHOWN = ("trapezius", "pectoralis", "serratus anterior", "rhomboid", "infraspinatus", "teres m", "right clavicle", "right scapula", "levator scapulae")


def load(name):
    spec = importlib.util.spec_from_file_location(name, os.path.join(HERE, name + ".py"))
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


fingers, dorsi = load("finger_skin"), load("latissimus")
atlas = dorsi.Atlas()
SIZE = (HIGH - LOW).astype(int)


def far(mask):
    """How far each voxel is from a region, mm."""
    return ndimage.distance_transform_edt(~mask).astype(np.float32)


def spanned(mask):
    """The region with every hollow filled that a ball of radius TAUT does not reach into."""
    return far(far(mask) > TAUT) > TAUT


def body(meshes):
    found = np.zeros(SIZE, bool)
    for vertices, faces in meshes:
        found |= fingers.filled(vertices, faces, tuple(SIZE), LOW) | fingers.touched(vertices, faces, tuple(SIZE), LOW)
    return found


def named(words):
    return [dorsi.nerves.mesh(path) for word in words for path in atlas.files(word)]


def cut(mesh, level):
    vertices, faces = mesh
    if vertices[:, 2].min() > level or vertices[:, 2].max() < level:
        return np.zeros((0, 2))
    found = []
    for a, b in ((0, 1), (1, 2), (2, 0)):
        p, q = vertices[faces[:, a]], vertices[faces[:, b]]
        cross = (p[:, 2] - level) * (q[:, 2] - level) < 0
        p, q = p[cross], q[cross]
        found.append((p + ((level - p[:, 2]) / (q[:, 2] - p[:, 2]))[:, None] * (q - p))[:, :2])
    return np.concatenate(found)


def trunk():
    """What the trunk fills right of the midline: at every level the convex hull of the outline under latissimus dorsi, the
    breastbone and the costal cartilages; above the ribs, of the spine and trapezius."""
    with open(os.path.join(ROOT, "models/arm/muscles/trunk-wall.json")) as fh:
        levels = json.load(fh)["levels"]
    heights = np.array([level["z"] for level in levels])
    front, neck = named(("sternum", "manubrium", "costal cartilage")), named(("trapezius", "cervical vertebra"))
    x, y = np.meshgrid(*(LOW[k] + 0.5 + np.arange(SIZE[k]) for k in (0, 1)), indexing="ij")
    inside = np.zeros(SIZE, bool)
    for k in range(SIZE[2]):
        z = LOW[2] + k + 0.513
        nearest = int(np.argmin(np.abs(heights - z)))
        points = [cut(mesh, z) for mesh in (front if z < 1325 else neck)]
        if abs(heights[nearest] - z) < 2.0:
            points.append(np.array(levels[nearest]["outline"]))
        points = np.concatenate(points)
        points[:, 0] = np.minimum(points[:, 0], 0.0)
        if len(points) < 3 or np.ptp(points[:, 0]) < 1:
            continue
        # The hull's sides: a x + b y + c <= 0 within.
        inside[:, :, k] = np.all([a * x + b * y + c <= 0 for a, b, c in ConvexHull(points).equations], axis=0)
    return inside


def spread(sites, values, points):
    """Values between places, weighted by the inverse square of the distance."""
    weights = [1.0 / (np.sum((points - np.array(site)) ** 2, axis=-1) + 1.0) for site in sites]
    return sum(w * v for w, v in zip(weights, values)) / sum(weights)


def main():
    out, = [a for a in sys.argv[1:] if not a.startswith("--")]
    with open(os.path.join(ROOT, SPEC), "rb") as fh:
        spec = tomllib.load(fh)
    with open(os.path.join(ROOT, "models/arm/volume/arm-voxels.json"), encoding="utf-8") as fh:
        arm = json.load(fh)
    runs = np.array(arm["runs"]).reshape(-1, 2)
    nx, ny, nz = arm["size"]
    whole = np.repeat(runs[:, 0].astype(np.uint8), runs[:, 1]).reshape(nz, ny, nx).transpose(2, 1, 0)
    names = [label["name"] for label in arm["labels"]]
    was = np.full(SIZE, names.index("outside"), np.uint8)
    shift = (np.array(arm["origin_mm"]) - LOW).round().astype(int)
    span = [(max(0, s), min(SIZE[k], s + (nx, ny, nz)[k])) for k, s in enumerate(shift)]
    was[tuple(slice(a, b) for a, b in span)] = whole[tuple(slice(a - s, b - s) for (a, b), s in zip(span, shift))]
    number = {name: names.index(name) for name in ("outside", "skin", "subcutaneous_fat", "deep_fascia", "axillary_fat")}
    limb = ~np.isin(was, [number[n] for n in ("outside", "skin", "subcutaneous_fat", "deep_fascia")])
    limb_out = far(was != number["outside"]) - far(was == number["outside"])  # negative within the arm's own skin

    with open(os.path.join(ROOT, "models/arm/muscles/latissimus.json")) as fh:
        broad = json.load(fh)["bodies"][0]
    broad = body([(np.array(broad["points_mm"]), np.array(broad["triangles"]))])
    shown = body(named(SHOWN)) | broad
    right = (LOW[0] + 0.5 + np.arange(SIZE[0]) < 0.0)[:, None, None]
    hung = np.isin(was, [names.index(name) for name in HUNG])
    # Loose tissue goes with what it lies nearer to.
    firm = np.isin(was, [k for k, l in enumerate(arm["labels"]) if l["kind"] in ("bone", "muscle") and l["name"] not in HUNG])
    hung |= limb & ~firm & ~hung & (far(hung) < far(firm))
    chest = (trunk() | shown | hung) & right
    limb &= ~hung
    print("trunk and muscles", int(chest.sum()) // 1000, "cm3")

    centres = np.stack(np.meshgrid(*((LOW[k] + 0.5 + np.arange(SIZE[k])).astype(np.float32) for k in range(3)), indexing="ij"), axis=-1)
    sites = spec["fat"]["site"]
    fat = spread([s["at"] for s in sites], [s["men"] for s in sites], centres)
    skin = spec["skin"]
    hide = spread([skin["back_at"], skin["chest_at"]], [skin["back"], skin["chest"]], centres)
    height = centres[..., 2]
    del centres

    # The skin's outside: over the trunk and what the arm has near it by the thicknesses above, over the arm by its own.
    chest_far, limb_far = far(chest), far(limb)
    ease = np.clip((chest_far - BLEND[0]) / (BLEND[1] - BLEND[0]), 0, 1)
    ease = ease * ease * (3 - 2 * ease)
    hide = hide + ease * (skin["arm"] - hide)
    cover = spec["fascia"]["thickness"] + fat + hide
    over_limb = (1 - ease) * (limb_far - cover) + ease * limb_out
    over_chest = chest_far - cover
    solid = over_chest <= 0
    solid |= spanned(solid)
    solid |= over_limb <= 0

    # The fold of the armpit: below its dome arm and trunk stay two.
    armpit, room = spec["armpit"], spec["fascia"]["thickness"] + LEAST
    apart = (np.abs(over_limb - over_chest) < 2 * armpit["gap"]) & (np.minimum(limb_far, chest_far) > room + hide) & (height < armpit["dome"])
    # Above it, the hollow between them is spanned as well.
    solid |= spanned(solid) & (height >= armpit["dome"])
    free = ~solid | apart
    label, _ = ndimage.label(free)
    outside = label == label[0, 0, 0]
    del label, free
    solid = ~outside
    depth = far(outside)

    # The fascia lies over the muscles, and where they leave a hollow at the depth it has beside them.
    within = (limb | chest | (depth > cover + 1.5)) & (depth > hide + LEAST)
    within = within | (ndimage.binary_closing(within, iterations=3) & (depth > cover))
    fascia = within & (far(~within & right) <= spec["fascia"]["thickness"])

    covered = far(shown | hung | limb) < cover + spec["edge"]["beyond"]
    covered |= far(~(far(covered) <= EVEN)) > EVEN
    pit = within & ~chest & ~limb & (height < armpit["top"]) & (height > armpit["dome"] - 10)
    pit &= far(was == number["axillary_fat"]) < armpit["reach"]
    pit = ndimage.binary_opening(pit, iterations=2)
    new = np.full(SIZE, 1, np.uint8)
    new[solid] = 3
    new[solid & (depth <= hide)] = 2
    new[within] = 6
    new[pit] = 5
    new[fascia] = 4
    layer = np.isin(new, (2, 3, 4))
    new[layer & ~covered] = 1
    new[~right[:, 0, 0]] = 1
    # The arm's own inside stays, and so does all that is far from the trunk.
    new[(limb | hung) & ~fascia] = 0
    away = (ease >= 1.0) | ((was == number["outside"]) & (new == 1))
    new[away] = 0
    counts = {label["name"]: round(float((new == k).sum()) / 1000, 1) for k, label in enumerate(LABELS)}
    print("cm3", counts)

    flat = new.transpose(2, 1, 0).reshape(-1)
    starts = np.r_[0, np.flatnonzero(np.diff(flat)) + 1]
    lengths = np.diff(np.r_[starts, len(flat)])
    text = json.dumps({"schema": 1, "frame": arm["frame"], "licence": arm["licence"], "rules": SPEC, "origin_mm": LOW.tolist(), "voxel_mm": 1.0, "size": SIZE.tolist(), "labels": LABELS,
                       "runs": np.stack([flat[starts], lengths], axis=1).reshape(-1).tolist()}, ensure_ascii=False, separators=(",", ":")) + "\n"
    if "--check" in sys.argv:
        with open(out, encoding="utf-8") as fh:
            if fh.read() != text:
                raise SystemExit(f"{out} differs from what the inputs give")
        print("back skin: the committed file is what the inputs give")
    else:
        with open(out, "w", encoding="utf-8") as fh:
            fh.write(text)


if __name__ == "__main__":
    main()
