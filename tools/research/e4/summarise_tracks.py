"""Summarise traced Fig. 5 tracks: extent, values at 10-degree steps, coincident pairs.

Usage: python -I summarise_tracks.py <prefix>_tracks.csv
"""
import csv
import sys
from collections import defaultdict

import numpy as np

rows = list(csv.DictReader(open(sys.argv[1])))
tr = defaultdict(list)
for r in rows:
    tr[int(r["track"])].append((float(r["angle_deg"]), float(r["moment_arm_cm"]), int(r["shared_by"])))
angles = list(range(30, 121, 10))
for i in sorted(tr):
    p = np.array(sorted(tr[i]))
    vals = [np.interp(a, p[:, 0], p[:, 1]) if p[0, 0] - 0.5 <= a <= p[-1, 0] + 0.5 else float("nan") for a in angles]
    shared = (p[:, 2] > 1).mean()
    print(f"track {i}: {p[0, 0]:.1f}..{p[-1, 0]:.1f} deg, shared {shared:.0%}, peak {p[:, 1].min():.3f} at {p[p[:, 1].argmin(), 0]:.0f}: "
          + " ".join(f"{v:.2f}" for v in vals))
# coincidence: pairs within 0.01 cm over > 5 degrees
for i in sorted(tr):
    for j in sorted(tr):
        if j <= i:
            continue
        a = dict((round(x, 1), y) for x, y, _ in tr[i])
        b = dict((round(x, 1), y) for x, y, _ in tr[j])
        common = [k for k in a if k in b and abs(a[k] - b[k]) < 0.012]
        if len(common) > 40:
            print(f"tracks {i} and {j} coincide over {len(common)} columns ({min(common)}..{max(common)} deg)")

# kinks: a track that bounced off another at a crossing changes slope abruptly
for i in sorted(tr):
    p = np.array(sorted(tr[i]))
    x, y = p[:, 0], p[:, 1]
    flags = []
    for k in range(25, len(x) - 25, 5):
        sl = np.polyfit(x[k - 25:k], y[k - 25:k], 1)[0]
        sr = np.polyfit(x[k:k + 25], y[k:k + 25], 1)[0]
        if abs(sl - sr) > 0.004:  # cm per degree, over about 3 degrees
            flags.append((round(x[k], 1), round(sl - sr, 4)))
    if flags:
        print(f"track {i} slope jumps:", flags[:12])
