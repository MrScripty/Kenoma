#!/usr/bin/env python3
"""R24a: the ulna - radius length difference, like for like, and what the elbow end says about it.

    python3 -I tools/research/r24a/check_elbow_end.py

Standard library. Reads the committed numbers (`out_elbow_end_ct.json`, written by `elbow_end_ct.py`; joint round
15's fit, `../jr15/out_joint_fit.txt`; joint round 13's CT wrist shapes, `../jr13/out_forearm_lengths.txt`) and the
sourced values below, re-derives every number the report quotes, prints each computed value beside the printed one,
and exits 1 on any mismatch (tolerance: half the last printed digit).

Sections:
  1. the length difference's target and spread: the four population means (joint round 13) and `hong2021`'s
     per-donor spread (`hong2021_difference.py`);
  2. the wrist end like for like: the atlas ulna has no styloid beyond its dome (0.00 mm), while the three CT ulnae's
     styloid stands 1.30-2.94 mm beyond theirs (`andreassen2026`, joint round 13's rule) and `li2023` measures 4.4 mm
     (100 adults, CT); the atlas's radial styloid stands 7.77 mm beyond the rim against the CT wrists' 5.47-8.15;
  3. the elbow end on MULTIS CT and the atlas, one rule (`elbow_end_ct.py`): the olecranon tip and the coronoid tip
     against the radial head's top, the notch, the flexion axis;
  4. what each reading would do to the difference, in the population SD.
"""
import json
import math
import os
import re
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
checks = []


def mean(v):
    return sum(v) / len(v)


def sd(v):
    m = mean(v)
    return math.sqrt(sum((x - m) ** 2 for x in v) / (len(v) - 1))


def check(name, computed, printed, digits=2):
    ok = abs(computed - printed) <= 0.5 * 10 ** (-digits) + 1e-9
    checks.append(ok)
    print(f"{name}: computed {computed:.{digits}f}, printed {printed:.{digits}f} {'ok' if ok else 'MISMATCH'}")
    return computed


# ------------------------------------------------------------------ 1. target and spread
print("## 1. Ulna - radius (M1): target and spread")
POP_MEANS = {"suzuki1967edo (Edo Japanese M)": 18.0, "hong2021 (Korean M, CT)": 16.6,
             "duangto2020 (Thai M)": 17.6, "gocha2013 (Thai M)": 16.5}  # joint-round13.md 1.1
target = check("mean of the four population means (joint round 15's target)", mean(list(POP_MEANS.values())), 17.18)
# hong2021's per-donor lengths (S1 workbook; hong2021_difference.py, out_hong2021_difference.txt)
HONG = {"right M": (75, 16.65, 3.11), "left M": (75, 16.75, 3.43), "right F": (57, 17.27, 3.35),
        "left F": (57, 16.90, 2.78), "right all": (132, 16.92, 3.22), "left all": (132, 16.81, 3.15)}
hong_sd = check("hong2021 per-donor SD of the difference, mean of the four side-sex groups",
                mean([HONG[k][2] for k in ("right M", "left M", "right F", "left F")]), 3.17)
# duangto2020 Table 2/3 (dry bone, Martin's board): the difference of means by side and sex (helper, full text)
DUANGTO = {"left M": (262.18, 244.90), "left F": (235.37, 218.14), "right M": (264.03, 246.35),
           "right F": (237.04, 219.44)}
check("duangto2020 difference of means, mean of the four groups",
      mean([u - r for u, r in DUANGTO.values()]), 17.45)

with open(os.path.join(ROOT, "tools/research/jr15/out_joint_fit.txt")) as fh:
    txt = fh.read()
m = re.search(r"radius M1 ([\d.]+), ulna M1 ([\d.]+)", txt)
r_m1, u_m1 = float(m.group(1)), float(m.group(2))
c = float(re.search(r"c \+([\d.]+) mm, L \+0\.000", txt).group(1))
model_diff = check("model's difference after joint round 15 (ulna M1 - c - radius M1)", u_m1 - c - r_m1, 13.74)
check("its z with joint round 15's derived SD 2.4", (model_diff - 17.2) / 2.4, -1.44)
check("its z with hong2021's measured per-donor SD", (model_diff - 17.2) / hong_sd, -1.09)

# ------------------------------------------------------------------ 2. the wrist end, like for like
print("\n## 2. The wrist end, like for like")
with open(os.path.join(ROOT, "tools/research/jr13/out_forearm_lengths.txt")) as fh:
    jr13 = fh.read()
domes = [float(x) for x in re.findall(r"central dome (-[\d.]+) mm from the ulna's most distal point", jr13)]
proj = [-x for x in domes]
check("CT ulnar styloid beyond the dome, n", len(proj), 3, 0)
styl_ct = check("CT ulnar styloid beyond the dome, mean (andreassen2026, n 3)", mean(proj), 2.08)
check("its SD", sd(proj), 0.82)
atlas_proj = float(re.search(r"ulna's distal end: the head's central dome \(within 3 mm of the head's axis\) "
                             r"\+([\d.]+) mm", jr13).group(1))
check("atlas ulnar styloid beyond the dome", atlas_proj, 0.00)
LI2023 = 4.44  # li2023 Table 2: the dome ('ulnar carpal surface') to the styloid tip, PA view, mean of both sides
rad_ct = [float(x) for x in re.findall(r"own distal-shaft axis [\d.]+ deg from z: variance [-\d.]+; styloid beyond "
                                       r"rim ([\d.]+)", jr13)]
rad_atlas = float(re.search(r"atlas, along it: variance [+\-\d.]+; radial styloid beyond the rim ([\d.]+)", jr13).group(1))
rad_ct_mean = check("CT radial styloid beyond the rim, mean (n 3)", mean(rad_ct), 6.73)
check("its SD", sd(rad_ct), 1.35)
check("atlas radial styloid beyond the rim", rad_atlas, 7.77)
lfl_ct = check("model difference measured to a styloid as the CT wrists' (13.74 + 2.08)", model_diff + styl_ct, 15.82)
check("  its z (hong2021 SD)", (lfl_ct - 17.2) / hong_sd, -0.44)
lfl_li = check("model difference with li2023's styloid (13.74 + 4.44)", model_diff + LI2023, 18.18)
check("  its z (hong2021 SD)", (lfl_li - 17.2) / hong_sd, +0.31)
lfl_both = check("CT styloid and the CT wrists' mean radial styloid (+2.08, +1.04)",
                 model_diff + styl_ct + (rad_atlas - rad_ct_mean), 16.86)
check("  its z (hong2021 SD)", (lfl_both - 17.2) / hong_sd, -0.11)

# ------------------------------------------------------------------ 3. the elbow end
print("\n## 3. The elbow end (MULTIS 005-007 and the atlas, one rule)")
with open(os.path.join(HERE, "out_elbow_end_ct.json")) as fh:
    arms = json.load(fh)["arms"]
ct = [a for a in arms if a["name"].startswith("MULTIS")]
atlas = [a for a in arms if a["name"].startswith("atlas")][0]
EXPECT = {  # key: (MULTIS mean, MULTIS SD, atlas)
    "olecranon_beyond_head_top_on_ulna_axis": (29.08, 2.98, 22.86),
    "coronoid_beyond_head_top_on_ulna_axis": (-1.27, 1.49, 1.07),
    "coronoid_level_jr13_rule": (-1.76, 0.87, 0.69),
    "notch_arc_deg": (178.68, 9.72, 187.28),
    "notch_tip_to_tip_mm": (26.03, 3.67, 25.56),
    "olecranon_tip_from_flexion_axis": (15.46, 2.20, 16.63),
    "coronoid_tip_from_flexion_axis": (14.46, 0.93, 13.42),
    "olecranon_tip_angle_deg": (-145.32, 4.34, -136.26),
    "coronoid_tip_angle_deg": (20.76, 1.91, 40.98),
    "radial_head_top_from_flexion_axis": (14.98, 2.60, 16.64),
    "flexion_axis_level": (-13.49, 2.20, -12.38),
    "flexion_axis_to_forearm_axis_deg": (86.67, 4.25, 79.84),
    "trochlear_groove_radius": (9.21, 1.37, 8.31),
}
for k, (pm, ps, pa) in EXPECT.items():
    v = [a[k] for a in ct]
    check(f"{k}: MULTIS mean", mean(v), pm)
    check(f"{k}: MULTIS SD", sd(v), ps)
    check(f"{k}: atlas", atlas[k], pa)
lev = [a["levels_from_radial_head_top"]["olecranon_tip"] for a in ct]
check("olecranon tip along the forearm axis, MULTIS mean", mean(lev), -27.07)
check("  atlas", atlas["levels_from_radial_head_top"]["olecranon_tip"], -21.18)
o_mean, o_sd, o_atlas = EXPECT["olecranon_beyond_head_top_on_ulna_axis"]
check("atlas olecranon against MULTIS, z", (o_atlas - o_mean) / o_sd, -2.09)

# ------------------------------------------------------------------ 4. what each reading does to the difference
print("\n## 4. Each reading's effect on the difference (z in hong2021's SD)")
o_shift = o_mean - o_atlas
check("olecranon moved to the MULTIS mean, mm", o_shift, 6.22)
check("difference after the styloid (CT) and the MULTIS olecranon", lfl_ct + o_shift, 22.04)
check("  its z", (lfl_ct + o_shift - 17.2) / hong_sd, +1.53)
need = check("olecranon change the difference would ask after the CT styloid", 17.2 - lfl_ct, 1.38)
check("  in the MULTIS SD", need / o_sd, 0.46)

# ------------------------------------------------------------------ 5. an illustration of the joint fit's choice
print("\n## 5. Illustration (constructed): the styloid at the CT mean, then an olecranon unknown o against the two")
print("##    relations it touches (difference, hong2021 SD; olecranon beyond the head, MULTIS mean and SD)")
w1, w2 = 1 / hong_sd ** 2, 1 / o_sd ** 2
o = check("weighted optimum o, mm", (need * w1 + o_shift * w2) / (w1 + w2), 3.95)
mis0 = ((lfl_ct - 17.2) / hong_sd) ** 2 + ((o_atlas - o_mean) / o_sd) ** 2
mis1 = ((lfl_ct + o - 17.2) / hong_sd) ** 2 + ((o_atlas + o - o_mean) / o_sd) ** 2
check("misfit of the two without o", mis0, 4.55)
check("misfit with o", mis1, 1.24)
check("AIC gain (misfit drop - 2)", mis0 - mis1 - 2.0, 1.31)
check("difference with o, z", (lfl_ct + o - 17.2) / hong_sd, 0.81)
check("olecranon with o, z", (o_atlas + o - o_mean) / o_sd, -0.76)

print(f"\n{sum(checks)} of {len(checks)} checks match")
sys.exit(0 if all(checks) else 1)
