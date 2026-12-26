#!/usr/bin/env python3
"""Lays the extensor hoods of the four fingers on the atlas's bones, for the dissection view.

Reads models/arm/ligaments/hood-spec.toml (what describes and what was measured of each part), the atlas's bones and
muscles and the hand's drawn ligaments, and writes models/arm/ligaments/extensor-hoods.json: the surface of each part
the atlas lacks, and new places for the ends of its tendons, by the number of the vertex in the atlas's file; all in the
atlas's frame (mm).

    .tools/seg-env/bin/python3 -I tools/meshes/extensor_hoods.py models/arm/ligaments/extensor-hoods.json

`--check` compares with the committed file instead of writing it. Needs numpy, scipy and scikit-image.

At every place along a finger a string is pulled tight round its bones, collateral ligaments and palmar plates. A place
on a hood is told by how far along the finger it is, how far round that string from the middle of the finger's back, and
how high over it.
"""
import importlib.util
import json
import os
import sys
import tomllib

import numpy as np
from scipy.ndimage import gaussian_filter, gaussian_filter1d
from scipy.spatial import ConvexHull

HERE = os.path.dirname(os.path.abspath(__file__))
SPEC = "models/arm/ligaments/hood-spec.toml"
FINGERS = ("index", "middle", "ring", "little")
ALONG = 0.5  # between the strings, mm
TURNS = np.radians(np.arange(-180, 181, 3))
CLEAR = 0.15  # how far a face stays off what is under it, mm
TAUT = 2.0  # how far along the finger a hollow is bridged, mm


def load(name):
    spec = importlib.util.spec_from_file_location(name, os.path.join(HERE, name + ".py"))
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


hand = load("hand_ligaments")
lay = hand.lay


class Reshaped(hand.Atlas):
    """The atlas with the ends of its tendons where this tool puts them."""

    def __init__(self):
        super().__init__()
        self.changes = {c["id"]: c for c in lay.base.read_json(HERE, "../../models/arm/ligaments/extensor-hoods.json")["reshaped"]}
        self.flexors = hand.load("finger_flexors").Reshaped()

    def mesh(self, name):
        vertices, faces = self.flexors.mesh(self.id(name), *lay.nerves.mesh(self.parts[name]))
        change = self.changes.get(self.id(name))
        if change:
            vertices[change["vertices"]] = np.array(change["points_mm"])
            a, b, c = (vertices[faces[:, k]] for k in range(3))
            same = lambda p, q: (p == q).all(axis=1)
            faces = faces[~(same(a, b) | same(b, c) | same(c, a))]
        return vertices, faces

    def bone(self, name):
        return lay.Bone(*self.mesh(name))


def ease(x, start, end):
    """0 before `start`, 1 after `end`, smoothly between."""
    t = np.clip((np.asarray(x, float) - start) / (end - start), 0.0, 1.0)
    return t * t * (3 - 2 * t)


class Back:
    """A finger's strings: how far from its line each lies at each turn about it."""

    def __init__(self, digit, bodies):
        self.digit = digit
        cloud = np.concatenate([*digit.flat_bones, *(digit.flat(b) for b in bodies)])
        spans = [digit.span(k) for k in range(4)]
        self.knuckle, self.middle, self.end = (0.5 * (spans[k][1] + spans[k + 1][0]) for k in range(3))
        self.s = np.arange(spans[1][0] - 45.0, spans[3][1] - 1.0, ALONG)
        self.z = np.zeros(len(self.s))
        raw = np.zeros((len(self.s), len(TURNS)))
        for i, s in enumerate(self.s):
            cut = digit.cut(cloud, s, 0.8)
            cut = cut[np.abs(cut[:, 0]) < 14.0]
            self.z[i] = 0.5 * (cut[:, 1].min() + cut[:, 1].max())
        self.z = gaussian_filter1d(self.z, 3.0 / ALONG)
        ways = np.stack([np.sin(TURNS), -np.cos(TURNS)], axis=1)  # to the thumb's side, and to the palm
        for i, s in enumerate(self.s):
            cut = digit.cut(cloud, s, 0.8)
            cut = cut[np.abs(cut[:, 0]) < 14.0] - [0.0, self.z[i]]
            planes = ConvexHull(cut).equations
            reach = ways @ planes[:, :2].T
            raw[i] = np.where(reach > 1e-9, -planes[:, 2] / np.where(reach > 1e-9, reach, 1.0), np.inf).min(axis=1)
        smooth = gaussian_filter1d(raw, TAUT / ALONG, axis=0)
        self.far = np.maximum(smooth, gaussian_filter(np.maximum(raw, smooth), (1.0, 0.7)))
        round_ = np.stack([self.far * np.sin(TURNS), self.far * np.cos(TURNS)], axis=-1)
        gone = np.concatenate([np.zeros((len(self.s), 1)), np.cumsum(np.linalg.norm(np.diff(round_, axis=1), axis=2), axis=1)], axis=1)
        self.gone = gone - gone[:, [len(TURNS) // 2]]

    def row(self, s):
        return np.clip((np.asarray(s, float) - self.s[0]) / ALONG, 0, len(self.s) - 1.001)

    def table(self, table, s, column):
        """A value from a table by place along and by (fractional) turn."""
        i, j = self.row(s), np.clip(column, 0, len(TURNS) - 1.001)
        a, b = i.astype(int), j.astype(int)
        u, v = i - a, j - b
        return (1 - u) * ((1 - v) * table[a, b] + v * table[a, b + 1]) + u * ((1 - v) * table[a + 1, b] + v * table[a + 1, b + 1])

    def column(self, turn):
        return (turn - TURNS[0]) / (TURNS[1] - TURNS[0])

    def turn(self, s, round_):
        """The turn at which one is so far round the string from the middle of the back."""
        s, round_ = np.broadcast_arrays(np.asarray(s, float), np.asarray(round_, float))
        low, high = np.full(s.shape, TURNS[0]), np.full(s.shape, TURNS[-1])
        for _ in range(26):
            half = 0.5 * (low + high)
            less = self.table(self.gone, s, self.column(half)) < round_
            low, high = np.where(less, half, low), np.where(less, high, half)
        return 0.5 * (low + high)

    def beside(self, s, y, high=0.0):
        """How far round the string the place on the back is that lies so far to the side, so high over it."""
        s, y = np.broadcast_arrays(np.asarray(s, float), np.asarray(y, float))
        low, high = np.full(s.shape, -0.5 * np.pi), np.full(s.shape, 0.5 * np.pi)
        for _ in range(26):
            half = 0.5 * (low + high)
            less = (self.table(self.far, s, self.column(half)) + high) * np.sin(half) < y
            low, high = np.where(less, half, low), np.where(less, high, half)
        return self.table(self.gone, s, self.column(0.5 * (low + high)))

    def flat(self, s, turn, high):
        far = self.table(self.far, s, self.column(turn)) + high
        z = np.interp(s, self.s, self.z)
        return np.stack([s, far * np.sin(turn), z - far * np.cos(turn)], axis=-1)

    def place(self, s, round_, high):
        """Points of the atlas from places on the hood."""
        s, round_, high = np.broadcast_arrays(*(np.asarray(v, float) for v in (s, round_, high)))
        return self.digit.solid(self.flat(s, self.turn(s, round_), high))

    def read(self, flat):
        """The turn, the way round and the height of places given along, to the side and to the palm."""
        s, y, z = flat.T
        up = np.interp(s, self.s, self.z) - z
        turn = np.arctan2(y, up)
        return turn, self.table(self.gone, s, self.column(turn)), np.hypot(y, up) - self.table(self.far, s, self.column(turn))


def sheet(back, s, inner, outer, thickness, across):
    """A closed sheet between two lines along the finger, its face on what lies under it."""
    t = np.linspace(0, 1, across)
    round_ = inner[:, None] * (1 - t) + outer[:, None] * t
    s = np.broadcast_to(s[:, None], round_.shape)
    thick = np.broadcast_to(np.asarray(thickness, float).reshape(-1, 1), round_.shape).copy()
    grid = back.place(s, round_, CLEAR + 0.5 * thick)
    edge = np.minimum(np.linspace(0, 1, across), np.linspace(1, 0, across)) * (across - 1)
    return lay.thicken(grid, thick * np.where(edge < 0.5, 0.5, 1.0))


def joined(solids):
    points, faces, count = [], [], 0
    for p, f in solids:
        points.append(p)
        faces.append(np.asarray(f) + count)
        count += len(p)
    return np.concatenate(points), np.concatenate(faces)


def main():
    out, = [a for a in sys.argv[1:] if not a.startswith("--")]
    with open(os.path.join(HERE, "../..", SPEC), "rb") as fh:
        spec = tomllib.load(fh)
    atlas = hand.Atlas()
    digits = hand.digits_of(atlas)
    lines = [digits[name].tree for name in hand.DIGITS]
    drawn = lay.base.read_json(HERE, "../../models/arm/ligaments/hand-ligaments.json")["bodies"]
    backs = {}
    for name in FINGERS:
        about = [np.array(b["points_mm"]) for b in drawn if b["id"].split("_")[-2] == name and ("collateral" in b["id"] or "palmar_plate" in b["id"])]
        backs[name] = Back(digits[name], about)
        print(f"{name}: knuckle, middle and end joint at {backs[name].knuckle:.1f}, {backs[name].middle:.1f} and {backs[name].end:.1f} along; {len(about)} ligaments under it")

    def of(name, points):
        """Which of some points belong to a finger: nearest to its line."""
        far = np.stack([tree.query(points)[0] for tree in lines], axis=1)
        return far.argmin(axis=1) == list(hand.DIGITS).index(name)

    thick = spec["thickness"]

    def slip(back, s):
        """The extensor tendon's thickness along the finger."""
        marks = [back.knuckle - 8, back.knuckle, 0.5 * (back.knuckle + back.middle), back.middle]
        return np.interp(s, marks, [thick["before_knuckle"], thick["knuckle"], thick["central_band"], thick["central_slip"]])

    # The atlas's extensors, brought down to the bone.
    rule, moved, edges = spec["slips"], {}, {name: [] for name in FINGERS}
    for element in rule["elements"]:
        vertices, faces = lay.nerves.mesh(atlas.parts[element])
        new, laid = vertices.copy(), []
        for name in FINGERS:
            back, digit = backs[name], digits[name]
            mine = np.flatnonzero(of(name, vertices))
            flat = digit.flat(vertices[mine])
            here = (flat[:, 0] > back.knuckle - rule["settle_from"]) & (np.abs(flat[:, 1]) < 11.0) & (flat[:, 2] < np.interp(flat[:, 0], back.s, back.z))
            mine, flat = mine[here], flat[here]
            if len(mine) < 40 or flat[:, 0].max() < back.knuckle:
                continue
            _, round_, high = back.read(flat)
            s, last = flat[:, 0], flat[:, 0].max()
            # The section's own underside and top at every place.
            at = np.arange(s.min(), last + 0.5, 0.5)
            near = [np.abs(s - a) < 1.5 for a in at]
            keep = [k for k, n in enumerate(near) if n.sum() > 5]
            low, top = (gaussian_filter1d(np.array([f(high[near[k]]) for k in keep]), 3.0) for f in (np.min, np.max))
            low, top = np.interp(s, at[keep], low), np.interp(s, at[keep], top)
            share = np.clip((high - low) / np.maximum(top - low, 0.3), 0.0, 1.0)
            # It ends on the base of the middle bone, or where it joins the others if the atlas ends it sooner.
            begin, stop = back.knuckle + 5.0, min(last, back.middle + rule["past_joint"])
            along = np.where(s > begin, begin + (s - begin) * (stop - begin) / max(last - begin, 1e-6), s)
            down = ease(s, back.knuckle - rule["settle_from"], back.knuckle - rule["settled"])
            height = (1 - down) * high + down * (CLEAR + share * slip(back, along))
            new[mine] = back.place(along, round_, height)
            far = s > back.knuckle - 8
            laid.append(name)
            print(f"   {element} on the {name} finger: over the bone {low[far].max():.1f} mm at most below and {top[far].max():.1f} on top, now 0.2 and {CLEAR + slip(back, back.knuckle - 8):.1f}; ends at {stop - back.middle:+.1f} from the middle joint, was {last - back.middle:+.1f}")
        moved[atlas.id(element)] = (vertices, new)
        surface = lay.Bone(new, faces).points
        for name in laid:  # where its two edges are now, read on its whole surface
            back = backs[name]
            flat = digits[name].flat(surface[of(name, surface)])
            flat = flat[(flat[:, 0] > back.knuckle - 11) & (flat[:, 0] < back.middle + 3) & (np.abs(flat[:, 1]) < 11.0)]
            flat = flat[flat[:, 2] < np.interp(flat[:, 0], back.s, back.z)]
            edges[name].append((flat[:, 0], back.read(flat)[1]))

    # The lumbricals' tendons, as far as the lateral bands.
    rule = spec["intrinsics"]
    vertices, _ = lay.nerves.mesh(atlas.parts[rule["element"]])
    new, starts = vertices.copy(), {}
    beside = np.concatenate([atlas.bone(n).points for n in rule["others"]])
    for name in FINGERS:
        back, digit = backs[name], digits[name]
        stop = back.knuckle + rule["past_joint"]
        mine = np.flatnonzero(of(name, vertices))
        flat = digit.flat(vertices[mine])
        cut = flat[np.abs(flat[:, 0] - stop) < 1.5]
        middle = cut.mean(axis=0)
        middle[0] = stop
        new[mine[flat[:, 0] > stop]] = digit.solid(middle[None])[0]
        _, round_, _ = back.read(middle[None])
        near = digit.flat(beside[of(name, beside)])
        near = near[(np.abs(near[:, 0] - stop) < 3.0) & (near[:, 1] * middle[1] < 0) & (np.abs(near[:, 1]) < 12.0)]
        other = float(back.read(near)[1].mean()) if len(near) > 20 else -float(round_[0])
        starts[name] = {np.sign(middle[1]): float(round_[0]), -np.sign(middle[1]): other}
        print(f"   the {name} finger's lateral bands begin {round_[0]:+.1f} (lumbrical) and {other:+.1f} mm ({'interosseous' if len(near) > 20 else 'taken as the lumbrical'}) round from the back's middle")
    moved[atlas.id(rule["element"])] = (vertices, new)

    bodies = []

    def add(key, name, solid, said):
        vertices, faces = solid
        bodies.append({"id": key, "name": name, "kind": "ligament", "bones": ["hand", "hand"], "provenance": said, **lay.write(vertices, faces), "along": []})

    def told(of_, kind, source, note):
        note = note[0].upper() + note[1:]
        return {"of": of_, "kind": kind, "source": source, "note": note if note.endswith(".") or note.endswith("\u201d") else note + "."}

    course = told("place", "described", spec["course"]["source"], f"Page {spec['course']['page']}: \u201c{spec['course']['text']}\u201d")
    thickness = told("thickness", "measured", thick["source"], thick["note"])
    bands, sides = spec["lateral_bands"], spec["sagittal_bands"]
    for name in FINGERS:
        back, called = backs[name], hand.called(name)
        breadth = bands["breadths"][name] / bands["joint_breadth"]
        length = (back.end - back.middle) / bands["middle_bone"]
        meet = back.middle + bands["onward"] * length
        begin, finish = back.knuckle + rule["past_joint"], back.end + bands["past_joint"]
        half = 0.5 * bands["breadth"]
        united = back.end - 1.0
        top = CLEAR + thick["lateral_band"]  # the study's marks were stitched on the bands' upper face
        at_joint = back.beside(back.middle, 0.5 * bands["apart"] * breadth, top) - half
        at_triangle = back.beside(meet, 0.5 * bands["triangle"] * breadth, top) + half

        def centre(s, side):
            """How far round a lateral band's middle is."""
            marks, places = [begin, back.middle - 6, back.middle, meet, united, finish], [abs(starts[name][side]), at_joint, at_joint, at_triangle, half, half]
            fine = np.arange(begin, finish + 0.25, 0.25)
            path = gaussian_filter1d(np.interp(fine, marks, places), 6.0, mode="nearest")
            return side * np.interp(s, fine, path)

        rows = np.linspace(begin, finish, 90)
        thin = np.interp(rows, [meet, united], [thick["lateral_band"], thick["end_tendon"]])
        solids = [sheet(back, rows, centre(rows, side) - side * half, centre(rows, side) + side * half, thin, 7) for side in (1.0, -1.0)]
        add(f"lateral_bands_{name}", f"{called}: lateral bands and end tendon", joined(solids),
            [course, thickness, told("distance apart", "measured", bands["source"], bands["note"]), told("end", "measured", bands["end_source"], bands["end_note"]), told("shape", "judged", "", bands["chosen"])])
        ends = [2e0 * np.abs(centre(np.array([s]), 1.0)[0]) for s in (back.middle, meet)]
        print(f"   {name}: lateral bands' middles {ends[0]:.1f} mm apart round the middle joint, {ends[1]:.1f} at the triangular ligament, {meet - back.middle:.1f} on")

        rows = np.linspace(meet, united, 24)
        inside = np.maximum(np.abs(centre(rows, 1.0)) - half, 0.0) + 0.4
        other = np.maximum(np.abs(centre(rows, -1.0)) - half, 0.0) + 0.4
        entry = spec["triangular_ligament"]
        add(f"triangular_ligament_{name}", f"{called}: triangular ligament", sheet(back, rows, -other, inside, np.full(len(rows), entry["thickness"]), 7),
            [told("place", "described", entry["source"], entry["note"]), told("breadth", "measured", bands["source"], bands["note"]), told("shape", "judged", "", entry["chosen"])])

        # From the tendon's edges round to the palmar plate, and beyond the knuckle only as far as the lateral bands.
        s, round_ = (np.concatenate(v) for v in zip(*edges[name]))
        rows = np.linspace(back.knuckle - sides["before_joint"], back.middle - 1.0, 64)
        solids = []
        for side in (1.0, -1.0):
            near = [side * round_[np.abs(s - r) < 1.5] for r in rows]
            edge = gaussian_filter1d(np.array([n.max() if len(n) else np.nan for n in near]), 4.0, mode="nearest") - 0.4
            plate = back.beside(rows, side * 0.0) + np.array([np.interp(np.radians(115.0), side * TURNS[::int(side)], side * back.gone[int(i)][::int(side)]) for i in back.row(rows)])
            band = np.abs(centre(np.maximum(rows, begin), side)) - half + 0.4
            open_ = ease(rows, back.knuckle + sides["past_joint"], back.knuckle + sides["joins_bands"])
            outer = (1 - open_) * plate + open_ * band
            outer = np.maximum(outer, edge + 0.3)
            solids.append(sheet(back, rows, side * edge, side * outer, np.full(len(rows), thick["sagittal_band"]), 15))
        add(f"extensor_hood_{name}", f"{called}: extensor hood with its sagittal bands", joined(solids),
            [course, thickness, told("sagittal bands", "described", sides["source"], sides["note"]), told("their direction", "described", sides["direction_source"], sides["direction_note"]), told("shape", "judged", "", sides["chosen"])])

    reshaped = []
    for id_, (old, new) in moved.items():
        change = np.flatnonzero(np.linalg.norm(new - old, axis=1) > 1e-3)
        said = spec["intrinsics"]["chosen"] if id_ == atlas.id(rule["element"]) else spec["slips"]["chosen"]
        reshaped.append({"id": id_, "vertices": [int(k) for k in change], "points_mm": [[round(float(c), 3) for c in p] for p in new[change]],
                         "provenance": [course, thickness, told("ends on the fingers", "judged", "", said)]})
        print(f"{id_}: {len(change)} of {len(old)} vertices moved, by {np.linalg.norm(new - old, axis=1).max():.1f} mm at most")
    text = json.dumps({"generated_by": "tools/meshes/extensor_hoods.py", "spec": SPEC, "frame": "the atlas's, mm: x to the subject's left, y back, z up", "bodies": bodies, "reshaped": reshaped},
                      ensure_ascii=False, separators=(",", ":")) + "\n"
    if "--check" in sys.argv:
        with open(out, encoding="utf-8") as fh:
            if fh.read() != text:
                raise SystemExit(f"{out} differs from what the inputs give")
        print("extensor hoods: the committed file is what the inputs give")
    else:
        with open(out, "w", encoding="utf-8") as fh:
            fh.write(text)


if __name__ == "__main__":
    main()
