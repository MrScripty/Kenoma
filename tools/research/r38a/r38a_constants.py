"""R38a: arithmetic behind the muscle-model constants report
(docs/plans/accurate-arm-baseline/reports/r38a-muscle-constants.md).

Research only: nothing here is read by the model or a test. Every input is a
printed value with its registry id; every output is "our arithmetic".

1. Human fibre maximum shortening velocity carried from 15 C to 37 C under
   three published temperature coefficients, and the whole-muscle value of a
   mixed arm muscle (fibre-type fractions by area).
2. A cross-check against in vivo elbow flexion torque at speed (freylaw2012),
   with the elbow flexors' fibre lengths and moment arms.
3. The effective time constants of the model's activation dynamics.
4. The eccentric side of the model's curve at the lengthening speeds of the
   in vivo eccentric studies.

Run: python3 -I tools/research/r38a/r38a_constants.py
"""

import math

# ---------------------------------------------------------------- 1. Vmax
# degens2025 Table 2: skinned vastus lateralis fibres of young men, 15 C.
VMAX_15 = {"I": 0.373, "II": 0.939}  # fibre lengths per second
# Temperature coefficients (Q10).
#  lionikas2006: in vitro motility of human myosin, 15-35 C (abstract):
#    type I 2.09, IIa 1.85, IIax 1.60.
#  deruiter2000: in vivo adductor pollicis, Vmax Q10 "similar to" the
#    isometric speed parameters: about 2.0 between 37.1 and 25.6 C and about
#    3.5 below 25.6 C (abstract; measured down to 22.2 C).
#  bottinelli1996: skinned human fibres, Vmax Q10 5.88 over 12-22 C
#    (abstract, registered).
T0, T1 = 15.0, 37.0


def q10_carry(v, q10, t0, t1):
    return v * q10 ** ((t1 - t0) / 10.0)


def schemes():
    out = {}
    out["lionikas2006 (I 2.09, II 1.85)"] = {
        "I": q10_carry(VMAX_15["I"], 2.09, T0, T1),
        "II": q10_carry(VMAX_15["II"], 1.85, T0, T1),
    }
    out["lionikas2006 (I 2.09, IIax 1.60)"] = {
        "I": q10_carry(VMAX_15["I"], 2.09, T0, T1),
        "II": q10_carry(VMAX_15["II"], 1.60, T0, T1),
    }
    pw = {}
    for k, v in VMAX_15.items():
        v = q10_carry(v, 3.5, 15.0, 25.6)
        pw[k] = q10_carry(v, 2.0, 25.6, 37.0)
    out["deruiter2000 piecewise (3.5 to 25.6 C, 2.0 above)"] = pw
    up = {}
    for k, v in VMAX_15.items():
        v = q10_carry(v, 5.88, 15.0, 22.0)
        up[k] = q10_carry(v, 2.0, 22.0, 37.0)
    out["bottinelli1996 5.88 to 22 C, 2.0 above (upper bound)"] = up
    return out


def hill(s, k):
    """Hill's hyperbola, force over F0 at shortening speed s = v / Vmax."""
    return k * (1.0 - s) / (k + s) if s < 1.0 else 0.0


def composite(v, fractions, vmax, k):
    """Parallel fibre types: force over F0 at absolute speed v (L0/s)."""
    return sum(f * hill(v / vmax[t], k) for t, f in fractions.items())


def fit_hill(fractions, vmax, k):
    """Least-squares single Hill curve (Vmax, k) to the composite curve
    sampled at forces 0.05-1 (grid search, fine enough for two decimals)."""
    top = max(vmax.values())
    vs = [top * i / 200.0 for i in range(201)]
    data = [(v, composite(v, fractions, vmax, k)) for v in vs]
    data = [(v, f) for v, f in data if f >= 0.02]
    best = None
    for i in range(100, 1201):
        vm = i / 100.0
        for j in range(5, 61):
            kk = j / 100.0
            err = sum((hill(v / vm, kk) - f) ** 2 for v, f in data)
            if best is None or err < best[0]:
                best = (err, vm, kk)
    return best[1], best[2]


# Type I fraction of fibre area in arm muscles.
AREA_TYPE_I = {
    "james2025 men (arm/shoulder pool)": 0.390,
    "james2025 women": 0.436,
    "srinivasan2007 biceps long head (SO area)": 0.32,
    "srinivasan2007 triceps": 0.43,
    "srinivasan2007 posterior deltoid": 0.57,
}
K_IN_VIVO = 0.22  # jones2006, 37 C


def part1():
    print("1. Fibre Vmax at 37 C and whole-muscle values")
    print("   degens2025 at 15 C: type I %.3f, type II %.3f L/s" % (VMAX_15["I"], VMAX_15["II"]))
    rows = []
    for name, vm in schemes().items():
        print("   %-52s type I %.2f, type II %.2f L/s" % (name, vm["I"], vm["II"]))
        for who, fi in AREA_TYPE_I.items():
            fr = {"I": fi, "II": 1.0 - fi}
            weighted = fi * vm["I"] + (1 - fi) * vm["II"]
            fv, fk = fit_hill(fr, vm, K_IN_VIVO)
            rows.append((name, who, weighted, fv, fk))
    print("   whole muscle: area-weighted mean (srinivasan2007's rule) and a single Hill fit")
    print("   (Vmax, a/F0) to parallel type I and II fibres each with a/F0 0.22:")
    for name, who, w, fv, fk in rows:
        print("     %-34s | %-40s | weighted %.2f | Hill fit %.2f L0/s, a/F0 %.2f" % (name[:34], who, w, fv, fk))
    ws = [r[2] for r in rows]
    fs = [r[3] for r in rows]
    print("   range: weighted %.2f-%.2f, Hill fit %.2f-%.2f L0/s (model 10)" % (min(ws), max(ws), min(fs), max(fs)))
    # srinivasan2007 printed values, which used larsson-moss 12 C velocities
    print("   srinivasan2007 Table 2 (12 C fibre velocities, not carried to 37 C): 1.2-1.8 L0/s")
    return rows


# ------------------------------------------- 2. elbow torque at speed
# freylaw2012 Table 4, men, elbow 90 deg, forearm supinated:
ISO_90 = (60.3, 12.6)
CON_180_90 = (29.2, 8.8)
OMEGA = math.radians(180.0)
# holzbaur2005 Table 1: F0 (N), optimal fibre length (m); murray2002 Table 3
# peak flexion moment arms (m; peaks at 88-108 deg) and holzbaur2005's
# average moment arms.
FLEXORS = {
    "BIClong": (624.3, 0.116, 0.047, 0.036),
    "BICshort": (435.6, 0.132, 0.047, 0.036),
    "BRA": (987.3, 0.086, 0.026, 0.018),
    "BRD": (261.3, 0.173, 0.077, 0.057),
}


def torque_ratio(vmax, k, which):
    iso = 0.0
    con = 0.0
    for f0, l0, r_peak, r_avg in FLEXORS.values():
        r = r_peak if which == "peak" else r_avg
        s = OMEGA * r / (vmax * l0)
        iso += f0 * r
        con += f0 * r * hill(s, k)
    return con / iso


def part2():
    print("\n2. Elbow flexion at 180 deg/s against isometric, 90 deg (freylaw2012 men)")
    meas = CON_180_90[0] / ISO_90[0]
    print("   measured ratio of means %.3f (29.2 +/- 8.8 over 60.3 +/- 12.6 N m)" % meas)
    for which in ("peak", "average"):
        for f0, l0, rp, ra in FLEXORS.values():
            pass
        speeds = [OMEGA * (rp if which == "peak" else ra) / l0 for (_, l0, rp, ra) in FLEXORS.values()]
        print("   moment arms %-8s: fibre speeds %s L0/s" % (which, ", ".join("%.2f" % s for s in speeds)))
        for vmax in (3.0, 4.0, 5.0, 6.0, 8.0, 10.0):
            ratio = torque_ratio(vmax, K_IN_VIVO, which)
            pred = ratio * ISO_90[0]
            z = (pred - CON_180_90[0]) / CON_180_90[1]
            print("     Vmax %4.1f, a/F0 0.22: ratio %.3f, %.1f N m, %+.2f SD of the measured" % (vmax, ratio, pred, z))
        # Vmax that matches the measured ratio
        lo, hi = 1.0, 30.0
        for _ in range(60):
            mid = 0.5 * (lo + hi)
            if torque_ratio(mid, K_IN_VIVO, which) < meas:
                lo = mid
            else:
                hi = mid
        print("     ratio matched at Vmax %.1f L0/s" % (0.5 * (lo + hi)))
        for z in (-1.0, 1.0):
            target = (CON_180_90[0] + z * CON_180_90[1]) / ISO_90[0]
            lo, hi = 1.0, 60.0
            for _ in range(60):
                mid = 0.5 * (lo + hi)
                if torque_ratio(mid, K_IN_VIVO, which) < target:
                    lo = mid
                else:
                    hi = mid
            print("     at the measured mean %+.0f SD: Vmax %.1f L0/s" % (z, 0.5 * (lo + hi)))


# ------------------------------------------ 3. activation time constants
def part3():
    print("\n3. The model's activation dynamics (spec.toml [activation])")
    ta, td = 0.015, 0.068
    for a in (0.0, 0.5, 1.0):
        scale = 0.5 + 1.5 * a
        print("   a = %.1f: rise time constant %.1f ms, fall time constant %.1f ms" % (a, 1e3 * ta * scale, 1e3 * td / scale))
    # Full step 0 -> 1, rise to 0.5 and 0.9 (sharp blend), Euler at 1e-5 s.
    a, t, dt, marks = 0.0, 0.0, 1e-5, {}
    while a < 0.95:
        a += dt * (1.0 - a) / (ta * (0.5 + 1.5 * a))
        t += dt
        for m in (0.5, 0.9):
            if m not in marks and a >= m:
                marks[m] = t
    print("   step of excitation 0 to 1: activation reaches 0.5 at %.1f ms and 0.9 at %.1f ms" % (1e3 * marks[0.5], 1e3 * marks[0.9]))
    a, t, marks = 1.0, 0.0, {}
    while a > 0.05:
        a += dt * (0.0 - a) * (0.5 + 1.5 * a) / td
        t += dt
        for m in (0.5, 0.1):
            if m not in marks and a <= m:
                marks[m] = t
    print("   step 1 to 0: activation falls to 0.5 at %.1f ms and 0.1 at %.1f ms" % (1e3 * marks[0.5], 1e3 * marks[0.1]))
    print("   measured twitch rise (torque onset to peak): kohn2018 biceps 41.3 +/- 6.6 ms rested,")
    print("   42.8 +/- 7.7 potentiated (supinated); behrens2019 wrist flexors 63-68 ms single, 52-57 potentiated;")
    print("   zoughaib2026 triceps 84 +/- 7 / 76 +/- 9 ms. Normalised peak rate of rise kohn2018:")
    print("   %.0f s^-1 rested, %.0f potentiated (our arithmetic: peak rise over peak tension)" % (1.3 / 22.1 * 1e3, 2.0 / 34.9 * 1e3))


# ------------------------------------------------- 4. eccentric side
D = (-0.321, -8.149, -0.374, 0.883)  # degroote2016 / OpenSim 4.6 VELOCITY


def fv_published(v):
    d1, d2, d3, d4 = D
    return d1 * math.asinh(d2 * v + d3) + d4


def part4():
    print("\n4. Lengthening: the published curve's force at the in vivo stretch speeds")
    for vmax in (10.0, 6.0, 4.0):
        vals = []
        for omega in (1.0, 1.57, 2.0, 4.0):
            # biceps long head: murray2002 peak moment arm, holzbaur2005 L0
            v = omega * 0.047 / (vmax * 0.116)
            vals.append("%.2f rad/s: v %.3f, f %.2f" % (omega, v, fv_published(v)))
        print("   Vmax %4.1f: %s" % (vmax, "; ".join(vals)))
    print("   published curve at v = +1: %.2f; measured plateau with stimulation 1.4 (dudley1990, knee, beyond 1.57 rad/s)" % fv_published(1.0))


# ------------------------------------------- 5. forearm tendon strains
# loren1995 Table 1 (mean +/- SE, n 5; FCU n 4): strain at P0 (%), stress at
# P0 (MPa), linear-region tangent modulus (MPa), modulus at P0 (MPa).
# P0 = PCSA x 22.5 N/cm2.
LOREN = {
    "ECRB": (1.99, 0.20, 5, 4.06, 904.7, 726.1),
    "ECRL": (1.78, 0.14, 5, 2.30, 604.1, 438.1),
    "ECU": (2.35, 0.30, 5, 3.36, 1021.0, 721.6),
    "FCR": (2.48, 0.45, 5, 3.06, 857.5, 595.4),
    "FCU": (3.68, 0.31, 4, 3.54, 540.6, 448.0),
}
MODEL_TENDON = {"ECRB": 4.0, "ECRL": 3.0, "ECU": 4.0, "FCR": 4.0, "FCU": 5.0}
MODEL_SPECIFIC_TENSION = 58.7  # N/cm2, spec.toml [specific_tension]


def part5():
    print("\n5. Wrist tendons at the model's peak force (loren1995 full text)")
    ratio = MODEL_SPECIFIC_TENSION / 22.5
    print("   load ratio %.3f (58.7 / 22.5 N/cm2; the spec's note still says 2.26 at 50.8)" % ratio)
    for name, (e, se, n, stress, et, ep0) in LOREN.items():
        sd = se * math.sqrt(n)
        prop = e * ratio
        lin = e + 100.0 * stress * (ratio - 1.0) / et
        mid = e + 100.0 * stress * (ratio - 1.0) / ep0
        model = MODEL_TENDON[name]
        print("   %-4s at P0(22.5) %.2f +/- %.2f SD %%; at the model's force: %.2f %% (tangent modulus, lower), "
              "%.2f %% (modulus at P0, central), %.2f %% (in proportion, upper); model %.1f %%, %+.1f SD from the central"
              % (name, e, sd, lin, mid, prop, model, (model - mid) / sd))


# --------------------------------------------- 6. relaxed shear moduli
# Longitudinal shear modulus of relaxed arm muscles near slack, kPa
# (mean, SD, n). E/3 where the system displays Young's modulus; rho c^2 at
# 1000 kg/m3 where only speed is printed (variance ignored).
SWE = [
    ("eby2015 biceps LH, 20-29 y, elbow 90", 5.23, 1.86, 45),
    ("grinspan2023 biceps, 0 % MVC, trial 1", 5.78, 3.83, 13),
    ("grinspan2023 brachioradialis, trial 1", 5.53, 1.64, 13),
    ("grinspan2023 brachialis, trial 1", 8.40, 3.89, 13),
    ("gennisson2010 brachialis along fibres", 5.86, 0.20, 5),
    ("alfuraih2019 biceps young (1.95 m/s)", 1.95 ** 2, None, 26),
    ("seo2018 ECRB rest (19.56 +/- 7.67 E)", 19.56 / 3, 7.67 / 3, 20),
    ("hoshika2024 flexor-pronators (about 23 E)", 23.0 / 3, 3.6 / 3, 44),
]


def part6():
    print("\n6. Relaxed arm muscles' shear modulus near slack (model 5.23 kPa, eby2015)")
    tot = sum(n for *_, n in SWE)
    mean = sum(m * n for _, m, _, n in SWE) / tot
    for name, m, sd, n in SWE:
        z = "" if sd is None else ", model %+.2f SD" % ((5.23 - m) / sd)
        print("   %-44s %.2f kPa (n %d)%s" % (name, m, n, z))
    print("   n-weighted mean of the %d groups: %.2f kPa over %d subjects" % (len(SWE), mean, tot))
    bra = [(m, n) for name, m, _, n in SWE if "brachialis" in name and "brachioradialis" not in name]
    bm = sum(m * n for m, n in bra) / sum(n for _, n in bra)
    print("   brachialis pooled (grinspan2023, gennisson2010): %.2f kPa (n %d)" % (bm, sum(n for _, n in bra)))
    print("   tendon matrix: model 50 kPa (blemker2005, chosen); ligament law C1 1.44 MPa (ellis2006) is mu = 2 C1 = 2.88 MPa;")
    print("   henninger2015 porcine MCL simple shear 0.66 +/- 0.37 MPa; weiss2002 human MCL up to 1.72 +/- 0.49 MPa")


if __name__ == "__main__":
    part1()
    part2()
    part3()
    part4()
    part5()
    part6()
