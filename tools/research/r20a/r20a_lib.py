"""Shared re-implementation of the line-muscle path for the R20a scripts (standard library only).

Reads the committed builder output `models/arm/arm.json` (sha256 checked) and evaluates, for any
joint coordinates, each muscle's path length and its moment arm about a coordinate as minus the
derivative of the length (central difference), as `crates/biomech/src/path.rs` does through the
unit-tension forces. Re-implemented here:

- the kinematic chain of `crates/biomech_arm/src/lib.rs`: each body turns about its joint axes
  (given in the parent's frame, which is parallel to the world in the reference pose) by the
  coordinate less its reference angle; points and wrapping surfaces are written in the reference
  pose (world frame);
- the obstacles of `crates/biomech/src/wrap.rs`: sphere, cylinder / spool with `sense`,
  `least_turn`, `ends` (finite length) and `held`; several obstacles on one span by the
  alternating sweeps of `wrap_sequence`.

Nothing here is new physics: it is the model's own rule, written again so a reader can rerun it
and move a via point or a wrap radius without a cargo build.
"""
import hashlib
import json
import math
import os

ROOT = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", ".."))
ARM_SHA256 = "a6ab6d25c5f2a30884188a43c3bd10a9b454176515fd7051fcf4681f321d95cd"
TAU = 2 * math.pi


def load_arm():
    path = os.path.join(ROOT, "models", "arm", "arm.json")
    with open(path, "rb") as fh:
        raw = fh.read()
    digest = hashlib.sha256(raw).hexdigest()
    if digest != ARM_SHA256:
        raise SystemExit(f"models/arm/arm.json sha256 {digest} is not the one this round read "
                         f"({ARM_SHA256}); rerun the comparison with care")
    return json.loads(raw)


# ------------------------------------------------------------------ vectors and rotations
def sub(u, v):
    return [u[0] - v[0], u[1] - v[1], u[2] - v[2]]


def add(u, v):
    return [u[0] + v[0], u[1] + v[1], u[2] + v[2]]


def mul(s, u):
    return [s * u[0], s * u[1], s * u[2]]


def dot(u, v):
    return u[0] * v[0] + u[1] * v[1] + u[2] * v[2]


def cross(u, v):
    return [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]]


def norm(u):
    return math.sqrt(dot(u, u))


def unit(u):
    return mul(1.0 / norm(u), u)


def rot_matrix(axis, th):
    k = unit(axis)
    c, s, t = math.cos(th), math.sin(th), 1 - math.cos(th)
    x, y, z = k
    return [[c + x * x * t, x * y * t - z * s, x * z * t + y * s],
            [y * x * t + z * s, c + y * y * t, y * z * t - x * s],
            [z * x * t - y * s, z * y * t + x * s, c + z * z * t]]


def matmul(a, b):
    return [[sum(a[i][k] * b[k][j] for k in range(3)) for j in range(3)] for i in range(3)]


def apply(m, v):
    return [dot(m[0], v), dot(m[1], v), dot(m[2], v)]


IDENTITY = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]


# ------------------------------------------------------------------ kinematics
class Arm:
    def __init__(self, data=None):
        self.data = data or load_arm()
        self.bodies = {b["name"]: b for b in self.data["bodies"]}
        self.muscles = {m["name"]: m for m in self.data["muscles"]}
        self.reference = {}
        for b in self.data["bodies"]:
            for j in b["joints"]:
                self.reference[j["coordinate"]] = j["reference_angle"]

    def poses(self, q):
        """World rotation and joint-centre position of every body for coordinates q (a dict;
        missing coordinates sit at their reference angles)."""
        out = {}

        def pose(name):
            if name in out:
                return out[name]
            b = self.bodies[name]
            if b["parent"] is None:
                rp, xp, cp = IDENTITY, [0.0, 0.0, 0.0], [0.0, 0.0, 0.0]
            else:
                rp, xp = pose(b["parent"])
                cp = self.bodies[b["parent"]]["joint_centre"]
            c = b["joint_centre"]
            x = add(xp, apply(rp, sub(c, cp)))
            r = rp
            for j in b["joints"]:
                val = q.get(j["coordinate"], j["reference_angle"])
                r = matmul(r, rot_matrix(j["axis"], val - j["reference_angle"]))
            out[name] = (r, x)
            return out[name]

        for name in self.bodies:
            pose(name)
        return out

    def scaled(self, stature, body_mass):
        """The arm for another person, by `crates/biomech_arm/src/scaling.rs`: lengths fixed to
        the bones by s, peak forces by m, optimal fibre lengths kept, the tendon taking up the
        growth of the path at optimal fibre length."""
        import copy
        d = copy.deepcopy(self.data)
        s = stature / d["subject"]["stature_m"]
        m = body_mass / d["subject"]["body_mass_kg"]
        for b in d["bodies"]:
            b["joint_centre"] = mul(s, b["joint_centre"])
        for mu in d["muscles"]:
            scale_muscle(mu, s, m)
        return Arm(d)

    def world(self, poses, body, p):
        r, x = poses[body]
        return add(x, apply(r, sub(p, self.bodies[body]["joint_centre"])))

    def world_axis(self, poses, body, a):
        return apply(poses[body][0], a)


def scale_muscle(mu, s, m):
    """One muscle scaled as `scaling.rs::scale_muscle` does (in place)."""
    mu["peak_force"] *= m
    along = mu["optimal_fibre_length"] * math.cos(mu["pennation"])
    at_opt = mu["tendon_slack_length"] + along
    mu["tendon_slack_length"] = max(mu["tendon_slack_length"] + (s - 1) * at_opt, 0.001)
    for p in mu["points"]:
        p["at"] = mul(s, p["at"])
    for w in mu["wraps"]:
        surf = w["surface"]
        if "sphere" in surf:
            surf["sphere"]["centre"] = mul(s, surf["sphere"]["centre"])
            surf["sphere"]["radius"] *= s
        else:
            cy = surf["cylinder"]
            cy["point"] = mul(s, cy["point"])
            cy["radius"] *= s
            if cy.get("ends") is not None:
                cy["ends"] = [e * s for e in cy["ends"]]


# ------------------------------------------------------------------ wrapping (wrap.rs)
def around_circle(dp, ds, phi_s, r, sense, least_turn, held):
    alpha_p, alpha_s = math.acos(r / dp), math.acos(r / ds)
    counter = phi_s % TAU
    if sense == "positive":
        direction = 1.0
    elif sense == "negative":
        direction = -1.0
    else:
        direction = 1.0 if counter <= math.pi else -1.0
    travel = counter if direction > 0 else (TAU - counter) % TAU
    if sense != "shortest":
        travel = least_turn + ((travel - least_turn) % TAU)
    arc = travel - alpha_p - alpha_s
    if arc > 0 or (held and sense != "shortest"):
        return direction, direction * alpha_p, arc
    return None


def wrap_sphere(p, s, centre, radius):
    a, b = sub(p, centre), sub(s, centre)
    dp, ds = norm(a), norm(b)
    if dp <= radius or ds <= radius:
        raise ValueError("point inside sphere")
    e1 = mul(1 / dp, a)
    across = sub(b, mul(dot(b, e1), e1))
    if norm(across) <= 1e-12 * ds and dot(b, e1) > 0:
        return None
    e2 = unit(across)
    phi_s = math.atan2(dot(b, e2), dot(b, e1))
    res = around_circle(dp, ds, phi_s, radius, "positive", 0.0, False)
    if res is None:
        return None
    _, first, arc = res

    def at(ang):
        return add(centre, mul(radius, add(mul(math.cos(ang), e1), mul(math.sin(ang), e2))))

    return at(first), at(first + arc), radius * arc


def wrap_cylinder(p, s, point, axis, radius, sense, least_turn=0.0, ends=None, held=False):
    a, b = sub(p, point), sub(s, point)
    zp, zs = dot(a, axis), dot(b, axis)
    af, bf = sub(a, mul(zp, axis)), sub(b, mul(zs, axis))
    dp, ds = norm(af), norm(bf)

    def between(z):
        return ends is None or (ends[0] <= z <= ends[1])

    for d, z in ((dp, zp), (ds, zs)):
        if d <= radius:
            if between(z):
                raise ValueError("point inside cylinder")
            return None
    e1 = mul(1 / dp, af)
    e2 = cross(axis, e1)
    phi_s = math.atan2(dot(bf, e2), dot(bf, e1))
    res = around_circle(dp, ds, phi_s, radius, sense, least_turn, held)
    if res is None:
        return None
    direction, first, arc = res
    lead_in, on_surface = math.sqrt(dp * dp - radius * radius), radius * arc
    flat = lead_in + on_surface + math.sqrt(ds * ds - radius * radius)
    slope = (zs - zp) / flat

    def height(f):
        return zp + slope * (lead_in + on_surface * f)

    if not (between(height(0.0)) and between(height(1.0))):
        return None

    def at(f):
        ang = first + direction * arc * f
        return add(point, add(mul(radius, add(mul(math.cos(ang), e1), mul(math.sin(ang), e2))),
                              mul(height(f), axis)))

    return at(0.0), at(1.0), on_surface * math.sqrt(1 + slope * slope)


def wrap_one(p, s, ob):
    if ob["kind"] == "sphere":
        return wrap_sphere(p, s, ob["centre"], ob["radius"])
    return wrap_cylinder(p, s, ob["point"], ob["axis"], ob["radius"], ob["sense"],
                         ob.get("least_turn", 0.0), ob.get("ends"), ob.get("held", False))


def wrap_sequence(p, s, obs):
    found = [None] * len(obs)
    for _ in range(500):
        largest = 0.0
        for i, ob in enumerate(obs):
            before = [f for f in found[:i] if f is not None]
            after = [f for f in found[i + 1:] if f is not None]
            frm = before[-1][1] if before else p
            to = after[0][0] if after else s
            nxt = wrap_one(frm, to, ob)
            old = found[i]
            if old is None and nxt is None:
                moved = 0.0
            elif old is None or nxt is None:
                moved = float("inf")
            else:
                moved = max(norm(sub(old[0], nxt[0])), norm(sub(old[1], nxt[1])))
            largest = max(largest, moved)
            found[i] = nxt
        if largest < 1e-13:
            return found
    raise ValueError("wrap sequence did not settle")


def world_obstacle(arm, poses, w):
    surf = w["surface"]
    if "sphere" in surf:
        sp = surf["sphere"]
        return {"kind": "sphere", "centre": arm.world(poses, w["body"], sp["centre"]),
                "radius": sp["radius"]}
    cy = surf["cylinder"]
    ob = {"kind": "cylinder", "point": arm.world(poses, w["body"], cy["point"]),
          "axis": unit(arm.world_axis(poses, w["body"], unit(cy["axis"]))),
          "radius": cy["radius"], "sense": cy["sense"],
          "least_turn": cy.get("least_turn", 0.0), "held": cy.get("held", False)}
    if cy.get("ends") is not None:
        ob["ends"] = tuple(cy["ends"])
    return ob


def path(arm, muscle, q):
    """Length (m) and the polyline's key points (straight-piece ends) of `muscle` (a dict in
    arm.json's form, so a caller may pass an edited copy) at coordinates q."""
    poses = arm.poses(q)
    pts = [arm.world(poses, p["body"], p["at"]) for p in muscle["points"]]
    length = 0.0
    trace = [pts[0]]
    for i in range(len(pts) - 1):
        obs = [world_obstacle(arm, poses, w) for w in muscle["wraps"] if w["after_point"] == i]
        if not obs:
            found = []
        elif len(obs) == 1:
            found = [wrap_one(pts[i], pts[i + 1], obs[0])]
        else:
            found = wrap_sequence(pts[i], pts[i + 1], obs)
        at = pts[i]
        for f in found:
            if f is None:
                continue
            length += norm(sub(f[0], at)) + f[2]
            trace += [f[0], f[1]]
            at = f[1]
        length += norm(sub(pts[i + 1], at))
        trace.append(pts[i + 1])
    return length, trace


def moment_arm(arm, muscle, q, coordinate, h=1e-6):
    """Minus the derivative of the path length with respect to `coordinate` (m per rad)."""
    qp, qm = dict(q), dict(q)
    base = q.get(coordinate, arm.reference[coordinate])
    qp[coordinate], qm[coordinate] = base + h, base - h
    return -(path(arm, muscle, qp)[0] - path(arm, muscle, qm)[0]) / (2 * h)


def zero_pose(arm, **overrides):
    """Every coordinate at zero (the build report's tables), with overrides in radians."""
    q = {c: 0.0 for c in arm.reference}
    q.update(overrides)
    return q


def distance_to_axis(arm, poses, body, p, axis_body="ulna"):
    """Perpendicular distance (m) of a reference-pose point on `body` from the elbow axis."""
    b = arm.bodies[axis_body]
    c = arm.world(poses, b["parent"], b["joint_centre"]) if b["parent"] else b["joint_centre"]
    ax = unit(arm.world_axis(poses, b["parent"], b["joints"][0]["axis"]))
    v = sub(arm.world(poses, body, p), c)
    return norm(sub(v, mul(dot(v, ax), ax)))


# ------------------------------------------------------------------ muscle curves (curves.rs)
ACTIVE = [[0.8150671134243542, 1.055033428970575, 0.162384573599574, 0.063303448465465],
          [0.433004984392647, 0.716775413397760, -0.029947116970696, 0.200356847296188],
          [0.1, 1.0, 0.353553390593274, 0.0]]


def active_fl(l):
    v = 0.0
    for b1, b2, b3, b4 in ACTIVE:
        w = b3 + b4 * l
        if w == 0:
            continue
        u = (l - b2) / w
        v += b1 * math.exp(-0.5 * u * u)
    return v


def passive_fl(l, strain=0.6, shape=4.0, zero=0.2):
    rate = shape / strain
    off = math.exp(rate * (zero - 1))
    return (math.exp(rate * (l - 1)) - off) / (math.exp(shape) - off)


def fibre(muscle, length, slack=None):
    """Rigid tendon, constant-thickness pennation: (normalised fibre length, cos pennation)."""
    lo, a0 = muscle["optimal_fibre_length"], muscle["pennation"]
    ts = muscle["tendon_slack_length"] if slack is None else slack
    x = length - ts
    lf = math.hypot(x, lo * math.sin(a0))
    return lf / lo, x / lf


def slack_for(muscle, length_at_10, operating):
    """Tendon slack length that puts the fibres at `operating` x optimal length at the given path
    length (rigid tendon, constant thickness), as the builder's calibration states it."""
    lo, a0 = muscle["optimal_fibre_length"], muscle["pennation"]
    lf = operating * lo
    return length_at_10 - math.sqrt(lf * lf - (lo * math.sin(a0)) ** 2)


def tension_rigid(muscle, length, slack=None, active=1.0):
    """Tendon tension (N), rigid tendon, isometric."""
    l, cosa = fibre(muscle, length, slack)
    return muscle["peak_force"] * (active * active_fl(l) + passive_fl(l)) * cosa


def tendon_length_norm(f, strain):
    c1, c2, c3 = 0.2, 1.0, 0.2
    k = math.log((1 + c3) / c1) / (1 + strain - c2)
    return math.log((f + c3) / c1) / k + c2


def tension(muscle, length, slack=None, active=1.0):
    """Tendon tension (N) with the tendon stretching in balance with the fibres, isometric, as
    `MuscleUnit::equilibrium` (bisection on the normalised tendon force; tendon curve and
    strain at peak force of `curves.rs`), which the strength tests use."""
    ts = muscle["tendon_slack_length"] if slack is None else slack
    strain = muscle["tendon_strain_at_peak_force"]
    lo, a0 = muscle["optimal_fibre_length"], muscle["pennation"]
    width = lo * math.sin(a0)

    def residual(f):
        lt = ts * tendon_length_norm(f, strain)
        x = length - lt
        if x <= 0:
            return None
        lf = math.hypot(x, width)
        l, cosa = lf / lo, x / lf
        return f - (active * active_fl(l) + passive_fl(l)) * cosa

    high = 5.0
    while residual(high) is None:
        high *= 0.999
    low = 0.0
    r0 = residual(low)
    if r0 is None or r0 >= 0:
        return 0.0
    for _ in range(200):
        mid = 0.5 * (low + high)
        r = residual(mid)
        if r is None or r >= 0:
            high = mid
        else:
            low = mid
        if high - low < 1e-14:
            break
    return muscle["peak_force"] * 0.5 * (low + high)
