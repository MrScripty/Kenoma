"""Digitise White 2015, Figure 3A-B (gain and offset of grip force on load force).

White O (2015). The brain adjusts grip forces differently according to gravity and
inertia: a parabolic flight experiment. Front Integr Neurosci 9:7.
doi:10.3389/fnint.2015.00007, PMC4324077. Licence CC BY 4.0 (figures may be reused
with attribution). Registry id proposed: `white2015` (R19b).

What it does, reproducibly:

1. Reads the publisher's rendering of Figure 3 (PNG, 1973 x 2500 px) from a cache
   path, downloading it once if absent, and checks its SHA-256, so the pixels are
   the ones this round digitised.
2. Calibrates each panel's axes from its tick labels: the centre of each dark
   text block left of the y axis (and below the x axis) is a tick position; the
   tick values are the printed ones (A: 1.4 ... 0.4; B: 16 ... -4; x: masses 1-8).
   A least-squares line maps pixels to values.
3. Finds the filled disks (the means over six participants) of each frequency
   colour: a pixel within a colour distance of 60 of the disk colour counts; a
   15 x 15 window centred on a disk holds at least 60 % such pixels, which the
   3-px lines and error bars of the same colour do not reach; the best-scoring
   window in each neighbourhood is the disk's centre.
4. Assigns each disk to the nearest mass (1-8) and prints a CSV of
   panel, frequency, mass index, mass (kg, Table 1), value. The error bars (SD
   between participants) are not digitised.
5. Fits, per frequency, offset = b0 + b1 * mass (kg), and the slope of offset
   on the mass label (1-8), which it compares with the slopes the text prints
   (0.18, 0.73, 1.14, 1.41 for 0.66-1.66 Hz): the check that the digitisation
   reproduces the paper's own numbers.

Run from the repository root:

    python3 -I tools/research/grasp3/white2015_digitise.py [cache.png]

The default cache is reference/_staging/white2015/fig3.png (git-ignored). Needs
Pillow (PIL); no other third-party package.
"""

import hashlib
import os
import sys
import urllib.request

from PIL import Image

URL = (
    "https://www.frontiersin.org/api/ipx/w=2148&f=png/https://www.frontiersin.org/"
    "files/Articles/117385/xml-images/fnint-09-00007-g0003.webp"
)
SHA256 = "0828bc9e63df4da5dcd665ea041098eb1284430de44bda33e3491272e770e6a3"
DEFAULT_CACHE = os.path.join("reference", "_staging", "white2015", "fig3.png")

# Table 1 of the paper: the eight masses, kg.
MASSES = [0.235, 0.283, 0.358, 0.433, 0.508, 0.583, 0.658, 0.733]
# The disk colours (legend) and the frequencies they stand for, Hz.
COLOURS = {
    0.66: (45, 53, 151),
    1.00: (230, 25, 40),
    1.33: (25, 150, 70),
    1.66: (180, 15, 130),
}
# Printed slopes of offset on mass, N per mass step (Results, "Global effects").
PRINTED_SLOPES = {0.66: 0.18, 1.00: 0.73, 1.33: 1.14, 1.66: 1.41}

# Panel geometry, found once from this rendering (pixels): the y axis column,
# the x axis row, and the horizontal span searched; the tick values printed.
PANELS = {
    "A_gain": {
        "y_axis": 117,
        "x_axis": 751,
        "span": (100, 1000),
        "y_ticks": [1.4, 1.2, 1.0, 0.8, 0.6, 0.4],
    },
    "B_offset": {
        "y_axis": 1145,
        "x_axis": 746,
        "span": (1130, 1973),
        "y_ticks": [16, 12, 8, 4, 0, -4],
    },
}
TOP = 0  # rows searched: 0 .. x_axis


def load(path):
    if not os.path.exists(path):
        os.makedirs(os.path.dirname(path) or ".", exist_ok=True)
        request = urllib.request.Request(URL, headers={"User-Agent": "Mozilla/5.0"})
        with urllib.request.urlopen(request, timeout=60) as response:
            data = response.read()
        with open(path, "wb") as handle:
            handle.write(data)
    with open(path, "rb") as handle:
        digest = hashlib.sha256(handle.read()).hexdigest()
    if digest != SHA256:
        sys.exit(f"{path}: SHA-256 {digest}, expected {SHA256}; not the digitised rendering")
    return Image.open(path).convert("RGB")


def dark(p):
    return max(p) < 110 and max(p) - min(p) < 30


def blocks(flags):
    out, start = [], None
    for i, flag in enumerate(flags):
        if flag and start is None:
            start = i
        if not flag and start is not None:
            out.append((start + i - 1) / 2.0)
            start = None
    return out


def fit(xs, ys):
    n = len(xs)
    mx, my = sum(xs) / n, sum(ys) / n
    sxx = sum((x - mx) ** 2 for x in xs)
    b = sum((x - mx) * (y - my) for x, y in zip(xs, ys)) / sxx
    return my - b * mx, b


def calibrate(px, panel):
    ya, xa = panel["y_axis"], panel["x_axis"]
    # y tick labels: dark text 12-60 px left of the axis.
    rows = [any(dark(px[x, y]) for x in range(ya - 60, ya - 12)) for y in range(0, xa + 20)]
    centres = blocks(rows)
    ticks = panel["y_ticks"]
    if len(centres) != len(ticks):
        sys.exit(f"found {len(centres)} y labels, expected {len(ticks)}: {centres}")
    y0, y1 = fit(centres, ticks)  # value = y0 + y1 * row
    # x tick labels: dark text 15-60 px below the axis.
    lo, hi = panel["span"]
    cols = [any(dark(px[x, y]) for y in range(xa + 15, xa + 60)) for x in range(lo, hi)]
    xcentres = [lo + c for c in blocks(cols)]
    if len(xcentres) != 8:
        sys.exit(f"found {len(xcentres)} x labels, expected 8: {xcentres}")
    x0, x1 = fit(xcentres, list(range(1, 9)))  # mass index = x0 + x1 * column
    return (y0, y1), (x0, x1), centres, xcentres


def disks(px, panel, colour, half=7, share=0.6, radius2=60 ** 2):
    lo, hi = panel["span"]
    bottom = panel["x_axis"]
    width, height = hi - lo, bottom - TOP
    # Integral image of the colour mask.
    integral = [[0] * (width + 1) for _ in range(height + 1)]
    for j in range(height):
        row, above, run = integral[j + 1], integral[j], 0
        for i in range(width):
            p = px[lo + i, TOP + j]
            d = (p[0] - colour[0]) ** 2 + (p[1] - colour[1]) ** 2 + (p[2] - colour[2]) ** 2
            run += d < radius2
            row[i + 1] = above[i + 1] + run
    need = share * (2 * half + 1) ** 2
    scores = []
    for j in range(half, height - half - 1):
        for i in range(half, width - half - 1):
            s = (
                integral[j + half + 1][i + half + 1]
                - integral[j - half][i + half + 1]
                - integral[j + half + 1][i - half]
                + integral[j - half][i - half]
            )
            if s >= need:
                scores.append((s, i, j))
    scores.sort(reverse=True)
    found = []
    for s, i, j in scores:
        if all((i - a) ** 2 + (j - b) ** 2 > 18 ** 2 for _, a, b in found):
            found.append((s, i, j))
    # Refine: the centroid of the window scores within 90 % of each peak.
    out = []
    for s, i, j in found:
        near = [(w, a, b) for w, a, b in scores if (a - i) ** 2 + (b - j) ** 2 <= 9 ** 2 and w >= 0.9 * s]
        tw = sum(w for w, _, _ in near)
        out.append((lo + sum(w * a for w, a, _ in near) / tw, TOP + sum(w * b for w, _, b in near) / tw))
    return out


def main():
    path = sys.argv[1] if len(sys.argv) > 1 else DEFAULT_CACHE
    px = load(path).load()
    table = {}
    print("panel,frequency_hz,mass_index,mass_kg,value,pixel_x,pixel_y")
    for name, panel in PANELS.items():
        (y0, y1), (x0, x1), ycent, xcent = calibrate(px, panel)
        print(f"# {name}: y labels at rows {[round(c, 1) for c in ycent]}; x labels at columns {[round(c, 1) for c in xcent]}", file=sys.stderr)
        for frequency, colour in COLOURS.items():
            points = disks(px, panel, colour)
            byindex = {}
            for x, y in points:
                index = round(x0 + x1 * x)
                if 1 <= index <= 8:
                    byindex.setdefault(index, []).append((x, y))
            for index in range(1, 9):
                found = byindex.get(index, [])
                if len(found) != 1:
                    sys.exit(f"{name} {frequency} Hz mass {index}: {len(found)} disks {found}")
                x, y = found[0]
                value = y0 + y1 * y
                table[(name, frequency, index)] = value
                print(f"{name},{frequency:.2f},{index},{MASSES[index - 1]:.3f},{value:.3f},{x:.1f},{y:.1f}")
    # Check against the printed slopes of offset on mass.
    print("# offset on mass per frequency: fitted slope per mass label against printed", file=sys.stderr)
    worst = 0.0
    for frequency, printed in PRINTED_SLOPES.items():
        values = [table[("B_offset", frequency, i)] for i in range(1, 9)]
        b0, b1 = fit(MASSES, values)
        step = fit(list(range(1, 9)), values)[1]
        worst = max(worst, abs(step - printed))
        gains = [table[("A_gain", frequency, i)] for i in range(1, 9)]
        print(
            f"# {frequency:.2f} Hz: offset = {b0:.2f} + {b1:.2f} N/kg * m; per step {step:.2f} (printed {printed:.2f}); "
            f"mean gain M1-M7 {sum(gains[:7]) / 7:.3f}, M8 {gains[7]:.3f}",
            file=sys.stderr,
        )
    print(f"# largest slope difference {worst:.2f} N per step", file=sys.stderr)
    # The offset as one surface over mass and frequency, for the model:
    # offset = m * (a f + b), the form the printed slopes take (a slope on mass
    # that grows linearly with frequency) with no offset at zero mass. Least
    # squares over the 32 means.
    rows = [(m, f, table[("B_offset", f, i + 1)]) for f in COLOURS for i, m in enumerate(MASSES)]
    sxx = sum((m * f) ** 2 for m, f, _ in rows)
    sxy = sum((m * f) * m for m, f, _ in rows)
    syy = sum(m * m for m, _, _ in rows)
    sxz = sum((m * f) * v for m, f, v in rows)
    syz = sum(m * v for m, _, v in rows)
    det = sxx * syy - sxy * sxy
    a = (sxz * syy - sxy * syz) / det
    b = (sxx * syz - sxy * sxz) / det
    residual = (sum((v - m * (a * f + b)) ** 2 for m, f, v in rows) / len(rows)) ** 0.5
    gains = [table[("A_gain", f, i)] for f in COLOURS for i in range(1, 8)]
    alpha = sum(gains) / len(gains)
    print(
        f"# offset surface: offset = m (kg) * ({a:.2f} f (Hz) {b:+.2f}) N; zero below {-b / a:.2f} Hz; "
        f"RMS residual {residual:.2f} N over 32 means",
        file=sys.stderr,
    )
    print(f"# gain, mean over M1-M7 and the four frequencies: {alpha:.3f}", file=sys.stderr)
    print(
        f"# load-equivalent offset (offset / gain) per kg: {a / alpha:.2f} f {b / alpha:+.2f} N/kg",
        file=sys.stderr,
    )


if __name__ == "__main__":
    main()
