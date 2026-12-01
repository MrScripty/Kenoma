"""ST5 step 4: the limb's section under each MULTIS probe site, from the volume model's labels.

    <main>/.tools/seg-env/bin/python -I tools/research/st5/probe_sections.py target/st5/labels.bin

`labels.bin` (and its header `labels.json`) is the labelled volume as `arm_volume --labels` writes it (one byte
per voxel, atlas frame: x to the subject's left, y back, z up, millimetres). Writes
`models/arm/volume/probe-sections.json` and prints a summary.

For each arm site of MULTIS (`neumann2018`; R25b section 2: the central level of each segment, the arm straight,
supine for the front and prone for the back):
- the segment's axis: the upper arm from the humeral head's centre to the epicondyles' midpoint, the forearm from
  the capitellum and trochlea's midpoint to the styloids' midpoint (the atlas's landmarks);
- the central level: halfway along the axis between the humerus's most proximal point and the lateral epicondyle
  (upper arm), and between the radial head's centre and the radial styloid's tip (forearm) (judged: MULTIS
  measured its segments from the acromion and the epicondyle, which the atlas's landmarks do not hold);
- the section square to the axis through that level, sampled from the labels at 0.25 mm (nearest voxel);
- the probe's direction: the front (-y, the atlas's anterior) or the back (+y), projected into the section;
- the core: the convex hull of the humerus, or of the radius, the ulna and the interosseous membrane between them
  (judged: the membrane spans the bones, and the deep muscle inside the hull is held with them);
- 720 rays from the hull's centroid, each with the radii of the core's edge (where the ray leaves the hull), the
  deep fascia (the farthest sample inside the fascia's envelope: muscle, tendon, the filler, the bundles, the
  `deep_fascia` label, bone), the fat's outer face (the farthest sample that is not skin or outside) and the skin's
  outer face.

The probe model (`crates/biomech_arm/tests/soft_tissue_probe.rs`) scales each section's muscle and fat so that
the probe's ray carries each trial's measured thicknesses (judged: the shape is the volume's, the depths the
subject's), and holds the core (bones and membrane; judged rigid) and the muscle where the fascia lies within 3 mm
of bone (the arm's own rule for the forearm's fascia on the ulna, `tissue_fascia::BOUND_REACH`).
"""

import json
import math
import os
import sys

import numpy as np
from scipy.spatial import ConvexHull

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", "..", ".."))
OUT = os.path.join(ROOT, "models", "arm", "volume", "probe-sections.json")
RAYS = 720
STEP = 0.1  # mm along a ray
SAMPLE = 0.25  # mm, the section's raster


def landmarks():
    d = json.load(open(os.path.join(ROOT, "models", "atlas", "bodyparts3d", "landmarks.json")))
    out = {}
    for e in d["landmarks"]:
        out[(e["bone"], e["landmark"])] = np.array(e["release4_mesh_m"]) * 1e3
    return out


def classify(names):
    """Each label's class: core bones per segment, the membrane, inside the fascia, fat, skin, outside."""
    classes = {}
    for index, name in enumerate(names):
        n = name.lower()
        if n in ("outside", "air", "background", "none", ""):
            classes[index] = "outside"
        elif n == "skin":
            classes[index] = "skin"
        elif "subcutaneous" in n or n in ("fat", "skin_fat", "subcutaneous_fat"):
            classes[index] = "fat"
        elif n == "humerus":
            classes[index] = "humerus"
        elif n in ("radius", "ulna"):
            classes[index] = "forearm_bone"
        elif n == "interosseous_membrane":
            classes[index] = "membrane"
        else:
            classes[index] = "inside"
    return classes


def main():
    path = sys.argv[1]
    header = json.load(open(os.path.splitext(path)[0] + ".json"))
    size = header["size"]
    origin = np.array(header["origin_mm"], dtype=float)
    voxel = float(header["voxel_mm"])
    names = header["labels"]
    labels = np.fromfile(path, dtype=np.uint8).reshape(size[2], size[1], size[0])
    classes = classify(names)
    print("labels:", {name: classes[i] for i, name in enumerate(names)})
    marks = landmarks()
    humerus_top = marks[("humerus", "most_proximal_point")]
    head = marks[("humerus", "humeral_head_centre")]
    epicondyles = 0.5 * (marks[("humerus", "medial_epicondyle")] + marks[("humerus", "lateral_epicondyle")])
    lateral = marks[("humerus", "lateral_epicondyle")]
    elbow = 0.5 * (marks[("humerus", "capitellum_centre")] + marks[("humerus", "trochlea_centre")])
    styloids = 0.5 * (marks[("radius", "radial_styloid_tip")] + marks[("ulna", "ulnar_styloid_tip")])
    radial_head = marks[("radius", "radial_head_centre")]
    radial_styloid = marks[("radius", "radial_styloid_tip")]

    def segment(start, end, top, bottom):
        axis = (end - start) / np.linalg.norm(end - start)
        level = 0.5 * (np.dot(top - start, axis) + np.dot(bottom - start, axis))
        return start + axis * level, axis

    segments = {
        "UA": segment(head, epicondyles, humerus_top, lateral) + (("humerus",),),
        "LA": segment(elbow, styloids, radial_head, radial_styloid) + (("forearm_bone", "membrane"),),
    }

    def lookup(points):
        ijk = np.floor((points - origin) / voxel).astype(int)
        inside = np.all((ijk >= 0) & (ijk < np.array(size)), axis=-1)
        out = np.zeros(points.shape[:-1], dtype=np.uint8)
        i, j, k = ijk[inside].T
        out[inside] = labels[k, j, i]
        return out, inside

    sections = {}
    for site in ["UA_A", "UA_P", "LA_A", "LA_P"]:
        point, axis, core_classes = segments[site[:2]]
        # The probe's direction: the front (-y) or the back (+y), in the section.
        want = np.array([0.0, -1.0, 0.0]) if site.endswith("A") else np.array([0.0, 1.0, 0.0])
        z = want - axis * np.dot(want, axis)
        z /= np.linalg.norm(z)
        x = np.cross(axis, z)  # the block's x = y × z with y along the limb (distal)
        # The section's raster.
        span = np.arange(-80.0, 80.0 + 1e-9, SAMPLE)
        u, v = np.meshgrid(span, span, indexing="xy")
        points = point + u[..., None] * x + v[..., None] * z
        found, inside = lookup(points)
        cls = np.vectorize(lambda value: classes.get(int(value), "outside"))(found)
        cls[~inside] = "outside"
        core = np.isin(cls, core_classes)
        if not core.any():
            raise SystemExit(f"{site}: no core in the section")
        hull_points = np.stack([u[core], v[core]], axis=1)
        hull = ConvexHull(hull_points)
        polygon = hull_points[hull.vertices]
        cu, cv = polygon.mean(axis=0)
        centre = point + cu * x + cv * z

        def leaves_hull(angle):
            # Where the ray from the centroid leaves the hull (convex: one crossing).
            d = np.array([math.sin(angle), math.cos(angle)])
            best = 0.0
            for a, b in zip(polygon, np.roll(polygon, -1, axis=0)):
                e = b - a
                m = np.array([[d[0], -e[0]], [d[1], -e[1]]])
                if abs(np.linalg.det(m)) < 1e-12:
                    continue
                t, w = np.linalg.solve(m, a - np.array([cu, cv]))
                if t > 0 and -1e-9 <= w <= 1 + 1e-9:
                    best = max(best, t)
            return best

        def at(r, angle):
            pu = cu + r * math.sin(angle)
            pv = cv + r * math.cos(angle)
            i = int(round((pu - span[0]) / SAMPLE))
            j = int(round((pv - span[0]) / SAMPLE))
            if not (0 <= i < len(span) and 0 <= j < len(span)):
                return "outside"
            return cls[j, i]

        rays = []
        radii = np.arange(0.0, 75.0, STEP)
        for k in range(RAYS):
            angle = 2.0 * math.pi * k / RAYS
            if angle > math.pi:
                angle -= 2.0 * math.pi
            kinds = [at(r, angle) for r in radii]
            last = lambda test: max((r for r, c in zip(radii, kinds) if test(c)), default=float("nan"))
            skin = last(lambda c: c != "outside")
            fat = last(lambda c: c not in ("outside", "skin"))
            fascia = last(lambda c: c not in ("outside", "skin", "fat"))
            core_edge = min(leaves_hull(angle), fascia)
            rays.append(
                {
                    "angle": round(angle, 6),
                    "core_mm": round(core_edge, 2),
                    "fascia_mm": round(fascia, 2),
                    "fat_mm": round(fat, 2),
                    "skin_mm": round(skin, 2),
                }
            )
        probe = rays[0]
        sections[site] = {
            "centre_mm": [round(c, 2) for c in centre],
            "axis": [round(c, 6) for c in axis],
            "probe_direction": [round(c, 6) for c in z],
            "across": [round(c, 6) for c in x],
            "level_mm": [round(c, 2) for c in point],
            "probe_ray_mm": {
                "muscle": round(probe["fascia_mm"] - probe["core_mm"], 2),
                "fat": round(probe["fat_mm"] - probe["fascia_mm"], 2),
                "skin": round(probe["skin_mm"] - probe["fat_mm"], 2),
            },
            "rays": rays,
        }
        bound = sum(1 for r in rays if r["fascia_mm"] - r["core_mm"] < 3.0)
        print(
            f"{site}: centre {sections[site]['centre_mm']}, probe ray muscle {sections[site]['probe_ray_mm']}, "
            f"fascia radius {np.mean([r['fascia_mm'] for r in rays]):.1f} mm mean, "
            f"{bound} of {RAYS} rays with the fascia within 3 mm of the core"
        )
    out = {
        "schema": 1,
        "about": "The limb's section under each MULTIS probe site, from the volume's labels (soft-tissue round ST5; "
                 "tools/research/st5/probe_sections.py from `arm_volume --labels`). Radii in mm from the core's "
                 "centroid along rays at `angle` (radians) from the probe's direction toward `across`.",
        "volume_voxel_mm": voxel,
        "rays": RAYS,
        "sites": sections,
    }
    with open(OUT, "w", encoding="utf-8") as f:
        json.dump(out, f, indent=1)
    print("wrote", OUT)


if __name__ == "__main__":
    main()
