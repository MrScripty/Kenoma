#!/usr/bin/env python3
"""R18g arithmetic: tendon sheaths, paratenon and tendon gliding.

Report: docs/plans/accurate-arm-baseline/reports/r18g-tendon-sheaths.md.

Inputs are numbers printed in papers (no data files), written below beside their source id and
read depth; the report's Sources table gives URLs and licences. Only numbers are taken from closed,
NC and NC-ND texts. Assumed values are marked ASSUMED and are the report's stated assumptions.

    python3 -I tools/research/r18g/r18g_arithmetic.py

Prints each computed value beside the report's printed one and exits 1 on any mismatch.
"""
import math
import os
import sys

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "r14"))
import arith  # noqa: E402

check, note = arith.check, arith.note

# ------------------------------------------------------------ 1. friction coefficient from the rig
note("1. mu from mean gliding resistance on the Mayo rig (dead weight F1, arc theta)")
# For a dead weight F1 on the distal end and an actuator on the proximal end, the capstan relation
# gives F2 = F1 e^(+mu theta) pulling (flexion) and F1 e^(-mu theta) returning (extension), so
# MGR = (F2f - F2e)/2 = F1 sinh(mu theta), and mu = asinh(MGR/F1)/theta. Our derivation, not a quotation.
F1 = 4.9                      # N, every Mayo study below
TH = math.radians(50.0)       # "50 deg arc of contact" (30 + 20 deg cable angles), moriya2012 (full)


def mu_of(mgr, f1=F1, th=TH):
    return math.asinh(mgr / f1) / th


check("canine FDP-A2, MGR 0.059 N (sun2008, full): mu", mu_of(0.059), "0.014")
check("human FDP-A2, MGR 0.19 N (moriya2010 lowest group, full): mu", mu_of(0.19), "0.044")
check("human FDP-A2, MGR 0.26 N (moriya2010 highest group, full): mu", mu_of(0.26), "0.061")
check("human FDP-A2, MGR 0.25 N (tanaka2004 as quoted by silva2009): mu", mu_of(0.25), "0.058")
check("human palmaris longus (extrasynovial), 0.52 N (uchiyama1997b as quoted): mu", mu_of(0.52), "0.12")
check("canine palmaris longus, 0.087 N (tanaka2006pl, abstract): mu", mu_of(0.087), "0.020")
check("human PL / human FDP gliding resistance, 0.52 / 0.25", 0.52 / 0.25, "2.1")
check("taguchi2009 (full): saline PL after 1000 cycles 0.75 N after a 190 % rise -> baseline (N)",
      0.75 / 2.9, "0.26")
check("hayashi2013 (full): lubricin knockout / wild type, 13.3 / 8.53 mN", 13.3 / 8.53, "1.56")
# LHB in the groove: heers2003 (abstract) 0.41 N at 15 deg and 0.28 N at 75 deg abduction under 4.9 N.
# Its arc is not in the abstract; ASSUMED the 42.9 deg turn of the model's long head at its humeral
# holding point (section 5 below). A lead only.
th_lhb = math.radians(42.9)
check("heers2003 LHB 0.41 N with an assumed 42.9 deg arc: apparent mu", mu_of(0.41, th=th_lhb), "0.11")
check("heers2003 LHB 0.28 N with an assumed 42.9 deg arc: apparent mu", mu_of(0.28, th=th_lhb), "0.076")
check("filius2017 (full): residual contact friction 48 mN under a 0.49 N weight, ratio", 0.048 / 0.49, "0.098")

# ------------------------------------------------------------ 2. carpal tunnel: SSCT as an interface
note("2. SSCT around FDS3 as a shear layer (area ASSUMED)")
# filius2017 (full), Table 1: intact SSCT, 100 % excursion: 780 mN at 2 mm/s, 1387 mN at 60 mm/s;
# stiffness 136 and 213 mN/mm (medians). Area ASSUMED: a tendon of 5 mm diameter (circumference
# pi x 5 mm) over 12.7 mm (pacek2010 tunnel length, abstract) to 25 mm (SSCT beyond the tunnel).
for L, lab in ((0.0127, "12.7 mm"), (0.025, "25 mm")):
    A = math.pi * 0.005 * L
    pr = {"12.7 mm": ("199", "3.9", "7.0", "6.8e5", "1.1e6"), "25 mm": ("393", "2.0", "3.5", "3.5e5", "5.4e5")}[lab]
    check(f"area over {lab} (mm^2)", A * 1e6, pr[0])
    check(f"  mean shear at 780 mN (kPa)", 0.780 / A / 1e3, pr[1])
    check(f"  mean shear at 1387 mN (kPa)", 1.387 / A / 1e3, pr[2])
    check(f"  k_t from 136 mN/mm (Pa/m)", 136.0 / A, pr[3], tol=0.05 * 136.0 / A)
    check(f"  k_t from 213 mN/mm (Pa/m)", 213.0 / A, pr[4], tol=0.05 * 213.0 / A)
# yoshii2008 (full) Table 1: tendon and SSCT excursion (mm) for 40 mm of FDS pull.
for lab, t, s, si in (("60 ext", 36.3, 11.5, "68.3"), ("neutral", 33.5, 11.9, "64.5"), ("60 flex", 30.7, 6.7, "78.2")):
    check(f"yoshii2008 {lab}: tendon - SSCT slip (mm)", t - s, f"{t - s:.1f}")
    check(f"  shear index of the means (%) (paper prints the mean of ratios)", 100 * (t - s) / t, si)

# ------------------------------------------------------------ 3. paratenon slip, distal forearm
note("3. FDS slip relative to its paratenon (kociolek2016, abstract) times in-vivo FDS3 excursion")
# 27.2 % (30 deg extension) to 39.9 % (30 deg flexion) of tendon displacement; FDS3 excursion in vivo
# 15.6 mm (filius2015, full, 14 controls). Derived: the product assumes the same task.
check("paratenon slip at 27.2 % of 15.6 mm (mm)", 0.272 * 15.6, "4.2")
check("paratenon slip at 39.9 % of 15.6 mm (mm)", 0.399 * 15.6, "6.2")

# ------------------------------------------------------------ 4. pulleys: release experiments
note("4. what the retinacula hold")
# kline1992 (abstract): TCL release raises excursion by 25 % (FDP) and 20 % (FDS), = 5.4 and 5.5 mm.
check("kline1992: baseline FDP excursion implied by 5.4 mm = 25 % (mm)", 5.4 / 0.25, "21.6")
check("kline1992: baseline FDS excursion implied by 5.5 mm = 20 % (mm)", 5.5 / 0.20, "27.5")
# gupta2021 (full, CC BY), Table 1: first-compartment release raises excursion.
check("gupta2021: APL excursion rise after release (%)", 100 * (9.9 / 7.7 - 1), "29")
check("gupta2021: EPB excursion rise after release (%)", 100 * (9.48 / 7.3 - 1), "30")

# ------------------------------------------------------------ 5. contact pressure on a wrap
note("5. pressure of a tendon on its pulley: p = T/(R w) (belt on a drum)")
# Carpal tunnel: radius 82-127 mm (keir1999, abstract); tension 10-40 N (kociolek2015's range);
# contact width ASSUMED 5 mm.
for T, R, pr in ((10, 0.127, "16"), (40, 0.082, "98")):
    p = T / (R * 0.005)
    check(f"FDS {T} N over R = {R*1e3:.0f} mm, w 5 mm: pressure (kPa)", p / 1e3, pr)
check("  friction shear at mu 0.03 and 98 kPa (kPa)", 0.03 * 40 / (0.082 * 0.005) / 1e3, "2.9")
# LHB over the humeral head: the model's sphere radius 22.9 mm (arm.json); tendon width 4.5 mm
# (khan2020thl, abstract, 4.28-4.67 mm); per 100 N of tension (ASSUMED tension).
p = 100 / (0.0229 * 0.0045)
check("LHB per 100 N over R 22.9 mm, w 4.5 mm: pressure (kPa)", p / 1e3, "970", tol=5)
check("  line load T/R (N/mm)", 100 / 22.9, "4.4")

# ------------------------------------------------------------ 6. capstan losses at the model's wraps
note("6. tension change across a wrap, e^(mu theta) - 1 (per cent)")
for mu in (0.016, 0.03, 0.06, 0.12):
    for deg in (42.9, 85.6):
        val = 100 * (math.exp(mu * math.radians(deg)) - 1)
        printed = {(0.016, 42.9): "1.2", (0.016, 85.6): "2.4", (0.03, 42.9): "2.3", (0.03, 85.6): "4.6",
                   (0.06, 42.9): "4.6", (0.06, 85.6): "9.4", (0.12, 42.9): "9.4", (0.12, 85.6): "19.6"}[(mu, deg)]
        check(f"mu {mu}, {deg} deg", val, printed)
check("130 N long-head tension (ASSUMED) at mu 0.03 over 42.9 deg: lost force (N)",
      130 * (math.exp(0.03 * math.radians(42.9)) - 1), "3.0")

arith.summary()
