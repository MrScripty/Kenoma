#!/usr/bin/env python3
"""Lays the ligaments of the wrist's bones and the disc beside the ulna on the atlas, for the dissection view.

Reads models/arm/ligaments/wrist-spec.toml (what describes and what was measured of each) and the atlas's bones, placed
and reshaped as the model has them (models/arm/arm.json and bones/), and writes models/arm/ligaments/wrist-ligaments.json:
each body's surface in the atlas's frame (mm).

    .tools/seg-env/bin/python3 -I tools/meshes/wrist_ligaments.py models/arm/ligaments/wrist-ligaments.json

`--check` compares with the committed file instead of writing it. Needs numpy, scipy and scikit-image.

A long band runs between two places; a short one crosses the crack between two neighbouring bones and is centred where
they come closest on the side it is on. Seen from that side every strand is straight; seen from beside it, it is a string
pulled taut over the bones beneath.
"""
import importlib.util
import itertools
import json
import os
import sys
import tomllib

import numpy as np
from scipy.spatial import cKDTree

HERE = os.path.dirname(os.path.abspath(__file__))
SPEC = "models/arm/ligaments/wrist-spec.toml"
SUNK = 0.2  # how far a band's under face may lie in bone, mm


def load(name):
    spec = importlib.util.spec_from_file_location(name, os.path.join(HERE, name + ".py"))
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


hand = load("hand_ligaments")
lay, unit = hand.lay, hand.unit
METACARPALS = [f"{n} metacarpal" for n in ("first", "second", "third", "fourth", "fifth")]
CARPALS = ["scaphoid", "lunate", "triquetral", "pisiform", "trapezium", "trapezoid", "capitate", "hamate"]
SIDES = {"back": "the back", "palm": "the front"}


class Seated(hand.Atlas):
    """The atlas's parts where the model has them: the hand seated in its joints, and the shortened ulna."""

    def __init__(self):
        super().__init__()
        placed = lay.base.read_json(HERE, "../../models/arm/arm.json")["carpus"]["seated"]
        self.placed = {b["mesh"]: b for b in placed}

    def bone(self, name):
        if name == "ulna":
            return lay.Bone(*lay.nerves.mesh(os.path.join(HERE, "../../models/arm/bones/ulna.obj")))
        vertices, faces = lay.nerves.mesh(self.parts[name])
        # The thumb's flexor, of which only a direction is read, goes with the thumb.
        b = self.placed.get(self.id("first metacarpal" if name == "flexor pollicis longus" else name))
        if b is not None:
            flip = np.array([[0.0, -1.0, 0.0], [0.0, 0.0, 1.0], [-1.0, 0.0, 0.0]])  # atlas to world axes
            vertices = vertices @ (flip.T @ np.array(b["rotation"]) @ flip).T + 1000 * flip.T @ np.array(b["translation"])
        return lay.Bone(vertices, faces)


class Wrist:
    """The bones, and the wrist's own directions: along the hand, to the palm and to the thumb."""

    def __init__(self):
        atlas = Seated()
        self.bones = {n: atlas.bone(n) for n in ["radius", "ulna", *CARPALS, *METACARPALS]}
        middle = {n: b.points.mean(axis=0) for n, b in self.bones.items()}
        heart = np.mean([middle[n] for n in ("scaphoid", "lunate", "triquetral", "trapezoid", "capitate", "hamate")], axis=0)
        shafts = []
        for name in ("radius", "ulna"):
            points = self.bones[name].points
            shafts.append(points[np.abs(np.linalg.norm(points - heart, axis=1) - 80) < 3].mean(axis=0))
        self.far = unit(heart - np.mean(shafts, axis=0))
        palm = atlas.bone("flexor retinaculum of wrist").points.mean(axis=0) - heart
        self.palm = unit(palm - (palm @ self.far) * self.far)
        self.thumb = np.cross(self.far, self.palm)
        if self.thumb @ (middle["trapezium"] - middle["hamate"]) < 0:
            self.thumb = -self.thumb
        self.ways = {"palm": self.palm, "back": -self.palm, "thumb": self.thumb, "little": -self.thumb, "far": self.far, "near": -self.far}
        # The thumb's own palm side: where its long flexor lies from its metacarpal.
        first = self.bones["first metacarpal"].points
        self.along_thumb = unit(np.linalg.svd(first[::20] - middle["first metacarpal"], full_matrices=False)[2][0])
        if self.along_thumb @ (middle["first metacarpal"] - middle["trapezium"]) < 0:
            self.along_thumb = -self.along_thumb
        flexor = atlas.bone("flexor pollicis longus").points
        beside = flexor[np.abs((flexor - middle["first metacarpal"]) @ self.along_thumb) < 8]
        front = beside[np.linalg.norm(beside - middle["first metacarpal"], axis=1) < 25].mean(axis=0) - middle["first metacarpal"]
        self.thumb_palm = unit(front - (front @ self.along_thumb) * self.along_thumb)
        side = np.cross(self.along_thumb, self.thumb_palm)
        self.thumb_side = side if side @ (middle["second metacarpal"] - middle["first metacarpal"]) > 0 else -side

    def reach(self, name):
        """A bone as (across, along), and the part of it that counts: of the forearm's bones the last 25 mm."""
        bone = self.bones[name]
        across, along = bone.points @ self.thumb, bone.points @ self.far
        part = along > along.max() - 25 if name in ("radius", "ulna") else np.ones(len(along), bool)
        near = along > along.max() - 12 if name in ("radius", "ulna") else part
        if name in METACARPALS:  # they slant: the breadth that counts is their base's
            near = along < along.min() + 12
        return across, along, part, (across[near].min(), across[near].max()), (along[part].min(), along[part].max())

    def place(self, name, at, side):
        """The place on a bone's side at shares of its breadth and length."""
        bone = self.bones[name]
        across, along, part, wide, long = self.reach(name)
        facing = part & (bone.out @ self.ways[side] > 0.3)
        lift = bone.points @ self.ways[side]
        if side in ("thumb", "little"):  # seen from the side, `across` runs from the back to the palm
            across = bone.points @ self.palm
            wide = across[part].min(), across[part].max()
        aim = np.array([wide[0] + at[0] * np.ptp(wide), long[0] + at[1] * np.ptp(long)])
        off = np.hypot(across - aim[0], along - aim[1])
        off = np.where(facing, off, np.inf)
        close = off < off.min() + 0.6
        return bone.points[close][np.argmax(lift[close])]

    def rim(self, name, percent, back, side):
        """Places along the edge of a bone's far end, `back` mm short of it, at percentiles of its breadth."""
        bone = self.bones[name]
        across, along, part, wide, _ = self.reach(name)
        facing = part & (bone.out @ self.ways[side] > 0.3)
        found = []
        for share in np.linspace(*percent, lay.STRANDS) / 100.0:
            strip = facing & (np.abs(across - wide[0] - share * np.ptp(wide)) < 0.8)
            target = along[strip].max() - back
            found.append(bone.points[strip][np.argmin(np.abs(along[strip] - target))])
        return lay.even(bone, found)


def taut(starts, ends, bones, face, clear, under=()):
    """Strands straight as seen along `face`, each pulled tight over the bones, and the bands (`under`), beneath it."""
    side = unit(np.cross(face, [0.3, 0.5, 0.8]))
    plan = np.stack([side, np.cross(face, side)], axis=1)
    points = np.concatenate([*(b.points[b.out @ face > 0] for b in bones), *under])
    lift, tree = points @ face, cKDTree(points @ plan)
    fine = 4 * (lay.STEPS - 1) + 1
    t = np.linspace(0, 1, fine)
    level = np.zeros((fine, len(starts)))
    for j, (a, b) in enumerate(zip(starts, ends)):
        line = a @ plan + t[:, None] * (b @ plan - a @ plan)
        below = np.array([lift[k].max() if k else -np.inf for k in tree.query_ball_point(line, 0.5)])
        long = np.linalg.norm(b - a)
        below += np.minimum(clear, 0.7 * long * np.minimum(t, 1 - t))  # near its ends it dips to the bone
        below[0], below[-1] = a @ face, b @ face
        hull = []  # the string: the least roof over the heights that sags nowhere
        for i in np.flatnonzero(np.isfinite(below)):
            while len(hull) > 1 and (below[i] - below[hull[-2]]) * (hull[-1] - hull[-2]) >= (below[hull[-1]] - below[hull[-2]]) * (i - hull[-2]):
                hull.pop()
            hull.append(i)
        level[:, j] = np.interp(np.arange(fine), hull, below[hull])
    smooth = level.copy()
    for _ in range(6):  # neighbouring strands of one sheet, and one strand's bends, even out
        wide = np.pad(smooth, ((0, 0), (1, 1)), mode="edge")
        smooth = 0.5 * smooth + 0.25 * (wide[:, 2:] + wide[:, :-2])
        smooth[1:-1] = 0.5 * smooth[1:-1] + 0.25 * (smooth[2:] + smooth[:-2])
        smooth = np.maximum(smooth, level - 0.2)
        smooth[0], smooth[-1] = level[0], level[-1]
    grid = np.stack([a + t[:, None] * (b - a) + (smooth[:, j] - (a @ face) * (1 - t) - (b @ face) * t)[:, None] * face
                     for j, (a, b) in enumerate(zip(starts, ends))], axis=1)
    return grid[::4]


def crack(one, other, face, way):
    """Where two bones come closest on a side: the middle of it, and the way across from one to the other."""
    a, b = (bone.points[bone.out @ face > 0.35] for bone in (one, other))
    off, k = cKDTree(b).query(a)
    near = off < off.min() + 1.0
    # Of those the ones furthest out on that side: the crack's brink.
    pairs = 0.5 * (a[near] + b[k[near]])
    out = pairs @ face
    middle = pairs[out > np.quantile(out, 0.5)].mean(axis=0)
    way = way - (way @ face) * face
    return middle, unit(way), float(off.min())


def land(bone, row, face):
    """Where a row of places comes down on a bone, looking along `face`."""
    points = bone.points[bone.out @ face > 0.2]
    flat = points - (points @ face)[:, None] * face
    off, k = cKDTree(flat).query(row - (row @ face)[:, None] * face, k=12)
    off = np.where(off < off[:, :1] + 0.4, points[k] @ face, -np.inf)
    return points[k[np.arange(len(row)), off.argmax(axis=1)]]


def near(bones, points):
    """The bones whose box comes within 3 mm of some points."""
    low, high = points.min(axis=0) - 3, points.max(axis=0) + 3
    return [b for b in bones if (b.points.min(axis=0) < high).all() and (b.points.max(axis=0) > low).all()]


def bridge(one, other, others, face, way, length, width, thickness):
    """A short band over the crack between two bones, slid along the crack to where it runs shortest and clear of others."""
    middle, across, gap = crack(one, other, face, way)
    along = np.cross(face, across)
    best = None
    for slide, share in itertools.product(range(-6, 7), (1.0, 0.75, 0.55)):  # beside a hook of bone it has less room
        stations = middle + (slide + np.linspace(-0.5, 0.5, lay.STRANDS)[:, None] * width) * along
        starts = lay.even(one, land(one, stations - 0.5 * share * length * across, face))
        ends = lay.even(other, land(other, stations + 0.5 * share * length * across, face))
        grid = taut(starts, ends, [one, other], face, 0.5 * thickness + 0.1)
        # Longer or shorter than asked, narrower than asked, or away from the closest place.
        wide = np.linalg.norm(np.diff(grid, axis=1), axis=2).sum(axis=1).min()
        cost = np.abs(lay.lengths(grid) - length).max() + 3 * max(0.8 * width - wide, 0) + 0.3 * abs(slide)
        flat = grid.reshape(-1, 3)
        cost += 3 * max([0.0, *(0.5 * thickness - float(b.height(flat)[0].min()) for b in near(others, flat))])
        if best is None or cost < best[0]:
            best = cost, grid, slide
    return best[1], gap, best[2]


def disc(wrist, spec):
    """The disc: from the edge of the radius's notch, front to back, to the pit beside the ulna's styloid."""
    radius, ulna = wrist.bones["radius"], wrist.bones["ulna"]
    across, along = radius.points @ wrist.thumb, radius.points @ wrist.far
    end = along > along.max() - 25
    notch = (radius.out @ wrist.ways["little"] > 0.4) & end & (across < across[end].min() + 7)
    depth = radius.points @ wrist.palm
    edge = []
    facing = depth[notch]
    middle = 0.5 * (np.quantile(facing, 0.02) + np.quantile(facing, 0.98))
    size = min(spec["front_to_back"], np.quantile(facing, 0.98) - np.quantile(facing, 0.02))
    for y in np.linspace(middle + 0.5 * size, middle - 0.5 * size, lay.STRANDS):
        strip = notch & (np.abs(depth - y) < 0.8)
        edge.append(radius.points[strip][np.argmax(along[strip])])
    edge = lay.even(radius, edge)
    head = ulna.points
    length = head @ wrist.far
    # The styloid's tip, and the pit: the lowest place of the head's end between it and the head's middle.
    tip = head[np.argmax(length)]
    end = (length > length.max() - 14) & (ulna.out @ wrist.far > 0.5)
    middle = head[end].mean(axis=0)
    flat = lambda p: p - np.multiply.outer(p @ wrist.far, wrist.far)
    foot = tip + 0.45 * (flat(middle) - flat(tip))
    beside = end & (np.linalg.norm(flat(head) - flat(foot), axis=1) < 1.5)
    pit = head[beside][np.argmin(length[beside])]
    row = pit + np.linspace(0.5, -0.5, lay.STRANDS)[:, None] * spec["tip_width"] * wrist.palm
    ends = ulna.nearest(row, wrist.far, 0.3)
    grid = taut(edge, ends, [ulna], wrist.far, 0.6)
    t, u = np.meshgrid(np.linspace(0, 1, grid.shape[0]), np.linspace(-1, 1, grid.shape[1]), indexing="ij")
    thick = spec["thickness"]
    middle_line = np.interp(t, [0, 0.5, 1], [thick["base"], thick["middle"], thick["tip"]])
    brink = np.where(u < 0, thick["front"], thick["back"])
    brink = np.interp(t, [0, 1], [1, 0]) * brink + np.interp(t, [0, 1], [0, 1]) * thick["tip"]
    return grid, middle_line + (brink - middle_line) * u ** 4, size


def main():
    arguments = [a for a in sys.argv[1:] if not a.startswith("--")]
    out, = arguments
    with open(os.path.join(HERE, "../..", SPEC), "rb") as fh:
        spec = tomllib.load(fh)
    wrist = Wrist()
    bones, bodies, laid = wrist.bones, [], {}

    def described(entry, source=None):
        source = source or entry.get("described", "gray1918")
        page = f"Page {entry['page']}: " if "page" in entry else ""
        return {"of": "place", "kind": "described", "source": source, "note": f"{page}\u201c{entry['text']}\u201d"}

    def measured(entries):
        return [{"of": m["of"], "kind": "measured", "source": m["source"], "note": m["note"][0].upper() + m["note"][1:] + "."} for m in entries]

    chosen = lambda of, note: {"of": of, "kind": "judged", "source": "", "note": note}

    def add(key, name, grid, thickness, joins, said):
        vertices, faces = lay.thicken(grid, thickness)
        for _ in range(12):  # what its thickness pushed into a bone comes back out to the bone's face
            deepest = 0.0
            for bone in near(bones.values(), vertices):
                height, way = bone.height(vertices)
                sunk = height < -SUNK
                deepest = min(deepest, float(height.min()))
                vertices = vertices.copy()
                vertices[sunk] -= way[sunk] * (height[sunk] + SUNK)[:, None]
            if deepest > -SUNK - 0.1:
                break
        deepest = min(float(b.height(vertices)[0].min()) for b in near(bones.values(), vertices))
        long = lay.lengths(grid)
        size = f"{long.mean():.1f} mm long, {np.linalg.norm(np.diff(grid[lay.STEPS // 2], axis=0), axis=1).sum():.1f} wide at its middle and {thickness.mean():.1f} thick"
        said.append({"of": "size", "kind": "derived", "source": "", "note": f"Drawn {size}."})
        print(f"{name:66s} {size}; {lay.volume(vertices, faces):6.1f} mm3; deepest in bone {-deepest:.2f} mm")
        laid[key] = vertices
        along = lay.shares(vertices) if joins[0] != joins[1] else []
        bodies.append({"id": key, "name": name, "kind": "ligament", "seated": True, "bones": list(joins), "provenance": said, **lay.write(vertices, faces), "along": along})

    even = lambda mm: lay.profile([mm] * 3)
    def short(key, name, one, other, face, way, part, joins, said):
        grid, gap, slide = bridge(bones[one], bones[other], [b for n, b in bones.items() if n not in (one, other)], face, way, part["length"], part["width"], part["thickness"])
        print(f"  {one} to {other}: {gap:.2f} mm apart there; slid {slide} mm")
        add(key, name, grid, even(part["thickness"]), joins, said)

    middle = {n: b.points.mean(axis=0) for n, b in bones.items()}
    for b in spec["short"]:
        one, other = b["pair"]
        for part in b["parts"]:
            sized = any(m["of"] == "size" for m in b.get("measured", []))
            said = [described(b), *measured(b.get("measured", [])), chosen("place", spec["frame"]["chosen"]), *([] if sized else [chosen("size", spec["sizes"]["chosen"])])]
            short(f"{b['id']}_{part['side']}", f"{b['name']}: {part['called']}", one, other, wrist.ways[part["side"]], middle[other] - middle[one], part, b["bones"], said)

    for b in spec["long"]:
        one, other, side = b["from"], b["to"], b["side"]
        end = wrist.place(other["bone"], other["at"], side)
        if "percent" in one:
            starts = wrist.rim(one["bone"], one["percent"], one["rim_mm"], side)
            begin = starts.mean(axis=0)
        else:
            begin = wrist.place(one["bone"], one["at"], side)
            starts = None
        way = wrist.ways[side]
        across = unit(np.cross(end - begin, way))
        if starts is None:
            starts = lay.even(bones[one["bone"]], lay.spread(bones[one["bone"]], begin, across, one["width"], way))
        elif (starts[-1] - starts[0]) @ across < 0:
            starts = starts[::-1]
        ends = lay.even(bones[other["bone"]], lay.spread(bones[other["bone"]], end, across, other["width"], way))
        over = [one["bone"], other["bone"], *b["over"]]
        grid = taut(starts, ends, [bones[n] for n in over], way, 0.5 * b["thickness"] + 0.1, [laid[n] for n in b.get("above", [])])
        said = [described(b), *measured(b.get("measured", [])), chosen("place on the wrist's bones", spec["frame"]["chosen"]), chosen("width and thickness", spec["sizes"]["chosen"])]
        add(b["id"], b["name"], grid, even(b["thickness"]), b["bones"], said)

    c = spec["carpometacarpal"]
    for one, other, sides, width in c["pairs"]:
        for side in sides:
            said = [described(c), {"of": "number", "kind": "measured", "source": c["number_source"], "note": c["number"]}, chosen("place", spec["frame"]["chosen"]), chosen("size", spec["sizes"]["chosen"])]
            short(f"carpometacarpal_{one}_{other}_{side}", f"Carpometacarpal ligament, {SIDES[side]}: {one} to {other} metacarpal", one, f"{other} metacarpal", wrist.ways[side], wrist.far, {**c, "width": width}, ["hand", "hand"], said)
    c = spec["intermetacarpal"]
    for one, other in c["pairs"]:
        for side in ("back", "palm"):
            said = [described(c), chosen("place", spec["frame"]["chosen"]), chosen("size", spec["sizes"]["chosen"])]
            a, b = f"{one} metacarpal", f"{other} metacarpal"
            short(f"intermetacarpal_{one}_{other}_{side}", f"Intermetacarpal ligament, {SIDES[side]}: {one} to {other}", a, b, wrist.ways[side], middle[b] - middle[a], c, ["hand", "hand"], said)

    t = spec["thumb"]
    thumb = lambda: [described(t, t["source"]), {"of": "number", "kind": "measured", "source": t["source"], "note": t["number"]}, chosen("place", spec["frame"]["chosen"]), chosen("size", spec["sizes"]["chosen"])]
    for band in t["bands"]:
        turn = np.radians(band["clock"])
        face = np.cos(turn) * wrist.thumb_palm + np.sin(turn) * wrist.thumb_side
        short(f"thumb_{band['id']}", f"Thumb's saddle joint: {band['name']}", "trapezium", "first metacarpal", face, wrist.along_thumb, {**band, "length": t["length"]}, ["hand", "hand"], thumb())
    # From the thumb's metacarpal to the index finger's, bases that face each other.
    band = t["between"]
    a, b = bones["first metacarpal"], bones["second metacarpal"]
    base = a.points[(a.points - middle["first metacarpal"]) @ wrist.along_thumb < -0.25 * np.ptp(a.points @ wrist.along_thumb)]
    off, k = b.tree.query(base)
    begin, end = base[np.argmin(off)], b.points[k[np.argmin(off)]]
    across = unit(np.cross(end - begin, wrist.palm))
    starts, ends = lay.spread(a, begin, across, band["width"]), lay.spread(b, end, across, band["width"])
    over = ["first metacarpal", "second metacarpal", "trapezium", "trapezoid"]
    grid = lay.lay(lay.even(a, starts), lay.even(b, ends), [bones[n] for n in over], 0.5 * band["thickness"] + 0.1)
    add(f"thumb_{band['id']}", f"Thumb's saddle joint: {band['name']}", grid, even(band["thickness"]), ["hand", "hand"], thumb())

    d = spec["disc"]
    grid, thick, size = disc(wrist, d)
    said = [described(d), {"of": "size", "kind": "measured", "source": d["source"], "note": d["note"] + "."}, {"of": "thickness, a check", "kind": "measured", "source": d["check_source"], "note": d["check"][0].upper() + d["check"][1:] + "."}, chosen("shape", d["chosen"])]
    print(f"  disc: {size:.1f} mm from front to back (measured {d['front_to_back']}), {lay.lengths(grid)[lay.STRANDS // 2]:.1f} from base to tip (measured {d['base_to_tip']})")
    add(d["id"], d["name"], grid, thick, d["bones"], said)

    text = json.dumps({"generated_by": "tools/meshes/wrist_ligaments.py", "spec": SPEC, "frame": "the atlas's, mm: x to the subject's left, y back, z up; laid on the bones where the model has them", "bodies": bodies},
                      ensure_ascii=False, separators=(",", ":")) + "\n"
    if "--check" in sys.argv:
        with open(out, encoding="utf-8") as fh:
            if fh.read() != text:
                raise SystemExit(f"{out} differs from what the inputs give")
        print("wrist ligaments: the committed file is what the inputs give")
    else:
        with open(out, "w", encoding="utf-8") as fh:
            fh.write(text)
    print(len(bodies), "bodies")


if __name__ == "__main__":
    main()
