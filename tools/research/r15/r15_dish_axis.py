#!/usr/bin/env python3
"""The seated radial head: where its dish must face, and the atlas radius's own neck and shaft axes.

Report R15 (docs/plans/accurate-arm-baseline/reports/r15-radial-head-dish.md), section 2.

Question. The seated elbow (joint round, `joint-round-seating-ligaments.md`) tilts the rebuilt 12.3 mm
dish's axis 16.0 deg off the forearm's rotation axis so that it passes through the capitellum's centre.
Is that tilt anatomical? Published: the radial neck axis lies 5.1 +/- 2.2 deg off the forearm rotation
axis, pointing palmar distally (velasquezgarcia2026, abstract); the head-neck angle is 11-13 deg
(captier2002, koslowsky2007neck, abstracts); in vivo the proximal radius's long axis passes
2.4 mm (IQR 1.5-3.2) dorsal of the capitellum's centre in extension and supination (geyer2025, full).
This script measures the same quantities on the atlas radius in the seated pose.

Inputs (committed; sha256 checked):
- models/arm/elbow-seated.json (builder output; the seated definition);
- models/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ3349.obj (radius, BodyParts3D 4.0, CC BY 4.0;
  checked against models/atlas/bodyparts3d/manifest.json by tools/research/r14/atlas_obj.py).

Method (all choices ours):
- Seated radius vertices: atlas vertices in the builder's world frame (x anterior, y superior,
  z lateral for the right arm; m), moved by the seating's ulna rotation and translation, then by
  the radius slide (elbow_seating.rs).
- Frame at the elbow: a = forearm axis (towards the elbow); ant = world x made perpendicular to a;
  lat = a x ant ... sign fixed so that lat is near world +z. The atlas forearm is supinated, so
  anterior here is the radius's palmar side and posterior its dorsal side.
- Depth d of a vertex = distance below the most proximal vertex, along a.
- Each slice: the points where mesh edges cross the plane at depth d0 (linear interpolation along
  the edge); Kasa circle fit in the (ant, lat) plane.
- Neck axis: straight-line fit (least squares) of slice centres against d over the neck window;
  shaft axis: the same over the proximal-shaft window. Windows chosen from the printed slice radii.
- Dish axis and capitellum centre from elbow-seated.json.

    python3 -I tools/research/r15/r15_dish_axis.py

Exits 1 if a computed value differs from the report's printed one (see the CHECKS list).
"""
import hashlib
import math
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "r14"))

import arith  # noqa: E402
import atlas_obj  # noqa: E402
from r14m_lib import TO_WORLD, add, cross, dot, load_json, matvec, norm, repo_root, scale, sub, unit  # noqa: E402

SEATED_SHA = "3f7c12849b726f82266a0d7789e50a8a6d1596a51c513ee99c49af6b04e819b3"


def kasa(points2):
    """Least-squares circle (Kasa): returns centre (u, v), radius, RMS radial misfit."""
    n = len(points2)
    su = sum(p[0] for p in points2) / n
    sv = sum(p[1] for p in points2) / n
    P = [(p[0] - su, p[1] - sv) for p in points2]
    Suu = sum(u * u for u, v in P)
    Svv = sum(v * v for u, v in P)
    Suv = sum(u * v for u, v in P)
    Suuu = sum(u ** 3 for u, v in P)
    Svvv = sum(v ** 3 for u, v in P)
    Suvv = sum(u * v * v for u, v in P)
    Svuu = sum(v * u * u for u, v in P)
    det = Suu * Svv - Suv * Suv
    bu = 0.5 * (Suuu + Suvv)
    bv = 0.5 * (Svvv + Svuu)
    uc = (bu * Svv - bv * Suv) / det
    vc = (bv * Suu - bu * Suv) / det
    r = math.sqrt(uc * uc + vc * vc + (Suu + Svv) / n)
    rms = math.sqrt(sum((math.hypot(u - uc, v - vc) - r) ** 2 for u, v in P) / n)
    return (uc + su, vc + sv), r, rms


def linefit(ds, ys):
    """y = y0 + s*d by least squares; returns (y0, s)."""
    n = len(ds)
    md = sum(ds) / n
    my = sum(ys) / n
    s = sum((d - md) * (y - my) for d, y in zip(ds, ys)) / sum((d - md) ** 2 for d in ds)
    return my - s * md, s


def main():
    root = repo_root()
    seated_path = os.path.join(root, "models/arm/elbow-seated.json")
    with open(seated_path, "rb") as fh:
        digest = hashlib.sha256(fh.read()).hexdigest()
    if digest != SEATED_SHA:
        print(f"note: elbow-seated.json sha256 {digest} differs from {SEATED_SHA} (builder rerun?)")
    d = load_json(root, "models/arm/elbow-seated.json")
    seat = d["seating"]
    R = seat["ulna"]["rotation"]
    t = seat["ulna"]["translation"]
    slide = seat["radius_slide"]
    P = seat["forearm_point"]
    a = unit(seat["forearm_axis"])
    C = d["humeroradial"]["centre"]
    dish = d["humeroradial"]["dish"]
    flex = unit(d["joints"][3]["axis"])

    ant = unit(sub([1.0, 0.0, 0.0], scale(a, a[0])))
    lat = unit(cross(a, ant))
    if lat[2] < 0:
        lat = scale(lat, -1.0)

    # radius vertices, seated
    Vmm, F = atlas_obj.load("FJ3349")
    V = []
    for v in Vmm:
        w = [1e-3 * x for x in matvec(TO_WORLD, list(v))]
        V.append(add(add(matvec(R, w), t), slide))
    s_all = [dot(sub(v, P), a) for v in V]
    top = max(s_all)

    def coords(v):
        r = sub(v, P)
        return 1e3 * dot(r, ant), 1e3 * dot(r, lat)

    edges = set()
    for f in F:
        for i, j in ((f[0], f[1]), (f[1], f[2]), (f[2], f[0])):
            edges.add((min(i, j), max(i, j)))

    def slice_at(d0):
        """Points where mesh edges cross the plane at depth d0 (mm), in (ant, lat) mm."""
        s0 = top - 1e-3 * d0
        pts = []
        for i, j in edges:
            si, sj = s_all[i], s_all[j]
            if (si - s0) * (sj - s0) < 0:
                w = (s0 - si) / (sj - si)
                pts.append(coords(add(V[i], scale(sub(V[j], V[i]), w))))
        if len(pts) < 8:
            return None
        c, r, rms = kasa(pts)
        return c, r, rms, len(pts)

    arith.note("slice radii below the radius's most proximal point (depth mm: radius mm, centre ant/lat mm, n)")
    table = {}
    for d0 in [x * 2.0 for x in range(0, 61)]:
        res = slice_at(d0)
        if res is None:
            continue
        (cu, cv), r, rms, n = res
        table[d0] = (cu, cv, r, rms, n)
        if d0 <= 40 or d0 % 10 == 0:
            arith.note(f"  {d0:5.1f}: r {r:5.2f} (rms {rms:4.2f})  centre {cu:+6.2f} {cv:+6.2f}  n {n}")

    def axis_over(lo, hi):
        ds = [k for k in table if lo <= k <= hi]
        _, su = linefit(ds, [table[k][0] for k in ds])
        _, sv = linefit(ds, [table[k][1] for k in ds])
        # direction of the bone axis towards the elbow (d decreases towards the elbow)
        return unit(add(a, add(scale(ant, -su), scale(lat, -sv)))), ds

    neck, nds = axis_over(NECK[0], NECK[1])
    shaft, sds = axis_over(SHAFT[0], SHAFT[1])

    def comps(v):
        return (math.degrees(math.atan2(dot(v, ant), dot(v, a))), math.degrees(math.atan2(dot(v, lat), dot(v, a))))

    def ang(u, v):
        return math.degrees(math.acos(max(-1.0, min(1.0, dot(unit(u), unit(v))))))

    n_dish = scale(unit(dish["axis"]), -1.0)  # towards the elbow
    off = sub(sub(C, P), scale(a, dot(sub(C, P), a)))
    arith.note(f"neck window {nds[0]}-{nds[-1]} mm, shaft window {sds[0]}-{sds[-1]} mm (chosen)")
    ca, cl = 1e3 * dot(off, ant), 1e3 * dot(off, lat)
    arith.check("capitellum centre off the forearm axis, mm", 1e3 * norm(off), "3.26")
    arith.note(f"  of which anterior {ca:+.2f} mm, lateral {cl:+.2f} mm (+ = anterior / lateral)")
    arith.check("dish axis to forearm axis, deg", ang(n_dish, a), "16.0")
    da, dl = comps(n_dish)
    arith.note(f"  dish axis tilt components: anterior {da:+.1f} deg, lateral {dl:+.1f} deg")
    na, nl = comps(neck)
    arith.note(f"neck axis tilt from forearm axis: {ang(neck, a):.1f} deg (anterior {na:+.1f}, lateral {nl:+.1f})")
    sa, sl = comps(shaft)
    arith.note(f"shaft axis tilt from forearm axis: {ang(shaft, a):.1f} deg (anterior {sa:+.1f}, lateral {sl:+.1f})")
    arith.note(f"neck-shaft angle: {ang(neck, shaft):.1f} deg (as printed in the papers: {180 - ang(neck, shaft):.1f})")
    arith.note(f"dish axis to neck axis: {ang(n_dish, neck):.1f} deg")
    # where the neck axis passes the capitellum centre
    hc = table[HEAD_DEPTH]
    arith.note(f"head side-wall centre at {HEAD_DEPTH} mm: ant {hc[0]:+.2f} lat {hc[1]:+.2f} mm, radius {hc[2]:.2f}")
    # line of the neck through the neck-window centres, evaluated at the capitellum's depth
    sC = 1e3 * (top - dot(sub(C, P), a))
    ds = nds
    u0, su = linefit(ds, [table[k][0] for k in ds])
    v0, sv = linefit(ds, [table[k][1] for k in ds])
    nu, nv = u0 + su * sC, v0 + sv * sC
    arith.note(f"capitellum centre depth {sC:+.2f} mm (negative = proximal of the radius's tip)")
    arith.note(f"neck line at that depth: ant {nu:+.2f} lat {nv:+.2f}; capitellum centre ant {ca:+.2f} lat {cl:+.2f}")
    arith.note(f"  capitellum centre relative to the neck line: ant {ca - nu:+.2f} mm, lat {cl - nv:+.2f} mm")
    u0s, sus = linefit(sds, [table[k][0] for k in sds])
    v0s, svs = linefit(sds, [table[k][1] for k in sds])
    arith.note(f"  capitellum centre relative to the shaft line: ant {ca - (u0s + sus * sC):+.2f} mm, "
               f"lat {cl - (v0s + svs * sC):+.2f} mm")
    # robustness of the neck axis to the window
    for lo, hi in ((12.0, 22.0), (14.0, 24.0), (12.0, 20.0)):
        nk, _ = axis_over(lo, hi)
        a1, l1 = comps(nk)
        arith.note(f"  neck window {lo:.0f}-{hi:.0f} mm: {ang(nk, a):.1f} deg from the forearm axis "
                   f"(anterior {a1:+.1f}, lateral {l1:+.1f}); dish to neck {ang(n_dish, nk):.1f} deg")

    arith.check("neck axis to forearm axis, deg", ang(neck, a), "8.3")
    arith.check("neck axis, anterior component, deg", na, "-7.8")
    arith.check("neck-shaft angle, deg", ang(neck, shaft), "15.7")
    arith.check("dish axis to neck axis, deg", ang(n_dish, neck), "15.2")
    arith.check("capitellum centre anterior of the forearm axis, mm", ca, "-2.09")
    arith.check("capitellum centre lateral of the forearm axis, mm", cl, "2.50")
    arith.check("capitellum centre lateral of the neck line, mm", cl - nv, "3.59")

    # Sensitivity: rotate the dish about its deepest point D by an error delta from the seated axis,
    # towards the forearm axis; where does the capitellum ball (radius Rc, its own centre C) bear?
    Rd = dish["radius"]
    Rc = d["humeroradial"]["radius"]
    clr = d["humeroradial"]["clearance"]
    down = unit(dish["axis"])  # from the dish's sphere centre to its deepest point (distal)
    Cd = dish["centre"]
    D = add(Cd, scale(down, Rd))
    half = math.degrees(math.asin(min(1.0, 7.865e-3 / Rd)))  # rim radius 15.73/2 mm (seated report)
    e0 = Rd - Rc - clr
    arith.check("concentric separation of the dish's and capitellum's centres, mm", 1e3 * e0, "0.47")
    arith.check("dish half-angle at the rim, deg", half, "39.7")
    # rotation axis taking the seated dish axis towards the forearm axis
    k_axis = unit(cross(scale(down, -1.0), a))

    def rot(v, k, th):
        c, s = math.cos(th), math.sin(th)
        return add(add(scale(v, c), scale(cross(k, v), s)), scale(k, dot(k, v) * (1 - c)))

    def bearing(axis_down):
        cd = sub(D, scale(axis_down, Rd))
        return ang(sub(C, cd), axis_down)

    arith.check("bearing angle with the seated (16.0 deg) axis, deg", bearing(down), "0.0", tol=0.5)
    for dl in (1.0, 2.0, 3.0, 5.0, 8.0, 16.0):
        arith.note(f"  axis {dl:4.1f} deg short of the seated one: capitellum bears {bearing(rot(down, k_axis, math.radians(dl))):5.1f} deg"
                   f" from the dish's middle (rim at {half:.1f})")
    arith.check("bearing angle with a 2 deg axis error, deg", bearing(rot(down, k_axis, math.radians(2.0))), "40.7")

    # Forearm rotation: the radius (and its dish) turns about the forearm axis through P; the capitellum
    # stays. Bearing angle and offset of the two centres, with no other motion of the radius.
    def turned(phi):
        th = math.radians(phi)
        Dp = add(P, rot(sub(D, P), a, th))
        dn = rot(down, a, th)
        cd = sub(Dp, scale(dn, Rd))
        rel = sub(C, cd)
        lat_off = norm(sub(rel, scale(dn, dot(rel, dn))))
        return ang(rel, dn), lat_off

    arith.check("radius of the dish centre's circle about the forearm axis, mm",
                1e3 * norm(sub(sub(Cd, P), scale(a, dot(sub(Cd, P), a)))), "3.39", tol=0.01)
    for phi in (5.0, 10.0, 20.0, 45.0, 90.0):
        for sgn in (1, -1):
            b, o = turned(sgn * phi)
            arith.note(f"  forearm turned {sgn * phi:+5.0f} deg from the seated pose: bears {b:5.1f} deg, centres {1e3 * o:4.2f} mm apart sideways")
    arith.check("bearing after a 10 deg forearm turn, deg", turned(10.0)[0], "49.4")
    # which sign is pronation: the turn that carries the radius's lateral side (+lat) anteriorly
    th = math.radians(10.0)
    sgn_pron = 1 if dot(rot(lat, a, th), ant) > 0 else -1
    arith.note(f"  pronation is a turn of sign {sgn_pron:+d} about the forearm axis (pointing to the elbow); "
               "the bearing depends on the turn's size only")

    # The tilt a centred dish needs for a capitellum centre at distance dc from the forearm axis
    # (dish deepest point on the axis): the dish's sphere centre must sit concentric, so
    # the capitellum's centre lies Rc + clearance from the deepest point D (on the forearm axis), along the
    # dish's axis, so sin(tilt) = dc / (Rc + clearance) (ours).
    for dc in (0.5, 1.0, 2.0, 2.4, 3.26, 4.0):
        arith.note(f"  capitellum centre {dc:4.2f} mm off the forearm axis: centred dish needs {math.degrees(math.asin(dc / (1e3 * (Rc + clr)))):4.1f} deg")
    arith.check("tilt for 3.26 mm by that rule, deg", math.degrees(math.asin(3.26e-3 / (Rc + clr))), "16.0")

    # Candidate axes from published angles (components in deg: + anterior / + lateral of the forearm axis)
    def from_components(an_deg, la_deg, base=None):
        b = a if base is None else base
        ba = unit(sub(ant, scale(b, dot(ant, b))))
        bl = unit(cross(b, ba))
        if dot(bl, lat) < 0:
            bl = scale(bl, -1.0)
        return unit(add(b, add(scale(ba, math.tan(math.radians(an_deg))), scale(bl, math.tan(math.radians(la_deg))))))

    cands = [
        ("forearm axis (no tilt)", from_components(0.0, 0.0)),
        ("published neck (5.1 deg dorsal)", from_components(-5.1, 0.0)),
        ("published neck + head 9.5 lat, 2.5 dorsal", from_components(-5.1 - 2.5, 9.5)),
        ("published neck + head 9.5 lat, 2.5 palmar", from_components(-5.1 + 2.5, 9.5)),
        ("atlas neck + head 9.5 lat, 2.5 dorsal", from_components(-2.5, 9.5, base=neck)),
        ("atlas neck + head 9.5 lat, 2.5 palmar", from_components(2.5, 9.5, base=neck)),
    ]
    for label, up in cands:
        dn = scale(up, -1.0)
        arith.note(f"  {label:45s}: {ang(up, a):4.1f} deg from the forearm axis, {ang(up, n_dish):4.1f} deg from the"
                   f" seated dish axis, bears {bearing(dn):5.1f} deg")
    best = cands[2][1]
    arith.check("best published composite, angle to the seated dish axis, deg", ang(best, n_dish), "3.9")
    # eccentricity of the dish's deepest point from the head's side-wall centre (forearm axis)
    rD = sub(D, P)
    eD = sub(rD, scale(a, dot(rD, a)))
    arith.note(f"dish deepest point off the forearm axis: ant {1e3 * dot(eD, ant):+.2f} lat {1e3 * dot(eD, lat):+.2f} mm "
               f"(|{1e3 * norm(eD):.2f}|); head side-wall centre at ant {hc[0]:+.2f} lat {hc[1]:+.2f}")
    # Published head geometry, arithmetic (inputs as printed; ours)
    # luenam2021 Table 1 (CT arthrography): rim heights above the head-neck junction line, medial 10.98,
    # lateral 8.46 mm; coronal diameter 21.85 mm -> tilt of the rim line on the junction line
    arith.check("luenam2021 rim-line tilt, deg", math.degrees(math.atan((10.98 - 8.46) / 21.85)), "6.6")
    # kadel2020 Table 1 (dry bones): medial 0.91, lateral 0.76 cm; transverse diameter 2.026 cm
    arith.check("kadel2020 rim-line tilt, deg", math.degrees(math.atan((0.91 - 0.76) / 2.026)), "4.2")
    # swieszkowski2001 abstract: inclinations 2.50 and 9.50 deg (two planes, taken as perpendicular: ours)
    arith.check("swieszkowski2001 combined inclination, deg",
                math.degrees(math.atan(math.hypot(math.tan(math.radians(2.5)), math.tan(math.radians(9.5))))), "9.8")
    # dish depth: the seated dish (12.3 mm sphere, rim radius 7.865 mm) and a dish of the measured depth
    arith.check("seated dish depth, mm", 1e3 * (Rd - math.sqrt(Rd ** 2 - 7.865e-3 ** 2)), "2.84")
    h = 2.03e-3  # luenam2021, CT arthrography
    rr = math.sqrt(2 * Rd * h - h * h)
    arith.check("rim radius of a 12.3 mm dish 2.03 mm deep, mm", 1e3 * rr, "6.77")
    arith.check("its half-angle, deg", math.degrees(math.asin(rr / Rd)), "33.4")
    arith.summary()


NECK = (14.0, 22.0)
SHAFT = (40.0, 100.0)
HEAD_DEPTH = 6.0

if __name__ == "__main__":
    main()
