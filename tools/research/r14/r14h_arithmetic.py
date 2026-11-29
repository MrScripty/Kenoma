"""R14h (r14h-skin.md): the report's hand arithmetic, recomputed.

Every "computed here" value of R14h except the MULTIS regression (r14h_skin_regression.py): the
anisotropy ratios (section 3), the pre-stress consistency check (4), the elbow strains and wrinkle
wavelength (7.2), the GOH constants (8.1), the skin's moment bound (9) and the derived fibre
constants (10.2). Inputs are the printed values the report quotes, by source id.

Command:  python3 -I tools/research/r14/r14h_arithmetic.py
Expected: every line "ok" except the MISMATCH lines listed in tools/research/r14/README.md.
"""
import math
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from arith import check, note, summary  # noqa: E402

print("-- 1.2 reading")
check("upper-arm thinning 22 -> 70 y at -0.0030 mm/y, mm", 0.0030 * 48, "0.14")
note("with the unrounded coefficient (-0.00303) the regression script prints 0.15")

print("-- 3 anisotropy")
check("annaidh parallel / perpendicular modulus, middle back", 112.5 / 63.8, "1.8")
check("khatyr2004 E1/E2 (657/130 kPa)", 657 / 130, "5.1")

print("-- 4 pre-stress consistency check")
check("13.5 kPa x 1.0 mm, N/m", 13.5e3 * 1.0e-3, "13.5")
check("13.5 kPa x 1.3 mm, N/m", 13.5e3 * 1.3e-3, "17.6")
check("flynn2011b 28 kPa x 1.0 mm, N/m", 28e3 * 1.0e-3, "28")
check("flynn2011b 92 kPa x 1.3 mm, N/m", 92e3 * 1.3e-3, "120")
check("pre-strain along, % (13.5/657)", 100 * 13.5 / 657, "2")
check("pre-strain across, % (13.5/130)", 100 * 13.5 / 130, "10")

print("-- 7.2 elbow skin strains (Green strain E -> stretch sqrt(1 + 2E))")
st = lambda E: math.sqrt(1 + 2 * E)  # noqa: E731
check("posterior, E 0.46 -> stretch", st(0.46), "1.39")
check("posterior, E 0.60 -> stretch", st(0.60), "1.48")
check("CSV row: E 0.36 -> stretch", st(0.36), "1.31")
check("anterior, E -0.34 -> stretch", st(-0.34), "0.57")
check("anterior, E -0.49 -> stretch (text prints 0.45)", st(-0.49), "0.45")
note("E -0.49 gives 0.14, as the CSV row of section 11 says; the text's 0.45-0.57 should read 0.14-0.57")
# wrinkle wavelength of a stiff sheet (E_s, thickness h) on a soft foundation (E_f)
lam = lambda h, Es, Ef: 2 * math.pi * h * (Es / (3 * Ef)) ** (1 / 3)  # noqa: E731
check("wrinkle wavelength, h 1 mm, E_s 130, E_f 15 kPa, mm", lam(1.0, 130, 15), "9")
check("wrinkle wavelength, h 1.5 mm, E_s 660, E_f 1.5 kPa, mm", lam(1.5, 660, 1.5), "50")
note("the values use (E_s/3E_f)^(1/3), the standard form; the report prints the ratio inverted, (E_f/3E_s)^(1/3)")

print("-- 8.1 GOH fit of niannaidh2012b")
mu, k1, k2, kap = 0.2014, 243.6, 0.1327, 0.1404
check("Abaqus k1 = k1 mu, MPa", k1 * mu, "49.06")


def E1(g):
    g = math.radians(g)
    a = (1 - 3 * kap) ** 2
    return mu * (3 + 8 * k1 * a * (1 - 3 * math.cos(g) ** 2 * math.sin(g) ** 2)) / (1 + 2 * k1 * a * math.sin(g) ** 4)


for g, p in ((0, "132"), (30, "5.2"), (41, "1.13"), (45, "0.80"), (60, "0.63")):
    check(f"small-strain E1 at gamma {g} deg, MPa", E1(g), p)

print("-- 9 upper bound of the skin's moment near end flexion")
Eh = 0.66e6 * 1.2e-3
check("membrane stiffness E1 h, kN/m", Eh / 1000, "0.8")
T = Eh * 0.4
check("tension at stretch 1.4 (linear), N/m", T, "300", tol=20)
F = T * 0.13
check("over 13 cm, N", F, "40", tol=2)
check("moment at 2.5 cm, N m", F * 0.025, "1")

print("-- 10.2 derived fibre constants")
k1f = (0.657 - 0.130) / 4
check("4 k1 = E1 - E2, MPa", 4 * k1f, "0.53")
check("k1 per family, MPa", k1f, "0.13")


def fibre_tangent(lmb, k1, k2):
    """d(sigma)/d(lambda) of the Cauchy fibre stress sigma = 2 lambda^2 dpsi/dI4 of an HGO family."""
    E = lmb * lmb - 1
    ex = math.exp(k2 * E * E)
    d1 = k1 * E * ex
    d2 = k1 * ex * (1 + 2 * k2 * E * E)
    return 4 * lmb * d1 + 4 * lmb ** 3 * d2


check("fibre tangent at stretch 1.3, k1 0.13 (the default), k2 5, MPa", fibre_tangent(1.3, 0.13, 5), "76", tol=0.5)
check("fibre tangent at stretch 1.4, MPa", fibre_tangent(1.4, 0.13, 5), "1532", tol=1)
note("R25b: the tangent is d(Cauchy stress)/d(stretch) with the default k1 0.13 MPa; R14h printed 78 and 1,560 (rounding errors, corrected)")

summary()
