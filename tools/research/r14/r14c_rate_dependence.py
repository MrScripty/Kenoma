"""R14c (r14c-rate-dependent-tissue.md): every "computed here" number, recomputed.

The round's own scripts (`calc.py`, `prony.py`) were not kept: the `calc.py` in the scratch archive
is R14d's. This script is a reconstruction (ours) from the formulas and inputs the report states:
- 3.2: power-law exponents and loss tangents from each source's printed numbers;
- 3.3: Gennisson's Voigt fits as loss tangents at 300 Hz (Table 1 of Gennisson et al. 2010,
  printed means: along the fibres mu 5.86, 41.32, 57.58, 96.28, 100.80 kPa and eta 0.65, 5.10,
  6.72, 2.55, 3.80 Pa s at 0-4 kg);
- 4.2: the probe-mass argument, Lysmer's radiation damping and the contact stiffness;
- 4.3: the Myoton decrement of Mooney 2013 converted and corrected;
- 5 and 6: the storage-modulus table, the Voigt eta per basis and the Prony fit of 6.3. The Prony
  fit is non-negative least squares on G' and G'' with relative errors at 41 log-spaced frequencies
  from 0.01 to 1000 Hz (8 a decade), which reproduces the printed weights to 1 Pa (the report does
  not state the grid; this is the one that matches).

Command:  python3 -I tools/research/r14/r14c_rate_dependence.py      (about 5 s)
Expected: every check "ok" except the MISMATCH lines listed in tools/research/r14/README.md.
"""
import math
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from arith import check, note, summary  # noqa: E402
from linalg import nnls  # noqa: E402

W134 = 2 * math.pi * 13.4
MU = 5230.0
tan_a = lambda a: math.tan(a * math.pi / 2)  # noqa: E731
alpha_of = lambda t: 2 / math.pi * math.atan(t)  # noqa: E731

print("-- 3.2 one exponent across methods")
check("klatt2009 alpha 0.24 -> tan delta", tan_a(0.24), "0.39")
check("klatt2009 alpha 0.29 -> tan delta", tan_a(0.29), "0.47")
check("klatt2010 alpha 0.253 -> tan delta", tan_a(0.253), "0.42")
for f, p in ((100, "0.07"), (300, "0.21"), (800, "0.56")):
    check(f"gennisson2010 omega eta / mu at {f} Hz", 2 * math.pi * f * 0.65 / 5860, p)
check("gennisson2010 equivalent alpha at 300 Hz", alpha_of(2 * math.pi * 300 * 0.65 / 5860), "0.13")
check("vanloocke2009 ln 4.1 / ln(80/0.22)", math.log(4.1) / math.log(80 / 0.22), "0.24")
check("vanloocke2009 ln 5 / ln(80/0.22)", math.log(5) / math.log(80 / 0.22), "0.27")
check("palevski2006 ln 7.1 / ln 1e4", math.log(7.1) / math.log(1e4), "0.21")
check("palevski2006 ln 14.0 / ln 1e4", math.log(14.0) / math.log(1e4), "0.29")
check("palevski2006 PC ratio 5711/807", 5711 / 807, "7.1")
check("palevski2006 NPC ratio 8509/609", 8509 / 609, "14.0")
check("vanturnhout2005 29 C exponent, 22 -> 33 kPa over 2 decades", math.log(33 / 22) / math.log(100), "0.09")
check("vanturnhout2005 4 C exponent, 24 -> 42 kPa", math.log(42 / 24) / math.log(100), "0.12")
check("vanturnhout2005 tan delta 29 C at 1 rad/s (4.5/22)", 4.5 / 22, "0.20")
check("vanturnhout2005 tan delta 29 C at 100 rad/s (3.5/33)", 3.5 / 33, "0.11")
check("vanturnhout2005 tan delta 4 C at 1 rad/s (7/24)", 7 / 24, "0.29")
check("vanturnhout2005 tan delta 4 C at 100 rad/s (4/42)", 4 / 42, "0.10")
for gp, gpp, p in ((12.3, 3.0, "0.24"), (10.6, 2.4, "0.23"), (5.5, 1.3, "0.24")):
    check(f"tan2015 G''/G' {gpp}/{gp}", gpp / gp, p)
check("Myoton tan delta 0.30 -> alpha", alpha_of(0.30), "0.19")
check("composite alpha 0.20 -> tan delta", tan_a(0.20), "0.33")
check("alpha 0.13 -> tan delta", tan_a(0.13), "0.21")
check("alpha 0.27 -> tan delta", tan_a(0.27), "0.45")


def springpot_gp(mu, a, f, eta=1.0):
    """G' of a springpot G* = mu^(1-a) eta^a (i w)^a."""
    w = 2 * math.pi * f
    return mu ** (1 - a) * eta ** a * w ** a * math.cos(a * math.pi / 2)


for f, p in ((13.4, "1.03"), (50, "1.44"), (300, "2.26")):
    check(f"klatt2010 springpot G' at {f} Hz (eta 1 Pa s), kPa", springpot_gp(2680, 0.253, f) / 1000, p)

print("-- 3.3 activation")
for kg, mu, eta, p in ((0, 5.86, 0.65, "0.21"), (1, 41.32, 5.10, "0.23"), (2, 57.58, 6.72, "0.22"),
                       (3, 96.28, 2.55, "0.05"), (4, 100.80, 3.80, "0.07")):
    check(f"gennisson2010 along, {kg} kg, tan delta at 300 Hz", 2 * math.pi * 300 * eta / (mu * 1000), p)
check("klatt2010 loaded alpha 0.270 -> tan delta", tan_a(0.270), "0.45")
r1, r2 = 9.73 / 8.68, 13.22 / 11.88
check("hoyt2008 eta/mu relaxed vs contracted, % difference", 100 * abs(r1 / r2 - 1), "1", tol=0.5)

print("-- 4.2 probe mass, radiation and contact")
check("frequency ratio sqrt(18/37)", math.sqrt(18 / 37), "0.70")
check("Voigt scaling 13.4/14.8", 13.4 / 14.8, "0.905")
check("preload 0.18 N as a mass, g", 0.18 / 9.81 * 1000, "18.3")
rho, a, nu = 1060.0, 1.5e-3, 0.5


def lysmer(m):
    B = (1 - nu) / 4 * m / (rho * a ** 3)
    return B, 0.425 / math.sqrt(B)


B, z = lysmer(0.018)
check("Lysmer B at 18 g", B, "629", tol=1)
check("zeta_rad at 18 g", z, "0.017")
for m, p in ((0.010, "0.023"), (0.026, "0.014"), (0.037, "0.012")):
    check(f"zeta_rad at {m * 1000:.0f} g", lysmer(m)[1], p)
check("participating tissue mass rho a^3, mg", rho * a ** 3 * 1e6, "4", tol=0.5)
k = 8 * MU * a
check("rigid punch k = 8 mu a, N/m", k, "63")
check("its frequency with 18 g, Hz", math.sqrt(k / 0.018) / (2 * math.pi), "9.4")
k148 = (2 * math.pi * 14.8) ** 2 * 0.018
check("k for 14.8 Hz with 18 g, N/m", k148, "156")
check("as a half-space mu, kPa", k148 / (8 * a) / 1000, "13")
check("skin tension low, 28 kPa x 1.5 mm, N/m", 28e3 * 1.5e-3, "42")
check("skin tension high, 92 kPa x 1.5 mm, N/m", 92e3 * 1.5e-3, "138")
lnR = math.log(20 / 1.5)
check("point stiffness 2 pi T / ln(R/a) low, N/m", 2 * math.pi * 42 / lnR, "100", tol=5)
check("point stiffness high, N/m", 2 * math.pi * 138 / lnR, "330", tol=5)
check("preload pressure 0.18 N on a 3 mm disc, kPa", 0.18 / (math.pi * a ** 2) / 1000, "25", tol=0.6)
check("Mooney S/omega^2, g", 225.2 / (2 * math.pi * 14.8) ** 2 * 1000, "26")

print("-- 4.3 corrected Myoton values (mooney2013)")
zeta = lambda D: D / math.sqrt(4 * math.pi ** 2 + D * D)  # noqa: E731
eta = lambda t: t * MU / W134  # noqa: E731
for D, p in ((1.06, "0.166"), (0.94, "0.148"), (1.18, "0.185")):
    check(f"zeta from D {D}", zeta(D), p)
check("raw tan delta", 2 * zeta(1.06), "0.333")
check("raw eta at 13.4 Hz, Pa s", eta(2 * zeta(1.06)), "20.7")
zc = [zeta(D) - 0.017 for D in (1.06, 0.94, 1.18)]
check("zeta less radiation", zc[0], "0.149")
check("zeta less radiation, low", zc[1], "0.131")
check("zeta less radiation, high", zc[2], "0.167")
check("tan delta corrected", 2 * zc[0], "0.299")
check("tan delta corrected, low", 2 * zc[1], "0.262")
check("tan delta corrected, high", 2 * zc[2], "0.334")
check("eta corrected, Pa s", eta(2 * zc[0]), "18.6")
check("eta corrected, low", eta(2 * zc[1]), "16.3")
check("eta corrected, high", eta(2 * zc[2]), "20.8")
check("Voigt: tan delta at 13.4 Hz", 2 * zc[0] * 13.4 / 14.8, "0.271")
check("Voigt: eta, Pa s", eta(2 * zc[0] * 13.4 / 14.8), "16.8")


def decrement(td, zrad=0.017):
    z = td / 2 + zrad
    return 2 * math.pi * z / math.sqrt(1 - z * z)


w148 = 2 * math.pi * 14.8
check("gennisson2010 Voigt at 14.8 Hz, tan delta", w148 * 0.65 / 5860, "0.010")
check("its decrement incl. radiation", decrement(w148 * 0.65 / 5860), "0.14")
check("hoyt2008 Voigt at 14.8 Hz, tan delta", w148 * 10.55 / 6090, "0.16")
check("its decrement incl. radiation", decrement(w148 * 10.55 / 6090), "0.62")

print("-- 5 skin and fat")
check("holt2008 tan 12.39 deg", math.tan(math.radians(12.39)), "0.22")
check("holt2008 tan 13.13 deg", math.tan(math.radians(13.13)), "0.23")
check("geerligs2010 power law p 0.21 -> tan delta", tan_a(0.21), "0.34")
check("geerligs2010 phase 21 deg -> tan delta", math.tan(math.radians(21)), "0.38")

print("-- 6.1 storage modulus anchored at 5.23 kPa (summary 3)")
gp = lambda f, al, fr: 5.23 * (f / fr) ** al  # noqa: E731
table = {0.13: [("3.82", "3.49", "3.27"), ("2.73", "2.49", "2.33"), ("2.02", "1.85", "1.73"), ("1.50", "1.37", "1.28")],
         0.20: [("3.23", "2.81", "2.54"), ("1.92", "1.67", "1.51"), ("1.21", "1.05", "0.95"), ("0.76", "0.67", "0.60")],
         0.25: [("2.86", "2.40", "2.12"), ("1.49", "1.26", "1.11"), ("0.84", "0.71", "0.62"), ("0.47", "0.40", "0.35")]}
for al, rows in table.items():
    for f, row in zip((13.4, 1, 0.1, 0.01), rows):
        for fr, p in zip((150, 300, 500), row):
            check(f"G' alpha {al}, f_ref {fr}, at {f} Hz, kPa", gp(f, al, fr), p)
check("13.4 Hz over 1 Hz", gp(13.4, 0.2, 300) / gp(1, 0.2, 300), "1.7")
check("5.23 over the 13.4 Hz value", 5.23 / gp(13.4, 0.2, 300), "1.9")
check("5.23 over the 1 Hz value", 5.23 / gp(1, 0.2, 300), "3")
check("block wobble 12.5 sqrt(2.8/5.23), Hz", 12.5 * math.sqrt(2.8 / 5.23), "9.1")

print("-- 6.2 Voigt eta per basis (eta = tan delta mu / omega at 13.4 Hz)")
check("composite tan delta 0.325 -> eta", eta(tan_a(0.2)), "20.2")
check("thigh MRE 0.39 -> eta", eta(0.39), "24", tol=0.5)
check("thigh MRE 0.47 -> eta", eta(0.47), "29", tol=0.5)
check("zeta at eta 20 Pa s, 13.4 Hz", 20 * W134 / (2 * MU), "0.16")
check("zeta at eta 25 Pa s (P9)", 25 * W134 / (2 * MU), "0.20")
check("alternative eta = 0.325 x 2810 / 84.2, Pa s", 0.325 * 2810 / 84.2, "10.8")

print("-- 6.3 Prony fit")
taus = [1e-4, 1e-3, 1e-2, 0.1, 1, 10, 100]
td = tan_a(0.2)
fs = [10 ** (-2 + i / 8) for i in range(41)]
A, b = [], []
for f in fs:
    w = 2 * math.pi * f
    G1 = MU * (f / 300) ** 0.2
    G2 = td * G1
    A.append([1 / G1] + [(w * t) ** 2 / (1 + (w * t) ** 2) / G1 for t in taus])
    b.append(1.0)
    A.append([0.0] + [(w * t) / (1 + (w * t) ** 2) / G2 for t in taus])
    b.append(1.0)
x, _ = nnls(A, b)
print("   fitted G_inf, g1..g7 (Pa): " + " ".join(f"{v:.0f}" for v in x))
for v, p in zip(x, ("448", "4178", "2021", "1325", "828", "522", "348", "105")):
    check("fitted weight, Pa", v, p, tol=1.0)
P = [448, 4178, 2021, 1325, 828, 522, 348, 105]  # the report's printed weights


def prony(f):
    w = 2 * math.pi * f
    g1 = P[0] + sum(g * (w * t) ** 2 / (1 + (w * t) ** 2) for g, t in zip(P[1:], taus))
    g2 = sum(g * (w * t) / (1 + (w * t) ** 2) for g, t in zip(P[1:], taus))
    return g1, g2


check("instantaneous G0, Pa", sum(P), "9774", tol=1.5)
for f, p, tgt in ((0.01, "651", "665"), (0.1, "1043", "1055"), (1, "1649", "1671"), (13.4, "2803", "2809"),
                  (50, "3638", "3655"), (300, "5292", "5230")):
    check(f"Prony G' at {f} Hz, Pa", prony(f)[0], p, tol=1.5)
    check(f"target at {f} Hz, Pa", MU * (f / 300) ** 0.2, tgt, tol=1.5)
tds = [prony(10 ** (-2 + i / 20))[1] / prony(10 ** (-2 + i / 20))[0] for i in range(99)]  # 0.01-800 Hz
check("Prony tan delta, min over 0.01-800 Hz", min(tds), "0.31")
check("Prony tan delta, max", max(tds), "0.34")
Gt = lambda t: P[0] + sum(g * math.exp(-t / tt) for g, tt in zip(P[1:], taus))  # noqa: E731
for t, p in ((2e-3, "3591"), (1e-2, "2653"), (0.1, "1674"), (1, "1058"), (20, "581"), (100, "487")):
    check(f"Prony G({t} s), Pa", Gt(t), p, tol=1.5)
check("G(2 ms)/G(20 s)", Gt(2e-3) / Gt(20), "6.2")
dev = max(abs(prony(f)[0] / (MU * (f / 300) ** 0.2) - 1) for f in fs)
check("largest storage misfit over 0.01-1000 Hz, %", 100 * dev, "2", tol=0.5)
note("summary 3's 'plateaus at about 0.45-0.65 kPa after tens of seconds' and 6.1's 'long holds relax to "
     "0.5-0.7 kPa' have no stated method; the Prony G(20 s)-G(100 s) is 0.49-0.58 kPa and G_inf 0.45 kPa")

summary()
