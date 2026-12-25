#!/usr/bin/env python3
"""How far each muscle's label in the tissue volume reaches from the muscle's own atlas surface (issue I62).

    .tools/seg-env/bin/python3 -I tools/research/i62/label_reach.py

The volume fills the gaps between muscles by growing them. For every muscle label it prints the labelled volume, the
volume of the atlas surfaces it was made from, and the share of the label further than 5 and 10 mm from the nearest
surface vertex and outside the surface's own voxels (a vertex inside a thick belly can be far, so the depth inside is
not counted: only voxels whose nearest vertex faces them are)."""
import json
import os
import re
import sys

import numpy as np
from scipy.spatial import cKDTree

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", "..", ".."))
ATLAS = os.path.join(ROOT, "models", "atlas", "bodyparts3d", "original", "release4.0_isa_obj99")
file = json.load(open(sys.argv[1] if len(sys.argv) > 1 else os.path.join(ROOT, "models", "arm", "volume", "arm-voxels.json")))
runs = np.array(file["runs"]).reshape(-1, 2)
nx, ny, nz = file["size"]
labels = np.repeat(runs[:, 0].astype(np.uint8), runs[:, 1]).reshape(nz, ny, nx)
origin = np.array(file["origin_mm"])
# Which surfaces each label is made from, by the volume's own report.
surfaces = {}
for line in open(os.path.join(ROOT, "models", "arm", "volume", "volume-report.md")):
    cells = [c.strip() for c in line.split("|")]
    if len(cells) > 5 and cells[1].isdigit():
        surfaces[cells[2]] = re.findall(r"FJ\d+", cells[5])
rows = []
for k, entry in enumerate(file["labels"]):
    names = surfaces.get(entry["name"], [])
    if entry["kind"] != "muscle" or not names:
        continue
    vertices, faces, base = [], [], 0
    for name in names:
        own = 0
        for line in open(os.path.join(ATLAS, name + ".obj")):
            if line.startswith("v "):
                vertices.append([float(c) for c in line.split()[1:4]])
                own += 1
            elif line.startswith("f "):
                ring = [int(t.split("/")[0]) - 1 + base for t in line.split()[1:]]
                faces += [[ring[0], ring[i], ring[i + 1]] for i in range(1, len(ring) - 1)]
        base += own
    vertices, faces = np.array(vertices), np.array(faces)
    a, b, c = (vertices[faces[:, i]] for i in range(3))
    volume = abs(np.einsum("ij,ij->i", a, np.cross(b, c)).sum()) / 6000.0
    flat = np.cross(b - a, c - a)
    normal = np.zeros_like(vertices)
    for i in range(3):
        np.add.at(normal, faces[:, i], flat)
    points = np.argwhere(labels == k)[:, ::-1] + 0.5 + origin
    if not len(points):
        continue
    distance, nearest = cKDTree(vertices).query(points)
    outside = np.einsum("ij,ij->i", points - vertices[nearest], normal[nearest]) > 0
    rows.append((np.mean(outside & (distance > 10)), entry["name"], len(points) / 1000.0, volume,
                 np.mean(outside & (distance > 5)), distance[outside].max() if outside.any() else 0.0))
print("label                                        labelled   surface  >5 mm out  >10 mm out  furthest")
for far, name, labelled, volume, near, most in sorted(rows, reverse=True):
    print(f"{name:42s} {labelled:7.2f} cm3 {volume:6.2f} cm3 {100 * near:6.1f} % {100 * far:8.1f} % {most:8.1f} mm")
