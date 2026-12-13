#!/usr/bin/env python3
"""Tissue round T26: two curl runs' step lines side by side, from their logs
(`TISSUE_VERBOSE=1`): elbow angle, the tissue's moment, the line muscles'
moment in the tissue elbow's state, and the Newton iterations of the step,
every EVERY-th step from FROM seconds on.

Usage: step_lines.py A.log B.log [FROM] [EVERY]
"""
import re
import sys

LINE = re.compile(r"^t ([0-9.]+): q ([-0-9.]+)° target ([-0-9.]+)°, moment ([-0-9.]+) \(line ([-0-9.]+)\), (\d+) solves (\d+) its")


def steps(path):
    out = {}
    for text in open(path, errors="replace"):
        m = LINE.match(text)
        if m:
            t, q, target, moment, line, _, its = m.groups()
            out[t] = (float(q), float(target), float(moment), float(line), int(its))
    return out


def main(a, b, start=0.0, every=1):
    sa, sb = steps(a), steps(b)
    common = sorted((t for t in sa if t in sb), key=float)
    common = [t for t in common if float(t) >= start][::every]
    print(f"A {a}\nB {b}")
    print("| t (s) | target | q A, B (°) | tissue moment A, B (N·m) | line moment in state A, B (N·m) | iterations A, B |")
    print("|---|---|---|---|---|---|")
    for t in common:
        qa, target, ma, la, ia = sa[t]
        qb, _, mb, lb, ib = sb[t]
        print(f"| {t} | {target:.2f} | {qa:.2f}, {qb:.2f} | {ma:.3f}, {mb:.3f} | {la:.3f}, {lb:.3f} | {ia}, {ib} |")
    ia = sum(sa[t][4] for t in common)
    ib = sum(sb[t][4] for t in common)
    print(f"iterations over these steps: A {ia}, B {ib}")


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2], float(sys.argv[3]) if len(sys.argv) > 3 else 0.0,
         int(sys.argv[4]) if len(sys.argv) > 4 else 1)
