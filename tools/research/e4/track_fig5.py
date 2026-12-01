"""Follow murray2002 Fig. 5's ten triceps curves from where all ten are apart (elbow round E4).

Usage: python -I track_fig5.py <fig-000.png> <out_prefix> [seed_x]

The lead's reading (the helper read independently). The figure image stays in
git-ignored local/; only derived numbers are committed.

1. Axes from the tick marks (ticks.py): y ticks 0, -1, -2, -3 cm at rows
   2330.5, 2647.0, 2963.5, 3279.5; x ticks 20 ... 140 deg at columns 316.0 ...
   1348.5; linear least squares (residuals 0.006 mm and 0.06 deg).
2. Each pixel column's vertical ink runs inside the plot area are the
   curves' cross-sections (a line is 4 px wide at 600 ppi).
3. Ten tracks start at the seed column (32.7 deg by default), where ten runs
   of one line's width are seen, and are walked right and left. Each track
   predicts its row from a straight line fitted to its last 30 clean
   columns. Runs are given to tracks nearest first; a run of one line's width
   takes one track, a wider run as many as its width holds (a line's run
   widens by its slope times its width where it is steep). A track that
   finds no free run within 4 px shares the nearest run (two curves
   touching); while shared it keeps its prediction, held inside the run.
4. A track ends where no ink lies within 4 px of its prediction for 8
   columns, and the unconfirmed columns are removed.
Writes <prefix>_tracks.csv and <prefix>_tracks.png (local check image).
"""
import csv
import sys

import imageio.v3 as iio
import numpy as np
from PIL import Image, ImageDraw

YT = [(2330.5, 0.0), (2647.0, -1.0), (2963.5, -2.0), (3279.5, -3.0)]
XT = [(316.0, 20), (488.5, 40), (659.5, 60), (832.0, 80), (1004.0, 100), (1176.0, 120), (1348.5, 140)]
ROWS = (2600, 3230)
COLS = (330, 1200)
LW = 4
MIN_KIND = int(__import__("os").environ.get("E4_MIN_KIND", "1"))  # 1: clean columns only; 2: also shared ones


def lin(pairs):
    p = np.array(pairs, float)
    return np.polyfit(p[:, 0], p[:, 1], 1)


def runs(v, off):
    out, start = [], None
    for i, b in enumerate(v):
        if b and start is None:
            start = i
        if (not b) and start is not None:
            out.append((start + off, i - 1 + off))
            start = None
    return out


def main():
    a = iio.imread(sys.argv[1])
    ink = a if a.mean() < 0.5 else ~a
    prefix = sys.argv[2]
    seed = int(sys.argv[3]) if len(sys.argv) > 3 else 425
    ky, cy = lin(YT)
    kx, cx = lin(XT)
    r0, r1 = ROWS
    col = {x: runs(ink[r0:r1, x], r0) for x in range(*COLS)}
    rs = col[seed]
    assert len(rs) == 10 and all(b - t + 1 <= LW + 2 for t, b in rs), rs
    tracks = [{seed: ((t + b) / 2, 1)} for t, b in rs]
    for step in (+1, -1):
        alive = [True] * 10
        miss = [0] * 10
        x = seed
        while COLS[0] <= x + step < COLS[1] and any(alive):
            x += step
            R = col[x]
            cap = [max(1, round((b - t + 1 - 1) / LW)) for t, b in R]
            pred, slope = {}, {}
            for i in range(10):
                if not alive[i]:
                    continue
                pts = sorted(((u, v) for u, (v, c) in tracks[i].items() if 1 <= c <= MIN_KIND), key=lambda p: -p[0] * step)[:30]
                if len(pts) >= 6:
                    k, c0 = np.polyfit([p[0] for p in pts], [p[1] for p in pts], 1)
                    pred[i] = k * x + c0
                    slope[i] = abs(k)
                else:
                    pred[i] = pts[0][1]
                    slope[i] = 0.0
            pairs = []
            for i, yp in pred.items():
                for j, (t, b) in enumerate(R):
                    d = 0.0 if t <= yp <= b else min(abs(yp - t), abs(yp - b))
                    if d <= 4:
                        pairs.append((d, i, j))
            pairs.sort()
            got, load = {}, [0] * len(R)
            for d, i, j in pairs:
                if i in got or load[j] >= cap[j]:
                    continue
                got[i] = j
                load[j] += 1
            for d, i, j in pairs:  # touching curves: share the nearest run
                if i not in got:
                    got[i] = j
                    load[j] += 1
            for i, yp in pred.items():
                if i not in got:
                    miss[i] += 1
                    if miss[i] > 8:
                        alive[i] = False
                    tracks[i][x] = (yp, 0)
                    continue
                miss[i] = 0
                t, b = R[got[i]]
                # a single line's run is wider where the line is steep
                if load[got[i]] == 1 and b - t + 1 <= LW + 1 + slope[i] * LW:
                    tracks[i][x] = ((t + b) / 2, 1)
                else:
                    tracks[i][x] = (min(max(yp, t + LW / 2 - 0.5), b - LW / 2 + 0.5), 2)
        for i in range(10):  # drop unconfirmed columns at the ends
            for u in [u for u, (v, c) in tracks[i].items() if c == 0]:
                del tracks[i][u]
    with open(prefix + "_tracks.csv", "w", newline="") as f:
        w = csv.writer(f)
        w.writerow(["track", "x_px", "angle_deg", "y_px", "moment_arm_cm", "shared_by"])
        for i in range(10):
            for x in sorted(tracks[i]):
                y, c = tracks[i][x]
                w.writerow([i, x, f"{kx * x + cx:.2f}", f"{y:.1f}", f"{ky * y + cy:.4f}", c])
    base = np.where(ink[r0:r1, COLS[0]:COLS[1]], 190, 255).astype(np.uint8)
    im = Image.fromarray(base).convert("RGB")
    d = ImageDraw.Draw(im)
    colours = [(230, 25, 75), (60, 160, 60), (0, 100, 220), (245, 130, 48), (145, 30, 180),
               (0, 170, 170), (220, 40, 210), (120, 120, 0), (0, 0, 0), (150, 90, 30)]
    for i in range(10):
        for x, (y, c) in tracks[i].items():
            if c == 1 or x % 2 == 0:
                d.point((x - COLS[0], y - r0), fill=colours[i])
        xs = sorted(tracks[i])
        d.text((xs[0] - COLS[0] - 12, tracks[i][xs[0]][0] - r0 - 6), str(i), fill=colours[i])
        d.text((xs[-1] - COLS[0] + 3, tracks[i][xs[-1]][0] - r0 - 6), str(i), fill=colours[i])
    im.save(prefix + "_tracks.png")


if __name__ == "__main__":
    main()
