#!/usr/bin/env python3
"""R54a: the humeral head's articular axis and margin on the atlas humerus as drawn and on the mean humerus, and
where the model's capsule ends and cuff insertions lie against them.

    .tools/seg-env/bin/python -I tools/research/r54a/head_axis.py <worktree root>

Inputs (committed): models/imaging/multis-invitro/shape/stage3/humerus_atlas_map.ply and atlas_map.json,
models/arm/arm.json.

Rules (constructed):
- Head sphere: own-mesh stage 1's rule (a sphere fitted to the proximal 30 mm of the bone along the humeral frame's
  superior axis, refitted 8 times on the points within 1.5 mm of it). The fitted centre is checked against the
  landmark GH (stage 3's value).
- Articular axis: the mean of the unit directions from the centre to the final inliers (the articular surface is the
  part of the proximal humerus that is a sphere; the tuberosities and neck fall off it).
- Margin: the angle from the axis within which a given share of the inliers lie (90, 95 and 99 per cent), read
  against the measured half arc of the head, 75.9 degrees coronal and 76.0 transverse (zhang2023, CT, 80 humeri, the
  sexes weighted equally, our arithmetic: half of (151.28 + 152.35) / 2 and of (152.36 + 151.71) / 2).
- Clock on the head (constructed after dekker2020's humeral clockface, 12 superior and 3 anterior on a right
  shoulder): angles about the articular axis, 12 o'clock the humeral frame's superior axis projected on the plane
  square to the articular axis, 3 o'clock anterior.
- Head inclination and retroversion of the axis in the humeral frame, for the record.

Writes tools/research/r54a/out/head_axis.json and prints a table.
"""
import json
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
from delft_sites import STAGE3, humerus_frame, read_ply, carry, unit  # noqa: E402


def fit_sphere(p):
    a = np.c_[2 * p, np.ones(len(p))]
    b = (p ** 2).sum(1)
    x = np.linalg.lstsq(a, b, rcond=None)[0]
    c = x[:3]
    return c, float(np.sqrt(x[3] + c @ c))


def head(points, lm):
    sup, ant, lat, length = humerus_frame(lm)
    h = (points - lm["GH"]) @ sup
    top = h.max()
    sel = points[h > top - 30.0]
    c, r = fit_sphere(sel)
    for _ in range(8):
        d = np.abs(np.linalg.norm(sel - c, axis=1) - r)
        inl = sel[d < 1.5]
        c, r = fit_sphere(inl)
    d = np.abs(np.linalg.norm(sel - c, axis=1) - r)
    inl = sel[d < 1.5]
    # The articular cap: for a trial axis, each of 12 sectors about it has a margin, the first 2.5-degree ring
    # (outwards from the axis) in which fewer than half of the bone's points within 50 mm of the top lie within
    # 1 mm of the sphere. The axis is the one, among directions within 60 degrees of the inliers' mean direction,
    # whose smallest sector margin is largest (the cap the sphere covers evenly); ties go to the larger mean.
    near = points[(h > top - 50.0)]
    rel = near - c
    dist = np.linalg.norm(rel, axis=1)
    on = np.abs(dist - r) < 1.0
    dirs_all = rel / dist[:, None]
    start = unit(((inl - c) / np.linalg.norm(inl - c, axis=1)[:, None]).mean(0))
    rng = np.random.default_rng(0)
    trials = [start]
    for _ in range(3000):
        v = unit(rng.normal(size=3))
        if v @ start > np.cos(np.radians(60)):
            trials.append(v)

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
    axis, sector_margins = best[1], best[2]
    dirs = (inl - c) / np.linalg.norm(inl - c, axis=1)[:, None]
    ang = np.degrees(np.arccos(np.clip(dirs @ axis, -1, 1)))
    twelve = unit(sup - (sup @ axis) * axis)
    three = np.cross(axis, twelve)
    if three @ ant < 0:
        three = -three
    inclination = float(np.degrees(np.arccos(np.clip(axis @ -sup, -1, 1))))  # angle of the axis from the shaft's distal direction
    flat = axis - (axis @ sup) * sup
    retro = float(np.degrees(np.arctan2(-(flat @ ant), -(flat @ lat))))  # 0 = medial; positive = posterior
    return {"centre": c, "radius": r, "axis": axis, "twelve": twelve, "three": three, "inliers": len(inl),
            "margin_deg": {q: float(np.percentile(ang, q)) for q in (90, 95, 99)},
            "sector_margins_deg": [float(x) for x in sector_margins], "cap_margin_mean_deg": float(sector_margins.mean()),
            "centre_to_GH_mm": float(np.linalg.norm(c - lm["GH"])),
            "neck_shaft_angle_deg": 180.0 - inclination if inclination < 90 else inclination,
            "axis_from_medial_towards_posterior_deg": retro}


def on_head(p, hd):
    r = p - hd["centre"]
    u = unit(r)
    ang = float(np.degrees(np.arccos(np.clip(u @ hd["axis"], -1, 1))))
    flat = u - (u @ hd["axis"]) * hd["axis"]
    clock = (np.degrees(np.arctan2(flat @ hd["three"], flat @ hd["twelve"])) / 30.0) % 12.0
    margin = hd["sector_margins_deg"][int(clock) % 12] if "sector_margins_deg" in hd else float("nan")
    return {"from_axis_deg": ang, "clock": float(clock), "from_centre_mm": float(np.linalg.norm(r)),
            "beyond_sphere_mm": float(np.linalg.norm(r) - hd["radius"]),
            "sector_margin_deg": float(margin),
            "beyond_margin_mm": float((ang - margin) * np.pi / 180.0 * hd["radius"])}


def main():
    root = Path(sys.argv[1]).resolve()
    amap = json.loads((root / STAGE3 / "atlas_map.json").read_text())
    arm = json.loads((root / "models/arm/arm.json").read_text())
    lm = {"atlas": {}, "mean": {}}
    for b, v in amap["bones"].items():
        for name, pair in v["landmarks_world_mm"].items():
            for k in ("atlas", "mean"):
                lm[k][name] = np.array(pair[k])
    drawn, mean = read_ply(root / STAGE3 / "humerus_atlas_map.ply")
    heads = {"atlas": head(drawn, lm["atlas"]), "mean": head(mean, lm["mean"])}
    out = {"note": "written by tools/research/r54a/head_axis.py; mm and degrees; rules in the docstring", "heads": {},
           "model_capsule": [], "model_humeral": []}
    for k, hd in heads.items():
        out["heads"][k] = {"radius_mm": hd["radius"], "centre_to_GH_mm": hd["centre_to_GH_mm"], "inliers": hd["inliers"],
                           "margin_deg": hd["margin_deg"], "sector_margins_deg": hd["sector_margins_deg"], "cap_margin_mean_deg": hd["cap_margin_mean_deg"], "neck_shaft_angle_deg": hd["neck_shaft_angle_deg"],
                           "axis_from_medial_towards_posterior_deg": hd["axis_from_medial_towards_posterior_deg"],
                           "axis": hd["axis"].tolist(), "centre": hd["centre"].tolist()}
    for c in arm["girdle"]["capsule"]:
        p = 1e3 * np.array(c["humerus"])
        q, _ = carry(p, drawn, mean)
        out["model_capsule"].append({"line": c["name"], "atlas": on_head(p, heads["atlas"]), "mean": on_head(q, heads["mean"])})
    for m in arm["muscles"]:
        pts = m["points"]
        if pts[-1]["body"] != "humerus":
            continue
        p = 1e3 * np.array(pts[-1]["at"])
        if np.linalg.norm(p - lm["atlas"]["GH"]) > 45.0:
            continue
        q, _ = carry(p, drawn, mean)
        out["model_humeral"].append({"muscle": m["name"], "atlas": on_head(p, heads["atlas"]), "mean": on_head(q, heads["mean"])})
    # The deposit's head-region centroids placed as sites.rs would place them (GH + offsets in the humeral frame,
    # then the bone's nearest vertex), read against the articular cap (R44a section 3's surface check).
    out["placed"] = []
    compare = root / "tools/research/r54a/out/compare.json"
    if compare.exists():
        cmp = json.loads(compare.read_text())
        for name in ("supraspinatus", "infraspinatus", "teres_minor", "subscapularis"):
            s = cmp["humeral"][name]["stat"]
            row = {"site": name}
            for k, pts in (("atlas", drawn), ("mean", mean)):
                sup, ant, lat, _ = humerus_frame(lm[k])
                t = lm[k]["GH"] + sup * s["proximal"]["sex_equal"] + ant * s["anterior"]["sex_equal"] \
                    + lat * s["lateral"]["sex_equal"]
                i = int(np.argmin(np.linalg.norm(pts - t, axis=1)))
                row[k] = {"target_off_bone_mm": float(np.linalg.norm(pts[i] - t)), "placed": on_head(pts[i], heads[k]),
                          "target": on_head(t, heads[k])}
            out["placed"].append(row)
    (root / "tools/research/r54a/out").mkdir(parents=True, exist_ok=True)
    (root / "tools/research/r54a/out/head_axis.json").write_text(json.dumps(out, indent=1) + "\n")
    for k, h in out["heads"].items():
        print(f"{k}: radius {h['radius_mm']:.2f} mm, centre {h['centre_to_GH_mm']:.2f} mm from GH, inliers {h['inliers']}, "
              f"cap margin by sector {[round(x) for x in h['sector_margins_deg']]} mean {h['cap_margin_mean_deg']:.1f} deg, "
              f"neck-shaft {h['neck_shaft_angle_deg']:.1f} deg, axis {h['axis_from_medial_towards_posterior_deg']:.1f} deg "
              f"from medial towards posterior")
    print("capsule humeral ends: from the articular axis (deg), clock, beyond the sphere (mm): atlas | mean")
    for r in out["model_capsule"]:
        a, b = r["atlas"], r["mean"]
        print(f"  {r['line']:34s} {a['from_axis_deg']:6.1f} {a['clock']:5.2f} {a['beyond_sphere_mm']:5.1f} "
              f"margin+{a['beyond_margin_mm']:5.1f} | {b['from_axis_deg']:6.1f} {b['clock']:5.2f} {b['beyond_sphere_mm']:5.1f} "
              f"margin+{b['beyond_margin_mm']:5.1f}")
    print("cuff and head-region insertions:")
    for r in out["model_humeral"]:
        a, b = r["atlas"], r["mean"]
        print(f"  {r['muscle']:34s} {a['from_axis_deg']:6.1f} {a['clock']:5.2f} {a['beyond_sphere_mm']:5.1f} "
              f"margin+{a['beyond_margin_mm']:5.1f} | {b['from_axis_deg']:6.1f} {b['clock']:5.2f} {b['beyond_sphere_mm']:5.1f} "
              f"margin+{b['beyond_margin_mm']:5.1f}")
    print("deposit head-region centroids placed by sites.rs's rule: off bone (mm), from axis (deg), clock: atlas | mean")
    for r in out["placed"]:
        a, b = r["atlas"], r["mean"]
        print(f"  {r['site']:20s} {a['target_off_bone_mm']:5.1f} {a['placed']['from_axis_deg']:6.1f} {a['placed']['clock']:5.2f} | "
              f"{b['target_off_bone_mm']:5.1f} {b['placed']['from_axis_deg']:6.1f} {b['placed']['clock']:5.2f}")


if __name__ == "__main__":
    main()
