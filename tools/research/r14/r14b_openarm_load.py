"""R14b section 1 table and CSV row: biceps mid-belly shape change under wrist load, OpenArm 2.0.

Pools the committed reference/measurements/f_openarm2_biceps_load_change.csv (computed by us with
tools/data/openarm/biceps_shape.py from the OpenArm 2.0 segmentations, CC BY 4.0, `openarm_simtk`):
per load (p0, p1, p3, p5), the rows with statistic "subject value" and both scans usable, over all
subjects and elbow angles (0-90 deg); mean and sample SD of the 40-60 % (mid-belly) width and
thickness changes and of the volume change.

Command:  python3 -I tools/research/r14/r14b_openarm_load.py
Expected: p0 width +1.7 +- 5.0 (13 pairs), p1 -1.0 +- 7.6 (16), p3 -0.5 +- 5.5 (16), p5 -3.1 +- 6.3 mm
(11); thickness +1.3 +- 3.7, -0.7 +- 4.9, -0.6 +- 4.6, -2.9 +- 5.5; volume change -3 to +8 %,
SD 18-23 %; and the number of subjects contributing.
"""
import csv
import hashlib
import os
import statistics as st
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from arith import check, note, summary  # noqa: E402

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", "..", ".."))
CSV = os.path.join(ROOT, "reference", "measurements", "f_openarm2_biceps_load_change.csv")
PRINTED = {"p0": ("13", "1.7", "5.0", "1.3", "3.7"), "p1": ("16", "-1.0", "7.6", "-0.7", "4.9"),
           "p3": ("16", "-0.5", "5.5", "-0.6", "4.6"), "p5": ("11", "-3.1", "6.3", "-2.9", "5.5")}

with open(CSV, "rb") as fh:
    print("sha256", hashlib.sha256(fh.read()).hexdigest(), os.path.relpath(CSV, ROOT))
with open(CSV, newline="", encoding="utf-8") as fh:
    R = [r for r in csv.DictReader(fh) if r["statistic"] == "subject value" and r["both_scans_usable"] == "yes"]
vols, sds, subjects = [], [], set()
for load, (n, w, wsd, t, tsd) in PRINTED.items():
    rs = [r for r in R if r["load"] == load]
    subjects |= {r["subject"] for r in rs}
    width = [float(r["mid_width_change_mm"]) for r in rs]
    thick = [float(r["mid_thickness_change_mm"]) for r in rs]
    vol = [float(r["volume_change_percent"]) for r in rs]
    check(f"{load} usable pairs", len(rs), n)
    check(f"{load} mid width change mean, mm", st.mean(width), w)
    check(f"{load} mid width change SD, mm", st.stdev(width), wsd)
    check(f"{load} mid thickness change mean, mm", st.mean(thick), t)
    check(f"{load} mid thickness change SD, mm", st.stdev(thick), tsd)
    vols.append(st.mean(vol))
    sds.append(st.stdev(vol))
check("volume change, lowest mean, %", min(vols), "-3")
check("volume change, highest mean, %", max(vols), "8")
check("volume change SD, lowest, %", min(sds), "18")
check("volume change SD, highest, %", max(sds), "23")
check("subjects contributing", len(subjects), "6")
note("subjects: " + ", ".join(sorted(subjects, key=int)))
summary()
