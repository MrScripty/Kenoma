"""Joint round 8: the humerus's trochlea and capitellum across the joint,
atlas against the MULTIS CT humeri.

The question (joint round 7, section 3): the model's trochlea is the atlas's
fitted profile between the crest of the medial flange and the crest of the
lateral ridge; beyond the lateral crest it is a constructed continuation.
The MULTIS notch reaches 1.0-1.35 r0 lateral of the groove (r0 the groove's
bony radius); the model's 0.67 r0. Is the atlas humerus itself narrower
laterally, or does the model's profile stop short of what the atlas shows?

Method (computed here):
- Atlas: the humerus of BodyParts3D 4.0 (FJ3368), its triangles sampled
  0.25 mm apart (the mesh's vertices are about 2 mm apart), in the frame of
  models/arm/elbow-seated.json (the humerus is not moved by the seating). Its
  vertices are binned by position s along the fitted trochlear axis (1 mm
  sections, +/-0.5 mm) and by angle theta about it in the humerus's own
  frame (0 anterior, -90 distal, -180 posterior; from the definition's
  anterior and proximal slide axes). The articular proxy: vertices within
  PROXY mm of the seated ulna's or of the radius's vertices (the radius
  carried with the ulna's seating move), as jr7's CT proxy takes humeral
  surface within 4 mm of the ulna or the radius (the atlas leaves a joint
  space 1-1.7 mm wider than cartilage, so the atlas proxy is 2 mm wider).
- MULTIS: jr7's ray maps (ct_notch_map.py, d<donor>_map.npz): per 1 mm
  section about each donor's fitted axis, the humeral bone's outer radius in
  1 degree bins, angle measured from the ulnar shaft's distal direction
  towards anterior. The elbows were scanned straight (jr7), so the ulnar
  shaft stands for the humerus's distal direction: theta = phi - 90.
- In each, per section and sector (anterior-inferior -60..0, inferior
  -120..-60, posterior-inferior -180..-120 degrees), the median radius. The
  groove is the section of least inferior radius between the flanges; r0 its
  radius. s is then measured from the groove, lateral positive, in mm and in
  r0.
- The notch's extent on MULTIS (sections whose notch arc is at least 90
  degrees), from the same maps.

Run: python3 -I humerus_profile.py <worktree root> <out.csv> <d005_map.npz> ...
numpy needed.
"""
import csv
import json
import math
import sys
from pathlib import Path

import numpy as np

PROXY = 6.0e-3
SPACING = 0.25e-3
SECTORS = {"anterior_inferior": (-60.0, 0.0), "inferior": (-120.0, -60.0), "posterior_inferior": (-180.0, -120.0)}


def load_obj(path, faces=False):
    vs, fs = [], []
    for line in Path(path).read_text().splitlines():
        p = line.split()
        if p and p[0] == "v":
            vs.append([float(t) for t in p[1:4]])
        elif p and p[0] == "f":
            fs.append([int(t.split("/")[0]) - 1 for t in p[1:4]])
    a = np.array(vs)
    # Atlas axes (mm) to world axes (m): (x, y, z) -> (-y, z, -x), as the builder.
    world = np.c_[-a[:, 1], a[:, 2], -a[:, 0]] * 1e-3
    return (world, np.array(fs)) if faces else world


def sample_surface(vs, fs, keep, spacing=SPACING):
    """Points over the triangles with a vertex in keep, about spacing apart
    (barycentric grid), so that the coarse atlas mesh (vertices about 2 mm
    apart) is read as a surface, not as its vertices."""
    out = []
    for f in fs[keep[fs].any(axis=1)]:
        a, b, c = vs[f]
        n = int(np.ceil(max(np.linalg.norm(b - a), np.linalg.norm(c - a), np.linalg.norm(c - b)) / spacing))
        for i in range(n + 1):
            for j in range(n + 1 - i):
                u, v = i / n, j / n
                out.append(a + u * (b - a) + v * (c - a))
    return np.array(out)


def near(points, others, reach):
    """Mask of points within reach of any of others (grid hashing)."""
    cell = reach
    keys = {}
    for i, q in enumerate(np.floor(others / cell).astype(int)):
        keys.setdefault(tuple(q), []).append(i)
    out = np.zeros(len(points), bool)
    for i, p in enumerate(points):
        c = np.floor(p / cell).astype(int)
        for dx in (-1, 0, 1):
            for dy in (-1, 0, 1):
                for dz in (-1, 0, 1):
                    for j in keys.get((c[0] + dx, c[1] + dy, c[2] + dz), ()):
                        if np.sum((p - others[j]) ** 2) < reach * reach:
                            out[i] = True
                            break
                    if out[i]:
                        break
                if out[i]:
                    break
            if out[i]:
                break
    return out


def profile_rows(name, s, theta, r, groove_window):
    """Median radius per 1 mm section and sector; s in mm (lateral +)."""
    rows = []
    lo, hi = math.floor(s.min()), math.ceil(s.max())
    table = {}
    for sc in range(lo, hi + 1):
        sel = np.abs(s - sc) <= 0.5
        for sector, (a, b) in SECTORS.items():
            m = sel & (theta >= a) & (theta < b)
            if m.sum() >= 3:
                table[(sc, sector)] = (float(np.median(r[m])), int(m.sum()))
    inferior = [(sc, table[(sc, "inferior")][0]) for sc in range(lo, hi + 1)
                if (sc, "inferior") in table and groove_window[0] <= sc <= groove_window[1]]
    groove_s, r0 = min(inferior, key=lambda t: t[1])
    for (sc, sector), (radius, count) in sorted(table.items()):
        rows.append(dict(source=name, sector=sector, s_from_groove_mm=sc - groove_s,
                         s_in_r0=round((sc - groove_s) / r0, 3), radius_mm=round(radius, 2),
                         radius_in_r0=round(radius / r0, 3), count=count, r0_mm=round(r0, 2)))
    return rows, groove_s, r0


def atlas(root):
    seated = json.loads((root / "models/arm/elbow-seated.json").read_text())
    h = seated["humeroulnar"]
    axis = np.array(h["axis"]) / np.linalg.norm(h["axis"])
    point = np.array(h["axis_point"])
    anterior = np.array(seated["joints"][0]["axis"])
    anterior = anterior - axis * (anterior @ axis)
    anterior /= np.linalg.norm(anterior)
    proximal = np.cross(axis, anterior)
    if proximal @ np.array(seated["joints"][1]["axis"]) < 0:
        proximal = -proximal
    base = root / "models/atlas/bodyparts3d/original/release4.0_isa_obj99"
    hum_v, hum_f = load_obj(base / "FJ3368.obj", faces=True)
    seat = seated["seating"]["ulna"]
    rot, tr = np.array(seat["rotation"]), np.array(seat["translation"])
    ulna = load_obj(base / "FJ3391.obj") @ rot.T + tr
    radius = load_obj(base / "FJ3349.obj") @ rot.T + tr + np.array(seated["seating"]["radius_slide"])
    rel = hum_v - point
    s = rel @ axis
    r = np.linalg.norm(rel - np.outer(s, axis), axis=1)
    hum = sample_surface(hum_v, hum_f, (np.abs(s) < 0.04) & (r < 0.025))
    rel = hum - point
    s = rel @ axis
    radial = rel - np.outer(s, axis)
    r = np.linalg.norm(radial, axis=1)
    theta = np.degrees(np.arctan2(radial @ proximal, radial @ anterior))
    close = (np.abs(s) < 0.04) & (r < 0.025)
    mask = close.copy()
    mask[close] = near(hum[close], np.r_[ulna, radius], PROXY)
    # Model's own numbers for the report.
    model = dict(profile_range_mm=[1e3 * (h["profile_centre"] - h["profile_half_width"]),
                                   1e3 * (h["profile_centre"] + h["profile_half_width"])],
                 notch_along_mm=[1e3 * v for v in h["notch_along"]])
    hr = seated["humeroradial"]
    model["capitellum_centre_along_mm"] = 1e3 * float((np.array(hr["centre"]) - point) @ axis)
    model["capitellum_radius_cartilage_mm"] = 1e3 * hr["radius"]
    return 1e3 * s[mask], theta[mask], 1e3 * r[mask], model


def multis(path):
    m = np.load(path)
    lat = float(m["lateral"])
    s_list, th_list, r_list = [], [], []
    for sc, hr in zip(m["s"], m["hum_r"]):
        ok = np.isfinite(hr)
        phi = np.arange(360)[ok] - 180 + 0.5
        theta = (phi - 90.0 + 180.0) % 360.0 - 180.0
        s_list.append(np.full(ok.sum(), sc * lat))
        th_list.append(theta)
        r_list.append(hr[ok])
    notch = []
    for sc, co, ol, r0 in zip(m["s"], m["coronoid"], m["olecranon"], m["r0"]):
        notch.append((float(sc * lat), int(co - ol + 1), float(r0)))
    return np.concatenate(s_list), np.concatenate(th_list), np.concatenate(r_list), notch


def main():
    root, out = Path(sys.argv[1]), sys.argv[2]
    rows = []
    s, th, r, model = atlas(root)
    # The atlas groove lies between the model's crests (profile range, mm).
    lo, hi = model["profile_range_mm"]
    arows, ag, ar0 = profile_rows("atlas", s, th, r, (lo + 3, hi - 3))
    rows += arows
    print(f"atlas: groove at s = {ag:+.0f} mm (axis frame), r0 = {ar0:.2f} mm; model profile range "
          f"{lo:+.2f}..{hi:+.2f} mm = {(lo - ag) / ar0:+.2f}..{(hi - ag) / ar0:+.2f} r0; capitellum centre "
          f"{model['capitellum_centre_along_mm'] - ag:+.1f} mm from the groove "
          f"({(model['capitellum_centre_along_mm'] - ag) / ar0:+.2f} r0), radius {model['capitellum_radius_cartilage_mm']:.2f} mm with cartilage")
    for path in sys.argv[3:]:
        donor = Path(path).stem.split("_")[0]
        s, th, r, notch = multis(path)
        # The groove: least inferior radius where the notch is at least 140 degrees.
        full = [n[0] for n in notch if n[1] >= 140]
        mrows, mg, mr0 = profile_rows(donor, s, th, r, (min(full), max(full)))
        rows += mrows
        wide = [n[0] for n in notch if n[1] >= 90]
        print(f"{donor}: groove at s = {mg:+.0f} mm, humeral r0 = {mr0:.2f} mm; notch (arcs >= 90) from "
              f"{(min(wide) - mg) / mr0:+.2f} to {(max(wide) - mg) / mr0:+.2f} humeral r0")
    with open(out, "w", newline="") as f:
        w = csv.DictWriter(f, fieldnames=list(rows[0].keys()))
        w.writeheader()
        w.writerows(rows)
    # Side by side: inferior and posterior-inferior radius / r0 against s / r0.
    by = {}
    for row in rows:
        by.setdefault((row["source"], row["sector"]), []).append(row)
    for sector in SECTORS:
        print(f"\n{sector}: radius / r0 at s / r0 (lateral +)")
        grid = np.round(np.arange(-1.6, 2.41, 0.2), 1)
        print("s/r0   " + " ".join(f"{g:+5.1f}" for g in grid))
        for source in ["atlas"] + [Path(p).stem.split("_")[0] for p in sys.argv[3:]]:
            pts = sorted(by.get((source, sector), []), key=lambda t: t["s_in_r0"])
            if not pts:
                continue
            x = np.array([p["s_in_r0"] for p in pts])
            y = np.array([p["radius_in_r0"] for p in pts])
            vals = [np.interp(g, x, y) if x.min() <= g <= x.max() else float("nan") for g in grid]
            print(f"{source:6s} " + " ".join(f"{v:5.2f}" if np.isfinite(v) else "    -" for v in vals))


if __name__ == "__main__":
    main()
