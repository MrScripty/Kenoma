#!/usr/bin/env python3
"""R18b arithmetic: blood pressure as a load, wall stress, pulsatile strain, blood volume and mass in the arm,
the gravity-torque effect of blood shifts, unit conversions, and a pressure-diameter check of the
femoral-artery GOH parameters against the arm's measured distensibility.

Report: docs/plans/accurate-arm-baseline/reports/r18b-vessels.md.

Inputs are numbers printed in papers (no data files), written next to their source id and read depth;
the report's Sources table gives URLs and licences. Two committed model numbers are used: the labelled
volume's tissue volumes (models/arm/volume/volume-report.md, labels 90-92 and the deep-fascia envelope).

    python3 -I tools/research/r18b/r18b_arithmetic.py

Prints each computed value beside the report's printed one and exits 1 on any mismatch.
"""
import math
import os
import sys

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "r14"))
import arith  # noqa: E402

check, note = arith.check, arith.note
MMHG = 133.322  # Pa
G = 9.81
RHO_BLOOD = 1050.6  # kg/m3, trudnowski1974 (specific gravity 1.0506 at 37 C; value via secondary quote)

# ---------------------------------------------------------------- 1. pressures
note("1. hydrostatic gradient and pressure loads")
dp_cm = RHO_BLOOD * G * 0.01 / MMHG
check("hydrostatic gradient (mmHg per cm of height)", dp_cm, "0.77")
check("hand 50 cm below the heart: added pressure (mmHg)", 50 * dp_cm, "39")
check("arm raised 50 cm above the heart: pressure fall (mmHg)", 50 * dp_cm, "39")
# Mean arterial pressure: brachial 120/80 nominal young adult (judgement; see guala2019 for spread)
map_kpa = (80 + (120 - 80) / 3) * MMHG / 1000
check("mean arterial pressure 120/80 (kPa)", map_kpa, "12.4")
pp_kpa = 40 * MMHG / 1000
check("pulse pressure 40 mmHg (kPa)", pp_kpa, "5.3")

# Laplace hoop stress sigma = P r / h (thin wall), lumen radius and IMT as wall
for label, d_mm, h_mm, printed in (("brachial (D 4.0 mm, IMT 0.40 mm; holder2021, bjarnegard2010)", 4.0, 0.40, "62"),
                                   ("radial (D 2.5 mm, IMT 0.24 mm; laurent1994, weber1996)", 2.5, 0.24, "65")):
    s = map_kpa * (d_mm / 2) / h_mm
    check(f"hoop stress at mean pressure, {label} (kPa)", s, printed)

# Pressure force on a bend: a tube of lumen area A turned through angle phi carries a resultant
# 2 P A sin(phi/2) on its surroundings (plus momentum flux rho Q v, computed for comparison).
a_br = math.pi * (2.0e-3) ** 2
pa = map_kpa * 1000 * a_br
check("brachial P*A at mean pressure (N)", pa, "0.16")
check("  resultant on a 90 deg bend (N)", 2 * pa * math.sin(math.radians(45)), "0.22")
check("  resultant on a 145 deg bend (N)", 2 * pa * math.sin(math.radians(72.5)), "0.30")
q = 74.9e-6 / 60  # m3/s, zhang2025 (full) brachial flow 74.9 mL/min
v = q / a_br
check("brachial mean velocity (m/s)", v, "0.10")
check("  momentum flux rho Q v (mN)", RHO_BLOOD * q * v * 1000, "0.13")
check("pulsatile part of the bend load, 90 deg (N; pulse pressure instead of mean)",
      2 * pp_kpa * 1000 * a_br * math.sin(math.radians(45)), "0.095")

# Pulsatile strain from distensibility (DC = dA/A / dP)
for label, dc, printed_a, printed_d in (("young proximal brachial DC 40.7e-3/kPa (bjarnegard2010)", 40.7e-3, "22", "10"),
                                        ("elderly proximal brachial DC 10.1e-3/kPa (bjarnegard2010)", 10.1e-3, "5.4", "2.7"),
                                        ("radial, echo-tracking DC (laurent1994 C100 / area)", None, "2.2", "1.1")):
    if dc is None:
        c100 = 2.10e-8  # m2/kPa, laurent1994 (abstract)
        area = math.pi * (2.53e-3 / 2) ** 2
        dc = c100 / area
        check("radial DC from laurent1994: C100 / lumen area (1e-3/kPa)", dc * 1000, "4.2")
    da = dc * pp_kpa
    check(f"pulsatile area strain, {label} (%)", 100 * da, printed_a)
    check(f"  diameter strain (%)", 100 * (math.sqrt(1 + da) - 1), printed_d)
check("Peterson modulus of the radial artery, 2/DC (kPa)", 2 / (c100 / area), "479")
check("weber1996 radial Einc 2.5e4 mmHg in MPa", 2.5e4 * MMHG / 1e6, "3.3")
check("bank1996 Einc 3.84e6 dyn/cm2 in MPa", 3.84e6 * 0.1 / 1e6, "0.38")
check("bank1996 Einc 57.8e6 dyn/cm2 in MPa", 57.8e6 * 0.1 / 1e6, "5.78")

# ---------------------------------------------------------------- 2. sizes
note("2. equivalent diameters from cross-sectional areas, d = 2 sqrt(A/pi)")
for label, a, printed in (("cephalic supine 5.5 mm2 (cappelletti2022)", 5.5, "2.6"),
                          ("basilic supine 16.9 mm2 (cappelletti2022)", 16.9, "4.6"),
                          ("basilic upper arm 19.6 mm2 (araujo2009)", 19.6, "5.0"),
                          ("cephalic upper arm 7.6 mm2 (araujo2009)", 7.6, "3.1"),
                          ("brachial 8.1 mm2 diastolic (cappelletti2022)", 8.1, "3.2"),
                          ("brachial 10.2 mm2 systolic (cappelletti2022)", 10.2, "3.6")):
    check(f"  {label} (mm)", 2 * math.sqrt(a / math.pi), printed)
# atlas outer diameter against lumen + 2 x IMT
check("radial outer diameter, lumen 2.5 + 2 x 0.24 (mm)", 2.5 + 2 * 0.24, "3.0")
check("brachial outer diameter, lumen 4.0 + 2 x 0.40 (mm)", 4.0 + 2 * 0.40, "4.8")

# ---------------------------------------------------------------- 3. blood volume and mass
note("3. blood volume and mass in the arm")
# Model arm (shoulder level to wrist, no hand): deep-fascia envelope 2194.8 + deep fascia 150.53 +
# subcutaneous fat 845.79 + skin 251.74 cm3 (models/arm/volume/volume-report.md).
v_arm = 2194.8 + 150.53 + 845.79 + 251.74
check("model arm volume, shoulder to wrist (cm3)", v_arm, "3443")
lo, hi = 0.062, 0.0854  # gizdulich1988 6.2 ml/100 ml; todo1986 8.54 ml/100 ml (both abstract)
check("blood in the arm, low (ml)", v_arm * lo, "213")
check("blood in the arm, high (ml)", v_arm * hi, "294")
check("  as mass, low (g)", v_arm * lo * RHO_BLOOD / 1000, "224")
check("  as mass, high (g)", v_arm * hi * RHO_BLOOD / 1000, "309")
# Atlas vessel meshes, upper arm + forearm (r18b_bp3d_vessels.py): 16.6 + 16.7 cm3
v_mesh = 16.6 + 16.7
check("atlas named vessels, upper arm + forearm, share of the blood volume, high-blood case (%)",
      100 * v_mesh / (v_arm * hi), "11")
check("  low-blood case (%)", 100 * v_mesh / (v_arm * lo), "16")
check("atlas named vessels as a share of the arm volume (%)", 100 * v_mesh / v_arm, "0.97")
# muscle blood volume 3.5 ml/100 g (laine1998, thigh, abstract)
# de Leva 1996 segment masses for a 70 kg man (secondary tabulation): upper arm 2.71 %, forearm 1.62 %, hand 0.61 %
m_ua, m_fa, m_h = 70 * 0.0271, 70 * 0.0162, 70 * 0.0061
check("de Leva upper arm, 70 kg man (kg)", m_ua, "1.90")
check("de Leva forearm (kg)", m_fa, "1.13")
check("de Leva hand (kg)", m_h, "0.43")
m_arm = m_ua + m_fa + m_h
check("de Leva whole arm (kg)", m_arm, "3.46")
# Elevation drains about 45 % of limb blood (blond2000/2002, abstract)
for frac, printed in ((lo, "101"), (hi, "139")):
    check(f"blood shifted on raising the arm, 45 % of the {'low' if frac == lo else 'high'} case (g)",
          0.45 * v_arm * frac * RHO_BLOOD / 1000, printed)
check("  as a share of the de Leva arm (low, %)", 100 * 0.45 * v_arm * lo * RHO_BLOOD / 1000 / (m_arm * 1000), "2.9")
check("  as a share of the de Leva arm (high, %)", 100 * 0.45 * v_arm * hi * RHO_BLOOD / 1000 / (m_arm * 1000), "4.0")
# Handgrip hyperaemia: +3.03 ml/100 ml of forearm soft tissue (schnizer1979, abstract).
# Forearm volume: de Leva mass / 1.07 g/ml (judgement, near Dempster's forearm density)
v_fa = m_fa * 1000 / 1.07
dm = 0.0303 * v_fa * RHO_BLOOD / 1000
check("forearm volume, 1.13 kg / 1.07 (ml)", v_fa, "1060")
check("forearm mass gain after a 60 % MVC grip (g)", dm, "34")
check("  share of forearm mass (%)", 100 * dm / (m_fa * 1000), "3.0")
check("  share of forearm + hand mass (%)", 100 * dm / ((m_fa + m_h) * 1000), "2.2")
# Elbow gravity torque, forearm horizontal: forearm COM 0.43 x length from the elbow (de Leva 45.7 % male),
# forearm length 0.247 m (atlas elbow-axis midpoint to styloid midpoint, landmarks.json), hand COM at
# length + 0.08 m (judgement). Extra mass placed at the forearm COM.
lf = 0.247
t0 = G * (m_fa * 0.457 * lf + m_h * (lf + 0.08))
check("elbow gravity torque, forearm horizontal (N m)", t0, "2.63")
dt = G * dm / 1000 * 0.457 * lf
check("  added by the grip hyperaemia (N m)", dt, "0.037")
check("  as a share (%)", 100 * dt / t0, "1.4")
# Pulsatile arterial volume per beat (gizdulich1988 compliance 2.6 ul/mmHg/cm x 40 mmHg x 25 cm forearm)
check("forearm arterial volume swing per beat, upper bound (ml)", 2.6e-3 * 40 * 25, "2.6")

# ---------------------------------------------------------------- 4. GOH pressure-diameter check
note("4. thin-wall inflation of the jadidi2021 GOH parameters (SFA, 25 y F) at fixed axial stretch")
# W = c/2 (I1-3) + sum_i k1/(2k2) (exp(k2 E_i^2) - 1), E_i = A(I1-3) + B(I4i-1) + (1-3A-B)(lr^2-1),
# A = 2 kop kip, B = 2 kop (1 - 2 kip), fibres at +-alpha from circumferential, only E_i > 0 counts.
c, k1, alpha, kip, kop = 15.28, 11.59, math.radians(49), 0.12, 0.39
K2 = [3.54]  # mutable so that section 4b can scale it


def w(lt, lz):
    lr = 1.0 / (lt * lz)
    i1 = lt * lt + lz * lz + lr * lr
    i4 = lt * lt * math.cos(alpha) ** 2 + lz * lz * math.sin(alpha) ** 2
    a_, b_ = 2 * kop * kip, 2 * kop * (1 - 2 * kip)
    e = a_ * (i1 - 3) + b_ * (i4 - 1) + (1 - 3 * a_ - b_) * (lr * lr - 1)
    wf = 2 * k1 / (2 * K2[0]) * (math.exp(K2[0] * e * e) - 1) if e > 0 else 0.0
    return c / 2 * (i1 - 3) + wf


def s_tt(lt, lz, h=1e-6):
    return lt * (w(lt + h, lz) - w(lt - h, lz)) / (2 * h)  # Cauchy hoop stress, membrane, kPa


def p_of(lt, lz, h_over_r):
    return s_tt(lt, lz) * h_over_r / (lt * lt * lz)  # P = sigma h / r with h = H lr, r = R lt


def solve_lt(target, lz):
    lo_, hi_ = 1.0, 3.0
    for _ in range(200):
        m = 0.5 * (lo_ + hi_)
        if s_tt(m, lz) < target:
            lo_ = m
        else:
            hi_ = m
    return 0.5 * (lo_ + hi_)


for lz, sig, printed_lt, printed_dc in ((1.2, 62.0, "1.49", "35.1"), (1.5, 62.0, "1.25", "35.8"),
                                       (1.2, 65.0, "1.50", "33.8")):
    lt = solve_lt(sig, lz)
    # choose H/R so that P(lt) = mean pressure
    hr = map_kpa * lt * lt * lz / s_tt(lt, lz)
    dl = 1e-5
    dpdl = (p_of(lt + dl, lz, hr) - p_of(lt - dl, lz, hr)) / (2 * dl)
    dc = (2 / lt) / dpdl  # dlnA/dP, 1/kPa
    check(f"lz {lz}, hoop stress {sig:.0f} kPa: circumferential stretch", lt, printed_lt)
    check(f"  distensibility dlnA/dP at mean pressure (1e-3/kPa)", dc * 1000, printed_dc)


def dc_at(lz, sig):
    lt = solve_lt(sig, lz)
    hr = map_kpa * lt * lt * lz / s_tt(lt, lz)
    dl = 1e-5
    return (2 / lt) / ((p_of(lt + dl, lz, hr) - p_of(lt - dl, lz, hr)) / (2 * dl))


note("4b. k2 (k1 kept) that brings the distensibility to a target, lz 1.2 (at a fixed stress the exponential's")
note("    tangent stiffness is set by k2; raising k1 alone only lowers the stretch)")
for label, sig, target, printed in (("distal brachial 15e-3/kPa, hoop 62 kPa", 62.0, 15e-3, "17.7"),
                                    ("radial 4.2e-3/kPa, hoop 65 kPa", 65.0, 4.2e-3, "340")):
    lo_f, hi_f = 0.1, 1e4
    for _ in range(200):
        f = math.sqrt(lo_f * hi_f)
        K2[0] = f
        if dc_at(1.2, sig) > target:
            lo_f = f
        else:
            hi_f = f
    K2[0] = 3.54
    check(f"k2 for {label}", f, printed, tol=0.05 * float(printed))
note("measured: distal brachial about 10-20e-3/kPa (bjarnegard2010, abstract); radial 4.2e-3/kPa (laurent1994)")

# ---------------------------------------------------------------- 5. slack across the elbow
note("5. slack: chord across the elbow (r18b_bp3d_vessels.py) against axial prestretch")
l0 = 102.0  # brachial->ulnar chord at 0 deg, mm (atlas)
for lam, printed in ((1.1, "9.3"), (1.2, "17.0"), (1.5, "34.0")):
    check(f"length the segment can give up before its axial force reaches zero, lambda_z {lam} (mm)",
          l0 * (1 - 1 / lam), printed)
check("chord shortening 0 -> 90 deg (mm), atlas 102.0 -> 56.6", 102.0 - 56.6, "45.4")
arith.summary()
