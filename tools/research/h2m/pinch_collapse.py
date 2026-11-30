"""Hand round H2m: which balance gives way when the thumb CMC's passive
restraint is removed from the pinch LPs.

Input: the JSON files written by `hand_h2_grip.rs`'s ignored test
`export_the_pinch_balances_for_the_collapse_analysis`:

    KENOMA_PINCH_OUT=DIR cargo test --profile measure -p biomech_arm \
        --test hand_h2_grip export_the_pinch -- --ignored
    python3 tools/research/h2m/pinch_collapse.py DIR

Needs numpy and scipy (the project's seg-env has both). For each pinch it
prints:

- the largest pinch the muscles hold with no CMC restraint, with the
  CMC's passive moment fixed at its value in the posture ("posed"), and
  with one coordinate's balance dropped at a time;
- when no pinch is held, a Farkas certificate: a virtual motion dq of the
  balanced coordinates (ten; fourteen in the three-jaw chuck, hand H2p,
  which adds the middle finger) along which no muscle with any capacity lengthens
  (rows^T dq >= 0) while the pinch's load does positive work. No muscle can
  resist that motion, so no load can be held; it is the "collapse" the
  restraint must stop. The least-|dq| certificate is printed;
- the least CMC passive moment per newton of pinch that would make the
  balance feasible with every muscle unbounded (a lower bound on what the
  restraint must carry);
- each thumb muscle's capacity, peak force and fibre length.

Everything printed is derived from the model's own numbers.
"""

import json
import sys
from pathlib import Path

import numpy as np
from scipy.optimize import linprog


def largest(rows, goal, upper, offset=None, free=()):
    """Largest t with rows f + offset = t goal, 0 <= f <= upper, the
    coordinates in `free` left unbalanced (slack either way)."""
    m, n = rows.shape
    k = len(free)
    a = np.zeros((m, n + 1 + 2 * k))
    a[:, :n] = rows
    a[:, n] = -goal
    for s, r in enumerate(free):
        a[r, n + 1 + 2 * s] = 1.0
        a[r, n + 2 + 2 * s] = -1.0
    b = np.zeros(m) if offset is None else -offset
    cost = np.zeros(n + 1 + 2 * k)
    cost[n] = -1.0
    bounds = [(0.0, u) for u in upper] + [(0.0, None)] * (1 + 2 * k)
    found = linprog(cost, A_eq=a, b_eq=b, bounds=bounds, method="highs")
    return found.x[n] if found.status == 0 else None


def certificate(rows, goal):
    """Least sum |dq| with rows^T dq >= 0 and goal . dq = -1, or None."""
    m = rows.shape[0]
    found = linprog(
        np.ones(2 * m),
        A_ub=np.hstack([-rows.T, rows.T]),
        b_ub=np.zeros(rows.shape[1]),
        A_eq=np.hstack([goal, -goal])[None, :],
        b_eq=[-1.0],
        bounds=[(0.0, None)] * (2 * m),
        method="highs",
    )
    if found.status != 0:
        return None
    dq = found.x[:m] - found.x[m:]
    return dq / np.abs(dq).max()


def least_passive(rows, goal, live, row):
    """Least |p| (N m per N of pinch) with rows f + p e_row = goal, f >= 0
    on the muscles with capacity, unbounded above."""
    m, n = rows.shape
    a = np.zeros((m, n + 2))
    a[:, :n] = rows
    a[row, n] = 1.0
    a[row, n + 1] = -1.0
    cost = np.zeros(n + 2)
    cost[n:] = 1.0
    bounds = [(0.0, None) if l else (0.0, 0.0) for l in live] + [(0.0, None)] * 2
    found = linprog(cost, A_eq=a, b_eq=goal, bounds=bounds, method="highs")
    return None if found.status != 0 else found.x[n] - found.x[n + 1]


def report(path):
    d = json.loads(path.read_text())
    rows, goal = np.array(d["rows"]), np.array(d["goal"])
    upper, offset = np.array(d["upper"]), np.array(d["offset"])
    coordinates, muscles = d["coordinates"], d["muscles"]
    live = upper > 1e-9
    print(f"== {d['pinch']} pinch")
    print(
        "  posture: "
        + ", ".join(f"{c} {np.degrees(a):.1f} deg" for c, a in zip(coordinates, d["q"]))
    )
    free = largest(rows, goal, upper)
    posed = largest(rows, goal, upper, offset)
    print(f"  largest pinch, no restraint: {free:.2f} N" if free is not None else "  no restraint: none")
    print(f"  with the CMC's passive moment fixed at the posture's: {posed:.2f} N" if posed is not None else "  posed: infeasible")
    dropped = []
    for i, c in enumerate(coordinates):
        t = largest(rows, goal, upper, free=(i,))
        if t is not None and t > 1e-6:
            dropped.append(f"{c} {t:.2f}")
    print("  with one coordinate unbalanced (N): " + ", ".join(dropped))
    for i, c in enumerate(coordinates[:3]):
        print(f"  CMC passive moment in the posture, {c}: {offset[i]:+.3f} N m")
    dq = certificate(rows[:, live], goal)
    if dq is None:
        print("  no collapse motion: some load can be held")
    else:
        work = rows.T @ dq
        print(
            "  collapse motion dq (largest 1): "
            + ", ".join(f"{c} {v:+.3f}" for c, v in zip(coordinates, dq) if abs(v) > 1e-6)
        )
        print(
            "  muscles neutral along it: "
            + ", ".join(m for m, w, l in zip(muscles, work, live) if l and abs(w) < 1e-9)
        )
        print(
            "  muscles shortening along it (mm per unit): "
            + ", ".join(f"{m} {w * 1e3:.2f}" for m, w, l in zip(muscles, work, live) if l and w > 1e-9)
        )
        print(f"  the load's work along it: {-goal @ dq * 1e3:+.2f} mm per newton")
        for i, c in enumerate(coordinates[:3]):
            p = least_passive(rows, goal, live, i)
            if p is not None:
                print(f"  least passive moment about {c} alone: {p:+.4f} N m per newton of pinch")
    for j, m in enumerate(muscles):
        if "pollicis" in m:
            levers = " ".join(f"{rows[i, j] * 1e3:+6.2f}" for i in range(6))
            print(
                f"    {m:36} peak {d['peak'][j]:6.1f} N, fibres {d['fibre'][j]:.2f}, "
                f"capacity {upper[j]:6.1f} N; thumb levers (mm) {levers}"
            )


def main():
    folder = Path(sys.argv[1]) if len(sys.argv) > 1 else Path(".")
    for name in ["tip", "palmar", "key"]:
        report(folder / f"pinch_{name}.json")


if __name__ == "__main__":
    main()
