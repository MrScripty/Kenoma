#!/usr/bin/env python3
"""Lays the ligaments of the collar bone's inner end between the atlas's bones, for the dissection view.

Reads models/arm/ligaments/collarbone-spec.toml (sizes, and who measured them) and the bones, and writes
models/arm/ligaments/collarbone-ligaments.json: each body's surface in the atlas's frame (mm).

    .tools/seg-env/bin/python3 -I tools/meshes/collarbone_ligaments.py models/arm/ligaments/collarbone-ligaments.json

`--check` compares with the committed file instead of writing it. Needs numpy, scipy and scikit-image.
"""
import importlib.util
import json
import os
import sys
import tomllib

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
SPEC = "models/arm/ligaments/collarbone-spec.toml"


def load(name):
    spec = importlib.util.spec_from_file_location(name, os.path.join(HERE, name + ".py"))
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


wrist = load("wrist_ligaments")
lay = wrist.lay
unit = lay.unit
WANTED = {"FJ3362": "clavicle", "FJ3290": "breastbone", "FJ3334": "rib", "FJ3333": "cartilage"}


def main():
    arguments = [a for a in sys.argv[1:] if not a.startswith("--")]
    out, = arguments
    with open(os.path.join(HERE, "../..", SPEC), "rb") as fh:
        spec = tomllib.load(fh)
    bones = {}
    for e in lay.base.read_json(lay.base.ATLAS, "manifest.json")["elements"]:
        if e["file_id"] in WANTED and e["release"] == "release4.0_isa_obj99":
            bones[WANTED[e["file_id"]]] = lay.Bone(*lay.nerves.mesh(os.path.join(lay.base.ATLAS, e["path"])))
    clavicle, breastbone, cartilage = bones["clavicle"], bones["breastbone"], bones["cartilage"]
    everything = list(bones.values())
    strands = np.linspace(0, 1, lay.STRANDS)

    # The joint: where the collar bone's end faces the breastbone.
    off, k = breastbone.tree.query(clavicle.points)
    face = (off < 2.0) & (np.einsum("ij,ij->i", clavicle.out, breastbone.out[k]) < -0.3)
    middle, way = clavicle.points[face].mean(axis=0), unit(clavicle.out[face].mean(axis=0))
    edge = clavicle.points[face]
    height, _ = breastbone.height(clavicle.points[face])
    print(f"joint: middle {middle.round(1)}, facing {way.round(2)}; the collar bone lies {-np.median(height):.1f} mm in the breastbone (median), up to {-height.min():.1f}")

    laid, sizes = {}, {}
    for name, front in (("anterior", -1.0), ("posterior", 1.0)):
        s = spec[name]
        # Down the front (or the back) of the end of the collar bone, as far beside the joint's edge as the attachment runs.
        top, low = edge[:, 2].max(), edge[:, 2].min() + 3.0
        onto = s["clavicle_area"] / (top - low), s["breastbone_area"] / (top - low)
        starts = []
        for z in np.linspace(top, low, lay.STRANDS):
            ring = clavicle.points[(np.abs(clavicle.points[:, 2] - z) < 0.8) & (clavicle.out[:, 1] * front > 0.3) & (clavicle.out[:, 0] < 0.3)]
            inner = ring[:, 0].max() - onto[0]
            starts.append(ring[np.argmin(np.abs(ring[:, 0] - inner) - 0.2 * ring[:, 1] * front)])
        starts = lay.even(clavicle, starts)
        # Straight across onto the breastbone's own front (or back), as far past the joint.
        faced = breastbone.points[breastbone.out[:, 1] * front > 0.15]
        rim = np.array([faced[np.abs(faced[:, 2] - z) < 1.5][:, 0].min() if (np.abs(faced[:, 2] - z) < 1.5).any() else np.nan for z in starts[:, 2]])
        rim = np.where(np.isfinite(rim), rim, np.nanmax(rim))
        run = np.maximum(rim + onto[1] - starts[:, 0], onto[0] + onto[1])
        aim = starts + run[:, None] * np.array([1.0, 0.0, -s["down"]])
        ends = faced[np.argmin(np.linalg.norm((faced[:, None] - aim)[..., [0, 2]], axis=-1), axis=0)]
        grid = wrist.taut(starts, lay.even(breastbone, ends), everything, np.array([0.0, front, 0.0]), 0.5 * s["thickness_mm"] + 0.1)
        laid[name] = grid, lay.profile([s["thickness_mm"]] * 3)
        sizes[name] = [{"of": "attachments", "kind": "measured", "source": s["area_source"], "note":
                        f"{s['clavicle_area']} mm\u00b2 on the collar bone and {s['breastbone_area']} on the breastbone, 11 fresh joints of 4 men and 7 women. So it runs {onto[0]:.1f} and {onto[1]:.1f} mm onto them."}]

    s = spec["interclavicular"]
    end = clavicle.points[clavicle.points[:, 0] > clavicle.points[:, 0].max() - 5.0]
    crest = end[np.argmax(end[:, 2] + 0.3 * end[:, 1])]
    starts = clavicle.nearest(crest + (strands[:, None] - 0.5) * s["width_mm"] * np.array([0, 1.0, 0]), [0.2, 0, 1], 0.3)
    notch = breastbone.points[np.abs(breastbone.points[:, 0]) < 1.0]
    rim = notch[np.argmax(notch[:, 2])]
    ends = breastbone.nearest(rim + (strands[:, None] - 0.5) * s["width_mm"] * np.array([0, 1.0, 0]), [0, 0, 1], 0.2)
    laid["interclavicular"] = lay.lay(starts, ends, everything, 0.5 * s["thickness_mm"] + 0.1), lay.profile([s["thickness_mm"]] * 3)

    s = spec["costoclavicular"]
    beside = edge[:, 0].min() - 1.0
    under = []
    for x in beside - strands * s["width_mm"]:
        ring = clavicle.points[(np.abs(clavicle.points[:, 0] - x) < 0.8) & (clavicle.out[:, 2] < -0.5)]
        under.append(ring[np.argmin(np.abs(ring[:, 1] - np.median(ring[:, 1])))])
    starts = lay.even(clavicle, under)
    inner = cartilage.points[cartilage.out[:, 2] > 0.4][:, 0].max() - 1.5
    seat = np.stack([inner - strands * s["width_mm"], starts[:, 1] - 3.0, starts[:, 2] - 8.0], axis=1)
    ends = lay.even(cartilage, cartilage.nearest(seat, [0, 0, 1], 0.3))
    laid["costoclavicular"] = lay.lay(starts, ends, everything, 0.4), lay.profile([s["thickness_mm"]] * 3)

    bodies = []
    for name, (grid, thickness) in laid.items():
        s = spec[name]
        vertices, faces = lay.thicken(grid, thickness)
        for _ in range(3):  # what its thickness pushed into a bone comes back out to the bone's face
            for bone in everything:
                height, out_way = bone.height(vertices)
                sunk = height < -0.3
                vertices = vertices.copy()
                vertices[sunk] -= out_way[sunk] * (height[sunk] + 0.3)[:, None]
        depth = min(float(b.height(vertices)[0].min()) for b in everything)
        long = lay.lengths(grid)
        wide = np.linalg.norm(grid[0, 0] - grid[0, -1]), np.linalg.norm(grid[-1, 0] - grid[-1, -1])
        print(f"{name:16s} {lay.volume(vertices, faces) / 1000:5.2f} cm3, strands {long[0]:.1f} to {long[-1]:.1f} mm, {wide[0]:.1f} and {wide[1]:.1f} mm wide, {-depth:.1f} mm in bone at most")
        said = [{"of": "attachments", "kind": "described", "source": "gray1918", "note": f"Page {s['page']}: \u201c{s['text']}\u201d"},
                {"of": "size", "kind": "measured", "source": s["source"], "note": s["note"] + "."}]
        said += sizes.get(name, [])
        if "other_source" in s:
            said.append({"of": "size, another study", "kind": "measured", "source": s["other_source"], "note": s["other_note"] + "."})
        if "length_note" in s:
            said.append({"of": "length, a check", "kind": "measured", "source": s["source"], "note": f"{s['length_note']}. Here {long[0]:.0f} and {long[-1]:.0f} mm, not used to draw it."})
        said.append({"of": "shape", "kind": "judged", "source": "", "note": s["chosen"]})
        bodies.append({"id": f"{name}_sternoclavicular" if "terior" in name else name, "name": s["name"], "bones": ["clavicle", "thorax"],
                       "provenance": said, **lay.write(vertices, faces), "along": lay.shares(vertices)})

    # The disc: a round plate between the two bones' faces, bent as they are.
    s = spec["disc"]
    side = unit(np.cross(way, [0.0, 0.0, 1.0]))
    up = np.cross(side, way)
    other = breastbone.points[(breastbone.tree.query(clavicle.points[face])[1])]
    seat = np.concatenate([edge, other]) - middle
    a = np.stack([seat @ side, seat @ up], axis=1)
    terms = lambda q: np.stack([np.ones(len(q)), q[:, 0], q[:, 1], q[:, 0] ** 2, q[:, 0] * q[:, 1], q[:, 1] ** 2], axis=1)
    bend = np.linalg.lstsq(terms(a), seat @ way, rcond=None)[0]
    at = a.mean(axis=0)
    rings, spokes, radius, half = 12, 48, 0.5 * s["diameter_mm"], 0.5 * s["thickness_mm"]
    turn = np.arange(spokes) * 2 * np.pi / spokes
    # From the middle of one face out, round the edge, and back to the middle of the other.
    across = np.concatenate([np.linspace(0.0, radius - half, rings)[1:], radius - half + half * np.sin(np.linspace(0, np.pi, 13))[1:-1], np.linspace(radius - half, 0.0, rings)[:-1]])
    high = np.concatenate([np.full(rings - 1, half), half * np.cos(np.linspace(0, np.pi, 13))[1:-1], np.full(rings - 1, -half)])
    q = at + np.stack([np.outer(across, np.cos(turn)), np.outer(across, np.sin(turn))], axis=-1)
    level = (terms(q.reshape(-1, 2)) @ bend).reshape(len(across), spokes) + high[:, None]
    body = middle + q[..., :1] * side + q[..., 1:] * up + level[..., None] * way
    poles = [middle + at[0] * side + at[1] * up + ((terms(at[None]) @ bend)[0] + h) * way for h in (half, -half)]
    vertices = np.concatenate([body.reshape(-1, 3), poles])
    n, faces = len(across), []
    for i in range(n - 1):
        for j in range(spokes):
            p, r = i * spokes + j, i * spokes + (j + 1) % spokes
            faces += [[p, p + spokes, r + spokes], [p, r + spokes, r]]
    for j in range(spokes):
        faces += [[n * spokes, j, (j + 1) % spokes], [n * spokes + 1, (n - 1) * spokes + (j + 1) % spokes, (n - 1) * spokes + j]]
    vertices, faces = lay.outward(vertices, np.array(faces))
    print(f"disc             {lay.volume(vertices, faces) / 1000:5.2f} cm3")
    bodies.append({"id": "sternoclavicular_disc", "name": s["name"], "kind": "cartilage", "bones": ["clavicle", "clavicle"], "provenance": [
        {"of": "attachments", "kind": "described", "source": "gray1918", "note": f"Page {s['page']}: \u201c{s['text']}\u201d"},
        {"of": "size", "kind": "measured", "source": s["source"], "note": s["note"] + "."},
        {"of": "shape, another study", "kind": "measured", "source": s["other_source"], "note": s["other_note"] + "."},
        {"of": "shape and place", "kind": "judged", "source": "", "note": s["chosen"]}], **lay.write(vertices, faces), "along": []})

    text = json.dumps({"generated_by": "tools/meshes/collarbone_ligaments.py", "spec": SPEC, "frame": "the atlas's, mm: x to the subject's left, y back, z up", "bodies": bodies},
                      ensure_ascii=False, separators=(",", ":")) + "\n"
    if "--check" in sys.argv:
        with open(out, encoding="utf-8") as fh:
            if fh.read() != text:
                raise SystemExit(f"{out} differs from what the inputs give")
        print("collar bone's ligaments: the committed file is what the inputs give")
    else:
        with open(out, "w", encoding="utf-8") as fh:
            fh.write(text)


if __name__ == "__main__":
    main()
