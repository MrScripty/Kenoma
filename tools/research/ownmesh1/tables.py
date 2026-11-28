#!/usr/bin/env python3
"""Own-mesh stage 1: the measurement tables (standard library only).

    python3 -I tools/research/ownmesh1/tables.py [--write]

Reads out/d<d>_measure.json, out/d<d>_quality.json, out/atlas_measure.json, out/meshes.jsonl, R24b's
`../r24b/out_elbow_wrist_ct.json` (the same rules on the slabs), bone round 2's lengths
(`../bone2/multis_walls_sections.csv`, ends picked by eye), R22a's TEW prototype (`../r22a/out_tew.txt`, n 3) and the
joint fit's relations (`../jr15/joint_fit.py`, read with `ast`, not run). Prints the comparison; --write writes
ownmesh1_donors.csv (one row per donor), ownmesh1_summary.csv (mean, SD, n, sex split, atlas, R24b, targets) and
ownmesh1_quality.csv.
"""
import ast
import csv
import json
import math
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.join(HERE, "out")
DONORS = ("004", "005", "006", "007", "008", "009", "010", "011", "012")


def get(r, path):
    for k in path.split("."):
        if r is None or k not in r:
            return None
        r = r[k]
    return r


def span(r):
    return r["olecranon_beyond_head_top_on_ulna_axis"] + r["coronoid_beyond_head_top_on_ulna_axis"]


def diff(r):
    return r["ulna_m1_extent"] - r["radius_m1_extent"]


# key, label, getter (a dotted path or a function), digits
Q = [
    ("humerus_h1_chord", "Humerus maximum length H1 (largest chord, proximal to distal tenth)", "humerus_h1_chord", 1),
    ("humerus_h1_extent", "Humerus extent along its principal axis", "humerus_h1_extent", 1),
    ("humeral_head_radius", "Humeral head sphere radius (GH fit)", "humeral_head_radius", 2),
    ("tew", "Transepicondylar width (R22a rule)", "tew", 1),
    ("trochlear_groove_radius", "Trochlear groove least radius (R24a rule)", "trochlear_groove_radius", 2),
    ("capitellum_sphere_radius", "Capitellum sphere radius (R24b rule)", "capitellum_sphere_radius", 2),
    ("ulna_m1_extent", "Ulna M1 (extent along its principal axis)", "ulna_m1_extent", 1),
    ("ulna_m1_chord", "Ulna maximum chord", "ulna_m1_chord", 1),
    ("radius_m1_extent", "Radius M1 (extent along its principal axis)", "radius_m1_extent", 1),
    ("radius_m1_chord", "Radius maximum chord", "radius_m1_chord", 1),
    ("difference", "Ulna M1 - radius M1", diff, 2),
    ("styloid_ulna_axis", "Ulnar styloid beyond the dome, ulna's axis (jr13 rule)",
     "distal.jr13.ulnar_styloid_beyond_dome_ulna_axis", 2),
    ("styloid_ulna_axis_neck", "Ulnar styloid beyond the dome, ulna's axis (neck rule)",
     "distal.neck.ulnar_styloid_beyond_dome_ulna_axis", 2),
    ("styloid_radius_shaft", "Ulnar styloid beyond the dome, radius's distal-shaft axis (jr13 rule)",
     "distal.jr13.ulnar_styloid_beyond_dome", 2),
    ("variance", "Ulnar variance (jr13 rule)", "distal.jr13.variance", 2),
    ("radial_styloid", "Radial styloid beyond the distal rim (jr13 rule)", "distal.jr13.radial_styloid_beyond_rim", 2),
    ("olecranon_projection", "Olecranon tip beyond the radial head's top, ulna's axis",
     "olecranon_beyond_head_top_on_ulna_axis", 2),
    ("coronoid_head_top", "Coronoid tip beyond the radial head's top, ulna's axis (+ distal)",
     "coronoid_beyond_head_top_on_ulna_axis", 2),
    ("coronoid_rim_plane", "Coronoid tip beyond the radial head's rim plane (Doornberg rule)",
     "coronoid_beyond_head_plane_doornberg", 2),
    ("olecranon_span", "Olecranon tip to coronoid tip, ulna's axis", span, 2),
    ("notch_arc", "Trochlear notch arc (deg)", "notch_arc_deg", 1),
    ("flexion_to_forearm_deg", "Flexion axis to forearm axis (deg)", "flexion_axis_to_forearm_axis_deg", 1),
    ("rotation_proxy_deg", "Forearm rotation proxy (deg)", "rotation_proxy_deg", 0),
]


def value(r, g):
    if r is None:
        return None
    if callable(g):
        try:
            return g(r)
        except (KeyError, TypeError):
            return None
    return get(r, g)


def stats(xs):
    xs = [x for x in xs if x is not None]
    n = len(xs)
    if n == 0:
        return None, None, 0
    m = sum(xs) / n
    sd = math.sqrt(sum((x - m) ** 2 for x in xs) / (n - 1)) if n > 1 else None
    return m, sd, n


def relations():
    src = open(os.path.join(HERE, "..", "jr15", "joint_fit.py")).read()
    tree = ast.parse(src)
    out = {}
    for node in tree.body:
        if isinstance(node, ast.Assign) and getattr(node.targets[0], "id", "") in ("RELATIONS", "REPORTED"):
            out.update(ast.literal_eval(node.value))
    return out


def bone2_lengths():
    out = {}
    with open(os.path.join(HERE, "..", "bone2", "multis_walls_sections.csv")) as fh:
        for row in csv.DictReader(fh):
            if row["length_mm"]:
                out.setdefault(row["donor"], {})[row["bone"]] = float(row["length_mm"])
    return out


# R22a's prototype, `../r22a/out_tew.txt` (jr6 labels, n 3) and murray2000 (7 cadaver arms, calipers)
R22A_TEW = {"005": 66.7, "006": 70.5, "007": 53.7}
MURRAY_TEW = (62.0, 5.3, 7)
# hong2021's proportions of stature (joint_fit.py: radius 0.139, ulna 0.149)
HONG = {"radius_m1_extent": 0.139, "ulna_m1_extent": 0.149}
SENS_DONORS = ("004", "008", "012")


def fmt(x, k=2):
    return "" if x is None else f"{x:.{k}f}"


def main():
    rows = {d: json.load(open(os.path.join(OUT, f"d{d}_measure.json"))) for d in DONORS
            if os.path.exists(os.path.join(OUT, f"d{d}_measure.json"))}
    qual = {d: json.load(open(os.path.join(OUT, f"d{d}_quality.json"))) for d in DONORS
            if os.path.exists(os.path.join(OUT, f"d{d}_quality.json"))}
    atlas = json.load(open(os.path.join(OUT, "atlas_measure.json")))
    r24 = {a["donor"]: a for a in json.load(open(os.path.join(HERE, "..", "r24b", "out_elbow_wrist_ct.json")))["arms"]
           if "donor" in a}
    b2 = bone2_lengths()
    rel = relations()
    meshes = [json.loads(line) for line in open(os.path.join(OUT, "meshes.jsonl"))] \
        if os.path.exists(os.path.join(OUT, "meshes.jsonl")) else []
    ds = sorted(rows)
    lines = []

    def p(s=""):
        lines.append(s)
    p(f"Own-mesh stage 1: n {len(ds)} MULTIS in vitro donors ("
      + ", ".join(f"{d} {rows[d]['sex']} {rows[d]['age']:.0f} y {rows[d]['height_cm']:.1f} cm" for d in ds) + ")")
    ages = [rows[d]["age"] for d in ds]
    am, asd, _ = stats(ages)
    p(f"sex: {sum(rows[d]['sex'] == 'F' for d in ds)} F, {sum(rows[d]['sex'] == 'M' for d in ds)} M; "
      f"age {am:.1f} +/- {asd:.1f} y ({min(ages):.0f}-{max(ages):.0f})")
    summary = []
    p("\nquantity | " + " | ".join(ds) + " | mean +/- SD (n) | F mean (n) | M mean (n) | atlas (z) | R24b slabs mean "
      "| max |whole - slab| ")
    for key, label, g, k in Q:
        vals = [value(rows[d], g) for d in ds]
        m, sd, n = stats(vals)
        fm, _, fn = stats([v for v, d in zip(vals, ds) if rows[d]["sex"] == "F"])
        mm, _, mn = stats([v for v, d in zip(vals, ds) if rows[d]["sex"] == "M"])
        av = value(atlas, g)
        z = (av - m) / sd if (av is not None and sd) else None
        rv = [value(r24.get(d), g) for d in ds]
        rm, rsd, rn = stats(rv)
        dmax = max((abs(a - b) for a, b in zip(vals, rv) if a is not None and b is not None), default=None)
        summary.append({"quantity": key, "label": label, "mean": fmt(m, k + 1), "sd": fmt(sd, k + 1), "n": n,
                        "female_mean": fmt(fm, k + 1), "female_n": fn, "male_mean": fmt(mm, k + 1), "male_n": mn,
                        "atlas": fmt(av, k + 1), "atlas_z": fmt(z, 2), "r24b_slab_mean": fmt(rm, k + 1),
                        "r24b_slab_sd": fmt(rsd, k + 1), "r24b_n": rn, "max_abs_diff_vs_r24b": fmt(dmax, k + 1)})
        p(f"{label} | " + " | ".join(fmt(v, k) for v in vals) + f" | {fmt(m, k)} +/- {fmt(sd, k)} ({n}) | "
          f"{fmt(fm, k)} ({fn}) | {fmt(mm, k)} ({mn}) | {fmt(av, k)} ({fmt(z, 1)}) | {fmt(rm, k)} | {fmt(dmax, k)}")
    # lengths against bone round 2 (ends by eye), hong2021's proportions of each donor's stature, R22a's TEW
    p("\nlengths against bone round 2's ends picked by eye (every 8th slice), whole - bone2, mm:")
    for b in ("radius", "ulna"):
        dd = [rows[d][f"{b}_m1_extent"] - b2[d][b] for d in ds if d in b2]
        m, sd, n = stats(dd)
        p(f"  {b}: " + ", ".join(f"{x:+.1f}" for x in dd) + f"; mean {m:+.2f} +/- {sd:.2f} (n {n})")
    p("\nM1 against hong2021's proportion of each donor's stature (radius 0.139, ulna 0.149), measured - predicted, mm:")
    for key, f in HONG.items():
        dd = [rows[d][key] - f * 10 * rows[d]["height_cm"] for d in ds]
        m, sd, n = stats(dd)
        p(f"  {key}: " + ", ".join(f"{x:+.1f}" for x in dd) + f"; mean {m:+.2f} +/- {sd:.2f} (n {n})")
    p("\nTEW against R22a's prototype (jr6 labels, slab axis): " + ", ".join(
        f"{d} {rows[d]['tew']:.1f} vs {v:.1f}" for d, v in R22A_TEW.items() if d in rows)
      + f"; murray2000 {MURRAY_TEW[0]} +/- {MURRAY_TEW[1]} (n {MURRAY_TEW[2]})")
    p("\njoint fit relations (`../jr15/joint_fit.py`) against these donors:")
    pairs = [("difference", "difference"), ("styloid", "styloid_ulna_axis"), ("olecranon_span", "olecranon_span"),
             ("radius_m1", "radius_m1_extent"), ("ulna_m1", "ulna_m1_extent"),
             ("radial styloid beyond the distal rim", "radial_styloid"),
             ("olecranon tip beyond the radial head's top, ulna's axis", "olecranon_projection"),
             ("coronoid tip beyond the radial head's top, ulna's axis", "coronoid_head_top"),
             ("coronoid tip beyond the head's rim plane (R24b's Doornberg rule)", "coronoid_rim_plane"),
             ("trochlear notch arc", "notch_arc"), ("head_coronoid", "coronoid_head_top")]
    sm = {s["quantity"]: s for s in summary}
    for rk, qk in pairs:
        t = rel.get(rk)
        if t is None:
            continue
        s = sm[qk]
        z = (float(s["mean"]) - t[0]) / t[1]
        p(f"  {rk}: target {t[0]} +/- {t[1]} ({t[2][:70]}) | here {float(s['mean']):.2f} +/- {s['sd']} "
          f"(n {s['n']}); (here - target) / target SD {z:+.2f}")
    # the watershed's floor (STOP) at 150 and 250 HU on three donors of different pixel size (partial volume)
    sens = {(d, s): json.load(open(os.path.join(OUT, f"d{d}_s{s}_m330_measure.json"))) for d in SENS_DONORS
            for s in (150, 250) if os.path.exists(os.path.join(OUT, f"d{d}_s{s}_m330_measure.json"))}
    if sens:
        p(f"\nsensitivity to the watershed's floor (STOP 150 / 250 HU against 200), donors {', '.join(SENS_DONORS)}: "
          "largest |change| over the donors, 150 | 250")
        for key, label, g, k in Q:
            ch = {s: [abs(value(sens[(d, s)], g) - value(rows[d], g)) for d in SENS_DONORS if (d, s) in sens]
                  for s in (150, 250)}
            p(f"  {label}: {fmt(max(ch[150], default=None), k)} | {fmt(max(ch[250], default=None), k)}")
    p("\nframe checks (humerus X away from the olecranon, humerus and ulna Z towards the radial head, "
      "ulna X with humerus X): " + ", ".join(
        f"{d} {'ok' if all(rows[d]['frame_checks'].values()) else rows[d]['frame_checks']}" for d in ds)
      + f"; atlas {'ok' if all(atlas['frame_checks'].values()) else atlas['frame_checks']}")
    qrows = []
    if qual:
        p("\nquality: volume mm3 | pieces | shaft slices with a closed cortex ring at 550 / 400 HU | end surface share "
          "with cortex >= 400 HU distal / proximal")
        for d in ds:
            q = qual.get(d)
            if q is None:
                continue
            for b in ("humerus", "ulna", "radius"):
                x = q[b]
                ring, cov = x["shaft_slices_with_closed_cortex_ring"], x["end_surface_share_ge_400hu"]
                qrows.append({"donor": d, "bone": b, "volume_mm3": x["volume_mm3"], "pieces": x["pieces"],
                              "outside_largest_mm3": x["outside_largest_mm3"],
                              "extent_principal_mm": x["extent_principal_mm"],
                              "ring_550": ring["550"], "ring_400": ring["400"], "cover_distal": cov["distal_15pct"],
                              "cover_proximal": cov["proximal_15pct"]})
                p(f"  {d} {b}: {x['volume_mm3']:.0f} | {x['pieces']} | {ring['550']:.3f} / {ring['400']:.3f} | "
                  f"{cov['distal_15pct']:.3f} / {cov['proximal_15pct']:.3f}")
            hum_fore = [v for k2, v in q["contacts_hu"].items() if k2 in ("1-2", "1-3")]
            p(f"  {d} contacts: humerus-forearm brightest {max(hum_fore):.0f} HU; radius-ulna "
              f"{q['contacts_hu'].get('2-3', float('nan')):.0f} HU; hand groups {len(q['hand_groups'])}, largest "
              f"{max(q['hand_groups'].values()):.0f} mm3; regions joined {q['regions_joined']}")
        for b in ("humerus", "ulna", "radius"):
            vv = [r["volume_mm3"] for r in qrows if r["bone"] == b]
            m, sd, n = stats(vv)
            p(f"  {b} volume {m:.0f} +/- {sd:.0f} mm3 (n {n})")
    if meshes:
        p("\nmeshes: bone | closed manifold | Euler | volume ratio mesh/voxels | mean edge mm | triangles")
        for mrow in meshes:
            p(f"  {mrow['donor']} {mrow['bone']}: {mrow['closed_manifold']} | {mrow['euler']} | "
              f"{mrow['volume_ratio']:.4f} | {mrow['edge_mean_mm']:.3f} | {mrow['triangles']}")
    text = "\n".join(lines) + "\n"
    print(text, end="")
    if "--write" in sys.argv:
        with open(os.path.join(HERE, "out_tables.txt"), "w") as fh:
            fh.write(text)
        with open(os.path.join(HERE, "ownmesh1_summary.csv"), "w", newline="") as fh:
            w = csv.DictWriter(fh, fieldnames=list(summary[0]))
            w.writeheader()
            w.writerows(summary)
        with open(os.path.join(HERE, "ownmesh1_donors.csv"), "w", newline="") as fh:
            w = csv.writer(fh)
            w.writerow(["donor", "sex", "age_years", "height_cm", "mass_kg"] + [q[0] for q in Q])
            for d in ds:
                r = rows[d]
                w.writerow([d, r["sex"], r["age"], r["height_cm"], r["mass_kg"]]
                           + [fmt(value(r, q[2]), q[3] + 1) for q in Q])
        if qrows:
            with open(os.path.join(HERE, "ownmesh1_quality.csv"), "w", newline="") as fh:
                w = csv.DictWriter(fh, fieldnames=list(qrows[0]))
                w.writeheader()
                w.writerows(qrows)


if __name__ == "__main__":
    main()
