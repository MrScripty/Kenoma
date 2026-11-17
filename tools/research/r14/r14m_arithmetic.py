#!/usr/bin/env python3
"""Small arithmetic of report R14m that no script printed (each line names the report section).

    python3 -I tools/research/r14/r14m_arithmetic.py

Expected output: each line ends "ok" (all reproduce).
"""
import math


def check(label, value, printed, tol):
    print(f"{label}: {value:.3f} (report {printed}) {'ok' if abs(value - printed) <= tol else 'MISMATCH'}")


# 1.4: SD from SE for n = 8 cadavers (smithson2021: 76.0 +/- 9.7 and 77.0 +/- 11.8 mm^2, SE)
check("1.4 radiocapitellar contact area SD = 9.7 * sqrt(8), mm^2", 9.7 * math.sqrt(8), 27, 0.5)
check("1.4 ulnotrochlear contact area SD = 11.8 * sqrt(8), mm^2", 11.8 * math.sqrt(8), 33, 0.5)
# Summary 1 and 1.3: the seated notch's space less the 1.87 mm of cartilage (this round's 2.87 mm and
# the builder's 3.54 mm, models/arm/elbow.json fits.notch_seated_space)
check("1.3 seated space less cartilage, this round, mm", 2.87 - 1.87, 1.0, 0.05)
check("1.3 seated space less cartilage, builder, mm", 3.54 - 1.87, 1.7, 0.05)
# 5: atlas flexion axis against bottlang2000's 86.1 +/- 2.5 deg
check("5 axis to humeral long axis, SD from the mean", (90.1 - 86.1) / 2.5, 1.6, 0.05)
# 3.2: Kolz's own thorax-referenced Table 1, upward rotation -14 -> 32 deg over 6 -> 157 deg
check("3.2 kolz2021 Table 1 end-to-end slope, deg/deg", (32 - -14) / (157 - 6), 0.30, 0.005)
