#!/usr/bin/env python3
"""R18a arithmetic: nerve stiffness, force and moment against the arm's own loads; strain and
excursion bookkeeping; the filler budget of the neurovascular bundles.

Report: docs/plans/accurate-arm-baseline/reports/r18a-nerves.md (sections 3-5).

Inputs are numbers printed in papers (written below with source id and read depth; the report's
Sources table gives URLs and licences) and the committed model file models/arm/arm.json (body masses
and centres of mass, de Leva 1996 scaled to the atlas man; sha256 checked below). Only numbers are
taken from closed texts.

    python3 -I tools/research/r18a/r18a_arithmetic.py

Prints each computed value beside the report's printed one and exits 1 on any mismatch.
"""
import hashlib
import json
import math
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(HERE, "..", "r14"))
import arith  # noqa: E402

check, note = arith.check, arith.note
ARM = os.path.join(ROOT, "models", "arm", "arm.json")
ARM_SHA = "ed1c0f78b694fa52966937dc4eec25a4eb245e8ea39b0fe966991760e128fef5"
G = 9.81

# ------------------------------------------------------------------ 1. the arm's own elbow load
note("1. gravity moment of forearm + hand about the elbow, forearm horizontal (models/arm/arm.json)")
with open(ARM, "rb") as fh:
    raw = fh.read()
if hashlib.sha256(raw).hexdigest() != ARM_SHA:
    raise SystemExit(f"{ARM}: sha256 differs from {ARM_SHA}; rerun and update the report")
bodies = {b["name"]: b for b in json.loads(raw)["bodies"]}
elbow = bodies["ulna"]["joint_centre"]


def dist(a, b):
    return math.sqrt(sum((a[i] - b[i]) ** 2 for i in range(3)))


m_fore = bodies["ulna"]["mass"] + bodies["radius"]["mass"]
r_fore = dist(bodies["ulna"]["centre_of_mass"], elbow)
m_hand = bodies["hand"]["mass"]
r_hand = dist(bodies["hand"]["centre_of_mass"], elbow)
M_grav = G * (m_fore * r_fore + m_hand * r_hand)
check("forearm (ulna + radius) mass (kg)", m_fore, "1.053")
check("forearm centre of mass from the elbow centre (m)", r_fore, "0.108")
check("hand centre of mass from the elbow centre (m)", r_hand, "0.314")
check("gravity moment, forearm horizontal (N m)", M_grav, "2.34")


# ------------------------------------------------------------------ 2. constitutive arithmetic
note("2. constitutive arithmetic (section 3)")


def yeoh(l, c1, c2, c3=0.0):
    """Uniaxial Cauchy stress of an incompressible Yeoh solid, T = 2 dW/dI1 (l^2 - 1/l)."""
    i1 = l * l + 2.0 / l - 3.0
    return 2 * (c1 + 2 * c2 * i1 + 3 * c3 * i1 * i1) * (l * l - 1.0 / l)


# vasas2024a (full, Table 1 mean): alpha 0.183, beta 1.88 MPa (rat sciatic, Yeoh-2).
check("vasas2024a: small-strain E0 = 6 alpha (MPa)", 6 * 0.183, "1.10")
for lam, printed in ((1.05, "0.063"), (1.10, "0.174"), (1.15, "0.376"), (1.20, "0.709")):
    check(f"vasas2024a: T at stretch {lam} (MPa)", yeoh(lam, 0.183, 1.88), printed)
# giannessi2017a (full): rabbit Yeoh-3 c1 = c2 = 0.2, c3 = 43.7 MPa; pig c1 = c2 = 5.89 kPa, c3 = 7.75 MPa.
check("giannessi2017a rabbit: T at 1.10 (MPa)", yeoh(1.10, 0.2, 0.2, 43.7), "0.19")
check("giannessi2017a rabbit: T at 1.20 (MPa)", yeoh(1.20, 0.2, 0.2, 43.7), "2.10")
check("giannessi2017a rabbit: T at 1.30 (MPa)", yeoh(1.30, 0.2, 0.2, 43.7), "13.1")
check("giannessi2017a pig: T at 1.08 (MPa)", yeoh(1.08, 0.00589, 0.00589, 7.75), "0.0067")
# kwan1992a (full): in situ strain 11.0 % from zero-load; thresholds quoted beyond in situ.
for extra, printed in ((0.06, "17.7"), (0.09, "21.0"), (0.12, "24.3")):
    check(f"kwan1992a: {extra * 100:.0f} % beyond in situ, from zero-load (%)", ((1.11) * (1 + extra) - 1) * 100, printed)
check("kwan1992a: failure 38.5 % from zero-load, beyond in situ, multiplicative (%)", (1.385 / 1.11 - 1) * 100, "24.8")


def fit_toe(E, estar, ein, sin):
    """sigma = A (exp(B e) - 1) with sigma(ein) = sin and slope E at estar (bisection on B)."""
    f = lambda B: E * (math.exp(B * ein) - 1) / (B * math.exp(B * estar)) - sin  # noqa: E731
    lo, hi = 0.1, 200.0
    for _ in range(200):
        mid = 0.5 * (lo + hi)
        if f(lo) * f(mid) <= 0:
            hi = mid
        else:
            lo = mid
    B = 0.5 * (lo + hi)
    return E / (B * math.exp(B * estar)), B


A15, B15 = fit_toe(15.0, 0.18, 0.11, 0.05)
check("toe fit, E_lin 15 MPa, e* 0.18: A (kPa)", A15 * 1000, "1.583")
check("  B", B15, "31.67")
check("  stress at e* (MPa)", A15 * (math.exp(B15 * 0.18) - 1), "0.47")
A25, B25 = fit_toe(25.0, 0.18, 0.11, 0.05)
check("toe fit, E_lin 25 MPa: A (kPa)", A25 * 1000, "0.872")
check("  B", B25, "36.96")
A36, B36 = fit_toe(36.0, 0.20, 0.11, 0.05)
s36 = A36 * (math.exp(B36 * 0.20) - 1) + 36.0 * (0.385 - 0.20)
check("rabbit check, E_lin 36, e* 0.20: stress at 38.5 % (MPa; measured 11.7)", s36, "7.7")
# singh2025a (full, Table 1): +/- are SEM, n = 12.
check("singh2025a: SD of E = SEM sqrt(12) (MPa)", 6.10 * math.sqrt(12), "21")
# Proposed reduced relaxation function (derived): G = 0.55 + 0.15 e^-t/10 + 0.15 e^-t/150 + 0.15 e^-t/1500.
G = lambda t: 0.55 + 0.15 * math.exp(-t / 10) + 0.15 * math.exp(-t / 150) + 0.15 * math.exp(-t / 1500)  # noqa: E731
check("proposed G(600 s) (kwan1992a adult rabbit 0.64-0.74 at 10 min)", G(600), "0.653")
check("proposed G(3600 s) (kwan1992a 0.52-0.67 at 1 h)", G(3600), "0.564")
for name, a, b, t1, c, t2, p90, p300 in (("BP 10 %", 0.29, 0.18, 8.85, 0.47, 112.62, "0.50", "0.32"),
                                         ("BP 20 %", 0.38, 0.19, 8.56, 0.40, 109.47, "0.56", "0.41"),
                                         ("tibial 10 %", 0.30, 0.18, 9.63, 0.49, 172.21, "0.59", "0.39"),
                                         ("tibial 20 %", 0.03, 0.15, 14.12, 0.80, 441.90, "0.68", "0.44")):
    g = lambda t: a + b * math.exp(-t / t1) + c * math.exp(-t / t2)  # noqa: E731
    check(f"majmudar2021a {name}: G(90 s)", g(90), p90)
    check(f"majmudar2021a {name}: G(300 s)", g(300), p300)
check("singh2018a: whole-plexus E ratio 10 vs 0.01 mm/s", 5.27 / 2.87, "1.84")
check("singh2018a: terminal-segment E ratio", 14.87 / 4.51, "3.3")
check("30 mmHg in kPa", 30 * 0.133322, "4.0")
check("50 mmHg in kPa", 50 * 0.133322, "6.7")

# ------------------------------------------------------------------ 3. strain and excursion
note("3. strain and excursion bookkeeping (section 4)")
# mihata2025a (full, Tables 3-5): segments 57.3 mm in extension (strain -4.6 % against excised length),
# 62.8 mm at 90 deg.
l0 = 57.3 / (1 - 0.046)
check("mihata2025a: excised length implied by extension (mm)", l0, "60.1")
check("mihata2025a: strain at 90 deg from that length (%; printed mean 4.7)", (62.8 / l0 - 1) * 100, "4.6")
check("mihata2025a: lengthening ext -> 90 deg (mm; printed mean of differences 5.6)", 62.8 - 57.3, "5.5")
# Pinned-wrap excursions from the atlas annotations (r18a_human_nerves_atlas.py): median 24.1, ulnar 20.9 mm.
check("measured / pinned-wrap, median at elbow (wright1996a 12.3 mm)", 12.3 / 24.1, "0.51")
check("measured / pinned-wrap, ulnar at elbow (wright2001a 5.1 mm over 10-90 deg; wrap scaled to 80 deg)",
      5.1 / (20.9 * 80 / 90), "0.27")
check("wright1996a: median excursion at the wrist, total wrist range (mm)", 9.2 + 10.4, "19.6")
check("wright2001a: ulnar elbow + wrist combined excursions (mm)", 21.9 + 23.2, "45.1")

# ------------------------------------------------------------------ 4. force and moment
note("4. nerve force and moment against the arm's gravity moment (section 5)")
A_med = 8.0  # mm^2, median at mid-arm (fisse2021 via R10a, rounded budget value)
EA = 15.0 * A_med  # N (MPa x mm^2)
check("median EA at the composite E_lin 15 MPa, 8 mm^2 (N)", EA, "120")
check("median force at the in situ point, 0.05 MPa (N)", 0.05 * A_med, "0.4")
s_star = A15 * (math.exp(B15 * 0.18) - 1)
F_star = s_star * A_med
check("median force at the end of the toe, e* 0.18 (N)", F_star, "3.8")
r_med = 15.3e-3  # m, from r18a_human_nerves_atlas.py
r_uln = 13.3e-3
check("  its moment about the elbow at 15.3 mm (N m)", F_star * r_med, "0.058")
check("  as a share of the gravity moment (%)", 100 * F_star * r_med / M_grav, "2.5")
# manvell2015a (abstract): ulnar 12.62 N in ULNT3 + horizontal abduction, embalmed.
check("manvell2015a ulnar 12.62 N at 13.3 mm (N m)", 12.62 * r_uln, "0.168")
check("  as a share of the gravity moment (%)", 100 * 12.62 * r_uln / M_grav, "7.2")
# miller2025a (abstract): in situ ulnar constraint tension 0.54-4.28 N.
check("miller2025a upper 4.28 N at 13.3 mm, share of gravity moment (%)", 100 * 4.28 * r_uln / M_grav, "2.4")
# kam2018a (abstract): 10 % strain = 15 N lateral cord -> effective EA.
check("kam2018a: lateral-cord effective EA = 15 N / 0.10 (N)", 15 / 0.10, "150")
# ------------------------------------------------------------------ 5. landmark arithmetic
note("5. course landmarks (section 1) and the annotation cross-check (section 2)")
# Radial division: qawasmi2025b (full, Table 1) 5 +/- 3 mm proximal to the RCJ (95 % CI 2-8);
# capitellum radius 11.6-11.9 mm (project report r3), midpoint 11.7: RCJ about 11.7 mm distal to the axis.
check("radial division distal to the flexion axis (mm)", 11.7 - 5, "6.7")
check("  low end of the CI (mm)", 11.7 - 8, "3.7")
check("  high end of the CI (mm)", 11.7 - 2, "9.7")
check("prasartritha 1993 13 mm proximal to the RCJ -> proximal to the axis (mm)", 13 - 11.7, "1.3")
# folberg2009a (full): SRN emergence 8.65 cm above the RS, radius length 23 cm.
check("SRN emergence as % of radius length from the RS", 100 * 8.65 / 23, "37.6")
# ikemoto2015a (full): axillary nerve 5.32 cm from the anterolateral acromion; humerus 30.3-30.45 cm.
check("axillary nerve below the acromion as % of humerus length", 100 * 5.32 / 30.4, "17.5")
# singh2020a (full): musculocutaneous entry 51.1 mm; atlas humerus 309.7 mm (r18a_human_nerves_atlas.py).
check("musculocutaneous entry / atlas humerus length (%)", 100 * 51.1 / 309.7, "16.5")
# Annotation (r18a_human_nerves_atlas.py) against measured origins.
check("median palmar branch: measured 48.6 mm above the crease minus annotation -0.5 mm (mm)", 48.6 - (-0.5), "49.1")
check("dorsal ulnar branch: root2013a 51 mm minus annotation 26.8 mm (mm)", 51 - 26.8, "24.2")
check("SRN split: samarakoon2011a 55.7 mm minus annotation 48.6 mm (mm)", 55.7 - 48.6, "7.1")
check("radial division: derived 6.7 mm minus annotation 5.4 mm (mm)", 6.7 - 5.4, "1.3")
# duan2022a (full): ulnar CSA 8.83 -> 7.76 mm^2, thickness 2.55 -> 2.06 mm, extension -> 90 deg.
check("duan2022a: ulnar CSA change ext -> 90 deg (%)", 100 * (7.76 / 8.83 - 1), "-12.1")
check("duan2022a: ulnar thickness change (%)", 100 * (2.06 / 2.55 - 1), "-19.2")
# skie1990a (abstract): carpal tunnel area 1.52 / 1.75 / 1.36 cm^2 neutral / 45 ext / 45 flex.
check("skie1990a: area change in 45 deg flexion (%)", 100 * (1.36 / 1.52 - 1), "-10.5")
check("skie1990a: area change in 45 deg extension (%)", 100 * (1.75 / 1.52 - 1), "15.1")
# Neurovascular channel at mid-arm (R10a/R14f budget, about 0.9 cm^2) as a circle: diameter.
check("diameter of a 0.9 cm^2 circular medial bundle channel (mm)", 2 * math.sqrt(90 / math.pi), "10.7")
arith.summary()
