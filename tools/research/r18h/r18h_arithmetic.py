"""R18h: hand arithmetic of the report (questions 1 and 4). Inputs are printed numbers typed in
beside their source ids and read depths; model numbers come from the reports named.
Run: python3 -I tools/research/r18h/r18h_arithmetic.py
"""
import math
import os
import sys

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "r14"))
from arith import check, summary  # noqa: E402

# Q1. wiegner1986 (abstract): stiffness 0.40-1.8 N m/rad about a relaxed rest angle of 107 deg.
# A linear spring about the rest angle, extrapolated to 139 deg (a lower bound: passive moments
# rise exponentially towards the end of the range).
d = math.radians(139 - 107)
check("linear extrapolation to 139 deg, low (N m)", 0.40 * d, "0.22")
check("linear extrapolation to 139 deg, high (N m)", 1.8 * d, "1.01")
check("same, rest angle at -1 SD (97 deg), high (N m)", 1.8 * math.radians(139 - 97), "1.32")
# Model (r18h_passive_triceps.py): 2.86 N m from the extensors at 139 deg, 0.84 at 90 deg.
check("model at 139 deg over Wiegner's linear high end (ratio)", 2.86 / 1.01, "2.8")
# eastman2022 (abstract): 2.7 N m mean minimum torque to reach passive end range (children).
check("model 139 deg extensor moment / eastman2022 end-range torque", 2.86 / 2.7, "1.06")
# kodek2003 (full): largest elbow passive-moment SD 0.4-1.1 N m (Table 1), mid range.

# Q4. Ring load against muscle load (joint-round4-r17.md: 121 N in the ring at 80 N on each of
# six rotator lines in neutral: biceps 2 heads, supinator, pronator teres 2 heads, quadratus).
check("ring force / total rotator load (%)", 100 * 121 / (6 * 80), "25")
# gordon2006 (abstract): DRUJ force 8-33 % of biceps load, 6-19 % pronator teres, 4-9 %
# supinator, 2-10 % pronator quadratus.
check("gordon2006 DRUJ force at 80 N biceps, high end (N)", 0.33 * 80, "26")
# Model travel per added load per muscle (joint-round4-r17.md, R17 play).
check("model travel slope 10 -> 80 N per muscle (mm per N)", (2.64 - 1.21) / 70, "0.020")
# galik2007 (abstract): 2.1 mm AP travel under tendon actuation (loads not in the abstract);
# model 1.76 / 2.64 mm at 40 / 80 N: Galik's value lies at a per-muscle load of about
check("per-muscle load at which the model gives galik2007's 2.1 mm, linear between 40 and 80 N (N)",
      40 + (2.1 - 1.76) / (2.64 - 1.76) * 40, "55")
summary()
