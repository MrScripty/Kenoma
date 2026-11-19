"""How well walls.py's measurement recovers a known wall: synthetic tubes.

Usage: python3 -I selftest.py

Standard library only. Each case is an elliptical tube (outer semi-axes a, b;
a uniform wall t measured along the outline's normal), tilted by an angle
about the slice's y axis and cut by an axial slice, rendered at the CT's
pixel size with a Gaussian blur of the stated FWHM (the scanner's in-plane
resolution; MULTIS does not state it: 0.6-1.2 mm is typical of clinical CT,
judgement). Cortex 1600 HU, marrow -50 HU, soft tissue 40 HU. walls.py's
segmentation and `measure` are run on it with the tilt it would fit, and
the perimeter-weighted ray wall and the model-equivalent wall t_eq are
compared with t.
"""
import array
import math
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import walls  # noqa: E402

CORTEX, MARROW, TISSUE = 1600.0, -50.0, 40.0


def inside_ellipse(x, y, a, b):
    return (x / a) ** 2 + (y / b) ** 2 <= 1.0


def render(n, px, a, b, t, tilt_deg, fwhm, sub=4):
    """An axial slice through a tube tilted about y: n x n pixels of px mm."""
    c = math.cos(math.radians(tilt_deg))
    image = [0.0] * (n * n)
    # Inner outline: the outer ellipse offset inward by t, approximated by
    # semi-axes a - t, b - t (exact offset curves of an ellipse are not
    # ellipses; the cross-section area is computed from the same rule below).
    ai, bi = a - t, b - t
    for j in range(n):
        for i in range(n):
            acc = 0.0
            for sj in range(sub):
                for si in range(sub):
                    x = (i + (si + 0.5) / sub - n / 2) * px
                    y = (j + (sj + 0.5) / sub - n / 2) * px
                    xt = x * c  # the true section's coordinate along the tilt
                    if inside_ellipse(xt, y, a, b):
                        acc += MARROW if inside_ellipse(xt, y, ai, bi) else CORTEX
                    else:
                        acc += TISSUE
            image[j * n + i] = acc / (sub * sub)
    sigma = fwhm / (2 * math.sqrt(2 * math.log(2))) / px
    radius = int(math.ceil(3 * sigma))
    kernel = [math.exp(-0.5 * (k / sigma) ** 2) for k in range(-radius, radius + 1)]
    total = sum(kernel)
    kernel = [k / total for k in kernel]
    for axis in (0, 1):
        out = [0.0] * (n * n)
        for j in range(n):
            for i in range(n):
                s = 0.0
                for k, w in enumerate(kernel):
                    d = k - radius
                    ii, jj = (i + d, j) if axis == 0 else (i, j + d)
                    ii, jj = min(max(ii, 0), n - 1), min(max(jj, 0), n - 1)
                    s += w * image[jj * n + ii]
                out[j * n + i] = s
        image = out
    return image


def true_wall_area(a, b, t):
    return math.pi * (a * b - (a - t) * (b - t))


def main():
    cases = [
        # pixel, a, b, t, tilt, fwhm
        (0.33, 7.0, 6.0, 3.0, 0.0, 0.6),
        (0.33, 7.0, 6.0, 3.0, 0.0, 1.0),
        (0.33, 7.0, 6.0, 2.0, 0.0, 1.0),
        (0.33, 7.0, 6.0, 1.5, 0.0, 1.0),
        (0.33, 8.0, 5.5, 3.0, 15.0, 1.0),
        (0.55, 8.0, 6.0, 3.0, 10.0, 1.2),
        (0.55, 8.0, 6.0, 2.0, 10.0, 1.2),
        (0.33, 12.0, 10.0, 4.0, 10.0, 1.0),
    ]
    print("pixel  a     b    t    tilt  fwhm | ray wall  t_eq  (true t; ring-equivalent t of the drawn area)")
    for px, a, b, t, tilt, fwhm in cases:
        n = int(2 * (max(a, b) + 5) / px)
        img = render(n, px, a, b, t, tilt, fwhm)
        vol = array.array("h", [int(round(v)) for v in img])
        walls.NX[0] = n
        pieces = walls.slice_pieces(vol, 0, n, n, 1.0, 0.0, walls.SEGMENT_HU, px * px)
        piece = max(pieces, key=lambda p: p["area"])
        cos_t = math.cos(math.radians(tilt))
        m = walls.measure(vol, 0, n, n, 1.0, 0.0, piece, px, (1.0, 0.0, cos_t))
        # The model-equivalent wall of the drawn tube: P t - pi t^2 = A_c.
        p_outer = math.pi * (3 * (a + b) - math.sqrt((3 * a + b) * (a + 3 * b)))
        a_c = true_wall_area(a, b, t)
        t_true_eq = (p_outer - math.sqrt(p_outer ** 2 - 4 * math.pi * a_c)) / (2 * math.pi)
        print(f"{px:.2f}  {a:4.1f}  {b:4.1f}  {t:3.1f}  {tilt:4.1f}  {fwhm:.1f} | "
              f"{m['wall_mean']:.2f}      {m['t_eq']:.2f}  ({t:.2f}; {t_true_eq:.2f})")


if __name__ == "__main__":
    main()
