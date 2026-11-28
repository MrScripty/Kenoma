#!/usr/bin/env python3
"""Joint round 16, item 2: does the seated distal radio-ulnar joint impede the forearm's rotation?

    python3 -I tools/research/jr16/druj_rotation.py [--ulna fit|short|atlas] [--seat C,DR,DV] [--path FILE]

Joint round 15's fit seats the atlas ulna's head in the radius's sigmoid notch: in the reference pose the two bones
stand 0.01 mm apart (`out_write_seating.txt`), against 0.12-0.28 mm in the three CT wrists. This script turns the
atlas radius on the corrected ulna about the seated elbow's forearm axis through the joint's whole range
(`forearm_pronation`, models/arm/arm.json: -85 to +76.9 degrees; the reference pose, the atlas's, is -78.36) and
measures, at every 5 degrees, the signed bone-to-bone space of the distal radio-ulnar joint with carpus round 1's
closest-surface gap (`carpus_reseat.gap`: negative is the deepest vertex of one bone inside the other), plus a
denser penetration check on surface points (two 4-way splits of every triangle).

Frames. Everything is carried into the atlas mesh frame (atlas mm; world = W atlas): the ulna as the arm builder
corrects it (shortened 3.86 mm, its head seated by the fit's dr, dv; `write_seating.py`'s rule), the radius slid by
the seating's `radius_slide` relative to the ulna, and the forearm axis of the seated elbow
(`models/arm/elbow-seated.json`, `seating.forearm_point` / `forearm_axis`) carried back by the ulna's seating move.

`--ulna short` keeps joint round 15's shortening without the head's seat, `--ulna atlas` the ulna as drawn (the
open joint), for comparison; the default is the built model's ulna. `--path FILE` (optional) reads the model's own radius path: lines `angle_deg dorsal_mm lateral_mm` of the lax
distal radio-ulnar joint's two slides at that rotation (printed by
`real_elbow_round14 -- --ignored --nocapture druj_path`), in the seated world's slide directions; the radius is then
moved by them as well as turned. Standard library only; about two minutes.
"""
import json
import math
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(HERE, "..", "carpus1"))
sys.path.insert(0, os.path.join(HERE, "..", "jr15"))
import carpus_reseat as C  # noqa: E402
import joint_reseat as JR  # noqa: E402
from r19a_atlas_carpus import subdivide  # noqa: E402

L = C.L
W = [[0.0, -1.0, 0.0], [0.0, 0.0, 1.0], [-1.0, 0.0, 0.0]]  # world = W atlas
WT = L.transpose(W)


def rodrigues(axis, angle):
    x, y, z = L.unit(axis)
    c, s = math.cos(angle), math.sin(angle)
    k = 1 - c
    return [[c + x * x * k, x * y * k - z * s, x * z * k + y * s],
            [y * x * k + z * s, c + y * y * k, y * z * k - x * s],
            [z * x * k - y * s, z * y * k + x * s, c + z * z * k]]


def corrected_ulna(V, fit, seating_ax, which="fit"):
    """The atlas ulna as the builder corrects it (write_seating.py's rule); `which` = "short" keeps the shortening
    only (no seat), "atlas" leaves the ulna as drawn."""
    o, line = JR.ulna_line()
    along = L.unit(line)
    length = L.norm(line)
    radial = JR.druj_direction(L.scale(seating_ax["ulnar"], -1.0))
    volar = L.cross(along, radial)
    if L.dot(volar, seating_ax["volar"]) < 0:
        volar = L.scale(volar, -1.0)
    s = dict(fit["scalars_mm"])
    if "--seat" in sys.argv:  # c,dr,dv (mm) in place of the fit's, for a sensitivity
        s["c"], s["dr"], s["dv"] = (float(x) for x in sys.argv[sys.argv.index("--seat") + 1].split(","))
    if which in ("short", "atlas"):
        s["dr"] = s["dv"] = 0.0
    if which == "atlas":
        s["c"] = 0.0
    seat = L.add(L.scale(radial, s["dr"]), L.scale(volar, s["dv"]))
    start, end = JR.RAMP_START * length, length - JR.HEAD_MM
    out = []
    for v in V:
        w = min(1.0, max(0.0, (L.dot(L.sub(v, o), along) - start) / (end - start)))
        out.append(tuple(v[k] - s["c"] * w * along[k] + seat[k] * w for k in range(3)))
    return out


def dense_penetration(points, mesh):
    """Deepest of `points` inside `mesh` (mm, 0 when none is inside)."""
    deepest = 0.0
    for p in C.near(points, mesh, 0.0):
        if mesh.winding(p) > 0.5:
            deepest = max(deepest, mesh.closest(p)[0])
    return deepest


def main():
    with open(os.path.join(ROOT, "models", "atlas", "bodyparts3d", "carpus_seating_jr15.json")) as fh:
        jr15 = json.load(fh)
    with open(os.path.join(ROOT, "tools", "research", "jr15", "out_joint_fit.json")) as fh:
        fit = json.load(fh)
    with open(os.path.join(ROOT, "models", "arm", "elbow-seated.json")) as fh:
        seating = json.load(fh)["seating"]
    with open(os.path.join(ROOT, "models", "arm", "arm.json")) as fh:
        arm = json.load(fh)
    joint = next(j for b in arm["bodies"] if b["name"] == "radius" for j in b["joints"])
    reference = math.degrees(joint["reference_angle"])
    lo, hi = (math.degrees(x) for x in joint["range"])
    ax = jr15["rcs_axes_in_atlas"]
    distal = ax["distal"]

    R = seating["ulna"]["rotation"]
    t = seating["ulna"]["translation"]
    RT = L.transpose(R)
    # seated world (m) -> atlas-pose world (m) -> atlas mesh frame (mm)
    to_atlas_pt = lambda p: L.matvec(WT, L.scale(L.matvec(RT, L.sub(p, t)), 1e3))  # noqa: E731
    to_atlas_dir = lambda d: L.matvec(WT, L.matvec(RT, d))  # noqa: E731
    point = to_atlas_pt(seating["forearm_point"])
    axis = L.unit(to_atlas_dir(seating["forearm_axis"]))
    slide = L.scale(to_atlas_dir(seating["radius_slide"]), 1e3)

    radius_v, radius_f = C.atlas_obj.load(C.ATLAS["Radius"])
    ulna_v, ulna_f = C.atlas_obj.load(C.ATLAS["Ulna"])
    radius_v = [L.add(tuple(v), slide) for v in radius_v]
    which = sys.argv[sys.argv.index("--ulna") + 1] if "--ulna" in sys.argv else "fit"
    ulna_v = corrected_ulna([tuple(v) for v in ulna_v], fit, ax, which)
    print(f"ulna: {which}")
    radius = JR.clip(radius_v, radius_f, distal, 45.0)
    ulna = JR.clip(ulna_v, ulna_f, distal, 45.0)
    radius_full = C.Mesh(radius_v, radius_f)
    ulna_full = C.Mesh(ulna_v, ulna_f)
    radius_pts = [p for p in subdivide(radius.V, radius.F, 2)]
    ulna_pts = [p for p in subdivide(ulna.V, ulna.F, 2)]

    path = {}
    if "--path" in sys.argv:
        dorsal_w, lateral_w = None, None
        with open(sys.argv[sys.argv.index("--path") + 1]) as fh:
            for line in fh:
                parts = line.split()
                if not parts or parts[0].startswith("#"):
                    continue
                if parts[0] == "directions":
                    vals = [float(x) for x in parts[1:7]]
                    dorsal_w, lateral_w = vals[:3], vals[3:]
                    continue
                path[float(parts[0])] = (float(parts[1]), float(parts[2]))
        dorsal_a, lateral_a = to_atlas_dir(dorsal_w), to_atlas_dir(lateral_w)

    print(f"forearm axis (atlas mm frame): point {C.fmt(point, 2)}, direction {C.fmt(axis, 4)}; "
          f"radius slid {C.fmt(slide, 2)} mm; reference rotation {reference:.2f} deg; range {lo:.1f} to {hi:.1f}")
    print("rotation (deg, + pronation) | DRUJ space, closest surface (mm) | dense check: radius in ulna / ulna in "
          "radius (mm)" + (" | path dorsal, lateral (mm)" if path else ""))
    angles = sorted(set([round(lo, 2), round(reference, 2), round(hi, 2)]
                        + [a for a in range(-85, 80, 5) if lo <= a <= hi]))
    least = None
    for angle in angles:
        Rz = rodrigues(axis, math.radians(angle - reference))
        shift = L.sub(point, L.matvec(Rz, point))
        extra = (0.0, 0.0, 0.0)
        if path:
            key = min(path, key=lambda a: abs(a - angle))
            d, la = path[key]
            extra = L.add(L.scale(dorsal_a, d), L.scale(lateral_a, la))
        move_t = L.add(shift, extra)
        r = radius.moved(Rz, move_t)
        g = C.gap(r, ulna)[0]
        r_pts = C.move(radius_pts, Rz, move_t)
        r_full = radius_full.moved(Rz, move_t)
        pen_r = dense_penetration(r_pts, ulna_full)
        pen_u = dense_penetration(ulna_pts, r_full)
        least = g if least is None else min(least, g)
        tail = f" | {path[min(path, key=lambda a: abs(a - angle))][0]:+.2f}, " \
               f"{path[min(path, key=lambda a: abs(a - angle))][1]:+.2f}" if path else ""
        print(f"{angle:+7.2f} | {g:+.2f} | {pen_r:.2f} / {pen_u:.2f}{tail}", flush=True)
    print(f"least space over the range: {least:+.2f} mm")


if __name__ == "__main__":
    main()
