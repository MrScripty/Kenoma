"""R39a: every number the report computes, against its printed value. Exit 1 on a mismatch.

Run (standard library only): python3 -I tools/research/r39a/r39a_checks.py

Inputs are printed values typed in below with their source id and table:
- elouneg2025, Tables 1, 4 and Fig. 6 (volar forearm anisotropy axis per subject, 30 volunteers);
- storchle2018, Table 5 (subcutaneous fat over the upper arm and forearm, 10 young men);
- hendriks2003, hendriks2004 (abstracts: extended Mooney C10 of the dermis);
- diridollou2000, flynn2011 (abstracts: in vivo pre-stress and tension);
- lakhani2021 (full: direction of the largest modulus);
- R25a / R14h skin-law defaults (mu 40 kPa, k1 0.13 MPa, k2 5, kappa 0.14).
"""
import math
import statistics as st
import sys

FAIL = []


def check(label, computed, printed, tol):
    ok = abs(computed - printed) <= tol
    print(f"{'ok ' if ok else 'BAD'} {label}: computed {computed:.4g}, printed {printed:.4g} (tol {tol})")
    if not ok:
        FAIL.append(label)


# ---------------------------------------------------------------- A. fibre direction
def section_a_direction():
    print("\n== A. Volar forearm stiff-axis direction (degrees from the forearm's long axis)")
    # elouneg2025 Fig. 6: means over 30 daily series for the five intra-subject volunteers.
    sw = {"Sw1": 21.0, "Sw2": 13.57, "Sw3": 29.42, "Sw4": 22.17, "Sw5": 54.56}
    # elouneg2025 Table 4: the three daily means of the other 25 volunteers (Table 1 numbering).
    t4 = {1: (25.8, 16.3, 15.8), 2: (22.5, 26, 20.9), 3: (9.1, 10.9, 29.7), 4: (31.3, 15.4, 27.1),
          5: (19.8, 9.9, 19.4), 6: (27.3, 26.2, 34.7), 7: (11.9, -0.8, 0), 8: (27.5, 22.9, 22.4),
          9: (18.2, -0.4, 7), 10: (17.2, 20.1, 13.6), 11: (17.3, 23.9, 15.2), 14: (33.1, 39.5, 35.5),
          15: (16.6, 18, 13.4), 16: (24.5, 16.3, 33.5), 17: (20.9, 12.7, 30.2), 18: (13.7, 17.3, 19.6),
          19: (-4.4, 15.6, 13.8), 20: (22.6, 58.7, 36.1), 21: (54.4, 43.5, 8.9), 22: (27.9, 38.4, 41),
          23: (38.7, 14.3, 33.4), 25: (38.8, 43.6, 31.5), 27: (27.1, 36.2, 33.8), 28: (43.1, 39.1, 17.8),
          29: (60.1, 26.1, 32.5)}
    # Table 1: volunteers 1-23 women, 24-30 men; Sw1 = 12, Sw2 = 13 (women), Sw3 = 24, Sw4 = 26, Sw5 = 30 (men).
    men_ids = (25, 27, 28, 29)
    women = [st.mean(v) for k, v in t4.items() if k not in men_ids] + [sw["Sw1"], sw["Sw2"]]
    men = [st.mean(t4[k]) for k in men_ids] + [sw["Sw3"], sw["Sw4"], sw["Sw5"]]
    check("A1 women n", len(women), 23, 0)
    check("A1 women mean (deg)", st.mean(women), 21.7, 0.05)
    check("A1 women SD (deg)", st.stdev(women), 9.4, 0.05)
    check("A1 men n", len(men), 7, 0)
    check("A1 men mean (deg)", st.mean(men), 35.6, 0.05)
    check("A1 men SD (deg)", st.stdev(men), 10.1, 0.05)
    check("A1 all mean (deg)", st.mean(women + men), 24.9, 0.05)
    check("A1 all SD (deg)", st.stdev(women + men), 11.1, 0.05)
    lak = 180 - 110.3  # lakhani2021: 110.3 +/- 10.4 deg from the axis pointing to the elbow
    check("A2 lakhani2021 from the axis (deg)", lak, 69.7, 0.05)
    check("A3 men in full texts, n-weighted (lakhani2021 12, elouneg2025 7)", (12 * lak + 7 * st.mean(men)) / 19, 57.1, 0.05)
    # elouneg2025 Table 1: epidermis + dermis thickness (um), 22/33 MHz ultrasound, volar left forearm.
    the = [203, 219, 203, 203, 201, 203, 188, 203, 220, 250, 188, 180, 109, 156, 141, 172, 125, 172, 250, 250,
           188, 344, 172, 188, 188, 203, 219, 156, 188, 203]
    thd = [703, 734, 781, 797, 890, 891, 906, 891, 875, 859, 938, 953, 1031, 984, 1000, 984, 1032, 1000, 938,
           938, 1031, 891, 1094, 1094, 1094, 1109, 1109, 1219, 1219, 1266]
    tot = [a + b for a, b in zip(the, thd)]
    check("A4 skin, women mean (mm)", st.mean(tot[:23]) / 1000, 1.117, 0.0005)
    check("A4 skin, women SD (mm)", st.stdev(tot[:23]) / 1000, 0.088, 0.0005)
    check("A4 skin, men mean (mm)", st.mean(tot[23:]) / 1000, 1.351, 0.0005)
    check("A4 skin, men SD (mm)", st.stdev(tot[23:]) / 1000, 0.070, 0.0005)


# ---------------------------------------------------------------- B. skin law
def sig_fibre(l, k1, k2):
    e = l * l - 1
    return 2 * k1 * l * l * e * math.exp(k2 * e * e)


def dsig(l, k1, k2, h=1e-6):
    return (sig_fibre(l + h, k1, k2) - sig_fibre(l - h, k1, k2)) / (2 * h)


def psi(l, th, mu, k1, k2, kap):
    """Membrane strip: stretch l along a direction at th to the fibre, lateral in-plane stretch 1, thickness free."""
    i1 = l * l + 1 + 1 / (l * l)
    i4 = l * l * math.cos(th) ** 2 + math.sin(th) ** 2
    es = kap * (i1 - 3) + (1 - 3 * kap) * (i4 - 1)
    f = k1 / (2 * k2) * (math.exp(k2 * es * es) - 1) if es > 0 else 0.0
    return mu / 2 * (i1 - 3) + f


def cauchy(l, th, *p, h=1e-6):
    return l * (psi(l + h, th, *p) - psi(l - h, th, *p)) / (2 * h)


def tang(l, th, *p, h=1e-5):
    return (cauchy(l + h, th, *p) - cauchy(l - h, th, *p)) / (2 * h)


def solve_k2(k1, target=76.0, lam=1.3):
    lo, hi = 0.1, 60.0
    for _ in range(200):
        m = (lo + hi) / 2
        if dsig(lam, k1, m) < target:
            lo = m
        else:
            hi = m
    return (lo + hi) / 2


def section_b_skin():
    print("\n== B. Skin law: re-derived constants and their consequences (MPa unless stated)")
    check("B1 R14h fibre tangent at 1.3 (k1 0.13, k2 5)", dsig(1.3, 0.13, 5), 76, 0.5)
    check("B1 R14h fibre tangent at 1.4", dsig(1.4, 0.13, 5), 1532, 1)
    e2 = 0.130  # khatyr2004 E2 (lead); diridollou2000 129 kPa (lead)
    check("B2 matrix mu from diridollou2000 E 129 kPa (kPa)", 129 / 3, 43.0, 0.05)
    for ratio, k1p, k2p in ((1.93, 30.2, 7.40), (5.05, 131.6, 4.98)):
        k1 = (ratio - 1) * e2 / 4
        check(f"B3 k1 for small-strain ratio {ratio} (kPa)", k1 * 1000, k1p, 0.05)
        check(f"B3 k2 for 76 MPa at 1.3, ratio {ratio}", solve_k2(k1), k2p, 0.005)
    dflt = (0.040, 0.130, 5.0, 0.14)
    alt = (0.043, 0.030, 7.4, 0.14)
    for name, p, rows in (
        ("R25a default", dflt, ((1.0001, 0.335, 0.160), (1.155, 0.845, 0.149), (1.188, 1.158, 0.149))),
        ("OCE-ratio set", alt, ((1.0001, 0.212, 0.172), (1.155, 0.355, 0.156), (1.188, 0.470, 0.155))),
    ):
        for lam, a, b in rows:
            check(f"B4 {name} strip tangent along fibres at {lam:.3f}", tang(lam, 0, *p), a, 0.0005)
            check(f"B4 {name} strip tangent across at {lam:.3f}", tang(lam, math.pi / 2, *p), b, 0.0005)
    check("B5 hendriks2003 dermis mu = 2 C10 (kPa)", 2 * 9.4, 18.8, 0.01)
    check("B5 hendriks2004 6 mm aperture mu = 2 C10 (kPa)", 2 * 29.6, 59.2, 0.01)
    check("B6 diridollou2000 13.5 kPa x 1.30 mm (N/m)", 13.5 * 1.30, 17.55, 0.005)
    check("B6 diridollou2000 13.5 kPa x 1.41 mm (N/m)", 13.5 * 1.41, 19.04, 0.005)
    check("B6 flynn2011 mean of three site maxima (N/m)", st.mean([6.2, 11.4, 5.6]), 7.73, 0.005)
    print("   hoop tension and pressure from the skin when mid-arm girth rises 6.6 % (T-A5's mean)")
    c, h = 27.33, 1.41e-3
    r = c / (2 * math.pi) / 100
    for name, p, th, l0, pmm in (("default, hoop along fibres", dflt, 0, 1.05, 8.6),
                                 ("default, hoop along fibres", dflt, 0, 1.08, 10.9),
                                 ("default, hoop across fibres", dflt, math.pi / 2, 1.05, 2.5),
                                 ("OCE-ratio set, hoop along fibres", alt, 0, 1.05, 4.2)):
        dt = (cauchy(l0 * 1.066, th, *p) - cauchy(l0, th, *p)) * 1e6 * h
        check(f"B7 {name}, pre-stretch {l0} (mmHg)", dt / r / 133.322, pmm, 0.05)


# ---------------------------------------------------------------- C. fat thickness
def section_c_fat():
    print("\n== C. Subcutaneous fat, storchle2018 Table 5 (216 random sites, no compression; mm)")
    ua_i = [0.97, 2.19, 2.02, 2.74, 3.29, 2.65, 3.49, 2.90, 4.19, 5.53]
    fa_i = [0.52, 0.58, 1.37, 0.63, 0.99, 1.30, 1.61, 0.73, 2.41, 1.37]
    ua_e = [0.81, 0.96, 1.86, 2.29, 2.42, 2.13, 3.05, 2.98, 3.50, 3.77]
    fa_e = [0.50, 0.47, 1.21, 0.55, 0.86, 1.11, 1.43, 0.57, 1.98, 1.19]
    for lab, v, m, s in (("upper arm, fibrous included", ua_i, 3.00, 1.25), ("forearm, included", fa_i, 1.15, 0.59),
                         ("upper arm, excluded", ua_e, 2.38, 0.99), ("forearm, excluded", fa_e, 0.99, 0.49)):
        check(f"C1 {lab} mean", st.mean(v), m, 0.005)
        check(f"C1 {lab} SD", st.stdev(v), s, 0.005)
    check("C2 MULTIS young lean men upper arm 5.46 over stoerchle 3.00", 5.46 / 3.00, 1.82, 0.005)
    check("C2 MULTIS forearm 2.59 over stoerchle 1.15", 2.59 / 1.15, 2.25, 0.005)


def section_d_pads():
    print("\n== D. Fat-pad analogue: Hoffa's pad by shear-wave speed (komatsu2026, 34 young adults, knee 0 deg)")
    c0 = [2.04, 2.06, 2.13, 2.11]  # m/s: subpatellar, central, lateral, medial
    rho = 1000.0  # kg/m3, the scanners' convention (judged; adipose is about 920)
    check("D1 mean speed at 0 deg (m/s)", st.mean(c0), 2.085, 0.0005)
    mu = rho * st.mean(c0) ** 2 / 1000
    check("D1 mu = rho c^2 (kPa)", mu, 4.35, 0.005)
    check("D1 with rho 920 (kPa)", 920 * st.mean(c0) ** 2 / 1000, 4.00, 0.005)
    check("D2 corrected for SWE's 64 % underestimate (chatzistergos2018, heel pad): mu / 0.36 (kPa)", mu / 0.36, 12.1, 0.05)
    check("D3 katayama2021 rest 7.0 kPa read as Young's modulus: mu = E/3 (kPa)", 7.0 / 3, 2.33, 0.005)
    check("D4 arm fat 6.68 kPa over the Hoffa SWE mu", 6.68 / mu, 1.54, 0.005)


def main():
    section_a_direction()
    section_b_skin()
    section_c_fat()
    section_d_pads()
    if FAIL:
        print(f"\n{len(FAIL)} mismatches")
        sys.exit(1)
    print("\nall values agree")


if __name__ == "__main__":
    main()
