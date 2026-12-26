#!/usr/bin/env python3
"""Stretches the bursae of the shoulder and elbow over what they lie on, for the dissection view.

Reads models/arm/ligaments/bursa-spec.toml (sizes, and who measured them), the atlas and the shoulder's drawn ligaments,
and writes models/arm/ligaments/bursae.json: each body's surface in the atlas's frame (mm).

    .tools/seg-env/bin/python3 -I tools/meshes/bursae.py models/arm/ligaments/bursae.json

`--check` compares with the committed file instead of writing it. Needs numpy, scipy and scikit-image.
"""
import importlib.util
import json
import os
import sys
import tomllib

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
SPEC = "models/arm/ligaments/bursa-spec.toml"
RINGS, SPOKES = 22, 72
THIN = 0.5  # how thick a bursa is drawn that is too thin to be measured, mm
CLEAR = 0.15  # how far a face stays off what is next to it, mm


def load(name):
    spec = importlib.util.spec_from_file_location(name, os.path.join(HERE, name + ".py"))
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


lay = load("shoulder_ligaments")
unit = lay.unit


class Layers:
    """The surfaces about the bursae, and where a straight line meets them."""

    def __init__(self):
        self.of, self.id = {}, {}
        for e in lay.base.read_json(lay.base.ATLAS, "manifest.json")["elements"]:
            if e["release"] == "release4.0_isa_obj99" and "left" not in e["concept_name"].lower():
                self.of.setdefault(e["structure"], os.path.join(lay.base.ATLAS, e["path"]))
                self.id.setdefault(e["structure"], e["file_id"])
        self.of["ulna"] = os.path.join(HERE, "../../models/arm/bones/ulna.obj")
        self.read = {}
        for body in lay.base.read_json(HERE, "../../models/arm/ligaments/shoulder-ligaments.json")["bodies"]:
            self.read[body["id"]] = np.array(body["points_mm"], float), np.array(body["triangles"])

    def mesh(self, name):
        if name not in self.read:
            self.read[name] = lay.nerves.mesh(self.of[name])
        return self.read[name]

    def about(self, names, middle, reach):
        """The triangles of some structures within `reach` of a place, as corners and sides."""
        found = []
        for name in names:
            v, f = self.mesh(name)
            corners = v[f]
            near = np.linalg.norm(corners - middle, axis=2).min(axis=1) < reach
            found.append(corners[near])
        corners = np.concatenate([np.zeros((0, 3, 3)), *found])
        return corners[:, 0], corners[:, 1] - corners[:, 0], corners[:, 2] - corners[:, 0]


def meets(triangles, start, way):
    """How far along a line each of the triangles on it lies."""
    a, one, two = triangles
    across = np.cross(way, two)
    size = np.einsum("ij,ij->i", one, across)
    flat = np.abs(size) < 1e-12
    size = np.where(flat, 1.0, size)
    off = start - a
    u = np.einsum("ij,ij->i", off, across) / size
    turned = np.cross(off, one)
    v = (turned @ way) / size
    far = np.einsum("ij,ij->i", two, turned) / size
    return far[~flat & (u >= 0) & (v >= 0) & (u + v <= 1)]


def outline(power):
    """Places in a round shape of half-breadth 1, from its middle to its edge; the higher the power, the squarer."""
    turn = 2 * np.pi * np.arange(SPOKES) / SPOKES
    far = (np.abs(np.cos(turn)) ** power + np.abs(np.sin(turn)) ** power) ** (-1.0 / power)
    ring = np.linspace(0, 1, RINGS + 1)[1:, None]
    return ring * far * np.cos(turn), ring * far * np.sin(turn)


def stretch(floor, roof, thickness):
    """A sheet drawn tight over its floor: nowhere below it, and under the roof where there is room for both."""
    lowest = floor + CLEAR + 0.5 * thickness
    highest = roof - CLEAR - 0.5 * thickness
    highest = np.where(np.isfinite(floor), np.maximum(highest, lowest), highest)
    known = np.isfinite(lowest)
    level = np.where(known, lowest, np.nanmean(np.where(known, lowest, np.nan)))
    lowest = np.where(known, lowest, -np.inf)
    for turn in range(640):
        inner = np.concatenate([np.full((1, SPOKES), level[0].mean()), level[:-1]])
        outer = np.concatenate([level[1:], 2 * level[-1:] - level[-2:-1]])
        mean = 0.25 * (inner + outer + np.roll(level, 1, axis=1) + np.roll(level, -1, axis=1))
        level = np.maximum(mean, lowest)
        if turn < 600:  # the last rounds take out the creases that the roof's edges press into it
            level = np.minimum(level, highest)
    return level, level[0].mean()


def sac(starts, ways, start, way, level, middle, thickness):
    """A closed flat sac about a sheet, its two walls meeting at the edge."""
    ring = np.arange(1, RINGS + 1)[:, None] / RINGS
    half = 0.5 * thickness * np.sqrt(1.0 - ring ** 12)
    faces, sheets = [], []
    for side in (1.0, -1.0):
        sheets.append((starts + (level + side * half)[..., None] * ways).reshape(-1, 3))
    # The two walls share the outermost ring.
    n = RINGS * SPOKES
    points = np.concatenate([sheets[0], sheets[1][: n - SPOKES], [start + (middle + 0.5 * thickness) * way, start + (middle - 0.5 * thickness) * way]])
    on = lambda wall, i, j: (n + i * SPOKES if wall and i < RINGS - 1 else i * SPOKES) + j % SPOKES
    for wall in (0, 1):
        pole = len(points) - 2 + wall
        for j in range(SPOKES):
            made = [[pole, on(wall, 0, j), on(wall, 0, j + 1)]]
            for i in range(RINGS - 1):
                p, q, r, s = on(wall, i, j), on(wall, i + 1, j), on(wall, i + 1, j + 1), on(wall, i, j + 1)
                made += [[p, q, r], [p, r, s]]
            faces += [f[::-1] for f in made] if wall else made
    return lay.outward(points, np.array(faces))


def spread_over(sheet):
    """The sheet's own area."""
    a, b = sheet[:-1], sheet[1:]
    c, d = np.roll(a, -1, axis=1), np.roll(b, -1, axis=1)
    return 0.5 * (np.linalg.norm(np.cross(b - a, d - a), axis=2).sum() + np.linalg.norm(np.cross(d - a, c - a), axis=2).sum())


def main():
    out, = [a for a in sys.argv[1:] if not a.startswith("--")]
    with open(os.path.join(HERE, "../..", SPEC), "rb") as fh:
        spec = tomllib.load(fh)
    layers = Layers()
    bodies = []

    def add(key, starts, ways, start, way, under, over, reach, thickness, said):
        s = spec[key]
        floor, roof = layers.about(under, start, reach), layers.about(over, start, reach)
        low, high = np.full(starts.shape[:2], np.nan), np.full(starts.shape[:2], np.inf)
        for i in np.ndindex(low.shape):
            at = meets(floor, starts[i], ways[i])
            at = at[at > 0]
            if len(at):
                low[i] = at.max()
            at = meets(roof, starts[i], ways[i])
            at = at[at > (low[i] if np.isfinite(low[i]) else 0) - 3.0]
            if len(at):
                high[i] = at.min()
        # A ridge of the floor between two lines is met by neither: the sheet clears a little of what its neighbours meet.
        ridge = np.nan_to_num(low, nan=-np.inf)
        ridge = np.max([ridge, np.roll(ridge, 1, axis=1), np.roll(ridge, -1, axis=1), np.concatenate([ridge[:1], ridge[:-1]]), np.concatenate([ridge[1:], ridge[-1:]])], axis=0)
        level, middle = stretch(np.minimum(ridge, low + 1.0), high, thickness)
        sheet = starts + level[..., None] * ways
        vertices, faces = sac(starts, ways, start, way, level, middle, thickness)
        sunk = np.nanmax(low - level + 0.5 * thickness)
        raised = np.nanmax(np.where(np.isfinite(high), level + 0.5 * thickness - high, -np.inf))
        long = [np.linalg.norm(np.diff(np.concatenate([sheet[::-1, j], sheet[:, j + SPOKES // 2]]), axis=0), axis=1).sum() for j in (0, SPOKES // 4)]
        print(f"{key:15s} {long[0]:5.1f} by {long[1]:5.1f} mm over its floor, {spread_over(sheet) / 100:5.1f} cm2; at most {sunk:.1f} mm in what is under it and {raised:.1f} in what is over it")
        told = [{"of": "place", "kind": "described", "source": "gray1918", "note": f"Page {s['page']}: \u201c{s['text']}\u201d"},
                {"of": "size", "kind": "measured", "source": s["source"], "note": s["note"] + "."}, *said]
        if "other_source" in s:
            told.append({"of": "another study", "kind": "measured", "source": s["other_source"], "note": s["other_note"] + "."})
        told.append({"of": "shape", "kind": "judged", "source": "", "note": s["chosen"]})
        place = ["scapula", "humerus"] if s["region"] == "shoulder" else ["humerus", "radius"]
        bodies.append({"id": f"{key}_bursa", "name": s["name"], "kind": "bursa", "bones": place, "seated": s["region"] == "elbow", "lies_on": [layers.id[name] for name in under if name in layers.id], "provenance": told, **lay.write(vertices, faces), "along": []})

    def flat(middle, way, up, across, along, power=2.5):
        """Lines side by side along `way`, through a flat outline about a place."""
        way = unit(np.asarray(way, float))
        side = unit(np.cross(up, way))
        up = np.cross(way, side)
        x, y = outline(power)
        starts = middle + 0.5 * across * x[..., None] * side + 0.5 * along * y[..., None] * up
        return starts, np.broadcast_to(way, starts.shape), middle, way

    # The large one of the shoulder, laid round the head of the humerus.
    s = spec["subacromial"]
    v = layers.mesh("humerus")[0]
    top = v[v[:, 2] > v[:, 2].max() - 15.0]
    head = v[(v[:, 2] > v[:, 2].max() - 35.0) & (v[:, 0] > np.median(top[:, 0]))]
    centre = np.linalg.lstsq(np.c_[2 * head, np.ones(len(head))], (head ** 2).sum(axis=1), rcond=None)[0][:3]
    blade = layers.mesh("scapula")[0]
    acromion = blade[(blade[:, 0] < centre[0] + 12.0) & (blade[:, 2] > centre[2] + 15.0)]
    corner = acromion[np.argmin(acromion[:, 0] + acromion[:, 1])]
    print(f"head's middle {centre.round(1)}; the acromion's front outer corner {corner.round(1)}")
    # Directions from the head's middle: outwards is towards the side, back is back; measured from straight over the corner.
    cuff = ["humerus", "supraspinatus", "infraspinatus", "teres minor", "subscapularis", "biceps brachii: long head", "glenohumeral_capsule"]
    cuff = [name for name in cuff if name in layers.of or name in layers.read]
    over = ["scapula", "clavicle", "deltoid: clavicular part", "deltoid: acromial part", "deltoid: spinal part", "coracoacromial"]
    to = corner - centre
    way = unit(to)
    x, y = outline(4.0)
    # The edges beside the acromion were measured at two places along it; between and beyond them they run straight on.
    back = 0.5 * s["front_to_back_mm"] * y + s["roof_back_mm"] - 0.5 * s["front_to_back_mm"]
    share = np.clip(back / s["roof_back_mm"], 0.0, 1.0)
    outwards = s["corner_out_mm"] + share * (s["middle_out_mm"] - s["corner_out_mm"])
    inwards = s["corner_in_mm"] + share * (s["middle_in_mm"] - s["corner_in_mm"])
    beside = 0.5 * (outwards - inwards) + 0.5 * (outwards + inwards) * x
    hind = unit(np.array([0.0, 1.0, 0.0]) - way[1] * way)
    side = np.cross(way, hind)
    side = side if side[0] < 0 else -side

    # How far it is over the floor from the corner, for lines going out from it every 7.5 degrees.
    angles, headings = np.radians(np.arange(0.0, 121.0, 4.0)), np.radians(np.arange(0.0, 360.0, 7.5))
    floor = layers.about(cuff, centre, 75.0)

    def heading(angle, turn):
        part = np.cos(turn)[..., None] * side + np.sin(turn)[..., None] * hind
        return np.cos(angle)[..., None] * way + np.sin(angle)[..., None] * part

    level = np.zeros((len(headings), len(angles)))
    for i, j in np.ndindex(level.shape):
        at = meets(floor, centre, heading(angles[j], headings[i]))
        level[i, j] = at.max() if len(at) and at.max() > 0 else np.nan
    level = np.where(np.isfinite(level), level, np.nanmedian(level))
    lowest = level.copy()
    for _ in range(100):  # drawn tight, as the sheet will be
        mean = 0.5 * (np.roll(np.pad(level, ((0, 0), (1, 1)), "edge"), 1, 1) + np.roll(np.pad(level, ((0, 0), (1, 1)), "edge"), -1, 1))[:, 1:-1]
        level = np.maximum(mean, lowest)
    places = level[..., None] * np.stack([np.stack([np.cos(angles), np.sin(angles)], axis=-1)] * len(headings))
    gone = np.concatenate([np.zeros((len(headings), 1)), np.cumsum(np.linalg.norm(np.diff(places, axis=1), axis=2), axis=1)], axis=1)

    def towards(beside, back):
        """The direction to a place that far over the floor from the acromion's corner."""
        far, turn = np.hypot(beside, back), np.arctan2(back, beside) % (2 * np.pi)
        row = turn / np.radians(7.5)
        before, share = np.floor(row).astype(int) % len(headings), row % 1.0
        angle = np.zeros(far.shape)
        for i in np.ndindex(far.shape):
            one, other = (np.interp(far[i], gone[k], angles) for k in (before[i], (before[i] + 1) % len(headings)))
            angle[i] = (1.0 - share[i]) * one + share[i] * other
        return heading(angle, turn)

    ways = towards(beside, back)
    mid = np.array(0.5 * (0.5 * (s["corner_out_mm"] + s["middle_out_mm"]) - 0.5 * (s["corner_in_mm"] + s["middle_in_mm"]))), np.array(s["roof_back_mm"] - 0.5 * s["front_to_back_mm"])
    add("subacromial", np.broadcast_to(centre, ways.shape), ways, centre, towards(*mid), cuff, over, 75.0, s["thickness_mm"],
        [{"of": "thickness", "kind": "measured", "source": s["thickness_source"], "note": s["thickness_note"] + "."}])

    # Under the subscapularis: on the front of the neck of the shoulder blade, beside the socket's front rim.
    s = spec["subscapular"]
    socket = lay.Shoulder()
    front = np.atleast_2d(socket.rim(np.array([3.0])))[0]
    middle, face, twelve, three = socket.socket()
    muscle = layers.mesh("subscapularis")[0]
    beside = muscle[np.abs((muscle - front) @ -face - 0.5 * s["across_mm"]) < 0.5 * s["across_mm"]]
    top = ((beside - front) @ twelve).max()
    place = front - 0.5 * s["across_mm"] * face + (top - 0.5 * s["along_mm"]) * twelve
    add("subscapular", *flat(place - 25.0 * three, three, twelve, s["across_mm"], s["along_mm"]), ["scapula", "glenohumeral_capsule"], ["subscapularis"], 60.0, THIN, [])

    # Under the tendon that hangs from the coracoid's tip, on the subscapularis.
    s = spec["coracobrachial"]
    hook = blade[(blade[:, 0] > -145.0) & (blade[:, 1] < centre[1] - 5.0)]
    tip = hook[np.argmin(hook[:, 1])]
    muscle = lay.Bone(*layers.mesh("subscapularis"))
    front = muscle.points[muscle.out[:, 1] < -0.5]
    under = front[np.argmin(np.linalg.norm(front - tip, axis=1))]
    here = np.linalg.norm(front - under, axis=1) < 0.5 * s["along_mm"]
    forward = unit(muscle.out[muscle.out[:, 1] < -0.5][here].mean(axis=0))
    up = unit(np.array([0.0, 0.0, 1.0]) - forward[2] * forward)
    place = under + (s["above_tip_mm"] - 0.5 * s["along_mm"]) * up - 8.0 * forward
    print(f"the coracoid's tip {tip.round(1)}")
    add("coracobrachial", *flat(place, forward, up, s["across_mm"], s["along_mm"]), ["subscapularis"],
        ["coracobrachialis", "biceps brachii: short head", "scapula"], 60.0, THIN, [])

    # Between the biceps tendon and the radius: where the two come closest.
    s = spec["bicipitoradial"]
    radius_bone = lay.Bone(*layers.mesh("radius"))
    tendon = np.concatenate([layers.mesh(f"biceps brachii: {head}")[0] for head in ("long head", "short head")])
    tendon = tendon[tendon[:, 2] < tendon[:, 2].min() + 25.0]
    high, facing = radius_bone.height(tendon)
    close = high < np.percentile(high, 15)
    place, facing = tendon[close].mean(axis=0), unit(facing[close].mean(axis=0))
    print(f"the biceps meets the radius at {place.round(1)}, facing {facing.round(2)}, {high.min():.1f} mm off at the least")
    add("bicipitoradial", *flat(place - 12.0 * facing, facing, np.array([0.0, 0.0, 1.0]), s["across_mm"], s["along_mm"]), ["radius"],
        ["biceps brachii: long head", "biceps brachii: short head"], 40.0, THIN, [])

    # Over the triangle at the back of the olecranon.
    v = layers.mesh("ulna")[0]
    ulna = lay.Bone(*layers.mesh("ulna"))
    high = v[:, 2].max()
    behind = ulna.points[(ulna.points[:, 2] > high - 45.0) & (ulna.out[:, 1] > 0.75)]
    edges = []
    for z in np.arange(high - 1.0, high - 45.0, -1.0):
        row = behind[np.abs(behind[:, 2] - z) < 1.0]
        edges.append((z, row[:, 0].min(), row[:, 0].max()))
    z, one, other = np.array(edges).T
    # It ends where the bone's back has narrowed to half its greatest breadth and runs on as the shaft's sharp edge.
    broad = other - one
    widest = int(np.argmax(broad[:15]))
    last = widest + int(np.argmax(broad[widest:] < 0.5 * broad[widest]))
    z, one, other = z[: last + 1], one[: last + 1], other[: last + 1]
    print(f"the olecranon's back: {broad[widest]:.0f} mm broad and {z[0] - z[-1]:.0f} long")
    middle = np.array([0.5 * (one[widest] + other[widest]), ulna.points[:, 1].min(), z[0] - 0.45 * (z[0] - z[-1])])
    middle[1] = behind[np.argmin(np.linalg.norm(behind[:, [0, 2]] - middle[[0, 2]], axis=1)), 1] - 10.0
    rim = np.concatenate([np.c_[one, z], np.c_[other, z][::-1]])
    rim = np.concatenate([np.linspace(a, b, 20, endpoint=False) for a, b in zip(rim, np.roll(rim, -1, axis=0))]) - middle[[0, 2]]
    turns, far = np.arctan2(rim[:, 1], rim[:, 0]), np.hypot(*rim.T)
    around = 2 * np.pi * np.arange(SPOKES) / SPOKES
    far = np.array([np.mean(far[np.abs((turns - t + np.pi) % (2 * np.pi) - np.pi) < np.radians(6)]) for t in around])
    far = 0.5 * far + 0.25 * (np.roll(far, 1) + np.roll(far, -1))
    ring = np.linspace(0, 1, RINGS + 1)[1:, None]
    starts = middle + ring[..., None] * far[:, None] * np.stack([np.cos(around), 0 * around, np.sin(around)], axis=-1)
    behind = np.array([0.0, 1.0, 0.0])
    add("olecranon", starts, np.broadcast_to(behind, starts.shape), middle, behind, ["ulna", "triceps brachii: long head", "triceps brachii: lateral head", "triceps brachii: medial head"], [], 45.0, THIN, [])

    text = json.dumps({"generated_by": "tools/meshes/bursae.py", "spec": SPEC, "frame": "the atlas's, mm: x to the subject's left, y back, z up", "bodies": bodies},
                      ensure_ascii=False, separators=(",", ":")) + "\n"
    if "--check" in sys.argv:
        with open(out, encoding="utf-8") as fh:
            if fh.read() != text:
                raise SystemExit(f"{out} differs from what the inputs give")
        print("bursae: the committed file is what the inputs give")
    else:
        with open(out, "w", encoding="utf-8") as fh:
            fh.write(text)


if __name__ == "__main__":
    main()
