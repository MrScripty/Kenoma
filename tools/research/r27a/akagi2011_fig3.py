"""Digitise Fig. 3 of Akagi et al. 2011 (R27a): elbow-flexor CSA, thickness and width
at rest and at 30 % MVC, six levels, MRI, n 11 young men.

Source: Akagi R, Iwanuma S, Fukuoka M, Kanehisa H, Fukunaga T, Kawakami Y (2011).
J Physiol Anthropol 30(4):169-174, doi 10.2114/jpa2.30.169 (J-STAGE free access,
copyright the society; the PDF is kept git-ignored, only the digitised means are
committed as cited facts).

Usage (numpy; the PDF is untrusted, so render it with poppler and run with -I):
    pdftoppm -f 3 -l 3 -r 300 -gray akagi2011.pdf page
    python3 -I akagi2011_fig3.py page-3.pgm [out.csv]

Method (all fixed by the figure's own axes at 300 dpi):
- the y axis is the long dark column near x 1504-1509; its tick marks point inwards
  (rows where x 1510-1515 are all dark); the three x axes are the long dark rows;
- each panel's value scale is fitted by least squares through its tick rows
  (CSA 0-30 cm^2 by 5, thickness 0-6 cm by 2, width 0-9 cm by 3);
- the six sites are the x ticks (short dark columns above each x axis);
- markers are found beside each site column: rows with any dark pixel 6-13 px
  left of the column (the error bar is narrower, so only a marker reaches there)
  form runs; a run 18-32 px long is one marker, a longer run is two overlapping
  markers (centres 12 px inside each end); a marker is filled
  (rest) if the pixels 8 px either side of its centre are dark, open (30 % MVC)
  if they are light.
The error bars (SD) are not read. Reading error: the markers are about 25 px
across; a centre is good to about 1 px, i.e. 0.05 cm^2, 0.011 cm (thickness),
0.016 cm (width).
"""
import sys

import numpy as np

PANELS = (  # name, tick values top to bottom
    ("csa_cm2", (30, 25, 20, 15, 10, 5, 0)),
    ("thickness_cm", (6, 4, 2, 0)),
    ("width_cm", (9, 6, 3, 0)),
)


def load_pgm(path):
    with open(path, "rb") as fh:
        data = fh.read()
    magic, dims, maxval, rest = data.split(b"\n", 3)
    if magic != b"P5" or maxval != b"255":
        raise SystemExit("expected an 8-bit binary PGM")
    w, h = map(int, dims.split())
    return np.frombuffer(rest[: w * h], np.uint8).reshape(h, w)


def runs(idx):
    out = []
    for i in idx:
        if out and i == out[-1][1] + 1:
            out[-1][1] = i
        else:
            out.append([i, i])
    return out


def main():
    page = load_pgm(sys.argv[1])
    dark = page < 128
    h, w = dark.shape
    if len(sys.argv) > 2 and sys.argv[2] == "--dump":  # a check view: --dump x y0 y1
        xc, y0, y1 = map(int, sys.argv[3:6])
        for y in range(y0, y1):
            print(y, "".join("#" if v else "." for v in dark[y, xc - 20:xc + 21]), int(dark[y, xc - 13:xc + 14].sum()))
        return
    right = dark[:, w // 2:]
    axis_x = int(np.argmax(right.sum(0))) + w // 2
    axis_cols = [x for x in range(axis_x - 6, axis_x + 7) if right[:, x - w // 2].sum() > 0.5 * right[:, axis_x - w // 2].sum()]
    ax_r = max(axis_cols)
    tick_rows = [y for y in range(h) if dark[y, ax_r + 1:ax_r + 7].all()]
    tick_runs = [(a + b) / 2 for a, b in runs(tick_rows)]
    long_rows = [y for y in range(h) if dark[y, ax_r:ax_r + 700].sum() > 600]
    base_rows = [b for a, b in runs(long_rows)]
    if len(base_rows) != 3:
        raise SystemExit(f"expected 3 x axes, found {base_rows}")
    rows_out = []
    top = 0
    for (name, values), base in zip(PANELS, base_rows):
        ticks = [t for t in tick_runs if top < t <= base + 1][-len(values):]
        if len(ticks) != len(values):
            raise SystemExit(f"{name}: {len(ticks)} ticks for {len(values)} values")
        k, c = np.polyfit(ticks, values, 1)
        resid = np.max(np.abs(np.polyval([k, c], ticks) - values))
        xt = [x for x in range(ax_r + 8, w) if dark[base - 8:base - 3, x].all()]
        sites = [(a + b) / 2 for a, b in runs(xt)]
        if len(sites) != 6:
            raise SystemExit(f"{name}: {len(sites)} site ticks")
        top_row = ticks[0] - 30
        for s, xc in enumerate(sites):
            xc = int(round(xc))
            left = dark[:, xc - 13:xc - 5].any(1)
            cand = [y for y in range(int(top_row), base - 8) if left[y]]
            found = {}
            for a, b in runs(cand):
                length = b - a + 1
                if length < 18:
                    continue
                if length <= 27:  # one marker (24-26 rows drawn)
                    yi = (a + b) // 2
                    side = dark[yi - 1:yi + 2, xc - 9:xc - 7].all() and dark[yi - 1:yi + 2, xc + 8:xc + 10].all()
                    found.setdefault("rest" if side else "mvc30", []).append(((a + b) / 2, 0))
                else:  # two overlapping markers: type each by the fill near its own end
                    for yc, ye in ((a + 12.5, a + 4), (b - 12.5, b - 4)):
                        side = dark[ye, xc - 6:xc - 4].all() and dark[ye, xc + 5:xc + 7].all()
                        found.setdefault("rest" if side else "mvc30", []).append((yc, 1))
            if sorted(found) != ["mvc30", "rest"] or any(len(v) != 1 for v in found.values()):
                raise SystemExit(f"{name} site {s}: markers {found}")
            rest = float(np.polyval([k, c], found["rest"][0][0]))
            mvc = float(np.polyval([k, c], found["mvc30"][0][0]))
            merged = found["rest"][0][1]
            rows_out.append((name, s, rest, mvc, abs(k), resid, merged))
        top = base + 5
    lines = ["quantity,site_cm_distal_of_60pct,rest,mvc30,units_per_px,tick_fit_resid,markers_overlap"]
    for name, s, rest, mvc, upp, resid, merged in rows_out:
        lines.append(f"{name},{s},{rest:.3f},{mvc:.3f},{upp:.5f},{resid:.4f},{merged}")
    text = "\n".join(lines) + "\n"
    print(text, end="")
    if len(sys.argv) > 2:
        with open(sys.argv[2], "w") as fh:
            fh.write(text)


if __name__ == "__main__":
    main()
