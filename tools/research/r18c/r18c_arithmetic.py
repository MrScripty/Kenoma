#!/usr/bin/env python3
"""R18c: the report's hand arithmetic on published shoulder-joint numbers.

Report: docs/plans/accurate-arm-baseline/reports/r18c-shoulder-joints.md (sections 2-6).
No data files: every input is a number printed in a paper, written beside its proposed registry id
and read depth (FULL / ABS). Atlas values are those printed by r18c_atlas_shoulder.py.

    python3 -I tools/research/r18c/r18c_arithmetic.py
"""
import math
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "r14"))
import arith  # noqa: E402

check, note = arith.check, arith.note

# Atlas values (r18c_atlas_shoulder.py)
ATLAS_HEAD_R = 22.927
ATLAS_GLEN_R = 26.530
ATLAS_GLEN_H = 32.752
ATLAS_GLEN_W = 26.038
ATLAS_GAP_MEDIAN = 3.3695

print("== Cartilage and joint space")
# carlson2023 (FULL): head 1.59, glenoid 2.14 mm; schleich2017 (FULL): central glenoid 1.5, head middle-central 1.4
check("combined cartilage, cadaver sections (mm)", 1.59 + 2.14, "3.73")
check("combined cartilage, MRI centre (mm)", 1.5 + 1.4, "2.9")
check("atlas median bone gap minus combined sections (mm)", ATLAS_GAP_MEDIAN - 3.73, "-0.4")
check("atlas median bone gap minus combined MRI (mm)", ATLAS_GAP_MEDIAN - 2.9, "0.5")
# huang2005 (FULL) HA0 about 0.15 MPa; menze2025 (FULL) pressure modulus 9.3e9 N/m^3
check("equilibrium foundation modulus HA/h with h = 3.73 mm (N/m^3)", 0.15e6 / 3.73e-3, "4.0e7")
check("aggregate modulus implied by menze2025's 9.3e9 N/m^3 over 3.73 mm (MPa)", 9.3e9 * 3.73e-3 / 1e6, "34.7")

print("== Atlas against population geometry (iannotti1992, ABS; mcpherson1997, ABS)")
check("glenoid height z-score vs 39 +/- 3.5 mm", (ATLAS_GLEN_H - 39.0) / 3.5, "-1.8")
check("glenoid width z-score vs 29 +/- 3.2 mm (lower half)", (ATLAS_GLEN_W - 29.0) / 3.2, "-0.9")
check("head radius z-score vs 24 +/- 2.1 mm", (ATLAS_HEAD_R - 24.0) / 2.1, "-0.5")
check("atlas bony conformity index head/glenoid radius", ATLAS_HEAD_R / ATLAS_GLEN_R, "0.86")
check("glenoid bony radius implied by conformity 0.72 and the atlas head (mm)", ATLAS_HEAD_R / 0.72, "31.8")

print("== Resting girdle angles: atlas (thorax frame) against bone pins and fluoroscopy")
check("protraction: ludewig2009 41.1 minus atlas 15.5 (deg)", 41.1 - 15.5, "25.6")
check("protraction: kolz2021data 39.0 (20 deg bin, r14m) minus atlas 15.5", 39.0 - 15.5, "23.5")
check("upward rotation: atlas 17.1 minus ludewig2009 5.4 (deg)", 17.1 - 5.4, "11.7")
check("upward rotation: atlas 17.1 minus kolz2021data -8.3 (deg)", 17.1 - (-8.3), "25.4")
check("anterior tilt: atlas 14.4 minus ludewig2009 13.5 (deg)", 14.4 - 13.5, "0.9")
check("clavicle elevation: atlas 16.6 minus ludewig2009 5.9 (deg)", 16.6 - 5.9, "10.7")
check("GH:ST ratio for the composite upward-rotation slope 0.32", (1 - 0.32) / 0.32, "2.1")

print("== Ligament stiffness: consistency between sources (derived)")
# menze2025 (FULL) stiffness per unit strain; boardman1996 (ABS) structural stiffness
check("SGHL length implied by menze 550 N / boardman 17.4 N/mm (mm)", 550 / 17.4, "31.6")
check("CHL length implied by menze 1099 N / boardman 36.7 N/mm (mm)", 1099 / 36.7, "29.9")
# IGHL anterior band: ticker1996 (ABS) modulus 62.63 MPa (superior band); nourissat2024 (FULL)
# width 14 mm, thickness 1.8 mm, length 47 mm
k_ab = 62.63 * 14 * 1.8 / 47
check("IGHL anterior band stiffness E*A/L (N/mm)", k_ab, "33.6")
# posterior band: ticker posterior pouch 39.97 MPa; width 16, thickness 1.0, length 54
check("IGHL posterior band stiffness E*A/L (N/mm)", 39.97 * 16 * 1.0 / 54, "11.8")
check("IGHL anterior band from menze 582 N / 47 mm (N/mm)", 582 / 47, "12.4")
# Veronda-Westmann small-strain Young's modulus E = 3*C1*C2 (incompressible; mu = C1*C2)
check("axillary pouch VW small-strain E, averaged-curve C1 0.16, C2 9.3 (MPa)", 3 * 0.16 * 9.3, "4.5")
check("posterior capsule VW small-strain E, 0.34 x 8.5 (MPa)", 3 * 0.34 * 8.5, "8.7")
check("AB-IGHL (rainis2012) VW small-strain E, 0.36 x 4.6 (MPa)", 3 * 0.36 * 4.6, "5.0")
# coracoclavicular: costic2003 (ABS)
check("trapezoid apparent modulus k*L/A = 83*9.6/103 (MPa)", 83 * 9.6 / 103, "7.7")
check("conoid apparent modulus 70*11.2/69 (MPa)", 70 * 11.2 / 69, "11.4")
check("trapezoid + conoid in parallel (N/mm)", 83 + 70, "153")
check("koh2005 quasi-static CC failure / harris2000 intact complex", 155 / 500, "0.31")

print("== Suction and joint force")
CMH2O = 98.0665
area_glenoid = math.pi / 4 * 39.0 * 29.0  # mm^2, ellipse on iannotti1992 height and width
check("glenoid ellipse area (mm^2)", area_glenoid, "888")
# yamamoto2006 (ABS): -71, -221, -366 cmH2O at 0, 0.5, 1.0 kg
check("resting suction x glenoid area (N)", 71 * CMH2O * area_glenoid * 1e-6, "6.2")
check("effective area carrying 1 kg by suction alone (mm^2)", 9.80665 / ((366 - 71) * CMH2O) * 1e6, "339")
# westerhoff2009 (ABS) 2 kg lifted to head height 98.3 %BW; for a 75 kg person (chosen)
F = 0.983 * 75 * 9.80665
check("GH force, 2 kg to head height, 75 kg person (N)", F, "723")
check("mean pressure over 5.07 cm^2 contact (soslowsky1992b) (MPa)", F / 507.0, "1.43")
check("bergmann2011 peak 238 %BW for 75 kg (N)", 2.38 * 75 * 9.80665, "1750")

arith.summary()
