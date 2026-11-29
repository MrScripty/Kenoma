#!/usr/bin/env python3
"""Joint round 20, decision 2: the re-seated carpus's centroid residuals against the three CT wrists' own values.

    python3 -I tools/research/jr20/centroids.py > tools/research/jr20/out_centroids.txt     (standard library)

The joint fit weighs each carpal's centroid on the radius (RCS: x ulnar, y volar, z distal) against the three CT
wrists' mean and sample SD, floored at 0.5 mm (`../jr15/joint_fit.py`, `targets`; `andreassen2026data`). With n = 3
an SD is itself uncertain, so this prints, beside the fit's residual in SDs, where the model's value lies against
the three wrists' own values: inside their range, or beyond it, and by how much (mm). The model's values are the
fits' printed ones (`../jr19/out_joint_fit_bias_carpus.txt`: the built model and the re-seat, `chosen`).
"""
import json
import os
import re

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
CARPALS = ["Scaphoid", "Lunate", "Triquetrum", "Pisiform", "Trapezium", "Trapezoid", "Capitate", "Hamate"]


def main():
    with open(os.path.join(ROOT, "models", "atlas", "bodyparts3d", "carpus_seating.json")) as fh:
        ax = json.load(fh)["rcs_axes_in_atlas"]
    with open(os.path.join(ROOT, "tools", "research", "jr15", "ct_relations.json")) as fh:
        parts = json.load(fh)["participants"]
    axes = [ax["ulnar"], ax["volar"], ax["distal"]]
    with open(os.path.join(ROOT, "tools", "research", "jr19", "out_joint_fit_bias_carpus.txt")) as fh:
        text = fh.read()
    row = re.compile(r"^(\w+) on the radius, ([xyz]) \| (\S+) \((\S+)\) \|.*\| \S+ \((\S+)\) \| \S+ \((\S+)\)$", re.M)
    model = {(m[1], m[2]): (float(m[5]), float(m[6]), float(m[3]), float(m[4])) for m in row.finditer(text)}
    print("bone, axis | three CT wrists (RCS mm) | mean (SD, floored) | built: SD, beyond range mm | "
          "re-seat: SD, beyond range mm")
    worst = []
    for b in CARPALS:
        for k, a in enumerate("xyz"):
            vals = [sum(axes[k][i] * parts[p]["carpals"][b][i] for i in range(3)) for p in "123"]
            built, chosen, mean, sd = model[(b, a)]
            assert abs(sum(vals) / 3 - mean) < 0.006, (b, a, vals, mean)
            lo, hi = min(vals), max(vals)
            cells = []
            for v in (built, chosen):
                beyond = 0.0 if lo <= v <= hi else (v - hi if v > hi else v - lo)
                cells.append(f"{(v - mean) / sd:+.1f}, {beyond:+.2f}")
            worst.append((abs((chosen - mean) / sd), b, a, chosen - mean, sd, lo - mean, hi - mean,
                          0.0 if lo <= chosen <= hi else (chosen - hi if chosen > hi else chosen - lo)))
            print(f"{b} {a} | {', '.join(f'{v:.2f}' for v in vals)} | {mean:.2f} ({sd:.2f}) | {cells[0]} | {cells[1]}")
    print()
    print("re-seat, largest residuals: bone axis | off the mean mm (SD) | wrists' range about the mean mm | beyond it mm")
    for r, b, a, off, sd, lo, hi, beyond in sorted(worst, reverse=True)[:6]:
        print(f"{b} {a} | {off:+.2f} ({r:.1f} SD of {sd:.2f}) | {lo:+.2f} to {hi:+.2f} | {beyond:+.2f}")
    n_in = sum(1 for w in worst if w[7] == 0.0)
    print(f"re-seat inside the three wrists' range: {n_in} of {len(worst)} centroid coordinates")


if __name__ == "__main__":
    main()
