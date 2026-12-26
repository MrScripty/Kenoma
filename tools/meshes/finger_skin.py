#!/usr/bin/env python3
"""Lays skin and fat round the fingers, for the dissection view.

Reads models/arm/volume/finger-spec.toml (sizes, and who measured them), the atlas's hand and the arm's voxels,
and writes models/arm/volume/finger-voxels.json: labels for the voxels from the knuckles to the finger tips; and beside it
finger-nails.json, the nails that lie in that skin.

    .tools/seg-env/bin/python3 -I tools/meshes/finger_skin.py models/arm/volume/finger-voxels.json

`--check` compares with the committed files instead of writing them. Needs numpy, scipy and scikit-image.
"""
import importlib.util
import json
import os
import sys
import tomllib

import numpy as np
from scipy import ndimage
from scipy.optimize import brentq

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.join(HERE, "../..")
SPEC = "models/arm/volume/finger-spec.toml"
FINGERS = {"thumb": "first", "index": "second", "middle": "third", "ring": "fourth", "little": "fifth"}
CELL = 0.5  # the patch's voxels, mm: the arm's are 1 mm, too large for layers thinner than that
LOW, HIGH = np.array([-352.0, -244.0, 636.0]), np.array([-205.0, -95.0, 775.0])
BLEND = 24.0  # how far towards the palm of the finger's base the volume's own skin is still changed, mm
ROUND = 4.0  # how widely finger and palm run into each other, mm
APART = 1.6  # half the gap kept between two fingers that touch, mm: less would close in the view's 2 mm cells
COVER = 0.1  # least fat left between fascia and skin over a tendon or its sheath, mm
ROOM = 0.8  # from bones, tendons and sheaths to the fascia's outside, mm: the view averages over 1 mm here, which takes most of this off a pulley's edge
TIPS = 1.2  # and from the last bones, whose narrow ends lose the most to that, mm
SHEET = 0.5  # how thick the fascia is on a finger, mm: one voxel; it is 1 mm on the arm
NEAR = 8.0  # how far from a finger its outline is worked out in the small voxels, mm
BESIDE_NAIL = 6.0  # over how far beside a nail the layers grow back to the view's thickness, mm
LABELS = [
    {"name": "unchanged", "kind": "none", "tissue": "as the arm's volume has it", "source": ""},
    {"name": "outside", "kind": "outside", "tissue": "outside the hand", "source": ""},
    {"name": "skin", "kind": "skin", "tissue": "skin of the fingers", "source": "greiner1991"},
    {"name": "subcutaneous_fat", "kind": "fat", "tissue": "fat of the fingers", "source": "hoigne2014"},
    {"name": "deep_fascia", "kind": "fascia", "tissue": "fascia of the fingers, a thin sheet over their tendons and sheaths", "source": "gray1918"},
    {"name": "finger_inside", "kind": "muscle", "tissue": "bones, tendons and sheaths of the fingers", "source": "bodyparts3d-licence"},
]


def load(name):
    spec = importlib.util.spec_from_file_location(name, os.path.join(HERE, name + ".py"))
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


hand = load("hand_ligaments")
nails = load("finger_nails")
hoods = load("extensor_hoods")
lay, unit = hand.lay, hand.unit


def depth_of(breadth, around):
    """The depth of an ellipse of a given breadth and circumference."""
    turn = np.linspace(0, 2 * np.pi, 721)

    def measure(depth):
        return np.hypot(np.diff(breadth / 2 * np.cos(turn)), np.diff(depth / 2 * np.sin(turn))).sum() - around

    return brentq(measure, 0.3 * breadth, 1.5 * breadth)


def filled(vertices, faces, centres, low):
    """Which voxels lie inside a closed surface: by counting its crossings along z."""
    inside = np.zeros(centres, bool)
    a, b, c = ((vertices[faces[:, k]] - low) / CELL - 0.5 for k in range(3))
    a, b, c = (v + np.array([1.7e-4, 2.3e-4, 0.0]) for v in (a, b, c))  # no corner on a line of voxels
    flips = np.zeros((centres[0], centres[1], centres[2] + 1), int)
    for p, q, r in zip(a, b, c):
        x = np.arange(max(int(np.ceil(min(p[0], q[0], r[0]))), 0), min(int(np.floor(max(p[0], q[0], r[0]))), centres[0] - 1) + 1)
        y = np.arange(max(int(np.ceil(min(p[1], q[1], r[1]))), 0), min(int(np.floor(max(p[1], q[1], r[1]))), centres[1] - 1) + 1)
        if not len(x) or not len(y):
            continue
        gx, gy = np.meshgrid(x, y, indexing="ij")
        size = (q[0] - p[0]) * (r[1] - p[1]) - (r[0] - p[0]) * (q[1] - p[1])
        if abs(size) < 1e-12:
            continue
        u = ((gx - p[0]) * (r[1] - p[1]) - (r[0] - p[0]) * (gy - p[1])) / size
        v = ((q[0] - p[0]) * (gy - p[1]) - (gx - p[0]) * (q[1] - p[1])) / size
        on = (u >= 0) & (v >= 0) & (u + v <= 1)
        z = np.ceil(p[2] + u * (q[2] - p[2]) + v * (r[2] - p[2])).astype(int)
        for i, j, k in zip(gx[on], gy[on], np.clip(z[on], 0, centres[2])):
            flips[i, j, k] += 1
    return np.cumsum(flips, axis=2)[..., : centres[2]] % 2 == 1


def touched(vertices, faces, centres, low):
    """Which voxels a surface passes through: a flat tendon thinner than a voxel holds no voxel's centre."""
    corners = vertices[faces]
    longest = np.linalg.norm(corners - np.roll(corners, 1, axis=1), axis=2).max(axis=1)
    steps = np.maximum(1, np.ceil(longest / (0.5 * CELL)).astype(int))
    mask = np.zeros(centres, bool)
    for k in np.unique(steps):
        i, j = np.array([(i, j) for i in range(k + 1) for j in range(k + 1 - i)]).T / k
        at = np.einsum("fcx,cp->fpx", corners[steps == k], np.stack([1 - i - j, i, j])).reshape(-1, 3)
        at = np.floor((at - low) / CELL).astype(int)
        at = at[((at >= 0) & (at < centres)).all(axis=1)]
        mask[tuple(at.T)] = True
    return mask


def held_by(vertices, faces, centres, low):
    """The voxels that a closed surface holds or passes through, worked out in the box round it."""
    first = np.clip(np.floor((vertices.min(axis=0) - low) / CELL).astype(int) - 2, 0, centres)
    last = np.clip(np.ceil((vertices.max(axis=0) - low) / CELL).astype(int) + 2, 0, centres)
    mask = np.zeros(centres, bool)
    if (last > first).all():
        box, corner = tuple(last - first), low + CELL * first
        mask[tuple(slice(a, b) for a, b in zip(first, last))] = filled(vertices, faces, box, corner) | touched(vertices, faces, box, corner)
    return mask


def signed(mask):
    """How far each voxel is outside a region (negative within), mm."""
    return (CELL * (ndimage.distance_transform_edt(~mask) - ndimage.distance_transform_edt(mask))).astype(np.float32)


class Finger:
    """A digit's middle line and its measured section along it."""

    def __init__(self, atlas, name, spec, longer):
        self.name = name
        metacarpal = atlas.bone(f"{FINGERS[name]} metacarpal").vertices
        ends = ["proximal", "distal"] if name == "thumb" else ["proximal", "middle", "distal"]
        whose = name if name == "thumb" else f"{name} finger"
        self.bones = [atlas.bone(f"{end} phalanx of {whose}") for end in ends]
        # Each bone's two ends, along its longest direction, the nearer to the palm first.
        joints, last = [], metacarpal.mean(axis=0)
        for bone in self.bones:
            v = bone.vertices
            way = np.linalg.svd(v - v.mean(axis=0), full_matrices=False)[2][0]
            along = (v - v.mean(axis=0)) @ way
            tips = [v[along < along.min() + 2.5].mean(axis=0), v[along > along.max() - 2.5].mean(axis=0)]
            tips.sort(key=lambda p: np.linalg.norm(p - last))
            joints += tips
            last = tips[1]
        self.base = joints[0]
        middles = [0.5 * (joints[k] + joints[k + 1]) for k in range(1, len(joints) - 1, 2)]
        self.end = joints[-1]
        line = [self.base, *middles, self.end + spec["tip"]["end_mm"] * unit(self.end - joints[-2])]
        self.line = np.array(line)
        self.gone = np.r_[0, np.cumsum(np.linalg.norm(np.diff(self.line, axis=0), axis=1))]
        # Its back: away from the palm, square to its line, and the same way all along (a finger bends in one plane).
        bend = [unit(b - a) for a, b in zip(self.line[:-1], self.line[1:])]
        flex = np.cross(bend[0], bend[-1])
        palm = hand_side
        if np.linalg.norm(flex) < 0.05 or name == "thumb":
            flex = np.cross(bend[0], palm)
        self.side = unit(flex)
        self.backs = [unit(np.cross(self.side, b)) for b in bend]
        if self.backs[0] @ palm > 0:  # the first bone's back is away from the palm, and the others' go on from it
            self.side, self.backs = -self.side, [-b for b in self.backs]
        if name == "thumb":  # the thumb's back is where its long extensor lies
            tendon = atlas.bone("extensor pollicis longus").vertices
            near = tendon[np.linalg.norm(tendon - self.line[1], axis=1).argsort()[:30]].mean(axis=0)
            back = near - self.line[1]
            self.backs = [unit(back - (back @ b) * b) for b in bend]
            self.side = unit(np.cross(bend[0], self.backs[0]))
        size = spec["size"][name]
        self.crease = max(self.gone[-1] - size["length"]["men"] - size["length"]["slope"] * longer, 0.0)
        self.size, self.longer = size, longer
        extensors = ["extensor pollicis longus"] if name == "thumb" else ["extensor digitorum", "extensor indicis", "extensor digiti minimi"]
        self.extensors = np.concatenate([atlas.bone(e).points for e in extensors])
        self.sections(spec)

    def bone_at(self, k, share):
        """How far the bones reach from the line to the back and to the palm at a place on a stretch of it."""
        a, b = self.line[k], self.line[k + 1]
        at, way = a + share * (b - a), unit(b - a)
        points = np.concatenate([bone.points for bone in self.bones])
        near = points[(np.abs((points - at) @ way) < 1.0) & (np.linalg.norm(points - at, axis=1) < 15.0)] - at
        return (near @ self.backs[k]).max(), -(near @ self.backs[k]).min(), 0.5 * ((near @ self.side).max() + (near @ self.side).min())

    def tendon_at(self, k, share):
        """How far the extensor tendon reaches to the back of the line there; nothing where there is none."""
        a, b = self.line[k], self.line[k + 1]
        at, way = a + share * (b - a), unit(b - a)
        off = self.extensors - at
        near = off[(np.abs(off @ way) < 1.5) & (np.abs(off @ self.side) < 6.0) & (np.linalg.norm(off, axis=1) < 15.0)]
        return (near @ self.backs[k]).max(initial=0.0)

    def sections(self, spec):
        """Rows of: place on the line, half breadth, reach to the back, reach to the palm."""
        over, size = spec["back"]["over_bone_mm"], self.size
        rows = []
        for k, key in enumerate(["middle"] if self.name == "thumb" else ["middle", "end"]):
            breadth, around = (size[key][n] + slope * self.longer for n, slope in zip(("breadth", "round"), size[key]["slopes"]))
            depth = depth_of(breadth, around)
            back = np.mean([self.bone_at(k, 0.93)[0], self.bone_at(k + 1, 0.07)[0]]) + over
            tendon = max(self.tendon_at(k, 0.93), self.tendon_at(k + 1, 0.07)) + ROOM + COVER + spec["skin"]["back_mm"]
            print(f"   {self.name:6s} {key:6s} the back lies {back:.1f} over the bone's line; to cover the tendon it needs {tendon:.1f}")
            back = max(back, tendon)
            rows.append((self.gone[k + 1], 0.5 * breadth, back, depth - back))
            print(f"   {self.name:6s} {key:6s} breadth {breadth:.1f}, depth {depth:.1f}: {back:.1f} to the back of the line and {depth - back:.1f} to the palm")
        first = rows[0]
        rows.insert(0, (0.0, first[1], max(first[2], self.bone_at(0, 0.08)[0] + over), first[3]))
        # The pulp, over the middle of the last bone.
        whole = self.gone[-1] - self.gone[-2]
        share = 0.5 * (whole - spec["tip"]["end_mm"]) / whole
        back, palm, _ = self.bone_at(len(self.gone) - 2, share)
        rows.append((self.gone[-2] + share * whole, rows[-1][1], min(back + over, rows[-1][2]), palm + spec["tip"]["palm_mm"]))
        self.rows = np.array(rows)

    def field(self, points):
        """How far each place is outside the finger's skin (negative within), and how much it is on the palm side."""
        best, side = np.full(len(points), np.inf), np.zeros(len(points))
        beyond = np.full(len(points), -np.inf)
        off_line = np.full(len(points), np.inf)
        for k in range(len(self.line) - 1):
            a, b = self.line[k], self.line[k + 1]
            way, long = unit(b - a), np.linalg.norm(b - a)
            along = (points - a) @ way
            t = np.clip(along, 0.0, long)
            off = points - a - t[:, None] * way
            at = self.gone[k] + t
            half, back, palm = (np.interp(at, self.rows[:, 0], self.rows[:, c]) for c in (1, 2, 3))
            # Rounded off towards the tip.
            cap = 0.95 * self.rows[-1, 1]
            left = np.clip((self.gone[-1] - at) / cap, 0.0, 1.0)
            shrink = np.sqrt(np.clip(1.0 - (1.0 - left) ** 2, 1e-4, 1.0))
            half, back, palm = half * shrink, back * shrink, palm * shrink
            high, wide, ahead = off @ self.backs[k], off @ self.side, off @ way
            middle, tall = 0.5 * (back - palm), 0.5 * (back + palm)
            high = high - middle
            far = np.sqrt((wide / half) ** 2 + (high / tall) ** 2 + (ahead / np.minimum(half, tall)) ** 2)
            size = np.sqrt(wide ** 2 + high ** 2 + ahead ** 2)
            out = np.where(far > 1e-6, size * (1.0 - 1.0 / np.maximum(far, 1e-6)), -np.minimum(half, tall))
            better = out < best
            side = np.where(better, high / tall, side)
            best = np.minimum(best, out)
            line = np.linalg.norm(points - a - np.clip(along, None if k == 0 else 0.0, long)[:, None] * way, axis=1)
            nearer = line < off_line
            reach = self.gone[k] + (np.minimum(along, long) if k == 0 else t)
            beyond = np.where(nearer, reach, beyond)
            off_line = np.minimum(off_line, line)
        return best, side, beyond - self.crease, off_line


def main():
    global hand_side
    out, = [a for a in sys.argv[1:] if not a.startswith("--")]
    with open(os.path.join(ROOT, SPEC), "rb") as fh:
        spec = tomllib.load(fh)
    atlas = hoods.Reshaped()
    with open(os.path.join(ROOT, "models/arm/volume/arm-voxels.json"), encoding="utf-8") as fh:
        arm = json.load(fh)
    runs = np.array(arm["runs"]).reshape(-1, 2)
    nx, ny, nz = arm["size"]
    whole = np.repeat(runs[:, 0], runs[:, 1]).reshape(nz, ny, nx).transpose(2, 1, 0)
    names = [label["name"] for label in arm["labels"]]
    fine = round(1 / CELL)
    n = (HIGH - LOW).astype(int)
    was = np.full(n, names.index("outside"))
    shift = (np.array(arm["origin_mm"]) - LOW).round().astype(int)
    span = [(max(0, s), min(n[k], s + (nx, ny, nz)[k])) for k, s in enumerate(shift)]
    was[tuple(slice(a, b) for a, b in span)] = whole[tuple(slice(a - s, b - s) for (a, b), s in zip(span, shift))]
    print(f"voxels {n}, of the arm's {span}, each cut into {fine ** 3}")
    was = was.repeat(fine, 0).repeat(fine, 1).repeat(fine, 2)
    n = n * fine

    # The palm's side: where the third finger's bending tendon lies from its bone.
    bone, tendon = atlas.bone("third metacarpal").vertices, atlas.bone("flexor digitorum profundus").vertices
    middle = bone.mean(axis=0)
    hand_side = unit(tendon[np.linalg.norm(tendon - middle, axis=1).argsort()[:40]].mean(axis=0) - middle)
    # The hand's length, from the wrist's crease (about the radius's styloid tip) to the middle finger's tip.
    top = atlas.bone("scaphoid").vertices[:, 2].max()
    tip = atlas.bone("distal phalanx of middle finger").vertices[:, 2].min() - spec["tip"]["end_mm"]
    middle_line = [atlas.bone(b).vertices.mean(axis=0) for b in ("scaphoid", "third metacarpal", "proximal phalanx of middle finger", "middle phalanx of middle finger", "distal phalanx of middle finger")]
    length = np.linalg.norm(np.diff(middle_line, axis=0), axis=1).sum() + (top - middle_line[0][2]) + (middle_line[-1][2] - tip)
    mean = spec["size"]["hand_length"]["men"]
    print(f"the atlas's hand is about {length:.0f} mm long; the men's mean is {mean:.0f}")

    centres = np.stack(np.meshgrid(*(LOW[k] + CELL * (0.5 + np.arange(n[k])) for k in range(3)), indexing="ij"), axis=-1)
    points = centres.reshape(-1, 3)
    fingers = [Finger(atlas, name, spec, length - mean) for name in FINGERS]
    # Worked out in the arm's own voxels first, and in the small ones only where a finger is near.
    large = np.stack(np.meshgrid(*(LOW[k] + 0.5 + np.arange(n[k] // fine) for k in range(3)), indexing="ij"), axis=-1).reshape(-1, 3)
    rough = [f.field(large) for f in fingers]
    grown = lambda v: v.reshape(n // fine).repeat(fine, 0).repeat(fine, 1).repeat(fine, 2).reshape(-1).astype(np.float32)
    close = np.flatnonzero(grown(np.min([f[0] for f in rough], axis=0)) < NEAR)
    fields = [[grown(v) for v in f] for f in rough]
    for finger, whole in zip(fingers, fields):
        for piece in np.array_split(close, 8):
            for value, sharp in zip(whole, finger.field(points[piece])):
                value[piece] = sharp
    skin = np.stack([f[0] for f in fields])
    nearest = np.argmin(np.stack([f[3] for f in fields]), axis=0)
    pick = lambda k: np.take_along_axis(np.stack([f[k] for f in fields]), nearest[None], axis=0)[0].reshape(n)
    beyond, side = pick(2), pick(1)
    digits = skin.min(axis=0).reshape(n)

    # The palm, cut off at the creases, and the fingers run into each other.
    palm = signed((was != names.index("outside")) & (beyond < 0))
    share = np.clip((beyond + BLEND) / BLEND, 0.0, 1.0)
    share = share * share * (3 - 2 * share)
    # The volume lays more fat over the back of the hand than a finger has: that comes down to the finger's on the way there.
    more = np.clip(-(digits - palm), None, 0.0)
    palm = palm + share * np.clip(side / 0.6, 0.0, 1.0) * np.clip(-more, 0.0, 12.0)
    width = ROUND * share + 1e-3
    mix = np.clip(0.5 + 0.5 * (palm - digits) / width, 0.0, 1.0)
    surface = palm * (1 - mix) + digits * mix - width * mix * (1 - mix)

    # What the skin and fat go round: the bones, every muscle and tendon of the atlas that comes here, and all the volume has there.
    parts = [f"{end} phalanx of {'thumb' if f == 'thumb' else f + ' finger'}" for f in FINGERS for end in ("proximal", "middle", "distal") if (f, end) != ("thumb", "middle")]
    parts += [f"{name} metacarpal" for name in FINGERS.values()]
    bones = len(parts)
    parts += [p for p in atlas.parts if "phalanx" not in p and "metacarpal" not in p]
    inside, ends = np.zeros(n, bool), np.zeros(n, bool)
    for number, part in enumerate(parts):
        vertices, faces = atlas.mesh(part)
        if number >= bones and not ((vertices > LOW) & (vertices < HIGH)).all(axis=1).any():
            continue
        body = held_by(vertices, faces, tuple(n), LOW)
        inside |= body
        if part.startswith("distal"):
            ends |= body
    # The tendons' sheaths and hoods and the joints' ligaments lie under the fascia too.
    drawn = [lay.base.read_json(ROOT, f"models/arm/ligaments/{file}.json")["bodies"] for file in ("hand-ligaments", "extensor-hoods", "finger-flexors", "finger-retinacula")]
    for body in sum(drawn, []):
        vertices, faces = np.array(body["points_mm"]), np.array(body["triangles"])
        inside |= held_by(vertices, faces, tuple(n), LOW)
    bare = ends.copy()
    inside = signed(ndimage.binary_closing(inside, iterations=2 * fine)) < ROOM
    inside |= signed(ends) < TIPS
    covering = np.isin(was, [names.index(name) for name in ("outside", "skin", "subcutaneous_fat", "deep_fascia")])
    held = inside | ~covering
    held |= (was == names.index("deep_fascia")) & (beyond < -3.0)

    # The skin, thicker towards the palm.
    thin, thick = spec["skin"]["back_mm"], spec["skin"]["palm_epidermis_mm"] + spec["skin"]["back_mm"]
    towards = np.clip(0.5 - 0.5 * side / 0.6, 0.0, 1.0)
    skin_mm = thin + (thick - thin) * towards
    # The skin goes over every tendon and bone, also where the atlas has one higher than the finger's measured outline.
    surface = np.minimum(surface, np.where(beyond > -BLEND, signed(held) - skin_mm - COVER, np.inf))
    # Under a nail there is only its bed, and round it the skin is no thicker than measured.
    plates = [nails.Nail(finger, spec) for finger in fingers]
    bare = signed(bare)
    for finger, plate in zip(fingers, plates):
        plate.rest_on(finger.bones[-1].points)
        about = np.flatnonzero(np.linalg.norm(points - plate.middle(), axis=1) < plate.long + plate.broad + BESIDE_NAIL)
        off = np.ones(len(points))
        off[about] = np.clip(plate.beside(points[about]) / BESIDE_NAIL, 0.0, 1.0)
        off = off.reshape(n)
        off = off * off * (3 - 2 * off)
        surface = np.where(off < 1.0, np.minimum(digits, bare - plate.bed) * (1 - off) + surface * off, surface)
        # The bed is all there is between nail and bone: half of it is drawn as skin and half as what lies under that.
        skin_mm = 0.5 * plate.bed * (1 - off) + skin_mm * off
    nerve = np.zeros(n, bool)
    for branch in lay.base.read_json(ROOT, "models/arm/nerves/branches.json")["branches"]:
        at = np.floor((np.array(branch["points_mm"]) - LOW) / CELL).astype(int)
        at = at[((at >= 0) & (at < n)).all(axis=1)]
        nerve[tuple(at.T)] = True
    near = CELL * ndimage.distance_transform_edt(~nerve) - spec["nerve"]["under_skin_mm"]
    surface = np.where((beyond > -BLEND) & (near < 0), np.minimum(surface, near), surface)
    for plate in plates:
        surface = plate.seat(points, surface.reshape(-1)).reshape(n)
    # Fingers that touch stay two.
    two = np.partition(skin, 1, axis=0)[:2]
    between = APART - 0.5 * (two[1] - two[0]).reshape(n)
    surface = np.where(beyond > 2.0, np.maximum(surface, between), surface)
    held &= surface < -skin_mm - 0.3 * np.minimum(1.0, skin_mm / thin)
    fascia = held & (CELL * ndimage.distance_transform_edt(held) <= 1.0 - (1.0 - SHEET) * share)
    label = np.full(n, 3)
    label[surface > 0] = 1
    label[(surface <= 0) & (surface > -skin_mm)] = 2
    label[held] = 5
    label[fascia] = 4
    label[beyond < -BLEND] = 0
    # Far from every finger the arm's own voxels stay.
    label[(digits > 25.0) & (was == names.index("outside"))] = 0
    # The patch changes whole voxels of the arm's or none of their parts.
    kept = (label.reshape(n[0] // fine, fine, n[1] // fine, fine, n[2] // fine, fine) == 0).any(axis=(1, 3, 5))
    label[kept.repeat(fine, 0).repeat(fine, 1).repeat(fine, 2)] = 0

    for finger, field in zip(fingers, fields):
        report(finger, label, points, field, n)
    runs = label.transpose(2, 1, 0).reshape(-1)
    edges = np.flatnonzero(np.diff(runs)) + 1
    starts = np.r_[0, edges]
    counts = np.diff(np.r_[starts, len(runs)])
    voxels = {"schema": 1, "frame": arm["frame"], "licence": arm["licence"], "rules": SPEC, "origin_mm": LOW.tolist(), "voxel_mm": CELL, "size": n.tolist(), "labels": LABELS,
              "runs": np.stack([runs[starts], counts], axis=1).reshape(-1).tolist()}
    bodies = []
    for plate in plates:
        whose = plate.name if plate.name == "thumb" else f"{plate.name} finger"
        bodies.append({"id": f"{plate.name}_nail", "name": f"Nail of the {whose}", "kind": "nail", "bones": ["hand", "hand"], "seated": False,
                       "provenance": nails.said(plate.name, spec), **lay.write(*plate.body()), "along": []})
    drawn = {"generated_by": "tools/meshes/finger_skin.py", "spec": SPEC, "frame": "the atlas's, mm: x to the subject's left, y back, z up", "bodies": bodies}
    for path, made in ((out, voxels), (os.path.join(os.path.dirname(out), "finger-nails.json"), drawn)):
        text = json.dumps(made, ensure_ascii=False, separators=(",", ":")) + "\n"
        if "--check" in sys.argv:
            with open(path, encoding="utf-8") as fh:
                if fh.read() != text:
                    raise SystemExit(f"{path} differs from what the inputs give")
        else:
            with open(path, "w", encoding="utf-8") as fh:
                fh.write(text)
    if "--check" in sys.argv:
        print("finger skin and nails: the committed files are what the inputs give")


def report(finger, label, points, field, n):
    """The finished finger's own breadth and girth at its joints, from its voxels, and what the bones lack of cover."""
    for k in range(1, len(finger.line) - 1):
        way = unit(finger.line[k + 1] - finger.line[k - 1])
        off = points - finger.line[k]
        near = (np.abs(off @ way) < 0.6) & (np.linalg.norm(off, axis=1) < 16.0) & (label.reshape(-1) >= 2) & (field[0] < 2.0)
        wide, back = off[near] @ finger.side, off[near] @ finger.backs[k]
        print(f"   {finger.name:6s} joint {k}: drawn {np.ptp(wide) + CELL:.1f} broad and {np.ptp(back) + CELL:.1f} deep; the crease lies {finger.crease:.0f} mm from the knuckle")
    for bone in finger.bones:
        out, _, past, _ = finger.field(bone.vertices)
        if out[past > 0].max(initial=-9.0) > -1.5:
            print(f"      a bone comes to {-out[past > 0].max():.1f} mm from the measured outline")


if __name__ == "__main__":
    main()
