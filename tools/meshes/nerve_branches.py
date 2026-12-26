#!/usr/bin/env python3
"""Lays the nerves' branches through the arm's tissue volume, for the dissection view.

Reads models/arm/nerves/branch-spec.toml (which says what each kind of place means), the labelled
volume models/arm/volume/arm-voxels.json, the nerve lines of models/arm/nerves/nerves.json, the
AnatomicMaps `human-nerves` annotations (Apache-2.0; git-ignored, sha256 checked by
nerves_from_annotations.py) and the atlas's bones, tendons, landmarks and basilic vein, and writes
models/arm/nerves/branches.json: each branch's points in the atlas's frame (mm), what tissue it runs
in, and how far any given place had to be moved to lie in that tissue.

    .tools/seg-env/bin/python3 -I tools/meshes/nerve_branches.py local/research-data/human-nerves \
        models/arm/nerves/branches.json

`--check` compares with the committed file instead of writing it. Needs numpy, scipy and scikit-image.

A stretch is the cheapest way over the volume's voxels, where a step costs its length times a number
for the tissue it is in (COST below). The numbers are choices: they only say what to prefer, and the
report of what each branch runs in shows what came of them.
"""
import importlib.util
import json
import os
import sys
import tomllib

import numpy as np
from scipy.ndimage import distance_transform_edt, gaussian_filter1d
from scipy.spatial import cKDTree
from skimage.graph import MCP_Geometric

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, "..", ".."))
NERVES = os.path.join(ROOT, "models", "arm", "nerves")
ATLAS = os.path.join(ROOT, "models", "atlas", "bodyparts3d")
BASILIC = os.path.join(ATLAS, "vessels_interim", "FJ2270_basilic_vein.obj")
METACARPALS = {"thumb": "first", "index finger": "second", "middle finger": "third", "ring finger": "fourth",
               "little finger": "fifth"}
FINGERS = {"thumb": "FJ1498", "index finger": "FJ1497", "middle finger": "FJ1497",
           "ring finger": "FJ1497", "little finger": "FJ1497"}  # the flexor tendon in front of each

CLOSED = np.inf
# What a millimetre costs in each kind of tissue; muscles named in `pierces` cost MUSCLE_PIERCED.
COST = {
    "deep": {"filler": 1.0, "fat": 1.0, "fascia": 3.0, "muscle": 8.0, "subcutaneous_fat": 20.0},
    "fat": {"filler": 1.5, "fat": 6.0, "fascia": 4.0, "muscle": CLOSED, "subcutaneous_fat": 1.0},
    "palm": {"filler": 1.0, "fat": 1.0, "fascia": 1.0, "muscle": 3.0, "subcutaneous_fat": 3.0},
}
MUSCLE_PIERCED = 1.5
MARGIN_MM = 45.0  # how far round the ends of a stretch its way is looked for
SKIN_MARGIN_MM = 2.0  # fat nearer the skin than this costs twice as much
BONE_MARGIN_MM = 2.5  # tissue nearer a bone than this costs three times as much: the nerve has a thickness
SMOOTH_MM = 4.0  # the voxels' steps are smoothed over this length
SPACING_MM = 2.0
SIDE_CLEARANCE_MM = 1.5  # a finger's nerve outside the corner of the bone


def load(name):
    spec = importlib.util.spec_from_file_location(name, os.path.join(HERE, name + ".py"))
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def read_json(*path):
    with open(os.path.join(*path)) as fh:
        return json.load(fh)


def obj_vertices(path):
    with open(path) as fh:
        return np.array([[float(c) for c in line.split()[1:4]] for line in fh if line.startswith("v ")])


def unit(v):
    return v / np.linalg.norm(v)


def to_atlas(world):
    """The model's world (m) to the atlas (mm): the inverse of nerves_from_annotations.world."""
    x, y, z = world
    return np.array([-1000.0 * z, -1000.0 * x, 1000.0 * y])


class Volume:
    def __init__(self):
        file = read_json(ROOT, "models", "arm", "volume", "arm-voxels.json")
        runs = np.array(file["runs"]).reshape(-1, 2)
        nx, ny, nz = file["size"]
        self.labels = np.repeat(runs[:, 0].astype(np.uint8), runs[:, 1]).reshape(nz, ny, nx)
        self.origin = np.array(file["origin_mm"])
        self.voxel = file["voxel_mm"]
        self.names = [entry["name"] for entry in file["labels"]]
        self.kinds = ["subcutaneous_fat" if e["name"] == "subcutaneous_fat" else e["kind"] for e in file["labels"]]
        bone = [i for i, kind in enumerate(self.kinds) if kind == "bone"]
        self.near_bone = distance_transform_edt(~np.isin(self.labels, bone)) < BONE_MARGIN_MM
        self.near_skin = distance_transform_edt(~np.isin(self.labels, [self.names.index("skin"), 0])) < SKIN_MARGIN_MM

    def index(self, p):
        return tuple(np.floor((np.asarray(p) - self.origin) / self.voxel).astype(int)[::-1])

    def centre(self, index):
        return (np.asarray(index)[..., ::-1] + 0.5) * self.voxel + self.origin

    def label_at(self, p):
        i = self.index(p)
        inside = all(0 <= a < n for a, n in zip(i, self.labels.shape))
        return self.names[self.labels[i]] if inside else "outside"

    def kind_at(self, p):
        return self.kinds[self.names.index(self.label_at(p))]

    def window(self, points):
        """The part of the volume within MARGIN_MM of the box round `points`: slices and their first index."""
        low = np.min(points, axis=0) - MARGIN_MM
        high = np.max(points, axis=0) + MARGIN_MM
        first = np.maximum(self.index(low), 0)
        last = np.minimum(self.index(high), np.array(self.labels.shape) - 1)
        return tuple(slice(a, b + 1) for a, b in zip(first, last)), first

    def costs(self, through, pierces, part):
        table = np.full(256, CLOSED)
        for i, (name, kind) in enumerate(zip(self.names, self.kinds)):
            table[i] = COST[through].get(kind, CLOSED)
            if name in pierces:
                table[i] = MUSCLE_PIERCED
        labels = self.labels[part]
        costs = table[labels]
        costs[(labels == self.names.index("subcutaneous_fat")) & self.near_skin[part]] *= 2.0
        costs[self.near_bone[part]] *= 3.0
        return costs

    def nearest(self, p, allowed, first):
        """The nearest voxel of `allowed`, a window from `first`, to p and how far p lies from it (mm)."""
        index = np.argwhere(allowed)
        points = self.centre(index + first)
        d = np.linalg.norm(points - p, axis=1)
        best = int(np.argmin(d))
        return tuple(index[best]), float(d[best])


class Places:
    """Finds the places a branch is laid through."""

    def __init__(self, volume, annotations_dir):
        self.volume = volume
        base = load("nerves_from_annotations")
        self.annotations = {
            nerve: {label: to_atlas(p) for label, p in labels.items()}
            for nerve, labels in self.all_annotations(base, annotations_dir).items()}
        self.lines = {line["name"]: line for line in read_json(NERVES, "nerves.json")["lines"]}
        marks = read_json(ATLAS, "landmarks.json")["landmarks"]
        self.marks = {m["landmark"]: 1000.0 * np.array(m["release4_mesh_m"]) for m in marks}
        up = unit(self.marks["humeral_head_centre"] - 0.5 * (self.marks["medial_epicondyle"] + self.marks["lateral_epicondyle"]))
        elbow = 0.5 * (self.marks["capitellum_centre"] + self.marks["trochlea_centre"])
        wrist = 0.5 * (self.marks["radial_styloid_tip"] + self.marks["ulnar_styloid_tip"])
        self.up = {"humerus": up, "forearm": unit(elbow - wrist)}
        self.radial = unit(self.marks["radial_styloid_tip"] - self.marks["ulnar_styloid_tip"])
        self.meshes = {e["structure"]: os.path.join(ATLAS, e["path"])
                       for e in read_json(ATLAS, "manifest.json")["elements"]
                       if e["release"] == "release4.0_isa_obj99"}
        self.files = {e["file_id"]: os.path.join(ATLAS, e["path"])
                      for e in read_json(ATLAS, "manifest.json")["elements"]
                      if e["release"] == "release4.0_isa_obj99"}
        self.built = {}
        self.seat = self.hand_seat()

    def hand_seat(self):
        """The bones that move when the model seats the hand, in groups, and each group's move: the app's rule
        (crates/kenoma_desktop/src/dissect/seat.rs), which carries these courses with the bones."""
        placed = {b["mesh"]: b for b in read_json(ROOT, "models", "arm", "arm.json")["carpus"]["seated"]}
        flip = np.array([[0.0, -1.0, 0.0], [0.0, 0.0, 1.0], [-1.0, 0.0, 0.0]])  # atlas to world axes
        groups = [([], np.eye(3), np.zeros(3))]
        for leader in ("FJ3361", "FJ3350"):
            b = placed[leader]
            groups.append(([], flip.T @ np.array(b["rotation"]) @ flip, 1000.0 * flip.T @ np.array(b["translation"])))
        for e in read_json(ATLAS, "manifest.json")["elements"]:
            if e["release"] != "release4.0_isa_obj99" or e["group"] != "bone":
                continue
            vertices = obj_vertices(os.path.join(ATLAS, e["path"]))
            b = placed.get(e["file_id"])
            if b is None:
                groups[0][0].append(vertices)
                continue
            shift = 1000.0 * flip.T @ np.array(b["translation"])
            turn = flip.T @ np.array(b["rotation"]) @ flip
            for points, r, t in groups[1:]:
                if np.allclose(r, turn, atol=1e-5) and np.allclose(t, shift, atol=1e-2):
                    points.append(vertices)
        return [(cKDTree(np.concatenate(points)), r, t) for points, r, t in groups]

    def unseated(self, p):
        """Where the atlas has the tissue that the seated hand carries to p."""
        p, at = np.asarray(p, float), np.asarray(p, float)
        for _ in range(20):
            share = np.array([(tree.query(at)[0] ** 2 + 64.0) ** -2 for tree, _, _ in self.seat])
            move = sum(s * (r @ at + t - at) for s, (_, r, t) in zip(share, self.seat)) / share.sum()
            at = p - move
        return at

    @staticmethod
    def all_annotations(base, directory):
        """As nerves_from_annotations reads them, with the unsided `Anterior branch of right …` too."""
        import urllib.parse
        base.annotations(directory)  # checks the file's sha256
        points = {}
        for item in read_json(directory, "nerve_point_annotations.json"):
            ident = urllib.parse.unquote(item["item"]["id"]).replace("__annotation/", "")
            nerve, label = ident.split("/", 1)
            if "right" in nerve.lower():
                points.setdefault(nerve, {})[label] = base.world(item["feature"]["geometry"]["coordinates"][0])
        return points

    def annotation(self, text):
        nerve, fragment = text.split("/", 1)
        found = [p for label, p in self.annotations[nerve].items() if fragment in label]
        if len(found) != 1:
            raise SystemExit(f"annotation `{text}` matched {len(found)} labels")
        return found[0]

    def height(self, p, level):
        """How far p lies up the bone from the landmark `level` names (mm)."""
        return (np.asarray(p) - self.marks[level["from"]]) @ self.up[level["along"]]

    def course(self, name):
        if name in self.built:
            return self.built[name]
        # The model's lines lie on its own seated hand.
        return np.array([self.unseated(to_atlas(s["at"])) for s in self.lines[name]["stations"]])

    def on(self, place):
        course = self.course(place["on"])
        if place.get("end"):
            return course[-1]
        if "station" in place:
            names = [s["name"] for s in self.lines[place["on"]]["stations"]]
            return course[names.index(place["station"])]
        level = place["level"]
        heights = self.height(course, level) - level["mm"]
        for a, b, ha, hb in zip(course, course[1:], heights, heights[1:]):
            if ha * hb <= 0 and ha != hb:
                return a + (b - a) * ha / (ha - hb)
        raise SystemExit(f"{place['on']} does not reach the level {level}")

    def heights(self, level, part=(slice(None),) * 3, corner=(0, 0, 0)):
        """The height of the voxels' centres over the landmark of `level`, in a window from `corner`."""
        nz, ny, nx = self.volume.labels[part].shape
        up, start = self.up[level["along"]], self.volume.centre(corner) - self.marks[level["from"]]
        along = [np.arange(n) * self.volume.voxel * u for n, u in zip((nx, ny, nz), up)]
        return start @ up + along[2][:, None, None] + along[1][None, :, None] + along[0][None, None, :]

    def hook_of_hamate(self):
        """The hamate's point furthest towards the palm: square to the forearm and to the styloids' line."""
        palm = np.cross(self.up["forearm"], self.radial)
        palm = palm if palm[1] < 0 else -palm
        bone = obj_vertices(self.meshes["hamate"])
        return bone[np.argmax(bone @ palm)]

    def point(self, place):
        """The place as a point (atlas, mm), before it is moved into the tissue it must lie in."""
        volume = self.volume
        if "annotation" in place:
            return self.annotation(place["annotation"])
        if "on" in place:
            return self.on(place)
        if "offset" in place:
            radial, distal = place["offset"]
            p = self.hook_of_hamate() + radial * self.radial - distal * self.up["forearm"]
            back = np.cross(self.up["forearm"], self.radial)
            back = back if back[1] > 0 else -back
            for step in np.arange(0.0, 30.0, 0.5):  # no depth is given: under the tendons, on this floor
                if any(word in volume.label_at(p + step * back) for word in place["floor"]):
                    return p + (step - 0.5) * back
            raise SystemExit(f"no {place['floor']} behind {place['offset']}")
        if "cleft" in place:
            thumbwards, other = place["cleft"]
            return 0.5 * (self.finger(thumbwards, "ulnar")[0] + self.finger(other, "radial")[0])
        if "near" in place:
            mark = self.marks[place["near"]]
            along = self.up["humerus"]
            inner = volume.labels == volume.names.index("subcutaneous_fat")
            band = np.abs(self.heights({"from": place["near"], "along": "humerus"})) < 1.0
            index = np.argwhere(inner & band & ~volume.near_skin)
            points = volume.centre(index)
            off = points - mark
            off = off - np.outer(off @ along, along)
            if place.get("front"):
                index, points, off = (a[off[:, 1] < 0] for a in (index, points, off))
            across = unit(self.marks["medial_epicondyle"] - self.marks["lateral_epicondyle"])
            if not place.get("straight"):
                sideways = np.abs(off @ across)
                towards = off @ across * (1 if place["near"] == "lateral_epicondyle" else -1)
                score = np.abs(sideways - place["mm"]) + np.where(towards < 0, 1e3, 0) + 0.01 * np.linalg.norm(off, axis=1)
            else:
                score = np.abs(np.linalg.norm(off, axis=1) - place["mm"])
            return points[int(np.argmin(score))]
        if "beside" in place:
            vein = obj_vertices(BASILIC)
            level = place["level"]
            ring = vein[np.abs(self.height(vein, level) - level["mm"]) < 2.0]
            return ring.mean(axis=0)
        if "behind" in place:
            if place["behind"] in volume.names:
                index = np.argwhere(volume.labels == volume.names.index(place["behind"]))
                points = volume.centre(index)
                middle = points.mean(axis=0)
            else:
                middle = obj_vertices(self.meshes[place["behind"]]).mean(axis=0)
            back = np.cross(self.up["forearm"], self.radial)
            back = back if back[1] > 0 else -back
            for step in np.arange(0.0, 60.0, 0.5):
                p = middle + step * back
                kind = volume.kind_at(p)
                if place["tissue"] == "deep" and kind != "bone":
                    return p + 3.0 * back  # off the bone, which the model re-poses, under the tendons
                if place["tissue"] == "fat" and kind == "subcutaneous_fat":
                    return p + 1.5 * back
            raise SystemExit(f"no {place['tissue']} behind {place['behind']}")
        if "front_of" in place:
            level = place["level"]
            band = np.abs(self.heights(level) - level["mm"]) < 1.0
            index = np.argwhere((volume.labels == volume.names.index(place["front_of"])) & band)
            middle = volume.centre(index).mean(axis=0)
            for step in np.arange(0.0, 30.0, 0.5):
                p = middle + step * np.array([0.0, -1.0, 0.0])
                if volume.label_at(p) != place["front_of"]:
                    return p
        if "muscle" in place:
            index = np.argwhere(volume.labels == volume.names.index(place["muscle"]))
            points = volume.centre(index)
            return points[int(np.argmin(np.linalg.norm(points - points.mean(axis=0), axis=1)))]
        raise SystemExit(f"no way to find {place}")

    def finger(self, name, side):
        """The knuckle's point and the points beyond it along one side of a finger: at the corner between each bone's palm side and its side, where
        the tendon's sheath ends, and clear of that sheath, its pulleys and the retinacular ligaments as they are drawn. Constructed: no measurement of the nerve's distance from the bone was found."""
        tendon = obj_vertices(self.files[FINGERS[name]])
        bones = ["knuckle", "proximal"] + (["distal"] if name == "thumb" else ["middle", "distal"])
        drawn = []
        for file in ("hand-ligaments", "finger-retinacula"):
            with open(os.path.join(ROOT, f"models/arm/ligaments/{file}.json"), encoding="utf-8") as fh:
                drawn += [b for b in json.load(fh)["bodies"] if b["id"].split("_")[-1] == name.split()[0] and any(part in b["id"] for part in ("pulley", "sheath", "retinacular"))]
        sheath = np.concatenate([np.array(b["points_mm"]) for b in drawn])
        points, palm = [], None
        previous = None
        for bone in bones:
            vertices = obj_vertices(self.meshes[
                f"{METACARPALS[name]} metacarpal" if bone == "knuckle" else f"{bone} phalanx of {name}"])
            middle = vertices.mean(axis=0)
            axis = np.linalg.svd(vertices - middle, full_matrices=False)[2][0]
            if previous is None:
                previous = self.marks["radial_styloid_tip"]
            axis = axis if axis @ (middle - previous) > 0 else -axis
            previous = middle
            along = (vertices - middle) @ axis
            if bone != "distal":
                level = middle + (0.4 * (along.max() - along.min()) if bone == "knuckle" else 0.0) * axis
                near = tendon[(np.abs((tendon - level) @ axis) < 3.0) & (np.linalg.norm(tendon - level, axis=1) < 18.0)]
                off = near.mean(axis=0) - middle
                palm = unit(off - (off @ axis) * axis)
            else:
                palm = unit(palm - (palm @ axis) * axis)
            across = np.cross(axis, palm)
            # Towards the thumb's side of the hand: the thumb's own nail faces that way, so its outer side is
            # the one away from the index finger.
            towards = self.radial if name != "thumb" else middle - self.marks["index_base"]
            across = across if across @ towards > 0 else -across
            across = across if side == "radial" else -across
            for share in {"knuckle": [0.9], "proximal": [0.08, 0.35, 0.65, 0.92], "middle": [0.1, 0.5, 0.9]}.get(bone, [0.15, 0.5]):
                level = along.min() + share * (along.max() - along.min())
                near = np.sort(np.abs(along - level))[8]  # the mesh is coarse near the joints
                ring = vertices[np.abs(along - level) <= max(2.0, near)] - middle
                off = sheath - middle
                beside = off[(np.abs(off @ axis - level) < 1.5) & (np.linalg.norm(off - (off @ axis)[:, None] * axis, axis=1) < 18.0)] @ across
                points.append(middle + level * axis + (np.max(ring @ palm)) * palm
                              + (max(np.max(ring @ across), beside.max(initial=-np.inf)) + SIDE_CLEARANCE_MM) * across)
        return np.array(points)


def smooth(points, fixed_mm=SMOOTH_MM, clear=None):
    """The course evenly spaced, with the voxels' steps smoothed out and its ends kept; where that would take
    it into a bone, a cartilage or a ligament of the volume `clear`, less smoothed."""
    def even(p, spacing):
        s = np.concatenate([[0.0], np.cumsum(np.linalg.norm(np.diff(p, axis=0), axis=1))])
        keep = np.concatenate([[True], np.diff(s) > 1e-9])
        count = max(2, int(round(s[-1] / spacing)) + 1)
        return np.stack([np.interp(np.linspace(0.0, s[-1], count), s[keep], p[keep, k]) for k in range(3)], axis=1)

    fine = even(points, 0.5)
    pad = int(4 * fixed_mm / 0.5)
    before = 2 * fine[0] - fine[1:pad + 1][::-1] if len(fine) > pad else np.repeat(fine[:1], pad, axis=0)
    after = 2 * fine[-1] - fine[-pad - 1:-1][::-1] if len(fine) > pad else np.repeat(fine[-1:], pad, axis=0)
    padded = np.concatenate([before, fine, after])
    rounded = gaussian_filter1d(padded, fixed_mm / 0.5, axis=0)[len(before):len(before) + len(fine)]
    rounded[0], rounded[-1] = fine[0], fine[-1]
    if clear is not None:
        shut = np.array([clear.kind_at(p) in ("bone", "cartilage", "ligament") for p in rounded], float)
        if shut.any():
            back = np.minimum(1.0, 3.0 * gaussian_filter1d(shut, 4.0))[:, None]
            rounded = fine * back + rounded * (1.0 - back)
    return even(rounded, SPACING_MM)


def lay(branch, places):
    """One branch's points and what had to be moved to lay it."""
    volume = places.volume
    course, moved = [], []
    here = places.point(branch["via"][0])
    stops = branch["via"][1:]
    if "finger" in stops[-1]:
        # Beyond the knuckles the volume has no skin: the points are the finger's own.
        assert len(stops) == 1
        knuckle, *beyond = places.finger(stops[0]["finger"], stops[0]["side"])
        way = [here]
        straight = here + np.linspace(0.0, 1.0, 60)[:, None] * (beyond[0] - here)
        blocked = any(volume.kind_at(p) == "bone" for p in straight)
        if blocked or np.linalg.norm(knuckle - here) > 25.0:  # the others start at the clefts
            part, corner = volume.window([here, knuckle])
            costs = volume.costs("palm", [], part)
            (start, _), (end, off) = (volume.nearest(p, np.isfinite(costs), corner) for p in (here, knuckle))
            if off > 1.0:
                moved.append({"place": "knuckle", "mm": round(off, 1)})
            search = MCP_Geometric(costs)
            search.find_costs([start], [end])
            way.extend(volume.centre(np.array(search.traceback(end)) + corner))
        return smooth(np.concatenate([way, beyond]), clear=volume), moved
    first = here
    fat_label, fascia_label = (volume.names.index(n) for n in ("subcutaneous_fat", "deep_fascia"))
    k = 0
    while k < len(stops):
        stop = stops[k]
        pierce = stop.get("pierce", False)
        after = stops[k + 1] if pierce else stop
        goal = places.point(after)
        part, corner = volume.window([here, goal])
        labels = volume.labels[part]
        costs = volume.costs(stop["through"], stop.get("pierces", []), part)
        start, off = volume.nearest(here, np.isfinite(costs), corner)
        if off > 1.0:
            moved.append({"place": "start" if k == 0 else f"stretch {k + 1}", "mm": round(off, 1)})
        there = MCP_Geometric(costs)
        reach, _ = there.find_costs([start])
        beyond = volume.costs(after["through"], after.get("pierces", []), part) if pierce else costs
        allowed = np.isfinite(beyond)
        if after["through"] == "fat":
            allowed &= labels == fat_label
        end, off = volume.nearest(goal, allowed, corner)
        if off > 1.0:
            moved.append({"place": f"stop {k + (2 if pierce else 1)}", "mm": round(off, 1)})
        if pierce:
            onward = MCP_Geometric(beyond)
            rest, _ = onward.find_costs([end])
            total = np.where(labels == fascia_label, reach + rest, np.inf)
            if "between" in stop:
                height = places.heights(stop["between"], part, corner)
                low, high = stop["between"]["mm"]
                total[(height < low) | (height > high)] = np.inf
            crossing = np.unravel_index(np.argmin(total), total.shape)
            if not np.isfinite(total[crossing]):
                raise SystemExit(f"{branch['id']}: nowhere to cross the fascia")
            path = list(there.traceback(crossing)) + list(onward.traceback(crossing))[::-1][1:]
        else:
            if not np.isfinite(reach[end]):
                raise SystemExit(f"{branch['id']}: no way to stop {k + 1}")
            path = there.traceback(end)
        k += 2 if pierce else 1
        points = volume.centre(np.array(path) + corner)
        course.extend(points if not course else points[1:])
        here = points[-1]
    points = np.array(course)
    if "on" in branch["via"][0]:
        points = np.concatenate([[first], points])  # joined to the nerve it leaves
    return smooth(points, clear=volume), moved


def main():
    arguments = [a for a in sys.argv[1:] if a != "--check"]
    directory, out = arguments
    with open(os.path.join(NERVES, "branch-spec.toml"), "rb") as fh:
        spec = tomllib.load(fh)
    volume = Volume()
    places = Places(volume, directory)
    index_base = obj_vertices(places.meshes["proximal phalanx of index finger"]).mean(axis=0)
    places.marks["index_base"] = index_base
    bones = [(e["structure"], cKDTree(obj_vertices(os.path.join(ATLAS, e["path"]))))
             for e in read_json(ATLAS, "manifest.json")["elements"]
             if e["release"] == "release4.0_isa_obj99" and e["group"] == "bone"]
    digital = spec["digital_diameter_mm"]
    branches = []
    for branch in spec["branch"]:
        points, moved = lay(branch, places)
        places.built[branch["id"]] = points
        fine = np.concatenate([a + (b - a) * np.linspace(0, 1, 7)[:-1, None] for a, b in zip(points, points[1:])] + [points[-1:]])
        kinds = [volume.kind_at(p) for p in fine]
        share = {k: round(kinds.count(k) / len(kinds), 2) for k in sorted(set(kinds))}
        entry = {"id": branch["id"], "name": branch["name"]}
        for key in ("parent", "called", "feels", "page"):
            if key in branch:
                entry[key] = branch[key]
        entry["deep"] = not any(v.get("through") == "fat" for v in branch["via"])
        finger = branch["via"][-1].get("finger")
        if finger in digital:
            entry["diameter_mm"], entry["diameter_source"] = digital[finger], digital["source"]
        elif "diameter" in branch:
            entry["diameter_mm"], entry["diameter_source"] = branch["diameter"]["mm"], branch["diameter"]["source"]
        said = [{"of": "course", "kind": "described", "source": "gray1918",
                 "note": f"Page {branch['page']}, where it is the \u201c{branch['called']}\u201d."}]
        if any("annotation" in v for v in branch["via"]):
            said.append({"of": "ends", "kind": "annotated", "source": "anatomicmaps2024",
                         "note": "Textbook-placed points, moved where they lay in the wrong tissue: "
                                 + (", ".join(f"{m['place']} by {m['mm']} mm" for m in moved) or "none") + "."})
        said += [{"of": "place", "kind": v["kind"], "source": v["source"], "note": v["note"]}
                 for v in branch["via"] if "note" in v]
        if finger:
            said.append({"of": "side of the finger", "kind": "constructed", "source": "",
                         "note": "Laid along the corner between the finger bones' palm side and their side, beside the "
                                 "tendon. How far the nerve lies from the bone was not found measured."})
        if "diameter_mm" in entry:
            said.append({"of": "thickness", "kind": "measured", "source": entry.pop("diameter_source"),
                         "note": f"{entry['diameter_mm']} mm across, on average."})
        entry["provenance"] = said
        entry["runs_in"] = share
        entry["moved_mm"] = moved
        entry["points_mm"] = [[round(float(c), 1) for c in p] for p in points]
        branches.append(entry)
        nearest = min(((tree.query(fine)[0].min(), name) for name, tree in bones))
        length = np.linalg.norm(np.diff(points, axis=0), axis=1).sum()
        print(f"{branch['id']:40s} {length:5.0f} mm  {share}  moved {[(m['place'], m['mm']) for m in moved]}  "
              f"nearest bone {nearest[0]:.1f} mm {nearest[1]}")
    text = json.dumps({
        "description": "Courses of the nerves' branches for the dissection view, atlas frame, mm. No calculation reads them.",
        "generated_by": "tools/meshes/nerve_branches.py", "spec": "models/arm/nerves/branch-spec.toml",
        "annotations": "anatomicmaps2024", "courses": "gray1918", "branches": branches}, indent=1) + "\n"
    if "--check" in sys.argv:
        with open(out) as fh:
            if fh.read() != text:
                raise SystemExit(f"{out} differs from what the inputs give")
        print("branches: the committed file is what the inputs give")
        return
    with open(out, "w") as fh:
        fh.write(text)


if __name__ == "__main__":
    main()
