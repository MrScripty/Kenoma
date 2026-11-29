"""R13c (r13c-tissue-interfaces.md): sliding demanded by the kinematics, lubricant drag and interface law.

The report's arithmetic was "done by hand or in a few lines of Python in the session's scratch
directory"; nothing survived (searched local/scratch-archive-2026-11-17/). This is our
reconstruction from the report's stated assumptions.

Input read from the repository: murray2000's average moment arms (20-120 deg for the flexors,
30-120 deg for triceps), reference/measurements/a_murray2000_table2_elbow_muscle_summary.csv
(sha256 537173149d26a5e5e21dbc7432fb732d67afb26cbbf664634a4028cb95214ec9), and its biceps PCSA.
Other inputs are printed values named by source id in the report.

Items: summary 2-4; section 2.1 (G = E/3); 2.2 "Computed here" (hyaluronan viscosity by Cowman's
relations, Couette shear, force over an interface); 2.4 excursion table (r times the angle range,
tendons inextensible, as the report states: 1.745 rad for flexors, 1.571 rad for triceps) and the
slips between neighbours; 4.4 parameter table (k_t, tau_max) and the check.

Command:  python3 -I tools/research/r13/r13c_sliding.py
Expected: exit status 1 with four MISMATCH lines: summary 4's linear-spring shear over 28 mm is
28-280 kPa at k_t 1e6-1e7 Pa/m, not 26-260 (two lines); and two rounding slips in 2.2 (viscosity
ratio 1.0647 printed 1.07; eta_sp 6.24 printed 6.3 from summing rounded terms) that change no
conclusion.
"""
import csv
import math
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from arith import check, note, summary  # noqa: E402

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", "..", ".."))
TABLE = os.path.join(ROOT, "reference", "measurements", "a_murray2000_table2_elbow_muscle_summary.csv")
with open(TABLE, newline="") as fh:
    rows = {r["muscle"]: r for r in csv.DictReader(fh)}


def arm(m):
    return float(rows[m]["average_moment_arm_mean_orig"])  # cm


print("-- 2.4: excursions over the range (r times angle)")
FLEX, EXT = math.radians(100), math.radians(90)
check("flexor range 20-120 deg, rad", FLEX, "1.745")
check("triceps range 30-120 deg, rad", EXT, "1.571")
FLEX, EXT = 1.745, 1.571  # the report multiplies by the rounded angles
exc = {}
for m, label, printed, rng in (("biceps brachii", "biceps", "64.6", FLEX), ("brachialis", "brachialis", "36.6", FLEX),
                               ("brachioradialis", "brachioradialis", "94.2", FLEX),
                               ("extensor carpi radialis longus", "ECRL", "36.6", FLEX),
                               ("pronator teres", "pronator teres", "20.9", FLEX), ("triceps brachii", "triceps", "31.4", EXT)):
    exc[label] = check(f"{label}: {arm(m)} cm, excursion mm", 10 * arm(m) * rng, printed)

print("-- summary 2 and 2.4: slip between neighbours")
bb = exc["biceps"] - exc["brachialis"]
br = exc["brachioradialis"] - exc["brachialis"]
check("biceps over brachialis at the distal ends, mm", bb, "28")
check("brachioradialis beside brachialis, mm", br, "58")
check("biceps belly half way along, mm", exc["biceps"] / 2, "32")
check("28 mm in 8 mm cells", 28 / 8, "3.5")
check("58 mm in 8 mm cells", 58 / 8, "7", tol=0.3)

print("-- 2.1: shear modulus of loose tissue, G = E/3 (iatridis2003)")
check("equilibrium, kPa", 2.75 / 3, "0.92")
check("instantaneous, kPa", 4.77 / 3, "1.59")

print("-- 2.2 / summary 3: hyaluronan viscosity (cowman2015) and Couette shear")
check("[eta] = 0.029 M^0.80 at 1 MDa, cm3/g", 0.029 * 1e6 ** 0.80, "1800", tol=50)


def eta_sp(x):  # Berriaud fit, as quoted by cowman2015; x = c[eta]
    return x + 0.42 * x * x + 7.77e-3 * x ** 4.18


ETA_W37 = 0.692  # mPa s, water at 37 C (standard value; the report's 0.74 / 1.07 implies 0.69)
x1 = 35e-6 * 1800
check("c[eta] at 35 ug/ml, 1 MDa", x1, "0.063")
check("viscosity ratio at 35 ug/ml", 1 + eta_sp(x1), "1.07")
note("1.0647 rounds to 1.06; the viscosity 0.74 mPa s is unaffected")
check("viscosity at 35 ug/ml, mPa s", (1 + eta_sp(x1)) * ETA_W37, "0.74")
check("viscosity at 6 ug/ml, mPa s", (1 + eta_sp(6e-6 * 1800)) * ETA_W37, "0.7")
x2 = 0.35e-3 * 7700
check("c[eta] at 0.35 mg/ml, 6 MDa", x2, "2.7")
check("eta_sp there", eta_sp(x2), "6.3")
note("the report summed its rounded terms 2.7 + 3.1 + 0.5; unrounded it is 6.24")
check("its three terms: 0.42 (c[eta])^2", 0.42 * x2 ** 2, "3.1")
check("its three terms: 7.77e-3 (c[eta])^4.18", 7.77e-3 * x2 ** 4.18, "0.5")
check("viscosity there, mPa s", (1 + eta_sp(x2)) * ETA_W37, "5")
v = 0.028 / 0.5
check("sliding speed, 28 mm in 0.5 s, m/s", v, "0.06")
t_lo, t_hi = 0.7e-3 * 0.06 / 100e-6, 5e-3 * 0.06 / 20e-6
check("Couette shear, low (0.7 mPa s, 100 um), Pa", t_lo, "0.4")
check("Couette shear, high (5 mPa s, 20 um), Pa", t_hi, "15")
check("over 40 cm2 at the high shear, N", t_hi * 40e-4, "0.06")
F = 5.1 * 50.8
check("biceps peak force 5.1 cm2 x 50.8 N/cm2, N", F, "260", tol=1.5)
check("biceps PCSA from the table, cm2", float(rows["biceps brachii combined"]["pcsa_mean_orig"]), "5.1")
check("orders of magnitude below the biceps force", math.log10(F / (t_hi * 40e-4)), "3.5", tol=0.5)

print("-- summary 4 and 4.4: stiffness and strength of the interface")
check("k_t from G/h, h 1 mm, Pa/m", 0.9e3 / 1e-3, "0.9e6")
check("k_t from G/h, h 0.1 mm, Pa/m", 0.9e3 / 1e-4, "9e6")
check("k_t from bernabei2016 0.24 N/mm over 150 mm2, Pa/m", 240 / 150e-6, "1.6e6")
check("k_t from bernabei2016 0.24 N/mm over 50 mm2, Pa/m", 240 / 50e-6, "4.8e6")
check("linear spring over 28 mm at 1e6 Pa/m, kPa", 1e6 * 0.028 / 1e3, "26")
check("linear spring over 28 mm at 1e7 Pa/m, kPa", 1e7 * 0.028 / 1e3, "260")
note("28 mm x 1e6-1e7 Pa/m = 28-280 kPa; 26-260 would need 26 mm of slip")
check("tau_max from tian2012, 5 N over 150 cm2, kPa", 5 / 150e-4 / 1e3, "0.3")
check("tau_max from tian2012, 5 N over 50 cm2, kPa", 5 / 50e-4 / 1e3, "1")
check("tau_max from diong2019, 0.034 N over 30 cm2, Pa", 0.034 / 30e-4, "11")
check("tau_max from diong2019, 0.034 N over 10 cm2, Pa", 0.034 / 10e-4, "34")
check("check: 40 cm2 at 100 Pa, N", 40e-4 * 100, "0.4")
check("check: 40 cm2 at 1000 Pa, N", 40e-4 * 1000, "4")
check("check: share of 260 N, low, %", 100 * 0.4 / 260, "0.15")
check("check: share of 260 N, high, %", 100 * 4 / 260, "1.5")

summary()
