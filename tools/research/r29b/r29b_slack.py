"""R29b: tendon slack lengths of the elbow muscles from measured operating
lengths, and the relaxed elbow they give under persad2021's passive curve
(a hinge reading; research only; no build).

Reuses R29a's probe output and functions (tools/research/r29a/): every elbow-
crossing muscle's path length, tendon slack length (tss), optimal fibre length
L0 and pennation for elbow flexion -15 to 140 deg in three shoulder postures,
forearm pronated 45 deg, loose coordinates at zero.

The line model's rule (crates/arm_builder/src/muscles.rs, operating_length and
build): tss = path(pose) - sqrt((n L0)^2 - (L0 sin a)^2), where n is the
normalised fibre length stated for that pose in models/arm/spec.toml
[operating.*]. A new n at a new pose therefore changes tss by
    d tss = [path(new pose) - along(new n)] - [path(old pose) - along(old n)],
which this script evaluates on the probe's "hanging" posture (shoulder at 0, as
in the operating poses). The forearm's 45 deg pronation cancels in the
difference for muscles whose old and new poses share it.

Run: python3 -I tools/research/r29b/r29b_slack.py
"""

import math
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent / "r29a"))
import r29a_passive as r  # noqa: E402

SPECIFIC = r.SPECIFIC_TENSION_KPA
PERSAD = [(3.24 / 2.7, 1.60 / SPECIFIC), (3.63 / 2.7, 27.83 / SPECIFIC)]
A, B = r.exponential_through(PERSAD)
POOLED = (1.0575, 0.3369)  # wiegner1986 + howell1993, n 32 (R29a)
REST = (73.0, 10.0)  # wiegner1986
CHEN = [(3.66, 2.03), (7.08, 4.86), (12.16, 9.65)]  # chen1986, 5/10/15 deg beyond
JOINT = (0.07, 0.13, 0.77)  # joint round 18, the joint alone (slack muscles)
TRICEPS = ("triceps_long", "triceps_lateral", "triceps_medial")
FLEXORS_CAL = ("biceps_long", "biceps_short", "brachialis")


def persad(l):
    return math.exp(A + B * (l - 1.0))


def along(n, l0, pen):
    return math.sqrt((n * l0) ** 2 - (l0 * math.sin(pen)) ** 2)


def path_at(rows, angle):
    return next(x for x in rows if abs(x["angle"] - angle) < 1e-9)["path"]


def new_tss(hanging, name, old, new, new_posture=None):
    """old, new: (normalised fibre length, elbow flexion deg). The old pose is
    the shoulder at 0; the new one too unless new_posture gives other rows."""
    rows = hanging[name]
    new_rows = (new_posture or hanging)[name]
    l0, pen, tss = rows[0]["l0"], rows[0]["pen"], rows[0]["tss"]
    before = path_at(rows, old[1]) - along(old[0], l0, pen)
    after = path_at(new_rows, new[1]) - along(new[0], l0, pen)
    return tss + (after - before)


def apply(muscles, table):
    return {name: ([dict(x, tss=table[name]) for x in rows] if name in table else rows)
            for name, rows in muscles.items()}


def fibre_at(rows, angle):
    l, _ = r.fibre(next(x for x in rows if abs(x["angle"] - angle) < 1e-9))
    return l


def predict(label, muscles, scale, curve=persad):
    pts = r.totals(muscles, curve)
    rest, k = r.rest_and_stiffness(pts)
    ext = [r.at(pts, a) + j for a, j in zip((-5.0, -10.0, -15.0), JOINT)]
    zs = " / ".join(f"{(m - c[0]) / c[1]:+.1f}" for m, c in zip(ext, CHEN))
    ms = " / ".join(f"{m:.2f}" for m in ext)
    if rest is None:
        print(f"| {label} | none | - | - | {ms} ({zs}) |")
        return None, None
    est = k * scale
    zk = (est - POOLED[0]) / POOLED[1]
    verdict = "pass" if abs(zk) <= 2.0 else "FAIL"
    print(f"| {label} | {rest:.1f} ({(rest - REST[0]) / REST[1]:+.2f}) | {est:.3f} "
          f"| {zk:+.2f} {verdict} | {ms} ({zs}) |")
    return rest, est


def main():
    rows = r.load()
    fwd, hang = rows["forward"], rows["hanging"]
    checks = 0
    scale = 2.66 / r.rest_and_stiffness(r.totals(fwd, r.de_groote))[1]
    print(f"full balance / hinge scale (R29a, derived): {scale:.3f}")

    # 1. The rule reproduces the triceps' present tss (0.75 at 10 deg, shoulder at 0).
    worst = 0.0
    for name in TRICEPS:
        rs = hang[name]
        rule = path_at(rs, 10.0) - along(0.75, rs[0]["l0"], rs[0]["pen"])
        worst = max(worst, abs(rule - rs[0]["tss"]))
    # The probe's pose is not exactly the builder's operating pose (the
    # probe's loose coordinates are at zero), so the triceps sit at 0.72-0.73
    # rather than 0.75 at 10 deg here; the changes below are differences, in
    # which this offset cancels.
    print(f"check 1: the rule gives the triceps' present tss to within {worst * 1e3:.2f} mm "
          f"(pose offset; differences are used below)")
    assert worst < 3.5e-3
    checks += 1

    # 2. Measured tendon lengths against the model's paths (not transferable).
    murray_lt = {"triceps_long": 0.217, "triceps_lateral": 0.187, "biceps_long": 0.229,
                 "biceps_short": 0.183, "brachialis": 0.116, "brachioradialis": 0.169}
    kb_lt = {"triceps_long": (0.201 + 0.216 + 0.215 + 0.220) / 4}
    print("\nmeasured tendon length (l_T = l_MT - l_F cos a) against the model, at 10 deg, "
          "shoulder at 0:")
    print("| muscle | model path mm | model tss mm | murray2000 l_T mm | kleinbreteler1996 l_t mm "
          "| fibres l/L0 if the model took murray2000's l_T |")
    for name in TRICEPS + ("biceps_long", "biceps_short", "brachialis", "brachioradialis"):
        rs = hang[name]
        p = path_at(rs, 10.0)
        lt = murray_lt.get(name)
        if lt is None:
            fib = "-"
        else:
            l = fibre_at([dict(x, tss=lt) for x in rs], 10.0)
            fib = f"{l:.2f}" if l else "none: path shorter than tendon"
        kb = f"{kb_lt[name] * 1e3:.0f}" if name in kb_lt else "-"
        lts = f"{lt * 1e3:.0f}" if lt else "-"
        print(f"| {name} | {p * 1e3:.0f} | {rs[0]['tss'] * 1e3:.0f} | {lts} | {kb} | {fib} |")

    # 3. Measured operating lengths.
    # Triceps, cadaver, elbow extended (taken as 10 deg, as murray2000 did):
    # murray2000 Fig. 2B, long and lateral heads, 5 extended specimens, 2.13 um;
    # kleinbreteler1996 Table C2, long head, 4 parts, mean sarcomere lengths
    # 2.17, 2.17, 2.10, 2.10 um.
    kb_ls = (2.17 + 2.17 + 2.10 + 2.10) / 4
    tri_ls = (5 * 2.13 + 1 * kb_ls) / 6
    tri_n = tri_ls / 2.7
    print(f"\ntriceps, cadaver, elbow extended: kleinbreteler1996 {kb_ls:.3f} um; pooled with "
          f"murray2000 (5 + 1 specimens) {tri_ls:.3f} um; / 2.7 = {tri_n:.3f} (present 2.1/2.8 = 0.750)")
    assert abs(tri_n - 0.789) < 0.002
    checks += 1
    # Flexors, cadaver, extended (murray2000 Fig. 2B, BIC, BRA, BRD, ECRL pooled,
    # 2.91 um) and in vivo or intraoperative: the post-mortem ratio (judged).
    bic_vivo = (3.59 * 7 + 3.10 * 1) / 8  # adkins2021pnas (25 deg) + sanchez2015 (~15 deg)
    bic_hang = hang["biceps_long"]
    l25, l10 = fibre_at(bic_hang, 25.0), fibre_at(bic_hang, 10.0)
    bic_vivo_10 = bic_vivo * l10 / l25
    ratio_bic_murray = bic_vivo_10 / 2.91
    kb_bic = (3.20 + 3.13 + 3.50 + 3.53) / 4
    ratio_bic_kb = bic_vivo_10 / kb_bic
    ratio_brd = 3.78 / 2.91  # brachioradialis intraoperative, full extension (spec.toml)
    print(f"biceps in vivo {bic_vivo:.2f} um at 25 deg; at 10 deg by the model's excursion "
          f"(l {l25:.3f} -> {l10:.3f}) {bic_vivo_10:.2f} um")
    print(f"living over cadaver sarcomere length near extension (judged transfer): biceps / "
          f"murray2000 flexors {ratio_bic_murray:.2f}; biceps / kleinbreteler1996 biceps "
          f"({kb_bic:.2f} um) {ratio_bic_kb:.2f}; brachioradialis / murray2000 flexors {ratio_brd:.2f}")
    checks += 1

    # Triceps candidates.
    def triceps_at(n, angle=10.0):
        return {m: new_tss(hang, m, (0.75, 10.0), (n, angle)) for m in TRICEPS}

    # murray2000's flexed specimens: extensors 2.40 um at about 90 deg (3 specimens).
    flexed_n = 2.40 / 2.7
    cands = [
        ("A. present: 0.75 at 10 deg (2.1/2.8)", {}),
        (f"B. cadaver pooled, extended: {tri_n:.3f} at 10 deg (derived)", triceps_at(tri_n)),
        (f"C. cadaver, flexed: {flexed_n:.3f} at 90 deg (murray2000, derived)", triceps_at(flexed_n, 90.0)),
        (f"D1. B x {ratio_bic_kb:.2f} (embalmed-to-living, judged): {tri_n * ratio_bic_kb:.3f}",
         triceps_at(tri_n * ratio_bic_kb)),
        (f"D2. B x {ratio_bic_murray:.2f} (thawed-to-living, judged): {tri_n * ratio_bic_murray:.3f}",
         triceps_at(tri_n * ratio_bic_murray)),
    ]
    print("\ntriceps fibre length l/L0 through the range (shoulder at 0 / shoulder flexed 90):")
    for label, table in cands[:3]:
        h, f = apply(hang, table), apply(fwd, table)
        vals = []
        for m in ("triceps_long", "triceps_lateral"):
            vals.append(f"{m} 10 deg {fibre_at(h[m], 10.0):.2f}/{fibre_at(f[m], 10.0):.2f}, "
                        f"90 deg {fibre_at(h[m], 90.0):.2f}/{fibre_at(f[m], 90.0):.2f}")
        print(f"  {label}: " + "; ".join(vals))

    # Biceps candidate: in vivo 1.31 at 25 deg (brachialis kept calibrated).
    bic_n = bic_vivo / 2.7
    # adkins2021pnas held the shoulder abducted 85 deg: the probe's "side"
    # posture (abducted 90). Its forearm was mid-prosupination, the probe's 45
    # deg pronated (not corrected).
    biceps = {m: new_tss(hang, m, (1.23, 10.0), (bic_n, 25.0), rows["side"])
              for m in ("biceps_long", "biceps_short")}
    print(f"\nbiceps in vivo: {bic_vivo:.3f} um / 2.7 = {bic_n:.3f} at 25 deg, shoulder "
          f"abducted 90; tss long "
          f"{hang['biceps_long'][0]['tss'] * 1e3:.1f} -> {biceps['biceps_long'] * 1e3:.1f} mm, short "
          f"{hang['biceps_short'][0]['tss'] * 1e3:.1f} -> {biceps['biceps_short'] * 1e3:.1f} mm")
    print("triceps tss (mm) by candidate:")
    for label, table in cands[1:]:
        print(f"  {label}: " + ", ".join(
            f"{m} {hang[m][0]['tss'] * 1e3:.1f} -> {table[m] * 1e3:.1f}" for m in TRICEPS))

    print("\npersad2021 curve (strain at F0 0.50), upper arm forward (wiegner1986's posture); "
          "hinge reading x the full-balance scale:")
    print("| slack lengths | rest deg (z vs 73 +/- 10) | stiffness N m/rad | z vs pooled "
          "1.06 +/- 0.34 | 5 / 10 / 15 deg beyond straight, N m (z vs chen1986) |")
    results = {}
    for label, table in cands:
        results[label[:2].strip(". ")] = predict(label, apply(fwd, table), scale)
    predict("E. B + biceps in vivo 1.31 at 25 deg", apply(fwd, {**cands[1][1], **biceps}), scale)
    predict("F. D1 + biceps in vivo", apply(fwd, {**cands[3][1], **biceps}), scale)
    _, k_a = results["A"]
    assert abs(k_a - 0.29) < 0.02
    checks += 1
    # Sensitivities of B: the judged angle of "extended" (murray2000 assumed 10
    # deg), and the spread of the measurement. murray2000 Fig. 2B's error bar on
    # the extended extensors reaches about 2.46 um (SD about 0.33 um, read off
    # the figure); over 6 specimens the standard error is about 0.13 um.
    se_n = 0.33 / math.sqrt(6) / 2.7
    print(f"\nsensitivity of B (standard error of the pooled mean, judged from the figure: "
          f"{se_n:.3f} in l/L0):")
    print("| slack lengths | rest | stiffness | z | beyond straight |")
    predict(f"B at 0 deg", apply(fwd, triceps_at(tri_n, 0.0)), scale)
    predict(f"B at 20 deg", apply(fwd, triceps_at(tri_n, 20.0)), scale)
    predict(f"B - 1 SE: {tri_n - se_n:.3f} at 10 deg", apply(fwd, triceps_at(tri_n - se_n)), scale)
    predict(f"B + 1 SE: {tri_n + se_n:.3f} at 10 deg", apply(fwd, triceps_at(tri_n + se_n)), scale)
    predict("B, upper arm to the side (abducted 90)", apply(rows["side"], cands[1][1]), scale)
    print("\nfor reference, the present curve (De Groote, strain 0.6):")
    print("| slack lengths | rest | stiffness | z | beyond straight |")
    predict("A. present", fwd, scale, r.de_groote)
    predict("B. cadaver pooled", apply(fwd, cands[1][1]), scale, r.de_groote)
    print(f"\n{checks} checks passed")
    return 0


if __name__ == "__main__":
    sys.exit(main())
