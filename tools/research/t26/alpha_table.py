#!/usr/bin/env python3
"""Tissue round T26 (task B): the runs of `alpha.sh` as one table: for each
smallest cube weight, the first balance's and the 12 steps' counts, the 12
steps' time, step 12, and (with `T26_CONDITION`) the condition estimates.

Usage: alpha_table.py cpu|cuda VALUE...
"""
import os
import re
import statistics
import sys

sys.path.insert(0, os.path.dirname(__file__))
import pairs_table  # noqa: E402


def conditions(label):
    path = os.path.join(pairs_table.HERE, label + ".log")
    kappas, scaled = [], []
    for line in open(path):
        m = re.search(r"n (\d+), .*κ ([0-9.e+-]+); diagonal .*scaled κ ([0-9.e+-]+)", line)
        # The tissue's systems only (thousands of unknowns), not the small
        # systems other parts of the arm factorise.
        if m and int(m.group(1)) >= 5000:
            m = (None, float(m.group(2)), float(m.group(3)))
            kappas.append(m[1])
            scaled.append(m[2])
    return kappas, scaled


def main(solver, values):
    print("| Smallest weight | First balance: iterations | 12 steps: iterations | Trials | Factorisations | 12 steps | Step 12 | Condition estimates: n, median κ (largest), median scaled κ (largest) |")
    print("|---|---|---|---|---|---|---|---|")
    for value in values:
        for label in (f"alpha-{solver}-{value}", f"alpha-{solver}-{value}-condition"):
            path = os.path.join(pairs_table.HERE, label + ".log")
            if not os.path.exists(path):
                continue
            r = pairs_table.run(label)
            text = open(path).read()
            works = [line for line in text.splitlines() if line.startswith("work:")]
            first = pairs_table.number(r"iterations (\d+)", works[0]) if works else float("nan")
            kappas, scaled = conditions(label)
            cond = "–"
            if kappas:
                cond = (f"{len(kappas)}, {statistics.median(kappas):.2e} ({max(kappas):.2e}), "
                        f"{statistics.median(scaled):.2e} ({max(scaled):.2e})")
            print(f"| {value}{' (κ run)' if label.endswith('condition') else ''} | {first:.0f} | "
                  f"{r['iterations']:.0f} | {r['trials']:.0f} | {r['factorisations']:.0f} | {r['steps']:.1f} s | "
                  f"{r['angle']}°, {r['moment']} N·m | {cond} |")


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2:])
