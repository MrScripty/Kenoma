#!/usr/bin/env python3
"""Lays the two long flexors on the four fingers, the one through the other, and their vincula, for the dissection view.

Reads models/arm/ligaments/flexor-spec.toml and hand-spec.toml (what describes and what was measured of each) and the
atlas's bones and tendons, and writes models/arm/ligaments/finger-flexors.json: the vincula, and for the atlas's two
muscles where their cords now stop (vertices of the atlas's files by number) and the tendons that go on from there; all
in the atlas's frame (mm).

    .tools/seg-env/bin/python3 -I tools/meshes/finger_flexors.py models/arm/ligaments/finger-flexors.json

`--check` compares with the committed file instead of writing it. Needs numpy, scipy and scikit-image.

The deep flexor lies on a string drawn tight along the finger over the bones and the palmar plates, and held down to the
measured distance from the bone over the middle half of the two strong pulleys, A2 and A4. The superficial one is
told by where it is round the deep one: a sheet over its front, then two slips that go round its sides, meet behind it
and part again to the bone.
"""
import importlib.util
import json
import os
import sys
import tomllib

import numpy as np
from scipy.ndimage import gaussian_filter1d

HERE = os.path.dirname(os.path.abspath(__file__))
SPEC = "models/arm/ligaments/flexor-spec.toml"
FILE = "models/arm/ligaments/finger-flexors.json"
FINGERS = ("index", "middle", "ring", "little")
STEP = 0.5  # between the sections, mm
ROUND = 32  # points round a section
CLEAR = 0.1  # left between two surfaces, mm
SMOOTH = 2.0  # over how far along the finger the string's corners are rounded, mm


def load(name):
    spec = importlib.util.spec_from_file_location(name, os.path.join(HERE, name + ".py"))
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


class Reshaped:
    """What this tool makes of the atlas's two flexors, for the tools that lay something on them."""

    def __init__(self):
        with open(os.path.join(HERE, "../..", FILE), encoding="utf-8") as fh:
            self.changes = {c["id"]: c for c in json.load(fh)["reshaped"]}

    def mesh(self, id_, vertices, faces):
        change = self.changes.get(id_)
        if change is None:
            return vertices, faces
        vertices = vertices.copy()
        vertices[change["vertices"]] = np.array(change["points_mm"])
        a, b, c = (vertices[faces[:, k]] for k in range(3))
        same = lambda p, q: (p == q).all(axis=1)
        faces = faces[~(same(a, b) | same(b, c) | same(c, a))]
        more = change["added"]
        return np.concatenate([vertices, np.array(more["points_mm"])]), np.concatenate([faces, np.array(more["triangles"]) + len(vertices)])


def ease(x, start, end):
    """0 before `start`, 1 after `end`, smoothly between."""
    t = np.clip((np.asarray(x, float) - start) / (end - start), 0.0, 1.0)
    return t * t * (3 - 2 * t)


def taut(s, least, pins):
    """A string over all that is in its way, `least`, and held down to it at the pins; its corners are rounded."""
    line = least.copy()
    ends = [0, *(int(np.argmin(np.abs(s - pin))) for pin in pins), len(s) - 1]
    for first, last in zip(ends, ends[1:]):
        hull = [first]
        for k in range(first + 1, last + 1):  # the upper hull, from left to right
            while len(hull) > 1:
                i, j = hull[-2], hull[-1]
                if (least[j] - least[i]) * (k - i) <= (least[k] - least[i]) * (j - i):
                    hull.pop()
                else:
                    break
            hull.append(k)
        line[first : last + 1] = np.interp(np.arange(first, last + 1), hull, least[hull])
    for _ in range(3):
        line = np.maximum(gaussian_filter1d(line, SMOOTH / STEP, mode="nearest"), least)
    return gaussian_filter1d(line, 1.0, mode="nearest")


def loft(rings):
    """A closed surface through sections (along, round, 3) with its two ends closed."""
    n, m = rings.shape[:2]
    points = np.concatenate([rings.reshape(-1, 3), rings[:1].mean(axis=1), rings[-1:].mean(axis=1)])
    faces = []
    for i in range(n - 1):
        for j in range(m):
            a, b, c, d = i * m + j, i * m + (j + 1) % m, (i + 1) * m + j, (i + 1) * m + (j + 1) % m
            faces += [[a, b, d], [a, d, c]]
    for j in range(m):
        faces += [[n * m, (j + 1) % m, j], [n * m + 1, (n - 1) * m + j, (n - 1) * m + (j + 1) % m]]
    faces = np.array(faces)
    corners = points[faces]
    if np.einsum("ij,ij->", corners[:, 0], np.cross(corners[:, 1], corners[:, 2])) < 0:
        faces = faces[:, ::-1]
    return points, faces


def oval(breadth, thickness):
    turn = np.linspace(0, 2 * np.pi, ROUND, endpoint=False)
    return 0.5 * breadth * np.cos(turn), 0.5 * thickness * np.sin(turn)


def slab(breadth, thickness):
    """The outline of a flat band with round edges: along its breadth, and across it."""
    turn = np.linspace(0, 2 * np.pi, ROUND, endpoint=False)
    c, s = np.cos(turn), np.sin(turn)
    return 0.5 * breadth * np.sign(c) * np.abs(c) ** 0.7, 0.5 * thickness * np.sign(s) * np.abs(s) ** 0.7


class Deep:
    """The deep flexor's sections, and places round them."""

    def __init__(self, s, y, z, broad, thick):
        self.s, self.y, self.z, self.a, self.b = s, y, z, 0.5 * broad, 0.5 * thick

    def at(self, k, round_, high):
        """Points so far round section `k` from the middle of its front (positive to the thumb), so high over it."""
        a, b = self.a[k] + high, self.b[k] + high
        turn = np.linspace(-np.pi, np.pi, 721)
        a0, b0 = self.a[k] + CLEAR, self.b[k] + CLEAR
        gone = np.concatenate([[0], np.cumsum(np.hypot(np.diff(a0 * np.sin(turn)), np.diff(b0 * np.cos(turn))))])
        gone -= gone[360]
        phi = np.interp(round_, gone, turn)
        return self.y[k] + a * np.sin(phi), self.z[k] + b * np.cos(phi)

    def half(self, k):
        """Half the way round it."""
        turn = np.linspace(0, np.pi, 361)
        a, b = self.a[k] + CLEAR, self.b[k] + CLEAR
        return np.hypot(np.diff(a * np.sin(turn)), np.diff(b * np.cos(turn))).sum()


def main():
    hand = load("hand_ligaments")
    lay = hand.lay
    out, = [a for a in sys.argv[1:] if not a.startswith("--")]
    root = os.path.join(HERE, "../..")
    with open(os.path.join(root, SPEC), "rb") as fh:
        spec = tomllib.load(fh)
    with open(os.path.join(root, hand.SPEC), "rb") as fh:
        pulleys = tomllib.load(fh)["pulleys"]
    atlas = hand.Atlas()
    digits = hand.digits_of(atlas, laid=False)
    lines = [digits[name].tree for name in hand.DIGITS]
    x, draw = spec["crossing"], spec["drawing"]
    elements = {"deep": "flexor digitorum profundus", "shallow": next(n for n in atlas.parts if n.startswith("flexor digitorum superficialis: hum"))}
    old = {key: lay.nerves.mesh(atlas.parts[name]) for key, name in elements.items()}
    surface = {key: lay.Bone(*old[key]).points for key in old}
    new = {key: old[key][0].copy() for key in old}
    added = {key: [] for key in old}
    bodies = []

    def of(name, points):
        far = np.stack([tree.query(points)[0] for tree in lines], axis=1)
        return far.argmin(axis=1) == list(hand.DIGITS).index(name)

    def told(of_, kind, source, note):
        note = note[0].upper() + note[1:]
        return {"of": of_, "kind": kind, "source": source, "note": note if note[-1] in ".\u201d" else note + "."}

    def quoted(entry, text, page):
        return told("place", "described", entry["source"], f"Page {page}: \u201c{text}\u201d")

    def add(key, name, solid, said):
        vertices, faces = solid
        bodies.append({"id": key, "name": name, "kind": "ligament", "bones": ["hand", "hand"], "provenance": said, **lay.write(vertices, faces), "along": []})

    for i, name in enumerate(FINGERS):
        digit = digits[name]
        spans = [digit.span(k) for k in range(4)]
        knuckle, middle, end = (0.5 * (spans[k][1] + spans[k + 1][0]) for k in range(3))
        by, a2, a2_end, _, a4, a5_end = hand.pulley_places(pulleys, digit, i)
        # Where the split, the crossing and the insertions are, from the middle joint on.
        joint = x["tip_a3"][i] + 0.5 * x["a3_long"][i]
        splits = joint - x["tip_a2"][i] - x["split_a2"][i], joint - x["tip_a4"][i] - x["split_a4"][i]
        split = middle + 0.5 * sum(splits)
        cross = split + x["split_crossing"][i]
        part = cross + x["crossing_long"][i]
        land = split + x["split_insertion"][i]
        gone = land + x["insertion_long"][i]
        enter = a5_end + spec["deep_insertion"]["past_a5"]
        stop = enter + spec["deep_insertion"]["long"]
        start = knuckle - draw["from"]
        s = np.arange(start, stop + 0.5 * STEP, STEP)
        n = len(s)
        print(f"{name}: from the middle joint the split is at {split - middle:+.1f} mm (by A2 {splits[0]:+.1f}, by A4 {splits[1]:+.1f}), the crossing {cross - middle:+.1f} to {part - middle:+.1f}, "
              f"the insertions {land - middle:+.1f} to {gone - middle:+.1f}; beyond A2's measured edge the crossing begins {cross - middle - (joint - x['tip_a2'][i]):.1f} mm (measured {x['check_a2_crossing'][i]}); "
              f"the drawn A2 ends {a2_end - middle:+.1f}, the measured one {joint - x['tip_a2'][i]:+.1f}")

        flat = {key: digit.flat(surface[key][of(name, surface[key])]) for key in surface}
        # The atlas's own sections where the new tendons begin.
        first = {}
        for key in flat:
            cut = digit.cut(flat[key], start, 1.0)
            low, high = cut.min(axis=0), cut.max(axis=0)
            first[key] = (*0.5 * (low + high), *(high - low))
        bones = np.concatenate(digit.flat_bones)
        deep = flat["deep"]
        track = np.array([np.mean([q.min(), q.max()]) if len(q := digit.cut(deep, a, 0.8)[:, 0]) > 5 else np.nan for a in s])
        good = ~np.isnan(track)
        y = gaussian_filter1d(np.interp(s, s[good], track[good]), 4.0 / STEP, mode="nearest")
        broad, thick = x["deep_broad"][i], x["deep_thick"][i]
        slip_b, slip_t = x["slip_broad"][i], x["slip_thick"][i]
        front = (spec["together"]["a1"] - x["deep_thick"][1]) * thick / x["deep_thick"][1]

        def top(a, across, wide=0.8):
            cut = digit.cut(bones, a, 0.8)
            near = cut[np.abs(cut[:, 0] - across) < wide]
            return near[:, 1].max() if len(near) else np.nan

        def filled(row):
            good = ~np.isnan(row)
            return np.interp(np.arange(len(row)), np.flatnonzero(good), row[good])

        bone = filled(np.array([top(a, v, 0.35 * broad) for a, v in zip(s, y)]))
        # What it lies over: the plate at each joint, and a little way off the bone elsewhere; at its end the bone.
        plate = np.zeros(n)
        for k in range(3):
            far = spans[k + 1][0] + 1.6
            on = (s > far - 7.0) & (s < far)
            plate[on] = spec["plate"]["thickness"] + 0.35
        rest = np.maximum(plate, spec["from_bone"]["mm"]) * (1 - ease(s, enter - 5.0, enter))
        behind = ease(s, split + 0.5 * (cross - split), cross) * (1 - ease(s, gone, gone + 4.0))
        under = max(slip_t) + 2 * CLEAR
        floor = taut(s, bone + rest + behind * under, (a2 + 0.25 * by["a2"], a2 + 0.75 * by["a2"], a4 + 0.25 * by["a4"], a4 + 0.75 * by["a4"]))
        landing = ease(s, enter - 5.0, enter)
        floor = (1 - landing) * floor + landing * (bone - 0.1)
        shrink = 1 - 0.7 * ease(s, enter, stop)
        join = ease(s, start, start + draw["over"])
        own = Deep(s, (1 - join) * first["deep"][0] + join * y, 0, (1 - join) * first["deep"][2] + join * broad, ((1 - join) * first["deep"][3] + join * thick) * shrink)
        own.z = (1 - join) * first["deep"][1] + join * (floor + own.b)
        rings = []
        for k in range(n):
            across, up = oval(2 * own.a[k], 2 * own.b[k])
            rings.append(np.stack([np.full(ROUND, s[k]), own.y[k] + across, own.z[k] + up], axis=1))
        added["deep"].append(loft(digit.solid(np.array(rings))))

        # The superficial flexor before the split: a sheet over the deep one.
        whole = sum(slip_b)
        rings = []
        for k in np.flatnonzero(s <= split + STEP):
            across, up = slab(whole, front)
            yy, zz = own.at(k, across, CLEAR + 0.5 * front + up)
            a0, u0 = oval(first["shallow"][2], first["shallow"][3])
            yy = (1 - join[k]) * (first["shallow"][0] + a0) + join[k] * yy
            zz = (1 - join[k]) * (first["shallow"][1] + u0) + join[k] * zz
            rings.append(np.stack([np.full(ROUND, s[k]), yy, zz], axis=1))
        added["shallow"].append(loft(digit.solid(np.array(rings))))

        # The two slips.
        reach = []
        for side, wide, thin in ((1.0, slip_b[0], slip_t[0]), (-1.0, slip_b[1], slip_t[1])):
            rings = []
            for k in np.flatnonzero((s >= split - 2.0) & (s <= gone)):
                a = s[k]
                deep_in = ease(a, split, cross)
                half = own.half(k)
                middle_of = (1 - deep_in) * 0.5 * wide + deep_in * (half - 0.5 * wide + 0.1)
                t = front + (thin - front) * ease(a, split - 2.0, split + 4.0)
                across, up = slab(wide, t * (1 - 0.6 * ease(a, land, gone)))
                yy, zz = own.at(k, side * middle_of + across, CLEAR + 0.5 * t + up)
                # From where the slips part to the bone, each to its own side of the middle.
                away = ease(a, part, max(land, part + 2.0))
                if away > 0:
                    centre = own.y[k] + side * (0.5 * x["insertions_apart"][i] + 0.5 * wide)
                    row = np.linspace(-0.5, 0.5, 9) * wide
                    under_it = np.array([top(a, centre + r, 0.5) for r in row])
                    under_it = gaussian_filter1d(filled(under_it), 1.0, mode="nearest") if (~np.isnan(under_it)).sum() > 2 else np.full(9, bone[k])
                    # Behind the deep flexor its outline is turned over: it lies on the bone that way round.
                    yb = centre - across
                    zb = np.interp(-across, row, under_it) - up + 0.5 * t * (1 - 0.6 * ease(a, land, gone)) - 0.05
                    yy, zz = (1 - away) * yy + away * yb, (1 - away) * zz + away * zb
                rings.append(np.stack([np.full(ROUND, a), yy, zz], axis=1))
            rings = np.array(rings)
            for c in (1, 2):
                rings[:, :, c] = gaussian_filter1d(rings[:, :, c], 1.0, axis=0, mode="nearest")
            added["shallow"].append(loft(digit.solid(rings)))
            reach.append(rings)
        k = int(np.argmin(np.abs(s - 0.5 * (cross + part))))
        rows = [r[np.argmin(np.abs(r[:, 0, 0] - s[k]))] for r in reach]
        wide = max(r[:, 1].max() for r in rows) - min(r[:, 1].min() for r in rows)
        kk = int(np.argmin(np.abs(s - (a2_end - 3))))
        both = np.concatenate([np.stack([own.y[kk] + oval(2 * own.a[kk], 2 * own.b[kk])[0], own.z[kk] + oval(2 * own.a[kk], 2 * own.b[kk])[1]], axis=1)] + [r[np.argmin(np.abs(r[:, 0, 0] - s[kk]))][:, 1:] for r in reach])
        print(f"   the crossing is {wide:.1f} mm broad (measured {x['check_crossing_broad'][i]}); the front sheet {front:.2f} thick; under A2's far part both are {np.ptp(both[:, 1]):.1f} mm thick (measured {spec['together']['check_a2']} in the middle finger); "
              f"the deep one ends {stop - end:+.1f} mm from the end joint; it lies {np.interp(0.5 * (a2 + a2_end), s, floor - bone):.1f} mm off the first bone in the middle of A2 (measured {spec['from_bone']['mm']}), at most {np.max((floor - bone)[(s > knuckle) & (s < enter - 5)]):.1f} over the middle joint")

        # The atlas's own cords stop where the new ones begin.
        for key in new:
            vertices = old[key][0]
            mine = np.flatnonzero(of(name, vertices))
            beyond = mine[digit.flat(vertices[mine])[:, 0] > start + 1.0]
            new[key][beyond] = digit.solid(np.array([[start + 1.0, first[key][0], first[key][1]]]))[0]

        # The vincula.
        v = spec["vincula"]
        short, long_ = v["short"], v["long"]
        said = [quoted(v, v["text"], v["page"])]

        def band(from_, to, breadth, ends_, thickness, centre=None):
            """A flat band from places on a tendon's back to places nearer the bone, (along, high) each, sagging not at all."""
            t = np.linspace(0, 1, 9)[:, None]
            w = np.linspace(-0.5, 0.5, 5)[None]
            along = from_[0] + (to[0] - from_[0]) * t
            up = from_[1] + (to[1] - from_[1]) * t
            wide_ = breadth + (ends_ - breadth) * t
            here = np.interp(along, s, own.y)
            flat_ = np.stack([np.broadcast_to(along, (9, 5)), here + w * wide_, np.broadcast_to(up, (9, 5))], axis=2)
            return lay.thicken(digit.solid(flat_), np.full((9, 5), thickness))

        # From the back of the crossing to the first bone's head, just before the plate.
        head = spans[2][0] + 1.6 - 7.0
        k0, k1 = (int(np.argmin(np.abs(s - a))) for a in (cross + 1.0, head))
        back = own.z[k0] - own.b[k0] - 2 * CLEAR - max(slip_t)
        kind = short["shape"][i]
        breadth = short[f"{kind}_broad"]
        add(f"short_vinculum_superficial_{name}", f"{hand.called(name)}: short vinculum of the superficial flexor", band((s[k0], back), (head, bone[k1] + 0.2), breadth, breadth * 1.6, short["thick"]),
            said + [told("shape", "measured", short["source"], short["note"]), told("size", "judged", "", short["chosen"])])
        # From the back of the deep flexor to the second bone's head.
        head = spans[3][0] + 1.6 - 7.0
        k0, k1 = (int(np.argmin(np.abs(s - a))) for a in (head - 4.0, head))
        add(f"short_vinculum_deep_{name}", f"{hand.called(name)}: short vinculum of the deep flexor", band((s[k0], own.z[k0] - own.b[k0]), (head, bone[k1] + 0.2), short["membrane_broad"], short["membrane_broad"], short["thick"]),
            said + [told("size", "judged", "", short["chosen"])])
        k0 = int(np.argmin(np.abs(s - (part - 1.0))))
        k1 = int(np.argmin(np.abs(s - (part - 1.0 + long_["long"]))))
        add(f"long_vinculum_{name}", f"{hand.called(name)}: long vinculum", band((s[k0], own.z[k0] - own.b[k0] - 2 * CLEAR - 0.5 * max(slip_t)), (s[k1], own.z[k1] - own.b[k1] - 0.1), long_["broad"], long_["broad"], long_["thick"]),
            said + [told("number", "described", long_["source"], long_["note"]), told("shape", "judged", "", long_["chosen"])])

    course = spec["course"]
    sizes = told("split, crossing, insertion and sizes", "measured", x["source"], x["note"])
    common = [told("distance from the bone", "measured", spec["from_bone"]["source"], spec["from_bone"]["note"]), told("room for the palmar plate", "measured", spec["plate"]["source"], spec["plate"]["note"]),
              told("on the fingers", "judged", "", draw["chosen"])]
    said = {"deep": [quoted(course, course["profundus"], course["profundus_page"]), sizes, told("insertion", "measured", spec["deep_insertion"]["source"], spec["deep_insertion"]["note"]), *common],
            "shallow": [quoted(course, course["superficialis"], course["page"]), sizes, told("thickness before the split", "measured", spec["together"]["source"], spec["together"]["note"]), *common]}
    reshaped = []
    for key, element in elements.items():
        change = np.flatnonzero(np.linalg.norm(new[key] - old[key][0], axis=1) > 1e-3)
        points, faces, count = [], [], 0
        for p, f in added[key]:
            points.append(p)
            faces.append(f + count)
            count += len(p)
        body = lay.write(np.concatenate(points), np.concatenate(faces))
        reshaped.append({"id": atlas.id(element), "vertices": [int(k) for k in change], "points_mm": [[round(float(c), 3) for c in p] for p in new[key][change]], "added": body, "provenance": said[key]})
        print(f"{element}: {len(change)} of {len(new[key])} vertices of the atlas's gathered, {count} added")
    text = json.dumps({"generated_by": "tools/meshes/finger_flexors.py", "spec": SPEC, "frame": "the atlas's, mm: x to the subject's left, y back, z up", "bodies": bodies, "reshaped": reshaped},
                      ensure_ascii=False, separators=(",", ":")) + "\n"
    if "--check" in sys.argv:
        with open(out, encoding="utf-8") as fh:
            if fh.read() != text:
                raise SystemExit(f"{out} differs from what the inputs give")
        print("finger flexors: the committed file is what the inputs give")
    else:
        with open(out, "w", encoding="utf-8") as fh:
            fh.write(text)


if __name__ == "__main__":
    main()
