"""Hand H2h: smutz1998's CMC moment arms expressed about the model's own CMC axes (derived).

Why. smutz1998 measured the thumb muscles' CMC moment arms by tendon excursion about an
orthogonal, intersecting description of the CMC: the flexion axis parallel to the thumb MCP's
flexion axis, the abduction axis square to it and to the metacarpal's long axis
(valerocuevas2003, Fig. 3 and section 2, "assuming the same kinematic description as our
model"; R41a section 3.3). The model turns its CMC about crisco2015's axes, which are neither
square nor intersecting: at the CMC's zero its flexion axis lies about 67 degrees from the MCP's
flexion axis. Until hand H2h each of Smutz's numbers was laid as a pulley about the Crisco axis of
the same name, so a lever measured about one line was applied about another.

A moment arm belongs to its axis. A tendon's action on the metacarpal per newton of tension is a
moment vector about a point, m_c = (x - c) x F (x a point on the tendon's line, F its unit
direction towards the muscle). Its moment arm about a line through p along u is
u . (m_c + (c - p) x F). So:

1. Smutz's frame at the CMC's zero (judgement where marked):
   - e_L: the model's CMC axial-rotation axis, the metacarpal's long axis (internal rotation +);
   - e_F: the model's thumb MCP flexion axis made square to e_L, signed like crisco2015's flexion
     axis (valerocuevas2003's description: CMC flexion parallel to the MCP's);
   - e_A = e_L x e_F, signed like crisco2015's abduction axis;
   - c: since hand H2l, the midpoint of the common perpendicular of crisco2015's two axes: the point
     nearest both measured axes, which crisco2015 and hollister1992 place in the trapezium (FE) and
     in the metacarpal (AA), so that it lies at the joint between the two bones; the centre of the
     intersecting description that best fits the measured axes (derived; no accessible text of
     smutz1998 says where its axes crossed, hand-h2l.md section 2). Hand H2h took the point of the
     metacarpal's long axis nearest it (judgement; `--long-axis`), which put c 9.6 mm from the
     flexion axis once the ray was seated on the trapezium (hand H2k). Its effect is reported by
     moving c 5 mm either way along the long axis. With c off the long axis, m_c's axial part is the
     model's axial lever less e_L . ((c - p_rot) x F), so that the lever about the axial rotation's
     own axis is the model's.
2. m_c = r_F e_F + r_A e_A + r_L e_L, with r_F, r_A smutz1998's means (as tabulated in
   valerocuevas2003 Table 1) and r_L the model's own lever about the axial rotation at the CMC's
   zero (the measured lines of mirakhorlo2016data for the thenar heads and FPL; for EPL, EPB and
   APL their paths' own, hand H2f), so the axial rotation is left as it is.
3. F: for the thenar heads and FPL, since hand H2j, the muscle's own line in the model's hand: from
   its point on the metacarpal to its origin on the hand (the path's first point, mirakhorlo2016data's
   origin mapped by the hand's bones; for FPL its carpal via point). Until H2j F was the segment H2g
   laid across the axial rotation (from the metacarpal point to the donor's origin seen from the
   donor's metacarpal), which lies 51-79 deg round the metacarpal's long axis from the muscle's own
   origin (hand-h2i.md section 3): the donor's CMC posture, not the model's anatomy. That segment
   still sets the model's axial lever r_L, which is what H2g built it for. For EPL, EPB and APL,
   which have no measured line in the model, the line of their path's points across the axial
   rotation in arm.json. T-M1 (hand_h2.rs, `smutz_projection`) inverts this with the same F.
4. The levers about crisco2015's flexion and abduction axes as the model lays them (arm.json at
   the CMC's zero, MCP and IP straight): r = u . (m_c + (c - p) x F).

The pulleys about each Crisco axis then carry these levers (`arms_mm` in models/arm/spec.toml),
and T-M1 tests the built model's levers projected back onto Smutz's own axes (hand_h2.rs). Every
lever here is derived. The levers about the MCP and IP are not touched.

Run from the repository root:
    python3 -I tools/research/h2h/h2h_cmc_levers.py
    python3 -I tools/research/h2h/h2h_cmc_levers.py --check models/arm/spec.toml
    python3 -I tools/research/h2h/h2h_cmc_levers.py --write models/arm/spec.toml   # hand H2i
    python3 -I tools/research/h2h/h2h_cmc_levers.py --laid-line [...]  # H2g-H2i's F, for comparison
The check exits 1 if the spec's CMC flexion and abduction arms differ from this script's by more
than 0.05 mm (EPL's, EPB's and APL's paths across the axial rotation follow their own pulleys, so
their F and r_L move a little when the arms change; the build is iterated to a fixed point).
"""
import json
import math
import sys
import tomllib

ARM = "models/arm/arm.json"

# smutz1998 (7 fresh-frozen hands, excursion), as tabulated in valerocuevas2003 Table 1 (key
# pinch posture), signs from the actions Smutz names (flexion and abduction positive): CMC
# flexion mean, SD; abduction mean, SD (mm). The same numbers T-M1 has always used.
SMUTZ = {
    "flexor_pollicis_longus": (14.3, 4.0, 0.2, 4.9),
    "extensor_pollicis_longus": (-8.07, 2.58, -9.5, 7.13),
    "extensor_pollicis_brevis": (-13.0, 2.47, 3.2, 6.69),
    "abductor_pollicis_longus": (-7.17, 3.44, 10.5, 3.26),
    "adductor_pollicis_oblique": (32.0, 10.56, -18.8, 15.42),
    "adductor_pollicis_transverse": (32.0, 10.56, -18.8, 15.42),
    "opponens_pollicis": (12.9, 3.87, 4.8, 4.99),
    "abductor_pollicis_brevis": (3.93, 3.10, 16.5, 6.93),
    "flexor_pollicis_brevis_superficial": (13.5, 7.56, 10.5, 6.83),
    "flexor_pollicis_brevis_deep": (13.5, 7.56, 10.5, 6.83),
}
MEASURED_LINE = {
    "flexor_pollicis_longus",
    "adductor_pollicis_oblique",
    "adductor_pollicis_transverse",
    "opponens_pollicis",
    "abductor_pollicis_brevis",
    "flexor_pollicis_brevis_superficial",
    "flexor_pollicis_brevis_deep",
}
# Hand H2j (the lead's decision): F from the muscle's own origin, the model's anatomy (step 3).
OWN_LINE = True
# Hand H2l: where c lies (step 1). "joint": the midpoint of the common perpendicular of crisco2015's
# two axes, the point nearest both measured axes, which crisco2015 and hollister1992 place in the
# trapezium and in the first metacarpal, so that the point lies at the joint between them (derived;
# the default). "long-axis": that point moved onto the metacarpal's long axis (hand H2h's judgement,
# for comparison). "per-tendon": for each muscle the point of crisco2015's flexion axis nearest its
# line of action (the lead's example, for comparison).
CENTRE = "joint"
CHAIN = ["thumb_cmc", "thumb_cmc_abducted", "thumb_metacarpal", "thumb_proximal", "thumb_distal"]


def sub(a, b):
    return [a[i] - b[i] for i in range(3)]


def add(a, b):
    return [a[i] + b[i] for i in range(3)]


def dot(a, b):
    return sum(a[i] * b[i] for i in range(3))


def cross(a, b):
    return [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]


def scale(a, s):
    return [x * s for x in a]


def unit(a):
    n = math.sqrt(dot(a, a))
    return scale(a, 1.0 / n)


def rotate(v, axis, angle):
    k = unit(axis)
    c, s = math.cos(angle), math.sin(angle)
    return add(add(scale(v, c), scale(cross(k, v), s)), scale(k, dot(k, v) * (1 - c)))


def at_zero(arm):
    """The thumb's joints (centre, unit axis) and every thumb path point at the CMC's zero with
    the MCP and IP straight: each joint turned from its reference angle, proximal first, carrying
    the later joints and the points on its own and later bodies."""
    bodies = {b["name"]: b for b in arm["hand"]["bodies"]}
    joints = []
    for i, name in enumerate(CHAIN):
        for j in bodies[name]["joints"]:
            joints.append([j["coordinate"], list(bodies[name]["joint_centre"]), list(j["axis"]),
                           j["reference_angle"], i])
    paths = {}
    for entry in arm["hand"]["muscles"]:
        paths[entry["muscle"]["name"]] = [[p["body"], list(p["at"])] for p in entry["muscle"]["points"]]
    for entry in arm["hand"]["tendons"]:
        paths[entry["name"]] = [[p["body"], list(p["at"])] for p in entry["points"]]
    for k in range(len(joints)):
        _, c, a, ref, body = joints[k]
        angle = -ref
        for later in joints[k + 1:]:
            later[1] = add(c, rotate(sub(later[1], c), a, angle))
            later[2] = rotate(later[2], a, angle)
        for points in paths.values():
            for p in points:
                if p[0] in CHAIN and CHAIN.index(p[0]) >= body:
                    p[1] = add(c, rotate(sub(p[1], c), a, angle))
    return {j[0]: (j[1], unit(j[2])) for j in joints}, paths


def closest(p1, u1, p2, u2):
    """The midpoint of the common perpendicular of two lines."""
    w = sub(p1, p2)
    a, b, c, d, e = dot(u1, u1), dot(u1, u2), dot(u2, u2), dot(u1, w), dot(u2, w)
    den = a * c - b * b
    s, t = (b * e - c * d) / den, (a * e - b * d) / den
    return scale(add(add(p1, scale(u1, s)), add(p2, scale(u2, t))), 0.5)


def across_rotation(points):
    """The path's segment across the CMC's axial rotation: its last point on the link before
    the rotation and the next point (on the metacarpal or beyond)."""
    for k in range(len(points) - 1):
        if points[k][0] == "thumb_cmc_abducted" and points[k + 1][0] != "thumb_cmc_abducted":
            return points[k][1], points[k + 1][1]
    raise ValueError("no segment across the axial rotation")


def nearest_on(p, u, q, f):
    """The point of the line through p along u nearest the line through q along f."""
    w = sub(p, q)
    b, d, e = dot(u, f), dot(u, w), dot(f, w)
    den = 1.0 - b * b
    return add(p, scale(u, (b * e - d) / den))


def derive(arm, shift=0.0, centre=None):
    centre = centre or CENTRE
    joints, paths = at_zero(arm)
    p_fe, u_fe = joints["thumb_cmc_flexion"]
    p_aa, u_aa = joints["thumb_cmc_abduction"]
    p_rot, e_l = joints["thumb_cmc_rotation"]
    _, u_mcp = joints["thumb_mcp_flexion"]
    e_f = unit(sub(u_mcp, scale(e_l, dot(e_l, u_mcp))))
    if dot(e_f, u_fe) < 0:
        e_f = scale(e_f, -1)
    e_a = unit(cross(e_l, e_f))
    if dot(e_a, u_aa) < 0:
        e_a = scale(e_a, -1)
    mid = closest(p_fe, u_fe, p_aa, u_aa)
    if centre == "long-axis":
        c = add(p_rot, scale(e_l, dot(sub(mid, p_rot), e_l) + shift))
    else:
        c = add(mid, scale(e_l, shift))
    out = {}
    for name, (r_f, _, r_a, _) in SMUTZ.items():
        proximal, distal = across_rotation(paths[name])
        force = unit(sub(proximal, distal))
        # The model's own lever about the axial rotation at the CMC's zero (m).
        r_l = dot(e_l, cross(sub(distal, p_rot), force))
        if OWN_LINE and name in MEASURED_LINE:
            # Hand H2j (default; H2i's variant): the line of action from the muscle's own origin on
            # the hand (the path's first point; mirakhorlo2016data's origin mapped by the hand's
            # bones) to the same point on the metacarpal, the anatomical line at the CMC's zero. The
            # laid segment's proximal point is the donor's origin seen from the donor's metacarpal,
            # which lies 51-79 deg about the long axis from it (hand-h2i.md section 3).
            force = unit(sub(paths[name][0][1], distal))
        if centre == "per-tendon":
            c = add(nearest_on(p_fe, u_fe, distal, force), scale(e_l, shift))
        # The axial part of the moment about c: the model's lever about the axial rotation's own axis
        # (through p_rot) less the offset of c from that axis (zero when c lies on it).
        r_lc = r_l - dot(e_l, cross(sub(c, p_rot), force))
        m_c = add(add(scale(e_f, r_f * 1e-3), scale(e_a, r_a * 1e-3)), scale(e_l, r_lc))
        fe = dot(u_fe, add(m_c, cross(sub(c, p_fe), force))) * 1e3
        aa = dot(u_aa, add(m_c, cross(sub(c, p_aa), force))) * 1e3
        # Without the axes' offsets (both through c), for the report.
        fe0, aa0 = dot(u_fe, m_c) * 1e3, dot(u_aa, m_c) * 1e3
        out[name] = (fe, aa, r_l * 1e3, fe0, aa0)
    geometry = {
        "FE-e_F": math.degrees(math.acos(abs(dot(u_fe, e_f)))),
        "AA-e_A": math.degrees(math.acos(abs(dot(u_aa, e_a)))),
        "FE-long": math.degrees(math.acos(abs(dot(u_fe, e_l)))),
        "AA-long": math.degrees(math.acos(abs(dot(u_aa, e_l)))),
        "c-FE mm": 1e3 * math.sqrt(dot(cross(sub(c, p_fe), u_fe), cross(sub(c, p_fe), u_fe))),
        "c-AA mm": 1e3 * math.sqrt(dot(cross(sub(c, p_aa), u_aa), cross(sub(c, p_aa), u_aa))),
        "c-long mm": 1e3 * math.sqrt(dot(cross(sub(c, p_rot), e_l), cross(sub(c, p_rot), e_l))),
        "FE-AA mm": 1e3 * math.sqrt(dot(sub(closest(p_fe, u_fe, p_aa, u_aa), nearest_on(p_fe, u_fe, p_aa, u_aa)),
                                        sub(closest(p_fe, u_fe, p_aa, u_aa), nearest_on(p_fe, u_fe, p_aa, u_aa)))) * 2,
    }
    return out, geometry


def main(argv):
    global OWN_LINE, CENTRE
    if "--laid-line" in argv:
        OWN_LINE = False
        argv = [a for a in argv if a != "--laid-line"]
    for option in ("long-axis", "per-tendon", "joint"):
        if "--" + option in argv:
            CENTRE = option
            argv = [a for a in argv if a != "--" + option]
    with open(ARM) as fh:
        arm = json.load(fh)
    levers, geometry = derive(arm)
    print(f"c: {CENTRE}")
    print("Axes at the CMC's zero (deg; mm from c): " +
          ", ".join(f"{k} {v:.1f}" for k, v in geometry.items()))
    print(f"{'muscle':36s} {'smutz F/A':>14s} {'axial':>7s} {'crisco FE/AA':>16s} {'no offsets':>14s} "
          f"{'c -5 mm':>14s} {'c +5 mm':>14s}")
    low, _ = derive(arm, -0.005)
    high, _ = derive(arm, 0.005)
    for name, (fe, aa, r_l, fe0, aa0) in levers.items():
        s = SMUTZ[name]
        print(f"{name:36s} {s[0]:+6.2f}/{s[2]:+6.2f} {r_l:+7.2f} {fe:+7.2f}/{aa:+7.2f}  "
              f"{fe0:+6.2f}/{aa0:+6.2f} {low[name][0]:+6.2f}/{low[name][1]:+6.2f} "
              f"{high[name][0]:+6.2f}/{high[name][1]:+6.2f}")
    if len(argv) > 2 and argv[1] == "--write":
        # Hand H2i: rewrite the spec's CMC flexion and abduction arms with this script's (the
        # build is then rerun until --check finds no difference: EPL's, EPB's and APL's paths
        # follow their own pulleys).
        import re
        with open(argv[2]) as fh:
            lines = fh.read().split("\n")
        name, changed = None, 0
        for k, line in enumerate(lines):
            m = re.match(r'^name = "([a-z_]+)"$', line)
            if m:
                name = m.group(1)
            if name in levers and line.startswith("arms_mm = {"):
                fe, aa = levers[name][0], levers[name][1]
                new = re.sub(r"cmc_flexion = -?[0-9.]+", f"cmc_flexion = {fe:.2f}", line)
                new = re.sub(r"cmc_abduction = -?[0-9.]+", f"cmc_abduction = {aa:.2f}", new)
                changed += new != line
                lines[k] = new
        with open(argv[2], "w") as fh:
            fh.write("\n".join(lines))
        print(f"spec written: {changed} lines changed")
        return 0
    if len(argv) > 2 and argv[1] == "--check":
        with open(argv[2], "rb") as fh:
            spec = tomllib.load(fh)
        entries = {e["name"]: e for e in spec["hand"]["intrinsics"] + spec["hand"]["tendons"]}
        bad = 0
        for name, (fe, aa, *_rest) in levers.items():
            arms = entries[name]["arms_mm"]
            for key, want in (("cmc_flexion", fe), ("cmc_abduction", aa)):
                if abs(arms[key] - want) > 0.05:
                    print(f"BAD {name} {key}: spec {arms[key]}, script {want:.2f}")
                    bad += 1
        print(f"spec check: {bad} differences")
        return 1 if bad else 0
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
