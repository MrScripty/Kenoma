#!/usr/bin/env python3
"""R19d section 1: what the weight-curl lab's default move needs, against measured strength.

Report: docs/plans/accurate-arm-baseline/reports/r19d-curl-capacity-twitch.md.

Inputs:
- models/arm/arm.json (committed builder output; sha256 checked below): the elbow axis and centre,
  the masses, centres and inertias of the ulna, radius and hand bodies, the grip landmark, the
  elbow's reference angle.
- The lab's move (crates/biomech_labs/src/labs/arm/weight_curl.rs): minimum jerk from 20 to 110
  degrees in 1.0 s, elbow damping 0.2 N m s/rad, every other joint held at the atlas pose, the
  weight a point mass at the grip landmark.
- freylaw2012 Tables 4 (elbow flexion, men; 30 men, 24.2 y, 1.801 m, 81.5 kg; Biodex, gravity
  torque subtracted), read in full from the PMC author manuscript (BioC, PMC7050840). Numbers only.
- The model's elbow flexion strength scaled to freylaw2012's men (models/arm/build-report.md,
  "Elbow strength"): 29.6, 46.8, 66.3, 68.2, 59.1 N m at 15, 40, 65, 90, 110 degrees.
- The model's scaling rule (book/src/muscle/whole-arm-1d.md): torque x (81.5/65) x (1.801/1.72).

    python3 -I tools/research/r19d/r19d_curl.py

Prints each computed value beside the report's printed one and exits 1 on any mismatch.
"""
import hashlib
import json
import math
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(HERE, "..", "r14"))
import arith  # noqa: E402

check, note = arith.check, arith.note

ARM_JSON = os.path.join(ROOT, "models", "arm", "arm.json")
ARM_SHA256 = "a6ab6d25c5f2a30884188a43c3bd10a9b454176515fd7051fcf4681f321d95cd"

# ------------------------------------------------------------------ vectors
def sub(a, b):
    return [a[i] - b[i] for i in range(3)]


def add(a, b):
    return [a[i] + b[i] for i in range(3)]


def scale(a, s):
    return [x * s for x in a]


def dot(a, b):
    return sum(a[i] * b[i] for i in range(3))


def cross(a, b):
    return [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]


def unit(a):
    n = math.sqrt(dot(a, a))
    return [x / n for x in a]


def rotate(v, axis, angle):
    """Rodrigues rotation of v about the unit axis by angle (right hand)."""
    c, s = math.cos(angle), math.sin(angle)
    return add(add(scale(v, c), scale(cross(axis, v), s)), scale(axis, dot(axis, v) * (1 - c)))


# ------------------------------------------------------------------ the arm
def load_arm():
    raw = open(ARM_JSON, "rb").read()
    digest = hashlib.sha256(raw).hexdigest()
    if ARM_SHA256 != "SHA_PLACEHOLDER" and digest != ARM_SHA256:
        note(f"WARNING: models/arm/arm.json sha256 {digest} differs from the one this script was "
             f"written against ({ARM_SHA256}); the arm has been rebuilt, numbers may move")
    return json.loads(raw), digest


ARM, DIGEST = load_arm()
BODIES = {b["name"]: b for b in ARM["bodies"]}
ULNA = BODIES["ulna"]
ELBOW_C = ULNA["joint_centre"]
ELBOW_AXIS = unit(ULNA["joints"][0]["axis"])
Q_REF = ULNA["joints"][0]["reference_angle"]
GRIP = next(m["at"] for m in ARM["landmarks"] if m["name"] == "grip")
GRAV = ARM["gravity"]
DISTAL = [BODIES[n] for n in ("ulna", "radius", "hand")]


def axis_inertia(mass_kg):
    """Moment of inertia of ulna + radius + hand + point mass at the grip about the elbow axis
    (kg m^2). It does not change as the elbow turns."""
    total = 0.0
    for b in DISTAL:
        i_c = b["inertia"]
        n = ELBOW_AXIS
        about_centre = sum(n[r] * i_c[r][c] * n[c] for r in range(3) for c in range(3))
        d = sub(b["centre_of_mass"], ELBOW_C)
        d_perp = sub(d, scale(n, dot(d, n)))
        total += about_centre + b["mass"] * dot(d_perp, d_perp)
    g = sub(GRIP, ELBOW_C)
    g_perp = sub(g, scale(ELBOW_AXIS, dot(g, ELBOW_AXIS)))
    return total + mass_kg * dot(g_perp, g_perp)


def gravity_resisting(q, mass_kg, sign):
    """Gravity's moment about the elbow axis that resists flexion at elbow angle q (rad), N m.
    The distal bodies turn by sign*(q - q_ref) about the axis through the elbow centre."""
    total = 0.0
    points = [(b["centre_of_mass"], b["mass"]) for b in DISTAL] + [(GRIP, mass_kg)]
    for at, m in points:
        r = rotate(sub(at, ELBOW_C), ELBOW_AXIS, sign * (q - Q_REF))
        total += dot(cross(r, scale(GRAV, m)), ELBOW_AXIS)
    return -sign * total


def flexion_sign():
    """+1 if a positive turn about the stored axis is flexion: flexion from the hanging pose must
    lift the hand (the grip rises as the angle grows from the reference)."""
    for sign in (1.0, -1.0):
        r0 = rotate(sub(GRIP, ELBOW_C), ELBOW_AXIS, 0.0)
        r1 = rotate(sub(GRIP, ELBOW_C), ELBOW_AXIS, sign * math.radians(30))
        if r1[1] > r0[1]:
            return sign
    raise RuntimeError("no flexion direction")


SIGN = flexion_sign()


# ------------------------------------------------------------------ the move
def minimum_jerk(t, q0, q1, T):
    tau = min(max(t / T, 0.0), 1.0)
    d = q1 - q0
    s = 10 * tau ** 3 - 15 * tau ** 4 + 6 * tau ** 5
    sd = (30 * tau ** 2 - 60 * tau ** 3 + 30 * tau ** 4) / T
    sdd = (60 * tau - 180 * tau ** 2 + 120 * tau ** 3) / T ** 2
    return q0 + d * s, d * sd, d * sdd


Q0, Q1, T_MOVE, DAMPING = math.radians(20), math.radians(110), 1.0, 0.2


def required(t, mass_kg):
    """Flexion torque the elbow muscles must supply on the target path (N m): inertia, gravity,
    joint damping. Passive muscle forces are left out (they are inside the model's own capacity)."""
    q, qd, qdd = minimum_jerk(t, Q0, Q1, T_MOVE)
    return axis_inertia(mass_kg) * qdd + gravity_resisting(q, mass_kg, SIGN) + DAMPING * qd, q, qd, qdd


# ------------------------------------------------------------------ measured strength
# freylaw2012 Table 4, men: flexion peak torque (N m) by elbow angle (deg) and velocity (deg/s).
FL_ANGLES = [15, 40, 65, 90, 110]
FL = {0: [56.4, 62.9, 63.0, 60.3, 56.4],
      60: [41.2, 43.9, 44.7, 42.3, 35.7],
      120: [36.1, 38.0, 38.7, 36.8, 27.9],
      180: [32.1, 33.9, 33.1, 29.2, 18.7]}
FL_SD = {0: [13.5, 14.8, 12.9, 12.6, 14.0], 60: [11.0, 10.4, 10.0, 9.5, 7.9],
         120: [9.5, 8.8, 8.3, 7.5, 6.4], 180: [9.5, 8.1, 8.7, 8.8, 8.1]}
FL_VEL = [0, 60, 120, 180]
SCALE = (81.5 / 65.0) * (1.801 / 1.72)  # the model's own size rule, torque


def interp(xs, ys, x):
    x = min(max(x, xs[0]), xs[-1])
    for i in range(len(xs) - 1):
        if xs[i] <= x <= xs[i + 1]:
            f = (x - xs[i]) / (xs[i + 1] - xs[i])
            return ys[i] + f * (ys[i + 1] - ys[i])
    return ys[-1]


def measured(angle_deg, vel_deg_s, table=FL):
    """Bilinear in angle and velocity over freylaw2012's men."""
    at_v = [interp(FL_ANGLES, table[v], angle_deg) for v in FL_VEL]
    return interp(FL_VEL, at_v, vel_deg_s)


# The model, scaled to freylaw2012's men (build-report.md), isometric.
MODEL_ISO_SCALED = [29.6, 46.8, 66.3, 68.2, 59.1]


def sweep(mass_kg, steps=2000):
    worst = (-1e9, 0, 0, 0, 0)
    for k in range(1, steps):
        t = T_MOVE * k / steps
        tau, q, qd, qdd = required(t, mass_kg)
        if tau > worst[0]:
            worst = (tau, t, math.degrees(q), math.degrees(qd), qdd)
    return worst


def margin_against_measured(mass_kg, size=SCALE, steps=2000):
    """Smallest (capacity - need) over the move, capacity from freylaw2012 scaled by 1/size."""
    least = (1e9, 0, 0, 0)
    for k in range(1, steps):
        t = T_MOVE * k / steps
        tau, q, qd, _ = required(t, mass_kg)
        cap = measured(math.degrees(q), math.degrees(qd)) / size
        if cap - tau < least[0]:
            least = (cap - tau, t, math.degrees(q), math.degrees(qd))
    return least


def heaviest(size=SCALE):
    lo, hi = 0.0, 60.0
    for _ in range(60):
        mid = 0.5 * (lo + hi)
        if margin_against_measured(mid, size, 800)[0] >= 0:
            lo = mid
        else:
            hi = mid
    return lo


if __name__ == "__main__":
    note(f"models/arm/arm.json sha256 {DIGEST}")
    note(f"flexion is a {'positive' if SIGN > 0 else 'negative'} turn about the stored axis")
    note("1. the arm's quantities about the elbow axis")
    check("distal bodies' mass, ulna + radius + hand (kg)", sum(b["mass"] for b in DISTAL), "1.449")
    check("their inertia about the elbow axis (kg m^2)", axis_inertia(0.0), "0.0565")
    g = sub(GRIP, ELBOW_C)
    gp = sub(g, scale(ELBOW_AXIS, dot(g, ELBOW_AXIS)))
    check("grip's distance from the elbow axis (m)", math.sqrt(dot(gp, gp)), "0.291")
    check("inertia with 9 kg at the grip (kg m^2)", axis_inertia(9.0), "0.821")
    check("reference elbow angle (deg)", math.degrees(Q_REF), "11.9")
    g0 = gravity_resisting(math.radians(90), 0.0, SIGN)
    g1 = gravity_resisting(math.radians(90), 1.0, SIGN) - g0
    check("forearm and hand's own gravity moment at 90 deg (N m)", g0, "2.28")
    check("each kg at the grip at 90 deg (N m/kg)", g1, "2.78")

    note("2. the default move: minimum jerk 20 -> 110 deg in 1 s")
    _, qd_peak, _ = minimum_jerk(0.5, Q0, Q1, T_MOVE)
    check("peak speed (deg/s)", math.degrees(qd_peak), "168.8")
    q21, qd21, qdd21 = minimum_jerk(0.2113, Q0, Q1, T_MOVE)
    check("peak acceleration (rad/s^2), at t = 0.211 s", qdd21, "9.07")
    check("angle at peak acceleration (deg)", math.degrees(q21), "26.0")
    note("   the torque needed, 9 kg, through the move: t, angle, speed, need, inertia, gravity,")
    note("   freylaw2012 men's capacity in that state scaled to the atlas man (all N m)")
    rows = {}
    for t in [0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8, 0.9]:
        tau, q, qd, qdd = required(t, 9.0)
        cap = measured(math.degrees(q), math.degrees(qd)) / SCALE
        rows[t] = (tau, cap)
        note(f"   {t:.1f} s  {math.degrees(q):5.1f} deg  {math.degrees(qd):5.1f} deg/s  need {tau:5.2f}"
             f"  inertia {axis_inertia(9.0) * qdd:5.2f}  gravity {gravity_resisting(q, 9.0, SIGN):5.2f}"
             f"  measured {cap:5.2f}")
    for t, need, cap in [(0.2, "21.9", "31.6"), (0.5, "26.5", "26.0")]:
        check(f"9 kg at {t} s: need (N m)", rows[t][0], need)
        check(f"9 kg at {t} s: measured capacity, atlas size (N m)", rows[t][1], cap)
    for m, p_tau, p_t, p_q, p_qd in [(8.7, "26.1", "0.45", "56", "165"),
                                     (9.0, "26.9", "0.45", "56", "165")]:
        tau, t, q, qd, _ = sweep(m)
        check(f"{m} kg: largest torque needed (N m)", tau, p_tau)
        check(f"{m} kg: at time (s)", t, p_t)
        check(f"{m} kg: at elbow angle (deg)", q, p_q)
        check(f"{m} kg: at speed (deg/s)", qd, p_qd)
    tau9, q9, qd9, qdd9 = required(0.20, 9.0)
    check("9 kg at 0.20 s (where the lab stops): torque needed (N m)", tau9, "21.9")
    check("  of which inertia (N m)", axis_inertia(9.0) * qdd9, "7.4")
    check("  of which gravity (N m)", gravity_resisting(q9, 9.0, SIGN), "14.3")
    check("  elbow angle (deg)", math.degrees(q9), "25.2")
    check("  speed (deg/s)", math.degrees(qd9), "69")
    model_cap = tau9 - 0.2  # the lab: 0.2 N m short at 0.20 s
    check("the model's capacity there, need less the 0.2 N m shortfall (N m)", model_cap, "21.7")
    tau87, *_ = required(0.20, 8.7)
    check("8.7 kg at 0.20 s: torque needed (N m)", tau87, "21.3")
    per_kg = (tau9 - tau87) / 0.3
    check("each kg adds at 0.20 s (N m/kg)", per_kg, "2.24")
    check("heaviest the model's near-start capacity allows (kg)", 8.7 + (model_cap - tau87) / per_kg, "8.9")

    note("3. measured strength in that state (freylaw2012 men, bilinear)")
    m_state = measured(math.degrees(q9), math.degrees(qd9))
    check("freylaw2012 men at 25.2 deg and 69 deg/s (N m)", m_state, "41.5")
    check("  scaled to the atlas man's size (/1.313) (N m)", m_state / SCALE, "31.6")
    check("the model's capacity there over the measured, atlas size", model_cap / (m_state / SCALE), "0.69")
    tau_mid, t_mid, q_mid, qd_mid, _ = sweep(8.7)
    cap_mid = measured(q_mid, qd_mid) / SCALE
    check("mid-move (56 deg, 165 deg/s): measured capacity, atlas size (N m)", cap_mid, "26.4")
    check("  the model held at least 26.1 there at 8.7 kg: model over measured, at least", tau_mid / cap_mid, "0.99")

    note("4. isometric strength, model against measured (both at freylaw2012's size)")
    for i, a in enumerate(FL_ANGLES):
        check(f"model / measured at {a} deg", MODEL_ISO_SCALED[i] / FL[0][i],
              ["0.52", "0.74", "1.05", "1.13", "1.05"][i])
    check("men at 15 deg over 90 deg", FL[0][0] / FL[0][3], "0.94")
    check("model at 15 deg over 90 deg", MODEL_ISO_SCALED[0] / MODEL_ISO_SCALED[3], "0.43")
    check("model at 15 deg, SD below the men", (FL[0][0] - MODEL_ISO_SCALED[0]) / FL_SD[0][0], "1.99")
    check("model iso at 15 deg, atlas size (N m)", MODEL_ISO_SCALED[0] / SCALE, "22.5")
    check("model iso at 40 deg, atlas size (N m)", MODEL_ISO_SCALED[1] / SCALE, "35.6")
    iso25 = interp(FL_ANGLES, MODEL_ISO_SCALED, 25.2) / SCALE
    check("model iso at 25.2 deg, atlas size (interpolated) (N m)", iso25, "27.9")
    check("the model's dynamic share at 69 deg/s (21.7 over that)", model_cap / iso25, "0.78")
    check("men's share at 69 deg/s over isometric at 25.2 deg", measured(25.2, 69) / measured(25.2, 0), "0.70")
    check("men's 60 deg/s over isometric at 15 deg", FL[60][0] / FL[0][0], "0.73")

    note("5. the operating length: best band 1.09-1.15 against 1.23 (build-report.md)")
    gain_scaled = (1.98 - 1.92) * FL_SD[0][0]
    check("gain at 15 deg moving to the best band, freylaw2012 size (N m)", gain_scaled, "0.81")
    check("  atlas size (N m)", gain_scaled / SCALE, "0.62")
    check("  as a share of the gap to the men at 15 deg", gain_scaled / (FL[0][0] - MODEL_ISO_SCALED[0]), "0.030")
    check("  kg it could add near the start, if wholly kept in motion", gain_scaled / SCALE / per_kg, "0.28")

    note("6. the heaviest weight a man could move this way (freylaw2012 surface)")
    h = heaviest()
    check("heaviest, mean man scaled to the atlas (kg)", h, "8.8")
    m = margin_against_measured(h)
    check("  where it binds: elbow angle (deg)", m[2], "61")
    check("  where it binds: speed (deg/s)", m[3], "168")
    check("heaviest, freylaw2012's men unscaled (kg)", heaviest(1.0), "11.8")
    weak = {v: [FL[v][i] - FL_SD[v][i] for i in range(5)] for v in FL_VEL}
    strong = {v: [FL[v][i] + FL_SD[v][i] for i in range(5)] for v in FL_VEL}

    def heaviest_table(table):
        lo, hi = 0.0, 60.0
        for _ in range(50):
            mid = 0.5 * (lo + hi)
            ok = all(measured(math.degrees(required(k / 800, mid)[1]),
                              math.degrees(required(k / 800, mid)[2]), table) / SCALE
                     >= required(k / 800, mid)[0] for k in range(1, 800))
            lo, hi = (mid, hi) if ok else (lo, mid)
        return lo
    check("heaviest, every cell 1 SD below the men, atlas size (kg)", heaviest_table(weak), "6.3")
    check("heaviest, every cell 1 SD above the men, atlas size (kg)", heaviest_table(strong), "11.2")

    note("7. a slow lift: the largest weight held at 90 deg, isometric (an upper bound on a 1RM)")
    iso90 = FL[0][3] / SCALE
    check("weight held at 90 deg by the mean man, atlas size (kg)", (iso90 - g0) / g1, "15.7")
    check("nuzzo2023 men's dumbbell 1RM 22.6 kg at 83.8 kg body mass, to 65 kg (kg)", 22.6 * 65 / 83.8, "17.5")
    check("parpa2025 men's dumbbell 1RM 22.73 kg at 86.91 kg, to 65 kg (kg)", 22.73 * 65 / 86.91, "17.0")
    arith.summary()
