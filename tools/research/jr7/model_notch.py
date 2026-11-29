"""Joint round 7: the seated model notch's width, profile and area, measured as notch_shape.py measures MULTIS.

Usage: python3 -I model_notch.py <elbow-seated.json> [notch_cartilage_mm]

The model's notch is the trochlea's mate: a surface of revolution of the
fitted profile r(s) (the trochlea's cartilage surface) moved out by the
clearance, between notch_along and notch_angles. Its subchondral bone lies a
notch cartilage further out (default 0.91 mm, the mean of miyamura2019's
coronoid and olecranon parts, as elbow-spec.toml). The incongruity (at most
1 mm in the depth, 2.45 mm at the edges) is left out, as the CT's bone has
its own. Prints the patch's area at the cartilage surface and at the bone,
the width in units of the groove's bone radius r0, and the medial and lateral
extents from the groove, to compare with notch_shape.py (computed here).
"""
import json
import math
import sys

d = json.load(open(sys.argv[1]))
t_notch = float(sys.argv[2]) if len(sys.argv) > 2 else 0.91
h = d["humeroulnar"]
c = h["profile_coefficients"]
ce, hw = h["profile_centre"], h["profile_half_width"]
s0, s1 = h["notch_along"]
a0, a1 = h["notch_angles"]
arc = a1 - a0
clear = h["clearance"]


def r(s):
    u = (s - ce) / hw
    return sum(ck * u ** k for k, ck in enumerate(c))


n = 2000
ds = (s1 - s0) / n
area_c = area_b = 0.0
rmin, smin = 1e9, None
for i in range(n):
    s = s0 + (i + 0.5) * ds
    slope = (r(s + 1e-6) - r(s - 1e-6)) / 2e-6
    st = math.sqrt(1 + slope * slope)
    area_c += (r(s) + clear) * st * ds * arc
    area_b += (r(s) + clear + t_notch * 1e-3) * st * ds * arc
    if r(s) < rmin:
        rmin, smin = r(s), s
r0 = rmin + clear + t_notch * 1e-3
print(f"arc {math.degrees(arc):.1f} deg; width {1e3 * (s1 - s0):.2f} mm")
print(f"patch area at the cartilage surface {1e6 * area_c:.0f} mm2, at the bone {1e6 * area_b:.0f} mm2")
print(f"groove at s = {1e3 * smin:.2f} mm, bone radius r0 {1e3 * r0:.2f} mm")
print(f"medial extent {1e3 * (smin - s0):.2f} mm ({(smin - s0) / r0:.2f} r0), lateral {1e3 * (s1 - smin):.2f} mm ({(s1 - smin) / r0:.2f} r0)")
print(f"width / r0 {(s1 - s0) / r0:.2f}; bone area / r0^2 {area_b / r0 ** 2:.2f}")
print(f"edge bone radii: medial {1e3 * (r(s0) + clear) + t_notch:.2f} mm, lateral {1e3 * (r(s1) + clear) + t_notch:.2f} mm")
