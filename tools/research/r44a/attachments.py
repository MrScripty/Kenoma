#!/usr/bin/env python3
"""R44a: where the line model's elbow-crossing attachments lie on the atlas bones and on the mean bones.

    .tools/seg-env/bin/python -I tools/research/r44a/attachments.py <worktree root>

Inputs (all committed):
- `models/arm/arm.json`: the committed (atlas) line model; each attachment is the centre of the atlas muscle
  surface's contact area with the bone (or a `from_axis` point), builder world frame, metres.
- `models/imaging/multis-invitro/shape/stage3/<bone>_atlas_map.ply`: the atlas bone as drawn (x y z) and where each
  vertex lies on the placed mean bone (mx my mz), builder world frame, mm.
- `models/imaging/multis-invitro/shape/stage3/atlas_map.json`: landmarks on both, the elbow axis on both.

Rule (constructed): an attachment is carried to the mean bone by the mean displacement of its 8 nearest drawn
vertices, weighted by 1/d^2. The builder carries the atlas muscle surface by a blend and re-finds the contact
centre (stage 3, section 3); for a point on the bone the two agree to the map's local non-rigidity, a fraction of
a millimetre over a footprint (judgement, not measured here).

Each attachment is then expressed in bone frames that the measured series use (constructed, after the frames
named in each source):
- humerus: origin at the lateral (EL) or medial (EM) epicondyle; superior along GH minus the epicondyles' midpoint;
  lateral along EL minus EM made square to it; anterior = superior x lateral (frangiamore2018, bernholt2020 use the
  shaft axis from rings of points; the head-centre axis differs from it by a few degrees);
- ulna: distal along the coronoid tip to the ulnar dome centre; distances from the coronoid and olecranon tips;
- radius: distal along the head's top centre to the distal centre; distance from the head's top centre along it;
  angle about it from the radial styloid's direction (positive = towards supination of the styloid, i.e. measured
  as weinberg2016 and daneshvar2020 report the tuberosity against the styloid);
- the elbow flexion axis (capitellum and trochlea centres): the shortest distance from it, murray2002's Ds.

Writes `out/attachments.json` and prints a table.
"""
import json
import struct
import sys
from pathlib import Path

import numpy as np

STAGE3 = "models/imaging/multis-invitro/shape/stage3"
ELBOW = ["biceps_long", "biceps_short", "brachialis", "brachioradialis", "pronator_teres", "pronator_teres_ulnar",
         "supinator", "anconeus", "extensor_carpi_radialis_longus", "extensor_carpi_radialis_brevis",
         "extensor_carpi_ulnaris", "extensor_digitorum", "extensor_digiti_minimi", "flexor_carpi_radialis",
         "palmaris_longus", "flexor_carpi_ulnaris", "flexor_carpi_ulnaris_ulnar", "flexor_digitorum_superficialis",
         "flexor_digitorum_superficialis_radial", "flexor_pollicis_longus", "triceps_long", "triceps_lateral",
         "triceps_medial"]


def read_ply(path):
    raw = path.read_bytes()
    end = raw.index(b"end_header\n") + len(b"end_header\n")
    header = raw[:end].decode("ascii").splitlines()
    nv = next(int(h.split()[2]) for h in header if h.startswith("element vertex"))
    props = [h.split()[2] for h in header if h.startswith("property float")]
    vals = np.frombuffer(raw[end:end + 4 * len(props) * nv], dtype="<f4").reshape(nv, len(props)).astype(float)
    nf = next(int(h.split()[2]) for h in header if h.startswith("element face"))
    faces, off = [], end + 4 * len(props) * nv
    for _ in range(nf):
        k = raw[off]
        faces.append(struct.unpack_from("<%di" % k, raw, off + 1))
        off += 1 + 4 * k
    return vals[:, :3], vals[:, 3:6], np.array(faces)


def unit(v):
    return v / np.linalg.norm(v)


def carry(p, drawn, mean, k=8):
    d = np.linalg.norm(drawn - p, axis=1)
    idx = np.argsort(d)[:k]
    w = 1.0 / np.maximum(d[idx], 1e-3) ** 2
    disp = ((mean[idx] - drawn[idx]) * w[:, None]).sum(0) / w.sum()
    return p + disp, float(d[idx[0]])


def humerus_frame(lm):
    mid = 0.5 * (lm["EL"] + lm["EM"])
    sup = unit(lm["GH"] - mid)
    lat = unit((lm["EL"] - lm["EM"]) - np.dot(lm["EL"] - lm["EM"], sup) * sup)
    ant = np.cross(sup, lat)
    return sup, ant, lat


def axis_distance(p, a, b):
    u = unit(b - a)
    r = p - a
    return float(np.linalg.norm(r - np.dot(r, u) * u))


def tuberosity(surface, lm):
    """The radial tuberosity's apex on a radius surface (constructed rule): the shaft's line is fitted through the
    centroids of 2 mm slices 60-120 mm from the head's top centre and extended proximally; over 14-50 mm, in 2 mm
    slices, each vertex's distance from that line square to the head-to-distal axis; the apex is the largest.
    (A slice's own centroid is pulled towards the tuberosity and moves the apex sideways, so it is not used.)"""
    top, dist = lm["radius_head_top_centre"], lm["radius_distal_centre"]
    u = unit(dist - top)
    s = (surface - top) @ u
    cs = np.array([surface[(s >= z) & (s < z + 2)].mean(0) for z in range(60, 120, 4)])
    c0 = cs.mean(0)
    w = unit(np.linalg.svd(cs - c0)[2][0])
    w = w if w @ u > 0 else -w
    best = None
    for z in np.arange(14.0, 50.0, 2.0):
        sl = surface[(s >= z) & (s < z + 2.0)]
        if len(sl) < 8:
            continue
        c = c0 + ((sl.mean(0) - c0) @ w) * w
        r = np.linalg.norm((sl - c) - np.outer((sl - c) @ u, u), axis=1)
        i = int(np.argmax(r))
        if best is None or r[i] > best[0]:
            best = (float(r[i]), sl[i], z + 1.0)
    return best


def radius_angle(p, lm):
    """Angle about the radius's axis from the radial styloid's direction to p's, degrees, signed so that the
    tuberosity of a right radius reads positive when it lies towards the ulna (medial) with the forearm supinated."""
    top, dist = lm["radius_head_top_centre"], lm["radius_distal_centre"]
    u = unit(dist - top)

    def perp(x, at):
        r = x - at
        return unit(r - np.dot(r, u) * u)
    rs = perp(lm["RS"], lm["radius_distal_centre"])
    a = perp(p, top + np.dot(p - top, u) * u)
    ang = np.degrees(np.arctan2(np.dot(np.cross(rs, a), u), np.dot(rs, a)))
    return float(ang)


def measure(p, bone, lm, ax):
    out = {"ds_flexion_axis_mm": axis_distance(p, ax["capitellum_centre"], ax["trochlea_centre"])}
    if bone == "humerus":
        sup, ant, lat = humerus_frame(lm)
        for e in ("EL", "EM"):
            r = p - lm[e]
            out["from_" + e] = {"total": float(np.linalg.norm(r)), "proximal": float(r @ sup),
                                "anterior": float(r @ ant), "lateral": float(r @ lat)}
    elif bone == "ulna":
        u = unit(lm["ulnar_dome_centre"] - lm["coronoid_tip"])
        for e in ("coronoid_tip", "olecranon_tip"):
            r = p - lm[e]
            out["from_" + e] = {"total": float(np.linalg.norm(r)), "distal": float(r @ u)}
    elif bone == "radius":
        u = unit(lm["radius_distal_centre"] - lm["radius_head_top_centre"])
        length = float(np.linalg.norm(lm["radius_distal_centre"] - lm["radius_head_top_centre"]))
        out["from_head_top_distal"] = float((p - lm["radius_head_top_centre"]) @ u)
        out["from_head_top_fraction_of_head_to_distal_centre"] = out["from_head_top_distal"] / length
        out["from_RS_total"] = float(np.linalg.norm(p - lm["RS"]))
        out["angle_from_RS_deg"] = radius_angle(p, lm)
    return out


def flexion_geometry(p, ax, lm, which):
    """For a forearm attachment: the angle about the flexion axis between the forearm's long axis (trochlea centre
    to the ulnar dome) and the perpendicular from the axis to the point, degrees, and its length (mm)."""
    a, b = ax["capitellum_centre"], ax["trochlea_centre"]
    u = unit(b - a)
    foot = a + np.dot(p - a, u) * u
    r = p - foot
    f = lm["ulnar_dome_centre"] - ax["trochlea_centre"]
    f = f - np.dot(f, u) * u
    ang = np.degrees(np.arccos(np.clip(np.dot(unit(r), unit(f)), -1, 1)))
    return {"angle_from_forearm_axis_deg": float(ang), "radius_mm": float(np.linalg.norm(r))}


def main():
    root = Path(sys.argv[1]).resolve()
    arm = json.loads((root / "models/arm/arm.json").read_text())
    amap = json.loads((root / STAGE3 / "atlas_map.json").read_text())
    surf = {b: read_ply(root / STAGE3 / f"{b}_atlas_map.ply") for b in ("humerus", "ulna", "radius")}
    lm = {"atlas": {}, "mean": {}}
    for b, v in amap["bones"].items():
        for name, pair in v["landmarks_world_mm"].items():
            for k in ("atlas", "mean"):
                lm[k][name] = np.array(pair[k])
    ax = {k: {n: np.array(x) for n, x in amap["elbow_axis_world_mm"][k].items()} for k in ("atlas", "mean")}

    out = {"note": "written by tools/research/r44a/attachments.py; builder world frame, mm; see the docstring",
           "tuberosity": {}, "attachments": []}
    for k, col in (("atlas", 0), ("mean", 1)):
        t = tuberosity(surf["radius"][col], lm[k])
        out["tuberosity"][k] = {"apex_height_above_shaft_line_mm": t[0], "apex_from_head_top_mm": t[2],
                                "apex_angle_from_RS_deg": radius_angle(t[1], lm[k]),
                                "apex_ds_flexion_axis_mm": axis_distance(t[1], ax[k]["capitellum_centre"],
                                                                         ax[k]["trochlea_centre"])}
    for m in arm["muscles"]:
        if m["name"] not in ELBOW:
            continue
        for i, pt in enumerate(m["points"]):
            bone = pt["body"]
            if bone not in surf:
                continue
            p = 1e3 * np.array(pt["at"])
            drawn, mean, _ = surf[bone]
            q, gap = carry(p, drawn, mean)
            row = {"muscle": m["name"], "point": i, "bone": bone, "atlas_mm": p.tolist(), "mean_mm": q.tolist(),
                   "atlas_to_drawn_surface_mm": gap, "carried_by_mm": float(np.linalg.norm(q - p)),
                   "atlas": measure(p, bone, lm["atlas"], ax["atlas"]),
                   "mean": measure(q, bone, lm["mean"], ax["mean"])}
            if bone in ("radius", "ulna"):
                row["atlas"]["flexion"] = flexion_geometry(p, ax["atlas"], lm["atlas"], bone)
                row["mean"]["flexion"] = flexion_geometry(q, ax["mean"], lm["mean"], bone)
            out["attachments"].append(row)
    dest = root / "tools/research/r44a/out"
    dest.mkdir(parents=True, exist_ok=True)
    (dest / "attachments.json").write_text(json.dumps(out, indent=1) + "\n")

    print("tuberosity", json.dumps(out["tuberosity"], indent=1))
    for r in out["attachments"]:
        a, b = r["atlas"], r["mean"]
        line = f"{r['muscle']:40s} {r['point']} {r['bone']:8s} gap {r['atlas_to_drawn_surface_mm']:5.1f} " \
               f"Ds {a['ds_flexion_axis_mm']:6.1f} -> {b['ds_flexion_axis_mm']:6.1f}"
        if r["bone"] == "humerus":
            e = "EL" if a["from_EL"]["total"] < a["from_EM"]["total"] else "EM"
            fa, fb = a["from_" + e], b["from_" + e]
            line += f"  {e} prox/ant/lat {fa['proximal']:6.1f} {fa['anterior']:6.1f} {fa['lateral']:6.1f}" \
                    f" -> {fb['proximal']:6.1f} {fb['anterior']:6.1f} {fb['lateral']:6.1f}"
        elif r["bone"] == "ulna":
            line += f"  cor dist {a['from_coronoid_tip']['distal']:6.1f} -> {b['from_coronoid_tip']['distal']:6.1f}" \
                    f"  olec {a['from_olecranon_tip']['total']:6.1f} -> {b['from_olecranon_tip']['total']:6.1f}" \
                    f"  flex ang {a['flexion']['angle_from_forearm_axis_deg']:5.1f} -> " \
                    f"{b['flexion']['angle_from_forearm_axis_deg']:5.1f}"
        else:
            line += f"  head {a['from_head_top_distal']:6.1f} -> {b['from_head_top_distal']:6.1f}" \
                    f"  ang/RS {a['angle_from_RS_deg']:6.1f} -> {b['angle_from_RS_deg']:6.1f}" \
                    f"  RS {a['from_RS_total']:6.1f} -> {b['from_RS_total']:6.1f}" \
                    f"  flex ang {a['flexion']['angle_from_forearm_axis_deg']:5.1f} -> " \
                    f"{b['flexion']['angle_from_forearm_axis_deg']:5.1f}"
        print(line)


if __name__ == "__main__":
    main()
