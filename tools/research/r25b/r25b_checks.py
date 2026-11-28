"""R25b: every number the fat-indentation report prints, recomputed from the committed outputs.

Usage (standard library only):
    python3 -I tools/research/r25b/r25b_checks.py [repository root]

Reads tools/research/r25b/manifest_*.tsv and out/*.csv (written by indent_table.py, pooled_fit.py,
prism_layer.py) and recomputes from the per-trial table what can be recomputed (the published-
value comparisons, neumann2023's coefficients, the fat's share of the thinning). Prints computed
against printed for each value; exits 1 if any differs by more than its tolerance.
Sections as in docs/plans/accurate-arm-baseline/reports/r25b-fat-indentation.md.
"""
import csv
import math
import os
import statistics as st
import sys

ROOT = sys.argv[1] if len(sys.argv) > 1 else os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "..")
D = os.path.join(ROOT, "tools", "research", "r25b")
FAILS = []


def check(label, computed, printed, tol):
    """tol: absolute if > 0, relative (fraction) if < 0."""
    err = abs(computed - printed)
    lim = tol if tol > 0 else abs(printed) * -tol
    ok = err <= lim
    print(f"{'ok  ' if ok else 'FAIL'} {label}: computed {computed:.6g}, printed {printed:g}")
    if not ok:
        FAILS.append(label)


def rows(name):
    return list(csv.DictReader(open(os.path.join(D, "out", name))))


# --- 1. downloads ---------------------------------------------------------------------------
for name, files, mb in (("invivo", 2197, 50.05), ("invitro", 1513, 27.16)):
    m = [l.rstrip("\n").split("\t") for l in open(os.path.join(D, f"manifest_{name}.tsv"))][1:]
    check(f"{name} files fetched", len(m), files, 0.5)
    check(f"{name} MB fetched", sum(int(r[1]) for r in m) / 1e6, mb, 0.005)
    check(f"{name} files with a sha256", sum(len(r[2]) == 64 for r in m), files, 0.5)
    check(f"{name} .IMA/.png/.tdms files (none fetched)", sum(r[0].endswith((".IMA", ".png", ".tdms")) for r in m), 0, 0.5)

# --- 2. the trials ----------------------------------------------------------------------------
T = rows("r25b_indent_trials.csv")
viv = [r for r in T if r["cohort"] == "in vivo"]
S = rows("r25b_subjects.csv")
check("in vivo subjects in the archive", sum(r["cohort"] == "in vivo" for r in S), 100, 0.5)
check("in vivo subjects with an arm trial", len(set(r["subject"] for r in viv if r["site"][:2] in ("UA", "LA"))), 95, 0.5)
check("in vivo arm trials", sum(r["site"][:2] in ("UA", "LA") for r in viv), 379, 0.5)
check("in vitro donors", sum(r["cohort"] == "in vitro" for r in S), 9, 0.5)
for s, n, F, P, ramp, share, eps in (("UA_A", 95, 5.57, 15.48, 1.02, 0.063, 0.112), ("UA_P", 95, 6.72, 9.95, 1.12, 0.247, 0.180),
                                     ("LA_A", 95, 5.44, 15.10, 1.03, 0.228, 0.181), ("LA_P", 94, 6.42, 17.68, 1.05, 0.116, 0.151)):
    v = [r for r in viv if r["site"] == s]
    check(f"{s} trials", len(v), n, 0.5)
    check(f"{s} median peak force (N)", st.median(float(r["F_peak_N"]) for r in v), F, 0.005)
    check(f"{s} median peak pressure (kPa)", st.median(float(r["P_peak_kPa"]) for r in v), P, 0.005)
    check(f"{s} median ramp to peak (s)", st.median(float(r["ramp_s"]) for r in v), ramp, 0.005)
    check(f"{s} median fat share of the thinning", st.median(float(r["k_bulk_MPa_per_mm"]) / float(r["k_fat_MPa_per_mm"]) for r in v), share, 0.0005)
    check(f"{s} median peak fat strain", st.median(float(r["strain_fat_peak"]) for r in v), eps, 0.0005)
check("9L4 share of in vivo trials at UA_P", sum(r["probe"] == "9L4" for r in viv if r["site"] == "UA_P"), 95, 0.5)

# --- 3. against the published values --------------------------------------------------------
for s, comp, pub, pct in (("LA_P", 4.130e-3, 3.89e-3, 6.2), ("UL_P", 1.008e-3, 0.98e-3, 2.9)):
    k = st.mean(float(r["k_bulk_MPa_per_mm"]) for r in viv if r["site"] == s)
    check(f"{s} mean surface stiffness (MPa/mm)", k, comp, 0.0005e-3)
    check(f"{s} against neumann2019stiff (%)", (k / pub - 1) * 100, pct, 0.05)


def ols2(X, y):
    s11 = sum(a * a for a, _ in X)
    s22 = sum(b * b for _, b in X)
    s12 = sum(a * b for a, b in X)
    t1 = sum(a * v for (a, _), v in zip(X, y))
    t2 = sum(b * v for (_, b), v in zip(X, y))
    det = s11 * s22 - s12 * s12
    return (s22 * t1 - s12 * t2) / det, (s11 * t2 - s12 * t1) / det


N2023 = {"UA_A": (17.03, 27.21, 17.09, 27.29), "UA_P": (18.75, 38.13, 18.73, 38.23), "LA_A": (13.36, 26.94, 13.34, 27.21),
         "LA_P": (8.49, 44.96, 8.51, 45.30), "UL_A": (18.85, 17.52, 18.82, 17.66), "UL_P": (14.67, 23.31, 14.60, 23.50),
         "LL_A": (6.87, 12.29, 6.76, 12.89), "LL_P": (10.49, 27.82, 10.45, 27.88)}
worst = 0.0
for s, (pm, pf, cm, cf) in N2023.items():
    v = [r for r in viv if r["site"] == s]
    bm, bf = ols2([(float(r["muscle0_mm"]), float(r["fat0_mm"])) for r in v], [float(r["compliance_A_over_k_mm3_per_N"]) for r in v])
    check(f"neumann2023 refit {s} muscle (1/MPa)", bm, cm, 0.005)
    check(f"neumann2023 refit {s} fat (1/MPa)", bf, cf, 0.005)
    if s != "LL_A":
        worst = max(worst, abs(bm / pm - 1), abs(bf / pf - 1))
check("largest difference from neumann2023 Table 1 except LL_A fat (%)", worst * 100, 1.0, 0.05)
check("LL_A fat against neumann2023 (%)", (12.89 / 12.29 - 1) * 100, 4.9, 0.05)

# --- 4. the fitted moduli ---------------------------------------------------------------------
F = {r["fit"] + "|" + r["case"] + "|" + r["E_skin_MPa"]: r for r in rows("r25b_pooled_fit.csv")}


def fit(label, case="sliding", E="0.13"):
    return F[f"{label}|{case}|{E}"]


d = fit("default")
check("default mu_fat (kPa)", float(d["mu_fat_kPa"]), 6.68, 0.005)
check("default trials", float(d["trials"]), 379, 0.5)
check("default subjects", float(d["subjects"]), 95, 0.5)
check("default mu_fat SE factor", math.exp(float(d["mu_fat_rel_se"])), 1.05, 0.005)
for s, p in (("UA_A", 2.93), ("UA_P", 2.96), ("LA_A", 3.68), ("LA_P", 5.57)):
    check(f"default mu_muscle {s} (kPa)", float(d[f"mu_muscle_{s}_kPa"]), p, 0.005)
check("finite-length upper bound (kPa)", float(d["note"].split()[3]), 7.74, 0.005)
check("skin E 0.05 MPa: mu_fat (kPa)", float(fit("sensitivity", "sliding", "0.05")["mu_fat_kPa"]), 8.38, 0.005)
check("skin E 0.657 MPa: mu_fat (kPa)", float(fit("sensitivity", "sliding", "0.657")["mu_fat_kPa"]), 4.32, 0.005)
check("bonded deep face: mu_fat (kPa)", float(fit("sensitivity", "bonded", "0.13")["mu_fat_kPa"]), 4.76, 0.005)
ps = fit("per site")
for s, p in (("UA_A", 6.39), ("UA_P", 3.30), ("LA_A", 7.41), ("LA_P", 7.90)):
    check(f"per-site mu_fat {s} (kPa)", float(ps[f"mu_fat_{s}_kPa"]), p, 0.005)
check("fit half odd mu_fat (kPa)", float(fit("half odd")["mu_fat_kPa"]), 7.04, 0.005)
check("fit half even mu_fat (kPa)", float(fit("half even")["mu_fat_kPa"]), 6.40, 0.005)
for label, p, n in (("sex: Female", 6.16, 48), ("sex: Male", 9.25, 47), ("age band: 18-35", 6.00, 46), ("age band: 36-55", 6.65, 29),
                    ("age band: 56+", 8.57, 20), ("BMI band: <25", 6.84, 38), ("BMI band: 25-30", 5.89, 28), ("BMI band: 30+", 6.96, 29),
                    ("activity: Sedentary", 5.48, 13), ("activity: Moderately active", 6.96, 50), ("activity: Active", 6.86, 32),
                    ("young lean men", 10.04, 11), ("in vitro", 4.95, 9)):
    check(f"{label} mu_fat (kPa)", float(fit(label)["mu_fat_kPa"]), p, 0.005)
    check(f"{label} subjects", float(fit(label)["subjects"]), n, 0.5)
pct = [float(x) for x in [r for r in rows("r25b_pooled_fit.csv") if r["fit"].startswith("per-trial")][0]["note"].split()]
for q, p in zip(pct, (2.45, 4.51, 8.97, 19.09, 41.88)):
    check("per-trial mu_fat percentile (kPa)", q, p, 0.005)
tf = [r for r in rows("r25b_trial_fit.csv") if r["cohort"] == "in vivo"]
check("per-trial fits that exist", sum(1 for r in tf if r["mu_fat_kPa"]), 341, 0.5)

# --- 5. the prism layer -----------------------------------------------------------------------
PR = rows("r25b_prism_layer.csv")


def prism(site, n, dx):
    return [r for r in PR if r["site"] == site and int(r["elements_through_fat"]) == n and abs(float(r["spacing_mm"]) - dx) < 1e-9][0]


for s, fine, coarse, dxc, nh in (("UA_A", 1.034, 0.738, 4.0, 1.206), ("UA_P", 1.029, 0.757, 7.5, 1.379),
                                 ("LA_A", 1.006, 0.858, 4.0, 1.382), ("LA_P", 0.972, 0.653, 4.0, 1.299)):
    check(f"prism {s}, 1 element, 0.25 mm: mu ratio", float(prism(s, 1, 0.25)["ratio_to_resolved"]), fine, 0.0005)
    check(f"prism {s}, 1 element, {dxc} mm: mu ratio", float(prism(s, 1, dxc)["ratio_to_resolved"]), coarse, 0.0005)
    check(f"{s} neo-Hookean secant factor", float(prism(s, 1, 0.25)["neo_hookean_secant_factor"]), nh, 0.0005)
    check(f"{s} neo-Hookean-equivalent mu_fat (kPa)", float(d["mu_fat_kPa"]) / nh, {"UA_A": 5.54, "UA_P": 4.84, "LA_A": 4.83, "LA_P": 5.14}[s], 0.005)
one_mm = [abs(float(r["ratio_to_resolved"]) - 1) for r in PR if int(r["elements_through_fat"]) == 1 and float(r["spacing_mm"]) <= 1.0]
check("1 element, spacing up to 1 mm: largest mu difference (%)", max(one_mm) * 100, 10.4, 0.05)
sub_q = [abs(float(r["ratio_to_resolved"]) - 1) for r in PR if int(r["elements_through_fat"]) == 1 and float(r["spacing_mm"]) <= 0.25]
check("1 element, spacing 0.25 mm: largest difference (%)", max(sub_q) * 100, 3.4, 0.05)
two = [abs(float(r["ratio_to_resolved"]) - 1) for r in PR if int(r["elements_through_fat"]) == 2 and float(r["spacing_mm"]) <= 0.25]
check("2 elements, spacing 0.25 mm: largest difference (%)", max(two) * 100, 1.7, 0.05)

# --- 6. viscoelastic comparison (calvogallego2018 QLV medians at 50 %/s, Table 3) -------------------
g = (0.654, 0.222, 0.049, 0.024, 0.023)
tau = (0.01, 0.1, 1.0, 10.0, 100.0)
ginf, mu0, T = 0.018, 4.780, 1.0
ramp = ginf + sum(gi * ti / T * (1 - math.exp(-T / ti)) for gi, ti in zip(g, tau))
check("calvogallego2018: ramp-mean relaxation over a 1 s ramp", ramp, 0.123, 0.0005)
check("calvogallego2018: effective mu over a 1 s ramp (kPa)", ramp * mu0, 0.59, 0.005)
check("arm in vivo over abdominal ex vivo at a 1 s ramp", 6.675 / (ramp * mu0), 11.3, 0.05)

# --- 7. corrections ---------------------------------------------------------------------------
check("R14e squeeze film, R 10 mm, h 30 um, eta 0.01 Pa s (N)", 3 * math.pi * 0.01 * 0.010 ** 4 * 1e-3 / (2 * (30e-6) ** 3), 17.45, 0.005)


def tangent(lam, k1=0.13, k2=5.0):
    E = lam * lam - 1
    ex = math.exp(k2 * E * E)
    return 4 * lam * k1 * E * ex + 4 * lam ** 3 * k1 * ex * (1 + 2 * k2 * E * E)


check("R14h fibre tangent at 1.3 (MPa)", tangent(1.3), 76, 0.5)
check("R14h fibre tangent at 1.4 (MPa)", tangent(1.4), 1532, 1.0)

# --- 8. other numbers the report prints -------------------------------------------------------
check("default over R25a's 0.42 kPa placeholder", 6.675 / 0.42, 16, 0.5)
check("skin 0.657 MPa against the default (%)", (4.324 / 6.675 - 1) * 100, -35, 0.5)
check("skin 0.05 MPa against the default (%)", (8.383 / 6.675 - 1) * 100, 26, 0.5)
check("fat membrane stiffness 3 mu h at 6.68 kPa, 5.46 mm (N/m)", 3 * 6.675 * 5.46, 110, 1.5)
sexes = {}
for r in viv:
    if r["site"][:2] in ("UA", "LA"):
        sexes[r["subject"]] = r["sex"]
check("arm subjects, women", sum(v == "Female" for v in sexes.values()), 48, 0.5)
check("arm subjects, men", sum(v == "Male" for v in sexes.values()), 47, 0.5)
half = [float(r["fat_compliance_mm_per_MPa"]) / float(r["resolved_fat_compliance_mm_per_MPa"]) - 1 for r in PR
        if int(r["elements_through_fat"]) == 1 and abs(float(r["spacing_mm"]) - {"9L4": 7.5, "14L5": 4.0}[r["probe"]]) < 1e-9]
check("1 element at the half-width spacing: least compliance deficit (%)", -max(half) * 100, 10.3, 0.05)
check("1 element at the half-width spacing: largest compliance deficit (%)", -min(half) * 100, 21.0, 0.05)
check("tdms streams not fetched (GB, 921 trials x 2.1 MB)", 921 * 2.1e-3, 1.93, 0.01)

# --- 9. fit and check halves, grid interpolation (from the printed outputs) ---------------------
import re  # noqa: E402
txt = open(os.path.join(D, "out", "r25b_pooled_fit.txt")).read()
blocks = txt.split("  fit on ")[1:]
want = {"odd": ([19.0, -38.4, 1.8, 25.5], [4.3, -13.3, -13.1, 2.3]), "even": ([61.8, -28.3, 20.3, 15.9], [-3.8, -19.8, -5.8, -13.7])}
for b in blocks:
    name = b.split()[0]
    fat = [float(x) for x in re.findall(r"fat measured\s+[\d.]+ predicted\s+[\d.]+ \(\s*([+-][\d.]+) %\)", b)[:4]]
    bulk = [float(x) for x in re.findall(r"bulk measured\s+[\d.]+ predicted\s+[\d.]+ \(\s*([+-][\d.]+) %\)", b)[:4]]
    for s, c, p_ in zip(("UA_A", "UA_P", "LA_A", "LA_P"), fat, want[name][0]):
        check(f"fit {name}, check other half, {s} fat compliance off (%)", c, p_, 0.05)
    for s, c, p_ in zip(("UA_A", "UA_P", "LA_A", "LA_P"), bulk, want[name][1]):
        check(f"fit {name}, check other half, {s} bulk compliance off (%)", c, p_, 0.05)
g = [float(x) for x in re.findall(r"bulk ([\d.]+) \(", open(os.path.join(D, "out", "r25b_grid_check.txt")).read())]
check("grid interpolation, largest error (%)", max(g) * 100, 0.68, 0.005)

# --- 10. section 5 comparisons with the model volume (values from ct/out; ct/check_ct.py checks the rest)
M3 = list(csv.DictReader(open(os.path.join(D, "ct", "out", "m3_fat_volumes.csv"))))
pads = st.mean(float(r["pads_total_cm3"]) for r in M3)
check("nine donors' pads, mean (cm3)", pads, 3.23, 0.005)
check("the volume's 3.42 cm3 against the donors' mean (%)", (3.42 / pads - 1) * 100, 6, 0.5)
check("cubital fossa fat over the label, 4 mm envelope", st.mean(float(r["cubital_fossa_cm3"]) for r in M3) / 19.7, 0.15, 0.005)
check("cubital fossa fat over the label, 12 mm envelope", st.mean(float(r["cubital_fossa_wide_cm3"]) for r in M3) / 19.7, 0.21, 0.005)

print()
if FAILS:
    print(f"{len(FAILS)} mismatches:", "; ".join(FAILS))
    sys.exit(1)
print("all values agree")
