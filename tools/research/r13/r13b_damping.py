"""R13b (r13b-tissue-damping-energy.md): damping conversions, the Voigt and Prony laws, recomputed.

The report says its arithmetic was "done in a scratch script and recorded in this file"; that
script did not survive (searched local/scratch-archive-2026-11-17/, every folder). This is our
reconstruction from the formulas the report states (section 2.2) and the printed inputs, named by
source. No repository data file is read.

Conversions (section 2.2), for one mode:
  delta = ln(a_n / a_n+1);  zeta = delta / sqrt(4 pi^2 + delta^2);  kept per period = exp(-delta);
  amplitude decay rate sigma: zeta = sigma / sqrt(omega_d^2 + sigma^2); power decay c: sigma = c/2;
  constant loss tangent: zeta ~ tan(delta_m) / 2; springpot alpha: tan(delta_m) = tan(alpha pi / 2);
  a linear material cycled from zero: loss / loading work = (pi / 2) tan(delta_m).
Prony (Simo/Holzapfel form, relative to G_inf, section 5):
  G*/G_inf = 1 + sum g_i i w tau_i / (1 + i w tau_i).
Slow-band Prony fits normalised to the instantaneous modulus (grega2020, untaroiu2005):
  E' = 1 - sum g_i / (1 + (w tau_i)^2),  E'' = sum g_i w tau_i / (1 + (w tau_i)^2).

Covers summary items 1-5, the tables of 2.1 and 3.1 (a)-(d), sections 4.1, 5 and 6.2.

Command:  python3 -I tools/research/r13/r13b_damping.py
Expected: 68 of 69 "ok"; exit status 1 for one rounding slip (summary 1: zeta 0.15 keeps 0.3855 of
the amplitude per period, printed 0.38 rather than 0.39). "note" lines give values the report states
only in words, and the two reconstruction choices (Van Loocke's Prony weights split equally; the
four-term Prony series evaluated as printed, since the fit that produced it was not recorded).
"""
import math
import os
import random
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from arith import check, note, summary  # noqa: E402

TAU = 2 * math.pi


def zeta_of_delta(d):
    return d / math.sqrt(4 * math.pi ** 2 + d * d)


def delta_of_zeta(z):
    return TAU * z / math.sqrt(1 - z * z)


print("-- summary 1, table 2.1: Mooney 2013 Myoton, biceps (log decrement 1.06 +/- 0.12)")
check("zeta", zeta_of_delta(1.06), "0.166")
check("zeta at -1 SD", zeta_of_delta(0.94), "0.15")
check("zeta at +1 SD", zeta_of_delta(1.18), "0.18")
check("amplitude kept per period", math.exp(-1.06), "0.35")
check("as a loss tangent, 2 zeta (section 5)", 2 * zeta_of_delta(1.06), "0.33")

print("-- summary 1: Klatt 2009 springpot alpha 0.24-0.29")
for a, td, z in ((0.24, "0.40", "0.20"), (0.29, "0.49", "0.25")):
    t = math.tan(a * math.pi / 2)
    check(f"tan delta at alpha {a}", t, td)
    check(f"modal zeta ~ tan delta / 2 at alpha {a}", t / 2, z, tol=0.006)
check("summary 5: stiffening per decade, 10^0.25", 10 ** 0.25, "1.8")
check("contraction: d tan delta for d alpha 0.017 (at alpha 0.265)",
      0.017 * (math.pi / 2) / math.cos(0.265 * math.pi / 2) ** 2, "0.03")

print("-- summary 1: composite zeta 0.15-0.25, kept per period")
check("kept at zeta 0.15", math.exp(-delta_of_zeta(0.15)), "0.38")
note("0.3855 rounds to 0.39; the report prints 0.38")
check("kept at zeta 0.25", math.exp(-delta_of_zeta(0.25)), "0.20")

print("-- table 2.1: behling2021, power decay 60.7 1/s at 10.5 Hz")
sig = 60.7 / 2
wd = TAU * 10.5
check("zeta", sig / math.sqrt(wd * wd + sig * sig), "0.42")
check("kept per period", math.exp(-sig / 10.5), "0.06")

print("-- 2.2: Debernard 2013 springpot eta / mu")
check("passive, ms", 4.5 / 3670 * 1e3, "1.23")
check("20 % MVC, ms", 12.14 / 11290 * 1e3, "1.08")
check("fat, ms", 1.93 / 1610 * 1e3, "1.2")

print("-- summary 2 and 6.2: numerical against physical log decrement (P5's kept fractions)")
dlo, dhi = delta_of_zeta(0.17), delta_of_zeta(0.25)
check("physical delta at zeta 0.17", dlo, "1.1")
check("physical delta at zeta 0.25", dhi, "1.6")
for name, kept, d, lo, hi in (("Bossak 0.5", 0.982, "0.018", "1", "2"), ("BDF2", 0.958, "0.043", "3", "4"),
                              ("backward Euler", 0.365, "1.01", None, None)):
    dn = -math.log(kept)
    check(f"{name} numerical delta", dn, d)
    if lo:
        check(f"{name} share of the physics, low, %", 100 * dn / dhi, lo, tol=0.5)
        check(f"{name} share of the physics, high, %", 100 * dn / dlo, hi, tol=0.5)
check("trapezoidal numerical delta (kept 1.004)", -math.log(1.004), "0", tol=0.005)

print("-- 3.1: the band")
w = TAU * 13.4
check("omega at 13.4 Hz, rad/s", w, "84")
check("1/omega, ms", 1e3 / w, "11.9")
check("Mutungi 1996 tau 11 ms: omega tau", w * 0.011, "0.9")
check("Mutungi 1996 tau 44 ms: omega tau", w * 0.044, "3.7")
check("Kawai 2025 Process B: (r4 + r-4) / 2 pi, Hz", (56 + 129) / TAU, "29")

print("-- 3.1 (b): tendon and slow-band Prony fits at 13.4 Hz")
check("Ker 1981 7 % loss: tan delta = (2/pi) 0.07", 2 / math.pi * 0.07, "0.045")


def prony_inst(g, tau, f):
    w = TAU * f
    ep = 1 - sum(gi / (1 + (w * ti) ** 2) for gi, ti in zip(g, tau))
    epp = sum(gi * w * ti / (1 + (w * ti) ** 2) for gi, ti in zip(g, tau))
    return epp / ep


check("grega2020 aponeurosis", prony_inst([0.423, 0.130, 0.0978], [0.551, 8.86, 100], 13.4), "0.009")
check("untaroiu2005 MCL", prony_inst([0.15, 0.026, 0.348], [0.100, 11.7, 163], 13.4), "0.018")
check("Van Loocke 2008, 0.6 s: omega tau", w * 0.6, "50", tol=1)
vl = prony_inst([0.1] * 5, [0.6, 6, 30, 60, 300], 13.4)
check("Van Loocke 2008, five terms summing to 0.5 (0.1 each, our assumption)", vl, "0.002")
note(f"all 0.5 on the 0.6 s term would give {prony_inst([0.5], [0.6], 13.4):.4f}; the split is not printed")

print("-- 3.1 (c): poroelastic drainage, tau = L^2 / (H_A k), H_A 10 kPa, k 0.8-2.3e-10 m4/(N s)")
for L, lo, hi in ((1e-4, "4", "13"), (1e-3, "0.4", "1.3"), (1e-2, "43", "125")):
    t_lo, t_hi = L * L / (1e4 * 2.3e-10), L * L / (1e4 * 0.8e-10)
    scale = 1e3 if L == 1e-4 else 1
    tol = 0.5 if L != 1e-3 else 0.0501
    check(f"L {L * 1e3:g} mm, fastest ({'ms' if scale > 1 else 's'})", t_lo * scale, lo, tol=tol)
    check(f"L {L * 1e3:g} mm, slowest", t_hi * scale, hi, tol=tol)

print("-- 3.1 (d): fat")
check("geerligs2010 phase 21 deg: tan", math.tan(math.radians(21)), "0.38")
check("geerligs2010 power law p 0.21: tan(p pi/2)", math.tan(0.21 * math.pi / 2), "0.34")

print("-- 4.1: the viscous step energy, sigma_v : d = 2 phi (numerical check of the identity)")
random.seed(1)
eta = 25.0
d = [[random.uniform(-1, 1) for _ in range(3)] for _ in range(3)]
d = [[0.5 * (d[i][j] + d[j][i]) for j in range(3)] for i in range(3)]
tr = sum(d[i][i] for i in range(3)) / 3
dev = [[d[i][j] - (tr if i == j else 0) for j in range(3)] for i in range(3)]
phi = eta * sum(dev[i][j] ** 2 for i in range(3) for j in range(3))
power = sum(2 * eta * dev[i][j] * d[i][j] for i in range(3) for j in range(3))
check("sigma_v : d / phi", power / phi, "2", tol=1e-9)

print("-- summary 4, section 5 stage 1: eta = zeta mu / (pi f), mu 5.23 kPa, f 13.4 Hz")
e_lo, e_hi = 0.17 * 5230 / (math.pi * 13.4), 0.25 * 5230 / (math.pi * 13.4)
check("eta at zeta 0.17, Pa s", e_lo, "21")
check("eta at zeta 0.25, Pa s", e_hi, "31")
check("over Debernard's 4.5 Pa s, low", e_lo / 4.5, "5", tol=0.5)
check("over Debernard's 4.5 Pa s, high", e_hi / 4.5, "7", tol=0.5)

print("-- summary 4, section 5 stage 2: the four-term Prony series")
G_TAU = [0.002, 0.006, 0.020, 0.060]
G_G = [1.40, 0.34, 0.43, 0.43]


def prony_rel(f):
    w = TAU * f
    re = 1 + sum(g * (w * t) ** 2 / (1 + (w * t) ** 2) for g, t in zip(G_G, G_TAU))
    im = sum(g * w * t / (1 + (w * t) ** 2) for g, t in zip(G_G, G_TAU))
    return im / re, re


for f, td in ((5, "0.354"), (10, "0.348"), (13.4, "0.347"), (20, "0.349"), (30, "0.354"), (50, "0.343"),
              (100, "0.27"), (1, "0.21")):
    check(f"tan delta at {f} Hz", prony_rel(f)[0], td, tol=0.001 if len(td) == 5 else None)
note("tolerance 0.001 on the three-decimal values: the printed g and tau are rounded, which moves the third decimal")
band = [prony_rel(f)[0] for f in [5 * (10 ** (k / 100)) for k in range(101)]]
check("tan delta over 5-50 Hz, mid-range", (min(band) + max(band)) / 2, "0.35")
check("tan delta over 5-50 Hz, half the spread (report: +/- 0.01)", (max(band) - min(band)) / 2, "0.01", tol=0.01)
for f, gp in ((5, "1.47"), (13.4, "1.84"), (100, "3.0")):
    check(f"G'/G_inf at {f} Hz", prony_rel(f)[1], gp)
check("frequency rise sqrt(1.84)", math.sqrt(prony_rel(13.4)[1]), "1.36")
check("block's 10.4 Hz raised, Hz", 10.4 * math.sqrt(prony_rel(13.4)[1]), "14", tol=0.5)
check("G_inf if 5.23 kPa is the 100 Hz value, kPa", 5.23 / prony_rel(100)[1], "1.7", tol=0.3)
check("G_inf if 5.23 kPa is the 300 Hz value, kPa", 5.23 / prony_rel(300)[1], "1.5")
note("report: 'about 1.5-2 kPa' for a shear-wave value at a few hundred hertz")
note("the fit that produced g and tau was not recorded; the values above are the printed series evaluated")

print("-- 6.2: bulk waves of the penalty kappa = 1000 mu")
check("pressure / shear wave speed, sqrt(1000)", math.sqrt(1000), "32", tol=0.5)

summary()
