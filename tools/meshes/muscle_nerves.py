#!/usr/bin/env python3
"""Lays the nerves' branches into the muscles through the arm's tissue volume, for the dissection view.

Reads models/arm/nerves/muscle-nerve-spec.toml (which says what each kind of place means), the labelled volume
models/arm/volume/arm-voxels.json, the nerve lines of nerves.json, the branches of branches.json and shoulder-nerves.json, and the atlas's bones
and muscles, and writes models/arm/nerves/muscle-nerves.json: each branch's points in the atlas's frame (mm), the muscle
it enters, and how its drawn length and places compare with those measured.

    .tools/seg-env/bin/python3 -I tools/meshes/muscle_nerves.py local/research-data/human-nerves \
        models/arm/nerves/muscle-nerves.json

`--check` compares with the committed file instead of writing it. Needs numpy, scipy and scikit-image. The way through
the tissues and what they cost are `nerve_branches.py`'s.
"""
import importlib.util
import json
import os
import sys
import tomllib

import numpy as np
from scipy.sparse import coo_matrix
from scipy.sparse.csgraph import connected_components
from scipy.spatial import cKDTree
from skimage.graph import MCP_Geometric

HERE = os.path.dirname(os.path.abspath(__file__))
SPEC = "models/arm/nerves/muscle-nerve-spec.toml"
BAND = 3.0  # how far either side of a given level a branch may enter, mm
TOUCH = 1.6  # a voxel this near a muscle's surface lies at it, mm
MUSCLE = 3.0  # what a millimetre through another muscle costs: these branches run between muscles, and into them
INTO = 5.0  # how far a branch is drawn on inside its muscle, mm
EVERY = 4.0  # between the places tried when only the length is given, mm


def load(name):
    spec = importlib.util.spec_from_file_location(name, os.path.join(HERE, name + ".py"))
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


base = load("nerve_branches")
surfaces = load("shoulder_nerves")
base.COST["deep"]["muscle"] = MUSCLE


def length_of(points):
    return float(np.linalg.norm(np.diff(points, axis=0), axis=1).sum())


def finely(points, step=0.5):
    s = np.concatenate([[0.0], np.cumsum(np.linalg.norm(np.diff(points, axis=0), axis=1))])
    keep = np.concatenate([[True], np.diff(s) > 1e-9])
    at = np.linspace(0.0, s[-1], max(2, int(s[-1] / step) + 1))
    return np.stack([np.interp(at, s[keep], points[keep, k]) for k in range(3)], axis=1), at


class Arm:
    def __init__(self, annotations_dir, pieces):
        self.volume = base.Volume()
        self.places = base.Places(self.volume, annotations_dir)
        self.pieces = pieces
        for file in ("branches.json", "shoulder-nerves.json"):
            for branch in base.read_json(base.NERVES, file)["branches"]:
                self.places.built[branch["id"]] = np.array(branch["points_mm"])
        marks = self.places.marks
        marks["epicondyles"] = 0.5 * (marks["medial_epicondyle"] + marks["lateral_epicondyle"])
        marks["styloids"] = 0.5 * (marks["radial_styloid_tip"] + marks["ulnar_styloid_tip"])
        scapula = base.obj_vertices(self.places.meshes["scapula"])
        marks["coracoid_tip"] = scapula[np.argmin(scapula[:, 1])]
        # The acromion's back corner: of the outer part over the head, the point furthest out and back.
        head = marks["humeral_head_centre"]
        over = scapula[(scapula[:, 2] > head[2] + 8.0) & (scapula[:, 0] < head[0] + 20.0)]
        marks["acromial_angle"] = over[np.argmax(over[:, 1] - over[:, 0])]
        marks["acromion_edge"] = over[np.argmin(over[:, 0])]
        for name in ("coracoid_tip", "acromial_angle", "acromion_edge"):
            print(f"{name}: {marks[name].round(1)}")
        pisiform = base.obj_vertices(self.places.meshes["pisiform"])
        self.across = pisiform.mean(axis=0), self.places.hook_of_hamate()

    def surface(self, branch):
        """Points close together on the muscle a branch enters."""
        vertices, faces = surfaces.mesh(self.places.files[branch["into"]])
        if "piece" in branch:
            edges = np.concatenate([faces[:, :2], faces[:, 1:]])
            count, piece = connected_components(coo_matrix((np.ones(len(edges)), edges.T), shape=(len(vertices),) * 2), directed=False)
            size = np.bincount(piece)
            middle = np.stack([np.bincount(piece, vertices[:, k]) / size for k in range(3)], axis=1)
            whose = cKDTree(self.pieces[branch["into"]]).query(middle)[1]
            faces = faces[(whose[piece[faces[:, 0]]] == branch["piece"] - 1) & (size[piece[faces[:, 0]]] > 40)]
        a, b, c = (vertices[faces[:, k]] for k in range(3))
        n = 6
        return np.concatenate([(a * i + b * j + c * (n - i - j)) / n for i in range(n + 1) for j in range(n + 1 - i)])

    def level(self, place):
        """The bone a level is told along, its mark, and the lowest and highest height."""
        if "share" in place:
            start, end = place["of"]
            along = "forearm" if end == "styloids" else "humerus"
            whole = float((self.places.marks[start] - self.places.marks[end]) @ self.places.up[along])
            shares = place["share"] if isinstance(place["share"], list) else [place["share"]] * 2
            return {"from": start, "along": along}, -shares[1] * whole, -shares[0] * whole
        mm = place["mm"] if isinstance(place["mm"], list) else [place["mm"]] * 2
        return place, *mm

    def leaving(self, branch):
        """The places on its nerve a branch may leave from, and whether the source or the length decides."""
        course = self.places.course(branch["parent"])
        fine, at = finely(course)
        place = branch.get("leaves", {})
        if place.get("end"):
            return fine[-1:]
        if place.get("start"):
            return fine[:1]
        if place.get("middle"):
            return fine[[len(fine) // 2]]
        if "station" in place:
            names = [s["name"] for s in self.places.lines[branch["parent"]]["stations"]]
            return course[[names.index(place["station"])]]
        if "onward" in place:
            a, b = self.across
            t = np.clip((fine - a) @ (b - a) / ((b - a) @ (b - a)), 0.0, 1.0)
            first = int(np.argmin(np.linalg.norm(a + t[:, None] * (b - a) - fine, axis=1)))
            on = at[first] + (at[-1] - at[first]) * min(1.0, place["onward"] / place["whole"])
            return fine[[min(int(np.searchsorted(at, on)), len(fine) - 1)]]
        if "share" in place or "from" in place:
            mark, low, high = self.level(place)
            height = self.places.height(fine, mark)
            if low == high:
                near = np.abs(height - low)
                if near.min() > 3.0:
                    raise SystemExit(f"{branch['id']}: {branch['parent']} does not reach that level, by {near.min():.0f} mm")
                return fine[[int(np.argmin(near))]]
            return fine[(height >= low) & (height <= high)]
        return fine

    def lay(self, branch):
        volume, places = self.volume, self.places
        leaving, skin = self.leaving(branch), self.surface(branch)
        if "enters" in branch:
            mark, low, high = self.level(branch["enters"])
            height = places.height(skin, mark)
            here = (height > low - BAND) & (height < high + BAND)
            if not here.any():  # the atlas's muscle may begin a little beyond it
                end = height.max() if height.max() < low else height.min()
                if abs(end - low) <= branch["enters"].get("sd", 0.0):
                    here = np.abs(height - end) < BAND
            if not here.any():
                raise SystemExit(f"{branch['id']}: its muscle does not reach that level ({low:.0f}; it spans {height.min():.0f} to {height.max():.0f})")
            skin = skin[here]
            if len(leaving) > 1:  # it does not run back up the limb
                above = places.height(leaving, mark) > low - BAND
                leaving = leaving[above] if above.any() else leaving
        before = None
        if "via" in branch:
            before = self.through(leaving[0], branch)
            leaving = before[-1:]
        far = cKDTree(leaving).query(skin)[0]
        skin = skin[far < far.min() + 90.0]
        near = cKDTree(skin).query(leaving)[0]
        leaving = leaving[near < near.min() + 60.0]
        ends = [skin[[np.argmin(cKDTree(leaving).query(skin)[0])]], leaving]
        if "length" in branch and "enters" not in branch:  # it may run so far down the limb
            along = places.up["humerus" if leaving[0][2] > places.marks["epicondyles"][2] else "forearm"]
            ends.append(leaving[:1] - branch["length"]["mm"] * along)
        part, corner = volume.window(np.concatenate(ends))
        costs = volume.costs("deep", branch.get("pierces", []), part)
        shape = costs.shape
        inside = lambda i: ((i >= 0) & (i < shape)).all(axis=1)
        index = np.floor((skin - volume.origin) / volume.voxel).astype(int)[:, ::-1] - corner
        goals = np.unique(index[inside(index)], axis=0)
        ways = np.argwhere(np.isfinite(costs))
        # The muscle's own voxels cost little here: a branch that reaches it may run on along its surface.
        tree = cKDTree(volume.centre(ways + corner))
        starts, offs = [], []
        for p in leaving[:: max(1, int(EVERY / 0.5))] if len(leaving) > 1 else leaving:
            d, k = tree.query(p)
            # Where the nerve's line skims a bone, the branch starts beside it, off the bone.
            start = volume.centre(ways[k] + corner) if volume.kind_at(p) == "bone" else p
            starts.append((start, tuple(ways[k]), float(d)))
        goal_points = volume.centre(goals + corner)
        d, k = tree.query(goal_points)
        goals = np.unique(ways[k[d < TOUCH]], axis=0)
        if not len(goals):
            raise SystemExit(f"{branch['id']}: its muscle's surface lies in closed tissue")

        def tried(field, start, end, onward):
            path = volume.centre(np.array(field.traceback(end)) + corner)
            return base.smooth(np.concatenate([[start], path]) if onward else np.concatenate([[start], path[::-1]]), clear=volume)

        wanted = branch.get("length", {}).get("mm")
        if len(starts) == 1:
            start, voxel, off = starts[0]
            field = MCP_Geometric(costs)
            reach, _ = field.find_costs([voxel])
            cost = reach[tuple(goals.T)]
            if wanted is None:
                points = tried(field, start, tuple(goals[np.argmin(cost)]), True)
            else:
                # Of the easiest entries at every few millimetres down the limb, the one that gives the length.
                height = volume.centre(goals + corner) @ places.up["humerus" if start[2] > places.marks["epicondyles"][2] else "forearm"]
                down = start @ places.up["humerus" if start[2] > places.marks["epicondyles"][2] else "forearm"] - height
                rank = np.floor(down / EVERY).astype(int)
                found = []
                for r in np.unique(rank[down > -EVERY]):
                    mine = np.flatnonzero(rank == r)
                    best = mine[np.argmin(cost[mine])]
                    if np.isfinite(cost[best]):
                        found.append(tried(field, start, tuple(goals[best]), True))
                if not found:
                    raise SystemExit(f"{branch['id']}: no entry beyond where it leaves")
                points = min(found, key=lambda p: abs(length_of(p) - wanted))
        else:
            field = MCP_Geometric(costs)
            reach, _ = field.find_costs([tuple(g) for g in goals])
            cost = np.array([reach[v] for _, v, _ in starts])
            if wanted is None:
                start, voxel, off = starts[int(np.argmin(cost))]
                points = tried(field, start, voxel, False)
            else:
                found = [(tried(field, p, v, False), o) for (p, v, o), c in zip(starts, cost) if np.isfinite(c)]
                points, off = min(found, key=lambda f: abs(length_of(f[0]) - wanted))
        if before is not None:
            points = base.smooth(np.concatenate([before, points[1:]]), clear=volume)
        reached = length_of(points)
        # On into the muscle, towards the middle of the part it enters.
        round_ = skin[np.linalg.norm(skin - points[-1], axis=1) < 12.0].mean(axis=0) - points[-1]
        deep = np.linalg.norm(round_)
        if deep > 1.0:
            points = np.concatenate([points, [points[-1] + round_ * min(1.0, INTO / deep)]])
        return points, off, reached

    def through(self, start, branch):
        """The way to a place just outside a bone, so far below a mark, on the side away from the body."""
        volume, via = self.volume, branch["via"]
        z = self.places.marks[via["below"]][2] - via["mm"]
        layer = volume.labels[volume.index([start[0], start[1], z])[0]] == volume.names.index(via["round"])
        rows, columns = np.nonzero(layer)
        out = columns.min()
        beside = volume.centre(np.array([volume.index([start[0], start[1], z])[0], int(rows[columns == out].mean()), out])) - [3.0, 0.0, 0.0]
        part, corner = volume.window([start, beside])
        costs = volume.costs("deep", [], part)
        (a, _), (b, off) = (volume.nearest(p, np.isfinite(costs), corner) for p in (start, beside))
        field = MCP_Geometric(costs)
        field.find_costs([a], [b])
        print(f"   {branch['id']}: round the {via['round']} at {beside.round(1)}, {volume.label_at(beside)}, moved {off:.1f} mm")
        return np.concatenate([[start], volume.centre(np.array(field.traceback(b)) + corner)])


def main():
    directory, out = [a for a in sys.argv[1:] if not a.startswith("--")]
    with open(os.path.join(base.ROOT, SPEC), "rb") as fh:
        spec = tomllib.load(fh)
    arm = Arm(directory, spec["pieces"])
    supply = tomllib.load(open(os.path.join(base.NERVES, "muscle-supply.toml"), "rb"))
    text_of = {s: p for p in supply["passage"] for each in p["supply"] for s in each["surfaces"]}
    branches = []
    for branch in spec["branch"]:
        points, off, drawn = arm.lay(branch)
        arm.places.built[branch["id"]] = points
        fine, _ = finely(points)
        kinds = [arm.volume.kind_at(p) for p in fine]
        share = {k: round(kinds.count(k) / len(kinds), 2) for k in sorted(set(kinds))}
        page = text_of[branch["into"]]["page"]
        said = [{"of": "what it supplies", "kind": "described", "source": spec["supply"],
                 "note": f"Page {page}: \u201c{text_of[branch['into']]['text']}\u201d"}]
        for key, called in (("leaves", "where it leaves"), ("via", "course"), ("enters", "where it enters"), ("length", "length")):
            if key in branch:
                place = branch[key]
                note = place["note"][0].upper() + place["note"][1:]
                said.append({"of": called, "kind": place["kind"], "source": place["source"], "note": note + "."})
        if "leaves" not in branch or "enters" not in branch and "length" not in branch:
            free = " and ".join(w for k, w in (("leaves", "leaves its nerve"), ("enters", "enters the muscle")) if k not in branch)
            if free:
                said.append({"of": "course", "kind": "judged", "source": "",
                             "note": f"Where it {free} was not found measured: it is drawn where the way is easiest."})
        entry = {"id": branch["id"], "name": branch["name"], "parent": branch["parent"], "into": [branch["into"]], "deep": True}
        if "diameter" in branch:
            entry["diameter_mm"] = branch["diameter"]["mm"]
            said.append({"of": "thickness", "kind": "measured", "source": branch["diameter"]["source"],
                         "note": f"{branch['diameter']['mm']} mm across, on average."})
        entry["provenance"] = said
        entry["runs_in"] = share
        entry["length_mm"] = round(drawn, 1)
        entry["points_mm"] = [[round(float(c), 1) for c in p] for p in points]
        branches.append(entry)
        wanted = branch.get("length", {}).get("mm")
        print(f"{branch['id']:42s} {drawn:5.0f} mm{f' (measured {wanted:.0f})' if wanted else '':15s} {share}  {off:.1f} mm to free tissue  from {points[0].round()} to {points[-1].round()}")
    text = json.dumps({
        "description": "Courses of the nerves' branches into the muscles for the dissection view, atlas frame, mm. No calculation reads them.",
        "generated_by": "tools/meshes/muscle_nerves.py", "spec": SPEC, "courses": spec["supply"], "branches": branches}, indent=1, ensure_ascii=False) + "\n"
    if "--check" in sys.argv:
        with open(out, encoding="utf-8") as fh:
            if fh.read() != text:
                raise SystemExit(f"{out} differs from what the inputs give")
        print("muscles' nerves: the committed file is what the inputs give")
        return
    with open(out, "w", encoding="utf-8") as fh:
        fh.write(text)


if __name__ == "__main__":
    main()
