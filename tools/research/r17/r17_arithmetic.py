#!/usr/bin/env python3
"""R17 arithmetic: the radial head's long-axis orientation, the proximal radioulnar joint's play,
the restraints left at 90 deg after the anterior bundle is cut, and Eckstein's contact denominator.

Report: docs/plans/accurate-arm-baseline/reports/r17-radial-head-valgus.md.

Inputs are numbers printed in papers (no data files), written below with their source id and read
depth; the report's Sources table gives URLs and licences. Only numbers are taken from closed and
NC-ND texts.

    python3 -I tools/research/r17/r17_arithmetic.py

Prints each computed value beside the report's printed one and exits 1 on any mismatch.
"""
import math
import os
import sys

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "r14"))
import arith  # noqa: E402

check, note = arith.check, arith.note

# ---------------------------------------------------------------- 1. long-axis orientation
note("1. orientation of the radial head's long axis")
# deschrijver2019 (full), Table 2: corrected LARH-X 33.46 +/- 13.91 deg (long axis against the normal of
# the PRUJ plane, neutral); PRUJ-Neu 28.18 +/- 7.11; LARH-Neu 5.28 +/- 15.09; n = 27.
check("deschrijver2019: PRUJ-Neu + LARH-Neu = LARH-X (deg)", 28.18 + 5.28, "33.46")
# Pooled angle of the long axis from the radial styloid about the forearm axis:
# deschrijver2019 90 - 5.28 = 84.72 (SD 15.09, n 27); katchky2013 (abstract) 82 (SD 29, n 50).
m1, s1, n1 = 90.0 - 5.28, 15.09, 27
m2, s2, n2 = 82.0, 29.0, 50
w1, w2 = n1 / s1 ** 2, n2 / s2 ** 2
pooled = (w1 * m1 + w2 * m2) / (w1 + w2)
se = 1.0 / math.sqrt(w1 + w2)
check("pooled angle of the long axis from the styloid (deg; inverse-variance of the means)", pooled, "83.8")
check("  its standard error (deg)", se, "2.4")
# zhang2024pruj (full): long-axis ends at -131.26 and +50.32 deg from the tuberosity prominence.
check("zhang2024pruj: separation of the two long-axis ends (deg; 180 for a straight axis)", 50.32 + 131.26, "181.6")
check("zhang2024pruj: diameter difference 23.84 - 20.69 (mm)", 23.84 - 20.69, "3.15")
# katchky2013 (abstract): tuberosity 65, styloid 82 deg from the long axis. If the two landmarks lie on
# opposite sides of the axis, the tuberosity is 147 deg from the styloid; on the same side, 17 deg.
check("katchky2013: tuberosity-to-styloid if on opposite sides (deg)", 65.0 + 82.0, "147")

# The oval's support towards the notch (radial_play.rs OvalHead::support), semi-axes deschrijver2019.
a, b = 23.95 / 2.0, 21.86 / 2.0


def support(rot_deg, at_notch_deg):
    phi = math.radians(rot_deg - at_notch_deg)
    return math.sqrt((a * math.cos(phi)) ** 2 + (b * math.sin(phi)) ** 2)


sup_, neu_, pro_ = -77.4, 0.0, 76.0
for at, tag, p_s, p_n, p_p, p_t in ((0.0, "constructed (0 deg)", "10.98", "11.975", "10.99", "0.99"),
                                    (33.5, "deschrijver2019 (+33.5 deg)", "11.07", "11.67", "11.51", "1.045")):
    s_, n_, p_ = support(sup_, at), support(neu_, at), support(pro_, at)
    grid = [support(r, at) for r in [sup_ + i * (pro_ - sup_) / 400.0 for i in range(401)]]
    check(f"oval support, long axis at the notch at {tag}: supinated -77.4 (mm)", s_, p_s)
    check(f"  neutral (mm)", n_, p_n)
    check(f"  pronated +76 (mm)", p_, p_p)
    check(f"  range over -77.4..+76 (mm)", max(grid) - min(grid), p_t)
check("pronated minus supinated support with the long axis at +33.5 (mm)", support(pro_, 33.5) - support(sup_, 33.5), "0.44")

# ---------------------------------------------------------------- 2. play of the radial head
note("2. the proximal radioulnar joint: free play against stretch")
# mingo2025 (full), Table 2, neutral: 0.2 / 0.5 / 1.2 mm at 1 / 2 / 3 kg axial traction.
g = 9.81
inc = [g / 0.2, g / (0.5 - 0.2), g / (1.2 - 0.5)]
check("mingo2025 incremental stiffness 0-1 kg (N/mm)", inc[0], "49")
check("mingo2025 incremental stiffness 1-2 kg (N/mm)", inc[1], "33")
check("mingo2025 incremental stiffness 2-3 kg (N/mm)", inc[2], "14")
# hayami2017 (full): 20 N moves the intact head 2-5 % of its diameter; diameter 21.2 mm (wegmann2015).
check("hayami2017 20 N: displacement at 2 % (mm)", 0.02 * 21.2, "0.42")
check("hayami2017 20 N: displacement at 5 % (mm)", 0.05 * 21.2, "1.06")
# Orbit needed for the measured travel with no ring stretch: travel = 2 e sin(arc / 2).
arc = math.radians(157.0)  # matsuki2010 radial rotation arc (abstract)
check("head-centre offset from the rotation axis for baeyens2006's 1.96 mm (mm)", 1.96 / (2 * math.sin(arc / 2)), "1.00")
check("  for kim2011's 1.17 mm (mm)", 1.17 / (2 * math.sin(arc / 2)), "0.60")
# Force the ring would need to carry the whole anteroposterior travel by stretch at the model's 25.8 N/mm.
k_ap = 40.0 / 1.55
check("force for 1.96 mm AP stretch at 25.8 N/mm (N)", 1.96 * k_ap, "51")
check("force for 1.17 mm AP stretch at 25.8 N/mm (N)", 1.17 * k_ap, "30")
# galik2007 (abstract): annular transection increased travel by 24 % (AP) and 44 % (ML): the share of the
# intact travel the ring removes, if the cut joint's travel is the ring-free travel.
check("galik2007: share of the ring-free AP travel the ring prevents (%)", 100 * (1 - 1 / 1.24), "19")
check("galik2007: share of the ring-free ML travel the ring prevents (%)", 100 * (1 - 1 / 1.44), "31")

# ---------------------------------------------------------------- 3. valgus at 90 deg after the AB cut
note("3. restraint after the anterior bundle is cut (90 deg)")
# solitro2021 (full): AOL+TL cut, slope 1.26 +/- 0.32 N m/deg over 0.5-5 N m; neutral zone +3.69 +/- 1.65 deg.
theta5 = 3.69 + 4.5 / 1.26
check("solitro2021: angle at 5 N m above the intact 0.5 N m position (deg)", theta5, "7.26")
check("  low corner (NZ - SD, slope + SD) (deg)", (3.69 - 1.65) + 4.5 / (1.26 + 0.32), "4.89")
check("  high corner (NZ + SD, slope - SD) (deg)", (3.69 + 1.65) + 4.5 / (1.26 - 0.32), "10.13")
k_rad = 1.26 * 180.0 / math.pi
check("1.26 N m/deg in N m/rad", k_rad, "72.2")
# A single tension member of stiffness k (N/mm) at effective moment arm r gives k r^2.
k_pb = 52.2e3  # N/m, miguel2017 (models, traced to Regan 1991; R14l)
check("effective moment arm a 52.2 N/mm posterior bundle needs for 1.26 N m/deg (mm)", 1e3 * math.sqrt(k_rad / k_pb), "37")
# Failure 158.9 N (regan1991 as quoted by vantrigt2021): least arm to carry 5 N m alone.
check("least arm for the posterior bundle to carry 5 N m below its 158.9 N failure load (mm)", 1e3 * 5.0 / 158.9, "31")
check("  at 2 N m (mm)", 1e3 * 2.0 / 158.9, "13")
# shukla2016 (abstract): +0.9 mm medial gap at 90 deg after the AB cut. As an angle about a lateral pivot:
for r, p in ((30.0, "1.7"), (40.0, "1.3")):
    check(f"shukla2016 0.9 mm gap as an angle about a pivot {r:.0f} mm lateral (deg)", math.degrees(0.9 / r), p)
# king1999 (abstract): MCL transected 18.0 +/- 3.2 deg varus-valgus laxity; plus radial head excision 35.6.
check("king1999: laxity ratio, radial head excised / present, MCL cut", 35.6 / 18.0, "1.98")
# jensen2003 (abstract): MCL division +3.9 deg valgus; radial head excision a further +11.1 deg.
check("jensen2003: valgus gain with both, over MCL division alone", (3.9 + 11.1) / 3.9, "3.8")
# The model (joint-round3-radial-head.md): 56 deg at 5 N m against at most ~10 deg.
check("model's 56 deg over solitro's high corner", 56.0 / ((3.69 + 1.65) + 4.5 / (1.26 - 0.32)), "5.5")

# ---------------------------------------------------------------- 4. Eckstein's denominator
note("4. eckstein1994's contact fraction")
# eckstein1994 (full), Table I: one ulna, six casts at 20 N: total articular surface 1090 +/- 24.6 mm2,
# contact 159 +/- 9.5 mm2, proportion 14.58 %.
check("eckstein1994 Table I: 159 / 1090 (%)", 100 * 159 / 1090, "14.6")
# The model's notch patch: 736 mm2 (joint-round3-radial-head.md T3); a (along, angle) rectangle
# 19.39 mm wide (elbow-seated.json notch_along -18.7525 .. 0.635 mm) over 191.3 deg.
width = 0.635 + 18.7525
span = math.degrees(1.390700274 + 1.9490099659)
check("model notch patch width along the trochlea's axis (mm)", width, "19.39")
check("model notch patch arc (deg)", span, "191.4")
check("mean radius the 736 mm2 rectangle implies (mm)", 736.0 / (width * math.radians(span)), "11.4")
check("model patch / eckstein1994's one notch (area ratio)", 736.0 / 1090.0, "0.675")
check("  as a length ratio", math.sqrt(736.0 / 1090.0), "0.82")
# Model contact at 1280 N, 54.7 % of 736 mm2; congruent 70.0 %.
check("model contact at 1280 N (mm2)", 0.547 * 736.0, "403")
check("eckstein1994 73 % of that one notch's 1090 mm2 (mm2; scale only)", 0.73 * 1090.0, "796")

arith.summary()
