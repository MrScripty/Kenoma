"""R14a (r14a-triceps.md): the report's arithmetic, recomputed.

- Section 1.3: mean extension moment arms of the triceps heads and regions over ettema1998's three
  specimens at 70, 95 and 120 deg (as printed), from the committed
  reference/measurements/a_ettema1998_table2_elbow_forearm_moment_arms.csv (rows with motion
  "elbow flexion-extension"; every row of a specimen, angle and segment averaged), and the
  muscle-tendon length change over 70-120 deg by the trapezoid rule. This is the "1.6 mm" spread of
  summary item 2 and of the proposed CSV row.
- Section 2.3: same-study ratios of medial- to lateral-head fibre length, scaled to Murray's lateral head.
- Sections 2.4, 2.5, 3, 4.1: the operating range, PCSA ratio, articularis cubiti numbers and the
  radial groove's band.

Command:  python3 -I tools/research/r14/r14a_arithmetic.py
Expected: every line "ok"; exit 0. Input checksum printed (sha256 of the ettema1998 CSV).
"""
import collections
import csv
import hashlib
import math
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from arith import check, note, summary  # noqa: E402

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", "..", ".."))
ETTEMA = os.path.join(ROOT, "reference", "measurements", "a_ettema1998_table2_elbow_forearm_moment_arms.csv")
# R14n withdrew 297 of the table's rows, among them most triceps rows, to the git-ignored local copy on
# 2026-11-18 (tools/data/r14n_withdraw.py). The full table is read from that copy when it is present
# ($KENOMA_LOCAL, default local/); without it section 1.3's means no longer match the report.
LOCAL_ETTEMA = os.path.join(os.environ.get("KENOMA_LOCAL", os.path.join(ROOT, "local")), "r14n-withdrawn-2026-11-18",
                            "reference", "measurements", os.path.basename(ETTEMA))
if os.path.isfile(LOCAL_ETTEMA):
    ETTEMA = LOCAL_ETTEMA

with open(ETTEMA, "rb") as fh:
    print("sha256", hashlib.sha256(fh.read()).hexdigest(), ETTEMA)
acc = collections.defaultdict(list)
with open(ETTEMA, newline="", encoding="utf-8") as fh:
    for r in csv.DictReader(fh):
        if r["muscle"].startswith("triceps") and r["motion"] == "elbow flexion-extension":
            acc[(r["abbreviation"], int(r["joint_angle_orig"]))].append(-float(r["moment_arm_orig"]))

if ETTEMA != LOCAL_ETTEMA:
    sys.exit(f"section 1.3 needs the full ettema1998 table; no local copy at {LOCAL_ETTEMA}")
print("-- section 1.3: mean extension moment arms, mm")
PRINTED = {"TBlh": ("19.5", "24.5", "26.6"), "TBl-p": ("16.9", "25.5", "34.8"), "TBl-d": ("18.3", "25.9", "30.0"),
           "TBm-p": ("19.3", "24.3", "29.2"), "TBm-d": ("17.4", "24.2", "30.7")}
mean = {}
for seg, printed in PRINTED.items():
    for ang, p in zip((70, 95, 120), printed):
        v = acc[(seg, ang)]
        mean[(seg, ang)] = sum(v) / len(v)
        check(f"{seg} at {ang} (n rows {len(v)})", mean[(seg, ang)], p)
h = math.radians(25)
dL = {s: h * ((mean[(s, 70)] + mean[(s, 95)]) / 2 + (mean[(s, 95)] + mean[(s, 120)]) / 2) for s in PRINTED}
for s, p in [("TBlh", "20.8"), ("TBl-p", "22.4"), ("TBm-p", "21.2"), ("TBm-d", "21.1")]:
    check(f"MTU length change 70-120 deg, {s}, mm", dL[s], p)
four = [dL[s] for s in ("TBlh", "TBl-p", "TBm-p", "TBm-d")]
check("spread of the four, mm", max(four) - min(four), "1.6")
note(f"lateral distal (not in the report's list) {dL['TBl-d']:.1f} mm; all five spread {max(dL.values()) - min(dL.values()):.1f} mm")
check("70-120 deg in rad", math.radians(50), "0.873")

print("-- section 2.3: medial / lateral fibre length")
r = [check("friden2001 64.5/66.5", 64.5 / 66.5, "0.97"), check("li2016 healthy 8.8/11.0", 8.8 / 11.0, "0.80"),
     check("li2016 hemiparetic 10.9/12.8", 10.9 / 12.8, "0.85"), check("ruggiero2016 3.2/4.7", 3.2 / 4.7, "0.68")]
check("langenderfer 14.5/10.3", 14.5 / 10.3, "1.41")
r = [round(x, 2) for x in r]
check("mean of the four human ratios", sum(r) / 4, "0.83")
check("lowest ratio x Murray's 93 mm", 0.68 * 93, "63")
check("highest ratio x Murray's 96 mm", 0.97 * 96, "93")
note(f"the summary item 3 prints 63-90 mm: 0.97 x 93 = {0.97 * 93:.1f}; section 2.3 prints 63-93")
check("centre, mean ratio x 93", 0.83 * 93, "77")
check("centre, mean ratio x 96", 0.83 * 96, "80")

print("-- section 2.4: operating range")
check("MTU change 20 mm x 2.53 rad", 20 * math.radians(145), "51", tol=0.6)
check("0-145 deg in rad", math.radians(145), "2.53")
check("low, 17 mm", 17 * 2.53, "43")
check("high, 24 mm", 24 * 2.53, "61")
check("fibre change with 10 deg pennation", 51 * math.cos(math.radians(10)), "50", tol=0.5)
check("L >= 50 / 1.1", 50 / 1.1, "45")
check("L >= 50 / 0.6", 50 / 0.6, "83")
check("range at 64.5 mm, %", 100 * 50 / 64.5, "78")
check("  low end of L", 1 - 50 / 64.5 / 2, "0.62")
check("  high end of L", 1 + 50 / 64.5 / 2, "1.40", tol=0.015)
note(f"symmetric about L: 1 +- {50 / 64.5 / 2:.3f}, i.e. 0.61-1.39; the report prints 0.62-1.40")
check("range at 75 mm, %", 100 * 50 / 75, "67")
check("range at 114 mm, %", 100 * 50 / 114, "44")
check("Fridén lateral shorter than Murray's 93, %", 100 * (1 - 66.5 / 93), "28", tol=0.6)
check("Fridén lateral shorter than Murray's 96, %", 100 * (1 - 66.5 / 96), "31")

print("-- section 2.5 and 3")
check("PCSA rise holding volume, 114/75", 114 / 75, "1.52")
check("saito2016 11 mm on 59 mm, %", 100 * 11 / 59, "19")
rng = 15 * math.radians(145)
check("articularis cubiti range, 15 mm lever over 0-145 deg, mm", rng, "38")
check("  low end of 50 mm", 1 - rng / 50 / 2, "0.62")
check("  high end of 50 mm", 1 + rng / 50 / 2, "1.38")

print("-- section 4.1: the radial groove's band")
check("upper edge 20.7 cm / 33.5 cm, %", 100 * 20.7 / 33.5, "62")
check("lower edge 10.9 cm / 33.5 cm, %", 100 * 10.9 / 33.5, "33")
summary()
