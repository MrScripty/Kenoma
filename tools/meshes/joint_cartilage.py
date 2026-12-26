#!/usr/bin/env python3
"""Lays the cartilage of the shoulder, the wrist and the hand on the bones, for the dissection view.

Reads models/arm/ligaments/cartilage-spec.toml (thicknesses and who measured them), the bones where the model has them,
and the model's joints (models/arm/arm.json), and writes models/arm/ligaments/joint-cartilage.json: each layer's surface
in the atlas's frame (mm).

    .tools/seg-env/bin/python3 -I tools/meshes/joint_cartilage.py models/arm/ligaments/joint-cartilage.json

`--check` compares with the committed file instead of writing it. Needs numpy, scipy and scikit-image.

A layer covers what the neighbouring bone's face looks at. Where the joint moves, that face is turned through the model's
range and the layer covers all it passes over. The layer stands on the bone at its measured thickness; where the drawn
bones leave less room, its outer face stops halfway to the neighbour and its inner face goes that much into the bone.
"""
import importlib.util
import json
import os
import sys
import tomllib

import numpy as np
from scipy.sparse import coo_matrix, diags
from scipy.spatial import cKDTree

HERE = os.path.dirname(os.path.abspath(__file__))
SPEC = "models/arm/ligaments/cartilage-spec.toml"


def load(name):
    spec = importlib.util.spec_from_file_location(name, os.path.join(HERE, name + ".py"))
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


wrist = load("wrist_ligaments")
lay, unit = wrist.lay, wrist.unit
FLIP = np.array([[0.0, -1.0, 0.0], [0.0, 0.0, 1.0], [-1.0, 0.0, 0.0]])  # atlas to world axes
FINGERS = ["thumb", "index", "middle", "ring", "little"]
ORDER = ["first", "second", "third", "fourth", "fifth"]


class Surface:
    """A bone's surface cut into small triangles, with a smooth way out at each corner."""

    def __init__(self, vertices, faces, size):
        merged, back = np.unique(np.round(vertices, 3), axis=0, return_inverse=True)
        faces = back.reshape(-1)[faces]
        faces = faces[(faces[:, 0] != faces[:, 1]) & (faces[:, 1] != faces[:, 2]) & (faces[:, 2] != faces[:, 0])]
        a, b, c = (merged[faces[:, k]] for k in range(3))
        if np.einsum("ij,ij->", a, np.cross(b, c)) < 0:
            faces = faces[:, ::-1]
        for _ in range(8):  # halve the long edges
            edges = np.sort(np.concatenate([faces[:, [0, 1]], faces[:, [1, 2]], faces[:, [2, 0]]]), axis=1)
            sides, which = np.unique(edges, axis=0, return_inverse=True)
            which = which.reshape(3, -1).T
            long = np.linalg.norm(merged[sides[:, 0]] - merged[sides[:, 1]], axis=1) > size
            if not long.any():
                break
            new = np.full(len(sides), -1)
            new[long] = len(merged) + np.arange(long.sum())
            merged = np.concatenate([merged, 0.5 * (merged[sides[long, 0]] + merged[sides[long, 1]])])
            out = []
            for face, side in zip(faces, new[which]):
                cut = [k for k in range(3) if side[k] >= 0]
                if len(cut) == 0:
                    out.append(face)
                elif len(cut) == 1:
                    k = cut[0]
                    p, q, r = face[k], face[(k + 1) % 3], face[(k + 2) % 3]
                    out += [[p, side[k], r], [side[k], q, r]]
                elif len(cut) == 2:
                    k = next(j for j in range(3) if side[j] < 0)  # the whole side
                    p, q, r = face[k], face[(k + 1) % 3], face[(k + 2) % 3]
                    m, n = side[(k + 1) % 3], side[(k + 2) % 3]
                    out += [[p, q, m], [p, m, n], [n, m, r]]
                else:
                    p, q, r = face
                    l, m, n = side
                    out += [[p, l, n], [l, q, m], [n, m, r], [l, m, n]]
            faces = np.array(out)
        self.points, self.faces = merged, faces
        a, b, c = (merged[faces[:, k]] for k in range(3))
        normal = np.cross(b - a, c - a)
        out = np.zeros_like(merged)
        for k in range(3):
            np.add.at(out, faces[:, k], normal)
        edges = np.concatenate([faces[:, [0, 1]], faces[:, [1, 2]], faces[:, [2, 0]]])
        n = len(merged)
        links = coo_matrix((np.ones(2 * len(edges)), (np.r_[edges[:, 0], edges[:, 1]], np.r_[edges[:, 1], edges[:, 0]])), (n, n)).tocsr()
        links.data[:] = 1.0
        count = np.maximum(np.asarray(links.sum(axis=1)).ravel(), 1)
        self.mean = diags(1.0 / count) @ links
        # Even over a distance and not over a count of corners, for the atlas's corners lie much closer in some places;
        # `out` is still as long as the area round each corner.
        sharp = unit(out + 1e-12)
        near = cKDTree(merged).sparse_distance_matrix(cKDTree(merged), 2.0 * size, output_type="coo_matrix")
        same = np.einsum("ij,ij->i", sharp[near.row], sharp[near.col]) > 0.2  # not the other side of a thin edge
        share = (1.0 - near.data / (2.0 * size)) * same
        round_it = coo_matrix((share, (near.row, near.col)), (n, n)).tocsr()
        self.out = unit(round_it @ out + 1e-9 * sharp)

    def even(self, values, times):
        for _ in range(times):
            values = 0.5 * values + 0.5 * (self.mean @ values)
        return values


def cut(faces, level, fields):
    """The part of a surface where `level` is above nothing: its triangles, the fields at its corners, and which corners
    lie on the cut."""
    inside = level > 0
    new, made, kept = {}, [], []

    def crossing(a, b):
        key = (min(a, b), max(a, b))
        if key not in new:
            new[key] = len(level) + len(made)
            share = float(np.clip(level[key[0]] / (level[key[0]] - level[key[1]]), 0.02, 0.98))
            made.append((*key, share))
        return new[key]

    count = inside[faces].sum(axis=1)
    kept.extend(faces[count == 3].tolist())
    for face in faces[(count == 1) | (count == 2)].tolist():
        lone = next(k for k in range(3) if inside[face[k]] == (inside[face].sum() == 1))
        p, q, r = face[lone], face[(lone + 1) % 3], face[(lone + 2) % 3]
        m, n = crossing(p, q), crossing(p, r)
        kept += [[p, m, n]] if inside[p] else [[m, q, r], [m, r, n]]
    a, b, share = (np.array(c) for c in zip(*made))
    whole = []
    for field in fields:
        t = share if field.ndim == 1 else share[:, None]
        whole.append(np.concatenate([field, field[a] * (1 - t) + field[b] * t]))
    used, small = np.unique(np.array(kept), return_inverse=True)
    return small.reshape(-1, 3), [w[used] for w in whole], used >= len(level)


def turn(axis, angle, at):
    """The move that turns about an axis through a place, as (matrix, shift)."""
    x, y, z = unit(np.asarray(axis, float))
    k = np.array([[0, -z, y], [z, 0, -x], [-y, x, 0]])
    m = np.eye(3) + np.sin(angle) * k + (1 - np.cos(angle)) * k @ k
    return m, at - m @ at


def after(first, second):
    """The move that does `first` and then `second`."""
    return second[0] @ first[0], second[0] @ first[1] + second[1]


def back(move):
    return move[0].T, -move[0].T @ move[1]


STILL = (np.eye(3), np.zeros(3))


class Joints:
    """How a bone can lie against its neighbour, from the model's joints."""

    def __init__(self):
        arm = lay.base.read_json(HERE, "../../models/arm/arm.json")
        self.bodies = {b["name"]: b for b in arm["bodies"] + arm["hand"]["bodies"]}
        self.carpus = arm["carpus"]

    @staticmethod
    def world(v, scale=1.0):
        return scale * FLIP.T @ np.array(v, float)

    def sweep(self, name, steps=7):
        """The moves of a body about its own joint over the model's range, one joint angle at a time and at its corners."""
        body = self.bodies[name]
        at = self.world(body["joint_centre"], 1000.0)
        joints = body["joints"]
        spans = [np.linspace(j["range"][0], j["range"][1], steps if k == 0 else 3) - j["reference_angle"] for k, j in enumerate(joints)]
        moves = []
        for angles in np.array(np.meshgrid(*spans, indexing="ij")).reshape(len(spans), -1).T:
            move = STILL
            for j, angle in reversed(list(zip(joints, angles))):
                move = after(move, turn(self.world(j["axis"]), angle, at))
            moves.append(move)
        return moves

    def thumb(self):
        """The thumb's metacarpal on the trapezium: each of its three angles to both ends."""
        moves = [STILL]
        chain = [self.bodies[n] for n in ("thumb_cmc", "thumb_cmc_abducted")]  # its spin hardly moves the face
        for a in np.linspace(*chain[0]["joints"][0]["range"], 5):
            for b in np.linspace(*chain[1]["joints"][0]["range"], 5):
                move = STILL
                for body, angle in ((chain[1], b), (chain[0], a)):
                    j = body["joints"][0]
                    move = after(move, turn(self.world(j["axis"]), angle - j["reference_angle"], self.world(body["joint_centre"], 1000.0)))
                moves.append(move)
        return moves

    def wrist(self):
        """The first row on the radius, and the hand on the first row."""
        c, row, hand = self.carpus, [], []
        flex, tilt = self.world(c["flexion_axis"]), self.world(c["deviation_axis"])
        upper, lower = self.world(c["radiocarpal_centre"], 1000.0), self.world(c["midcarpal_centre"], 1000.0)
        k = c["coupling"]
        for fe, rud in ((0, 0), (-75, 0), (-40, 0), (40, 0), (80, 0), (0, -20), (0, 35)):
            fe, rud = np.radians(fe), np.radians(rud)
            a, b = k["fe_per_fe"] * fe + k["fe_per_rud"] * rud, k["rud_per_fe"] * fe + k["rud_per_rud"] * rud
            row.append(after(turn(tilt, b, upper), turn(flex, a, upper)))
            hand.append(after(turn(tilt, rud - b, lower), turn(flex, fe - a, lower)))
        return row, hand


def seen(bone, other, moves, extent, patch=None):
    """For each point of a bone, how far off the neighbour's face is that it looks at, at the nearest of some poses; and
    how far off it is in the first pose. `patch`: which points of the neighbour count."""
    points, out = (other.points, other.out) if patch is None else (other.points[patch], other.out[patch])
    tree = cKDTree(points)
    least, first = np.full(len(bone.points), np.inf), None
    limit = np.cos(np.radians(extent["opposed_deg"]))
    for move in moves:
        # The neighbour moves by `move`: look from the neighbour instead.
        m, s = back(move)
        here, way = bone.points @ m.T + s, bone.out @ m.T
        off, k = tree.query(here, k=6)
        faces = np.einsum("ij,ikj->ik", way, out[k]) < limit
        ahead = np.einsum("ij,ikj->ik", way, points[k] - here[:, None])  # negative where the bones overlap
        far = np.where(faces, off, np.inf).min(axis=1)
        if first is None:
            signed = np.where(faces, np.sign(ahead) * off, np.inf)
            first = np.take_along_axis(signed, np.where(faces, off, np.inf).argmin(axis=1)[:, None], axis=1)[:, 0]
        far = np.where((ahead.max(axis=1) < -2.5), np.inf, far)  # behind it, not in front
        least = np.minimum(least, far)
    return least, first


def main():
    arguments = [a for a in sys.argv[1:] if not a.startswith("--")]
    out, = arguments
    with open(os.path.join(HERE, "../..", SPEC), "rb") as fh:
        spec = tomllib.load(fh)
    atlas, joints, extent = wrist.Seated(), Joints(), spec["extent"]
    built, bodies, short = {}, [], {}

    def surface(name):
        if name not in built:
            path = os.path.join(HERE, "../../models/arm/bones/ulna.obj") if name == "ulna" else atlas.parts[name]
            vertices, faces = lay.nerves.mesh(path)
            placed = atlas.placed.get(atlas.id(name))
            if placed is not None and name != "ulna":
                vertices = vertices @ (FLIP.T @ np.array(placed["rotation"]) @ FLIP).T + 1000 * FLIP.T @ np.array(placed["translation"])
            built[name] = Surface(vertices, faces, 1.8 if name in ("humerus", "scapula") else 0.9)
        return built[name]

    chosen = lambda of, note: {"of": of, "kind": "judged", "source": "", "note": note}
    measured = lambda of, source, note: {"of": of, "kind": "measured", "source": source, "note": note[0].upper() + note[1:] + "."}

    def layer(key, name, bone_name, body, inside, gap, thickness, said):
        """The layer where `inside` is above nothing."""
        bone = surface(bone_name)
        if not (inside > 0).any() or (inside > 0).all():
            raise SystemExit(f"{name}: no edge to its patch")
        thickness = np.broadcast_to(np.asarray(thickness, float), (len(bone.points),))
        # How much of the layer the joint has room for, without a step where the neighbour ends.
        fits = np.clip(0.5 * np.where(np.isfinite(gap), gap, 99.0), 0.0, thickness)
        fits = np.minimum(fits, bone.even(fits, 12))
        # Cut along the line where `inside` is nothing.
        faces, (points, out, thickness, fits), border = cut(bone.faces, inside, [bone.points, bone.out, thickness, fits])
        out = unit(out)
        rim, _ = cKDTree(points[border]).query(points)
        inward = np.clip(rim / (extent["edge_thicknesses"] * thickness), 0.0, 1.0)
        taper = 1.0 - (1.0 - inward) ** 2
        full = thickness * taper
        above = np.clip(np.minimum(fits, full), np.minimum(spec["fit"]["least_mm"], full), None)
        below = full - above
        top = points + out * np.maximum(above, 0.02)[:, None]
        low = points - out * np.maximum(below, 0.02)[:, None]
        small, used = faces, np.arange(len(points))
        n = len(used)
        edges = np.concatenate([small[:, [0, 1]], small[:, [1, 2]], small[:, [2, 0]]])
        both, count = np.unique(np.sort(edges, axis=1), axis=0, return_counts=True)
        single = {tuple(e) for e in both[count == 1]}
        walls = [w for a, b in edges if (min(a, b), max(a, b)) in single for w in ([b, a, a + n], [b, a + n, b + n])]
        solid = np.concatenate([small, small[:, ::-1] + n, np.array(walls)])
        vertices = np.concatenate([top, low])
        a, b, c = (top[faces[:, k]] for k in range(3))
        weight = np.linalg.norm(np.cross(b - a, c - a), axis=1) / 2  # of the outer face, which others measured
        area = weight.sum()
        at = lambda v: float((v[faces].mean(axis=1) * weight).sum() / area)
        thick, sunk = at(full), at(below)
        core = weight * (taper[faces].min(axis=1) > 0.98)
        inner = float((full[faces].mean(axis=1) * core).sum() / max(core.sum(), 1e-9))
        if sunk > 0.05:
            said.append(chosen("place", f"{spec['fit']['chosen']} Here {sunk:.2f} mm of {thick:.2f} on average."))
        laid = lambda v, f: np.linalg.norm(np.cross(v[f[:, 1]] - v[f[:, 0]], v[f[:, 2]] - v[f[:, 0]]), axis=1).sum()
        share = laid(points, faces) / laid(bone.points, bone.faces)
        covers = f" It covers {100 * share:.0f} % of the bone." if key in ("scaphoid", "lunate", "triquetral", "pisiform", "trapezium", "trapezoid", "capitate", "hamate") else ""
        said.append({"of": "size", "kind": "derived", "source": "", "note": f"Its outer face is drawn {area:.0f} mm\u00b2 large, the layer {inner:.2f} mm thick away from its edge.{covers}"})
        said.append(chosen("extent", extent["chosen"]))
        said.extend({"of": "size, of many" if a.get("fitted") else "size, a check", "kind": "measured", "source": a["source"], "note": a["note"]} for a in spec["area"] if key in a["of"])
        print(f"{name:64s} {area:6.0f} mm2, {inner:.2f} mm thick away from its edge, {sunk:.2f} of {thick:.2f} set into the bone; {100 * share:.0f} % of the bone; {n} points; {lay.volume(vertices, solid):7.1f} mm3")
        short[key] = sunk
        bodies.append({"id": f"cartilage_{key}", "name": name, "kind": "cartilage", "seated": True, "bones": [body, body],
                       "provenance": said, **lay.write(vertices, solid), "along": []})

    def within(bone_name, near, limit):
        """Above nothing where `near` is within `limit`, evened out over the surface."""
        return surface(bone_name).even((near < limit).astype(float), extent["even"]) - 0.5

    # ------------------------------------------------------------- the shoulder
    s = spec["shoulder"]
    with open(os.path.join(HERE, "../../models/arm/ligaments/shoulder-spec.toml"), "rb") as fh:
        head = tomllib.load(fh)["head"]
    shoulder = lay.Shoulder()
    axis, _, _ = shoulder.head_frame(head)
    humerus, scapula = surface("humerus"), surface("scapula")
    said = lambda: [measured("thickness", s["source"], s["note"]), measured("thickness, a check", s["check_source"], s["check"])]
    fifths = np.linspace(0.1, 0.9, 5)
    reach = lambda b, o: seen(b, o, [STILL], {**extent, "opposed_deg": 95.0})[1]
    away = humerus.points - shoulder.head
    tilt = np.degrees(np.arccos(np.clip(unit(away) @ axis, -1, 1)))
    outward = np.einsum("ij,ij->i", humerus.out, unit(away)) > 0.3  # and not a sheet inside the bone
    on_head = np.where((np.linalg.norm(away, axis=1) < 32) & outward, head["edge_deg"] - tilt, -90.0)
    high = away @ unit(shoulder.up - (shoulder.up @ axis) * axis)
    span = high[on_head > 0]
    thick = s["head_share"] * np.interp((span.max() - high) / np.ptp(span), fifths, s["head"])
    layer("humeral_head", "Cartilage of the head of the humerus", "humerus", "humerus", on_head, reach(humerus, scapula), thick, said())
    middle, face, twelve, three = shoulder.socket()
    rel = scapula.points - middle
    rim = shoulder.rim(np.arange(72) / 6.0) - middle
    hour = lambda p: np.degrees(np.arctan2(p @ three, p @ twelve)) % 360
    edge = np.interp(hour(rel), hour(rim)[np.argsort(hour(rim))], np.hypot(rim @ three, rim @ twelve)[np.argsort(hour(rim))], period=360.0)
    # Within the rim, near its plane and facing the head: the least of the three.
    on_socket = np.minimum(edge - 0.5 - np.hypot(rel @ three, rel @ twelve), np.minimum(6.0 - np.abs(rel @ face), 12.0 * (scapula.out @ face - 0.4)))
    on_socket = scapula.even(np.clip(on_socket, -3.0, 3.0), 2)
    span = (rel @ twelve)[on_socket > 0]
    thick = s["socket_share"] * np.interp((span.max() - rel @ twelve) / np.ptp(span), fifths, s["socket"])
    layer("glenoid", "Cartilage of the shoulder's socket (glenoid)", "scapula", "scapula", on_socket, reach(scapula, humerus), thick, said())

    # ---------------------------------------------------------------- the wrist
    row, hand = joints.wrist()
    turned = joints.sweep("radius", 7)
    first_row = ["scaphoid", "lunate", "triquetral"]
    second_row = ["trapezium", "trapezoid", "capitate", "hamate"]
    # Bone pairs and how the second moves on the first.
    pairs = [("radius", "scaphoid", row), ("radius", "lunate", row), ("ulna", "radius", turned),
             ("scaphoid", "lunate", [STILL]), ("lunate", "triquetral", [STILL]), ("triquetral", "pisiform", [STILL]),
             ("scaphoid", "capitate", hand), ("lunate", "capitate", hand), ("lunate", "hamate", hand), ("triquetral", "hamate", hand),
             ("scaphoid", "trapezium", hand), ("scaphoid", "trapezoid", hand),
             ("trapezium", "trapezoid", [STILL]), ("trapezoid", "capitate", [STILL]), ("capitate", "hamate", [STILL]),
             ("trapezium", "first metacarpal", joints.thumb()), ("trapezium", "second metacarpal", [STILL]), ("trapezoid", "second metacarpal", [STILL]),
             ("capitate", "second metacarpal", [STILL]), ("capitate", "third metacarpal", [STILL]), ("capitate", "fourth metacarpal", [STILL]),
             ("hamate", "fourth metacarpal", [STILL]), ("hamate", "fifth metacarpal", [STILL]),
             ("second metacarpal", "third metacarpal", [STILL]), ("third metacarpal", "fourth metacarpal", [STILL]), ("fourth metacarpal", "fifth metacarpal", [STILL])]
    middle_of_forearm = surface("radius").points[:, 2].mean()
    touches = {}
    for one, other, moves in pairs:
        a, b = surface(one), surface(other)
        still_a, gap_a = seen(a, b, [STILL], extent)
        still_b, gap_b = seen(b, a, [STILL], extent)
        if {one, other} == {"radius", "ulna"}:  # their upper ends belong to the elbow
            still_a[a.points[:, 2] > middle_of_forearm] = np.inf
            still_b[b.points[:, 2] > middle_of_forearm] = np.inf
        limit = {}
        for n, still in ((one, still_a), (other, still_b)):
            close = still[np.isfinite(still) & (still < 6)]
            limit[n] = np.quantile(close, 0.1) + extent["beyond_mm"] if len(close) else 0.0
        near_a, near_b = still_a, still_b
        if len(moves) > 1:  # each face sweeps over the other
            near_a = np.minimum(still_a, seen(a, b, moves, extent, still_b < limit[other])[0])
            near_b = np.minimum(still_b, seen(b, a, [back(m) for m in moves], extent, still_a < limit[one])[0])
        if {one, other} == {"radius", "ulna"}:
            near_a[a.points[:, 2] > middle_of_forearm] = np.inf
            near_b[b.points[:, 2] > middle_of_forearm] = np.inf
        # Both as shares of the reach, so that several joints make one map.
        touches.setdefault(one, []).append((other, near_a / max(limit[one], 1e-9), gap_a))
        touches.setdefault(other, []).append((one, near_b / max(limit[other], 1e-9), gap_b))

    def all_faces(key, name, bone_name, body, thickness, said):
        parts = touches[bone_name]
        near = np.min([p[1] for p in parts], axis=0)
        gap = np.min([p[2] for p in parts], axis=0)
        if isinstance(thickness, dict):  # each place has its nearest neighbour's
            share = np.array([p[1] for p in parts if p[0] in thickness])
            values = np.array([thickness[p[0]] for p in parts if p[0] in thickness])
            thickness = surface(bone_name).even(values[share.argmin(axis=0)], 4)
        layer(key, name, bone_name, body, within(bone_name, near, 1.0), gap, thickness, said)

    def of_bone(entry):
        return measured("thickness", entry["source"], entry["note"]) if "source" in entry else chosen("thickness", entry["chosen"])

    for bone_name in ("radius", "ulna", *first_row, "pisiform", *second_row, "first metacarpal"):
        entry = spec["bone"][bone_name]
        body = {"radius": "radius", "ulna": "ulna", "pisiform": "pisiform"}.get(bone_name, "proximal_row" if bone_name in first_row else "hand")
        name = {"radius": "Cartilage of the lower end of the radius", "ulna": "Cartilage of the head of the ulna",
                "first metacarpal": "Cartilage of the base of the first metacarpal"}.get(bone_name, f"Cartilage of the {bone_name}")
        key = {"radius": "radius_lower", "ulna": "ulna_head", "first metacarpal": "first_metacarpal_base"}.get(bone_name, bone_name)
        all_faces(key, name, bone_name, body, entry["mm"], [of_bone(entry)])
    for k in range(1, 5):
        all_faces(f"{ORDER[k]}_metacarpal_base", f"Cartilage of the base of the {ORDER[k]} metacarpal", f"{ORDER[k]} metacarpal", "hand",
                  spec["metacarpal_bases"]["mm"], [of_bone(spec["metacarpal_bases"])])

    # -------------------------------------------------------------- the fingers
    f = spec["fingers"]
    for k, digit in enumerate(FINGERS):
        whole = "thumb" if digit == "thumb" else f"{digit} finger"
        chain = [f"{ORDER[k]} metacarpal", f"proximal phalanx of {whole}"] + ([] if digit == "thumb" else [f"middle phalanx of {whole}"]) + [f"distal phalanx of {whole}"]
        moving = [f"{digit}_proximal"] + ([] if digit == "thumb" else [f"{digit}_middle"]) + [f"{digit}_distal"]
        for j, (one, other, body) in enumerate(zip(chain, chain[1:], moving)):
            total = (f["mcp"], f["pip"], f["dip"])[j][k]
            middle_joint = digit != "thumb" and j == 1
            base = f["base_of_middle"] if middle_joint else 0.5 * total
            a, b = surface(one), surface(other)
            still_b, gap_b = seen(b, a, [STILL], extent)
            close = still_b[np.isfinite(still_b) & (still_b < 6)]
            limit = np.quantile(close, 0.1) + extent["beyond_mm"]
            _, gap_a = seen(a, b, [STILL], extent)
            near_a, _ = seen(a, b, joints.sweep(body), extent, still_b < limit)
            both = measured("thickness of both layers", f["source"], f"{total} mm " + f["note"])
            share = measured("thickness", f["base_source"], f["base_note"]) if middle_joint else chosen("share", f["chosen"])
            check = lambda: measured("thickness, a check", f["check_source"], f["check"])
            called = lambda n: n if "metacarpal" in n else n.replace("of ", "of the ")
            joint = ("mcp", "ip" if digit == "thumb" else "pip", "dip")[j]
            layer(f"{digit}_{joint}_head", f"Cartilage of the head of the {called(one)}", one, "hand", within(one, near_a, limit), gap_a, total - base, [both, share, check()])
            layer(f"{digit}_{joint}_base", f"Cartilage of the base of the {called(other)}", other, "hand", within(other, still_b, limit), gap_b, base, [dict(both), dict(share), check()])

    print(f"{len(bodies)} layers; set into the bone by {np.mean([v for k, v in short.items() if '_ip_' in k or 'cp_' in k or 'ip_' in k]):.2f} mm on average in the fingers and {np.mean([v for k, v in short.items() if 'ip_' not in k and 'cp_' not in k]):.2f} elsewhere")
    text = json.dumps({"generated_by": "tools/meshes/joint_cartilage.py", "spec": SPEC, "frame": "the atlas's, mm: x to the subject's left, y back, z up; laid on the bones where the model has them", "bodies": bodies},
                      ensure_ascii=False, separators=(",", ":")) + "\n"
    if "--check" in sys.argv:
        with open(out, encoding="utf-8") as fh:
            if fh.read() != text:
                raise SystemExit(f"{out} differs from what the inputs give")
        print("joint cartilage: the committed file is what the inputs give")
    else:
        with open(out, "w", encoding="utf-8") as fh:
            fh.write(text)


if __name__ == "__main__":
    main()
