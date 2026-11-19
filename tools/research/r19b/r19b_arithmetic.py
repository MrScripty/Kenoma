#!/usr/bin/env python3
"""R19b arithmetic: grip force against load force, the safety margin, skin-handle friction,
hand-handle contact stiffness and the proposed grip-force law.

Report: docs/plans/accurate-arm-baseline/reports/r19b-grip-force-control.md.

Inputs are numbers printed in papers (no data files), written below with their source id and read
depth; the report's Sources table gives URLs and licences. From closed texts and from author
manuscripts without a reuse licence only numbers are taken. Model values (mu 0.29, the 2 kg load)
are those of crates/biomech_arm/src/grasp.rs and reports/grasp-round2-default.md.

    python3 -I tools/research/r19b/r19b_arithmetic.py

Prints each computed value beside the report's printed one and exits 1 on any mismatch.
"""
import math
import os
import sys

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "r14"))
import arith  # noqa: E402

check, note = arith.check, arith.note
G = 9.80665


def slip_squeeze(load, mu):
    """Squeeze at which two opposed contacts with friction mu just hold a load across it."""
    return load / (2.0 * mu)


def factor_from_relative_margin(sm_rel):
    """Safety factor S = GF / GF_slip from the relative margin (GF - GF_slip) / GF."""
    return 1.0 / (1.0 - sm_rel)


# ---------------------------------------------------------------- 1. the model today
note("1. the model's grasp today (grasp.rs; grasp-round2-default.md)")
MU_MODEL = 0.29          # mcfarland2023 Table I (secondary), HandleDefinition::friction
W2 = 2.0 * G              # the 2 kg curl's weight, N
check("2 kg held still: W/(2 mu) at mu 0.29 (N)", slip_squeeze(W2, MU_MODEL), "33.8")
# grasp-round2 printed 34.1 N planned for the curl: the motion adds this fraction.
check("2 kg curl: planned 34.1 N over still 33.8 N, rise (%)", (34.1 / 33.8 - 1) * 100, "0.9", tol=0.06)

# ---------------------------------------------------------------- 2. safety margins
note("2. relative safety margin -> safety factor S = GF/GF_slip")
# hiramatsu2015 (full, CC BY): the margin is "generally some 20-50% of the employed grip force".
check("S at a relative margin of 0.20", factor_from_relative_margin(0.20), "1.25")
check("S at a relative margin of 0.50", factor_from_relative_margin(0.50), "2.0")
check("S at a relative margin of 0.40 (composite)", factor_from_relative_margin(0.40), "1.67")
# cole1999 defines the relative margin as a fraction of the slip force: S = 1 + SM'.
note("cole1999 defines SM' = (GF - GF_slip)/GF_slip, so S = 1 + SM'; SM' 0.25 -> S 1.25")

# hiramatsu2015 (full, CC BY): 17 adults (8 F, 9 M, 18-30 y), precision grip, 200 g object.
# Static grip 2.68 N (rayon) and 1.37 N (sandpaper 240); static friction 0.71 and 1.32.
LF200 = 0.200 * G
for name, gf, mu, ratio_p, s_p, smr_p in [("rayon", 2.68, 0.71, "1.37", "1.94", "0.48"),
                                         ("sandpaper", 1.37, 1.32, "0.70", "1.84", "0.46")]:
    ratio = gf / LF200
    check(f"hiramatsu2015 200 g {name}: GF/LF", ratio, ratio_p)
    # Two opposed digits: GF_slip = LF / (2 mu). (Reading mu as LF / GF_slip would put the
    # sandpaper slip force, 1.49 N, above the static grip, 1.37 N, which cannot be.)
    s = ratio * 2.0 * mu
    check(f"hiramatsu2015 200 g {name}: S = (GF/LF) x 2 mu", s, s_p)
    check(f"hiramatsu2015 200 g {name}: relative margin 1 - 1/S", 1 - 1 / s, smr_p)
check("hiramatsu2015 sandpaper: LF/mu would exceed the static grip (N)", LF200 / 1.32, "1.49")
note("hiramatsu2015's printed relative margin at >= 100 g is 'around 40% to 50%'")

# white2015 (full, CC BY): 6 adults, vertical oscillation, examples read in the text.
check("white2015 0.235 kg: GF 2 N over LF 2.3 N", 2.0 / 2.3, "0.87")
check("white2015 0.583 kg: GF 8.5 N over LF 5.7 N", 8.5 / 5.7, "1.49")
check("white2015 0.583 kg: LF is the weight (N)", 0.583 * G, "5.7")

# ---------------------------------------------------------------- 3. the law applied to 2 kg
note("3. the proposed law on the 2 kg weight held still")
for mu, lo_p, mid_p, hi_p in [(0.29, "42.3", "56.4", "67.6"), (0.45, "27.2", "36.3", "43.6")]:
    base = slip_squeeze(W2, mu)
    check(f"mu {mu}: S 1.25 (N)", 1.25 * base, lo_p)
    check(f"mu {mu}: S 1.667 (N)", base / (1 - 0.40), mid_p)
    check(f"mu {mu}: S 2.0 (N)", 2.0 * base, hi_p)
check("mu 0.45: slip squeeze W/(2 mu) (N)", slip_squeeze(W2, 0.45), "21.8")

# ---------------------------------------------------------------- 4. a 1 s minimum-jerk curl
note("4. inertial load in the test curl (20 -> 110 deg, minimum jerk, 1.0 s; atlas_lift.rs)")
dtheta = math.radians(90.0)
T = 1.0
acc_peak = 10.0 * math.sqrt(3.0) / 3.0 * dtheta / T ** 2   # max of s'' for 10s^3-15s^4+6s^5
vel_peak = 1.875 * dtheta / T
check("peak angular acceleration (rad/s^2)", acc_peak, "9.07")
check("peak angular velocity (rad/s)", vel_peak, "2.95")
R = 0.33  # assumed elbow-axis-to-grip distance, m (judgement: forearm plus half the hand)
check("tangential acceleration at 0.33 m, as a fraction of g", R * acc_peak / G, "0.31")
check("centripetal acceleration at peak speed, 0.33 m, fraction of g", R * vel_peak ** 2 / G, "0.29")

# ---------------------------------------------------------------- 5. wrap-around contact
note("5. a wrapped cylinder: total normal force against the measured grip force")
# welcome2004 (full via helper, CDC Stacks): Fc = 2.43 Fg + 1.12 Fp on a 48 mm handle.
# seo2008b (full via helper): total normal force = 2.3 x split-cylinder grip force.
check("welcome2004 48 mm: axial capacity mu*2.43*Fg over the model's 2*mu*N (N = Fg)", 2.43 / 2, "1.22", tol=0.006)
check("seo2008b: 2.3 / 2", 2.3 / 2, "1.15")
check("welcome2004 a(D) = -0.0667 D + 5.73 at D = 48 mm", -0.0667 * 48 + 5.73, "2.53")

# ---------------------------------------------------------------- 6. contact stiffness
note("6. hand-handle contact stiffness (dong2013, full via helper; 30 N grip + 50 N push)")
palm = (35.9 + 37.7) / 2   # N/mm, palm-side tissue K3, zh direction
fing = (100 + 114) / 2     # N/mm, finger-side K4, zh direction
check("palm-side mean (N/mm)", palm, "36.8")
check("finger-side mean (N/mm)", fing, "107")
check("palm and fingers in series (N/mm)", 1 / (1 / palm + 1 / fing), "27.4")
check("model's 200 N/mm over the series value", 200 / (1 / (1 / palm + 1 / fing)), "7.3")
# Extra closure of the grasp at a 56 N squeeze, per unit lever: depth = N / k.
check("contact depth at 56.4 N with 27.4 N/mm (mm)", 56.4 / 27.4, "2.06")
check("contact depth at 56.4 N with 200 N/mm (mm)", 56.4 / 200, "0.28")

# ---------------------------------------------------------------- 7. friction composites
note("7. friction: load dependence and moisture")
# seo2009b (full via helper): aluminium flat finger pad 0.6 at 1 N, 0.4 at 10 N: mu = k N^(n-1).
n_al = 1 + math.log(0.4 / 0.6) / math.log(10.0)
check("seo2009b aluminium: exponent n from 1 -> 10 N", n_al, "0.82")
# bobjer1993 (abstract): kinetic mu 2.22 at 1 N, 0.85 at 20 N.
n_b = 1 + math.log(0.85 / 2.22) / math.log(20.0)
check("bobjer1993 polycarbonate: exponent n from 1 -> 20 N", n_b, "0.68")
# buchholz1988 (full via helper): polished aluminium dry 0.33, moist 0.42.
check("buchholz1988 aluminium: moist over dry", 0.42 / 0.33, "1.27")
# Pressure on a 48 mm handle (welcome2004 area ~ 90-104 cm^2 at 30-75 N grip, total force 2.43 Fg).
check("mean contact pressure at 30 N grip, 93.5 cm^2 (kPa)", 2.43 * 30 / 93.5e-4 / 1000, "7.8")
check("mean contact pressure at 75 N grip, 102 cm^2 (kPa)", 2.43 * 75 / 102e-4 / 1000, "17.9")

# ---------------------------------------------------------------- 8. timing
note("8. timing (toma2020, full, CC BY; johansson1984, westling1987 abstracts)")
check("toma2020: upward lag -12 ms, downward lead +17 ms: span (ms)", 17 - (-12), "29")
check("70 ms reflex latency at 1.33 Hz as a phase (deg)", 0.070 * 1.33 * 360, "34")

arith.summary()
