#!/usr/bin/env python3
"""Lays the fingers' pulleys, sheaths, collateral ligaments and palmar plates on the atlas, for the dissection view.

Reads models/arm/ligaments/hand-spec.toml (what describes and what was measured of each) and the atlas's bones and
flexor tendons, and writes models/arm/ligaments/hand-ligaments.json: each body's surface in the atlas's frame (mm).

    .tools/seg-env/bin/python3 -I tools/meshes/hand_ligaments.py models/arm/ligaments/hand-ligaments.json

`--check` compares with the committed file instead of writing it. Needs numpy, scipy and scikit-image.

Each digit has a line through its joints. A cut across that line shows the bone and the tendons in front of it. A
pulley is what a string pulled tight round both would do: it leaves the bone where the string does, goes over the
tendons and comes back. A sheath is the string round the tendons alone.
"""
import importlib.util
import json
import os
import sys
import tomllib

import numpy as np
from scipy.ndimage import gaussian_filter1d
from scipy.spatial import ConvexHull, cKDTree

HERE = os.path.dirname(os.path.abspath(__file__))
SPEC = "models/arm/ligaments/hand-spec.toml"
STEP = 0.25   # along a digit's line, mm
SLICE = 0.6   # half the thickness of a cut, mm
ACROSS = 17   # points across a pulley
ROUND = 28    # points round a sheath
DIGITS = {"thumb": "first", "index": "second", "middle": "third", "ring": "fourth", "little": "fifth"}
JOINTS = {"knuckle": "knuckle (MCP)", "middle": "middle joint (PIP)", "end": "end joint (DIP)", "thumb end": "end joint (IP)"}


def load(name):
    spec = importlib.util.spec_from_file_location(name, os.path.join(HERE, name + ".py"))
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


lay = load("shoulder_ligaments")
base, unit = lay.base, lay.unit


def called(digit):
    return "Thumb" if digit == "thumb" else f"{digit.capitalize()} finger"


class Atlas:
    def __init__(self):
        self.parts = {}
        for e in base.read_json(base.ATLAS, "manifest.json")["elements"]:
            if e["release"] == "release4.0_isa_obj99":
                self.parts[e["structure"]] = os.path.join(base.ATLAS, e["path"])

    def id(self, name):
        return os.path.splitext(os.path.basename(self.parts[name]))[0]

    def bone(self, name):
        return lay.Bone(*lay.nerves.mesh(self.parts[name]))


class Line:
    """A smooth line with a side and a front at each place on it, and what lies about it read along it."""

    def follow(self, line, smooth=4.0):
        self.line = gaussian_filter1d(line, smooth / STEP, axis=0, mode="nearest")
        self.t = unit(gaussian_filter1d(np.gradient(self.line, axis=0), 2.0 / STEP, axis=0, mode="nearest"))
        self.s = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(self.line, axis=0), axis=1))])
        self.tree = cKDTree(self.line)

    def flat(self, points):
        """Points as (along the line, to the thumb's side, to the palm)."""
        k = self.tree.query(points)[1]
        off = points - self.line[k]
        return np.stack([self.s[k] + np.einsum("ij,ij->i", off, self.t[k]), np.einsum("ij,ij->i", off, self.r[k]), np.einsum("ij,ij->i", off, self.p[k])], axis=1)

    def solid(self, places):
        """The way back from `flat`."""
        s = places[..., 0]
        at = [np.stack([np.interp(s, self.s, v[:, c]) for c in range(3)], axis=-1) for v in (self.line, self.r, self.p)]
        return at[0] + places[..., 1:2] * at[1] + places[..., 2:3] * at[2]

    def cut(self, cloud, s, half=SLICE):
        return cloud[np.abs(cloud[:, 0] - s) < half][:, 1:]


class Run(Line):
    """The line down the middle of some tendons, from a place on them onwards."""

    def __init__(self, clouds, start, way, stop, front, reach):
        cloud = np.concatenate(clouds)
        here, marks = start, []
        way = unit(way)
        for _ in range(400):
            near = cloud[(np.abs((cloud - here) @ way) < 1.0) & (np.linalg.norm(cloud - here, axis=1) < reach)]
            if len(near) < 6:
                break
            low, high = near.min(axis=0), near.max(axis=0)
            marks.append(0.5 * (low + high))
            if stop(marks[-1]):
                break
            if len(marks) > 6:
                way = unit(0.7 * way + 0.3 * unit(marks[-1] - marks[-6]))
            here = marks[-1] + 1.0 * way
        marks = np.array(marks)
        gone = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(marks, axis=0), axis=1))])
        at = np.arange(0, gone[-1], STEP)
        self.follow(np.stack([np.interp(at, gone, marks[:, c]) for c in range(3)], axis=1), 3.0)
        self.p = unit(front - (self.t @ front)[:, None] * self.t)
        self.r = np.cross(self.t, self.p)
        self.flat_tendons = self.flat(cloud[self.tree.query(cloud)[0] < reach])

    def where(self, way, level):
        """The place on the line that is `level` along a way."""
        return float(self.s[np.argmin(np.abs(self.line @ way - level))])


class Digit(Line):
    """One digit: its bones, a line through its joints, and at each place on it which way the palm is."""

    def __init__(self, atlas, name, tendons):
        self.name = name
        rows = ["proximal", "distal"] if name == "thumb" else ["proximal", "middle", "distal"]
        tail = "thumb" if name == "thumb" else f"{name} finger"
        self.bones = [atlas.bone(f"{DIGITS[name]} metacarpal")] + [atlas.bone(f"{r} phalanx of {tail}") for r in rows]
        self.joints = ["knuckle", "thumb end"] if name == "thumb" else ["knuckle", "middle", "end"]
        middles = [b.points.mean(axis=0) for b in self.bones]
        ends = []
        for bone, before, after in zip(self.bones, [None, *middles[:-1]], [*middles[1:], None]):
            way = unit(np.linalg.svd(bone.vertices - bone.vertices.mean(axis=0), full_matrices=False)[2][0])
            toward = (after if after is not None else bone.points.mean(axis=0)) - (before if before is not None else bone.points.mean(axis=0))
            way = way if way @ toward > 0 else -way
            along = bone.points @ way
            ends.append([bone.points[along < along.min() + 2].mean(axis=0), bone.points[along > along.max() - 2].mean(axis=0)])
        marks = [ends[0][0], *[0.5 * (ends[k][1] + ends[k + 1][0]) for k in range(len(ends) - 1)], ends[-1][1]]
        line = np.concatenate([np.linspace(a, b, max(int(np.linalg.norm(b - a) / STEP), 2), endpoint=False) for a, b in zip(marks, marks[1:])] + [[marks[-1]]])
        self.follow(line)
        near = [p[self.tree.query(p)[0] < 14] for p in tendons]
        self.p = self.palm(near)
        self.r = np.cross(self.t, self.p)  # to one side; turned to the thumb's side by the hand
        self.tendons = near

    def palm(self, tendons):
        """Which way the tendons lie from the line, smoothly along it."""
        deep = tendons[0]
        k = self.tree.query(deep)[1]
        ways = np.full((len(self.line), 3), np.nan)
        for i in range(0, len(self.line), 4):
            here = deep[np.abs(k - i) <= 4]
            if len(here) > 8:
                off = here.mean(axis=0) - self.line[i]
                off -= (off @ self.t[i]) * self.t[i]
                if np.linalg.norm(off) > 1.0:
                    ways[i] = unit(off)
        known = np.flatnonzero(~np.isnan(ways[:, 0]))
        filled = np.stack([np.interp(np.arange(len(ways)), known, ways[known, c]) for c in range(3)], axis=1)
        filled = gaussian_filter1d(filled, 5.0 / STEP, axis=0, mode="nearest")
        return unit(filled - np.einsum("ij,ij->i", filled, self.t)[:, None] * self.t)

    def settle(self, side):
        """Turns `r` to the thumb's side and reads bones and tendons along the line."""
        if np.einsum("ij,j->", self.r, side) < 0:
            self.r = -self.r
        self.flat_bones = [self.flat(b.points) for b in self.bones]
        soft = np.concatenate([self.flat(p) for p in self.tendons])
        # The superficial flexor's slips end round the back of the bone, where
        # no pulley or sheath holds them: only what is on its palm side counts.
        hard = np.concatenate(self.flat_bones)
        at = np.arange(hard[:, 0].min(), hard[:, 0].max(), 1.0)
        cuts = [self.cut(hard, s)[:, 1] for s in at]
        middle = np.interp(soft[:, 0], [s for s, c in zip(at, cuts) if len(c)], [0.5 * (c.min() + c.max()) for c in cuts if len(c)])
        self.flat_tendons = soft[soft[:, 2] > middle]

    def span(self, k):
        """Where bone `k` starts and ends along the line."""
        s = self.flat_bones[k][:, 0]
        return np.quantile(s, 0.002), np.quantile(s, 0.998)


def pooled(studies, key, finger):
    """The mean of the studies that measured it, by their number of hands."""
    those = [(s[key][finger], s["hands"]) for s in studies if key in s]
    return sum(v * n for v, n in those) / sum(n for _, n in those)


def pulley_places(pulleys, digit, i):
    """The pulleys' lengths in finger `i`, and where along it A2 begins and ends, A1 ends, A4 begins and A5 ends."""
    near, far = digit.span(1)
    place, by = pulleys["place"], {key: pooled(pulleys["lengths"], key, i) for key in ("a1", "a2", "c1", "a3", "a4", "a5", "gap")}
    share = (far - near) / place["a2_end"]["of"]
    a2_end = far - place["a2_end"]["mm"] * share
    a2 = a2_end - by["a2"]
    a4 = a2_end + place["a4_start"]["mm"] * share
    return by, a2, a2_end, a2 - by["gap"], a4, a4 + by["a4"] + place["a5_end"]["mm"][i]


def swell(points, by):
    turn = np.linspace(0, 2 * np.pi, 12, endpoint=False)
    return (points[:, None] + by * np.stack([np.cos(turn), np.sin(turn)], axis=1)[None]).reshape(-1, 2)


def evenly(row, n):
    gone = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(row, axis=0), axis=1))])
    at = np.linspace(0, gone[-1], n)
    return np.stack([np.interp(at, gone, row[:, c]) for c in range(row.shape[1])], axis=1)


def over(tendons, bone):
    """The string pulled tight round tendons and bone, from where it leaves the bone to where it comes back."""
    both = np.concatenate([tendons, bone])
    ring = ConvexHull(both).vertices
    soft = ring < len(tendons)
    middle = tendons.mean(axis=0)
    if soft.all():
        return None
    if not soft.any():  # the tendons lie in a groove, and the string goes from brink to brink
        a, b = both[ring], both[np.roll(ring, -1)]
        over_it = (np.minimum(a[:, 0], b[:, 0]) <= middle[0]) & (np.maximum(a[:, 0], b[:, 0]) >= middle[0])
        k = max(np.flatnonzero(over_it), key=lambda k: a[k, 1] + b[k, 1])
        row = np.array([a[k], b[k]])
        return row if row[0, 0] < row[-1, 0] else row[::-1]
    n = len(ring)
    # It lies on the bone's far side, and is off the bone from the first
    # tendon it meets either way round from there to the last.
    back = int(np.argmin(np.where(soft, np.inf, both[ring][:, 1])))
    front = [k for k in range(back, back + n) if soft[k % n]]
    a, b = front[0] - 1, front[-1] + 1
    row = np.array([both[ring[k % n]] for k in range(a, b + 1)])
    return row if row[0, 0] < row[-1, 0] else row[::-1]


def pulley(digit, plates, start, end, clear, thickness, slant=0.0, across=ACROSS, smooth=0.6):
    """A pulley from `start` to `end`: strings side by side, thickened outwards. `slant` sets its two ends that far apart.

    `start` and `end` may each be a pair, for the side away from the thumb and the side towards it.
    """
    lean = 0.5 * slant * np.array([-1.0, 1.0])
    first, last = np.broadcast_to(start, 2) + lean, np.broadcast_to(end, 2) + lean
    whole = np.linspace(first.min(), last.max(), max(int(round((last.max() - first.min()) / 0.5)) + 1, 6))
    hard = np.concatenate(digit.flat_bones + plates)
    rows, known = [], []
    for s in whole:
        soft, bone = digit.cut(digit.flat_tendons, s), digit.cut(hard, s)
        row = over(swell(soft, clear), bone) if len(soft) > 5 and len(bone) > 5 else None
        if row is not None:
            rows.append(evenly(row, across))
            known.append(s)
    if len(known) < 3:
        raise SystemExit(f"no string leaves the bone near {first[0]:.1f} mm")
    rows = gaussian_filter1d(np.array(rows), smooth / 0.5, axis=0, mode="nearest")
    side = np.linspace(0, 1, across)[None]
    steps = np.linspace(0, 1, max(int(round((last - first).max() / 0.6)) + 1, 5))[:, None]
    at = (first[0] + (first[1] - first[0]) * side) * (1 - steps) + (last[0] + (last[1] - last[0]) * side) * steps
    flat = np.stack([np.stack([np.interp(at[:, j], known, rows[:, j, c]) for j in range(across)], axis=1) for c in range(2)], axis=2)
    grid = digit.solid(np.concatenate([at[..., None], flat], axis=2))
    way = unit(np.cross(np.gradient(grid, axis=0), np.gradient(grid, axis=1)) + 1e-12)
    middle = across // 2
    palm = np.stack([np.interp(at[:, middle], digit.s, digit.p[:, c]) for c in range(3)], axis=1)
    if np.einsum("ij,ij->", way[:, middle], palm) < 0:
        way = -way
    grid = grid + 0.5 * thickness * way
    return lay.thicken(grid, np.full(grid.shape[:2], thickness))


def tube(digit, start, end, clear, thickness, round_=ROUND):
    """A sheath: at each place along it the string pulled tight round the tendons, its points evenly spaced."""
    rings, at = [], []
    for s in np.arange(start, end, 0.7):
        soft = digit.cut(digit.flat_tendons, s)
        if len(soft) < 8:
            continue
        soft = swell(soft, clear + 0.5 * thickness)
        hull = soft[ConvexHull(soft).vertices]  # anticlockwise
        middle = 0.5 * (hull.min(axis=0) + hull.max(axis=0))
        # Every ring starts where it passes the middle on the thumb's side.
        last, nxt = hull, np.roll(hull, -1, axis=0)
        k = int(np.flatnonzero((last[:, 1] < middle[1]) & (nxt[:, 1] >= middle[1]))[0])
        share = (middle[1] - last[k, 1]) / (nxt[k, 1] - last[k, 1])
        first = last[k] + share * (nxt[k] - last[k])
        ring = np.concatenate([[first], np.roll(hull, -(k + 1), axis=0), [first]])
        rings.append(evenly(ring, round_ + 1)[:-1])
        at.append(s)
    rings = gaussian_filter1d(np.array(rings), 1.5, axis=0, mode="nearest")
    grid = digit.solid(np.concatenate([np.repeat(np.array(at)[:, None], round_, axis=1)[..., None], rings], axis=2))
    return lay.thicken(grid, np.full(grid.shape[:2], thickness), True)


def plate(digit, k, length, thickness, width):
    """The palmar plate of joint `k`: from the base of the bone beyond back over the head, on the bones."""
    far = digit.span(k + 1)[0]
    hard = np.concatenate([digit.flat_bones[k], digit.flat_bones[k + 1]])
    rows = np.linspace(far + 1.6, far + 1.6 - length, 15)
    sides = np.linspace(-0.5, 0.5, 13) * width
    centre = np.median(digit.cut(digit.flat_tendons, far, 2.0)[:, 0])
    low, room = np.zeros((15, 13)), np.zeros((15, 13))
    for i, s in enumerate(rows):
        bone, soft = digit.cut(hard, s, 0.8), digit.cut(digit.flat_tendons, s, 0.8)
        for j, x in enumerate(sides + centre):
            near = bone[np.abs(bone[:, 0] - x) < 0.9]
            low[i, j] = near[:, 1].max() if len(near) else np.nan
            near = soft[np.abs(soft[:, 0] - x) < 0.6]
            room[i, j] = near[:, 1].min() - 0.45 if len(near) else np.inf
    for row in low:
        good = ~np.isnan(row)
        row[:] = np.interp(np.arange(13), np.flatnonzero(good), row[good])
    low = gaussian_filter1d(gaussian_filter1d(low, 1.0, axis=0, mode="nearest"), 1.0, axis=1, mode="nearest") + 0.1
    thick = np.clip(np.minimum(low + thickness, room) - low, 0.4, thickness)
    thick = gaussian_filter1d(gaussian_filter1d(thick, 0.8, axis=0, mode="nearest"), 0.8, axis=1, mode="nearest")
    thick = np.maximum(thick * np.sqrt(np.clip(1.0 - (2 * sides / width) ** 4, 0, 1))[None] * np.minimum(1.0, 0.35 + np.minimum(np.arange(15), np.arange(15)[::-1]) / 4.0)[:, None], 0.3)  # rounded edges
    flat = np.stack([np.repeat(rows[:, None], 13, axis=1), np.repeat((sides + centre)[None], 15, axis=0), low + 0.5 * thick], axis=2)
    grid = digit.solid(flat)
    half = 0.5 * thick[..., None] * np.array([0.0, 0.0, 1.0])
    return grid, thick, np.concatenate([flat - half, flat + half]).reshape(-1, 3)


def axis_of(digit, k):
    """The middle of the curve of a hinge's head, seen from the side: (along, to the palm)."""
    cloud, end = digit.flat_bones[k], digit.span(k)[1]
    head = cloud[cloud[:, 0] > end - 7.0]
    middle = head[:, [0, 2]].mean(axis=0) + [0.5, 0.0]
    off = head[:, [0, 2]] - middle
    turn, far = np.degrees(np.arctan2(off[:, 1], off[:, 0])), np.linalg.norm(off, axis=1)
    rim = np.array([head[(np.abs(turn - a) < 5)][:, [0, 2]][np.argmax(far[np.abs(turn - a) < 5])] for a in range(-60, 100, 8)])
    solved = np.linalg.lstsq(np.column_stack([2 * rim, np.ones(len(rim))]), (rim ** 2).sum(axis=1), rcond=None)[0]
    return solved[:2], float(np.sqrt(solved[2] + solved[:2] @ solved[:2]))


def borders(digit, k, s):
    """The bone's back and palm faces at a place on the line."""
    cut = digit.cut(digit.flat_bones[k], s, 0.8)[:, 1]
    return cut.min(), cut.max()


def side_of(digit, k, s, y, side):
    """The place on the side of bone `k` that is `s` along and `y` to the palm."""
    cloud = digit.flat_bones[k]
    near = cloud[(np.abs(cloud[:, 0] - s) < 0.8) & (np.abs(cloud[:, 2] - y) < 0.8)]
    return digit.solid(near[np.argmax(side * near[:, 1])][None])[0]


def collateral(digit, k, side, spec):
    """The strands of one collateral ligament of joint `k`; `side` is 1 on the thumb's side."""
    knuckle = spec["knuckle"]
    end, start = digit.span(k)[1], digit.span(k + 1)[0]
    if k == 0:
        whole = knuckle["origin_dorsal"] + knuckle["origin_volar"]
        if digit.name == "thumb":
            m = spec["thumb"]["radial" if side > 0 else "ulnar"]
            s0, size = end - m["origin_joint"], 1.0
            y0 = borders(digit, 0, s0)[0] + m["origin_dorsal"]
        else:
            back, front = borders(digit, 0, end - knuckle["origin_joint"])
            size = (front - back) / whole
            s0 = end - knuckle["origin_joint"] * size
            back, front = borders(digit, 0, s0)
            y0 = back + (front - back) * knuckle["origin_dorsal"] / whole
    else:
        (s0, y0), _ = axis_of(digit, k)
        y0 += 0.24
        size = None
    whole = knuckle["insertion_dorsal"] + knuckle["insertion_volar"]
    back, front = borders(digit, k + 1, start + knuckle["insertion_joint"])
    scale = (front - back) / whole
    if k == 0 and digit.name == "thumb":
        m = spec["thumb"]["radial" if side > 0 else "ulnar"]
        s1 = start + m["insertion_joint"]
        y1 = borders(digit, 1, s1)[1] - m["insertion_volar"]
    else:
        s1 = start + knuckle["insertion_joint"] * scale
        back, front = borders(digit, k + 1, s1)
        y1 = back + (front - back) * knuckle["insertion_dorsal"] / whole
    size = scale if size is None else size
    a, b = side_of(digit, k, s0, y0, side), side_of(digit, k + 1, s1, y1, side)
    out = side * np.array([np.interp(0.5 * (s0 + s1), digit.s, digit.r[:, c]) for c in range(3)])
    across = unit(np.cross(b - a, out))
    widths = np.mean(knuckle["origin_size"]) * size, np.mean(knuckle["insertion_size"]) * scale
    starts = lay.spread(digit.bones[k], a, across, widths[0], out)
    ends = lay.spread(digit.bones[k + 1], b, across, widths[1], out)
    starts, ends = lay.even(digit.bones[k], starts), lay.even(digit.bones[k + 1], ends)
    grid = lay.lay(starts, ends, digit.bones[k: k + 2], 0.5 * spec["thickness"]["mm"] + 0.1)
    return grid, lay.profile([spec["thickness"]["mm"]] * 3)


def wrist(atlas, spec, everything, add, described, judged, measured):
    """The sheaths that cross the wrist, and the band that holds the extensors down."""
    band, sheaths = spec["extensor_retinaculum"], spec["wrist_sheaths"]
    wall, off = spec["sheaths"]["thickness_mm"], spec["sheaths"]["clear_mm"]
    bones = {n: atlas.bone(n) for n in ("radius", "ulna", "scaphoid", "lunate", "triquetral", "pisiform", "trapezium", "trapezoid", "capitate", "hamate",
                                        "first metacarpal", "second metacarpal", "third metacarpal", "fifth metacarpal")}
    carpals = np.concatenate([bones[n].points for n in ("scaphoid", "lunate", "triquetral", "capitate", "hamate", "trapezoid")])
    heart, knuckle = carpals.mean(axis=0), bones["third metacarpal"].points.mean(axis=0)
    shaft = bones["radius"].points
    way = unit(heart - 0.5 * (shaft[np.abs(np.linalg.norm(shaft - heart, axis=1) - 80) < 3].mean(axis=0) + bones["ulna"].points[np.abs(np.linalg.norm(bones["ulna"].points - heart, axis=1) - 80) < 3].mean(axis=0)))
    level = {n: (np.quantile(b.points @ way, 0.001), np.quantile(b.points @ way, 0.999)) for n, b in bones.items()}
    tendon = lambda *names: [atlas.bone(n).points for n in names]
    tunnel = atlas.bone("flexor retinaculum of wrist").points
    top = np.quantile(tunnel @ way, 0.01)
    palm = unit(tunnel.mean(axis=0) - heart)
    everything.extend(b for n, b in bones.items() if "metacarpal" not in n)

    def tracked(clouds, start, stop, front, reach):
        cloud = np.concatenate(clouds)
        here = cloud[np.abs(cloud @ way - start) < 1.0]
        return Run(clouds, 0.5 * (here.min(axis=0) + here.max(axis=0)), way, stop, front, reach)

    # The extensors' band first: the sheaths under it start from its edges.
    groups = {g["key"]: tendon(*g["tendons"]) for g in sheaths["extensors"]}
    guide = Line()
    marks = [heart - 70 * way, heart, knuckle]
    guide.follow(np.concatenate([np.linspace(a, b, int(np.linalg.norm(b - a) / STEP), endpoint=False) for a, b in zip(marks, marks[1:])]), 8.0)
    guide.p = unit(-palm - (guide.t @ -palm)[:, None] * guide.t)
    guide.r = np.cross(guide.t, guide.p)
    if guide.r[0] @ (bones["first metacarpal"].points.mean(axis=0) - knuckle) < 0:
        guide.r = -guide.r
    near = lambda p: p[guide.tree.query(p)[0] < 45]
    guide.flat_tendons = np.concatenate([guide.flat(near(p)) for g in groups.values() for p in g])
    # The band is fixed to the radius's edge, not to the bones beyond it: past
    # the styloid that edge is carried straight on.
    edge = guide.flat(near(shaft))
    tip = np.quantile(edge[:, 0], 0.999) - band["edge_mm"]
    edge = edge[np.abs(edge[:, 0] - tip) < SLICE]
    on = np.concatenate([edge + [step, 0, 0] for step in np.arange(0, band["edge_mm"] + band["radial"]["beyond_mm"] + 2, 0.5)])
    guide.flat_bones = [guide.flat(near(b.points)) for n, b in bones.items() if n in ("radius", "ulna", "triquetral")] + [on]
    styloid = {n: float(np.quantile(guide.flat(near(bones[n].points))[:, 0], 0.999)) for n in ("radius", "ulna")}
    # On the other side it goes from the ulna's edge to the triquetral bone's.
    side = lambda n: guide.flat(near(bones[n].points))
    outmost = lambda p, at: (lambda q: q[np.argmin(q[:, 1])])(p[np.abs(p[:, 0] - at) < SLICE])
    ulna, three = side("ulna"), side("triquetral")
    posts = np.array([outmost(ulna, styloid["ulna"] - 12), outmost(ulna, styloid["ulna"] - band["edge_mm"]), outmost(three, three[:, 0].mean()), outmost(three, three[:, 0].mean()) + [30, 0, 0]])
    guide.flat_bones.append(np.concatenate([a + (b - a) * np.linspace(0, 1, 100)[:, None] for a, b in zip(posts, posts[1:])]))
    edges = {side: (styloid[bone] - band[side]["before_mm"], styloid[bone] + band[side]["beyond_mm"]) for side, bone in (("ulnar", "ulna"), ("radial", "radius"))}
    solid = pulley(guide, [], (edges["ulnar"][0], edges["radial"][0]), (edges["ulnar"][1], edges["radial"][1]), off + wall + 0.05, band["thickness"]["mm"], across=61, smooth=band["smooth_mm"])
    add("extensor_retinaculum", "Extensor retinaculum of the wrist", solid,
        [described(band), measured("extent", band["extent"]), measured("thickness", band["thickness"]), measured("width", band["check"]), judged(band)], bones=("radius", "hand"))

    base_of = lambda n: level[n][0]
    third = lambda n: level[n][0] + (level[n][1] - level[n][0]) / 3.0
    for g in sheaths["extensors"]:
        ends = {"base": lambda n: base_of(n) - sheaths["before_base_mm"], "third": third}[g["to"]](g["metacarpal"])
        run = tracked(groups[g["key"]], level["radius"][1] - 60, lambda p, e=ends: p @ way > e + 4, -palm, g["reach_mm"])
        # Where the band's near edge crosses this tendon.
        middle = guide.flat(run.line)
        share = np.clip((middle[:, 1] - guide.flat_tendons[:, 1].min()) / np.ptp(guide.flat_tendons[:, 1]), 0, 1)
        edge = edges["ulnar"][0] + (edges["radial"][0] - edges["ulnar"][0]) * share
        start = float(run.s[np.argmin(np.abs(middle[:, 0] - (edge - sheaths["above_band_mm"])))])
        end = run.where(way, ends)
        print(f"  {g['key']}: {end - start:.1f} mm long")
        add(f"extensor_sheath_{g['key']}", g["name"], tube(run, start, end, off, wall, 72 if g["key"] == "4" else 40), [described(sheaths), {"of": "length", "kind": "derived", "source": "", "note": f"Drawn {end - start:.0f} mm long."}, judged(sheaths)],
            kind="sheath", bones=(g["rides_on"], "hand"), wraps=g["tendons"])

    flexors, thumb = sheaths["flexors"], sheaths["thumb_flexor"]
    end = np.mean(level["third metacarpal"])
    run = tracked(tendon(*flexors["tendons"]), top - flexors["above_mm"] - 4, lambda p: p @ way > end + 4, palm, 40)
    start, stop = run.where(way, top - flexors["above_mm"]), run.where(way, end)
    print(f"  flexors: {stop - start:.1f} mm long")
    add("common_flexor_sheath", "Common sheath of the finger flexors (ulnar bursa)", tube(run, start, stop, off, wall, 72), [described(flexors), measured("which join", flexors["joins"]), judged(flexors)],
        kind="sheath", bones=("radius", "hand"), wraps=flexors["tendons"])
    tip = atlas.bone("distal phalanx of thumb").points
    joint = atlas.bone("proximal phalanx of thumb").points
    toward = unit(tip.mean(axis=0) - joint.mean(axis=0))
    run = tracked(tendon(*thumb["tendons"]), top - thumb["above_mm"] - 4, lambda p: (p - tip.mean(axis=0)) @ toward > -2, palm, 9)
    start, stop = run.where(way, top - thumb["above_mm"]), run.where(toward, np.quantile(tip @ toward, 0.01))
    print(f"  thumb flexor: {stop - start:.1f} mm long")
    add("thumb_flexor_sheath", "Thumb: tendon sheath (radial bursa)", tube(run, start, stop, off, wall), [described(thumb), measured("which join", flexors["joins"]), judged(thumb)],
        kind="sheath", bones=("radius", "hand"), wraps=thumb["tendons"])


def digits_of(atlas, laid=True):
    """Every digit with its own tendons, read along its line: the fingers' flexors as `finger_flexors.py` lays them, or as the atlas has them."""
    deep, shallow = atlas.bone("flexor digitorum profundus"), atlas.bone(next(n for n in atlas.parts if n.startswith("flexor digitorum superficialis: hum")))
    long_thumb = atlas.bone("flexor pollicis longus")
    digits = {}
    lines = {}
    for name in DIGITS:
        digits[name] = Digit(atlas, name, [long_thumb.points] if name == "thumb" else [deep.points, shallow.points])
        lines[name] = digits[name].tree
    for name in list(DIGITS)[1:]:  # each finger's own tendons only
        digit = digits[name]
        mine = []
        for cloud in digit.tendons:
            far = np.stack([lines[other].query(cloud)[0] for other in DIGITS if other != "thumb"], axis=1)
            mine.append(cloud[far.argmin(axis=1) == list(DIGITS)[1:].index(name)])
        digit.tendons = mine
        digit.p = digit.palm(mine)
        digit.r = np.cross(digit.t, digit.p)
    if laid:  # the way to the palm stays the atlas's, so that places mean the same to both tools
        flexors = load("finger_flexors").Reshaped()
        clouds = []
        for part in ("flexor digitorum profundus", next(n for n in atlas.parts if n.startswith("flexor digitorum superficialis: hum"))):
            clouds.append(lay.Bone(*flexors.mesh(atlas.id(part), *lay.nerves.mesh(atlas.parts[part]))).points)
        for name in list(DIGITS)[1:]:
            digits[name].tendons = []
            for cloud in clouds:
                far = np.stack([lines[other].query(cloud)[0] for other in DIGITS if other != "thumb"], axis=1)
                digits[name].tendons.append(cloud[far.argmin(axis=1) == list(DIGITS)[1:].index(name)])
    first, last = (digits[n].bones[0].points.mean(axis=0) for n in ("index", "little"))
    for name, digit in digits.items():
        digit.settle(first - last if name != "thumb" else digit.bones[0].points.mean(axis=0) - first)
    return digits


def main():
    arguments = [a for a in sys.argv[1:] if not a.startswith("--")]
    out, = arguments
    with open(os.path.join(HERE, "../..", SPEC), "rb") as fh:
        spec = tomllib.load(fh)
    atlas = Atlas()
    digits = digits_of(atlas)
    bodies = []
    pulleys, cords, plates, sheaths, cross = (spec[k] for k in ("pulleys", "collaterals", "plates", "sheaths", "cross_ligament"))

    def described(entry):
        return {"of": "place", "kind": "described", "source": "gray1918", "note": f"Page {entry['page']}: \u201c{entry['text']}\u201d"}

    def judged(entry):
        return {"of": "shape", "kind": "judged", "source": "", "note": entry["chosen"]}

    def measured(of, entry, note=None):
        note = note or entry["note"]
        return {"of": of, "kind": "measured", "source": entry["source"], "note": note[0].upper() + note[1:] + "."}

    everything = [b for d in digits.values() for b in d.bones]

    def add(key, name, solid, said, digit=None, kind="ligament", bones=("hand", "hand"), wraps=(), along=()):
        vertices, faces = solid
        for _ in range(12):
            deep = False
            for bone in everything if digit is None else digit.bones:
                height, way = bone.height(vertices)
                sunk = height < -0.2
                if not sunk.any():
                    continue
                deep = deep or height.min() < -0.25
                vertices = vertices.copy()
                vertices[sunk] -= way[sunk] * (height[sunk] + 0.2)[:, None]
            if not deep:
                break
        depth = min(float(b.height(vertices)[0].min()) for b in (everything if digit is None else digit.bones))
        print(f"{name:72s} {lay.volume(vertices, faces):7.1f} mm3, {depth:+5.2f} mm from bone at the nearest (less than 0 is inside)")
        bodies.append({"id": key, "name": name, "kind": kind, "bones": list(bones), "provenance": said, **lay.write(vertices, faces), "along": list(along), "wraps": [atlas.id(n) for n in wraps]})

    edges = {}
    for number, (name, digit) in enumerate(digits.items()):
        label, thumb = called(name), name == "thumb"
        solid_plates = []
        for k, joint in enumerate(digit.joints):
            sizes = plates["thumb"] if k == 0 else plates["finger"]
            width = 0.7 * np.ptp(digit.cut(digit.flat_bones[k + 1], digit.span(k + 1)[0] + 2.0, 0.8)[:, 0])
            if thumb and k == 0:
                width = plates["thumb"]["width"]
            grid, thick, flat = plate(digit, k, sizes["length"], plates["finger"]["thickness"], width)
            solid_plates.append(flat)
            if k == 0:
                edges[name] = grid
            drawn = {"of": "size", "kind": "derived", "source": "", "note": f"Drawn {sizes['length']:.1f} mm long, {width:.1f} wide and {thick.mean():.1f} thick on average."}
            add(f"palmar_plate_{name}_{joint.replace(' ', '_')}", f"{label}: palmar plate, {JOINTS[joint]}", lay.thicken(grid, thick),
                [described(plates), measured("size", plates["finger"]), *([measured("size", plates["thumb"])] if k == 0 else []), drawn, judged(plates)], digit)
            for side, word in ((1, "radial"), (-1, "ulnar")):
                grid, thick = collateral(digit, k, side, cords)
                source = cords["thumb"] if thumb and k == 0 else cords["knuckle"]
                said = [described(cords), measured("attachments", source), *([measured("attachments", cords["hinge"])] if k else []), measured("thickness", cords["thickness"]),
                        {"of": "length", "kind": "derived", "source": "", "note": f"Drawn {lay.lengths(grid).mean():.1f} mm long."}, judged(cords)]
                add(f"{word}_collateral_{name}_{joint.replace(' ', '_')}", f"{label}: {word} collateral ligament, {JOINTS[joint]}", lay.thicken(grid, thick), said, digit)

        clear = sheaths["clear_mm"] + sheaths["thickness_mm"] + 0.05
        thick = pulleys["thickness"]["others"]["mm"]
        near, far = digit.span(1)
        joints = [0.5 * (digit.span(k)[1] + digit.span(k + 1)[0]) for k in range(len(digit.joints))]
        if thumb:
            t = spec["thumb_pulleys"]
            at = joints[0] - 0.5 * t["a1_mm"]
            rows = []
            for key, title, length, gap in (("a1", "A1 pulley", t["a1_mm"], t["a1_av_mm"]), ("av", "variable (Av) pulley", t["av_mm"], t["av_oblique_mm"]),
                                            ("oblique", "oblique pulley", t["oblique_mm"], t["oblique_a2_mm"]), ("a2", "A2 pulley", t["a2_mm"], 0.0)):
                rows.append((key, title, at, at + length, thick))
                at += length + gap
            said = [{"of": "size", "kind": "measured", "source": t["source"], "note": "Lengths 5.06 ± 0.87 (A1), 5.38 ± 1.22 (Av), 4.68 ± 1.13 (oblique) and 6.04 ± 1.41 mm (A2), and the gaps between them, 55 thumbs."},
                    measured("thickness", pulleys["thickness"]["others"]), judged(t)]
            print(f"  thumb: A2 ends {far - rows[-1][3]:.1f} mm before the end of the proximal phalanx ({far - near:.1f} long)")
        else:
            i = number - 1
            by, a2, a2_end, a1_end, a4, a5_end = pulley_places(pulleys, digit, i)
            tip = digit.flat(digit.tendons[0])[:, 0].max()
            place, sizes = pulleys["place"], pulleys["thickness"]
            rows = [("a1", "A1 pulley", a1_end - by["a1"], a1_end, thick), ("a2", "A2 pulley", a2, a2_end, sizes["a2"][i]), ("c1", "C1 pulley, cross-shaped", a2_end, a2_end + by["c1"], thick),
                    ("a3", "A3 pulley", joints[1] - 0.5 * by["a3"], joints[1] + 0.5 * by["a3"], thick), ("a4", "A4 pulley", a4, a4 + by["a4"], sizes["a4"][i]),
                    ("a5", "A5 pulley", a5_end - by["a5"], a5_end, thick)]
            print(f"  {name}: A1 {rows[0][2] - joints[0]:+.1f} to {rows[0][3] - joints[0]:+.1f} mm about the knuckle; A4 from {a4 - joints[1]:.1f} mm beyond the middle joint "
                  f"(measured {place['a4_from_joint_check'][i]}), its middle at {(a4 + 0.5 * by['a4'] - digit.span(2)[0]) / np.ptp(digit.span(2)):.2f} of its bone; "
                  f"gaps C1-A3 {rows[3][2] - rows[2][3]:.1f}, A4-A5 {rows[5][2] - rows[4][3]:.1f}; A5 ends {joints[2] - a5_end:+.1f} mm before the end joint and {tip - a5_end:.1f} before the tendon does (measured 7.7)")
            said = [described(pulleys)]
            for study in pulleys["lengths"]:
                said.append({"of": "length", "kind": "measured", "source": study["source"], "note": "In this finger " + ", ".join(f"{'A1 to A2' if k == 'gap' else k.upper()} {study[k][i]}" for k in ("a1", "a2", "c1", "a3", "a4", "a5", "gap") if k in study) + f" mm; {study['note']}."})
            said += [{"of": "length", "kind": "derived", "source": "", "note": "Drawn, pooled by the number of hands: " + ", ".join(f"{k.upper()} {by[k]:.1f}" for k in ("a1", "a2", "c1", "a3", "a4", "a5")) + " mm."},
                     *(measured("place", place[k]) for k in ("a2_end", "a4_start", "a5_end")), measured("thickness", sizes), measured("thickness", sizes["others"]), measured("which there are", pulleys["pattern"]), judged(pulleys["pattern"])]
        for key, title, start, end, wall in rows:
            if key == "c1":
                slip = pulleys["pattern"]["slip_mm"]
                middle, lean = 0.5 * (start + end), end - start - slip
                one, other = (pulley(digit, solid_plates, middle - 0.5 * slip, middle + 0.5 * slip, clear + lift, wall, way * lean) for way, lift in ((1, 0.0), (-1, wall)))
                solid = np.concatenate([one[0], other[0]]), np.concatenate([one[1], other[1] + len(one[0])])
            else:
                solid = pulley(digit, solid_plates, start, end, clear, wall, -9.0 if key == "oblique" else 0.0)
            add(f"{key}_pulley_{name}", f"{label}: {title}", solid, said, digit)
        if not thumb:
            head = digit.flat_bones[0]
            wide = [(s, np.ptp(digit.cut(head, s)[:, 0])) for s in np.arange(joints[0] - 30, joints[0] - 3, 0.5)]
            shaft, ball = min(w for _, w in wide), max(w for _, w in wide)
            neck = max(s for s, w in wide if w < 0.5 * (shaft + ball))
            print(f"  {name}: the metacarpal's neck {joints[0] - neck:.1f} mm before the knuckle")
            said = [described(sheaths), *([measured("extent", sheaths["little"])] if name == "little" else []), judged(sheaths)]
            add(f"tendon_sheath_{name}", f"{label}: tendon sheath", tube(digit, neck, digit.span(3)[0], sheaths["clear_mm"], sheaths["thickness_mm"]), said, digit, "sheath")

    for one, other in (("index", "middle"), ("middle", "ring"), ("ring", "little")):
        pick = np.linspace(0, 14, lay.STRANDS).round().astype(int)
        a, b = edges[one][pick, 0], edges[other][pick, -1]  # ulnar edge of one, radial of the next
        heads = [digits[one].bones[0], digits[other].bones[0], digits[one].bones[1], digits[other].bones[1]]
        grid = lay.lay(a, b, heads, 0.5 * cross["thickness_mm"] + 0.1)
        add(f"deep_transverse_metacarpal_{one}_{other}", f"Deep transverse metacarpal ligament: {one} to {other} finger", lay.thicken(grid, lay.profile([cross["thickness_mm"]] * 3)),
            [described(cross), judged(cross)])

    wrist(atlas, spec, everything, add, described, judged, measured)

    text = json.dumps({"generated_by": "tools/meshes/hand_ligaments.py", "spec": SPEC, "frame": "the atlas's, mm: x to the subject's left, y back, z up", "bodies": bodies},
                      ensure_ascii=False, separators=(",", ":")) + "\n"
    if "--check" in sys.argv:
        with open(out, encoding="utf-8") as fh:
            if fh.read() != text:
                raise SystemExit(f"{out} differs from what the inputs give")
        print("hand ligaments: the committed file is what the inputs give")
    else:
        with open(out, "w", encoding="utf-8") as fh:
            fh.write(text)
    print(len(bodies), "bodies")


if __name__ == "__main__":
    main()
