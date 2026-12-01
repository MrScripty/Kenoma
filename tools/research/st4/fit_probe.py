"""ST4 step 0: the fat's and the relaxed muscle's shear moduli fitted in the solver's own large-strain law, directly
against the MULTIS arm indentation trials (T-F3 like for like; R47a 4.4).

    <main>/.tools/seg-env/bin/python -I tools/research/st4/fit_probe.py <base.csv> <rep grid dir> [factors.csv]

Inputs, all from `measure_every_trial` (crates/biomech_arm/tests/soft_tissue_probe.rs), in the solver's plane-strain
section with ST4's design (skin membrane at the turned pre-stretch, two fat layers at R48b's share 0.5, one at the
posterior forearm, muscle wedges; MULTIS's preload; the readout as R25b's):
- <base.csv>: every trial at one pair of moduli (mu_fat0, muscle scale 1 x the per-site values in the file);
- <rep grid dir>: three representative trials per site (its 25th, 50th and 75th centile of fat thickness) on a grid
  of moduli, files `grid_f<mu_fat Pa>_m<muscle scale>.csv`;
- [factors.csv]: per site, the three-dimensional block's compliance over the plane-strain section's at the site's
  median trial (`site,fat_factor,muscle_factor`); 1 without it.

Why a surrogate: the solves of the softest grid corners fail in 25-40 % of the trials (the flat probe's edge turns
wedges inside out), and a grid of every trial costs about 50 minutes a point. So each trial's compliance at other
moduli is its compliance at the base moduli times its site's response, the geometric mean over the three
representative trials of their compliance's ratio (fat and muscle separately), smoothed by a quadratic in log mu_fat
and log muscle scale. The three trials' spread about that mean is printed: it bounds the surrogate's error.

The objective is R25b's (`pooled_fit.py`): every trial's fat and muscle compliance, each over its site's spread,
weighted N / (2 N_sex) within its site so that the sexes count equally (the owner's rule). One mu_fat for the four
sites, one mu_muscle per site. Fits: all subjects (the default), the odd and the even halves with the check on the
other half (T-F3: each site's predicted mean fat and fat + muscle compliance within the measured mean +/- SD, sexes
equal), the objective's profile in mu_fat (identifiability), and the subgroups (sex, age band, BMI band, activity;
recorded, not defaults).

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


def read(path):
    rows = {}
    for r in csv.DictReader(open(path)):
        if r["error"] or not r["c_fat_model"]:
            rows[r["trial"]] = None
            continue
        rows[r["trial"]] = dict(site=r["site"], mu_fat=float(r["mu_fat_Pa"]), mu_muscle=float(r["mu_muscle_Pa"]),
                                c_fat=float(r["c_fat_model"]), c_muscle=float(r["c_muscle_model"]))
    return rows


def quad_terms(x, y):
    return np.array([1.0, x, y, x * x, x * y, y * y])


class Surrogate:
    """Per site: log ratio of compliance (fat, muscle) over (log mu_fat, log scale), quadratic."""

    def __init__(self, directory, mu_fat0, lines):
        grid = {}
        for path in sorted(glob.glob(os.path.join(directory, "grid_f*_m*.csv"))):
            m = re.search(r"grid_f([0-9.e+-]+)_m([0-9.e+-]+)\.csv$", os.path.basename(path))
            grid[(float(m.group(1)), float(m.group(2)))] = read(path)
        base = grid.get((mu_fat0, 1.0))
        if base is None:
            raise SystemExit(f"the representative grid needs the base point f{mu_fat0:g}_m1")
        self.coef = {}
        self.base_muscle = {}
        for site in SITES:
            names = [t for t, r in base.items() if r and r["site"] == site]
            self.base_muscle[site] = base[names[0]]["mu_muscle"] if names else float("nan")
            xs, ys, vf, vm, spread_f, spread_m, failed = [], [], [], [], [], [], 0
            for (f, s), rows in sorted(grid.items()):
                rf, rm = [], []
                for t in names:
                    r = rows.get(t)
                    if r is None:
                        failed += 1
                        continue
                    rf.append(math.log(max(r["c_fat"], 1e-3) / max(base[t]["c_fat"], 1e-3)))
                    rm.append(math.log(max(r["c_muscle"], 1e-3) / max(base[t]["c_muscle"], 1e-3)))
                if not rf:
                    continue
                xs.append(math.log(f / mu_fat0))
                ys.append(math.log(s))
                vf.append(np.mean(rf))
                vm.append(np.mean(rm))
                spread_f.append(np.ptp(rf) if len(rf) > 1 else 0.0)
                spread_m.append(np.ptp(rm) if len(rm) > 1 else 0.0)
            a = np.array([quad_terms(x, y) for x, y in zip(xs, ys)])
            cf = np.linalg.lstsq(a, np.array(vf), rcond=None)[0]
            cm = np.linalg.lstsq(a, np.array(vm), rcond=None)[0]
            res_f = np.array(vf) - a @ cf
            res_m = np.array(vm) - a @ cm
            self.coef[site] = (cf, cm)
            lines.append(f"surrogate {site}: {len(names)} trials, {len(xs)} grid points ({failed} solves failed); "
                         f"the trials' spread of log ratio, largest: fat {max(spread_f):.3f}, muscle {max(spread_m):.3f}; "
                         f"quadratic's residual, largest: fat {np.abs(res_f).max():.3f}, muscle {np.abs(res_m).max():.3f}")
        self.mu_fat0 = mu_fat0
        self.f_range = (min(k[0] for k in grid), max(k[0] for k in grid))
        self.s_range = (min(k[1] for k in grid), max(k[1] for k in grid))

    def ratio(self, site, mu_f, scale):
        t = quad_terms(math.log(mu_f / self.mu_fat0), math.log(scale))
        cf, cm = self.coef[site]
        return math.exp(t @ cf), math.exp(t @ cm)


def load_trials():
    return {r["trial"]: r for r in csv.DictReader(open(TRIALS))
            if r["cohort"] == "in vivo" and r["site"] in SITES}


def age_band(a):
    a = float(a)
    return "18-35" if a < 36 else ("36-55" if a < 56 else "56+")


def bmi_band(b):
    b = float(b)
    return "<25" if b < 25 else ("25-30" if b < 30 else "30+")


def main():
    base_path, rep_dir = sys.argv[1:3]
    factors = {}
    if len(sys.argv) > 3:
        for r in csv.DictReader(open(sys.argv[3])):
            factors[r["site"]] = (float(r["fat_factor"]), float(r["muscle_factor"]))
    meta = load_trials()
    base = read(base_path)
    mu_fat0 = next(r["mu_fat"] for r in base.values() if r)
    lines = [f"ST4 fit in the solver's law (plane-strain section; 3-D factors {factors or 'none'}); "
             f"base mu_fat {mu_fat0:g} Pa"]
    model = Surrogate(rep_dir, mu_fat0, lines)
    trials = sorted(t for t, r in base.items() if r)
    failed = sorted(t for t, r in base.items() if r is None)
    by_site_fail = {s: sum(1 for t in failed if meta[t]["site"] == s) for s in SITES}
    lines.append(f"base: {len(trials)} trials solved, {len(failed)} failed {by_site_fail} "
                 f"(failed by sex: F {sum(1 for t in failed if meta[t]['sex'] == 'Female')}, "
                 f"M {sum(1 for t in failed if meta[t]['sex'] == 'Male')})")
    spreads = {}
    for s in SITES:
        rows = [meta[t] for t in meta if meta[t]["site"] == s]
        spreads[s] = (np.std([float(r["c_fat_mm_per_MPa"]) for r in rows], ddof=1),
                      np.std([float(r["c_muscle_mm_per_MPa"]) for r in rows], ddof=1))

    def predict(t, mu_f, scales):
        s = meta[t]["site"]
        k = SITES.index(s)
        rf, rm = model.ratio(s, mu_f, scales[k])
        ff, fm = factors.get(s, (1.0, 1.0))
        return base[t]["c_fat"] * rf * ff, base[t]["c_muscle"] * rm * fm

    def fit(chosen):
        by_site = {s: [t for t in chosen if meta[t]["site"] == s] for s in SITES}
        weights = {}
        for s, ts in by_site.items():
            counts = {}
            for t in ts:
                counts[meta[t]["sex"]] = counts.get(meta[t]["sex"], 0) + 1
            for t in ts:
                weights[t] = len(ts) / (len(counts) * counts[meta[t]["sex"]])

        def objective(p, fixed=None):
            mu_f = math.exp(p[0]) if fixed is None else fixed
            scales = np.exp(p[1:] if fixed is None else p)
            total = 0.0
            for s in SITES:
                sf, sm = spreads[s]
                for t in by_site[s]:
                    cf, cm = predict(t, mu_f, scales)
                    total += weights[t] * (((cf - float(meta[t]["c_fat_mm_per_MPa"])) / sf) ** 2
                                           + ((cm - float(meta[t]["c_muscle_mm_per_MPa"])) / sm) ** 2)
            return total

        res = minimize(objective, np.r_[math.log(mu_fat0), np.zeros(4)], method="Nelder-Mead",
                       options=dict(xatol=1e-4, fatol=1e-6, maxiter=8000, maxfev=16000))
        return res, objective

    def check(chosen, mu_f, scales):
        out = []
        for s in SITES:
            by_sex = {}
            for t in chosen:
                if meta[t]["site"] != s:
                    continue
                cf, cm = predict(t, mu_f, scales)
                mf = float(meta[t]["c_fat_mm_per_MPa"])
                mm = float(meta[t]["c_muscle_mm_per_MPa"])
                by_sex.setdefault(meta[t]["sex"], []).append((cf, cf + cm, mf, mf + mm))
            mean = np.mean([np.mean(v, axis=0) for v in by_sex.values()], axis=0)
            allv = np.array([x for v in by_sex.values() for x in v])
            sd_f = math.sqrt(((allv[:, 2] - mean[2]) ** 2).sum() / (len(allv) - 1))
            sd_b = math.sqrt(((allv[:, 3] - mean[3]) ** 2).sum() / (len(allv) - 1))
            ok = abs(mean[0] - mean[2]) <= sd_f and abs(mean[1] - mean[3]) <= sd_b
            out.append(f"   check {s}: fat {mean[0]:.1f} against {mean[2]:.1f} +/- {sd_f:.1f}; fat + muscle "
                       f"{mean[1]:.1f} against {mean[3]:.1f} +/- {sd_b:.1f} mm/MPa: {'within' if ok else 'OUTSIDE'}")
        return out

    def report(name, chosen, checked=None):
        res, objective = fit(chosen)
        mu_f = math.exp(res.x[0])
        scales = np.exp(res.x[1:])
        sexes = {}
        for t in chosen:
            sexes[meta[t]["sex"]] = sexes.get(meta[t]["sex"], 0) + 1
        subjects = len({meta[t]["subject"] for t in chosen})
        edge = ""
        if not (model.f_range[0] <= mu_f <= model.f_range[1]) or any(
                not (model.s_range[0] <= s <= model.s_range[1]) for s in scales):
            edge = " (OUTSIDE the representative grid: extrapolated)"
        muscles = " / ".join(f"{model.base_muscle[s] * scales[k] / 1e3:.2f}" for k, s in enumerate(SITES))
        lines.append(f"{name}: {subjects} subjects ({', '.join(f'{k} {v}' for k, v in sorted(sexes.items()))} "
                     f"trials), mu_fat {mu_f / 1e3:.2f} kPa, mu_muscle UA_A/UA_P/LA_A/LA_P {muscles} kPa "
                     f"(scales {' / '.join(f'{s:.3f}' for s in scales)}), objective {res.fun:.2f}{edge}")
        if checked is not None:
            lines.extend(check(checked, mu_f, scales))
        return res, objective

    res, objective = report("all subjects (the default)", trials, trials)
    number = lambda t: int(re.search(r"MULTIS(\d+)", meta[t]["subject"]).group(1))
    odd = [t for t in trials if number(t) % 2 == 1]
    even = [t for t in trials if number(t) % 2 == 0]
    report("fit on odd subjects, checked on even", odd, even)
    report("fit on even subjects, checked on odd", even, odd)
    lines.append("profile in mu_fat (muscle scales refitted; objective over its least):")
    for f in np.exp(np.linspace(math.log(0.5 * model.f_range[0]), math.log(2 * model.f_range[1]), 11)):
        r2 = minimize(lambda p: objective(p, f), res.x[1:], method="Nelder-Mead",
                      options=dict(xatol=1e-4, fatol=1e-6, maxiter=4000))
        lines.append(f"   mu_fat {f / 1e3:6.2f} kPa: objective {r2.fun:.2f} ({r2.fun - res.fun:+.2f})")
    groups = [("sex", lambda r: r["sex"]), ("age", lambda r: age_band(r["age"])),
              ("BMI", lambda r: bmi_band(r["bmi"])), ("activity", lambda r: r["activity"])]
    for label, key in groups:
        for v in sorted({key(meta[t]) for t in trials}):
            report(f"subgroup {label} {v}", [t for t in trials if key(meta[t]) == v])
    young = [t for t in trials if meta[t]["sex"] == "Male" and float(meta[t]["age"]) <= 35
             and 18.5 <= float(meta[t]["bmi"]) < 25]
    report("subgroup young lean men (18-35 y, BMI 18.5-25)", young)
    text = "\n".join(lines) + "\n"
    print(text, end="")
    os.makedirs(os.path.join(HERE, "out"), exist_ok=True)
    name = "fit_probe.txt" if factors else "fit_probe_plane.txt"
    open(os.path.join(HERE, "out", name), "w").write(text)


if __name__ == "__main__":
    main()
