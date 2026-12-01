#!/usr/bin/env python3
"""R54a: van Beesel 2025's human humeral footprints (specimen 36, a man of 81 y) read in a head frame that can be
built on any humerus: the head's sphere, its articular axis and the shaft's axis.

    .tools/seg-env/bin/python -I tools/research/r54a/vanbeesel_head.py <worktree root> <MeshFiles.zip>

The archive (Zenodo 14063538, CC BY 4.0, `vanbeesel2025`; sha256 checked as shoulder round 4 checks it) is
untrusted data: it is read in memory with zipfile, parsed as text and never extracted or executed. Only derived
numbers are written (tools/research/r54a/out/vanbeesel_head.json).

Rules (constructed; the same as head_axis.py where they overlap):
- Shaft axis: the principal axis of the whole humerus mesh, pointing to the end that holds the head.
- Head sphere and articular cap: head_axis.py's rules (sphere on the proximal 30 mm, refitted on points within
  1.5 mm; the axis whose smallest sector margin is largest).
- Clock about the articular axis: 12 o'clock the shaft's superior direction projected on the plane square to the
  axis; 3 o'clock the side the subscapularis footprint lies on (anterior). The specimen's side is not stated, so
  the anterior side is taken from the anatomy, which also fixes the clock's sense for a right shoulder (judged).
- Each footprint: its area-weighted centroid, projected radially onto the bone; its angle from the articular axis
  and its clock; the angular range of its vertices from the axis (its medial and lateral reach); its distance
  beyond the cap's margin along the surface, (angle - margin) x radius (an arc-length estimate on the sphere).
- Also given in the shaft frame: height above GH along the shaft axis and the horizontal distance from GH.
"""
import hashlib
import io
import json
import sys
import zipfile
from pathlib import Path

import numpy as np

MESH_SHA = "1a48a1aa181694b2c42f85549c0e3323da867d3793fee3273a63215551cfc8b7"
H = "36-Homo-sapiens/"
FEET = [("supraspinatus", "Supraspin_Humerus", "Humerus_SupraInfraTerMin"),
        ("infraspinatus", "Infraspin_Humerus", "Humerus_SupraInfraTerMin"),
        ("teres_minor", "TeresMin_Humerus", "Humerus_SupraInfraTerMin"),
        ("subscapularis", "Subscapularis_humerus", "Humerus_subscap"),
        ("teres_major", "TeresMajor_Humerus", "Humerus_TerMaj")]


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


def unit(v):
    return v / np.linalg.norm(v)


def fit_sphere(p):
    a = np.c_[2 * p, np.ones(len(p))]
    x = np.linalg.lstsq(a, (p ** 2).sum(1), rcond=None)[0]
    return x[:3], float(np.sqrt(x[3] + x[:3] @ x[:3]))


def head_frame(v, sub_centroid):
    c0 = v.mean(0)
    w, vecs = np.linalg.eigh(np.cov((v - c0).T))
    sup = vecs[:, np.argmax(w)]
    h = (v - c0) @ sup
    # the head's end is the end whose top 30 mm fits a sphere best
    best = None
    for s in (sup, -sup):
        hh = (v - c0) @ s
        sel = v[hh > hh.max() - 30.0]
        c, r = fit_sphere(sel)
        res = np.abs(np.linalg.norm(sel - c, axis=1) - r).mean()
        if best is None or res < best[0]:
            best = (res, s)
    sup = best[1]
    h = (v - c0) @ sup
    top = h.max()
    sub = np.random.default_rng(1)
    sel = v[h > top - 30.0]
    if len(sel) > 30000:
        sel = sel[sub.choice(len(sel), 30000, replace=False)]
    c, r = fit_sphere(sel)
    for _ in range(8):
        d = np.abs(np.linalg.norm(sel - c, axis=1) - r)
        c, r = fit_sphere(sel[d < 1.5])
    inl = sel[np.abs(np.linalg.norm(sel - c, axis=1) - r) < 1.5]
    near = v[h > top - 50.0]
    if len(near) > 20000:
        near = near[sub.choice(len(near), 20000, replace=False)]
    rel = near - c
    dist = np.linalg.norm(rel, axis=1)
    on = np.abs(dist - r) < 1.0
    dirs_all = rel / dist[:, None]
    start = unit(((inl - c) / np.linalg.norm(inl - c, axis=1)[:, None]).mean(0))
    rng = np.random.default_rng(0)
    trials = [start] + [u for u in (unit(rng.normal(size=3)) for _ in range(3000)) if u @ start > np.cos(np.radians(60))]
    # anterior: the subscapularis footprint's side
    ant_hint = sub_centroid - c

    def margins(axis):
        ang = np.degrees(np.arccos(np.clip(dirs_all @ axis, -1, 1)))
        twelve = unit(sup - (sup @ axis) * axis)
        three = np.cross(axis, twelve)
        sector = ((np.degrees(np.arctan2(dirs_all @ three, dirs_all @ twelve)) % 360.0) // 30).astype(int)
        out = []
        for s in range(12):
            m = sector == s
            edge = 140.0
            for a0 in np.arange(0.0, 140.0, 2.5):
                ring = m & (ang >= a0) & (ang < a0 + 2.5)
                if ring.sum() >= 3 and on[ring].mean() < 0.5:
                    edge = a0
                    break
            out.append(edge)
        return np.array(out)

    best = None
    for axis in trials:
        mg = margins(axis)
        key = (mg.min(), mg.mean())
        if best is None or key > best[0]:
            best = (key, axis, mg)
    axis, mg = best[1], best[2]
    twelve = unit(sup - (sup @ axis) * axis)
    three = np.cross(axis, twelve)
    if three @ ant_hint < 0:
        three = -three
    incl = float(np.degrees(np.arccos(np.clip(axis @ -sup, -1, 1))))
    return {"centre": c, "radius": r, "axis": axis, "twelve": twelve, "three": three, "sup": sup,
            "sector_margins_deg": mg.tolist(), "cap_margin_mean_deg": float(mg.mean()),
            "neck_shaft_angle_deg": incl, "length_mm": float(h.max() - h.min())}


def on_head(p, hd):
    r = p - hd["centre"]
    u = unit(r)
    ang = float(np.degrees(np.arccos(np.clip(u @ hd["axis"], -1, 1))))
    flat = u - (u @ hd["axis"]) * hd["axis"]
    clock = (np.degrees(np.arctan2(flat @ hd["three"], flat @ hd["twelve"])) / 30.0) % 12.0
    return ang, float(clock)


def area_centroid(v, f):
    a, b, c = v[f[:, 0]], v[f[:, 1]], v[f[:, 2]]
    ar = 0.5 * np.linalg.norm(np.cross(b - a, c - a), axis=1)
    return ((a + b + c) / 3.0 * ar[:, None]).sum(0) / ar.sum(), float(ar.sum())


def main():
    root = Path(sys.argv[1]).resolve()
    raw = Path(sys.argv[2]).read_bytes()
    if hashlib.sha256(raw).hexdigest() != MESH_SHA:
        raise SystemExit("MeshFiles.zip: unexpected sha256")
    z = zipfile.ZipFile(io.BytesIO(raw))
    meshes = {}

    def mesh(name):
        if name not in meshes:
            meshes[name] = parse_obj(z.read(H + name + ".obj"))
        return meshes[name]

    sub_v, sub_f = mesh("Subscapularis_humerus")
    sub_c, _ = area_centroid(sub_v, sub_f)
    out = {"note": "written by tools/research/r54a/vanbeesel_head.py; vanbeesel2025 specimen 36 (man, 81 y); "
                   "derived values; rules in the docstring", "humeri": {}, "footprints": {}}
    heads = {}
    for hum in sorted({f[2] for f in FEET}):
        v, f = mesh(hum)
        # each humerus copy gets its own frame; the subscapularis hint is carried by nearest-point when the copy
        # differs (the copies are of one bone, scanned with different footprints)
        heads[hum] = head_frame(v, sub_c)
        hd = heads[hum]
        out["humeri"][hum] = {k: (x.tolist() if isinstance(x, np.ndarray) else x) for k, x in hd.items()
                              if k in ("radius", "sector_margins_deg", "cap_margin_mean_deg", "neck_shaft_angle_deg",
                                       "length_mm")}
    for name, foot, hum in FEET:
        v, f = mesh(foot)
        hd = heads[hum]
        c, area = area_centroid(v, f)
        hv, _ = mesh(hum)
        # project the centroid onto the bone: the bone vertex nearest the ray from the head centre through it
        u = unit(c - hd["centre"])
        rel = hv - hd["centre"]
        along = rel @ u
        perp = np.linalg.norm(rel - np.outer(along, u), axis=1)
        cand = np.where((along > 0) & (perp < 1.5))[0]
        on_bone = hv[cand[np.argmax(along[cand])]] if len(cand) else c
        ang, clock = on_head(on_bone, hd)
        angs = np.array([on_head(p, hd)[0] for p in v])
        clocks = np.array([on_head(p, hd)[1] for p in v])
        r = on_bone - hd["centre"]
        out["footprints"][name] = {
            "area_mm2": area, "centroid_from_axis_deg": ang, "centroid_clock": clock,
            "from_axis_range_deg": [float(np.percentile(angs, 2)), float(np.percentile(angs, 98))],
            "clock_range": [float(np.percentile(clocks, 2)), float(np.percentile(clocks, 98))],
            "centroid_beyond_margin_mm": (ang - hd["cap_margin_mean_deg"]) * np.pi / 180 * hd["radius"],
            "medial_edge_beyond_margin_mm": (float(np.percentile(angs, 2)) - hd["cap_margin_mean_deg"]) * np.pi / 180 * hd["radius"],
            "height_above_centre_mm": float(r @ hd["sup"]),
            "horizontal_from_centre_mm": float(np.linalg.norm(r - (r @ hd["sup"]) * hd["sup"])),
            "from_centre_mm": float(np.linalg.norm(r)),
            "height_fraction_of_length": float(r @ hd["sup"]) / hd["length_mm"],
        }
    (root / "tools/research/r54a/out").mkdir(parents=True, exist_ok=True)
    (root / "tools/research/r54a/out/vanbeesel_head.json").write_text(json.dumps(out, indent=1) + "\n")
    for k, h in out["humeri"].items():
        print(f"{k}: radius {h['radius']:.2f}, cap margin {h['cap_margin_mean_deg']:.1f} {[round(x) for x in h['sector_margins_deg']]}, "
              f"neck-shaft {h['neck_shaft_angle_deg']:.1f}, length {h['length_mm']:.1f}")
    for k, fp in out["footprints"].items():
        print(f"  {k:14s} area {fp['area_mm2']:6.1f} axis {fp['centroid_from_axis_deg']:6.1f} "
              f"[{fp['from_axis_range_deg'][0]:.0f}-{fp['from_axis_range_deg'][1]:.0f}] clock {fp['centroid_clock']:5.2f} "
              f"[{fp['clock_range'][0]:.1f}-{fp['clock_range'][1]:.1f}] beyond margin {fp['centroid_beyond_margin_mm']:5.1f} "
              f"(medial edge {fp['medial_edge_beyond_margin_mm']:5.1f}) height {fp['height_above_centre_mm']:6.1f} "
              f"horiz {fp['horizontal_from_centre_mm']:5.1f} |r| {fp['from_centre_mm']:5.1f}")


if __name__ == "__main__":
    main()
