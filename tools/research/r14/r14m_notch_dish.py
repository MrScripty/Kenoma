#!/usr/bin/env python3
"""The atlas trochlear notch and radial-head dish against the builder's fitted humeral surfaces.

Report R14m, section 1.3 (and summary items 1 and 2; CSV rows "humeroulnar joint (atlas)" and
"radial head (atlas)" in section 6). Cleaned from the scratch scripts notch.py, dish.py and geo.py of
round R14 (local/scratch-archive-2026-11-17/r14-1329/tools/), ported from numpy to the standard library.

Inputs (committed):
- models/arm/elbow.json: the fitted humeroulnar axis, trochlear profile and capitellum ball;
- models/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ3391.obj (ulna) and FJ3349.obj (radius).

Method, notch: atlas ulna vertices in the world frame (atlas.rs `to_world_axes`, mm -> m); selected as
the builder's `measure_notch` does (within the trochlea's span along the axis, closer than 6.5 mm to the
trochlear profile, facing it with cosine > 0.3). Space = radial distance from the axis minus the profile
radius (from bone). Angle about the axis from `zero_direction` toward axis x zero_direction (negative =
olecranon end). Then the best rigid move (rotation vector + shift) that makes the space uniform
(Levenberg-Marquardt on space minus its mean).
Dish: radius vertices facing the capitellum ball of elbow.json (radius 11.42 mm, the cartilage surface:
the builder adds the 1.08 mm capitellum layer to the 10.34 mm bone ball), within 14 mm of it and
within the dish half-angle of the dish pole; the space to that sphere, a sphere fitted to the points,
and the same rigid-move fit (which runs away: the points are nearly co-spherical).

    python3 -I tools/research/r14/r14m_notch_dish.py

Expected output (report values in brackets):
    notch: 77 points (77; the builder welds to 59), mean space 3.43 mm, minimum 0.13 mm (0.13)
    atlas-pose bins -100..100 deg by 20: 0.97 1.28 1.32 1.43 2.91 3.96 4.86 4.73 5.36 5.16 mm
      (1.0-1.3; 1.3-1.4; 2.9-4.0; 4.7-4.9; 5.2-5.4)
    seated: mean 2.87 RMS 0.56 turn 7.7 deg shift 2.0 mm (2.87, 0.56, 7.6, 2.0)
    deviation bins +0.26 -0.12 -0.28 -0.62 +0.22 +0.34 +0.06 -0.18 +0.29 -0.31; across +0.18 -0.03 -0.15 +0.22
      (scratch run: turn 7.55, bins -0.40 -0.53 at -60..-20; report -0.5 to -0.4)
    smallest move without a turn about the axis: mean 2.87, RMS 0.56, turn 6.2 deg, shift 2.4 mm
    The turn and shift are not unique: a turn about the trochlear axis leaves every space unchanged, so the
    six-parameter fit stops at an arbitrary point of a line of equal optima (7.55 deg in the scratch run,
    7.7 here, 6.2 deg / 2.4 mm with that turn removed). Mean and RMS are unique.
    dish: 16 points, space to the 11.42 mm cartilage sphere mean 5.80, 4.09 to 8.28 mm (5.8; 4.1-8.3)
    dish sphere radius 19.26 mm, RMS 0.33 (19.3, 0.33); rigid fit runs away (shift of metres; reported as failure)
"""
import math
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from r14m_lib import (add, angle_deg, atlas_obj, cross, dot, levenberg_marquardt, load_json, lstsq,  # noqa: E402
                      matvec, mean, norm, repo_root, rotvec, scale, std, sub, unit, vertex_normals)


def rigid(X, x):
    """Points X turned by rotation vector x[:3] about their centroid and shifted by x[3:] mm."""
    cen = [mean([p[k] for p in X]) for k in range(3)]
    R = rotvec(x[:3])
    t = [1e-3 * v for v in x[3:]]
    return [add(add(matvec(R, sub(p, cen)), cen), t) for p in X]


def notch(root, E):
    h = E["humeroulnar"]
    P, d, c, hw, co = h["axis_point"], h["axis"], h["profile_centre"], h["profile_half_width"], h["profile_coefficients"]
    z0 = h["zero_direction"]
    side = cross(d, z0)

    def prof(al):
        u = (al - c) / hw
        return sum(a * u ** i for i, a in enumerate(co))

    def radial(p):
        off = sub(p, P)
        al = dot(off, d)
        rad = sub(off, scale(d, al))
        return al, rad

    V, F = atlas_obj(root, "FJ3391")
    N = vertex_normals(V, F)
    sel = []
    for p, n in zip(V, N):
        al, rad = radial(p)
        r = norm(rad)
        sp = r - prof(al)
        inward = -dot(scale(rad, 1 / r), n)
        if c - hw <= al <= c + hw and sp < 6.5e-3 and inward > 0.3:
            sel.append((p, sp, math.degrees(math.atan2(dot(rad, side), dot(rad, z0))), (al - c) / hw))
    sp_all = [s for _, s, _, _ in sel]
    print(f"notch: {len(sel)} points (builder, welded: {E['fits']['notch_points']}), mean space {1e3 * mean(sp_all):.2f} mm, "
          f"minimum {1e3 * min(sp_all):.2f} mm")
    print("  atlas pose, angle bin (deg), n, mean, min, max space (mm):")
    for lo in range(-100, 100, 20):
        s = [x[1] for x in sel if lo <= x[2] < lo + 20]
        if s:
            print(f"   {lo:4d}..{lo + 20:4d} {len(s):3d} {1e3 * mean(s):5.2f} {1e3 * min(s):5.2f} {1e3 * max(s):5.2f}")
    X = [x[0] for x in sel]

    def spaces(x):
        Y = rigid(X, x)
        out = []
        for q in Y:
            al, rad = radial(q)
            out.append((norm(rad) - prof(al)) * 1e3)
        return out, Y

    def res(x):
        s = spaces(x)[0]
        m = mean(s)
        return [v - m for v in s]

    best = levenberg_marquardt(res, [0.0] * 6, iters=200)
    s, Y = spaces(best)
    m = mean(s)
    print(f"  seated: mean {m:.2f} mm, RMS {std(s):.2f} mm, turn {math.degrees(norm(best[:3])):.1f} deg, "
          f"shift {norm(best[3:]):.1f} mm (builder: {1e3 * E['fits']['notch_seated_space']:.2f} mm, "
          f"RMS {1e3 * E['fits']['notch_seated_rms']:.2f}, {1e3 * E['fits']['notch_seated_shift']:.1f} mm, "
          f"{math.degrees(E['fits']['notch_seated_turn']):.1f} deg)")
    print(f"  seated mean less 1.87 mm cartilage: {m - 1.87:.2f} mm; builder's less 1.87: "
          f"{1e3 * E['fits']['notch_seated_space'] - 1.87:.2f} mm")
    ang, u = [], []
    for q in Y:
        al, rad = radial(q)
        ang.append(math.degrees(math.atan2(dot(rad, side), dot(rad, z0))))
        u.append((al - c) / hw)
    print("  seated, deviation from the mean by angle bin (mm):")
    for lo in range(-100, 100, 20):
        k = [s[i] - m for i in range(len(s)) if lo <= ang[i] < lo + 20]
        if k:
            print(f"   {lo:4d}..{lo + 20:4d} {len(k):3d} {mean(k):+5.2f}")
    print("  seated, deviation across the notch (u = -1 one crest .. +1 the other):")
    for j in range(4):
        lo = -1 + 0.5 * j
        k = [s[i] - m for i in range(len(s)) if lo <= u[i] < lo + 0.5]
        if k:
            print(f"   {lo:5.1f}..{lo + 0.5:5.1f} {len(k):3d} {mean(k):+5.2f}")
    # The space is unchanged by a turn about the trochlear axis itself, so the six-parameter move has a
    # null direction: its turn and shift (and the seated angles used for the bins above) depend on where
    # the solver stops along it. Removing turns about the axis (rotation vector perpendicular to it)
    # gives the smallest move with the same residual.
    e1 = unit(cross(d, z0 if abs(dot(d, z0)) < 0.9 else [1.0, 0, 0]))
    e2 = cross(d, e1)

    def res5(y):
        return res(add(scale(e1, y[0]), scale(e2, y[1])) + list(y[2:]))

    y = levenberg_marquardt(res5, [0.0] * 5, iters=500)
    w = add(scale(e1, y[0]), scale(e2, y[1]))
    s5 = spaces(w + list(y[2:]))[0]
    print(f"  smallest move (no turn about the axis): mean {mean(s5):.2f} mm, RMS {std(s5):.2f} mm, "
          f"turn {math.degrees(norm(w)):.1f} deg, shift {norm(y[2:]):.1f} mm")


def dish(root, E):
    hr = E["humeroradial"]
    C, Rc, pole, half = hr["centre"], hr["radius"], hr["dish_pole"], hr["dish_half_angle"]
    V, F = atlas_obj(root, "FJ3349")
    N = vertex_normals(V, F)
    X = []
    for p, n in zip(V, N):
        o = sub(p, C)
        dist = norm(o)
        u = scale(o, 1 / dist)
        if dist - Rc < 14e-3 and -dot(u, n) > 0.3 and dot(u, pole) > math.cos(half):
            X.append(p)
    sp = [(norm(sub(p, C)) - Rc) * 1e3 for p in X]
    print(f"dish: {len(X)} points; space to the capitellum's cartilage sphere ({1e3 * Rc:.2f} mm): mean {mean(sp):.2f}, "
          f"{min(sp):.2f} to {max(sp):.2f} mm")
    # sphere fit |x|^2 = 2 c.x + (r^2 - |c|^2)
    sol = lstsq([[2 * p[0], 2 * p[1], 2 * p[2], 1.0] for p in X], [dot(p, p) for p in X])
    cc = sol[:3]
    rr = math.sqrt(sol[3] + dot(cc, cc))
    print(f"  dish's own sphere: radius {1e3 * rr:.2f} mm, RMS {1e3 * std([norm(sub(p, cc)) for p in X]):.2f} mm; "
          f"its centre is {1e3 * norm(sub(cc, C)):.1f} mm from the capitellum's")

    def res(x):
        s = [(norm(sub(q, C)) - Rc) * 1e3 for q in rigid(X, x)]
        m = mean(s)
        return [v - m for v in s]

    b = levenberg_marquardt(res, [0.0] * 6, iters=300)
    print(f"  rigid fit to a uniform space: shift {norm(b[3:]):.0f} mm, turn {math.degrees(norm(b[:3])):.1f} deg "
          f"(runs away: degenerate; the report records this as a failure)")


def main():
    root = repo_root()
    E = load_json(root, "models/arm/elbow.json")
    notch(root, E)
    dish(root, E)


if __name__ == "__main__":
    main()
