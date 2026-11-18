#!/usr/bin/env python3
"""R18e arithmetic: intrinsic hand muscle architecture, the extensor mechanism, the pulleys and the
grip the arm needs to hold a weight.

Report: docs/plans/accurate-arm-baseline/reports/r18e-hand.md.

Inputs are numbers printed in papers (no data files), written below with their source id and read
depth; the report's Sources table gives URLs and licences. Only numbers are taken from closed texts
and from NIH author manuscripts without a reuse licence.

    python3 -I tools/research/r18e/r18e_arithmetic.py

Prints each computed value beside the report's printed one and exits 1 on any mismatch.
"""
import os
import sys

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "r14"))
import arith  # noqa: E402

check, note = arith.check, arith.note
G = 9.80665

# ---------------------------------------------------------------- 1. architecture
note("1. intrinsic muscle architecture")
# mirakhorlo2016 (full, CC BY 4.0), Table 2: PCSA = mass / (0.0010567 g/mm^3 x optimum fibre length).
# (muscle, mass g, optimum fibre length mm, printed PCSA mm^2)
MIR = [
    ("opponens pollicis", 3.7, 29.9, 117.1),
    ("adductor pollicis oblique", 4.2, 30.7, 129.3),
    ("adductor pollicis transverse", 2.3, 40.8, 53.3),
    ("abductor pollicis brevis", 2.3, 49.7, 43.8),
    ("dorsal interosseus 1 (MC1 head)", 2.6, 39.6, 62.1),
    ("dorsal interosseus 1 (MC2 head)", 2.3, 19.6, 110.9),
    ("dorsal interosseus 2", 2.6, 19.9, 123.5),
    ("abductor digiti minimi", 3.6, 37.7, 90.4),
    ("opponens digiti minimi", 2.3, 16.7, 130.2),
    ("lumbrical 1", 0.6, 78.4, 7.2),
]
for name, m, lf, pcsa in MIR:
    check(f"mirakhorlo2016 {name}: PCSA recomputed (mm^2)", m / (0.0010567 * lf), f"{pcsa}", tol=0.6)

# jacobson1992 via wang2014 Table 1 (secondary): mass g, fibre length mm, printed PCSA cm^2.
# A plain mass / (1.056 x fibre length) gives less than the printed PCSA, so Jacobson's PCSA was
# computed from a fibre length normalised to an optimal sarcomere length that Wang's table omits.
JAC = [("L1", 0.57, 55.4, 0.11), ("DI1", 4.67, 31.7, 1.50), ("PI2", 1.56, 25.0, 0.75)]
for name, m, lf, pcsa in JAC:
    raw = m / (1.056 * lf / 10.0)
    check(f"jacobson1992 {name}: mass/(1.056 x printed fibre length) (cm^2)", raw,
          {"L1": "0.097", "DI1": "1.40", "PI2": "0.59"}[name])
    check(f"jacobson1992 {name}: printed PCSA / that value", pcsa / raw,
          {"L1": "1.13", "DI1": "1.08", "PI2": "1.27"}[name])

# Peak force at the specific tension the project uses (saul2015, 50.8 N/cm^2; also McFarland 2023).
ST = 50.8
check("DI1 peak force from jacobson1992 PCSA 1.50 cm^2 (N)", 1.50 * ST, "76")
check("all four lumbricals, jacobson1992 PCSA 0.11+0.08+0.08+0.06 cm^2 (N)", (0.11 + 0.08 + 0.08 + 0.06) * ST, "17")
check("adductor pollicis, PCSA 4.00 cm^2 (valerocuevas2003 Table 1) (N)", 4.00 * ST, "203")
check("dorsal + palmar interossei, jacobson1992 PCSA summed (cm^2)", 1.50 + 1.34 + 0.95 + 0.91 + 0.75 + 0.65 + 0.61, "6.71")
check("  their peak force (N)", (1.50 + 1.34 + 0.95 + 0.91 + 0.75 + 0.65 + 0.61) * ST, "341")
# Holzbaur 2005 Table 1 (in reference/measurements): FDP four slips 68.3+81.7+64.1+79.7 N, FDS 61.2+91+57.9+16.5 N
# at 45 N/cm^2 (forearm and hand); PCSA = F/45.
fdp_pcsa = (68.3 + 81.7 + 64.1 + 79.7) / 45.0
check("holzbaur2005: FDP four slips, PCSA (cm^2)", fdp_pcsa, "6.53")
check("lumbrical L1 PCSA / FDP index slip PCSA (68.3/45)", 0.11 / (68.3 / 45.0), "0.072")

# Kerkhof 2017 thesis Table 3 (full): MRI 3-D model volume vs submersion (mm^3) and printed difference (%).
note("kerkhof2017: the printed % differences do not follow from the printed volumes")
for name, mri, sub, pr in [("ADM", 8979, 10000, 10), ("ADP", 15745, 17000, 13), ("FPB+APB", 13484, 12500, 10),
                           ("IO1", 7854, 9000, 11), ("L1-4", 4100, 4000, 1), ("OPP", 4292, 4500, 2)]:
    check(f"kerkhof2017 {name}: (submersion - MRI)/MRI (%), printed +{pr}", 100 * (sub - mri) / mri,
          {"ADM": "11.4", "ADP": "8.0", "FPB+APB": "-7.3", "IO1": "14.6", "L1-4": "-2.4", "OPP": "4.8"}[name])

check("kerkhof2017 adductor MRI 15 745 mm^3 / mirakhorlo2016 adductor (4.2+2.3 g)/1.0567", 15.745 / ((4.2 + 2.3) / 1.0567), "2.6")
check("  mirakhorlo2016 adductor volume (cm^3)", (4.2 + 2.3) / 1.0567, "6.2")

# ---------------------------------------------------------------- 2. extensor mechanism
note("2. extensor mechanism")
# lee2008 (full, NIH author manuscript), Table 3: EDC 11.8 N applied; slip forces (N) at MCP 0 deg.
ts_ext, cs_ext = 5.05, 3.44     # PIP, DIP = (0, 0)
ts_flex, cs_flex = 1.78, 1.55   # PIP, DIP = (45, 30)
check("lee2008 EDC, all extended: fraction of 11.8 N reaching the two slips", (ts_ext + cs_ext) / 11.8, "0.72")
check("lee2008 EDC, IP flexed 45/30: that fraction", (ts_flex + cs_flex) / 11.8, "0.28")
check("lee2008 EDC, all extended: terminal / (terminal + central)", ts_ext / (ts_ext + cs_ext), "0.59")
check("lee2008 EDC, MCP 60, IP extended: fraction reaching the slips (3.40+1.43)/11.8", (3.40 + 1.43) / 11.8, "0.41")
# qian2014 (full, NIH author manuscript), Table 1: clamp modulus (MPa), thickness (mm).
check("qian2014 central slip / over-MCP clamp modulus", 100.76 / 53.16, "1.90")
check("qian2014 terminal slip / proximal-to-MCP ultimate load", 36.55 / 96.00, "0.38")
# garcia-elias1991b (abstract) 275 N/mm central band vs qian2014 45.84 N/mm (2 mm wide strip).
check("garciaelias1991b central band 275 N/mm / qian2014 central band strip 45.84 N/mm", 275 / 45.84, "6.0")

# ---------------------------------------------------------------- 3. pulleys
note("3. pulleys and bowstringing")
# iruretagoiena2023 (full, CC BY): tendon-to-bone distance medians, intact 0.95 mm, complete A2 cut 3.66 mm.
check("iruretagoiena2023: tendon-to-bone distance gained when A2 is cut (mm)", 3.66 - 0.95, "2.71")
# halat2025 (full, CC BY): native A2 failure in crimp position 375 +/- 70 N (9 fingers);
# schweizer2001 (abstract): A2 load up to 116 N, about 3 x fingertip force.
check("schweizer2001: fingertip force implied by 116 N at 3x (N)", 116 / 3, "39")
check("halat2025 native A2 failure / schweizer2001 peak in vivo A2 load", 375 / 116, "3.2")

import math
check("capstan: tension change over 90 deg at mu 0.016 (uchiyama2008, canine) (%)", 100 * (math.exp(0.016 * math.pi / 2) - 1), "2.5")

# ---------------------------------------------------------------- 4. grip
note("4. grip strength and what holding a weight asks of the forearm")
check("dodds2014: men's peak median grip 51 kg (N)", 51 * G, "500")
check("dodds2014: women's peak median grip 31 kg (N)", 31 * G, "304")
check("mcfarland2023: simulated max grip / o'driscoll experimental (436.4/402.1)", 436.4 / 402.1, "1.085")
check("mcfarland2023: finger shares sum (%)", 42.2 + 23.3 + 23.0 + 11.5, "100.0")
check("kursa2005: FDP + FDS tendon force per newton at the fingertip", 2.4 + 1.5, "3.9")
check("kursa2005: FDP / FDS tension ratio", 2.4 / 1.5, "1.6")
check("schuind1992: peak FDP/FDS/FPL tendon force in tip pinch 12.0 kgf (N)", 12.0 * G, "118")
check("schuind1992: per unit pinch force (12.0 / 3.5 kgf)", 12.0 / 3.5, "3.4")

# Derived example (judgement; section 7.3): a weight held in the fingers, load shared by the four
# fingers, extrinsic flexor tension T = k x W with k between 1.5 (load near the joints, hook grip;
# assumption) and 3.9 (kursa2005, fingertip load); wrist flexion moment of the extrinsic flexors
# = T x r with r = 0.014 m (holzbaur2005 Table 1 ma_ave: FDS 0.015-0.016 m, FDP 0.012-0.013 m; the
# paper does not state the coordinate; wrist flexion is inferred from the signs, see
# reference/measurements/b_holzbaur2005_average_moment_arm_definition.csv).
r = 0.014
for kg in (2, 10):
    W = kg * G
    for k in (1.5, 3.9):
        T = k * W
        check(f"derived: {kg} kg, k {k}: extrinsic flexor tension (N)", T,
              {(2, 1.5): "29", (2, 3.9): "76", (10, 1.5): "147", (10, 3.9): "382"}[(kg, k)])
        check(f"derived: {kg} kg, k {k}: their wrist flexion moment (N m)", T * r,
              {(2, 1.5): "0.41", (2, 3.9): "1.07", (10, 1.5): "2.06", (10, 3.9): "5.35"}[(kg, k)])
# Kozin 1999 (abstract): grip loss 38 % ulnar block, 32 % median, 49 % both: intrinsic-dependent share.
check("kozin1999: grip left after both nerve blocks (fraction)", 1 - 0.49, "0.51")

arith.summary()
