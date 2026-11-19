"""Joint round 8: how the MULTIS notch narrows lateral of the groove.

From joint round 7's sections (tools/research/jr7/multis_notch_sections.csv,
one row per 1 mm section about each donor's fitted trochlear axis), for each
donor: the groove (the section of least deepest radius r0 among sections
whose notch spans at least 140 degrees) and, lateral of it, how far each tip
of the notch (bone) has retreated towards the middle from its angle at the
groove (the mean over sections within 0.25 r0 of it), against the lateral
position x = (s - s_groove) / r0. Sections whose arc is under 90 degrees are
past the notch's edge (joint round 7's width rule) and left out.

Prints the donors' retreats interpolated at x knots, and their mean, which
elbow-spec.toml [seated.lateral] takes for the widened part of the notch.

Run: python3 -I notch_outline.py <multis_notch_sections.csv>
Standard library only.
"""
import csv
import sys

KNOTS = [0.4, 0.5, 0.6, 0.7, 0.8, 0.9, 1.0, 1.1, 1.2]


def interp(xs, ys, x):
    pts = sorted(zip(xs, ys))
    if not pts or x < pts[0][0] or x > pts[-1][0]:
        return None
    for (x0, y0), (x1, y1) in zip(pts, pts[1:]):
        if x0 <= x <= x1:
            return y0 + (y1 - y0) * (x - x0) / (x1 - x0) if x1 > x0 else y0
    return pts[-1][1]


def main():
    rows = list(csv.DictReader(open(sys.argv[1])))
    donors = sorted({r["donor"] for r in rows})
    table = {}
    for d in donors:
        sec = [r for r in rows if r["donor"] == d]
        full = [r for r in sec if int(r["arc_tip_to_tip_deg"]) >= 140]
        g = min(full, key=lambda r: float(r["r_deepest_mm"]))
        s0, r0 = float(g["s_lateral_mm"]), float(g["r_deepest_mm"])
        near = [r for r in sec if abs(float(r["s_lateral_mm"]) - s0) <= 0.25 * r0]
        co0 = sum(float(r["theta_coronoid_tip_deg"]) for r in near) / len(near)
        ol0 = sum(float(r["theta_olecranon_tip_deg"]) for r in near) / len(near)
        lat = [r for r in sec if float(r["s_lateral_mm"]) >= s0 and int(r["arc_tip_to_tip_deg"]) >= 90]
        xs = [(float(r["s_lateral_mm"]) - s0) / r0 for r in lat]
        co = [co0 - float(r["theta_coronoid_tip_deg"]) for r in lat]
        ol = [float(r["theta_olecranon_tip_deg"]) - ol0 for r in lat]
        table[d] = (xs, co, ol)
        print(f"donor {d}: groove at s = {s0:+.0f} mm, r0 {r0:.2f} mm; tips there {co0:+.1f} / {ol0:+.1f} deg; notch to x = {max(xs):.2f}")
    print("\nretreat of each tip towards the middle (deg), coronoid / olecranon, at x = (s - groove) / r0")
    print("x      " + "  ".join(f"{d:>11s}" for d in donors) + "        mean")
    for x in KNOTS:
        cells, cos, ols = [], [], []
        for d in donors:
            xs, co, ol = table[d]
            c, o = interp(xs, co, x), interp(xs, ol, x)
            cells.append(f"{c:5.1f}/{o:5.1f}" if c is not None else "     -     ")
            if c is not None:
                cos.append(c)
                ols.append(o)
        mean = f"{sum(cos) / len(cos):5.1f}/{sum(ols) / len(ols):5.1f} (n={len(cos)})" if cos else "-"
        print(f"{x:4.2f}   " + "  ".join(cells) + "   " + mean)


if __name__ == "__main__":
    main()
