"""Read the bars and whiskers of naito1998 Fig. 4, 90 deg column, from a page image.

Lane LS1 (elbow flexor load sharing), 2026-11-29. The paper is a scanned PDF
(J-STAGE), kept in local/research-data/ls1/naito1998/ and not committed. Render
page 6 at 600 dpi first:

    pdftoppm -f 6 -l 6 -r 600 -png naito1998.pdf p6

then run, with only the standard library and Pillow:

    python3 -I tools/research/ls1/naito1998_fig4.py local/research-data/ls1/naito1998/p6-06.png

For each muscle panel (BL, BS, B, BR) it finds the panel's left axis, its tick
marks (every 20 %Max) and its baseline, then every bar and whisker cap as a run
of columns sharing a topmost dark pixel, and prints each run's height in %Max.
Bars come in pairs at each torque, the open (P1, prone) bar first, the hatched
(S, supine) bar second; a whisker cap is the narrow run above its bar.
Read-off error is about +/-1 %Max (one tick spacing is 120-126 pixels).
"""

import sys

from PIL import Image

PANELS = {"BL": (280, 745), "BS": (760, 1150), "B": (1160, 1620), "BR": (1630, 1975)}


def groups(rows):
    found = []
    for row in rows:
        if found and row - found[-1][-1] <= 2:
            found[-1].append(row)
        else:
            found.append([row])
    return [(g[0] + g[-1]) / 2 for g in found]


def main(path):
    image = Image.open(path).convert("L")
    width, height = image.size
    crop = image.crop((int(width * 0.60), int(height * 0.07), int(width * 0.86), int(height * 0.46)))
    w, _ = crop.size
    pixels = crop.load()

    def dark(x, y):
        return pixels[x, y] < 128

    for name, (top, bottom) in PANELS.items():
        columns = [sum(dark(x, y) for y in range(top, bottom)) for x in range(90)]
        axis = max(range(90), key=lambda x: columns[x])
        baseline = max(y for y in range(top, bottom) if sum(dark(x, y) for x in range(w)) > 400)
        ticks = groups(
            [y for y in range(top, baseline - 20) if sum(dark(x, y) for x in range(max(axis - 14, 0), axis - 2)) > 1]
        )
        spacing = (baseline - ticks[-1]) if ticks else float("nan")
        if len(ticks) >= 2:
            spacing = (ticks[-1] - ticks[0]) / (len(ticks) - 1)
        per_unit = spacing / 20.0
        print(f"{name}: axis x {axis}, baseline y {baseline}, ticks {ticks}, {per_unit:.2f} px per %Max")
        runs = []
        for x in range(axis + 5, w):
            top_dark = next((y for y in range(top, baseline - 3) if dark(x, y)), None)
            if top_dark is None:
                continue
            if runs and abs(top_dark - runs[-1][2]) <= 3 and x - runs[-1][1] <= 1:
                runs[-1][1] = x
            else:
                runs.append([x, x, top_dark])
        for start, end, y in runs:
            if end - start >= 8:
                print(f"  x {start}-{end}: {(baseline - y) / per_unit:5.1f} %Max")


if __name__ == "__main__":
    main(sys.argv[1])
