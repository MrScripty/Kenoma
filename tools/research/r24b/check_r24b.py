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
PRINTED = {}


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

if "--print" in sys.argv:
    print("\nPRINTED = " + json.dumps(computed_all, indent=1))
print(f"\n{sum(checks)} of {len(checks)} match")
sys.exit(0 if all(checks) else 1)
