#!/usr/bin/env python3
"""ST9: the sleeve's rings as built, from a dump of `tissue_soft.rs` (`ST9_DUMP`).

Usage: band.py DUMP_DIR [STAGE]   (STAGE defaults to `built`)

Prints, for the deep fat's top face: the node-to-node distance between consecutive rings round the elbow (rings 22-26),
where each forearm ring's node 0 lies round the limb against the upper arm's (the anterior each ring measured its angles
from), the triangles facing the limb's inside, and how far the nodes stand out of their neighbours (their faceting):
median, 95th percentile and largest, convex and concave apart. Millimetres and degrees. Derived from the model's own
dump; no external data.
"""

import sys

import numpy as np

import membranous as m

RING = 32


def main():
    directory = sys.argv[1]
    stage = sys.argv[2] if len(sys.argv) > 2 else "built"
    meta, faces, tris = m.load(directory, stage)
    rings = len(meta) // RING
    deep, inner = faces["d"], faces["i"]
    print(f"== {stage}: {rings} rings of {RING}; triangles facing the limb's inside: {m.inverted(meta, faces, tris)}")
    for r in range(max(0, rings - 12), min(rings - 1, rings - 7)):
        a, b = deep[r * RING:(r + 1) * RING], deep[(r + 1) * RING:(r + 2) * RING]
        gap = np.linalg.norm(b - a, axis=1) * 1e3
        k = int(np.argmin(gap))
        print(f"   rings {r}-{r + 1}: node to node {gap.min():.2f} / {np.median(gap):.2f} / {gap.max():.2f} mm "
              f"(least at {meta[r * RING + k, 1]:.1f} deg)")
    centre = lambda r: inner[r * RING:(r + 1) * RING].mean(0)
    elbow_ring = int(np.argmin(np.abs(meta[::RING, 2])))
    arm = centre(elbow_ring) - centre(0)
    arm /= np.linalg.norm(arm)
    forearm = centre(rings - 1) - centre(elbow_ring + 1)
    forearm /= np.linalg.norm(forearm)
    print(f"   axes {np.degrees(np.arccos(arm @ forearm)):.1f} deg apart (from the rings' centres)")
    u_arm = inner[elbow_ring * RING] - centre(elbow_ring)
    u_arm -= arm * (arm @ u_arm)
    u_arm /= np.linalg.norm(u_arm)
    u_fore = u_arm - forearm * (forearm @ u_arm)
    u_fore /= np.linalg.norm(u_fore)
    for r in (elbow_ring - 1, elbow_ring, elbow_ring + 1, elbow_ring + 2, elbow_ring + 6):
        if not 0 <= r < rings:
            continue
        axis, u = (arm, u_arm) if r <= elbow_ring else (forearm, u_fore)
        v = np.cross(axis, u)
        p = inner[r * RING] - centre(r)
        p -= axis * (axis @ p)
        print(f"   ring {r}: node 0 at {np.degrees(np.arctan2(p @ v, p @ u)):.1f} deg from the elbow ring's node 0")
    sag = m.sag(deep, tris, m.neighbours(tris, len(meta))) * 1e3
    convex, concave = sag[sag > 0.05], -sag[sag < -0.05]
    print(f"   faceting: median {np.median(sag):.2f}, 95th percentile {np.percentile(sag, 95):.2f}, "
          f"largest {sag.max():.2f} mm; convex {len(convex)} (median {np.median(convex):.2f}, 95th "
          f"{np.percentile(convex, 95):.2f}), concave {len(concave)} (median {np.median(concave):.2f}, 95th "
          f"{np.percentile(concave, 95):.2f}, largest {concave.max():.2f})")


if __name__ == "__main__":
    main()
