"""R25b: each arm indentation trial's model compliances on a grid of moduli (numpy, scipy).

Usage:
    <python with numpy, scipy> -I tools/research/r25b/grid_responses.py <trials.csv> <out .npz> [case]

case: sliding (the fat slides on the muscle: tied normal, free slip; default) or bonded.
For every UA and LA trial of both cohorts, layer_indent_fe.Model is built with the trial's skin,
fat and muscle thickness at the start of indentation and its probe's half-width (2 elements per
mm through the layers, 0.4 mm across under the probe; the self-checks show 2 against 4 per mm
agree to 0.2 %), and solved on a log grid of r_f = mu_fat / E_skin and r_m = mu_muscle / E_skin.
The model is homogeneous of degree one in the three moduli, so the compliance at any skin modulus
is c(mu_f, mu_m, E_s) = c(mu_f / E_s, mu_m / E_s, 1) / E_s: one grid serves every E_s.
Stored per trial and grid point: the fat's, muscle's, skin's and bulk thinning at x = 0 per mean
probe pressure (mm per MPa, at E_s = 1 MPa).
"""
import csv
import os
import sys
import time
from concurrent.futures import ProcessPoolExecutor

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import layer_indent_fe as fe  # noqa: E402

R_F = np.logspace(-4, 0, 11)       # mu_fat / E_skin
R_M = np.logspace(-3, 0.5, 9)      # mu_muscle / E_skin
WORKERS = 4


def one(args):
    """The grid of one trial (None if a layer is too thin to model)."""
    hs, hf, hm, a, case = args
    if hf < 0.3 or hm < 0.5:
        return None
    m = fe.Model(hs, hf, hm, a, fat_muscle="frictionless" if case == "sliding" else "bonded", n_per_mm=2.0, dx=0.4)
    C = np.zeros((len(R_F), len(R_M), 4))
    for i, rf in enumerate(R_F):
        for j, rm in enumerate(R_M):
            s = m.response(rf, rm, 1.0)
            C[i, j] = [s["d_fat"] / s["P"], s["d_muscle"] / s["P"], s["d_skin"] / s["P"], s["d_bulk"] / s["P"]]
    return C


def main():
    trials, out = sys.argv[1], sys.argv[2]
    case = sys.argv[3] if len(sys.argv) > 3 else "sliding"
    rows = [r for r in csv.DictReader(open(trials)) if r["site"][:2] in ("UA", "LA")]
    jobs = [(float(r["skin0_mm"]), float(r["fat0_mm"]), float(r["muscle0_mm"]), float(r["half_width_mm"]), case) for r in rows]
    C = np.full((len(rows), len(R_F), len(R_M), 4), np.nan)
    t0 = time.time()
    with ProcessPoolExecutor(WORKERS) as ex:
        for i, c in enumerate(ex.map(one, jobs, chunksize=4)):
            if c is not None:
                C[i] = c
            if i % 40 == 0:
                print(i, len(rows), f"{time.time() - t0:.0f} s", flush=True)
    np.savez_compressed(out, C=C, R_F=R_F, R_M=R_M, subject=np.array([r["subject"] for r in rows]),
                        site=np.array([r["site"] for r in rows]), cohort=np.array([r["cohort"] for r in rows]),
                        case=np.array(case))
    print("wrote", out)
    # interpolation check: 20 random points of 5 trials, direct solve against the cubic interpolation
    from scipy.interpolate import RegularGridInterpolator
    rng = np.random.default_rng(1)
    worst = 0.0
    for i in rng.choice([k for k in range(len(rows)) if not np.isnan(C[k]).any()], 5, replace=False):
        m = fe.Model(*jobs[i][:4], fat_muscle="frictionless" if case == "sliding" else "bonded", n_per_mm=2.0, dx=0.4)
        f = RegularGridInterpolator((np.log(R_F), np.log(R_M)), np.log(C[i, :, :, 0]), method="cubic")
        for _ in range(4):
            lf, lm = rng.uniform(np.log(R_F[1]), np.log(R_F[-2])), rng.uniform(np.log(R_M[1]), np.log(R_M[-2]))
            s = m.response(np.exp(lf), np.exp(lm), 1.0)
            worst = max(worst, abs(np.exp(f([[lf, lm]])[0]) / (s["d_fat"] / s["P"]) - 1))
    print(f"interpolation check: largest relative error of the fat compliance {worst:.4f}")


if __name__ == "__main__":
    main()
