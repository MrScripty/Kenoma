#!/usr/bin/env python3
"""R44a: elbow levers of straight lines between the attachments, atlas against mean, and the biceps with its
insertion put where the measurements put it on the mean radius.

    .tools/seg-env/bin/python -I tools/research/r44a/levers.py <worktree root>

Run `attachments.py` first (it writes `out/attachments.json`). Constructed rule, not the builder's path: each
muscle is the straight line from its last attachment above the elbow to its first below it; the forearm points
turn about the line through the capitellum and trochlea centres (atlas or mean, `atlas_map.json`), from the drawn
posture (the model's `reference_angle`, 12.0 degrees) to 0-140 degrees; the moment arm is
s u . (r x f), s the flexing sense of the turn about u (so flexion is positive), with r from the axis to the forearm point and f the unit pull towards the upper point (flexion
positive). No wrapping surface acts, so values near full extension (where the builder wraps the path round the
elbow) are not comparable; the peaks of the flexors lie at 80-120 degrees, where a straight line clears the
humerus (judgement). The forearm keeps its drawn rotation (-7.6 degrees from the model's mid-rotation).

Writes `out/levers.json` and prints a table.
"""
import json
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
import attachments as A  # noqa: E402

MUSCLES = ["biceps_long", "brachialis", "brachioradialis", "pronator_teres", "extensor_carpi_radialis_longus",
           "triceps_long", "triceps_lateral", "triceps_medial", "anconeus"]
FOREARM = ("ulna", "radius")


def rot(u, a):
    u = A.unit(u)
    k = np.array([[0, -u[2], u[1]], [u[2], 0, -u[0]], [-u[1], u[0], 0]])
    return np.eye(3) + np.sin(a) * k + (1 - np.cos(a)) * k @ k


def curve(upper, lower, ax, theta0, sign):
    a, b = ax["capitellum_centre"], ax["trochlea_centre"]
    u = A.unit(b - a)
    out = []
    for th in range(0, 141):
        R = rot(u, sign * np.radians(th - theta0))
        q = a + R @ (lower - a)
        f = A.unit(upper - q)
        out.append(sign * float(np.dot(u, np.cross(q - a, f))))  # torque about the flexing sense: flexion positive
    return np.array(out)


def main():
    root = Path(sys.argv[1]).resolve()
    arm = json.loads((root / "models/arm/arm.json").read_text())
    amap = json.loads((root / A.STAGE3 / "atlas_map.json").read_text())
    att = json.loads((root / "tools/research/r44a/out/attachments.json").read_text())
    ax = {k: {n: np.array(x) for n, x in amap["elbow_axis_world_mm"][k].items()} for k in ("atlas", "mean")}
    elbow = next(b for b in arm["bodies"] if b["name"] == "ulna")["joints"][0]
    theta0 = np.degrees(elbow["reference_angle"])
    # flexion turns the forearm's distal end forward (+x): pick the sign that does
    lm_us = np.array(amap["bones"]["ulna"]["landmarks_world_mm"]["US"]["atlas"])
    a = ax["atlas"]["capitellum_centre"]
    u = A.unit(ax["atlas"]["trochlea_centre"] - a)
    sign = 1.0 if (rot(u, 0.1) @ (lm_us - a))[0] > (lm_us - a)[0] else -1.0

    pts = {}
    for r in att["attachments"]:
        pts.setdefault(r["muscle"], {})[r["point"]] = r
    res = {"note": "written by tools/research/r44a/levers.py; straight lines, no wraps; mm and degrees",
           "theta0_deg": theta0, "muscles": {}}
    for m in arm["muscles"]:
        if m["name"] not in MUSCLES:
            continue
        idx = next(i for i, p in enumerate(m["points"]) if p["body"] in FOREARM)
        up, lo = m["points"][idx - 1], m["points"][idx]
        row = {}
        for k in ("atlas", "mean"):
            def where(i, p):
                if p["body"] in ("humerus", "ulna", "radius"):
                    return np.array(pts[m["name"]][i][k + "_mm"])
                return 1e3 * np.array(p["at"])  # thorax: not moved by the mean bones
            c = curve(where(idx - 1, up), where(idx, lo), ax[k], theta0, sign)
            j = int(np.argmax(np.abs(c[20:131]))) + 20
            row[k] = {"peak_mm": float(c[j]), "peak_deg": j, "at_44": float(c[44]), "at_90": float(c[90])}
        res["muscles"][m["name"]] = row
        print(f"{m['name']:32s} atlas peak {row['atlas']['peak_mm']:6.1f} at {row['atlas']['peak_deg']:3d}"
              f"  mean peak {row['mean']['peak_mm']:6.1f} at {row['mean']['peak_deg']:3d}"
              f"  at 44: {row['atlas']['at_44']:6.1f} / {row['mean']['at_44']:6.1f}"
              f"  at 90: {row['atlas']['at_90']:6.1f} / {row['mean']['at_90']:6.1f}")

    # The biceps with a measured insertion on the mean radius (constructed placement; see the report):
    # the footprint centre 34 mm distal to the head's top centre (hilgersom2021: tuberosity centre 34 +/- 2.4 mm
    # from the articular surface's centre) and at a stated angle about the radius from the radial styloid,
    # on the bone's surface (the outermost vertex in that direction, 2 mm slice).
    drawn, mean, _ = A.read_ply(root / A.STAGE3 / "radius_atlas_map.ply")
    lm = {n: np.array(p["mean"]) for n, p in amap["bones"]["radius"]["landmarks_world_mm"].items()}
    top = lm["radius_head_top_centre"]
    ur = A.unit(lm["radius_distal_centre"] - top)
    s = (mean - top) @ ur
    upper = np.array(pts["biceps_long"][1]["mean_mm"])
    res["biceps_measured_insertion"] = []
    for dist in (30.0, 34.0, 38.0):
        sl = mean[(s >= dist - 1) & (s < dist + 1)]
        angs = np.array([A.radius_angle(p, lm) for p in sl])
        for target in (-100.0, -120.0, -135.0, -145.0, -155.0, -165.0):
            d = np.abs((angs - target + 180) % 360 - 180)
            cand = sl[d < 6]
            c0 = sl.mean(0)
            p = cand[int(np.argmax(np.linalg.norm(cand - c0, axis=1)))]
            c = curve(upper, p, ax["mean"], theta0, sign)
            j = int(np.argmax(c[20:131])) + 20
            res["biceps_measured_insertion"].append({"from_head_top_mm": dist, "angle_from_RS_deg": target,
                                                     "point_mm": p.tolist(), "peak_mm": float(c[j]),
                                                     "peak_deg": j, "at_90": float(c[90])})
            print(f"  biceps on the mean radius at {dist:4.0f} mm, {target:6.0f} deg from RS: "
                  f"peak {c[j]:5.1f} mm at {j} deg, {c[90]:5.1f} at 90")
    # The brachialis with its insertion moved along the mean ulna (constructed placement): the outermost vertex
    # towards the coronoid tip's side (anterior), in a 2 mm slice at a stated distance distal to the coronoid
    # tip along the ulna's axis (coronoid tip to the ulnar dome centre).
    drawn_u, mean_u, _ = A.read_ply(root / A.STAGE3 / "ulna_atlas_map.ply")
    lmu = {n: np.array(p["mean"]) for n, p in amap["bones"]["ulna"]["landmarks_world_mm"].items()}
    cor = lmu["coronoid_tip"]
    uu = A.unit(lmu["ulnar_dome_centre"] - cor)
    su = (mean_u - cor) @ uu
    upper_b = np.array(pts["brachialis"][0]["mean_mm"])
    res["brachialis_moved_insertion"] = []
    for dist in (12.0, 16.0, 20.0, 24.0, 28.0):
        sl = mean_u[(su >= dist - 1) & (su < dist + 1)]
        c0 = sl.mean(0)
        front = (cor - c0) - np.dot(cor - c0, uu) * uu
        p = sl[int(np.argmax((sl - c0) @ A.unit(front)))]
        c = curve(upper_b, p, ax["mean"], theta0, sign)
        j = int(np.argmax(c[20:131])) + 20
        res["brachialis_moved_insertion"].append({"from_coronoid_tip_mm": dist, "point_mm": p.tolist(),
                                                  "ds_mm": A.axis_distance(p, ax["mean"]["capitellum_centre"],
                                                                           ax["mean"]["trochlea_centre"]),
                                                  "peak_mm": float(c[j]), "peak_deg": j, "at_90": float(c[90])})
        print(f"  brachialis on the mean ulna {dist:4.0f} mm distal to the coronoid tip: peak {c[j]:5.1f} mm "
              f"at {j} deg, {c[90]:5.1f} at 90, Ds {res['brachialis_moved_insertion'][-1]['ds_mm']:5.1f}")
    # Pronator teres with its humeral origin where frangiamore2018 puts the centre of its footprint
    # (Table 3: 9.4 mm proximal, 2.4 anterior, 7.4 lateral of the medial epicondyle, humeral frame), taken in
    # this script's humeral frame on the mean and moved to the nearest vertex of the mean humerus.
    drawn_h, mean_h, _ = A.read_ply(root / A.STAGE3 / "humerus_atlas_map.ply")
    lmh = {n: np.array(p["mean"]) for n, p in amap["bones"]["humerus"]["landmarks_world_mm"].items()}
    sup, ant, lat = A.humerus_frame(lmh)
    target = lmh["EM"] + 9.4 * sup + 2.4 * ant + 7.4 * lat
    origin = mean_h[int(np.argmin(np.linalg.norm(mean_h - target, axis=1)))]
    lower = np.array(pts["pronator_teres"][1]["mean_mm"])
    c = curve(origin, lower, ax["mean"], theta0, sign)
    j = int(np.argmax(c[20:131])) + 20
    res["pronator_teres_measured_origin"] = {
        "target_mm": target.tolist(), "surface_point_mm": origin.tolist(),
        "target_to_surface_mm": float(np.linalg.norm(origin - target)),
        "ds_mm": A.axis_distance(origin, ax["mean"]["capitellum_centre"], ax["mean"]["trochlea_centre"]),
        "peak_mm": float(c[j]), "peak_deg": j, "at_90": float(c[90])}
    print(f"  pronator teres from frangiamore2018's humeral centre on the mean: peak {c[j]:5.1f} mm at {j} deg, "
          f"Ds {res['pronator_teres_measured_origin']['ds_mm']:5.1f}, surface "
          f"{res['pronator_teres_measured_origin']['target_to_surface_mm']:4.1f} mm from the target")
    (root / "tools/research/r44a/out/levers.json").write_text(json.dumps(res, indent=1) + "\n")


if __name__ == "__main__":
    main()
