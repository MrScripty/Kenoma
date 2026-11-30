"""ST2/ST3: the derived numbers of soft-tissue rounds ST2 and ST3 (standard library only).

    python3 -I tools/research/st3/st3_checks.py      # exit 1 on a mismatch

A. The skin's fibre direction on the arm: pooled over the studies whose posture matches the model's
   reference posture (the lead's decision on R39a: `lakhani2021`, `elouneg2025` by sex), the sexes
   weighted equally; the others printed as checks at their own posture.
B. The skin's resting tension at the judged pre-stretch with R39a's constants (strip and biaxial).
C. The fat pads' and the cubital fossa fat's volumes against R25b's nine donors.
"""
import math
import statistics as st
import sys

failures = 0


def check(label, computed, printed, tol):
    global failures
    ok = abs(computed - printed) <= tol
    failures += 0 if ok else 1
    print(f"  {'ok ' if ok else 'BAD'} {label}: {computed:.4f} (printed {printed})")


def section_a():
    print("== A. Skin fibre direction (degrees from the limb axis)")
    # lakhani2021: 12 men, 110.3 +/- 10.4 deg from the axis pointing to the elbow (R39a A2).
    lakhani_men = (12, 180 - 110.3)
    # elouneg2025 (R39a A1): 7 men 35.6, 23 women 21.7.
    elouneg_men = (7, 35.6)
    elouneg_women = (23, 21.7)
    men = (lakhani_men[0] * lakhani_men[1] + elouneg_men[0] * elouneg_men[1]) / (lakhani_men[0] + elouneg_men[0])
    check("men pooled, subjects alike within the sex (lakhani2021 12, elouneg2025 7)", men, 57.1, 0.05)
    women = elouneg_women[1]
    check("women (elouneg2025, 23)", women, 21.7, 0.0)
    both = 0.5 * (men + women)
    check("sexes weighted equally (the default)", both, 39.4, 0.05)
    print("   checks at their own posture (not pooled): kirby2022 near 90 deg in 2 of 5, about 30 or 60 in 3;"
          " khatyr2004 5.3 +/- 5.8 (abstract); gahagnon2012: reversed between bent and straight elbow (abstract)")


def psi(c11, c12, c22, n, mu, k1, k2, kap):
    d = c11 * c22 - c12 * c12
    i1 = c11 + c22 + 1 / d
    i4 = n[0] * n[0] * c11 + 2 * n[0] * n[1] * c12 + n[1] * n[1] * c22
    e = kap * i1 + (1 - 3 * kap) * i4 - 1
    f = k1 / (2 * k2) * (math.exp(k2 * e * e) - 1) if e > 0 else 0.0
    return mu / 2 * (i1 - 3) + f


def section_b():
    print("== B. Skin resting tension at the judged pre-stretch (R39a constants: mu 40 kPa, k1 30 kPa, k2 7.4, kappa 0.14)")
    mu, k1, k2, kap = 40e3, 30e3, 7.4, 0.14
    lf, lx = 1.05, 1.08
    h = 1e-7
    n = (1.0, 0.0)
    # Second Piola-Kirchhoff S = 2 dW/dC along and across the fibres, Cauchy = lambda^2 S (lambda_3 free).
    def dpsi(k):
        c = [lf * lf, 0.0, lx * lx]
        cp, cm = list(c), list(c)
        cp[k] += h
        cm[k] -= h
        return (psi(*cp, n, mu, k1, k2, kap) - psi(*cm, n, mu, k1, k2, kap)) / (2 * h)
    s_f, s_x = 2 * dpsi(0), 2 * dpsi(2)
    t0 = 1.41e-3 * lf * lx  # reference thickness for a built 1.41 mm (MULTIS upper arm, men)
    lam3 = 1 / (lf * lx)
    # Membrane force per present length: t0 * lambda3 * Cauchy, Cauchy = lambda^2 S.
    tf = t0 * lam3 * lf * lf * s_f
    tx = t0 * lam3 * lx * lx * s_x
    check("tension along the fibres, 1.41 mm built (N/m)", tf, 22.27, 0.01)
    check("tension across the fibres (N/m)", tx, 22.24, 0.01)
    print("   against the leads' 5-20 N/m (flynn2011 5.6-11.4; diridollou2000 17.6-19.0): above the range (reported, not tuned)")


def section_c():
    print("== C. Fat pads and cubital fossa fat (R25b M3, nine donors, 4 F / 5 M)")
    pads = {"004": 2.58, "005": 3.20, "006": 2.32, "007": 2.66, "008": 4.37, "009": 3.48, "010": 3.52, "011": 3.16, "012": 3.79}
    sex = {"004": "F", "005": "M", "006": "M", "007": "F", "008": "F", "009": "M", "010": "F", "011": "M", "012": "M"}
    check("pads, donors' mean (cm3)", st.mean(pads.values()), 3.23, 0.005)
    women = st.mean(v for k, v in pads.items() if sex[k] == "F")
    men = st.mean(v for k, v in pads.items() if sex[k] == "M")
    check("pads, women (cm3)", women, 3.2825, 0.0005)
    check("pads, men (cm3)", men, 3.19, 0.0005)
    check("pads, sexes weighted equally (cm3)", 0.5 * (women + men), 3.236, 0.001)
    fossa4 = {"004": 1.4, "005": 2.1, "006": 2.7, "007": 1.4, "008": 3.0, "009": 2.9, "010": 2.9, "011": 5.1, "012": 4.8}
    fossa12 = {"004": 2.0, "005": 3.2, "006": 4.0, "007": 2.4, "008": 3.9, "009": 3.9, "010": 4.4, "011": 6.5, "012": 6.1}
    for name, v in (("4 mm envelope", fossa4), ("12 mm envelope", fossa12)):
        w = st.mean(x for k, x in v.items() if sex[k] == "F")
        m = st.mean(x for k, x in v.items() if sex[k] == "M")
        print(f"   cubital fossa fat, {name}: mean {st.mean(v.values()):.2f} cm3; women {w:.2f}, men {m:.2f}; sexes equal {0.5 * (w + m):.2f}")
    check("cubital fossa fat, 4 mm, sexes equal (cm3)", 0.5 * (st.mean(x for k, x in fossa4.items() if sex[k] == "F")
                                                          + st.mean(x for k, x in fossa4.items() if sex[k] == "M")), 2.8475, 0.0005)
    check("cubital fossa fat, 12 mm, sexes equal (cm3)", 0.5 * (st.mean(x for k, x in fossa12.items() if sex[k] == "F")
                                                           + st.mean(x for k, x in fossa12.items() if sex[k] == "M")), 3.9575, 0.0005)


def main():
    section_a()
    section_b()
    section_c()
    print(f"{failures} mismatches")
    sys.exit(1 if failures else 0)


if __name__ == "__main__":
    main()
