#!/usr/bin/env python3
"""R18d arithmetic: carpal kinematic shares, wrist and forearm passive stiffness conversions, carpal
ligament strength sums, retinaculum shape change, and the forearm-joint numbers of sections 1-3.

Report: docs/plans/accurate-arm-baseline/reports/r18d-wrist-druj.md.

Inputs are numbers printed in papers (no data files), each written below with its source id and
read depth; the report's Sources table gives URLs and licences. Only numbers are taken from closed
texts.

    python3 -I tools/research/r18d/r18d_arithmetic.py

Prints each computed value beside the report's printed one and exits 1 on any mismatch.
"""
import math
import os
import sys

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "r14"))
import arith  # noqa: E402

check, note = arith.check, arith.note
DEG = math.pi / 180.0

# ------------------------------------------------------------------ 1-2. DRUJ and TFCC
note("1-2. distal radioulnar joint")
# li2026druj (full, PMC13002297): radii of curvature, ulnar head 8.3 mm, sigmoid notch 17.1 mm (means).
check("li2026druj head / notch radius (ratio of means; paper's mean of ratios 0.51)", 8.3 / 17.1, "0.49")
# crowe2020 (full, PMC7655646), Table E1, unweighted straight-line lengths (mm).
check("crowe2020 superficial volar RUL, pronation vs longest (%)", 100 * (11.90 / 17.85 - 1), "-33")
check("crowe2020 deep volar RUL, pronation vs longest (%)", 100 * (10.28 / 15.81 - 1), "-35")
check("crowe2020 superficial dorsal RUL, supination vs longest (%)", 100 * (9.78 / 15.33 - 1), "-36")
check("crowe2020 deep dorsal RUL, supination vs longest (%)", 100 * (10.93 / 13.43 - 1), "-19")
# schuind1991 (abstract; already registered): slack length 71 % (palmar, pronation) and 90 % (dorsal, supination).
# lamas2023 (full, PMC10721496) Table 1, control (osteotomy only): DRUJ displacement at 25/50/75/100 N.
for f, d, p in ((25, 1.41, "17.7"), (50, 2.60, "19.2"), (75, 3.47, "21.6"), (100, 4.17, "24.0")):
    check(f"lamas2023 control secant at {f} N (N/mm)", f / d, p)
check("lamas2023 G3 (CB, DIOM, DOB, TFCC cut) secant at 75 N (N/mm)", 75 / 9.60, "7.8")
# yamazaki2020tfcc (full): volar limb E 7.0 MPa, area 8.1 mm^2, length 16.6 mm.
check("yamazaki2020tfcc volar limb EA/L (N/mm)", 7.0 * 8.1 / 16.6, "3.4")
check("yamazaki2020tfcc dorsal limb EA/L (N/mm)", 5.4 * 8.8 / 16.0, "3.0")
# werner1986 (abstract): ulna share 18.4 % intact, 41.9 % lengthened 2.5 mm, 4.3 % shortened 2.5 mm.
check("werner1986 change in ulnar share per mm of lengthening (points/mm)", (41.9 - 18.4) / 2.5, "9.4")
check("werner1986 change per mm of shortening (points/mm)", (18.4 - 4.3) / 2.5, "5.6")

# ------------------------------------------------------------------ 3. IOM and PRUJ
note("3. interosseous membrane")
# pfaeffle1996 (abstract): elongation at failure 5.4 mm at 9.0 % strain -> gauge length.
check("pfaeffle1996 implied gauge length (mm)", 5.4 / 0.090, "60")
# carrillo2020 (full): whole-band k 43.53 N/mm; individual 33.09, 27.71, 43.48, 34.02, 79.33; ultimate 187.93 N.
kc = sorted([33.09, 27.71, 43.48, 34.02, 79.33])
check("carrillo2020 median whole-band stiffness (N/mm)", kc[2], "34.02")
check("carrillo2020 linear elongation to ultimate force (mm)", 187.93 / 43.53, "4.3")
# Per-width scaling of pfaeffle1996 (13.1 N/mm per mm; 56.6 N per mm) by measured band widths.
check("pfaeffle1996 x jang2021 width 18.5 mm: stiffness (N/mm)", 13.1 * 18.5, "242")
check("pfaeffle1996 x jang2021 width: ultimate (N)", 56.6 * 18.5, "1047")
check("  ratio to carrillo2020 whole-band stiffness", 13.1 * 18.5 / 43.53, "5.6")
# rougereau2022 (abstract): CB shear-wave speed 4.4 (pronation, supination) and 3.5 m/s (neutral); mu = rho c^2, rho 1000.
check("rougereau2022 shear modulus at 4.4 m/s (kPa)", 1000 * 4.4 ** 2 / 1000, "19.4")
check("rougereau2022 shear modulus at 3.5 m/s (kPa)", 1000 * 3.5 ** 2 / 1000, "12.2")
# markolf2000 / shepard2001jor (abstracts): the IOM carries 51-54 % of wrist load only in varus.

# ------------------------------------------------------------------ 4. carpal kinematics
note("4. share of wrist flexion-extension taken at the radiocarpal joint (scaphoid or lunate / capitate)")
# rainbow2012 (full, PMC3557539), Table 2: helical rotation about the FE axis, mean deg.
cap_f, sca_f, lun_f = 114.7, 79.8, 52.6
cap_e, sca_e, lun_e = 49.5, 37.1, 21.0
check("rainbow2012 scaphoid / capitate, extreme flexion (ratio of means)", sca_f / cap_f, "0.70")
check("rainbow2012 lunate / capitate, extreme flexion", lun_f / cap_f, "0.46")
check("rainbow2012 scaphoid / capitate, extreme extension", sca_e / cap_e, "0.75")
check("rainbow2012 lunate / capitate, extreme extension", lun_e / cap_e, "0.42")
# Midcarpal share = 1 - radiocarpal share, taking the lunate as the proximal-row reference (the scaphoid
# also turns against the lunate, so the scaphoid ratio overstates the row's motion).
# wolfe2000 (abstract): scaphoid 73 / lunate 46 % of capitate in flexion; 99 / 68 % in extension.
check("wolfe2000 midcarpal share in flexion, lunate reference (%)", 100 - 46, "54")
check("wolfe2000 midcarpal share in extension, lunate reference (%)", 100 - 68, "32")
check("rainbow2012 midcarpal share in extreme extension, lunate reference (%)", 100 * (1 - lun_e / cap_e), "58")
# stoesser2016 (full, PMC5397313): lunate 70 % (flexion), 37 % (extension), cadaver simulator.
check("stoesser2016 midcarpal share, flexion (%)", 100 - 70, "30")
check("stoesser2016 midcarpal share, extension (%)", 100 - 37, "63")
# leventhal2010 (full, PMC2901240): along the dart-thrower's path the radiocarpal share is 40-41 %.
check("leventhal2010 midcarpal share along the dart-thrower's path (%)", 100 - 40.5, "59.5")
# kaufmann2005 (abstract): midcarpal 60 % of radial deviation, 86 % of ulnar deviation.
note("kaufmann2005: midcarpal 60 % (radial deviation), 86 % (ulnar deviation); no arithmetic")
# akhbari2019 (full): distal row moves as one within about 3 deg.

# ------------------------------------------------------------------ 5. passive stiffness
note("5. passive stiffness: in vivo (muscles relaxed) against cadaver (carpus alone)")
# formica2012 (full, PMC3424077), Table 2, overall n = 10, N m/rad.
k = {"flexion": 0.554, "extension": 1.021, "radial": 1.710, "ulnar": 1.245, "pronation": 0.240, "supination": 0.186}
check("formica2012 toward extension, N m/deg", k["extension"] * DEG, "0.0178")
check("formica2012 toward radial deviation, N m/deg", k["radial"] * DEG, "0.0298")
# crisco2011 (abstract): cadaver wrists (6), +/- 2 N m; stiffness 0.15 (ulnar flexion) to 0.4 N m/deg (radial flexion).
check("crisco2011 least stiffness in N m/rad", 0.15 / DEG, "8.6")
check("crisco2011 greatest stiffness in N m/rad", 0.4 / DEG, "22.9")
check("crisco2011 least / formica2012 toward flexion (ratio)", (0.15 / DEG) / k["flexion"], "15.5")
# Torque to turn the relaxed forearm 45 deg from neutral at the formica2012 slope (linearised; the tested range was +/-0.8 rad).
check("formica2012 pronation torque at 45 deg (N m, linear)", k["pronation"] * 45 * DEG, "0.19")
# delp1996 (measurements CSV): passive 1.2 N m at full extension.
check("delp1996 passive 1.2 N m at 80 deg: secant N m/rad", 1.2 / (80 * DEG), "0.86")

# ------------------------------------------------------------------ 6. carpal ligaments
note("6. carpal ligaments")
# berger1999 (abstract): SLIL yield dorsal 260.3, palmar 117.9, proximal 62.7 N; n = 24.
check("berger1999 sum of the three regions (N)", 260.3 + 117.9 + 62.7, "440.9")
check("berger1999 dorsal share of the sum (%)", 100 * 260.3 / (260.3 + 117.9 + 62.7), "59")
# ritt1998 (abstract): LTIL palmar 301, dorsal 121, proximal 64 N.
check("ritt1998 sum (N)", 301 + 121 + 64, "486")
check("ritt1998 palmar share (%)", 100 * 301 / 486, "62")
# marques2021 (full; already registered): SLIL k individual values 111.38, 24.44, 114.12, 35.36, 90.29, 53.44 N/mm.
ks = [111.38, 24.44, 114.12, 35.36, 90.29, 53.44]
mean = sum(ks) / len(ks)
sd = math.sqrt(sum((x - mean) ** 2 for x in ks) / (len(ks) - 1))
check("marques2021 SLIL stiffness mean (N/mm)", mean, "71.5")
check("  SD (N/mm)", sd, "39.0")
note("  (the paper prints 65.50 +/- 34.70 N/mm; its six printed values give 71.5 +/- 39.0: a disagreement inside the source)")
# andreassen2026 (full): DSL 79, VSL 33, PSL 25 N/mm (model inputs).
check("andreassen2026 SLIL total of the three regions (N/mm)", 79 + 33 + 25, "137")
# scordino2016 (abstract): SL joint force 25 N (neutral push-up) and 45 N (extended), at half body weight.
check("scordino2016 extended / neutral push-up force", 45 / 25, "1.8")

# ------------------------------------------------------------------ 7. retinacula
note("7. extensor retinaculum shape with dorsiflexion (massaki2013, abstract; 10 cadaver arms, MRI)")
check("width change neutral -> dorsiflexion (%)", 100 * (8.68 - 13.56) / 13.56, "-36")
check("thickness change (%)", 100 * (2.15 - 1.67) / 1.67, "29")

arith.summary()
