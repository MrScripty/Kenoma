"""R53a: the forearm muscles' cross-fibre shear modulus against the model's r * mu_L.

Standard library only; run with `python3 -I tools/research/r53a/r53a_mapping.py`.
Every number in reports/r53a-forearm-cross-fibre-stiffness.md that is derived comes from here.

Labels: MEASURED (a source's number), DERIVED (arithmetic on measured numbers), JUDGED.
"""

# --- The model (tissue-spec.toml; R14c; ST5) -----------------------------------------------
MU_L = 5.23            # kPa, along-fibre shear modulus of the relaxed matrix (eby2015), measured
R_DEFAULT = 0.2696     # brachialis's ratio (gennisson2010, n = 1), carried to every forearm muscle
G300 = 1.012           # R14c: G'(300 Hz) / G_ref, the factor T-M-transverse applies to the law
G_BAND = (0.870, 1.106)  # R14c over 150-500 Hz
RHO_MODEL = 1060.0     # kg/m^3, the model's density; scanners use 1000
RHO_SCAN = 1000.0
DENS = RHO_MODEL / RHO_SCAN
RATE = 0.249           # R49a: secant at the end of a 1 s ramp over mu(300 Hz), R14c's series
RATE_BAND = (0.135, 0.44)

# ST5's flat block in plane strain at LA_P (fat + muscle, mm/MPa): every layer at r 0.2696 and 0.6914
ST5_LAP = {0.2696: 398.1, 0.6914: 298.0}
LAP_MEAS = (263.3, 101.6)  # MULTIS, sexes equal (ST5 table 2.2)


def model_mu_t(r):
    """The law's cross-fibre shear modulus at SWE's band (kPa), as T-M-transverse computes it."""
    return r * MU_L * G300


def r_for(mu_t_scan_kpa):
    """The ratio r that makes the law's mu_T (at 300 Hz) equal a scanner's mu_T (rho 1000)."""
    return mu_t_scan_kpa * DENS / (MU_L * G300)


def lap_compliance(r):
    """Linear interpolation (extrapolation outside 0.27-0.69) of ST5's two LA_P runs in r. JUDGED."""
    (r0, c0), (r1, c1) = sorted(ST5_LAP.items())
    return c0 + (r - r0) * (c1 - c0) / (r1 - r0)


def r_at_compliance(c):
    (r0, c0), (r1, c1) = sorted(ST5_LAP.items())
    return r0 + (c - c0) * (r1 - r0) / (c1 - c0)


def line(*a):
    print(*a)


def main():
    line("== A. The model's forearm muscles now ==")
    line("mu_T(300 Hz) = r mu_L G'(300)/G_ref = %.4f x %.2f x %.3f = %.2f kPa (band %.2f-%.2f)" % (
        R_DEFAULT, MU_L, G300, model_mu_t(R_DEFAULT), R_DEFAULT * MU_L * G_BAND[0],
        R_DEFAULT * MU_L * G_BAND[1]))
    line("at a 1 s ramp (x%.3f, %.3f-%.3f): %.2f kPa (%.2f-%.2f)" % (
        RATE, *RATE_BAND, model_mu_t(R_DEFAULT) * RATE, model_mu_t(R_DEFAULT) * RATE_BAND[0],
        model_mu_t(R_DEFAULT) * RATE_BAND[1]))

    line("\n== B. yin2018 (abstract): flexor carpi radialis, relaxed, 10 M / 10 F, 25 +/- 5 y ==")
    line("Young's modulus E = 3 rho c^2 (rho 1000; the scanners' convention, JUDGED from the kPa units)")
    yin = {
        "2D, transverse scan": (9.2, 1.6),
        "3D, transverse scan (sagittal plane)": (9.1, 2.0),
        "3D, transverse scan (transverse plane)": (9.1, 2.1),
        "3D, transverse scan (coronal plane)": (8.8, 2.1),
        "2D, longitudinal scan": (32.7, 5.2),
        "3D, longitudinal scan (sagittal plane)": (34.9, 5.7),
    }
    for k, (e, sd) in yin.items():
        mu = e / 3.0
        line("  %-40s E %.1f +/- %.1f kPa -> mu %.2f +/- %.2f kPa (rho 1000); x1.06 -> %.2f" % (
            k, e, sd, mu, sd / 3.0, mu * DENS))
    mu_t = 9.2 / 3.0
    mu_t_lo, mu_t_hi = (9.2 - 1.6) / 3.0, (9.2 + 1.6) / 3.0
    line("within-study E_T/E_L (= mu_T/mu_L if both are 3 rho c^2): 2D %.3f, 3D %.3f" % (
        9.2 / 32.7, 9.1 / 34.9))
    line("mu_L(FCR) %.2f-%.2f kPa against the model's %.2f: x%.2f-%.2f" % (
        32.7 / 3, 34.9 / 3, MU_L, 32.7 / 3 / MU_L, 34.9 / 3 / MU_L))
    line("sexes: 10 M / 10 F, so the pooled mean equals the mean of the two sexes' means (equal weights)")
    r_c, r_lo, r_hi = r_for(mu_t), r_for(mu_t_lo), r_for(mu_t_hi)
    line("FCR: r_eff = mu_T x 1.06 / (mu_L G300) = %.2f x %.2f / %.3f = %.3f (+/- 1 SD: %.3f-%.3f)" % (
        mu_t, DENS, MU_L * G300, r_c, r_lo, r_hi))
    line("  measured mu_T (x1.06) %.2f kPa against the model's %.2f: x%.2f" % (
        mu_t * DENS, model_mu_t(R_DEFAULT), mu_t * DENS / model_mu_t(R_DEFAULT)))
    line("  scanner band (R14c's G' 0.870-1.106 over 150-500 Hz) moves r by x%.2f-%.2f: %.3f-%.3f" % (
        G300 / G_BAND[1], G300 / G_BAND[0], r_c * G300 / G_BAND[1], r_c * G300 / G_BAND[0]))

    line("\n== C. Extensors against flexors (same subjects; JUDGED carried to mu_T) ==")
    romano = {"BB": 1.95, "ECR": 2.51, "FDP": 2.30, "TR": 1.81, "DE": 2.26}  # m/s, along fibres
    for k, v in romano.items():
        line("  romano2021 protocol 2 %-4s %.2f m/s -> mu_L %.2f kPa (rho 1000), x1.06 %.2f" % (
            k, v, v * v, v * v * DENS))
    f_ext = (2.51 / 2.30) ** 2
    line("ECR / FDP along fibres: %.3f; ECR / BB %.3f; FDP / BB %.3f" % (
        f_ext, (2.51 / 1.95) ** 2, (2.30 / 1.95) ** 2))
    line("smith2023 (MRE, isotropic inversion, 80 Hz, 11 M / 2 F): extensors' SWSS higher than flexors' "
         "(muscle type F 16.51, p 0.0019, all states); no absolute values printed")
    line("uffmann2004 (MRE abstract, isotropic): FDP 8.7 +/- 2.8 kPa against biceps 17.9 +/- 5.5")
    line("extensor factor over the FCR, JUDGED: 1.00 (smith2023's sign only) to %.2f (romano2021)" % f_ext)

    line("\n== D. Proposed extensor ratio (DERIVED from an analogue) ==")
    cands = {
        "central (factor 1.00)": r_c,
        "factor %.2f" % f_ext: r_c * f_ext,
        "low (-1 SD, factor 1.00)": r_lo,
        "high (+1 SD, factor %.2f)" % f_ext: r_hi * f_ext,
    }
    for k, r in cands.items():
        mt = model_mu_t(r)
        line("  %-28s r %.3f: mu_T(300 Hz) %.2f kPa; at 1 s %.2f (%.2f-%.2f); LA_P (interp.) %.0f mm/MPa (%+.2f SD)" % (
            k, r, mt, mt * RATE, mt * RATE_BAND[0], mt * RATE_BAND[1], lap_compliance(r),
            (lap_compliance(r) - LAP_MEAS[0]) / LAP_MEAS[1]))
    line("LA_P passes (<= mean + 1 SD = %.1f) for r >= %.3f; reaches the mean %.1f at r %.3f (extrapolated)" % (
        sum(LAP_MEAS), r_at_compliance(sum(LAP_MEAS)), LAP_MEAS[0], r_at_compliance(LAP_MEAS[0])))
    line("check: interpolation reproduces ST5's two runs: r 0.2696 -> %.1f, r 0.6914 -> %.1f" % (
        lap_compliance(0.2696), lap_compliance(0.6914)))

    line("\n== E. The other reading: keep r 0.2696, raise mu_L to the forearm's along-fibre SWE ==")
    for k, mu_l in (("romano2021 ECR (elbow 90 deg)", 2.51 ** 2 * DENS),
                    ("seo2018 ECRB rest (E/3, elbow 90 deg)", 19.56 / 3 * DENS),
                    ("yin2018 FCR 2D longitudinal (E/3)", 32.7 / 3 * DENS)):
        mt = R_DEFAULT * mu_l * G300
        r_eff = mt / (MU_L * G300)
        line("  %-40s mu_L %.2f kPa -> mu_T %.2f kPa, r_eff %.3f, LA_P (interp.) %.0f" % (
            k, mu_l, mt, r_eff, lap_compliance(r_eff)))

    line("\n== F. Measured cross-fibre values of relaxed limb muscle (kPa, x1.06 applied) ==")
    for k, v in (("brachialis gennisson2010 90-165 deg (n 1)", (1.04 * DENS, 3.17 * DENS)),
                 ("biceps vuorenmaa2022 GE / Canon (24)", (2.22 * DENS, 5.43 * DENS)),
                 ("vastus lateralis knight2021 (1 F)", (1.93 * DENS, 1.93 * DENS)),
                 ("FCR yin2018 2D (20)", (mu_t_lo * DENS, mu_t_hi * DENS))):
        line("  %-44s %.2f-%.2f" % (k, *v))

    line("\n== G. tantipoon2023: FDS along fibres, per sex (E = 3 rho c^2, elbow 90 deg) ==")
    m, f = 35.86, 27.47
    line("  men %.2f, women %.2f kPa; sexes equal %.2f (pooled 31.50, 12 M / 13 F); men / women %.2f" % (
        m, f, (m + f) / 2, m / f))


if __name__ == "__main__":
    main()
