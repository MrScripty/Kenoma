#!/usr/bin/env python3
"""Lays the shoulder's ligaments, capsule and labrum on the atlas's bones, for the dissection view.

Reads models/arm/ligaments/shoulder-spec.toml (what describes and what was measured of each) and the atlas's bones, and
writes models/arm/ligaments/shoulder-ligaments.json: each body's surface in the atlas's frame (mm), and each
measurement beside what the drawing gives.

    .tools/seg-env/bin/python3 -I tools/meshes/shoulder_ligaments.py models/arm/ligaments/shoulder-ligaments.json

`--check` compares with the committed file instead of writing it. Needs numpy, scipy and scikit-image.

A band is a sheet of strands from one bone to the other. Each strand is drawn as tight as it goes: it is straightened
again and again, and pushed off any bone it meets. The sheet is then given its thickness.
"""
import importlib.util
import json
import os
import sys
import tomllib

import numpy as np
from scipy.spatial import cKDTree

HERE = os.path.dirname(os.path.abspath(__file__))
STRANDS, STEPS = 13, 25
SMOOTH = 500
PROUD = 0.6  # how far a ligament of the capsule stands out of it, mm: a choice, so that it can be seen


def load(name):
    spec = importlib.util.spec_from_file_location(name, os.path.join(HERE, name + ".py"))
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


nerves = load("shoulder_nerves")
base = nerves.base


def unit(v):
    return v / np.linalg.norm(v, axis=-1, keepdims=True)


class Bone:
    """A bone's surface as points half a millimetre apart, each with the way out."""

    def __init__(self, vertices, faces):
        a, b, c = (vertices[faces[:, k]] for k in range(3))
        out = np.cross(b - a, c - a)
        if np.einsum("ij,ij->", a, out) < 0:  # the volume's sign
            out = -out
        area = np.linalg.norm(out, axis=1)
        keep = area > 1e-9
        a, b, c, out = a[keep], b[keep], c[keep], out[keep] / area[keep, None]
        longest = np.max([np.linalg.norm(b - a, axis=1), np.linalg.norm(c - b, axis=1), np.linalg.norm(a - c, axis=1)], axis=0)
        points, ways = [], []
        for n in np.unique(np.ceil(longest / 0.5).astype(int)):
            pick = np.ceil(longest / 0.5).astype(int) == n
            u, v = np.meshgrid(np.arange(n + 1) / n, np.arange(n + 1) / n)
            inside = u + v <= 1 + 1e-9
            for s, t in zip(u[inside], v[inside]):
                points.append(a[pick] + s * (b[pick] - a[pick]) + t * (c[pick] - a[pick]))
                ways.append(out[pick])
        self.vertices = vertices
        self.points, self.out = np.concatenate(points), np.concatenate(ways)
        self.tree = cKDTree(self.points)

    def height(self, p):
        """How far each point is outside the bone (negative within), and the way out."""
        d, k = self.tree.query(p, k=6)
        away = p[:, None] - self.points[k]
        side = np.where(np.einsum("ijk,ijk->ij", away, self.out[k]).mean(axis=1) < 0, -1.0, 1.0)
        near = d[:, 0]
        way = np.where((near > 0.3)[:, None], side[:, None] * away[:, 0] / np.maximum(near, 1e-9)[:, None], unit(self.out[k].mean(axis=1) + 1e-12))
        return side * near, way

    def nearest(self, p, facing=None, least=0.3):
        """The surface point nearest to each place, of those that face a given way."""
        points = self.points if facing is None else self.points[self.out @ unit(np.asarray(facing, float)) > least]
        return points[cKDTree(points).query(p)[1]]


def lay(starts, ends, bones, clear):
    """Strands from starts to ends drawn tight over the bones."""
    t = np.linspace(0, 1, STEPS)[:, None, None]
    grid = starts[None] * (1 - t) + ends[None] * t  # along, across, xyz
    for turn in range(SMOOTH):
        inner = 0.5 * (grid[2:] + grid[:-2])
        if turn < SMOOTH - 40:  # the strands of one sheet also keep each other company
            beside = inner.copy()
            beside[:, 1:-1] = 0.5 * (grid[1:-1, 2:] + grid[1:-1, :-2])
            inner = 0.85 * inner + 0.15 * beside
        flat = inner.reshape(-1, 3)
        for bone in bones:
            height, way = bone.height(flat)
            free = np.minimum(np.linspace(0, 1, STEPS), np.linspace(1, 0, STEPS))[1:-1]  # near its ends it dips to the bone
            want = np.repeat(np.minimum(clear, 40.0 * free * clear / 4.0), inner.shape[1])
            low = height < want
            flat[low] += way[low] * (want - height)[low, None]
        grid[1:-1] = flat.reshape(inner.shape)
    return grid


def thicken(grid, thickness, round_it=False):
    """A closed surface about a sheet: `thickness` along and across it. A sheet may close on itself."""
    along = np.gradient(grid, axis=0)
    across = np.roll(grid, -1, axis=1) - np.roll(grid, 1, axis=1) if round_it else np.gradient(grid, axis=1)
    way = np.cross(along, across)
    size = np.linalg.norm(way, axis=-1, keepdims=True)
    flat = size[..., 0] < 1e-9  # strands that meet in one point have no way out of their own: they take their row's
    way = way / np.where(flat[..., None], 1.0, size)
    way = np.where(flat[..., None], unit(way.sum(axis=1, keepdims=True) + 1e-12), way)
    half = 0.5 * thickness[..., None] * way
    n, m = grid.shape[:2]
    vertices = np.concatenate([(grid + half).reshape(-1, 3), (grid - half).reshape(-1, 3)])
    top = lambda i, j: i * m + j % m
    low = lambda i, j: n * m + i * m + j % m
    faces = []
    columns = m if round_it else m - 1
    for i in range(n - 1):
        for j in range(columns):
            faces += [[top(i, j), top(i + 1, j), top(i + 1, j + 1)], [top(i, j), top(i + 1, j + 1), top(i, j + 1)]]
            faces += [[low(i, j), low(i + 1, j + 1), low(i + 1, j)], [low(i, j), low(i, j + 1), low(i + 1, j + 1)]]
    for j in range(columns):
        faces += [[top(0, j), top(0, j + 1), low(0, j + 1)], [top(0, j), low(0, j + 1), low(0, j)]]
        faces += [[top(n - 1, j), low(n - 1, j + 1), top(n - 1, j + 1)], [top(n - 1, j), low(n - 1, j), low(n - 1, j + 1)]]
    if not round_it:
        for i in range(n - 1):
            faces += [[top(i, 0), low(i + 1, 0), top(i + 1, 0)], [top(i, 0), low(i, 0), low(i + 1, 0)]]
            faces += [[top(i, m - 1), top(i + 1, m - 1), low(i + 1, m - 1)], [top(i, m - 1), low(i + 1, m - 1), low(i, m - 1)]]
    return outward(vertices, np.array(faces))


def outward(vertices, faces):
    middle = vertices - vertices.mean(axis=0)
    a, b, c = (middle[faces[:, k]] for k in range(3))
    return vertices, faces if np.einsum("ij,ij->", a, np.cross(b, c)) > 0 else faces[:, ::-1]


def volume(vertices, faces):
    a, b, c = (vertices[faces[:, k]] for k in range(3))
    return float(np.einsum("ij,ij->", a, np.cross(b, c)) / 6.0)


def lengths(grid):
    return np.linalg.norm(np.diff(grid, axis=0), axis=2).sum(axis=0)


def profile(ends_and_middle):
    """Thickness along a band from its start, middle and end; thinner towards its two edges."""
    t = np.linspace(0, 1, STEPS)
    along = np.interp(t, [0, 0.3, 0.7, 1], [ends_and_middle[0], ends_and_middle[1], ends_and_middle[1], ends_and_middle[2]])
    u = np.linspace(-1, 1, STRANDS)
    return along[:, None] * (0.35 + 0.65 * np.sqrt(1 - u ** 2))[None] / np.mean(0.35 + 0.65 * np.sqrt(1 - u ** 2))


def even(bone, points):
    """A row of places on a bone with its jumps smoothed out."""
    row = np.array(points)
    for _ in range(12):
        row[1:-1] = 0.5 * row[1:-1] + 0.25 * (row[2:] + row[:-2])
        row[0], row[-1] = 0.5 * row[0] + 0.5 * (2 * row[1] - row[2]), 0.5 * row[-1] + 0.5 * (2 * row[-2] - row[-3])
    return bone.nearest(row)


def spread(bone, centre, way, width, facing=None):
    """The ends of a band's strands: evenly over a width, each on the bone."""
    line = centre + np.linspace(-0.5, 0.5, STRANDS)[:, None] * width * unit(np.asarray(way, float))
    return bone.nearest(line, facing)


class Shoulder:
    def __init__(self):
        self.bones = {}
        for e in base.read_json(base.ATLAS, "manifest.json")["elements"]:
            if e["release"] == "release4.0_isa_obj99" and e["structure"] in ("scapula", "clavicle", "humerus"):
                self.bones[e["structure"]] = Bone(*nerves.mesh(os.path.join(base.ATLAS, e["path"])))
        marks = {m["landmark"]: 1000.0 * np.array(m["release4_mesh_m"]) for m in base.read_json(base.ATLAS, "landmarks.json")["landmarks"]}
        self.head = marks["humeral_head_centre"]
        elbow = 0.5 * (marks["medial_epicondyle"] + marks["lateral_epicondyle"])
        self.up = unit(self.head - elbow)
        lateral = marks["lateral_epicondyle"] - marks["medial_epicondyle"]
        self.lateral = unit(lateral - (lateral @ self.up) * self.up)
        self.front = np.cross(self.up, self.lateral)
        if self.front[1] > 0:  # the atlas's y points back
            self.front = -self.front
        self.nerves = object.__new__(nerves.Shoulder)
        self.nerves.vertices, self.nerves.head = {"scapula": self.bones["scapula"].vertices}, self.head
        self.nerves.scapula()

    def coracoid(self, spec):
        """The attachments on the coracoid that fit all the measured distances best."""
        s = self.bones["scapula"]
        apex = s.vertices[(s.vertices[:, 0] > -142) & (s.vertices[:, 2] < 1329)]
        apex = apex[np.argmin(apex[:, 1])]
        near = np.linalg.norm(s.points - apex, axis=1) < 55
        process = near & (s.points[:, 2] > 1318) & (s.points[:, 0] > -139) & (s.points[:, 1] < -48)
        points, out = s.points[process], s.out[process]
        keep = np.random.default_rng(0).permutation(len(points))[:6000]
        points, out = points[keep], out[keep]
        lateral, upper = -out[:, 0], out[:, 2]
        sides = {"base": upper > 0.3, "conoid": upper > 0.2, "trapezoid": upper > 0.5,
                 "posterior_cal": (lateral > 0.4) & (upper > -0.2), "anterior_cal": (lateral > 0.4) & (upper > -0.2),
                 "coracohumeral": (lateral > 0.2) & (upper < 0.2)}
        table = {}
        for a, b, mean, low, high in spec["distances"]:
            weight = 1.0 / ((high - low) / 2)
            table.setdefault(a, []).append((b, mean, weight))
            table.setdefault(b, []).append((a, mean, weight))
        best = None
        for seed in range(60):
            rng = np.random.default_rng(seed)
            at = {"apex": apex} | {k: points[side][rng.integers(side.sum())] for k, side in sides.items()}
            for _ in range(40):
                before = dict(at)
                for k, side in sides.items():
                    here = points[side]
                    cost = sum((w * (np.linalg.norm(here - at[o], axis=1) - d)) ** 2 for o, d, w in table[k])
                    at[k] = here[np.argmin(cost)]
                if all((before[k] == at[k]).all() for k in at):
                    break
            total = sum((((np.linalg.norm(at[a] - at[b]) - m) / ((h - l) / 2)) ** 2) for a, b, m, l, h in spec["distances"])
            if best is None or total < best[0]:
                best = (total, at)
        return best

    def clavicle_line(self):
        """The collar bone's middle line from its outer end, and the distance along it."""
        v = self.bones["clavicle"].vertices
        line = []
        for x in np.arange(v[:, 0].min() + 1.0, v[:, 0].max(), 3.0):
            ring = v[np.abs(v[:, 0] - x) < 3.0]
            line.append(0.5 * (ring.min(axis=0) + ring.max(axis=0)))
        line = np.array(line)
        kernel = np.ones(5) / 5
        padded = np.pad(line, ((2, 2), (0, 0)), mode="edge")
        line = np.stack([np.convolve(padded[:, k], kernel, mode="valid") for k in range(3)], axis=1)
        return line, np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(line, axis=0), axis=1))])

    def on_clavicle(self, distance):
        line, along = self.clavicle_line()
        return np.stack([np.interp(distance, along, line[:, k]) for k in range(3)], axis=-1)

    def head_frame(self, spec):
        """The head's axis and its 12 and 3 o'clock."""
        down = np.radians(spec["neck_shaft_deg"])
        turn = np.radians(spec["retroversion_deg"])
        axis = -np.cos(down) * self.up + np.sin(down) * (-np.cos(turn) * self.lateral - np.sin(turn) * self.front)
        twelve = unit(self.up - (self.up @ axis) * axis)
        three = self.front - (self.front @ axis) * axis - (self.front @ twelve) * twelve
        return axis, twelve, unit(three)

    def on_head(self, spec, clock, beyond):
        """The bone at a clock hour and a distance beyond the cartilage's edge."""
        axis, twelve, three = self.head_frame(spec)
        turn, tilt = np.radians(30.0 * np.asarray(clock)), np.radians(spec["edge_deg"]) + np.asarray(beyond) / spec["radius_mm"]
        side = np.cos(turn)[..., None] * twelve + np.sin(turn)[..., None] * three
        way = np.cos(tilt)[..., None] * axis + np.sin(tilt)[..., None] * side
        bone = self.bones["humerus"]
        near = bone.points[np.linalg.norm(bone.points - self.head, axis=1) < 40]
        rays = unit(near - self.head)
        found = []
        for w in np.atleast_2d(way):
            close = np.argsort(-(rays @ w))[:40]
            found.append(near[close].mean(axis=0))
        return np.array(found)

    def socket(self):
        """The socket's middle, its way out and its 12 and 3 o'clock."""
        points = self.nerves.socket
        middle = points.mean(axis=0)
        out = np.linalg.svd(points - middle)[2][2]
        out = out if out @ (self.head - middle) > 0 else -out
        long_way = np.linalg.svd(points - middle)[2][0]
        twelve = long_way if long_way[2] > 0 else -long_way
        three = np.cross(out, twelve)
        return middle, out, twelve, three if three[1] < 0 else -three

    def rim(self, clock):
        """The socket's edge at clock hours: where the bone falls away from its rim."""
        middle, out, twelve, three = self.socket()
        points = self.bones["scapula"].points
        rel = points - middle
        rel_out = rel @ out
        turn = np.degrees(np.arctan2(rel @ three, rel @ twelve)) % 360
        reach = np.hypot(rel @ three, rel @ twelve)
        near = (rel_out > -1.5) & (reach < 24) & (self.bones["scapula"].out @ out > 0.2)
        found = []
        for hour in np.atleast_1d(clock):
            off = np.abs((turn - 30.0 * hour + 180) % 360 - 180)
            here = near & (off < 9)
            far = np.percentile(reach[here], 97)
            edge = here & (np.abs(reach - far) < 0.8)
            side = np.cos(np.radians(30 * hour)) * twelve + np.sin(np.radians(30 * hour)) * three
            found.append(middle + far * side + np.median(rel_out[edge]) * out)
        found = np.array(found)
        if len(found) > 20:  # the whole ring: smooth it
            for _ in range(4):
                found = 0.5 * found + 0.25 * (np.roll(found, 1, axis=0) + np.roll(found, -1, axis=0))
        return found


def round_clock(table, hours, column=1):
    """A value given at some clock hours, between them."""
    t = np.array(table)
    order = np.argsort(t[:, 0])
    return np.interp(hours, t[order, 0], t[order, column], period=12.0)


def bands(at, spec):
    """The separate ligaments: each one's sheet, thickness and readings."""
    given = {b["id"]: b for b in spec["band"]}
    size = lambda name, key: given[name]["measured"][key].get("mm", given[name]["measured"][key].get("mm2"))
    scapula, clavicle, humerus = (at.bones[k] for k in ("scapula", "clavicle", "humerus"))
    total, site = at.coracoid(spec["coracoid"])
    print(f"coracoid: {len(spec['coracoid']['distances'])} distances fitted, "
          f"{np.sqrt(total / len(spec['coracoid']['distances'])):.2f} of the half intervals off, root mean square")
    fits = []
    for a, b, mean, low, high in spec["coracoid"]["distances"]:
        here = float(np.linalg.norm(site[a] - site[b]))
        fits.append([a, b, mean, low, high, round(here, 1)])
        print(f"  {a:14s} {b:14s} measured {mean:5.1f} ({low}-{high})  here {here:5.1f}{'' if low <= here <= high else '  outside'}")
    out = {}

    # Coracoacromial: the acromion's front point and front outer corner, and the place at both measured distances.
    a = scapula.vertices[(scapula.vertices[:, 0] < -139.5) & (scapula.vertices[:, 2] > 1326) & (scapula.vertices[:, 1] > -82)]
    front = a[np.argmin(a[:, 1])]
    corner = a[np.argmin(a @ np.array([0.8, 0.6, 0.0]))]
    m = given["coracoacromial"]["measured"]
    under = scapula.points[(scapula.out[:, 2] < -0.1) & (scapula.points[:, 0] < -139) & (scapula.points[:, 2] > 1324) & (scapula.points[:, 1] > -82)]
    miss = (np.linalg.norm(under - front, axis=1) - m["acromion_centre"]["mm"]) ** 2 + (np.linalg.norm(under - corner, axis=1) - m["acromion_corner"]["mm"]) ** 2
    centre = under[np.argmin(miss)]
    edge = unit(site["anterior_cal"] - site["posterior_cal"])
    # Each bundle's own attachment reaches half its share of the process's side beyond its centre.
    first = site["anterior_cal"] + edge * 0.5 * 0.353 * 41.4 * 0.5
    last = site["posterior_cal"] - edge * 0.5 * 0.231 * 41.4 * 0.5
    starts = scapula.nearest(first + np.linspace(0, 1, STRANDS)[:, None] * (last - first), [-1, 0, 0.2], 0.2)
    way = unit(np.cross([0, 0, 1.0], centre - 0.5 * (first + last)))
    way = way if way @ (first - last) > 0 else -way
    ends = scapula.nearest(centre + np.linspace(0.5, -0.5, STRANDS)[:, None] * size("coracoacromial", "acromion_width") * way, [0, 0, -1], 0.0)
    grid = lay(starts, ends, [scapula, humerus], 0.8)
    out["coracoacromial"] = grid, profile([size("coracoacromial", "thickness")] * 3), {
        "coracoid_width": np.linalg.norm(starts[0] - starts[-1]), "acromion_width": np.linalg.norm(ends[0] - ends[-1]),
        "acromion_centre": np.linalg.norm(centre - front), "acromion_corner": np.linalg.norm(centre - corner),
        "thickness": size("coracoacromial", "thickness"), "lateral_border": lengths(grid)[0], "medial_border": lengths(grid)[-1]}

    # The two coracoclavicular ligaments.
    for name in ("trapezoid", "conoid"):
        far, extent, wide = size(name, "clavicle_from_end"), size(name, "clavicle_extent"), given[name]["coracoid_width_mm"]
        line = at.on_clavicle(far + np.linspace(-0.5, 0.5, STRANDS) * extent)
        # The trapezoid is on the front of the under side, the conoid at its back; how far is chosen.
        share = given[name]["clavicle_from_front"]
        rows = [clavicle.points[(np.abs(clavicle.points[:, 0] - p[0]) < 1.0)][:, 1] for p in line]
        line[:, 1] = [r.min() + share * (r.max() - r.min()) for r in rows]
        starts = clavicle.nearest(line - [0, 0, 12.0], [0, 0, -1], 0.5)
        run = starts[-1] - starts[0]
        ends = spread(scapula, site[name], run, wide, [0, 0, 1])
        areas = size(name, "clavicle_area"), size(name, "section"), size(name, "coracoid_area")
        grid = lay(starts, ends, [scapula, clavicle], 0.5)
        middle = np.linalg.norm(grid[STEPS // 2, 0] - grid[STEPS // 2, -1])
        out[name] = grid, profile([areas[0] / extent, areas[1] / middle, areas[2] / wide]), {
            "clavicle_from_end": far, "clavicle_extent": np.linalg.norm(starts[0] - starts[-1]), "length": lengths(grid).mean(),
            "clavicle_area": areas[0], "coracoid_area": areas[2], "section": areas[1]}

    # Superior transverse scapular: across the notch, from the blade's upper edge to the coracoid's root.
    v = scapula.vertices
    ridge = []
    for x in np.arange(-125.0, -80.0, 1.0):
        ring = v[(np.abs(v[:, 0] - x) < 1.2) & (v[:, 1] > -76) & (v[:, 1] < -34)]
        blade = ring[ring[:, 1] < ring[:, 1].min() + 14.0]
        ridge.append(blade[np.argmax(blade[:, 2])])
    ridge = np.array(ridge)
    floor = int(np.argmin(np.where((ridge[:, 0] > -114) & (ridge[:, 0] < -88), ridge[:, 2], np.inf)))
    deepest = None
    for i in range(max(floor - 14, 0), floor):
        for j in range(floor + 1, min(floor + 15, len(ridge))):
            chord = np.linalg.norm(ridge[i] - ridge[j])
            if 6.0 <= chord <= 16.0:  # the notch's width in the studies
                t = np.clip((ridge[floor] - ridge[i]) @ (ridge[j] - ridge[i]) / chord ** 2, 0, 1)
                deep = np.linalg.norm(ridge[floor] - ridge[i] - t * (ridge[j] - ridge[i])) / chord ** 0.5
                if deepest is None or deep > deepest[0]:
                    deepest = deep, ridge[i], ridge[j]
    _, outer, inner = deepest
    name = "superior_transverse_scapular"
    starts = scapula.nearest(outer + np.linspace(-0.5, 0.5, STRANDS)[:, None] * size(name, "lateral_width") * np.array([0, 0.3, -1.0]) - [0, 0, 1.0])
    ends = scapula.nearest(inner + np.linspace(-0.5, 0.5, STRANDS)[:, None] * size(name, "medial_width") * np.array([0, 0.3, -1.0]) - [0, 0, 1.0])
    grid = lay(starts, ends, [scapula], 0.3)
    joint = at.on_clavicle(0.0)
    out[name] = grid, profile([given[name]["thickness_mm"]] * 3), {
        "medial_width": np.linalg.norm(ends[0] - ends[-1]), "lateral_width": np.linalg.norm(starts[0] - starts[-1]),
        "length": lengths(grid).mean(), "from_joint": np.linalg.norm(outer - joint)}
    print(f"  notch: rims {outer.round(1)} and {inner.round(1)}, floor {ridge[floor].round(1)}")

    # Acromioclavicular: over the top of the joint.
    c = clavicle.vertices[clavicle.vertices[:, 0] < clavicle.vertices[:, 0].min() + 8.0]
    low, high = c[:, 1].min() + 2.0, c[:, 1].max() - 2.0
    across = np.linspace(low, high, STRANDS)
    starts, ends = [], []
    acromion = v[(v[:, 0] < -132) & (v[:, 2] > 1326)]
    for y in across:
        bone = clavicle.points[np.abs(clavicle.points[:, 1] - y) < 1.5]
        end = bone[:, 0].min()
        starts.append(clavicle.nearest(np.array([end + size("acromioclavicular", "clavicle_from_edge"), y, 1365.0]), [0, 0, 1], 0.5))
        blade = scapula.points[(np.abs(scapula.points[:, 1] - y) < 1.5) & (scapula.points[:, 2] > 1328) & (scapula.points[:, 0] < end + 6.0)]
        rim = blade[:, 0].max() if len(blade) else end - 1.0
        ends.append(scapula.nearest(np.array([rim - size("acromioclavicular", "acromion_from_edge"), y, 1360.0]), [0, 0, 1], 0.5))
    grid = lay(even(clavicle, starts), even(scapula, ends), [scapula, clavicle], 0.8)
    out["acromioclavicular"] = grid, profile([given["acromioclavicular"]["thickness_mm"]] * 3), {
        "acromion_from_edge": size("acromioclavicular", "acromion_from_edge"), "clavicle_from_edge": size("acromioclavicular", "clavicle_from_edge")}

    # Coracohumeral.
    name, m = "coracohumeral", given["coracohumeral"]["measured"]
    starts = spread(scapula, site["coracohumeral"], edge, size(name, "coracoid_width"), [-1, 0, -0.2])
    hours = m["humeral_clock"]["hours"] + np.linspace(0.5, -0.5, STRANDS) * size(name, "humeral_width") / (spec["head"]["radius_mm"] * np.pi / 6)
    ends = at.on_head(spec["head"], hours, np.full(STRANDS, m["humeral_beyond"]["mm"]))
    if (starts[0] - starts[-1]) @ (ends[0] - ends[-1]) < 0:
        starts = starts[::-1]
    grid = lay(starts, ends, [scapula, humerus], 1.6)
    out[name] = grid, profile([size(name, "thickness")] * 3), {
        "coracoid_width": np.linalg.norm(starts[0] - starts[-1]), "humeral_width": np.linalg.norm(ends[0] - ends[-1]),
        "humeral_clock": m["humeral_clock"]["hours"], "humeral_beyond": m["humeral_beyond"]["mm"], "thickness": size(name, "thickness")}
    return out, fits


def joint_ring(at, spec):
    """The capsule, its ligaments and the labrum."""
    scapula, humerus = at.bones["scapula"], at.bones["humerus"]
    middle, face, twelve, three = at.socket()
    hours = np.arange(72) / 6.0
    side = np.cos(np.radians(30 * hours))[:, None] * twelve + np.sin(np.radians(30 * hours))[:, None] * three
    rim = at.rim(hours)
    height = round_clock([row[:2] for row in spec["labrum"]["size"]], hours)
    base_width = round_clock([[r[0], r[2]] for r in spec["labrum"]["size"]], hours)

    # The labrum: a three-cornered ring on the rim, its free edge up towards the head and a little inwards.
    outer = rim + side * 0.35 * base_width[:, None] - face * 0.6
    inner = rim - side * 0.65 * base_width[:, None]
    lifted, way = scapula.height(inner)
    inner = inner + way * (0.2 - lifted)[:, None]
    top = rim + face * height[:, None] + side * 0.10 * base_width[:, None]
    far = np.linalg.norm(top - at.head, axis=1)
    inside = far < spec["head"]["radius_mm"] + 1.0  # the head it lies against
    top[inside] = at.head + (top - at.head)[inside] / far[inside, None] * (spec["head"]["radius_mm"] + 1.0)
    n = len(hours)
    vertices = np.concatenate([outer, top, inner])
    faces = []
    for k in range(3):
        for j in range(n):
            a, b, c, d = k * n + j, k * n + (j + 1) % n, ((k + 1) % 3) * n + j, ((k + 1) % 3) * n + (j + 1) % n
            faces += [[a, b, d], [a, d, c]]
    out = {"labrum": outward_ring(vertices, np.array(faces))}

    # The capsule: from beyond the labrum to the neck, all round.
    c = spec["capsule"]
    starts = scapula.nearest(rim + side * (0.35 * base_width + c["beyond_labrum"]["mm"])[:, None] - face * 3.0, None)
    for _ in range(6):
        starts = 0.5 * starts + 0.25 * (np.roll(starts, 1, axis=0) + np.roll(starts, -1, axis=0))
    beyond = round_clock(c["humeral"], hours)
    ends = at.on_head(spec["head"], hours, beyond)
    for _ in range(20):
        ends = 0.5 * ends + 0.25 * (np.roll(ends, 1, axis=0) + np.roll(ends, -1, axis=0))
    grid = ring_lay(starts, ends, [scapula, humerus], 1.4)
    thick = round_clock(c["thickness"], hours)
    out["capsule"] = thicken(grid, np.broadcast_to(thick, grid.shape[:2]), True)

    # Its ligaments lie on its outer face, along lines from the socket's hour to the head's.
    readings = {}
    for band in c["band"]:
        t = np.linspace(0, 1, STEPS)
        hour = band["socket_clock"] + t * ((band["head_clock"] - band["socket_clock"] + 6) % 12 - 6)
        track = np.array([sample(grid, k, h) for k, h in zip(t, hour)])
        strands = []
        for u in np.linspace(-0.5, 0.5, STRANDS):
            row = []
            for k, h in zip(t, hour):
                here = sample(grid, k, h)
                step = np.linalg.norm(sample(grid, k, h + 0.25) - sample(grid, k, h - 0.25)) / 0.5
                row.append(sample(grid, k, h + u * band["width_mm"] / step))
            strands.append(row)
        sheet = np.array(strands).transpose(1, 0, 2)
        way = unit(np.cross(np.gradient(sheet, axis=0), np.gradient(sheet, axis=1)))
        if np.einsum("ijk,ijk->", way, sheet - (0.5 * (middle + at.head))) < 0:
            way = -way
        under = round_clock(c["thickness"], hour)[:, None, None]
        # It is a thickening of the capsule, so most of it lies within: it stands out by PROUD.
        sheet = sheet + way * (0.5 * under + PROUD - 0.5 * band["thickness_mm"])
        out[band["id"]] = thicken(sheet, profile([band["thickness_mm"]] * 3))
        readings[band["id"]] = float(np.linalg.norm(np.diff(track, axis=0), axis=1).sum())
    return out, readings, float(lengths(grid).mean())


def outward_ring(vertices, faces):
    return vertices, faces if volume(vertices, faces) > 0 else faces[:, ::-1]


def ring_lay(starts, ends, bones, clear):
    """`lay` for a sheet that closes on itself."""
    t = np.linspace(0, 1, STEPS)[:, None, None]
    grid = starts[None] * (1 - t) + ends[None] * t
    ramp = np.minimum(np.linspace(0, 1, STEPS), np.linspace(1, 0, STEPS))[1:-1]
    want = np.repeat(np.minimum(clear, 10.0 * ramp * clear), len(starts))
    for _ in range(SMOOTH):
        inner = 0.85 * 0.5 * (grid[2:] + grid[:-2]) + 0.15 * 0.5 * (np.roll(grid, 1, axis=1) + np.roll(grid, -1, axis=1))[1:-1]
        flat = inner.reshape(-1, 3)
        for bone in bones:
            height, way = bone.height(flat)
            low = height < want
            flat[low] += way[low] * (want - height)[low, None]
        grid[1:-1] = flat.reshape(inner.shape)
    return grid


def sample(grid, along, hour):
    """A place on the capsule: how far along it (0 to 1), and at which hour."""
    n, m = grid.shape[:2]
    i, j = along * (n - 1), (hour % 12.0) / 12.0 * m
    i0, j0 = min(int(i), n - 2), int(j)
    s, t = i - i0, j - j0
    a, b = grid[i0], grid[i0 + 1]
    return (1 - s) * ((1 - t) * a[j0 % m] + t * a[(j0 + 1) % m]) + s * ((1 - t) * b[j0 % m] + t * b[(j0 + 1) % m])


def shares(vertices):
    """How far along its strand each point of a thickened sheet is, 0 at the first bone and 1 at the second."""
    layers = vertices.reshape(2, STEPS, -1, 3)
    gone = np.concatenate([np.zeros((2, 1, layers.shape[2])), np.cumsum(np.linalg.norm(np.diff(layers, axis=1), axis=-1), axis=1)], axis=1)
    return [round(float(s), 3) for s in (gone / gone[:, -1:]).reshape(-1)]


def write(vertices, faces):
    return {"points_mm": [[round(float(c), 2) for c in p] for p in vertices], "triangles": [[int(i) for i in f] for f in faces]}


def main():
    arguments = [a for a in sys.argv[1:] if not a.startswith("--")]
    out, = arguments
    with open(os.path.join(HERE, "../../models/arm/ligaments/shoulder-spec.toml"), "rb") as fh:
        spec = tomllib.load(fh)
    at = Shoulder()
    laid, fits = bands(at, spec)
    bodies = []

    def described(entry):
        return {"of": "attachments", "kind": "described", "source": "gray1918", "note": f"Page {entry['page']}: \u201c{entry['text']}\u201d"}

    def judged(entry):
        return {"of": "shape", "kind": "judged", "source": "", "note": entry["judged"]}

    def add(entry, solid, said, bones):
        vertices, faces = solid
        for _ in range(3):  # what its thickness pushed into a bone comes back out to the bone's face
            for bone in at.bones.values():
                height, way = bone.height(vertices)
                sunk = height < -0.3
                vertices = vertices.copy()
                vertices[sunk] -= way[sunk] * (height[sunk] + 0.3)[:, None]
        depth = min(float(at.bones[b].height(vertices)[0].min()) for b in at.bones)
        within = np.mean([min(at.bones[b].height(p[None])[0][0] for b in at.bones) < -1.0 for p in vertices[:: max(len(vertices) // 400, 1)]])
        print(f"{entry['id']:34s} {volume(vertices, faces) / 1000:6.2f} cm3, {100 * within:4.1f} % of it over 1 mm in bone (deepest {depth:.1f} mm)")
        along = shares(vertices) if bones[0] != bones[1] else []
        bodies.append({"id": entry["id"], "name": entry["name"], "bones": bones, "provenance": said, **write(vertices, faces), "along": along})
        return vertices, faces

    for entry in spec["band"]:
        grid, thickness, reads = laid[entry["id"]]
        said = [described(entry)]
        for key, m in entry["measured"].items():
            size, of = m.get("mm", m.get("mm2", m.get("hours"))), "mm\u00b2" if "mm2" in m else "h" if "hours" in m else "mm"
            spread_of = f" \u00b1 {m['sd']}" if "sd" in m else f" ({m['ci'][0]} to {m['ci'][1]})" if "ci" in m else ""
            here = round(float(reads[key]), 1) if "hours" not in m else reads[key]
            tail = {"place": f" Here {here} {of}.", "size": f" Drawn {here} {of}.", "check": f" Here {here} {of}, not used to draw it."}[m["use"]]
            said.append({"of": key.replace("_", " "), "kind": "measured", "source": m["source"], "note": f"{size}{spread_of} {of}: {m['note']}.{tail}"})
            within = f"  {abs(here - size) / m['sd']:.1f} SD" if "sd" in m else ""
            print(f"  {entry['id']:28s} {key:20s} {m['use']:5s} measured {size:6.1f}{spread_of:16s} here {here:6.1f}{within}")
        said.append(judged(entry))
        solid = add(entry, thicken(grid, thickness), said, entry["bones"])
        if "section" in entry["measured"]:
            left = volume(*solid) / lengths(grid).mean()
            next(s for s in said if s["of"] == "section")["note"] += f" The bones leave {left:.0f} mm\u00b2 of that on average."
            print(f"  {entry['id']:28s} section left by the bones, on average {left:.0f} mm2")

    rings, readings, reach = joint_ring(at, spec)
    c, labrum = spec["capsule"], spec["labrum"]
    add(labrum, rings["labrum"], [described(labrum), {"of": "size", "kind": "measured", "source": labrum["source"], "note": labrum["note"]}], ["scapula", "scapula"])
    add(c, rings["capsule"], [described(c),
        {"of": "attachment on the humerus", "kind": "measured", "source": c["source"], "note": "Its middle, half the width of the attachment beyond the cartilage's edge: 2.6 mm above to 8.7 mm below, 9 embalmed shoulders."},
        {"of": "attachment on the blade", "kind": "measured", "source": c["beyond_labrum"]["source"], "note": c["beyond_labrum"]["note"][0].upper() + c["beyond_labrum"]["note"][1:] + "."},
        {"of": "thickness", "kind": "measured", "source": c["thickness_source"], "note": c["thickness_note"][0].upper() + c["thickness_note"][1:] + "."}, judged(c)], ["scapula", "humerus"])
    for band in c["band"]:
        said = [{"of": "size", "kind": "measured", "source": band["source"], "note": band["note"][0].upper() + band["note"][1:] + "."},
                {"of": "attachments", "kind": "measured", "source": band["clock_source"], "note": f"At {band['socket_clock']} h on the socket and {band['head_clock']} h on the head, on clock faces with 12 up and 3 forwards (abstract)."}]
        if "length" in band:
            m, here = band["length"], readings[band["id"]]
            print(f"  {band['id']:28s} length               check measured {m['mm']:6.1f} \u00b1 {m['sd']}  here {here:6.1f}  {abs(here - m['mm']) / m['sd']:.1f} SD")
            said.append({"of": "length", "kind": "measured", "source": band["source"], "note": f"{m['mm']} \u00b1 {m['sd']} mm when taut. Here {here:.1f} mm along the capsule with the arm down, where it is slack; not used to draw it."})
        said.append({"of": "shape", "kind": "judged", "source": "", "note": "Drawn as a strip on the outside of the capsule, of which it is a thickening."})
        add(band, rings[band["id"]], said, ["scapula", "humerus"])
    print(f"capsule: strands {reach:.1f} mm long on average")

    text = json.dumps({"generated_by": "tools/meshes/shoulder_ligaments.py", "spec": "models/arm/ligaments/shoulder-spec.toml",
                       "frame": "the atlas's, mm: x to the subject's left, y back, z up", "coracoid": fits, "bodies": bodies},
                      ensure_ascii=False, separators=(",", ":")) + "\n"
    if "--check" in sys.argv:
        with open(out, encoding="utf-8") as fh:
            if fh.read() != text:
                raise SystemExit(f"{out} differs from what the inputs give")
        print("shoulder ligaments: the committed file is what the inputs give")
    else:
        with open(out, "w", encoding="utf-8") as fh:
            fh.write(text)


if __name__ == "__main__":
    main()
