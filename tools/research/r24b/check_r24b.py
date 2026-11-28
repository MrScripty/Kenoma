#!/usr/bin/env python3
"""R24b: re-derive every number the report quotes from the committed measurements, and check them.

    python3 -I tools/research/r24b/check_r24b.py

Standard library. Reads `out_elbow_wrist_ct.json` (written by `elbow_wrist_ct.py`) and R24a's committed numbers
(`../r24a/out_elbow_end_ct.json`), computes each quoted value, prints it beside the value printed in the report
(`PRINTED` below) and exits 1 on any mismatch (tolerance: half the last printed digit).

Sections: 1 the donors; 2 the elbow end (n 9, by age and sex, the atlas's z); 3 the segmentation against R24a's
labels on 005-007; 4 the distal ends (both rules, both frames; Andreassen's three wrists recomputed); 5 the lengths'
difference; 6 the numbers proposed for joint round 16.
"""
import json
import math
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
checks = []
computed_all = {}

# The values the report prints (filled from this script's own printout once, then frozen).
PRINTED = {
    "atlas coronoid relation minus the MULTIS regression at its rotation": 2.44,
    "n donors": 9,
    "n female": 4,
    "age mean": 51.8,
    "age SD": 8.9,
    "n under 50 y": 4,
    "olecranon beyond head top, ulna axis mean": 29.78,
    "olecranon beyond head top, ulna axis SD": 1.65,
    "olecranon beyond head top, ulna axis atlas": 22.86,
    "olecranon beyond head top, ulna axis atlas z": -4.2,
    "olecranon beyond head top, ulna axis mean F": 29.0,
    "olecranon beyond head top, ulna axis mean M": 30.41,
    "coronoid beyond head top, ulna axis mean": -2.32,
    "coronoid beyond head top, ulna axis SD": 0.94,
    "coronoid beyond head top, ulna axis atlas": 1.07,
    "coronoid beyond head top, ulna axis atlas z": 3.6,
    "coronoid beyond head top, ulna axis mean F": -2.31,
    "coronoid beyond head top, ulna axis mean M": -2.33,
    "coronoid beyond head rim plane (Doornberg) mean": -2.42,
    "coronoid beyond head rim plane (Doornberg) SD": 1.12,
    "coronoid beyond head rim plane (Doornberg) atlas": -0.08,
    "coronoid beyond head rim plane (Doornberg) atlas z": 2.1,
    "coronoid beyond head rim plane (Doornberg) mean F": -1.94,
    "coronoid beyond head rim plane (Doornberg) mean M": -2.79,
    "head plane tilt mean": 8.0,
    "head plane tilt SD": 2.7,
    "head plane tilt atlas": 5.6,
    "head plane tilt atlas z": -0.9,
    "head plane tilt mean F": 10.4,
    "head plane tilt mean M": 6.1,
    "notch arc mean": 189.6,
    "notch arc SD": 8.7,
    "notch arc atlas": 187.3,
    "notch arc atlas z": -0.3,
    "notch arc mean F": 194.6,
    "notch arc mean M": 185.6,
    "notch tip to tip mean": 26.1,
    "notch tip to tip SD": 2.7,
    "notch tip to tip atlas": 25.6,
    "notch tip to tip atlas z": -0.2,
    "notch tip to tip mean F": 24.2,
    "notch tip to tip mean M": 27.5,
    "coronoid tip angle mean": 31.4,
    "coronoid tip angle SD": 6.5,
    "coronoid tip angle atlas": 41.0,
    "coronoid tip angle atlas z": 1.5,
    "coronoid tip angle mean F": 29.9,
    "coronoid tip angle mean M": 32.7,
    "olecranon tip angle mean": -136.3,
    "olecranon tip angle SD": 9.2,
    "olecranon tip angle atlas": -136.3,
    "olecranon tip angle atlas z": 0.0,
    "olecranon tip angle mean F": -130.2,
    "olecranon tip angle mean M": -141.2,
    "flexion axis to forearm axis mean": 87.0,
    "flexion axis to forearm axis SD": 2.8,
    "flexion axis to forearm axis atlas": 79.8,
    "flexion axis to forearm axis atlas z": -2.6,
    "flexion axis to forearm axis mean F": 87.5,
    "flexion axis to forearm axis mean M": 86.6,
    "trochlear groove radius mean": 9.88,
    "trochlear groove radius SD": 1.07,
    "trochlear groove radius atlas": 8.31,
    "trochlear groove radius atlas z": -1.5,
    "trochlear groove radius mean F": 9.51,
    "trochlear groove radius mean M": 10.18,
    "capitellum sphere radius mean": 11.47,
    "capitellum sphere radius SD": 1.31,
    "capitellum sphere radius atlas": 10.05,
    "capitellum sphere radius atlas z": -1.1,
    "capitellum sphere radius mean F": 10.5,
    "capitellum sphere radius mean M": 12.26,
    "capitellum median axis radius mean": 12.48,
    "capitellum median axis radius SD": 1.41,
    "capitellum median axis radius atlas": 10.83,
    "capitellum median axis radius atlas z": -1.2,
    "capitellum median axis radius mean F": 11.25,
    "capitellum median axis radius mean M": 13.46,
    "olecranon mean, under 50 y": 29.71,
    "olecranon mean, 55-65 y": 29.84,
    "olecranon r with age": 0.04,
    "olecranon slope with age (mm per decade)": 0.08,
    "olecranon r with height": 0.66,
    "olecranon r with ulna M1": 0.6,
    "olecranon / ulna M1 (%) mean": 11.24,
    "olecranon / ulna M1 (%) SD": 0.86,
    "olecranon expected at the atlas's ulna M1 (ratio)": 28.68,
    "olecranon tip to coronoid tip, ulna axis mean": 27.46,
    "olecranon tip to coronoid tip, ulna axis SD": 1.52,
    "same, atlas": 23.93,
    "rotation proxy, lowest": 18.4,
    "rotation proxy, highest": 111.8,
    "rotation proxy, atlas": 18.1,
    "coronoid relation r with rotation": -0.77,
    "coronoid relation slope (mm per 10 deg of rotation)": -0.22,
    "coronoid relation at the atlas's rotation (regression)": -1.36,
    "olecranon r with rotation": 0.06,
    "005 olecranon, R24a": 28.54,
    "005 olecranon, R24a labels + this round's shafts": 28.48,
    "005 olecranon, this round": 28.77,
    "005 notch arc, this round minus R24a": 3.7,
    "006 olecranon, R24a": 32.29,
    "006 olecranon, R24a labels + this round's shafts": 32.3,
    "006 olecranon, this round": 32.35,
    "006 notch arc, this round minus R24a": 2.9,
    "007 olecranon, R24a": 26.41,
    "007 olecranon, R24a labels + this round's shafts": 26.36,
    "007 olecranon, this round": 27.21,
    "007 notch arc, this round minus R24a": 12.1,
    "jr13 styloid, shaft axis mean": 2.72,
    "jr13 styloid, shaft axis SD": 1.83,
    "jr13 styloid, shaft axis atlas": 2.08,
    "jr13 styloid, shaft axis largest change, STOP and MERGE sensitivity": 4.64,
    "jr13 styloid, ulna axis mean": 2.55,
    "jr13 styloid, ulna axis SD": 1.86,
    "jr13 styloid, ulna axis atlas": 0.44,
    "jr13 styloid, ulna axis largest change, STOP and MERGE sensitivity": 4.25,
    "jr13 variance mean": -1.13,
    "jr13 variance SD": 2.68,
    "jr13 variance atlas": 2.77,
    "jr13 variance largest change, STOP and MERGE sensitivity": 1.47,
    "jr13 radial styloid beyond rim mean": 7.23,
    "jr13 radial styloid beyond rim SD": 1.6,
    "jr13 radial styloid beyond rim atlas": 7.72,
    "jr13 radial styloid beyond rim largest change, STOP and MERGE sensitivity": 1.82,
    "jr13 styloid, atlas along the forearm axis": 0.0,
    "Andreassen jr13 styloid shaft_axis mean": 1.92,
    "Andreassen jr13 styloid shaft_axis SD": 0.61,
    "Andreassen jr13 variance shaft_axis mean": -0.77,
    "Andreassen jr13 variance shaft_axis SD": 0.16,
    "Andreassen jr13 styloid z mean": 2.08,
    "Andreassen jr13 styloid z SD": 0.83,
    "Andreassen jr13 variance z mean": -0.89,
    "Andreassen jr13 variance z SD": 0.5,
    "neck styloid, shaft axis mean": 2.72,
    "neck styloid, shaft axis SD": 1.67,
    "neck styloid, shaft axis atlas": 3.62,
    "neck styloid, shaft axis largest change, STOP and MERGE sensitivity": 1.07,
    "neck styloid, ulna axis mean": 1.87,
    "neck styloid, ulna axis SD": 1.57,
    "neck styloid, ulna axis atlas": 0.59,
    "neck styloid, ulna axis largest change, STOP and MERGE sensitivity": 1.78,
    "neck variance mean": -0.88,
    "neck variance SD": 2.73,
    "neck variance atlas": 2.65,
    "neck variance largest change, STOP and MERGE sensitivity": 1.47,
    "neck radial styloid beyond rim mean": 7.23,
    "neck radial styloid beyond rim SD": 1.6,
    "neck radial styloid beyond rim atlas": 7.72,
    "neck radial styloid beyond rim largest change, STOP and MERGE sensitivity": 1.82,
    "neck styloid, atlas along the forearm axis": 0.0,
    "Andreassen neck styloid shaft_axis mean": 0.73,
    "Andreassen neck styloid shaft_axis SD": 1.02,
    "Andreassen neck variance shaft_axis mean": -0.74,
    "Andreassen neck variance shaft_axis SD": 0.14,
    "Andreassen neck styloid z mean": 0.95,
    "Andreassen neck styloid z SD": 0.97,
    "Andreassen neck variance z mean": -0.81,
    "Andreassen neck variance z SD": 0.4,
    "jr13 styloid, ulna axis, without 004 and 007 mean": 3.23,
    "jr13 styloid, ulna axis, without 004 and 007 SD": 1.48,
    "neck styloid, ulna axis, without 004 and 007 mean": 2.3,
    "neck styloid, ulna axis, without 004 and 007 SD": 1.53,
    "jr13 styloid, shaft axis, MULTIS and Andreassen pooled (n 12) mean": 2.52,
    "jr13 styloid, shaft axis, MULTIS and Andreassen pooled (n 12) SD": 1.62,
    "ulna - radius, MULTIS mean": 18.05,
    "ulna - radius, MULTIS SD": 3.17,
    "ulna - radius, atlas raw": 17.6,
    "ulna M1, MULTIS mean": 266.4,
    "ulna M1, MULTIS SD": 25.7,
    "radius M1, MULTIS mean": 248.3,
    "radius M1, MULTIS SD": 25.6,
    "r(radius M1, ulna M1)": 0.992,
    "model difference as built (atlas extents, c 3.86)": 13.74,
    "styloid relation mean (jr13, ulna axis, n 9)": 2.55,
    "styloid relation SD": 1.86,
    "s0, the atlas by the same rule": 0.44,
    "model difference with s at the mean": 15.85,
    "its z": -0.42,
    "olecranon relation mean": 29.78,
    "olecranon relation SD": 1.65,
    "coronoid relation mean (ulna axis)": -2.32,
    "coronoid relation SD": 0.94,
    "Doornberg relation mean (MULTIS)": -2.42,
    "Doornberg relation SD (MULTIS)": 1.12,
    "olecranon lengthened by (span to the MULTIS mean)": 3.53,
    "radial head moved proximally by (coronoid relation to the MULTIS mean)": 3.4,
    "model difference with s and the olecranon both at the MULTIS means": 19.38,
    "its z ": 0.69,
    "model difference with the olecranon moved alone (R24a's illustration, n 9)": 22.78,
    "o, the olecranon's lengthening weighed against span and difference": 3.12,
    "difference with s and o": 18.97,
    "its z  ": 0.56,
    "span z with o": -0.27,
    "olecranon projection with o (radial head not moved)": 25.98,
    "its z in the MULTIS SD": -2.3,
}


def mean(v):
    return sum(v) / len(v)


def sd(v):
    m = mean(v)
    return math.sqrt(sum((x - m) ** 2 for x in v) / (len(v) - 1))


def pearson(x, y):
    mx, my = mean(x), mean(y)
    sxy = sum((a - mx) * (b - my) for a, b in zip(x, y))
    return sxy / math.sqrt(sum((a - mx) ** 2 for a in x) * sum((b - my) ** 2 for b in y))


def slope(x, y):
    mx, my = mean(x), mean(y)
    return sum((a - mx) * (b - my) for a, b in zip(x, y)) / sum((a - mx) ** 2 for a in x)


def check(name, value, digits=2):
    computed_all[name] = round(value, digits)
    if name not in PRINTED:
        checks.append(False)
        print(f"{name}: computed {value:.{digits}f}, printed (none) MISSING")
        return value
    ok = abs(value - PRINTED[name]) <= 0.5 * 10 ** (-digits) + 1e-9
    checks.append(ok)
    print(f"{name}: computed {value:.{digits}f}, printed {PRINTED[name]:.{digits}f} {'ok' if ok else 'MISMATCH'}")
    return value


def stats(label, vals, digits=2):
    check(f"{label} mean", mean(vals), digits)
    check(f"{label} SD", sd(vals), digits)
    return mean(vals), sd(vals)


data = json.load(open(os.path.join(HERE, "out_elbow_wrist_ct.json")))
arms = [a for a in data["arms"] if a["name"].startswith("MULTIS")]
atlas = [a for a in data["arms"] if a["name"].startswith("atlas")][0]
andre = data["andreassen"]
r24a = {a["name"]: a for a in json.load(open(os.path.join(HERE, "..", "r24a", "out_elbow_end_ct.json")))["arms"]}

print("## 1. Donors (Configuration XML via bone round 2)")
ages = [a["age"] for a in arms]
print("  " + "; ".join(f"{a['donor']} {a['meta']}, {a['mass_kg']:.1f} kg, px {a['px_mm']:.3f} mm" for a in arms))
check("n donors", len(arms), 0)
check("n female", sum(a["sex"] == "F" for a in arms), 0)
stats("age", ages, 1)
young = [a for a in arms if a["age"] < 50]
old = [a for a in arms if a["age"] >= 50]
check("n under 50 y", len(young), 0)

print("\n## 2. The elbow end, n 9")
ELBOW = [("olecranon beyond head top, ulna axis", "olecranon_beyond_head_top_on_ulna_axis", 2),
         ("coronoid beyond head top, ulna axis", "coronoid_beyond_head_top_on_ulna_axis", 2),
         ("coronoid beyond head rim plane (Doornberg)", "coronoid_beyond_head_plane_doornberg", 2),
         ("head plane tilt", "head_plane_tilt_deg", 1),
         ("notch arc", "notch_arc_deg", 1),
         ("notch tip to tip", "notch_tip_to_tip_mm", 1),
         ("coronoid tip angle", "coronoid_tip_angle_deg", 1),
         ("olecranon tip angle", "olecranon_tip_angle_deg", 1),
         ("flexion axis to forearm axis", "flexion_axis_to_forearm_axis_deg", 1),
         ("trochlear groove radius", "trochlear_groove_radius", 2),
         ("capitellum sphere radius", "capitellum_sphere_radius", 2),
         ("capitellum median axis radius", "capitellum_axis_radius_median", 2)]
for label, key, dg in ELBOW:
    v = [a[key] for a in arms]
    print(f"  {label}: " + ", ".join(f"{x:.{dg}f}" for x in v) + f"; atlas {atlas[key]:.{dg}f}")
    m, s = stats(label, v, dg)
    check(f"{label} atlas", atlas[key], dg)
    check(f"{label} atlas z", (atlas[key] - m) / s, 1)
    check(f"{label} mean F", mean([a[key] for a in arms if a["sex"] == "F"]), dg)
    check(f"{label} mean M", mean([a[key] for a in arms if a["sex"] == "M"]), dg)
olec = [a["olecranon_beyond_head_top_on_ulna_axis"] for a in arms]
check("olecranon mean, under 50 y", mean([a["olecranon_beyond_head_top_on_ulna_axis"] for a in young]), 2)
check("olecranon mean, 55-65 y", mean([a["olecranon_beyond_head_top_on_ulna_axis"] for a in old]), 2)
check("olecranon r with age", pearson(ages, olec), 2)
check("olecranon slope with age (mm per decade)", 10 * slope(ages, olec), 2)
check("olecranon r with height", pearson([a["height_cm"] for a in arms], olec), 2)
ulna = [a["ulna_m1_extent"] for a in arms]
check("olecranon r with ulna M1", pearson(ulna, olec), 2)
ratio = [o / u for o, u in zip(olec, ulna)]
stats("olecranon / ulna M1 (%)", [100 * r for r in ratio], 2)
check("olecranon expected at the atlas's ulna M1 (ratio)", mean(ratio) * atlas["ulna_m1_extent"], 2)
span = [a["olecranon_beyond_head_top_on_ulna_axis"] + a["coronoid_beyond_head_top_on_ulna_axis"] for a in arms]
stats("olecranon tip to coronoid tip, ulna axis", span, 2)
check("same, atlas", atlas["olecranon_beyond_head_top_on_ulna_axis"] + atlas["coronoid_beyond_head_top_on_ulna_axis"], 2)

rot = [a["rotation_proxy_deg"] for a in arms]
check("rotation proxy, lowest", min(rot), 1)
check("rotation proxy, highest", max(rot), 1)
check("rotation proxy, atlas", atlas["rotation_proxy_deg"], 1)
cor_all = [a["coronoid_beyond_head_top_on_ulna_axis"] for a in arms]
check("coronoid relation r with rotation", pearson(rot, cor_all), 2)
b = slope(rot, cor_all)
check("coronoid relation slope (mm per 10 deg of rotation)", 10 * b, 2)
check("coronoid relation at the atlas's rotation (regression)", mean(cor_all) + b * (atlas["rotation_proxy_deg"] - mean(rot)), 2)
check("olecranon r with rotation", pearson(rot, olec), 2)
check("atlas coronoid relation minus the MULTIS regression at its rotation", atlas["coronoid_beyond_head_top_on_ulna_axis"] - (mean(cor_all) + b * (atlas["rotation_proxy_deg"] - mean(rot))), 2)

print("\n## 3. This round's segmentation against R24a's on 005-007")
for d, r24 in (("005", "MULTIS 005"), ("006", "MULTIS 006"), ("007", "MULTIS 007")):
    a = [x for x in arms if x["donor"] == d][0]
    check(f"{d} olecranon, R24a", r24a[r24]["olecranon_beyond_head_top_on_ulna_axis"], 2)
    check(f"{d} olecranon, R24a labels + this round's shafts", a["with_jr6_elbow_labels"]["olecranon_beyond_head_top_on_ulna_axis"], 2)
    check(f"{d} olecranon, this round", a["olecranon_beyond_head_top_on_ulna_axis"], 2)
    check(f"{d} notch arc, this round minus R24a", a["notch_arc_deg"] - r24a[r24]["notch_arc_deg"], 1)

print("\n## 4. The distal ends")


def dist(a, rule, key, frame="distal"):
    return a[frame][rule][key]


for rule in ("jr13", "neck"):
    for key, label in (("ulnar_styloid_beyond_dome", "styloid, shaft axis"),
                       ("ulnar_styloid_beyond_dome_ulna_axis", "styloid, ulna axis"),
                       ("variance", "variance"), ("radial_styloid_beyond_rim", "radial styloid beyond rim")):
        v = [dist(a, rule, key) for a in arms]
        print(f"  {rule} {label}: " + ", ".join(f"{x:.2f}" for x in v))
        stats(f"{rule} {label}", v)
        check(f"{rule} {label} atlas", dist(atlas, rule, key))
        sens = [abs(s[rule][key] - dist(a, rule, key)) for a in arms for s in a["distal_sensitivity"].values()]
        check(f"{rule} {label} largest change, STOP and MERGE sensitivity", max(sens))
    check(f"{rule} styloid, atlas along the forearm axis", atlas["distal_forearm_axis"][rule]["ulnar_styloid_beyond_dome"])
    for frame in ("shaft_axis", "z"):
        v = [r[frame][rule]["ulnar_styloid_beyond_dome"] for r in andre]
        print(f"  Andreassen {rule} {frame}: " + ", ".join(f"{x:.2f}" for x in v))
        stats(f"Andreassen {rule} styloid {frame}", v)
        stats(f"Andreassen {rule} variance {frame}", [r[frame][rule]["variance"] for r in andre])
# judged by eye (MIPs): 004's styloid stands about 5 mm, which neither rule reads on the ulna's axis; 007's styloid is
# too faint to segment. Without them:
keep = [a for a in arms if a["donor"] not in ("004", "007")]
for rule in ("jr13", "neck"):
    stats(f"{rule} styloid, ulna axis, without 004 and 007", [dist(a, rule, "ulnar_styloid_beyond_dome_ulna_axis") for a in keep])
pool = [dist(a, "jr13", "ulnar_styloid_beyond_dome") for a in arms] + \
    [r["shaft_axis"]["jr13"]["ulnar_styloid_beyond_dome"] for r in andre]
stats("jr13 styloid, shaft axis, MULTIS and Andreassen pooled (n 12)", pool)

print("\n## 5. The lengths' difference (M1 extents along each bone's own axis)")
diff = [a["ulna_m1_extent"] - a["radius_m1_extent"] for a in arms]
print("  " + ", ".join(f"{x:.2f}" for x in diff))
stats("ulna - radius, MULTIS", diff)
check("ulna - radius, atlas raw", atlas["ulna_m1_extent"] - atlas["radius_m1_extent"])
stats("ulna M1, MULTIS", ulna, 1)
stats("radius M1, MULTIS", [a["radius_m1_extent"] for a in arms], 1)
check("r(radius M1, ulna M1)", pearson([a["radius_m1_extent"] for a in arms], ulna), 3)

print("\n## 6. Joint round 16")
C = 3.86  # joint round 15's ulnar shortening (ULNAR_VARIANCE_CORRECTION), mm
HONG_SD = 3.17  # R24a: hong2021's per-donor SD of the difference
TARGET = 17.2
model = atlas["ulna_m1_extent"] - C - atlas["radius_m1_extent"]
check("model difference as built (atlas extents, c 3.86)", model)
s_mean = mean([dist(a, "jr13", "ulnar_styloid_beyond_dome_ulna_axis") for a in arms])
s_sd = sd([dist(a, "jr13", "ulnar_styloid_beyond_dome_ulna_axis") for a in arms])
s0 = dist(atlas, "jr13", "ulnar_styloid_beyond_dome_ulna_axis")
check("styloid relation mean (jr13, ulna axis, n 9)", s_mean)
check("styloid relation SD", s_sd)
check("s0, the atlas by the same rule", s0)
check("model difference with s at the mean", model + s_mean - s0)
check("its z", (model + s_mean - s0 - TARGET) / HONG_SD)
o_mean, o_sd = mean(olec), sd(olec)
cor = [a["coronoid_beyond_head_top_on_ulna_axis"] for a in arms]
check("olecranon relation mean", o_mean)
check("olecranon relation SD", o_sd)
check("coronoid relation mean (ulna axis)", mean(cor))
check("coronoid relation SD", sd(cor))
dl = [a["coronoid_beyond_head_plane_doornberg"] for a in arms]
check("Doornberg relation mean (MULTIS)", mean(dl))
check("Doornberg relation SD (MULTIS)", sd(dl))
# what the olecranon and the radial head would move by to reach the MULTIS means (derived)
d_span = mean(span) - (atlas["olecranon_beyond_head_top_on_ulna_axis"] + atlas["coronoid_beyond_head_top_on_ulna_axis"])
d_head = atlas["coronoid_beyond_head_top_on_ulna_axis"] - mean(cor)
check("olecranon lengthened by (span to the MULTIS mean)", d_span)
check("radial head moved proximally by (coronoid relation to the MULTIS mean)", d_head)
check("model difference with s and the olecranon both at the MULTIS means", model + s_mean - s0 + d_span)
check("its z ", (model + s_mean - s0 + d_span - TARGET) / HONG_SD)
check("model difference with the olecranon moved alone (R24a's illustration, n 9)",
      model + s_mean - s0 + (o_mean - atlas["olecranon_beyond_head_top_on_ulna_axis"]))

# a derived one-unknown fit: the olecranon lengthened by o (ulna M1 + o), weighed against the span relation and the
# difference (with s at its mean), each in its own SD
w1, w2 = 1 / sd(span) ** 2, 1 / HONG_SD ** 2
need_d = TARGET - (model + s_mean - s0)
o_star = (w1 * d_span + w2 * need_d) / (w1 + w2)
check("o, the olecranon's lengthening weighed against span and difference", o_star)
check("difference with s and o", model + s_mean - s0 + o_star)
check("its z  ", (model + s_mean - s0 + o_star - TARGET) / HONG_SD)
check("span z with o", (atlas["olecranon_beyond_head_top_on_ulna_axis"] + atlas["coronoid_beyond_head_top_on_ulna_axis"] + o_star - mean(span)) / sd(span))
check("olecranon projection with o (radial head not moved)", atlas["olecranon_beyond_head_top_on_ulna_axis"] + o_star)
check("its z in the MULTIS SD", (atlas["olecranon_beyond_head_top_on_ulna_axis"] + o_star - o_mean) / o_sd)

if "--print" in sys.argv:
    print("\nPRINTED = " + json.dumps(computed_all, indent=1))
print(f"\n{sum(checks)} of {len(checks)} match")
sys.exit(0 if all(checks) else 1)
