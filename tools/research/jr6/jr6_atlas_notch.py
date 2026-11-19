"""Joint round 6: the atlas ulna's trochlear notch against the model's.

Reads the atlas ulna (BodyParts3D 4.0, FJ3391), puts it in the seated pose
of models/arm/elbow-seated.json and measures, about the fitted trochlear
axis, how far round the trochlea its surface reaches: the angle of every
vertex that faces the trochlea, binned by angle, with its space to the
trochlea's bone (the fitted profile). The model's notch is the part within
6.5 mm (`notch_reach_mm`); this prints the whole outline to the tips.

Angles: about the trochlear axis, from the seated notch's zero direction
(`zero_direction`), positive towards the coronoid. The "arc bisector" is
the middle of the model's notch arc; a tip's "hook" is how far it lies
beyond 90 degrees from the bisector. The forearm's axis is also given.

Run: python3 -I tools/research/jr6/jr6_atlas_notch.py <worktree root>
Standard library only.
"""

import json
import math
import sys
from pathlib import Path


def sub(a, b):
    return [x - y for x, y in zip(a, b)]


def dot(a, b):
    return sum(x * y for x, y in zip(a, b))


def cross(a, b):
    return [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]


def unit(a):
    n = math.sqrt(dot(a, a))
    return [x / n for x in a]


def matvec(m, v):
    return [dot(row, v) for row in m]


def profile_at(h, s):
    """Bone radius of the trochlea at position s along the axis (m)."""
    c, w, k, l = h["profile_centre"], h["profile_half_width"], h["profile_coefficients"], h.get("profile_ramp") or 0.0
    raw = (s - c) / w
    u = max(-1.0, min(1.0, raw))
    r = d1 = d2 = 0.0
    for coef in reversed(k):
        d2 = d2 * u + 2 * d1
        d1 = d1 * u + r
        r = r * u + coef
    if raw == u:
        return r
    r1, r2 = d1 / w, d2 / (w * w)
    x, side = (raw - u) * w, math.copysign(1.0, u)
    if l > 0 and abs(x) < l:
        return r + r1 * x + r2 * (0.5 * x * x - side * x ** 3 / (6 * l))
    if l > 0:
        at = side * l
        return r + r1 * at + r2 * l * l / 3 + (r1 + side * r2 * 0.5 * l) * (x - at)
    return r + r1 * x


def load_obj(path):
    vs, fs = [], []
    for line in Path(path).read_text().splitlines():
        p = line.split()
        if not p:
            continue
        if p[0] == "v":
            vs.append([float(t) for t in p[1:4]])
        elif p[0] == "f":
            fs.append([int(t.split("/")[0]) - 1 for t in p[1:4]])
    return vs, fs


def normals(vs, fs):
    acc = [[0.0, 0.0, 0.0] for _ in vs]
    for a, b, c in fs:
        n = cross(sub(vs[b], vs[a]), sub(vs[c], vs[a]))
        for i in (a, b, c):
            acc[i] = [x + y for x, y in zip(acc[i], n)]
    return [unit(n) if dot(n, n) > 0 else n for n in acc]


def main(root):
    root = Path(root)
    seated = json.loads((root / "models/arm/elbow-seated.json").read_text())
    h = seated["humeroulnar"]
    seat = seated["seating"]["ulna"]
    obj = root / "models/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ3391.obj"
    raw, faces = load_obj(obj)
    # Atlas axes (mm) to world axes (m): (x, y, z) -> (-y, z, -x), as the builder.
    world = [[-v[1] * 1e-3, v[2] * 1e-3, -v[0] * 1e-3] for v in raw]
    placed = [[a + b for a, b in zip(matvec(seat["rotation"], p), seat["translation"])] for p in world]
    norms = normals(placed, faces)
    axis, point = unit(h["axis"]), h["axis_point"]
    zero = unit(h["zero_direction"])
    side = cross(axis, zero)
    first, last = h["notch_angles"]
    bisector = 0.5 * (first + last)
    print(f"model notch: {math.degrees(first):.1f} to {math.degrees(last):.1f} deg, arc {math.degrees(last - first):.1f}; bisector {math.degrees(bisector):+.1f}")
    lo, hi = h["profile_centre"] - h["profile_half_width"], h["profile_centre"] + h["profile_half_width"]
    rows = []
    for p, n in zip(placed, norms):
        rel = sub(p, point)
        along = dot(rel, axis)
        radial = sub(rel, [along * a for a in axis])
        r = math.sqrt(dot(radial, radial))
        if r == 0:
            continue
        facing = -dot(unit(radial), n)
        angle = math.atan2(dot(radial, side), dot(radial, zero))
        space = r - profile_at(h, along)
        rows.append((angle, along, space, facing, r))
    # Vertices within the trochlea's span (with 3 mm of margin), facing it.
    bins = {}
    for angle, along, space, facing, r in rows:
        if lo - 0.003 <= along <= hi + 0.003 and facing > 0.3 and space < 0.015:
            b = int(math.floor(math.degrees(angle) / 10.0))
            cur = bins.get(b)
            if cur is None or space < cur[0]:
                bins[b] = (space, facing, along)
    print("angle bin (deg)  least space to trochlear bone (mm)  facing  along (mm)  [model notch: within 6.5 mm]")
    for b in sorted(bins):
        s, f, a = bins[b]
        inside = math.radians(10 * b) >= first - 0.1 and math.radians(10 * b + 10) <= last + 0.1
        print(f"{10*b:+5d}..{10*b+10:+5d}  {1e3*s:6.2f}  {f:5.2f}  {1e3*a:+6.1f}  {'in' if inside else ''}")
    # The olecranon tip landmark.
    marks = json.loads((root / "models/atlas/bodyparts3d/landmarks.json").read_text())["landmarks"]
    for m in marks:
        if m["bone"] == "ulna" and m["landmark"] == "olecranon_tip":
            a = m["release4_mesh_m"]
            w = [-a[1], a[2], -a[0]]
            p = [x + y for x, y in zip(matvec(seat["rotation"], w), seat["translation"])]
            rel = sub(p, point)
            along = dot(rel, axis)
            radial = sub(rel, [along * x for x in axis])
            ang = math.atan2(dot(radial, side), dot(radial, zero))
            print(f"olecranon tip landmark: angle {math.degrees(ang):+.1f} deg, radius {1e3*math.sqrt(dot(radial, radial)):.1f} mm, along {1e3*along:+.1f} mm, space {1e3*(math.sqrt(dot(radial, radial)) - profile_at(h, along)):.2f} mm")
    # The forearm's axis seen about the trochlear axis.
    fa = unit(seated["joints"][5]["axis"])
    proj = unit(sub(fa, [dot(fa, axis) * a for a in axis]))
    ang = math.atan2(dot(proj, side), dot(proj, zero))
    print(f"forearm axis (proximal sense) at {math.degrees(ang):+.1f} deg about the trochlear axis; {math.degrees(math.acos(dot(fa, axis))):.1f} deg from it")
    # Extremes of the facing surface reached within a given space.
    for limit in (0.0065, 0.008, 0.010, 0.012):
        sel = [r[0] for r in rows if lo - 0.003 <= r[1] <= hi + 0.003 and r[3] > 0.3 and r[2] < limit]
        print(f"facing vertices within {1e3*limit:.1f} mm: {math.degrees(min(sel)):+.1f} to {math.degrees(max(sel)):+.1f} deg (arc {math.degrees(max(sel)-min(sel)):.1f})")


if __name__ == "__main__":
    main(sys.argv[1] if len(sys.argv) > 1 else ".")
