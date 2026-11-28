"""R25b: the arm's fat and muscle shear moduli fitted on all MULTIS indentation subjects.

Usage (numpy, scipy):
    <python> -I tools/research/r25b/pooled_fit.py <trials.csv> <subjects.csv> <grid_sliding.npz> <grid_bonded.npz> <out dir>

The measured quantities per trial are the fat's and the muscle's compliance under the probe
(each layer's thinning regressed on the mean probe pressure through zero, mm/MPa; indent_table.py).
The model's are the plane-strain compliances of grid_responses.py, interpolated (cubic in the log
moduli, on compliance times modulus; within 0.7 % of direct solves, `grid_responses.py check`).
A pooled fit takes one mu_fat for the group and one mu_muscle per site, and minimises
    sum_i [(c_fat,model - c_fat,i) / SD_fat,site]^2 + [(c_muscle,model - c_muscle,i) / SD_muscle,site]^2
over the group's trials: least squares on compliances, as `neumann2023` regressed compliance, so
that trials whose fat barely thinned (near the ultrasound reading's repeatability) weigh as they
measure instead of dominating as near-infinite moduli. The pooled fit over all subjects is the
default (the moduli of the mean response; the owner's rule: the default is the mean of the
measured distribution); subgroups are fitted the same way and recorded for personalisation.

Cases: 'sliding' (the default: the fat slides on the muscle, as the design's S T1 deep face once
saturated) and 'bonded'; skin E 0.13 MPa (`khatyr2004` E2, lead) with 0.05 and 0.657 MPa as
sensitivities; plane strain (see layer_indent_fe.rect_factor for the finite length).
Writes <out>/r25b_pooled_fit.csv and r25b_pooled_fit.txt (printed), and r25b_trial_fit.csv
(per-trial two-equation fits, where they exist, for the spread).
"""
import csv
import math
import os
import sys

import numpy as np
from scipy.interpolate import RegularGridInterpolator
from scipy.optimize import least_squares

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import grid_responses as gr  # noqa: E402
import layer_indent_fe as fe  # noqa: E402

ARM = ["UA_A", "UA_P", "LA_A", "LA_P"]
E_SKIN = 0.13
lines = []


def say(s=""):
    print(s)
    lines.append(s)


class Grid:
    def __init__(self, path, rows):
        z = np.load(path, allow_pickle=False)
        self.case = str(z["case"])
        lf, lm = np.log(z["R_F"]), np.log(z["R_M"])
        C = z["C"]
        assert len(C) == len(rows)
        self.interp = []
        for i in range(len(rows)):
            if np.isnan(C[i]).any():
                self.interp.append(None)
                continue
            q = gr.scaled(C[i], z["R_F"], z["R_M"])
            self.interp.append([RegularGridInterpolator((lf, lm), q[:, :, k], method="cubic",
                                                        bounds_error=False, fill_value=None) for k in range(4)])

    def c(self, i, mu_f, mu_m, E_s=E_SKIN):
        """(c_fat, c_muscle, c_skin, c_bulk) in mm/MPa at moduli in MPa (grid at skin E 1, scaled)."""
        rf, rm = mu_f / E_s, mu_m / E_s
        p = np.array([[math.log(rf), math.log(rm)]])
        div = (rf, rm, 1.0, rm)
        return [float(f(p)[0]) / d / E_s for f, d in zip(self.interp[i], div)]


def site_sd(rows, idx):
    sd = {}
    for s in ARM:
        v = [i for i in idx if rows[i]["site"] == s]
        for k in ("c_fat_mm_per_MPa", "c_muscle_mm_per_MPa"):
            sd[(s, k)] = float(np.std([float(rows[i][k]) for i in v], ddof=1)) if len(v) > 2 else 1.0
    return sd


def pooled(grid, rows, idx, sd, E_s=E_SKIN, per_site_fat=False):
    sites = sorted(set(rows[i]["site"] for i in idx))
    idx = [i for i in idx if grid.interp[i] is not None]
    nf = len(sites) if per_site_fat else 1

    def unpack(x):
        muf = {s: math.exp(x[k if per_site_fat else 0]) for k, s in enumerate(sites)}
        mum = {s: math.exp(x[nf + k]) for k, s in enumerate(sites)}
        return muf, mum

    def res(x):
        muf, mum = unpack(x)
        out = []
        for i in idx:
            s = rows[i]["site"]
            cf, cm, _, _ = grid.c(i, muf[s], mum[s], E_s)
            out.append((cf - float(rows[i]["c_fat_mm_per_MPa"])) / sd[(s, "c_fat_mm_per_MPa")])
            out.append((cm - float(rows[i]["c_muscle_mm_per_MPa"])) / sd[(s, "c_muscle_mm_per_MPa")])
        return out
    x0 = [math.log(0.004)] * nf + [math.log(0.005)] * len(sites)
    sol = least_squares(res, x0, xtol=1e-12, ftol=1e-12)
    muf, mum = unpack(sol.x)
    # standard errors from the Jacobian (in logs), scaled by the residual variance
    J = sol.jac
    dof = max(1, len(sol.fun) - len(sol.x))
    s2 = float(np.sum(sol.fun ** 2)) / dof
    try:
        cov = np.linalg.inv(J.T @ J) * s2
        se = np.sqrt(np.diag(cov))
    except np.linalg.LinAlgError:
        se = np.full(len(sol.x), np.nan)
    return muf, mum, se, idx, sol


def predict_means(grid, rows, idx, muf, mum, E_s=E_SKIN):
    """Per site: mean measured and mean predicted fat, muscle and bulk compliance."""
    out = {}
    for s in ARM:
        v = [i for i in idx if rows[i]["site"] == s and grid.interp[i] is not None]
        if not v:
            continue
        pf = np.mean([grid.c(i, muf[s], mum[s], E_s)[0] for i in v])
        pm = np.mean([grid.c(i, muf[s], mum[s], E_s)[1] for i in v])
        pb = np.mean([grid.c(i, muf[s], mum[s], E_s)[3] for i in v])
        mf = np.mean([float(rows[i]["c_fat_mm_per_MPa"]) for i in v])
        mm = np.mean([float(rows[i]["c_muscle_mm_per_MPa"]) for i in v])
        mb = np.mean([float(rows[i]["c_bulk_mm_per_MPa"]) for i in v])
        out[s] = (len(v), mf, pf, mm, pm, mb, pb)
    return out


def age_band(a):
    return "18-35" if a <= 35 else ("36-55" if a <= 55 else "56+")


def bmi_band(b):
    return "<25" if b < 25 else ("25-30" if b < 30 else "30+")


def main():
    trials, subjects, gs, gb, out = sys.argv[1:6]
    rows = [r for r in csv.DictReader(open(trials)) if r["site"][:2] in ("UA", "LA")]
    subj = {r["subject"]: r for r in csv.DictReader(open(subjects))}
    grids = {"sliding": Grid(gs, rows), "bonded": Grid(gb, rows)}
    vivo = [i for i, r in enumerate(rows) if r["cohort"] == "in vivo"]
    vitro = [i for i, r in enumerate(rows) if r["cohort"] == "in vitro"]
    sd = site_sd(rows, vivo)
    sd_vitro = site_sd(rows, vitro)
    table = []

    def record(label, case, E_s, muf, mum, se, n_idx, nsubj, extra=""):
        row = {"fit": label, "case": case, "E_skin_MPa": E_s, "trials": len(n_idx), "subjects": nsubj,
               "mu_fat_kPa": round(1000 * list(muf.values())[0], 4) if len(set(muf.values())) == 1 else "",
               "mu_fat_rel_se": round(float(se[0]), 4)}
        for s in ARM:
            row[f"mu_fat_{s}_kPa"] = round(1000 * muf[s], 4) if s in muf else ""
            row[f"mu_muscle_{s}_kPa"] = round(1000 * mum[s], 4) if s in mum else ""
        row["note"] = extra
        table.append(row)
        return row

    def nsub(idx):
        return len(set(rows[i]["subject"] for i in idx))

    say("Pooled fits of the fat's and muscle's shear moduli (plane strain; frictionless probe)")
    say("default: all in vivo subjects, four arm sites, one mu_fat, one mu_muscle per site")
    for case in ("sliding", "bonded"):
        for E_s in ((E_SKIN, 0.05, 0.657) if case == "sliding" else (E_SKIN,)):
            muf, mum, se, idx, sol = pooled(grids[case], rows, vivo, sd, E_s)
            label = "default" if (case == "sliding" and E_s == E_SKIN) else "sensitivity"
            record(label, case, E_s, muf, mum, se, idx, nsub(idx))
            say(f"  [{case:7s} skin E {E_s:5.3f} MPa] trials {len(idx)} subjects {nsub(idx)}: mu_fat {1000 * muf['UA_A']:6.3f} kPa "
                f"(SE x/{math.exp(se[0]):.3f}); mu_muscle " + ", ".join(f"{s} {1000 * mum[s]:5.2f}" for s in ARM) + " kPa")
    g = grids["sliding"]
    muf0, mum0, se0, idx0, _ = pooled(g, rows, vivo, sd)
    rf = np.mean([fe.rect_factor(45.0 / (2 * float(rows[i]["half_width_mm"]))) for i in idx0])
    say(f"  finite probe length: thin-layer factor {rf:.3f} (trial mean); the 3-D fat modulus lies between "
        f"{1000 * muf0['UA_A']:.2f} and {1000 * muf0['UA_A'] / rf:.2f} kPa (plane strain over-constrains the flow)")
    table[0]["note"] = f"finite-length upper bound {1000 * muf0['UA_A'] / rf:.3f} kPa (factor {rf:.4f})"
    say("  mean measured against mean predicted compliance (mm/MPa), default fit:")
    for s, (n, mf, pf, mm, pm, mb, pb) in predict_means(g, rows, idx0, muf0, mum0).items():
        say(f"    {s} n {n}: fat {mf:7.1f} model {pf:7.1f}; muscle {mm:7.1f} model {pm:7.1f}; bulk {mb:7.1f} model {pb:7.1f}")

    say("per site (mu_fat per site):")
    muf, mum, se, idx, _ = pooled(g, rows, vivo, sd, per_site_fat=True)
    record("per site", "sliding", E_SKIN, muf, mum, se, idx, nsub(idx))
    for k, s in enumerate(ARM):
        say(f"  {s}: mu_fat {1000 * muf[s]:6.3f} kPa (SE x/{math.exp(se[k]):.3f}), mu_muscle {1000 * mum[s]:6.3f} kPa")

    say("fit half (odd subject numbers) and check half (even):")
    odd = [i for i in vivo if int(rows[i]["subject"][6:9]) % 2 == 1]
    even = [i for i in vivo if int(rows[i]["subject"][6:9]) % 2 == 0]
    for name, fit_i, chk_i in (("odd -> even", odd, even), ("even -> odd", even, odd)):
        muf, mum, se, idx, _ = pooled(g, rows, fit_i, sd)
        record(f"half {name.split()[0]}", "sliding", E_SKIN, muf, mum, se, idx, nsub(idx))
        say(f"  fit on {name.split()[0]} ({nsub(idx)} subjects): mu_fat {1000 * muf['UA_A']:6.3f} kPa; check on {name.split()[-1]}:")
        for s, (n, mf, pf, mm, pm, mb, pb) in predict_means(g, rows, chk_i, muf, mum).items():
            say(f"    {s} n {n}: fat measured {mf:7.1f} predicted {pf:7.1f} ({(pf / mf - 1) * 100:+5.1f} %); "
                f"bulk measured {mb:7.1f} predicted {pb:7.1f} ({(pb / mb - 1) * 100:+5.1f} %)")

    say("subgroups (recorded for personalisation, not the default):")
    groups = {"sex": lambda m: m["sex"], "age band": lambda m: age_band(float(m["age"])),
              "BMI band": lambda m: bmi_band(float(m["bmi"])), "activity": lambda m: m["activity"] or "not recorded"}
    for gname, fn in groups.items():
        for key in sorted(set(fn(subj[rows[i]["subject"]]) for i in vivo)):
            gi = [i for i in vivo if fn(subj[rows[i]["subject"]]) == key]
            if nsub(gi) < 5:
                continue
            muf, mum, se, idx, _ = pooled(g, rows, gi, sd)
            record(f"{gname}: {key}", "sliding", E_SKIN, muf, mum, se, idx, nsub(idx))
            say(f"  {gname:8s} {key:18s} subjects {nsub(idx):3d} trials {len(idx):3d}: mu_fat {1000 * muf['UA_A']:6.3f} kPa "
                f"(SE x/{math.exp(se[0]):.3f}); mu_muscle " + ", ".join(f"{s} {1000 * mum[s]:5.2f}" for s in ARM))
    yl = [i for i in vivo if subj[rows[i]["subject"]]["sex"] == "Male" and float(subj[rows[i]["subject"]]["age"]) <= 35
          and 18.5 <= float(subj[rows[i]["subject"]]["bmi"]) < 25]
    muf, mum, se, idx, _ = pooled(g, rows, yl, sd)
    record("young lean men", "sliding", E_SKIN, muf, mum, se, idx, nsub(idx))
    say(f"  young lean men (18-35 y, BMI 18.5-25) subjects {nsub(idx)}: mu_fat {1000 * muf['UA_A']:6.3f} kPa (SE x/{math.exp(se[0]):.3f})")

    say("in vitro (nine cadaver donors, same probes, arm in the fixture):")
    muf, mum, se, idx, _ = pooled(g, rows, vitro, sd_vitro)
    record("in vitro", "sliding", E_SKIN, muf, mum, se, idx, nsub(idx))
    say(f"  subjects {nsub(idx)} trials {len(idx)}: mu_fat {1000 * muf['UA_A']:6.3f} kPa (SE x/{math.exp(se[0]):.3f}); mu_muscle "
        + ", ".join(f"{s} {1000 * mum[s]:5.2f}" for s in ARM))

    # per-trial two-equation fits (the spread; noisy where the fat barely thinned)
    trial_rows = []
    for i in vivo + vitro:
        r = rows[i]
        cf, cm = float(r["c_fat_mm_per_MPa"]), float(r["c_muscle_mm_per_MPa"])
        ok = g.interp[i] is not None and cf > 0 and cm > 0
        mu = ("", "")
        if ok:
            sol = least_squares(lambda x: [g.c(i, math.exp(x[0]), math.exp(x[1]))[0] / cf - 1,
                                           g.c(i, math.exp(x[0]), math.exp(x[1]))[1] / cm - 1],
                                [math.log(0.004), math.log(0.005)], bounds=([math.log(2e-5), math.log(2e-4)], [math.log(0.13), math.log(0.4)]))
            if max(abs(v) for v in sol.fun) < 1e-3:
                mu = (f"{1000 * math.exp(sol.x[0]):.4g}", f"{1000 * math.exp(sol.x[1]):.4g}")
        trial_rows.append([r["cohort"], r["subject"], r["site"], r["probe"], r["c_fat_mm_per_MPa"], r["c_muscle_mm_per_MPa"], mu[0], mu[1]])
    with open(os.path.join(out, "r25b_trial_fit.csv"), "w", newline="") as fh:
        w = csv.writer(fh)
        w.writerow(["cohort", "subject", "site", "probe", "c_fat_mm_per_MPa", "c_muscle_mm_per_MPa", "mu_fat_kPa", "mu_muscle_kPa"])
        w.writerows(trial_rows)
    v = [float(t[6]) for t in trial_rows if t[0] == "in vivo" and t[6]]
    q = np.percentile(v, [10, 25, 50, 75, 90])
    say(f"per-trial fits (in vivo): {len(v)} of {len(vivo)} trials fit (the others: fat thinned too little or not at all); "
        f"mu_fat percentiles 10/25/50/75/90: " + ", ".join(f"{x:.2f}" for x in q) + " kPa")
    table.append({"fit": "per-trial percentiles 10/25/50/75/90 (in vivo)", "case": "sliding", "E_skin_MPa": E_SKIN,
                  "trials": len(v), "subjects": "", "mu_fat_kPa": "", "mu_fat_rel_se": "",
                  "note": " ".join(f"{x:.4f}" for x in q)})
    keys = []
    for row in table:
        for k in row:
            if k not in keys:
                keys.append(k)
    with open(os.path.join(out, "r25b_pooled_fit.csv"), "w", newline="") as fh:
        w = csv.DictWriter(fh, fieldnames=keys)
        w.writeheader()
        w.writerows(table)
    with open(os.path.join(out, "r25b_pooled_fit.txt"), "w") as fh:
        fh.write("\n".join(lines) + "\n")


if __name__ == "__main__":
    main()
