"""Hand round H2v: read the maximal-effort bars of Di Domizio, Mogk and
Keir (2008) Fig. 1 (`didomizio2008`) from the figure's pixels.

The figure is a 869 x 594 grey raster in the paper's PDF (page 3), which
stays in git-ignored `local/` (closed licence). Extract it first:

    pdfimages -png -f 3 -l 3 \
        local/research-data/r45a-helper/domizio2008/doc.pdf /tmp/dd/fig
    python3 -I tools/research/h2v/digitise_didomizio2008_fig1.py \
        /tmp/dd/fig-000.png

Needs Pillow. Prints, for the six bars of the 100 % target group (grip
force as a percentage of the subject's free neutral maximum), the bar's
mean and the top of its SD whisker, and the derived losses at 30 deg of
flexion against neutral, splinted and free.

Method:
- The y axis: the light dashed gridlines (every 10 %) and the dark axis
  line at 0 are found as rows with many grey or dark pixels; a straight
  scale runs from the 100 % gridline's centre to the axis line's (0 %);
  the other gridlines check it (each read within 0.1 %).
- The bars: in the 100 % group (x from 725 px to the right edge), the
  topmost dark pixel (grey level below 110) in each column. A bar is a run
  of columns at one top (its top edge), a narrower run at a higher top
  (its whisker's cap) and the first top again. Bars are taken left to right
  in the legend's order: Flexion, Neutral, Extension, Flexion-Splint,
  Neutral-Splint, Extension-Splint.
- A dark line's centre is half a pixel below its first row. Reading
  uncertainty: about 1 px, 0.2 % of the maximum.
"""

import sys

from PIL import Image

LABELS = [
    "Flexion",
    "Neutral",
    "Extension",
    "Flexion-Splint",
    "Neutral-Splint",
    "Extension-Splint",
]


def gridlines(px, width, height):
    """Centres (y, px) of the 10 % gridlines and the 0 % axis line."""
    rows = []
    for y in range(height):
        grey = sum(1 for x in range(70, 860) if 150 < px[x, y] < 250)
        dark = sum(1 for x in range(70, 860) if px[x, y] < 100)
        rows.append((y, grey, dark))
    # The axis line at 0 %: the row with the most dark pixels.
    axis = max(rows, key=lambda r: r[2])[0]
    # The gridlines: runs of rows with many grey pixels, above the axis,
    # clear of the bars' hatching (a gridline crosses the whole plot).
    lines = []
    run = []
    for y, grey, _ in rows:
        if y < axis - 15 and grey > 200:
            run.append(y)
        elif run:
            lines.append(sum(run) / len(run))
            run = []
    return axis, lines


def main(path):
    image = Image.open(path).convert("L")
    px = image.load()
    width, height = image.size
    axis, lines = gridlines(px, width, height)
    # The 100 % line is the highest gridline; the 0 % line the axis's
    # centre (its first dark row + 0.5).
    top = lines[0]
    zero = axis + 0.5
    scale = (zero - top) / 100.0
    print(f"axis 0 % at y {zero:.1f}, 100 % at y {top:.1f}: {scale:.3f} px per %")
    print("gridlines found (y):", ", ".join(f"{y:.1f}" for y in lines))
    for k, y in enumerate(lines):
        value = (zero - y) / scale
        print(f"  gridline {k}: {value:.2f} %")

    tops = []
    for x in range(725, width):
        first = next((y for y in range(10, axis) if px[x, y] < 110), None)
        tops.append((x, first))
    # Split into bars: runs of columns with a top.
    bars = []
    run = []
    for x, first in tops:
        if first is None:
            if run:
                bars.append(run)
                run = []
        else:
            run.append((x, first))
    if run:
        bars.append(run)
    # Adjacent bars touch, so the bars are told apart by their tops: a
    # bar is a run of columns at one top, a narrower run at a smaller top
    # (its whisker) and the same top again.
    columns = [c for b in bars for c in b]
    runs = []
    for x, first in columns:
        if runs and runs[-1][0] == first:
            runs[-1][2] = x
        else:
            runs.append([first, x, x])
    groups = []
    k = 0
    while k < len(runs):
        if k + 2 < len(runs) and abs(runs[k][0] - runs[k + 2][0]) <= 1 and runs[k + 1][0] < runs[k][0]:
            groups.append((max(runs[k][0], runs[k + 2][0]), runs[k + 1][0], runs[k][1], runs[k + 2][2]))
            k += 3
        else:
            k += 1
    if len(groups) != len(LABELS):
        raise SystemExit(f"found {len(groups)} bars, not {len(LABELS)}: {runs}")
    results = []
    for label, (bar_top, cap, lo, hi) in zip(LABELS, groups):
        mean = (zero - (bar_top + 0.5)) / scale
        upper = (zero - (cap + 0.5)) / scale
        results.append((label, mean, upper - mean))
        print(
            f"{label:17s} mean {mean:6.2f} %, SD {upper - mean:5.2f} % "
            f"(columns {lo}-{hi}, bar top y {bar_top}, cap y {cap})"
        )
    by = {label: (mean, sd) for label, mean, sd in results}
    splinted = 1.0 - by["Flexion-Splint"][0] / by["Neutral-Splint"][0]
    free = 1.0 - by["Flexion"][0] / by["Neutral"][0]
    print(f"loss at 30 deg of flexion, splinted (ratio of means): {100 * splinted:.2f} %")
    print(f"loss at 30 deg of flexion, free (ratio of means): {100 * free:.2f} %")
    # The loss's spread is not printed; with the two postures' SDs and an
    # assumed correlation r between a subject's two grips (first-order).
    for name, flex, neut in [
        ("splinted", by["Flexion-Splint"], by["Neutral-Splint"]),
        ("free", by["Flexion"], by["Neutral"]),
    ]:
        ratio = flex[0] / neut[0]
        cf = flex[1] / flex[0]
        cn = neut[1] / neut[0]
        for r in (0.0, 0.5):
            var = cf * cf + cn * cn - 2 * r * cf * cn
            print(
                f"  {name}: SD of the loss with r = {r:.1f}: "
                f"{100 * ratio * var ** 0.5:.1f} points (derived, first order)"
            )


if __name__ == "__main__":
    main(sys.argv[1])
