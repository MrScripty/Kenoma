"""Check traced Fig. 5 tracks against the ink: orphan runs (ink no track explains)
and track points off the ink.

Usage: python -I coverage.py <fig-000.png> <prefix>_tracks.csv
"""
import csv
import sys
from collections import defaultdict

import imageio.v3 as iio

a = iio.imread(sys.argv[1])
ink = a if a.mean() < 0.5 else ~a
by_x = defaultdict(list)
for r in csv.DictReader(open(sys.argv[2])):
    by_x[int(r["x_px"])].append(float(r["y_px"]))
orphans, off = [], []
for x in sorted(by_x):
    col = ink[2600:3230, x]
    rs, s = [], None
    for i, b in enumerate(col):
        if b and s is None:
            s = i
        if not b and s is not None:
            rs.append((s + 2600, i - 1 + 2600))
            s = None
    for t, b in rs:
        if not any(t - 1.5 <= y <= b + 1.5 for y in by_x[x]):
            orphans.append((x, (t + b) / 2))
    for y in by_x[x]:
        if not any(t - 1.5 <= y <= b + 1.5 for t, b in rs):
            off.append((x, y))
print(f"{len(by_x)} columns; orphan runs {len(orphans)}; track points off ink {len(off)}")


def spans(v):
    out = []
    for x, y in v:
        if out and x - out[-1][1] <= 2 and abs(y - out[-1][3]) < 6:
            out[-1][1] = x
            out[-1][3] = y
        else:
            out.append([x, x, y, y])
    return [(x0, x1, round(y0), round(y1)) for x0, x1, y0, y1 in out if x1 - x0 >= 2]


print("orphan spans (x0, x1, y0, y1):", spans(orphans))
print("off-ink spans:", spans(off))
