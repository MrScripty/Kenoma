"""R13a (r13a-distal-attachments.md): the report's "computed here" arithmetic, recomputed.

No scratch script of round R13 survived; this is our reconstruction from the report's wording.
Murray's fibre lengths are read from the committed table
reference/measurements/a_murray2000_table2_elbow_muscle_summary.csv
(sha256 537173149d26a5e5e21dbc7432fb732d67afb26cbbf664634a4028cb95214ec9).

Items:
- summary 4 and section 3: projection of a pennate fibre, L sin(a) across and L cos(a) along
  (86 mm and Murray's 99 mm at 9 deg);
- section 2.1: brachialis 9.9 cm at 2.8 um renormalised to 2.7 um; triceps lateral head 9.3 cm at
  2.8 um renormalised to 2.7 um;
- section 3: articularis cubiti length change, 15 mm moment arm over 0-120 deg, as a share of a
  45-54 mm muscle.

Renormalising a fibre of n sarcomeres from sarcomere length s1 to s2 gives L s2 / s1.

Command:  python3 -I tools/research/r13/r13a_arithmetic.py
Expected: all "ok" except one MISMATCH (exit status 1): the triceps lateral head at 2.7 um is
9.3 x 2.7 / 2.8 = 9.0 cm, not 9.6 (the report divided where it should multiply; its conclusion,
that Holzbaur's 11.4 cm matches neither, is unchanged).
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
lf = {m: float(rows[m]["optimal_fascicle_length_mean_orig"]) for m in ("brachialis", "triceps brachii lateral head")}
check("murray2000 brachialis fascicle, cm (table)", lf["brachialis"], "9.9")
check("murray2000 triceps lateral head fascicle, cm (table)", lf["triceps brachii lateral head"], "9.3")

print("-- summary 4 and section 3: pennate fibre projections at 9 deg")
a = math.radians(9)
check("86 mm along, mm", 86 * math.cos(a), "85")
check("86 mm across (thickness), mm", 86 * math.sin(a), "13.5")
check("99 mm along, mm", 99 * math.cos(a), "98")
check("99 mm across, mm", 99 * math.sin(a), "15.5")

print("-- section 2.1: renormalising Murray's lengths from 2.8 to 2.7 um")
check("brachialis at 2.7 um, cm", lf["brachialis"] * 2.7 / 2.8, "9.5")
check("triceps lateral head at 2.7 um, cm", lf["triceps brachii lateral head"] * 2.7 / 2.8, "9.6")
note(f"9.6 is 9.3 x 2.8 / 2.7 = {9.3 * 2.8 / 2.7:.2f}, the inverse ratio; brachialis in the same table used 2.7/2.8")

print("-- section 3: articularis cubiti over 0-120 deg")
dl = 15 * math.radians(120)
check("length change, mm (15 mm x 2.09 rad)", dl, "31", tol=0.5)
check("share of a 54 mm muscle, %", 100 * 31 / 54, "57")
check("share of a 45 mm muscle, %", 100 * 31 / 45, "69")
note(f"with the unrounded {dl:.1f} mm the shares are {100 * dl / 54:.0f}-{100 * dl / 45:.0f} %")

summary()
