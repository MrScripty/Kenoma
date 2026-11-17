"""R14g2 sections 1.2 and 2.3: hoop strain of a fascia sleeve under compartment pressure, by fibre layout.

Cleaned from the round's scratch `prestrain.py` (same law and numbers).

Assumptions (report r14g2-fascia-fibres-prestress.md, section 2.3):
- Laplace's law T = p r, with r = 40 mm and sheet thickness t = 0.7 mm; hoop stress = T / t.
- The sleeve is held at its ends: axial strain 0. Small-strain matrix modulus for hoop stretch with
  the axial direction held, incompressible: 4 mu, mu = 2 C1, C1 = 0.30 MPa (R14g law).
- Fibre law of R14g: exponential toe C3 (exp(C4 e) - 1) up to e* = 0.025 (lambda* = 1.025), then
  linear with C5 = 80 MPa; C3 is set so the slope is continuous at e*; C4 = 50, 100 or 200.
- Layouts: two families at +-37 deg, weight 0.5 each (a fibre at angle theta to the axis sees the
  strain e sin^2 theta and adds sin^2 theta times its stress to the hoop direction, summed over the
  pair); one circumferential family of weight 0.5 or 0.2; R14g's linear 8 MPa across-fibre modulus.
- The hoop strain is found by bisection on [0, 0.5].

The second table is cot^4(theta), the along/across stiffness ratio of a +-theta pair, fibres only,
small strain (section 1.2).

Command:  python3 -I tools/research/r14/r14g_prestrain.py
Expected: the table of section 2.3 (each cell's range is C4 = 50 to 200), e.g. 8 mmHg:
T 0.0427 N/mm, +-37 deg 1.07-2.36 %, hoop 0.5 0.40-1.49 %, hoop 0.2 0.76-1.78 %, linear 0.76 %;
100 mmHg: 8.32-10.41, 2.81-3.69, 5.07-5.88, 9.52 %; and cot^4 9.0, 4.16, 3.1, 2.33, 2.02, 1.0.
It also prints the ratio of the +-37 deg strain to the hoop-0.5 strain at the same C4 (summary
item 2 of the report).
"""
import math

MMHG = 133.322e-6  # N/mm2 per mmHg
T_SHEET, RADIUS = 0.7, 40.0  # mm
C1 = 0.30
MU = 2 * C1  # MPa
C5, E_STAR = 80.0, 0.025


def fibre(e, c4):
    """Fibre stress (MPa) at strain e: exponential toe, then linear."""
    c3 = C5 / (c4 * math.exp(c4 * E_STAR))
    if e <= 0:
        return 0.0
    if e <= E_STAR:
        return c3 * (math.exp(c4 * e) - 1)
    return c3 * (math.exp(c4 * E_STAR) - 1) + C5 * (e - E_STAR)


def hoop_stress(eh, layout, c4):
    m = 4 * MU * eh
    if layout == "pm37":
        s2 = math.sin(math.radians(37)) ** 2
        return m + s2 * fibre(eh * s2, c4)  # two families, weight 0.5 each
    if layout == "hoop50":
        return m + 0.5 * fibre(eh, c4)
    if layout == "hoop20":
        return m + 0.2 * fibre(eh, c4)
    if layout == "linear_across8":
        return 8.0 * eh
    raise ValueError(layout)


def hoop_strain(sig, layout, c4):
    lo, hi = 0.0, 0.5
    for _ in range(100):
        mid = (lo + hi) / 2
        if hoop_stress(mid, layout, c4) < sig:
            lo = mid
        else:
            hi = mid
    return lo


def main():
    print("p mmHg, T N/mm, hoop stress MPa, then hoop strain % per layout/C4")
    for p in [6, 8, 12, 15, 30, 40, 100]:
        T = p * MMHG * RADIUS
        sig = T / T_SHEET
        row = [p, round(T, 4), round(sig, 4)]
        ratio = []
        for layout in ["pm37", "hoop50", "hoop20", "linear_across8"]:
            for c4 in ([50, 100, 200] if layout != "linear_across8" else [0]):
                row.append(f"{layout}/{c4}:{100 * hoop_strain(sig, layout, c4):.2f}")
        for c4 in (50, 100, 200):
            ratio.append(hoop_strain(sig, "pm37", c4) / hoop_strain(sig, "hoop50", c4))
        print(*row)
        print("   +-37/hoop50 at the same C4 (50, 100, 200):", " ".join(f"{r:.2f}" for r in ratio))
    print("theta deg, along/across = cot^4 theta")
    for th in [30, 35, 37, 39, 40, 45]:
        print(th, round(1 / math.tan(math.radians(th)) ** 4, 2))


if __name__ == "__main__":
    main()
