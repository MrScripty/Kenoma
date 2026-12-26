#!/usr/bin/env python3
"""Lays the nerves of the shoulder's muscles among the atlas's surfaces, for the dissection view.

Reads models/arm/nerves/shoulder-spec.toml (the nerves, what describes them and what was measured of them), the nerve
lines of models/arm/nerves/nerves.json, the AnatomicMaps `human-nerves` annotations (as nerve_branches.py does) and the
atlas's bones and muscles, and writes models/arm/nerves/shoulder-nerves.json: each nerve's points in the atlas's frame
(mm), and each measurement beside what the drawn course gives.

    .tools/seg-env/bin/python3 -I tools/meshes/shoulder_nerves.py local/research-data/human-nerves \
        models/arm/nerves/shoulder-nerves.json

`--check` compares with the committed file instead of writing it. Needs numpy, scipy and scikit-image.

The surfaces are filled into a 1 mm grid. A nerve is the cheapest way over the grid between its places: bones are closed,
a millimetre in a muscle costs MUSCLE and one in the gaps 1. The deep neck muscles are not in the atlas, so a course through
the neck is nearly straight. The numbers are choices.
"""
import importlib.util
import json
import os
import sys
import tomllib

import numpy as np
from scipy.ndimage import distance_transform_edt
from scipy.spatial import cKDTree
from skimage.graph import MCP_Geometric

HERE = os.path.dirname(os.path.abspath(__file__))
LOW, HIGH = np.array([-200.0, -230.0, 1080.0]), np.array([10.0, 30.0, 1480.0])
MUSCLE = 6.0
THROUGH = 1.5  # a muscle the nerve is said to run through or against
CLEAR_MM = 2.0  # the nerve's middle keeps this far from bone where it can
OPEN = ["trapezius: descending part", "trapezius: transverse part", "trapezius: ascending part"]


def load(name):
    spec = importlib.util.spec_from_file_location(name, os.path.join(HERE, name + ".py"))
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


base = load("nerve_branches")
unit = base.unit


def mesh(path):
    vertices, faces = [], []
    with open(path) as fh:
        for line in fh:
            if line.startswith("v "):
                vertices.append([float(c) for c in line.split()[1:4]])
            elif line.startswith("f "):
                ring = [int(t.split("/")[0]) - 1 for t in line.split()[1:]]
                faces += [[ring[0], ring[i], ring[i + 1]] for i in range(1, len(ring) - 1)]
    return np.array(vertices), np.array(faces)


def fill(vertices, faces, shape):
    """The voxels whose centres lie inside a surface. Crossings are counted along each axis and two of the three must
    agree: some surfaces have small holes, and one count alone would run a streak through them."""
    votes = np.zeros(shape, np.uint8)
    for turn in ((0, 1, 2), (1, 2, 0), (2, 0, 1)):
        votes += np.transpose(crossed(vertices[:, turn][faces], LOW[list(turn)], np.array(shape[::-1])[list(turn)]),
                              [turn[::-1].index(axis) for axis in (2, 1, 0)])
    return votes >= 2


def crossed(corners, low_corner, count):
    """Inside, by the crossings along the third axis: indexed third, second, first axis."""
    nx, ny, nz = count
    inside = np.zeros((nz, ny, nx), bool)
    crossings = {}
    for a, b, c in corners:
        low = np.maximum(np.ceil(np.minimum(np.minimum(a, b), c)[:2] - low_corner[:2] - 0.5), 0).astype(int)
        high = np.minimum(np.floor(np.maximum(np.maximum(a, b), c)[:2] - low_corner[:2] - 0.5), [nx - 1, ny - 1]).astype(int)
        if (low > high).any():
            continue
        area = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
        if area == 0.0:
            continue
        # A nudge keeps a line off the edges and corners the surface's round coordinates put on it.
        x, y = np.meshgrid(np.arange(low[0], high[0] + 1) + low_corner[0] + 0.5 + 1.3e-5,
                           np.arange(low[1], high[1] + 1) + low_corner[1] + 0.5 + 2.7e-5)
        u = ((x - a[0]) * (c[1] - a[1]) - (y - a[1]) * (c[0] - a[0])) / area
        v = ((b[0] - a[0]) * (y - a[1]) - (b[1] - a[1]) * (x - a[0])) / area
        for j, i in np.argwhere((u >= 0) & (v >= 0) & (u + v <= 1)):
            z = a[2] + u[j, i] * (b[2] - a[2]) + v[j, i] * (c[2] - a[2])
            crossings.setdefault((low[1] + j, low[0] + i), []).append(z)
    for (j, i), heights in crossings.items():
        heights.sort()
        for lower, upper in zip(heights[::2], heights[1::2]):
            first = max(int(np.ceil(lower - low_corner[2] - 0.5)), 0)
            last = min(int(np.floor(upper - low_corner[2] - 0.5)), nz - 1)
            inside[first:last + 1, j, i] = True
    return inside


class Shoulder:
    def __init__(self, annotations_dir):
        nerves = load("nerves_from_annotations")
        annotated = base.Places.all_annotations(nerves, annotations_dir)
        self.annotations = {n: {l: base.to_atlas(p) for l, p in labels.items()} for n, labels in annotated.items()}
        self.lines = {line["name"]: line for line in base.read_json(base.NERVES, "nerves.json")["lines"]}
        self.shape = tuple((HIGH - LOW).astype(int)[::-1])
        self.bone = np.zeros(self.shape, bool)
        self.muscle, self.vertices, self.names = np.zeros(self.shape, np.uint8), {}, [None]
        for e in base.read_json(base.ATLAS, "manifest.json")["elements"]:
            if e["release"] != "release4.0_isa_obj99" or e["group"] not in ("bone", "muscle"):
                continue
            vertices, faces = mesh(os.path.join(base.ATLAS, e["path"]))
            self.vertices[e["structure"]] = vertices
            if (vertices.max(axis=0) < LOW).any() or (vertices.min(axis=0) > HIGH).any():
                continue
            filled = fill(vertices, faces, self.shape)
            if e["group"] == "bone":
                self.bone |= filled
            else:
                self.names.append(e["structure"])
                self.muscle[filled & (self.muscle == 0)] = len(self.names) - 1
        self.muscle[self.bone] = 0
        self.to_bone = distance_transform_edt(~self.bone)
        marks = base.read_json(base.ATLAS, "landmarks.json")["landmarks"]
        self.head = next(1000.0 * np.array(m["release4_mesh_m"]) for m in marks if m["landmark"] == "humeral_head_centre")
        self.scapula()

    def scapula(self):
        """The bone's marks, from its surface."""
        s = self.vertices["scapula"]
        reach = np.linalg.norm(s - self.head, axis=1)
        facing = s[:, 0] > self.head[0]  # the socket lies towards the body from the head; the acromion does not
        low = s[:, 2] < self.head[2] + 22.0
        socket = s[facing & low & (reach < reach[facing & low].min() + 6.0)]
        self.socket = socket
        self.tubercle = socket[np.argmax(socket[:, 2])]
        middle = socket[np.abs(socket[:, 2] - socket[:, 2].mean()) < 5.0]
        self.back_rim = middle[np.argmax(middle[:, 1])]
        inner = s[s[:, 0] > s[:, 0].max() - 25.0]
        self.superior_angle = inner[np.argmax(inner[:, 2])]
        self.inferior_angle = s[np.argmin(s[:, 2])]

    def border(self, z):
        """The scapula's medial edge at a height."""
        s = self.vertices["scapula"]
        ring = s[np.abs(s[:, 2] - z) < 2.5]
        return ring[np.argmax(ring[:, 0])]

    def spine_level(self):
        """The height where the spine's root meets the medial edge: where the blade's edge is thickest front to back
        between its angles' levels, in the upper half."""
        s = self.vertices["scapula"]
        best = None
        for z in np.arange(self.superior_angle[2] - 12.0, 0.5 * (self.superior_angle[2] + self.inferior_angle[2]), -1.0):
            edge = self.border(z)
            near = s[(np.abs(s[:, 2] - z) < 2.5) & (s[:, 0] > edge[0] - 40.0)]
            depth = near[:, 1].max() - near[:, 1].min()
            if best is None or depth > best[0]:
                best = (depth, z)
        return best[1]

    def index(self, p):
        return tuple(np.clip(np.floor(np.asarray(p) - LOW).astype(int)[::-1], 0, np.array(self.shape) - 1))

    def centre(self, index):
        return np.asarray(index)[..., ::-1] + 0.5 + LOW

    def numbers(self, *words):
        return [i for i, n in enumerate(self.names) if n and any(w in n for w in words)]

    def annotation(self, text):
        nerve, fragment = text.split("/", 1)
        found = [p for label, p in self.annotations[nerve].items() if fragment in label]
        if not found:
            raise SystemExit(f"annotation `{text}` matched no label")
        return np.mean(found, axis=0)

    def station(self, line, name):
        return base.to_atlas(next(s["at"] for s in self.lines[line]["stations"] if s["name"] == name))

    def surface(self, words, side, near=None):
        """The free voxels just off a muscle on one side of it: `side` is a direction, or a function of the points."""
        inside = np.isin(self.muscle, self.numbers(*words))
        distance, nearest = distance_transform_edt(~inside, return_indices=True)
        shell = (distance > 0) & (distance <= 1.8) & ~self.bone & (self.muscle == 0)
        index = np.argwhere(shell)
        points = self.centre(index)
        away = points - self.centre(nearest[:, shell].T)
        return points[(away @ np.asarray(side, float)) > 0.3 * np.linalg.norm(away, axis=1)]

    def lay(self, places, through=()):
        """The cheapest way through the places, evenly spaced and smoothed; and how far each had to be moved."""
        cost = np.ones(self.shape)
        cost[self.muscle > 0] = MUSCLE
        cost[np.isin(self.muscle, self.numbers(*through))] = THROUGH if through else MUSCLE
        cost[self.to_bone < CLEAR_MM] *= 3.0
        cost[self.bone] = np.inf
        start = np.asarray(places[0], float)
        course, moved = [] if self.bone[self.index(start)] else [start], []
        for a, b in zip(places, places[1:]):
            box = np.sort([self.index(a), self.index(b)], axis=0)
            first = np.maximum(box[0] - 40, 0)
            part = tuple(slice(f, l + 41) for f, l in zip(first, box[1]))
            window = cost[part]
            free = np.argwhere(np.isfinite(window))
            ends = []
            for p in (a, b):
                d = np.linalg.norm(self.centre(free + first) - p, axis=1)
                ends.append(tuple(free[np.argmin(d)]))
                moved.append(float(d.min()))
            search = MCP_Geometric(window)
            search.find_costs([ends[0]], [ends[1]])
            course.extend(self.centre(np.array(search.traceback(ends[1])) + first))
        return base.smooth(np.array(course), clear=self), max(moved)

    def kind_at(self, p):
        """What `nerve_branches.smooth` asks: where not to smooth."""
        return "bone" if self.bone[self.index(p)] else "free"


def length(points):
    return float(np.linalg.norm(np.diff(points, axis=0), axis=1).sum())


def reaches(points, target):
    """The course's nearest point to a target, how far it is and how long the course is up to it."""
    fine = np.concatenate([a + (b - a) * np.linspace(0, 1, 9)[:-1, None] for a, b in zip(points, points[1:])] + [points[-1:]])
    d = np.linalg.norm(fine - target, axis=1)
    k = int(np.argmin(d))
    return fine[k], float(d[k]), length(fine[:k + 1])


def courses(at, spec):
    """Each nerve's course and what the measurements read on it."""
    measured = {n["id"]: {k: v["mm"] for k, v in n.get("measured", {}).items()} for n in spec["nerve"]}
    out = {}
    s = at.vertices["scapula"]
    trunk = at.station("axillary", "plexus (C5 posterior) 4")
    root = at.station("axillary", "plexus (C5 posterior) 1")
    cord = {"upper_subscapular": at.station("axillary", "plexus (C5 posterior) 5"),
            "lower_subscapular": at.station("radial", "posterior cord")}

    # Suprascapular: over the upper edge at its lowest point between the coracoid's root and the superior angle.
    edge = []
    for x in np.arange(at.tubercle[0] + 12.0, at.superior_angle[0] - 10.0, 1.0):
        ring = s[(np.abs(s[:, 0] - x) < 1.5) & (s[:, 1] < at.back_rim[1] + 25.0)]
        front = ring[ring[:, 2] > at.tubercle[2] - 40.0]
        # The blade's own upper edge, not the spine behind it.
        blade = front[front[:, 1] < front[:, 1].min() + 14.0]
        edge.append(blade[np.argmax(blade[:, 2])])
    edge = np.array(edge)
    notch = edge[np.argmin(edge[:, 2])] + np.array([0.0, 0.0, 2.5])  # and it comes to it from above
    # The free place at the measured distance from the socket's back rim that lies closest to the angle between the
    # neck and the spine's root: nearest to bone all round.
    away = np.linalg.norm(at.centre(np.indices(at.shape).reshape(3, -1).T) - at.back_rim, axis=1).reshape(at.shape)
    ring = np.argwhere((np.abs(away - measured["suprascapular"]["spinoglenoid_to_rim"]) < 0.8) & ~at.bone
                       & (at.to_bone < 3.0))
    ring = at.centre(ring)
    ring = ring[(ring[:, 1] > at.back_rim[1]) & (ring[:, 0] > at.back_rim[0]) & (ring[:, 2] > at.back_rim[2] - 5.0)
                & (ring[:, 2] < at.tubercle[2] + 5.0)]
    round_it = np.array([(at.to_bone[tuple(slice(max(i - 6, 0), i + 7) for i in at.index(p))] == 0).mean() for p in ring])
    corner = ring[int(np.argmax(round_it))]
    belly = at.centre(np.argwhere(np.isin(at.muscle, at.numbers("infraspinatus")) & (at.to_bone < 3.0)))
    far = belly.mean(axis=0)
    end = belly[np.argmin(np.linalg.norm(belly - (corner + (far - corner) / 3.0), axis=1))]
    points, moved = at.lay([trunk, notch + np.array([3.0, -3.0, 12.0]), notch, corner, end], ["supraspinatus", "infraspinatus"])
    out["suprascapular"] = points, moved, {
        "notch_to_supraglenoid_tubercle": float(np.linalg.norm(notch - at.tubercle)),
        "spinoglenoid_to_rim": float(np.linalg.norm(corner - at.back_rim))}

    # Subscapular: onto the muscle's front.
    front = at.surface(["subscapularis"], [0.6, -1.0, 0.0])
    height = np.percentile(front[:, 2], [1, 99])
    for name, share in (("upper_subscapular", 0.2), ("lower_subscapular", 0.4)):
        z = height[1] - share * (height[1] - height[0])
        band = front[np.abs(front[:, 2] - z) < 2.0]
        if name.startswith("upper"):
            entry = band[np.argmin(np.abs(band[:, 0] - 0.5 * (band[:, 0].min() + band[:, 0].max())))]
        else:  # as far from the cord as the nerve is long
            far = np.linalg.norm(band - cord[name], axis=1)
            entry = band[np.argmin(np.abs(far - measured[name]["length"]))]
        places = [cord[name], entry]
        if name.startswith("lower"):
            teres = at.centre(np.argwhere(np.isin(at.muscle, at.numbers("teres major"))))
            places.append(teres[np.argmin(np.linalg.norm(teres - teres.mean(axis=0), axis=1))])
        points, moved = at.lay(places, ["teres major"] if len(places) > 2 else [])
        out[name] = points, moved, {"length": reaches(points, entry)[2]}

    # Pectoral: the deep surface of pectoralis major at two distances: below the clavicle and from the breastbone's edge.
    clavicle = at.vertices["clavicle"]
    sternum = np.concatenate([at.vertices["sternum: manubrium"], at.vertices["sternum: body"]])
    edge_x = np.percentile(sternum[:, 0], 5)
    def behind(part, below, across):
        deep = at.surface([part], [0.0, 1.0, 0.0])
        under = np.array([clavicle[np.abs(clavicle[:, 0] - x) < 3.0][:, 2].min() for x in np.clip(
            deep[:, 0], clavicle[:, 0].min() + 3, clavicle[:, 0].max() - 3)])
        front_y = np.array([sternum[np.abs(sternum[:, 2] - z) < 4.0][:, 1].min() for z in np.clip(
            deep[:, 2], sternum[:, 2].min() + 4, sternum[:, 2].max() - 4)])
        chord = np.hypot(deep[:, 0] - edge_x, deep[:, 1] - front_y)
        off = np.hypot(under - deep[:, 2] - below, chord - across)
        k = int(np.argmin(off))
        return deep[k], float(under[k] - deep[k, 2]), float(chord[k])
    m = measured["lateral_pectoral"]
    first, a, b = behind("pectoralis major: clavicular", m["clavicular_below_clavicle"], m["clavicular_from_sternum"])
    second, c, d = behind("pectoralis major: sternocostal", m["sternocostal_below_clavicle"], m["sternocostal_from_sternum"])
    points, moved = at.lay([at.station("musculocutaneous", "plexus (C6 anterior) 6"), first, second])
    out["lateral_pectoral"] = points, moved, {"clavicular_below_clavicle": a, "clavicular_from_sternum": b,
                                              "sternocostal_below_clavicle": c, "sternocostal_from_sternum": d}
    m = measured["medial_pectoral"]
    entry, a, b = behind("pectoralis major: sternocostal", m["sternocostal_below_clavicle"], m["sternocostal_from_sternum"])
    points, moved = at.lay([at.station("ulnar", "medial cord"), entry], ["pectoralis minor"])
    out["medial_pectoral"] = points, moved, {"sternocostal_below_clavicle": a, "sternocostal_from_sternum": b}

    # Long thoracic: down the outer surface of serratus anterior to the sixth rib.
    meeting, waypoint = (at.annotation(t) for t in next(n for n in spec["nerve"] if n["id"] == "long_thoracic")["annotated"])
    sheet = at.vertices["serratus anterior"]
    def outermost(z):  # the nearest to the annotated point's line that the sheet has at every level
        band = sheet[(np.abs(sheet[:, 2] - z) < 6.0) & (np.abs(sheet[:, 1] - waypoint[1] - 12.0) < 10.0)]
        return band[np.argmin(band[:, 0])] - np.array([1.0, 0.0, 0.0])
    onto = outermost(waypoint[2])
    rib = at.vertices["right rib 6"]
    level = rib[np.argmin(rib[:, 0])][2]
    stops = [root, meeting, onto]
    for z in np.linspace(onto[2], level, 5)[1:]:
        stops.append(outermost(z))
    out["long_thoracic"] = *at.lay(stops, ["serratus anterior", "subscapularis"]), {}

    # Subclavius.
    leave, turn = (at.annotation(t) for t in next(n for n in spec["nerve"] if n["id"] == "subclavian")["annotated"])
    belly = at.centre(np.argwhere(np.isin(at.muscle, at.numbers("subclavius"))))
    middle = belly[np.argmin(np.linalg.norm(belly - belly.mean(axis=0), axis=1))]
    out["subclavian"] = *at.lay([trunk, leave, turn, middle], ["subclavius"]), {}

    # Dorsal scapular: in front of levator scapulae and the rhomboids, beside the blade's medial edge.
    m = measured["dorsal_scapular"]
    minor = at.vertices["rhomboid minor"]
    top = minor[minor[:, 0] < np.percentile(minor[:, 0], 15)][:, 2].max()
    def beside(words, z, off):
        edge = at.border(z)
        deep = at.surface(words, [0.0, -1.0, 0.0])
        band = deep[np.abs(deep[:, 2] - z) < 2.0]
        chord = np.where(band[:, 0] > edge[0], 1, -1) * np.linalg.norm((band - edge)[:, :2], axis=1)
        k = int(np.argmin(np.abs(chord - off)))
        return band[k], float(chord[k])
    levator = at.surface(["levator scapulae"], [0.0, -1.0, 0.0])
    gap = np.linalg.norm(levator - at.superior_angle, axis=1)
    k = int(np.argmin(np.abs(gap - m["at_superior_angle"]) + 0.2 * np.maximum(at.superior_angle[2] - levator[:, 2], 0)))
    spine = at.spine_level()
    rhomboids = ["rhomboid minor", "rhomboid major"]
    p1, a = beside(rhomboids, top - 1.0, m["at_rhomboid_minor"])
    p2, b = beside(rhomboids, spine, m["at_spine"])
    p3, c = beside(rhomboids, top - m["end_below_rhomboid_minor"], m["at_end"])
    stops = [levator[k], p1] + [p for p in sorted([p2, p3], key=lambda p: -p[2]) if p[2] >= p3[2] - 0.5]
    points, moved = at.lay([root] + stops)
    out["dorsal_scapular"] = points, moved, {
        "at_superior_angle": float(gap[k]), "at_rhomboid_minor": a, "at_spine": b, "at_end": c,
        "end_below_rhomboid_minor": float(top - p3[2])}

    # Accessory: the deep surface of trapezius from its front edge.
    m = measured["accessory"]
    descending = at.vertices["trapezius: descending part"]
    z = clavicle[clavicle[:, 0] < np.percentile(clavicle[:, 0], 35)][:, 2].max() + m["above_clavicle"]
    band = descending[np.abs(descending[:, 2] - z) < 3.0]
    enter = band[np.argmin(band[:, 1])]
    inner_end = at.border(spine) + np.array([0.0, 0.0, 10.0])  # measured from 1 cm above the spine's inner end
    under = at.surface(OPEN, [0.0, -1.0, 0.0])
    def beneath(z, off):
        band = under[np.abs(under[:, 2] - z) < 2.0]
        edge = at.border(z)
        chord = np.where(band[:, 0] > edge[0], 1, -1) * np.linalg.norm((band - edge)[:, :2], axis=1)
        k = int(np.argmin(np.abs(chord - off)))
        return band[k], float(chord[k])
    p1, a = beneath(inner_end[2], m["from_spine"])
    ascending = at.vertices["trapezius: ascending part"][:, 2]
    stops = [enter, p1]
    for z in np.linspace(inner_end[2], 0.5 * (ascending.min() + ascending.max()), 4)[1:]:
        stops.append(beneath(max(z, at.inferior_angle[2] + 3.0), m["from_spine"])[0] if z > at.inferior_angle[2] else
                     under[np.argmin(np.linalg.norm(under - (stops[-1] + [0, 0, z - stops[-1][2]]), axis=1))])
    out["accessory"] = *at.lay(stops), {"above_clavicle": float(m["above_clavicle"]), "from_spine": a}

    out.update(thoracodorsal(at, spec, cord["lower_subscapular"]))
    return out


def thoracodorsal(at, spec, cord):
    """The nerve of latissimus dorsi, on the muscle that latissimus.py builds: down the back wall of the armpit to its
    fork, and each branch to the muscle's deep face and on inside it."""
    built = load("latissimus")
    with open(os.path.join(built.MODELS, built.SPEC), "rb") as fh:
        muscle = built.Muscle(tomllib.load(fh))
    sheet = muscle.lay()  # steps from the origin to the humerus, strands from the top down
    thick = muscle.thickness(sheet)[0]
    deep = np.cross(np.gradient(sheet, axis=0), np.gradient(sheet, axis=1))
    deep /= np.linalg.norm(deep, axis=2)[..., None]
    inwards = -muscle.wall.out(sheet.reshape(-1, 3)).reshape(sheet.shape)
    deep *= np.sign((deep * inwards).sum(axis=2))[..., None]
    face = sheet + deep * thick[..., None] / 2
    body = base.read_json(built.MODELS, "arm/muscles/latissimus.json")["bodies"][0]
    filled = fill(np.array(body["points_mm"]), np.array(body["triangles"]), at.shape)
    at.names.append("latissimus dorsi")
    at.muscle[filled & (at.muscle == 0) & ~at.bone] = len(at.names) - 1

    nerve, branch = (next(n for n in spec["nerve"] if n["id"] == name) for name in ("thoracodorsal", "thoracodorsal_medial"))
    level = sheet[-1, :, 2].mean() - nerve["measured"]["fork_below_insertion"]["mm"]
    # At a level, the strand so far behind the front border, measured across the sheet.
    def strand(z):
        steps = np.argmin(np.abs(sheet[:, :, 2] - z), axis=0)
        ring = sheet[steps, np.arange(sheet.shape[1])]
        behind = np.cumsum(np.linalg.norm(np.diff(ring[::-1], axis=0), axis=1))
        k = sheet.shape[1] - 2 - int(np.argmin(np.abs(behind - nerve["behind_border"])))
        return steps[k], k
    step, k = strand(level)
    fork = face[step, k] + 3.0 * deep[step, k]

    neck = np.array([at.head[0] + 24.0, at.head[1], at.head[2] - 25.0])  # its inner side, below the head
    spine = at.vertices["thoracic vertebra 5"]
    spine = spine[np.argmax(spine[:, 1])]
    hip = muscle.atlas.of("hip bone")[0]
    crest = hip[np.argmax(hip[:, 2])]
    def share(place):  # how far along the way to that line, square to it
        line = unit(crest - spine)
        square = lambda p: np.linalg.norm((p - spine) - (p - spine) @ line * line)
        return 100.0 * (1.0 - square(place) / square(neck))

    def within(step, k):
        """On along the strand towards the origin, as deep as measured."""
        run = sheet[step::-1, k]
        gone = np.r_[0, np.cumsum(np.linalg.norm(np.diff(run, axis=0), axis=1))]
        depth = np.interp(gone, nerve["depth_at"], nerve["depth"])
        places = run + deep[step::-1, k] * ((depth - 0.5) * thick[step::-1, k])[:, None]
        return places[gone <= nerve["depth_at"][-1]]

    out, trunk = {}, None
    for n in (nerve, branch):
        long = n["measured"]["length_to_muscle"]["mm"]
        off = np.linalg.norm(face - fork, axis=2)
        if n is nerve:  # down the same strand
            below = np.arange(step)
            enter, on = below[np.argmin(np.abs(off[below, k] - long))], k
        else:  # as far towards the backbone as the branch is long
            inner = np.where(np.abs(off - long) < 2.0, face[..., 0], -np.inf)
            enter, on = np.unravel_index(np.argmax(inner), inner.shape)
        points, moved = at.lay(([cord] if n is nerve else []) + [fork, face[enter, on] + 0.5 * deep[enter, on]])
        reached = reaches(points, face[enter, on])[2] - (reaches(points, fork)[2] if n is nerve else 0.0)
        reads = {"length_to_muscle": reached, "entry_share": share(face[enter, on])}
        if n is nerve:
            reads["fork_below_insertion"] = float(sheet[-1, :, 2].mean() - fork[2])
        points = base.smooth(np.vstack([points, within(enter, on)]), clear=at)
        if n is nerve:
            trunk = points
        else:
            points[0] = reaches(trunk, points[0])[0]
        out[n["id"]] = points, moved, reads
    return out


def main():
    arguments = [a for a in sys.argv[1:] if a != "--check"]
    directory, out = arguments
    with open(os.path.join(base.NERVES, "shoulder-spec.toml"), "rb") as fh:
        spec = tomllib.load(fh)
    at = Shoulder(directory)
    print(f"supraglenoid tubercle {at.tubercle.round()}, back rim {at.back_rim.round()}, superior angle "
          f"{at.superior_angle.round()}, inferior angle {at.inferior_angle.round()}, spine at {at.spine_level():.0f}")
    laid = courses(at, spec)
    nerves = []
    for nerve in spec["nerve"]:
        points, moved, reads = laid[nerve["id"]]
        entry = {"id": nerve["id"], "name": nerve["name"]}
        for key in ("parent", "leaves", "from", "called", "page"):
            if key in nerve:
                entry[key] = nerve[key]
        entry["deep"] = True
        said = [{"of": "course", "kind": "described", "source": "gray1918", "note": f"Page {nerve['page']}: \u201c{nerve['text']}\u201d"}]
        if "annotated" in nerve:
            said.append({"of": "upper part", "kind": "annotated", "source": "anatomicmaps2024", "note": "Textbook-placed points."})
        for name, m in nerve.get("measured", {}).items():
            if m["use"] == "thickness":
                entry["diameter_mm"] = m["mm"]
                said.append({"of": "thickness", "kind": "measured", "source": m["source"], "note": f"{m['mm']} \u00b1 {m['sd']} mm: {m['note']}."})
                continue
            here = round(reads[name], 1)
            unit_of = m.get("unit", "mm")
            if "sd" in m:
                spread, within = f"{m['mm']} \u00b1 {m['sd']} mm", f"{abs(here - m['mm']) / m['sd']:.1f} SD"
            else:
                low, high = m["range"]
                spread = f"{m['mm']} mm ({low} to {high})" if m["use"] == "place" else f"{low} to {high} {unit_of}"
                within = "in the range" if low <= here <= high else "OUT OF THE RANGE"
            said.append({"of": "place" if m["use"] == "place" else "comparison", "kind": "measured", "source": m["source"],
                         "note": f"{spread} {m['note']}. Here {here} {unit_of}" + ("." if m["use"] == "place" else ", not used to place it.")})
            print(f"  {nerve['id']:20s} {name:32s} {m['use']:6s} measured {spread}  here {here:6.1f}  {within}")
        if "depth_note" in nerve:
            said.append({"of": "depth in the muscle", "kind": "measured", "source": nerve["depth_source"], "note": nerve["depth_note"]})
        if "judged" in nerve:
            said.append({"of": "course", "kind": "judged", "source": "", "note": nerve["judged"]})
        entry["provenance"] = said
        entry["points_mm"] = [[round(float(c), 1) for c in p] for p in points]
        nerves.append(entry)
        inside = np.mean([at.bone[at.index(p)] for p in points])
        print(f"{nerve['id']:22s}{length(points):5.0f} mm, places moved at most {moved:.1f} mm, {100 * inside:.0f} % in bone")
    text = json.dumps({
        "description": "Courses of the nerves of the shoulder's muscles for the dissection view, atlas frame, mm. No calculation reads them.",
        "generated_by": "tools/meshes/shoulder_nerves.py", "spec": "models/arm/nerves/shoulder-spec.toml",
        "annotations": "anatomicmaps2024", "courses": "gray1918", "branches": nerves}, indent=1, ensure_ascii=False) + "\n"
    if "--check" in sys.argv:
        with open(out) as fh:
            if fh.read() != text:
                raise SystemExit(f"{out} differs from what the inputs give")
        print("shoulder nerves: the committed file is what the inputs give")
        return
    with open(out, "w") as fh:
        fh.write(text)


if __name__ == "__main__":
    main()
