#!/usr/bin/env python3
"""Lane GPU8: interleaved before/after runs (`interleaved.sh`) paired in
order: each pair's load, wall times and after/before ratios, the median
ratio, and the median of the device's and host phases' seconds per side.

Usage: paired.py PREFIX PAIRS
"""
import os
import statistics
import sys

sys.path.insert(0, os.path.dirname(__file__))
from breakdown import run  # noqa: E402

HERE = os.path.join(os.path.dirname(__file__), "..", "..", "..", "target", "gpu8")
PARTS = ["kernels", "analyses", "factorisations", "failed", "solves", "planes", "updates",
         "prepare", "sums", "plans"]


def load(label):
    lines = open(os.path.join(HERE, label + ".load")).read().splitlines()
    return [line.split("load average:")[1].split(",")[0].strip() for line in lines]


def main(prefix, pairs):
    rows = []
    print("| Pair | Load before (start, end) | Load after | 12 steps before; after | ratio | Whole run before; after | ratio |")
    print("|---|---|---|---|---|---|---|")
    for n in range(1, pairs + 1):
        b = run(os.path.join(HERE, f"{prefix}-b{n}.log"))
        a = run(os.path.join(HERE, f"{prefix}-a{n}.log"))
        rows.append((b, a))
        print(f"| {n} | {', '.join(load(f'{prefix}-b{n}'))} | {', '.join(load(f'{prefix}-a{n}'))} | "
              f"{b['steps']:.1f}; {a['steps']:.1f} s | {a['steps'] / b['steps']:.3f} | "
              f"{b['whole']:.1f}; {a['whole']:.1f} s | {a['whole'] / b['whole']:.3f} |")
    steps = statistics.median(a["steps"] / b["steps"] for b, a in rows)
    whole = statistics.median(a["whole"] / b["whole"] for b, a in rows)
    print(f"\nmedian ratio after/before: 12 steps {steps:.3f}, whole run {whole:.3f}\n")
    print("| Part (median over the runs) | Before | After |")
    print("|---|---|---|")
    for part in PARTS + ["whole", "steps"]:
        before = statistics.median(b[part] for b, _ in rows)
        after = statistics.median(a[part] for _, a in rows)
        print(f"| {part} | {before:.1f} s | {after:.1f} s |")
    busy_b = statistics.median(b["busy"] for b, _ in rows if b["busy"] is not None)
    busy_a = statistics.median(a["busy"] for _, a in rows if a["busy"] is not None)
    print(f"| card busy | {busy_b:.0f} % | {busy_a:.0f} % |")


if __name__ == "__main__":
    main(sys.argv[1], int(sys.argv[2]))
