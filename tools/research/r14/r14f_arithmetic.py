"""R14f (r14f-filler-tissues.md): the report's hand arithmetic, recomputed.

Covers every "computed here" value of R14f that is not a slice of the atlas (those are
r14f_atlas_void.py): the mid-arm area budget (section 1.3), the moduli converted from printed
measurements (section 2 table and the CSV rows of section 7), the lymphatic area (1.1) and the
energy bounds for the fillers (3.3). The inputs are the printed values quoted in the report, named
by source id; the atlas inputs are the section-1.2 output (z 1183: hull 48.34 cm2, perimeter 25.8 cm,
union 41.10, bone 3.24, overlap 0.27, muscles 38.12, biceps heads 7.51 and 6.40).

Command:  python3 -I tools/research/r14/r14f_arithmetic.py
Expected: every line "ok"; exit status 0. A "MISMATCH" line gives the recomputed value.
"""
import math
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from arith import check, note, summary  # noqa: E402

print("-- 1.2 readings: atlas at z 1183")
check("biceps heads total, cm2", 7.51 + 6.40, "13.9")
check("humerus equivalent diameter, mm", 2 * math.sqrt(324 / math.pi), "20.3")

print("-- 1.3 area budget at mid-arm (concentric rings round the atlas hull)")
hull = 48.34
r0 = math.sqrt(hull / math.pi)                     # cm
check("hull equivalent radius, cm", r0, "3.92")
fascia, fat, skin = 0.070, 0.55, 0.13              # cm: pirri2021 mean, MULTIS young lean men, MULTIS skin
r1, r2, r3 = r0 + fascia, r0 + fascia + fat, r0 + fascia + fat + skin
ring = lambda a, b: math.pi * (b * b - a * a)      # noqa: E731
total = math.pi * r3 * r3
check("whole section, cm2", total, "68.5", tol=0.15)
check("skin ring, cm2", ring(r2, r3), "3.8")
check("subcutaneous fat ring, cm2", ring(r1, r2), "14.7")
check("deep fascia ring, cm2", ring(r0, r1), "1.7")
check("skin share, %", 100 * ring(r2, r3) / total, "5.5")
check("fat share, %", 100 * ring(r1, r2) / total, "21.5")
check("fascia share, %", 100 * ring(r0, r1) / total, "2.5")
check("mid-arm circumference, cm (report: about 29-30)", 2 * math.pi * r3, "29.5", tol=0.5)
check("superficial fascia, low, cm2 (0.40 mm x 27 cm)", 0.040 * 27, "1.2", tol=0.15)
check("superficial fascia, high, cm2 (0.53 mm x 27 cm)", 0.053 * 27, "1.2", tol=0.25)
muscle = 41.10 - 3.24                               # atlas union less bone (= muscle sum less overlap)
check("muscle (atlas union less bone), cm2", muscle, "37.8", tol=0.05)
note(f"muscle sum less overlap = {38.12 - 0.27:.2f}; both give 37.9 to one decimal, the report prints 37.8")
check("muscle share, %", 100 * muscle / total, "55", tol=0.6)
check("humerus share, %", 100 * 3.24 / total, "4.7")
nv = (13 + 20 + 40 + 8 + 7) / 100                   # R10a's budget, mm2 -> cm2
check("neurovascular bundles, cm2", nv, "0.9")
check("radial nerve and profunda artery, cm2", (5.1 + 4) / 100, "0.1")
check("septa low, cm2 (2 x 1.5 cm x 1.0 mm)", 2 * 1.5 * 0.1, "0.3", tol=0.001)
check("septa high, cm2 (2 x 2.5 cm x 1.0 mm)", 2 * 2.5 * 0.1, "0.5", tol=0.001)
check("loose areolar low, cm2 (35 cm x 0.1 mm)", 35 * 0.01, "0.3", tol=0.06)
check("loose areolar high, cm2 (35 cm x 0.5 mm)", 35 * 0.05, "1.8", tol=0.06)
lo = nv + 0.1 + 0.04 + 0.4 + 0.3 + 0.35
hi = nv + 0.1 + 0.04 + 0.4 + 0.7 + 1.75
check("real fillers inside the fascia, low, cm2", lo, "2.1", tol=0.06)
check("real fillers inside the fascia, high, cm2", hi, "3.9", tol=0.06)
note("sum: neurovascular, spiral groove, musculocutaneous, septa, intermuscular fat, loose layers")
check("atlas void share of section, %", 100 * 7.25 / total, "10.6")
check("void over real fillers, low", 7.25 / hi, "2", tol=0.5)
check("void over real fillers, high", 7.25 / lo, "3", tol=0.5)

print("-- 1.1 lymphatics")
check("ten collectors of 0.5 mm, mm2", 10 * math.pi * 0.25 ** 2, "2")

print("-- section 2 table and section 7 rows")
c_stretched = 7.85                                  # zhu2018swe, m/s
check("median nerve relaxed shear-wave speed, m/s", c_stretched / 2, "3.9")
check("median nerve mu relaxed, kPa (rho c^2)", 1000 * (c_stretched / 2) ** 2 / 1000, "15", tol=0.5)
check("median nerve mu stretched, kPa", 1000 * c_stretched ** 2 / 1000, "62", tol=0.5)
check("ulnar nerve mu, kPa (machine E/3)", 33.18 / 3, "11")
dc = 40.7e-3                                        # bjarnegard2010, 1/kPa
check("brachial artery Peterson modulus 2/DC, kPa", 2 / dc, "49")
d, imt = 5.5, 0.40                                  # mm, lumen diameter and wall (IMT)
a_lumen = math.pi * (d / 2) ** 2
a_wall = math.pi * ((d / 2 + imt) ** 2 - (d / 2) ** 2)
check("lumen over wall area A/W", a_lumen / a_wall, "3.2")
check("incremental E = 3(1 + A/W)/DC, MPa", 3 * (1 + a_lumen / a_wall) / dc / 1000, "0.31")
check("diameter change for 1 kPa, % (dP/E_p)", 100 * 1 / (2 / dc), "2", tol=0.5)

print("-- 3.3 expected effect of the fillers")
check("filler volume low, cm3 (5 cm2 x 22 cm)", 5 * 22, "110")
check("filler volume high, cm3 (7 cm2 x 22 cm)", 7 * 22, "150", tol=5)
W = 0.5 * 1000 * 0.5 ** 2 * 1.5e-4
check("stored energy at mu 1 kPa, gamma 0.5, 150 cm3, J", W, "0.019")
M = W / 1.57
check("mean moment over 1.57 rad, mN m", 1000 * M, "12")
check("share of P10's 3.9 N m, %", 100 * M / 3.9, "0.3")
check("share of 70 N m, %", 100 * M / 70, "0.02")
check("mean moment at mu 3 kPa, mN m", 3000 * M, "36")
check("filler back-pressure mu gamma, kPa", 1 * 0.5, "0.5")
check("fat pad energy low, mJ (0.5 kPa, 2 cm3, strain 0.5)", 1000 * 0.5 * 500 * 0.25 * 2e-6, "0.1")
check("fat pad energy high, mJ (5 kPa, 5 cm3)", 1000 * 0.5 * 5000 * 0.25 * 5e-6, "3")

summary()
