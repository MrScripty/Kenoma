#!/usr/bin/env python3
"""Shoulder round 4: van Beesel 2025's humeral footprints of subscapularis and infraspinatus,
carried onto the atlas humerus and scaled to the measured mean footprint size.

Report: docs/plans/accurate-arm-baseline/reports/shoulder-round4.md, section 2.

Inputs (read only):
- local/research-data/vanbeesel2025/MeshFiles.zip (git-ignored; Zenodo record 14063538,
  doi 10.5281/zenodo.14063538, CC BY 4.0; sha256 checked below). Specimen 36 (Homo sapiens, man,
  81 y): Humerus_subscap.obj with Subscapularis_humerus.obj, and Humerus_SupraInfraTerMin.obj with
  Infraspin_Humerus.obj. The archive is untrusted data: it is read in memory with zipfile and
  never extracted or executed.
- The atlas humerus FJ3368 (BodyParts3D 4.0, CC BY 4.0, committed; sha256 from the manifest).

Output (committed): models/arm/footprints/vanbeesel2025-cuff.json, each footprint as points on the
atlas humerus in the builder's world frame (metres; x forward, y up, z right), each with the area
it stands for, and the attribution and changes CC BY 4.0 asks for.

Method:
1. Each van Beesel humerus copy is registered to the atlas humerus over the proximal 35 per cent
   of its length: a similarity (rotation, translation, one uniform scale), by trimmed ICP
   (nearest points, the worst 10 per cent of pairs dropped, Umeyama's closed form each step),
   started from the long axes laid together and twelve turns about the axis, with and without a
   mirror (the side is not stated); the best fit by RMS distance is kept.
2. The footprint patch is carried with its humerus copy's transform and projected onto the atlas
   humerus (closest point on its triangles).
3. Scaled in the footprint's own plane about its centre, then projected again:
   - subscapularis to gabardo2024's means, 37.3 mm craniocaudal (along the humerus) by 16.0 mm
     wide (12 shoulders);
   - infraspinatus, which gabardo2024 does not measure, to the registered series' means weighted
     by number: length (curtis2006 29 mm, n 20; mochizuki2008 32.7 mm, n 26) 31.1 mm and width
     (curtis2006 19 mm; mochizuki2008 10.2 mm) 14.0 mm.
   (repeated until both extents are within 0.2 per cent of the targets, at most 12 times).
4. Resampled to 1.5 mm cells: each cell's area-weighted centre and its area.

Run with numpy (the main checkout's .tools/opensim-env has it):

    .tools/opensim-env/bin/python -I tools/research/shoulder4/cuff_footprints.py [--write]

Prints the measures; with --write it rewrites the output file. A run without --write fails if the
committed file differs from what it would write.
"""
import hashlib
import io
import json
import os
import sys
import zipfile

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
MAIN = os.environ.get("KENOMA_MAIN", ROOT)
MESH_ZIP_CANDIDATES = [
    os.path.join(ROOT, "local", "research-data", "vanbeesel2025", "MeshFiles.zip"),
    os.path.join(MAIN, "local", "research-data", "vanbeesel2025", "MeshFiles.zip"),
]
MESH_SHA = "1a48a1aa181694b2c42f85549c0e3323da867d3793fee3273a63215551cfc8b7"
ATLAS = os.path.join(ROOT, "models", "atlas", "bodyparts3d")
OUT = os.path.join(ROOT, "models", "arm", "footprints", "vanbeesel2025-cuff.json")
H = "36-Homo-sapiens/"
PROXIMAL = 0.35
CELL_MM = 1.5

# Measured mean sizes the patches are scaled to (mm): (along the first in-plane axis, across it).
TARGETS = {
    "subscapularis": {
        "along": "humerus", "length": 37.3, "width": 16.0,
        "note": "gabardo2024 (12 shoulders of 6 Thiel-embalmed cadavers, 4 F 2 M): craniocaudal "
                "37.3 +/- 4.6 mm, maximum width 16 +/- 2.2 mm; the length is taken along the "
                "atlas humerus's long axis in the footprint's plane",
    },
    "infraspinatus": {
        "along": "principal", "length": (29.0 * 20 + 32.7 * 26) / 46, "width": (19.0 * 20 + 10.2 * 26) / 46,
        "note": "gabardo2024 measures only subscapularis; the registered infraspinatus series "
                "weighted by number: length curtis2006 29 mm (n 20) and mochizuki2008 32.7 mm "
                "(n 26), 31.1 mm; width curtis2006 19 mm and mochizuki2008 10.2 mm, 14.0 mm "
                "(both abstracts); taken along the patch's own first and second principal axes",
    },
}
FEET = [("subscapularis", "Subscapularis_humerus", "Humerus_subscap"),
        ("infraspinatus", "Infraspin_Humerus", "Humerus_SupraInfraTerMin")]


def checked(path, sha):
    with open(path, "rb") as fh:
        raw = fh.read()
    digest = hashlib.sha256(raw).hexdigest()
    if digest != sha:
        raise SystemExit(f"{path}: sha256 {digest}, expected {sha}")
    return raw


def parse_obj(raw):
    verts, faces = [], []
    for line in io.TextIOWrapper(io.BytesIO(raw), encoding="utf-8", errors="replace"):
        if line.startswith("v "):
            p = line.split()
            verts.append((float(p[1]), float(p[2]), float(p[3])))
        elif line.startswith("f "):
            idx = [int(t.split("/")[0]) - 1 for t in line.split()[1:]]
            for k in range(1, len(idx) - 1):
                faces.append((idx[0], idx[k], idx[k + 1]))
    return np.array(verts), np.array(faces, dtype=np.int64)


def atlas_humerus():
    with open(os.path.join(ATLAS, "manifest.json")) as fh:
        m = json.load(fh)
    entry = next(e for e in m["elements"] if e["file_id"] == "FJ3368" and e.get("release") == "release4.0_isa_obj99")
    raw = checked(os.path.join(ATLAS, "original", "release4.0_isa_obj99", "FJ3368.obj"), entry["sha256"])
    v, f = parse_obj(raw)
    # The builder's world axes (crates/arm_builder/src/atlas.rs, to_world_axes): forward = -y,
    # up = z, right = -x of the atlas's own axes; millimetres here.
    world = np.stack([-v[:, 1], v[:, 2], -v[:, 0]], axis=1)
    return world, f


def long_axis(points):
    c = points.mean(axis=0)
    w, vecs = np.linalg.eigh(np.cov((points - c).T))
    return c, vecs[:, np.argmax(w)]


def sample_surface(v, f, n, rng):
    a, b, c = v[f[:, 0]], v[f[:, 1]], v[f[:, 2]]
    area = 0.5 * np.linalg.norm(np.cross(b - a, c - a), axis=1)
    pick = rng.choice(len(f), size=n, p=area / area.sum())
    r1, r2 = rng.random(n), rng.random(n)
    s = np.sqrt(r1)
    return (1 - s)[:, None] * a[pick] + (s * (1 - r2))[:, None] * b[pick] + (s * r2)[:, None] * c[pick]


def nearest(src, dst, chunk=2000):
    idx = np.empty(len(src), dtype=np.int64)
    d2 = np.empty(len(src))
    dd = (dst * dst).sum(axis=1)
    for k in range(0, len(src), chunk):
        s = src[k:k + chunk]
        m = (s * s).sum(axis=1)[:, None] - 2 * s @ dst.T + dd[None, :]
        j = np.argmin(m, axis=1)
        idx[k:k + chunk] = j
        d2[k:k + chunk] = np.maximum(m[np.arange(len(s)), j], 0.0)
    return idx, np.sqrt(d2)


def umeyama(src, dst):
    """Similarity (s, R, t) minimising |s R src + t - dst|^2 (proper rotation)."""
    ms, md = src.mean(axis=0), dst.mean(axis=0)
    a, b = src - ms, dst - md
    cov = b.T @ a / len(src)
    u, d, vt = np.linalg.svd(cov)
    sign = np.eye(3)
    if np.linalg.det(u) * np.linalg.det(vt) < 0:
        sign[2, 2] = -1
    r = u @ sign @ vt
    var = (a * a).sum() / len(src)
    s = np.trace(np.diag(d) @ sign) / var
    return s, r, md - s * r @ ms


def rotation_about(axis, angle):
    axis = axis / np.linalg.norm(axis)
    k = np.array([[0, -axis[2], axis[1]], [axis[2], 0, -axis[0]], [-axis[1], axis[0], 0]])
    return np.eye(3) + np.sin(angle) * k + (1 - np.cos(angle)) * k @ k


def frame_to(a, b):
    """Rotation taking unit vector a onto unit vector b."""
    v = np.cross(a, b)
    c = float(a @ b)
    if np.linalg.norm(v) < 1e-12:
        return np.eye(3) if c > 0 else rotation_about(np.cross(a, [1, 0, 0]) + np.cross(a, [0, 1, 0]), np.pi)
    k = np.array([[0, -v[2], v[1]], [v[2], 0, -v[0]], [-v[1], v[0], 0]])
    return np.eye(3) + k + k @ k / (1 + c)


def proximal_part(points, centre, axis, top_is_proximal_point):
    t = (points - centre) @ axis
    if (top_is_proximal_point - centre) @ axis < 0:
        axis = -axis
        t = -t
    lo, hi = t.min(), t.max()
    keep = t >= hi - PROXIMAL * (hi - lo)
    return points[keep], axis, hi - lo


def closest_on_triangles(points, v, f):
    """Closest point on the mesh (v, f) to each point (Ericson's region test, vectorised)."""
    a, b, c = v[f[:, 0]], v[f[:, 1]], v[f[:, 2]]
    cent = (a + b + c) / 3
    out = np.empty_like(points)
    dist = np.empty(len(points))
    for k, p in enumerate(points):
        # candidate triangles: the 64 with nearest centroids
        cand = np.argpartition(((cent - p) ** 2).sum(axis=1), 64)[:64]
        best, bd = None, np.inf
        for j in cand:
            q = closest_point_triangle(p, a[j], b[j], c[j])
            d = float(((q - p) ** 2).sum())
            if d < bd:
                best, bd = q, d
        out[k], dist[k] = best, np.sqrt(bd)
    return out, dist


def closest_point_triangle(p, a, b, c):
    ab, ac, ap = b - a, c - a, p - a
    d1, d2 = ab @ ap, ac @ ap
    if d1 <= 0 and d2 <= 0:
        return a
    bp = p - b
    d3, d4 = ab @ bp, ac @ bp
    if d3 >= 0 and d4 <= d3:
        return b
    vc = d1 * d4 - d3 * d2
    if vc <= 0 and d1 >= 0 and d3 <= 0:
        return a + d1 / (d1 - d3) * ab
    cp = p - c
    d5, d6 = ab @ cp, ac @ cp
    if d6 >= 0 and d5 <= d6:
        return c
    vb = d5 * d2 - d1 * d6
    if vb <= 0 and d2 >= 0 and d6 <= 0:
        return a + d2 / (d2 - d6) * ac
    va = d3 * d6 - d5 * d4
    if va <= 0 and (d4 - d3) >= 0 and (d5 - d6) >= 0:
        return b + (d4 - d3) / ((d4 - d3) + (d5 - d6)) * (c - b)
    denom = 1.0 / (va + vb + vc)
    return a + ab * (vb * denom) + ac * (vc * denom)


def register(src_all, patch_centre, tgt_v, tgt_f, rng):
    sc, sax = long_axis(src_all)
    tc, tax = long_axis(tgt_v)
    src_prox, sax, slen = proximal_part(src_all, sc, sax, patch_centre)
    top = tgt_v[np.argmax(tgt_v[:, 1])]  # the atlas humerus's highest point is on its head
    tgt_prox, tax, tlen = proximal_part(tgt_v, tc, tax, top)
    dense = sample_surface(tgt_v, tgt_f, 60000, rng)
    keep = (dense - tc) @ tax >= ((tgt_v - tc) @ tax).max() - PROXIMAL * tlen
    target = dense[keep]
    src = src_prox[rng.choice(len(src_prox), size=min(3000, len(src_prox)), replace=False)]
    coarse = target[rng.choice(len(target), size=min(8000, len(target)), replace=False)]
    best = None
    for mirror in (False, True):
        m = np.diag([-1.0, 1.0, 1.0]) if mirror else np.eye(3)
        s_m = src @ m.T
        ax_m = m @ sax
        c_m = s_m.mean(axis=0)
        for turn in range(12):
            r0 = rotation_about(tax, turn * np.pi / 6) @ frame_to(ax_m, tax)
            s0 = tlen / slen
            t0 = target.mean(axis=0) - s0 * r0 @ c_m
            s, r, t, rms, med = icp(s_m, coarse, s0, r0, t0, 25)
            if best is None or rms < best[0]:
                best = (rms, mirror, turn, s, r, t, m)
    _, mirror, turn, s, r, t, m = best
    s_m = src @ m.T
    s, r, t, rms, med = icp(s_m, target, s, r, t, 80)
    return rms, mirror, turn, s, r @ m, t, med


def icp(src, target, s, r, t, steps):
    for _ in range(steps):
        moved = (s * (r @ src.T)).T + t
        j, d = nearest(moved, target)
        ok = d <= np.quantile(d, 0.9)
        s, r, t = umeyama(src[ok], target[j[ok]])
    moved = (s * (r @ src.T)).T + t
    _, d = nearest(moved, target)
    return s, r, t, float(np.sqrt((d ** 2).mean())), float(np.median(d))


def plane_frame(points, weights, humerus_axis, along):
    c = (points * weights[:, None]).sum(axis=0) / weights.sum()
    r = points - c
    cov = (r * weights[:, None]).T @ r / weights.sum()
    w, vecs = np.linalg.eigh(cov)
    n = vecs[:, 0]
    if along == "humerus":
        a = humerus_axis - n * (n @ humerus_axis)
    else:
        a = vecs[:, 2]
    a = a / np.linalg.norm(a)
    b = np.cross(n, a)
    return c, a, b, n


def vertex_areas(v, f):
    a, b, c = v[f[:, 0]], v[f[:, 1]], v[f[:, 2]]
    area = 0.5 * np.linalg.norm(np.cross(b - a, c - a), axis=1)
    out = np.zeros(len(v))
    for k in range(3):
        np.add.at(out, f[:, k], area / 3)
    return out


def main():
    write = "--write" in sys.argv
    zpath = next((p for p in MESH_ZIP_CANDIDATES if os.path.exists(p)), None)
    if zpath is None:
        raise SystemExit("MeshFiles.zip is missing: fetch Zenodo record 14063538 into local/research-data/vanbeesel2025/")
    z = zipfile.ZipFile(io.BytesIO(checked(zpath, MESH_SHA)))
    tgt_v, tgt_f = atlas_humerus()
    _, hax = long_axis(tgt_v)
    if hax[1] < 0:
        hax = -hax
    rng = np.random.default_rng(20261119)
    out = {
        "schema": "kenoma-footprints-1",
        "units": "metres, the arm builder's world frame (x forward, y up, z right), on the atlas humerus FJ3368",
        "attribution": "Derived from van Beesel J, Melillo S, Vereecke E (2025). 3D Reconstruction of Shoulder "
                       "Muscles in Hominoid Primates: Correlating Scapular Attachment Areas with Muscle Volume "
                       "[data set], Zenodo, doi 10.5281/zenodo.14063538, licensed CC BY 4.0 "
                       "(https://creativecommons.org/licenses/by/4.0/); the paper: J Anat 246(5):709-723, "
                       "doi 10.1111/joa.14199. Specimen 36 (Homo sapiens, man, 81 y).",
        "changes": "The humeral insertion patches of subscapularis and infraspinatus were moved, turned and "
                   "uniformly scaled with their humerus copies' fit to the atlas humerus (proximal 35 per cent, "
                   "trimmed ICP), projected onto the atlas humerus, stretched in their own plane to measured "
                   "mean sizes (see each entry), projected again and resampled to 1.5 mm cells. Produced by "
                   "tools/research/shoulder4/cuff_footprints.py.",
        "footprints": {},
    }
    for muscle, patch_name, bone_name in FEET:
        print(f"== {muscle}: {patch_name} on {bone_name}")
        bv, _ = parse_obj(z.read(H + bone_name + ".obj"))
        pv, pf = parse_obj(z.read(H + patch_name + ".obj"))
        used = np.unique(pf)
        rms, mirror, turn, s, r, t, med = register(bv, pv[used].mean(axis=0), tgt_v, tgt_f, rng)
        print(f"   registration: RMS {rms:.2f} mm, median {med:.2f} mm, scale {s:.4f}, mirrored {mirror}, start turn {turn * 30} deg")
        moved = (s * (r @ pv.T)).T + t
        proj, gap = closest_on_triangles(moved[used], tgt_v, tgt_f)
        print(f"   patch to atlas humerus after the transform: median {np.median(gap):.2f} mm, 95th pct {np.quantile(gap, 0.95):.2f} mm")
        cur = moved.copy()
        cur[used] = proj
        area0 = vertex_areas(cur, pf)[used].sum()
        target = TARGETS[muscle]
        for _ in range(12):
            w = vertex_areas(cur, pf)[used]
            c, a, b, n = plane_frame(cur[used], w, hax, target["along"])
            ra, rb = (cur[used] - c) @ a, (cur[used] - c) @ b
            la, lb = ra.max() - ra.min(), rb.max() - rb.min()
            sa, sb = target["length"] / la, target["width"] / lb
            if abs(sa - 1) < 0.002 and abs(sb - 1) < 0.002:
                break
            rn = (cur[used] - c) @ n
            stretched = c + np.outer(ra * sa, a) + np.outer(rb * sb, b) + np.outer(rn, n)
            cur[used], _ = closest_on_triangles(stretched, tgt_v, tgt_f)
        w = vertex_areas(cur, pf)[used]
        c, a, b, n = plane_frame(cur[used], w, hax, target["along"])
        ra, rb = (cur[used] - c) @ a, (cur[used] - c) @ b
        rh = (cur[used] - c) @ hax
        print(f"   registered size: area {area0:.0f} mm2; final {ra.max() - ra.min():.1f} x {rb.max() - rb.min():.1f} mm "
              f"(target {target['length']:.1f} x {target['width']:.1f}), along the humerus {rh.max() - rh.min():.1f} mm, area {w.sum():.0f} mm2")
        # resample to cells
        tri = cur[pf]
        cent = tri.mean(axis=1)
        tarea = 0.5 * np.linalg.norm(np.cross(tri[:, 1] - tri[:, 0], tri[:, 2] - tri[:, 0]), axis=1)
        key = np.floor(cent / CELL_MM).astype(np.int64)
        cells = {}
        for k, area in zip(map(tuple, key), range(len(tarea))):
            cells.setdefault(k, []).append(area)
        points, areas = [], []
        for k in sorted(cells):
            js = np.array(cells[k])
            aa = tarea[js]
            if aa.sum() <= 0:
                continue
            points.append([round(float(x) * 1e-3, 7) for x in (cent[js] * aa[:, None]).sum(axis=0) / aa.sum()])
            areas.append(float(f"{aa.sum() * 1e-6:.4e}"))
        centre = np.array(points).T @ np.array(areas) / sum(areas)
        print(f"   {len(points)} cells, centre {np.round(centre * 1e3, 1)} mm")
        out["footprints"][muscle] = {
            "source_patch": f"MeshFiles.zip {H}{patch_name}.obj, with {H}{bone_name}.obj",
            "registration": {"rms_mm": round(rms, 2), "median_mm": round(med, 2), "scale": round(float(s), 4),
                             "mirrored": bool(mirror)},
            "patch_gap_median_mm": round(float(np.median(gap)), 2),
            "size_mm": [round(float(ra.max() - ra.min()), 1), round(float(rb.max() - rb.min()), 1)],
            "area_mm2": round(float(w.sum()), 0),
            "scaled_to": target["note"],
            "points": points,
            "areas": areas,
        }
    text = json.dumps(out, indent=1) + "\n"
    if write:
        os.makedirs(os.path.dirname(OUT), exist_ok=True)
        with open(OUT, "w") as fh:
            fh.write(text)
        print(f"wrote {OUT}")
    else:
        same = os.path.exists(OUT) and open(OUT).read() == text
        print("committed file matches" if same else "committed file DIFFERS (run with --write)")
        if not same:
            sys.exit(1)


if __name__ == "__main__":
    main()
