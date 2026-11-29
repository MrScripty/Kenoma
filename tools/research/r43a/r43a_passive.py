#!/usr/bin/env python3
"""R43a: the line muscles' passive curve beyond its measured range, against measured lengths.

Run with `python3 -I tools/research/r43a/r43a_passive.py`. Standard library only; reads nothing.
Every input is a printed value with its registry id (docs/plans/accurate-arm-baseline/reports/
r43a-passive-long-lengths.md). Every output is our arithmetic (derived).
"""
import math

# The model's passive curve (crates/biomech/src/muscle/curves.rs, PassiveForceLength; passive-m1.md
# section 2): persad2021's fit, shape 9.86, strain at F0 0.50.
K, E0 = 9.86, 0.50
SPECIFIC_TENSION_KPA = 587.0  # spec.toml [specific_tension], 58.7 N/cm2
OPTIMAL_SARCOMERE_UM = 2.7     # the model's normalisation (spec.toml, register)


def passive(l):
    low = math.exp(K * (0.2 - 1.0) / E0)
    return (math.exp(K * (l - 1.0) / E0) - low) / (math.exp(K) - low)


def inverse(f):
    return 1.0 + E0 / K * math.log(f * (math.exp(K) - math.exp(K * (0.2 - 1.0) / E0)))


checks = []


def check(name, ok):
    checks.append((name, ok))
    print(("ok   " if ok else "FAIL ") + name)


print("== 1. The curve at long lengths (derived)")
for l in (1.20, 1.31, 1.34, 1.344, 1.37, 1.40, 1.42, 1.44, 1.48, 1.50, 1.54, 1.56, 1.58, 1.60):
    f = passive(l)
    print(f"l {l:.3f}: f {f:.4f} F0, stress {f * SPECIFIC_TENSION_KPA:8.1f} kPa")
print(f"length at 5 F0: {inverse(5.0):.3f}; at 1 F0: {inverse(1.0):.3f}")
check("f(1.5) = 1 within 1 %", abs(passive(1.5) - 1.0) < 0.01)
check("f(1.344) (persad2021 JC4, 3.63 um) within 10 % of its 27.83 kPa / 587 kPa",
      abs(passive(3.63 / 2.7) * SPECIFIC_TENSION_KPA / 27.83 - 1.0) < 0.10)
# passive-m1.md section 2 prints f(1.34) = 0.084; the curve gives 0.043 there, and 0.084 at 1.374.
print(f"passive-m1's quoted f(1.34) = 0.084 is reached at l = {inverse(0.084):.3f}")

print("\n== 2. Rates of rise (per unit of l = sarcomere length / 2.7 um; derived)")
# persad2021: JC1 3.24 um, 1.60 kPa; JC4 3.63 um, 27.83 kPa (whole gracilis, in vivo, n 11).
rate_persad = math.log(27.83 / 1.60) / ((3.63 - 3.24) / OPTIMAL_SARCOMERE_UM)
# debruin2014: control FCU fascicles about 37, 81, 147 kPa at 3.0, 3.5, 4.0 um (Fig. 2A, read
# approximately; 10 controls, 20 C).
fascicle = {3.0: 37.0, 3.5: 81.0, 4.0: 147.0}
rate_fcu_low = math.log(81.0 / 37.0) / (0.5 / OPTIMAL_SARCOMERE_UM)
rate_fcu_high = math.log(147.0 / 81.0) / (0.5 / OPTIMAL_SARCOMERE_UM)
print(f"persad2021 whole gracilis, 3.24-3.63 um: {rate_persad:.1f} (model curve: {K / E0:.1f})")
print(f"debruin2014 FCU fascicles, 3.0-3.5 um: {rate_fcu_low:.1f}; 3.5-4.0 um: {rate_fcu_high:.1f}")
for sl, kpa in fascicle.items():
    l = sl / OPTIMAL_SARCOMERE_UM
    print(f"  FCU fascicles at {sl} um (l {l:.3f}): {kpa / SPECIFIC_TENSION_KPA:.3f} of 587 kPa;"
          f" the model's curve there {passive(l):.3f}")
check("the model's rate equals persad2021's to 1 %", abs(rate_persad / (K / E0) - 1.0) < 0.01)

print("\n== 3. Measured operating lengths beyond l = 1.34 (l = sarcomere length / 2.7 um; derived)")
lengths = [
    ("biceps, elbow 25 deg, shoulder abducted 85 (adkins2021pnas + sanchez2015, n 8)", 3.53),
    ("ECRB, wrist flexed 45 deg (cromie2013, in vivo, n 7)", 3.58),
    ("ECRB, intraoperative, elbow 20 deg (ljung1999, n 7)", 3.85),
    ("ECRB, intraoperative, wrist neutral, largest pooled (lieber1997acta, n 13)", 3.81),
    ("brachioradialis, full extension (murray2005isb + lieber2005br pooled, n 19)", 3.83),
    ("transferred muscles at attachment (friden1998, n 22)", 3.78),
    ("FCU, wrist fully extended (lieber1997fcu, n 5)", 4.16),
    ("FCU, wrist fully extended, fingers flexed (lieber1996fcu, n 5)", 4.22),
    ("extensor digitorum, fingers fully flexed, mean of 3 (llewellyn2008)", (3.15 + 3.39 + 3.25) / 3),
    ("extensor digitorum, fingers fully extended, mean of 3 (llewellyn2008)", (2.97 + 3.24 + 3.12) / 3),
]
for name, sl in lengths:
    l = sl / OPTIMAL_SARCOMERE_UM
    tag = "beyond 1.344" if l > 3.63 / 2.7 else "inside"
    print(f"{name}: {sl:.2f} um, l {l:.3f} ({tag}); model curve {passive(l):.3f} F0")

print("\n== 4. Excursion: sarcomeres against the line (derived)")
ed_change = (3.15 + 3.39 + 3.25) / 3 - (2.97 + 3.24 + 3.12) / 3
print(f"extensor digitorum, fingers extended to fully flexed: {ed_change:.3f} um, "
      f"{ed_change / OPTIMAL_SARCOMERE_UM:.3f} of l (llewellyn2008, wrist braced, angle not stated)")
print(f"ECRB, wrist 45 extension to 45 flexion: 0.65 um, {0.65 / OPTIMAL_SARCOMERE_UM:.3f} of l "
      "(cromie2013)")
check("ED change is under 0.1 of l", ed_change / OPTIMAL_SARCOMERE_UM < 0.1)

print("\n== 5. The one whole-muscle passive force at full wrist extension (judged comparison)")
# smeulders2004jor: spastic FCU of 14 CP patients, intraoperative; at maximal wrist extension
# active force over 80 % of its maximum and passive force 0.7-18 % of maximum active force.
for sl in (4.16, 4.22):
    l = sl / OPTIMAL_SARCOMERE_UM
    print(f"normal FCU at full extension, l {l:.3f}: the model's curve gives {passive(l):.2f} F0;"
          f" smeulders2004jor's spastic FCU carried 0.007-0.18 of its maximum active force")
check("the extrapolation exceeds the spastic bound tenfold at l 1.54",
      passive(4.16 / 2.7) > 10 * 0.18)

print("\n== 6. Frey-Law's angle profile, men, isometric flexion (freylaw2012; passive-m1 6.1)")
measured = {15: 56.4, 40: 62.9, 65: 63.0, 90: 60.3, 110: 56.4}
model = {15: 29.0, 40: 45.7, 65: 64.8, 90: 68.8, 110: 55.7}
for angle in measured:
    print(f"{angle:3d} deg: measured {measured[angle] / max(measured.values()):.3f} of the peak, "
          f"model {model[angle] / max(model.values()):.3f}")
print(f"15 deg against 65 deg: measured {measured[15] / measured[65]:.3f}, model {model[15] / model[65]:.3f}")
print(f"the model's 15 deg shortfall: {measured[15] - model[15]:.1f} N m")

failed = [name for name, ok in checks if not ok]
print(f"\n{len(checks) - len(failed)} of {len(checks)} checks")
raise SystemExit(1 if failed else 0)
