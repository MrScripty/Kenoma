"""Summarise MULTIS in vivo arm skin and fat thickness by site, sex and BMI; fit fat on age, sex and BMI.

usage: multis_stats.py TRIALS_CSV SUBJECTS_CSV OUT_ROWS_CSV OUT_SUMMARY_TXT
Uses numpy (run with a Python that has it).
"""
import csv, sys, statistics as st
import numpy as np

trials = list(csv.DictReader(open(sys.argv[1])))
subs = {r["subject"]: r for r in csv.DictReader(open(sys.argv[2]))}
OUT, SUMMARY = sys.argv[3], sys.argv[4]
log = open(SUMMARY, "w")


def say(*a):
    print(*a, file=log)


# Exclusions from the project's TestingNotes.txt (fat boundary unclear, or labels uncertain)
EXCLUDE = {("MULTIS015-1", 9), ("MULTIS015-1", 10), ("MULTIS015-1", 11),  # fat/muscle boundary unclear
           ("MULTIS015-1", 26), ("MULTIS015-1", 29),                      # possible proximal/distal swap, '(?)'
           ("MULTIS040-1", 56)}                                           # 'use caution'
SEG = {"UA": "upper arm", "LA": "forearm"}
SIDE = {"A": "anterior", "P": "posterior", "M": "medial", "L": "lateral"}
LEV = {"P": "proximal", "C": "central", "D": "distal"}

# per subject x location: mean over accepted trials (accepted == TRUE), else over all trials
by = {}
for t in trials:
    if (t["subject"], int(t["run"])) in EXCLUDE:
        continue
    if t["fat_mean"] in ("", "None") or t["skin_mean"] in ("", "None"):
        continue
    by.setdefault((t["subject"], t["location"]), []).append(t)
site = {}
n_multi = 0
for k, ts in by.items():
    acc = [t for t in ts if t["accepted"].upper() == "TRUE"] or ts
    if len(acc) > 1:
        n_multi += 1
    site[k] = dict(fat=st.mean(float(t["fat_mean"]) for t in acc), skin=st.mean(float(t["skin_mean"]) for t in acc))
say("subject-locations", len(site), "with >1 trial averaged", n_multi)

info = {}
for sid, s in subs.items():
    try:
        h = float(s["height"]) / 100.0
        m = float(s["mass"])
        info[sid] = dict(age=float(s["age"]), sex=s["sex"], h=h, m=m, bmi=m / h / h, act=s["activity"],
                         ua_len=float(s["Upper_Arm:Length"]), la_len=float(s["Lower_Arm:Length"]),
                         ua_c=float(s["Upper_Arm:Central Circumference"]),
                         la_c=float(s["Lower_Arm:Central Circumference"]),
                         ua_pos={"P": float(s["Upper_Arm:Shoulder landmark to Proximal Circumference"]),
                                 "C": float(s["Upper_Arm:Shoulder landmark to Central Circumference"]),
                                 "D": float(s["Upper_Arm:Shoulder landmark to Distal Circumference"])},
                         la_pos={"P": float(s["Lower_Arm:Elbow landmark to Proximal Circumference"]),
                                 "C": float(s["Lower_Arm:Elbow landmark to Central Circumference"]),
                                 "D": float(s["Lower_Arm:Elbow landmark to Distal Circumference"])})
    except (ValueError, KeyError) as e:
        say("subject skipped", sid, e)
with_data = sorted({k[0] for k in site} & set(info))
say("subjects with arm data and demographics", len(with_data))

# demographics of the analysed set
for sex in ("Male", "Female", None):
    ids = [i for i in with_data if sex is None or info[i]["sex"] == sex]
    def d(key):
        v = [info[i][key] for i in ids]
        return f"{st.mean(v):.2f} sd {st.stdev(v):.2f} min {min(v):.2f} max {max(v):.2f}"
    say(sex or "all", len(ids), "age", d("age"), "| height", d("h"), "| mass", d("m"), "| BMI", d("bmi"))
for sex in ("Male", "Female"):
    ids = [i for i in with_data if info[i]["sex"] == sex]
    say(sex, "BMI<25", sum(info[i]["bmi"] < 25 for i in ids), "25-30", sum(25 <= info[i]["bmi"] < 30 for i in ids),
        ">=30", sum(info[i]["bmi"] >= 30 for i in ids))
    acts = {}
    for i in ids:
        acts[info[i]["act"]] = acts.get(info[i]["act"], 0) + 1
    say(sex, "activity", acts)
# landmark positions as % of segment length
for seg, key, lk in (("UA", "ua_pos", "ua_len"), ("LA", "la_pos", "la_len")):
    for lev in "PCD":
        v = [100 * info[i][key][lev] / info[i][lk] for i in with_data]
        say(seg, lev, f"position {st.mean(v):.1f} % of segment length (sd {st.stdev(v):.1f})")

rows = []
LOC = "archive.simtk.org/multis (static release, doi 10.18735/S5R97F): <subject>/Configuration/<subject>.xml and TissueThickness/UltrasoundManual/*_A-*_manThick*.xml; computed here"
COND = ("living adults, right arm, supine (prone for posterior sites); Acuson S3000 with 14L5 or 9L4 linear probe on a 6-axis load cell, "
        "probe along the limb axis at minimal force (<2.2 N); boundaries placed by one trained analyst; the mean of the three analysed frames of the one analysed (accepted) trial per subject and site")


def summary(vals):
    v = sorted(vals)
    q = np.percentile(v, [25, 50, 75])
    return st.mean(v), st.stdev(v), q, len(v)


def addrow(quantity, group, vals, note):
    mean, sd, q, n = summary(vals)
    rows.append([quantity, group, f"{mean:.2f}", "mm", f"{sd:.2f}", "SD", n, COND, LOC, "full",
                 f"median {q[1]:.2f}, IQR {q[0]:.2f}-{q[2]:.2f}. " + note, "neumann2018"])


POS = {}
for seg, key, lk in (("UA", "ua_pos", "ua_len"), ("LA", "la_pos", "la_len")):
    for lev in "PCD":
        v = [100 * info[i][key][lev] / info[i][lk] for i in with_data]
        POS[(seg, lev)] = (st.mean(v), st.stdev(v))
LEN_TXT = {"UA": "of the measured upper-arm length from the shoulder landmark", "LA": "of the measured forearm length from the elbow landmark"}
POS_NOTE = {seg: {lev: f"{LEV[lev]} circumference, at {POS[(seg, lev)][0]:.0f} % (SD {POS[(seg, lev)][1]:.0f}) {LEN_TXT[seg]} (computed here from the per-subject tape measures)"
                  for lev in "PCD"} for seg in ("UA", "LA")}
for seg in ("UA", "LA"):
    for lev in "PCD":
        for side in "APML":
            loc = f"{seg}_{side}{lev}"
            for sex, lab in (("Male", "men"), ("Female", "women")):
                ids = [i for i in with_data if info[i]["sex"] == sex and (i, loc) in site]
                if len(ids) < 3:
                    continue
                g = f"{SEG[seg]}, {SIDE[side]}, {LEV[lev]} level; MULTIS in vivo {lab}"
                addrow("subcutaneous fat thickness (uncompressed ultrasound, fat layer only)", g,
                       [site[(i, loc)]["fat"] for i in ids], f"Level: {POS_NOTE[seg][lev]}.")
                addrow("skin thickness (ultrasound, epidermis + dermis)", g,
                       [site[(i, loc)]["skin"] for i in ids], f"Level: {POS_NOTE[seg][lev]}.")


# segment-mean fat (mean of the 12 sites of a segment, subjects with >= 10 sites) by sex and BMI class
def seg_mean(i, seg, key="fat"):
    v = [site[(i, f"{seg}_{s}{l}")][key] for s in "APML" for l in "PCD" if (i, f"{seg}_{s}{l}") in site]
    return st.mean(v) if len(v) >= 10 else None


for seg in ("UA", "LA"):
    for sex, lab in (("Male", "men"), ("Female", "women")):
        for cls, lo, hi in (("BMI < 25", 0, 25), ("BMI 25-30", 25, 30), ("BMI >= 30", 30, 99)):
            ids = [i for i in with_data if info[i]["sex"] == sex and lo <= info[i]["bmi"] < hi and seg_mean(i, seg) is not None]
            if len(ids) < 3:
                continue
            b = [info[i]["bmi"] for i in ids]
            addrow("subcutaneous fat thickness, mean of the 12 sites of the segment", f"{SEG[seg]}, all sites; MULTIS in vivo {lab}, {cls}",
                   [seg_mean(i, seg) for i in ids], f"BMI of the class {st.mean(b):.1f} (range {min(b):.1f}-{max(b):.1f}). Subjects with at least 10 of 12 sites.")

# the subgroup nearest the model's man (22 y, BMI 21.7): men 18-35 y with BMI 18.5-25, central level
young = [i for i in with_data if info[i]["sex"] == "Male" and info[i]["age"] <= 35 and 18.5 <= info[i]["bmi"] < 25]
yb = [info[i]["bmi"] for i in young]
ya = [info[i]["age"] for i in young]
if young:
    say("young lean men", len(young), "age", st.mean(ya), min(ya), max(ya), "BMI", st.mean(yb), min(yb), max(yb))
for seg in ("UA", "LA"):
    for lev in "PCD":
        for side in "APML":
            loc = f"{seg}_{side}{lev}"
            ids = [i for i in young if (i, loc) in site]
            if len(ids) < 3:
                continue
            addrow("subcutaneous fat thickness (uncompressed ultrasound, fat layer only)",
                   f"{SEG[seg]}, {SIDE[side]}, {LEV[lev]} level; MULTIS in vivo men aged 18-35 with BMI 18.5-25",
                   [site[(i, loc)]["fat"] for i in ids],
                   f"Subgroup chosen here as the nearest to the model's man; its age {st.mean(ya):.1f} y ({min(ya):.0f}-{max(ya):.0f}), BMI {st.mean(yb):.1f} ({min(yb):.1f}-{max(yb):.1f}), n {len(young)} before missing sites. Level: {POS_NOTE[seg][lev]}.")

# ratios between sides (within subject, central level), all subjects
for seg in ("UA", "LA"):
    for side in "PML":
        for sex, lab in (("Male", "men"), ("Female", "women")):
            ids = [i for i in with_data if info[i]["sex"] == sex and (i, f"{seg}_{side}C") in site and (i, f"{seg}_AC") in site
                   and site[(i, f"{seg}_AC")]["fat"] > 0.3]
            if len(ids) < 3:
                continue
            r = [site[(i, f"{seg}_{side}C")]["fat"] / site[(i, f"{seg}_AC")]["fat"] for i in ids]
            q = np.percentile(r, [25, 50, 75])
            rows.append([f"ratio of subcutaneous fat thickness, {SIDE[side]} to anterior, central level", f"{SEG[seg]}; MULTIS in vivo {lab}",
                         f"{q[1]:.2f}", "dimensionless", f"{q[0]:.2f}-{q[2]:.2f}", "IQR", len(ids), COND, LOC, "full",
                         "Median of within-subject ratios (value) and interquartile range (spread); subjects whose anterior fat is under 0.3 mm excluded.", "neumann2018"])

# regression: segment-mean fat on age, female, BMI (OLS)
for seg in ("UA", "LA"):
    ids = [i for i in with_data if seg_mean(i, seg) is not None]
    y = np.array([seg_mean(i, seg) for i in ids])
    X = np.array([[1, info[i]["age"], 1 if info[i]["sex"] == "Female" else 0, info[i]["bmi"]] for i in ids], float)
    beta, *_ = np.linalg.lstsq(X, y, rcond=None)
    res = y - X @ beta
    n, k = X.shape
    s2 = res @ res / (n - k)
    se = np.sqrt(np.diag(s2 * np.linalg.inv(X.T @ X)))
    r2 = 1 - res @ res / ((y - y.mean()) @ (y - y.mean()))
    adj = 1 - (1 - r2) * (n - 1) / (n - k)
    say(seg, "OLS fat_mean = b0 + b1 age + b2 female + b3 BMI:", beta, "se", se, "R2", r2, "adjR2", adj, "n", n, "SEE", np.sqrt(s2))
    names = ["intercept", "per year of age", "female (vs male)", "per kg/m2 of BMI"]
    for nm, b, e in zip(names, beta, se):
        rows.append([f"regression coefficient of segment-mean subcutaneous fat thickness: {nm}",
                     f"{SEG[seg]}, mean of 12 sites; MULTIS in vivo, men and women", f"{b:.3f}",
                     "mm" if nm == "intercept" or nm.startswith("female") else ("mm per year" if "age" in nm else "mm per kg/m2"),
                     f"{e:.3f}", "SE", n, COND, LOC, "full",
                     f"Ordinary least squares, fat = b0 + b1 age + b2 female + b3 BMI; R2 {r2:.3f}, adjusted R2 {adj:.3f}, residual SD {np.sqrt(s2):.2f} mm. Computed here.",
                     "neumann2018"])
    # same with log fat? keep linear; also correlation of fat with BMI by sex
    for sex, lab in (("Male", "men"), ("Female", "women")):
        ii = [j for j, i in enumerate(ids) if info[i]["sex"] == sex]
        r = np.corrcoef(y[ii], X[ii, 3])[0, 1]
        say(seg, lab, "r(fat, BMI)", round(r, 3), "n", len(ii))
        rows.append([f"Pearson correlation of segment-mean subcutaneous fat thickness with BMI", f"{SEG[seg]}, mean of 12 sites; MULTIS in vivo {lab}",
                     f"{r:.2f}", "dimensionless", "not applicable", "not applicable", len(ii), COND, LOC, "full", "Computed here.", "neumann2018"])

# frame agreement within a trial
fr = [float(t["fat_range"]) for t in trials if t["fat_range"] not in ("", "None")]
say("within-trial fat range across analysed frames: median", np.median(fr), "p95", np.percentile(fr, 95), "n", len(fr))
nfr = [int(t["n_frames"]) for t in trials]
say("frames per trial", {k: nfr.count(k) for k in set(nfr)})

with open(OUT, "w", newline="") as fh:
    w = csv.writer(fh)
    w.writerow(["quantity", "group", "value", "unit", "spread", "spread_type", "n", "condition", "locator", "read_depth", "note", "source_id"])
    w.writerows(rows)
say("rows", len(rows))
log.close()
print(open(SUMMARY).read())
