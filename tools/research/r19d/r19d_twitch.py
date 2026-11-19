#!/usr/bin/env python3
"""R19d section 2: the evoked twitch of the elbow flexors, arney2025 against the model's test.

Report: docs/plans/accurate-arm-baseline/reports/r19d-curl-capacity-twitch.md.

Inputs are numbers printed in papers, written below with source id and read depth:
- arney2025 (full, CC BY 4.0; Europe PMC XML PMC12495135): Table 1 groups (young men 14, young
  women 14, older men 17, older women 15); Table 3 potentiated doublet torque; Results 3.3 MVIC
  torque pooled by age (young 54.9, older 43.7 N m) and by sex (males 66.1, females 30.6 N m);
  Table 3 voluntary activation by TMS (young men 96.0 %).
- kohn2018 (full, CC BY; PMC5789656): 11 men, 23 y; MVC 213.6 N supinated; single twitch over the
  biceps belly, resting 22.1 N and potentiated 34.9 N supinated.
- zoughaib2026 (full, CC BY; registered): triceps twitch 3.4 N m unpotentiated, 7.6 potentiated.
- todd2003 (full, PMC2343213): the same electrode montage stimulates "intramuscular nerve fibres
  innervating biceps and brachialis"; resting twitch 10.6 % of MVC by nerve stimulation (table read
  through a garbled copy: lead only, not computed on).
- Model peak forces after tissue round 14 (execution-ledger.md): biceps 521.9, brachialis 756.6 N;
  murray2000 Table 2 moment arms (registered, full): biceps peak 4.7 / average 3.7 cm, brachialis
  peak 2.6 / average 2.1 cm.

    python3 -I tools/research/r19d/r19d_twitch.py
"""
import os
import sys

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "r14"))
import arith  # noqa: E402

check, note = arith.check, arith.note

note("1. what the test compares with")
check("doublet of young men over MVIC of all men, 15.1/66.1", 15.1 / 66.1, "0.228")
check("doublet of young men over MVIC of all young adults, 15.1/54.9", 15.1 / 54.9, "0.275")

note("2. young men's own MVIC (derived): four groups, three independent pooled means;")
note("   assumption: older/young ratio the same in men and women")
n_ym, n_yf, n_om, n_of = 14, 14, 17, 15
young, older, males, females = 54.9, 43.7, 66.1, 30.6
check("consistency: young+older totals less male+female totals (N m)",
      (young * 28 + older * 32) - (males * 31 + females * 29), "-0.9", tol=0.05)


def solve(r):
    """Young men's MVIC for a given older/young ratio r, from the young and the male totals."""
    # 14 YM + 14 YF = 54.9*28 ; 14 YM + 17 r YM = 66.1*31
    ym = males * 31 / (n_ym + n_om * r)
    yf = (young * 28 - n_ym * ym) / n_yf
    return ym, yf


lo, hi = 0.3, 1.5
for _ in range(80):
    r = 0.5 * (lo + hi)
    ym, yf = solve(r)
    older_total = n_om * r * ym + n_of * r * yf
    if older_total > older * 32:
        hi = r
    else:
        lo = r
r = 0.5 * (lo + hi)
ym, yf = solve(r)
check("older/young ratio that fits all three pooled means", r, "0.78")
check("young men's MVIC (N m), derived", ym, "75.3")
check("young women's MVIC (N m), derived", yf, "34.5")
check("young men's doublet over their own MVIC, derived", 15.1 / ym, "0.201")
note("   bounds: older men at 0.7 or 1.0 of young men")
for ratio, printed in [(0.7, "79.1"), (1.0, "66.1")]:
    check(f"young men's MVIC if older men are {ratio} of young (N m)", males * 31 / (n_ym + n_om * ratio),
          printed)
check("doublet share with 79.1 N m", 15.1 / 79.1, "0.191")

note("3. the twitch, potentiation and the doublet (other studies)")
check("kohn2018: resting single twitch over MVC, supinated", 22.1 / 213.6, "0.103")
check("kohn2018: potentiated single twitch over MVC, supinated", 34.9 / 213.6, "0.163")
check("kohn2018: potentiated over resting, supinated", 34.9 / 22.1, "1.58")
check("zoughaib2026 triceps: potentiated over resting", 7.6 / 3.4, "2.24")
check("arney2025 potentiated doublet share over kohn2018 potentiated single (ratio)", 0.201 / 0.163, "1.23")
check("unpotentiated equivalent of arney2025's share at kohn2018's 1.58", 0.201 / 1.58, "0.127")
note("4. against the muscles' true maximum: MVIC is 96.0 % of it (arney2025 young men, TMS)")
check("doublet over the true maximum of young men, derived", 15.1 / (ym / 0.960), "0.193")

note("5. what is stimulated: biceps alone or biceps and brachialis (model forces, murray2000 arms)")
bic, bra = 521.9, 756.6
check("(biceps + brachialis)/biceps, peak arms 4.7 and 2.6 cm", (bic * 4.7 + bra * 2.6) / (bic * 4.7), "1.80")
check("(biceps + brachialis)/biceps, average arms 3.7 and 2.1 cm", (bic * 3.7 + bra * 2.1) / (bic * 3.7), "1.82")
check("the model's 50 ms biceps pulse (0.176) with brachialis too, x1.80", 0.176 * 1.80, "0.317")
arith.summary()
