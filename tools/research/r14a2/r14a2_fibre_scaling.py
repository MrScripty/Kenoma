"""R14a2 (reports/r14a2-triceps-fibre-scaling.md): every "computed here" number, recomputed.

What it does, by report section:
- 2.1  Murray 2000's ten specimens: humerus length mean, SD and coefficient of variation (CV), from
       the committed reference/measurements/a_murray2000_table1_specimens.csv; the lateral and long
       heads' optimal fascicle length CV from a_murray2000_table2_elbow_muscle_summary.csv.
       The largest share of fibre-length variance that humerus length could explain if fibres
       scaled isometrically (in proportion) with the humerus: r2_max = (CV_h / CV_f)^2 (log-normal
       approximation); the sample size needed to detect that correlation (Fisher z, two-sided
       alpha 0.05, power 0.8).
- 2.2  Renormalising Murray's 2.8 um lengths to the model's 2.7 um (multiply by 2.7/2.8).
- 2.3  The model's subject: joint-centre humerus length from models/arm/arm.json landmarks
       (shoulder_centre to elbow_centre) and stature; the atlas humerus's greatest length, 309.35 mm,
       is taken from tools/research/r14/r14g_septum_width.py's printed output (not recomputed here);
       the isometric-scaling sensitivity (Murray's lateral head scaled by humerus length).
- 3    Same-study ratios medial/lateral, medial/long, lateral/long and medial over the geometric
       mean of lateral and long, from printed values (Ruggiero's from the committed CSV); the
       composites as n-weighted geometric means with the between-study SD of the log ratios;
       the derived medial-head values on Murray's renormalised lateral and long heads.
- 4    The in-vivo route: Akima's resting medial-head fascicle lengths read from the figure of the
       KAKENHI 17H02142 final report (8.7, 8.2, 7.6 cm at 120, 90, 60 deg of flexion), the passive
       slope, and the optimal length implied under Murray's assumption that the triceps sits at
       2.1/2.8 = 0.75 of optimal at 10 deg flexion, for two slopes (measured passive fascicle slope;
       muscle-tendon slope with a rigid tendon).

Inputs (sha256 at 2026-11-17; the script prints the current hashes and warns if they differ):
  reference/measurements/a_murray2000_table1_specimens.csv      e6153411876557fc9491990362d4ec8184665bb8547b924aee221f0ddebd44ab
  reference/measurements/a_murray2000_table2_elbow_muscle_summary.csv 537173149d26a5e5e21dbc7432fb732d67afb26cbbf664634a4028cb95214ec9
  reference/measurements/b_ruggiero2016_table2_upper_limb_architecture.csv 14f439a1f9320498966f21893694c1ebf7ee77a5a4c98362477dc69113c41ceb
  models/arm/arm.json                                            289aca6ff930cdc01538eda66a02369845274bd79fe390c380c6507aff9b6994
Printed values from sources (not files): friden2001deltoid abstract (64.5, 66.5, 85.3 mm, n 10);
li2016tong Table 2 (healthy 8.8, 11.0, 9.2 cm, n 5); akima2020 / KAKENHI 17H02142 report Fig. 2
(read from the graph to 0.1 cm; n 17 in the report's methods, 13 in the paper's abstract);
son2024 (r2 values, quoted only).

Command:  python3 -I tools/research/r14a2/r14a2_fibre_scaling.py
Expected: every line "ok"; "N of N values match the report"; exit status 0.
"""
import csv
import hashlib
import json
import math
import os
import sys

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "r14"))
from arith import check, note, summary  # noqa: E402

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", "..", ".."))
FILES = {
    "reference/measurements/a_murray2000_table1_specimens.csv": "e6153411876557fc9491990362d4ec8184665bb8547b924aee221f0ddebd44ab",
    "reference/measurements/a_murray2000_table2_elbow_muscle_summary.csv": "537173149d26a5e5e21dbc7432fb732d67afb26cbbf664634a4028cb95214ec9",
    "reference/measurements/b_ruggiero2016_table2_upper_limb_architecture.csv": "14f439a1f9320498966f21893694c1ebf7ee77a5a4c98362477dc69113c41ceb",
    "models/arm/arm.json": "289aca6ff930cdc01538eda66a02369845274bd79fe390c380c6507aff9b6994",
}
# R14n withdrew three of Murray 2000's ten specimen rows (lines 2, 3 and 9) to the git-ignored local
# copy on 2026-11-18 (tools/data/r14n_withdraw.py). The full table is read from that copy when it is
# present ($KENOMA_LOCAL, default local/); without it the committed seven rows are read and the
# specimen statistics of section 2.1 no longer match the report.
WITHDRAWN = os.path.join(os.environ.get("KENOMA_LOCAL", os.path.join(ROOT, "local")), "r14n-withdrawn-2026-11-18")


def path(rel):
    local = os.path.join(WITHDRAWN, rel)
    return local if os.path.isfile(local) else os.path.join(ROOT, rel)


for rel, want in FILES.items():
    with open(path(rel), "rb") as fh:
        got = hashlib.sha256(fh.read()).hexdigest()
    print("sha256", got, rel, "" if got == want else "(CHANGED since the report: values below may move)")


def rows(rel):
    with open(path(rel), newline="", encoding="utf-8") as fh:
        return list(csv.DictReader(fh))


def mean_sd(v):
    m = sum(v) / len(v)
    return m, math.sqrt(sum((x - m) ** 2 for x in v) / (len(v) - 1))


def wgeo(pairs):
    """n-weighted geometric mean of ratios and the unweighted between-study SD of ln(ratio)."""
    n = sum(w for _, w in pairs)
    lm = sum(w * math.log(r) for r, w in pairs) / n
    logs = [math.log(r) for r, _ in pairs]
    m = sum(logs) / len(logs)
    sd = math.sqrt(sum((x - m) ** 2 for x in logs) / (len(logs) - 1))
    return math.exp(lm), sd


def n_for_r(r):
    return ((1.959964 + 0.841621) / math.atanh(r)) ** 2 + 3


print("-- 2.1 Murray 2000: size and fascicle-length spread")
hum = [float(r["humerus_length_orig"]) for r in rows("reference/measurements/a_murray2000_table1_specimens.csv")]
hm, hsd = mean_sd(hum)
check("humerus length mean, cm", hm, "32.0")
check("humerus length SD, cm", hsd, "1.4")
cv_h = hsd / hm
check("humerus length CV, %", 100 * cv_h, "4.4")
check("humerus max/min", max(hum) / min(hum), "1.16")
t2 = {r["muscle"]: r for r in rows("reference/measurements/a_murray2000_table2_elbow_muscle_summary.csv")}
lat = t2["triceps brachii lateral head"]
lng = t2["triceps brachii long head"]
cv_lat = float(lat["optimal_fascicle_length_sd_orig"]) / float(lat["optimal_fascicle_length_mean_orig"])
cv_lng = float(lng["optimal_fascicle_length_sd_orig"]) / float(lng["optimal_fascicle_length_mean_orig"])
check("lateral head fascicle CV, %", 100 * cv_lat, "30")
check("long head fascicle CV, %", 100 * cv_lng, "17")
r2_lat = (cv_h / cv_lat) ** 2
r2_lng = (cv_h / cv_lng) ** 2
check("r2 max under isometric scaling, lateral", r2_lat, "0.02")
check("r2 max under isometric scaling, long", r2_lng, "0.07")
check("n to detect that r, lateral", n_for_r(math.sqrt(r2_lat)), "350", tol=15)
check("n to detect that r, long", n_for_r(math.sqrt(r2_lng)), "110", tol=5)

print("-- 2.2 renormalised to 2.7 um")
lat27 = float(lat["optimal_fascicle_length_mean_orig"]) * 10 * 2.7 / 2.8
lng27 = float(lng["optimal_fascicle_length_mean_orig"]) * 10 * 2.7 / 2.8
check("Murray lateral at 2.7 um, mm", lat27, "89.7")
check("Murray long at 2.7 um, mm", lng27, "122.5")
check("Murray long at 2.7 um if multiplied the wrong way (2.8/2.7), mm", 127 * 2.8 / 2.7, "131.7")
check("Murray lateral the wrong way (r14a's 96), mm", 93 * 2.8 / 2.7, "96.4")

print("-- 2.3 the model's subject")
arm = json.load(open(os.path.join(ROOT, "models/arm/arm.json"), encoding="utf-8"))
lm = {l["name"]: l["at"] for l in arm["landmarks"]}
jc = 1000 * math.dist(lm["shoulder_centre"], lm["elbow_centre"])
check("joint-centre humerus length, mm", jc, "274.8")
check("stature, m", arm["subject"]["stature_m"], "1.72")
ATLAS_HUM = 309.35  # greatest length, r14g_septum_width.py
check("atlas humerus / Murray mean humerus", ATLAS_HUM / (10 * hm), "0.967")
check("Murray lateral scaled isometrically to the atlas humerus, mm", lat27 * ATLAS_HUM / (10 * hm), "86.7")
check("atlas humerus / stature", ATLAS_HUM / 1720, "0.180")

print("-- 3 same-study ratios")
rug = {r["muscle_as_printed"]: r for r in rows("reference/measurements/b_ruggiero2016_table2_upper_limb_architecture.csv")}
r_lat = float(rug["Triceps Brachii Lateral Head"]["optimal_fascicle_length_cm"])
r_lng = float(rug["Triceps Brachii Long Head"]["optimal_fascicle_length_cm"])
r_med = float(rug["Triceps Brachii Medial Head"]["optimal_fascicle_length_cm"])
STUDIES = {  # medial, lateral, long (any one unit), n
    "friden2001": (64.5, 66.5, 85.3, 10),
    "li2016 healthy": (8.8, 11.0, 9.2, 5),
    "ruggiero2016": (r_med, r_lat, r_lng, 1),
    "akima rest 90 deg": (8.2, None, 8.2, 13),
}
PR = {"friden2001": ("0.97", "0.76", "0.78", "0.86"),
      "li2016 healthy": ("0.80", "0.96", "1.20", "0.87"),
      "ruggiero2016": ("0.68", "0.62", "0.90", "0.65"),
      "akima rest 90 deg": (None, "1.00", None, None)}
ml, mg, mo, lo = [], [], [], []
for s, (m, la, lg, n) in STUDIES.items():
    p = PR[s]
    if la:
        ml.append((check(f"{s} medial/lateral", m / la, p[0]), n))
        lo.append((check(f"{s} lateral/long", la / lg, p[2]), n))
        mg.append((check(f"{s} medial/sqrt(lateral*long)", m / math.sqrt(la * lg), p[3]), n))
    mo.append((check(f"{s} medial/long", m / lg, p[1]), n))
check("murray2000 lateral/long", 9.3 / 12.7, "0.73")
check("akima rest 120 deg flexion medial/long", 8.7 / 8.7, "1.00")
check("akima rest 60 deg flexion medial/long", 7.6 / 8.0, "0.95")
check("li2016 hemiparetic medial/long", 10.9 / 10.5, "1.04")
check("langenderfer as quoted medial/long", 14.5 / 17.6, "0.82")
check("an1981 as quoted lateral/long", 8.4 / 10.2, "0.82")
check("amis1979 as quoted lateral/long", 6.8 / 7.4, "0.92")

c_ml, s_ml = wgeo(ml)
c_mo, s_mo = wgeo(mo)
c_mg, s_mg = wgeo(mg)
check("composite medial/lateral (n-weighted geometric)", c_ml, "0.89")
check("between-study SD ln, medial/lateral", s_ml, "0.18")
check("composite medial/long", c_mo, "0.89")
check("between-study SD ln, medial/long", s_mo, "0.23")
check("composite medial/geomean", c_mg, "0.85")
check("between-study SD ln, medial/geomean", s_mg, "0.17")
c_ml2, s_ml2 = wgeo(ml[:2])
c_mo2, s_mo2 = wgeo(mo[:2] + mo[3:])
check("without ruggiero: medial/lateral", c_ml2, "0.91")
check("without ruggiero: medial/long", c_mo2, "0.90")
geo27 = math.sqrt(lat27 * lng27)
check("Murray geometric mean lateral-long at 2.7, mm", geo27, "104.8")
v1 = check("derived medial via lateral, mm", c_ml * lat27, "80")
v2 = check("derived medial via long, mm", c_mo * lng27, "109")
v3 = check("derived medial via geomean, mm", c_mg * geo27, "89")
check("via lateral, low (ratio x exp(-SD)), mm", c_ml * math.exp(-s_ml) * lat27, "67")
check("via lateral, high, mm", c_ml * math.exp(s_ml) * lat27, "96")
check("via geomean, low, mm", c_mg * math.exp(-s_mg) * geo27, "75")
check("via geomean, high, mm", c_mg * math.exp(s_mg) * geo27, "105")
check("via long, low, mm", c_mo * math.exp(-s_mo) * lng27, "87")
check("via long, high, mm", c_mo * math.exp(s_mo) * lng27, "136")
check("range of the three ratio routes' centres, mm", max(v1, v2, v3) - min(v1, v2, v3), "28")
check("via lateral without ruggiero, mm", c_ml2 * lat27, "82")

print("-- 4 in-vivo route (akima, resting, read from figure)")
slope = (87 - 76) / math.radians(60)
check("passive medial fascicle slope 60-120 deg flexion, mm/rad", slope, "10.5")
rigid = 20 * math.cos(math.radians(9))
check("rigid-tendon fibre slope (20 mm moment arm, 9 deg), mm/rad", rigid, "19.8")
d80 = math.radians(80)
lo_a = (82 - slope * d80) / 0.75
lo_b = (82 - rigid * d80) / 0.75
check("Lopt with passive slope, mm", lo_a, "90")
check("Lopt with rigid-tendon slope, mm", lo_b, "73")
check("resting length at 90 deg / 85 mm", 82 / 85, "0.96")
check("akima height ratio to the model (165.3/172)", 165.3 / 172, "0.96")
check("murray 2.1/2.8", 2.1 / 2.8, "0.75")

print("-- 5 operating range for the recommended 85 mm (MTU change 51 mm from r14a 2.4)")
check("fraction of 85 mm", 51 / 85, "0.60")
check("PCSA factor 114 -> 85 at fixed volume", 114 / 85, "1.34")
check("PCSA factor 75 -> 85", 75 / 85, "0.88")
print("-- other numbers of the report")
check("1.2 lateral / Murray humerus", lat27 / (10 * hm), "0.28")
check("1.2 long / Murray humerus", lng27 / (10 * hm), "0.38")
check("1.2 model lateral / atlas humerus", 90 / ATLAS_HUM, "0.29")
check("1.2 akima 82 mm scaled to 1.72 m", 82 * 172 / 165.3, "85")
check("1.1 nelson2018 non-paretic lateral, mm", 9.8 / 0.159, "62")
check("2.3 Holzbaur stature ratio low", 1.575 / 1.72, "0.92")
check("2.3 Holzbaur stature ratio high", 1.88 / 1.72, "1.09")
check("3.3 via lateral scaled by humerus", 80 * ATLAS_HUM / (10 * hm), "77")
check("3.3 via geomean scaled by humerus", 89 * ATLAS_HUM / (10 * hm), "86")
check("5 R14a ratios on the right base, low", 0.68 * lat27, "61")
check("5 R14a ratios on the right base, high", 0.97 * lat27, "87")
check("5 Friden lateral below Murray's (2.7), %", 100 * (1 - 66.5 / lat27), "26")
check("4.2 lim2001 deep vs superficial, % shorter", 100 * (1 - 82 / 108), "24")
note("son2024 (quoted, not computed): fibre length vs body mass r2 0.04 +/- 0.05; vs femur 0.06 +/- 0.06")
summary()
