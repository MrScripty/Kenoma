#!/usr/bin/env python3
"""Mesh reading and measurement helpers (numpy + scipy).

All lengths are in the unit of the input array. The atlas OBJ files are in
millimetres; callers convert to metres when reporting.

"Welded" means vertices with bit-identical coordinates are merged. The source
OBJ files repeat a vertex wherever its normal differs, so raw indexing shows
artificial open edges; every topological statement here is made on the welded
mesh and the raw counts are reported next to it.
"""
import re

import numpy as np
from scipy.sparse import coo_matrix
from scipy.sparse.csgraph import connected_components
from scipy.spatial import ConvexHull, cKDTree

HEADER_KEY = re.compile(r'#\s*([^:]+?)\s*:\s*(.*)$')


def load_obj(path):
    """Return (vertices float64 n x 3, triangles int64 m x 3, info dict).

    Faces with more than three corners are fan-triangulated and counted.
    Only 'v' and 'f' records are interpreted; the file is never executed.
    """
    vertices, faces, header = [], [], {}
    counts = {'v': 0, 'vn': 0, 'vt': 0, 'f': 0, 'polygons_over_3': 0,
              'groups': 0, 'other': 0}
    in_header = True
    with open(path, 'r', encoding='utf-8', errors='replace') as handle:
        for line in handle:
            if line.startswith('#'):
                if in_header:
                    match = HEADER_KEY.match(line)
                    if match and match.group(1) not in header:
                        header[match.group(1)] = match.group(2).strip()
                continue
            in_header = False
            if line.startswith('v '):
                parts = line.split()
                vertices.append((float(parts[1]), float(parts[2]), float(parts[3])))
                counts['v'] += 1
            elif line.startswith('f '):
                corners = [int(tok.split('/')[0]) for tok in line.split()[1:]]
                counts['f'] += 1
                if len(corners) > 3:
                    counts['polygons_over_3'] += 1
                for k in range(1, len(corners) - 1):
                    faces.append((corners[0], corners[k], corners[k + 1]))
            elif line.startswith('vn '):
                counts['vn'] += 1
            elif line.startswith('vt '):
                counts['vt'] += 1
            elif line.startswith('g ') or line.startswith('o '):
                counts['groups'] += 1
            elif line.strip():
                counts['other'] += 1
    v = np.asarray(vertices, dtype=np.float64).reshape(-1, 3)
    f = np.asarray(faces, dtype=np.int64).reshape(-1, 3)
    if len(f):
        # OBJ indices are one-based; negative (relative) indices are not used
        # by this atlas and are rejected rather than guessed.
        if f.min() < 1 or f.max() > len(v):
            raise ValueError('face index outside vertex range in ' + str(path))
        f = f - 1
    return v, f, {'header': header, 'records': counts}


def weld(v, f):
    """Merge bit-identical vertices. Returns (v_unique, f_welded)."""
    unique, inverse = np.unique(v, axis=0, return_inverse=True)
    return unique, inverse.reshape(-1)[f]


def edge_table(f):
    """Undirected edges with use counts and directed-use balance."""
    a = f[:, [0, 1, 2]].reshape(-1)
    b = f[:, [1, 2, 0]].reshape(-1)
    lo = np.minimum(a, b)
    hi = np.maximum(a, b)
    direction = np.where(a < b, 1, -1)
    key = lo.astype(np.int64) * (int(f.max()) + 2 if len(f) else 1) + hi
    order = np.argsort(key, kind='stable')
    key_s = key[order]
    start = np.r_[True, key_s[1:] != key_s[:-1]]
    group = np.cumsum(start) - 1
    n = int(group[-1]) + 1 if len(group) else 0
    uses = np.bincount(group, minlength=n)
    balance = np.bincount(group, weights=direction[order], minlength=n)
    first = order[start]
    return {'lo': lo[first], 'hi': hi[first], 'uses': uses, 'balance': balance}


def topology(v, f):
    """Topological and geometric quality numbers for one triangle mesh."""
    out = {}
    out['vertex_count'] = int(len(v))
    out['triangle_count'] = int(len(f))
    vw, fw = weld(v, f)
    out['unique_vertex_count'] = int(len(vw))
    out['duplicate_vertices'] = int(len(v) - len(vw))
    used = np.zeros(len(vw), dtype=bool)
    used[fw.reshape(-1)] = True
    out['unreferenced_vertices'] = int((~used).sum())

    raw = edge_table(f)
    out['raw_boundary_edges'] = int((raw['uses'] == 1).sum())
    out['raw_nonmanifold_edges'] = int((raw['uses'] > 2).sum())

    # Degenerate triangles: repeated corner after welding, or zero area.
    repeated = (fw[:, 0] == fw[:, 1]) | (fw[:, 1] == fw[:, 2]) | (fw[:, 0] == fw[:, 2])
    p0, p1, p2 = vw[fw[:, 0]], vw[fw[:, 1]], vw[fw[:, 2]]
    cross = np.cross(p1 - p0, p2 - p0)
    area = 0.5 * np.linalg.norm(cross, axis=1)
    longest = np.maximum.reduce([np.linalg.norm(p1 - p0, axis=1),
                                 np.linalg.norm(p2 - p1, axis=1),
                                 np.linalg.norm(p0 - p2, axis=1)])
    with np.errstate(divide='ignore', invalid='ignore'):
        height = np.where(longest > 0, 2.0 * area / longest, 0.0)
    zero_area = (~repeated) & (area <= 1e-12)
    out['degenerate_triangles'] = int(repeated.sum() + zero_area.sum())
    out['degenerate_repeated_corner'] = int(repeated.sum())
    out['degenerate_zero_area'] = int(zero_area.sum())
    # Slivers: non-degenerate triangles whose height is under 1 micrometre
    # when the unit is millimetres (1e-3 unit).
    out['sliver_triangles_height_below_1e-3_unit'] = int(
        ((~repeated) & (~zero_area) & (height < 1e-3)).sum())

    good = fw[~repeated]
    sorted_faces = np.sort(good, axis=1)
    unique_faces = np.unique(sorted_faces, axis=0)
    out['duplicate_triangles'] = int(len(good) - len(unique_faces))

    edges = edge_table(good) if len(good) else {'uses': np.zeros(0), 'balance': np.zeros(0),
                                                'lo': np.zeros(0, int), 'hi': np.zeros(0, int)}
    uses = edges['uses']
    out['edge_count'] = int(len(uses))
    out['boundary_edges'] = int((uses == 1).sum())
    out['nonmanifold_edges'] = int((uses > 2).sum())
    two = uses == 2
    out['inconsistently_oriented_edges'] = int((two & (edges['balance'] != 0)).sum())

    # Vertex-manifoldness: at a manifold vertex the incident triangles form
    # one edge-connected fan. Count vertices whose incident triangles split
    # into more than one edge-connected group ("pinch" vertices).
    out['nonmanifold_vertices'] = _pinch_vertices(good, len(vw))

    # Connected components through shared (welded) vertices.
    if len(good):
        rows = np.r_[good[:, 0], good[:, 1], good[:, 2]]
        cols = np.r_[good[:, 1], good[:, 2], good[:, 0]]
        graph = coo_matrix((np.ones(len(rows), dtype=np.int8), (rows, cols)),
                           shape=(len(vw), len(vw)))
        n_comp, labels = connected_components(graph, directed=False)
        used_labels = np.unique(labels[good.reshape(-1)])
        out['connected_components'] = int(len(used_labels))
        face_label = labels[good[:, 0]]
        sizes = np.bincount(face_label, minlength=n_comp)
        sizes = np.sort(sizes[sizes > 0])[::-1]
        out['largest_component_triangle_fraction'] = float(sizes[0] / len(good))
        out['component_triangle_counts'] = [int(s) for s in sizes[:12]]
    else:
        out['connected_components'] = 0
        out['largest_component_triangle_fraction'] = 0.0
        out['component_triangle_counts'] = []
        face_label = np.zeros(0, int)

    out['closed'] = bool(out['boundary_edges'] == 0 and len(good) > 0)
    out['edge_manifold'] = bool(out['nonmanifold_edges'] == 0)
    out['closed_manifold'] = bool(out['closed'] and out['edge_manifold']
                                  and out['nonmanifold_vertices'] == 0)
    out['consistently_oriented'] = bool(out['inconsistently_oriented_edges'] == 0
                                        and out['edge_manifold'])
    out['euler_characteristic'] = int(int(used.sum()) - out['edge_count'] + len(unique_faces))

    area_good = area[~repeated]
    out['surface_area'] = float(area_good.sum())
    q0, q1, q2 = vw[good[:, 0]], vw[good[:, 1]], vw[good[:, 2]]
    # Shift to the centroid first: the atlas sits about a metre from the
    # origin, which would otherwise cost digits in the signed-volume sum.
    centre = vw[used].mean(axis=0) if used.any() else np.zeros(3)
    signed = np.einsum('ij,ij->i', q0 - centre, np.cross(q1 - centre, q2 - centre)) / 6.0
    out['signed_volume'] = float(signed.sum())
    out['volume_is_meaningful'] = bool(out['closed'] and out['consistently_oriented'])
    if len(good):
        per_component = np.bincount(face_label, weights=signed)
        per_component = per_component[np.abs(per_component) > 0]
        out['components_with_negative_volume'] = int((per_component < 0).sum())
    else:
        out['components_with_negative_volume'] = 0

    if len(uses):
        lengths = np.linalg.norm(vw[edges['hi']] - vw[edges['lo']], axis=1)
        out['edge_length_mean'] = float(lengths.mean())
        out['edge_length_min'] = float(lengths.min())
        out['edge_length_max'] = float(lengths.max())
        out['edge_length_median'] = float(np.median(lengths))
    else:
        out['edge_length_mean'] = out['edge_length_min'] = 0.0
        out['edge_length_max'] = out['edge_length_median'] = 0.0
    lo, hi = v.min(axis=0), v.max(axis=0)
    out['bounds_min'] = [float(x) for x in lo]
    out['bounds_max'] = [float(x) for x in hi]
    return out


def _pinch_vertices(f, n_vertices):
    """Count vertices whose incident triangles are not one edge-connected fan."""
    if not len(f):
        return 0
    m = len(f)
    # Triangle adjacency through shared edges.
    a = f[:, [0, 1, 2]].reshape(-1)
    b = f[:, [1, 2, 0]].reshape(-1)
    lo, hi = np.minimum(a, b), np.maximum(a, b)
    key = lo.astype(np.int64) * (int(f.max()) + 2) + hi
    tri = np.repeat(np.arange(m), 3)
    order = np.argsort(key, kind='stable')
    key_s, tri_s = key[order], tri[order]
    same = key_s[1:] == key_s[:-1]
    # For each vertex, union incident triangles that share an edge at that vertex.
    # Corner id = triangle * 3 + corner. Two corners at the same vertex are
    # linked when their triangles share an edge containing that vertex.
    corner_of = {}
    parent = np.arange(m * 3)

    def find(x):
        while parent[x] != x:
            parent[x] = parent[parent[x]]
            x = parent[x]
        return x

    lo_s, hi_s = lo[order], hi[order]
    idx = np.nonzero(same)[0]
    for i in idx:
        t1, t2 = int(tri_s[i]), int(tri_s[i + 1])
        for vert in (int(lo_s[i]), int(hi_s[i])):
            c1 = t1 * 3 + int(np.nonzero(f[t1] == vert)[0][0])
            c2 = t2 * 3 + int(np.nonzero(f[t2] == vert)[0][0])
            r1, r2 = find(c1), find(c2)
            if r1 != r2:
                parent[r1] = r2
    del corner_of
    roots = np.fromiter((find(i) for i in range(m * 3)), dtype=np.int64, count=m * 3)
    vert_of_corner = f.reshape(-1)
    pairs = np.unique(np.stack([vert_of_corner, roots], axis=1), axis=0)
    fans = np.bincount(pairs[:, 0], minlength=n_vertices)
    return int((fans > 1).sum())


def oriented_outward(v, f):
    """Return welded (v, f) with triangles flipped so signed volume is positive."""
    vw, fw = weld(v, f)
    keep = ~((fw[:, 0] == fw[:, 1]) | (fw[:, 1] == fw[:, 2]) | (fw[:, 0] == fw[:, 2]))
    fw = fw[keep]
    centre = vw.mean(axis=0)
    q0, q1, q2 = vw[fw[:, 0]] - centre, vw[fw[:, 1]] - centre, vw[fw[:, 2]] - centre
    if np.einsum('ij,ij->i', q0, np.cross(q1, q2)).sum() < 0:
        fw = fw[:, [0, 2, 1]]
    return vw, fw


def winding_number(points, v, f, chunk=None):
    """Generalised winding number of each point about the triangle mesh.

    Sum of signed solid angles (Van Oosterom and Strackee 1983) over 4 pi.
    About 1 inside a closed outward-oriented surface, about 0 outside; the
    value degrades gracefully where the surface has small holes.
    """
    points = np.asarray(points, dtype=np.float64).reshape(-1, 3)
    t0, t1, t2 = v[f[:, 0]], v[f[:, 1]], v[f[:, 2]]
    out = np.empty(len(points))
    if chunk is None:
        chunk = max(1, int(4_000_000 // max(1, len(f))))
    for start in range(0, len(points), chunk):
        p = points[start:start + chunk, None, :]
        a, b, c = t0[None] - p, t1[None] - p, t2[None] - p
        la = np.linalg.norm(a, axis=2)
        lb = np.linalg.norm(b, axis=2)
        lc = np.linalg.norm(c, axis=2)
        numerator = np.einsum('ijk,ijk->ij', a, np.cross(b, c))
        denominator = (la * lb * lc + np.einsum('ijk,ijk->ij', a, b) * lc
                       + np.einsum('ijk,ijk->ij', b, c) * la
                       + np.einsum('ijk,ijk->ij', c, a) * lb)
        out[start:start + chunk] = np.arctan2(numerator, denominator).sum(axis=1) / (2.0 * np.pi)
    return out


def point_triangle_distance(points, v, f, chunk=None):
    """Exact unsigned distance from each point to the triangle mesh."""
    points = np.asarray(points, dtype=np.float64).reshape(-1, 3)
    a, b, c = v[f[:, 0]], v[f[:, 1]], v[f[:, 2]]
    ab, ac = b - a, c - a
    out = np.empty(len(points))
    if chunk is None:
        chunk = max(1, int(2_000_000 // max(1, len(f))))
    for start in range(0, len(points), chunk):
        p = points[start:start + chunk, None, :]
        ap = p - a[None]
        d1 = np.einsum('ijk,jk->ij', ap, ab)
        d2 = np.einsum('ijk,jk->ij', ap, ac)
        bp = p - b[None]
        d3 = np.einsum('ijk,jk->ij', bp, ab)
        d4 = np.einsum('ijk,jk->ij', bp, ac)
        cp = p - c[None]
        d5 = np.einsum('ijk,jk->ij', cp, ab)
        d6 = np.einsum('ijk,jk->ij', cp, ac)
        va = d3 * d6 - d5 * d4
        vb = d5 * d2 - d1 * d6
        vc = d1 * d4 - d3 * d2
        with np.errstate(divide='ignore', invalid='ignore'):
            denom = va + vb + vc
            vv = np.where(denom != 0, vb / denom, 0.0)
            ww = np.where(denom != 0, vc / denom, 0.0)
            closest = a[None] + ab[None] * vv[..., None] + ac[None] * ww[..., None]
            # Region tests (Ericson, Real-Time Collision Detection, 5.1.5).
            t_ab = np.where((d1 - d3) != 0, d1 / (d1 - d3), 0.0)
            t_ac = np.where((d2 - d6) != 0, d2 / (d2 - d6), 0.0)
            t_bc = np.where(((d4 - d3) + (d5 - d6)) != 0,
                            (d4 - d3) / ((d4 - d3) + (d5 - d6)), 0.0)
        on_ab = (vc <= 0) & (d1 >= 0) & (d3 <= 0)
        on_ac = (vb <= 0) & (d2 >= 0) & (d6 <= 0)
        on_bc = (va <= 0) & ((d4 - d3) >= 0) & ((d5 - d6) >= 0)
        closest = np.where(on_bc[..., None], b[None] + (c - b)[None] * t_bc[..., None], closest)
        closest = np.where(on_ac[..., None], a[None] + ac[None] * t_ac[..., None], closest)
        closest = np.where(on_ab[..., None], a[None] + ab[None] * t_ab[..., None], closest)
        at_c = (d6 >= 0) & (d5 <= d6)
        at_b = (d3 >= 0) & (d4 <= d3)
        at_a = (d1 <= 0) & (d2 <= 0)
        closest = np.where(at_c[..., None], c[None], closest)
        closest = np.where(at_b[..., None], b[None], closest)
        closest = np.where(at_a[..., None], a[None], closest)
        dist = np.linalg.norm(p - closest, axis=2)
        out[start:start + chunk] = dist.min(axis=1)
    return out


def principal_axes(v):
    """PCA of the vertex cloud: (centroid, axes as rows longest first, extents)."""
    centre = v.mean(axis=0)
    _u, _s, vt = np.linalg.svd(v - centre, full_matrices=False)
    coords = (v - centre) @ vt.T
    extents = coords.max(axis=0) - coords.min(axis=0)
    return centre, vt, extents


def section_profile(v, axis, centre, slabs=40):
    """Convex-hull cross-section area of vertex slabs along an axis.

    A coarse stand-in for true cross-sectional area that needs no closed
    surface. Returns (slab centres along the axis, area per slab).
    """
    t = (v - centre) @ axis
    lo, hi = t.min(), t.max()
    edges = np.linspace(lo, hi, slabs + 1)
    # Build two unit vectors perpendicular to the axis.
    helper = np.array([1.0, 0.0, 0.0]) if abs(axis[0]) < 0.9 else np.array([0.0, 1.0, 0.0])
    e1 = np.cross(axis, helper)
    e1 /= np.linalg.norm(e1)
    e2 = np.cross(axis, e1)
    plane = np.stack([(v - centre) @ e1, (v - centre) @ e2], axis=1)
    areas = np.zeros(slabs)
    half = (hi - lo) / slabs
    for i in range(slabs):
        # Overlapping slabs (1.5 widths) so sparse meshes still give hulls.
        sel = (t >= edges[i] - 0.25 * half) & (t <= edges[i + 1] + 0.25 * half)
        pts = plane[sel]
        if len(pts) >= 3:
            try:
                areas[i] = ConvexHull(pts).volume  # 2-D hull "volume" is its area
            except Exception:
                areas[i] = 0.0
    return 0.5 * (edges[:-1] + edges[1:]), areas


def nearest_vertex_distance(points, v):
    return cKDTree(v).query(points)[0]
