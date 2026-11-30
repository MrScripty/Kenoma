"""ST4 step 0: the fat's and the relaxed muscle's shear moduli fitted in the solver's own large-strain law, directly
against the MULTIS arm indentation trials (T-F3 like for like; R47a 4.4).

    <main>/.tools/seg-env/bin/python -I tools/research/st4/fit_probe.py <grid dir> [factors.csv]

<grid dir> holds `measure_every_trial` outputs (crates/biomech/tests/soft_tissue_probe.rs) for every trial on a grid
of moduli: files `grid_f<mu_fat Pa>_m<muscle scale>.csv`, run in plane strain with the solver's own parts (skin
membrane at ST4's pre-stretch, the two fat layers, muscle wedges; preload and readout as MULTIS). [factors.csv]
gives per site the three-dimensional block's compliance over the plane-strain section's, for the fat and for the
muscle (`site,fat_factor,muscle_factor`, measured by `measure_the_site_medians` in both sections at the same
moduli); without it the factors are 1 (the plane-strain fit).

Each trial's model compliances are interpolated over the grid in log space (quadratic in log mu_fat and in log
muscle scale). The objective is R25b's (`pooled_fit.py`): every trial's fat and muscle compliance, each over its
site's spread, weighted N / (2 N_sex) within its site so that the sexes count equally (the owner's rule). One mu_fat
for the four sites, one mu_muscle per site. Fits: all subjects (the default), the odd and the even halves with the
check on the other half (T-F3: each site's predicted mean fat and fat + muscle compliance within the measured mean
+/- SD, sexes equal), the objective's profile in mu_fat (identifiability), and the subgroups (sex, age band, BMI band,
activity; recorded, not defaults).

Writes `tools/research/st4/out/fit_probe.txt`.
"""
import csv
import glob
import math
import os
import re
import sys

import numpy as np
from scipy.optimize import minimize

HERE = os.path.dirname(os.path.abspath(__file__))
TRIALS = os.path.join(HERE, "..", "r25b", "out", "r25b_indent_trials.csv")
SITES = ("UA_A", "UA_P", "LA_A", "LA_P")


def read_grid(directory):
    grid = {}  # (mu_f, scale) -> {trial: (c_fat, c_muscle)}
    for path in sorted(glob.glob(os.path.join(directory, "grid_f*_m*.csv"))):
        m = re.search(r"grid_f([0-9.e+-]+)_m([0-9.e+-]+)\.csv$", os.path.basename(path))
        key = (float(m.group(1)), float(m.group(2)))
        rows = {}
        for r in csv.DictReader(open(path)):
            if r["error"] or not r["c_fat_model"]:
                continue
            rows[r["trial"]] = (float(r["c_fat_model"]), float(r["c_muscle_model"]))
        grid[key] = rows
    return grid


def lagrange(xs, x):
    """Quadratic (or linear) Lagrange weights of the nodes xs at x."""
    w = []
    for i, xi in enumerate(xs):
        v = 1.0
        for j, xj in enumerate(xs):
            if j != i:
                v *= (x - xj) / (xi - xj)
        w.append(v)
    return np.array(w)


class Model:
    def __init__(self, grid, factors):
        self.fs = sorted({k[0] for k in grid})
        self.ms = sorted({k[1] for k in grid})
        self.lf = np.log(self.fs)
        self.lm = np.log(self.ms)
        trials = None
        for rows in grid.values():
            trials = set(rows) if trials is None else trials & set(rows)
        self.trials = sorted(trials)
        # values[t, i, j, 0/1]: log compliances (fat clipped at a floor: a compliance is positive in the model).
        self.values = np.zeros((len(self.trials), len(self.fs), len(self.ms), 2))
        for i, f in enumerate(self.fs):
            for j, m in enumerate(self.ms):
                rows = grid[(f, m)]
                for t, name in enumerate(self.trials):
                    cf, cm = rows[name]
                    self.values[t, i, j] = (math.log(max(cf, 1e-3)), math.log(max(cm, 1e-3)))
        self.factors = factors

    def predict(self, index, site, mu_f, scale):
        wf = lagrange(self.lf, math.log(mu_f))
        wm = lagrange(self.lm, math.log(scale))
        v = np.einsum("i,j,ijk->k", wf, wm, self.values[index])
        ff, fm = self.factors.get(site, (1.0, 1.0))
        return math.exp(v[0]) * ff, math.exp(v[1]) * fm


def load_trials():
    out = {}
    for r in csv.DictReader(open(TRIALS)):
        if r["cohort"] != "in vivo" or r["site"] not in SITES:
            continue
        out[r["trial"]] = r
    return out


def age_band(a):
    a = float(a)
    return "18-35" if a < 36 else ("36-55" if a < 56 else "56+")


def bmi_band(b):
    b = float(b)
    return "<25" if b < 25 else ("25-30" if b < 30 else "30+")


def fit(model, meta, chosen, spreads, start=None):
    """mu_fat (Pa) and the four muscle scales minimising the objective over trials `chosen` (indices)."""
    by_site = {s: [i for i in chosen if meta[model.trials[i]]["site"] == s] for s in SITES}
    weights = {}
    for s, idx in by_site.items():
        n = len(idx)
        counts = {}
        for i in idx:
            counts[meta[model.trials[i]]["sex"]] = counts.get(meta[model.trials[i]]["sex"], 0) + 1
        for i in idx:
            weights[i] = n / (len(counts) * counts[meta[model.trials[i]]["sex"]])

    def objective(p, fixed_fat=None):
        mu_f = math.exp(p[0]) if fixed_fat is None else fixed_fat
        scales = np.exp(p[1:] if fixed_fat is None else p)
        total = 0.0
        for k, s in enumerate(SITES):
            sf, sm = spreads[s]
            for i in by_site[s]:
                r = meta[model.trials[i]]
                cf, cm = model.predict(i, s, mu_f, scales[k])
                total += weights[i] * (((cf - float(r["c_fat_mm_per_MPa"])) / sf) ** 2
                                       + ((cm - float(r["c_muscle_mm_per_MPa"])) / sm) ** 2)
        return total

    p0 = start if start is not None else np.r_[math.log(6.0e3), np.zeros(4)]
    res = minimize(objective, p0, method="Nelder-Mead",
                   options=dict(xatol=1e-4, fatol=1e-6, maxiter=6000, maxfev=12000))
    return res, objective


def site_check(model, meta, chosen, mu_f, scales):
    """Per site: predicted and measured mean fat and fat + muscle compliance (sexes equal), and the SD."""
    out = {}
    for k, s in enumerate(SITES):
        idx = [i for i in chosen if meta[model.trials[i]]["site"] == s]
        by_sex = {}
        for i in idx:
            r = meta[model.trials[i]]
            cf, cm = model.predict(i, s, mu_f, scales[k])
            by_sex.setdefault(r["sex"], []).append(
                (cf, cf + cm, float(r["c_fat_mm_per_MPa"]), float(r["c_fat_mm_per_MPa"]) + float(r["c_muscle_mm_per_MPa"])))
        means = [np.mean(v, axis=0) for v in by_sex.values()]
        mean = np.mean(means, axis=0)
        allv = np.array([x for v in by_sex.values() for x in v])
        sd_fat = math.sqrt(((allv[:, 2] - mean[2]) ** 2).sum() / (len(allv) - 1))
        sd_bulk = math.sqrt(((allv[:, 3] - mean[3]) ** 2).sum() / (len(allv) - 1))
        out[s] = (mean[0], mean[2], sd_fat, mean[1], mean[3], sd_bulk)
    return out


def main():
    directory = sys.argv[1]
    factors = {}
    if len(sys.argv) > 2:
        for r in csv.DictReader(open(sys.argv[2])):
            factors[r["site"]] = (float(r["fat_factor"]), float(r["muscle_factor"]))
    grid = read_grid(directory)
    model = Model(grid, factors)
    meta = load_trials()
    base_muscle = {}
    lines = [f"ST4 fit in the solver's law: grid mu_fat {model.fs} Pa x muscle scale {model.ms}; "
             f"{len(model.trials)} trials with every grid point; 3-D factors {factors or 'none (plane strain)'}"]
    # The muscle's modulus at scale 1, from any grid file (its scale is in its name).
    for path in sorted(glob.glob(os.path.join(directory, "grid_f*_m*.csv")))[:1]:
        scale = float(re.search(r"_m([0-9.e+-]+)\.csv$", path).group(1))
        for r in csv.DictReader(open(path)):
            base_muscle[r["site"]] = float(r["mu_muscle_Pa"]) / scale
    everyone = list(range(len(model.trials)))
    spreads = {}
    for s in SITES:
        rows = [meta[t] for t in model.trials if meta[t]["site"] == s]
        spreads[s] = (np.std([float(r["c_fat_mm_per_MPa"]) for r in rows], ddof=1),
                      np.std([float(r["c_muscle_mm_per_MPa"]) for r in rows], ddof=1))

    def report(name, idx, check=None):
        res, objective = fit(model, meta, idx, spreads)
        mu_f = math.exp(res.x[0])
        scales = np.exp(res.x[1:])
        sexes = {}
        for i in idx:
            sexes[meta[model.trials[i]]["sex"]] = sexes.get(meta[model.trials[i]]["sex"], 0) + 1
        subjects = len({meta[model.trials[i]]["subject"] for i in idx})
        muscles = " / ".join(f"{base_muscle.get(s, float('nan')) * scales[k] / 1e3:.2f}" for k, s in enumerate(SITES))
        lines.append(f"{name}: {subjects} subjects ({', '.join(f'{k} {v}' for k, v in sorted(sexes.items()))} trials), "
                     f"mu_fat {mu_f / 1e3:.2f} kPa, mu_muscle UA_A/UA_P/LA_A/LA_P {muscles} kPa, objective {res.fun:.2f}"
                     f"{'' if res.success else ' (not converged)'}")
        if check is not None:
            c = site_check(model, meta, check, mu_f, scales)
            for s in SITES:
                pf, mf, sf, pb, mb, sb = c[s]
                ok = abs(pf - mf) <= sf and abs(pb - mb) <= sb
                lines.append(f"   check {s}: fat {pf:.1f} against {mf:.1f} +/- {sf:.1f}; fat + muscle {pb:.1f} against "
                             f"{mb:.1f} +/- {sb:.1f} mm/MPa: {'within' if ok else 'OUTSIDE'}")
        return mu_f, scales, objective, res

    mu_f, scales, objective, res = report("all subjects (the default)", everyone, everyone)
    number = lambda i: int(re.search(r"MULTIS(\d+)", meta[model.trials[i]]["subject"]).group(1))
    odd = [i for i in everyone if number(i) % 2 == 1]
    even = [i for i in everyone if number(i) % 2 == 0]
    report("fit on odd subjects, checked on even", odd, even)
    report("fit on even subjects, checked on odd", even, odd)
    # The objective's profile in mu_fat (muscle refitted at each).
    lines.append("profile in mu_fat (muscle scales refitted; objective over its least):")
    for f in np.exp(np.linspace(math.log(min(model.fs)), math.log(max(model.fs)), 9)):
        r2 = minimize(lambda p: objective(p, f), res.x[1:], method="Nelder-Mead",
                      options=dict(xatol=1e-4, fatol=1e-6, maxiter=3000))
        lines.append(f"   mu_fat {f / 1e3:6.2f} kPa: objective {r2.fun:.2f} ({r2.fun - res.fun:+.2f})")
    # Subgroups (recorded for personalisation).
    groups = [("sex", lambda r: r["sex"]), ("age", lambda r: age_band(r["age"])),
              ("BMI", lambda r: bmi_band(r["bmi"])), ("activity", lambda r: r["activity"])]
    for label, key in groups:
        values = sorted({key(meta[t]) for t in model.trials})
        for v in values:
            idx = [i for i in everyone if key(meta[model.trials[i]]) == v]
            report(f"subgroup {label} {v}", idx)
    young = [i for i in everyone if meta[model.trials[i]]["sex"] == "Male" and float(meta[model.trials[i]]["age"]) <= 35
             and 18.5 <= float(meta[model.trials[i]]["bmi"]) < 25]
    report("subgroup young lean men (18-35 y, BMI 18.5-25)", young)
    text = "\n".join(lines) + "\n"
    print(text, end="")
    os.makedirs(os.path.join(HERE, "out"), exist_ok=True)
    name = "fit_probe.txt" if factors else "fit_probe_plane.txt"
    open(os.path.join(HERE, "out", name), "w").write(text)


if __name__ == "__main__":
    main()
