#!/usr/bin/env python3
"""R19c: muscle activation during wrist and elbow strength tests, and what it does to the checks.

Report: docs/plans/accurate-arm-baseline/reports/r19c-strength-test-activation.md.

Inputs are numbers printed in papers or in this project's reports, written below with their source:
- reports/line-model-round2-wrist.md section 1 (a scratch diagnostic of that round; the model at the
  neutral wrist, elbow 90 deg, forearm neutral): ulnar deviation moments by muscle, FCU 7.03, ECU
  4.96, FDS 1.65, FDP 1.31, ED 0.80, EDM 0.83, PL 0.23 N m; peak 17.9 N m at 15 deg ulnar.
- delp1996 (full, read on the rendered scan of the author-hosted PDF): ulnar deviators at neutral
  9.1 N m (range 5.9-11.9), peak 9.5 (SD 2.2); co-contraction of the extensors during flexion up to
  25 %; agonist EMG down to about 40 % of its peak at the end of the range.
- seo2008 (full, author manuscript, numbers only): Table 1 (6 men + 6 women pooled).
- rezende2023 (bioRxiv, CC BY-ND 4.0; Fig. 3 read off the box plots, +/- 3 % of MVC): EDC median
  in ulnar pull about 15 % (quartiles 10-36), in radial pull about 63 % (42-87); FCR in ulnar pull
  about 26 % (14-51).
- bazzucchi2006 (abstract): antagonist triceps 26.0 % (SD 19.0) during flexion MVC, biceps 5.7 %
  (5.2) during extension MVC; arney2025 (full): voluntary activation of young men's elbow flexors
  96.0 %; kohn2018 (full): 93.0 % supinated.
- models/arm/build-report.md: the model's elbow moments scaled to freylaw2012's men (flexion 29.6,
  68.2; extension 36.9, 42.5 N m at 15 and 90 deg) and freylaw2012's means and SDs.

    python3 -I tools/research/r19c/r19c_activation.py
"""
import os
import sys

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "r14"))
import arith  # noqa: E402

check, note = arith.check, arith.note

note("1. ulnar deviation at the neutral wrist, by activation rule (line-model round 2's moments)")
FCU, ECU, PL = 7.03, 4.96, 0.23
FDS, FDP, ED, EDM = 1.65, 1.31, 0.80, 0.83
flexors, extensors = FDS + FDP, ED + EDM
check("finger flexors' ulnar moment, fully active (N m)", flexors, "2.96")
check("finger extensors' ulnar moment, fully active (N m)", extensors, "1.63")
check("all fingers (N m)", flexors + extensors, "4.59")
wrist = FCU + ECU + PL
check("wrist muscles alone (FCU, ECU, PL) (N m)", wrist, "12.22")
MEAN_NEUTRAL, SD = 9.1, 2.2  # delp1996 Table 1 neutral; SD of the peak (none printed at neutral)


def rule(a_flex, a_ext):
    return wrist + a_flex * flexors + a_ext * extensors


for name, af, ae, p_m, p_sd in [
        ("as now: every finger muscle fully active", 1.0, 1.0, "16.81", "3.5"),
        ("finger muscles at rest", 0.0, 0.0, "12.22", "1.4"),
        ("proposed central: flexors 0.30, extensors 0.15", 0.30, 0.15, "13.35", "1.9"),
        ("proposed high: flexors 0.65, extensors 0.36", 0.65, 0.36, "14.73", "2.6")]:
    m = rule(af, ae)
    check(f"{name} (N m)", m, p_m)
    check(f"  SD from delp1996's neutral mean 9.1", (m - MEAN_NEUTRAL) / SD, p_sd)
check("peak over neutral, model as now (17.9/16.8)", 17.9 / 16.8, "1.07")
check("central rule's peak if the same ratio holds (N m)", rule(0.30, 0.15) * 17.9 / 16.8, "14.2")
check("  SD from delp1996's peak 9.5", (rule(0.30, 0.15) * 17.9 / 16.8 - 9.5) / 2.2, "2.1")

note("2. seo2008: what grip does to wrist strength (pooled, Table 1)")
check("flexion: max grip over min grip", 12.2 / 9.1, "1.34")
check("extension: max grip over min grip", 6.0 / 6.6, "0.91")
check("flexion: preferred grip over min grip", 10.6 / 9.1, "1.16")
check("extension: preferred grip over min grip", 6.4 / 6.6, "0.97")
check("grip force during max flexion with max grip over grip strength", 289 / 337, "0.86")
check("grip force during max extension with max grip over grip strength", 181 / 337, "0.54")

note("3. elbow: what voluntary activation and antagonists would do (illustrative, derived)")
note("   flexion = VA x flexors' maximum - a_ant x triceps' active moment; freylaw2012 size")
FLEX = {15: 29.6, 90: 68.2}
EXT = {15: 36.9, 90: 42.5}
MEAS_F = {15: (56.4, 13.5), 90: (60.3, 12.6)}
for angle, p_f, p_sd in [(15, "24.7", "-2.35"), (90, "61.2", "+0.07")]:
    f = 0.96 * FLEX[angle] - 0.10 * EXT[angle]
    check(f"flexion at {angle} deg, VA 0.96, triceps 0.10 (N m)", f, p_f)
    check(f"  SD from freylaw2012", (f - MEAS_F[angle][0]) / MEAS_F[angle][1], p_sd)
check("model as now at 15 deg, SD", (29.6 - 56.4) / 13.5, "-1.99")
note("   a rule that lowers every moment needs the specific tension refitted (it was fitted under")
note("   the current rule): at 90 deg the factor that restores 68.2 N m is")
check("refit factor at 90 deg", 68.2 / (0.96 * 68.2 - 0.10 * 42.5), "1.11")
arith.summary()
