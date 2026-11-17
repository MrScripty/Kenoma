"""R14b (r14b-transverse-deformation.md): the report's arithmetic, recomputed.

- Summary 2 and section 1: out-of-plane stretch implied by zhong2008's in-plane Lagrangian strains
  (E1 -0.23, E2 +0.34), isochoric; the engineering-strain reading.
- Summary 4 and section 6.1: the planar bound sin a' = r sin a / (1 - s) for brachialis 9.0 -> 24.7 deg
  (herbert1995), the two tables, the model's 9.5 -> 11.1 deg, and rank 2's 12-18 deg.
- Section 1: akagi2011's group thickness, width and CSA changes from the printed (read-by-eye) values.
- Section 3: a 5 kPa matrix against the model's 5.08e5 Pa fibre stress.
- Section 4: azizi2017's percentages.
- Section 6.2: bending stiffness E h^3/12 of the model's tendon slab against a real aponeurosis.
The OpenArm load-change pooling is r14b_openarm_load.py.

Command:  python3 -I tools/research/r14/r14b_arithmetic.py
Expected: every line "ok"; exit 0.
"""
import math
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from arith import check, note, summary  # noqa: E402

print("-- zhong2008: implied out-of-plane stretch")
l1, l2 = math.sqrt(1 + 2 * -0.23), math.sqrt(1 + 2 * 0.34)
check("lambda1", l1, "0.735")
check("lambda2", l2, "1.296")
l3 = 1 / (l1 * l2)
check("lambda3, isochoric", l3, "1.050")
check("engineering-strain reading 1/(0.77 x 1.34)", 1 / (0.77 * 1.34), "0.97")
check("thickening over widening (l2 - 1)/(l3 - 1)", (l2 - 1) / (l3 - 1), "6", tol=0.5)

print("-- the planar bound, 9.0 -> 24.7 deg")
need = math.sin(math.radians(24.7)) / math.sin(math.radians(9.0))
check("(t'/t)/(1 - s) needed", need, "2.67")
for s, p in [(0.1, "2.40"), (0.2, "2.14"), (0.3, "1.87"), (0.4, "1.60"), (0.5, "1.34")]:
    check(f"r needed at s {s}", need * (1 - s), p)


def angle(r, s):
    return math.degrees(math.asin(r * math.sin(math.radians(9.0)) / (1 - s)))


for r, p2, p3 in [(1.10, "12.4", "14.2"), (1.35, "15.3", "17.6"), (1.39, "15.8", "18.1")]:
    check(f"angle at r {r}, s 0.2", angle(r, 0.2), p2)
    check(f"angle at r {r}, s 0.3", angle(r, 0.3), p3)
check("shortening needed at r 1.35, %", 100 * (1 - 1.35 / need), "50", tol=1.5)
check("local thickening needed, s 0.3", need * 0.7, "1.9", tol=0.06)
check("local thickening needed, s 0.2", need * 0.8, "2.1", tol=0.06)
s_model = 1 - math.sin(math.radians(9.5)) / math.sin(math.radians(11.1))
check("model's implied shortening at constant thickness (9.5 -> 11.1 deg)", s_model, "0.14")

print("-- akagi2011 group outline, rest -> 30 % MVC (values read by eye)")
th0 = [3.00, 3.00, 3.15, 3.28, 3.38, 3.45]
th1 = [4.03, 4.22, 4.40, 4.63, 4.73, 4.77]
w0 = [7.00, 7.15, 7.10, 6.95, 6.82, 6.62]
w1 = [6.37, 6.33, 6.07, 5.80, 5.52, 5.25]
c0 = [18.7, 19.2, 19.8, 20.4, 20.8, 20.9]
c1 = [20.0, 20.9, 21.6, 21.9, 21.7, 20.8]
dt = [100 * (b / a - 1) for a, b in zip(th0, th1)]
dw = [100 * (b / a - 1) for a, b in zip(w0, w1)]
dc = [100 * (b / a - 1) for a, b in zip(c0, c1)]
check("thickness change, min, %", min(dt), "34")
check("thickness change, max, %", max(dt), "41")
check("width change, smallest fall, %", max(dw), "-9")
check("width change, largest fall, %", min(dw), "-21")
check("CSA change, max, %", max(dc), "7")
check("CSA change, min, %", min(dc), "0", tol=0.6)
note(f"summary item 1 prints thickness +35-39 % and width -9-21 % 'at 0-5 cm'; per site: "
     + ", ".join(f"{x:+.0f}" for x in dt))

print("-- section 3: matrix against fibre stress")
check("5 kPa / 5.08e5 Pa, %", 100 * 5e3 / 5.08e5, "1")
check("stiffening needed to matter", 5.08e5 / 5e3, "100", tol=5)

print("-- section 4: azizi2017")
check("shortening 6.88 -> 4.29 mm, %", 100 * (4.29 / 6.88 - 1), "-38", tol=0.5)
check("work 3.01 -> 1.38 mJ, %", 100 * (1.38 / 3.01 - 1), "-54")

print("-- section 6.2: bending stiffness per width, E h^3 / 12")
D = lambda E, h: E * h ** 3 / 12  # noqa: E731
d8, d16 = D(3 * 50e3, 0.008), D(3 * 50e3, 0.016)
across, along = D(1e6, 0.0005), D(200e6, 0.0005)
check("model slab across, 8 mm, N m", d8, "6.4e-3")
check("model slab across, 16 mm, N m", d16, "5.1e-2")
check("real aponeurosis across, N m", across, "1.0e-5")
check("real aponeurosis along, N m", along, "2.1e-3")
check("too stiff in transverse bending, low", d8 / across, "600", tol=20)
check("too stiff in transverse bending, high", d16 / across, "5000", tol=100)
check("along the fibres, (8/0.5)^2", (8 / 0.5) ** 2, "250", tol=10)
check("along the fibres, (16/0.5)^2", (16 / 0.5) ** 2, "1000", tol=30)
summary()
