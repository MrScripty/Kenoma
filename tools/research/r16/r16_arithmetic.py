#!/usr/bin/env python3
"""R16 arithmetic: posterior-bundle length change against footprint geometry, the proximal
radioulnar joint's measured compliance, the oval radial head in its ring, and the cadaver valgus
stiffness targets read like for like.

Report: docs/plans/accurate-arm-baseline/reports/r16-pb-footprints-annular.md.

Inputs are printed numbers from papers (no data files). Each is written below with its source id and
read depth; the report's Sources table gives the URLs.

    python3 -I tools/research/r16/r16_arithmetic.py

Prints each computed value beside the report's printed one and exits 1 on any mismatch.
"""
import math
import os
import sys

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "r14"))
import arith  # noqa: E402

check, note = arith.check, arith.note

# ---------------------------------------------------------------- 1. The cam bound (report 1.3)
# A fibre from a point fixed to the humerus to a point fixed to the ulna. The ulna turns about the
# flexion axis; the ulnar end moves on a circle of radius D, so by the triangle inequality
# |L(t1) - L(t2)| <= |chord moved| = 2 D sin(|t1 - t2| / 2). Seen from the ulna the humeral end moves on
# a circle of radius d, so the same bound holds with d. Hence |dL| <= 2 min(d, D) sin(dt / 2).
arith.note("1. cam bound")
dt = math.radians(60.0)
k60 = 2.0 * math.sin(dt / 2.0)  # = 1.0 exactly
check("bound factor for a 60 deg arc (2 sin 30 deg)", k60, "1.00")
check("radius needed for morrey1985's +9 mm over 60-120 deg (mm)", 9.0 / k60, "9.0")
# 90 -> 120 deg alone, if camp2018's 60->90 change (+1.0 mm) holds and Morrey's 9 mm is the total:
need_90_120 = (9.0 - (16.0 - 15.0)) / (2.0 * math.sin(math.radians(30.0) / 2.0))
check("radius needed if 8 mm of it falls in 90-120 deg (mm)", need_90_120, "15.5")
# The model's posterior-bundle apex is 4.1 mm from the flexion axis (joint-round2-pb-wrap.md):
check("model bound over 60-120 deg, apex 4.1 mm from the axis (mm)", 4.1 * k60, "4.1")

# ---------------------------------------------------------------- 2. camp2018 lengths, fitted (1.3)
# camp2018 (full), Table 3, PB centroid-to-centroid length, mean of 10 (mm) at 0, 30, 60, 90 deg.
camp = [(0.0, 16.4), (30.0, 15.5), (60.0, 15.0), (90.0, 16.0)]
# Chord model: L^2 = c - B cos(t - p) = c - (B cos p) cos t - (B sin p) sin t: linear least squares.
rows = [(1.0, -math.cos(math.radians(t)), -math.sin(math.radians(t))) for t, _ in camp]
rhs = [length * length for _, length in camp]


def solve3(a, b):
    """Normal equations for a 3-parameter least-squares fit (Gauss elimination, no pivoting needed)."""
    m = [[sum(r[i] * r[j] for r in a) for j in range(3)] + [sum(r[i] * y for r, y in zip(a, b))]
         for i in range(3)]
    for i in range(3):
        for k in range(i + 1, 3):
            f = m[k][i] / m[i][i]
            for j in range(i, 4):
                m[k][j] -= f * m[i][j]
    x = [0.0, 0.0, 0.0]
    for i in (2, 1, 0):
        x[i] = (m[i][3] - sum(m[i][j] * x[j] for j in range(i + 1, 3))) / m[i][i]
    return x


c, bc, bs = solve3(rows, rhs)
B = math.hypot(bc, bs)
p = math.degrees(math.atan2(bs, bc))


def L(t):
    return math.sqrt(c - B * math.cos(math.radians(t - p)))


resid = max(abs(L(t) - length) for t, length in camp)
check("camp2018 fit: largest residual (mm)", resid, "0.15")
check("camp2018 fit: shortest at (deg)", p % 360.0, "51")
check("camp2018 fit: length at 120 deg (mm)", L(120.0), "17.4")
check("camp2018 fit: length at 140 deg (mm)", L(140.0), "18.5")
check("camp2018 fit: change 60->120 deg (mm)", L(120.0) - L(60.0), "2.3")
# B = 2 d D (radial distances projected on the plane normal to the axis); with D >= d the fit
# implies d <= sqrt(B / 2) (the geometric mean of d and D):
check("camp2018 fit: sqrt(B/2), an upper bound on min(d, D) (mm)", math.sqrt(B / 2.0), "7.6")

# ---------------------------------------------------------------- 3. Where the PB origin sits (1.2)
# saengsirinavin2022b (full): origin centre from the apex of the medial epicondyle, sagittal plane,
# 90 deg flexion, 56 fresh-frozen elbows: AB 2.97 anterior, 4.73 inferior, 4.23 deep;
# PB 0.65 anterior, 6.34 inferior, 7.58 deep (mm).
ab = (2.97, 4.73, 4.23)
pb = (0.65, 6.34, 7.58)
d_post, d_inf, d_deep = ab[0] - pb[0], pb[1] - ab[1], pb[2] - ab[2]
check("PB origin posterior of AB origin (mm)", d_post, "2.32")
check("PB origin inferior of AB origin (mm)", d_inf, "1.61")
check("PB origin deeper than AB origin (mm)", d_deep, "3.35")
check("PB origin from AB origin, sagittal projection (mm)", math.hypot(d_post, d_inf), "2.8")
# gan2024 (full): the trochlear circle's centre lies 14.1 anterior and 12.1 distal of the medial
# epicondyle point (15 fresh-frozen elbows). Combining the two studies' landmarks:
gx, gy = 14.1, 12.1
check("AB origin to axis, combined landmarks (mm)", math.hypot(gx - ab[0], gy - ab[1]), "13.3")
check("PB origin to axis, combined landmarks (mm)", math.hypot(gx - pb[0], gy - pb[1]), "14.6")
# Footprints as ellipses of the printed width x length (saengsirinavin2022b):
check("PB humeral footprint as ellipse 4.46 x 6.83 (mm^2)", math.pi / 4 * 4.46 * 6.83, "23.9")
check("PB ulnar footprint as ellipse 4.49 x 8.23 (mm^2)", math.pi / 4 * 4.49 * 8.23, "29.0")

# ---------------------------------------------------------------- 4. Valgus stiffness targets (3)
arith.note("4. valgus targets, like for like")
# roth2021 (full), Table 1: torque at the 5 deg end of imposed 0-5 deg valgus cycles, 10th cycle.
check("roth2021 intact secant, reconstruction group (N m/deg)", 6.23 / 5.0, "1.25")
check("roth2021 intact secant, repair group (N m/deg)", 7.11 / 5.0, "1.42")
check("roth2021 AB released secant, reconstruction group (N m/deg)", 1.90 / 5.0, "0.38")
check("roth2021 AB released secant, repair group (N m/deg)", 3.31 / 5.0, "0.66")
# solitro2021 (full): tangent 1.26 N m/deg fitted over 0.5-5 N m after AOL 100 % + TL 100 % cut;
# neutral-zone increase 3.69 deg at 0.5 N m relative to intact. Angle at 2 N m from the cut state's
# 0.5 N m point, if the curve were as stiff as its fitted line (a toe makes it larger):
theta2 = 3.69 + (2.0 - 0.5) / 1.26
check("solitro2021 cut: lower bound on the angle at 2 N m (deg)", theta2, "4.88")
check("solitro2021 cut: upper bound on the secant at 2 N m (N m/deg)", 2.0 / theta2, "0.41")
# anand2015 (abstract): 2.5 N m at 90 deg, valgus 1.1 deg intact, 3.3 deg AB transected.
check("anand2015 intact secant (N m/deg)", 2.5 / 1.1, "2.27")
check("anand2015 AB cut secant (N m/deg)", 2.5 / 3.3, "0.76")
# callaway1997 (abstract): intact 3.6 deg mean over angles at 2 N m; AB cut adds 3.2 deg at 90 deg.
check("callaway1997 AB cut secant at 90 deg, rough (N m/deg)", 2.0 / (3.6 + 3.2), "0.29")

# ---------------------------------------------------------------- 5. Proximal radioulnar joint (2)
arith.note("5. PRUJ compliance")
# biewener2019 (full): 40 N on the proximal radius, intact, anterior/lateral/posterior (mm).
for name, mm, printed in (("anterior", 1.5, "27"), ("lateral", 0.7, "57"), ("posterior", 1.6, "25")):
    check(f"biewener2019 intact secant, {name} (N/mm)", 40.0 / mm, printed)
# hayami2017 (full): 20 N, stage 0 (anterior capsule cut), 2-5 % of the head diameter; head 21.2 mm
# (wegmann2015, abstract).
check("hayami2017 2 % of 21.2 mm (mm)", 0.02 * 21.2, "0.42")
check("hayami2017 5 % of 21.2 mm (mm)", 0.05 * 21.2, "1.06")
check("hayami2017 secant at 5 % (N/mm)", 20.0 / (0.05 * 21.2), "19")
check("hayami2017 secant at 2 % (N/mm)", 20.0 / (0.02 * 21.2), "47")
# edwards2018 (full): posterior pull 50 N on the radial head, intact, 0.97-1.47 mm (0-90 deg).
check("edwards2018 secant at 1.47 mm (N/mm)", 50.0 / 1.47, "34")
check("edwards2018 secant at 0.97 mm (N/mm)", 50.0 / 0.97, "52")
# mingo2025 (full): ligament off the head, neutral, 0.2/0.5/1.2 mm at 1/2/3 kg.
g = 9.80665
for kg, mm, printed in ((1, 0.2, "49"), (2, 0.5, "39"), (3, 1.2, "25")):
    check(f"mingo2025 neutral secant at {kg} kg (N/mm)", kg * g / mm, printed)
# vannitamby2025 (full): intact radiocapitellar ratio 5 +/- 7 % of the capitellum sphere's diameter.
# The capitellum radius is not printed there; with a 20-24 mm diameter (constructed range):
check("vannitamby2025 5 % of 20 mm (mm)", 0.05 * 20.0, "1.0")
check("vannitamby2025 5 % of 24 mm (mm)", 0.05 * 24.0, "1.2")

# ---------------------------------------------------------------- 6. The annular ring (2)
# Ring length: the head's circumference less the notch arc (traverso2026, full: 81.25 deg).
D_head = 21.2  # wegmann2015 (abstract); deschrijver2019 (full) gives 23.95 x 21.86 mm in vivo
check("ring arc length on a 21.2 mm circle (mm)", math.pi * D_head * (360.0 - 81.25) / 360.0, "51.6")
check("ring cross-section 9.5 x 1.0 mm (mm^2)", 9.5 * 1.0, "9.5")
# A sling of length Lr wrapped half round the head with both ends fixed: pushing the head by delta
# towards it stretches it by about 2 delta and the two limbs each pull back with T, so the radial
# stiffness is about 4 E A / Lr (constructed). Modulus implied by the biewener2019 secants if the
# ring alone gave them:
Lr, A = math.pi * D_head * (360.0 - 81.25) / 360.0, 9.5
check("modulus for 25 N/mm (MPa)", 25.0 * Lr / (4.0 * A), "34")
check("modulus for 57 N/mm (MPa)", 57.0 * Lr / (4.0 * A), "77")
check("ring radial stiffness with the 28.5 N/mm model spring as EA/L (N/mm)", 4.0 * 28.5, "114")
# Oval head (deschrijver2019, full: long 23.95, short 21.86 mm, 27 volunteers, CT):
a, b = 23.95 / 2.0, 21.86 / 2.0
check("oval head: semi-axis difference a - b (mm)", a - b, "1.05")


def support(phi):
    """Distance from the head's centre to its tangent line normal to direction phi (ellipse)."""
    return math.sqrt((a * math.cos(phi)) ** 2 + (b * math.sin(phi)) ** 2)


# The head bears in the notch; its centre stands off the notch's bottom by the support function in
# the notch's direction. Turning the head through the forearm's arc moves the centre by:
arc = 157.0  # matsuki2010 (abstract): radial rotation arc 157 deg in vivo
offs = [support(math.radians(t)) for t in [i * 0.5 for i in range(int(arc * 2) + 1)]]
check("oval head turned 157 deg: centre travel normal to the notch (mm)", max(offs) - min(offs), "1.05")


def ellipse_arc(t0, t1, n=4000):
    """Arc length of the ellipse between parametric angles t0 and t1."""
    s = 0.0
    for i in range(n):
        u = t0 + (t1 - t0) * (i + 0.5) / n
        s += math.hypot(a * math.sin(u), b * math.cos(u)) * (t1 - t0) / n
    return s


def ring_length(rot):
    """Perimeter of the oval head outside an 81.25 deg notch sector centred on direction 0, with the
    head's long axis turned by rot (parametric angle approximates polar angle; error < 0.1 mm)."""
    half = math.radians(81.25 / 2.0)
    return ellipse_arc(half - rot, 2.0 * math.pi - half - rot)


lens = [ring_length(math.radians(0.5 * i)) for i in range(int(arc * 2) + 1)]
check("oval head: ring path length change over the 157 deg arc (mm)", max(lens) - min(lens), "1.03")
check("oval head: same as strain of a 51.6 mm ring (%)", 100.0 * (max(lens) - min(lens)) / 51.6, "2.0")

arith.summary()
