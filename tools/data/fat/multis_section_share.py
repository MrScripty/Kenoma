"""Append rows: subcutaneous fat share of the mid-segment cross-section (MULTIS), circular section assumed.

usage: multis_section_share.py TRIALS SUBJECTS TABLE_TO_APPEND
"""
import csv, math, statistics as st, sys

S = {r["subject"]: r for r in csv.DictReader(open(sys.argv[2]))}
EX = {("MULTIS015-1", 9), ("MULTIS015-1", 10), ("MULTIS015-1", 11), ("MULTIS015-1", 26), ("MULTIS015-1", 29), ("MULTIS040-1", 56)}
T = {}
for t in csv.DictReader(open(sys.argv[1])):
    if (t["subject"], int(t["run"])) in EX:
        continue
    T[(t["subject"], t["location"])] = t
COND = ("living adults, right arm; central circumference by tape and the mean of the four central-site skin and fat thicknesses "
        "(MULTIS ultrasound, minimal force); limb section taken as a circle")
LOC = "archive.simtk.org/multis (doi 10.18735/S5R97F): Configuration/<subject>.xml and TissueThickness/UltrasoundManual; computed here"
groups = (("men aged 18-35 with BMI 18.5-25", lambda s, b: s["sex"] == "Male" and float(s["age"]) <= 35 and 18.5 <= b < 25),
          ("men", lambda s, b: s["sex"] == "Male"), ("women", lambda s, b: s["sex"] == "Female"))
rows = []
for lab, f in groups:
    for seg, key, name in (("UA", "Upper_Arm", "upper arm"), ("LA", "Lower_Arm", "forearm")):
        v = []
        for sid, s in S.items():
            h = float(s["height"]) / 100
            b = float(s["mass"]) / h / h
            if not f(s, b):
                continue
            locs = [(sid, f"{seg}_{x}C") for x in "APML"]
            if not all(k in T for k in locs):
                continue
            sk = st.mean(float(T[k]["skin_mean"]) for k in locs)
            fa = st.mean(float(T[k]["fat_mean"]) for k in locs)
            r = float(s[key + ":Central Circumference"]) * 10 / 2 / math.pi
            ro, ri = r - sk, r - sk - fa
            v.append((ro ** 2 - ri ** 2) / r ** 2)
        rows.append(["subcutaneous fat share of the limb cross-section at the central circumference",
                     f"{name}, central level; MULTIS in vivo {lab}", f"{st.mean(v):.3f}", "fraction of section area",
                     f"{st.stdev(v):.3f}", "SD", len(v), COND, LOC, "full",
                     "Area of the annulus between the skin's inner surface and the fat's inner surface over the area of a circle of the "
                     "measured circumference, per subject, then averaged. Excludes fat below the deep fascia. Computed here (circular section assumed).",
                     "neumann2018"])
with open(sys.argv[3], "a", newline="") as fh:
    csv.writer(fh).writerows(rows)
for r in rows:
    print(r[1], r[2], r[4], r[6])
