#!/usr/bin/env python3
"""Builds latissimus dorsi from measurements: the atlas has none.

Reads models/arm/muscles/latissimus-spec.toml (what was measured, and by whom), trunk-wall.json beside it and the
atlas, and writes models/arm/muscles/latissimus.json: the muscle's surface in the atlas's frame (mm), and each
measurement beside what the drawing gives. It also writes the lines the model's three parts pull along on the trunk
(`Muscle.lines`), which `crates/arm_builder` reads.

    .tools/seg-env/bin/python3 -I tools/meshes/latissimus.py models/arm/muscles/latissimus.json

`--check` compares with the committed file instead of writing it. Needs numpy and scipy.

The muscle is a sheet of strands from its origin to the humerus. Each is drawn as tight as it goes over the chest, the
shoulder blade and round the lower border of teres major, and pushed off what it meets. Every strand has the same
cross-section, so the sheet is as thick as its strands are close.
"""
import importlib.util
import json
import os
import sys
import tomllib

import numpy as np
from scipy import ndimage
from scipy.spatial import cKDTree

HERE = os.path.dirname(os.path.abspath(__file__))
MODELS = os.path.join(HERE, "../../models")
SPEC = "arm/muscles/latissimus-spec.toml"
STRANDS, STEPS = 61, 121
LOW, SIZE, CELL = np.array([-222.0, -225.0, 770.0]), np.array([236.0, 262.0, 560.0]), 2.0
GAP = 0.5  # kept between the muscle and what it lies on, mm
SPREAD = 0.1  # how strongly strands that run closer than the tendon is wide are spread; 0.05 and 0.2 give the same sheet
# What the muscle passes over or round, besides the trunk.
AROUND = ("right scapula", "infraspinatus", "teres minor", "subscapularis", "teres major", "right humerus", "triceps", "coracobrachialis", "short head of right biceps")


def load(name):
    spec = importlib.util.spec_from_file_location(name, os.path.join(HERE, name + ".py"))
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


lay = load("shoulder_ligaments")
nerves, base, unit = lay.nerves, lay.base, lay.unit


class Atlas:
    def __init__(self):
        self.elements = [e for e in base.read_json(base.ATLAS, "manifest.json")["elements"] if e["release"] == "release4.0_isa_obj99"]

    def files(self, word):
        return [os.path.join(base.ATLAS, e["path"]) for e in self.elements if word in e["concept_name"].lower()]

    def of(self, structure):
        path, = (os.path.join(base.ATLAS, e["path"]) for e in self.elements if e["structure"] == structure)
        return nerves.mesh(path)


def grid():
    return tuple((SIZE / CELL).astype(int))


def solid(vertices, faces):
    """The cells whose middles lie inside a surface, by its signed crossings along x."""
    n = grid()
    corners = (vertices[faces] - LOW) / CELL - 0.5 + np.array([0.0, 1e-5, 1.3e-5])
    crossings = np.zeros((n[0] + 1, n[1], n[2]), np.int32)
    for triangle in corners:
        x, y, z = triangle.T
        y0, y1 = max(int(np.ceil(y.min())), 0), min(int(np.floor(y.max())), n[1] - 1)
        z0, z1 = max(int(np.ceil(z.min())), 0), min(int(np.floor(z.max())), n[2] - 1)
        size = (y[1] - y[0]) * (z[2] - z[0]) - (y[2] - y[0]) * (z[1] - z[0])
        if y1 < y0 or z1 < z0 or abs(size) < 1e-12:
            continue
        at_y, at_z = np.mgrid[y0 : y1 + 1, z0 : z1 + 1]
        u = ((at_y - y[0]) * (z[2] - z[0]) - (y[2] - y[0]) * (at_z - z[0])) / size
        v = ((y[1] - y[0]) * (at_z - z[0]) - (at_y - y[0]) * (z[1] - z[0])) / size
        inside = (u >= 0) & (v >= 0) & (u + v <= 1)
        at_x = x[0] + u[inside] * (x[1] - x[0]) + v[inside] * (x[2] - x[0])
        np.add.at(crossings, (np.clip(np.ceil(at_x).astype(int), 0, n[0]), at_y[inside], at_z[inside]), 1 if size > 0 else -1)
    return np.cumsum(crossings, axis=0)[:-1] != 0


def trunk(levels):
    """The cells inside the trunk's outline, which is convex at every level."""
    n = grid()
    inside = np.zeros(n, bool)
    x, y = np.meshgrid(LOW[0] + CELL * (np.arange(n[0]) + 0.5), LOW[1] + CELL * (np.arange(n[1]) + 0.5), indexing="ij")
    heights = np.array([level["z"] for level in levels])
    for k in range(n[2]):
        z = LOW[2] + CELL * (k + 0.5)
        nearest = int(np.argmin(np.abs(heights - z)))
        if abs(heights[nearest] - z) > CELL:
            continue
        ring = np.array(levels[nearest]["outline"])  # counterclockwise
        side = np.ones(x.shape, bool)
        for a, b in zip(ring, np.roll(ring, -1, axis=0)):
            side &= (b[0] - a[0]) * (y - a[1]) - (b[1] - a[1]) * (x - a[0]) >= 0
        inside[:, :, k] = side
    return inside


class Field:
    """How far places are from a solid, and which way is out."""

    def __init__(self, cells):
        far = (ndimage.distance_transform_edt(~cells) - ndimage.distance_transform_edt(cells)) * CELL
        self.far = ndimage.gaussian_filter(far, 0.7)
        self.slope = np.gradient(self.far, CELL)

    def at(self, field, places):
        return ndimage.map_coordinates(field, ((places - LOW) / CELL - 0.5).T, order=1, mode="nearest")

    def height(self, places):
        return self.at(self.far, places)

    def out(self, places):
        way = np.stack([self.at(s, places) for s in self.slope], axis=1)
        return way / np.maximum(np.linalg.norm(way, axis=1), 1e-6)[:, None]


def along(line, shares):
    """Places on a line, by their share of its length."""
    far = np.r_[0, np.cumsum(np.linalg.norm(np.diff(line, axis=0), axis=1))]
    return np.stack([np.interp(np.asarray(shares) * far[-1], far, line[:, k]) for k in range(3)], axis=1)


def furthest(vertices, axis, sign):
    return vertices[np.argmax(sign * vertices[:, axis])]


class Muscle:
    def __init__(self, spec):
        self.spec, self.atlas = spec, Atlas()
        self.share = np.linspace(0, 1, STRANDS)
        with open(os.path.join(MODELS, "arm/muscles/trunk-wall.json")) as fh:
            wall = trunk(json.load(fh)["levels"])
        self.wall = Field(wall)
        around = np.zeros(grid(), bool)
        for word in AROUND:
            for path in self.atlas.files(word):
                around |= solid(*nerves.mesh(path))
        self.on = Field(wall | around)
        self.origin, self.insertion = self.origins(), self.insertions()

    def origins(self):
        spec, share = self.spec["origin"], self.share
        tips = [furthest(self.atlas.of(f"thoracic vertebra {k}")[0], 1, 1) for k in range(7, 13)]
        loin = [tips[-1]] + [furthest(self.atlas.of(f"lumbar vertebra {k}")[0], 1, 1) for k in range(1, 6)]
        sacrum = self.atlas.of("sacrum")[0]
        for level in (905.0, 880.0):  # its upper two spines
            ridge = sacrum[(np.abs(sacrum[:, 0]) < 9) & (np.abs(sacrum[:, 2] - level) < 5)]
            loin.append(furthest(ridge, 1, 1))
        hip = self.atlas.of("hip bone")[0]
        crest = [furthest(hip[np.abs(hip[:, 0] + x) < 4], 2, 1) for x in np.linspace(*spec["crest_from_midline"], 7)]
        ribs = []
        for name in spec["ribs"]:
            rib = self.atlas.of(name)[0]
            tip = furthest(rib, 1, -1)
            near = rib[np.abs(np.linalg.norm(rib - tip, axis=1) - 12.0) < 4]
            ribs.append(furthest(near if name.endswith("11") else rib, 0, -1))
        tips, loin = np.array(tips), np.array(loin)
        tips[:, 0] = loin[:, 0] = -1.5  # beside the midline
        a, b, c = spec["thoracic"], spec["spine"], spec["crest"]
        found = np.zeros((STRANDS, 3))
        for line, low, high in ((tips, 0.0, a), (loin, a, b), (np.array(crest), b, c), (np.array([crest[-1], *ribs]), c, 1.0)):
            here = (share >= low) & (share <= high) if low == 0.0 else (share > low) & (share <= high)
            found[here] = along(line, (share[here] - low) / (high - low))
        found[1:-1] = 0.25 * found[:-2] + 0.5 * found[1:-1] + 0.25 * found[2:]
        return found

    def insertions(self):
        ends = []
        for muscle in base.read_json(MODELS, "arm/arm.json")["muscles"]:
            if muscle["name"] in self.spec["units"]:
                x, y, z = muscle["points"][-1]["at"]
                ends.append([-1000 * z, -1000 * x, 1000 * y])
                shaft = muscle["wraps"][0]["surface"]["cylinder"]["axis"]
        up = unit(np.array([-shaft[2], -shaft[0], shaft[1]]))
        bone = self.atlas.of("humerus")[0]
        row = np.mean(ends, axis=0) + (self.share - 0.5)[:, None] * self.spec["insertion"]["width"] * up
        return ndimage.gaussian_filter1d(bone[cKDTree(bone).query(row)[1]], 6, axis=0, mode="nearest")

    def lay(self):
        """The strands, first led under teres major by hand and then drawn tight."""
        teres = self.atlas.of("teres major")[0]
        edge = lambda x: furthest(teres[np.abs(teres[:, 0] - x) < 5], 2, -1)
        under = edge(-140) + [0, 18, -14] + np.outer(self.share - 0.5, [-6, -30, -14])
        front = edge(-155) + [-2, -8, -8] + np.outer(self.share - 0.5, [0, -12, 4])
        steps = np.linspace(0, 1, STEPS)
        sheet = np.stack([along(np.array(line), steps) for line in zip(self.origin, under, front, self.insertion)], axis=1)
        sheet = self.tighten(sheet, np.full((STEPS, STRANDS), 3.0), 1500)
        for _ in range(3):
            thick = ndimage.gaussian_filter(self.thickness(sheet)[0], 1.5)
            sheet = self.tighten(sheet, thick / 2 + GAP, 300)
        return sheet

    def tighten(self, sheet, clear, turns):
        wide, steps = self.spec["insertion"]["width"], np.linspace(0, 1, STEPS)
        ends = np.minimum(np.arange(1, STEPS - 1) / 4.0, np.arange(STEPS - 2, 0, -1) / 4.0).clip(0, 1)
        want = (clear[1:-1] * ends[:, None]).ravel()
        for turn in range(turns):
            inner = 0.5 * (sheet[2:] + sheet[:-2])
            beside = inner.copy()
            beside[:, 1:-1] = 0.5 * (sheet[1:-1, 2:] + sheet[1:-1, :-2])
            places = (0.8 * inner + 0.2 * beside).reshape(-1, 3)
            height = self.on.height(places)
            low = height < want
            places[low] += self.on.out(places[low]) * (want - height)[low, None]
            inner = places.reshape(inner.shape)
            # Towards the tendon the strands keep its width: they spread from the uppermost, which follows teres major.
            run = unit((sheet[2:] - sheet[:-2]).mean(axis=1))
            across = inner[:, -1] - inner[:, 0]
            across -= (across * run).sum(axis=1)[:, None] * run
            width = np.linalg.norm(across, axis=1)
            across /= np.maximum(width, 1e-6)[:, None]
            off = np.linalg.norm(sheet[1:-1].mean(axis=1) - sheet[-1].mean(axis=0), axis=1)
            need = np.interp(off, [0, 60], [25, wide])  # it meets the bone aslant
            lack = np.clip(3 * (need - width) / need, 0, 1) * np.clip((130 - off) / 40, 0, 1)
            now = ((inner - inner[:, :1]) * across[:, None]).sum(axis=2)
            should = self.share[None] * np.maximum(width, need)[:, None]
            sheet[1:-1] = inner + (SPREAD * lack[:, None] * (should - now))[..., None] * across[:, None]
            if turn % 25 == 24:
                sheet = np.stack([along(sheet[:, k], steps) for k in range(STRANDS)], axis=1)
        return sheet

    def thickness(self, sheet):
        flesh, tendon = self.spec["flesh"], self.spec["tendon"]
        pieces = np.linalg.norm(np.diff(sheet, axis=0), axis=2)
        length = pieces.sum(axis=0)
        to_go = length - np.vstack([np.zeros(STRANDS), np.cumsum(pieces, axis=0)])  # to the humerus
        fibres = np.interp(self.share, flesh["length_at"], flesh["length"])
        to_bone = self.share > flesh["to_the_bone_from"]
        begins = np.where(to_bone, length, np.minimum(length, tendon["length"] + fibres))
        low, high = flesh["tendon_overlap"]
        full = np.clip((to_go - tendon["length"] - low) / (high - low), 0, 1) * np.clip((begins - to_go) / 15 + to_bone, 0, 1)
        section = 1000 * flesh["volume"] / (full * length / (STEPS - 1)).sum()  # of each strand, mm2
        run = unit(np.gradient(sheet, axis=0))
        beside = np.gradient(sheet, axis=1)
        beside -= (beside * run).sum(axis=2)[..., None] * run
        apart = ndimage.gaussian_filter(np.linalg.norm(beside, axis=2), (2, 4)).clip(0.3)
        cord = np.where(to_go < tendon["length"] + high, tendon["thickness"], self.spec["aponeurosis"]["thickness"])
        return np.maximum(full * section / apart, cord), section, length, apart

    def lines(self, sheet, thick):
        """Where the model's three parts run on the trunk. Each has the strands that carry its share of the force, and
        follows the middle one along the chest up to the first place from which a straight pull to the humerus leaves
        room under it for half the muscle's thickness."""
        force = {m["name"]: m["peak_force"] for m in base.read_json(MODELS, "arm/arm.json")["muscles"] if m["name"] in self.spec["units"]}
        whole, low, found = sum(force.values()), 0.0, []
        for unit_name in self.spec["units"]:
            high = low + force[unit_name] / whole
            middle = round((low + high) / 2 * (STRANDS - 1))
            strand, half = sheet[:, middle], thick[:, middle] / 2
            for leaves in range(1, STEPS - 1):
                pull = strand[leaves] + np.linspace(0, 1, 200)[:, None] * (strand[-1] - strand[leaves])
                room = half[cKDTree(strand).query(pull)[1]]
                if (self.wall.height(pull) >= room).all():
                    break
            points = along(strand[: leaves + 1], np.linspace(0, 1, 5))
            found.append({"unit": unit_name, "share": [round(low, 3), round(high, 3)], "points_mm": points.round(2).tolist()})
            low = high
        return found


def main():
    target, = [a for a in sys.argv[1:] if not a.startswith("--")]
    with open(os.path.join(MODELS, SPEC), "rb") as fh:
        spec = tomllib.load(fh)
    muscle = Muscle(spec)
    sheet = muscle.lay()
    thick, section, length, apart = muscle.thickness(sheet)
    vertices, faces = lay.thicken(sheet, ndimage.gaussian_filter(thick, 1.0))
    origin, insertion, tendon, sinew, flesh = (spec[k] for k in ("origin", "insertion", "tendon", "aponeurosis", "flesh"))
    drawn = lay.volume(vertices, faces) / 1000
    whole = section * STRANDS / 100
    belly = thick[(thick > 2.5)]
    told = [
        {"of": "origin", "kind": "described", "source": origin["source"], "note": f"Page {origin['page']}: “{origin['text']}”"},
        {"of": "share of the fibres from the thoracic spine", "kind": "measured", "source": origin["thoracic_source"], "note": origin["thoracic_note"]},
        {"of": "order of the origin", "kind": "measured", "source": origin["order_source"], "note": origin["order_note"] + ". " + origin["crest_note"]},
        {"of": "ribs", "kind": "chosen", "source": "", "note": origin["ribs_chosen"]},
        {"of": "insertion", "kind": "described", "source": insertion["source"], "note": f"Page {insertion['page']}: “{insertion['text']}”"},
        {"of": "twist", "kind": "measured", "source": insertion["twist_source"], "note": insertion["twist_note"]},
        {"of": "width at the humerus", "kind": "measured", "source": insertion["width_source"], "note": insertion["width_note"]},
        {"of": "tendon", "kind": "measured", "source": tendon["length_source"], "note": f"Length {tendon['length_note']}. Thickness {tendon['thickness_note']}"},
        {"of": "tendon, a second series", "kind": "measured", "source": tendon["second_source"], "note": "36 mm wide at the bone and 82 mm long in 12 fresh shoulders of 7 men and 5 women, 53 years old"},
        {"of": "sheet over the loin", "kind": "measured", "source": sinew["source"], "note": f"{sinew['thickness']} mm. {sinew['note']}"},
        {"of": "volume", "kind": "measured", "source": flesh["volume_source"], "note": f"{flesh['volume_note']}. Here {drawn:.0f} cm³ with its tendons"},
        {"of": "fibre length", "kind": "measured", "source": flesh["length_source"], "note": flesh["length_note"]},
        {"of": "thickness", "kind": "derived", "source": flesh["equal_source"], "note": f"{flesh['equal_note']}. The flesh comes out {np.percentile(belly, 5):.0f} to {np.percentile(belly, 95):.0f} mm thick"},
        {"of": "cross-section", "kind": "compared", "source": flesh["check_source"], "note": f"Its fibres' cross-section is {whole:.1f} cm² here, 5.6 ± 1.4 in 8 embalmed donors and 13.9 ± 6.5 in the 10 living adults whose volume it has"},
        {"of": "ends of the flesh", "kind": "chosen", "source": "", "note": flesh["tendon_overlap_chosen"] + " " + flesh["to_the_bone_note"] + "."},
    ]
    body = {"id": "latissimus_dorsi", "name": spec["name"], "units": spec["units"], "provenance": told, "lines": muscle.lines(sheet, thick), **lay.write(vertices, faces)}
    text = json.dumps({"generated_by": "tools/meshes/latissimus.py", "spec": "models/" + SPEC, "frame": "the atlas's, mm: x to the subject's left, y back, z up", "bodies": [body]},
                      separators=(",", ":"), ensure_ascii=False) + "\n"
    if "--check" in sys.argv:
        with open(target) as fh:
            sys.exit(0 if fh.read() == text else f"{target} is not what this script writes")
    with open(target, "w") as fh:
        fh.write(text)
    print(f"{drawn:.0f} cm3, section {whole:.1f} cm2, flesh {np.percentile(belly, [5, 50, 95]).round(1)} mm, most {thick.max():.1f}; strands {length[::12].round()} mm")
    for line in body["lines"]:
        print(line["unit"], line["share"], "leaves the trunk at", line["points_mm"][-1])
    print(f"least height over what it lies on {(muscle.on.height(sheet[6:-6].reshape(-1, 3)).reshape(-1, STRANDS) - thick[6:-6] / 2).min():.1f} mm")


if __name__ == "__main__":
    main()
