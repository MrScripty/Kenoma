"""R49a: the relaxed muscle's stiffness across its fibres, mapped like for like
onto the MULTIS probe (report: docs/plans/accurate-arm-baseline/reports/
r49a-relaxed-muscle-transverse.md).

Standard library only. Run with `python3 -I tools/research/r49a/r49a_mapping.py`.
Every input is typed in here from the sources the report cites; nothing is
downloaded or read from disk.

Sections:
  A. The solver's matrix law (crates/biomech/src/tissue/prony.rs): which
     modulus a shear in each plane, and a probe pressed across the fibres,
     engage (finite differences of the law's energy).
  B. Shear-wave speeds -> shear moduli (mu = rho c^2) for the transverse and
     along-fibre readings in the arm.
  C. Rate: the probe's ~1 s ramp against shear-wave elastography's few
     hundred hertz, with R14c's Prony series and its power-law bracket.
  D. Like-for-like predictions per MULTIS site against ST4's fit.
"""

import math

# ---------------------------------------------------------------------------
# A. The matrix law, psi_hat per unit modulus (prony.rs, MatrixShape):
#    psi = (r/2)(I1b - 3) + (1 - r)[ 1/2 (I5b/I4b - I4b) + 3/8 (I4b - 1)^2 ]
# ---------------------------------------------------------------------------


def matmul(a, b):
    return [[sum(a[i][k] * b[k][j] for k in range(3)) for j in range(3)] for i in range(3)]


def transpose(a):
    return [[a[j][i] for j in range(3)] for i in range(3)]


def det(a):
    return (a[0][0] * (a[1][1] * a[2][2] - a[1][2] * a[2][1])
            - a[0][1] * (a[1][0] * a[2][2] - a[1][2] * a[2][0])
            + a[0][2] * (a[1][0] * a[2][1] - a[1][1] * a[2][0]))


def psi(f, r, fibre):
    j = det(f)
    c = matmul(transpose(f), f)
    i1 = c[0][0] + c[1][1] + c[2][2]
    ca = [sum(c[i][k] * fibre[k] for k in range(3)) for i in range(3)]
    i4 = sum(fibre[i] * ca[i] for i in range(3))
    i5 = sum(ca[i] * ca[i] for i in range(3))
    s = j ** (-2.0 / 3.0)
    i1b, i4b = s * i1, s * i4
    i5b = s * s * i5
    return 0.5 * r * (i1b - 3.0) + (1.0 - r) * (0.5 * (i5b / i4b - i4b) + 0.375 * (i4b - 1.0) ** 2)


def shear_modulus(r, fibre, plane, h=1e-4):
    """Small-strain modulus of simple shear: displacement along plane[0]
    varying with plane[1]. W = mu gamma^2 / 2."""
    f = [[1.0 if i == j else 0.0 for j in range(3)] for i in range(3)]
    f[plane[0]][plane[1]] = h
    return 2.0 * psi(f, r, fibre) / (h * h)


def plane_strain_compression(r, fibre, squeeze, stretch, h=1e-4):
    """Isochoric plane-strain compression: shortening along `squeeze`,
    lengthening along `stretch`, the third axis held. W = 2 mu e^2 for
    logarithmic strain e (neo-Hookean), so the modulus is W / (2 e^2)."""
    f = [[1.0 if i == j else 0.0 for j in range(3)] for i in range(3)]
    f[squeeze][squeeze] = math.exp(-h)
    f[stretch][stretch] = math.exp(h)
    return psi(f, r, fibre) / (2.0 * h * h)


def large_transverse_compression(r, fibre, strain):
    """Energy at a finite plane-strain compression across the fibres, the
    fibre axis held: does the anisotropic part ever contribute?"""
    f = [[1.0 if i == j else 0.0 for j in range(3)] for i in range(3)]
    f[2][2] = 1.0 - strain
    f[0][0] = 1.0 / (1.0 - strain)
    return psi(f, r, fibre), 0.5 * r * (f[0][0] ** 2 + f[2][2] ** 2 - 2.0)


# ---------------------------------------------------------------------------
# B. Shear-wave speeds (m/s) -> shear modulus (kPa)
# ---------------------------------------------------------------------------

RHO_SCANNER = 1000.0  # the convention of the scanners' own mu = rho c^2
RHO_MUSCLE = 1060.0   # the model's muscle density (tissue_mass.rs)


def mu_kpa(c, rho=RHO_SCANNER):
    return rho * c * c / 1000.0


# vuorenmaa2022 Tables 1-2: biceps brachii, supine, arm fully extended, palms
# up; 24 volunteers (18 F, 6 M; 27-55 y); two operators x two scanners
# (GE LOGIQ S8 9L-D; Canon Aplio i800 PLT-1005BT); 2D SWE.
VUORENMAA_BICEPS = {
    # (operator, scanner): (transverse, longitudinal) mean speeds
    (1, "GE"): (1.49, 3.60),
    (2, "GE"): (1.58, 3.63),
    (1, "Canon"): (2.29, 3.96),
    (2, "Canon"): (2.33, 3.86),
}
VUORENMAA_TA = {
    (1, "GE"): (1.45, 3.00),
    (2, "GE"): (1.37, 2.99),
    (1, "Canon"): (2.35, 3.26),
    (2, "Canon"): (2.46, 3.25),
}

# gennisson2010 Table 2: volunteer no. 1, at rest, elbow passively opened
# from 90 to 165 deg; group velocity (m/s), ROI 1 biceps, ROI 2 brachialis.
GENNISSON_ANGLES = [90, 115, 140, 165]
GENNISSON_ALONG = {"biceps": [2.73, 2.75, 3.93, 5.68], "brachialis": [3.11, 2.67, 4.09, 5.56]}
GENNISSON_ACROSS = {"biceps": [2.27, 2.15, 1.89, 2.48], "brachialis": [1.23, 1.15, 1.02, 1.78]}
# gennisson2010 Table 1 (volunteer no. 1, elbow 90, Voigt fit): brachialis at
# rest 5.86 along, 1.58 across (kPa).

# knight2021 Table II: vastus lateralis, one woman (53 y), relaxed, lying on
# her side; four acquisitions; rotational 3-D SWEI, 100-400 Hz.
KNIGHT_VL = {"mu_L": 5.77, "mu_L_sd": 1.00, "mu_T": 1.93, "mu_T_sd": 0.41,
             "ratio": 0.345, "ratio_sd": 0.111}

# ---------------------------------------------------------------------------
# C. Rate
# ---------------------------------------------------------------------------

# R14c's seven-branch series (tissue_viscoelastic.rs MATRIX_SERIES), Pa,
# anchored at mu(300 Hz) = 5.23 kPa (eby2015), G_inf 448 Pa.
G_INF = 448.0
SERIES = [(1e-4, 4178.0), (1e-3, 2021.0), (1e-2, 1325.0), (0.1, 828.0),
          (1.0, 522.0), (10.0, 348.0), (100.0, 105.0)]
MU_REF = 5230.0


def ramp_secant(t_ramp):
    """Secant shear modulus at the end of a constant-rate ramp of length
    t_ramp: (1/T) int_0^T G(u) du."""
    g = G_INF
    for tau, gi in SERIES:
        g += gi * tau / t_ramp * (1.0 - math.exp(-t_ramp / tau))
    return g


def storage(freq):
    w = 2.0 * math.pi * freq
    g = G_INF
    for tau, gi in SERIES:
        x = w * tau
        g += gi * x * x / (1.0 + x * x)
    return g


def power_law_ratio(alpha, f_ref, t_ramp):
    """Ramp secant over G'(f_ref) for a power-law (constant-loss) solid,
    G(t) ~ t^-alpha: G_ramp(T) = G(T)/(1 - alpha); G'(w) = G(1/w)
    Gamma(1 - alpha) cos(pi alpha / 2)."""
    w = 2.0 * math.pi * f_ref
    return (w * t_ramp) ** (-alpha) / (math.gamma(2.0 - alpha) * math.cos(math.pi * alpha / 2.0))


# ---------------------------------------------------------------------------
# D. Sites
# ---------------------------------------------------------------------------

# MULTIS ramp to peak (s), medians (R25b section 2 table).
RAMP = {"UA_A": 1.02, "UA_P": 1.12, "LA_A": 1.03, "LA_P": 1.05}
# ST4 section 2.4: the isotropic muscle shear modulus (kPa) the probe block
# needs (all 95 subjects; odd -> even; even -> odd), and the current
# (R25b's linear fit, FITTED_MUSCLE_SHEAR in soft_tissue_probe.rs).
ST4_NEEDED = {"UA_A": (0.77, 0.69, 2.42), "UA_P": (1.39, 1.39, 2.87),
              "LA_A": (2.52, 2.43, 2.27), "LA_P": (2.17, 2.17, 6.02)}
PROBE_NOW = {"UA_A": 2.923, "UA_P": 2.950, "LA_A": 3.658, "LA_P": 5.532}

# Muscles under each central probe (judged from the anatomy at mid-segment)
# with the model's along-fibre modulus (kPa; 5.23 eby2015 for all, R38a's
# per-muscle proposals in brackets) and the model's transverse ratio r
# (tissue-spec.toml: brachialis 0.2696 measured, biceps 0.6914 derived,
# every other muscle 0.2696 derived).
SITE_MUSCLES = {
    "UA_A": [("biceps", 5.23, 0.6914), ("brachialis", 5.23, 0.2696)],
    "UA_P": [("triceps", 5.23, 0.2696)],
    "LA_A": [("forearm flexors", 5.23, 0.2696)],
    "LA_P": [("forearm extensors", 5.23, 0.2696)],
}


def main():
    print("A. The solver's matrix law at small strain (per unit along-fibre modulus)")
    fibre = [0.0, 1.0, 0.0]  # the limb's axis, y
    for r in (0.2696, 0.6914, 1.0):
        xz = shear_modulus(r, fibre, (0, 2))
        xy = shear_modulus(r, fibre, (0, 1))
        zy = shear_modulus(r, fibre, (2, 1))
        pc_t = plane_strain_compression(r, fibre, 2, 0)
        pc_l = plane_strain_compression(r, fibre, 2, 1)
        print(f"  r {r:.4f}: shear normal to the fibres (x-z) {xz:.4f}; in planes containing them "
              f"(x-y) {xy:.4f}, (z-y) {zy:.4f}")
        print(f"            probe-like compression in z, flow across (x), fibres held: {pc_t:.4f}; "
              f"flow along the fibres (y): {pc_l:.4f}")
    for e in (0.1, 0.3):
        w, w_iso = large_transverse_compression(0.2696, fibre, e)
        print(f"  finite transverse compression {e:.0%}, r 0.2696: energy {w:.6f} against "
              f"(r/2)(I1-3) alone {w_iso:.6f}")

    print()
    print("B. Shear-wave speeds -> mu (kPa), rho 1000 (scanner convention); x1.06 for rho 1060")
    print("  vuorenmaa2022, biceps, supine, arm extended, palms up (18 F, 6 M; sexes not reported apart):")
    t_all, l_all = [], []
    for key, (ct, cl) in VUORENMAA_BICEPS.items():
        t_all.append(mu_kpa(ct))
        l_all.append(mu_kpa(cl))
        print(f"    operator {key[0]}, {key[1]:5s}: across {mu_kpa(ct):.2f}, along {mu_kpa(cl):.2f}, "
              f"ratio {mu_kpa(ct) / mu_kpa(cl):.3f}")
    ge = [mu_kpa(VUORENMAA_BICEPS[(o, 'GE')][0]) for o in (1, 2)]
    ca = [mu_kpa(VUORENMAA_BICEPS[(o, 'Canon')][0]) for o in (1, 2)]
    print(f"    across: GE {sum(ge) / 2:.2f}, Canon {sum(ca) / 2:.2f}, scanners equal "
          f"{(sum(ge) + sum(ca)) / 4:.2f} kPa; along {sum(l_all) / 4:.2f} kPa")
    print("  vuorenmaa2022, tibialis anterior (analogue):")
    for key, (ct, cl) in VUORENMAA_TA.items():
        print(f"    operator {key[0]}, {key[1]:5s}: across {mu_kpa(ct):.2f}, along {mu_kpa(cl):.2f}")
    print("  gennisson2010 Table 2 (volunteer 1, at rest, passive elbow extension):")
    for m in ("biceps", "brachialis"):
        row = ", ".join(f"{a} deg {mu_kpa(t):.2f} / {mu_kpa(l):.2f} (r {mu_kpa(t) / mu_kpa(l):.2f})"
                        for a, t, l in zip(GENNISSON_ANGLES, GENNISSON_ACROSS[m], GENNISSON_ALONG[m]))
        print(f"    {m}: across / along {row}")
    print(f"  knight2021 VL (1 F): mu_T {KNIGHT_VL['mu_T']} +/- {KNIGHT_VL['mu_T_sd']}, "
          f"mu_L {KNIGHT_VL['mu_L']} +/- {KNIGHT_VL['mu_L_sd']}, r {KNIGHT_VL['ratio']} +/- {KNIGHT_VL['ratio_sd']}")

    print()
    print("C. Rate: the probe's ramp against SWE's band")
    print(f"  series: G'(300 Hz) {storage(300.0):.0f} Pa (anchor 5230), G'(1 Hz) {storage(1.0):.0f}, "
          f"G0 {G_INF + sum(g for _, g in SERIES):.0f}, G_inf {G_INF:.0f}")
    for site, t in RAMP.items():
        g = ramp_secant(t)
        print(f"  {site}: ramp {t:.2f} s, secant {g:.0f} Pa = {g / MU_REF:.3f} of mu(300 Hz)")
    print("  power-law bracket, ramp 1.04 s (R14c alpha 0.13-0.27, f_ref 150-500 Hz):")
    for alpha in (0.13, 0.20, 0.27):
        cells = ", ".join(f"{f} Hz {power_law_ratio(alpha, f, 1.04):.3f}" for f in (150, 300, 500))
        print(f"    alpha {alpha:.2f}: {cells}")

    print()
    print("D. Like for like: the model's own constants at the probe's rate, against ST4's need")
    rate = {s: ramp_secant(t) / MU_REF for s, t in RAMP.items()}
    lo = power_law_ratio(0.27, 500, 1.04)
    hi = power_law_ratio(0.13, 150, 1.04)
    for site, muscles in SITE_MUSCLES.items():
        parts = []
        for name, mu_l, r in muscles:
            mt = mu_l * r
            parts.append(f"{name} mu_T(SWE) {mt:.2f} -> {mt * rate[site]:.2f} "
                         f"[{mt * lo:.2f}-{mt * hi:.2f}]")
        need = ST4_NEEDED[site]
        print(f"  {site}: " + "; ".join(parts))
        print(f"        needed {need[0]:.2f} (halves {need[1]:.2f} / {need[2]:.2f}); probe now "
              f"{PROBE_NOW[site]:.2f}; isotropic 5.23 at the ramp {5.23 * rate[site]:.2f}")
    # Measured transverse values at the trials' posture, at the probe's rate.
    print("  measured mu_T at the straight arm, carried to the ramp (x series ratio; bracket):")
    meas = {
        "biceps, vuorenmaa2022 GE": sum(ge) / 2,
        "biceps, vuorenmaa2022 Canon": sum(ca) / 2,
        "biceps, gennisson2010 165 deg": mu_kpa(GENNISSON_ACROSS["biceps"][3]),
        "brachialis, gennisson2010 165 deg": mu_kpa(GENNISSON_ACROSS["brachialis"][3]),
        "VL, knight2021 (analogue)": KNIGHT_VL["mu_T"],
    }
    for k, v in meas.items():
        print(f"    {k}: {v:.2f} -> {v * rate['UA_A']:.2f} [{v * lo:.2f}-{v * hi:.2f}] kPa")


if __name__ == "__main__":
    main()
