"""R25b: summaries of the MULTIS indentation trials and of the fitted fat and muscle moduli.

Usage (standard library only):
    python3 -I tools/research/r25b/indent_summary.py [out dir]      (default tools/research/r25b/out)

Reads r25b_indent_trials.csv (indent_table.py) and writes r25b_summary.txt (also printed) and
r25b_site_summary.csv:
  A. per site and cohort: n, mean, SD, median of the trial quantities (like-for-like conditions:
     probe, force, ramp time, rate, posture);
  B. against the published values: `neumann2019stiff` (abstract: LA_P 3.89e-3, UL_P 0.98e-3 MPa/mm)
     and `neumann2023` Table 1 (location-specific physics-inspired coefficients, mm^3/N per mm,
     i.e. 1/MPa), refitted here by least squares through zero (no random effects, as their
     location-specific models).
The fitted moduli are pooled_fit.py's.
"""
import csv
import math
import os
import statistics as st
import sys

OUT = sys.argv[1] if len(sys.argv) > 1 else os.path.join(os.path.dirname(os.path.abspath(__file__)), "out")
ARM = ["UA_A", "UA_P", "LA_A", "LA_P"]
ALL = ARM + ["UL_A", "UL_P", "LL_A", "LL_P"]
POSTURE = {"A": "supine (anterior sites)", "P": "prone (posterior sites)"}
N2023 = {  # neumann2023 Table 1, location-specific: (muscle, fat) coefficients, mm^3/N per mm (1/MPa)
    "LA_A": (13.36, 26.94), "LA_P": (8.49, 44.96), "LL_A": (6.87, 12.29), "LL_P": (10.49, 27.82),
    "UA_A": (17.03, 27.21), "UA_P": (18.75, 38.13), "UL_A": (18.85, 17.52), "UL_P": (14.67, 23.31)}
N2023_SE = {
    "LA_A": (2.02, 4.10), "LA_P": (1.66, 8.00), "LL_A": (0.61, 3.98), "LL_P": (1.06, 5.39),
    "UA_A": (1.36, 5.95), "UA_P": (1.90, 4.42), "UL_A": (1.88, 4.766), "UL_P": (1.03, 4.39)}
N2019 = {"LA_P": 3.89e-3, "UL_P": 0.98e-3}   # MPa/mm, neumann2019stiff abstract (mean)

lines = []


def say(s=""):
    print(s)
    lines.append(s)


def f(r, k):
    return float(r[k])


def desc(v):
    v = [x for x in v if not math.isnan(x)]
    if len(v) < 2:
        return (len(v), float("nan"), float("nan"), float("nan"))
    return (len(v), st.mean(v), st.stdev(v), st.median(v))


def ols2(X, y):
    """Least squares y = b1 x1 + b2 x2 (no intercept); returns b and standard errors."""
    s11 = sum(a * a for a, _ in X)
    s22 = sum(b * b for _, b in X)
    s12 = sum(a * b for a, b in X)
    t1 = sum(a * v for (a, _), v in zip(X, y))
    t2 = sum(b * v for (_, b), v in zip(X, y))
    det = s11 * s22 - s12 * s12
    b1 = (s22 * t1 - s12 * t2) / det
    b2 = (s11 * t2 - s12 * t1) / det
    res = [v - b1 * a - b2 * b for (a, b), v in zip(X, y)]
    s2 = sum(r * r for r in res) / (len(y) - 2)
    return (b1, b2), (math.sqrt(s2 * s22 / det), math.sqrt(s2 * s11 / det))


def main():
    trials = list(csv.DictReader(open(os.path.join(OUT, "r25b_indent_trials.csv"))))
    site_rows = []
    say("A. Indentation trials per site (linear fits through zero, frames to peak force)")
    say("cohort   site  n   probe 9L4/14L5  F_peak N med  P_peak kPa med  ramp s med  rate mm/s med  "
        "fat0 mm mean  strain_fat_pk med  k_bulk MPa/mm mean (SD)  E_app_fat kPa mean (SD)  E_app_muscle kPa mean (SD)")
    for cohort in ("in vivo", "in vitro"):
        for s in ALL:
            v = [r for r in trials if r["cohort"] == cohort and r["site"] == s]
            if not v:
                continue
            n9 = sum(r["probe"] == "9L4" for r in v)
            d = {k: desc([f(r, k) for r in v]) for k in ("F_peak_N", "P_peak_kPa", "ramp_s", "rate_mm_per_s",
                                                         "fat0_mm", "muscle0_mm", "skin0_mm", "strain_fat_peak",
                                                         "strain_bulk_peak", "k_bulk_MPa_per_mm", "E_app_fat_kPa",
                                                         "E_app_muscle_kPa")}
            say(f"{cohort:8s} {s}  {len(v):3d}  {n9:3d}/{len(v) - n9:<3d}  {d['F_peak_N'][3]:6.2f}  {d['P_peak_kPa'][3]:6.2f}  "
                f"{d['ramp_s'][3]:5.2f}  {d['rate_mm_per_s'][3]:5.2f}  {d['fat0_mm'][1]:6.2f}  {d['strain_fat_peak'][3]:5.3f}  "
                f"{d['k_bulk_MPa_per_mm'][1]:.3e} ({d['k_bulk_MPa_per_mm'][2]:.2e})  {d['E_app_fat_kPa'][1]:6.1f} ({d['E_app_fat_kPa'][2]:5.1f})  "
                f"{d['E_app_muscle_kPa'][1]:6.1f} ({d['E_app_muscle_kPa'][2]:5.1f})  {POSTURE[s[-1]] if cohort == 'in vivo' else 'fixture, supine'}")
            row = {"cohort": cohort, "site": s, "n": len(v), "n_9L4": n9}
            for k, (n, m, sd, med) in d.items():
                row[k + "_mean"], row[k + "_sd"], row[k + "_median"] = f"{m:.5g}", f"{sd:.5g}", f"{med:.5g}"
            site_rows.append(row)
    with open(os.path.join(OUT, "r25b_site_summary.csv"), "w", newline="") as fh:
        w = csv.DictWriter(fh, fieldnames=list(site_rows[0].keys()))
        w.writeheader()
        w.writerows(site_rows)

    say()
    say("B. Against the published values (in vivo)")
    for s, pub in N2019.items():
        k = [f(r, "k_bulk_MPa_per_mm") for r in trials if r["cohort"] == "in vivo" and r["site"] == s]
        say(f"  neumann2019stiff {s}: mean surface stiffness computed {st.mean(k):.3e} MPa/mm (n {len(k)}), published {pub:.2e}"
            f" ({(st.mean(k) / pub - 1) * 100:+.1f} %)")
    say("  neumann2023 Table 1, compliance A/k = t_m/E_m + t_f/E_f per location (coefficients 1/MPa):")
    for s in ALL:
        v = [r for r in trials if r["cohort"] == "in vivo" and r["site"] == s]
        X = [(f(r, "muscle0_mm"), f(r, "fat0_mm")) for r in v]
        y = [f(r, "compliance_A_over_k_mm3_per_N") for r in v]
        (bm, bf), (sm, sf) = ols2(X, y)
        pm, pf = N2023[s]
        em, ef = N2023_SE[s]
        say(f"    {s}: muscle {bm:6.2f} ({sm:4.2f}) against {pm:5.2f} ({em:4.2f}); fat {bf:6.2f} ({sf:4.2f}) against {pf:5.2f} ({ef:4.2f});"
            f" E_fat = 1/coef = {1000 / bf:5.1f} kPa (published {1000 / pf:5.1f})")

    with open(os.path.join(OUT, "r25b_summary.txt"), "w") as fh:
        fh.write("\n".join(lines) + "\n")


if __name__ == "__main__":
    main()
