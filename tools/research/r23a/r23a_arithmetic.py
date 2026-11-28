#!/usr/bin/env python3
"""R23a arithmetic: measured bed resistances per unit length (section 1), the radial nerve's
division level pooled (section 4), unit conversions for the tunnel pressures (section 5).

Report: docs/plans/accurate-arm-baseline/reports/r23a-nerve-tethering.md.

Inputs are numbers printed in papers (source id and read depth beside each; the report's Sources
table gives URLs and licences), and the committed atlas files models/atlas/bodyparts3d/landmarks.json
and models/arm/arm.json (sha256 checked) for the epicondyles' level on the forearm axis, as nerves
round 1's builder uses it. Only numbers are taken from closed or NC texts.

    python3 -I tools/research/r23a/r23a_arithmetic.py

Prints each computed value beside the report's printed one and exits 1 on any mismatch.
"""
import hashlib
import json
import math
import os
import statistics
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(HERE, "..", "r14"))
import arith  # noqa: E402

check, note = arith.check, arith.note
G = 9.80665
LANDMARKS = os.path.join(ROOT, "models", "atlas", "bodyparts3d", "landmarks.json")
ARM = os.path.join(ROOT, "models", "arm", "arm.json")
SHA = {LANDMARKS: "16e1ad944abb2e34fcb1aa6262fe8b24ff8da9a7864099f621eea3dd9314fac9",
       ARM: "87aacd6ebf97ca0d1549cc444f94b904e25c15db488f27665c3463f2faea84f3"}
raw = {}
for path, digest in SHA.items():
    with open(path, "rb") as fh:
        raw[path] = fh.read()
    if hashlib.sha256(raw[path]).hexdigest() != digest:
        raise SystemExit(f"{path}: sha256 differs from {digest}; rerun and update the report")

# --------------------------------------------------------------- 1. bed resistance per unit length
note("1.1 smit2004 (Smit et al. 2004, rat sciatic, read in full in the Smit 2006 thesis, chapter 6):")
note("    uninjured contralateral nerves, 10 mm left attached, pulled along their course, 29 mm/min")
peak_g, sem_g, n_smit = 38.83, 1.69, 14
check("peak pull-out force (N)", peak_g * 1e-3 * G, "0.381")
check("per unit length (N/m)", peak_g * 1e-3 * G / 0.010, "38.1")
check("SD from SEM, n 14 (N/m)", sem_g * math.sqrt(n_smit) * 1e-3 * G / 0.010, "6.2")
check("after neurolysis, 6 weeks (N/m)", 122.56e-3 * G / 0.010, "120")

note("1.2 kleinrensink1995 (full; 10 embalmed arms): tension changes (N) at Ax / PP / Wr")
# Table 1: elbow 90 -> full extension; hand neutral -> 70 deg dorsiflexion
ax_e, pp_e, wr_e = 8.73, 8.44, 4.81
ax_w, pp_w, wr_w = 3.04, 3.72, 8.34
pp_wr, ax_pp = 0.2202, 0.2455  # m along the model's median (r23a_nerve_bed.py)
g_fore_e = (pp_e - wr_e) / pp_wr
g_fore_w = (wr_w - pp_w) / pp_wr
check("forearm gradient, elbow extension (N/m)", g_fore_e, "16.5")
check("forearm gradient, wrist dorsiflexion (N/m)", g_fore_w, "21.0")
check("mean of the two forearm gradients (N/m)", 0.5 * (g_fore_e + g_fore_w), "18.7")
check("upper-arm gradient, elbow extension (N/m)", (ax_e - pp_e) / ax_pp, "1.2")
check("upper-arm gradient, wrist dorsiflexion (N/m)", (pp_w - ax_w) / ax_pp, "2.8")
check("share of the elbow's tension change reaching the wrist", wr_e / pp_e, "0.57")
check("share of the wrist's tension change reaching the axilla", ax_w / wr_w, "0.36")

note("1.3 the carpal tunnel SSCT (R18g 2.4, derived from filius2017) as a bed for the median nerve")
area, flat = 8.3, 2.0  # mm2 (round 1's area); width/thickness 2.0 (kotevoglu2005 via li2023ct)
b = math.sqrt(area / (math.pi * flat))
a = flat * b
hh = ((a - b) / (a + b)) ** 2
perim = math.pi * (a + b) * (1 + 3 * hh / (10 + math.sqrt(4 - 3 * hh)))
check("median perimeter in the tunnel (mm)", perim, "11.1")
check("f = tau_max x perimeter, 3 kPa (N/m)", 3e3 * perim * 1e-3, "33")
check("2 kPa (N/m)", 2e3 * perim * 1e-3, "22")
check("7 kPa (N/m)", 7e3 * perim * 1e-3, "78")
check("k = k_t x perimeter (N/m per mm of slip)", 6e5 * perim * 1e-3 * 1e-3, "6.7")
check("slip to the limit delta = tau_max / k_t (mm)", 3e3 / 6e5 * 1e3, "5.0")
check("FDS3 in the tunnel: 0.78 N over 25 mm of SSCT (N/m)", 0.78 / 0.025, "31")

# ------------------------------------------------------------------ 4. the radial nerve's division
note("4.1 theeuwes2017 Table 1 (full): AP level of the division above the medial-epicondyle line (cm)")
ap = [2.14, 3.76, 1.86, 3.39, 3.05, 2.50, 1.59, 2.50, 1.33, 3.34,
      0.76, 2.98, 0.53, 1.29, -0.42, -0.41, 0.51, 3.48, 2.77, 4.87]
lat = [3.93, 5.67, 5.41, 3.68, 5.76, 4.10, 4.46, 5.44, 3.49, 6.07,
       0.66, 3.35, 0.51, 1.67, 0.47, 0.98, 0.41, 4.11, 3.13, 4.00]
check("AP mean (cm)", statistics.mean(ap), "2.09")
check("AP SD (cm)", statistics.stdev(ap), "1.43")
check("AP median (cm)", statistics.median(ap), "2.32")
check("lateral mean from the table (cm; the text prints 4.16)", statistics.mean(lat), "3.37")
check("lateral SD (cm)", statistics.stdev(lat), "1.94")
diff = [x - y for x, y in zip(lat, ap)]
check("lateral minus AP, first five donors, mean (cm)", statistics.mean(diff[:10]), "2.26")
check("lateral minus AP, last five donors, mean (cm)", statistics.mean(diff[10:]), "0.29")

note("4.2 levels on the forearm axis (distal of the flexion axis positive), as round 1's builder")
lms = json.loads(raw[LANDMARKS])["landmarks"]


def lm(bone, name):
    p = next(x for x in lms if x["bone"] == bone and x["landmark"] == name)["release4_mesh_m"]
    return (-p[1], p[2], -p[0])


centre = next(bd for bd in json.loads(raw[ARM])["bodies"] if bd["name"] == "ulna")["joint_centre"]
mid = [(x + y) / 2 for x, y in zip(lm("radius", "radial_styloid_tip"), lm("ulna", "ulnar_styloid_tip"))]
axis = [m - c for m, c in zip(mid, centre)]
norm = math.sqrt(sum(v * v for v in axis))
axis = [v / norm for v in axis]


def level(p):
    return 1e3 * sum((pi - ci) * ai for pi, ci, ai in zip(p, centre, axis))


me = level(lm("humerus", "medial_epicondyle"))
iel = 0.5 * (me + level(lm("humerus", "lateral_epicondyle")))
check("medial epicondyle level (mm)", me, "-9.9")
check("inter-epicondylar line level (mm)", iel, "-8.8")
RCJ = 11.7  # derived, R18a 1.4 (the capitellum's radius)
series = [  # (id, n, level mm, within-series SD mm, how)
    ("qawasmi2025pin", 29, RCJ - 5.0, 3.0, "5 +/- 3 mm above the RCJ, fresh, caliper, elbow extended"),
    ("theeuwes2017", 20, me - 20.9, 14.3, "20.9 +/- 14.3 mm above the ME line, soft-embalmed, radiograph"),
    ("caetano2020rb", 30, iel - 12.0, 23.0 / 4, "12 mm (0-23) above the intercondylar line, embalmed; SD = range/4 (judged)"),
]
for sid, n, lv, sd, how in series:
    note(f"    {sid}: n {n}, {how}: {lv:.1f} mm")
check("qawasmi2025pin level (mm)", series[0][2], "6.7")
check("theeuwes2017 level (mm)", series[1][2], "-30.8")
check("caetano2020rb level (mm)", series[2][2], "-20.8")
check("round 1's pool of two (mm)", (29 * 6.7 + 20 * (me - 20.9)) / 49, "-8.6")
check("gap between the two in landmark terms (mm)", (RCJ - 5.0) + 20.9, "27.6")
check("gap between the two on the model's axis (mm)", series[0][2] - series[1][2], "37.5")
N = sum(s[1] for s in series)
pooled = sum(s[1] * s[2] for s in series) / N
check("n-weighted mean of the three full reads (mm)", pooled, "-13.2")
var = sum(s[1] * (s[3] ** 2 + (s[2] - pooled) ** 2) for s in series) / N
check("pooled SD, within plus between (mm)", math.sqrt(var), "17.7")
ivw = sum(s[2] / s[3] ** 2 for s in series) / sum(1 / s[3] ** 2 for s in series)
check("inverse-variance mean, for contrast (mm)", ivw, "-0.2")
pr_rcj, pr_iel = RCJ - 13.0, iel - 13.0
check("with prasartritha1993 (n 60, abstract) read from the RCJ (mm)", (N * pooled + 60 * pr_rcj) / (N + 60), "-8.1")
check("with prasartritha1993 read from the epicondyles (mm)", (N * pooled + 60 * pr_iel) / (N + 60), "-16.9")
check("fresh only: qawasmi + prasartritha (RCJ reading) (mm)", (29 * series[0][2] + 60 * pr_rcj) / 89, "1.3")

# ------------------------------------------------------------------ 5. pressure units
note("5. pressures: 1 kPa = 7.50062 mmHg")
check("rempel1997 load effect 0.7 kPa/N in mmHg/N", 0.7 * 7.50062, "5.3")
check("werner1985 flexed-at-rest rise, 120 deg (mmHg)", 63 - 9, "54")

arith.summary()
