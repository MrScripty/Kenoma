"""Read pinter2010's Figure 3 (normalised elbow torque against the measured
elbow angle, mean and SEM of 11 adults) from the vector drawing in the
author's PDF, and recover Table 2's coefficient signs.

Passive round M2 (docs/plans/accurate-arm-baseline/reports/passive-m2.md).
The PDF is the author-hosted copy (closed licence); it stays in git-ignored
local/ and is passed as an argument. Nothing in it is executed: the script
inflates its content streams with zlib and reads the path coordinates of
page 4's Figure 3 (the means are polylines, the SEM bands filled polygons).

Run:  python3 -I tools/research/m2/pinter2010_fig3.py \
          local/research-data/r43a-helper/pinter2010.pdf

Checks (printed as PASS/FAIL):
  1. Table 1: the TH20 polylines' x positions are Table 1's measured angles
     (flexion 32 38 42 57 69 81 94 105 113 120; extension 20 23 31 37 49 61
     78 92 105 116), each within 1 degree.
  2. Each band (TH20: the light polygons and the overlap; TH45: the darker
     polygons and the overlap) is centred on its polyline's mean (within
     0.003), so the band is mean +/- SEM.
  3. Table 2's signs: of the 16 sign choices only (+, -, +, -) for the
     flexors peaks within the measured range near the stated 95 degrees,
     and its mean over the ten TH20 angles is about 1 (the normalisation to
     the average contraction).
"""
import itertools
import math
import re
import sys
import zlib

SQRT11 = math.sqrt(11.0)


def page_stream(path):
    with open(path, "rb") as handle:
        data = handle.read()
    for match in re.finditer(rb"stream\r?\n", data):
        start = match.end()
        end = data.find(b"endstream", start)
        try:
            text = zlib.decompress(data[start:end]).decode("latin-1")
        except zlib.error:
            continue
        if "(TH20)Tj" in text and "(normalized torque)Tj" in text:
            return text
    raise SystemExit("Figure 3's content stream not found")


def figure3(text):
    """The figure's drawing operators, from its first SEM band to the legend."""
    start = text.index("0 0 0 .15059 k")
    end = text.index("(TH20)Tj")
    return text[start:end]


def parse(ops):
    """Filled polygons (colour, subpaths) and stroked polylines (width, points)."""
    numbers, colour, width, offset = [], None, None, (0.0, 0.0)
    fills, strokes, subpath, subpaths = [], [], [], []
    for token in ops.split():
        try:
            numbers.append(float(token))
            continue
        except ValueError:
            pass
        if token == "k":
            colour = numbers[-1]
        elif token == "w":
            width = numbers[-1]
        elif token == "cm":
            offset = (numbers[-2], numbers[-1])
        elif token == "Q":
            offset = (0.0, 0.0)
        elif token == "m":
            if len(subpath) > 1:
                subpaths.append(subpath)
            subpath = [(offset[0] + numbers[-2], offset[1] + numbers[-1])]
        elif token in ("l", "c"):
            subpath.append((offset[0] + numbers[-2], offset[1] + numbers[-1]))
        elif token in ("f", "f*"):
            if len(subpath) > 1:
                subpaths.append(subpath)
            fills.append((colour, subpaths))
            subpath, subpaths = [], []
        elif token == "S":
            if len(subpath) >= 6:
                strokes.append((width, subpath))
            subpath, subpaths = [], []
        numbers = []
    return fills, strokes


# Axes (pt): both panels have 0 deg at their frame's left edge and 0.787 pt
# a degree (the 0/45/90/135 ticks); torque 0 at y 226.084 and 1 at 352.35.
PANELS = {"flexion": 171.95, "extension": 320.464}
X_PER_DEG = (242.791 - 171.95) / 90.0
Y0, Y_PER_UNIT = 226.084, 352.35 - 226.084
# Band colours as drawn: TH20 alone, TH45 alone, both.
LIGHT, DARK, BOTH = 0.15059, 0.25098, 0.36343


def crossings(subpaths, x):
    ys = []
    for points in subpaths:
        closed = points + [points[0]]
        for (x1, y1), (x2, y2) in zip(closed, closed[1:]):
            if (x1 <= x < x2) or (x2 <= x < x1):
                ys.append(y1 + (x - x1) * (y2 - y1) / (x2 - x1))
    return sorted(ys)


def band(fills, panel_x0, x, colours):
    """The band intervals of `colours` at x, within one panel."""
    intervals = []
    for colour, subpaths in fills:
        if colour is None or min(abs(colour - c) for c in colours) > 1e-4:
            continue
        xs = [p[0] for sp in subpaths for p in sp]
        if not xs or not (panel_x0 - 1 <= min(xs) <= panel_x0 + 120):
            continue
        ys = crossings(subpaths, x)
        intervals += list(zip(ys[0::2], ys[1::2]))
    return intervals


def merged(intervals, y):
    """The union of the intervals that touch, grown from the one holding y."""
    lo = hi = y
    grown = True
    while grown:
        grown = False
        for a, b in intervals:
            if a <= hi + 0.05 and b >= lo - 0.05 and (a < lo or b > hi):
                lo, hi, grown = min(lo, a), max(hi, b), True
    return lo, hi


def main():
    text = figure3(page_stream(sys.argv[1]))
    fills, strokes = parse(text)
    table1 = {
        "flexion": [32, 38, 42, 57, 69, 81, 94, 105, 113, 120],
        "extension": [20, 23, 31, 37, 49, 61, 78, 92, 105, 116],
    }
    ok = True
    print("pinter2010 Figure 3 (TH20: horizontal adduction set 20 deg; TH45: set 45 deg).")
    print("Normalised torque, mean and SEM of 11 adults; SD = SEM x sqrt(11).")
    for direction, x0 in PANELS.items():
        lines = [(w, pts) for w, pts in strokes if x0 < pts[0][0] < x0 + 118 and len(pts) == 10]
        # Each panel draws the thin TH20 polyline first, then the thick
        # (1.267 pt) TH45 one.
        if len(lines) != 2 or abs(lines[1][0] - 1.267) > 0.01:
            print(f"FAIL {direction}: {len(lines)} polylines")
            ok = False
            continue
        for (condition, own), (_, points) in zip((("TH20", LIGHT), ("TH45", DARK)), lines):
            found = [points]
            print(f"\n{direction} {condition}: angle deg | mean | SEM | SD")
            for i, (px, py) in enumerate(found[0]):
                angle = (px - x0) / X_PER_DEG
                mean = (py - Y0) / Y_PER_UNIT
                # The first and last points sit on the bands' ends: read
                # the band a hundredth of a point inside.
                inside = px + (0.01 if i == 0 else -0.01 if i == 9 else 0.0)
                parts = band(fills, x0, inside, (own, BOTH))
                if not parts:
                    print(f"FAIL no band at {angle:.1f}")
                    ok = False
                    continue
                lo, hi = merged(parts, py)
                low, high = (lo - Y0) / Y_PER_UNIT, (hi - Y0) / Y_PER_UNIT
                sem = (high - low) / 2.0
                centred = abs((low + high) / 2.0 - mean) < 0.003
                ok &= centred
                print(
                    f"  {angle:6.1f} | {mean:.3f} | {sem:.4f} | {sem * SQRT11:.3f}"
                    + ("" if centred else "  (band not centred: FAIL)")
                )
                if condition == "TH20" and abs(angle - table1[direction][i]) > 1.0:
                    print(f"FAIL Table 1 angle {table1[direction][i]} against {angle:.1f}")
                    ok = False
    print("\ncheck 1 (Table 1 angles) and check 2 (bands centred):", "PASS" if ok else "FAIL")

    # Check 3: Table 2's flexor coefficients (magnitudes as printed).
    magnitudes = (0.896, 1.31, 2.01, 0.648)
    angles = table1["flexion"]
    fitting = []
    for signs in itertools.product((1, -1), repeat=4):
        c = [s * m for s, m in zip(signs, magnitudes)]

        def torque(deg, c=c):
            x = math.radians(deg)
            return c[0] + c[1] * x + c[2] * x * x + c[3] * x ** 3

        grid = [32 + 0.5 * i for i in range(int((120 - 32) * 2) + 1)]
        values = [torque(d) for d in grid]
        peak = grid[values.index(max(values))]
        mean = sum(torque(d) for d in angles) / len(angles)
        if 90 <= peak <= 100 and min(values) > 0:
            fitting.append((signs, peak, mean, [round(torque(d), 3) for d in angles]))
    for signs, peak, mean, values in fitting:
        print(f"Table 2 flexors, signs {signs}: peak {peak:.1f} deg, mean over Table 1 {mean:.3f}")
        print(f"  at Table 1's angles: {values}")
    unique = len(fitting) == 1 and fitting[0][0] == (1, -1, 1, -1) and abs(fitting[0][2] - 1) < 0.05
    print("check 3 (Table 2's signs):", "PASS" if unique else "FAIL")
    sys.exit(0 if ok and unique else 1)


if __name__ == "__main__":
    main()
