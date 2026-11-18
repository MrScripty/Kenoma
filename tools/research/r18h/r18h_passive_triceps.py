"""R18h question 1: the relaxed (passive) extension moment of the model's triceps and anconeus.

A standard-library re-implementation of the line-muscle model for the four elbow extensors of
`models/arm/arm.json`, on the arm definition's elbow hinge (axis and reference angle 0.2077 rad
of the ulna body), with:
- the muscle path from origin to insertion round the stated cylinder (`wrap.rs`, `around_cylinder`
  with `least_turn`, no ends) or, for the long head, round the humeral-head sphere and then the
  elbow cylinder (alternating sweeps, as `wrap_sequence`);
- rigid tendons (as the real-elbow lab uses, P20), the constant-thickness pennation of the
  De Groote 2016 model, and the passive curve of `crates/biomech/src/muscle/curves.rs`
  (shape 4, zero at 0.2, strain 0.6 at peak force);
- the shoulder at the definition's reference pose.

It is not the real-elbow lab (which has five loose freedoms and its own fitted axis), so it is
checked against P20's one printed value: the medial head's 33.5 N at 139 degrees.
Run: python3 -I tools/research/r18h/r18h_passive_triceps.py
"""
import math
import os
import sys

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "r14"))
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from arith import check, note, summary  # noqa: E402
from r18h_lib import add, cross, dot, load, mul, norm, rot, sub, unit  # noqa: E402

TAU = 2 * math.pi
ARM = load("models/arm/arm.json")
ULNA = [b for b in ARM["bodies"] if b["name"] == "ulna"][0]
HINGE_C = ULNA["joint_centre"]
HINGE_AX = unit(ULNA["joints"][0]["axis"])
REF = ULNA["joints"][0]["reference_angle"]
MUSCLES = {m["name"]: m for m in ARM["muscles"]}


def cylinder_length(p, s, w):
    pt, ax, r, lt = w["point"], unit(w["axis"]), w["radius"], w.get("least_turn", 0.0)
    a, b = sub(p, pt), sub(s, pt)
    zp, zs = dot(a, ax), dot(b, ax)
    af, bf = sub(a, mul(zp, ax)), sub(b, mul(zs, ax))
    dp, ds = norm(af), norm(bf)
    e1 = mul(1 / dp, af)
    e2 = cross(ax, e1)
    phi = math.atan2(dot(bf, e2), dot(bf, e1))
    direction = 1.0 if w["sense"] == "positive" else -1.0
    counter = phi % TAU
    travel = counter if direction > 0 else (TAU - counter) % TAU
    travel = lt + ((travel - lt) % TAU)
    arc = travel - math.acos(r / dp) - math.acos(r / ds)
    if arc <= 0:
        return None, None
    flat = math.sqrt(dp * dp - r * r) + r * arc + math.sqrt(ds * ds - r * r)
    entry_angle = math.acos(r / dp)
    entry = add(pt, add(mul(r, add(mul(math.cos(entry_angle), e1),
                                   mul(direction * math.sin(entry_angle), e2))), mul(zp, ax)))
    return math.sqrt(flat * flat + (zs - zp) ** 2), entry


def sphere_path(p, s, w):
    c, r = w["centre"], w["radius"]
    a, b = sub(p, c), sub(s, c)
    dp, ds = norm(a), norm(b)
    e1 = mul(1 / dp, a)
    across = sub(b, mul(dot(b, e1), e1))
    e2 = unit(across)
    phi = math.atan2(dot(b, e2), dot(b, e1))
    ap, as_ = math.acos(r / dp), math.acos(r / ds)
    arc = (phi % TAU) - ap - as_
    if arc <= 0:
        return None
    exit_point = add(c, mul(r, add(mul(math.cos(ap + arc), e1), mul(math.sin(ap + arc), e2))))
    return math.sqrt(dp * dp - r * r) + r * arc, exit_point


def length(m, theta):
    pts = [p["at"] if p["body"] != "ulna" else rot(p["at"], HINGE_C, HINGE_AX, theta - REF)
           for p in m["points"]]
    p, s = pts[0], pts[-1]
    ws = m["wraps"]
    if len(ws) == 1:
        L, _ = cylinder_length(p, s, ws[0]["surface"]["cylinder"])
        return L if L is not None else norm(sub(s, p))
    sph, cyl = ws[0]["surface"]["sphere"], ws[1]["surface"]["cylinder"]
    target = s
    total = None
    for _ in range(80):
        sp = sphere_path(p, target, sph)
        start = sp[1] if sp else p
        first = sp[0] if sp else 0.0
        Lc, entry = cylinder_length(start, s, cyl)
        target = entry if Lc is not None else s
        total = first + (Lc if Lc is not None else norm(sub(s, start)))
    return total


def passive_curve(l, strain=0.6, shape=4.0, zero=0.2):
    rate = shape / strain
    off = math.exp(rate * (zero - 1))
    return (math.exp(rate * (l - 1)) - off) / (math.exp(shape) - off)


def state(m, theta):
    L = length(m, theta)
    lo, a0, ts = m["optimal_fibre_length"], m["pennation"], m["tendon_slack_length"]
    x = L - ts
    lf = math.hypot(x, lo * math.sin(a0))
    force = m["peak_force"] * passive_curve(lf / lo) * x / lf
    arm = (length(m, theta + 1e-5) - length(m, theta - 1e-5)) / 2e-5
    return lf / lo, force, arm


NAMES = ["triceps_long", "triceps_lateral", "triceps_medial", "anconeus"]
printed = {
    # angle: (medial force N, medial norm length, lateral force N, total moment N m)
    90: (9.2, 1.042, 21.7, 0.84),
    110: (15.0, 1.116, 37.5, 1.38),
    139: (30.6, 1.222, 82.9, 2.86),
}
for ang, (fm, lm, fl, mt) in printed.items():
    th = math.radians(ang)
    total = 0.0
    res = {}
    for n in NAMES:
        ln, f, r = state(MUSCLES[n], th)
        res[n] = (ln, f, r)
        total += f * r
    check(f"{ang} deg: medial head passive force (N)", res["triceps_medial"][1], f"{fm}")
    check(f"{ang} deg: medial head normalised fibre length", res["triceps_medial"][0], f"{lm}")
    check(f"{ang} deg: lateral head passive force (N)", res["triceps_lateral"][1], f"{fl}")
    check(f"{ang} deg: extensors' passive moment (N m)", total, f"{mt}")
    for n in NAMES:
        ln, f, r = res[n]
        note(f"{ang} deg {n}: l/lo {ln:.3f}, F {f:.1f} N, moment arm {1000 * r:.1f} mm, moment {f * r:.2f} N m")

ln, f, r = state(MUSCLES["triceps_medial"], math.radians(139))
check("139 deg: medial head moment (N m)", f * r, "0.55")
check("139 deg: medial head moment arm (mm)", 1000 * r, "18.1")
tot = sum(state(MUSCLES[n], math.radians(139))[1] * state(MUSCLES[n], math.radians(139))[2] for n in NAMES)
check("139 deg: medial head share of the extensors' passive moment (%)", 100 * f * r / tot, "19")
lat = state(MUSCLES["triceps_lateral"], math.radians(139))
check("139 deg: lateral head share (%)", 100 * lat[1] * lat[2] / tot, "62")
check("ratio to P20's lab value 33.5 N (this hinge / lab)", f / 33.5, "0.91")
# The pre-P17 medial head (variant medial-114: 114 mm, 285.8 N, tendon slack 3.8 mm; P20).
old = dict(MUSCLES["triceps_medial"], optimal_fibre_length=0.114, peak_force=285.8,
           tendon_slack_length=0.0038)
lo_, fo_, ro_ = state(old, math.radians(139))
check("139 deg: medial-114 passive force (N; P20's lab 14.9)", fo_, "10.2")
check("139 deg: medial-114 moment (N m)", fo_ * ro_, "0.18")
summary()
