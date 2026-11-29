"""R14e (r14e-bursae.md): the report's arithmetic, recomputed.

- Summary 1 and section 1.2: 4 ml over an ellipse 1.8 x 2.5 cm (skaf1999) as a lens thickness.
- Section 1.1: hyaluronan mass from canoso1983's hexosamine (53 nmol, 35-72) at 401 g/mol per
  disaccharide.
- Section 1.3: secant compliance of the elbow capsule (odriscoll1990, gallay1993).
- Section 2: mean gap V/A for 0.01-0.1 ml over an assumed 6-12 cm2.
- Section 3: viscous shear in a 10-30 um film at 0.06 m/s; friction shear at rausch2020press's 23.3 kPa.
- Section 4.1: Reynolds squeeze film F = 3 pi eta R^4 hdot / (2 h^3) against ambient pressure x area.

Command:  python3 -I tools/research/r14/r14e_arithmetic.py
Expected: every line "ok"; exit 0.
"""
import math
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from arith import check, summary  # noqa: E402

print("-- bicipitoradial bursa distended")
area = math.pi * 0.9 * 1.25  # cm2, ellipse of axes 1.8 and 2.5 cm
check("ellipse area, cm2", area, "3.5")
check("4 ml lens mean thickness, mm", 10 * 4 / area, "11")
check("R13c's 1 mm cap over the 11 mm lens", 1 / (10 * 4 / area), "0.1", tol=0.02)
check("R13c's 2 mm cap over the 11 mm lens", 2 / (10 * 4 / area), "0.2", tol=0.03)

print("-- hyaluronan in the olecranon bursa")
check("53 nmol x 401 g/mol, ug", 53e-9 * 401 * 1e6, "21")
check("35 nmol, ug", 35e-9 * 401 * 1e6, "14")
check("72 nmol, ug", 72e-9 * 401 * 1e6, "29")

print("-- capsule secant compliance")
kpa = 80 * 0.133322
check("80 mmHg, kPa", kpa, "10.7")
check("23 ml / 80 mmHg, ml/kPa", 23 / kpa, "2.2")
check("14 ml / 80 mmHg, ml/kPa", 14 / kpa, "1.3")

print("-- mean gap if a little fluid is present (area assumed)")
check("0.01 ml over 12 cm2, um", 0.01 / 12 * 1e4, "8")
check("0.1 ml over 6 cm2, um", 0.1 / 6 * 1e4, "170", tol=5)

print("-- section 3: viscous and friction shear")
check("shear rate 0.06 m/s over 30 um, 1/s", 0.06 / 30e-6, "2000")
check("shear rate 0.06 m/s over 10 um, 1/s", 0.06 / 10e-6, "6000")
check("tau at 0.01 Pa s, 2000 1/s, Pa", 0.01 * 2000, "20")
check("tau at 0.1 Pa s, 6000 1/s, Pa", 0.1 * 6000, "600")
check("force of 600 Pa over 3 cm2 ('a few'), N (report: under 0.2)", 600 * 3e-4, "0.2", tol=0.03)
check("friction mu 0.016 at 23.3 kPa, kPa", 0.016 * 23.3, "0.4")
check("friction mu 0.042 at 23.3 kPa, kPa", 0.042 * 23.3, "1.0")
check("over 1 cm2, N (report: under 0.1)", 0.042 * 23.3e3 * 1e-4, "0.1")
check("mu 0.04 at 23.3 kPa, kPa (report: under 1)", 0.04 * 23.3, "1", tol=0.1)

print("-- section 4.1: squeeze film, hdot 1 mm/s")


def F(R, h, eta, hdot=1e-3):
    return 3 * math.pi * eta * R ** 4 * hdot / (2 * h ** 3)


amb = lambda R: 1.0e5 * math.pi * R ** 2  # noqa: E731
check("R 10 mm, h 10 um, eta 0.01: N", F(0.01, 10e-6, 0.01), "471")
check("R 10 mm, h 30 um, eta 0.01: N", F(0.01, 30e-6, 0.01), "17.45", tol=0.005)  # printed 18 until R25b
check("R 10 mm, h 30 um, eta 1: N", F(0.01, 30e-6, 1.0), "1750", tol=5)
check("R 5 mm, h 30 um, eta 0.01: N", F(0.005, 30e-6, 0.01), "1.1")
check("R 10 mm, h 100 um, eta 0.01: N", F(0.01, 100e-6, 0.01), "0.47")
check("ambient (100 kPa) x area, R 10 mm, N", amb(0.01), "31", tol=0.5)
check("ambient x area, R 5 mm, N", amb(0.005), "7.9")
summary()
