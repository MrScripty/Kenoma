"""P22 part 1 (reports/p22-volume-curl-and-muscle-geometry.md, section 2.3): what lies at the place
where the volume's curl stalls and where P18's failed, on both surface sets.

What it computes, from `models/arm/tissue.json` (atlas) and `models/arm/tissue-volume.json`
(volume), both in the atlas pose (the humerus does not move in the curl, so a point near it is
the same point of the humerus at every angle):
- P18's failure point, (61, 1058, 212) mm (`reports/p18-volume-moment.md`, section 6), and the
  stall's deepest contacts (this round's trace): the nearest vertex of each body and bone;
- the triceps medial head's insertion footprint area and its vertices (the files' own fields);
- the medial head's sections square to the arm's axis near the elbow (2 mm apart, as
  p22_muscle_geometry.py cuts them): its lowest section above the elbow centre, and its area 6 mm
  above the elbow centre.

Run: python3 -I tools/research/p22/p22_fossa.py   (exit 1 on a mismatch with the report)
"""
import math
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "r14"))
sys.path.insert(0, HERE)
from arith import check, summary  # noqa: E402
import p22_muscle_geometry as g  # noqa: E402  (its own checks run only as a script)

POINTS = {"P18 failure": (61.0, 1058.0, 212.0), "stall, medial head in humerus": (63.2, 1041.7, 216.2)}
EXPECT = {
    ("P18 failure", "atlas", "humerus"): "3.2", ("P18 failure", "atlas", "triceps_medial"): "6.1",
    ("P18 failure", "atlas", "brachialis"): "11.4", ("P18 failure", "atlas", "biceps_long"): "28.0",
    ("P18 failure", "volume", "humerus"): "1.2", ("P18 failure", "volume", "triceps_medial"): "3.0",
    ("P18 failure", "volume", "brachialis"): "9.2", ("P18 failure", "volume", "biceps_long"): "22.9",
    ("stall, medial head in humerus", "volume", "humerus"): "2.2",
}
for label, path in (("atlas", "models/arm/tissue.json"), ("volume", "models/arm/tissue-volume.json")):
    d = g.load(path)
    bodies = {m["name"]: m for m in d["muscles"]}
    for where, p in POINTS.items():
        p = [c / 1000 for c in p]
        for m in d["muscles"] + d["bones"]:
            key = (where, label, m["name"])
            if key in EXPECT:
                near = 1000 * min(math.dist(p, q) for q in m["surface"]["vertices"])
                check(f"{where}, {label}: nearest vertex of {m['name']} (mm)", near, EXPECT[key])
    tm = bodies["triceps_medial"]
    check(f"{label}: triceps medial insertion footprint (cm²)", 1e4 * tm["insertion"]["area"],
          {"atlas": "6.77", "volume": "0.47"}[label])
    prof = g.sections(tm["surface"]["vertices"], tm["surface"]["triangles"], g.UPPER, g.LM["elbow_centre"])
    lowest = min(h for h, a, _ in prof if a > 1e-6)
    check(f"{label}: medial head's lowest section, above the elbow centre (mm)", 1000 * lowest,
          {"atlas": "-12", "volume": "-2"}[label])
    at6 = [a for h, a, _ in prof if abs(h - 0.006) < 0.0011]
    check(f"{label}: medial head's section 6 mm above the elbow centre (cm²)", 1e4 * at6[0],
          {"atlas": "2.22", "volume": "1.61"}[label])
summary()
