#!/usr/bin/env python3
"""R18d: the line-muscle model's wrist moment arms against wrist flexion angle, with and without the
tendon staying on its wrapping cylinder (the "bowstringing" the retinacula prevent).

Report: docs/plans/accurate-arm-baseline/reports/r18d-wrist-druj.md, section 7.

Input: models/arm/arm.json (committed; sha256 below, checked before use). Only muscles whose last
point before the hand is on the radius are used, because their path across the wrist does not
depend on forearm rotation: the radius and the hand are the only bodies involved. (Muscles that
cross from the ulna, ECU and FCU, are left out: their wrist path depends on the forearm pose of the
test, which this script does not rebuild.)

Geometry, as the model defines it (crates/biomech/src/wrap.rs, `around_circle`): each wrist-crossing
muscle has a cylinder fixed to the radius, through the hand's joint centre, along the wrist flexion
axis, with a fixed wrapping sense. With a fixed sense the path winds onto the cylinder only when the
straight line would pass it on that side; otherwise the path is straight. The hand turns about the
flexion axis through the joint centre (positive = flexion; the coordinate's range is -79 deg to
+87 deg). Deviation is held at zero. The length across the cylinder is the planar length
(tangent + arc + tangent) combined with the axial rise as sqrt(Lp^2 + h^2), the geodesic on the
unrolled surface. Moment arm = -dL/dq by central difference (positive = flexor), in mm.

The "held" variant keeps each tendon on its cylinder on both sides (moment arm = cylinder radius
projected through the same formula), standing for a retinaculum that stops the tendon lifting off.

    python3 -I tools/research/r18d/r18d_wrist_moment_arms.py

Prints each computed value beside the report's printed one and exits 1 on any mismatch.
"""
import hashlib
import json
import math
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "r14"))
import arith  # noqa: E402

check, note = arith.check, arith.note
ROOT = os.path.normpath(os.path.join(HERE, "..", "..", ".."))
ARM = os.path.join(ROOT, "models", "arm", "arm.json")
ARM_SHA = "ed1c0f78b694fa52966937dc4eec25a4eb245e8ea39b0fe966991760e128fef5"

raw = open(ARM, "rb").read()
sha = hashlib.sha256(raw).hexdigest()
if sha != ARM_SHA:
    print(f"models/arm/arm.json sha256 {sha} differs from {ARM_SHA}: the model has changed; rerun and update")
    sys.exit(1)
model = json.loads(raw)
bodies = {b["name"]: b for b in model["bodies"]}
hand = bodies["hand"]
C = hand["joint_centre"]
flex = [j for j in hand["joints"] if j["coordinate"] == "wrist_flexion"][0]


def sub(a, b):
    return [x - y for x, y in zip(a, b)]


def add(a, b):
    return [x + y for x, y in zip(a, b)]


def dot(a, b):
    return sum(x * y for x, y in zip(a, b))


def cross(a, b):
    return [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]


def scale(s, a):
    return [s * x for x in a]


A = scale(1.0 / math.sqrt(dot(flex["axis"], flex["axis"])), flex["axis"])
e1 = sub([1.0, 0.0, 0.0], scale(A[0], A))
e1 = scale(1.0 / math.sqrt(dot(e1, e1)), e1)
e2 = cross(A, e1)


def rotate(v, q):
    """Rodrigues rotation of v about A by q."""
    return add(add(scale(math.cos(q), v), scale(math.sin(q), cross(A, v))), scale(dot(A, v) * (1.0 - math.cos(q)), A))


def planar(p):
    r = sub(p, C)
    return dot(r, e1), dot(r, e2), dot(r, A)


def length(P, S, cyl, held):
    px, py, pz = planar(P)
    sx, sy, sz = planar(S)
    h = sz - pz
    straight = math.hypot(sx - px, sy - py)
    r, sense, least = cyl
    dp, ds = math.hypot(px, py), math.hypot(sx, sy)
    if dp <= r or ds <= r:
        raise ValueError("a path point lies inside the cylinder")
    phi = (math.atan2(sy, sx) - math.atan2(py, px)) % (2.0 * math.pi)
    direction = 1.0 if sense == "positive" else -1.0
    travel = phi if direction > 0 else (2.0 * math.pi - phi) % (2.0 * math.pi)
    travel = least + ((travel - least) % (2.0 * math.pi))
    if held and travel > math.pi:
        travel -= 2.0 * math.pi  # unwound side: the retinaculum keeps the tendon on the surface
    arc = travel - math.acos(r / dp) - math.acos(r / ds)
    if arc <= 0.0 and not held:
        return math.hypot(straight, h), False
    lp = math.sqrt(dp * dp - r * r) + math.sqrt(ds * ds - r * r) + r * arc
    return math.hypot(lp, h), True


def moment_arms(name, held=False):
    m = [x for x in model["muscles"] if x["name"] == name][0]
    pts = m["points"]
    i = [k for k, p in enumerate(pts) if p["body"] == "hand"][0]
    assert pts[i - 1]["body"] == "radius", name
    P, S0 = pts[i - 1]["at"], pts[i]["at"]
    c = [w for w in m["wraps"] if w["body"] == "radius"][0]["surface"]["cylinder"]
    assert max(abs(a - b) for a, b in zip(c["point"], C)) < 1e-9, "cylinder not at the joint centre"
    cyl = (c["radius"], c["sense"], c.get("least_turn", 0.0))

    def L(q):
        return length(P, add(C, rotate(sub(S0, C), q)), cyl, held)[0]

    def arm(deg):
        q, dq = math.radians(deg), 1e-6
        return -(L(q + dq) - L(q - dq)) / (2.0 * dq) * 1000.0

    return arm, c["radius"] * 1000.0


note("Moment arm about wrist flexion (mm; + flexor, - extensor), as the model is built (straight off the cylinder)")
rows = {}
for name in ("extensor_carpi_radialis_brevis", "extensor_carpi_radialis_longus", "extensor_digitorum",
             "flexor_carpi_radialis", "palmaris_longus", "flexor_digitorum_superficialis",
             "flexor_digitorum_profundus"):
    arm, radius = moment_arms(name)
    rows[name] = arm
    note(f"  {name}: cylinder {radius:.1f} mm | " + " ".join(f"{d:+d}:{arm(d):.1f}" for d in range(-70, 71, 10)))

ecrb, ecrl, ed = rows["extensor_carpi_radialis_brevis"], rows["extensor_carpi_radialis_longus"], rows["extensor_digitorum"]
fcr = rows["flexor_carpi_radialis"]
check("ECRB moment arm, wrist straight (mm)", -ecrb(0), "11.0")
check("ECRB moment arm at 45 deg extension (mm)", -ecrb(-45), "16.1")
check("ECRB at 45 deg extension / straight", ecrb(-45) / ecrb(0), "1.46")
check("ECRL moment arm, wrist straight (mm)", -ecrl(0), "9.8")
check("ECRL moment arm at 45 deg extension (mm)", -ecrl(-45), "15.3")
check("ECRL at 45 deg extension / straight", ecrl(-45) / ecrl(0), "1.57")
check("extensor digitorum, straight (mm)", -ed(0), "12.1")
check("extensor digitorum at 45 deg extension (mm)", -ed(-45), "20.8")
check("FCR moment arm, wrist straight (mm)", fcr(0), "13.0")
check("FCR moment arm at 40 deg flexion (mm)", fcr(40), "17.7")
check("FCR at 40 deg flexion / straight", fcr(40) / fcr(0), "1.36")

note("If the radial wrist extensors kept their straight-wrist moment arms (retinaculum held), the extension")
note("moment at 45 deg would scale by straight/45-deg ratio (derived; same forces, other extensors alike).")
lo, hi = ecrl(0) / ecrl(-45), ecrb(0) / ecrb(-45)
check("ratio range, ECRL", lo, "0.64")
check("ratio range, ECRB", hi, "0.69")
# 11.5 N m at 45 deg of extension is the model's peak as printed by the test's comment
# (crates/biomech_arm/tests/atlas_forearm.rs, wrist_strength_compared_with_measurements).
check("derived extension moment at 45 deg, low (N m)", 11.5 * lo, "7.3")
check("derived extension moment at 45 deg, high (N m)", 11.5 * hi, "7.9")
# delp1996 (measurements CSV): peak extension 7.1 N m, SD 2.1.
check("  low, in SD from delp1996's 7.1 (SD 2.1)", (11.5 * lo - 7.1) / 2.1, "0.1")
check("  high, in SD", (11.5 * hi - 7.1) / 2.1, "0.4")

note("Held on the cylinder in extension too (a retinaculum), the moment arm stays at the cylinder's value:")
arm_h, _ = moment_arms("extensor_carpi_radialis_brevis", held=True)
check("ECRB held, at 45 deg extension (mm)", -arm_h(-45), "9.8")

# ---------------------------------------------------------------- the OpenSim wrist model, for comparison
# gonzalez1997's OpenSim wrist model (two flexion axes coupled 1:1 and tendons led by via points on the
# distal carpal row), swept by the R2 oracle pipeline (reports/r2-opensim-oracle.md; tools/oracles).
# Git-ignored output, licence of the model unclear (R2), so only numbers are reported.
import csv  # noqa: E402

ORACLE = os.path.join(ROOT, "reference", "_staging", "opensim", "wrist-gonzalez1997", "a_geometry_wrist_flexion_sweep.csv")
ORACLE_SHA = "f94b4e169a68f66faf97724902f91138eb0471598adcbbcec6b0171b2ca4fe4d"
if not os.path.exists(ORACLE):
    print(f"missing {ORACLE}: regenerate it with the R2 oracle pipeline (tools/oracles/README.md)")
    sys.exit(1)
osha = hashlib.sha256(open(ORACLE, "rb").read()).hexdigest()
if osha != ORACLE_SHA:
    print(f"oracle sweep sha256 {osha} differs from {ORACLE_SHA}")
    sys.exit(1)
sweep = [r for r in csv.DictReader(open(ORACLE)) if float(r["deviation_deg"]) == 0.0]


def oracle(muscle, angle):
    return [1000.0 * float(r["moment_arm_flexion_m"]) for r in sweep
            if r["muscle"] == muscle and float(r["flexion_deg"]) == angle][0]


check("Gonzalez model ECRB, straight (mm)", -oracle("ECRB", 0.0), "16.3")
check("Gonzalez model ECRB at 45 deg extension / straight", oracle("ECRB", -45.0) / oracle("ECRB", 0.0), "1.02")
check("Gonzalez model ECRL at 45 deg extension / straight", oracle("ECRL", -45.0) / oracle("ECRL", 0.0), "1.10")
check("Gonzalez model FCR at 40 deg flexion / straight", oracle("FCR", 40.0) / oracle("FCR", 0.0), "1.03")
arith.summary()
