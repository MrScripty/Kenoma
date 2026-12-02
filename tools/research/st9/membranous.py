#!/usr/bin/env python3
"""ST9: the sleeve's membranous layer read offline from the dumps of `tissue_soft.rs` (`ST9_DUMP`).

Usage: membranous.py DUMP_DIR STAGE [STAGE ...]

For each stage (`built`, `first`, `with-12`, ...) it reads `DUMP_DIR/STAGE.csv` and `DUMP_DIR/faces.csv` and prints:
- the deep fat's top nodes against the superficial fat's bottom surface, and the superficial bottom's nodes against
  the deep top surface: the signed height along the outward normal of the closest triangle (deep above superficial,
  or superficial below deep, is a crossing), the worst ten with their ring, angle, level and the layers' thicknesses;
- each worst node's sag bound: how far the node stands out of the plane of its ring neighbours on its own surface
  (the most a faceted surface whose nodes lie on the other one can pass it by, the faceting's own error);
- whether a crossing node has passed the whole superficial fat (out through the outer face).
Metres in, millimetres out. Derived from the model's own dumps; no external data.
"""

import csv
import sys
from math import sqrt

import numpy as np


def load(directory, stage):
    with open(f"{directory}/{stage}.csv") as handle:
        rows = list(csv.DictReader(handle))
    meta = np.array([[float(r["ring"]), float(r["angle"]), float(r["level_mm"])] for r in rows])
    faces = {}
    for key in "idso":
        faces[key] = np.array([[float(r[key + "x"]), float(r[key + "y"]), float(r[key + "z"])] for r in rows])
    with open(f"{directory}/faces.csv") as handle:
        tris = np.array([[int(r["a"]), int(r["b"]), int(r["c"])] for r in csv.DictReader(handle)])
    return meta, faces, tris


def closest_on_triangles(p, a, b, c):
    """Closest points of p (3,) on triangles a, b, c (n, 3); Ericson's region test, vectorised."""
    ab, ac, ap = b - a, c - a, p - a
    d1, d2 = (ab * ap).sum(1), (ac * ap).sum(1)
    bp = p - b
    d3, d4 = (ab * bp).sum(1), (ac * bp).sum(1)
    cp = p - c
    d5, d6 = (ab * cp).sum(1), (ac * cp).sum(1)
    va = d3 * d6 - d5 * d4
    vb = d5 * d2 - d1 * d6
    vc = d1 * d4 - d3 * d2
    denom = va + vb + vc
    denom = np.where(np.abs(denom) < 1e-30, 1e-30, denom)
    v = vb / denom
    w = vc / denom
    out = a + ab * v[:, None] + ac * w[:, None]
    # Vertex and edge regions.
    m = (d1 <= 0) & (d2 <= 0)
    out[m] = a[m]
    m = (d3 >= 0) & (d4 <= d3)
    out[m] = b[m]
    m = (d6 >= 0) & (d5 <= d6)
    out[m] = c[m]
    m = (vc <= 0) & (d1 >= 0) & (d3 <= 0)
    t = d1 / np.where(np.abs(d1 - d3) < 1e-30, 1e-30, d1 - d3)
    out[m] = (a + ab * t[:, None])[m]
    m = (vb <= 0) & (d2 >= 0) & (d6 <= 0)
    t = d2 / np.where(np.abs(d2 - d6) < 1e-30, 1e-30, d2 - d6)
    out[m] = (a + ac * t[:, None])[m]
    m = (va <= 0) & ((d4 - d3) >= 0) & ((d5 - d6) >= 0)
    t = (d4 - d3) / np.where(np.abs((d4 - d3) + (d5 - d6)) < 1e-30, 1e-30, (d4 - d3) + (d5 - d6))
    out[m] = (b + (c - b) * t[:, None])[m]
    return out


def heights(points, surface, tris):
    """Signed height of each point above `surface` (outward), by the closest triangle's outward normal; and the
    closest triangle."""
    a, b, c = surface[tris[:, 0]], surface[tris[:, 1]], surface[tris[:, 2]]
    normals = np.cross(b - a, c - a)
    normals /= np.maximum(np.linalg.norm(normals, axis=1), 1e-30)[:, None]
    result = np.zeros(len(points))
    which = np.zeros(len(points), dtype=int)
    for i, p in enumerate(points):
        q = closest_on_triangles(p, a, b, c)
        d = np.linalg.norm(q - p, axis=1)
        k = int(np.argmin(d))
        sign = 1.0 if (p - q[k]) @ normals[k] >= 0 else -1.0
        result[i] = sign * d[k]
        which[i] = k
    return result, which


def neighbours(tris, count):
    ring = [set() for _ in range(count)]
    for t in tris:
        for i in range(3):
            for j in range(3):
                if i != j:
                    ring[t[i]].add(t[j])
    return ring


def vertex_normals(x, tris):
    n = np.zeros_like(x)
    for t in tris:
        f = np.cross(x[t[1]] - x[t[0]], x[t[2]] - x[t[0]])
        for v in t:
            n[v] += f
    return n / np.maximum(np.linalg.norm(n, axis=1), 1e-30)[:, None]


def sag(x, tris, ring):
    """How far each node stands out of the mean of its ring neighbours along its vertex normal (outward positive):
    convex nodes positive."""
    normals = vertex_normals(x, tris)
    out = np.zeros(len(x))
    for v in range(len(x)):
        if not ring[v]:
            continue
        mean = np.mean([x[u] for u in ring[v]], axis=0)
        out[v] = (x[v] - mean) @ normals[v]
    return out


def inverted(meta, faces, tris):
    """Triangles of the deep top whose outward normal points toward the limb's inside (against the direction from the
    inner face to the outer face at their corners)."""
    d, i, o = faces["d"], faces["i"], faces["o"]
    count = 0
    for t in tris:
        f = np.cross(d[t[1]] - d[t[0]], d[t[2]] - d[t[0]])
        out = sum(o[v] - i[v] for v in t)
        if f @ out < 0:
            count += 1
    return count


def report(directory, stage):
    meta, faces, tris = load(directory, stage)
    count = len(meta)
    ring = neighbours(tris, count)
    d, s, i, o = faces["d"], faces["s"], faces["i"], faces["o"]
    up, up_tri = heights(d, s, tris)  # deep top above superficial bottom: > 0 is a crossing
    down, down_tri = heights(s, d, tris)  # superficial bottom below deep top: < 0 is a crossing
    sag_d = sag(d, tris, ring)
    sag_s = sag(s, tris, ring)
    slide = np.linalg.norm(s - d, axis=1)
    print(f"== {stage}: {count} ring nodes, {len(tris)} triangles; deep-top triangles turned inward: "
          f"{inverted(meta, faces, tris)}")
    print(f"   deep through superficial: largest {1e3 * up.max():.3f} mm; nodes over 0.05 mm {int((up > 5e-5).sum())},"
          f" over 0.1 mm {int((up > 1e-4).sum())}, over 1 mm {int((up > 1e-3).sum())}")
    print(f"   superficial through deep: largest {-1e3 * down.min():.3f} mm; nodes over 0.05 mm "
          f"{int((down < -5e-5).sum())}, over 0.1 mm {int((down < -1e-4).sum())}")
    print(f"   slide (superficial bottom from its deep twin): median {1e3 * np.median(slide):.2f}, "
          f"largest {1e3 * slide.max():.2f} mm")
    print("   worst deep-through-superficial nodes: v ring angle level_mm | crossing | deep node's sag | slide | "
          "deep fat, superficial fat (mm) | out through the skin")
    for v in np.argsort(-up)[:12]:
        if up[v] <= 0:
            break
        deep = np.linalg.norm(d[v] - i[v])
        sup_thick = np.linalg.norm(o[v] - s[v])
        through, _ = heights(d[v:v + 1], o, tris)
        print(f"     {v:5d} {int(meta[v, 0]):3d} {meta[v, 1]:6.1f} {meta[v, 2]:8.1f} | {1e3 * up[v]:.3f} | "
              f"{1e3 * sag_d[v]:+.3f} | {1e3 * slide[v]:.2f} | {1e3 * deep:.2f}, {1e3 * sup_thick:.2f} | "
              f"{'yes' if through[0] > 0 else 'no'}")
    print("   worst superficial-through-deep nodes: v ring angle level_mm | crossing | superficial node's sag | slide")
    for v in np.argsort(down)[:6]:
        if down[v] >= 0:
            break
        print(f"     {v:5d} {int(meta[v, 0]):3d} {meta[v, 1]:6.1f} {meta[v, 2]:8.1f} | {-1e3 * down[v]:.3f} | "
              f"{1e3 * sag_s[v]:+.3f} | {1e3 * slide[v]:.2f}")
    # Beyond each node's own faceting (as `tissue_soft.rs`'s monitor reads it): the crossing less how far the
    # node stands out of its neighbours toward the other face (convex for the deep top, concave for the superficial
    # bottom).
    beyond_up = up - np.maximum(sag_d, 0.0)
    beyond_down = -down - np.maximum(-sag_s, 0.0)
    print(f"   beyond each node's own faceting: deep through superficial {1e3 * max(beyond_up.max(), 0):.3f} mm, "
          f"superficial through deep {1e3 * max(beyond_down.max(), 0):.3f} mm")
    # How much of the crossing the faceting explains: the crossing against the node's own sag.
    crossing = up > 5e-5
    if crossing.any():
        ratio = up[crossing] / np.maximum(sag_d[crossing], 1e-9)
        within = int((up[crossing] <= np.maximum(sag_d[crossing], 0) + 5e-5).sum())
        print(f"   crossings within the deep node's own sag (+0.05 mm): {within} of {int(crossing.sum())}; "
              f"crossing/sag median {np.median(ratio):.2f}")
    return up, down


def main():
    directory = sys.argv[1]
    for stage in sys.argv[2:]:
        report(directory, stage)


if __name__ == "__main__":
    main()
