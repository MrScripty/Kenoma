"""R14i (r14i-intermuscular-sliding.md): the report's arithmetic, recomputed.

- Section 1.1 and the CSV row: langevin2011's shear strain (|P2 - P1| over 2 mm sub-windows) as slip.
- Section 3.1: human SSCT (osamura2007) as an interface spring k_t = G/h; strength over modulus.
- Section 3.2: tau_max bounds from force over an assumed interface area.
- Section 3.3: the slip ratio across a spring interface for a plane shear wave,
  |du|/A = (G k / k_t) / sqrt(1 + (G k / 2 k_t)^2), k = 2 pi f / sqrt(G / rho).
- Section 5.1: geometric mean of the four k_t estimates (the report does not say which point it took
  for the two ranges; here the geometric centre of each range: our reconstruction); delta* = tau/k_t.
- Section 5.2: the tanh tail and the interface force over 40 cm2 against the biceps' 260 N.

Command:  python3 -I tools/research/r14/r14i_arithmetic.py
Expected: every line "ok"; exit 0.
"""
import math
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from arith import check, note, summary  # noqa: E402

print("-- 1.1 langevin2011")
check("no pain 70.2 % x 2 mm, mm", 0.702 * 2, "1.40")
check("pain 56.4 % x 2 mm, mm", 0.564 * 2, "1.13")
check("SEM 3.6 % x 2 mm, mm", 0.036 * 2, "0.07")
check("pain against no pain, %", 100 * (56.4 / 70.2 - 1), "-20")

print("-- 3.1 SSCT as a spring")
check("2.7 kPa / 1 mm, Pa/m", 2.7e3 / 1e-3, "2.7e6")
check("2.7 kPa / 0.3 mm, Pa/m", 2.7e3 / 0.3e-3, "9e6")
check("2.7 kPa / 0.48 mm, Pa/m", 2.7e3 / 0.48e-3, "5.6e6")
check("(2.7 - 1.8) kPa / 0.48 mm", 0.9e3 / 0.48e-3, "1.9e6")
check("(2.7 + 1.8) kPa / 0.48 mm", 4.5e3 / 0.48e-3, "9.4e6")
check("strength over modulus 23.3/2.7", 23.3 / 2.7, "8.6")
check("slip at that strain over 0.48 mm, mm", 23.3 / 2.7 * 0.48, "4")
check("carpal tunnel modulus ratio 22.8/2.7", 22.8 / 2.7, "8.4")
check("carpal tunnel strength ratio 54.6/23.3", 54.6 / 23.3, "2.3")
check("hydrorelease fall against controls, TP over FDL (99.1 - 94.8), points", 99.1 - 94.8, "4", tol=0.5)
check("hydrorelease fall against controls, tibialis anterior (97.4 - 91.0), points", 97.4 - 91.0, "6", tol=0.5)
note("against baseline alone the falls are 5.2 and 9.0 %")

print("-- 3.2 tau_max bounds")
check("tian2012 5 N / 150 cm2, Pa", 5 / 150e-4, "330", tol=5)
check("tian2012 5 N / 50 cm2, Pa", 5 / 50e-4, "1000")
check("diong2019 0.034 N x 4, N", 0.034 * 4, "0.14")
check("diong2019 0.034 N / 30 cm2, Pa", 0.034 / 30e-4, "11")
check("diong2019 0.5 N / 10 cm2, Pa", 0.5 / 10e-4, "500")
check("diong2019 central low 0.14 N / 30 cm2, Pa", 0.14 / 30e-4, "50", tol=4)
check("diong2019 central high 0.14 N / 10 cm2, Pa", 0.14 / 10e-4, "150", tol=11)
F = 0.51 / 0.077
check("bernabei2016 LG + PL force 0.51 N / 7.7 %, N", F, "6.6")
check("passive 1 % / 150 mm2, Pa", 0.01 * F / 150e-6, "440", tol=5)
check("passive 1 % / 50 mm2, Pa", 0.01 * F / 50e-6, "1300", tol=30)
check("active 0.51 N / 150 mm2, kPa", 0.51 / 150e-6 / 1e3, "3.4")
check("active 0.51 N / 50 mm2, kPa", 0.51 / 50e-6 / 1e3, "10", tol=0.3)

print("-- 3.3 MRE slip bound")
rho = 1060.0


def Gk(G, f):
    return G * 2 * math.pi * f / math.sqrt(G / rho)


def slip(G, f, kt):
    x = Gk(G, f) / kt
    return x / math.sqrt(1 + (x / 2) ** 2)


check("G k at 2 kPa, 30 Hz, Pa/m", Gk(2e3, 30), "2.7e5")
check("G k at 5 kPa, 30 Hz", Gk(5e3, 30), "4.3e5")
check("G k at 2 kPa, 90 Hz", Gk(2e3, 90), "8e5", tol=0.3e5)
check("G k at 5 kPa, 90 Hz", Gk(5e3, 90), "1.3e6")
TABLE = {3e5: (("0.8", "1.2"), ("1.6", "1.8")), 1e6: (("0.27", "0.42"), ("0.76", "1.1")),
         2e6: (("0.14", "0.22"), ("0.40", "0.62")), 1e7: (("0.03", "0.04"), ("0.08", "0.13"))}
for kt, ((a30, b30), (a90, b90)) in TABLE.items():
    check(f"k_t {kt:.0e}, 30 Hz, G 2 kPa", slip(2e3, 30, kt), a30)
    check(f"k_t {kt:.0e}, 30 Hz, G 5 kPa", slip(5e3, 30, kt), b30)
    check(f"k_t {kt:.0e}, 90 Hz, G 2 kPa", slip(2e3, 90, kt), a90)
    check(f"k_t {kt:.0e}, 90 Hz, G 5 kPa", slip(5e3, 90, kt), b90)

print("-- 5.1 composite")
iatridis = 2.75e3 / 3 / 0.3e-3
check("iatridis2003 G = E/3 over 0.3 mm, Pa/m", iatridis, "3e6", tol=0.1e6)
low = math.prod([3e6, 5.6e6, 1.6e6, 2e6]) ** 0.25
check("geometric mean of 3e6, 5.6e6 and the low ends 1.6e6, 2e6", low, "2.7e6", tol=0.05e6)
mid = math.prod([3e6, 5.6e6, math.sqrt(1.6e6 * 4.8e6), math.sqrt(2e6 * 3e6)]) ** 0.25
note(f"the report does not say which point of the two ranges it took; the low ends reproduce 2.7e6, "
     f"the ranges' geometric centres give {mid:.2e} (our reconstruction)")
check("delta* = 300 Pa / 2e6 Pa/m, mm", 300 / 2e6 * 1e3, "0.15")

print("-- 5.2 sensitivity")
check("1 - tanh(3), %", 100 * (1 - math.tanh(3)), "0.5")
check("3 delta*, mm", 3 * 0.15, "0.45")
check("share of slip past 0.45 mm, of 25 mm, %", 100 * (1 - 0.45 / 25), "98", tol=0.3)
for tau, f, share in [(30, "0.12", "0.05"), (300, "1.2", "0.46"), (1000, "4", "1.5"), (3000, "12", "4.6")]:
    check(f"force at {tau} Pa over 40 cm2, N", tau * 40e-4, f)
    check(f"share of 260 N at {tau} Pa, %", 100 * tau * 40e-4 / 260, share)
summary()
