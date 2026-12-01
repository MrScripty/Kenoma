"""Read murray2002 Fig. 4's triceps points (open circles) against humerus and ulna length.

Usage: python -I fig4_points.py <fig4-000.png>

Fig. 4 (p. 24) plots each specimen's peak moment arm against its bone
lengths; Table 1 (p. 20) gives each specimen's sex and lengths. Matching
the two gives each arm's triceps peak with its sex. The figure image stays in
local/; this prints the circle centres in data units.
Axis calibration: tick marks found as ink runs beside each panel's axes.
"""
import sys

import imageio.v3 as iio
import numpy as np
from scipy import ndimage

a = iio.imread(sys.argv[1])
ink = a if a.mean() < 0.5 else ~a


def runs(v, off):
    out, start = [], None
    for i, b in enumerate(v):
        if b and start is None:
            start = i
        if (not b) and start is not None:
            out.append(((start + i - 1) / 2 + off, i - start))
            start = None
    return out


def panel(name, axis_x, zero_y, x_axis_y, xlo, xhi, ylo, yhi, xticks, yticks):
    # y ticks: short runs just left or right of the y axis
    ycands = []
    for dx in (-8, 8):
        ycands += [c for c, w in runs(ink[ylo:yhi, axis_x + dx], ylo) if w < 12]
    yt = sorted(set(round(c) for c in ycands))
    xcands = []
    for dy in (-8, 8):
        xcands += [c for c, w in runs(ink[x_axis_y + dy, xlo:xhi], xlo) if w < 12]
    xt = sorted(set(round(c) for c in xcands))
    print(f"{name}: y tick rows {yt}; x tick columns {xt}")
    return yt, xt


def circles(y0, y1, x0, x1):
    lab, n = ndimage.label(ink[y0:y1, x0:x1])
    out = []
    for k, sl in enumerate(ndimage.find_objects(lab), start=1):
        h = sl[0].stop - sl[0].start
        w = sl[1].stop - sl[1].start
        if 25 <= h <= 60 and 25 <= w <= 60 and abs(h - w) <= 6:
            out.append(((sl[1].start + sl[1].stop - 1) / 2 + x0, (sl[0].start + sl[0].stop - 1) / 2 + y0, w, h))
    return sorted(out)


def rings(y0, y1, x0, x1, radius=20.0, thick=2.5):
    """Open circles by matching a ring template (the regression line runs
    through some circles, so connected components cannot separate them)."""
    from scipy.signal import fftconvolve

    r = int(radius + thick + 2)
    yy, xx = np.mgrid[-r:r + 1, -r:r + 1]
    d = np.hypot(yy, xx)
    ring = (np.abs(d - radius) <= thick).astype(float)
    inner = (d < radius - thick - 1.5).astype(float)
    sub = ink[y0:y1, x0:x1].astype(float)
    score = fftconvolve(sub, ring[::-1, ::-1], mode="same") / ring.sum() \
        - fftconvolve(sub, inner[::-1, ::-1], mode="same") / inner.sum()
    found = []
    s = score.copy()
    while True:
        k = np.unravel_index(np.argmax(s), s.shape)
        if s[k] < float(__import__("os").environ.get("E4_RING_MIN", "0.55")):
            break
        found.append((k[1] + x0, k[0] + y0, round(float(s[k]), 2)))
        s[max(0, k[0] - 30):k[0] + 31, max(0, k[1] - 30):k[1] + 31] = -1
    return sorted(found)


def to_data(px, py, xt, yt):
    kx, cx = np.polyfit([p for p, _ in xt], [v for _, v in xt], 1)
    ky, cy = np.polyfit([p for p, _ in yt], [v for _, v in yt], 1)
    return kx * px + cx, ky * py + cy


def main():
    # tick positions found by panel() (printed), paired with their labels
    panel("humerus panel", 196, 1993, 1993, 150, 1967, 1300, 2700, None, None)
    panel("ulna panel", 2226, 2023, 2023, 2150, 3934, 1300, 2700, None, None)
    hx = [(196, 26), (750, 30), (1304, 34), (1858, 38)]
    hy = [(1428, 4), (1708.5, 2), (1992.5, 0), (2273.5, -2), (2554, -4)]
    ux = [(2226, 20), (2762, 24), (3298, 28), (3834, 32)]
    uy = [(1484, 4), (1752, 2), (2023, 0), (2291.5, -2), (2559.5, -4)]
    for name, box, xt, yt in (("humerus length", (2100, 2500, 240, 1400), hx, hy),
                              ("ulna length", (2120, 2500, 2260, 3500), ux, uy)):
        print(f"triceps against {name} (bone cm, peak cm, match score):")
        for px, py, sc in rings(*box):
            bx, my = to_data(px, py, xt, yt)
            print(f"   {bx:6.2f} {my:6.2f}  ({px}, {py}, {sc})")


if __name__ == "__main__":
    main()
