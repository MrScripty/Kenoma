"""Hand round H2v: check the hand tests' LP answers with an independent
solver (HiGHS, through scipy's `linprog`).

The tests write their LPs when `KENOMA_LP_DUMP` names a directory
(`crates/biomech_arm/tests/common/lp.rs`, `dump`):

    KENOMA_LP_DUMP=/tmp/lps KENOMA_LP_DUMP_EVERY=10 \
        cargo test --profile measure -p biomech_arm --test hand_h2_grip \
        -- --include-ignored
    .tools/seg-env/bin/python3 -I tools/research/h2v/cross_check_lps.py \
        /tmp/lps/lps.jsonl

Each line: maximise cost . x with rows x = rhs, 0 <= x <= upper (None: no
upper bound); `x` the answer the tests accepted, or null where they found
the LP infeasible. For each LP this solves the same problem with HiGHS's
dual simplex and its interior-point method and prints a summary: how many
answers agree on the objective within 1e-7 of it (or 1e-7 absolute), the
worst disagreement, and every LP where the two disagree on feasibility.
Needs numpy and scipy (the project's seg-env has both).
"""

import json
import sys

import numpy as np
from scipy.optimize import linprog


def solve(lp, method):
    rows = np.array(lp["rows"], dtype=float)
    rhs = np.array(lp["rhs"], dtype=float)
    cost = np.array(lp["cost"], dtype=float)
    bounds = [(0.0, u) for u in lp["upper"]]
    result = linprog(
        -cost,
        A_eq=rows,
        b_eq=rhs,
        bounds=bounds,
        method=method,
        options={"primal_feasibility_tolerance": 1e-10, "dual_feasibility_tolerance": 1e-10},
    )
    if result.status == 2:
        return None
    if result.status != 0:
        raise RuntimeError(f"HiGHS ({method}) status {result.status}: {result.message}")
    return -result.fun


def main(path):
    count = 0
    agree = 0
    worst = (0.0, None)
    disagreements = []
    with open(path) as handle:
        for n, line in enumerate(handle):
            lp = json.loads(line)
            cost = np.array(lp["cost"], dtype=float)
            ours = None if lp["x"] is None else float(cost @ np.array(lp["x"], dtype=float))
            theirs = solve(lp, "highs-ds")
            ipm = solve(lp, "highs-ipm")
            count += 1
            if ours is None or theirs is None:
                if (ours is None) != (theirs is None) or (theirs is None) != (ipm is None):
                    disagreements.append((n, ours, theirs, ipm))
                else:
                    agree += 1
                continue
            scale = max(1.0, abs(theirs))
            miss = abs(ours - theirs) / scale
            if miss > worst[0]:
                worst = (miss, n)
            if miss <= 1e-7 and abs(ipm - theirs) / scale <= 1e-6:
                agree += 1
            else:
                disagreements.append((n, ours, theirs, ipm))
    print(f"{count} LPs; {agree} agree with HiGHS (dual simplex, and interior point within 1e-6)")
    print(f"worst relative difference from HiGHS's dual simplex: {worst[0]:.3e} (line {worst[1]})")
    for n, ours, theirs, ipm in disagreements[:40]:
        print(f"  line {n}: ours {ours}, HiGHS simplex {theirs}, interior point {ipm}")
    if len(disagreements) > 40:
        print(f"  ... {len(disagreements) - 40} more")


if __name__ == "__main__":
    main(sys.argv[1])
