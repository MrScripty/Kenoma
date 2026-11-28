"""Hand H2g: the thenar muscles' and FPL's measured lines, mapped from mirakhorlo2016's frame.

mirakhorlo2016data (figshare 10.6084/m9.figshare.4434791.v1, CC BY 4.0; one fresh-frozen right
arm, F 87 y; Optotrak) prints every muscle's origin, insertion and via points with the bony
landmarks and functional joint axes in one frame (tools/research/r28a/out/, copied as printed).
This script expresses the points the model needs in frames fixed to the bones they ride on, so
that arm_builder can lay them on the model's own bones (models/arm/spec.toml, `[[hand.intrinsics]]`
`measured` and `[[hand.tendons]]` `measured`). Every number is derived, n = 1.

Frames (both right hands, both right-handed):
- First metacarpal ("mc1"): origin the base landmark MC1b; y along MC1b -> MC1h (distal); x the
  thumb MCP's functional flexion axis (Table 3), turned so that a positive turn flexes (moves the
  proximal phalanx's head palmarly, R28a's convention) and made square to y; z = x cross y.
  Coordinates are divided by the bone's length MC1b-MC1h (44.5 mm), and the builder multiplies
  them by the atlas first metacarpal's extent along its long axis. The builder's frame: the base
  (the bone's proximal end on its long axis), the long axis distal, the CT thumb MCP flexion axis
  (flexion positive) square to it. Since both frames share the long axis, a muscle line's lever
  about the axial rotation maps exactly, times the length ratio, whatever the second axis.
- Hand ("mc3"): origin MC3b; y along MC3b -> MC3h (distal); x towards MC2b, square to y (radial);
  z = x cross y (palmar). Divided by MC3b-MC3h (54.0 mm); the builder uses the atlas second and
  third metacarpals the same way.

Each line:
- `origin`: the centroid of the printed origin points, in the hand frame (it is fixed to the
  hand); the path's first point.
- `proximal`: the same centroid in the mc1 frame: the line's proximal point as seen from the first
  metacarpal (the builder lays it, at the CMC's zero, on the link before the axial rotation, so
  that the line across the rotation is the measured one; the CMC's flexion and abduction stay on
  their pulleys, smutz1998's moment arms).
- `distal`: on the first metacarpal: the centroid of the printed insertions (opponens); for a
  muscle that ends on the proximal phalanx, the measured line's point level with the
  metacarpal's head (the MCP's pulley follows, valerocuevas2003's moment arms); for FPL and APL
  their printed via point on MC1 (FPL) or insertion (APL), with `proximal` their via point on the
  carpus (FPL) or radius (APL).

Run from the repository root:
    python3 -I tools/research/h2g/h2g_thenar_map.py            # writes out/h2g_lines.csv, prints
    python3 -I tools/research/h2g/h2g_thenar_map.py --check models/arm/spec.toml
The check reads the spec's `measured` entries and exits 1 if any differs from this script's.
"""
import csv
import math
import os
import sys
import tomllib

HERE = os.path.dirname(os.path.abspath(__file__))
R28A = os.path.join(HERE, "..", "r28a", "out")
OUT = os.path.join(HERE, "out")


def sub(a, b):
    return [a[i] - b[i] for i in range(3)]


def add(a, b):
    return [a[i] + b[i] for i in range(3)]


def scale(a, s):
    return [v * s for v in a]


def dot(a, b):
    return sum(a[i] * b[i] for i in range(3))


def cross(a, b):
    return [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]


def unit(a):
    n = math.sqrt(dot(a, a))
    return [v / n for v in a]


def mean(pts):
    return [sum(p[i] for p in pts) / len(pts) for i in range(3)]


def square(v, to):
    return unit(sub(v, scale(to, dot(v, to))))


def read(name):
    with open(os.path.join(R28A, name), newline="", encoding="utf-8") as fh:
        return list(csv.DictReader(fh))


def xyz(r):
    return [float(r["x_mm"]), float(r["y_mm"]), float(r["z_mm"])]


# (model name, Mirakhorlo abbreviation, kind): "metacarpal" ends on MC1, "phalanx" on PP1,
# "tendon" a long tendon's crossing of the CMC between two printed via points.
MUSCLES = [
    ("opponens_pollicis", "OPP", "metacarpal"),
    ("abductor_pollicis_brevis", "AbPB", "phalanx"),
    ("flexor_pollicis_brevis_superficial", "FPBs", "phalanx"),
    ("flexor_pollicis_brevis_deep", "FPBd", "phalanx"),
    ("adductor_pollicis_oblique", "AdPo", "phalanx"),
    ("adductor_pollicis_transverse", "AdPt", "phalanx"),
    ("flexor_pollicis_longus", "FPL", "tendon"),
    ("abductor_pollicis_longus", "AbPL", "tendon"),
]

# smutz1998's CMC flexion and abduction moment arms (via valerocuevas2003 Table 1, as the spec
# carries them; flexion, abduction positive). FPB and AdP were measured as one muscle each.
SMUTZ = {"OPP": (12.9, 4.8), "AbPB": (3.93, 16.5), "FPBs": (13.5, 10.5), "FPBd": (13.5, 10.5),
         "AdPo": (32.0, -18.8), "AdPt": (32.0, -18.8), "FPL": (14.3, 0.2), "AbPL": (-7.17, 10.5)}


def load():
    axes = {}
    for r in read("mirakhorlo2016_joint_axes.csv"):
        axes[(r["joint"], r["axis"])] = (unit([float(r["dx"]), float(r["dy"]), float(r["dz"])]),
                                         [float(r["px_mm"]), float(r["py_mm"]), float(r["pz_mm"])])
    marks = {r["landmark"]: [float(r["x_mm"]), float(r["y_mm"]), float(r["z_mm"])]
             for r in read("mirakhorlo2016_landmarks.csv")}
    pts = {}
    for r in read("mirakhorlo2016_muscle_points.csv"):
        if r["flag"].startswith("second origin"):
            continue  # misprint (R28a), left out
        pts.setdefault(r["abbreviation"], []).append(r)
    return axes, marks, pts


def oriented(axis, moving_point, want):
    d, c = axis
    v = cross(d, sub(moving_point, c))
    return (d, c) if dot(v, want) > 0 else ([-x for x in d], c)


def arm(axis, p_distal, p_proximal):
    d, c = axis
    return dot(d, cross(sub(p_distal, c), unit(sub(p_proximal, p_distal))))


def frames(axes, marks):
    base1, head1 = marks["MC1b"], marks["MC1h"]
    y1 = unit(sub(head1, base1))
    mcp = oriented(axes[("MCP 1", "Flexion")], marks["PP1h"], [0, 0, -1])[0]
    x1 = square(mcp, y1)
    mc1 = (base1, x1, y1, cross(x1, y1), math.dist(base1, head1))
    base3, head3 = marks["MC3b"], marks["MC3h"]
    y3 = unit(sub(head3, base3))
    x3 = square(sub(marks["MC2b"], base3), y3)
    mc3 = (base3, x3, y3, cross(x3, y3), math.dist(base3, head3))
    return mc1, mc3


def local(frame, p):
    o, x, y, z, length = frame
    d = sub(p, o)
    return [dot(d, x) / length, dot(d, y) / length, dot(d, z) / length]


def lines(axes, marks, pts, mc1):
    out = {}
    base1, _, y1, _, length1 = mc1
    for name, abbr, kind in MUSCLES:
        rows = pts[abbr]
        if kind == "tendon":
            if abbr == "FPL":
                vias = {r["segment"]: xyz(r) for r in rows if r["point"] == "Via"}
                proximal, distal = vias["MC3"], vias["MC1"]
            else:
                proximal = [xyz(r) for r in rows if r["segment"] == "Radius"][0]
                distal = [xyz(r) for r in rows if r["point"] == "I"][0]
            origin = None
        else:
            ins = mean([xyz(r) for r in rows if r["point"].startswith("I")])
            origin = mean([xyz(r) for r in rows if r["point"].startswith("O")])
            proximal = origin
            if kind == "metacarpal":
                distal = ins
            else:
                # The line's point level with the head: (p - base) . y = length.
                a, b = dot(sub(origin, base1), y1), dot(sub(ins, base1), y1)
                t = (length1 - a) / (b - a)
                distal = add(origin, scale(sub(ins, origin), t))
        out[name] = (abbr, kind, origin, proximal, distal)
    return out


def main(argv):
    axes, marks, pts = load()
    mc1, mc3 = frames(axes, marks)
    long_axis = (unit(sub(marks["MC1b"], marks["MC1h"])), marks["MC1b"])  # proximal: pronation +
    cmc_f = oriented(axes[("CMC 1", "Flexion")], marks["MC1h"], [-1, 0, 0])
    cmc_a = oriented(axes[("CMC 1", "Abduction")], marks["MC1h"], [0, 0, -1])
    found = lines(axes, marks, pts, mc1)
    print(f"MC1 {mc1[4]:.2f} mm, MC3 {mc3[4]:.2f} mm; the MCP flexion axis is "
          f"{math.degrees(math.acos(abs(dot(oriented(axes[('MCP 1', 'Flexion')], marks['PP1h'], [0, 0, -1])[0], mc1[2])))):.1f} deg from the long axis")
    rows = []
    agree, count = 0, 0
    for name, (abbr, kind, origin, proximal, distal) in found.items():
        rot = arm(long_axis, distal, proximal)
        fe = arm(cmc_f, distal, proximal)
        aa = arm(cmc_a, distal, proximal)
        s = SMUTZ[abbr]
        if abbr != "FPBd":  # R28a's 14: FPB deep's -0.1 mm of abduction is essentially zero
            agree += ((fe > 0) == (s[0] > 0)) + ((aa > 0) == (s[1] > 0))
            count += 2
        o = local(mc3, origin) if origin else None
        p, d = local(mc1, proximal), local(mc1, distal)
        rows.append([name, abbr, kind] + ([round(v, 4) for v in o] if o else ["", "", ""]) +
                    [round(v, 4) for v in p] + [round(v, 4) for v in d] +
                    [round(rot, 2), round(fe, 2), round(aa, 2)])
        print(f"{name:36s} rotation {rot:+6.2f}  flexion {fe:+6.2f}  abduction {aa:+6.2f} mm "
              f"(smutz1998 {s[0]:+.2f} / {s[1]:+.2f})")
    print(f"flexion and abduction signs agreeing with smutz1998: {agree} of {count}")
    os.makedirs(OUT, exist_ok=True)
    with open(os.path.join(OUT, "h2g_lines.csv"), "w", newline="") as fh:
        w = csv.writer(fh)
        w.writerow(["muscle", "abbreviation", "kind", "origin_mc3_x", "origin_mc3_y", "origin_mc3_z",
                    "proximal_mc1_x", "proximal_mc1_y", "proximal_mc1_z",
                    "distal_mc1_x", "distal_mc1_y", "distal_mc1_z",
                    "rotation_mm", "cmc_flexion_mm", "cmc_abduction_mm"])
        w.writerows(rows)
    print("\nspec entries (`measured = { ... }`):")
    for r in rows:
        o = f"origin = [{r[3]}, {r[4]}, {r[5]}], " if r[3] != "" else ""
        print(f"{r[0]}: measured = {{ {o}proximal = [{r[6]}, {r[7]}, {r[8]}], "
              f"distal = [{r[9]}, {r[10]}, {r[11]}], rotation_mm = {r[12]} }}")
    if len(argv) > 2 and argv[1] == "--check":
        with open(argv[2], "rb") as fh:
            spec = tomllib.load(fh)
        entries = {e["name"]: e.get("measured") for e in spec["hand"]["intrinsics"]}
        entries.update({e["name"]: e.get("measured") for e in spec["hand"]["tendons"]})
        bad = 0
        for r in rows:
            got = entries.get(r[0])
            if got is None:
                print(f"spec has no measured line for {r[0]}")
                continue
            want = {"proximal": r[6:9], "distal": r[9:12], "rotation_mm": r[12]}
            if r[3] != "":
                want["origin"] = r[3:6]
            for key, value in want.items():
                if got.get(key) != value:
                    print(f"BAD {r[0]} {key}: spec {got.get(key)}, script {value}")
                    bad += 1
        print(f"spec check: {bad} differences")
        return 1 if bad else 0
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
