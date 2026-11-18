#!/usr/bin/env python3
"""Tissue round 13: where the default (atlas) tissue definition binds each muscle, measured
against the attachments' measured positions.

    python3 -I tools/research/tissue13/anchorage_audit.py [models/arm/tissue.json]

Reads the committed tissue definition (the shapes as written, world frame: x anterior,
y superior, z to the right, metres) and the atlas landmarks
(models/atlas/bodyparts3d/landmarks.json, converted to the world frame exactly as
crates/arm_builder/src/atlas.rs does). For every bound vertex set (origin, insertion, held) it
prints the vertex count, the area (a third of every triangle meeting a vertex, as the solver
counts it) and where it lies along its bone's axis from the landmark the measured footprints
are given from. Nothing is fitted; the report (docs/plans/accurate-arm-baseline/reports/
tissue-round13-anchorage.md, section 2) sets these numbers against the sources.

Axes, as the builder's: the humerus from the middle of the epicondyles toward the head's centre;
the ulna from the olecranon tip toward the ulnar styloid tip; the radius (added here) from the
radius's most proximal point toward the radial styloid tip.
"""
import json
import math
import os
import sys

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "..")


def world(p):
    # crates/arm_builder/src/atlas.rs: to_world_axes() = [[0,-1,0],[0,0,1],[-1,0,0]]
    return (-p[1], p[2], -p[0])


def sub(a, b):
    return tuple(x - y for x, y in zip(a, b))


def dot(a, b):
    return sum(x * y for x, y in zip(a, b))


def unit(a):
    n = math.sqrt(dot(a, a))
    return tuple(x / n for x in a)


def cross(a, b):
    return (a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0])


def vertex_areas(surface):
    v = surface["vertices"]
    areas = [0.0] * len(v)
    for t in surface["triangles"]:
        a, b, c = (v[i] for i in t)
        third = math.sqrt(dot(*(cross(sub(b, a), sub(c, a)),) * 2)) / 6.0
        for i in t:
            areas[i] += third
    return areas


def main():
    path = sys.argv[1] if len(sys.argv) > 1 else os.path.join(ROOT, "models/arm/tissue.json")
    tissue = json.load(open(path))
    marks = {}
    for entry in json.load(open(os.path.join(ROOT, "models/atlas/bodyparts3d/landmarks.json")))[
        "landmarks"
    ]:
        marks[(entry["bone"], entry["landmark"])] = world(entry["release4_mesh_m"])
    epic = tuple(
        0.5 * (a + b)
        for a, b in zip(marks[("humerus", "lateral_epicondyle")], marks[("humerus", "medial_epicondyle")])
    )
    axes = {
        "humerus": (epic, unit(sub(marks[("humerus", "humeral_head_centre")], epic)), "epicondyles' middle"),
        "ulna": (
            marks[("ulna", "olecranon_tip")],
            unit(sub(marks[("ulna", "ulnar_styloid_tip")], marks[("ulna", "olecranon_tip")])),
            "olecranon tip",
        ),
        "radius": (
            marks[("radius", "most_proximal_point")],
            unit(sub(marks[("radius", "radial_styloid_tip")], marks[("radius", "most_proximal_point")])),
            "radius's proximal end",
        ),
    }
    radius_length = dot(
        sub(marks[("radius", "radial_styloid_tip")], marks[("radius", "most_proximal_point")]),
        axes["radius"][1],
    )
    head = dot(sub(marks[("humerus", "humeral_head_centre")], epic), axes["humerus"][1])
    lateral = dot(sub(marks[("humerus", "lateral_epicondyle")], epic), axes["humerus"][1])
    print(f"radius length along its axis {radius_length * 1e3:.1f} mm; humeral head centre "
          f"{head * 1e3:.1f} mm above the epicondyles' middle; lateral epicondyle {lateral * 1e3:+.1f} mm")
    print("| muscle | end | on | vertices | area cm² | along the axis from | min mm | max mm | "
          "area-weighted mean mm |")
    print("|---|---|---|---|---|---|---|---|---|")
    for muscle in tissue["muscles"]:
        surface = muscle["surface"]
        areas = vertex_areas(surface)
        ends = [("origin", muscle["origin"]), ("insertion", muscle["insertion"])]
        ends += [("held", h) for h in muscle.get("held", [])]
        for label, end in ends:
            on = end["on"]
            bone = on["bone"]["bone"] if "bone" in on else "muscle " + on["muscle"]["muscle"]
            vs = end["vertices"]
            area = sum(areas[i] for i in vs)
            row = f"| {muscle['name']} | {label} | {bone} | {len(vs)} | {area * 1e4:.2f} |"
            if bone in axes:
                origin, axis, name = axes[bone]
                along = [dot(sub(surface["vertices"][i], origin), axis) * 1e3 for i in vs]
                mean = sum(a * areas[i] for a, i in zip(along, vs)) / area
                row += f" {name} | {min(along):.1f} | {max(along):.1f} | {mean:.1f} |"
            else:
                row += " — | | | |"
            print(row)


if __name__ == "__main__":
    main()
