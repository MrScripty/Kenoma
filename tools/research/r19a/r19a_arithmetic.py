#!/usr/bin/env python3
"""R19a arithmetic on printed numbers: the published proximal-row fractions R18d gathered, combined into the
two-row coupling composites of report section 4.

Report: docs/plans/accurate-arm-baseline/reports/r19a-carpal-kinematics.md.

    python3 -I tools/research/r19a/r19a_arithmetic.py

No data files. Each input is a number printed in a paper, with its source id and read depth (R18d's reading;
see reports/r18d-wrist-druj.md section 4.2). Exits 1 on any mismatch with the report.
"""
import os
import sys

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "r14"))
import arith  # noqa: E402

check, note = arith.check, arith.note

# Scaphoid and lunate rotation as a fraction of the capitate's (flexion; extension).
lit = {
    "wolfe2000 (abstract; 10 adults, active)": ((0.73, 0.46), (0.99, 0.68)),
    "rainbow2012 (full; 12 adults, extreme loaded)": ((0.70, 0.46), (0.74, 0.42)),
    "stoesser2016 (full; 7 cadavers, +-35 deg)": ((0.95, 0.70), (0.83, 0.37)),
}
note("proximal row taken as the mean of scaphoid and lunate")
rows = {}
for src, (flex, ext) in lit.items():
    rows[src] = (sum(flex) / 2, sum(ext) / 2)
exp = {"wolfe2000 (abstract; 10 adults, active)": ("0.60", "0.84"),
       "rainbow2012 (full; 12 adults, extreme loaded)": ("0.58", "0.58"),
       "stoesser2016 (full; 7 cadavers, +-35 deg)": ("0.83", "0.60")}
for src, (f, e) in rows.items():
    check(f"{src}: row fraction in flexion", f, exp[src][0])
    check(f"{src}: row fraction in extension", e, exp[src][1])
vivo = [rows[s] for s in rows if "cadaver" not in s]
check("in vivo row fraction, mean of flexion and extension, wolfe2000 and rainbow2012", sum(a + b for a, b in vivo) / 4,
      "0.65")
check("in vivo lunate fraction, mean of the four in vivo values", (0.46 + 0.68 + 0.46 + 0.42) / 4, "0.51")
check("in vivo scaphoid fraction, mean of the four in vivo values", (0.73 + 0.99 + 0.70 + 0.74) / 4, "0.79")

note("kaufmann2005 (abstract; 8 cadavers): midcarpal 60 % of radial and 86 % of ulnar deviation")
check("radiocarpal (proximal-row) fraction in radial deviation", 1 - 0.60, "0.40")
check("radiocarpal (proximal-row) fraction in ulnar deviation", 1 - 0.86, "0.14")
check("mean of the two", (0.40 + 0.14) / 2, "0.27")

note("R19a pooled fits (r19a_carpal_kinematics.py, section D) against the in vivo composites")
check("lunate: R19a 0.45 against the in vivo 0.51 (difference)", 0.45 - 0.51, "-0.06")
check("scaphoid: R19a 0.77 against the in vivo 0.79 (difference)", 0.77 - 0.79, "-0.02")
check("row: R19a 0.61 against the in vivo 0.65 (difference)", 0.61 - 0.65, "-0.04")
check("row RUD: R19a 0.32 against kaufmann2005's 0.27 (difference)", 0.32 - 0.27, "0.05")

note("brinkhorst2020 (full, CC BY): test-retest RMSD of 4DCT carpal rotations, 1.17 to 4.29 deg")
check("R19a distal-row RMS within the repeatability range (trapezium 2.8, trapezoid 3.6 deg <= 4.29)",
      float(max(2.8, 3.6) <= 4.29), "1")
note("arithmetic on R19a's printed values (r19a_carpal_kinematics.py sections J and K)")
check("radiolunate patch, extension to flexion, P3 unresisted (%)", 100 * (124 / 171 - 1), "-27")
check("radiolunate patch, extension to flexion, P3 resisted (%)", 100 * (122 / 172 - 1), "-29")
check("radiolunate patch, radial to ulnar, P1 unresisted (ratio)", 145 / 74, "2.0")
check("radiolunate patch, radial to ulnar, P1 resisted (ratio)", 142 / 48, "3.0")
check("resisted grip: scaphoid FE measured minus predicted (deg)", -12.9 - (-6.0), "-6.9")
check("unresisted grip: largest |measured - predicted| (deg)",
      max(abs(-4.2 + 5.5), abs(-1.7 + 1.9), abs(-11.4 + 10.1), abs(-3.9 + 4.1)), "1.3")
check("resisted grip: smallest |measured - predicted| (deg)",
      min(abs(-3.3 + 1.1), abs(-3.1 + 4.0), abs(-12.9 + 6.0), abs(-7.9 + 6.8)), "0.9")
note("midcarpal shares implied by the published fractions (1 - fraction)")
check("wolfe2000 lunate: midcarpal in flexion (%)", 100 * (1 - 0.46), "54")
check("wolfe2000 lunate: midcarpal in extension (%)", 100 * (1 - 0.68), "32")
check("rainbow2012 lunate: midcarpal in extension (%)", 100 * (1 - 0.42), "58")
check("wolfe2000 scaphoid: midcarpal in extension (%)", 100 * (1 - 0.99), "1")
check("rainbow2012 scaphoid: midcarpal in flexion (%)", 100 * (1 - 0.70), "30")
check("in vivo row: midcarpal share (%)", 100 * (1 - 0.65), "35")
note("the atlas carpus against the coupling (r19a_atlas_carpus.py section D; pooled coefficients, zero offset)")
# atlas capitate attitude (FE, RUD) in each participant's RCS, and the atlas lunate and scaphoid FE
atlas = {"P1": ((-4, 13), -19, -31), "P2": ((-5, 7), -10, -32), "P3": ((5, -10), -5, -21)}
exp = {"P1": ("-10.6", "-12.3", "-8.4", "-18.7"), "P2": ("-7.0", "-8.8", "-3.0", "-23.2"),
       "P3": ("9.1", "10.9", "-14.1", "-31.9")}
for k, ((fe, ru), lun, sca) in atlas.items():
    pl = 0.45 * fe - 0.68 * ru
    ps = 0.77 * fe - 0.71 * ru
    check(f"{k}: lunate FE predicted from the atlas capitate (deg)", pl, exp[k][0])
    check(f"{k}: scaphoid FE predicted from the atlas capitate (deg)", ps, exp[k][1])
    check(f"{k}: atlas lunate minus prediction (deg)", lun - pl, exp[k][2])
    check(f"{k}: atlas scaphoid minus prediction (deg)", sca - ps, exp[k][3])
arith.summary()
