#!/usr/bin/env python3
"""R20a: the elbow flexors' moment arms near extension, model against measurement.

Report: docs/plans/accurate-arm-baseline/reports/r20a-flexor-moment-arms-extension.md.

Inputs:
- models/arm/arm.json (committed builder output, sha256 checked in r20a_lib), evaluated by the
  standard-library re-implementation in r20a_lib.py (path, wraps, kinematics, scaling, muscle
  equilibrium). Section 1 shows it reproduces the builder's own tables in
  models/arm/build-report.md (moment arms and the Frey-Law strength row) to the printed digit.
- Measured moment arms typed in below, each with its source id and read depth:
  murray1995 Fig. 4 (two cadaver arms, tendon excursion; read off the rendered figure of the
  authors' copy at 300 dpi with pixel-located axes, +/- 1 mm); murray2000 Table 2 (ten cadaver
  arms; registry CSV a_murray2000_table2_elbow_muscle_summary.csv); snoeck2021 (registry CSV
  k_multi_aponeuroses_origins_r10a.csv). Numbers only; nothing is downloaded by this script.
- freylaw2012 Table 4 (men, isometric flexion), as registered.

    python3 -I tools/research/r20a/r20a_moment_arms.py      # about 1 minute

Prints each computed value beside the report's printed one; exits 1 on any mismatch.
"""
import copy
import math
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "r14"))
sys.path.insert(0, HERE)
from arith import check, note, summary  # noqa: E402
from r20a_lib import Arm, moment_arm, path, slack_for, tension, zero_pose  # noqa: E402

FLEXORS = ["biceps_long", "biceps_short", "brachialis", "brachioradialis", "pronator_teres"]
FREY = {15: (56.4, 13.5), 40: (62.9, 14.8), 65: (63.0, 12.9), 90: (60.3, 12.6), 110: (56.4, 14.0)}
STATURE, MASS = 1.801, 81.5  # freylaw2012 men (Table 1)
D = math.radians


def arms_at(arm, name, angles, **pose):
    return [1000 * moment_arm(arm, arm.muscles[name],
                              zero_pose(arm, elbow_flexion=D(a), **pose), "elbow_flexion")
            for a in angles]


def neutral(arm, name, angles):
    return arms_at(arm, name, angles, forearm_pronation=0.0)


def frey_pose(arm, angle):
    return zero_pose(arm, shoulder_flexion=D(25), elbow_flexion=D(angle),
                     forearm_pronation=D(-75))


def strength(arm, angle, parts=None):
    """The strength test's flexion moment (common/mod.rs `strength`): muscles that flex fully
    active, the others at activation 0.01, tendons stretching in balance; N m."""
    q = frey_pose(arm, angle)
    total = 0.0
    for name, m in arm.muscles.items():
        r = moment_arm(arm, m, q, "elbow_flexion")
        if abs(r) < 1e-9:
            continue
        length = path(arm, m, q)[0]
        f = tension(m, length, active=1.0 if r > 0 else 0.01)
        total += r * f
        if parts is not None and r > 0:
            parts[name] = (r, f)
    return total


def with_elbow_radius(arm, name, radius):
    """A copy of the atlas arm with one muscle's elbow cylinder at a new radius and its tendon
    slack length re-set so that its fibres are as long as before at the builder's calibration
    pose (every joint at zero, elbow 10 degrees; brachioradialis 0 degrees)."""
    data = copy.deepcopy(arm.data)
    m = [x for x in data["muscles"] if x["name"] == name][0]
    cal = zero_pose(arm, elbow_flexion=D(0 if name == "brachioradialis" else 10))
    before = path(arm, arm.muscles[name], cal)[0]
    for w in m["wraps"]:
        if w["body"] == "humerus" and "cylinder" in w["surface"]:
            w["surface"]["cylinder"]["radius"] = radius
    new = Arm(data)
    after = path(new, new.muscles[name], cal)[0]
    m["tendon_slack_length"] += after - before
    return Arm(data)


base = Arm()
frey = base.scaled(STATURE, MASS)

# ----------------------------------------------------------------- 1. the re-implementation
print("1. Reproduces models/arm/build-report.md")
row = neutral(base, "biceps_long", [0, 30, 90, 130])
for a, v, p in zip([0, 30, 90, 130], row, ["15.4", "21.0", "45.5", "38.3"]):
    check(f"biceps_long, pronation 0, {a} deg (mm)", v, p)
row = neutral(base, "brachialis", [20, 40, 110])
for a, v, p in zip([20, 40, 110], row, ["11.4", "14.1", "28.2"]):
    check(f"brachialis, pronation 0, {a} deg (mm)", v, p)
row = arms_at(base, "brachioradialis", [20, 110], forearm_pronation=D(-75))
for a, v, p in zip([20, 110], row, ["13.1", "52.9"]):
    check(f"brachioradialis, pronation -75, {a} deg (mm)", v, p)
FREY_MODEL = {}
for a, p in zip([15, 40, 65, 90, 110], ["29.6", "46.8", "66.3", "68.2", "59.1"]):
    FREY_MODEL[a] = check(f"flexion strength at freylaw2012's size, {a} deg (N m)",
                          strength(frey, a), p)

# ----------------------------------------------------------------- 2. the model's moment arms
print("2. The model's moment arms (atlas size, mm)")
ANG = [0, 10, 15, 20, 25, 30, 40, 60, 90, 120]
printed_neutral = {
    "biceps_long": ["15.4", "15.4", "15.4", "15.4", "17.9", "21.0", "26.9", "36.9", "45.5", "42.5"],
    "biceps_short": ["15.4", "15.4", "15.4", "15.8", "19.1", "22.2", "28.2", "38.0", "45.8", "41.8"],
    "brachialis": ["11.4", "11.4", "11.4", "11.4", "11.4", "11.4", "14.1", "20.3", "26.8", "27.7"],
    "brachioradialis": ["13.0", "13.0", "13.7", "17.3", "20.8", "24.2", "30.8", "41.9", "51.4", "48.2"],
    "pronator_teres": ["10.3", "10.3", "10.3", "10.3", "10.3", "10.3", "10.3", "10.5", "8.5", "3.9"],
}
printed_frey = {
    "biceps_long": ["15.5", "16.8", "20.1", "23.3", "26.4", "29.3", "34.8", "43.4", "48.0", "39.3"],
    "biceps_short": ["15.4", "18.2", "21.5", "24.7", "27.7", "30.7", "36.0", "44.1", "47.7", "37.7"],
    "brachialis": ["11.4", "11.4", "11.4", "11.4", "11.4", "11.4", "14.1", "20.3", "26.8", "27.7"],
    "brachioradialis": ["13.1", "13.1", "13.1", "13.1", "15.9", "19.5", "26.5", "38.8", "51.0", "51.4"],
    "pronator_teres": ["10.1", "10.1", "10.1", "10.1", "10.1", "10.1", "10.1", "10.2", "9.1", "5.2"],
}
NEU = {}
for name in FLEXORS:
    NEU[name] = neutral(base, name, ANG)
    fr = arms_at(base, name, ANG, forearm_pronation=D(-75), shoulder_flexion=D(25))
    for a, v, p in zip(ANG, NEU[name], printed_neutral[name]):
        check(f"{name}, neutral, {a} deg", v, p)
    for a, v, p in zip(ANG, fr, printed_frey[name]):
        check(f"{name}, freylaw2012 posture, {a} deg", v, p)

print("   without the elbow cylinder (neutral): what the attachments alone give")
printed_bare = {
    "biceps_long": ["1.3", "8.0", "11.4", "14.7", "17.9"],
    "brachialis": ["-0.5", "3.3", "5.2", "7.0", "8.8"],
    "brachioradialis": ["2.6", "10.1", "13.7", "17.3", "20.8"],
    "pronator_teres": ["6.4", "7.7", "8.2", "8.7", "9.2"],
}
for name, pr in printed_bare.items():
    m = copy.deepcopy(base.muscles[name])
    m["wraps"] = [w for w in m["wraps"]
                  if not (w["body"] == "humerus" and "cylinder" in w["surface"])]
    for a, p in zip([0, 10, 15, 20, 25], pr):
        v = 1000 * moment_arm(base, m, zero_pose(base, elbow_flexion=D(a), forearm_pronation=0.0),
                              "elbow_flexion")
        check(f"{name} without its elbow cylinder, {a} deg", v, p)
for name, p in [("biceps_long", "15.47"), ("brachialis", "11.50"), ("brachioradialis", "13.16"),
                ("pronator_teres", "10.46")]:
    r = [w for w in base.muscles[name]["wraps"]
         if w["body"] == "humerus" and "cylinder" in w["surface"]][0]["surface"]["cylinder"]["radius"]
    check(f"{name}: elbow cylinder radius (mm)", 1000 * r, p)

print("   the shoulder's effect on the biceps's elbow moment arm (forearm -75 deg, shoulder 0 vs 25)")
for name, p in [("biceps_long", "0.00"), ("biceps_short", "0.24")]:
    worst = 0.0
    for a in (0, 10, 15, 40):
        v0, v25 = (1000 * moment_arm(base, base.muscles[name],
                                     zero_pose(base, elbow_flexion=D(a), forearm_pronation=D(-75),
                                               shoulder_flexion=D(s)), "elbow_flexion")
                   for s in (0, 25))
        worst = max(worst, abs(v25 - v0))
    check(f"{name}: largest change at 0-40 deg (mm)", worst, p)

print("   averages over 20-120 deg and peaks, neutral (murray2000's definitions)")
M2000 = {  # peak mean, SD; average mean, SD (cm), murray2000 Table 2, n = 10 (brachialis 9)
    "biceps_long": (4.7, 0.4, 3.7, 0.3), "brachialis": (2.6, 0.3, 2.1, 0.3),
    "brachioradialis": (7.7, 0.7, 5.4, 0.6), "pronator_teres": (1.7, 0.3, 1.2, 0.2),
}
printed_avg = {"biceps_long": ("36.7", "45.9", "-0.1", "-0.3"),
               "brachialis": ("21.4", "28.2", "0.1", "0.7"),
               "brachioradialis": ("41.6", "52.0", "-2.1", "-3.6"),
               "pronator_teres": ("9.0", "10.5", "-1.5", "-2.2")}
for name, (avg_p, pk_p, z_avg_p, z_pk_p) in printed_avg.items():
    vals = neutral(base, name, list(range(20, 121)))
    avg, pk = sum(vals) / len(vals), max(vals)
    pm, ps, am, asd = M2000[name]
    check(f"{name}: average 20-120 (mm)", avg, avg_p)
    check(f"{name}: peak (mm)", pk, pk_p)
    check(f"{name}: z of average against murray2000", (avg / 10 - am) / asd, z_avg_p)
    check(f"{name}: z of peak against murray2000", (pk / 10 - pm) / ps, z_pk_p)

print("   the line model at P18's tissue state (elbow 19.372 deg, atlas pose otherwise)")
q18 = {"elbow_flexion": D(19.372)}
for name, p in [("biceps_long", "23.0"), ("brachialis", "11.4"), ("brachioradialis", "13.1")]:
    check(f"{name} at P18's state (mm)", 1000 * moment_arm(base, base.muscles[name], q18,
                                                           "elbow_flexion"), p)

# ----------------------------------------------------------------- 3. against murray1995
print("3. Against murray1995's two cadaver arms (forearm neutral; read off Fig. 4, cm)")
# angle: (male, female); the long head of biceps only was measured.
M1995 = {
    "biceps_long": {25: (2.20, 1.85), 40: (2.85, 2.52), 60: (3.38, 3.35), 90: (3.75, 3.94)},
    "brachialis": {25: (1.40, 1.72), 40: (1.69, 1.68), 60: (2.19, 2.08), 90: (2.90, 2.42)},
    "brachioradialis": {25: (1.36, 0.70), 40: (2.63, 1.43), 60: (3.97, 2.78), 90: (5.21, 4.68)},
    "pronator_teres": {25: (1.30, 0.32), 40: (1.56, 0.47), 60: (1.85, 0.75), 90: (2.20, 1.10)},
}
CV = {n: M2000[n][1] / M2000[n][0] for n in M2000}  # between-arm CV of the peak, murray2000
printed_cmp = {  # (cadaver mean mm, SD used mm, model mm, z)
    ("biceps_long", 25): ("20.3", "2.5", "17.9", "-0.96"),
    ("biceps_long", 40): ("26.9", "2.3", "26.9", "0.02"),
    ("biceps_long", 60): ("33.7", "2.9", "36.9", "1.15"),
    ("biceps_long", 90): ("38.5", "3.3", "45.5", "2.14"),
    ("brachialis", 25): ("15.6", "2.3", "11.4", "-1.85"),
    ("brachialis", 40): ("16.9", "1.9", "14.1", "-1.41"),
    ("brachialis", 60): ("21.4", "2.5", "20.3", "-0.41"),
    ("brachialis", 90): ("26.6", "3.4", "26.8", "0.07"),
    ("brachioradialis", 25): ("10.3", "4.7", "20.8", "2.25"),
    ("brachioradialis", 40): ("20.3", "8.5", "30.8", "1.23"),
    ("brachioradialis", 60): ("33.8", "8.4", "41.9", "0.96"),
    ("brachioradialis", 90): ("49.5", "4.5", "51.4", "0.44"),
    ("pronator_teres", 25): ("8.1", "6.9", "10.3", "0.32"),
    ("pronator_teres", 40): ("10.2", "7.7", "10.3", "0.02"),
    ("pronator_teres", 60): ("13.0", "7.8", "10.5", "-0.32"),
    ("pronator_teres", 90): ("16.5", "7.8", "8.5", "-1.03"),
}
for name, by_angle in M1995.items():
    for a, (m, f) in by_angle.items():
        mean = 5 * (m + f)  # mm
        sd = max(10 * abs(m - f) / math.sqrt(2), CV[name] * mean)
        model = NEU[name][ANG.index(a)]
        cm, cs, cmod, cz = printed_cmp[(name, a)]
        check(f"{name} {a} deg: cadaver mean (mm)", mean, cm)
        check(f"{name} {a} deg: SD used (mm; larger of the pair's and murray2000's CV)", sd, cs)
        check(f"{name} {a} deg: model (mm)", model, cmod)
        check(f"{name} {a} deg: z", (model - mean) / sd, cz)
# murray1995's own SIMM model (a model, not a measurement) and snoeck2021 near extension
note("murray1995 model, read off Fig. 4 (cm): 0 deg BIC 1.30 BRA 0.90 BRD 1.45 PT 0.20; "
     "15 deg 1.75 1.28 2.20 0.40; 25 deg 2.02 1.55 2.65 0.54")
check("snoeck2021 biceps lever 15 mm at 9 deg: model biceps_long neutral at 9 deg (mm)",
      neutral(base, "biceps_long", [9])[0], "15.4")

# ----------------------------------------------------------------- 4. strength, where it comes from
print("4. The flexion moment at freylaw2012's size, muscle by muscle")
printed_parts = {15: {"brachialis": ("12.0", "787"), "biceps_long": ("21.0", "390"),
                      "biceps_short": ("22.5", "267"), "brachioradialis": ("13.8", "133"),
                      "pronator_teres": ("10.6", "220")},
                 40: {"brachialis": ("14.8", "873"), "biceps_long": ("36.4", "354"),
                      "biceps_short": ("37.7", "245"), "brachioradialis": ("27.7", "138"),
                      "pronator_teres": ("10.5", "264")}}
SUMS = {}
for a in (15, 40):
    parts = {}
    total = strength(frey, a, parts)
    five = 0.0
    for name in FLEXORS:
        r, f = parts[name]
        rp, fp = printed_parts[a][name]
        check(f"{a} deg {name}: moment arm (mm)", 1000 * r, rp)
        check(f"{a} deg {name}: tension (N)", f, fp)
        five += r * f
    SUMS[a] = (five, sum(f for n, (r, f) in parts.items() if n in FLEXORS))
    note(f"{a} deg: five flexors {five:.2f} N m of {total:.2f}")
check("15 deg: the five flexors' moment (N m)", SUMS[15][0], "27.8")
check("40 deg: the five flexors' moment (N m)", SUMS[40][0], "41.6")
check("15 deg: gap to freylaw2012's mean (N m)", FREY[15][0] - FREY_MODEL[15], "26.8")
check("15 deg: the five flexors' tension (N)", SUMS[15][1], "1798")
check("15 deg: mean moment arm needed of the five to close the gap at these tensions (mm)",
      1000 * (SUMS[15][0] + FREY[15][0] - FREY_MODEL[15]) / SUMS[15][1], "30.3")
check("15 deg: factor on every flexor moment arm that closes the gap",
      (SUMS[15][0] + FREY[15][0] - FREY_MODEL[15]) / SUMS[15][0], "1.96")
parts15 = {}
strength(frey, 15, parts15)
for name, p in [("brachialis", "0.79"), ("biceps_long", "0.39"), ("biceps_short", "0.27"),
                ("brachioradialis", "0.13"), ("pronator_teres", "0.22")]:
    check(f"15 deg: N m per mm of {name}'s moment arm", parts15[name][1] / 1000, p)

# ----------------------------------------------------------------- 5. proposals
print("5. Proposed path changes and the strength they give (freylaw2012's size)")


def report_variant(label, arm_atlas, printed):
    arm_s = arm_atlas.scaled(STATURE, MASS)
    for a, p in zip([15, 40, 65, 90, 110], printed):
        v = strength(arm_s, a)
        check(f"{label}: {a} deg (N m)", v, p[0])
        check(f"{label}: {a} deg z", (v - FREY[a][0]) / FREY[a][1], p[1])


report_variant("as built", base, [("29.6", "-1.98"), ("46.8", "-1.09"), ("66.3", "0.26"),
                                  ("68.2", "0.62"), ("59.1", "0.19")])
bra15 = with_elbow_radius(base, "brachialis", 0.0156)
check("brachialis at r = 15.6 mm, neutral 25 deg (mm)", neutral(bra15, "brachialis", [25])[0], "15.5")
check("brachialis at r = 15.6 mm, neutral 40 deg (mm)", neutral(bra15, "brachialis", [40])[0], "15.5")
check("brachialis at r = 15.6 mm, neutral 90 deg (mm)", neutral(bra15, "brachialis", [90])[0], "26.8")
report_variant("brachialis elbow radius 15.6 mm", bra15,
               [("33.1", "-1.73"), ("48.5", "-0.97"), ("66.5", "0.27"), ("67.5", "0.57"),
                ("58.3", "0.14")])
bra17 = with_elbow_radius(base, "brachialis", 0.0172)
report_variant("brachialis elbow radius 17.2 mm", bra17,
               [("34.5", "-1.62"), ("50.2", "-0.86"), ("66.5", "0.27"), ("67.2", "0.54"),
                ("57.9", "0.11")])
# brachioradialis held at the cadaver mean near extension is not a radius change: at 25 deg
# its path is already off the cylinder (section 2). Its moment at 15 deg if it had the cadaver
# arms' leverage (about 4 mm at 15 deg, extrapolated from Fig. 4), at the same tension:
parts = {}
strength(frey, 15, parts)
r, f = parts["brachioradialis"]
check("brachioradialis at cadaver leverage (4 mm), change at 15 deg (N m)",
      (0.004 * 1.801 / 1.72 - r) * f, "-1.3")

# ----------------------------------------------------------------- 6. an angle offset instead?
print("6. How far the dynamometer angle would have to be from the joint angle")
for a, p in [(20, "32.3"), (25, "35.4"), (30, "38.3")]:
    check(f"model strength at {a} deg (N m)", strength(frey, a), p)
summary()
