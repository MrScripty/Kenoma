#!/usr/bin/env python3
"""Lane GPU9: the largest node distance between two state dumps
(`SOLVER_DUMP`, lines `body x y z`), file by file, in millimetres.

Usage: dump_diff.py DIR_A DIR_B
"""
import math
import os
import sys


def points(path):
    out = []
    for line in open(path):
        parts = line.split()
        # Only the nodes' lines (`body x y z`); the energy and joint lines
        # are named.
        if len(parts) == 4 and parts[0].isdigit():
            out.append(tuple(float(v) for v in parts[1:4]))
    return out


a, b = sys.argv[1], sys.argv[2]
worst = 0.0
for name in sorted(os.listdir(a)):
    pa, pb = points(os.path.join(a, name)), points(os.path.join(b, name))
    if len(pa) != len(pb):
        print(f"{name}: {len(pa)} against {len(pb)} points")
        continue
    largest = max((math.dist(p, q) for p, q in zip(pa, pb)), default=0.0)
    worst = max(worst, largest)
    print(f"{name}: largest node distance {largest * 1000:.3e} mm")
print(f"largest of all: {worst * 1000:.3e} mm")
