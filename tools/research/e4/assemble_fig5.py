"""Join the two independent readings of murray2002 Fig. 5's triceps panel into the committed table (elbow round E4).

Usage: python -I assemble_fig5.py <lead tracks csv> <helper csv> <out csv>

- The lead's reading: track_fig5.py (E4_MIN_KIND=2), every pixel column.
- The helper's reading: its own tracer and zoomed crops, at 30, 40, ... 120 deg
  (local/e4/helper/fig5_triceps_helper.csv; its notes in local/e4/helper/notes.md).
Each lead track is matched to the helper curve it lies nearest over 40-60 deg.
The lead's value at a grid angle is read from its track, extended by at most
1.0 deg at a curve's ends by a straight line through its last 2 deg (the
curves start at 27.7-32.6 deg and end at 119.5 deg on the tick scale); no
value is written further from a curve's ends. The committed value is the mean
of the two readings.

Each curve's specimen and sex: Fig. 4 (p. 24) plots each specimen's triceps
peak against its humerus length, and Table 1 (p. 20) gives each specimen's
length and sex; both readers read Fig. 4 independently (lead: fig4_points.py)
and matched each Fig. 5 curve to a specimen by the size of its peak.
Prints the agreement of the two readings.
"""
import csv
import sys
from collections import defaultdict

import numpy as np

lead_path, helper_path, out_path = sys.argv[1:4]
lead = defaultdict(list)
for r in csv.DictReader(open(lead_path)):
    lead[int(r["track"])].append((float(r["angle_deg"]), float(r["moment_arm_cm"])))
helper = defaultdict(dict)
for r in csv.DictReader(open(helper_path)):
    if r["moment_arm_cm"].strip():
        helper[r["curve"]][int(float(r["angle_deg"]))] = float(r["moment_arm_cm"])
grid = list(range(30, 121, 10))


def at(track, angle):
    p = np.array(sorted(track))
    x, y = p[:, 0], p[:, 1]
    if x[0] <= angle <= x[-1]:
        return float(np.interp(angle, x, y))
    if x[0] - 1.0 <= angle < x[0]:
        m = x <= x[0] + 2.0
    elif x[-1] < angle <= x[-1] + 1.0:
        m = x >= x[-1] - 2.0
    else:
        return None
    k, c = np.polyfit(x[m], y[m], 1)
    return float(k * angle + c)


match = {}
for t, track in lead.items():
    best = min(helper, key=lambda c: np.mean([abs(at(track, a) - helper[c][a]) for a in (40, 50, 60) if a in helper[c]]))
    match[t] = best
assert sorted(match.values()) == sorted(helper), match

# specimen and sex by peak size (Fig. 4 against Table 1; both readers agree)
specimen = {
    "C1": ("M1", "male", "unique: the largest peak (Fig. 4 2.80 cm; Fig. 5 2.80)"),
    "C2": ("M10", "male", "unique (Fig. 4 2.60; Fig. 5 2.58)"),
    "C3": ("F8", "female", "unique (Fig. 4 2.50-2.51; Fig. 5 2.52)"),
    "C4": ("M5", "male", "unique (Fig. 4 2.39-2.40; Fig. 5 2.42)"),
    "C5": ("F7 or M3", "not determined", "F7 and M3 both peak at 2.27-2.30 in Fig. 4 and C5 and C8 at 2.25-2.26 in Fig. 5: which is which is not determined, one is male and one female"),
    "C6": ("F6 or F9", "female", "F6 and F9 both peak at 2.09 in Fig. 4, C6 and C7 at 2.14 and 2.06: female either way"),
    "C7": ("F6 or F9", "female", "as C6"),
    "C8": ("F7 or M3", "not determined", "as C5"),
    "C9": ("M2", "male", "probable: Fig. 4 2.18 against C9's 2.17 and C6's 2.14"),
    "C10": ("F4", "female", "unique: the smallest peak (Fig. 4 1.79; Fig. 5 1.81)"),
}

raw = {}
for t in lead:
    for a in grid:
        mine = at(lead[t], a)
        if mine is not None:
            raw[(match[t], a)] = mine
# Identity: where two curves meet nearly tangentially the tracers may
# continue them differently. At each angle the lead's values are given to
# the helper's curves by the assignment that differs least (it differs from
# the lead's own only where its tracker took the other branch); each such
# change is printed. The helper checked those meetings on zoomed crops.
from scipy.optimize import linear_sum_assignment

reassigned = {}
for a in grid:
    lc = [c for c in helper if (c, a) in raw]
    hc = [c for c in helper if a in helper[c]]
    cost = np.array([[abs(raw[(p, a)] - helper[q][a]) for q in hc] for p in lc])
    li, hi = linear_sum_assignment(cost)
    for i, j in zip(li, hi):
        reassigned[(hc[j], a)] = raw[(lc[i], a)]
        if lc[i] != hc[j]:
            print(f"{a} deg: the lead's {lc[i]} value {raw[(lc[i], a)]:.3f} cm goes to the helper's {hc[j]} ({helper[hc[j]][a]:.3f})")
    for p in set(lc) - {lc[i] for i in li}:
        print(f"{a} deg: the lead's {p} value has no partner (the helper's curve ends before)")
    for q in set(hc) - {hc[j] for j in hi}:
        print(f"{a} deg: the helper's {q} value has no partner (the lead's curve ends before)")
rows, diffs = [], []
for c in sorted(helper, key=lambda c: int(c[1:])):
    for a in grid:
        mine, theirs = reassigned.get((c, a)), helper[c].get(a)
        if mine is None or theirs is None:
            continue
        diffs.append((c, a, mine - theirs))
        rows.append((c, a, mine, theirs))
d = np.array([x[2] for x in diffs])
print(f"{len(d)} paired values: lead - helper mean {d.mean() * 10:+.3f} mm, mean |diff| {np.abs(d).mean() * 10:.3f} mm, "
      f"largest {np.abs(d).max() * 10:.2f} mm ({diffs[int(np.abs(d).argmax())][:2]})")
over = [(c, a, round(x * 10, 2)) for c, a, x in diffs if abs(x) > 0.02]
print("pairs differing by more than 0.2 mm:", over)
# identity-free check: the ten values at each angle, sorted
for a in grid:
    m = sorted(x[2] for x in rows if x[1] == a)
    h = sorted(x[3] for x in rows if x[1] == a)
    if m:
        print(f"{a:3d} deg: {len(m)} arms; sorted values differ by at most {max(abs(p - q) for p, q in zip(m, h)) * 10:.2f} mm; "
              f"range {min(m) * 10:.1f} to {max(m) * 10:.1f} mm (lead)")

header = ["curve", "specimen", "sex", "elbow_flexion_rad", "elbow_flexion_orig", "elbow_flexion_orig_unit",
          "moment_arm_m", "moment_arm_orig", "moment_arm_orig_unit", "reading_lead_cm", "reading_helper_cm",
          "read_uncertainty_m", "n_specimens", "posture", "sign_convention", "method", "specimen_note",
          "locator", "read_method", "notes", "source_id"]
with open(out_path, "w", newline="") as f:
    w = csv.writer(f)
    w.writerow(header)
    for c, a, mine, theirs in rows:
        value = 0.5 * (mine + theirs)
        spec, sex, why = specimen[c]
        w.writerow([
            c, spec, sex, f"{np.radians(a):.5f}", a, "deg",
            f"{value / 100:.5f}", f"{value:.3f}", "cm", f"{mine:.3f}", f"{theirs:.3f}",
            "0.0002", 10,
            "elbow passively flexed 30-120 deg; forearm in mid-rotation; triceps as one muscle, its wire from the lateral head's origin under the transducer's constant 7.5 N",
            "as plotted: negative = extension moment arm; 0 deg = full extension",
            "tendon excursion (wire, 7.5 N), moment arm = dL/dtheta of the averaged, filtered trials",
            why,
            "Fig. 5 (triceps panel), p. 25; specimens by Fig. 4 (p. 24) and Table 1 (p. 20)",
            "two independent readings of the PDF's embedded 600 ppi figure, each by its own pixel tracing checked on zoomed crops; axes from the tick marks (linear, residuals 0.006 mm and 0.06 deg); the value is their mean",
            "computed by us: read off the figure (elbow round E4); the figure's curves are not copied. Curves named C1-C10 by their value at 30 deg, most negative first. Curves that start after 30.5 deg or end before 119.5 deg have no value beyond 1 deg of their ends.",
            "murray2002",
        ])
print(f"wrote {len(rows)} rows to {out_path}")
