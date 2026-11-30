#!/usr/bin/env python3
"""Own-mesh stage 4a: joint round 17's fit of the forearm axis's distal point, by a fine scan (numpy).

    KENOMA_BONES=models/arm/variants/mean-bones/fit-inputs/world .tools/opensim-env/bin/python3 -I \
        tools/research/ownmesh4/druj_axis_scan.py [STEP_MM]

The same candidate, residuals and misfit as `../jr17/druj_axis.py` (matsuki2010's offset and translation, the
contact's spread through rotation). On the mean bones that script's Gauss-Newton steps (no line search) end at a
worse misfit than they start from (`out_druj_axis_fit_mean.txt`: 26.85 -> 43.08): the bone space read on the sampled
notch is not smooth enough for its finite differences. Its own `--grid` (1 mm; `out_druj_axis_grid_mean.txt`) finds
the least misfit at (0, -1) mm; this scans STEP_MM (default 0.25) about the grid's least, 2 mm either way, and prints
the least misfit's move (dorsal, radial mm from the builder's axis).
"""
import os
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "jr17"))
import druj_axis as DA  # noqa: E402


def main():
    step = float(sys.argv[1]) if len(sys.argv) > 1 else 0.25
    c = DA.Candidate()
    coarse = [(float(z @ z), dr, rr) for dr in np.arange(-3.0, 3.01, 1.0) for rr in np.arange(-3.0, 3.01, 1.0)
              for z in [c.residuals(c.evaluate(dr, rr))]]
    _, d0, r0 = min(coarse)
    print(f"1 mm grid: least misfit {min(coarse)[0]:.2f} at dorsal {d0:+.2f}, radial {r0:+.2f}")
    rows = []
    for dr in np.arange(d0 - 2.0, d0 + 2.0 + 1e-9, step):
        for rr in np.arange(r0 - 2.0, r0 + 2.0 + 1e-9, step):
            z = c.residuals(c.evaluate(dr, rr))
            rows.append((float(z @ z), dr, rr))
    rows.sort()
    for misfit, dr, rr in rows[:5]:
        print(f"scan {step} mm: misfit {misfit:.2f} at dorsal {dr:+.2f}, radial {rr:+.2f}")
    print("least:")
    DA.show(c, rows[0][1], rows[0][2])
    print("as built (no move):")
    DA.show(c, 0.0, 0.0)


if __name__ == "__main__":
    main()
