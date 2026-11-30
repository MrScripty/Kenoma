"""ST3: the arm's fat shear modulus fitted in the solver's own law, the sexes weighted equally.

Usage (numpy, scipy: the main checkout's .tools/seg-env/bin/python):
    <python> -I tools/research/st3/fit_fat.py <trials.csv> <subjects.csv> <R25b grid_sliding.npz> <solver compliance.csv> <out dir>

R25b fitted one mu_fat for the four arm sites and one mu_muscle per site on every in vivo trial's
fat and muscle compliance, through a linear plane-strain model (`tools/research/r25b/`). The solver
uses a neo-Hookean law, a skin membrane with fibres and pre-stretch, and S T1 on the fat's inner
face; R25b asked that the final fit be made in the solver's own law (R25b section 4).

`crates/biomech/tests/soft_tissue_indentation.rs` (`measure_the_trials_compliance_in_the_solvers_law`)
solves every trial's section in the solver's parts at moduli (mu_f0, mu_m0[site]) and writes each
trial's compliances. This script takes, for each trial, the ratio of the solver's compliance to the
linear grid's at those moduli (a correction factor per trial and layer), fits the moduli on the
grid times those factors (a defect correction), and prints the moduli. When they differ from the
ones the solver was run at, the solver is run again at the new ones until they agree.

The pooled fit weights the sexes equally (the owner's rule, 2026-11-29): each trial's residuals are
weighted by N / (2 N_sex), so that the women's and the men's trials carry equal weight whatever
their numbers. Subgroups (sex, age band, BMI band, activity, the young lean men) are fitted the
same way and recorded for personalisation only. Halves (odd and even subject numbers) are the fit
and the check of T-F3.

A solver file of `linear:E` instead fits R25b's linear section alone (every factor one) with the
skin's modulus E (MPa): the sexes-equal refit of R25b's model, used when the defect correction does
not converge (soft-tissue round ST2/ST3's report, section 3).

Writes <out>/st3_fat_fit.txt (printed) and st3_fat_fit.csv.
"""
import csv
import math
import os
import sys

import numpy as np
from scipy.optimize import least_squares

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "r25b"))
from pooled_fit import Grid, age_band, bmi_band, site_sd  # noqa: E402

ARM = ["UA_A", "UA_P", "LA_A", "LA_P"]
lines = []


def say(s=""):
    print(s)
    lines.append(s)


def main():
    trials, subjects, grid_path, solver_path, out = sys.argv[1:6]
    rows = [r for r in csv.DictReader(open(trials)) if r["site"][:2] in ("UA", "LA")]
    subj = {r["subject"]: r for r in csv.DictReader(open(subjects))}
    grid = Grid(grid_path, rows)
    vivo = [i for i, r in enumerate(rows) if r["cohort"] == "in vivo"]
    sd = site_sd(rows, vivo)
    linear = solver_path.startswith("linear:")
    e_skin = float(solver_path.split(":")[1]) if linear else 0.13
    solver = {} if linear else {r["trial"]: r for r in csv.DictReader(open(solver_path))}

    # Correction factors at the moduli the solver was run at.
    factor = {}
    mu_f0, mu_m0 = (0.00668, {"UA_A": 0.00293, "UA_P": 0.00296, "LA_A": 0.00368, "LA_P": 0.00557}) if linear else (None, {})
    if linear:
        factor = {i: (1.0, 1.0, 0.0) for i in vivo if grid.interp[i] is not None}
    for i in ([] if linear else vivo):
        s = solver.get(rows[i]["trial"])
        if s is None or not s["c_fat_model"] or grid.interp[i] is None:
            continue
        mf, mm = float(s["mu_fat_Pa"]) * 1e-6, float(s["mu_muscle_Pa"]) * 1e-6
        mu_f0 = mf
        mu_m0[rows[i]["site"]] = mm
        cf, cm, _, _ = grid.c(i, mf, mm)
        factor[i] = (float(s["c_fat_model"]) / cf, float(s["c_muscle_model"]) / cm, float(s["c_bulk_model"]))
    usable = [i for i in vivo if i in factor]
    say("ST3: the fat's shear modulus " + (f"in R25b's linear section, skin E {e_skin} MPa" if linear
        else "in the solver's law (neo-Hookean wedges, skin membrane, S T1)"))
    say(f"  solver run at mu_fat {1e3 * mu_f0:.3f} kPa, mu_muscle " + ", ".join(f"{s} {1e3 * mu_m0[s]:.3f}" for s in ARM)
        + f" kPa; {len(usable)} of {len(vivo)} in vivo trials usable")
    for s in ARM:
        v = [i for i in usable if rows[i]["site"] == s]
        ff = np.array([factor[i][0] for i in v])
        fm = np.array([factor[i][1] for i in v])
        say(f"    {s}: solver over linear grid, fat x{np.median(ff):.3f} (IQR {np.percentile(ff, 25):.3f}-{np.percentile(ff, 75):.3f}),"
            f" muscle x{np.median(fm):.3f}")

    def sex_of(i):
        return subj[rows[i]["subject"]]["sex"]

    def weights(idx):
        n = len(idx)
        count = {}
        for i in idx:
            count[sex_of(i)] = count.get(sex_of(i), 0) + 1
        return {i: n / (len(count) * count[sex_of(i)]) for i in idx}

    def model(i, muf, mum):
        cf, cm, _, _ = grid.c(i, muf, mum, e_skin)
        return cf * factor[i][0], cm * factor[i][1]

    def pooled(idx, per_site_fat=False, equal_sexes=True):
        idx = [i for i in idx if i in factor]
        sites = sorted(set(rows[i]["site"] for i in idx))
        w = weights(idx) if equal_sexes else {i: 1.0 for i in idx}
        nf = len(sites) if per_site_fat else 1

        def unpack(x):
            return ({s: math.exp(x[k if per_site_fat else 0]) for k, s in enumerate(sites)},
                    {s: math.exp(x[nf + k]) for k, s in enumerate(sites)})

        def res(x):
            muf, mum = unpack(x)
            r = []
            for i in idx:
                s = rows[i]["site"]
                cf, cm = model(i, muf[s], mum[s])
                q = math.sqrt(w[i])
                r.append(q * (cf - float(rows[i]["c_fat_mm_per_MPa"])) / sd[(s, "c_fat_mm_per_MPa")])
                r.append(q * (cm - float(rows[i]["c_muscle_mm_per_MPa"])) / sd[(s, "c_muscle_mm_per_MPa")])
            return r
        x0 = [math.log(mu_f0)] * nf + [math.log(mu_m0.get(s, 0.004)) for s in sites]
        sol = least_squares(res, x0, xtol=1e-12, ftol=1e-12)
        J = sol.jac
        dof = max(1, len(sol.fun) - len(sol.x))
        s2 = float(np.sum(sol.fun ** 2)) / dof
        try:
            se = np.sqrt(np.diag(np.linalg.inv(J.T @ J) * s2))
        except np.linalg.LinAlgError:
            se = np.full(len(sol.x), np.nan)
        muf, mum = unpack(sol.x)
        return muf, mum, se, idx

    def nsub(idx):
        return len(set(rows[i]["subject"] for i in idx))

    def sexes(idx):
        c = {}
        for i in set(rows[j]["subject"] for j in idx):
            c[subj[i]["sex"]] = c.get(subj[i]["sex"], 0) + 1
        return ", ".join(f"{k} {v}" for k, v in sorted(c.items()))

    table = []

    def record(label, muf, mum, se, idx):
        row = {"fit": label, "trials": len(idx), "subjects": nsub(idx), "sexes": sexes(idx),
               "mu_fat_kPa": round(1e3 * muf[ARM[0]], 4) if len(set(muf.values())) == 1 else "",
               "mu_fat_rel_se": round(float(se[0]), 4)}
        for s in ARM:
            row[f"mu_fat_{s}_kPa"] = round(1e3 * muf[s], 4) if s in muf else ""
            row[f"mu_muscle_{s}_kPa"] = round(1e3 * mum[s], 4) if s in mum else ""
        table.append(row)

    muf, mum, se, idx = pooled(usable)
    record("default: all subjects, sexes weighted equally", muf, mum, se, idx)
    say(f"  DEFAULT (all subjects, sexes equal): mu_fat {1e3 * muf['UA_A']:.3f} kPa (SE x/{math.exp(se[0]):.3f}); mu_muscle "
        + ", ".join(f"{s} {1e3 * mum[s]:.3f}" for s in ARM) + f" kPa; {nsub(idx)} subjects ({sexes(idx)}), {len(idx)} trials")
    say("  NEXT_RUN ST3_MU_FAT=%.1f ST3_MU_MUSCLE=%s" % (1e6 * muf["UA_A"], ",".join(f"{s}={1e6 * mum[s]:.1f}" for s in ARM)))
    change = max([abs(muf["UA_A"] / mu_f0 - 1)] + [abs(mum[s] / mu_m0[s] - 1) for s in ARM])
    say(f"  largest change from the moduli the solver was run at: {100 * change:.2f} % "
        + ("(converged)" if change < 0.01 else "(run the solver again at these)"))
    mufu, mumu, seu, _ = pooled(usable, equal_sexes=False)
    say(f"  for comparison, trials weighted alike (R25b's rule): mu_fat {1e3 * mufu['UA_A']:.3f} kPa")
    record("trials weighted alike", mufu, mumu, seu, idx)

    def site_means(idx, muf, mum):
        out = {}
        for s in ARM:
            v = [i for i in idx if rows[i]["site"] == s]
            if not v:
                continue
            w = weights(v)
            tot = sum(w.values())
            def wmean(vals):
                return sum(w[i] * x for i, x in zip(v, vals)) / tot
            mf = wmean([float(rows[i]["c_fat_mm_per_MPa"]) for i in v])
            fm = [float(rows[i]["c_fat_mm_per_MPa"]) + float(rows[i]["c_muscle_mm_per_MPa"]) for i in v]
            mb = wmean(fm)
            pf = wmean([model(i, muf[s], mum[s])[0] for i in v])
            pm = wmean([model(i, muf[s], mum[s])[1] for i in v])
            out[s] = (len(v), mf, pf, mb, pf + pm, float(np.std([float(rows[i]["c_fat_mm_per_MPa"]) for i in v], ddof=1)),
                      float(np.std(fm, ddof=1)))
        return out

    say("  mean measured against mean predicted compliance (mm/MPa; sexes weighted equally), default fit:")
    for s, (n, mf, pf, mb, pb, sf, sb) in site_means(idx, muf, mum).items():
        say(f"    {s} n {n}: fat {mf:7.1f} (SD {sf:6.1f}) model {pf:7.1f}; fat + muscle {mb:7.1f} (SD {sb:6.1f}) model {pb:7.1f}")

    say("per site (mu_fat per site):")
    muf_s, mum_s, se_s, idx_s = pooled(usable, per_site_fat=True)
    record("per site", muf_s, mum_s, se_s, idx_s)
    for k, s in enumerate(ARM):
        say(f"  {s}: mu_fat {1e3 * muf_s[s]:6.3f} kPa (SE x/{math.exp(se_s[k]):.3f}), mu_muscle {1e3 * mum_s[s]:6.3f} kPa")

    say("T-F3: fit on one half (subject numbers), check on the other (pass: the check half's mean within its SD):")
    odd = [i for i in usable if int(rows[i]["subject"][6:9]) % 2 == 1]
    even = [i for i in usable if int(rows[i]["subject"][6:9]) % 2 == 0]
    verdicts = []
    for name, fit_i, chk_i in (("odd", odd, even), ("even", even, odd)):
        f1, m1, s1, i1 = pooled(fit_i)
        record(f"half {name}", f1, m1, s1, i1)
        say(f"  fit on {name} ({nsub(i1)} subjects, {sexes(i1)}): mu_fat {1e3 * f1['UA_A']:.3f} kPa; check on the other half:")
        for s, (n, mf, pf, mb, pb, sf, sb) in site_means(chk_i, f1, m1).items():
            ok_f = abs(pf - mf) <= sf
            ok_b = abs(pb - mb) <= sb
            verdicts.append(ok_f and ok_b)
            say(f"    {s} n {n}: fat measured {mf:7.1f} ± {sf:6.1f} predicted {pf:7.1f} ({(pf / mf - 1) * 100:+6.1f} %) {'within' if ok_f else 'OUTSIDE'};"
                f" fat + muscle {mb:7.1f} ± {sb:6.1f} predicted {pb:7.1f} ({(pb / mb - 1) * 100:+6.1f} %) {'within' if ok_b else 'OUTSIDE'}")
    say(f"  T-F3 {'PASSES' if all(verdicts) else 'FAILS'}: {sum(verdicts)} of {len(verdicts)} site checks within the measured spread")

    say("subgroups (recorded for personalisation, not the default; sexes weighted equally where both are present):")
    groups = {"sex": lambda m: m["sex"], "age band": lambda m: age_band(float(m["age"])),
              "BMI band": lambda m: bmi_band(float(m["bmi"])), "activity": lambda m: m["activity"] or "not recorded"}
    for gname, fn in groups.items():
        for key in sorted(set(fn(subj[rows[i]["subject"]]) for i in usable)):
            gi = [i for i in usable if fn(subj[rows[i]["subject"]]) == key]
            if nsub(gi) < 5:
                continue
            f1, m1, s1, i1 = pooled(gi)
            record(f"{gname}: {key}", f1, m1, s1, i1)
            say(f"  {gname:8s} {key:18s} subjects {nsub(i1):3d} ({sexes(i1)}): mu_fat {1e3 * f1['UA_A']:6.3f} kPa (SE x/{math.exp(s1[0]):.3f})")
    yl = [i for i in usable if subj[rows[i]["subject"]]["sex"] == "Male" and float(subj[rows[i]["subject"]]["age"]) <= 35
          and 18.5 <= float(subj[rows[i]["subject"]]["bmi"]) < 25]
    f1, m1, s1, i1 = pooled(yl)
    record("young lean men", f1, m1, s1, i1)
    say(f"  young lean men (18-35 y, BMI 18.5-25) subjects {nsub(i1)}: mu_fat {1e3 * f1['UA_A']:6.3f} kPa (SE x/{math.exp(s1[0]):.3f})")

    os.makedirs(out, exist_ok=True)
    keys = []
    for row in table:
        for k in row:
            if k not in keys:
                keys.append(k)
    with open(os.path.join(out, "st3_fat_fit.csv"), "w", newline="") as fh:
        w = csv.DictWriter(fh, fieldnames=keys)
        w.writeheader()
        w.writerows(table)
    with open(os.path.join(out, "st3_fat_fit.txt"), "w") as fh:
        fh.write("\n".join(lines) + "\n")


if __name__ == "__main__":
    main()
