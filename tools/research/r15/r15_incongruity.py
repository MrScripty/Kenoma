#!/usr/bin/env python3
"""A trochlear notch with Eckstein's measured incongruity on an elastic foundation: contact against load.

Report R15 (docs/plans/accurate-arm-baseline/reports/r15-radial-head-dish.md), section 4.

Question. If the seated notch is given the measured front-and-back incongruity, does the model's own
cartilage stiffness (elastic foundation, confined modulus 12.86 MPa over the combined 1.87 mm, as
models/arm/elbow-seated.json and cartilage-build-report.md) reproduce how the measured contact grows
with load?

Inputs, all printed numbers from papers (no data files):
- eckstein1993 (read in full; LMU open-access copy, see the report): group a (divided cartilage,
  8 of 15 specimens, 60-93 y, formalin-fixed, 90 deg flexion, load through the notch's centre),
  10 N: joint space < 0.3 mm ventrally and dorsally; in the depth of the notch 1.0 mm in the centre,
  2.3 mm medially and 2.6 mm laterally. 640 N: the contact areas merge in the centre; 1.4 mm medially
  and 0.9 mm laterally remain.
- eckstein1994 (read in full; LMU open-access copy): 16 specimens (8 M, 8 F, 78.3 y, formalin), 90 deg,
  10-1280 N. Group A: at 80 N contact most often in the segments 30-80 deg and 130-170 deg
  (0 = coronoid tip, 180 = olecranon tip); at 1280 N contact from 20 to 180 deg in every specimen;
  contact fraction about 10 % at 10 N rising to 73 % at 1280 N (group B: 9 % to 64 %).
- Model: confined modulus 12.86 MPa (E 6 MPa, nu 0.4) over 1.87 mm; notch face 710 mm^2
  (cartilage-build-report.md), taken here as a 180 deg arc of radius 11 mm (chosen) and 20.5 mm wide.

Gap model (constructed shape, measured magnitudes; ours):
  g_theta(theta) = min(0.3 ((theta - 55)/25)^2, 0.3 ((theta - 150)/20)^2, 1.0)  [mm]
     (zero at the middles of the 80 N contact sectors, 0.3 mm at their edges, capped at the 1.0 mm
     central space)
  g(theta, s) = g_theta(theta) (1 + 1.45 (2 s / w)^2)
     (the depth's medial/lateral space, mean of 2.3 and 2.6 = 2.45 mm, is 1.45 above the centre's 1.0;
     the excess scales with g_theta, so the ventral and dorsal parts stay below about 0.3 mm)
Mechanics: rigid trochlea translated in the sagittal plane by (u, v); penetration at a notch point
  (u, v) . n(theta) - g, pressure k * penetration where k = 12.86 MPa / 1.87 mm; the load is along
  the bisector (theta = 90 deg) and the tangential force is balanced (2-D Newton).

    python3 -I tools/research/r15/r15_incongruity.py

Exits 1 if a computed value differs from the report's printed one.
"""
import math
import os
import sys

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "r14"))
import arith  # noqa: E402

R = 11.0  # mm, chosen
AREA = 710.0  # mm^2, cartilage-build-report.md
W = AREA / (math.pi * R)  # mm
M = 12.86  # MPa, confined modulus of E 6 MPa, nu 0.4
H = 1.87  # mm, combined thickness
NT, NS = 360, 41


def g_theta(th):
    return min(0.3 * ((th - 55.0) / 25.0) ** 2, 0.3 * ((th - 150.0) / 20.0) ** 2, 1.0)


def grid():
    pts = []
    dA = (math.pi * R / NT) * (W / NS)
    for i in range(NT):
        th = (i + 0.5) * 180.0 / NT
        # n: unit vector from the trochlea's centre to the notch point; bisector (90 deg) = +y
        a = math.radians(th - 90.0)
        n = (math.sin(a), math.cos(a))
        for j in range(NS):
            s = -W / 2 + (j + 0.5) * W / NS
            pts.append((th, s, n, g_theta(th) * (1.0 + 1.45 * (2 * s / W) ** 2)))
    return pts, dA


def forces(pts, dA, k, u, v):
    fx = fy = 0.0
    kxx = kxy = kyy = 0.0
    area = 0.0
    for th, s, n, g in pts:
        pen = u * n[0] + v * n[1] - g
        if pen > 0:
            p = k * pen
            fx += p * n[0] * dA
            fy += p * n[1] * dA
            kxx += k * n[0] * n[0] * dA
            kxy += k * n[0] * n[1] * dA
            kyy += k * n[1] * n[1] * dA
            area += dA
    return fx, fy, kxx, kxy, kyy, area


def solve(pts, dA, k, F):
    """Translation (u, v) with notch force (0, F); simple damped Newton from a small start."""
    u, v = 0.0, 0.01
    for _ in range(200):
        fx, fy, kxx, kxy, kyy, area = forces(pts, dA, k, u, v)
        rx, ry = fx - 0.0, fy - F
        if abs(rx) < 1e-6 * max(F, 1) and abs(ry) < 1e-6 * max(F, 1):
            break
        det = kxx * kyy - kxy * kxy
        if area == 0 or det <= 0:
            v += 0.01
            continue
        du = (kyy * rx - kxy * ry) / det
        dv = (kxx * ry - kxy * rx) / det
        u -= 0.7 * du
        v -= 0.7 * dv
    return u, v


def contact_map(pts, u, v):
    """Contact fraction; whether the depth's centre (theta 100-110, |s| < w/10) touches; theta range."""
    total = len(pts)
    inside = [(th, s) for th, s, n, g in pts if u * n[0] + v * n[1] - g > 0]
    centre = any(100 <= th <= 110 and abs(s) < W / 10 for th, s in inside)
    ths = [th for th, s in inside]
    return len(inside) / total, centre, (min(ths), max(ths)) if ths else (None, None)


def run(k, loads, label, congruent=False):
    pts, dA = grid()
    if congruent:
        pts = [(th, s, n, 0.0) for th, s, n, g in pts]
    out = {}
    arith.note(f"{label}: k = {k:.3f} N/mm^3")
    for F in loads:
        u, v = solve(pts, dA, k, F)
        frac, centre, (lo, hi) = contact_map(pts, u, v)
        pres = [(th, s, k * (u * n[0] + v * n[1] - g)) for th, s, n, g in pts]
        peak = max(p for th, s, p in pres)
        mid = max(0.0, max(p for th, s, p in pres if 100 <= th <= 110 and abs(s) < W / 10))
        out[F] = (frac, centre, lo, hi, v, peak, mid)
        arith.note(f"  {F:6.0f} N: approach {v * 1e3:6.0f} um, contact {100 * frac:5.1f} % ({frac * AREA:4.0f} mm^2), "
                   f"theta {lo:5.1f}-{hi:5.1f} deg, centre touches: {centre}; peak {peak:5.2f} MPa, centre {mid:5.2f} MPa")
    return out


def main():
    loads = [10, 20, 40, 80, 160, 320, 640, 1280]
    k = M / H
    arith.note(f"notch width {W:.1f} mm, arc length {math.pi * R:.1f} mm")
    model = run(k, loads, "model cartilage (12.86 MPa over 1.87 mm)")
    arith.check("contact fraction at 10 N, model cartilage, %", 100 * model[10][0], "13.7")
    arith.check("contact fraction at 1280 N, model cartilage, %", 100 * model[1280][0], "65.3")
    arith.check("contact area at 80 N, model cartilage, mm^2", model[80][0] * AREA, "193")
    arith.check("peak pressure at 640 N, MPa", model[640][5], "3.86")
    cong = run(k, [80, 640], "same notch made congruent (g = 0)", congruent=True)
    arith.check("congruent: peak pressure at 640 N, MPa", cong[640][5], "1.80")
    # the load at which the centre first touches
    pts, dA = grid()
    lo, hi = 10.0, 20000.0
    for _ in range(40):
        mid = math.sqrt(lo * hi)
        u, v = solve(pts, dA, k, mid)
        if contact_map(pts, u, v)[1]:
            hi = mid
        else:
            lo = mid
    arith.check("load at which the depth's centre first touches, model cartilage, N", hi, "1070", tol=10)
    arith.note("measured: separate at 80 N, merged by 640 N (eckstein1993) and at 1280 N (eckstein1994);"
               " fraction about 10 % at 10 N, 73 % (A) / 64 % (B) at 1280 N")
    arith.summary()


if __name__ == "__main__":
    main()
