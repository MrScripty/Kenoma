#!/usr/bin/env python3
"""Digitises the brachial vein's pressure-area curves of Oue et al. 2017 (oue2017, Physiol Rep 5:e13253,
CC BY 4.0, PMC5408284) and fits the distension law of biomech::vessel::tube_law (vessels round 3,
docs/plans/accurate-arm-baseline/reports/vessels-round3.md section 2).

    oue2017_tube_law.py --fetch   download the article's figure package from Europe PMC into
                                  local/research-data/oue2017/ (git-ignored) and unpack the figures
    oue2017_tube_law.py           digitise, fit, and write
                                  reference/measurements/k_oue2017_brachial_vein_pressure_area.csv
    oue2017_tube_law.py --check   fail unless the committed CSV is exactly what this writes

The figures are checked against pinned sha256 sums before they are read (untrusted data: only pixels are read).
Needs Pillow. Run with `python3 -I`.

What is read. The brachial (deep) vein's cross-sectional area (CSA, mm2, mean of the group) against the upper-arm
cuff pressure (mmHg) during a 1 mmHg/s deflation from 60 mmHg, B-mode 5-6 cm above the elbow, every 4 mmHg from
10 to 58 mmHg:
- Fig. 2A, open squares (CON: thermoneutral rest): protocol 2, 8 men, 21.4 +/- 1.1 y, semi-recumbent;
- Fig. 3A, open squares (Rest): protocol 3, 13 healthy volunteers (3 M 10 F), 21.5 +/- 0.5 y, supine.
The paper relies on Halliwill 1999 for cuff pressure being the intravenous pressure (it did not measure it).

How. The axes were calibrated on their tick marks (pixel rows and columns below). A marker is a 9-pixel square;
its centre is read from one of its edges in a column 3-4 pixels right of the marker's centre line (off the error
bar): in Fig. 2A the open square lies under the filled one, so its bottom edge (the first dark run after the
filled square) is used, centre = edge - 4 px; in Fig. 3A it lies above, so its top edge (the first dark run
within 10 px above the last run in the column), centre = edge + 4 px. One pixel is 0.11 mm2.

The fit. The two groups are pooled by subjects (8 and 13: the mean of the measured distribution) and fitted by
least squares with A(p) = A0 + dA tanh(p / pc) + cs p, the saturating form found to follow both groups (rms below
0.1 mm2, against SE about 1 mm2); a power law (Shapiro's distension branch) does not (rms 0.3-0.5 mm2, its
exponent 2.7-3.8).
"""
import csv
import hashlib
import io
import math
import os
import pathlib
import sys
import urllib.request
import zipfile

ROOT = pathlib.Path(__file__).resolve().parents[3]
# $KENOMA_LOCAL names another `local/` folder (for example the main checkout's, from a git worktree)
LOCAL = pathlib.Path(os.environ.get("KENOMA_LOCAL") or ROOT / "local") / "research-data" / "oue2017"
OUT = ROOT / "reference" / "measurements" / "k_oue2017_brachial_vein_pressure_area.csv"
PACKAGE = "https://www.ebi.ac.uk/europepmc/webservices/rest/PMC5408284/supplementaryFiles"
FIGURES = {
    "PHY2-5-e13253-g002.jpg": "54d26012e655c16f7dbce31d36a498b5e1440d6baff44666d3bb0a42ed542d1d",
    "PHY2-5-e13253-g003.jpg": "2287ba02cb24ea7ad0eac97257bfcfca89e5bd4ab222e293834373c04eee4f2f",
}
PRESSURES = list(range(10, 62, 4))
# (file, group, subjects, condition, x of 0 mmHg, px per mmHg, y of the lowest tick, its value, px per mm2,
#  column offset, edge rule)
PANELS = (
    ("PHY2-5-e13253-g002.jpg", "Fig. 2A CON", 8, "8 M, 21.4 +/- 1.1 y, semi-recumbent, thermoneutral rest",
     47.5, 4.2167, 266.0, 4.0, 8.857, 3, "bottom"),
    ("PHY2-5-e13253-g003.jpg", "Fig. 3A Rest", 13, "3 M 10 F, 21.5 +/- 0.5 y, supine, thermoneutral rest",
     46.3, 4.17, 255.5, 4.0, 8.77, 4, "top"),
)
SCAN_TOP = 150      # pixel row above the highest marker (below the panel's legend text)


def fetch():
    LOCAL.mkdir(parents=True, exist_ok=True)
    data = urllib.request.urlopen(PACKAGE, timeout=60).read()
    with zipfile.ZipFile(io.BytesIO(data)) as z:
        for name in FIGURES:
            (LOCAL / name).write_bytes(z.read(name))
    print(f"wrote {len(FIGURES)} figures to {LOCAL}")


def runs(px, x, bottom):
    """The dark runs of column x between SCAN_TOP and the row `bottom` (excluded: the x axis)."""
    out, start = [], None
    for y in range(SCAN_TOP, bottom):
        dark = px[x, y] < 128
        if dark and start is None:
            start = y
        if not dark and start is not None:
            out.append((start, y - 1))
            start = None
    return out


def digitise(image, x0, sx, y_low, low, sy, offset, rule):
    px = image.load()
    values = []
    for p in PRESSURES:
        col = runs(px, int(round(x0 + sx * p)) + offset, int(y_low) - 1)
        if rule == "bottom":
            long_ = next(i for i, (a, b) in enumerate(col) if b - a + 1 >= 6)
            centre = col[long_ + 1][0] - 4
        else:
            last = col[-1][0]
            centre = next(a for a, _ in col if a >= last - 10) + 4
        values.append(low + (y_low - centre) / sy)
    return values


def fit(areas):
    def sse(q):
        a0, da, pc, cs = q
        if pc <= 0.5 or da <= 0 or cs < 0:
            return math.inf
        return sum((a0 + da * math.tanh(p / pc) + cs * p - a) ** 2 for p, a in zip(PRESSURES, areas))

    def nelder_mead(x0, steps, iters=6000):
        pts = [list(x0)] + [[x + (s if i == j else 0.0) for j, x in enumerate(x0)] for i, s in enumerate(steps)]
        vals = [sse(p) for p in pts]
        n = len(x0)
        for _ in range(iters):
            order = sorted(range(n + 1), key=lambda i: vals[i])
            pts, vals = [pts[i] for i in order], [vals[i] for i in order]
            c = [sum(p[k] for p in pts[:-1]) / n for k in range(n)]
            r = [2 * c[k] - pts[-1][k] for k in range(n)]
            fr = sse(r)
            if fr < vals[0]:
                e = [3 * c[k] - 2 * pts[-1][k] for k in range(n)]
                fe = sse(e)
                pts[-1], vals[-1] = (e, fe) if fe < fr else (r, fr)
            elif fr < vals[-2]:
                pts[-1], vals[-1] = r, fr
            else:
                k_ = [0.5 * (c[k] + pts[-1][k]) for k in range(n)]
                fk = sse(k_)
                if fk < vals[-1]:
                    pts[-1], vals[-1] = k_, fk
                else:
                    pts = [pts[0]] + [[0.5 * (pts[0][k] + p[k]) for k in range(n)] for p in pts[1:]]
                    vals = [vals[0]] + [sse(p) for p in pts[1:]]
        i = min(range(n + 1), key=lambda i: vals[i])
        return pts[i], vals[i]

    best = min((nelder_mead([a0, 5.0, pc, 0.01], [0.5, 1.0, 3.0, 0.005]) for a0 in (2.0, 5.0)
                for pc in (8.0, 20.0)), key=lambda t: t[1])
    return best[0], math.sqrt(best[1] / len(PRESSURES))


def build():
    from PIL import Image  # imported here so that --fetch needs no Pillow

    groups = []
    for name, group, n, cond, x0, sx, y_low, low, sy, off, rule in PANELS:
        data = (LOCAL / name).read_bytes()
        got = hashlib.sha256(data).hexdigest()
        if got != FIGURES[name]:
            sys.exit(f"{name}: sha256 {got} differs from the pinned {FIGURES[name]}; refetch with --fetch")
        image = Image.open(io.BytesIO(data)).convert("L")
        groups.append((group, n, cond, [round(v, 2) for v in digitise(image, x0, sx, y_low, low, sy, off, rule)]))
    total = sum(n for _, n, _, _ in groups)
    pooled = [round(sum(n * v[i] for _, n, _, v in groups) / total, 3) for i in range(len(PRESSURES))]
    (a0, da, pc, cs), rms = fit(pooled)
    rows = []
    for group, n, cond, values in groups + [("pooled by subjects", total, "the two groups above", pooled)]:
        for p, v in zip(PRESSURES, values):
            rows.append([f"brachial vein CSA at cuff pressure {p} mmHg", group, f"{v}", "mm2", "", "SE in figure",
                         f"{n}", cond, "Fig. 2A / 3A (digitised)", "full",
                         "B-mode 5-6 cm above the elbow; cuff deflation 1 mmHg/s; digitised by "
                         "tools/research/vessels3/oue2017_tube_law.py", "oue2017"])
    rows.append(["fit of the pooled curve: A0 + dA tanh(p/pc) + cs p", "pooled by subjects",
                 f"A0 {a0:.4f} mm2; dA {da:.4f} mm2; pc {pc:.3f} mmHg; cs {cs:.5f} mm2/mmHg", "", f"{rms:.3f}",
                 "rms of fit (mm2)", f"{total}", "10-58 mmHg", "derived", "full",
                 "biomech::vessel::tube_law::VenousTubeLaw::oue2017_brachial", "oue2017"])
    buf = io.StringIO()
    w = csv.writer(buf, lineterminator="\n")
    w.writerow(["quantity", "group", "value", "unit", "spread", "spread_type", "n", "condition", "locator",
                "read_depth", "note", "source_id"])
    w.writerows(rows)
    print(f"pooled fit: A0 {a0:.4f} mm2, dA {da:.4f} mm2, pc {pc:.3f} mmHg, cs {cs:.5f} mm2/mmHg, rms {rms:.3f}")
    for group, n, _, values in groups:
        print(f"{group} (n {n}): " + " ".join(f"{v:.2f}" for v in values))
    return buf.getvalue().encode("utf-8")


def main():
    argv = sys.argv[1:]
    if "--fetch" in argv:
        fetch()
        return
    data = build()
    if "--check" in argv:
        if not OUT.exists() or OUT.read_bytes() != data:
            sys.exit(f"--check: {OUT.relative_to(ROOT)} differs from what this script writes")
        print(f"--check: {OUT.relative_to(ROOT)} matches")
        return
    OUT.write_bytes(data)
    print(f"wrote {OUT.relative_to(ROOT)}")


if __name__ == "__main__":
    main()
