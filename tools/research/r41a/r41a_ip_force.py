"""R41a: a light replica of hand H2g's thumb-force-at-the-IP report, and what-ifs.

What it is. A pure-Python linear programme (no numpy, no scipy) that mirrors
`the_thumbs_force_at_its_ip_compared_with_li2003` in
`crates/biomech_arm/tests/hand_h2_grip.rs`, built from files only (nothing of
the Rust model is run):

- the thumb's six joint axes and centres from `models/arm/arm.json`
  (`hand.bodies`), turned from the atlas pose (each joint at its
  `reference_angle`) to the CMC's zero with the MCP and IP straight, as the
  test poses it;
- each muscle's moment arms from `models/arm/spec.toml` (smutz1998's CMC
  flexion and abduction, valerocuevas2003's thumb-MCP, franko2011's FPL);
  the levers about the CMC's axial rotation at the CMC's zero printed in
  hand-h2g.md section 1.2 (thenar heads, FPL) and hand-h2f.md section 3.2
  (EPL, EPB, APL, whose paths H2g did not change);
- each muscle's ceiling as its peak force in `arm.json` (PCSA x 58.7 N/cm2
  for the intrinsics). The test's ceilings follow force-length at the pose,
  so the replica's are upper bounds (judgement).

The load is a force at the IP's centre; the thumb pushes along `direction`;
the muscles must balance the six thumb coordinates (CMC flexion, abduction,
axial rotation, MCP flexion and abduction, IP), with the IP unloaded.

Limits. Moment arms here are constants (the model's follow its path
geometry); posture-dependent ceilings are ignored; the joint order inside the
two-joint MCP body is taken proximal first (judgement). The replica is
checked against H2g's printed values before any what-if is read.

Run from the repository root: python3 -I tools/research/r41a/r41a_ip_force.py
"""

import json
import math

ARM = "models/arm/arm.json"

COORDS = [
    "thumb_cmc_flexion",
    "thumb_cmc_abduction",
    "thumb_cmc_rotation",
    "thumb_mcp_flexion",
    "thumb_mcp_abduction",
    "thumb_ip_flexion",
]

# Moment arms in mm: cmc_flex, cmc_abd, cmc_rot, mcp_flex, mcp_abd, ip.
# cmc_rot: hand-h2g.md 1.2 (thenar, FPL, CMC zero), hand-h2f.md 3.2 (EPL, EPB, APL).
ARMS = {
    "adductor_pollicis_oblique": [32.0, -18.8, 3.64, 4.9, -5.0, 0.0],
    "adductor_pollicis_transverse": [32.0, -18.8, 5.88, 4.9, -5.0, 0.0],
    "flexor_pollicis_brevis_superficial": [13.5, 10.5, 11.84, 5.3, 8.7, 0.0],
    "flexor_pollicis_brevis_deep": [13.5, 10.5, 8.51, 5.3, 8.7, 0.0],
    "abductor_pollicis_brevis": [3.93, 16.5, 7.03, 0.7, 11.1, 0.0],
    "opponens_pollicis": [12.9, 4.8, 5.95, 0.0, 0.0, 0.0],
    "flexor_pollicis_longus": [14.3, 0.2, 3.21, 16.63, 0.1, 11.74],
    "extensor_pollicis_longus": [-8.07, -9.5, -0.94, -9.3, -4.4, -5.2],
    "extensor_pollicis_brevis": [-13.0, 3.2, 4.77, -8.6, 1.4, 0.0],
    "abductor_pollicis_longus": [-7.17, 10.5, -12.24, 0.0, 0.0, 0.0],
}
THENAR = [
    "adductor_pollicis_oblique",
    "adductor_pollicis_transverse",
    "flexor_pollicis_brevis_superficial",
    "flexor_pollicis_brevis_deep",
    "abductor_pollicis_brevis",
    "opponens_pollicis",
]

H2G = {"flexion": 0.6, "extension": 16.8, "abduction": 4.2, "adduction": 1.4}
H2G_HELD = {"flexion": ("thumb_cmc_flexion", 22.0), "extension": ("thumb_ip_flexion", 25.7),
            "abduction": ("thumb_mcp_abduction", 31.0), "adduction": ("thumb_cmc_flexion", 16.5)}
LI2003 = {"flexion": 104.8, "extension": 104.8 * 0.248, "abduction": 104.8 * 0.572,
          "adduction": 104.8 * 0.462}


# ---------- small vector helpers ----------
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


def norm(a):
    return math.sqrt(dot(a, a))


def unit(a):
    return scale(a, 1.0 / norm(a))


def rotate(v, axis, angle):
    """Rodrigues: turn vector v about unit axis by angle."""
    k = unit(axis)
    c, s = math.cos(angle), math.sin(angle)
    return add(add(scale(v, c), scale(cross(k, v), s)), scale(k, dot(k, v) * (1 - c)))


def rotate_point(p, centre, axis, angle):
    return add(centre, rotate(sub(p, centre), axis, angle))


# ---------- kinematics: the thumb at the CMC's zero ----------
def thumb_at_zero(arm):
    bodies = {b["name"]: b for b in arm["hand"]["bodies"]}
    chain = ["thumb_cmc", "thumb_cmc_abducted", "thumb_metacarpal", "thumb_proximal", "thumb_distal"]
    joints = []  # (coordinate, centre, axis, ref, body index)
    for i, name in enumerate(chain):
        b = bodies[name]
        for j in b["joints"]:
            joints.append([j["coordinate"], list(b["joint_centre"]), list(j["axis"]), j["reference_angle"], i])
    ip_centre = list(bodies["thumb_distal"]["joint_centre"])
    # Turn proximal first: joint k carries every later joint's centre and axis
    # (and the IP centre) with it.
    for k in range(len(joints)):
        coord, c, a, ref, _ = joints[k]
        angle = 0.0 - ref
        for later in joints[k + 1:]:
            later[1] = rotate_point(later[1], c, a, angle)
            later[2] = rotate(later[2], a, angle)
        ip_centre = rotate_point(ip_centre, c, a, angle)
    return {j[0]: (j[1], unit(j[2])) for j in joints}, ip_centre


def demand(joints, point, direction):
    """Generalised force (N m per N) the muscles must supply when the thumb
    pushes along `direction` at `point`: a . ((P - c) x d)."""
    return [dot(joints[c][1], cross(sub(point, joints[c][0]), direction)) for c in COORDS]


# ---------- a dense two-phase simplex (Bland's rule) ----------
def simplex_max(A, b, c):
    """max c.x s.t. A x = b, x >= 0 (b >= 0 assumed). Returns (value, x) or None."""
    m, n = len(A), len(A[0])
    # Phase 1 with artificials.
    T = [A[i][:] + [1.0 if k == i else 0.0 for k in range(m)] + [b[i]] for i in range(m)]
    basis = [n + i for i in range(m)]
    N = n + m

    def pivot(r, col):
        pv = T[r][col]
        T[r] = [x / pv for x in T[r]]
        for i in range(m):
            if i != r and abs(T[i][col]) > 0:
                f = T[i][col]
                T[i] = [T[i][k] - f * T[r][k] for k in range(N + 1)]
        basis[r] = col

    def run(cost, allowed):
        for _ in range(5000):
            # reduced costs for maximisation
            z = [sum(cost[basis[i]] * T[i][k] for i in range(m)) - cost[k] for k in range(N)]
            col = next((k for k in range(N) if allowed[k] and z[k] < -1e-10), None)
            if col is None:
                return True
            ratios = [(T[i][N] / T[i][col], basis[i], i) for i in range(m) if T[i][col] > 1e-12]
            if not ratios:
                return False  # unbounded
            r = min(ratios)[2]
            best = min(ratios)[0]
            ties = [x for x in ratios if abs(x[0] - best) < 1e-12]
            r = min(ties, key=lambda x: x[1])[2]
            pivot(r, col)
        raise RuntimeError("simplex did not converge")

    cost1 = [0.0] * n + [-1.0] * m
    run(cost1, [True] * N)
    if sum(T[i][N] for i in range(m) if basis[i] >= n) > 1e-7:
        return None
    # drive artificials out of the basis where possible
    for i in range(m):
        if basis[i] >= n:
            col = next((k for k in range(n) if abs(T[i][k]) > 1e-9), None)
            if col is not None:
                pivot(i, col)
    cost2 = list(c) + [0.0] * m
    if not run(cost2, [k < n for k in range(N)]):
        return float("inf"), None
    x = [0.0] * N
    for i in range(m):
        x[basis[i]] = T[i][N]
    return sum(c[k] * x[k] for k in range(n)), x[:n]


def largest(rows, goal, upper, extra=None):
    """max t s.t. sum_j rows[i][j] f_j + sum_p extra cols = t goal[i],
    0 <= f_j <= upper[j]; extra: list of (column vector, bound) passive columns
    (each used from -bound to +bound). Units: rows in m, f in N, goal in m."""
    cols = [list(col) for col in zip(*rows)]
    bounds = list(upper)
    for vec, bound in (extra or []):
        cols.append(list(vec))
        bounds.append(bound)
        cols.append([-v for v in vec])
        bounds.append(bound)
    nf = len(cols)
    m = len(goal)
    # variables: f_0..f_{nf-1}, slack_0..slack_{nf-1}, t
    A, b = [], []
    for i in range(m):
        A.append([cols[j][i] for j in range(nf)] + [0.0] * nf + [-goal[i]])
        b.append(0.0)
    for j in range(nf):
        row = [0.0] * (2 * nf + 1)
        row[j] = 1.0
        row[nf + j] = 1.0
        A.append(row)
        b.append(bounds[j])
    c = [0.0] * (2 * nf) + [1.0]
    res = simplex_max(A, b, c)
    if res is None:
        return None, None
    return res[0], res[1][:nf]


def main():
    arm = json.load(open(ARM))
    peak = {}
    for m in arm["muscles"]:
        peak[m["name"]] = m["peak_force"]
    for h in arm["hand"]["muscles"]:
        peak[h["muscle"]["name"]] = h["muscle"]["peak_force"]
    names = list(ARMS)
    upper0 = [peak[n] for n in names]
    joints, ip = thumb_at_zero(arm)

    mcp_c, mcp_a = joints["thumb_mcp_flexion"]
    abd_c, abd_a = joints["thumb_cmc_abduction"]
    flex = unit(cross(mcp_a, sub(ip, mcp_c)))
    abd = cross(abd_a, sub(ip, abd_c))
    abd = unit(sub(abd, scale(flex, dot(flex, abd))))
    dirs = {"flexion": flex, "extension": scale(flex, -1), "abduction": abd, "adduction": scale(abd, -1)}

    rows_all = [[ARMS[n][i] / 1000.0 for n in names] for i in range(6)]

    print("Peak forces (N):", ", ".join(f"{n.replace('_pollicis', '')} {peak[n]:.1f}" for n in names))
    print("IP centre at the CMC's zero:", [round(x, 4) for x in ip])
    for label, d in dirs.items():
        g = demand(joints, ip, d)
        print(f"{label}: demand per N (mm) " + ", ".join(f"{c.replace('thumb_', '')} {1000 * v:+.1f}" for c, v in zip(COORDS, g)))

    def solve(label, rows, upper, keep=None, extra=None):
        g = demand(joints, ip, dirs[label])
        idx = keep if keep is not None else list(range(6))
        r = [rows[i] for i in idx]
        gg = [g[i] for i in idx]
        ex = None
        if extra:
            ex = [([vec[i] for i in idx], bnd) for vec, bnd in extra]
        t, f = largest(r, gg, upper, ex)
        return t, f

    print("\n1. Replica against H2g's printed report (N):")
    ok = True
    for label in dirs:
        t, f = solve(label, rows_all, upper0)
        held_name, held_val = H2G_HELD[label]
        hi = COORDS.index(held_name)
        th, _ = solve(label, rows_all, upper0, keep=[i for i in range(6) if i != hi])
        held_all = []
        for i, c in enumerate(COORDS):
            tt, _ = solve(label, rows_all, upper0, keep=[k for k in range(6) if k != i])
            held_all.append(f"{c.replace('thumb_', '')} {tt:.1f}" if tt is not None else f"{c} -")
        print(f"  {label}: replica {t:.1f} (H2g {H2G[label]}); with {held_name} held {th:.1f} (H2g {held_val}); "
              f"each held: {', '.join(held_all)}")
        if f is not None:
            active = [f"{n.replace('_pollicis', '')} {fi:.0f}/{u:.0f}" for n, fi, u in zip(names, f, upper0) if fi > 0.5]
            print("     muscles:", ", ".join(active))

    print("\n2. What-ifs (flexion / extension / abduction / adduction, N; Li 2003 abstract 104.8 / 26.0 / 59.9 / 48.4):")

    def row(title, rows, upper, extra=None):
        out = []
        for label in dirs:
            t, _ = solve(label, rows, upper, extra=extra)
            out.append(f"{t:.1f}" if t is not None else "inf")
        print(f"  {title}: " + " / ".join(out))

    row("as built", rows_all, upper0)
    for k in (1.573, 2.0, 4.0):
        up = [u * (k if n in THENAR else 1.0) for n, u in zip(names, upper0)]
        row(f"thenar x {k}", rows_all, up)
    up = [u * 1.573 for u in upper0]
    row("every thumb muscle x 1.573", rows_all, up)
    up = [u * 100 for u in upper0]
    row("every thumb muscle x 100 (the cone's shape only)", rows_all, up)
    # passive restraint at the CMC: up to 1 N m either way about each CMC coordinate
    unit_vec = lambda i: [1.0 if k == i else 0.0 for k in range(6)]
    row("passive CMC axial rotation up to +-1 N m", rows_all, upper0, extra=[(unit_vec(2), 1.0)])
    row("passive CMC flexion, abduction and rotation each up to +-1 N m", rows_all, upper0,
        extra=[(unit_vec(0), 1.0), (unit_vec(1), 1.0), (unit_vec(2), 1.0)])
    row("passive CMC rotation +-1 N m, thenar x 1.573", rows_all,
        [u * (1.573 if n in THENAR else 1.0) for n, u in zip(names, upper0)], extra=[(unit_vec(2), 1.0)])
    # the thumb's dorsal apparatus (valerocuevas2003 Fig. 4, Table 1): APB and
    # the adductor's oblique head reach EPL's tendon at 30 and 35 deg; as an
    # upper bound give each the projection of EPL's IP extension lever.
    arms2 = {n: list(v) for n, v in ARMS.items()}
    arms2["abductor_pollicis_brevis"][5] = -5.2 * math.cos(math.radians(30))
    arms2["adductor_pollicis_oblique"][5] = -5.2 * math.cos(math.radians(35))
    rows2 = [[arms2[n][i] / 1000.0 for n in names] for i in range(6)]
    row("thumb hood: APB and AdP oblique extend the IP (upper bound)", rows2, upper0)
    # FPL's IP lever as valerocuevas2003 Table 1 (8.0 mm, key) instead of franko2011's 11.74
    arms3 = {n: list(v) for n, v in ARMS.items()}
    arms3["flexor_pollicis_longus"][5] = 8.0
    rows3 = [[arms3[n][i] / 1000.0 for n in names] for i in range(6)]
    row("FPL IP lever 8.0 mm (valerocuevas2003) not 11.74", rows3, upper0)
    # the sign of the thenar levers about the axial rotation as before H2g (supinating)
    arms4 = {n: list(v) for n, v in ARMS.items()}
    for n in THENAR:
        arms4[n][2] = -abs(arms4[n][2])
    rows4 = [[arms4[n][i] / 1000.0 for n in names] for i in range(6)]
    row("thenar axial levers made supinating (sign check)", rows4, upper0)
    # 3. The axes. smutz1998's moment arms were measured about a CMC whose
    # flexion axis is parallel to the MCP's and square to its abduction axis
    # (valerocuevas2003 Fig. 3 and Section 2: "assuming the same kinematic
    # description as our model"); the model applies them about crisco2015's.
    def angle(u, v):
        return math.degrees(math.acos(max(-1.0, min(1.0, abs(dot(unit(u), unit(v)))))))

    fe_c, fe_a = joints["thumb_cmc_flexion"]
    aa_c, aa_a = joints["thumb_cmc_abduction"]
    rot_c, rot_a = joints["thumb_cmc_rotation"]
    print("\n3. Axes at the CMC's zero (deg between lines): CMC FE-MCP FE "
          f"{angle(fe_a, mcp_a):.1f}, CMC FE-CMC AA {angle(fe_a, aa_a):.1f}, CMC AA-MCP FE {angle(aa_a, mcp_a):.1f}, "
          f"CMC FE-long axis {angle(fe_a, rot_a):.1f}")
    for label in dirs:
        g = demand(joints, ip, dirs[label])
        if abs(g[3]) > 1e-6:
            print(f"  {label}: CMC-flexion demand / MCP-flexion demand = {g[0] / g[3]:+.2f}")
    print("  muscles' CMC-flexion / MCP-flexion lever ratio: " + ", ".join(
        f"{n.replace('_pollicis', '')} {ARMS[n][0] / ARMS[n][3]:+.2f}" for n in names if abs(ARMS[n][3]) > 0))
    # The orthogonal description: FE parallel to the MCP's flexion axis, AA
    # square to it and to the metacarpal's long axis, through the same centres.
    fe2 = mcp_a if dot(mcp_a, fe_a) > 0 else scale(mcp_a, -1)
    aa2 = unit(cross(rot_a, fe2))
    if dot(aa2, aa_a) < 0:
        aa2 = scale(aa2, -1)
    joints2 = dict(joints)
    joints2["thumb_cmc_flexion"] = (fe_c, fe2)
    joints2["thumb_cmc_abduction"] = (aa_c, aa2)
    out = []
    for label in dirs:
        g = demand(joints2, ip, dirs[label])
        t, _ = largest(rows_all, g, upper0)
        out.append(f"{t:.1f}" if t is not None else "-")
        print(f"  orthogonal axes, {label}: demand per N (mm) " + ", ".join(
            f"{c.replace('thumb_', '')} {1000 * v:+.1f}" for c, v in zip(COORDS, g)))
    print("  orthogonal CMC axes (FE parallel to the MCP's), smutz1998's arms unchanged: " + " / ".join(out))
    out = []
    for label in dirs:
        g = demand(joints2, ip, dirs[label])
        t, _ = largest(rows_all, g, [u * (1.573 if n in THENAR else 1.0) for n, u in zip(names, upper0)])
        out.append(f"{t:.1f}" if t is not None else "-")
    print("  the same, thenar x 1.573: " + " / ".join(out))

    print("\n4. Which balance binds: the force with coordinates held (dropped), N")
    thenar_up = [u * (1.573 if n in THENAR else 1.0) for n, u in zip(names, upper0)]
    for tag, JJ, up in (("crisco2015 axes (as built)", joints, upper0),
                        ("crisco2015 axes, thenar x 1.573", joints, thenar_up),
                        ("orthogonal axes", joints2, upper0),
                        ("orthogonal axes, thenar x 1.573", joints2, thenar_up)):
        print(f"  {tag}:")
        for label in dirs:
            g = demand(JJ, ip, dirs[label])
            res = []
            for drop in [(), (0,), (1,), (2,), (3,), (4,), (5,), (2, 5)]:
                keep = [k for k in range(6) if k not in drop]
                t, _ = largest([rows_all[k] for k in keep], [g[k] for k in keep], up)
                tag2 = "+".join(COORDS[k].replace("thumb_", "") for k in drop) or "none"
                res.append(f"{tag2} {t:.1f}" if t is not None else f"{tag2} -")
            print(f"    {label}: " + ", ".join(res))

    # IP unloaded but the IP coordinate dropped (an IP braced, as li2004block's protocol)
    print("  IP braced (li2004block's brace; the IP row dropped):", end=" ")
    out = []
    for label in dirs:
        t, _ = solve(label, rows_all, upper0, keep=[0, 1, 2, 3, 4])
        out.append(f"{t:.1f}")
    print(" / ".join(out))


if __name__ == "__main__":
    main()
