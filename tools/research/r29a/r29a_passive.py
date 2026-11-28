"""R29a: the relaxed elbow's passive moment, muscle by muscle, and what
measured passive curves would give (a hinge reading; research only).

Input: probe_passive_hinge.csv, printed by probe_passive_hinge.rs.txt (a
scratch test run once on the line model at 969ffc55 (feature/accurate-arm-
baseline); not committed as a test). Every muscle's peak force, optimal fibre
length, tendon slack length, pennation, path length, passive tension (rigid
tendon) and moment on the elbow hinge (positive flexing), with the loose
coordinates at zero, the forearm pronated 45 deg, for elbow flexion -15 to
140 deg in three shoulder postures.

The script:
1. checks that it reproduces the model's passive tensions from the curve
   (crates/biomech/src/muscle/curves.rs) to 1e-6 relative;
2. finds the hinge reading's rest angle and least-squares stiffness over
   +/-30 deg (as real_elbow_round19.rs does with the full balance);
3. ranks each muscle's share of that stiffness;
4. recomputes rest, stiffness and the hyperextension moments for passive
   curves fitted to measurements (each muscle keeps its moment arm).

Run: python3 -I tools/research/r29a/r29a_passive.py
"""

import csv
import math
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
PROBE = HERE / "probe_passive_hinge.csv"

MIN_NORM = 0.2
SPECIFIC_TENSION_KPA = 587.0  # the model's 58.7 N/cm2 (spec.toml)


def de_groote(l, shape=4.0, strain=0.6):
    """crates/biomech/src/muscle/curves.rs::passive_force_length."""
    rate = shape / strain
    offset = math.exp(rate * (MIN_NORM - 1.0))
    return (math.exp(rate * (l - 1.0)) - offset) / (math.exp(shape) - offset)


def exponential_through(points):
    """f = exp(a + b (l - 1)) least squares in log through (l, f) points."""
    n = len(points)
    xs = [p[0] - 1.0 for p in points]
    ys = [math.log(p[1]) for p in points]
    mx, my = sum(xs) / n, sum(ys) / n
    sxx = sum((x - mx) ** 2 for x in xs)
    b = sum((x - mx) * (y - my) for x, y in zip(xs, ys)) / sxx
    a = my - b * mx
    return a, b


def load():
    rows = {}
    with PROBE.open(newline="") as handle:
        reader = csv.reader(handle)
        next(reader)
        for rec in reader:
            posture, name = rec[0].split(":")
            angle = float(rec[1])
            f0, l0, tss, pen, path, tension, moment = map(float, rec[2:])
            rows.setdefault(posture, {}).setdefault(name, []).append(
                dict(angle=angle, f0=f0, l0=l0, tss=tss, pen=pen, path=path,
                     tension=tension, moment=moment)
            )
    return rows


def fibre(row):
    """Normalised fibre length and cos(pennation), constant thickness."""
    along = row["path"] - row["tss"]
    height = row["l0"] * math.sin(row["pen"])
    if along <= 0.0:
        return None, None
    length = math.hypot(along, height)
    return length / row["l0"], along / length


def tension_with(row, curve):
    l, cos_pen = fibre(row)
    if l is None or l <= MIN_NORM:
        return 0.0
    return max(row["f0"] * curve(l) * cos_pen, 0.0)


def lever(row):
    return row["moment"] / row["tension"] if row["tension"] > 0 else 0.0


def totals(muscles, curve):
    angles = [r["angle"] for r in next(iter(muscles.values()))]
    out = []
    for i, a in enumerate(angles):
        out.append((a, sum(lever(rs[i]) * tension_with(rs[i], curve)
                           for rs in muscles.values())))
    return out


def rest_and_stiffness(curve_points):
    """Rest: flexion where the flexing moment crosses zero (from flexion
    side). Stiffness: -slope (N m/rad) of moment on angle within 30 deg."""
    rest = None
    for (a0, m0), (a1, m1) in zip(curve_points, curve_points[1:]):
        if m0 > 0.0 >= m1 and a0 >= 0.0:
            rest = a0 + (a1 - a0) * m0 / (m0 - m1)
            break
    if rest is None:
        return None, None
    window = [(math.radians(a), m) for a, m in curve_points if abs(a - rest) <= 30.0]
    n = len(window)
    mx = sum(p[0] for p in window) / n
    my = sum(p[1] for p in window) / n
    sxy = sum((x - mx) * (y - my) for x, y in window)
    sxx = sum((x - mx) ** 2 for x, _ in window)
    return rest, -sxy / sxx


def slope_in_window(points, rest):
    window = [(math.radians(a), m) for a, m in points if abs(a - rest) <= 30.0]
    n = len(window)
    mx = sum(p[0] for p in window) / n
    my = sum(p[1] for p in window) / n
    sxy = sum((x - mx) * (y - my) for x, y in window)
    sxx = sum((x - mx) ** 2 for x, _ in window)
    return -sxy / sxx


def at(points, angle):
    for a, m in points:
        if abs(a - angle) < 1e-9:
            return m
    return None


def main():
    rows = load()
    checks = 0
    # 1. Reproduce the model's tensions.
    worst = 0.0
    for muscles in rows.values():
        for rs in muscles.values():
            for r in rs:
                mine = tension_with(r, de_groote)
                if r["tension"] > 1e-9:
                    worst = max(worst, abs(mine - r["tension"]) / r["tension"])
    assert worst < 1e-6, worst
    checks += 1
    print(f"check 1: model tensions reproduced, worst relative error {worst:.1e}")

    # 2-3. Default curve, forward posture.
    fwd = rows["forward"]
    default = totals(fwd, de_groote)
    rest, k = rest_and_stiffness(default)
    print(f"\nhinge reading, upper arm forward, default curve: rest {rest:.1f} deg, "
          f"stiffness {k:.2f} N m/rad (full balance, round 19: 72.8 deg, 2.66)")
    assert 60.0 < rest < 85.0
    checks += 1
    print("\nper-muscle share of the stiffness about rest (window +/-30 deg):")
    print("muscle | l/L0 at rest | tension at rest N | lever at rest mm | stiffness N m/rad | share")
    shares = []
    rest_index = min(range(len(default)), key=lambda i: abs(default[i][0] - rest))
    for name, rs in fwd.items():
        pts = [(r["angle"], lever(r) * r["tension"]) for r in rs]
        s = slope_in_window(pts, rest)
        r0 = rs[rest_index]
        l, _ = fibre(r0)
        shares.append((s, name, l, r0["tension"], lever(r0) * 1000))
    shares.sort(reverse=True, key=lambda t: abs(t[0]))
    total_share = sum(s for s, *_ in shares)
    for s, name, l, t, mm in shares[:14]:
        print(f"{name} | {l:.3f} | {t:.1f} | {mm:+.1f} | {s:+.3f} | {s / total_share:+.0%}")
    assert abs(total_share - k) < 1e-6 * max(1.0, abs(k))
    checks += 1

    # Normalised fibre lengths through the range for the main muscles.
    print("\nnormalised fibre length l/L0 against elbow flexion (forward posture):")
    pick = ["brachioradialis", "brachialis", "biceps_long", "biceps_short",
            "triceps_long", "triceps_lateral", "triceps_medial", "pronator_teres",
            "extensor_carpi_radialis_longus", "anconeus"]
    show = [0.0, 10.0, 25.0, 50.0, 72.5, 95.0, 120.0]
    print("muscle | " + " | ".join(f"{a:g}" for a in show))
    for name in pick:
        rs = fwd.get(name)
        if not rs:
            continue
        vals = []
        for a in show:
            r = next(r for r in rs if abs(r["angle"] - a) < 1e-9)
            l, _ = fibre(r)
            vals.append(f"{l:.2f}" if l else "slack")
        print(f"{name} | " + " | ".join(vals))

    # 4. Passive curves from measurements.
    # persad2021 (whole gracilis in vivo): 1.60 kPa at 3.24 um, 27.83 kPa at
    # 3.63 um; normalised by 2.7 um and by the model's specific tension.
    persad = [(3.24 / 2.7, 1.60 / SPECIFIC_TENSION_KPA),
              (3.63 / 2.7, 27.83 / SPECIFIC_TENSION_KPA)]
    pa, pb = exponential_through(persad)
    # debruin2014 control FCU fascicles at 20 C (Figure 2A, read
    # approximately): 37, 81, 147 kPa at 3.0, 3.5, 4.0 um.
    fasc = [(3.0 / 2.7, 37 / SPECIFIC_TENSION_KPA), (3.5 / 2.7, 81 / SPECIFIC_TENSION_KPA),
            (4.0 / 2.7, 147 / SPECIFIC_TENSION_KPA)]
    fa, fb = exponential_through(fasc)
    fibres = [(3.0 / 2.7, 55 / SPECIFIC_TENSION_KPA), (3.5 / 2.7, 108 / SPECIFIC_TENSION_KPA),
              (4.0 / 2.7, 181 / SPECIFIC_TENSION_KPA)]
    ba, bb = exponential_through(fibres)

    def strain_at_one(a, b):
        return -a / b  # l - 1 where exp(a + b (l - 1)) = 1

    print("\nmeasured passive curves as exp(a + b (l - 1)), l = SL / 2.7 um, "
          "force / (PCSA x 58.7 N/cm2):")
    for label, (a, b) in [("persad2021 whole gracilis, in vivo", (pa, pb)),
                          ("debruin2014 FCU fascicles, 20 C", (fa, fb)),
                          ("debruin2014 FCU fibres, 20 C", (ba, bb))]:
        print(f"  {label}: a {a:.3f}, b {b:.2f} per unit l; F0 reached at l = "
              f"{1 + strain_at_one(a, b):.3f}; f(1.0) {math.exp(a):.2e}; "
              f"f(1.2) {math.exp(a + 0.2 * b):.4f}")
    model_b = 4.0 / 0.6
    print(f"  model (De Groote, shape 4, strain 0.6): b {model_b:.2f}; f(1.0) "
          f"{de_groote(1.0):.2e}; f(1.2) {de_groote(1.2):.4f}")
    # persad2021's muscle-length strain: 15 % (JC1) to 59 % (JC4) of optimal
    # fibre length for 1.60 to 27.83 kPa.
    rate_mtu = math.log(27.83 / 1.60) / (0.59 - 0.15)
    print(f"  persad2021 per unit muscle-length strain (JC1 to JC4): b {rate_mtu:.2f}")
    assert 6.0 < rate_mtu < 7.0
    checks += 1

    curves = {
        "model default (strain 0.6)": de_groote,
        "persad2021 SL-indexed fit": lambda l: math.exp(pa + pb * (l - 1.0)),
        "debruin2014 fascicles fit": lambda l: math.exp(fa + fb * (l - 1.0)) if l > 2.49 / 2.7 else 0.0,
        "sensitivity: De Groote strain 0.8": lambda l: de_groote(l, 4.0, 0.8),
        "sensitivity: De Groote strain 1.0": lambda l: de_groote(l, 4.0, 1.0),
    }
    persad_curve = curves["persad2021 SL-indexed fit"]
    pts_p = totals(fwd, persad_curve)
    rest_p, k_p = rest_and_stiffness(pts_p)
    print(f"\nper-muscle share under the persad2021 fit (rest {rest_p:.1f} deg, {k_p:.2f} N m/rad):")
    rows_p = []
    for name, rs in fwd.items():
        pts = [(r["angle"], lever(r) * tension_with(r, persad_curve)) for r in rs]
        rows_p.append((slope_in_window(pts, rest_p), name))
    rows_p.sort(reverse=True, key=lambda t: abs(t[0]))
    for s_p, name in rows_p[:6]:
        print(f"  {name}: {s_p:+.3f} N m/rad ({s_p / k_p:+.0%})")

    joint_only = {-5.0: 0.07, -10.0: 0.13, -15.0: 0.77}  # round 18, slack muscles
    chen = {-5.0: (3.66, 2.03), -10.0: (7.08, 4.86), -15.0: (12.16, 9.65)}
    print("\ncurve | posture | rest deg | stiffness N m/rad | M at 5/10/15 deg beyond straight "
          "(muscles + round 18's joint) | z vs chen1986")
    for label, curve in curves.items():
        for posture in ["forward", "side", "hanging"]:
            pts = totals(rows[posture], curve)
            rest_c, k_c = rest_and_stiffness(pts)
            ext = []
            zs = []
            if posture == "forward":
                for a in (-5.0, -10.0, -15.0):
                    m = at(pts, a) + joint_only[a]
                    ext.append(f"{m:.2f}")
                    zs.append(f"{(m - chen[a][0]) / chen[a][1]:+.1f}")
            rest_s = f"{rest_c:.1f}" if rest_c is not None else "none"
            k_s = f"{k_c:.2f}" if k_c is not None else "-"
            print(f"{label} | {posture} | {rest_s} | {k_s} | {' / '.join(ext)} | {' / '.join(zs)}")
    # 5. The like-for-like stiffness target and the capsule thickness.
    def pool(groups):
        n = sum(g[0] for g in groups)
        mean = sum(g[0] * g[1] for g in groups) / n
        ss = sum((g[0] - 1) * g[2] ** 2 + g[0] * (g[1] - mean) ** 2 for g in groups)
        return n, mean, math.sqrt(ss / (n - 1))

    core = [(19, 0.96, 0.40), (13, 1.20, 0.17)]  # wiegner1986, howell1993
    n, mean, sd = pool(core)
    print(f"\npooled stiffness target (wiegner1986 + howell1993): n {n}, {mean:.3f} +/- {sd:.3f} N m/rad")
    assert n == 32 and abs(mean - 1.0575) < 1e-9
    checks += 1
    n3, mean3, sd3 = pool(core + [(9, 0.97, 0.46)])  # + wu2018, sensitivity
    print(f"  with wu2018 (sensitivity): n {n3}, {mean3:.3f} +/- {sd3:.3f}")
    full_over_hinge = 2.66 / k
    print(f"  full balance / hinge reading for the default curve: {full_over_hinge:.3f}")
    for label, curve in curves.items():
        _, kc = rest_and_stiffness(totals(fwd, curve))
        est = kc * full_over_hinge
        print(f"  {label}: hinge {kc:.2f}, scaled to the full balance {est:.2f} N m/rad, "
              f"z {(est - mean) / sd:+.1f} (pooled), {(est - 0.96) / 0.40:+.1f} (wiegner1986), "
              f"{(est - 1.20) / 0.17:+.1f} (howell1993)")
    capsule = [(20, 1.3, 0.4), (7, 0.6, 0.2)]  # fukai2022 R1, cohen2007 controls
    nc, mc, sc = pool(capsule)
    print(f"\nanterior capsule thickness, pooled: n {nc}, {mc:.3f} +/- {sc:.3f} mm "
          f"({mc / 1.3:.3f} of the present 1.3 mm)")
    assert abs(mc - 1.1185) < 1e-3
    checks += 1
    print(f"\n{checks} checks passed")
    return 0


if __name__ == "__main__":
    sys.exit(main())
