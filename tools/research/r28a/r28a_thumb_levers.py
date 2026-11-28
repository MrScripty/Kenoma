"""R28a: the thenar and hypothenar muscles' levers from mirakhorlo2016's measured coordinates.

mirakhorlo2016 digitised, on one fresh-frozen right arm (F 87 y; Optotrak), every muscle's
origin, insertion and via points, the bony landmarks and the functional joint axes, all in one
frame (out/*.csv, written by mirakhorlo_tables.py from the CC BY 4.0 figshare supplement).

This script computes, in that one posture, each muscle's moment arm about
- the thumb CMC's functional flexion and abduction axes (Table 3),
- the first metacarpal's long axis (base to head landmarks, Table 4): the CMC's axial rotation,
- the thumb MCP's flexion axis, the little-finger MCP's two axes and the index MCP's
  abduction axis (Table 3),
as m = d . ((P - c) x f): d the unit axis, c a point on it, P the muscle's point on the distal
body, f the unit line of action towards its proximal point. A straight line from the centroid
of the printed origin points to the centroid of the printed insertion points is the muscle's
line (judgement: no via point is printed for the thenar muscles); the spread over every
printed origin-insertion pair is given beside it. Every number is derived (n = 1).

Signs, fixed by kinematics and not by the printed axis directions:
- CMC flexion +: moves the first metacarpal's head ulnarly (towards the palm's midline);
- CMC abduction +: moves the head palmarly (away from the plane of the palm);
- axial rotation +: internal rotation (pronation), the right-hand rotation about the long axis
  pointing proximally, as the model's thumb_cmc_rotation and kalshoven2024's +Y;
- MCP flexion +: moves the distal point palmarly; finger MCP abduction + moves it radially.
The frame is read from the landmarks: +x radial (radial styloid), +y proximal (epicondyles),
+z dorsal (the extensor hood's points lie dorsal of the flexor tendons).

Run from the repository root: python3 -I tools/research/r28a/r28a_thumb_levers.py
Writes out/r28a_levers.csv and prints the table.
"""
import csv
import itertools
import math
import os

HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.join(HERE, "out")


def sub(a, b):
    return [a[i] - b[i] for i in range(3)]


def dot(a, b):
    return sum(a[i] * b[i] for i in range(3))


def cross(a, b):
    return [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]


def unit(a):
    n = math.sqrt(dot(a, a))
    return [v / n for v in a]


def mean(pts):
    return [sum(p[i] for p in pts) / len(pts) for i in range(3)]


def read(name):
    with open(os.path.join(OUT, name), newline="", encoding="utf-8") as fh:
        return list(csv.DictReader(fh))


def xyz(r, k="_mm"):
    return [float(r["x" + k]), float(r["y" + k]), float(r["z" + k])]


def load():
    axes = {}
    for r in read("mirakhorlo2016_joint_axes.csv"):
        axes[(r["joint"], r["axis"])] = (unit([float(r["dx"]), float(r["dy"]), float(r["dz"])]),
                                         [float(r["px_mm"]), float(r["py_mm"]), float(r["pz_mm"])])
    marks = {r["landmark"]: xyz(r) for r in read("mirakhorlo2016_landmarks.csv")}
    pts = {}
    for r in read("mirakhorlo2016_muscle_points.csv"):
        if r["flag"].startswith("second origin"):
            continue  # misprint, left out
        pts.setdefault(r["abbreviation"], []).append(r)
    return axes, marks, pts


def oriented(axis, moving_point, want):
    """Flip the axis so that a positive turn moves `moving_point` along `want`."""
    d, c = axis
    v = cross(d, sub(moving_point, c))
    return (d, c) if dot(v, want) > 0 else ([-x for x in d], c)


def arm(axis, p_distal, p_proximal):
    d, c = axis
    f = unit(sub(p_proximal, p_distal))
    return dot(d, cross(sub(p_distal, c), f))


def ends(rows, fdm_swapped=False):
    ins = [xyz(r) for r in rows if r["point"].startswith("I")]
    org = [xyz(r) for r in rows if r["point"].startswith("O")]
    if fdm_swapped:
        ins, org = org, ins
    return ins, org


def main():
    axes, marks, pts = load()
    # Frame checks.
    x = unit(sub(marks["RS"], marks["US"]))
    y = unit(sub(marks["MC3b"], marks["MC3h"]))
    print(f"frame: radial styloid direction {x[0]:+.3f} {x[1]:+.3f} {x[2]:+.3f}; "
          f"MC3 head-to-base {y[0]:+.3f} {y[1]:+.3f} {y[2]:+.3f}")
    ed = mean([xyz(r) for r in pts["ExtWrap2"]])
    fd = mean([xyz(r) for r in pts["FDP2"] if r["segment"] in ("PP2", "MP2")])
    print(f"index hood z {ed[2]:+.1f} mm, FDP2 on the phalanges z {fd[2]:+.1f} mm (+z dorsal)")

    head1, base1 = marks["MC1h"], marks["MC1b"]
    long_axis = (unit(sub(base1, head1)), base1)
    print(f"MC1 base-to-head length {math.dist(head1, base1):.1f} mm")
    cmc_f = oriented(axes[("CMC 1", "Flexion")], head1, [-1, 0, 0])
    cmc_a = oriented(axes[("CMC 1", "Abduction")], head1, [0, 0, -1])
    print(f"angle between the CMC's flexion and abduction axes: "
          f"{math.degrees(math.acos(abs(dot(cmc_f[0], cmc_a[0])))):.1f} deg (as lines)")
    for name, ax in (("flexion", cmc_f), ("abduction", cmc_a), ("long", long_axis)):
        print(f"  {name:9s} axis vs MC1 long axis {math.degrees(math.acos(abs(dot(ax[0], long_axis[0])))):.1f} deg")
    mcp1 = oriented(axes[("MCP 1", "Flexion")], marks["PP1h"], [0, 0, -1])
    mcp5f = oriented(axes[("MCP 5", "MCP5f")], marks["PP5h"], [0, 0, -1])
    mcp5a = oriented(axes[("MCP 5", "MCP5a")], marks["PP5h"], [1, 0, 0])
    mcp2a = oriented(axes[("MCP 2", "Abduction")], marks["PP2h"], [1, 0, 0])
    mcp2f = oriented(axes[("MCP 2", "Flexion")], marks["PP2h"], [0, 0, -1])

    rows = []

    def report(label, muscle, axis, ins, org):
        c = arm(axis, mean(ins), mean(org))
        pairs = [arm(axis, i, o) for i, o in itertools.product(ins, org)]
        rows.append([muscle, label, round(c, 2), round(min(pairs), 2), round(max(pairs), 2), len(pairs)])
        print(f"{muscle:5s} {label:18s} {c:+6.2f} mm  (pairs {min(pairs):+6.2f} to {max(pairs):+6.2f}, n {len(pairs)})")

    print("\n-- thumb CMC (straight lines; FPL and APL over their printed via points)")
    thenar = {"OPP": "OPP", "AbPB": "AbPB", "FPBs": "FPBs", "FPBd": "FPBd", "AdPo": "AdPo", "AdPt": "AdPt"}
    for m in thenar:
        ins, org = ends(pts[m])
        for label, ax in (("cmc_flexion", cmc_f), ("cmc_abduction", cmc_a), ("cmc_rotation", long_axis)):
            report(label, m, ax, ins, org)
    # FPL: the via point on MC1 and the one on the carpus (MC3 segment) bound the CMC crossing.
    fpl = {r["segment"]: xyz(r) for r in pts["FPL"] if r["point"] == "Via"}
    apl_i = [xyz(r) for r in pts["AbPL"] if r["point"] == "I"]
    apl_v = [xyz(r) for r in pts["AbPL"] if r["segment"] == "Radius"]
    for label, ax in (("cmc_flexion", cmc_f), ("cmc_abduction", cmc_a), ("cmc_rotation", long_axis)):
        report(label, "FPL", ax, [fpl["MC1"]], [fpl["MC3"]])
        report(label, "AbPL", ax, apl_i, apl_v)

    print("\n-- thumb MCP flexion")
    for m in ("AbPB", "FPBs", "FPBd", "AdPo"):
        ins, org = ends(pts[m])
        report("mcp1_flexion", m, mcp1, ins, org)

    print("\n-- little finger MCP (FDM's printed origin and insertion read swapped)")
    for m, sw in (("ADM", False), ("FDM", True)):
        ins, org = ends(pts[m], fdm_swapped=sw)
        report("mcp5_flexion", m, mcp5f, ins, org)
        report("mcp5_abduction", m, mcp5a, ins, org)

    print("\n-- index MCP (from the via point over the knuckle to the insertion)")
    for m in ("DI1", "PI2", "LU1"):
        ins = [xyz(r) for r in pts[m] if r["point"] == "I"]
        via = [xyz(r) for r in pts[m] if r["point"] == "Via"] or [xyz(r) for r in pts[m] if r["point"] == "O"]
        report("mcp2_abduction", m, mcp2a, ins, via)
        report("mcp2_flexion", m, mcp2f, ins, via)

    # The thenar attachments in a frame on the first metacarpal, for porting to the model:
    # origin MC1b; y along the long axis towards the base (proximal); x radial, made square to
    # y from the radial styloid's direction; z = x cross y (dorsal for a right hand).
    yl = long_axis[0]
    xr = unit(sub(x, [dot(x, yl) * v for v in yl]))
    zd = cross(xr, yl)
    length = math.dist(head1, base1)
    print(f"\n-- attachments in the MC1 frame (mm; x radial, y proximal, z dorsal; MC1 {length:.1f} mm)")
    local = []
    for m in ("OPP", "AbPB", "FPBs", "FPBd", "AdPo", "AdPt"):
        ins, org = ends(pts[m])
        for kind, p in (("origin", mean(org)), ("insertion", mean(ins))):
            d = sub(p, base1)
            v = [dot(d, xr), dot(d, yl), dot(d, zd)]
            local.append([m, kind] + [round(c, 1) for c in v] + [round(v[1] / length, 3)])
            print(f"{m:5s} {kind:9s} x {v[0]:+6.1f}  y {v[1]:+6.1f}  z {v[2]:+6.1f}  (y/MC1 {v[1] / length:+.3f})")
    with open(os.path.join(OUT, "r28a_thenar_attachments_mc1_frame.csv"), "w", newline="") as fh:
        w = csv.writer(fh)
        w.writerow(["muscle", "end", "x_radial_mm", "y_proximal_mm", "z_dorsal_mm", "y_over_mc1_length"])
        w.writerows(local)

    with open(os.path.join(OUT, "r28a_levers.csv"), "w", newline="") as fh:
        w = csv.writer(fh)
        w.writerow(["muscle", "axis", "centroid_mm", "pair_min_mm", "pair_max_mm", "pairs"])
        w.writerows(rows)


if __name__ == "__main__":
    main()
