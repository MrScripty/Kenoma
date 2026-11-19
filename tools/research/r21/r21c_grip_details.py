#!/usr/bin/env python3
"""R21c: the grip's floor and its slip reflex, against measured values.

Report: docs/plans/accurate-arm-baseline/reports/r21c-grip-details.md.

    python3 -I tools/research/r21/r21c_grip_details.py

Model values are those of crates/biomech_arm/src/grasp/grip.rs (`GripLaw::default`: S 1.67,
floor 0.5, latency 0.070 s, rise 0.050 s) and the handle (friction 0.45, wrap 1.22), and the
numbers printed in reports/grasp-round3-grip-control.md. Published numbers are typed in beside
their source id and read depth. Standard library only; exits 1 on any mismatch.
"""
import os
import sys

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "r14"))
import arith  # noqa: E402

check, note = arith.check, arith.note
G = 9.80665

# ---------------------------------------------------------------- 1. the model's floor
note("1. the model (grip.rs; grasp-round3)")
S, FLOOR, MU, WRAP = 1.67, 0.5, 0.45, 1.22
W = 2.0 * G
need = W / (2 * WRAP * MU)
check("2 kg static slip need W/(2 w mu) (N)", need, "17.9")
n_min = FLOOR * S * need
check("N_min = 0.5 S W/(2 w mu) (N)", n_min, "14.9")
check("N_min as a fraction of the 2 kg slip need", n_min / need, "0.84")
check("least wanted squeeze in the curl, 17.2 N, over N_min", 17.2 / n_min, "1.15")

# ---------------------------------------------------------------- 2. measured floors
note("2. hiramatsu2015 (full, CC BY): 17 adults, precision grip, 6-200 g, static hold")
for surface, gf6, m6, gf200, m200, p_ratio, p_rel6, p_rel200, p_icpt in [
        ("rayon", 0.18, 0.15, 2.68, 1.19, "3.1", "0.83", "0.44", "0.12"),
        ("sandpaper", 0.13, 0.11, 1.37, 0.61, "2.2", "0.85", "0.45", "0.09")]:
    check(f"{surface}: GF/LF at 6 g", gf6 / (0.006 * G), p_ratio)
    check(f"{surface}: relative margin at 6 g (margin/GF)", m6 / gf6, p_rel6)
    check(f"{surface}: relative margin at 200 g", m200 / gf200, p_rel200)
    slope = (m200 - m6) / (0.200 - 0.006)
    check(f"{surface}: absolute margin extrapolated to zero mass (N)", m6 - slope * 0.006, p_icpt)
note("   so the precision grip has no floor tied to the weight: it falls with the load and")
note("   keeps an absolute margin of about 0.1 N")
# willemet2025 (full, CC BY): pinch on a 293 g object; +0.5 N load step.
check("willemet2025: +0.5 N on a 293 g object, as a fraction of its weight (%)",
      100 * 0.5 / (0.293 * G), "17.4")

# ---------------------------------------------------------------- 3. reflex timing
note("3. reflex latency and rise")
lat = {"johansson1987 slip -> ratio change": (74, 9), "johansson1992b 32 N/s": (80, 9),
       "johansson1992b 8 N/s": (108, 13), "johansson1992b 4 N/s": (138, 27),
       "johansson1992b 2 N/s": (174, 39)}
check("model latency 70 ms within johansson1987 74 +/- 9 ms (z)", (70 - 74) / 9, "-0.44")
check("macefield2003 EMG onset 59.8 ms SE 0.9 (n 13) to model latency, gap (ms)", 70 - 59.8, "10.2")
check("cole1988 response duration 100 ms over the model rise 50 ms", 100 / 50, "2.0")
check("cole1988 response duration 200 ms over the model rise 50 ms", 200 / 50, "4.0")


def min_jerk(s):
    return 10 * s ** 3 - 15 * s ** 4 + 6 * s ** 5


def crossing(target):
    lo, hi = 0.0, 1.0
    for _ in range(60):
        mid = 0.5 * (lo + hi)
        if min_jerk(mid) < target:
            lo = mid
        else:
            hi = mid
    return 0.5 * (lo + hi)


# V7: margin 0.76 at the start, reflex step x2.00; under a constant load the margin is back at 1
# when the step has risen by (1/0.76 - 1)/(2.00 - 1).
need_p = (1 / 0.76 - 1) / (2.00 - 1)
s = check("fraction of the minimum-jerk rise reached when the margin regains 1", crossing(need_p), "0.40")
for rise, printed in [(0.050, "90"), (0.100, "110"), (0.150, "130"), (0.200, "150")]:
    check(f"constant-load recovery time with a {1e3 * rise:.0f} ms rise (ms)", 70 + s * rise * 1e3, printed)
note("   the run printed 81 ms with the 50 ms rise: its load is not constant, so a longer rise")
note("   must be re-run, not read off this estimate; every estimate stays inside 70-200 ms (V7)")

# ---------------------------------------------------------------- 4. White 2015's reach
note("4. white2015's offset surface outside its range")
check("2 kg over white2015's heaviest 0.733 kg", 2.0 / 0.733, "2.7")
check("model gain S/(2 w mu) (N/N)", S / (2 * WRAP * MU), "1.52")
check("model gain over white2015's mean gain 0.85", (S / (2 * WRAP * MU)) / 0.85, "1.79")

arith.summary()
