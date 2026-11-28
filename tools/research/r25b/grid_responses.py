"""R25b: each arm indentation trial's model compliances on a grid of moduli (numpy, scipy).

Usage:
    <python with numpy, scipy> -I tools/research/r25b/grid_responses.py <trials.csv> <out .npz> [case]
    <python with numpy, scipy> -I tools/research/r25b/grid_responses.py check <trials.csv> <grid .npz> <case>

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


def scaled(C, R_F, R_M):
    """The grid's compliances times the modulus each mostly depends on (smooth, bounded; the fat's
    compliance crosses zero at a stiff-fat, soft-muscle corner, where the fat bends instead of
    thinning): q_fat = c_fat r_f, q_muscle = c_muscle r_m, q_skin = c_skin, q_bulk = c_bulk r_m."""
    q = C.copy()
    q[..., 0] *= R_F[:, None]
    q[..., 1] *= R_M[None, :]
    q[..., 3] *= R_M[None, :]
    return q


def check(trials, path, case):
    """Direct solves at 20 random points of 5 trials against the cubic interpolation of the grid."""
    from scipy.interpolate import RegularGridInterpolator
    z = np.load(path, allow_pickle=False)
    C, R_F, R_M = z["C"], z["R_F"], z["R_M"]
    rows = [r for r in csv.DictReader(open(trials)) if r["site"][:2] in ("UA", "LA")]
    rng = np.random.default_rng(1)
    worst = [0.0] * 4
    for i in rng.choice([k for k in range(len(rows)) if not np.isnan(C[k]).any()], 5, replace=False):
        r = rows[i]
        m = fe.Model(float(r["skin0_mm"]), float(r["fat0_mm"]), float(r["muscle0_mm"]), float(r["half_width_mm"]),
                     fat_muscle="frictionless" if case == "sliding" else "bonded", n_per_mm=2.0, dx=0.4)
        q = scaled(C[i], R_F, R_M)
        f = [RegularGridInterpolator((np.log(R_F), np.log(R_M)), q[:, :, k], method="cubic") for k in range(4)]
        for _ in range(4):
            lf, lm = rng.uniform(np.log(1e-3), np.log(0.3)), rng.uniform(np.log(5e-3), np.log(1.0))
            s = m.response(np.exp(lf), np.exp(lm), 1.0)
            direct = [s["d_fat"] / s["P"], s["d_muscle"] / s["P"], s["d_skin"] / s["P"], s["d_bulk"] / s["P"]]
            div = [np.exp(lf), np.exp(lm), 1.0, np.exp(lm)]
            for k in (0, 1, 3):
                worst[k] = max(worst[k], abs(f[k]([[lf, lm]])[0] / div[k] / direct[k] - 1))
    print(f"interpolation check ({case}): largest relative error, fat {worst[0]:.4f}, muscle {worst[1]:.4f}, bulk {worst[3]:.4f}"
          " (mu_fat 0.13-39 kPa, mu_muscle 0.65-130 kPa at skin E 0.13 MPa)")


if __name__ == "__main__":
    if sys.argv[1] == "check":
        check(sys.argv[2], sys.argv[3], sys.argv[4])
    else:
        main()
