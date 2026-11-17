"""R14l (r14l-elbow-ligaments.md): the report's arithmetic, recomputed.

- Section 1.1: lateral ligament cross-sections (width x thickness), kim2002's RCL lengths and
  noriego2023's LUCL lengths turned into strain, the anterior bundle's strip-modulus stiffness, the
  annular ligament's ring arc (traverso2026).
- Section 2.1: camp2018's posterior bundle mean width (surface over length).
- Section 2.2: the posterior bundle's derived failure strain (Regan's force per strain and length).
- Section 3.4: the I19 target laxity and the missing secondary restraint stiffness (the two "derived"
  stiffness ranges are recomputed too).
- Section 5: the model's mean intact valgus laxity over 30-120 deg (ligament-solid-report.md).

Command:  python3 -I tools/research/r14/r14l_arithmetic.py
Expected: every line "ok" except the mismatches listed in the reproducibility report; exit 1 while
they stand.
"""
import math
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from arith import check, note, summary  # noqa: E402

print("-- 1.1 lateral complex")
check("RCL cross-section low 5.8 x 1.2, mm2", 5.8 * 1.2, "7.0")
check("RCL cross-section high 5.8 x 1.9, mm2", 5.8 * 1.9, "11.0")
check("LUCL cross-section 3.3 x 1.26, mm2", 3.3 * 1.26, "4.2")
check("annular cross-section 9.5 x 1.0, mm2", 9.5 * 1.0, "9.5")
check("RCL strain 0 -> 90 deg (15.6 -> 16.8 mm), %", 100 * (16.8 / 15.6 - 1), "7.7")
check("RCL strain 90 -> 135 deg (16.8 -> 16.3 mm), %", 100 * (16.3 / 16.8 - 1), "-3.0")
check("LUCL at 0 deg relative to 90 (44.1 / 48.5), %", 100 * (44.1 / 48.5 - 1), "-9.1")
check("LUCL at 130 deg relative to 90 (46.8 / 48.5), %", 100 * (46.8 / 48.5 - 1), "-3.6")
k = 13.77 * 9.1 / 21.8
check("anterior bundle strip stiffness 13.77 MPa x 9.1 mm2 / 21.8 mm, N/mm", k, "5.7")
check("structural 72.3 N/mm over it", 72.3 / k, "12", tol=0.7)
check("annular ring arc 360 - 81.3, deg", 360 - 81.3, "279")

print("-- 2.1 posterior bundle width")
check("camp2018 116.6 mm2 / 15.7 mm, mm", 116.6 / 15.7, "7.4")

print("-- 2.2 posterior bundle failure strain (derived)")
check("Regan's anterior force per strain over length 1528 / 21.1, N/mm", 1528 / 21.1, "72.4")
a = 260.9 / 1528
p = 158.9 / (52.2 * 16.51)
check("anterior linear-region strain at failure", a, "0.171")
check("posterior: 52.2 x 16.51, N", 52.2 * 16.51, "862")
check("posterior linear-region strain at failure", p, "0.184")
check("ratio", p / a, "1.08")
check("posterior failure strain from 8.7 %, %", 8.7 * p / a, "9.4")
check("from 11.96 %, %", 11.96 * p / a, "13")
check("smith2019 tissue modulus ratio 13.77 / 1.96", 13.77 / 1.96, "7")

print("-- 3.4 I19 target and missing stiffness")
lo, hi = 4.76 + 1.6, 4.76 + 7.37
check("target total, low, deg", lo, "6.4")
check("target total, high, deg", hi, "12.2")
note("4.76 + 7.37 = 12.13; the report's 12.2 is used below as printed")
check("required secant, 2 / 12.2, N m/deg", 2 / 12.2, "0.16")
check("required secant, 2 / 6.4, N m/deg", 2 / 6.4, "0.31")
check("model 2 / 25.8, N m/deg", 2 / 25.8, "0.078")
m_lo, m_hi = 2 / 12.2 - 2 / 25.8, 2 / 6.4 - 2 / 25.8
check("missing, low, N m/deg", m_lo, "0.087")
check("missing, high, N m/deg", m_hi, "0.235")
r_lo, r_hi = m_lo * 180 / math.pi, m_hi * 180 / math.pi
check("missing, low, N m/rad", r_lo, "5.0")
check("missing, high, N m/rad", r_hi, "13.5")
check("K / r^2 at 30 deg, low (r 50 mm), N/mm", r_lo / 0.05 ** 2 / 1e3, "2")
check("K / r^2 at 30 deg, high (r 40 mm), N/mm", r_hi / 0.04 ** 2 / 1e3, "8")
g_lo, g_hi = 0.91 - 0.30, 1.26 - 0.17
check("missing at 90 deg, low (0.91 - 0.30), N m/deg", g_lo, "0.6")
check("missing at 90 deg, high (1.26 - 0.17), N m/deg", g_hi, "1.1")
check("missing at 90 deg, low, N m/rad", g_lo * 180 / math.pi, "35")
check("missing at 90 deg, high, N m/rad", g_hi * 180 / math.pi, "62")
check("K / r^2 at 90 deg, low (r 50 mm), N/mm", g_lo * 180 / math.pi / 0.05 ** 2 / 1e3, "17")
check("K / r^2 at 90 deg, high (r 40 mm), N/mm", g_hi * 180 / math.pi / 0.04 ** 2 / 1e3, "39")
note("the 30 deg range is K_low/r_max^2 to K_high/r_min^2; the same rule at 90 deg gives the low end")

print("-- 5 intact laxity")
check("model mean over 30-120 deg, deg", (5.86 + 4.01 + 1.95 + 0.61) / 4, "3.1")
summary()
